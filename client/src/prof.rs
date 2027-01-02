//! Mesure du temps passe dans chaque etape d'une image.
//!
//! `mark("etape")` clot l'etape en cours et ouvre la suivante ; tant que la mesure n'est pas lancee
//! (`start`), un appel ne coute qu'un test. Sert au mode `EPICUBE_BENCH=<secondes>`.
use std::cell::RefCell;
use web_time::Instant;

#[derive(Default)]
struct Prof {
    on: bool,
    phase: Option<(&'static str, Instant)>,
    /// (etape, secondes cumulees), dans l'ordre de premiere apparition.
    total: Vec<(&'static str, f64)>,
    /// Les etapes de l'image en cours, et celles de l'image la plus lente.
    image: Vec<(&'static str, f64)>,
    pire: Vec<(&'static str, f64)>,
    /// G31 : la mesure du graphique F3 + 1, a part de celle de F3 + L : (etape, secondes) depuis le dernier releve.
    live_on: bool,
    live: Vec<(&'static str, f64)>,
}

/// G31 : le graphique du profil (F3 + 1) mesure en continu ou s'arrete.
pub fn live(on: bool) {
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        p.live_on = on;
        if !on {
            p.live.clear();
        }
    });
}

/// G31 : le temps passe dans chaque etape depuis le dernier releve (qui repart de zero).
pub fn take_live() -> Vec<(&'static str, f64)> {
    PROF.with(|p| std::mem::take(&mut p.borrow_mut().live))
}

thread_local! {
    static PROF: RefCell<Prof> = RefCell::new(Prof::default());
}

pub fn start() {
    PROF.with(|p| p.borrow_mut().on = true);
}

/// G21 : une mesure neuve (F3 + L) : les etapes repartent de zero.
pub fn restart() {
    PROF.with(|p| *p.borrow_mut() = Prof { on: true, ..Default::default() });
}

pub fn stop() {
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        let live = p.live_on;
        *p = Prof { live_on: live, ..Prof::default() };
    });
}

pub fn mark(name: &'static str) {
    crate::demarrage::step(name);
    PROF.with(|p| {
        let mut p = p.borrow_mut();
        if !p.on && !p.live_on {
            return;
        }
        let now = Instant::now();
        if let Some((prev, since)) = p.phase.replace((name, now)) {
            let dt = (now - since).as_secs_f64();
            if p.on {
                match p.total.iter_mut().find(|(n, _)| *n == prev) {
                    Some(slot) => slot.1 += dt,
                    None => p.total.push((prev, dt)),
                }
                p.image.push((prev, dt));
                // (Une image commence par lire le reseau.)
                if name == "reseau" {
                    let image = std::mem::take(&mut p.image);
                    let duree = |v: &[(&str, f64)]| v.iter().map(|x| x.1).sum::<f64>();
                    if duree(&image) > duree(&p.pire) {
                        p.pire = image;
                    }
                }
            }
            if p.live_on {
                match p.live.iter_mut().find(|(n, _)| *n == prev) {
                    Some(slot) => slot.1 += dt,
                    None => p.live.push((prev, dt)),
                }
            }
        }
    });
}

/// Compte rendu : cadence moyenne, pires images, et millisecondes par image de chaque etape.
pub fn report(frames: &mut [f32]) -> String {
    let n = frames.len().max(1);
    let sum: f32 = frames.iter().sum();
    frames.sort_by(|a, b| b.total_cmp(a));
    let worst = |part: usize| frames[..(n / part).max(1).min(frames.len())].iter().sum::<f32>() / (n / part).max(1) as f32;
    let mut out = format!(
        "{} images : {:.0} i/s en moyenne ({:.2} ms), 1 % les plus lentes {:.2} ms ({:.0} i/s), 0,1 % {:.2} ms, pire {:.2} ms\n",
        n,
        n as f32 / sum.max(1e-6),
        sum / n as f32 * 1000.0,
        worst(100) * 1000.0,
        1.0 / worst(100).max(1e-6),
        worst(1000) * 1000.0,
        frames.first().copied().unwrap_or(0.0) * 1000.0
    );
    PROF.with(|p| {
        for (name, secs) in &p.borrow().total {
            out += &format!("  {name:<12} {:.3} ms\n", secs * 1000.0 / n as f64);
        }
        let mut pire = p.borrow().pire.clone();
        pire.sort_by(|a, b| b.1.total_cmp(&a.1));
        if !pire.is_empty() {
            out += &format!("  la plus lente : {}\n", pire.iter().take(4).map(|(n, s)| format!("{n} {:.0} ms", s * 1000.0)).collect::<Vec<_>>().join(", "));
        }
    });
    out
}

/// G108 : (etape, secondes cumulees) de la mesure F3 + L en cours.
pub fn phases() -> Vec<(&'static str, f64)> {
    PROF.with(|p| p.borrow().total.clone())
}

/// G108 : les ticks du serveur pendant la mesure (« Stopped debug profiling after X seconds and Y ticks ») : la
/// moyenne des releves de ticks par seconde, vingt sans releve.
pub fn ticks(server: &[(f32, f32)], secs: f32) -> (u32, f32) {
    let tps = if server.is_empty() { 20.0 } else { server.iter().map(|s| s.0).sum::<f32>() / server.len() as f32 };
    ((tps * secs).round() as u32, tps)
}

/// G108 : les fichiers de l'archive de F3 + L, comme celle de Minecraft (`debug/profiling/….zip`) : le rapport du
/// systeme, le fichier d'options, puis les mesures du client (compte rendu, chaque image, chaque etape) et celles du
/// serveur (ticks par seconde et millisecondes par tick, chaque seconde).
pub fn files(frames: &[f32], server: &[(f32, f32)], system: &str, options: &str) -> Vec<(&'static str, Vec<u8>)> {
    let mut sorted = frames.to_vec();
    let report = report(&mut sorted);
    let n = frames.len().max(1) as f64;
    let images: String = std::iter::once("image;ms\n".to_string()).chain(frames.iter().enumerate().map(|(i, f)| format!("{i};{:.3}\n", f * 1000.0))).collect();
    let phases = phases();
    let sum = phases.iter().map(|p| p.1).sum::<f64>().max(1e-9);
    let steps: String = std::iter::once("etape;ms_par_image;part\n".to_string()).chain(phases.iter().map(|(name, s)| format!("{name};{:.3};{:.4}\n", s * 1000.0 / n, s / sum))).collect();
    let mut out = vec![
        ("systeme.txt", system.as_bytes().to_vec()),
        ("client/epicube-craft.cfg", options.as_bytes().to_vec()),
        ("client/profilage.txt", report.into_bytes()),
        ("client/metriques/images.csv", images.into_bytes()),
        ("client/metriques/etapes.csv", steps.into_bytes()),
    ];
    if !server.is_empty() {
        let ticks: String = std::iter::once("seconde;ticks_par_seconde;ms_par_tick\n".to_string()).chain(server.iter().enumerate().map(|(i, (tps, ms))| format!("{i};{tps:.2};{ms:.3}\n"))).collect();
        out.push(("serveur/metriques/ticks.csv", ticks.into_bytes()));
    }
    out
}

/// G108 : une archive zip (compressee) de ces fichiers.
pub fn archive(files: &[(&str, Vec<u8>)]) -> Result<Vec<u8>, String> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let opts = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in files {
        zip.start_file(*name, opts).map_err(|e| e.to_string())?;
        zip.write_all(data).map_err(|e| e.to_string())?;
    }
    zip.finish().map(|c| c.into_inner()).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn profiling_archive_like_minecraft() {
        restart();
        mark("monde");
        std::thread::sleep(std::time::Duration::from_millis(2));
        mark("interface");
        std::thread::sleep(std::time::Duration::from_millis(1));
        mark("monde");
        let frames = [0.016, 0.017, 0.050];
        let server = [(20.0, 3.5), (19.0, 4.0)];
        assert_eq!(ticks(&server, 10.0), (195, 19.5));
        assert_eq!(ticks(&[], 10.0), (200, 20.0));
        let files = files(&frames, &server, "Epicube Craft", "vue=12\n");
        stop();
        let names: Vec<&str> = files.iter().map(|f| f.0).collect();
        assert_eq!(names, ["systeme.txt", "client/epicube-craft.cfg", "client/profilage.txt", "client/metriques/images.csv", "client/metriques/etapes.csv", "serveur/metriques/ticks.csv"]);
        let text = |k: usize| String::from_utf8(files[k].1.clone()).unwrap();
        assert!(text(2).starts_with("3 images"));
        assert_eq!(text(3), "image;ms\n0;16.000\n1;17.000\n2;50.000\n");
        assert!(text(4).contains("monde;") && text(4).contains("interface;"));
        assert_eq!(text(5), "seconde;ticks_par_seconde;ms_par_tick\n0;20.00;3.500\n1;19.00;4.000\n");
        // L'archive se relit : les memes fichiers, le meme contenu.
        let zip = archive(&files).unwrap();
        let mut back = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
        assert_eq!(back.len(), 6);
        let mut cfg = String::new();
        std::io::Read::read_to_string(&mut back.by_name("client/epicube-craft.cfg").unwrap(), &mut cfg).unwrap();
        assert_eq!(cfg, "vue=12\n");
        // Le lien du chat n'ouvre que les dossiers du jeu.
        assert!(crate::plat::path_allowed("debug/profilage") && crate::plat::path_allowed("captures/2026-12-08_10.00.00.png"));
        for bad in ["/etc", "debug/../..", "C:/Windows", "../debug", "saves/monde", "debug\\..\\.."] {
            assert!(!crate::plat::path_allowed(bad), "{bad}");
        }
    }
}

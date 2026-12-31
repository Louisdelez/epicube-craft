//! Les ecrans des appareils de mesure, a droite du viseur (l'oscilloscope, le multimetre), et de quoi ecrire une phrase dans une largeur.
//! L'atelier lui-meme est dans `bureau`, `batir`, `code` et `bibli`.
use crate::ui::Ui;
use shared::science as sc;
use shared::usa::dits::dit;

/// Le dossier ou se gardaient les plans d'une piece, avant les ouvrages.
pub const DOSSIER: &str = "plans";

/// Une phrase coupee a la largeur donnee ; sans espaces (en japonais), a la lettre.
pub fn couper(txt: &str, large: f32, s: f32) -> Vec<String> {
    if txt.contains('\n') {
        return txt.split('\n').flat_map(|t| couper(t, large, s)).collect();
    }
    let mut l: Vec<String> = vec![String::new()];
    let mut ici = 0.0;
    for mot in txt.split_inclusive(' ') {
        if ici > 0.0 && ici + Ui::brut(mot.trim_end(), s) > large {
            l.push(String::new());
            ici = 0.0;
        }
        for c in mot.chars() {
            let lc = Ui::brut(c.encode_utf8(&mut [0; 4]), s);
            if ici > 0.0 && ici + lc > large && c != ' ' {
                l.push(String::new());
                ici = 0.0;
            }
            ici += lc;
            if let Some(d) = l.last_mut() {
                d.push(c);
            }
        }
    }
    l.into_iter().map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()
}

/// Un nombre a trois chiffres.
pub fn nombre(x: f64) -> String {
    let a = x.abs();
    let t = if a < 5e-4 { "0".into() } else if a >= 100.0 { format!("{x:.0}") } else if a >= 10.0 { format!("{x:.1}") } else if a >= 1.0 { format!("{x:.2}") } else { format!("{x:.3}") };
    let t = if t.contains('.') { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    if crate::langue::get() == 0 { t.replace('.', ",") } else { t }
}

/// L'ecran de l'oscilloscope, a droite du viseur : deux tours de ce qui se repete, sur dix carreaux ; ou, sinon, la tension des
/// trente dernieres secondes, comme sur un papier qui defile.
pub fn oscilloscope(ui: &mut Ui, s: f32, m: &crate::Oscillo) {
    let mut lignes: Vec<String> = m.lignes.iter().map(|l| crate::redire(l.clone())).collect();
    let trace: Vec<[f32; 2]> = if m.periode > 0.0 {
        m.points.iter().map(|p| *p).chain(m.points.iter().map(|p| [p[0] + m.periode, p[1]])).map(|p| [p[0] / (2.0 * m.periode), p[1]]).collect()
    } else {
        m.histoire.iter().enumerate().map(|(k, v)| [k as f32 / 119.0, *v]).collect()
    };
    let (bas, haut) = trace.iter().fold((0.0f32, 0.0f32), |a, p| (a.0.min(p[1]), a.1.max(p[1])));
    // Un nombre rond de volts par carreau, pour que tout tienne dans six.
    let carreau = [1.0f32, 2.0, 5.0].iter().flat_map(|x| (-5..7).map(move |e| x * 10f32.powi(e))).filter(|c| (haut / c).ceil() - (bas / c).floor() <= 6.0).fold(1e7, f32::min);
    let milieu = 0.5 * ((haut / carreau).ceil() + (bas / carreau).floor()) * carreau;
    let temps = if m.periode > 0.0 { 0.2 * m.periode as f64 } else { 3.0 };
    if !trace.is_empty() {
        lignes.push(crate::redire(dit("Un carreau : {}, {}", &[&sc::grandeur(carreau as f64, "V"), &sc::grandeur(temps, "s")])));
    }
    let large = lignes.iter().map(|l| Ui::text_width(l, s)).fold(150.0 * s, f32::max) + 8.0 * s;
    let gh = 72.0 * s;
    let haute = lignes.len() as f32 * 10.0 * s + gh + 10.0 * s;
    let (x, y) = ((ui.w / 2.0 + 24.0 * s).min(ui.w - large - 4.0 * s).max(0.0).floor(), (ui.h / 2.0 - 50.0 * s).max(4.0 * s).floor());
    ui.rond(x, y, large, haute, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.9));
    let (gx, gy, gl) = (x + 5.0 * s, y + 4.0 * s, large - 9.0 * s);
    ui.rect(gx, gy, gl, gh, [0.03, 0.12, 0.08, 1.0]);
    for k in 1..10 {
        ui.rect(gx + gl * k as f32 / 10.0, gy, s * 0.5, gh, [0.12, 0.3, 0.2, 1.0]);
    }
    for k in 1..6 {
        ui.rect(gx, gy + gh * k as f32 / 6.0, gl, s * 0.5, [0.12, 0.3, 0.2, 1.0]);
    }
    let vers = |v: f32| gy + gh * (0.5 - (v - milieu) / (6.0 * carreau)).clamp(0.0, 1.0);
    // Le zero.
    ui.rect(gx, vers(0.0), gl, s * 0.5, [0.3, 0.6, 0.42, 1.0]);
    let blanc = [Ui::white(); 4];
    for w in trace.windows(2) {
        let (a, b) = ([gx + gl * w[0][0], vers(w[0][1])], [gx + gl * w[1][0], vers(w[1][1])]);
        let d = [b[0] - a[0], b[1] - a[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-3);
        let e = [-d[1] / l * 0.6 * s, d[0] / l * 0.6 * s];
        ui.quad4([[a[0] - e[0], a[1] - e[1]], [b[0] - e[0], b[1] - e[1]], [b[0] + e[0], b[1] + e[1]], [a[0] + e[0], a[1] + e[1]]], blanc, [[0.5, 1.0, 0.62, 1.0]; 4]);
    }
    if let (true, Some(p)) = (trace.len() == 1, trace.first()) {
        ui.rect(gx, vers(p[1]), gl, s, [0.5, 1.0, 0.62, 1.0]);
    }
    for (k, l) in lignes.iter().enumerate() {
        ui.text(x + 5.0 * s, gy + gh + (3.0 + 10.0 * k as f32) * s, s, l, if k == 0 { crate::theme::TEXTE } else { crate::theme::DOUX });
    }
}

/// L'ecran du multimetre, a droite du viseur : ce que mesure le bloc vise, et la courbe des trente dernieres secondes (la
/// tension en jaune, le courant en bleu, chacun a son echelle).
pub fn multimetre(ui: &mut Ui, s: f32, m: &crate::Mesure) {
    let lignes: Vec<String> = m.lignes.iter().map(|l| crate::redire(l.clone())).collect();
    let large = lignes.iter().map(|l| Ui::text_width(l, s)).fold(120.0 * s, f32::max) + 8.0 * s;
    // Une longue ligne pousse le cadre vers la gauche plutot que hors de l'ecran.
    let (x, y) = ((ui.w / 2.0 + 24.0 * s).min(ui.w - large - 4.0 * s).max(0.0).floor(), (ui.h / 2.0 - 30.0 * s).floor());
    let graphe = m.courbe.iter().any(|c| c[0] != 0.0 || c[1] != 0.0);
    let haut = lignes.len() as f32 * 10.0 * s + 6.0 * s + if graphe { 34.0 * s } else { 0.0 };
    ui.rond(x, y, large, haut, 6.0 * s, crate::theme::voile(crate::theme::NUIT, 0.9));
    for (k, l) in lignes.iter().enumerate() {
        ui.text(x + 5.0 * s, y + (4.0 + 10.0 * k as f32) * s, s, l, if k == 0 { crate::theme::TEXTE } else { crate::theme::DOUX });
    }
    if !graphe {
        return;
    }
    let (gx, gy, gl, gh) = (x + 5.0 * s, y + haut - 32.0 * s, large - 9.0 * s, 28.0 * s);
    ui.rect(gx, gy, gl, gh, [0.1, 0.14, 0.12, 1.0]);
    ui.rect(gx, gy + gh / 2.0, gl, s * 0.5, [0.25, 0.32, 0.28, 1.0]);
    for (z, c) in [(0, [0.98, 0.8, 0.25, 1.0]), (1, [0.4, 0.75, 1.0, 1.0])] {
        let max = m.courbe.iter().map(|v| v[z].abs()).fold(1e-6, f32::max);
        let bas = m.courbe.iter().any(|v| v[z] < 0.0);
        let mut avant: Option<f32> = None;
        for (k, v) in m.courbe.iter().enumerate() {
            let t = if bas { 0.5 - v[z] / max * 0.46 } else { 0.96 - v[z] / max * 0.9 };
            let (px, py) = (gx + gl * k as f32 / 120.0, gy + gh * t);
            let a = avant.unwrap_or(py);
            ui.rect(px, a.min(py), (gl / 120.0).max(1.0), (a - py).abs().max(s * 0.8), c);
            avant = Some(py);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_phrase_se_coupe() {
        crate::atlas::build();
        assert_eq!(couper("un deux trois", 30.0, 1.0).concat().replace(' ', ""), "undeuxtrois");
        assert!(couper("un deux trois quatre", 40.0, 1.0).iter().all(|l| Ui::text_width(l, 1.0) <= 41.0));
    }
}

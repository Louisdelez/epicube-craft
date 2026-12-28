//! Les vrais courants de surface des mers (docs/plan-terre/12-air-mer-et-heure.md) : le Gulf Stream, le Kuroshio, le courant
//! des Aiguilles... tels que les bouees derivantes de la NOAA les ont mesures depuis 1979.
//!
//! `donnees/courants.bin` : la moyenne vers l'est puis vers le nord, par quart de degre du nord au sud depuis 180° O (un
//! cinquantieme de metre par seconde par unite), puis ce que la saison y change, par degre : un cosinus et un sinus de l'annee.
use std::sync::OnceLock;

const L: usize = 1440;
const H: usize = 632;
/// La latitude du centre de la premiere ligne, et la longitude de la premiere colonne.
const NORD: f64 = 84.875;
const OUEST: f64 = -179.875;
const SL: usize = 360;
const SH: usize = 158;
/// Le courant faiblit en descendant : de moitie tous les cent metres.
const MOITIE: f64 = 100.0;

fn plans() -> &'static [i8] {
    static P: OnceLock<Vec<i8>> = OnceLock::new();
    P.get_or_init(|| {
        let o = miniz_oxide::inflate::decompress_to_vec(include_bytes!("../../donnees/courants.bin")).expect("courants.bin");
        let (gros, fins) = o.split_at(2 * L * H);
        let deplier = |o: &[u8], l: usize| -> Vec<i8> {
            o.chunks(l)
                .flat_map(|r| {
                    let mut q = 0u8;
                    r.iter().map(move |v| {
                        q = q.wrapping_add(*v);
                        q as i8
                    })
                })
                .collect()
        };
        let mut v = deplier(gros, L);
        v.extend(deplier(fins, SL));
        v
    })
}

/// La valeur entre quatre cases d'un plan ; hors de lui, au nord et au sud, rien.
fn entre(p: &[i8], l: usize, h: usize, x: f64, y: f64) -> f64 {
    if y < -0.5 || y > h as f64 - 0.5 {
        return 0.0;
    }
    let y = y.clamp(0.0, h as f64 - 1.0);
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let c = |dx: i64, dy: usize| p[(y0 as usize + dy).min(h - 1) * l + (x0 as i64 + dx).rem_euclid(l as i64) as usize] as f64;
    (c(0, 0) * (1.0 - fx) + c(1, 0) * fx) * (1.0 - fy) + (c(0, 1) * (1.0 - fx) + c(1, 1) * fx) * fy
}

/// Le courant de surface d'un lieu, vers l'est et vers le nord, en metres par seconde. Nul sur la terre ferme et la ou
/// aucune bouee n'a jamais derive (sous les banquises, dans les lacs). `annee` : ou l'on en est de l'annee, de 0 a 1.
pub fn courant(lat: f64, lon: f64, annee: f64) -> [f64; 2] {
    let p = plans();
    let (x, y) = ((lon - OUEST) / 0.25, (NORD - lat) / 0.25);
    let (sx, sy) = (lon + 180.0 - 0.5, 85.0 - lat - 0.5);
    let (s, c) = (annee * std::f64::consts::TAU).sin_cos();
    [0, 1].map(|k| {
        let m = entre(&p[k * L * H..(k + 1) * L * H], L, H, x, y);
        if m == 0.0 {
            return 0.0;
        }
        let plan = |f: usize| {
            let d = 2 * L * H + (k * 2 + f) * SL * SH;
            entre(&p[d..d + SL * SH], SL, SH, sx, sy)
        };
        (m + (plan(0) * c + plan(1) * s) * 0.5) / 50.0
    })
}

/// Le courant en ce point de la mer, en metres par seconde dans la grille du monde plat (ses x et z).
pub fn poussee(x: f64, y: f64, z: f64, ciel: &super::astres::Ciel) -> [f64; 2] {
    let (lat, lon) = super::globe::latlon_de(x, z);
    let v = courant(lat, lon, super::air::annee(ciel.jd));
    let k = en_profondeur(-y);
    super::climat::dans_la_grille(x, z, [v[0] as f32, v[1] as f32]).map(|c| c as f64 * k)
}

/// La part du courant de surface qui reste a cette profondeur, en metres.
pub fn en_profondeur(fond: f64) -> f64 {
    0.5f64.powf(fond.max(0.0) / MOITIE)
}

/// Les grands courants ont un nom : le plus proche d'ici (une ligne de points le long de chacun), a trois cents kilometres.
pub fn nom(lat: f64, lon: f64) -> Option<&'static str> {
    const NOMS: [(&str, &[(f64, f64)]); 22] = [
        ("Gulf Stream", &[(25.0, -79.8), (30.0, -79.7), (35.0, -75.0), (37.5, -70.0), (39.0, -62.0), (40.5, -52.0)]),
        ("dérive nord-atlantique", &[(45.0, -42.0), (49.0, -32.0), (53.0, -22.0), (58.0, -13.0)]),
        ("courant de Norvège", &[(62.0, 2.0), (66.0, 8.0), (70.0, 16.0)]),
        ("courant des Canaries", &[(34.0, -12.0), (28.0, -16.0), (22.0, -19.0)]),
        ("courant du Labrador", &[(60.0, -61.0), (54.0, -53.0), (48.0, -49.0)]),
        ("courant du Groenland oriental", &[(76.0, -8.0), (70.0, -20.0), (65.0, -36.0), (60.5, -42.0)]),
        ("courant des Caraïbes", &[(13.0, -66.0), (15.0, -74.0), (18.0, -82.0), (21.5, -86.0)]),
        ("courant du Brésil", &[(-15.0, -38.0), (-22.0, -40.0), (-28.0, -47.0), (-35.0, -52.0)]),
        ("courant des Malouines", &[(-50.0, -58.5), (-45.0, -59.0), (-40.0, -56.0)]),
        ("courant de Benguela", &[(-32.0, 15.0), (-26.0, 12.5), (-19.0, 9.0)]),
        ("courant des Aiguilles", &[(-28.0, 33.0), (-32.0, 30.0), (-34.5, 26.0), (-37.0, 21.0)]),
        ("courant de Somalie", &[(1.0, 46.0), (5.0, 49.5), (10.0, 52.0)]),
        ("courant de Leeuwin", &[(-22.0, 113.0), (-28.0, 113.0), (-34.0, 114.5)]),
        ("courant est-australien", &[(-24.0, 154.0), (-29.0, 154.2), (-34.0, 152.0)]),
        ("Kuroshio", &[(22.0, 122.0), (26.0, 125.5), (30.0, 130.0), (32.5, 135.0), (34.5, 140.5), (36.0, 146.0)]),
        ("Oyashio", &[(50.0, 158.0), (46.0, 152.0), (42.0, 146.0)]),
        ("courant du Pacifique nord", &[(41.0, 160.0), (43.0, -180.0), (44.0, -160.0), (45.0, -142.0)]),
        ("courant de Californie", &[(42.0, -127.0), (36.0, -124.0), (30.0, -119.0), (24.0, -115.0)]),
        ("courant d'Alaska", &[(54.0, -137.0), (58.5, -143.0), (57.0, -151.0), (53.0, -163.0)]),
        ("courant de Humboldt", &[(-38.0, -75.0), (-30.0, -73.0), (-20.0, -73.0), (-10.0, -80.0)]),
        ("courant équatorial", &[(1.0, -20.0), (1.0, -35.0), (3.0, -110.0), (2.0, -140.0), (2.0, -170.0), (2.0, 170.0)]),
        ("courant circumpolaire antarctique", &[(-48.0, -40.0), (-50.0, 0.0), (-46.0, 40.0), (-48.0, 80.0), (-52.0, 130.0), (-56.0, 170.0), (-57.0, -140.0), (-58.0, -100.0), (-58.0, -65.0)]),
    ];
    let ici = super::globe::direction_latlon(lat, lon);
    let mut mieux = (300_000.0, None);
    for (n, points) in NOMS {
        for q in points.windows(2) {
            let (a, b) = (super::globe::direction_latlon(q[0].0, q[0].1), super::globe::direction_latlon(q[1].0, q[1].1));
            let k = ((ici - a).dot(b - a) / (b - a).length_squared()).clamp(0.0, 1.0);
            let d = (a + (b - a) * k).normalize().angle_between(ici) * super::globe::RAYON;
            if d < mieux.0 {
                mieux = (d, Some(n));
            }
        }
    }
    mieux.1
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les grands courants vont dans leur vrai sens, a leur vraie force ; rien ne coule sur la terre ferme.
    #[test]
    fn les_grands_courants_coulent() {
        for (n, la, lo, est, nord) in [("Gulf Stream", 37.0, -71.0, 0.6f64, 0.2), ("Kuroshio", 33.3, 137.5, 0.3, 0.0), ("courant des Aiguilles", -33.5, 28.5, -0.5, -0.5), ("courant des Caraïbes", 14.0, -70.0, -0.2, 0.0), ("courant circumpolaire antarctique", -50.0, 0.0, 0.05, 0.0)] {
            let c = courant(la, lo, 0.5);
            println!("{n} {c:?}");
            assert!(c[0] * est.signum() >= est.abs() && (nord == 0.0 || c[1] * f64::signum(nord) >= nord.abs()), "{n} {c:?}");
            assert_eq!(nom(la, lo), Some(n));
        }
        for (la, lo) in [(48.85, 2.35), (0.0, 25.0), (60.0, 100.0), (-85.0, 0.0), (46.4, 6.5)] {
            assert_eq!(courant(la, lo, 0.2), [0.0; 2]);
        }
        // Celui de Somalie se retourne avec la mousson.
        let (hiver, ete) = (courant(8.0, 51.5, 0.05), courant(8.0, 51.5, 0.55));
        assert!(ete[1] > hiver[1] + 0.3, "{hiver:?} {ete:?}");
        // Personne ne derive a plus de trois metres par seconde, et rien ne saute d'un point au suivant.
        for k in 0..40_000 {
            let (la, lo) = (-70.0 + (k % 200) as f64 * 0.77, -180.0 + (k / 200) as f64 * 1.8);
            let (a, b) = (courant(la, lo, 0.3), courant(la + 0.001, lo, 0.3));
            assert!(a[0].hypot(a[1]) < 3.0 && (a[0] - b[0]).hypot(a[1] - b[1]) < 0.1);
        }
        assert!((en_profondeur(100.0) - 0.5).abs() < 1e-9 && en_profondeur(-3.0) == 1.0);
    }
}

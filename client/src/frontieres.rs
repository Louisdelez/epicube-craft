//! Les pays de la vraie Terre (`shared::planete::nations`) dans le jeu : celui ou l'on est, pour F3 et la carte du monde,
//! et le trace des frontieres sur la carte et sur le globe.
use shared::planete::nations::{simplifier, Nations, FIN};
use std::sync::OnceLock;

/// De combien de metres les traces de chaque niveau s'ecartent de la vraie frontiere.
const NIVEAUX: [f64; 5] = [0.0, 100.0, 800.0, 5_000.0, 25_000.0];
/// Les points d'un morceau : ce qui se garde ou s'ecarte d'un coup.
const MORCEAU: usize = 48;

pub struct Pays {
    pub nations: &'static Nations,
    niveaux: Vec<Vec<Morceau>>,
}

/// Un bout de frontiere : son cadre (ouest, sud, est, nord), la boule de l'espace qui le contient (relief compris), et
/// ses points (longitude, latitude).
pub struct Morceau {
    pub cadre: [f64; 4],
    pub centre: glam::DVec3,
    pub rayon: f64,
    pub points: Vec<[f64; 2]>,
}

/// Des traits (longitude, latitude, en `FIN`), a chaque niveau de detail, en morceaux.
fn morceler<'a, I: Iterator<Item = &'a [[i32; 2]]>>(traits: impl Fn() -> I) -> Vec<Vec<Morceau>> {
    NIVEAUX
        .iter()
        .map(|&d| {
            let mut o = Vec::new();
            for t in traits() {
                let simple = if d > 0.0 { simplifier(t, d) } else { t.to_vec() };
                let p: Vec<[f64; 2]> = simple.iter().map(|p| p.map(|v| v as f64 / FIN)).collect();
                for k in (0..p.len() - 1).step_by(MORCEAU) {
                    let points = p[k..(k + MORCEAU + 1).min(p.len())].to_vec();
                    let bord = |i: usize, f: fn(f64, f64) -> f64| points.iter().map(|p| p[i]).reduce(f).unwrap();
                    let cadre = [bord(0, f64::min), bord(1, f64::min), bord(0, f64::max), bord(1, f64::max)];
                    let au_sol = |lo: f64, la: f64| crate::vue_globe::point([la, lo], 0.0);
                    let centre = au_sol((cadre[0] + cadre[2]) / 2.0, (cadre[1] + cadre[3]) / 2.0);
                    // Entre deux points eloignes, un segment suit la Terre : on le voit par son milieu.
                    let milieux = points.windows(2).map(|p| au_sol((p[0][0] + p[1][0]) / 2.0, (p[0][1] + p[1][1]) / 2.0));
                    let rayon = points.iter().map(|p| au_sol(p[0], p[1])).chain(milieux).map(|p| p.distance(centre)).fold(0.0, f64::max) * 1.05 + 9_000.0;
                    o.push(Morceau { cadre, centre, rayon, points });
                }
            }
            o
        })
        .collect()
}

/// Ceux d'un niveau, quand un point de l'ecran vaut `metres`.
fn du_niveau(niveaux: &[Vec<Morceau>], metres: f64) -> &[Morceau] {
    &niveaux[NIVEAUX.iter().rposition(|d| *d <= metres).unwrap_or(0)]
}

/// D'aussi loin (metres par point), les chemins de fer ne se voient plus : ils couvriraient tout.
const RAILS_VUS: f64 = 2_500.0;

/// Les chemins de fer a montrer quand un point de l'ecran vaut `metres` ; un fil les prepare la premiere fois.
pub fn rails(metres: f64) -> &'static [Morceau] {
    static LUS: OnceLock<Vec<Vec<Morceau>>> = OnceLock::new();
    static PARTI: std::sync::Once = std::sync::Once::new();
    if metres > RAILS_VUS {
        return &[];
    }
    PARTI.call_once(|| {
        std::thread::spawn(|| {
            let r = shared::planete::rails::reseau();
            let k = FIN / shared::planete::rails::FIN;
            let traits: Vec<Vec<[i32; 2]>> = r.voies.iter().map(|v| r.points[v.de as usize..v.a as usize].iter().map(|p| [(p.lo as f64 * k).round() as i32, (p.la as f64 * k).round() as i32]).collect()).collect();
            let _ = LUS.set(morceler(|| traits.iter().map(|t| &t[..])));
        });
    });
    LUS.get().map_or(&[], |n| du_niveau(n, metres))
}

fn charger() -> Option<Pays> {
    let nations = shared::planete::pays::frontieres()?;
    let niveaux = morceler(|| nations.reseau.traits.iter().map(|t| &t.points[..]));
    Some(Pays { nations, niveaux })
}

/// Les pays, des qu'ils sont lus : un fil s'en charge la premiere fois, et le jeu n'attend pas.
pub fn pays() -> Option<&'static Pays> {
    static LUS: OnceLock<Option<Pays>> = OnceLock::new();
    static PARTI: std::sync::Once = std::sync::Once::new();
    PARTI.call_once(|| {
        std::thread::spawn(|| {
            let p = charger();
            if p.is_none() {
                eprintln!("les pays : le fichier ne se lit pas");
            }
            let _ = LUS.set(p);
        });
    });
    LUS.get()?.as_ref()
}

/// Le lieu et son pays, a lire.
pub fn ecrit([la, lo]: [f64; 2]) -> String {
    let lieu = shared::planete::globe::ecrit(la, lo);
    match pays().and_then(|p| p.nations.pays(la, lo)) {
        Some(n) => format!("{lieu}  -  {n}"),
        None => lieu,
    }
}

impl Pays {
    /// Les frontieres a montrer quand un point de l'ecran vaut `metres`.
    pub fn morceaux(&self, metres: f64) -> &[Morceau] {
        du_niveau(&self.niveaux, metres)
    }
}

/// La part d'un segment qui est dans le cadre (gauche, haut, droite, bas).
pub fn couper(a: (f32, f32), b: (f32, f32), c: [f32; 4]) -> Option<((f32, f32), (f32, f32))> {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let (mut de, mut vers) = (0.0f32, 1.0f32);
    for (d, reste) in [(-dx, a.0 - c[0]), (dx, c[2] - a.0), (-dy, a.1 - c[1]), (dy, c[3] - a.1)] {
        if d == 0.0 {
            if reste < 0.0 {
                return None;
            }
        } else if d < 0.0 {
            de = de.max(reste / d);
        } else {
            vers = vers.min(reste / d);
        }
    }
    (de <= vers).then(|| ((a.0 + dx * de, a.1 + dy * de), (a.0 + dx * vers, a.1 + dy * vers)))
}

/// Des frontieres deja a leur place a l'ecran, coupees au cadre : un trait clair borde de sombre, qui se voit sur le sable
/// comme sur la foret.
pub fn tracer(ui: &mut crate::ui::Ui, segments: &[[(f32, f32); 2]], cadre: [f32; 4], large: f32) {
    traits(ui, segments, cadre, [(large + 2.0, [0.16, 0.08, 0.04, 0.55]), (large, [1.0, 0.93, 0.45, 1.0])]);
}

/// Les chemins de fer : un trait rouge borde de sombre.
pub fn tracer_rails(ui: &mut crate::ui::Ui, segments: &[[(f32, f32); 2]], cadre: [f32; 4], large: f32) {
    traits(ui, segments, cadre, [(large + 1.0, [0.1, 0.04, 0.04, 0.6]), (large, [0.9, 0.22, 0.18, 1.0])]);
}

fn traits(ui: &mut crate::ui::Ui, segments: &[[(f32, f32); 2]], cadre: [f32; 4], deux: [(f32, [f32; 4]); 2]) {
    for (l, couleur) in deux {
        for (a, b) in segments.iter().filter_map(|s| couper(s[0], s[1], cadre)) {
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let k = l / 2.0 / dx.hypot(dy).max(1e-3);
            let (x, y) = (dx * k, dy * k);
            ui.quad4([[a.0 - y, a.1 + x], [b.0 - y, b.1 + x], [b.0 + y, b.1 - x], [a.0 + y, a.1 - x]], [crate::ui::Ui::white(); 4], [couleur; 4]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Des villes et des sommets de part et d'autre des frontieres, des enclaves, des iles, la haute mer.
    #[test]
    fn chaque_lieu_a_son_pays() {
        let p = charger().expect("les pays");
        let n = |la: f64, lo: f64| p.nations.pays(la, lo).unwrap_or("-");
        let mut autres = Vec::new();
        for (la, lo, attendu) in [
            // Autour de Geneve : la ville, Annemasse, Ferney-Voltaire, Saint-Julien, le Saleve, Meyrin.
            (46.2044, 6.1432, "Suisse"), (46.1934, 6.2342, "France"), (46.2558, 6.1081, "France"), (46.1436, 6.0817, "France"), (46.1180, 6.1720, "France"), (46.2330, 6.0790, "Suisse"),
            // Bale, Saint-Louis, Lorrach ; Constance et Kreuzlingen ; Campione, Busingen, Llivia, Baerle-Duc.
            (47.5596, 7.5886, "Suisse"), (47.5850, 7.5600, "France"), (47.6156, 7.6614, "Allemagne"), (47.6633, 9.1753, "Allemagne"), (47.6458, 9.1783, "Suisse"),
            (45.9697, 8.9708, "Italie"), (47.6970, 8.6900, "Allemagne"), (42.4640, 1.9810, "Espagne"), (51.4425, 4.9315, "Belgique"), (51.4430, 4.9290, "Pays-Bas"),
            // De petits pays.
            (41.9022, 12.4533, "Cité du Vatican"), (41.8902, 12.4922, "Italie"), (43.7325, 7.4189, "Monaco"), (43.7440, 7.4010, "France"), (47.1410, 9.5215, "Liechtenstein"), (43.9360, 12.4470, "Saint-Marin"), (42.5063, 1.5218, "Andorre"), (36.1360, -5.3480, "Gibraltar (Royaume-Uni)"), (36.1600, -5.3480, "Espagne"),
            // Deux villes face a face.
            (31.7600, -106.4900, "États-Unis"), (31.6900, -106.4240, "Mexique"), (-4.3220, 15.3130, "République démocratique du Congo"), (-4.2690, 15.2710, "République du Congo"), (1.3000, 103.8500, "Singapour"), (1.4800, 103.7600, "Malaisie"), (35.8890, -5.3160, "Espagne"), (35.7800, -5.8100, "Maroc"),
            (27.9000, 86.9250, "Népal"), (28.2000, 86.8500, "Chine"), (45.0, 34.0, "Ukraine"), (55.7558, 37.6173, "Russie"), (31.9000, 35.2000, "Palestine"), (32.0850, 34.7800, "Israël"), (25.0330, 121.5650, "Taïwan"), (42.6630, 21.1650, "Kosovo"),
            // Outre-mer et bouts du monde.
            (-21.1150, 55.5360, "France"), (4.9220, -52.3260, "France"), (64.1800, -51.7200, "Groenland (Danemark)"), (-17.5350, -149.5700, "Polynésie française"), (-22.2700, 166.4400, "Nouvelle-Calédonie (France)"), (-80.0, 60.0, "Antarctique (à aucun pays)"), (71.2900, -156.7900, "États-Unis"), (66.0, -172.0, "Russie"), (-16.8, 179.95, "Fidji"), (78.2200, 15.6500, "Norvège"),
            // La mer : Ostende a dix kilometres, puis le large.
            (51.3000, 2.8200, "Belgique"), (30.0, -40.0, "-"), (0.0, -140.0, "-"), (90.0, 0.0, "-"),
            (45.8326, 6.8652, "France ou Italie (sommet contesté)"),
        ] {
            if n(la, lo) != attendu {
                autres.push(format!("{la} {lo} : {} et non {attendu}", n(la, lo)));
            }
        }
        assert!(autres.is_empty(), "{autres:#?}");
        for nom in &p.nations.noms {
            assert!(nom.chars().filter(|c| *c != ' ').all(|c| crate::font::shape(c).is_some()), "{nom}");
        }
        // Le long de chaque frontiere, les deux cotes ne sont pas le meme pays, et ce sont ceux du trace.
        let mut faux = 0;
        let mut vus = 0;
        for t in &p.nations.reseau.traits {
            for s in t.points.windows(2).step_by(200) {
                let (a, b) = (s[0].map(|v| v as f64 / FIN), s[1].map(|v| v as f64 / FIN));
                let kx = a[1].to_radians().cos();
                let (dx, dy) = ((b[0] - a[0]) * kx, b[1] - a[1]);
                let l = dx.hypot(dy);
                let (x, y) = ((a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0);
                let d = 2.0 / 111_195.0;
                vus += 1;
                faux += (p.nations.numero(y + dx / l * d, x - dy / l * d / kx) != t.gauche || p.nations.numero(y - dx / l * d, x + dy / l * d / kx) != t.droite) as i32;
            }
        }
        assert!(vus > 4000 && faux * 200 < vus, "{faux} sur {vus}");
        // De plus loin, moins de points.
        let compte = |m: f64| p.morceaux(m).iter().map(|m| m.points.len()).sum::<usize>();
        assert!(compte(1.0) > 1_000_000 && compte(6_000.0) < 40_000 && compte(30_000.0) < 12_000, "{} {} {}", compte(1.0), compte(6_000.0), compte(30_000.0));
    }

    #[test]
    fn un_trait_se_coupe_au_cadre() {
        let c = [0.0, 0.0, 10.0, 10.0];
        assert_eq!(couper((-5.0, 5.0), (15.0, 5.0), c), Some(((0.0, 5.0), (10.0, 5.0))));
        assert_eq!(couper((2.0, 3.0), (4.0, 5.0), c), Some(((2.0, 3.0), (4.0, 5.0))));
        assert_eq!(couper((-5.0, 5.0), (5.0, 25.0), c), None);
        assert_eq!(couper((-1.0, 2.0), (-1.0, 8.0), c), None);
    }
}

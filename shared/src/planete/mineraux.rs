//! Tous les mineraux connus de la Terre (docs/plan-terre/11-tout-sur-terre.md) : leur formule, leur forme, leur couleur, et
//! ou on les cherche. Chacun est un objet.
//! - la ou l'on en a decrit un pour la premiere fois (`lieux`), il est dans la roche alentour ;
//! - les autres sont pres des gisements dont ils partagent les elements (`avec`), ou dans les roches qu'ils font (`ROCHES`).
//!
//! `donnees/mineraux.txt` et `mineraux-lieux.txt`, faits par `atelier-epicube/tout/mineraux.py`. Une ligne ne change
//! jamais de place : son rang est le numero de l'objet.
use super::{elements, gisements, globe};
use crate::apport::{self as ap, MINERAUX};
use crate::items::Id;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Mineral {
    pub mot: &'static str,
    /// En francais, en anglais ; en japonais, ou vide.
    pub noms: [&'static str; 3],
    pub formule: &'static str,
    /// Indice dans `SYSTEMES`.
    pub systeme: u8,
    /// Sur l'echelle de Mohs, et en grammes par centimetre cube ; 0 : inconnu.
    pub durete: f32,
    pub densite: f32,
    /// Sa couleur ; connue, ou deduite de ce qu'il contient.
    pub couleur: u32,
    pub sure: bool,
    pub classe: &'static str,
    /// La matiere pres de laquelle il se trouve ; None : dans les roches.
    pub avec: Option<u8>,
    /// Ou on l'a decrit la premiere fois.
    pub lieux: Vec<u16>,
}

pub const SYSTEMES: [&str; 8] = ["inconnu", "monoclinique", "orthorhombique", "trigonal", "triclinique", "cubique", "hexagonal", "tétragonal"];

pub struct Lieu {
    pub lat: f64,
    pub lon: f64,
    pub nom: &'static str,
}

pub fn tous() -> &'static [Mineral] {
    static T: OnceLock<Vec<Mineral>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../donnees/mineraux.txt")
            .lines()
            .filter(|l| !l.starts_with('#'))
            .map(|l| {
                let c: Vec<&'static str> = l.split(';').collect();
                Mineral {
                    mot: c[0],
                    noms: [c[1], if c[2].is_empty() { c[1] } else { c[2] }, c[3]],
                    formule: c[4],
                    systeme: c[5].parse().unwrap(),
                    durete: c[6].parse().unwrap(),
                    densite: c[7].parse().unwrap(),
                    couleur: u32::from_str_radix(c[8], 16).unwrap(),
                    sure: c[9] == "1",
                    classe: c[10],
                    avec: c[11].parse().ok(),
                    lieux: c[12].split(',').filter_map(|x| x.parse().ok()).collect(),
                }
            })
            .collect()
    })
}

pub fn lieux() -> &'static [Lieu] {
    static T: OnceLock<Vec<Lieu>> = OnceLock::new();
    T.get_or_init(|| {
        include_str!("../../donnees/mineraux-lieux.txt")
            .lines()
            .map(|l| {
                let mut c = l.splitn(3, ';');
                Lieu { lat: c.next().unwrap().parse().unwrap(), lon: c.next().unwrap().parse().unwrap(), nom: c.next().unwrap() }
            })
            .collect()
    })
}

/// Le rang d'un mineral, par son mot.
pub fn rang(mot: &str) -> Option<usize> {
    static T: OnceLock<HashMap<&'static str, usize>> = OnceLock::new();
    T.get_or_init(|| tous().iter().enumerate().map(|(k, m)| (m.mot, k)).collect()).get(mot).copied()
}

pub fn objet(rang: usize) -> Id {
    MINERAUX + rang as Id
}
pub fn de_objet(id: Id) -> Option<&'static Mineral> {
    tous().get(id.checked_sub(MINERAUX)? as usize)
}

impl Mineral {
    /// Les elements de sa formule.
    pub fn elements(&self) -> Vec<u8> {
        // « REE » : une terre rare ou une autre, le cerium d'abord ; « x » et « n » ne sont que des nombres.
        let f = self.formule.replace("REE", "Ce");
        let (mut v, mut l) = (Vec::new(), f.chars().peekable());
        while let Some(c) = l.next() {
            if !c.is_ascii_uppercase() {
                continue;
            }
            let deux = l.peek().filter(|d| d.is_ascii_lowercase()).and_then(|d| elements::du_symbole(&format!("{c}{d}")));
            if let Some(z) = deux.or_else(|| elements::du_symbole(&c.to_string())).filter(|z| !v.contains(z)) {
                v.push(z);
            }
        }
        v
    }

    /// Ou le chercher, en une ligne.
    pub fn ou(&self) -> String {
        match (self.lieux.first(), self.avec) {
            (Some(l), _) => format!("Décrit la première fois à {}", lieux()[*l as usize].nom),
            (None, Some(m)) => format!("Près des gisements : {}", gisements::matiere(m).nom.to_lowercase()),
            _ => "Dans les roches".into(),
        }
    }
}

/// Les familles de roches, et les mineraux dont elles sont faites, du plus courant au plus rare.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Roche {
    Granite,
    Basalte,
    Calcaire,
    Gres,
    Schiste,
    Sel,
}
impl Roche {
    pub fn nom(self) -> &'static str {
        match self {
            Roche::Granite => "granite",
            Roche::Basalte => "basalte",
            Roche::Calcaire => "calcaire",
            Roche::Gres => "grès",
            Roche::Schiste => "schiste et gneiss",
            Roche::Sel => "sel et gypse",
        }
    }
}

pub const ROCHES: [(Roche, &[&str]); 6] = [
    (Roche::Granite, &["quartz", "orthose", "albite", "microcline", "biotite", "muscovite", "oligoclase", "magnesio_hornblende", "schorl", "topaze", "fluorapatite", "zircon", "allanite_ce", "andalousite", "cordierite"]),
    (Roche::Basalte, &["augite", "labradorite", "forsterite", "magnetite", "anorthite", "enstatite", "diopside", "ilmenite", "pigeonite", "nepheline", "leucite", "analcime", "natrolite", "heulandite_ca", "prehnite", "diamant"]),
    (Roche::Calcaire, &["calcite", "aragonite", "dolomite", "quartz", "pyrite", "marcassite", "siderite", "wollastonite", "grossulaire", "vesuvianite"]),
    (Roche::Gres, &["quartz", "opale", "kaolinite", "goethite", "hematite", "glauconite", "chamosite", "barytine", "gypse"]),
    (Roche::Schiste, &["muscovite", "clinochlore", "almandin", "quartz", "staurolite", "disthene", "sillimanite", "glaucophane", "epidote", "talc", "actinote", "tremolite", "antigorite", "corindon", "graphite", "titanite", "rutile", "lawsonite"]),
    (Roche::Sel, &["halite", "gypse", "anhydrite", "sylvine", "carnallite", "polyhalite", "kieserite", "celestine", "mirabilite", "thenardite", "trona"]),
];

/// Jusqu'ou, autour d'un lieu de decouverte, la roche porte ses mineraux.
pub const AUTOUR: f64 = 4_000.0;

/// Les lieux ranges par degre, pour les trouver sans tout lire.
fn grille() -> &'static HashMap<(i16, i16), Vec<u16>> {
    static G: OnceLock<HashMap<(i16, i16), Vec<u16>>> = OnceLock::new();
    G.get_or_init(|| {
        let mut g: HashMap<_, Vec<u16>> = HashMap::new();
        for (k, l) in lieux().iter().enumerate() {
            g.entry((l.lat.floor() as i16, l.lon.floor() as i16)).or_default().push(k as u16);
        }
        g
    })
}

/// Les lieux de decouverte a moins de `m` metres (un degre au plus), le plus proche d'abord.
pub fn decouvertes(lat: f64, lon: f64, m: f64) -> Vec<(f64, u16)> {
    let ici = globe::direction_latlon(lat, lon);
    let large = (1.0 / lat.to_radians().cos().max(0.02)).ceil().min(180.0) as i32;
    let mut v = Vec::new();
    for i in -1..=1 {
        for j in -large..=large {
            let lo = (lon.floor() as i32 + j + 180).rem_euclid(360) - 180;
            for k in grille().get(&(lat.floor() as i16 + i, lo as i16)).into_iter().flatten() {
                let l = &lieux()[*k as usize];
                let d = (globe::direction_latlon(l.lat, l.lon) - ici).length() * globe::RAYON;
                if d < m && !v.iter().any(|x: &(f64, u16)| x.1 == *k) {
                    v.push((d, *k));
                }
            }
        }
    }
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v
}

/// Les mineraux decrits a ce lieu.
pub fn du_lieu(lieu: u16) -> &'static [u16] {
    static T: OnceLock<Vec<Vec<u16>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let mut t = vec![Vec::new(); lieux().len()];
        for (k, m) in tous().iter().enumerate() {
            for l in &m.lieux {
                t[*l as usize].push(k as u16);
            }
        }
        t
    });
    &t[lieu as usize]
}

/// Ceux qui accompagnent une matiere, sans lieu a eux d'abord : on ne les trouve que la.
pub fn de_la_matiere(m: u8) -> &'static [u16] {
    static T: OnceLock<Vec<Vec<u16>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let mut t = vec![Vec::new(); gisements::COMBIEN];
        for (k, x) in tous().iter().enumerate().filter(|x| x.1.lieux.is_empty()) {
            if let Some(m) = x.avec {
                t[m as usize].push(k as u16);
            }
        }
        t
    });
    t.get(m as usize).map_or(&[], |v| v)
}

/// Ceux d'une roche : ceux qui la font, puis les rares que rien d'autre ne situe (silicates communs sans lieu connu).
pub fn de_la_roche(r: Roche) -> &'static [u16] {
    static T: OnceLock<Vec<Vec<u16>>> = OnceLock::new();
    let t = T.get_or_init(|| {
        let mut t: Vec<Vec<u16>> = ROCHES.iter().map(|x| x.1.iter().filter_map(|m| rang(m)).map(|k| k as u16).collect()).collect();
        let deja: std::collections::HashSet<u16> = t.iter().flatten().copied().collect();
        for (k, m) in tous().iter().enumerate().filter(|(k, m)| m.lieux.is_empty() && m.avec.is_none() && !deja.contains(&(*k as u16))) {
            let r = match m.classe {
                "silicate" => [0, 1, 4][k % 3],
                "carbonate" | "organique" => 2,
                "halogénure" | "sulfate" | "borate" => 5,
                "oxyde" => [1, 4][k % 2],
                _ => 3,
            };
            t[r].push(k as u16);
        }
        t
    });
    &t[r as usize]
}

/// La roche d'une pile du terrain (`milieu::PILES`).
pub fn de_la_pile(p: super::milieu::Pile) -> Roche {
    use super::milieu::*;
    match p {
        GRANITES | DIORITES | RHYOLITES => Roche::Granite,
        BASALTES | ANDESITES | GABBROS | FOND_MARIN => Roche::Basalte,
        CARBONATES | MIXTE => Roche::Calcaire,
        GNEISS => Roche::Schiste,
        EVAPORITES => Roche::Sel,
        _ => Roche::Gres,
    }
}

/// La roche d'un bloc de roche ; None : ce n'en est pas une.
pub fn du_bloc(b: crate::blocks::B) -> Option<Roche> {
    use super::milieu::Matiere as M;
    static T: OnceLock<HashMap<crate::blocks::B, Roche>> = OnceLock::new();
    T.get_or_init(|| {
        let l: [(Roche, &[M]); 6] = [
            (Roche::Granite, &[M::Granite, M::GraniteRose, M::Diorite]),
            (Roche::Basalte, &[M::Basalte, M::Tuf, M::Andesite]),
            (Roche::Calcaire, &[M::Calcaire, M::CalcaireJaune]),
            (Roche::Gres, &[M::GresCreme, M::GresRouge, M::Molasse]),
            (Roche::Schiste, &[M::Gneiss, M::ArdoiseNoire, M::ArdoiseBleue, M::Marbre]),
            (Roche::Sel, &[M::SelGemme, M::Gypse]),
        ];
        l.iter().flat_map(|(r, m)| m.iter().map(|m| (super::contrees::bloc(*m), *r))).collect()
    })
    .get(&b)
    .copied()
}

/// La matiere dont ce bloc est le minerai.
pub fn minerai(b: crate::blocks::B) -> Option<u8> {
    (0..gisements::COMBIEN as u8).find(|m| gisements::matiere(*m).bloc == b)
}

/// Les roches a cristaux, et la couleur de leurs cristaux.
pub const CRISTAUX: [(crate::blocks::B, u32); 8] = [
    (ap::CRISTAUX_BLANCS, 0xECECE8),
    (ap::CRISTAUX_JAUNES, 0xE0B43C),
    (ap::CRISTAUX_ROUGES, 0xC04040),
    (ap::CRISTAUX_VERTS, 0x3EA45C),
    (ap::CRISTAUX_BLEUS, 0x3A6CC8),
    (ap::CRISTAUX_VIOLETS, 0xA05AB8),
    (ap::CRISTAUX_SOMBRES, 0x34302E),
    (ap::CRISTAUX_METALLIQUES, 0x9AA0A8),
];

/// La roche a cristaux ou ce mineral se voit : celle dont la couleur est la plus proche.
pub fn cristaux(m: &Mineral) -> crate::blocks::B {
    if matches!(m.classe, "sulfure" | "sulfosel") {
        return ap::CRISTAUX_METALLIQUES;
    }
    let voies = |c: u32| [16, 8, 0].map(|s| (c >> s & 255) as i32);
    let a = voies(m.couleur);
    CRISTAUX[..7].iter().min_by_key(|c| voies(c.1).iter().zip(a).map(|(x, y)| (x - y).pow(2)).sum::<i32>()).unwrap().0
}

/// Le mineral de la poche d'un cube de 16 : une poche n'en a qu'un.
pub fn poche([x, y, z]: [i32; 3], r: Roche) -> u16 {
    let c = [x >> 4, y >> 4, z >> 4];
    let (lat, lon) = globe::latlon_de(c[0] as f64 * 16.0 + 8.0, c[2] as f64 * 16.0 + 8.0);
    ici(lat, lon, r, None, true, crate::util::hash(c[0], c[1], c[2], 0x4D1))
}

/// Le mineral d'une case de la roche `r`, a (lat, lon) : toujours le meme pour le meme `sel`. `riche` : c'est une roche a
/// cristaux, ou les raretes du lieu sortent plus souvent.
pub fn ici(lat: f64, lon: f64, r: Roche, minerai: Option<u8>, riche: bool, sel: u32) -> u16 {
    let (a, b, c) = (sel % 1000, (sel / 1000) as usize, (sel >> 7) as usize);
    let lieu = decouvertes(lat, lon, AUTOUR);
    if let Some((_, l)) = lieu.get(b % lieu.len().max(1)).filter(|_| a < if riche { 700 } else { 400 }) {
        let v = du_lieu(*l);
        return v[c % v.len()];
    }
    let matiere = minerai.or_else(|| {
        let p = gisements::province(lat, lon);
        (!p.is_empty() && a % 100 < 60).then(|| p[b % p.len()].0)
    });
    if let Some(v) = matiere.map(de_la_matiere).filter(|v| !v.is_empty()) {
        return v[c % v.len()];
    }
    // Les premiers de la liste sont de loin les plus courants.
    let v = de_la_roche(r);
    let f = c % 10_000;
    v[(f * f / 10_000 * v.len() / 10_000).min(v.len() - 1)]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_mineraux_se_lisent() {
        assert!(tous().len() > 5_500, "{}", tous().len());
        let m = |s: &str| &tous()[rang(s).unwrap_or_else(|| panic!("{s}"))];
        assert_eq!(m("malachite").elements(), [29, 6, 8, 1]);
        assert_eq!(m("quartz").elements(), [14, 8]);
        for m in tous() {
            // Un « ? » : Wikidata n'a pas sa formule.
            assert!(m.formule == "?" || !m.elements().is_empty(), "{}", m.mot);
            assert!((m.systeme as usize) < SYSTEMES.len() && m.avec.is_none_or(|a| (a as usize) < gisements::COMBIEN));
            assert!(m.lieux.iter().all(|l| (*l as usize) < lieux().len()));
        }
        for (r, v) in ROCHES {
            for s in v {
                assert!(rang(s).is_some(), "{r:?} : {s}");
            }
        }
    }

    /// Aucun mineral n'est introuvable : chacun a un lieu, une matiere qui a des gisements, ou une roche.
    #[test]
    fn chaque_mineral_se_trouve() {
        let mut vus = vec![false; tous().len()];
        (0..lieux().len()).flat_map(|l| du_lieu(l as u16)).for_each(|k| vus[*k as usize] = true);
        let avec: std::collections::HashSet<u8> = gisements::tous().iter().flat_map(|g| g.matieres().to_vec()).collect();
        avec.iter().flat_map(|m| de_la_matiere(*m)).for_each(|k| vus[*k as usize] = true);
        ROCHES.iter().flat_map(|r| de_la_roche(r.0)).for_each(|k| vus[*k as usize] = true);
        let non: Vec<_> = tous().iter().zip(&vus).filter(|x| !x.1).map(|x| x.0.mot).collect();
        assert!(non.is_empty(), "{} introuvables : {non:?}", non.len());
    }

    /// Pres de Franklin (New Jersey), la roche donne la franklinite ; au milieu de rien, du quartz et du feldspath.
    #[test]
    fn on_trouve_les_raretes_chez_elles() {
        let f = &tous()[rang("franklinite").unwrap()];
        let l = &lieux()[f.lieux[0] as usize];
        let trouve = |lat: f64, lon: f64, mot: &str| (0..4_000u32).filter(|k| tous()[ici(lat, lon, Roche::Granite, None, true, crate::util::hash(*k as i32, 1, 2, 3)) as usize].mot == mot).count();
        assert!(trouve(l.lat, l.lon, "franklinite") > 5);
        assert_eq!(trouve(47.0, 2.0, "franklinite"), 0);
        assert!(trouve(-30.0, -130.0, "quartz") > 300);
    }
}

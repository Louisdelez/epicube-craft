//! Les gisements connus de la Terre (docs/plan-terre/08-richesses-et-vie.md) : ou sont le petrole, le gaz, le charbon,
//! les metaux, les terres rares, les sels et les pierres fines, et quelle forme chacun a sous terre.
//!
//! `donnees/gisements.bin` : pour chacun sa place (deux metres pres), son corps, sa taille et ses matieres ;
//! `donnees/gisements.txt` : le nom des plus grands. Fait par `atelier-epicube/richesses/gisements.py`.
use super::globe;
use crate::apport as ap;
use crate::blocks::{self as b, B};
use crate::util::hash;
use glam::DVec3;
use std::sync::OnceLock;

/// La forme d'un gisement sous terre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Corps {
    /// Une lame dressee, mince et longue.
    Filon,
    /// Un cylindre de roche piquetee de metal.
    Porphyre,
    /// Des lits, qui suivent le sol.
    Couche,
    /// Des grains dans le sable et le gravier.
    Placer,
    /// Une croute de sol lave par les pluies.
    Nappe,
    /// Une cheminee de volcan, venue du manteau.
    Pipe,
    /// Le fond d'un lac sale.
    Salar,
    /// Une lentille massive.
    Amas,
    /// Un champ de petrole ou de gaz.
    Poche,
}
use Corps::*;
const CORPS: [Corps; 9] = [Filon, Porphyre, Couche, Placer, Nappe, Pipe, Salar, Amas, Poche];

/// Une matiere : son nom et son bloc. L'ordre est celui du fichier.
pub struct Matiere {
    pub nom: &'static str,
    pub bloc: B,
}
const fn mat(nom: &'static str, bloc: B) -> Matiere {
    Matiere { nom, bloc }
}
pub static MATIERES: [Matiere; 54] = [
    mat("Fer", b::IRON_ORE),
    mat("Charbon", b::COAL_ORE),
    mat("Cuivre", b::COPPER_ORE),
    mat("Or", b::GOLD_ORE),
    mat("Diamant", b::DIAMOND_ORE),
    mat("Lapis", b::GUNJO_ORE),
    mat("Argent", ap::MINERAI_ARGENT),
    mat("Étain", ap::MINERAI_ETAIN),
    mat("Plomb", ap::MINERAI_PLOMB),
    mat("Zinc", ap::MINERAI_ZINC),
    mat("Nickel", ap::MINERAI_NICKEL),
    mat("Cobalt", ap::MINERAI_COBALT),
    mat("Chrome", ap::MINERAI_CHROME),
    mat("Platine", ap::MINERAI_PLATINE),
    mat("Titane", ap::MINERAI_TITANE),
    mat("Tungstène", ap::MINERAI_TUNGSTENE),
    mat("Molybdène", ap::MINERAI_MOLYBDENE),
    mat("Manganèse", ap::MINERAI_MANGANESE),
    mat("Vanadium", ap::MINERAI_VANADIUM),
    mat("Niobium", ap::MINERAI_NIOBIUM),
    mat("Tantale", ap::MINERAI_TANTALE),
    mat("Antimoine", ap::MINERAI_ANTIMOINE),
    mat("Lithium", ap::MINERAI_LITHIUM),
    mat("Uranium", ap::MINERAI_URANIUM),
    mat("Terres rares", ap::MINERAI_TERRES_RARES),
    mat("Bauxite", ap::BAUXITE),
    mat("Phosphate", ap::COUCHE_PHOSPHATE),
    mat("Potasse", ap::COUCHE_POTASSE),
    mat("Soufre", ap::MINERAI_SOUFRE),
    mat("Graphite", ap::MINERAI_GRAPHITE),
    mat("Spath fluor", ap::MINERAI_SPATH_FLUOR),
    mat("Barytine", ap::MINERAI_BARYTINE),
    mat("Magnésite", ap::MINERAI_MAGNESITE),
    mat("Mica", ap::MINERAI_MICA),
    mat("Talc", ap::COUCHE_TALC),
    mat("Kaolin", ap::COUCHE_KAOLIN),
    mat("Amiante", ap::MINERAI_AMIANTE),
    mat("Zircon", ap::MINERAI_ZIRCON),
    mat("Béryl", ap::MINERAI_BERYL),
    mat("Cinabre", ap::MINERAI_CINABRE),
    mat("Émeraude", ap::GANGUE_EMERAUDE),
    mat("Rubis", ap::GANGUE_RUBIS),
    mat("Saphir", ap::GANGUE_SAPHIR),
    mat("Opale", ap::GANGUE_OPALE),
    mat("Jade", ap::GANGUE_JADE),
    mat("Améthyste", ap::GANGUE_AMETHYSTE),
    mat("Topaze", ap::GANGUE_TOPAZE),
    mat("Grenat", ap::GANGUE_GRENAT),
    mat("Turquoise", ap::MINERAI_TURQUOISE),
    mat("Borax", ap::MINERAI_BORAX),
    mat("Sel", ap::SEL_GEMME),
    mat("Gypse", ap::GYPSE),
    mat("Asphalte", ap::ROCHE_ASPHALTE),
    mat("Sable bitumineux", ap::SABLE_BITUMINEUX),
];
/// Celles qui suivent dans le fichier.
pub static ENERGIES: [Matiere; 4] = [mat("Schiste bitumineux", ap::SCHISTE_BITUMINEUX), mat("Pétrole", ap::GRES_PETROLIFERE), mat("Gaz naturel", ap::GRES_GAZIER), mat("Hydrate de méthane", ap::HYDRATE_DE_METHANE)];

pub const FER: u8 = 0;
pub const CHARBON: u8 = 1;
pub const OR: u8 = 3;
pub const DIAMANT: u8 = 4;
pub const BAUXITE: u8 = 25;
pub const POTASSE: u8 = 27;
pub const BORAX: u8 = 49;
pub const SEL: u8 = 50;
pub const HYDRATE: u8 = 57;
pub const PETROLE: u8 = 55;
pub const GAZ: u8 = 56;
pub const COMBIEN: usize = 58;

pub fn matiere(m: u8) -> &'static Matiere {
    MATIERES.get(m as usize).unwrap_or_else(|| &ENERGIES[(m as usize - MATIERES.len()).min(3)])
}

/// Ceux dont le bloc a une version de roche sombre (meta 1).
pub fn du_jeu(m: u8) -> bool {
    m < 6
}

#[derive(Clone, Debug)]
pub struct Gisement {
    pub lat: f64,
    pub lon: f64,
    pub corps: Corps,
    /// De 0, un indice, a 3, un geant ; 4 : un morceau de grand bassin.
    pub taille: u8,
    n: u8,
    m: [u8; 6],
    pub nom: Option<&'static str>,
    d: DVec3,
}

impl Gisement {
    pub fn matieres(&self) -> &[u8] {
        &self.m[..self.n as usize]
    }
    /// Jusqu'ou il s'etend, en metres.
    pub fn rayon(&self) -> f64 {
        let t = self.taille.min(4) as usize;
        match self.corps {
            Filon => [70.0, 200.0, 420.0, 800.0, 800.0][t],
            Porphyre => [120.0, 250.0, 450.0, 800.0, 800.0][t],
            Couche => [200.0, 700.0, 2_200.0, 6_000.0, 14_000.0][t],
            Placer => [80.0, 250.0, 700.0, 1_800.0, 1_800.0][t],
            Nappe => [150.0, 400.0, 1_200.0, 3_500.0, 3_500.0][t],
            Pipe => [50.0, 90.0, 170.0, 280.0, 280.0][t],
            Salar => [250.0, 1_200.0, 5_000.0, 14_000.0, 14_000.0][t],
            Amas => [25.0, 60.0, 130.0, 240.0, 240.0][t],
            Poche => [700.0, 1_500.0, 4_000.0, 10_000.0, 10_000.0][t],
        }
    }
    /// Sous quelle profondeur il n'y a plus rien de lui.
    pub fn profond(&self) -> i32 {
        let t = self.taille.min(3) as usize;
        match self.corps {
            Filon => [60, 180, 450, 900][t],
            Porphyre => [120, 300, 600, 900][t],
            Couche => 520,
            Placer | Nappe | Salar => 24,
            Pipe => [150, 300, 600, 900][t],
            Amas => 260,
            Poche => 3_900,
        }
    }
}

struct Table {
    /// Du nord au sud, degre carre par degre carre.
    g: Vec<Gisement>,
    /// Ou commence chaque degre carre.
    cases: Vec<u32>,
}

/// Le plus grand rayon.
const PORTEE: f64 = 14_000.0;

fn case(lat: f64, lon: f64) -> usize {
    let l = ((90.0 - lat).floor() as i64).clamp(0, 179) as usize;
    l * 360 + (lon + 180.0).floor().rem_euclid(360.0) as usize
}

fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        const F: &[u8] = include_bytes!("../../donnees/gisements.bin");
        let brut = miniz_oxide::inflate::decompress_to_vec(&F[12..]).unwrap_or_default();
        let trois = |i: usize| u32::from_le_bytes([brut[i], brut[i + 1], brut[i + 2], 0]) as f64 / 46_603.0;
        let (mut g, mut i) = (Vec::new(), 0);
        while i + 8 <= brut.len() {
            let n = brut[i + 7].min(6);
            let mut m = [0; 6];
            m[..n as usize].copy_from_slice(&brut[i + 8..i + 8 + n as usize]);
            let (lat, lon) = (trois(i) - 90.0, trois(i + 3) - 180.0);
            g.push(Gisement { lat, lon, d: globe::direction_latlon(lat, lon), corps: CORPS[(brut[i + 6] & 15).min(8) as usize], taille: brut[i + 6] >> 4, n, m, nom: None });
            i += 8 + brut[i + 7] as usize;
        }
        for l in include_str!("../../donnees/gisements.txt").lines() {
            if let Some((k, n)) = l.split_once(';') {
                if let Some(x) = k.parse().ok().and_then(|k: usize| g.get_mut(k)) {
                    x.nom = Some(n);
                }
            }
        }
        g.sort_by_key(|x| case(x.lat, x.lon));
        let mut cases = vec![0u32; 180 * 360 + 1];
        g.iter().for_each(|x| cases[case(x.lat, x.lon) + 1] += 1);
        for k in 1..cases.len() {
            cases[k] += cases[k - 1];
        }
        Table { g, cases }
    })
}

/// Tous les gisements.
pub fn tous() -> &'static [Gisement] {
    &table().g
}

/// Ceux dont le centre est a moins de `rayon` metres, avec leur distance.
pub fn autour(lat: f64, lon: f64, rayon: f64) -> Vec<(f64, &'static Gisement)> {
    let t = table();
    let d = globe::direction_latlon(lat, lon);
    let dl = rayon / 110_000.0;
    let mut v = Vec::new();
    for l in ((90.0 - lat - dl).floor() as i64).max(0)..=((90.0 - lat + dl).floor() as i64).min(179) {
        // Vers les poles, un degre de longitude raccourcit.
        let haut = (90.0 - l as f64).abs().max((89.0 - l as f64).abs());
        let dc = dl / haut.min(89.5).to_radians().cos().max(0.01);
        let (a, z) = if dc >= 179.0 { (0, 359) } else { ((lon + 180.0 - dc).floor() as i64, (lon + 180.0 + dc).floor() as i64) };
        for c in a..=z.min(a + 359) {
            let k = l as usize * 360 + c.rem_euclid(360) as usize;
            for g in &t.g[t.cases[k] as usize..t.cases[k + 1] as usize] {
                let r = (g.d - d).length() * globe::RAYON;
                if r <= rayon {
                    v.push((r, g));
                }
            }
        }
    }
    v
}

/// Le gisement connu le plus proche, a trente kilometres au plus ; un grand bassin ne compte que si l'on est dessus.
pub fn proche(lat: f64, lon: f64) -> Option<(f64, &'static Gisement)> {
    let score = |x: &(f64, &Gisement)| if x.0 <= x.1.rayon() { x.0 / x.1.rayon() * 1000.0 + if x.1.taille == 4 { 1500.0 } else { 0.0 } } else if x.1.taille == 4 { f64::MAX } else { 1000.0 + x.0 };
    autour(lat, lon, 30_000.0).into_iter().filter(|x| score(x) < f64::MAX).min_by(|a, b| score(a).total_cmp(&score(b)))
}

impl Gisement {
    /// A lire : « Ghawar : pétrole, gaz naturel ».
    pub fn ecrit(&self) -> String {
        let m: Vec<String> = self.matieres().iter().map(|m| matiere(*m).nom.to_lowercase()).collect();
        match self.nom {
            Some(n) => format!("{n} : {}", m.join(", ")),
            None if self.taille == 4 => format!("bassin : {}", m.join(", ")),
            None => m.join(", "),
        }
    }
}

/// Un gisement vu d'un carre : sa place sur le plan qui le touche, l'est et le nord.
pub struct Local {
    pub g: &'static Gisement,
    centre: DVec3,
    est: DVec3,
    nord: DVec3,
    sel: u32,
}

impl Local {
    pub fn new(g: &'static Gisement) -> Local {
        let centre = g.d;
        let est = DVec3::Z.cross(centre).normalize_or(DVec3::X);
        Local { g, centre, est, nord: centre.cross(est), sel: hash((g.lat * 1e4) as i32, g.corps as i32, (g.lon * 1e4) as i32, 0x6715) }
    }
    /// A-t-il quelque chose entre ces deux profondeurs ?
    pub fn touche(&self, de: i32, a: i32) -> bool {
        de <= self.g.profond() && (self.g.corps != Poche || de <= 60 || a >= 880)
    }
    /// Combien une direction est a l'est et au nord de lui, en metres.
    pub fn ecart(&self, d: DVec3) -> [f64; 2] {
        let v = (d - self.centre) * globe::RAYON;
        [v.dot(self.est), v.dot(self.nord)]
    }
}

/// Ceux qui touchent un carre de seize blocs autour de (lat, lon).
pub fn du_carre(lat: f64, lon: f64) -> Vec<Local> {
    autour(lat, lon, PORTEE + 20.0).into_iter().filter(|(d, g)| *d <= g.rayon() + 20.0).map(|(_, g)| Local::new(g)).collect()
}

/// La richesse d'une province : pour chaque matiere connue a moins de soixante kilometres, de 0 a 1.
pub fn province(lat: f64, lon: f64) -> Vec<(u8, f32)> {
    let mut t = [0f32; COMBIEN];
    for (d, g) in autour(lat, lon, 60_000.0) {
        let pres = (1.0 - d / 60_000.0) as f32;
        let force = [0.06, 0.15, 0.4, 0.9, 0.0][g.taille.min(4) as usize] * pres * pres;
        for (k, m) in g.matieres().iter().enumerate() {
            t[*m as usize] += force / (1 + k) as f32;
        }
    }
    t.iter().enumerate().filter(|(m, r)| **r > 0.01 && *m < SEL as usize && !matches!(*m as u8, BAUXITE | POTASSE | BORAX)).map(|(m, r)| (m as u8, 1.0 - (-r).exp())).collect()
}

/// Comment un lit est fait : de quelle a quelle profondeur il ondule, son epaisseur, sa part de minerai, combien de lits.
fn lit(m: u8) -> (f32, f32, f32, f32, i32) {
    match m {
        CHARBON => (6.0, 90.0, 4.0, 0.92, 3),
        FER => (4.0, 60.0, 14.0, 0.6, 2),
        17 => (3.0, 40.0, 4.0, 0.6, 1),
        26 => (4.0, 30.0, 4.0, 0.85, 1),
        POTASSE => (170.0, 420.0, 5.0, 0.85, 2),
        SEL => (90.0, 330.0, 24.0, 1.0, 1),
        28 => (30.0, 160.0, 6.0, 0.5, 1),
        51 => (4.0, 40.0, 7.0, 0.95, 1),
        49 => (10.0, 60.0, 5.0, 0.6, 2),
        52 => (3.0, 24.0, 4.0, 0.7, 1),
        53 => (6.0, 60.0, 16.0, 0.95, 1),
        54 => (6.0, 70.0, 12.0, 0.95, 1),
        34 | 35 | 32 => (4.0, 40.0, 5.0, 0.6, 1),
        40..=47 => (4.0, 26.0, 2.0, 0.05, 1),
        13 | 12 => (10.0, 160.0, 2.0, 0.6, 2),
        OR => (30.0, 380.0, 2.0, 0.22, 2),
        HYDRATE => (12.0, 90.0, 5.0, 0.4, 2),
        _ => (10.0, 140.0, 4.0, 0.22, 2),
    }
}

/// Un bruit entre 0 et 1, dans l'espace : rien n'y change aux coutures du monde plat.
pub fn onde(p: [f64; 3], sel: u32) -> f32 {
    let c = p.map(f64::floor);
    let f = [0, 1, 2].map(|k| {
        let t = (p[k] - c[k]) as f32;
        t * t * (3.0 - 2.0 * t)
    });
    let i = c.map(|v| v as i64 as i32);
    (0..8).fold(0.0, |s, k| {
        let o = [k & 1, k >> 1 & 1, k >> 2];
        let w: f32 = (0..3).map(|j| if o[j] == 1 { f[j] } else { 1.0 - f[j] }).product();
        s + w * (hash(i[0] + o[0] as i32, i[1] + o[1] as i32, i[2] + o[2] as i32, sel) >> 8) as f32 / (1u32 << 24) as f32
    })
}

/// Une colonne de blocs, telle qu'un gisement la voit.
pub struct Place {
    /// Le point du globe au niveau de la mer, en metres depuis le centre de la Terre.
    pub p: DVec3,
    /// La colonne du monde plat.
    pub x: i32,
    pub z: i32,
    /// L'est et le nord depuis le gisement, en metres.
    pub e: [f64; 2],
}

/// Ce qu'un gisement met de `de` a `a` metres sous le sol d'une colonne (`a` compris) : `poser(profondeur, matiere)`.
/// `sol` : l'altitude du sol. `meuble` : combien de metres de sable, de terre ou de gravier couvrent la roche.
pub fn colonne(l: &Local, c: &Place, sol: i32, meuble: i32, (de, a): (i32, i32), poser: &mut dyn FnMut(i32, u8)) {
    let g = l.g;
    let (r, rayon) = ((c.e[0] * c.e[0] + c.e[1] * c.e[1]).sqrt(), g.rayon());
    if r > rayon || de > g.profond() {
        return;
    }
    let a = a.min(g.profond());
    let sel = l.sel;
    // De 0, au bord, a 1.
    let coeur = (1.0 - r / rayon) as f32;
    let tir = |s: i32, k: u32| (hash(c.x, sol - s, c.z, sel ^ k) >> 8) as f32 / (1u32 << 24) as f32;
    // Quelle matiere : la premiere le plus souvent, les autres par nids de six metres.
    let m = g.matieres();
    let choix = |s: i32| {
        if m.len() == 1 {
            return m[0];
        }
        let h = (hash((c.x + 2).div_euclid(6), (sol - s).div_euclid(6), (c.z + 3).div_euclid(6), sel ^ 0x51) >> 4) % 1000;
        if h < 520 { m[0] } else { m[1 + (h as usize - 520) * (m.len() - 1) / 480] }
    };
    let angle = (sel % 6283) as f64 / 1000.0;
    let (cos, sin) = (angle.cos(), angle.sin());
    // Le long du filon, et en travers.
    let (long, travers) = (c.e[0] * cos + c.e[1] * sin, c.e[1] * cos - c.e[0] * sin);
    match g.corps {
        Filon => {
            let large = [2.0, 3.0, 4.5, 6.0][g.taille.min(3) as usize];
            // Meme dans son filon, une pierre fine est rare.
            let plein = if matches!(m[0], DIAMANT | 40..=48) { 0.06 } else { 0.42 };
            // Une, deux ou trois lames paralleles, qui penchent.
            let pente = 0.15 + (sel >> 13 & 255) as f64 / 255.0 * 0.6;
            let ecarts: &[f64] = [&[0.0][..], &[0.0, 24.0], &[-31.0, 0.0, 22.0], &[-64.0, -27.0, 0.0, 35.0, 71.0]][g.taille.min(3) as usize];
            let vague = onde([long / 37.0, sel as f64 % 97.0, 0.5], sel) as f64 * 14.0;
            for (k, x0) in ecarts.iter().enumerate() {
                for s in de.max(1)..=a {
                    let d = (travers - x0 - vague + s as f64 * pente).abs() as f32;
                    if d > large {
                        continue;
                    }
                    // Le filon s'amincit et se gonfle.
                    let e = large * (onde([long / 23.0, s as f64 / 23.0, k as f64 * 7.5], sel ^ 2) * 1.5 - 0.25) * (coeur * 4.0).min(1.0) * (1.2 - s as f32 / g.profond() as f32).min(1.0);
                    if d * 2.0 < e && s > meuble && tir(s, 3) < plein {
                        poser(s, choix(s));
                    }
                }
            }
        }
        Porphyre => {
            let part = 0.03 + 0.05 * coeur;
            for s in de.max(meuble + 3)..=a {
                // De minces veines en reseau, et des grains epars.
                let q = [c.e[0] / 13.0, s as f64 / 13.0, c.e[1] / 13.0];
                let veine = (onde(q, sel) - 0.5).abs() < 0.022;
                if tir(s, 4) < if veine { 0.4 } else { part * 0.35 } {
                    poser(s, choix(s));
                }
            }
        }
        Couche => {
            for (k, m) in m.iter().enumerate().take(3) {
                let (p0, p1, epais, part, lits) = lit(*m);
                let part = if k == 0 { part } else { part * 0.6 };
                // La profondeur ne depend que de la matiere et du lieu : les morceaux d'un bassin se rejoignent.
                let q = (c.p / 5_200.0).to_array();
                let creux = (onde(q, 0x900 + *m as u32) * 1.7 - 0.35).clamp(0.0, 1.0);
                let ride = (onde((c.p / 170.0).to_array(), 0x940) - 0.5) * 9.0;
                for n in 0..lits {
                    let h = (p0 + (p1 - p0) * creux + ride + n as f32 * (epais * 2.0 + 11.0)).max(2.0);
                    let e = epais * (onde((c.p / 410.0).to_array(), 0x980 + *m as u32 * 4 + n as u32) * 1.5 + 0.1) * (coeur * 12.0).min(1.0);
                    if e < 0.8 {
                        continue;
                    }
                    for s in de.max(h as i32).max(meuble + 1)..=a.min((h + e) as i32) {
                        if tir(s, 5 + n as u32) < part {
                            poser(s, *m);
                        }
                    }
                }
            }
        }
        Placer => {
            // Des poches de grains, dans le sol et juste au-dessus de la roche.
            let nid = onde((c.p / 19.0).to_array(), sel);
            if nid < 0.52 {
                return;
            }
            let part = if m[0] == OR || m[0] >= 40 || m[0] == DIAMANT { 0.05 } else { 0.35 } * (nid - 0.4) * 3.0;
            for s in de.max(2)..=a.min(meuble.max(5) + 2) {
                if tir(s, 6) < part {
                    poser(s, choix(s));
                }
            }
        }
        Nappe => {
            let e = 13.0 * (onde((c.p / 46.0).to_array(), sel) * 1.6 - 0.45) * (coeur * 5.0).min(1.0);
            for s in de.max(2)..=a.min(2 + e as i32) {
                if tir(s, 7) < 0.8 {
                    poser(s, choix(s));
                }
            }
        }
        Pipe => {
            for s in de.max(meuble + 1)..=a {
                // Un entonnoir, qui se serre vers le bas.
                let large = rayon * (1.0 - 0.75 * s as f64 / g.profond() as f64) * (0.85 + 0.3 * onde([angle.cos() * 3.0, s as f64 / 40.0, (c.e[0].atan2(c.e[1])) * 1.4], sel) as f64);
                if r < large {
                    poser(s, if tir(s, 8) < 0.005 { choix(s) } else { KIMBERLITE });
                }
            }
        }
        Salar => {
            let plaque = onde((c.p / 31.0).to_array(), sel);
            for s in de.max(2)..=a.min(2 + (plaque * 9.0) as i32) {
                if tir(s, 9) < if s < 3 { 0.25 } else { 0.7 } {
                    poser(s, choix(s));
                }
            }
        }
        Amas => {
            // Une lentille penchee, entre quinze et cent vingt metres sous le sol.
            let h = 8.0 + rayon * 0.35 + (sel >> 9 & 63) as f64;
            for s in de.max(meuble + 1)..=a {
                let v = (s as f64 - h - long * 0.18) / (rayon * 0.38);
                let q = (long / rayon).powi(2) + (travers / (rayon * 0.6)).powi(2) + v * v;
                let bord = 0.55 + 0.75 * onde([c.e[0] / 11.0, s as f64 / 11.0, c.e[1] / 11.0], sel) as f64;
                if q < bord && tir(s, 10) < if m[0] == FER { 0.8 } else { 0.42 } {
                    poser(s, choix(s));
                }
            }
        }
        Poche => {
            // Le reservoir, sous son dome de roche ; et ce qui en monte jusqu'au sol, qu'un derrick peut boire.
            let toit = 900.0 + (sel % 2_000) as f64 + 160.0 * (r / rayon).powi(2);
            let e = 26.0 * (1.0 - (r / rayon).powi(2)) + 2.0;
            for s in de.max(toit as i32)..=a.min((toit + e) as i32) {
                // Le gaz est au-dessus de l'huile.
                let gaz = m.contains(&GAZ) && (s as f64) < toit + e * if m[0] == GAZ { 0.8 } else { 0.25 };
                if tir(s, 11) < 0.75 {
                    poser(s, if gaz { GAZ } else { m[0] });
                }
            }
            if let Some((x, z, h)) = poche(c.x.div_euclid(MAILLE), c.z.div_euclid(MAILLE)) {
                let d2 = (c.x - x).pow(2) + (c.z - z).pow(2);
                let y = meuble.max(3) + 3 + (h >> 24) as i32 % 3;
                for s in de.max(meuble + 1)..=a.min(y + 3) {
                    if d2 + (s - y).pow(2) * 2 <= 13 {
                        poser(s, if m[0] == GAZ { GAZ } else { SUINTE });
                    }
                }
            }
        }
    }
}

/// Les poches sous le sol d'un champ de petrole : une place tous les soixante-douze blocs.
const MAILLE: i32 = 72;
/// La poche de cette place, s'il y en a une : son milieu, et de quoi tirer le reste.
fn poche(i: i32, j: i32) -> Option<(i32, i32, u32)> {
    let h = hash(i, 0x5e, j, 0x5e3b);
    (h % 100 < 34).then(|| (i * MAILLE + 12 + (h >> 8) as i32 % 48, j * MAILLE + 12 + (h >> 16) as i32 % 48, h))
}

/// Les sources de petrole et les lacs de bitume que l'on connait le mieux : ou, sur combien de metres, combien de bouches pour cent places de
/// vingt-quatre metres, et si tout le sol y est de bitume.
const SOURCES: [(f64, f64, f64, u32, bool); 8] = [
    // La Brea, McKittrick et Carpinteria, en Californie.
    (34.0628, -118.356, 130.0, 30, false),
    (35.2964, -119.6261, 400.0, 12, false),
    (34.3919, -119.5212, 90.0, 25, false),
    // Le Pitch Lake de la Trinite et le lac de Guanoco, au Venezuela : quarante et quatre cent quarante hectares.
    (10.2325, -61.6281, 357.0, 10, true),
    (10.1967, -62.8706, 1190.0, 4, true),
    // Binagadi, pres de Bakou ; Oil Creek, en Pennsylvanie, ou fut fore le premier puits ; Korna, en Slovaquie.
    (40.4678, 49.8011, 70.0, 30, false),
    (41.6109, -79.6577, 30.0, 20, false),
    (49.4136, 18.5414, 8.0, 0, false),
];

/// Une bouche par ou le petrole sort de terre, dans sa croute de bitume ; ou un lac de bitume.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bouche {
    pub x: i32,
    pub z: i32,
    /// Jusqu'ou va le bitume (blocs).
    large: i32,
    lac: bool,
}
impl Bouche {
    /// Ce qu'elle met sous le sol de cette colonne : sur combien de metres, et si c'est du petrole qui suinte.
    pub fn sous(&self, x: i32, z: i32) -> Option<(i32, bool)> {
        let d2 = ((x - self.x) as i64).pow(2) + ((z - self.z) as i64).pow(2);
        if !self.lac && d2 <= 2 {
            return Some((12, true));
        }
        let h = hash(x, 0x62, z, 0x5e3b) as i64;
        let bord = self.large as i64 * self.large as i64;
        // La rive est dechiquetee ; un lac se creuse vers le milieu.
        if self.lac {
            let reste = bord - d2 - h % (self.large as i64 * 6);
            (reste > 0).then(|| ((3 + reste * 70 / bord) as i32, false))
        } else {
            (d2 < bord - h % bord * 2 / 3).then(|| (1 + (h >> 20 & 1) as i32, false))
        }
    }
}

/// Celles qui touchent ce carre de seize blocs : les sources connues, et, dans un champ de petrole sur trois, une poche sur cent qui fuit
/// jusqu'au sol.
pub fn bouches(locaux: &[Local], cx: i32, cz: i32) -> Vec<Bouche> {
    const AUTOUR: i32 = 6;
    let (x0, z0) = (cx * 16, cz * 16);
    let touche = |b: &Bouche| b.x + b.large >= x0 && b.z + b.large >= z0 && b.x - b.large < x0 + 16 && b.z - b.large < z0 + 16;
    let places = |pas: i32| {
        let (a, b) = ((x0 - AUTOUR).div_euclid(pas), (z0 - AUTOUR).div_euclid(pas));
        let (c, d) = ((x0 + 15 + AUTOUR).div_euclid(pas), (z0 + 15 + AUTOUR).div_euclid(pas));
        (a..=c).flat_map(move |i| (b..=d).map(move |j| (i, j)))
    };
    let ou = |x: i32, z: i32| globe::direction(x as f64 + 0.5, z as f64 + 0.5);
    let bouche = |x: i32, z: i32, h: u32| Bouche { x, z, large: 3 + (h >> 27) as i32 % 3, lac: false };
    let mut v = Vec::new();
    for l in locaux.iter().filter(|l| l.g.corps == Poche && l.g.m[0] != GAZ && l.sel % 3 == 0) {
        for (i, j) in places(MAILLE).filter(|(i, j)| hash(*i, 0x5f, *j, l.sel) % 96 == 0) {
            if let Some((x, z, h)) = poche(i, j) {
                let e = l.ecart(ou(x, z));
                if e[0] * e[0] + e[1] * e[1] < l.g.rayon().powi(2) {
                    v.push(bouche(x, z, h));
                }
            }
        }
    }
    let ici = ou(x0 + 8, z0 + 8);
    for (k, (lat, lon, r, part, lac)) in SOURCES.into_iter().enumerate() {
        let la = globe::direction_latlon(lat, lon);
        if (la - ici).length() * globe::RAYON > r + 30.0 {
            continue;
        }
        let (x, z) = globe::colonne_de(lat, lon);
        let (x, z) = (x.floor() as i32, z.floor() as i32);
        v.push(if lac { Bouche { x, z, large: r as i32, lac } } else { bouche(x, z, 0) });
        for (i, j) in places(24) {
            let h = hash(i, 0x60 + k as i32, j, 0x5e3b);
            let (x, z) = (i * 24 + 4 + (h >> 8) as i32 % 16, j * 24 + 4 + (h >> 16) as i32 % 16);
            if h % 100 < part && (la - ou(x, z)).length() * globe::RAYON < r {
                v.push(bouche(x, z, h));
            }
        }
    }
    v.retain(touche);
    v
}

/// Deux matieres qui ne sont pas dans le fichier : la roche des cheminees a diamants, et le petrole qui suinte.
pub const KIMBERLITE: u8 = 200;
pub const SUINTE: u8 = 201;

/// Le bloc d'une matiere, `sombre` si la roche l'est.
pub fn bloc(m: u8, sombre: bool) -> (B, u8) {
    match m {
        KIMBERLITE => (crate::ishi::block(crate::ishi::PERIDOTITE), 0),
        SUINTE => (ap::SUINTEMENT, 0),
        _ => (matiere(m).bloc, (du_jeu(m) && sombre) as u8),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pres(lat: f64, lon: f64, km: f64, nom: &str) -> bool {
        autour(lat, lon, km * 1000.0).iter().any(|(_, g)| g.matieres().iter().any(|m| matiere(*m).nom == nom))
    }

    /// Les hauts lieux du sous-sol sont a leur place, et le milieu du Pacifique est vide.
    #[test]
    fn les_gisements_celebres_sont_la() {
        assert!(tous().len() > 80_000, "{}", tous().len());
        for (lat, lon, nom) in [
            (25.4, 49.6, "Pétrole"),
            (70.25, -148.6, "Pétrole"),
            (-20.2, -67.5, "Lithium"),
            (-24.27, -69.07, "Cuivre"),
            (5.53, -74.1, "Émeraude"),
            (41.8, 109.97, "Terres rares"),
            (-26.3, 27.7, "Or"),
            (62.53, 113.99, "Diamant"),
            (51.55, 7.2, "Charbon"),
            (32.88, -6.9, "Phosphate"),
            (25.9, 51.5, "Gaz naturel"),
            (57.0, -111.6, "Sable bitumineux"),
            (12.6, 102.1, "Saphir"),
            (69.35, 88.2, "Nickel"),
            (46.27, 7.03, "Sel"),
        ] {
            assert!(pres(lat, lon, 45.0, nom), "{nom} manque en {lat} {lon}");
        }
        assert!(autour(-30.0, -130.0, 60_000.0).is_empty() && province(-30.0, -130.0).is_empty());
        for g in tous() {
            assert!(!g.matieres().is_empty() && g.matieres().iter().all(|m| (*m as usize) < COMBIEN) && g.rayon() <= PORTEE);
        }
        assert_eq!(ENERGIES.len() + MATIERES.len(), COMBIEN);
        assert_eq!([matiere(SEL).nom, matiere(POTASSE).nom, matiere(PETROLE).nom, matiere(GAZ).nom, matiere(HYDRATE).nom, matiere(DIAMANT).nom], ["Sel", "Potasse", "Pétrole", "Gaz naturel", "Hydrate de méthane", "Diamant"]);
    }

    /// Le petrole sort de terre la ou on l'a toujours trouve, et par quelques bouches de certains champs ; deux carres voisins montrent la meme.
    #[test]
    fn le_petrole_sort_de_terre() {
        let sous = |x: i32, z: i32| {
            let (lat, lon) = globe::latlon_de((x >> 4) as f64 * 16.0 + 8.0, (z >> 4) as f64 * 16.0 + 8.0);
            bouches(&du_carre(lat, lon), x >> 4, z >> 4).iter().filter_map(|b| b.sous(x, z)).max_by_key(|x| (x.1, x.0))
        };
        for (lat, lon, _, _, lac) in SOURCES {
            let (x, z) = globe::colonne_de(lat, lon);
            let (x, z) = (x.floor() as i32, z.floor() as i32);
            assert_eq!(sous(x, z).map(|s| (s.1, s.0 > 60)), Some((!lac, lac)), "{lat} {lon}");
            let (mut noir, mut brut) = (0, 0);
            for (a, b) in (-40..=40).flat_map(|a| (-40..=40).map(move |b| (a, b))) {
                if let Some(s) = sous(x + a * 3, z + b * 3) {
                    (noir, brut) = (noir + 1, brut + s.1 as i32);
                }
            }
            println!("{lat} {lon} : {noir} colonnes noires sur {}, {brut} ou il suinte", 81 * 81);
            assert!(brut > 0 && (noir > 4000) == lac, "{lat} {lon} : {noir} {brut}");
        }
        // D'un champ a l'autre : deux sur trois ne laissent rien paraitre.
        let champs: Vec<&'static Gisement> = tous().iter().filter(|g| g.corps == Poche && g.taille >= 1 && g.m[0] != GAZ).step_by(121).take(45).collect();
        let (mut fuient, mut n) = (0, 0);
        for g in champs.iter().copied() {
            let (x, z) = globe::colonne_de(g.lat, g.lon);
            let (cx, cz) = (x as i32 >> 4, z as i32 >> 4);
            let l = [Local::new(g)];
            let carres = (-30..=30).flat_map(|i| (-30..=30).map(move |j| (cx + i, cz + j)));
            let la: usize = carres.map(|k| bouches(&l, k.0, k.1).iter().filter(|b| (b.x >> 4, b.z >> 4) == k).count()).sum();
            (fuient, n) = (fuient + (la > 0) as usize, n + la);
        }
        println!("{fuient} champs sur {} fuient autour de leur milieu, par {n} bouches", champs.len());
        assert!(fuient >= 2 && fuient * 2 < champs.len() && n < fuient * 6, "{fuient} {n}");
    }

    /// Chaque corps met vraiment de sa matiere sous terre, assez pres du sol pour qu'on le trouve.
    #[test]
    fn chaque_corps_porte_du_minerai() {
        for corps in CORPS {
            for taille in 0..4 {
                let vus: Vec<_> = tous().iter().filter(|g| g.corps == corps && g.taille == taille).step_by(37).take(6).collect();
                for g in vus {
                    let (l, mut n, mut haut) = (Local::new(g), 0, i32::MAX);
                    let (x0, z0) = globe::colonne_de(g.lat, g.lon);
                    let pas = (g.rayon() / 30.0).max(1.0) as i32;
                    for i in -30..=30 {
                        for j in -30..=30 {
                            let (x, z) = (x0 as i32 + i * pas, z0 as i32 + j * pas);
                            let d = globe::direction(x as f64 + 0.5, z as f64 + 0.5);
                            let c = Place { p: d * globe::RAYON, x, z, e: l.ecart(d) };
                            colonne(&l, &c, 100, 4, (0, 4_000), &mut |s, _| {
                                n += 1;
                                haut = haut.min(s);
                            });
                        }
                    }
                    assert!(n > 20, "{g:?} : {n} blocs");
                    assert!(haut < 420, "{g:?} : a {haut} metres");
                }
            }
        }
    }
}

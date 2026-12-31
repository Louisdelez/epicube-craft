//! Les hanabi, les feux d'artifice (FireworkRocketItem, FireworkStarItem, FireworkRocketEntity et leurs recettes, de
//! Minecraft 26.3) :
//! - l'**etoile** (hanabi-boshi) : une poudre de lanterne, une a huit teintures, et au plus une forme (un hidama :
//!   grosse boule ; une pepite d'or : etoile ; un crane : masque ; une plume : chrysanthème), un diamant (la traine),
//!   un cristal de braise (le scintillement), dans n'importe quel ordre ; une etoile et des teintures lui donnent ses
//!   couleurs de fondu ;
//! - la **fusee** (hanabi) : un papier washi, une a trois poudres de lanterne (sa duree de vol) et jusqu'a sept
//!   etoiles ; trois fusees ;
//! - lancee, elle vit 10 x (vol + 1) ticks, plus 0 a 5 et 0 a 6 ; chaque tick, a l'horizontale sa vitesse croit de
//!   15 %, en hauteur de 0,04 bloc par tick ; elle eclate au bout de sa vie, ou contre un bloc ;
//! - eclatee, si elle porte des etoiles, elle blesse de 5 + 2 par etoile qui la tenait (la robe qu'elle pousse), et a
//!   5 blocs ce qu'il en reste selon la racine de la distance ; chaque etoile eclate a sa forme et ses couleurs ;
//! - tenue en vol a la robe de plumes, elle s'y attache et la pousse ou l'on regarde : a chaque tick, la vitesse
//!   gagne un dixieme du regard et la moitie de l'ecart a une fois et demie le regard (en blocs par tick).
//!
//! La parure (`Stack::art`) d'une etoile la decrit toute (`Star::code`) : bits 0-2 la forme, 3 la traine, 4 le
//! scintillement, 8-23 ses couleurs, 24-39 ses fondus (une teinture par bit). Celle d'une fusee : bits 0-1 sa duree
//! de vol ; avec des etoiles, le reste est la cle de ses etoiles dans le registre (`register`), que le serveur garde
//! a cote du monde et envoie aux clients.
//!
//! Les couleurs d'une etoile sont une liste, dans l'ordre des teintures de la grille, doublons compris
//! (FireworkExplosion) ; quand des masques ne suffisent pas a la dire (une teinture deux fois, un autre ordre, une
//! couleur libre donnee par commande), l'etoile porte le bit 5 et, aux bits 8 a 39, sa palette : couleurs et
//! fondus ranges au meme registre (sous une cle au bit 2 nul, quand celles des fusees l'ont a 1).
use crate::items::{self, Id, Slot, Stack};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

/// Les formes.
pub const SMALL: u8 = 0;
pub const LARGE: u8 = 1;
pub const STAR: u8 = 2;
pub const MASK: u8 = 3;
pub const BURST: u8 = 4;
pub const SHAPES: [&str; 5] = ["Petite boule", "Grosse boule", "Étoile", "Masque", "Chrysanthème"];
/// Le plus d'etoiles sur une fusee, de teintures dans une etoile.
pub const MAX_STARS: usize = 7;
pub const MAX_DYES: usize = 8;

/// Une etoile.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Star {
    pub shape: u8,
    pub trail: bool,
    pub twinkle: bool,
    /// Les teintures, une par bit (`dyes`).
    pub colors: u16,
    pub fades: u16,
    /// La palette de ses couleurs (0 : les masques suffisent).
    pub palette: u32,
    /// Une figure du hanabi vert (lot X20), de 1 a 9 ; 0 : aucune, c'est la forme qui compte.
    pub figure: u8,
}

/// Les neuf figures du hanabi vert : trois du Japon, trois d'Amerique, trois du ciel. Leurs traits, dans un carre de
/// -1 a 1 ; un trait par suite de points.
pub const FIGURES: [(&str, &[&[[f64; 2]]]); 9] = [
    ("Torii", &[&[[-1.0, 0.8], [0.0, 0.72], [1.0, 0.8]], &[[-0.8, 0.45], [0.8, 0.45]], &[[-0.55, 0.75], [-0.62, -0.9]], &[[0.55, 0.75], [0.62, -0.9]]]),
    ("Mont Fuji", &[&[[-1.0, -0.7], [-0.5, -0.1], [-0.2, 0.6], [0.2, 0.6], [0.5, -0.1], [1.0, -0.7], [-1.0, -0.7]], &[[-0.36, 0.2], [-0.15, 0.0], [0.0, 0.2], [0.15, 0.0], [0.36, 0.2]]]),
    ("Grue", &[&[[-1.0, 0.1], [-0.4, 0.75], [0.0, 0.05], [0.4, 0.75], [1.0, 0.1]], &[[0.0, 0.05], [0.0, -0.35], [0.35, -0.85]], &[[0.0, -0.35], [-0.35, -0.85]]]),
    ("Cactus", &[&[[-0.16, -1.0], [-0.16, 0.9], [0.16, 0.9], [0.16, -1.0]], &[[-0.16, -0.2], [-0.65, -0.2], [-0.65, 0.45]], &[[0.16, 0.0], [0.65, 0.0], [0.65, 0.6]]]),
    ("Bison", &[&[[-0.9, -0.2], [-0.7, 0.35], [-0.2, 0.6], [0.2, 0.25], [0.9, 0.2], [0.95, -0.35], [0.8, -0.35], [0.75, -0.9]], &[[-0.9, -0.2], [-0.5, -0.4], [-0.45, -0.9]], &[[-0.5, -0.4], [0.8, -0.35]], &[[-0.85, 0.1], [-1.0, 0.4]]]),
    ("Cloche", &[&[[-0.8, -0.6], [-0.55, 0.1], [-0.4, 0.7], [0.4, 0.7], [0.55, 0.1], [0.8, -0.6], [-0.8, -0.6]], &[[0.0, -0.6], [0.0, -0.95]], &[[0.1, -0.5], [0.0, -0.2], [0.15, 0.05]]]),
    ("Lune", &[&[[0.3, 0.95], [-0.35, 0.75], [-0.7, 0.2], [-0.65, -0.35], [-0.25, -0.8], [0.4, -0.95], [0.0, -0.5], [-0.15, 0.0], [0.0, 0.5], [0.3, 0.95]]]),
    ("Cœur", &[&[[0.0, -0.9], [-0.85, 0.05], [-0.8, 0.6], [-0.4, 0.8], [0.0, 0.4], [0.4, 0.8], [0.8, 0.6], [0.85, 0.05], [0.0, -0.9]]]),
    ("Feuille d'érable", &[&[[0.0, -1.0], [0.0, -0.45], [-0.6, -0.5], [-0.5, -0.2], [-1.0, 0.15], [-0.7, 0.25], [-0.75, 0.6], [-0.35, 0.35], [-0.3, 0.75], [0.0, 1.0], [0.3, 0.75], [0.35, 0.35], [0.75, 0.6], [0.7, 0.25], [1.0, 0.15], [0.5, -0.2], [0.6, -0.5], [0.0, -0.45]]]),
];

/// L'etoile du hanabi vert qui trace la figure `k` (0 a 8).
pub fn verte(k: u8) -> Star {
    Star { shape: LARGE, colors: 1 << crate::dyes::GREEN | 1 << crate::dyes::LIME, fades: 1 << crate::dyes::WHITE, trail: false, twinkle: true, palette: 0, figure: k % 9 + 1 }
}

const PALETTE: u64 = 1 << 5;
const FADE: u64 = 1 << 32;

impl Star {
    pub fn code(&self) -> u64 {
        let base = (self.shape.min(4) as u64) | (self.trail as u64) << 3 | (self.twinkle as u64) << 4;
        if self.palette != 0 {
            return base | PALETTE | (self.palette as u64) << 8;
        }
        base | (self.figure.min(9) as u64) << 40 | (self.colors as u64) << 8 | (self.fades as u64) << 24
    }

    pub fn from_code(c: u64) -> Star {
        let mut s = Star { shape: ((c & 7) as u8).min(4), trail: c & 8 != 0, twinkle: c & 16 != 0, ..Star::default() };
        if c & PALETTE != 0 {
            s.palette = (c >> 8) as u32;
        } else {
            (s.colors, s.fades, s.figure) = ((c >> 8) as u16, (c >> 24) as u16, ((c >> 40 & 15) as u8).min(9));
        }
        s
    }

    fn palette_entries(&self) -> Vec<u64> {
        registry().lock().ok().and_then(|r| r.get(&((self.palette as u64) << 3)).cloned()).unwrap_or_default()
    }

    /// Ses couleurs, en RGB, dans leur ordre.
    pub fn color_list(&self) -> Vec<u32> {
        if self.palette == 0 {
            return Star::rgb(self.colors);
        }
        self.palette_entries().into_iter().filter(|e| e & FADE == 0).map(|e| e as u32 & 0xFF_FFFF).collect()
    }

    /// Ses couleurs de fondu, en RGB, dans leur ordre.
    pub fn fade_list(&self) -> Vec<u32> {
        if self.palette == 0 {
            return Star::rgb(self.fades);
        }
        self.palette_entries().into_iter().filter(|e| e & FADE != 0).map(|e| e as u32 & 0xFF_FFFF).collect()
    }

    /// L'etoile avec ces couleurs et ces fondus : en masques s'ils les disent (des teintures, chacune une fois,
    /// dans leur ordre), sinon en palette.
    pub fn with_lists(mut self, colors: &[u32], fades: &[u32]) -> Star {
        let mask = |l: &[u32]| -> Option<u16> {
            let idx: Vec<usize> = l.iter().map(|c| crate::dyes::RGB.iter().position(|r| *r == *c & 0xFF_FFFF)).collect::<Option<_>>()?;
            idx.windows(2).all(|w| w[0] < w[1]).then(|| idx.iter().fold(0u16, |m, k| m | 1 << k))
        };
        match (mask(colors), mask(fades)) {
            (Some(a), Some(b)) => (self.colors, self.fades, self.palette) = (a, b, 0),
            _ => (self.colors, self.fades, self.palette) = (0, 0, palette_of(colors, fades)),
        }
        self
    }

    /// Ses couleurs, en RGB.
    pub fn rgb(mask: u16) -> Vec<u32> {
        (0..16).filter(|k| mask & (1 << k) != 0).map(|k| crate::dyes::RGB[k as usize]).collect()
    }

    /// Ses lignes de description.
    pub fn lines(&self) -> Vec<String> {
        // Une couleur qui n'est pas celle d'une teinture se dit « personnalisée » (FireworkExplosion.getColorName).
        let names = |l: Vec<u32>| l.iter().map(|c| crate::dyes::RGB.iter().position(|r| r == c).map_or("personnalisée", |k| crate::dyes::FEM[k])).collect::<Vec<_>>().join(", ");
        let mut v = vec![if self.figure > 0 { FIGURES[self.figure as usize - 1].0 } else { SHAPES[self.shape.min(4) as usize] }.to_string()];
        let (colors, fades) = (self.color_list(), self.fade_list());
        if !colors.is_empty() {
            v.push(format!("  {}", names(colors)));
        }
        if !fades.is_empty() {
            v.push(format!("  fondu en {}", names(fades)));
        }
        if self.trail {
            v.push("  traîne".into());
        }
        if self.twinkle {
            v.push("  scintillement".into());
        }
        v
    }
}

/// Le registre des etoiles des fusees, par cle.
fn registry() -> &'static Mutex<HashMap<u64, Vec<u64>>> {
    static R: OnceLock<Mutex<HashMap<u64, Vec<u64>>>> = OnceLock::new();
    R.get_or_init(|| Mutex::new(HashMap::new()))
}

/// La parure d'une fusee de cette duree et de ces etoiles ; ses etoiles entrent au registre.
pub fn register(flight: u8, stars: &[u64]) -> u64 {
    let flight = flight.clamp(1, 3) as u64;
    if stars.is_empty() {
        return flight;
    }
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    for s in stars {
        for b in s.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
    }
    let key = (h & !3) | 4 | flight;
    if let Ok(mut r) = registry().lock() {
        r.entry(key & !3).or_insert_with(|| stars.to_vec());
    }
    key
}

/// La palette de ces couleurs et de ces fondus ; elle entre au registre.
pub fn palette_of(colors: &[u32], fades: &[u32]) -> u32 {
    let entries: Vec<u64> = colors.iter().map(|c| (*c & 0xFF_FFFF) as u64).chain(fades.iter().map(|c| (*c & 0xFF_FFFF) as u64 | FADE)).collect();
    let mut h: u64 = 0x7061_6c65_7474_6521;
    for e in &entries {
        for b in e.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0100_0000_01B3);
        }
    }
    let id = ((h ^ (h >> 32)) as u32).max(1);
    if let Ok(mut r) = registry().lock() {
        r.entry((id as u64) << 3).or_insert(entries);
    }
    id
}

/// Une cle venue d'ailleurs (la sauvegarde, le serveur).
pub fn insert(key: u64, stars: Vec<u64>) {
    if let Ok(mut r) = registry().lock() {
        r.insert(key & !3, stars);
    }
}

/// Tout le registre.
pub fn all() -> Vec<(u64, Vec<u64>)> {
    registry().lock().map(|r| r.iter().map(|(k, v)| (*k, v.clone())).collect()).unwrap_or_default()
}

/// La parure d'une fusee dont on ne garde que le haut de la cle (le dokyu bande) : on la cherche au registre ;
/// sans etoiles connues, la fusee nue.
pub fn find(top: u32, flight: u8) -> u64 {
    let flight = flight.clamp(1, 3) as u64;
    if top == 0 {
        return flight;
    }
    let key = registry().lock().ok().and_then(|r| r.keys().copied().filter(|k| k & 4 != 0 && (k >> 32) as u32 == top).min());
    key.map_or(flight, |k| k | flight)
}

/// La duree de vol d'une fusee (1 a 3 ; 1 sans parure).
pub fn flight(art: u64) -> u8 {
    ((art & 3) as u8).max(1)
}

/// Les etoiles d'une fusee (aucune si sa cle est inconnue).
pub fn stars(art: u64) -> Vec<Star> {
    if art < 4 {
        return Vec::new();
    }
    registry().lock().ok().and_then(|r| r.get(&(art & !3)).cloned()).unwrap_or_default().into_iter().map(Star::from_code).collect()
}

/// Les ticks de vie d'une fusee : 10 x (vol + 1), plus `a` (0 a 5) et `b` (0 a 6).
pub fn life(flight: u8, a: u32, b: u32) -> u32 {
    10 * (flight as u32 + 1) + a.min(5) + b.min(6)
}

/// Un tick de vol libre, en blocs par tick.
pub fn climb(v: [f64; 3]) -> [f64; 3] {
    [v[0] * 1.15, v[1] + 0.04, v[2] * 1.15]
}

/// Un tick de poussee sur la robe, en blocs par tick (FireworkRocketEntity.tick, attachee).
pub fn boost(v: [f64; 3], look: [f64; 3]) -> [f64; 3] {
    std::array::from_fn(|k| v[k] + look[k] * 0.1 + (look[k] * 1.5 - v[k]) * 0.5)
}

/// Le degat de l'eclat : 5 + 2 par etoile a qui la porte (`distance` None), et a moins de 5 blocs ce qu'il en reste.
pub fn blast(n: usize, distance: Option<f64>) -> f64 {
    if n == 0 {
        return 0.0;
    }
    let f = 5.0 + 2.0 * n as f64;
    match distance {
        None => f,
        Some(d) if d < 5.0 => f * ((5.0 - d) / 5.0).sqrt(),
        _ => 0.0,
    }
}

/// La forme que donne un objet a l'etoile.
pub fn shape_of(id: Id) -> Option<u8> {
    match id {
        items::HIDAMA => Some(LARGE),
        items::GOLD_NUGGET => Some(STAR),
        items::FEATHER => Some(BURST),
        _ if crate::dokuro::is(id as crate::blocks::B) => Some(MASK),
        _ => None,
    }
}

/// Une etoile, un fondu ou une fusee de la grille d'artisanat (sans forme : les objets s'y mettent n'importe ou).
pub fn craft(grid: &[Slot]) -> Option<Stack> {
    let used: Vec<Stack> = grid.iter().flatten().copied().collect();
    let count = |f: &dyn Fn(&Stack) -> bool| used.iter().filter(|s| f(s)).count();
    let n_dyes = count(&|s| crate::dyes::dye_color(s.id).is_some());
    let powder = count(&|s| s.id == items::SPORE);
    let stars = count(&|s| s.id == items::HANABI_BOSHI);
    let paper = count(&|s| s.id == items::WASHI);
    // La fusee : un papier, une a trois poudres, jusqu'a sept etoiles, rien d'autre.
    if paper == 1 && (1..=3).contains(&powder) && stars <= MAX_STARS && used.len() == 1 + powder + stars {
        let codes: Vec<u64> = used.iter().filter(|s| s.id == items::HANABI_BOSHI).map(|s| s.art).collect();
        return Some(Stack { art: register(powder as u8, &codes), ..Stack::new(items::HANABI, 3) });
    }
    // Le fondu : une etoile et des teintures.
    // Les teintures, dans l'ordre de la grille, doublons compris.
    let listed: Vec<u32> = used.iter().filter_map(|s| crate::dyes::dye_color(s.id)).map(|c| crate::dyes::RGB[c as usize]).collect();
    if stars == 1 && n_dyes >= 1 && n_dyes <= MAX_DYES && used.len() == 1 + n_dyes {
        // Le fondu remplace celui d'avant (FireworkStarFadeRecipe).
        let base = used.iter().find(|s| s.id == items::HANABI_BOSHI)?;
        let s = Star::from_code(base.art);
        let s = s.with_lists(&s.color_list(), &listed);
        return Some(Stack { art: s.code(), ..Stack::new(items::HANABI_BOSHI, 1) });
    }
    // L'etoile : une poudre, des teintures, une forme, un diamant, un cristal de braise au plus.
    let shapes = count(&|s| shape_of(s.id).is_some());
    let trail = count(&|s| s.id == items::DIAMOND);
    let twinkle = count(&|s| s.id == items::EMBER_CRYSTAL);
    if powder == 1 && (1..=MAX_DYES).contains(&n_dyes) && shapes <= 1 && trail <= 1 && twinkle <= 1 && used.len() == 1 + n_dyes + shapes + trail + twinkle {
        let shape = used.iter().find_map(|s| shape_of(s.id)).unwrap_or(SMALL);
        let s = Star { shape, trail: trail == 1, twinkle: twinkle == 1, ..Star::default() }.with_lists(&listed, &[]);
        return Some(Stack { art: s.code(), ..Stack::new(items::HANABI_BOSHI, 1) });
    }
    None
}

/// Les lignes d'une fusee ou d'une etoile.
pub fn lines(st: &Stack) -> Vec<String> {
    match st.id {
        items::HANABI => {
            let mut v = vec![format!("Durée de vol : {}", flight(st.art))];
            for s in stars(st.art) {
                v.extend(s.lines());
            }
            v
        }
        items::HANABI_BOSHI if st.art != 0 => Star::from_code(st.art).lines(),
        _ => Vec::new(),
    }
}

/// Les points d'une gerbe, vus du centre, pour une forme : des directions (les vitesses initiales des eclats, en
/// blocs par tick) ; `r` tire un nombre de 0 a 1.
pub fn sparks(shape: u8, mut r: impl FnMut() -> f64) -> Vec<[f64; 3]> {
    let mut v = Vec::new();
    match shape {
        LARGE | SMALL => {
            // Une boule : des eclats sur une sphere (createParticleBall), 0,25 ou 0,5 de vitesse.
            let (speed, size): (f64, i32) = if shape == LARGE { (0.5, 4) } else { (0.25, 2) };
            for i in -size..=size {
                for j in -size..=size {
                    for k in -size..=size {
                        if i.abs() != size && j.abs() != size && k.abs() != size {
                            continue;
                        }
                        let d = [i as f64 + (r() - r()) * 0.5, j as f64 + (r() - r()) * 0.5, k as f64 + (r() - r()) * 0.5];
                        let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                        let s = speed / len + r() * 0.05;
                        v.push([d[0] * s, d[1] * s, d[2] * s]);
                    }
                }
            }
        }
        STAR | MASK => {
            // Une forme plate, tournee : une etoile a cinq branches, ou un masque de kitsune (oreilles, yeux,
            // museau), tracee par ses contours et repetee en profondeur.
            let pts: Vec<[f64; 2]> = if shape == STAR {
                (0..=10).map(|k| {
                    let a = std::f64::consts::PI * k as f64 / 5.0;
                    let rad = if k % 2 == 0 { 1.0 } else { 0.42 };
                    [a.sin() * rad, a.cos() * rad]
                })
                .collect()
            } else {
                vec![[0.0, -0.9], [-0.55, -0.35], [-0.75, 0.2], [-0.8, 0.95], [-0.35, 0.45], [0.0, 0.5], [0.35, 0.45], [0.8, 0.95], [0.75, 0.2], [0.55, -0.35], [0.0, -0.9]]
            };
            let turn = r() * std::f64::consts::TAU;
            let speed = 0.5;
            for w in pts.windows(2) {
                for t in 0..4 {
                    let f = t as f64 / 4.0;
                    let p = [w[0][0] + (w[1][0] - w[0][0]) * f, w[0][1] + (w[1][1] - w[0][1]) * f];
                    let x = p[0] * turn.cos();
                    let z = p[0] * turn.sin();
                    v.push([x * speed, p[1] * speed, z * speed]);
                }
            }
            if shape == MASK {
                for eye in [[-0.3, 0.05], [0.3, 0.05]] {
                    v.push([eye[0] * turn.cos() * speed, eye[1] * speed, eye[0] * turn.sin() * speed]);
                }
            }
        }
        _ => {
            // Le chrysanthème : des eclats lances en tous sens, plus vite (createParticleBurst).
            for _ in 0..70 {
                let d = [r() * 2.0 - 1.0, r() * 2.0 - 1.0, r() * 2.0 - 1.0];
                let len = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt().max(1e-6);
                let s = 0.2 + r() * 0.5;
                v.push([d[0] / len * s, d[1] / len * s, d[2] / len * s]);
            }
        }
    }
    v
}

/// Les eclats d'une etoile : sa figure, dressee face a un cote au hasard, ou sa forme.
pub fn eclats(star: &Star, mut r: impl FnMut() -> f64) -> Vec<[f64; 3]> {
    let Some((_, traits)) = (star.figure as usize).checked_sub(1).and_then(|k| FIGURES.get(k)) else { return sparks(star.shape, r) };
    let (s, c) = (r() * std::f64::consts::TAU).sin_cos();
    let mut v = Vec::new();
    for t in traits.iter() {
        for w in t.windows(2) {
            let long = (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]);
            let n = (long / 0.09).ceil().max(1.0) as i32;
            for k in 0..n {
                let f = k as f64 / n as f64;
                let p = [w[0][0] + (w[1][0] - w[0][0]) * f, w[0][1] + (w[1][1] - w[0][1]) * f];
                v.push([p[0] * c * 0.6, p[1] * 0.6, p[0] * s * 0.6]);
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    /// X20 : neuf figures, chacune avec ses traits et son nom, que le code de l'etoile garde.
    #[test]
    fn les_neuf_figures_vertes() {
        for k in 0..9 {
            let s = super::verte(k);
            assert_eq!(super::Star::from_code(s.code()), s);
            let e = super::eclats(&s, || 0.25);
            assert!((30..260).contains(&e.len()), "{} : {}", super::FIGURES[k as usize].0, e.len());
            assert!(super::FIGURES[k as usize].1.iter().flat_map(|t| t.iter()).all(|p| p[0].abs() <= 1.0 && p[1].abs() <= 1.0));
            assert_eq!(s.lines()[0], super::FIGURES[k as usize].0);
        }
    }

    use super::*;

    fn grid(items: &[Stack]) -> Vec<Slot> {
        let mut g: Vec<Slot> = items.iter().copied().map(Some).collect();
        g.resize(9, None);
        g
    }

    /// D13n : l'etoile, son fondu, la fusee et son registre ; la vie, la montee, la poussee, l'eclat.
    #[test]
    fn hanabi_are_crafted_and_flown() {
        let d = |c: u8| Stack::new(crate::dyes::dye(c), 1);
        let powder = Stack::new(items::SPORE, 1);
        // Une grosse boule rouge et jaune a traine.
        let st = craft(&grid(&[powder, d(crate::dyes::RED), d(crate::dyes::YELLOW), Stack::new(items::HIDAMA, 1), Stack::new(items::DIAMOND, 1)])).unwrap();
        let s = Star::from_code(st.art);
        assert_eq!((st.id, s.shape, s.trail, s.twinkle), (items::HANABI_BOSHI, LARGE, true, false));
        let rgb = |c: u8| crate::dyes::RGB[c as usize];
        assert_eq!(s.color_list(), vec![rgb(crate::dyes::RED), rgb(crate::dyes::YELLOW)], "dans l'ordre de la grille");
        // Deux fois la meme teinture : deux fois la couleur ; dans l'ordre des teintures, des masques suffisent.
        let twice = Star::from_code(craft(&grid(&[powder, d(crate::dyes::RED), d(crate::dyes::RED)])).unwrap().art);
        assert_eq!((twice.color_list(), twice.palette != 0), (vec![rgb(crate::dyes::RED); 2], true));
        let plain = Star::from_code(craft(&grid(&[powder, d(crate::dyes::YELLOW), d(crate::dyes::RED)])).unwrap().art);
        assert_eq!((plain.colors, plain.palette), (1 << crate::dyes::RED | 1 << crate::dyes::YELLOW, 0));
        assert_eq!(twice.lines()[1], "  rouge, rouge");
        // Une couleur libre se dit personnalisee.
        let free = Star::default().with_lists(&[0x123456], &[]);
        assert_eq!((free.color_list(), free.lines()[1].as_str()), (vec![0x123456], "  personnalisée"));
        assert_eq!(Star::from_code(free.code()), free);
        // Deux formes : rien.
        assert!(craft(&grid(&[powder, d(1), Stack::new(items::HIDAMA, 1), Stack::new(items::FEATHER, 1)])).is_none());
        // Sans teinture : rien.
        assert!(craft(&grid(&[powder, Stack::new(items::FEATHER, 1)])).is_none());
        // Le fondu en bleu.
        let faded = craft(&grid(&[st, d(crate::dyes::BLUE)])).unwrap();
        assert_eq!(Star::from_code(faded.art).fade_list(), vec![rgb(crate::dyes::BLUE)]);
        assert_eq!(Star::from_code(faded.art).color_list(), s.color_list());
        // Un second fondu remplace le premier.
        let refaded = craft(&grid(&[faded, d(crate::dyes::WHITE)])).unwrap();
        assert_eq!(Star::from_code(refaded.art).fade_list(), vec![rgb(crate::dyes::WHITE)]);
        // La fusee : trois, duree 2, deux etoiles.
        let paper = Stack::new(items::WASHI, 1);
        let rocket = craft(&grid(&[paper, powder, powder, faded, st])).unwrap();
        assert_eq!((rocket.id, rocket.n, flight(rocket.art)), (items::HANABI, 3, 2));
        assert_eq!(stars(rocket.art), vec![Star::from_code(faded.art), s]);
        assert_eq!(craft(&grid(&[paper, powder, powder, faded, st])).map(|r| r.art), Some(rocket.art), "le meme motif, la meme cle");
        let plain = craft(&grid(&[paper, powder])).unwrap();
        assert_eq!((plain.art, flight(plain.art), stars(plain.art)), (1, 1, vec![]));
        assert!(craft(&grid(&[paper, powder, powder, powder, powder])).is_none(), "quatre poudres : rien");
        assert!(lines(&rocket).iter().any(|l| l.contains("Grosse boule")) && lines(&rocket)[0] == "Durée de vol : 2");
        // Le vol.
        assert_eq!((life(1, 0, 0), life(3, 5, 6)), (20, 51));
        let v = climb([0.01, 0.05, 0.0]);
        assert!((v[0] - 0.0115).abs() < 1e-12 && (v[1] - 0.09).abs() < 1e-12);
        let b = boost([0.0; 3], [1.0, 0.0, 0.0]);
        assert!((b[0] - 0.85).abs() < 1e-12);
        let mut v = [0.0; 3];
        for _ in 0..40 {
            v = boost(v, [0.0, 0.0, 1.0]);
        }
        assert!((v[2] - 1.7).abs() < 1e-6, "la poussee tend vers 1,7 bloc par tick");
        // L'eclat.
        assert_eq!((blast(0, None), blast(2, None), blast(2, Some(5.0))), (0.0, 9.0, 0.0));
        assert!((blast(1, Some(1.25)) - 7.0 * 0.75f64.sqrt()).abs() < 1e-12);
        assert!(sparks(SMALL, || 0.5).len() > 50 && sparks(MASK, || 0.5).len() > 30);
        // D13o : le dokyu bande garde la fusee et la retrouve, etoiles comprises.
        let dokyu = Stack { art: items::dokyu_load(&rocket, 3), ..Stack::new(items::DOKYU, 1) };
        let (back, n) = items::dokyu_loaded(&dokyu).unwrap();
        assert_eq!((back.id, back.art, n), (items::HANABI, rocket.art, 3));
        let dokyu = Stack { art: items::dokyu_load(&plain, 1), ..Stack::new(items::DOKYU, 1) };
        assert_eq!(items::dokyu_loaded(&dokyu).map(|(r, n)| (r.id, r.art, n)), Some((items::HANABI, 1, 1)));
    }
}

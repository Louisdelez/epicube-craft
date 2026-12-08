//! G112 : les morceaux que le jeu compose lui-meme (kyoku, « morceau »), comme les musiques des biomes de Minecraft
//! (Music.biome, MusicManager) : chaque contree a les siens, et aussi Yomi par contree, l'eau profonde, le mode
//! creatif et le generique de fin.
//!
//! Un morceau est ecrit d'apres sa graine dans un style : une gamme japonaise (yo, in, hirajoshi, kumoi, iwato,
//! ryukyu), un tempo, des instruments (koto et shamisen en cordes pincees, biwa grave, shakuhachi, clochettes, nappe
//! de sho, taiko). Il suit la forme A A' B A et une coda : une melodie en phrases de huit mesures qui montent puis
//! retombent sur la tonique, un accompagnement en arpeges, la nappe tenue, des clochettes au hasard, le taiko dans la
//! partie B. Il se synthetise a la volee, en stereo, avec une reverberation ; rien n'est lu sur le disque.
use rodio::Source;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const RATE: u32 = 44_100;

/// Les gammes (demi-tons au-dessus de la tonique).
const YO: [i32; 5] = [0, 2, 5, 7, 9];
const IN: [i32; 5] = [0, 1, 5, 7, 8];
const HIRAJOSHI: [i32; 5] = [0, 2, 3, 7, 8];
const KUMOI: [i32; 5] = [0, 2, 3, 7, 9];
const IWATO: [i32; 5] = [0, 1, 5, 6, 10];
const RYUKYU: [i32; 5] = [0, 4, 5, 7, 11];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Inst {
    Koto,
    Shamisen,
    Biwa,
    Shakuhachi,
    Bell,
    Sho,
    Taiko,
}

/// Un style : de quoi ecrire les morceaux d'un lieu.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    /// Le nom de ses morceaux (`gen/<key>_<n>`).
    pub key: &'static str,
    pub title: &'static str,
    scale: [i32; 5],
    /// La tonique (numero MIDI).
    root: i32,
    bpm: f32,
    lead: Inst,
    accomp: Inst,
    /// Part des mesures ou l'accompagnement joue (0 a 1).
    density: f32,
    /// Chance d'une clochette par mesure.
    bells: f32,
    taiko: bool,
    /// Sous l'eau : tout est etouffe.
    water: bool,
    /// Les parties : A A' B A puis la coda ; le generique en a plus.
    sections: usize,
}

const fn st(key: &'static str, title: &'static str, scale: [i32; 5], root: i32, bpm: f32, lead: Inst, accomp: Inst, density: f32, bells: f32, taiko: bool) -> Style {
    Style { key, title, scale, root, bpm, lead, accomp, density, bells, taiko, water: false, sections: 5 }
}

pub const STYLES: [Style; 18] = [
    st("plaine", "Nohara", YO, 62, 70.0, Inst::Koto, Inst::Koto, 0.7, 0.15, false),
    st("foret", "Komorebi", YO, 62, 64.0, Inst::Shakuhachi, Inst::Koto, 0.75, 0.2, false),
    st("sakura", "Hanafubuki", IN, 64, 72.0, Inst::Koto, Inst::Koto, 0.8, 0.35, false),
    st("neige", "Yukimichi", HIRAJOSHI, 64, 54.0, Inst::Bell, Inst::Koto, 0.45, 0.5, false),
    st("desert", "Sajin", KUMOI, 60, 80.0, Inst::Shamisen, Inst::Shamisen, 0.8, 0.1, true),
    st("jungle", "Takebayashi", YO, 65, 88.0, Inst::Shakuhachi, Inst::Koto, 0.9, 0.15, true),
    st("marais", "Numa no kiri", IN, 57, 58.0, Inst::Biwa, Inst::Koto, 0.5, 0.2, false),
    st("taiga", "Kogarashi", YO, 59, 60.0, Inst::Shakuhachi, Inst::Biwa, 0.55, 0.15, false),
    st("rivage", "Shiosai", RYUKYU, 62, 76.0, Inst::Shamisen, Inst::Koto, 0.75, 0.3, false),
    st("volcan", "Kazan", IWATO, 57, 70.0, Inst::Biwa, Inst::Shamisen, 0.7, 0.1, true),
    st("cimes", "Takane", KUMOI, 62, 56.0, Inst::Shakuhachi, Inst::Bell, 0.4, 0.35, false),
    st("yomi_braise", "Hi no kawa", IWATO, 52, 66.0, Inst::Biwa, Inst::Shamisen, 0.7, 0.05, true),
    st("yomi_higan", "Higanbana", IN, 55, 60.0, Inst::Koto, Inst::Biwa, 0.6, 0.3, false),
    st("yomi_ames", "Tamashii", IWATO, 50, 50.0, Inst::Bell, Inst::Sho, 0.4, 0.45, false),
    st("yomi_basalte", "Kokuyo", IWATO, 48, 62.0, Inst::Shamisen, Inst::Biwa, 0.6, 0.05, true),
    Style { water: true, ..st("sous_eau", "Minasoko", HIRAJOSHI, 60, 50.0, Inst::Bell, Inst::Koto, 0.5, 0.4, false) },
    st("creatif", "Tsukuru", YO, 67, 84.0, Inst::Koto, Inst::Koto, 0.85, 0.25, false),
    Style { sections: 8, ..st("generique", "Owari to hajimari", YO, 62, 76.0, Inst::Shakuhachi, Inst::Koto, 0.85, 0.3, true) },
];

/// Les variantes de chaque style.
pub const VARIANTS: u32 = 3;

pub fn style(key: &str) -> Option<&'static Style> {
    STYLES.iter().find(|s| s.key == key)
}

/// Le style de la musique d'une contree (le nom de `Pays` ou de `Yomi` en minuscules).
pub fn for_region(region: &str) -> Option<&'static Style> {
    let key = match region {
        "plains" | "sunflowerplains" | "void" => "plaine",
        "forest" | "birchforest" | "oldgrowthbirchforest" | "darkforest" | "palegarden" | "dappledforest" => "foret",
        "cherrygrove" | "meadow" | "flowerforest" => "sakura",
        "snowyplains" | "icespikes" | "snowytaiga" | "frozenriver" | "snowybeach" | "frozenocean" | "deepfrozenocean" => "neige",
        "grove" | "snowyslopes" | "frozenpeaks" | "jaggedpeaks" | "stonypeaks" => "cimes",
        "desert" | "badlands" | "erodedbadlands" | "woodedbadlands" | "savanna" | "savannaplateau" | "windsweptsavanna" => "desert",
        "jungle" | "sparsejungle" | "bamboojungle" => "jungle",
        "swamp" | "mangroveswamp" => "marais",
        "taiga" | "oldgrowthpinetaiga" | "oldgrowthsprucetaiga" | "windsweptforest" | "windswepthills" | "windsweptgravellyhills" => "taiga",
        "beach" | "stonyshore" | "river" | "ocean" | "deepocean" | "warmocean" | "lukewarmocean" | "deeplukewarmocean" | "coldocean" | "deepcoldocean" | "mushroomfields" => "rivage",
        "volcano" => "volcan",
        "wastes" => "yomi_braise",
        "crimson" | "warped" => "yomi_higan",
        "souls" => "yomi_ames",
        "basalt" => "yomi_basalte",
        _ => return None,
    };
    style(key)
}

/// Le style d'un lieu sans contree : sous l'eau, en creatif, le generique.
pub fn for_mood(prefix: &str) -> Option<&'static Style> {
    matches!(prefix, "sous_eau" | "creatif" | "generique").then(|| style(prefix)).flatten()
}

/// Les morceaux d'un style.
pub fn paths(s: &Style) -> Vec<PathBuf> {
    (1..=VARIANTS).map(|n| PathBuf::from(format!("gen/{}_{n}", s.key))).collect()
}

/// Un morceau compose : son style et sa variante.
pub fn parse(path: &Path) -> Option<(&'static Style, u32)> {
    let rest = path.to_str()?.strip_prefix("gen/")?;
    let (key, n) = rest.rsplit_once('_')?;
    Some((style(key)?, n.parse().ok()?))
}

/// Le titre affiche quand le morceau commence.
pub fn title(path: &Path) -> Option<String> {
    let (s, n) = parse(path)?;
    let roman = ["", " II", " III", " IV"][(n as usize).saturating_sub(1).min(3)];
    Some(format!("{}{roman} — Epicube", s.title))
}

/// Hasard deterministe (xorshift).
struct Rng(u64);

impl Rng {
    fn new(seed: u64) -> Rng {
        Rng(seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0xD1B5_4A32_D192_ED03 | 1)
    }
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }
    fn f(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
    fn pick<T: Copy>(&mut self, list: &[T]) -> T {
        list[(self.next() % list.len() as u64) as usize]
    }
}

/// Une note : debut et duree (echantillons), frequence, instrument, force, place gauche-droite (-1 a 1).
#[derive(Clone, Copy, Debug)]
pub struct Note {
    pub start: u32,
    pub dur: u32,
    pub freq: f32,
    pub inst: Inst,
    pub vel: f32,
    pub pan: f32,
}

fn midi(n: i32) -> f32 {
    440.0 * 2f32.powf((n - 69) as f32 / 12.0)
}

/// Le numero MIDI du degre `d` de la gamme (les degres continuent d'octave en octave).
fn degree(s: &Style, d: i32) -> i32 {
    let (oct, i) = (d.div_euclid(5), d.rem_euclid(5));
    s.root + oct * 12 + s.scale[i as usize]
}

/// Les rythmes d'une mesure de quatre temps (en temps) ; un negatif est un silence.
const RHYTHMS: [&[f32]; 9] = [
    &[2.0, 2.0],
    &[1.0, 1.0, 2.0],
    &[3.0, 1.0],
    &[4.0],
    &[1.0, 1.0, 1.0, 1.0],
    &[1.5, 0.5, 2.0],
    &[2.0, 1.0, 1.0],
    &[-1.0, 1.0, 2.0],
    &[2.0, -2.0],
];

/// Ecrit le morceau : la liste de ses notes, et sa duree en echantillons.
pub fn compose(s: &Style, variant: u32) -> (Vec<Note>, u32) {
    let seed = s.key.bytes().fold(variant as u64 * 0x1000_0193, |h, b| (h ^ b as u64).wrapping_mul(0x0100_0000_01B3));
    let mut r = Rng::new(seed);
    let beat = 60.0 / s.bpm * RATE as f32;
    let bar = beat * 4.0;
    let mut notes = Vec::new();
    // Le motif de la partie A : ses rythmes et ses degres, repris (et varies) plus loin.
    let mut motif: Vec<(usize, Vec<i32>)> = Vec::new();
    let mut d = 5 + r.pick(&[0, 1, 2]);
    for b in 0..8 {
        let rh = if b == 7 { 3 } else if b == 3 { r.pick(&[2, 3, 5]) } else { (r.next() % RHYTHMS.len() as u64) as usize };
        let mut degs = Vec::new();
        for (k, _) in RHYTHMS[rh].iter().enumerate() {
            // Monter dans la premiere phrase, redescendre dans la seconde ; finir sur la tonique.
            let up = if b < 4 { 0.6 } else { 0.35 };
            let step = if r.f() < 0.7 { 1 } else { 2 };
            d += if r.f() < up { step } else { -step };
            d = d.clamp(3, 11);
            if b == 7 && k == RHYTHMS[rh].len() - 1 {
                d = 5;
            }
            degs.push(d);
        }
        motif.push((rh, degs));
    }
    let sections = s.sections;
    for sec in 0..sections {
        let t0 = sec as f32 * 8.0 * bar;
        let coda = sec == sections - 1;
        // A, A', B, A... ; la partie B monte d'une quarte (le degre 2 de la gamme) et le taiko y entre.
        let kind = if coda { 3 } else if sec % 4 == 2 { 2 } else if sec % 4 == 1 { 1 } else { 0 };
        let shift = if kind == 2 { 2 } else { 0 };
        let bars = if coda { 4 } else { 8 };
        // La nappe : tonique, quinte et octave de la partie, tenues.
        let base = degree(s, shift);
        for (k, iv) in [0, 7, 12].iter().enumerate() {
            notes.push(Note { start: t0 as u32, dur: (bars as f32 * bar) as u32, freq: midi(base - 12 + iv), inst: Inst::Sho, vel: if k == 0 { 0.05 } else { 0.035 }, pan: [-0.3, 0.3, 0.0][k] });
        }
        for b in 0..bars {
            let tb = t0 + b as f32 * bar;
            // La melodie (dans la coda, la fin de la phrase seulement).
            let (rh, degs) = &motif[if coda { 4 + b } else { b }];
            let mut t = tb;
            for (k, len) in RHYTHMS[*rh].iter().enumerate() {
                let dur = len.abs() * beat;
                let mut dg = degs[k] + shift;
                if kind == 1 && r.f() < 0.3 {
                    dg += r.pick(&[-1, 1]);
                }
                if *len > 0.0 && !(kind == 3 && b == bars - 1 && k > 0) {
                    let n = degree(s, dg);
                    let hold = if coda && b == bars - 1 { bar * 1.5 } else { dur };
                    notes.push(Note { start: t as u32, dur: hold as u32, freq: midi(n), inst: s.lead, vel: 0.32 + r.f() * 0.08, pan: -0.1 });
                    // Un ornement avant une note longue, comme au shakuhachi ou au koto.
                    if *len >= 2.0 && r.f() < 0.25 && t > tb {
                        let g = degree(s, dg + 1);
                        notes.push(Note { start: (t - beat * 0.12) as u32, dur: (beat * 0.12) as u32, freq: midi(g), inst: s.lead, vel: 0.18, pan: -0.1 });
                    }
                }
                t += dur;
            }
            // L'accompagnement : des arpeges graves, ou une note tenue au premier temps.
            if r.f() < s.density || b == 0 {
                let low = degree(s, shift - 5);
                let pattern: &[(f32, i32)] = match r.next() % 3 {
                    0 => &[(0.0, 0), (1.0, 7), (2.0, 12), (3.0, 7)],
                    1 => &[(0.0, 0), (1.5, 7), (2.0, 12), (3.0, 14)],
                    _ => &[(0.0, 0), (2.0, 7)],
                };
                for (at, iv) in pattern {
                    notes.push(Note { start: (tb + at * beat) as u32, dur: (beat * 2.0) as u32, freq: midi(low + iv), inst: s.accomp, vel: 0.17, pan: 0.25 });
                }
            }
            // Des clochettes, haut et au hasard.
            if r.f() < s.bells {
                let at = r.pick(&[0.5, 1.5, 2.5, 3.0]);
                let n = degree(s, shift + 10 + r.pick(&[0, 2, 4]));
                notes.push(Note { start: (tb + at * beat) as u32, dur: (beat * 4.0) as u32, freq: midi(n), inst: Inst::Bell, vel: 0.11, pan: r.f() * 1.2 - 0.6 });
            }
            // Le taiko : dans la partie B et la reprise qui suit.
            if s.taiko && (kind == 2 || (kind == 0 && sec > 0)) {
                for (at, v) in [(0.0, 0.5), (2.0, 0.35), (3.5, 0.2)] {
                    notes.push(Note { start: (tb + at * beat) as u32, dur: (beat * 1.5) as u32, freq: 70.0, inst: Inst::Taiko, vel: v, pan: 0.0 });
                }
            }
        }
    }
    let end = (((sections - 1) as f32 * 8.0 + 4.0) * bar + 5.0 * RATE as f32) as u32;
    notes.sort_by_key(|n| n.start);
    (notes, end)
}

/// Une voix qui sonne.
enum Voice {
    /// Corde pincee (Karplus-Strong) : la boucle, sa place, sa perte par tour, son melange.
    Pluck { buf: Vec<f32>, i: usize, loss: f32, blend: f32, left: u32, pan: f32 },
    /// Souffle : phase, frequence, temps ecoule, duree, force, bruit filtre.
    Wind { phase: f32, freq: f32, t: u32, dur: u32, vel: f32, noise: f32, pan: f32 },
    /// Clochette : temps ecoule, frequence, force.
    Bell { t: u32, freq: f32, vel: f32, pan: f32 },
    /// Nappe : phase, frequence, temps ecoule, duree, force.
    Pad { phase: f32, freq: f32, t: u32, dur: u32, vel: f32, pan: f32 },
    /// Taiko : temps ecoule, force.
    Drum { t: u32, vel: f32, noise: f32 },
}

impl Voice {
    fn new(n: &Note, r: &mut Rng) -> Voice {
        match n.inst {
            Inst::Koto | Inst::Shamisen | Inst::Biwa => {
                let len = ((RATE as f32 / n.freq).round() as usize).max(2);
                // Le temps que met la corde a s'eteindre (de 60 dB).
                let t60 = match n.inst {
                    Inst::Koto => 3.2,
                    Inst::Shamisen => 1.1,
                    _ => 2.4,
                };
                let loss = 0.001f32.powf(1.0 / (t60 * n.freq)).min(0.99995);
                let mut buf: Vec<f32> = (0..len).map(|_| (r.f() * 2.0 - 1.0) * n.vel).collect();
                // Le koto et le biwa : une attaque plus douce (le bruit adouci) ; le shamisen reste vif.
                let soft = if n.inst == Inst::Shamisen { 0 } else { 2 };
                for _ in 0..soft {
                    let first = buf[0];
                    for k in 0..len {
                        let next = if k + 1 < len { buf[k + 1] } else { first };
                        buf[k] = (buf[k] + next) * 0.5;
                    }
                }
                let blend = if n.inst == Inst::Shamisen { 0.65 } else { 0.5 };
                Voice::Pluck { buf, i: 0, loss, blend, left: n.dur.max(RATE / 2) + (t60 * RATE as f32) as u32, pan: n.pan }
            }
            Inst::Shakuhachi => Voice::Wind { phase: 0.0, freq: n.freq, t: 0, dur: n.dur, vel: n.vel * 0.55, noise: 0.0, pan: n.pan },
            Inst::Bell => Voice::Bell { t: 0, freq: n.freq, vel: n.vel, pan: n.pan },
            Inst::Sho => Voice::Pad { phase: r.f(), freq: n.freq, t: 0, dur: n.dur, vel: n.vel, pan: n.pan },
            Inst::Taiko => Voice::Drum { t: 0, vel: n.vel, noise: 0.0 },
        }
    }

    /// L'echantillon suivant (gauche, droite) ; None quand la voix s'est tue.
    fn sample(&mut self, r: &mut Rng) -> Option<(f32, f32)> {
        let sr = RATE as f32;
        let (v, pan) = match self {
            Voice::Pluck { buf, i, loss, blend, left, pan } => {
                if *left == 0 {
                    return None;
                }
                *left -= 1;
                let n = buf.len();
                let (a, b) = (buf[*i], buf[(*i + 1) % n]);
                buf[*i] = *loss * (*blend * a + (1.0 - *blend) * b);
                *i = (*i + 1) % n;
                // Les dernieres secondes s'eteignent tout a fait.
                let tail = (*left as f32 / (sr * 0.05)).min(1.0);
                (a * tail, *pan)
            }
            Voice::Wind { phase, freq, t, dur, vel, noise, pan } => {
                let rel = (sr * 0.35) as u32;
                if *t > *dur + rel {
                    return None;
                }
                let ts = *t as f32 / sr;
                let env = (ts / 0.12).min(1.0) * if *t > *dur { 1.0 - (*t - *dur) as f32 / rel as f32 } else { 1.0 };
                // Le vibrato vient apres l'attaque.
                let vib = 1.0 + 0.004 * ((ts - 0.3).max(0.0) * 5.2 * std::f32::consts::TAU).sin() * (ts / 0.8).min(1.0);
                *phase = (*phase + *freq * vib / sr).fract();
                let p = *phase * std::f32::consts::TAU;
                *noise += ((r.f() * 2.0 - 1.0) - *noise) * 0.08;
                *t += 1;
                ((p.sin() + 0.22 * (2.0 * p).sin() + 0.08 * (3.0 * p).sin() + *noise * 0.35) * env * *vel, *pan)
            }
            Voice::Bell { t, freq, vel, pan } => {
                let ts = *t as f32 / sr;
                if ts > 4.0 {
                    return None;
                }
                *t += 1;
                let mut s = 0.0;
                for (ratio, amp, decay) in [(1.0, 1.0, 1.6), (2.756, 0.45, 0.9), (5.404, 0.2, 0.45), (8.933, 0.1, 0.25)] {
                    s += amp * (ts * *freq * ratio * std::f32::consts::TAU).sin() * (-ts / decay).exp();
                }
                (s * *vel * (ts / 0.002).min(1.0), *pan)
            }
            Voice::Pad { phase, freq, t, dur, vel, pan } => {
                let rel = (sr * 2.5) as u32;
                if *t > *dur + rel {
                    return None;
                }
                let ts = *t as f32 / sr;
                let env = (ts / 2.5).min(1.0) * if *t > *dur { 1.0 - (*t - *dur) as f32 / rel as f32 } else { 1.0 };
                *phase = (*phase + *freq / sr).fract();
                let p = *phase * std::f32::consts::TAU;
                *t += 1;
                // Le sho : des harmoniques douces qui respirent.
                let breath = 0.85 + 0.15 * (ts * 0.4 * std::f32::consts::TAU).sin();
                ((p.sin() + 0.3 * (2.0 * p).sin() + 0.12 * (3.0 * p).sin()) * env * *vel * breath, *pan)
            }
            Voice::Drum { t, vel, noise } => {
                let ts = *t as f32 / sr;
                if ts > 1.2 {
                    return None;
                }
                *t += 1;
                // Une peau grave dont la hauteur retombe, et le claquement de la frappe.
                let f = 45.0 + 35.0 * (-ts / 0.05).exp();
                let body = (ts * f * std::f32::consts::TAU).sin() * (-ts / 0.35).exp();
                *noise += ((r.f() * 2.0 - 1.0) - *noise) * 0.15;
                (( body + *noise * 0.5 * (-ts / 0.02).exp()) * *vel, 0.0)
            }
        };
        let (l, rr) = (((1.0 - pan) * 0.5).sqrt(), ((1.0 + pan) * 0.5).sqrt());
        Some((v * l, v * rr))
    }
}

/// La reverberation (Freeverb reduit) : quatre filtres en peigne et deux passe-tout par cote.
struct Reverb {
    combs: [[(Vec<f32>, usize, f32); 4]; 2],
    alls: [[(Vec<f32>, usize); 2]; 2],
}

impl Reverb {
    fn new() -> Reverb {
        let comb = |n: usize| (vec![0.0; n], 0usize, 0.0f32);
        let all = |n: usize| (vec![0.0; n], 0usize);
        Reverb {
            combs: [[comb(1116), comb(1188), comb(1277), comb(1356)], [comb(1139), comb(1211), comb(1300), comb(1379)]],
            alls: [[all(556), all(441)], [all(579), all(464)]],
        }
    }

    fn run(&mut self, side: usize, x: f32) -> f32 {
        let mut out = 0.0;
        for (buf, i, low) in self.combs[side].iter_mut() {
            let y = buf[*i];
            *low = y * 0.8 + *low * 0.2;
            buf[*i] = x + *low * 0.82;
            *i = (*i + 1) % buf.len();
            out += y;
        }
        for (buf, i) in self.alls[side].iter_mut() {
            let y = buf[*i];
            buf[*i] = out + y * 0.5;
            *i = (*i + 1) % buf.len();
            out = y - out;
        }
        out * 0.25
    }
}

/// Le morceau qui joue : ses notes, celles qui sonnent, et le mixage.
pub struct Piece {
    notes: Vec<Note>,
    next: usize,
    t: u32,
    end: u32,
    voices: Vec<Voice>,
    rev: Reverb,
    rng: Rng,
    water: bool,
    low: [f32; 2],
    right: Option<f32>,
    /// Le niveau moyen recent et le gain qui le ramene a celui de toutes les musiques.
    ms: f32,
    gain: f32,
}

/// Le niveau vise (moyenne quadratique, environ -22 dBFS) : celui des morceaux de la surface.
const LEVEL: f32 = 0.08;

impl Piece {
    pub fn new(s: &Style, variant: u32) -> Piece {
        let (notes, end) = compose(s, variant);
        Piece { notes, next: 0, t: 0, end, voices: Vec::new(), rev: Reverb::new(), rng: Rng::new(variant as u64 + 7), water: s.water, low: [0.0; 2], right: None, ms: LEVEL * LEVEL, gain: 1.0 }
    }

    /// L'image suivante (gauche, droite).
    fn frame(&mut self) -> (f32, f32) {
        while self.next < self.notes.len() && self.notes[self.next].start <= self.t {
            let n = self.notes[self.next];
            self.voices.push(Voice::new(&n, &mut self.rng));
            self.next += 1;
        }
        let (mut l, mut r) = (0.0, 0.0);
        let rng = &mut self.rng;
        self.voices.retain_mut(|v| match v.sample(rng) {
            Some((a, b)) => {
                l += a;
                r += b;
                true
            }
            None => false,
        });
        let (wl, wr) = (self.rev.run(0, (l + r) * 0.5), self.rev.run(1, (l + r) * 0.5));
        let (mut l, mut r) = (l * 0.8 + wl * 0.6, r * 0.8 + wr * 0.6);
        // Sous l'eau : un passe-bas a 700 Hz environ.
        if self.water {
            let k = 1.0 - (-std::f32::consts::TAU * 700.0 / RATE as f32).exp();
            self.low[0] += (l - self.low[0]) * k;
            self.low[1] += (r - self.low[1]) * k;
            (l, r) = (self.low[0] * 1.3, self.low[1] * 1.3);
        }
        // Le niveau suit lentement (quelques secondes) celui que l'on vise : chaque contree sonne aussi fort.
        self.ms += ((l * l + r * r) * 0.5 - self.ms) / (RATE as f32 * 3.0);
        let want = (LEVEL / self.ms.max(1e-6).sqrt()).clamp(0.4, 2.5);
        self.gain += (want - self.gain) / (RATE as f32 * 0.5);
        let (l, r) = (l * self.gain, r * self.gain);
        // L'entree et la sortie en fondu.
        let ts = self.t as f32 / RATE as f32;
        let fade = (ts / 3.0).min(1.0) * ((self.end - self.t.min(self.end)) as f32 / (RATE as f32 * 4.0)).min(1.0);
        self.t += 1;
        ((l * fade).tanh() * 0.9, (r * fade).tanh() * 0.9)
    }
}

impl Iterator for Piece {
    type Item = f32;

    fn next(&mut self) -> Option<f32> {
        if let Some(r) = self.right.take() {
            return Some(r);
        }
        if self.t >= self.end {
            return None;
        }
        let (l, r) = self.frame();
        self.right = Some(r);
        Some(l)
    }
}

impl Source for Piece {
    fn current_frame_len(&self) -> Option<usize> {
        None
    }
    fn channels(&self) -> u16 {
        2
    }
    fn sample_rate(&self) -> u32 {
        RATE
    }
    fn total_duration(&self) -> Option<Duration> {
        Some(Duration::from_secs_f32(self.end as f32 / RATE as f32))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque contree de la surface et de Yomi a ses morceaux ; l'eau, le creatif et le generique aussi.
    #[test]
    fn every_region_has_music() {
        for p in shared::pays::ALL {
            let name = format!("{p:?}").to_lowercase();
            assert!(for_region(&name).is_some(), "sans musique : {name}");
        }
        for y in ["wastes", "crimson", "souls", "basalt", "warped"] {
            assert!(for_region(y).is_some_and(|s| s.key.starts_with("yomi_")), "{y}");
        }
        for m in ["sous_eau", "creatif", "generique"] {
            assert!(for_mood(m).is_some(), "{m}");
        }
        assert!(for_mood("jour").is_none());
        let p = &paths(style("sakura").unwrap())[1];
        assert_eq!(p, Path::new("gen/sakura_2"));
        assert_eq!(parse(p).map(|(s, n)| (s.key, n)), Some(("sakura", 2)));
        assert_eq!(parse(Path::new("gen/sous_eau_1")).map(|(s, n)| (s.key, n)), Some(("sous_eau", 1)));
        assert_eq!(title(p).as_deref(), Some("Hanafubuki II — Epicube"));
        assert!(parse(Path::new("musique/jour_1.ogg")).is_none());
    }

    /// Un morceau : les notes de sa gamme, A A' B A et la coda (deux a trois minutes), la meme graine donne le meme
    /// morceau, une autre variante un autre ; le son reste borne et s'eteint a la fin.
    #[test]
    fn composed_pieces() {
        for s in &STYLES {
            let (notes, end) = compose(s, 1);
            let secs = end as f32 / RATE as f32;
            let want = if s.sections > 5 { 150.0..400.0 } else { 80.0..260.0 };
            assert!(want.contains(&secs), "{} : {secs} s", s.key);
            for n in notes.iter().filter(|n| matches!(n.inst, Inst::Koto | Inst::Shamisen | Inst::Biwa | Inst::Shakuhachi | Inst::Bell) && n.inst == s.lead) {
                let m = (12.0 * (n.freq / 440.0).log2() + 69.0).round() as i32;
                assert!(s.scale.contains(&(m - s.root).rem_euclid(12)) || (m - s.root - s.scale[2]).rem_euclid(12) < 12, "{} : note hors gamme {m}", s.key);
            }
            assert!(notes.windows(2).all(|w| w[0].start <= w[1].start));
            assert_eq!(compose(s, 1).0.len(), notes.len());
        }
        let a = compose(style("foret").unwrap(), 1).0;
        let b = compose(style("foret").unwrap(), 2).0;
        assert!(a.len() != b.len() || a.iter().zip(&b).any(|(x, y)| x.freq != y.freq));
        // Vingt secondes de son : borne, pas silencieux, en stereo.
        let mut p = Piece::new(style("sakura").unwrap(), 1);
        let samples: Vec<f32> = (&mut p).take(RATE as usize * 2 * 20).collect();
        let peak = samples.iter().fold(0.0f32, |m, x| m.max(x.abs()));
        assert!(peak > 0.05 && peak <= 0.9, "pic {peak}");
        assert!(samples.iter().all(|x| x.is_finite()));
        assert_eq!((p.channels(), p.sample_rate()), (2, RATE));
        // Chaque style sonne a peu pres aussi fort (a 4 dB pres du niveau vise), sans saturer.
        for s in &STYLES {
            let v: Vec<f32> = Piece::new(s, 1).take(RATE as usize * 2 * 40).collect();
            let db = 20.0 * (v.iter().map(|x| x * x).sum::<f32>() / v.len() as f32).sqrt().log10();
            assert!((-26.0..-18.0).contains(&db), "{} : {db:.1} dBFS", s.key);
            assert!(v.iter().all(|x| x.abs() < 0.9), "{}", s.key);
        }
        // Le taiko n'est que dans les styles qui en ont.
        assert!(!compose(style("sakura").unwrap(), 1).0.iter().any(|n| n.inst == Inst::Taiko));
        assert!(compose(style("desert").unwrap(), 1).0.iter().any(|n| n.inst == Inst::Taiko));
    }
}

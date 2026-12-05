//! Les airs des rekōdo (D16g ; les regles dans `shared::chikuonki`) : chaque rekōdo joue un air a elle, compose par
//! le programme sur une gamme japonaise (yo, in, ryūkyū ou la gamme des comptines), avec les timbres du tambour
//! taiko (koto, shamisen, shakuhachi, biwa, cloches...), sur la duree du disque de Minecraft qu'elle remplace.
//! Rien n'est enregistre : l'air se refait note a note, le meme a chaque fois.
use shared::chikuonki::DISCS;

/// Les gammes : yo, in (miyako-bushi), ryūkyū, et la gamme majeure a cinq notes des comptines.
const SCALES: [[u8; 5]; 4] = [[0, 2, 5, 7, 9], [0, 1, 5, 7, 8], [0, 4, 5, 7, 11], [0, 2, 4, 7, 9]];
const YO: u8 = 0;
const IN: u8 = 1;
const RYUKYU: u8 = 2;
const WARABE: u8 = 3;

/// Les instruments (voir `audio::note_samples`).
const KOTO: u8 = 0;
const TAIKO: u8 = 1;
const KAKKO: u8 = 2;
const HYOSHIGI: u8 = 3;
const SHAMISEN_GRAVE: u8 = 4;
const SHAKUHACHI: u8 = 5;
const KANE: u8 = 6;
const SHAMISEN: u8 = 7;
const FURIN: u8 = 8;
const MOKKIN: u8 = 9;
const TEKKIN: u8 = 10;
const SUZU: u8 = 11;
const HORAGAI: u8 = 12;
const PUCE: u8 = 13;
const BIWA: u8 = 14;
const KI: u8 = 15;
const RAPPA: u8 = 16;

/// L'humeur de chaque rekōdo : tempo (noires par minute), gamme, chant, contrechant, basse, percussions, densite.
struct Mood {
    bpm: f32,
    scale: u8,
    lead: u8,
    alt: u8,
    bass: bool,
    drums: bool,
    density: f32,
}

const fn mood(bpm: f32, scale: u8, lead: u8, alt: u8, bass: bool, drums: bool, density: f32) -> Mood {
    Mood { bpm, scale, lead, alt, bass, drums, density }
}

const MOODS: [Mood; 22] = [
    mood(60.0, IN, FURIN, HORAGAI, true, false, 0.25),
    mood(112.0, WARABE, MOKKIN, KOTO, true, true, 0.7),
    mood(96.0, YO, KOTO, BIWA, true, true, 0.6),
    mood(120.0, WARABE, FURIN, SHAKUHACHI, false, false, 0.55),
    mood(80.0, YO, SHAKUHACHI, KOTO, true, false, 0.45),
    mood(126.0, YO, SHAMISEN, MOKKIN, true, true, 0.75),
    mood(72.0, IN, KOTO, KANE, true, false, 0.4),
    mood(104.0, RYUKYU, BIWA, SHAMISEN, true, true, 0.65),
    mood(88.0, IN, SHAMISEN, KOTO, true, false, 0.55),
    mood(76.0, IN, HORAGAI, KANE, true, true, 0.4),
    mood(50.0, IN, KI, HYOSHIGI, false, false, 0.2),
    mood(92.0, YO, KOTO, SHAKUHACHI, true, false, 0.5),
    mood(132.0, IN, BIWA, KAKKO, true, true, 0.85),
    mood(100.0, RYUKYU, TEKKIN, KOTO, true, true, 0.6),
    mood(64.0, IN, PUCE, FURIN, true, false, 0.3),
    mood(84.0, YO, SHAKUHACHI, BIWA, true, true, 0.5),
    mood(98.0, IN, KOTO, TEKKIN, true, true, 0.6),
    mood(108.0, WARABE, SHAMISEN, MOKKIN, true, true, 0.7),
    mood(108.0, WARABE, SUZU, TEKKIN, false, false, 0.6),
    mood(70.0, IN, SHAKUHACHI, KANE, true, false, 0.4),
    mood(140.0, WARABE, RAPPA, SHAMISEN, true, true, 0.8),
    mood(124.0, RYUKYU, MOKKIN, KOTO, true, true, 0.75),
];

/// Un pas de l'air : une croche.
const STEPS: usize = 16;

/// L'air d'une rekōdo, compose une fois.
pub struct Tune {
    disc: usize,
    /// La duree d'une croche, en secondes.
    pub step: f32,
    root: u8,
    /// Quatre phrases de seize croches : le degre joue (0 a 9, sur deux octaves), ou rien.
    phrases: [[Option<u8>; STEPS]; 4],
    /// Le degre de la basse de chaque phrase.
    bass: [u8; 4],
    /// Les coups de taiko en plus, par phrase.
    hits: [u16; 4],
}

/// Un tirage au hasard qui se refait a l'identique.
struct Dice(u32);

impl Dice {
    fn next(&mut self) -> u32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        self.0 >> 8
    }

    fn unit(&mut self) -> f32 {
        (self.next() & 0xFFFF) as f32 / 65536.0
    }
}

/// Compose l'air de la rekōdo `k` (la version a la boite a musique reprend l'air de l'autre).
pub fn tune(k: usize) -> Tune {
    let k = k.min(DISCS.len() - 1);
    let seed = if k == 18 { 17 } else { k };
    let md = &MOODS[seed];
    let mut dice = Dice(seed as u32 * 7919 + 101);
    let mut phrases = [[None; STEPS]; 4];
    let mut bass = [0u8; 4];
    let mut hits = [0u16; 4];
    for (p, phrase) in phrases.iter_mut().enumerate() {
        let mut deg: i32 = 5;
        for (j, cell) in phrase.iter_mut().enumerate() {
            // Le temps fort chante plus souvent ; la phrase finit sur la tonique.
            let strong = j % 4 == 0;
            if j == STEPS - 2 {
                *cell = Some(if p % 2 == 0 { 5 } else { 0 });
            } else if j != STEPS - 1 && dice.unit() < md.density * if strong { 1.4 } else { 0.85 } {
                let jump = [-2, -1, -1, 0, 1, 1, 2, 3][(dice.next() % 8) as usize];
                deg = (deg + jump).clamp(0, 9);
                *cell = Some(deg as u8);
            }
        }
        bass[p] = [0, 3, 4, 0, 2, 3][(dice.next() % 6) as usize];
        hits[p] = (dice.next() & 0xFFFF) as u16;
    }
    Tune { disc: k, step: 30.0 / md.bpm, root: (dice.next() % 2) as u8, phrases, bass, hits }
}

/// L'ordre des phrases : A A B A, C C D A, puis on recommence.
const FORM: [usize; 8] = [0, 0, 1, 0, 2, 2, 3, 0];

impl Tune {
    /// La hauteur (0 a 24) d'un degre de la gamme.
    fn pitch(&self, deg: u8) -> u8 {
        let scale = SCALES[MOODS[self.disc].scale as usize];
        (self.root + scale[(deg % 5) as usize] + 12 * (deg / 5)).min(24)
    }

    /// Le nombre de croches du morceau (sa fin laisse une mesure de silence).
    pub fn steps(&self) -> u32 {
        ((DISCS[self.disc].seconds as f32 - 1.0) / self.step).max(0.0) as u32
    }

    /// Ce qui sonne a la croche `i` : (instrument, hauteur, force).
    pub fn notes(&self, i: u32) -> Vec<(u8, u8, f32)> {
        let md = &MOODS[self.disc];
        let mut out = Vec::new();
        if i >= self.steps() {
            return out;
        }
        let bar = i as usize / STEPS;
        let j = i as usize % STEPS;
        let p = FORM[bar % FORM.len()];
        // Toutes les huit phrases, une phrase ou seuls les tambours et la basse jouent.
        let rest = bar % 16 == 15;
        // La fin s'eteint sur quatre secondes.
        let left = (self.steps() - i) as f32 * self.step;
        let fade = (left / 4.0).min(1.0);
        if let (Some(deg), false) = (self.phrases[p][j], rest) {
            out.push((md.lead, self.pitch(deg), 0.7 * fade));
            // Le contrechant double le temps fort une octave plus haut, ou une tierce sous le chant.
            if j % 4 == 0 {
                out.push((md.alt, self.pitch((deg + 5).min(9)), 0.4 * fade));
            } else if p == 2 && j % 2 == 1 {
                out.push((md.alt, self.pitch(deg.saturating_sub(2)), 0.3 * fade));
            }
        }
        if md.bass && j % 8 == 0 {
            out.push((SHAMISEN_GRAVE, self.pitch(self.bass[p]), 0.55 * fade));
        }
        if md.drums {
            if j == 0 || j == 8 {
                out.push((TAIKO, if j == 0 { 6 } else { 10 }, 0.55 * fade));
            } else if self.hits[p] >> j & 1 == 1 && j % 2 == 0 {
                out.push((TAIKO, 14, 0.3 * fade));
            }
            if j == 4 || j == 12 {
                out.push((HYOSHIGI, 12, 0.4 * fade));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16g : chaque air dure son disque, se refait a l'identique, joue dans la tessiture ; la boite a musique reprend
    /// l'air de « Tsukurite ».
    #[test]
    fn every_disc_has_its_own_tune() {
        for k in 0..DISCS.len() {
            let t = tune(k);
            let secs = t.steps() as f32 * t.step;
            assert!((secs - DISCS[k].seconds as f32).abs() < 1.5, "{k} : {secs}");
            let all: Vec<_> = (0..t.steps()).flat_map(|i| t.notes(i)).collect();
            assert!(all.len() > t.steps() as usize / 6, "{k} : un air presque muet");
            assert!(all.iter().all(|n| n.1 <= 24 && n.2 > 0.0 && n.2 <= 1.0));
            assert!(t.notes(t.steps()).is_empty());
            assert_eq!(tune(k).phrases, t.phrases);
        }
        assert_eq!(tune(18).phrases, tune(17).phrases);
        assert_ne!(tune(0).phrases, tune(1).phrases);
    }
}

//! L'ayashii-jiru, la soupe suspecte (G7 : suspicious_stew, SuspiciousStewEffects de Minecraft 26.3) : un bol, deux
//! champignons et une petite fleur ; mangee (6 points, 7,2 de satiete, meme le ventre plein), elle donne l'effet de
//! sa fleur. Le koke-shika brun qui a mange une fleur en remplit le bol suivant.
//! Sa parure dit son effet : son genre + 1 (bits 0 a 7) et sa duree en ticks (bits 8 a 23).
use crate::blocks::{B, FLOWER};
use crate::effects::{self as fx, Effect, Kind};
use crate::flowers as f;

/// L'effet que donne une petite fleur, et sa duree en ticks (FlowerBlock, EyeblossomBlock : secondes x 20).
pub fn flower_effect(b: B) -> Option<(Kind, u32)> {
    Some(match b {
        // Le lycoris rouge (le coquelicot) et le kagaribibana (la fleur-torche) : vision nocturne, 5 s.
        FLOWER | f::KAGARIBIBANA => (fx::NIGHT_VISION, 100),
        // Le tanpopo, la tanpopo doree, le kakitsubata (pissenlits, orchidee) : satiete, 0,35 s.
        f::TANPOPO | f::KIN_TANPOPO | f::KAKITSUBATA => (fx::SATURATION, 7),
        // L'azami (l'allium) : resistance au feu, 3 s.
        f::AZAMI => (fx::FIRE_RESISTANCE, 60),
        // La nazuna (la houstonie) et le gekka bijin eclos : cecite, 11 s.
        f::NAZUNA | f::GEKKA => (fx::BLINDNESS, 220),
        // Les quatre tulipes : faiblesse, 7 s.
        f::TSUBAKI | f::ONIYURI | f::SHIRAYURI | f::NADESHIKO => (fx::WEAKNESS, 140),
        // Le nojigiku (la marguerite) : regeneration, 7 s.
        f::NOJIGIKU => (fx::REGENERATION, 140),
        // Le kikyō (le bleuet) : saut, 5 s.
        f::KIKYO => (fx::JUMP_BOOST, 100),
        // Le suzuran (le muguet) : poison, 11 s.
        f::SUZURAN => (fx::POISON, 220),
        // Le kuro-higanbana (la rose de wither) : fletrissure, 7 s.
        f::KURO_HIGANBANA => (fx::WITHER, 140),
        // Le gekka bijin ferme : nausee, 7 s.
        f::GEKKA_TOJI => (fx::NAUSEA, 140),
        _ => return None,
    })
}

/// La parure de la soupe d'une fleur.
pub fn art_of(b: B) -> Option<u64> {
    flower_effect(b).map(|(k, t)| (k as u64 + 1) | (t as u64) << 8)
}

/// L'effet de la soupe a cette parure.
pub fn effect(art: u64) -> Option<Effect> {
    let k = (art & 0xFF) as u32;
    (k > 0 && k <= fx::COUNT as u32).then(|| Effect::new((k - 1) as Kind, 0, ((art >> 8) & 0xFFFF) as i32))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_flower_its_stew() {
        let e = effect(art_of(f::SUZURAN).unwrap()).unwrap();
        assert_eq!((e.kind, e.amp, e.ticks), (fx::POISON, 0, 220));
        assert_eq!(effect(art_of(FLOWER).unwrap()).map(|e| e.kind), Some(fx::NIGHT_VISION));
        assert!(art_of(f::HIMAWARI).is_none() && effect(0).is_none());
    }
}

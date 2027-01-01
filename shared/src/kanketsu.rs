//! Le soufre des sources chaudes (D15i : SulfurSpikeBlock et PotentSulfurBlock de Minecraft 26.3) :
//! - l'iō-toge, l'epine de soufre, se comporte comme une concretion de shōnyū (`shonyu`) : elle pend ou se dresse,
//!   s'affine, se soude a une pointe opposee, tombe sans appui et blesse ce qu'elle ecrase ; mais elle ne pousse
//!   que pendue sous un bloc d'iō-ishi, trois cases au plus (une chance sur 88 par tic : elle s'allonge, ou une
//!   epine pousse du sol a dix cases au plus sous sa pointe), et tomber sur sa pointe ne blesse pas davantage ;
//! - quatre iō-toge font un iō (le soufre), neuf iō une funki-ishi, la pierre des fumerolles ;
//! - la funki-ishi sous une a quatre sources d'eau, sous l'air : un gaz s'en echappe a la surface (trois blocs
//!   alentour), qui donne la nausee (4 s) a qui s'y baigne ; posee sur de la roche ardente, elle somnole puis jaillit
//!   en geyser (cinq fois la hauteur de l'eau au-dessus de la surface) ; sur de la lave, le geyser ne s'arrete pas.
//!
//! Meta de la funki-ishi : bit 0, elle jaillit. Meta de l'iō-toge : celle d'une concretion (`shonyu::meta`).
use crate::blocks::{B, AIR, LAVA, WATER};

/// L'iō-toge, apres la sasayaki-suji.
pub const TOGE: B = crate::goke::END;
/// La funki-ishi.
pub const FUNKI: B = TOGE + 1;
/// Fin (exclue).
pub const END: B = TOGE + 2;

/// Meta : la funki-ishi jaillit.
pub const ERUPTING: u8 = 1;
/// La plus longue epine qui pousse encore.
pub const MAX_GROWTH: i32 = 3;
/// La plus profonde eau qui jaillit ou fume.
pub const MAX_DEPTH: i32 = 4;
/// Le rayon du gaz, la nausee qu'il donne (ticks).
pub const GAS_RADIUS: i32 = 3;
pub const NAUSEA_TICKS: i32 = 80;
/// La vitesse ou le geyser porte (blocs par seconde).
pub const LIFT: f32 = 10.0;

/// Le bloc d'iō-ishi, sous lequel les epines poussent.
pub fn io_block() -> B {
    crate::ishi::block(crate::ishi::IO)
}

/// Ce qui chauffe une funki-ishi : rien, de la roche ardente (des jets), une source de lave (un jet sans fin).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heat {
    None,
    Periodic,
    Continuous,
}

/// Ce que chauffe le bloc dessous.
pub fn heat(below: (B, u8)) -> Heat {
    match below {
        (crate::awa::ARDENT, _) => Heat::Periodic,
        (LAVA, m) if crate::liquide::croute(LAVA, m) < 3 && crate::liquide::hauteur(LAVA, m) > 0.5 => Heat::Continuous,
        _ => Heat::None,
    }
}

/// La hauteur d'eau au-dessus de la funki-ishi en `p` : de une a quatre sources, puis de l'air. Rien sinon.
pub fn depth(p: [i32; 3], get: impl Fn([i32; 3]) -> (B, u8)) -> Option<i32> {
    for h in 1..=MAX_DEPTH + 1 {
        let (b, m) = get([p[0], p[1] + h, p[2]]);
        if b == WATER && crate::liquide::hauteur(b, m) > 0.5 {
            continue;
        }
        return (b == AIR && h > 1).then_some(h - 1);
    }
    None
}

/// Le temps d'une somnolence (10 x (h - 1) + 15 a 30 secondes) et d'un jet (h a h + 1 secondes), en ticks ; `r`
/// entre 0 et 1.
pub fn dormant_ticks(h: i32, r: f64) -> u32 {
    ((10 * (h - 1) + 15) as f64 * 20.0 + r * 300.0) as u32
}
pub fn erupt_ticks(h: i32, r: f64) -> u32 {
    (h as f64 * 20.0 + r * 20.0) as u32
}

/// Le haut du jet : la surface, puis cinq fois la hauteur d'eau.
pub fn jet_top(p: [i32; 3], h: i32) -> i32 {
    p[1] + h + 5 * h
}

/// Le gaz atteint-il la case `q` (de l'eau a la surface, a trois blocs de la colonne) ?
pub fn gassed(p: [i32; 3], h: i32, q: [i32; 3]) -> bool {
    q[1] == p[1] + h && (q[0] - p[0]).pow(2) + (q[2] - p[2]).pow(2) <= GAS_RADIUS * GAS_RADIUS
}

/// La pousse d'une iō-toge qui pend en `p` sous un bloc d'iō-ishi (SulfurSpikeBlock) : trois cases au plus ; sa
/// pointe s'allonge si `coin`, sinon une epine pousse du sol sous elle. Les cases a poser.
pub fn growth(p: [i32; 3], coin: bool, get: impl Fn([i32; 3]) -> (B, u8)) -> Vec<([i32; 3], u8)> {
    if get([p[0], p[1] + 1, p[2]]).0 != io_block() {
        return Vec::new();
    }
    let Some(t) = crate::shonyu::tip(p, true, MAX_GROWTH, false, &get) else { return Vec::new() };
    if p[1] - t[1] + 1 >= MAX_GROWTH || !crate::shonyu::tip_can_grow(t, true, &get) {
        return Vec::new();
    }
    if coin {
        crate::shonyu::grow_at(t, true, &get)
    } else {
        crate::shonyu::below(t, &get)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::shonyu::{meta, FRUSTUM, TIP};
    use std::collections::HashMap;

    fn world(cells: &[([i32; 3], (B, u8))]) -> impl Fn([i32; 3]) -> (B, u8) + '_ {
        let map: HashMap<[i32; 3], (B, u8)> = cells.iter().copied().collect();
        move |q| map.get(&q).copied().unwrap_or((AIR, 0))
    }

    /// D15i : la pousse sous l'iō-ishi, trois cases au plus ; la hauteur d'eau, la chaleur, les temps, le gaz ; les
    /// noms, les recettes.
    #[test]
    fn the_sulfur_spikes_and_geysers() {
        let io = (io_block(), 0);
        let one = [([0, 10, 0], io), ([0, 9, 0], (TOGE, meta(true, TIP))), ([0, 3, 0], (crate::blocks::STONE, 0))];
        assert_eq!(growth([0, 9, 0], true, world(&one)), vec![([0, 8, 0], meta(true, TIP))]);
        assert_eq!(growth([0, 9, 0], false, world(&one)), vec![([0, 4, 0], meta(false, TIP))]);
        // Sous la roche de shōnyū, rien ; a trois cases, plus rien.
        let shonyu = [([0, 10, 0], (crate::shonyu::SHONYU, 0)), ([0, 9, 0], (TOGE, meta(true, TIP)))];
        assert!(growth([0, 9, 0], true, world(&shonyu)).is_empty());
        let three = [([0, 10, 0], io), ([0, 9, 0], (TOGE, meta(true, 4))), ([0, 8, 0], (TOGE, meta(true, FRUSTUM))), ([0, 7, 0], (TOGE, meta(true, TIP)))];
        assert!(growth([0, 9, 0], true, world(&three)).is_empty());
        assert!(crate::shonyu::pointed((TOGE, meta(true, TIP)), true));
        // L'eau au-dessus : une a quatre sources sous l'air.
        let pool = |h: i32| move |q: [i32; 3]| if q[1] > 0 && q[1] <= h { (WATER, 0) } else { (AIR, 0) };
        assert_eq!(depth([0, 0, 0], pool(1)), Some(1));
        assert_eq!(depth([0, 0, 0], pool(4)), Some(4));
        assert_eq!(depth([0, 0, 0], pool(5)), None);
        assert_eq!(depth([0, 0, 0], pool(0)), None);
        let flowing = |q: [i32; 3]| if q[1] == 1 { (WATER, crate::liquide::eau(20)) } else { (AIR, 0) };
        assert_eq!(depth([0, 0, 0], flowing), None);
        assert_eq!(heat((crate::awa::ARDENT, 0)), Heat::Periodic);
        assert_eq!(heat((LAVA, 0)), Heat::Continuous);
        // Une flaque, ou une lave sous une grosse croute, ne chauffe plus assez.
        assert_eq!(heat((LAVA, crate::liquide::lave(20, 1.0))), Heat::None);
        assert_eq!(heat((LAVA, crate::liquide::lave(90, 0.2))), Heat::None);
        assert_eq!((dormant_ticks(1, 0.0), dormant_ticks(4, 1.0)), (300, 1200));
        assert_eq!((erupt_ticks(1, 0.0), erupt_ticks(4, 1.0)), (20, 100));
        assert_eq!(jet_top([0, 10, 0], 2), 22);
        assert!(gassed([0, 0, 0], 2, [3, 2, 0]) && !gassed([0, 0, 0], 2, [3, 2, 1]) && !gassed([0, 0, 0], 2, [0, 1, 0]));
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(TOGE as Id), "Iō-toge");
        assert_eq!(it::name(FUNKI as Id), "Funki-ishi");
        assert_eq!(it::name(it::IO), "Iō");
        assert!(crate::modeles::de(it::IO).is_some());
        assert!(crate::modeles::de(FUNKI as Id).is_some());
        // La funki-ishi ne se recolte qu'a la pioche ; l'iō-toge toujours.
        let mut rng = crate::util::Rng::new(5);
        let pick = Some(it::tool_id(it::PICK, 0));
        assert!(!it::can_harvest(FUNKI, None) && it::can_harvest(FUNKI, pick) && it::can_harvest(TOGE, None));
        assert_eq!(it::drops_by(FUNKI, 1, &mut rng, crate::ench::Ench::NONE, pick), vec![Stack::new(FUNKI as Id, 1)]);
        assert_eq!(it::drops_by(TOGE, 1, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(TOGE as Id, 1)]);
    }
}

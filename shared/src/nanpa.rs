//! Les épaves de kitamaebune (les épaves de Minecraft, shipwreck et shipwreck_beached) et le coffre des wakō, le
//! trésor que les pirates ont enterré sur une plage (buried_treasure).
//!
//! Le kitamaebune est le grand voilier de commerce de la mer du Japon : coque à fond plat, haut château de poupe
//! (le tomoya), un seul mât et sa voile carrée de bandes de coton, grand gouvernail suspendu. Comme dans Minecraft,
//! l'épave se présente de vingt façons au fond de la mer (droite, couchée sur le flanc ou retournée, entière ou
//! brisée en deux, avec son mât, intacte ou rongée) et de onze sur les plages, à demi enfouie. Ses trois coffres :
//! les vivres à la proue, la carte et le trésor à la poupe. La carte de l'épave mène au coffre des wakō.
use crate::blocks::{AIR, B, CHEST};
use crate::items::{self, Slot, Stack};
use crate::util::{hash, Rng};
use crate::woods;

/// Les tables de butin (meta du coffre) : la carte, les vivres, le trésor de l'épave ; le coffre des wakō.
pub const LOOT_MAP: u8 = 17;
pub const LOOT_SUPPLY: u8 = 18;
pub const LOOT_TREASURE: u8 = 19;
pub const LOOT_WAKO: u8 = 20;

/// La boîte de l'épave, en coordonnées de la pièce : la proue vers +z, le gouvernail en z = -1.
pub const LO: [i32; 3] = [-8, -1, -1];
pub const HI: [i32; 3] = [8, 17, 28];

/// La pose de l'épave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    /// Droite sur sa quille.
    Upright,
    /// Couchée sur le flanc bâbord.
    Sideways,
    /// Retournée, la quille en l'air.
    Upside,
}

/// Ce qui reste du navire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Full,
    /// La proue seule (fronthalf).
    Front,
    /// La poupe seule (backhalf).
    Back,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Variant {
    pub pose: Pose,
    pub part: Part,
    pub mast: bool,
    pub degraded: bool,
}

const fn v(pose: Pose, part: Part, mast: bool, degraded: bool) -> Variant {
    Variant { pose, part, mast, degraded }
}

/// Les vingt épaves du fond de la mer (ShipwreckPieces.STRUCTURE_LOCATION_OCEAN) : dix intactes, puis les mêmes
/// rongées.
pub const VARIANTS: [Variant; 20] = [
    v(Pose::Upright, Part::Full, true, false),
    v(Pose::Upside, Part::Full, false, false),
    v(Pose::Upside, Part::Front, false, false),
    v(Pose::Upside, Part::Back, false, false),
    v(Pose::Sideways, Part::Full, false, false),
    v(Pose::Sideways, Part::Front, false, false),
    v(Pose::Sideways, Part::Back, false, false),
    v(Pose::Upright, Part::Full, false, false),
    v(Pose::Upright, Part::Front, false, false),
    v(Pose::Upright, Part::Back, false, false),
    v(Pose::Upright, Part::Full, true, true),
    v(Pose::Upside, Part::Full, false, true),
    v(Pose::Upside, Part::Front, false, true),
    v(Pose::Upside, Part::Back, false, true),
    v(Pose::Sideways, Part::Full, false, true),
    v(Pose::Sideways, Part::Front, false, true),
    v(Pose::Sideways, Part::Back, false, true),
    v(Pose::Upright, Part::Full, false, true),
    v(Pose::Upright, Part::Front, false, true),
    v(Pose::Upright, Part::Back, false, true),
];

/// Les onze épaves des plages (STRUCTURE_LOCATION_BEACHED) : jamais retournées, rongées seulement debout.
pub const BEACHED: [u8; 11] = [0, 4, 5, 6, 7, 8, 9, 10, 17, 18, 19];

/// Les bois des épaves (les gabarits de Minecraft mêlent chêne, sapin, chêne noir, acajou, bouleau et acacia).
const WOODS: [woods::Essence; 6] = [woods::HINOKI, woods::SUGI, woods::KEYAKI, woods::KUSU, woods::SHIRAKABA, woods::MATSU];

/// La demi-largeur de la coque (le bordé) à la station `z` ; -1 hors du navire.
fn half(z: i32) -> i32 {
    match z {
        0..=1 => 3,
        2..=18 => 4,
        19..=21 => 3,
        22..=23 => 2,
        24..=25 => 1,
        26..=27 => 0,
        _ => -1,
    }
}

/// Le fond de la coque : plat au milieu, relevé vers la proue et un peu à la poupe.
fn bottom(z: i32) -> i32 {
    match z {
        0..=1 => 1,
        2..=21 => 0,
        22..=23 => 1,
        24 => 2,
        25 => 3,
        26 => 4,
        _ => 5,
    }
}

/// Le plat-bord : bas au milieu, relevé au château de poupe et à la proue.
fn rail(z: i32) -> i32 {
    match z {
        0..=5 => 7,
        6..=20 => 5,
        21..=23 => 6,
        _ => 7,
    }
}

/// Où sont les coffres (coordonnées du navire) et leurs tables.
pub const CHESTS: [([i32; 3], u8); 3] = [([0, 1, 20], LOOT_SUPPLY), ([1, 2, 2], LOOT_MAP), ([-1, 2, 3], LOOT_TREASURE)];

/// Une case du navire debout, en coordonnées du navire (x en travers, y vers le haut depuis la quille, z de la poupe
/// à la proue). `Some(AIR)` : le vide de la coque (l'eau sous la mer).
fn ship(x: i32, y: i32, z: i32, mast: bool, wood: woods::Essence, trim: woods::Essence, r: u32) -> Option<(B, u8)> {
    let planks = (woods::planks(wood), 0);
    let log_y = (woods::id(woods::LOG, trim), 0);
    let log_z = (woods::id(woods::LOG, trim), woods::AXIS_Z);
    let log_x = (woods::id(woods::LOG, trim), woods::AXIS_X);
    // Le mât, sa vergue et la voile de bandes de coton (blanches, une bande sombre toutes les trois).
    if mast && (x, z) == (0, 12) && (1..=16).contains(&y) {
        return Some(log_y);
    }
    if mast && z == 12 && y == 15 && x.abs() <= 5 {
        return Some(log_x);
    }
    if mast && z == 13 && (7..=14).contains(&y) && x.abs() <= 4 {
        return (r % 9 != 0).then_some((crate::dyes::wool(if x.rem_euclid(3) == 1 { 8 } else { 0 }), 0));
    }
    // Le gouvernail, suspendu derrière la poupe ; l'étrave, dressée au bout de la proue.
    if z == -1 {
        return match (x, y) {
            (0, 0..=3) => Some(planks),
            (0, 4..=7) => Some(log_y),
            _ => None,
        };
    }
    if z == 28 {
        return (x == 0 && (6..=8).contains(&y)).then_some(log_y);
    }
    let w = half(z);
    if w < 0 || x.abs() > w {
        return None;
    }
    let (b, top) = (bottom(z), rail(z));
    // Le château de poupe (le tomoya) : sa cabine sur le pont haut, son toit de demi-planchers.
    if (0..=5).contains(&z) && y > top {
        let room = (0..=4).contains(&z) && x.abs() <= 2;
        return match y {
            8 | 9 if room && (x.abs() == 2 || z == 0 || z == 4) => Some(if (x, z) == (0, 4) { (AIR, 0) } else if x.abs() == 2 && z == 2 && y == 9 { (AIR, 0) } else { planks }),
            8 | 9 if room => Some((AIR, 0)),
            10 if x.abs() <= 3 => Some((woods::slab(wood), 0)),
            _ => None,
        };
    }
    if y < b || y > top {
        return None;
    }
    let wall = if y == b + 1 { w - 1 } else { w };
    if y == b {
        return (x.abs() <= (w - 1).max(0)).then_some(planks);
    }
    if x.abs() > wall {
        return None;
    }
    if x.abs() == wall {
        return Some(if y == top { log_z } else { planks });
    }
    // Le pont du milieu, ses deux écoutilles ; le pont haut de la poupe ; le gaillard d'avant.
    let deck = match z {
        0..=5 => y == 7,
        6..=20 => y == 4 && !(((9..=10).contains(&z) || (16..=17).contains(&z)) && (-1..=0).contains(&x)),
        _ => y == top - 1,
    };
    if deck {
        return Some(planks);
    }
    // Les coffres.
    for (at, table) in CHESTS {
        if at == [x, y, z] {
            return Some((CHEST, table));
        }
    }
    // Un tronçon du mât qui traverse la cale quand le mât est tombé.
    if !mast && (x, z) == (0, 12) && y <= 5 {
        return Some(log_y);
    }
    Some((AIR, 0))
}

/// Une case de l'épave, en coordonnées de la pièce (la proue vers +z) : la pose, la part et l'usure de la variante
/// `variant` (un indice de `VARIANTS`). `Some(AIR)` : le creux de la coque, à remplir d'eau sous la mer.
pub fn cell(x: i32, y: i32, z: i32, variant: u8, seed: u32) -> Option<(B, u8)> {
    let v = VARIANTS[variant as usize % VARIANTS.len()];
    let (wood, trim) = (WOODS[(seed % 6) as usize], WOODS[((seed >> 4) % 6) as usize]);
    // Des coordonnees de la piece a celles du navire.
    let (sx, sy, sz) = match v.pose {
        Pose::Upright => (x, y, z),
        Pose::Upside => (x, 10 - y, z),
        Pose::Sideways => (y - 4, x + 4, z),
    };
    if v.pose == Pose::Sideways && !(-4..=4).contains(&sx) {
        return None;
    }
    // La cassure, en dents de scie.
    let jag = (hash(sx, sy, 0, seed) % 3) as i32;
    match v.part {
        Part::Front if sz < 11 + jag => return None,
        Part::Back if sz > 14 - jag => return None,
        _ => {}
    }
    let r = hash(sx, sy, sz, seed);
    let (b, m) = ship(sx, sy, sz, v.mast && v.pose == Pose::Upright, wood, trim, r)?;
    // L'epave rongee : un bloc sur quatre a disparu (jamais les coffres).
    if v.degraded && b != AIR && b != CHEST && r % 4 == 0 {
        return Some((AIR, 0));
    }
    // Couchee ou retournee, le bois change de sens et les demi-planchers deviennent des planches.
    let m = match (v.pose, woods::form(b)) {
        (Pose::Sideways, Some(woods::LOG)) => match m {
            0 => woods::AXIS_X,
            woods::AXIS_X => 0,
            m => m,
        },
        _ => m,
    };
    let b = if v.pose != Pose::Upright && woods::form(b) == Some(woods::SLAB) { woods::planks(wood) } else { b };
    Some((b, m))
}

/// Une entrée de table : (objet, minimum, maximum, poids).
pub(crate) type Entry = (items::Id, i32, i32, i32);

/// `rolls` tirages au poids dans `pool` (un objet 0 : un tirage pour rien), chacun dans une case libre au hasard ;
/// les objets de `enchant` portent un enchantement au hasard (enchant_randomly).
pub(crate) fn pool_with(slots: &mut [Slot], rng: &mut Rng, rolls: i32, pool: &[Entry], enchant: &[items::Id]) {
    let total: i32 = pool.iter().map(|e| e.3).sum();
    for _ in 0..rolls {
        let mut k = rng.range(0, total);
        let Some(&(id, lo, hi, _)) = pool.iter().find(|e| {
            k -= e.3;
            k < 0
        }) else {
            continue;
        };
        if id == 0 {
            continue;
        }
        let mut st = Stack::new(id, rng.range(lo, hi + 1).min(items::max_stack(id) as i32) as u8);
        if enchant.contains(&id) {
            st.ench = if id == items::MAKIMONO { crate::ench::random_any(rng.range(0, i32::MAX) as u64) } else { crate::ench::with_levels(id, rng.range(1, 31) as u32, rng.range(0, i32::MAX) as u64) };
        }
        if id == items::AYASHI_JIRU {
            // G90 : l'ayashii-jiru des vivres porte l'un de six effets (SetStewEffectFunction) : vision nocturne et
            // saut de 7 a 10 s, faiblesse de 6 a 8, cecite de 5 a 7, poison de 10 a 20 ; la satiete, instantanee, de 7
            // a 10 ticks.
            use crate::effects as fx;
            let (k, lo, hi, scale) = [(fx::NIGHT_VISION, 7, 10, 20), (fx::JUMP_BOOST, 7, 10, 20), (fx::WEAKNESS, 6, 8, 20), (fx::BLINDNESS, 5, 7, 20), (fx::POISON, 10, 20, 20), (fx::SATURATION, 7, 10, 1)][rng.range(0, 6) as usize];
            st.art = (k as u64 + 1) | ((rng.range(lo, hi + 1) * scale) as u64) << 8;
        }
        if id == items::EZU_SHIRO && hi > 1 {
            // La carte au tresor : un ezu vierge marque, que le serveur trace a la premiere occasion.
            st = Stack { art: crate::ezu::TREASURE, ..Stack::new(items::EZU_SHIRO, 1) };
        }
        let free: Vec<usize> = (0..slots.len()).filter(|i| slots[*i].is_none()).collect();
        if let Some(&i) = free.get(rng.range(0, free.len().max(1) as i32) as usize) {
            slots[i] = Some(st);
        }
    }
}

fn pool(slots: &mut [Slot], rng: &mut Rng, rolls: i32, entries: &[Entry]) {
    pool_with(slots, rng, rolls, entries, &[]);
}

/// La carte au tresor dans une table : un ezu vierge que `pool` marque (le maximum de 2 la distingue de l'ezu
/// vierge ordinaire).
pub const TREASURE_MAP: Entry = (items::EZU_SHIRO, 1, 2, 1);

/// Le gabarit maki-e de la côte, deux d'un coup, une fois sur six (le dernier pool des trois coffres de l'épave).
fn coast(slots: &mut [Slot], rng: &mut Rng) {
    pool(slots, rng, 1, &[(0, 0, 0, 5), (crate::makie::template(crate::makie::COAST), 2, 2, 1)]);
}

/// Le butin des coffres de l'épave et du coffre des wakō, aux tables de Minecraft (shipwreck_map, shipwreck_supply,
/// shipwreck_treasure, buried_treasure) ; rien pour une autre table.
pub fn loot(table: u8, rng: &mut Rng) -> Option<Vec<Slot>> {
    let mut slots: Vec<Slot> = vec![None; 27];
    let s = &mut slots;
    match table {
        LOOT_MAP => {
            pool(s, rng, 1, &[TREASURE_MAP]);
            pool(s, rng, 3, &[(items::HOIBAN, 1, 1, 1), (items::EZU_SHIRO, 1, 1, 1), (items::WADOKEI, 1, 1, 1), (items::WASHI, 1, 10, 20), (items::FEATHER, 1, 5, 10), (items::BOOK, 1, 5, 5)]);
            coast(s, rng);
        }
        LOOT_SUPPLY => {
            let n = rng.range(3, 11);
            let leather = |part| items::armor_id(part, 0);
            pool_with(
                s,
                rng,
                n,
                &[
                    (items::WASHI, 1, 12, 8),
                    (items::SOY_BEANS, 2, 6, 7),
                    (crate::blocks::MOSS as items::Id, 1, 4, 7),
                    (items::SOJA_NOIRCI, 2, 6, 7),
                    (items::CARROT_ITEM, 4, 8, 7),
                    (items::WHEAT_ITEM, 8, 21, 7),
                    (items::AYASHI_JIRU, 1, 1, 10),
                    (items::COAL, 2, 8, 6),
                    (items::ROTTEN, 5, 24, 5),
                    (crate::blocks::KABOCHA as items::Id, 1, 3, 2),
                    (crate::blocks::BAMBOO as items::Id, 1, 3, 2),
                    (items::SPORE, 1, 5, 3),
                    (crate::blocks::EXPLOSIVE as items::Id, 1, 2, 1),
                    (leather(0), 1, 1, 3),
                    (leather(1), 1, 1, 3),
                    (leather(2), 1, 1, 3),
                    (leather(3), 1, 1, 3),
                ],
                &[leather(0), leather(1), leather(2), leather(3)],
            );
            coast(s, rng);
        }
        LOOT_TREASURE => {
            let n = rng.range(3, 7);
            pool(s, rng, n, &[(items::IRON_INGOT, 1, 5, 90), (items::GOLD_INGOT, 1, 5, 10), (items::KOBAN, 1, 5, 40), (items::DIAMOND, 1, 1, 5), (items::XP_BOTTLE, 1, 1, 5)]);
            let n = rng.range(2, 6);
            pool(s, rng, n, &[(items::IRON_NUGGET, 1, 10, 50), (items::GOLD_NUGGET, 1, 10, 10), (items::GUNJO, 1, 10, 20)]);
            coast(s, rng);
        }
        LOOT_WAKO => {
            pool(s, rng, 1, &[(items::UMI_KOKORO, 1, 1, 1)]);
            let n = rng.range(5, 9);
            pool(s, rng, n, &[(items::IRON_INGOT, 1, 4, 20), (items::GOLD_INGOT, 1, 4, 10), (crate::blocks::EXPLOSIVE as items::Id, 1, 2, 5)]);
            let n = rng.range(1, 4);
            pool(s, rng, n, &[(items::KOBAN, 4, 8, 5), (items::DIAMOND, 1, 2, 5), (items::RYUGU_TAMA, 1, 5, 5)]);
            let n = rng.range(0, 2);
            pool(s, rng, n, &[(items::armor_id(1, 0), 1, 1, 1), (items::tool_id(items::SWORD, 2), 1, 1, 1)]);
            pool(s, rng, 2, &[(items::COOKED_FISH, 2, 4, 1)]);
        }
        _ => return None,
    }
    omugai_yoroi(s, rng);
    Some(slots)
}

/// G23 : l'armure d'ōmugai, tirée en dernier dans les coffres de la mer (épave, wakō, torii engloutis) : un tirage sur
/// 185, rien 148 fois, akagane 20, fer 10, or 5, diamant 2 (le dernier pool de ces tables dans Minecraft).
pub(crate) fn omugai_yoroi(slots: &mut [Slot], rng: &mut Rng) {
    pool(
        slots,
        rng,
        1,
        &[(0, 0, 0, 148), (items::OMUGAI_YOROI_COPPER, 1, 1, 20), (items::OMUGAI_YOROI_IRON, 1, 1, 10), (items::OMUGAI_YOROI_GOLD, 1, 1, 5), (items::OMUGAI_YOROI_DIAMOND, 1, 1, 2)],
    );
}

/// Où le coffre des wakō s'enterre dans sa colonne (BuriedTreasurePieces) : en descendant du fond, à la première case
/// posée sur de la pierre ou du grès (le bas du sable de la plage). `get` donne le bloc d'une hauteur.
pub fn wako_depth(get: impl Fn(i32) -> B, top: i32) -> Option<i32> {
    (3..=top).rev().find(|y| {
        let below = get(y - 1);
        below == crate::blocks::STONE || crate::ishi::of(below).is_some_and(|(f, form)| form == crate::ishi::BLOCK && matches!(f, crate::ishi::SAGAN | crate::ishi::MIKAGE | crate::ishi::SENRYOKU | crate::ishi::ANZAN))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E7e : les épaves (pose, cassure, coffres) et les tables de butin.
    #[test]
    fn the_wrecks_and_their_loot() {
        let count = |variant: u8, b: B| {
            let mut n = 0;
            for x in LO[0]..=HI[0] {
                for y in LO[1]..=HI[1] {
                    for z in LO[2]..=HI[2] {
                        if cell(x, y, z, variant, 7).is_some_and(|c| c.0 == b) {
                            n += 1;
                        }
                    }
                }
            }
            n
        };
        // Entiere : trois coffres ; la proue, les vivres ; la poupe, la carte et le tresor.
        for (variant, chests) in [(0, 3), (7, 3), (8, 1), (9, 2), (1, 3), (2, 1), (4, 3), (6, 2), (17, 3)] {
            assert_eq!(count(variant, CHEST), chests, "variante {variant}");
        }
        // Le mat et la voile de la premiere, pas de la huitieme.
        let wool = crate::dyes::wool(0);
        assert!(count(0, wool) > 30);
        assert_eq!(count(7, wool), 0);
        // Rongee : moins de planches.
        let planks = woods::planks(WOODS[7 % 6]);
        assert!(count(17, planks) < count(7, planks) * 9 / 10);
        // Retournee, le pont en bas et la quille en haut ; couchee, le navire tient dans la boite.
        assert_eq!(cell(0, 10, 10, 1, 7).map(|c| c.0), Some(planks));
        assert!(count(4, planks) > 100);
        // Les tables.
        let mut rng = Rng::new(3);
        let map = loot(LOOT_MAP, &mut rng).unwrap();
        assert!(map.iter().flatten().any(|s| s.id == items::EZU_SHIRO && s.art == crate::ezu::TREASURE));
        let wako = loot(LOOT_WAKO, &mut rng).unwrap();
        assert!(wako.iter().flatten().any(|s| s.id == items::UMI_KOKORO));
        let supply = loot(LOOT_SUPPLY, &mut rng).unwrap();
        assert!(supply.iter().flatten().count() >= 2);
        assert!((0..40).flat_map(|_| loot(LOOT_TREASURE, &mut rng).unwrap()).flatten().any(|s| s.id == items::IRON_INGOT));
        assert!(loot(3, &mut rng).is_none());
        // G23 : l'armure d'omugai, 37 fois sur 185 (un cinquieme), plus souvent d'akagane que de diamant.
        let mut worn = |id| (0..2000).filter(|_| loot(LOOT_SUPPLY, &mut Rng::new(rng.range(0, 1 << 30) as u64)).unwrap().iter().flatten().any(|s| s.id == id)).count();
        let (copper, diamond) = (worn(items::OMUGAI_YOROI_COPPER), worn(items::OMUGAI_YOROI_DIAMOND));
        assert!((150..300).contains(&copper) && diamond < copper / 4, "{copper} {diamond}");
        // G90 : le soja noirci (la pomme de terre empoisonnee) et l'ayashii-jiru a l'un de six effets.
        let many: Vec<_> = (0..200).flat_map(|_| loot(LOOT_SUPPLY, &mut rng).unwrap()).flatten().collect();
        assert!(many.iter().any(|s| s.id == items::SOJA_NOIRCI) && many.iter().any(|s| s.id == items::SOY_BEANS));
        let stews: std::collections::HashSet<_> = many.iter().filter(|s| s.id == items::AYASHI_JIRU).map(|s| crate::ayashi::effect(s.art).unwrap().kind).collect();
        assert_eq!(stews.len(), 6, "{stews:?}");
        assert!(many.iter().filter(|s| s.id == items::AYASHI_JIRU).all(|s| (7..=400).contains(&crate::ayashi::effect(s.art).unwrap().ticks)));
        // Le coffre des wako, au bas du sable.
        let col = |y: i32| if y < 60 { crate::blocks::STONE } else if y <= 64 { crate::blocks::SAND } else { crate::blocks::AIR };
        assert_eq!(wako_depth(col, 64), Some(60));
    }
}

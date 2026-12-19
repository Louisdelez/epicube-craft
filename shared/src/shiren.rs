//! Le dōjō des épreuves, ses blocs et ses regles (E7d : trial_spawner, vault, heavy_core, trial_key et
//! ominous_trial_key de Minecraft 26.3) :
//! - l'autel des épreuves (le générateur d'épreuve) : un joueur en survie a 14 blocs, qui le voit, l'eveille ; il fait
//!   naitre sa creature toutes les secondes dans un rayon de 4 blocs, six en tout (deux de plus par joueur de plus),
//!   trois a la fois (un demi de plus par joueur) ; quand toutes sont vaincues, il rend a chaque joueur venu une clé
//!   (une fois sur deux) ou de quoi manger, puis dort trente minutes ;
//! - le présage de l'épreuve : un joueur au mauvais présage qu'il voit le change en présage de l'épreuve (15 minutes par
//!   niveau) ; un autel qui voit un joueur au présage de l'épreuve devient maudit : plus de creatures (le double pour
//!   celles qui ne s'arment pas), une de plus a la fois, armees ; toutes les huit secondes, des ofuda tombent sur les
//!   joueurs et les creatures ; il rend une clé maudite (trois fois sur dix) ou de quoi reprendre des forces ;
//! - le coffre scellé (le coffre-fort) : une clé du dōjō l'ouvre une fois pour chaque joueur (il se souvient de 128) ;
//!   il rend deux a cinq lots, un toutes les secondes ; le coffre scellé maudit veut une clé maudite ;
//! - le cœur de fer (heavy_core) : 10 a casser, 1 200 aux explosions, il se rend toujours ; avec un manche de kama, il
//!   fait le tetsubō dans la generation 2.
use crate::blocks::B;
use crate::items::{self, Id, Stack};
use crate::util::Rng;

/// L'autel des épreuves, le coffre scellé, le cœur de fer, apres l'ardoise scellee.
pub const SHIREN: B = crate::kurayami::END;
pub const HOKO: B = SHIREN + 1;
pub const KAKU: B = SHIREN + 2;
/// Fin (exclue).
pub const END: B = SHIREN + 3;

/// La clé du dōjō et la clé maudite, apres l'Œil de Ryūjin.
pub const KAGI: Id = crate::jingu::RYUJIN_ME + 1;
pub const KAGI_MAGA: Id = KAGI + 1;

/// Meta de l'autel : sa creature (indice dans `CONFIGS`) dans les cinq bits du bas, maudit (bit 5), son allure dans les
/// deux bits du haut (`look`).
pub const OMINOUS: u8 = 0x20;
/// L'allure de l'autel (ce que voit le client) : en attente, en eveil, qui rend ses lots, endormi.
pub const WAITING: u8 = 0;
pub const ACTIVE: u8 = 1;
pub const EJECTING: u8 = 2;
pub const COOLDOWN: u8 = 3;

pub fn config(m: u8) -> usize {
    ((m & 0x1F) as usize).min(CONFIGS.len() - 1)
}

pub fn ominous(m: u8) -> bool {
    m & OMINOUS != 0
}

pub fn look(m: u8) -> u8 {
    m >> 6
}

pub fn with_look(m: u8, look: u8) -> u8 {
    (m & 0x3F) | (look << 6)
}

pub fn spawner_meta(config: usize, ominous: bool) -> u8 {
    config as u8 | if ominous { OMINOUS } else { 0 }
}

/// Meta du coffre scellé : son sens (indice dans `signal::DIRS4`) dans les deux bits du bas, maudit (bit 2), son allure
/// dans les bits 3 et 4.
pub const VAULT_OMINOUS: u8 = 4;
pub const V_INACTIVE: u8 = 0;
pub const V_ACTIVE: u8 = 1;
pub const V_UNLOCKING: u8 = 2;
pub const V_EJECTING: u8 = 3;

pub fn vault_meta(facing: u8, ominous: bool, state: u8) -> u8 {
    (facing & 3) | if ominous { VAULT_OMINOUS } else { 0 } | (state & 3) << 3
}

pub fn vault_state(m: u8) -> u8 {
    (m >> 3) & 3
}

pub fn vault_ominous(m: u8) -> bool {
    m & VAULT_OMINOUS != 0
}

/// Les reglages d'un autel (les `trial_spawner/trial_chamber/*`) : sa creature (petite pour l'oni enfant), le total a
/// vaincre et ce qu'ajoute chaque joueur de plus, combien a la fois et ce qu'ajoute chaque joueur, l'intervalle.
#[derive(Clone, Copy, Debug)]
pub struct Config {
    pub kind: crate::mobs::Espece,
    pub baby: bool,
    pub total: f32,
    pub total_pp: f32,
    pub simultaneous: f32,
    pub simultaneous_pp: f32,
    pub interval: u32,
}

const fn c(kind: crate::mobs::Espece, baby: bool, total: f32, total_pp: f32, simultaneous: f32, simultaneous_pp: f32, interval: u32) -> Config {
    Config { kind, baby, total, total_pp, simultaneous, simultaneous_pp, interval }
}

/// Les autels du dōjō : le kamaitachi (breeze) ; les melees (oni, suna-oni, tsuchigumo) ; les petits (oni enfant,
/// jorōgumo, ishi-mushi, nuppeppo) ; les archers (samourai squelette, yuki-bushi, doro-bushi) ; les archers lents.
pub const CONFIGS: [Config; 14] = {
    use crate::mobs as mk;
    [
        c(mk::KAMAITACHI, false, 2.0, 1.0, 1.0, 0.5, 20),
        c(mk::ZOMBIE, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::SUNA_ONI, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::SPIDER, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::ZOMBIE, true, 6.0, 2.0, 2.0, 0.5, 20),
        c(mk::JOROGUMO, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::ISHI_MUSHI, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::NUPPEPPO, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::SKELETON, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::YUKI_BUSHI, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::DORO_BUSHI, false, 6.0, 2.0, 3.0, 0.5, 20),
        c(mk::SKELETON, false, 6.0, 2.0, 4.0, 2.0, 160),
        c(mk::YUKI_BUSHI, false, 6.0, 2.0, 4.0, 2.0, 160),
        c(mk::DORO_BUSHI, false, 6.0, 2.0, 4.0, 2.0, 160),
    ]
};

/// Les groupes d'autels, pour le dōjō : kamaitachi, melees, petits, archers, archers lents.
pub const BREEZE: usize = 0;
pub const MELEE: [usize; 3] = [1, 2, 3];
pub const SMALL: [usize; 4] = [4, 5, 6, 7];
pub const RANGED: [usize; 3] = [8, 9, 10];
pub const SLOW_RANGED: [usize; 3] = [11, 12, 13];

/// La portee de l'eveil, le rayon des naissances, le sommeil (30 minutes), l'attente avant les lots, l'intervalle des
/// lots, l'intervalle des ofuda maudits, la distance qui fait perdre une creature, le retour d'un autel maudit qui dort.
pub const RANGE: f64 = 14.0;
pub const SPAWN_RANGE: i32 = 4;
pub const COOLDOWN_TICKS: u64 = 36000;
pub const EJECT_DELAY: u64 = 40;
pub const EJECT_EVERY: u64 = 30;
pub const OMEN_ITEMS_EVERY: u64 = 160;
pub const LOST: f64 = 47.0;
/// Le présage de l'épreuve : 15 minutes par niveau du mauvais présage.
pub const OMEN_TICKS_PER_LEVEL: u32 = 15 * 60 * 20;

/// Les creatures qui portent une armure quand l'autel est maudit ; les autres viennent deux fois plus nombreuses.
pub fn wears_gear(kind: crate::mobs::Espece) -> bool {
    use crate::mobs as mk;
    matches!(kind, mk::ZOMBIE | mk::SUNA_ONI | mk::SKELETON | mk::YUKI_BUSHI | mk::DORO_BUSHI)
}

/// Combien de creatures a vaincre pour `players` joueurs.
pub fn total(c: &Config, players: u32, ominous: bool) -> u32 {
    let n = (c.total + c.total_pp * players.saturating_sub(1) as f32).floor() as u32;
    if ominous && !wears_gear(c.kind) {
        n * 2
    } else {
        n
    }
}

/// Combien a la fois.
pub fn simultaneous(c: &Config, players: u32, ominous: bool) -> u32 {
    (c.simultaneous + c.simultaneous_pp * players.saturating_sub(1) as f32).floor() as u32 + ominous as u32
}

fn pick<T: Copy>(rng: &mut Rng, table: &[(T, i32)]) -> T {
    let total: i32 = table.iter().map(|e| e.1).sum();
    let mut k = rng.range(0, total);
    for (v, w) in table {
        k -= w;
        if k < 0 {
            return *v;
        }
    }
    table[0].0
}

fn n(rng: &mut Rng, id: Id, lo: i32, hi: i32) -> Stack {
    Stack::new(id, rng.range(lo, hi + 1).min(items::max_stack(id) as i32) as u8)
}

/// Ce que l'autel rend a un joueur : la clé (une fois sur deux) ou de quoi manger ; maudit, la clé maudite (trois fois
/// sur dix) ou de quoi reprendre des forces.
pub fn reward(rng: &mut Rng, ominous: bool) -> Stack {
    use crate::potion::{stack as fiole, REGENERATION, STRENGTH, SWIFTNESS};
    if !ominous {
        return match pick(rng, &[(0, 10), (1, 3), (2, 3), (3, 2), (4, 1), (5, 1)]) {
            0 => Stack::new(KAGI, 1),
            1 => n(rng, items::BREAD, 1, 3),
            2 => Stack::new(items::YAKITORI, 1),
            3 => n(rng, items::EDAMAME, 1, 3),
            4 => fiole(items::POTION, REGENERATION),
            _ => fiole(items::POTION, SWIFTNESS),
        };
    }
    match pick(rng, &[(0, 30), (1, 21), (2, 21), (3, 14), (4, 7), (5, 7)]) {
        0 => Stack::new(KAGI_MAGA, 1),
        1 => n(rng, items::EDAMAME, 2, 4),
        2 => n(rng, items::COOKED_MEAT, 1, 2),
        3 => n(rng, items::GOLDEN_DAIKON, 1, 2),
        4 => fiole(items::POTION, REGENERATION),
        _ => fiole(items::POTION, STRENGTH),
    }
}

/// Un makimono qui porte cet enchantement a ce niveau.
fn scroll(e: u8, level: u8) -> Stack {
    Stack { ench: crate::ench::Ench::NONE.with(e, level), ..Stack::new(items::MAKIMONO, 1) }
}

/// Un objet enchante au niveau `levels`.
fn enchanted(rng: &mut Rng, id: Id, levels: u32) -> Stack {
    Stack { ench: crate::ench::with_levels(id, levels, rng.range(0, i32::MAX) as u64), ..Stack::new(id, 1) }
}

/// Un makimono des chambres d'épreuves : un des enchantements que le dōjō aime (Tranchant, Châtiment, Fléau, Efficacité,
/// Solidité, Protection contre les projectiles, Puissance, Frappe, ou Densité, Brèche, Rafale).
fn trial_scroll(rng: &mut Rng) -> Stack {
    use crate::ench::*;
    let (e, max) = pick(rng, &[((SHARPNESS, 5), 1), ((SMITE, 5), 1), ((BANE_OF_ARTHROPODS, 5), 1), ((EFFICIENCY, 5), 1), ((UNBREAKING, 3), 1), ((PROJECTILE_PROTECTION, 4), 1), ((POWER, 5), 1), ((PUNCH, 2), 1), ((DENSITY, 5), 1), ((BREACH, 4), 1), ((WIND_BURST, 3), 1)]);
    scroll(e, rng.range(1, max as i32 + 1) as u8)
}

/// Ce que rend le coffre scellé (chests/trial_chambers/reward et reward_ominous) : un lot unique (le plus souvent rien),
/// puis un lot rare (huit fois sur dix), puis une a trois communes (une de plus sans lot rare).
pub fn vault_loot(rng: &mut Rng, ominous: bool) -> Vec<Stack> {
    use crate::potion::{stack as fiole, POISON, STRONG_SLOWNESS};
    let mut out = Vec::new();
    let bottle = |rng: &mut Rng, lo: i32, hi: i32| Stack { art: rng.range(lo, hi + 1) as u64 - 1, ..Stack::new(items::OMINOUS_BOTTLE, 1) };
    let arrows = |rng: &mut Rng, p, lo: i32, hi: i32| Stack { n: rng.range(lo, hi + 1) as u8, ..fiole(items::TIPPED_ARROW, p) };
    // Le lot unique.
    let unique = if ominous {
        pick(rng, &[(0, 10), (1, 3), (2, 3), (3, 9), (4, 9), (5, 6)])
    } else {
        pick(rng, &[(0, 36), (6, 4), (7, 3), (8, 2), (9, 2), (10, 1)])
    };
    match unique {
        1 => out.push(Stack::new(KAKU as Id, 1)),
        2 => out.push(Stack::new(crate::chikuonki::id(17), 1)),
        3 => out.push(Stack::new(items::KIN_RINGO_KAMI, 1)),
        4 => out.push(Stack::new(crate::makie::template(crate::makie::FLOW), 1)),
        5 => out.extend(crate::nobori::katagami_of(crate::nobori::UZUMAKI).map(|id| Stack::new(id, 1))),
        6 => out.push(Stack::new(items::KIN_RINGO, 1)),
        7 => out.push(Stack::new(crate::makie::template(crate::makie::BOLT), 1)),
        8 => out.push(Stack::new(crate::chikuonki::id(16), 1)),
        9 => out.extend(crate::nobori::katagami_of(crate::nobori::KAZE).map(|id| Stack::new(id, 1))),
        10 => out.push(Stack::new(items::YARI, 1)),
        _ => {}
    }
    // Le lot rare.
    let rare = rng.chance(0.8);
    if rare {
        let st = if ominous {
            match pick(rng, &[(0, 300), (1, 145), (2, 116), (3, 240), (4, 240), (5, 87), (6, 180), (7, 180), (8, 180), (9, 120), (10, 120), (11, 120), (12, 60), (13, 58), (14, 29)]) {
                0 => Stack::new(crate::toro::KOBAN_BLOCK as Id, 1),
                1 => n(rng, items::KOBAN, 4, 10),
                2 => n(rng, items::KAZEDAMA, 8, 12),
                3 => Stack::new(crate::blocks::IRON_BLOCK as Id, 1),
                4 => enchanted(rng, items::DOKYU, 20),
                5 => arrows(rng, STRONG_SLOWNESS, 4, 12),
                6 => Stack::new(items::KIN_RINGO, 1),
                7 => enchanted(rng, items::armor_id(items::BODY, 4), 4),
                8 => enchanted(rng, items::tool_id(items::AXE, 3), 2),
                9 => scroll(crate::ench::WIND_BURST, rng.range(1, 4) as u8),
                10 => {
                    if rng.chance(0.5) {
                        scroll(crate::ench::BREACH, rng.range(1, 5) as u8)
                    } else {
                        scroll(crate::ench::DENSITY, rng.range(1, 6) as u8)
                    }
                }
                11 => trial_scroll(rng),
                12 => Stack::new(crate::blocks::DIAMOND_BLOCK as Id, 1),
                13 => n(rng, items::DIAMOND, 2, 3),
                _ => bottle(rng, 3, 5),
            }
        } else {
            match pick(rng, &[(0, 392), (1, 92), (2, 92), (3, 69), (4, 69), (5, 69), (6, 46), (7, 300), (8, 300), (9, 23), (10, 23), (11, 200), (12, 200), (13, 200), (14, 200), (15, 200), (16, 200), (17, 100), (18, 100)]) {
                0 => n(rng, items::KOBAN, 2, 4),
                1 => n(rng, items::ARROW, 2, 8),
                2 => arrows(rng, POISON, 2, 8),
                3 => n(rng, items::IRON_INGOT, 1, 4),
                4 => n(rng, items::KAZEDAMA, 1, 3),
                5 => n(rng, items::GREEN_TEA, 1, 2),
                6 => bottle(rng, 1, 2),
                7 => Stack { dur: rng.range(50, 250) as _, ..Stack::new(items::SHIELD, 1) },
                8 => enchanted(rng, items::YUMI, 20),
                9 => n(rng, items::KAZEDAMA, 4, 12),
                10 => n(rng, items::DIAMOND, 1, 2),
                11 => n(rng, items::GOLDEN_DAIKON, 1, 2),
                12 => enchanted(rng, items::DOKYU, 20),
                13 => enchanted(rng, items::tool_id(items::AXE, 2), 20),
                14 => enchanted(rng, items::armor_id(items::BODY, 2), 20),
                15 => {
                    if rng.chance(0.5) {
                        scroll(crate::ench::MENDING, 1)
                    } else {
                        let e = pick(rng, &[(crate::ench::RIPTIDE, 1), (crate::ench::LOYALTY, 1), (crate::ench::CHANNELING, 1), (crate::ench::IMPALING, 1)]);
                        scroll(e, 1)
                    }
                }
                16 => trial_scroll(rng),
                17 => enchanted(rng, items::tool_id(items::AXE, 3), 20),
                _ => enchanted(rng, items::armor_id(items::BODY, 4), 20),
            }
        };
        out.push(st);
    }
    // Les lots communs.
    for _ in 0..rng.range(1, 4) + (!rare) as i32 {
        let st = if ominous {
            match pick(rng, &[(0, 5), (1, 4), (2, 3), (3, 2), (4, 1)]) {
                0 => n(rng, items::KOBAN, 4, 10),
                1 => n(rng, items::KAZEDAMA, 8, 12),
                2 => arrows(rng, STRONG_SLOWNESS, 4, 12),
                3 => n(rng, items::DIAMOND, 2, 3),
                _ => bottle(rng, 3, 5),
            }
        } else {
            match pick(rng, &[(0, 1), (1, 4), (2, 4), (3, 4), (4, 3), (5, 3), (6, 3), (7, 2), (8, 1)]) {
                0 => n(rng, items::DIAMOND, 1, 2),
                1 => n(rng, items::ARROW, 2, 8),
                2 => arrows(rng, POISON, 2, 8),
                3 => n(rng, items::KOBAN, 2, 4),
                4 => n(rng, items::KAZEDAMA, 1, 3),
                5 => n(rng, items::GREEN_TEA, 1, 2),
                6 => n(rng, items::IRON_INGOT, 1, 4),
                7 => bottle(rng, 1, 2),
                _ => n(rng, items::KAZEDAMA, 4, 12),
            }
        };
        out.push(st);
    }
    out.truncate(5);
    out
}

/// Ce que lache un ofuda maudit au-dessus d'un joueur ou d'une creature : une fiole a brume (vent, suintement, tissage,
/// infestation, force, vitesse, chute lente), ou un projectile (ya, ya de poison, ya de lenteur IV, hidama, kazedama).
pub fn omen_item(rng: &mut Rng) -> Stack {
    use crate::potion::{stack as fiole, *};
    if rng.chance(0.5) {
        let p = [WIND_CHARGED, OOZING, WEAVING, INFESTED, STRENGTH, SWIFTNESS, SLOW_FALLING][rng.range(0, 7) as usize];
        return fiole(items::LINGERING_POTION, p);
    }
    match rng.range(0, 5) {
        0 => Stack::new(items::ARROW, 1),
        1 => fiole(items::TIPPED_ARROW, POISON),
        2 => fiole(items::TIPPED_ARROW, STRONG_SLOWNESS),
        3 => Stack::new(items::HIDAMA, 1),
        _ => Stack::new(items::KAZEDAMA, 1),
    }
}

/// Les coffres du dōjō : ceux des salles (supply) et ceux de la grande salle (entrance).
pub const LOOT_SUPPLY: u8 = 15;
pub const LOOT_ENTRANCE: u8 = 16;

/// Le cote du dōjō (de 0 a 63) et sa hauteur.
pub const SIZE: i32 = 64;
pub const HEIGHT: i32 = 13;

/// Les quatre salles d'épreuves : leur boite (x0, x1, z0, z1), le groupe de leurs autels, et le sens de leurs coffres
/// scellés (indice dans `signal::DIRS4`, vers le milieu de la salle).
pub const CHAMBERS: [(i32, i32, i32, i32, usize, u8); 4] = [(25, 38, 2, 15, 0, 2), (25, 38, 48, 61, 1, 3), (2, 15, 25, 38, 2, 0), (48, 61, 25, 38, 3, 1)];

/// L'autel de la salle `k`, a sa place `i` (0 ou 1).
fn chamber_spawner(k: usize, i: u32, seed: u32) -> u8 {
    let r = crate::util::hash(k as i32, 41, i as i32, seed);
    let group: &[usize] = match CHAMBERS[k].4 {
        0 => &MELEE,
        1 => &RANGED,
        2 => &SMALL,
        _ => &SLOW_RANGED,
    };
    spawner_meta(group[(r % group.len() as u32) as usize], false)
}

type Cell = Option<(B, u8)>;

/// Une case du dōjō des épreuves : coordonnees de 0 a 63, y de 0 (le plancher) a 13 ; hors des salles et des couloirs,
/// la roche reste. Au milieu, la grande salle (24 de cote, 12 de haut) : piliers d'ōya-ishi sculpte aux ampoules
/// d'akagane, estrade et autel du kamaitachi, deux coffres scellés au nord, deux maudits au sud, deux coffres
/// d'entree ; quatre couloirs de trois de large, plafond d'akagane et ampoules ; au bout, quatre salles d'épreuves
/// (14 de cote, 8 de haut) : deux autels, un coffre scellé et un maudit sur le mur du fond, un coffre de vivres.
pub fn dojo(x: i32, y: i32, z: i32, seed: u32) -> Cell {
    use crate::copper::{id as cu, BULB, CUT, GRATE};
    use crate::ishi::{block, OYA, OYA_BRIQUES, OYA_BRIQUES_SCULPTEES, OYA_POLI, OYA_SCULPTE};
    use crate::blocks::{AIR, CHEST};
    if !(0..SIZE).contains(&x) || !(0..SIZE).contains(&z) || !(0..=HEIGHT).contains(&y) {
        return None;
    }
    let s = |b: B| Some((b, 0u8));
    let bulb = Some((cu(BULB, 0, true), 1));
    let bricks = s(block(OYA_BRIQUES));
    let polished = s(block(OYA_POLI));
    // Les couloirs : du milieu de chaque cote de la grande salle a sa salle.
    let corridor = |a: i32, b: i32| -> Option<Cell> {
        // `a` : le travers (centre 31,5), `b` : le long ; vrai dans le couloir, mur compris.
        let off = a - 31;
        if !(-2..=2).contains(&off) || !(0..=5).contains(&y) {
            return None;
        }
        if off.abs() == 2 || y == 0 {
            return Some(if y == 0 { bricks } else { polished });
        }
        if y == 5 {
            return Some(if b % 4 == 0 { bulb } else { s(cu(CUT, 0, true)) });
        }
        Some(s(AIR))
    };
    let (in_hall, in_room) = ((20..=43).contains(&x) && (20..=43).contains(&z), CHAMBERS.iter().position(|c| (c.0..=c.1).contains(&x) && (c.2..=c.3).contains(&z)));
    if !in_hall && in_room.is_none() {
        // Les couloirs entre les salles.
        if (16..=19).contains(&z) || (44..=47).contains(&z) {
            return corridor(x, z).flatten();
        }
        if (16..=19).contains(&x) || (44..=47).contains(&x) {
            return corridor(z, x).flatten();
        }
        return None;
    }
    // Les portes des couloirs, au travers des murs.
    let door = |a: i32| (30..=32).contains(&a) && (1..=4).contains(&y);
    if in_hall {
        let edge_x = x == 20 || x == 43;
        let edge_z = z == 20 || z == 43;
        if (edge_x && door(z)) || (edge_z && door(x)) {
            return s(AIR);
        }
        if y == 0 {
            return if (x + z) % 4 == 0 && !edge_x && !edge_z { s(cu(CUT, 0, true)) } else { polished };
        }
        if y == HEIGHT {
            return if x % 4 == 0 && z % 4 == 0 { s(cu(GRATE, 0, true)) } else { polished };
        }
        if edge_x || edge_z {
            return if y == 6 { s(block(OYA_SCULPTE)) } else { bricks };
        }
        // Les quatre piliers et leurs ampoules.
        let pillar = |a: i32| (24..=25).contains(&a) || (38..=39).contains(&a);
        if pillar(x) && pillar(z) {
            return if y == 7 { bulb } else { s(block(OYA_BRIQUES_SCULPTEES)) };
        }
        // L'estrade et l'autel du kamaitachi.
        if (29..=34).contains(&x) && (29..=34).contains(&z) && y == 1 {
            return s(block(OYA_SCULPTE));
        }
        if (31..=32).contains(&x) && (31..=32).contains(&z) && y == 2 {
            return if (x, z) == (31, 31) { Some((SHIREN, spawner_meta(BREEZE, false))) } else { polished };
        }
        if y == 1 {
            match (x, z) {
                (27 | 36, 21) => return Some((HOKO, vault_meta(2, false, V_INACTIVE))),
                (27 | 36, 42) => return Some((HOKO, vault_meta(3, true, V_INACTIVE))),
                (21, 33) | (42, 30) => return Some((CHEST, LOOT_ENTRANCE)),
                _ => {}
            }
        }
        return s(AIR);
    }
    let k = in_room.unwrap();
    let (x0, x1, z0, z1, _, facing) = CHAMBERS[k];
    let h = 8;
    if y > h {
        return None;
    }
    let edge = x == x0 || x == x1 || z == z0 || z == z1;
    // La porte vers la grande salle.
    let toward = match k {
        0 => z == z1 && door(x),
        1 => z == z0 && door(x),
        2 => x == x1 && door(z),
        _ => x == x0 && door(z),
    };
    if toward {
        return s(AIR);
    }
    if y == 0 {
        return if !edge && (x + z) % 3 == 0 { s(cu(GRATE, 0, true)) } else { polished };
    }
    if y == h {
        return polished;
    }
    if edge {
        let along = if x == x0 || x == x1 { z } else { x };
        return if y == 4 && along % 5 == 0 { bulb } else { bricks };
    }
    if y == 1 {
        let (cx, cz) = ((x0 + x1) / 2, (z0 + z1) / 2);
        // Les deux autels, de part et d'autre du milieu.
        let across_x = matches!(k, 0 | 1);
        for (i, d) in [(0u32, -3), (1, 3)] {
            let q = if across_x { (cx + d, cz) } else { (cx, cz + d) };
            if (x, z) == q {
                return Some((SHIREN, chamber_spawner(k, i, seed)));
            }
        }
        // Les coffres scellés contre le mur du fond, tournes vers la salle.
        let far = match k {
            0 => [(cx - 2, z0 + 1), (cx + 2, z0 + 1)],
            1 => [(cx - 2, z1 - 1), (cx + 2, z1 - 1)],
            2 => [(x0 + 1, cz - 2), (x0 + 1, cz + 2)],
            _ => [(x1 - 1, cz - 2), (x1 - 1, cz + 2)],
        };
        if (x, z) == far[0] {
            return Some((HOKO, vault_meta(facing, false, V_INACTIVE)));
        }
        if (x, z) == far[1] {
            return Some((HOKO, vault_meta(facing, true, V_INACTIVE)));
        }
        if (x, z) == (x0 + 1, if matches!(k, 0) { z1 - 1 } else { z0 + 1 }) {
            return Some((CHEST, LOOT_SUPPLY));
        }
    }
    let _ = OYA;
    s(AIR)
}

/// G90 : les pieges et les jarres du dōjō de la generation 4. La table d'un lanceur est dans les bits 4 et 5 de sa
/// meta : les fleches du couloir, la table des salles, le seau d'eau ; une jarre haniwa garnie a le bit 2.
pub const TRAP_CORRIDOR: u8 = 1;
pub const TRAP_CHAMBER: u8 = 2;
pub const TRAP_WATER: u8 = 3;
pub const POT_LOOT: u8 = 4;

/// Ce que tient un lanceur du dōjō (dispensers/trial_chambers : corridor, chamber, water) : une pile.
pub fn trap_loot(table: u8, rng: &mut Rng) -> Stack {
    use crate::potion::{stack as fiole, HEALING, POISON, SLOWNESS, WEAKNESS};
    let potion = |rng: &mut Rng, id: Id, p| Stack { n: rng.range(2, 6).min(items::max_stack(id) as i32) as u8, ..fiole(id, p) };
    match table {
        TRAP_CORRIDOR => n(rng, items::ARROW, 4, 8),
        TRAP_WATER => Stack::new(items::WATER_BUCKET, 1),
        _ => match rng.range(0, 29) {
            0..=3 => Stack::new(items::WATER_BUCKET, 1),
            4..=7 => n(rng, items::ARROW, 4, 8),
            8..=13 => n(rng, items::SNOWBALL, 4, 8),
            14..=15 => n(rng, items::EGG, 4, 8),
            16..=21 => n(rng, items::HIDAMA, 4, 8),
            22 => potion(rng, items::SPLASH_POTION, SLOWNESS),
            23 => potion(rng, items::SPLASH_POTION, POISON),
            24 => potion(rng, items::SPLASH_POTION, WEAKNESS),
            25 => potion(rng, items::LINGERING_POTION, SLOWNESS),
            26 => potion(rng, items::LINGERING_POTION, POISON),
            27 => potion(rng, items::LINGERING_POTION, WEAKNESS),
            _ => potion(rng, items::LINGERING_POTION, HEALING),
        },
    }
}

/// Ce que tient une jarre du dōjō (pots/trial_chambers/corridor) : un tirage, au poids, sur 351.
pub fn pot_loot(rng: &mut Rng) -> Stack {
    match rng.range(0, 351) {
        0..=124 => n(rng, items::KOBAN, 1, 3),
        125..=224 => n(rng, items::ARROW, 2, 8),
        225..=324 => n(rng, items::IRON_INGOT, 1, 2),
        325..=334 => Stack::new(KAGI, 1),
        335..=339 => Stack::new(crate::chikuonki::id(18), 1),
        340..=344 => n(rng, items::DIAMOND, 1, 2),
        345..=349 => Stack::new(crate::toro::KOBAN_BLOCK as Id, 1),
        _ => Stack::new(crate::blocks::DIAMOND_BLOCK as Id, 1),
    }
}

/// Le lanceur d'un piege, tourne vers `d` (indice de `signal::DIRS6`), a sa table.
fn trap(d: u8, table: u8) -> Cell {
    Some((crate::blocks::DISPENSER, d | table << 4))
}

/// Une case du dōjō de la generation 4 : celle de `dojo`, et ses pieges et ses jarres. Dans chaque couloir, un
/// lanceur de fleches dans le mur que declenche la plaque de pierre devant lui, et une jarre en face ; dans chaque
/// salle, deux lanceurs dans les murs de cote, a la table des salles (ou au seau d'eau, une salle sur quatre), chacun
/// devant sa plaque, et deux jarres dans les coins du cote de la porte.
pub fn dojo4(x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let base = dojo(x, y, z, seed);
    if y != 1 || base.is_none() {
        return base;
    }
    let plate = Some((crate::blocks::STONE_PLATE, 0u8));
    let pot = Some((crate::haniwa::HANIWA, POT_LOOT));
    // Les couloirs : (lanceur, plaque, jarre, sens du tir).
    for (d, p, j, f) in [([33, 18], [32, 18], [30, 17], 1u8), ([33, 45], [32, 45], [30, 46], 1), ([18, 33], [18, 32], [17, 30], 5), ([45, 33], [45, 32], [46, 30], 5)] {
        if [x, z] == d {
            return trap(f, TRAP_CORRIDOR);
        }
        if [x, z] == p {
            return plate;
        }
        if [x, z] == j {
            return pot;
        }
    }
    for (k, &(x0, x1, z0, z1, _, _)) in CHAMBERS.iter().enumerate() {
        if !(x0..=x1).contains(&x) || !(z0..=z1).contains(&z) {
            continue;
        }
        let table = if crate::util::hash(k as i32, 90, 0, seed) % 4 == 0 { TRAP_WATER } else { TRAP_CHAMBER };
        let (xm, zm) = ((x0 + x1) / 2, (z0 + z1) / 2);
        // Les murs de cote : ceux qui ne portent ni la porte ni les coffres scellés.
        let sides: [([i32; 2], [i32; 2], u8); 2] = if k < 2 { [([x0, zm], [x0 + 1, zm], 0), ([x1, zm], [x1 - 1, zm], 1)] } else { [([xm, z0], [xm, z0 + 1], 4), ([xm, z1], [xm, z1 - 1], 5)] };
        for (d, p, f) in sides {
            if [x, z] == d {
                return trap(f, table);
            }
            if [x, z] == p {
                return plate;
            }
        }
        if [x, z] == [x1 - 1, z0 + 1] || [x, z] == [x1 - 1, z1 - 1] {
            return pot;
        }
    }
    base
}

/// Le dōjō se creuse-t-il ici ? Partout, sauf si son depart tombe dans le gouffre de Kurayami.
pub fn dojo_land(seed: crate::gen::Seed, x: i32, y: i32, z: i32) -> bool {
    let h = crate::chikei::top_at(seed, x, z);
    h > y + HEIGHT + 8 && crate::gen::cavern_at(seed, x, y, z, h) != crate::gen::Cavern::Kurayami
}

/// Les noms des joueurs a qui le coffre scellé a deja rendu (son ecrit : un nom par ligne, 128 au plus).
pub fn rewarded(text: &str, name: &str) -> bool {
    text.lines().any(|l| l == name)
}

/// L'ecrit du coffre avec ce joueur en plus (le plus ancien s'en va au-dela de 128).
pub fn remember(text: &str, name: &str) -> String {
    let mut v: Vec<&str> = text.lines().filter(|l| !l.is_empty()).collect();
    v.push(name);
    let skip = v.len().saturating_sub(128);
    v[skip..].join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G90 : le dōjō de la generation 4 a douze pieges (un lanceur devant sa plaque) et douze jarres garnies ; leurs
    /// tables sont celles de Minecraft.
    #[test]
    fn the_dojo_has_traps_and_pots() {
        use crate::blocks::{DISPENSER, STONE_PLATE};
        let seed = 4242;
        let cells: Vec<([i32; 3], (B, u8))> = (0..SIZE).flat_map(|x| (0..=HEIGHT).flat_map(move |y| (0..SIZE).map(move |z| [x, y, z]))).filter_map(|[x, y, z]| dojo4(x, y, z, seed).map(|c| ([x, y, z], c))).collect();
        let traps: Vec<_> = cells.iter().filter(|c| c.1 .0 == DISPENSER).collect();
        assert_eq!(traps.len(), 12);
        assert_eq!(traps.iter().filter(|c| c.1 .1 >> 4 == TRAP_CORRIDOR).count(), 4);
        assert_eq!(cells.iter().filter(|c| c.1 .0 == STONE_PLATE).count(), 12);
        assert_eq!(cells.iter().filter(|c| c.1 == (crate::haniwa::HANIWA, POT_LOOT)).count(), 12);
        // Chaque lanceur tire sur sa plaque.
        for (p, (_, m)) in &traps {
            let d = crate::signal::facing6(*m);
            let front = [p[0] + d[0], p[1], p[2] + d[2]];
            assert_eq!(dojo4(front[0], front[1], front[2], seed).map(|c| c.0), Some(STONE_PLATE), "{p:?}");
        }
        // Avant la generation 4, rien de tout cela.
        assert!((0..SIZE).all(|x| (0..SIZE).all(|z| dojo(x, 1, z, seed).map_or(true, |c| c.0 != DISPENSER))));
        // Les tables.
        let mut rng = Rng::new(9);
        assert!((0..50).all(|_| { let st = trap_loot(TRAP_CORRIDOR, &mut rng); st.id == items::ARROW && (4..=8).contains(&st.n) }));
        assert_eq!(trap_loot(TRAP_WATER, &mut rng).id, items::WATER_BUCKET);
        let kinds: std::collections::HashSet<Id> = (0..2000).map(|_| trap_loot(TRAP_CHAMBER, &mut rng).id).collect();
        assert!(kinds.len() >= 7 && kinds.contains(&items::HIDAMA) && kinds.contains(&items::LINGERING_POTION), "{kinds:?}");
        let pots: Vec<Stack> = (0..3510).map(|_| pot_loot(&mut rng)).collect();
        let koban = pots.iter().filter(|s| s.id == items::KOBAN).count();
        assert!((1100..1400).contains(&koban), "{koban}");
        assert!(pots.iter().any(|s| s.id == KAGI));
    }

    /// E7d : les comptes des autels (un joueur, quatre joueurs, maudits) ; ce qu'ils rendent ; le coffre scellé rend
    /// deux a cinq lots et le maudit, parfois, le cœur de fer ; il se souvient de 128 joueurs.
    #[test]
    fn the_trials_count_and_reward() {
        let breeze = &CONFIGS[BREEZE];
        assert_eq!((total(breeze, 1, false), simultaneous(breeze, 1, false)), (2, 1));
        assert_eq!((total(breeze, 4, false), simultaneous(breeze, 4, false)), (5, 2));
        let zombie = &CONFIGS[MELEE[0]];
        assert_eq!((total(zombie, 1, false), simultaneous(zombie, 1, false)), (6, 3));
        assert_eq!((total(zombie, 1, true), simultaneous(zombie, 1, true)), (6, 4));
        let spider = &CONFIGS[MELEE[2]];
        assert_eq!(total(spider, 2, true), 16);
        let mut rng = Rng::new(5);
        let keys = (0..1000).filter(|_| reward(&mut rng, false).id == KAGI).count();
        assert!((430..570).contains(&keys), "{keys}");
        let keys = (0..1000).filter(|_| reward(&mut rng, true).id == KAGI_MAGA).count();
        assert!((240..360).contains(&keys), "{keys}");
        let mut cores = 0;
        for _ in 0..2000 {
            let v = vault_loot(&mut rng, true);
            assert!((2..=5).contains(&v.len()), "{}", v.len());
            cores += v.iter().any(|s| s.id == KAKU as Id) as u32;
            assert!(vault_loot(&mut rng, false).iter().all(|s| s.id != KAKU as Id));
        }
        assert!((90..220).contains(&cores), "{cores} coeurs");
        let mut t = String::new();
        for k in 0..130 {
            t = remember(&t, &format!("j{k}"));
        }
        assert!(!rewarded(&t, "j0") && !rewarded(&t, "j1") && rewarded(&t, "j2") && rewarded(&t, "j129"));
    }
}

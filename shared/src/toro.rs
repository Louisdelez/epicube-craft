//! Le phare tōrō (la balise de Minecraft 26.3, BeaconBlock et BeaconBlockEntity) : une lanterne de verre sur un
//! socle d'obsidienne, au coeur l'etoile d'Orochi. Posee sur une pyramide de blocs precieux, sous le ciel libre,
//! elle lance un faisceau de lumiere et donne aux joueurs alentour l'effet qu'on lui a choisi.
//! - La pyramide : un carre plein de 3 x 3 blocs de base sous le phare, puis 5 x 5 sous celui-ci, 7 x 7, 9 x 9 ;
//!   chaque etage complet ajoute un niveau (quatre au plus). Les blocs de base : fer, or, koban, diamant,
//!   tamahagane (l'etiquette `beacon_base_blocks`).
//! - Le faisceau monte jusqu'en haut du monde ; un bloc qui arrete toute la lumiere l'eteint (sauf la roche-mere).
//!   Les parois et cloisons shoji teintes le colorent : la premiere lui donne sa couleur, les suivantes la melangent
//!   a parts egales.
//! - Allume (un niveau au moins et le faisceau libre), il donne toutes les quatre secondes l'effet choisi a chaque
//!   joueur a portee : dix blocs par niveau plus dix, en largeur, et de cette distance sous lui jusqu'en haut du
//!   monde ; pour 9 + 2 x niveaux secondes. Les effets : vitesse ou celerite (niveau 1), resistance ou saut
//!   (niveau 2), force (niveau 3) ; au niveau 4, un second pouvoir : la regeneration, ou l'effet premier au rang II.
//! - On choisit les pouvoirs dans sa fenetre en y payant un lingot de fer, d'or, un koban, un diamant ou un lingot
//!   de tamahagane.
//! - Meta : bits 0-2 l'effet premier (0 aucun, puis le rang dans `PRIMARY` + 1), bits 3-4 le second (0 aucun,
//!   1 la regeneration, 2 l'effet premier au rang II), bit 5 allume.
use crate::blocks::{self, B};
use crate::effects::{self as fx, Kind};
use crate::items::{self, Id};

/// Le bloc de koban, celui de tamahagane, le phare.
pub const KOBAN_BLOCK: B = crate::dokuro::END;
pub const TAMAHAGANE_BLOCK: B = KOBAN_BLOCK + 1;
pub const TORO: B = KOBAN_BLOCK + 2;
/// Fin (exclue) des blocs du phare.
pub const END: B = KOBAN_BLOCK + 3;

/// Les effets premiers, par niveau requis : 1, 1, 2, 2, 3.
pub const PRIMARY: [Kind; 5] = [fx::SPEED, fx::HASTE, fx::RESISTANCE, fx::JUMP_BOOST, fx::STRENGTH];
pub const PRIMARY_LEVEL: [u8; 5] = [1, 1, 2, 2, 3];
/// Le second pouvoir : la regeneration, ou l'effet premier renforce.
pub const REGEN: u8 = 1;
pub const DOUBLE: u8 = 2;
/// Allume (bit 5 de la meta) : le serveur le tient a jour, le client y dessine le faisceau.
pub const LIT: u8 = 32;
/// Le plus haut niveau.
pub const MAX: u8 = 4;
/// Tous les combien de ticks il agit.
pub const PERIOD: u64 = 80;

/// Un bloc de base de la pyramide.
pub fn base(b: B) -> bool {
    matches!(b, blocks::IRON_BLOCK | blocks::GOLD_BLOCK | blocks::DIAMOND_BLOCK | KOBAN_BLOCK | TAMAHAGANE_BLOCK)
}

/// Un paiement accepte.
pub fn payment(id: Id) -> bool {
    matches!(id, items::IRON_INGOT | items::GOLD_INGOT | items::KOBAN | items::DIAMOND | items::TAMAHAGANE)
}

/// Le niveau de la pyramide sous `at` (de 0 a 4) : `get` dit le bloc d'une case (None hors du monde).
pub fn levels(get: impl Fn([i32; 3]) -> Option<B>, at: [i32; 3]) -> u8 {
    let mut n = 0;
    for k in 1..=MAX as i32 {
        let y = at[1] - k;
        if y < 0 {
            break;
        }
        let full = (-k..=k).all(|dx| (-k..=k).all(|dz| get([at[0] + dx, y, at[2] + dz]).is_some_and(base)));
        if !full {
            break;
        }
        n = k as u8;
    }
    n
}

/// La couleur que donne au faisceau un verre (paroi ou cloison shoji teinte), s'il en est un.
pub fn tint(b: B) -> Option<u32> {
    crate::dyes::glass_color(b).or(crate::dyes::pane_color(b)).map(|c| crate::dyes::RGB[c as usize])
}

/// Ce qui arrete le faisceau : un bloc qui arrete toute la lumiere, sauf la roche-mere.
pub fn blocks_beam(b: B) -> bool {
    b != blocks::BEDROCK && blocks::opacity(b) >= 15
}

/// Les troncons du faisceau, de bas en haut : (hauteur de depart, couleur) ; vide s'il est arrete. Le premier part
/// du bloc au-dessus du phare, blanc ; chaque verre teint ouvre un troncon de la couleur melangee.
pub fn beam(get: impl Fn([i32; 3]) -> Option<B>, at: [i32; 3], top: i32) -> Vec<(i32, u32)> {
    let mut v: Vec<(i32, u32)> = vec![(at[1] + 1, 0xFFFFFF)];
    let mut dyed = false;
    for y in at[1] + 1..top {
        let Some(b) = get([at[0], y, at[2]]) else { break };
        if let Some(c) = tint(b) {
            let last = v.last().map_or(0xFFFFFF, |s| s.1);
            let mixed = if dyed { mix(last, c) } else { c };
            dyed = true;
            if mixed != last {
                if v.last().is_some_and(|s| s.0 == y) {
                    v.last_mut().unwrap().1 = mixed;
                } else {
                    v.push((y, mixed));
                }
            }
        } else if blocks_beam(b) {
            return Vec::new();
        }
    }
    v
}

/// La moyenne de deux couleurs, canal par canal.
fn mix(a: u32, b: u32) -> u32 {
    let ch = |s: u32| (((a >> s) & 255) + ((b >> s) & 255)) / 2;
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

/// La portee (en blocs) et la duree (en ticks) des effets d'un phare de ce niveau.
pub fn range(levels: u8) -> f64 {
    levels as f64 * 10.0 + 10.0
}

pub fn duration(levels: u8) -> i32 {
    (9 + 2 * levels as i32) * 20
}

/// L'effet premier d'une meta, et le second pouvoir.
pub fn primary(m: u8) -> Option<Kind> {
    PRIMARY.get(((m & 7) as usize).wrapping_sub(1)).copied()
}

pub fn secondary(m: u8) -> u8 {
    (m >> 3) & 3
}

/// La meta d'un choix.
pub fn meta(primary: Option<Kind>, secondary: u8) -> u8 {
    let p = primary.and_then(|k| PRIMARY.iter().position(|x| *x == k)).map_or(0, |i| i as u8 + 1);
    p | (secondary.min(2) << 3)
}

/// Un choix possible pour un phare de ce niveau : un effet premier de son niveau ; un second pouvoir seulement au
/// niveau 4, et avec un effet premier.
pub fn valid(levels: u8, primary: Option<Kind>, secondary: u8) -> bool {
    let Some(k) = primary else { return false };
    let Some(i) = PRIMARY.iter().position(|x| *x == k) else { return false };
    PRIMARY_LEVEL[i] <= levels && (secondary == 0 || (levels >= MAX && secondary <= DOUBLE))
}

/// Les effets qu'il donne, d'un phare de ce niveau et de cette meta : (effet, rang) ; rang 1 pour l'effet premier
/// renforce.
pub fn effects(levels: u8, m: u8) -> Vec<(Kind, u8)> {
    let Some(k) = primary(m).filter(|_| levels > 0) else { return Vec::new() };
    let mut v = vec![(k, (levels >= MAX && secondary(m) == DOUBLE) as u8)];
    if levels >= MAX && secondary(m) == REGEN {
        v.push((fx::REGENERATION, 0));
    }
    v
}

/// Les pieces du phare, en blocs : la lanterne de verre, le socle d'obsidienne, le coeur (`blocks::parts`).
pub const SHELL: [f32; 6] = [0.0, 0.0, 0.0, 1.0, 1.0, 1.0];
pub const PLINTH: [f32; 6] = [2.0 / 16.0, 0.1 / 16.0, 2.0 / 16.0, 14.0 / 16.0, 3.0 / 16.0, 14.0 / 16.0];
pub const CORE: [f32; 6] = [3.0 / 16.0, 3.0 / 16.0, 3.0 / 16.0, 13.0 / 16.0, 13.0 / 16.0, 13.0 / 16.0];

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// D13h : la pyramide, ses niveaux ; le faisceau, ses couleurs et ce qui l'arrete ; les choix et les effets.
    #[test]
    fn the_toro_reads_its_pyramid() {
        let mut w: HashMap<[i32; 3], B> = HashMap::new();
        for k in 1..=3 {
            for dx in -k..=k {
                for dz in -k..=k {
                    w.insert([dx, 10 - k, dz], if (dx + dz) % 2 == 0 { blocks::IRON_BLOCK } else { KOBAN_BLOCK });
                }
            }
        }
        let get = |p: [i32; 3]| Some(*w.get(&p).unwrap_or(&blocks::AIR));
        assert_eq!(levels(get, [0, 10, 0]), 3);
        // Un trou dans le second etage : un seul niveau.
        w.insert([2, 8, -2], blocks::STONE);
        assert_eq!(levels(|p: [i32; 3]| Some(*w.get(&p).unwrap_or(&blocks::AIR)), [0, 10, 0]), 1);
        // Le faisceau : blanc, puis rouge au premier verre rouge, puis mele de jaune.
        let red = crate::dyes::glass(crate::dyes::RED);
        w.insert([0, 20, 0], red);
        w.insert([0, 25, 0], crate::dyes::pane(crate::dyes::YELLOW));
        w.insert([0, 26, 0], blocks::GLASS);
        let get = |p: [i32; 3]| Some(*w.get(&p).unwrap_or(&blocks::AIR));
        let b = beam(get, [0, 10, 0], 64);
        assert_eq!(b, vec![(11, 0xFFFFFF), (20, crate::dyes::RGB[14]), (25, mix(crate::dyes::RGB[14], crate::dyes::RGB[4]))]);
        // Un bloc plein l'arrete ; pas la roche-mere.
        w.insert([0, 40, 0], blocks::BEDROCK);
        assert!(!beam(|p: [i32; 3]| Some(*w.get(&p).unwrap_or(&blocks::AIR)), [0, 10, 0], 64).is_empty());
        w.insert([0, 41, 0], blocks::STONE);
        assert!(beam(|p: [i32; 3]| Some(*w.get(&p).unwrap_or(&blocks::AIR)), [0, 10, 0], 64).is_empty());
        // Les choix : la force veut trois niveaux ; le second pouvoir, quatre.
        assert!(valid(3, Some(fx::STRENGTH), 0) && !valid(2, Some(fx::STRENGTH), 0));
        assert!(!valid(3, Some(fx::SPEED), REGEN) && valid(4, Some(fx::SPEED), REGEN) && !valid(4, None, REGEN));
        let m = meta(Some(fx::HASTE), DOUBLE);
        assert_eq!((primary(m), secondary(m)), (Some(fx::HASTE), DOUBLE));
        assert_eq!(effects(4, m), vec![(fx::HASTE, 1)]);
        assert_eq!(effects(4, meta(Some(fx::SPEED), REGEN)), vec![(fx::SPEED, 0), (fx::REGENERATION, 0)]);
        assert_eq!(effects(3, meta(Some(fx::SPEED), REGEN)), vec![(fx::SPEED, 0)]);
        assert_eq!(effects(0, m), vec![]);
        assert_eq!((range(4), duration(4), range(1), duration(1)), (50.0, 340, 20.0, 220));
        assert!(payment(items::KOBAN) && !payment(items::COAL) && base(TAMAHAGANE_BLOCK) && !base(blocks::STONE));
    }
}

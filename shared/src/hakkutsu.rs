//! L'archeologie, la fouille (BrushItem, BrushableBlock, BrushableBlockEntity et les tables « archaeology » de
//! Minecraft 26.3) :
//! - le hake, le pinceau du fouilleur : une plume, un lingot d'akagane et un baton, l'un sur l'autre ; 64 d'usure ;
//! - le sable a fouiller et le gravier a fouiller : ils cachent un objet ; tenu au clic droit sur eux, le hake les
//!   brosse d'un coup tous les dix ticks ; au dixieme, l'objet sort par la face brossee et le bloc redevient sable
//!   ou gravier ; le hake s'use d'un cran a chaque objet sorti ;
//! - on les voit s'user : 0 coup, puis moins de 3, moins de 6, et au-dela ; laisses deux secondes sans coup, ils se
//!   rebouchent de deux coups tous les quatre ticks ;
//! - casses, ils ne rendent rien ; sans appui, ils tombent et se brisent en touchant le sol, avec leur objet ;
//! - l'objet vient d'une table : le kofun du desert (la pyramide du desert), le puits du desert, les ruines marines
//!   froides ou chaudes, les ruines enfouies (communes, ou rares) ;
//! - les vingt-trois tessons de haniwa (les tessons de poterie de Minecraft), sous nos motifs ;
//! - le hake brosse aussi le senzankō : une ecaille, seize crans d'usure.
//!
//! Meta : bits 0 et 1, l'usure visible (0 a 3) ; bits 2 a 4, la table de l'objet cache.
use crate::blocks::B;
use crate::items::{self as it, Id, Stack, LATE_BASE};
use crate::util::Rng;

/// Le sable a fouiller et le gravier a fouiller, apres le chikuonki.
pub const HORI_SUNA: B = crate::chikuonki::END;
pub const HORI_JARI: B = HORI_SUNA + 1;
/// Fin (exclue).
pub const END: B = HORI_JARI + 1;

/// Le hake (brush) ; les vingt-trois tessons, dans l'ordre de ceux de Minecraft.
pub const HAKE: Id = LATE_BASE + 100;
pub const TESSON: Id = LATE_BASE + 101;
pub const TESSON_END: Id = TESSON + MOTIFS.len() as Id;

/// L'usure du hake : 64 ; un cran par objet sorti, seize par ecaille de senzankō.
pub const HAKE_DUR: u16 = 64;
pub const SCUTE_WEAR: u16 = 16;

/// Les motifs des tessons (angler, archer, arms_up, blade, brewer, burn, danger, explorer, flow, friend, guster,
/// heart, heartbreak, howl, miner, mourner, plenty, prize, scrape, sheaf, shelter, skull, snort).
pub const MOTIFS: [&str; 23] = [
    "Tsuribito",
    "Yumitori",
    "Banzai",
    "Tsurugi",
    "Kusushi",
    "Honō",
    "Chōchin",
    "Tabibito",
    "Uzu",
    "Tomo",
    "Kamaitachi",
    "Kokoro",
    "Shitsuren",
    "Tōboe",
    "Kōfu",
    "Nageki",
    "Hōjō",
    "Takara",
    "Kezuri",
    "Inaho",
    "Yadori",
    "Dokuro",
    "Hanaiki",
];

/// Les motifs par leur nom anglais, pour les tables.
pub const ANGLER: usize = 0;
pub const ARCHER: usize = 1;
pub const ARMS_UP: usize = 2;
pub const BLADE: usize = 3;
pub const BREWER: usize = 4;
pub const BURN: usize = 5;
pub const DANGER: usize = 6;
pub const EXPLORER: usize = 7;
pub const FLOW: usize = 8;
pub const FRIEND: usize = 9;
pub const GUSTER: usize = 10;
pub const HEART: usize = 11;
pub const HEARTBREAK: usize = 12;
pub const HOWL: usize = 13;
pub const MINER: usize = 14;
pub const MOURNER: usize = 15;
pub const PLENTY: usize = 16;
pub const PRIZE: usize = 17;
pub const SCRAPE: usize = 18;
pub const SHEAF: usize = 19;
pub const SHELTER: usize = 20;
pub const SKULL: usize = 21;
pub const SNORT: usize = 22;

/// Les tables (bits 2 a 4 de la meta).
pub const KOFUN: u8 = 0;
pub const WELL: u8 = 1;
pub const RUIN_COLD: u8 = 2;
pub const RUIN_WARM: u8 = 3;
pub const TRAIL: u8 = 4;
pub const TRAIL_RARE: u8 = 5;

/// Le tesson `k`.
pub fn tesson(k: usize) -> Id {
    TESSON + k as Id
}

/// Le motif de ce tesson.
pub fn motif(id: Id) -> Option<usize> {
    (TESSON..TESSON_END).contains(&id).then(|| (id - TESSON) as usize)
}

/// Le nom du hake ou d'un tesson.
pub fn name(id: Id) -> Option<String> {
    if id == HAKE {
        return Some("Hake".to_string());
    }
    motif(id).map(|k| format!("Tesson « {} »", MOTIFS[k]))
}

/// Un bloc a fouiller ?
pub fn is(b: B) -> bool {
    b == HORI_SUNA || b == HORI_JARI
}

/// Ce qu'il redevient une fois fouille.
pub fn turns_into(b: B) -> B {
    if b == HORI_JARI {
        crate::blocks::GRAVEL
    } else {
        crate::blocks::SAND
    }
}

/// L'usure visible ; la table.
pub fn dusted(m: u8) -> u8 {
    m & 3
}

pub fn table(m: u8) -> u8 {
    (m >> 2) & 7
}

/// La meta d'un bloc neuf qui cache un objet de cette table.
pub fn meta(table: u8) -> u8 {
    (table & 7) << 2
}

/// Les coups qu'il faut ; le repos entre deux ; le temps sans coup avant qu'il se rebouche ; son rythme.
pub const STROKES: u8 = 10;
pub const COOLDOWN: u64 = 10;
pub const RESET_AFTER: u64 = 40;
pub const RESET_EVERY: u64 = 4;

/// L'usure que l'on voit apres `count` coups (BrushableBlockEntity.getCompletionState).
pub fn completion(count: u8) -> u8 {
    match count {
        0 => 0,
        1 | 2 => 1,
        3..=5 => 2,
        _ => 3,
    }
}

/// Une table : (objet, nombre, poids).
type Table = &'static [(Id, u8, u32)];

const fn t(id: Id, w: u32) -> (Id, u8, u32) {
    (id, 1, w)
}

const fn s(k: usize, w: u32) -> (Id, u8, u32) {
    (TESSON + k as Id, 1, w)
}

const WOOD_HOE: Id = it::TOOL_BASE + it::HOE as Id * 4;
const IRON_AXE: Id = it::TOOL_BASE + it::AXE as Id * 4 + 2;
const EXPLOSIVE: Id = crate::blocks::EXPLOSIVE as Id;

/// Le kofun du desert (desert_pyramid) : quatre tessons, le diamant, la charge, la poudre, le koban.
const KOFUN_TABLE: Table = &[s(ARCHER, 1), s(MINER, 1), s(PRIZE, 1), s(SKULL, 1), t(it::DIAMOND, 1), t(EXPLOSIVE, 1), t(it::SPORE, 1), t(it::KOBAN, 1)];
/// Le puits du desert (desert_well) ; la soupe de l'herboriste n'existe pas encore.
const WELL_TABLE: Table = &[s(ARMS_UP, 2), s(BREWER, 2), t(it::KAWARA_HEN, 1), t(it::KOBAN, 1), t(it::STICK, 1)];
/// Les ruines marines froides (ocean_ruin_cold).
const COLD_TABLE: Table = &[s(BLADE, 1), s(EXPLORER, 1), s(MOURNER, 1), s(PLENTY, 1), t(IRON_AXE, 1), t(it::KOBAN, 2), t(it::WHEAT_ITEM, 2), t(WOOD_HOE, 2), t(it::COAL, 2), t(it::GOLD_NUGGET, 2)];
/// Les ruines marines chaudes (ocean_ruin_warm) : l'oeuf de baku y tient lieu de celui du renifleur.
const WARM_TABLE: Table = &[s(ANGLER, 1), s(SHELTER, 1), s(SNORT, 1), t(crate::blocks::BAKU_TAMAGO as Id, 1), t(IRON_AXE, 1), t(it::KOBAN, 2), t(it::WHEAT_ITEM, 2), t(WOOD_HOE, 2), t(it::COAL, 2), t(it::GOLD_NUGGET, 2)];
/// Les ruines enfouies, rares (trail_ruins_rare) : sept tessons et la rekōdo « Ibutsu » ; les garnitures d'armure
/// viendront avec elles.
const TRAIL_RARE_TABLE: Table = &[s(BURN, 1), s(DANGER, 1), s(FRIEND, 1), s(HEART, 1), s(HEARTBREAK, 1), s(HOWL, 1), s(SHEAF, 1), (crate::chikuonki::FIRST + 15, 1, 1), (crate::makie::template(crate::makie::WAYFINDER), 1, 1), (crate::makie::template(crate::makie::RAISER), 1, 1), (crate::makie::template(crate::makie::SHAPER), 1, 1), (crate::makie::template(crate::makie::HOST), 1, 1)];

/// Les ruines enfouies, communes (trail_ruins_common) : koban, ble, houe de bois, argile, tuile, quatre teintures,
/// quatre bougies, sept vitres teintes, deux panneaux, pepite d'or, charbon, graines, graines de kabu, buisson sec,
/// hachi, corde, tsuna.
fn trail_table() -> Vec<(Id, u8, u32)> {
    use crate::dyes::{self, BLUE, BROWN, GREEN, LIGHT_BLUE, MAGENTA, ORANGE, PINK, PURPLE, RED, WHITE, YELLOW};
    let mut v = vec![t(it::KOBAN, 2), t(it::WHEAT_ITEM, 2), t(WOOD_HOE, 2), t(it::NENDO_BALL, 2), t(it::KAWARA_HEN, 2)];
    v.extend([YELLOW, BLUE, LIGHT_BLUE, WHITE, ORANGE].map(|c| t(dyes::dye(c), 1)));
    v.extend([RED, GREEN, PURPLE, BROWN].map(|c| t(dyes::candle(c) as Id, 1)));
    v.extend([MAGENTA, PINK, BLUE, LIGHT_BLUE, RED, YELLOW, PURPLE].map(|c| t(dyes::pane(c) as Id, 1)));
    v.extend([crate::woods::SUGI, crate::woods::HINOKI].map(|e| t(crate::woods::sign(e) as Id, 1)));
    v.extend([it::GOLD_NUGGET, it::COAL, it::SEEDS, it::KABU_SEEDS, crate::blocks::KAREKI as Id, crate::hachi::HACHI as Id, it::STRING, it::TSUNA].map(|id| t(id, 1)));
    v
}

/// Les objets possibles d'une table, avec leurs poids.
pub fn entries(table: u8) -> Vec<(Id, u8, u32)> {
    match table {
        KOFUN => KOFUN_TABLE.to_vec(),
        WELL => WELL_TABLE.to_vec(),
        RUIN_COLD => COLD_TABLE.to_vec(),
        RUIN_WARM => WARM_TABLE.to_vec(),
        TRAIL_RARE => TRAIL_RARE_TABLE.to_vec(),
        _ => trail_table(),
    }
}

/// L'objet que cache un bloc de cette table.
pub fn roll(table: u8, rng: &mut Rng) -> Stack {
    let all = entries(table);
    let total: u32 = all.iter().map(|e| e.2).sum();
    let mut pick = rng.range(0, total as i32) as u32;
    for (id, n, w) in all {
        if pick < w {
            return Stack::new(id, n);
        }
        pick -= w;
    }
    Stack::new(it::STICK, 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16i : les blocs, les objets, l'usure visible, les tables, la recette du hake.
    #[test]
    fn the_dig_follows_minecraft() {
        assert_eq!(MOTIFS.len(), 23);
        assert_eq!(TESSON_END, crate::yoroikake::YOROI_KAKE);
        assert_eq!((motif(tesson(22)), motif(HAKE), motif(TESSON_END)), (Some(22), None, None));
        assert_eq!(it::name(tesson(MINER)), "Tesson « Kōfu »");
        assert_eq!(it::name(HAKE), "Hake");
        assert_eq!(it::max_dur(HAKE), 64);
        assert_eq!(it::max_stack(HAKE), 1);
        assert_eq!(it::max_stack(tesson(0)), 64);
        assert_eq!(it::name(HORI_SUNA as Id), "Sable à fouiller");
        assert_eq!(it::name(HORI_JARI as Id), "Gravier à fouiller");
        assert_eq!((turns_into(HORI_SUNA), turns_into(HORI_JARI)), (crate::blocks::SAND, crate::blocks::GRAVEL));
        // Ce qu'on voit au fil des coups.
        assert_eq!((0..=10).map(completion).collect::<Vec<_>>(), [0, 1, 1, 2, 2, 2, 3, 3, 3, 3, 3]);
        let m = meta(TRAIL_RARE) | 2;
        assert_eq!((table(m), dusted(m)), (TRAIL_RARE, 2));
        // Casses, ils ne rendent rien.
        let mut rng = Rng::new(3);
        assert!(it::drops_by(HORI_SUNA, 0, &mut rng, crate::ench::Ench::NONE, None).is_empty());
        // Les tables : le kofun donne ses quatre tessons et ses quatre objets, a parts egales.
        let mut seen = std::collections::HashMap::new();
        for _ in 0..4000 {
            *seen.entry(roll(KOFUN, &mut rng).id).or_insert(0) += 1;
        }
        assert_eq!(seen.len(), 8);
        assert!(seen.values().all(|n| (380..620).contains(n)), "{seen:?}");
        assert!(entries(TRAIL_RARE).iter().any(|e| crate::chikuonki::disc(e.0) == Some(15)), "« Ibutsu » dans les ruines rares");
        assert!(entries(TRAIL).len() > 25);
        for tb in [KOFUN, WELL, RUIN_COLD, RUIN_WARM, TRAIL, TRAIL_RARE] {
            assert!(entries(tb).iter().all(|e| !it::name(e.0).is_empty() && e.2 > 0));
        }
        // Les tessons qu'on trouve a la fouille (les trois derniers viendront des chambres d'epreuve).
        let found: std::collections::HashSet<usize> = [KOFUN, WELL, RUIN_COLD, RUIN_WARM, TRAIL_RARE].iter().flat_map(|tb| entries(*tb)).filter_map(|e| motif(e.0)).collect();
        assert_eq!(found.len(), 20);
        assert!(![FLOW, GUSTER, SCRAPE].iter().any(|k| found.contains(k)));
        // Le hake : une plume, un lingot d'akagane, un baton.
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        assert_eq!(crate::craft::result(&grid([0, it::FEATHER, 0, 0, it::COPPER_INGOT, 0, 0, it::STICK, 0])).map(|s| s.id), Some(HAKE));
    }
}

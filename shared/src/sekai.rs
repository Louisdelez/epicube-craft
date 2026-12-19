//! Les types de monde (les world presets de Minecraft 26.3, en nos propres mots), choisis a la creation et gardes
//! dans les quatre bits du haut de la version de generation (`Seed::kind`) :
//! - le monde ordinaire ;
//! - le grand archipel (large_biomes) : les bruits du climat quatre fois plus lents, des pays quatre fois plus grands ;
//! - le monde des kami (amplified) : le relief positif double, les pics deux fois plus dentelés ;
//! - le monde tatami (flat) et ses neuf prereglages : des couches, un seul pays ; le vide celeste n'a qu'une
//!   plate-forme de pierre sous le point d'apparition ;
//! - G15 : le monde d'un seul pays (single_biome_surface), le monde-grotte (caves : un relief a la Yomi sous un toit
//!   de roche-mere), le monde des nuages (floating_islands : les iles du bruit de l'End) et la grille de debogage
//!   (debug_all_block_states : chaque bloc du jeu, un sur deux, a la cote 134, sur un plancher de verre a 124).
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::pays::Pays;

pub const ORDINAIRE: u8 = 0;
pub const ARCHIPEL: u8 = 1;
pub const KAMI: u8 = 2;
/// Les mondes tatami : de 3 a 11.
pub const TATAMI: u8 = 3;
/// G15 : le monde d'un seul pays (le pays est dans `Seed::pays`).
pub const SEUL_PAYS: u8 = 12;
/// G15 : le monde-grotte.
pub const GROTTE: u8 = 13;
/// G15 : le monde des nuages.
pub const NUAGES: u8 = 14;
/// G15 : la grille de debogage.
pub const DEBOGAGE: u8 = 15;
pub const COUNT: u8 = 16;

/// Le toit du monde-grotte : 192 blocs de haut (MC −64 a 128).
pub const ROOF: i32 = 192;
/// La grille de debogage : les blocs a la cote 134 (MC 70), le plancher a 124 (MC 60).
pub const DEBUG_Y: i32 = 134;
pub const DEBUG_FLOOR: i32 = 124;

/// Un prereglage du monde tatami : son nom, ses couches (du bas vers le haut) et son pays ; G69 : les ensembles de
/// structures qu'il garde (les `structure_overrides` de Minecraft) et s'il a le decor de son pays.
pub struct Flat {
    pub name: &'static str,
    pub layers: &'static [(B, u16)],
    pub pays: Pays,
    pub sets: &'static [usize],
    pub decor: bool,
    /// G70 : les lacs (lacs de lave), seulement au tatami de la surface.
    pub lakes: bool,
}

/// Le sagan (gres) n'a pas de numero constant : on le marque, et on le resout en posant.
const SAGAN: B = B::MAX;

use crate::haichi::{IGLOOS, MINESHAFTS, MONUMENTS, OCEAN_RUINS, OUTPOSTS, PYRAMIDS, RUINED_PORTALS, SHIPWRECKS, VILLAGES};
use crate::structures::JINGU_SET;

const PRESETS: [Flat; 9] = [
    Flat { name: "Tatami classique", layers: &[(BEDROCK, 1), (DIRT, 2), (GRASS, 1)], pays: Pays::Plains, sets: &[VILLAGES], decor: false, lakes: false },
    Flat { name: "Rêve du mineur", layers: &[(BEDROCK, 1), (STONE, 230), (DIRT, 5), (GRASS, 1)], pays: Pays::WindsweptHills, sets: &[MINESHAFTS, JINGU_SET], decor: true, lakes: false },
    Flat { name: "Monde des eaux", layers: &[(BEDROCK, 1), (SLATE, 64), (STONE, 5), (DIRT, 5), (SAND, 5), (WATER, 90)], pays: Pays::DeepOcean, sets: &[OCEAN_RUINS, SHIPWRECKS, MONUMENTS], decor: false, lakes: false },
    Flat { name: "Tatami de la surface", layers: &[(BEDROCK, 1), (STONE, 59), (DIRT, 3), (GRASS, 1)], pays: Pays::Plains, sets: &[VILLAGES, MINESHAFTS, OUTPOSTS, RUINED_PORTALS, JINGU_SET], decor: true, lakes: true },
    Flat { name: "Royaume de neige", layers: &[(BEDROCK, 1), (STONE, 59), (DIRT, 3), (GRASS, 1), (SNOW_LAYER, 1)], pays: Pays::SnowyPlains, sets: &[VILLAGES, IGLOOS], decor: false, lakes: false },
    Flat { name: "Puits sans fond", layers: &[(COBBLE, 2), (DIRT, 3), (GRASS, 1)], pays: Pays::Plains, sets: &[VILLAGES], decor: false, lakes: false },
    Flat { name: "Dunes", layers: &[(BEDROCK, 1), (STONE, 3), (SAGAN, 52), (SAND, 8)], pays: Pays::Desert, sets: &[VILLAGES, PYRAMIDS, MINESHAFTS, JINGU_SET], decor: true, lakes: false },
    Flat { name: "Prêt pour les shikake", layers: &[(BEDROCK, 1), (STONE, 3), (SAGAN, 116)], pays: Pays::Desert, sets: &[], decor: false, lakes: false },
    Flat { name: "Vide céleste", layers: &[], pays: Pays::Void, sets: &[], decor: true, lakes: false },
];

/// Le prereglage tatami de ce type de monde, s'il en est un.
pub fn flat(kind: u8) -> Option<&'static Flat> {
    kind.checked_sub(TATAMI).and_then(|k| PRESETS.get(k as usize))
}

/// G71 : les prereglages personnalises (l'ecran « Personnaliser » de Minecraft) : (graine, type) -> le prereglage
/// tire de son texte, qui garde les structures, le decor et les lacs de celui qu'il personnalise.
type Customs = std::sync::RwLock<std::collections::HashMap<(u32, u8), &'static Flat>>;
static CUSTOM: std::sync::OnceLock<Customs> = std::sync::OnceLock::new();
static CUSTOM_ANY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// G71 : le prereglage tatami d'une graine : le personnalise s'il y en a un, sinon celui de son type.
pub fn flat_of(seed: crate::gen::Seed) -> Option<&'static Flat> {
    let base = flat(seed.kind())?;
    if CUSTOM_ANY.load(std::sync::atomic::Ordering::Relaxed) {
        let m = CUSTOM.get_or_init(Default::default).read().unwrap_or_else(|e| e.into_inner());
        if let Some(f) = m.get(&(seed.n, seed.kind())) {
            return Some(*f);
        }
    }
    Some(base)
}

/// G71 : personnalise le monde tatami de cette graine d'apres son texte (voir `parse_layers`).
pub fn set_custom(seed: crate::gen::Seed, text: &str) -> Result<(), String> {
    let base = flat(seed.kind()).ok_or("Ce n'est pas un monde tatami")?;
    let (layers, pays) = parse_layers(text)?;
    let f: &'static Flat = Box::leak(Box::new(Flat { name: base.name, layers: Box::leak(layers.into_boxed_slice()), pays, sets: base.sets, decor: base.decor, lakes: base.lakes }));
    CUSTOM.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner()).insert((seed.n, seed.kind()), f);
    CUSTOM_ANY.store(true, std::sync::atomic::Ordering::Relaxed);
    Ok(())
}

/// Les couches d'un monde plat ajoute par un pays ou un mod (voir `terre`), pour cette graine.
pub fn set_couches(seed: crate::gen::Seed, couches: &[(B, u16)]) {
    let deja = CUSTOM.get_or_init(Default::default).read().unwrap_or_else(|e| e.into_inner()).get(&(seed.n, seed.kind())).is_some_and(|f| f.layers == couches);
    if deja {
        return;
    }
    let f: &'static Flat = Box::leak(Box::new(Flat { name: "", layers: Box::leak(couches.to_vec().into_boxed_slice()), pays: Pays::Plains, sets: &[], decor: false, lakes: false }));
    CUSTOM.get_or_init(Default::default).write().unwrap_or_else(|e| e.into_inner()).insert((seed.n, seed.kind()), f);
    CUSTOM_ANY.store(true, std::sync::atomic::Ordering::Relaxed);
}

/// Le mot d'un pays dans le texte des couches : son nom, en minuscules, sans accents ni espaces.
fn pays_key(s: &str) -> String {
    crate::commands::plain(s).replace([' ', '\'', '-'], "_")
}

/// G71 : le texte d'un prereglage, comme ceux de Minecraft : les couches du bas vers le haut, separees par des
/// virgules, « n*bloc » pour n couches d'un meme bloc, puis un point-virgule et le pays.
pub fn flat_text(f: &Flat) -> String {
    let word = |b: B| {
        let b = if b == SAGAN { crate::ishi::block(crate::ishi::SAGAN) } else { b };
        if b == AIR {
            "air".to_string()
        } else {
            crate::props::key(b).map_or_else(|| b.to_string(), str::to_string)
        }
    };
    let layers: Vec<String> = f.layers.iter().map(|&(b, n)| if n > 1 { format!("{n}*{}", word(b)) } else { word(b) }).collect();
    format!("{};{}", layers.join(","), pays_key(f.pays.name()))
}

/// G71 : lit le texte d'un prereglage (voir `flat_text`) : ses couches et son pays (les plaines s'il manque ou
/// s'il est inconnu, comme Minecraft). Un bloc inconnu, un nombre faux ou plus de couches que le monde n'a de
/// hauteur font une erreur.
pub fn parse_layers(text: &str) -> Result<(Vec<(B, u16)>, Pays), String> {
    let (layers_txt, pays_txt) = match text.split_once(';') {
        Some((a, b)) => (a, Some(b)),
        None => (text, None),
    };
    let mut layers = Vec::new();
    let mut total = 0usize;
    for part in layers_txt.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (n, word) = match part.split_once('*') {
            Some((n, w)) => (n.trim().parse::<u16>().map_err(|_| format!("Nombre invalide : {part}"))?, w.trim()),
            None => (1, part),
        };
        if n == 0 {
            return Err(format!("Couche vide : {part}"));
        }
        let word = word.trim_start_matches("minecraft:");
        let b = if crate::commands::plain(word) == "air" {
            Some(AIR)
        } else {
            crate::commands::block_from(word)
                .or_else(|| crate::props::by_key(&crate::commands::plain(word)))
                .or_else(|| word.parse::<B>().ok().filter(|b| crate::props::key(*b).is_some()))
        };
        let b = b.ok_or_else(|| format!("Bloc inconnu : {word}"))?;
        total += n as usize;
        layers.push((b, n));
    }
    if total > H {
        return Err(format!("Trop haut : {total} couches (au plus {H})"));
    }
    let snake = |d: &str| {
        let mut out = String::new();
        for (k, c) in d.chars().enumerate() {
            if c.is_uppercase() && k > 0 {
                out.push('_');
            }
            out.extend(c.to_lowercase());
        }
        out
    };
    let pays = pays_txt.map(|w| pays_key(w.trim().trim_start_matches("minecraft:"))).filter(|w| !w.is_empty()).and_then(|w| crate::pays::ALL.iter().copied().find(|p| pays_key(p.name()) == w || snake(&format!("{p:?}")) == w)).unwrap_or(Pays::Plains);
    Ok((layers, pays))
}

/// Le vide celeste (the_void) ?
pub fn void(kind: u8) -> bool {
    kind == TATAMI + 8
}

/// Le nom d'un type de monde.
pub fn name(kind: u8) -> &'static str {
    match kind {
        ARCHIPEL => "Grand archipel",
        KAMI => "Monde des kami",
        SEUL_PAYS => "Un seul biome",
        GROTTE => "Monde-grotte",
        NUAGES => "Monde des nuages",
        DEBOGAGE => "Grille de débogage",
        k => flat(k).map_or("Ordinaire", |f| f.name),
    }
}

/// Le dessus d'un monde tatami : la hauteur du plus haut bloc plein (0 pour le vide).
pub fn flat_top(f: &Flat) -> i32 {
    let n: i32 = f.layers.iter().map(|l| l.1 as i32).sum();
    let snow = f.layers.last().is_some_and(|l| l.0 == SNOW_LAYER) as i32;
    (n - 1 - snow).max(0)
}

/// G69 : le sol ou se posent les structures d'un monde tatami : le dessus des couches pleines, sous l'eau et la neige.
pub fn flat_ground(f: &Flat) -> i32 {
    let mut n = 0;
    for &(b, k) in f.layers {
        if matches!(b, WATER | SNOW_LAYER) {
            break;
        }
        n += k as i32;
    }
    (n - 1).max(0)
}

/// G69 : la mer d'un monde tatami pour ses structures : le dessus de son eau, ou la cote 1 de Minecraft (Y −63) s'il
/// n'en a pas.
pub fn flat_sea(f: &Flat) -> i32 {
    if f.layers.iter().any(|l| l.0 == WATER) {
        flat_top(f)
    } else {
        1
    }
}

/// G69 : la mer que voient les structures : celle du monde tatami, sinon celle de la graine.
pub fn structure_sea(seed: crate::gen::Seed) -> i32 {
    flat_of(seed).map_or(seed.sea(), flat_sea)
}

/// G69 : les structures d'un chunk du monde tatami (generation 4), celles que garde son prereglage, posees sur ses
/// couches.
pub fn flat_structures(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    let Some(f) = flat_of(seed) else { return };
    if f.sets.is_empty() {
        return;
    }
    let hs = [[flat_ground(f); 16]; 16];
    crate::structures::build(c, seed, cx, cz, &hs);
}

/// Un chunk du monde tatami : ses couches ; au vide celeste, la plate-forme de 33 sur 33 sous l'apparition.
pub fn flat_chunk(kind: u8, cx: i32, cz: i32) -> Chunk {
    match flat(kind) {
        Some(f) => layers_chunk(f, void(kind), cx, cz),
        None => Chunk::new(),
    }
}

/// G71 : le chunk du monde tatami d'une graine, personnalise ou non (la plate-forme du vide n'est que sous un vide
/// sans couches).
pub fn flat_chunk_of(seed: crate::gen::Seed, cx: i32, cz: i32) -> Chunk {
    match flat_of(seed) {
        Some(f) => layers_chunk(f, void(seed.kind()) && f.layers.is_empty(), cx, cz),
        None => Chunk::new(),
    }
}

fn layers_chunk(f: &Flat, void: bool, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    let mut y = 0usize;
    for &(b, n) in f.layers {
        let b = if b == SAGAN { crate::ishi::block(crate::ishi::SAGAN) } else { b };
        for _ in 0..n {
            if y >= H {
                break;
            }
            for z in 0..16 {
                for x in 0..16 {
                    c.set(x, y, z, b);
                }
            }
            y += 1;
        }
    }
    if void {
        for z in 0..16 {
            for x in 0..16 {
                let (wx, wz) = (cx * 16 + x as i32, cz * 16 + z as i32);
                if (wx - 8).abs() <= 16 && (wz - 8).abs() <= 16 {
                    c.set(x, VOID_FLOOR as usize, z, if (wx, wz) == (8, 8) { COBBLE } else { STONE });
                }
            }
        }
    }
    c
}

/// La hauteur de la plate-forme du vide celeste (3 dans Minecraft, decale de 64).
pub const VOID_FLOOR: i32 = 67;

/// G15 : les blocs de la grille de debogage, dans l'ordre de leurs numeros.
fn debug_blocks() -> &'static [B] {
    static ALL: std::sync::OnceLock<Vec<B>> = std::sync::OnceLock::new();
    ALL.get_or_init(|| base_ids().filter(|b| *b != AIR).collect())
}

/// Le bloc de la grille de debogage en (x, z), s'il y en a un : un bloc sur deux dans chaque sens, en un carre.
pub fn debug_block(x: i32, z: i32) -> Option<B> {
    let all = debug_blocks();
    let side = (all.len() as f64).sqrt().ceil() as i32;
    if x < 1 || z < 1 || x % 2 == 0 || z % 2 == 0 {
        return None;
    }
    let (gx, gz) = ((x - 1) / 2, (z - 1) / 2);
    if gx >= side {
        return None;
    }
    all.get((gz * side + gx) as usize).copied()
}

/// Un chunk de la grille de debogage : le plancher de verre partout, les blocs au-dessus.
pub fn debug_chunk(cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    for z in 0..16 {
        for x in 0..16 {
            c.set(x, DEBUG_FLOOR as usize, z, GLASS);
            if let Some(b) = debug_block(cx * 16 + x as i32, cz * 16 + z as i32) {
                c.set(x, DEBUG_Y as usize, z, b);
            }
        }
    }
    c
}

/// G71 : le sol ou l'on apparait dans le monde tatami d'une graine, personnalise ou non.
pub fn flat_spawn_of(seed: crate::gen::Seed) -> Option<i32> {
    if seed.kind() == DEBOGAGE {
        return Some(DEBUG_FLOOR);
    }
    let f = flat_of(seed)?;
    Some(if void(seed.kind()) && f.layers.is_empty() { VOID_FLOOR } else { flat_top(f) })
}

/// Le sol ou l'on apparait dans un monde tatami (ou sur le plancher de la grille de debogage).
pub fn flat_spawn(kind: u8) -> Option<i32> {
    if kind == DEBOGAGE {
        return Some(DEBUG_FLOOR);
    }
    let f = flat(kind)?;
    Some(if void(kind) { VOID_FLOOR } else { flat_top(f) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E10 : les neuf prereglages, leurs couches, leur dessus, la plate-forme du vide.
    #[test]
    fn the_flat_presets() {
        assert_eq!((0..COUNT).filter(|k| flat(*k).is_some()).count(), 9);
        let classic = flat_chunk(TATAMI, 0, 0);
        assert_eq!((classic.get(0, 0, 0), classic.get(3, 1, 3), classic.get(3, 3, 3), classic.get(3, 4, 3)), (BEDROCK, DIRT, GRASS, AIR));
        assert_eq!(flat_spawn(TATAMI), Some(3));
        assert_eq!(flat_spawn(TATAMI + 4), Some(63), "la neige ne compte pas");
        let water = flat_chunk(TATAMI + 2, 5, 5);
        assert_eq!(water.get(0, 169, 0), WATER);
        let void = flat_chunk(TATAMI + 8, 0, 0);
        assert_eq!((void.get(8, VOID_FLOOR as usize, 8), void.get(0, VOID_FLOOR as usize, 15)), (COBBLE, STONE));
        assert_eq!(flat_chunk(TATAMI + 8, 3, 0).b.iter().filter(|b| **b != AIR).count(), 0);
        assert_eq!(name(ARCHIPEL), "Grand archipel");
        assert_eq!((flat_ground(flat(TATAMI + 2).unwrap()), flat_ground(flat(TATAMI + 4).unwrap())), (79, 63));
    }

    /// G69 : les structures des prereglages tatami, celles de Minecraft : des villages au tatami classique, des
    /// kamakura au royaume de neige, des epaves au monde des eaux, des kofun et des galeries dans les dunes, rien de
    /// tel la ou Minecraft n'en met pas.
    #[test]
    fn flat_presets_keep_their_structures() {
        use crate::gen::{generate, Seed, SURFACE};
        use crate::structures::{find, Kind};
        let base = Seed::new(4242, 4);
        let classic = base.with_kind(TATAMI);
        let v = find(classic, Kind::Village, 0, 0, 4000).expect("un village au tatami classique");
        let c = generate(SURFACE, classic, v.x >> 4, v.z >> 4);
        assert!(c.b.iter().enumerate().filter(|(i, b)| **b != AIR && (i / 256) as i32 > 3).count() > 30, "le village se dresse sur le tatami");
        assert!(find(classic, Kind::Kofun, 0, 0, 3000).is_none() && find(classic, Kind::Ruin, 0, 0, 3000).is_none());
        assert!(find(base.with_kind(TATAMI + 4), Kind::Kamakura, 0, 0, 4000).is_some());
        let water = base.with_kind(TATAMI + 2);
        let e = find(water, Kind::Epave, 0, 0, 4000).expect("une epave au monde des eaux");
        assert!(e.y >= 79 && e.y < 100, "l'epave sur le fond : {}", e.y);
        let dunes = base.with_kind(TATAMI + 6);
        assert!(find(dunes, Kind::Kofun, 0, 0, 4000).is_some());
        let m = find(dunes, Kind::Kozan, 0, 0, 4000).expect("des galeries dans les dunes");
        assert!(m.y < 63, "les galeries sous le sable : {}", m.y);
        assert!(find(base.with_kind(TATAMI + 7), Kind::Village, 0, 0, 3000).is_none());
    }

    /// G71 : le texte des prereglages (aller et retour), un monde personnalise (ses couches, son pays, son
    /// apparition), les erreurs, et les autres graines qui gardent le leur.
    #[test]
    fn custom_flat_presets() {
        use crate::gen::{generate, pays_at, Seed, SURFACE};
        for k in 0..9u8 {
            let f = flat(TATAMI + k).unwrap();
            let want: Vec<(B, u16)> = f.layers.iter().map(|&(b, n)| (if b == SAGAN { crate::ishi::block(crate::ishi::SAGAN) } else { b }, n)).collect();
            assert_eq!(parse_layers(&flat_text(f)), Ok((want, f.pays)), "{} : {}", f.name, flat_text(f));
        }
        let mine = Flat { name: "", layers: &[(BEDROCK, 1), (STONE, 3), (SAND, 1)], pays: Pays::Desert, sets: &[], decor: false, lakes: false };
        let seed = Seed::new(777, 4).with_kind(TATAMI);
        set_custom(seed, &flat_text(&mine)).unwrap();
        let c = generate(SURFACE, seed, 40, 40);
        assert_eq!((c.get(3, 0, 3), c.get(3, 1, 3), c.get(3, 3, 3)), (BEDROCK, STONE, STONE));
        assert_eq!((pays_at(seed, 5, 5), flat_spawn_of(seed), seed.sea()), (Pays::Desert, Some(4), 1));
        assert_eq!(flat_of(Seed::new(778, 4).with_kind(TATAMI)).unwrap().layers.len(), 3, "les autres graines gardent le classique");
        assert_eq!(flat_of(seed).unwrap().sets, flat(TATAMI).unwrap().sets, "les structures du prereglage de depart");
        assert!(parse_layers("2*pas_un_bloc_du_tout").is_err() && parse_layers("0*air").is_err());
        assert!(parse_layers(&format!("400*{}", crate::props::key(STONE).unwrap())).is_err());
        assert_eq!(parse_layers("air;pays_inconnu").unwrap().1, Pays::Plains);
    }

    /// G70 : le decor des prereglages qui en ont (rêve du mineur, surface, dunes) : minerais dans la roche, herbes et
    /// arbres sur l'herbe, rien au prêt pour les shikake ; la mer de Minecraft (Y −63) sous les couches.
    #[test]
    fn flat_presets_keep_their_decor() {
        use crate::gen::{generate, Seed, SURFACE};
        let base = Seed::new(4242, 4);
        let surface = base.with_kind(TATAMI + 3);
        assert_eq!((surface.sea(), base.with_kind(TATAMI + 2).sea(), Seed::new(4242, 3).with_kind(TATAMI).sea()), (1, 169, 127));
        let (mut ores, mut plants, mut logs, mut layers) = (0, 0, 0, 0);
        for i in 0..6 {
            for j in 0..6 {
                let c = generate(SURFACE, surface, i, j);
                for (k, b) in c.b.iter().enumerate() {
                    let y = k / 256;
                    match *b {
                        COAL_ORE | IRON_ORE | COPPER_ORE => ores += 1,
                        b if crate::woods::is_log(b) => logs += 1,
                        b if y == 64 && b != AIR => plants += 1,
                        _ => {}
                    }
                    layers += (y == 63 && *b == GRASS) as usize;
                }
            }
        }
        assert!(ores > 50 && plants > 50 && layers > 8000, "minerais {ores}, plantes {plants}, herbe {layers}, bois {logs}");
        let miner = generate(SURFACE, base.with_kind(TATAMI + 1), 3, 3);
        assert!(miner.b.iter().filter(|b| **b == COAL_ORE).count() > 10);
        assert_eq!(generate(SURFACE, base.with_kind(TATAMI + 7), 3, 3).b, flat_chunk(TATAMI + 7, 3, 3).b, "rien au prêt pour les shikake");
    }

    /// G15 : le monde d'un seul pays, le monde-grotte sous son toit, le monde des nuages sans mer ni roche-mere, la
    /// grille de debogage.
    #[test]
    fn the_four_other_worlds() {
        use crate::gen::{generate, pays_at, Seed};
        use crate::pays::{Pays, ALL};
        let base = Seed::current(12345);
        let k = ALL.iter().position(|p| *p == Pays::CherryGrove).unwrap() as u8;
        let one = base.with_kind(SEUL_PAYS).with_pays(k);
        assert!((0..50).all(|i| pays_at(one, i * 397 - 9000, i * 211 - 5000) == Pays::CherryGrove));
        // Le monde-grotte : un toit plein a 192, de l'air au-dessus, des vides dessous, de la roche-mere en haut.
        let cave = base.with_kind(GROTTE);
        let (mut hollow, mut cells) = (0, 0);
        for i in 0..20 {
            let d = crate::chikei::column_density(cave, i * 53, i * 31);
            assert!(d[ROOF as usize] > 0.0 && d[ROOF as usize + 2] <= 0.0, "le toit");
            cells += 140;
            hollow += (40..180).filter(|y| d[*y] <= 0.0).count();
        }
        assert!(hollow * 10 > cells && hollow * 10 < cells * 8, "vides {hollow} sur {cells}");
        let c = generate(0, cave, 3, 3);
        assert_eq!(c.get(5, ROOF as usize, 5), BEDROCK);
        assert_eq!(c.get(5, ROOF as usize + 1, 5), AIR);
        // Le monde des nuages : des iles, ni mer ni roche-mere ni lave.
        let sky = base.with_kind(NUAGES);
        assert_eq!(sky.sea(), 0);
        let mut solid = 0;
        for cx in 0..4 {
            let c = generate(0, sky, cx * 5, 2);
            assert!(c.b.iter().all(|b| !matches!(*b, BEDROCK | WATER | LAVA)));
            assert!((0..16).all(|x| (0..60).all(|y| c.get(x, y, 3) == AIR)));
            solid += c.b.iter().filter(|b| **b != AIR).count();
        }
        assert!(solid > 1000, "des iles ({solid})");
        // La grille de debogage : chaque bloc une fois, sur un plancher de verre.
        let grid = base.with_kind(DEBOGAGE);
        let c = generate(0, grid, 0, 0);
        assert_eq!(c.get(1, DEBUG_Y as usize, 1), base_ids().find(|b| *b != AIR).unwrap());
        assert_eq!((c.get(2, DEBUG_Y as usize, 1), c.get(0, DEBUG_FLOOR as usize, 0)), (AIR, GLASS));
        let n = base_ids().filter(|b| *b != AIR).count();
        let side = (n as f64).sqrt().ceil() as i32;
        let placed: usize = (0..side).flat_map(|gz| (0..side).map(move |gx| (gx, gz))).filter(|&(gx, gz)| debug_block(2 * gx + 1, 2 * gz + 1).is_some()).count();
        assert_eq!(placed, n);
        assert_eq!(flat_spawn(DEBOGAGE), Some(DEBUG_FLOOR));
        assert_eq!(name(NUAGES), "Monde des nuages");
    }

    /// E10 : le grand archipel a des pays quatre fois plus grands ; le monde des kami, des montagnes plus hautes.
    #[test]
    fn archipelago_and_kami() {
        use crate::gen::{pays_at, Seed};
        let base = Seed::current(7);
        let changes = |s: Seed| (0..2000).filter(|i| pays_at(s, i * 16, 300) != pays_at(s, (i + 1) * 16, 300)).count();
        let (a, b) = (changes(base), changes(base.with_kind(ARCHIPEL)));
        assert!(b * 4 < a * 3, "frontieres : ordinaire {a}, archipel {b}");
        let tops = |s: Seed| (0..400).map(|i| crate::chikei::top_at(s, (i % 20) * 157, (i / 20) * 157)).collect::<Vec<_>>();
        let (n, k) = (tops(base), tops(base.with_kind(KAMI)));
        let high = |v: &[i32]| v.iter().filter(|h| **h > 230).count();
        assert!(high(&k) > high(&n) * 2 + 5, "sommets : ordinaire {}, kami {}", high(&n), high(&k));
        assert_eq!(base.with_kind(KAMI).gen(), base.gen());
        assert!(base.with_kind(TATAMI).flat() && !base.flat());
    }
}

//! Les bannieres nobori et leurs motifs, comme les bannieres de Minecraft 26.3 (BannerPatternLayers, LoomMenu,
//! BannerDuplicateRecipe, CauldronInteractions) :
//! - une banniere a une couleur de fond (celle de sa fourrure) et jusqu'a six motifs, poses l'un sur l'autre,
//!   chacun d'une couleur de teinture ;
//! - le metier hataori les tisse : une banniere, une teinture, et au besoin un pochoir katagami ; trente-deux
//!   motifs se tissent sans pochoir, dix autres demandent le leur (qui n'est pas use) ;
//! - une banniere a motifs et une banniere nue de la meme couleur, a l'etabli : la nue prend les motifs, l'autre
//!   reste ;
//! - le kama plein d'eau lave le dernier motif ;
//! - un bouclier et une banniere, a l'etabli : le bouclier prend le fond et les motifs de la banniere
//!   (ShieldDecorationRecipe).
//!
//! Les motifs voyagent avec l'objet (`Stack::art`) et avec le bloc pose (`Chunk::art`), en un seul nombre.
use crate::blocks::B;
use crate::items::{self, Id, Slot, Stack};

/// Motifs que porte une banniere, au plus.
pub const MAX_LAYERS: usize = 6;
/// Nombre de motifs.
pub const PATTERNS: u8 = 42;
/// Les premiers motifs se tissent sans pochoir ; les suivants demandent leur katagami.
pub const FREE: u8 = 32;

pub const SQUARE_BOTTOM_LEFT: u8 = 0;
pub const SQUARE_BOTTOM_RIGHT: u8 = 1;
pub const SQUARE_TOP_LEFT: u8 = 2;
pub const SQUARE_TOP_RIGHT: u8 = 3;
pub const STRIPE_BOTTOM: u8 = 4;
pub const STRIPE_TOP: u8 = 5;
pub const STRIPE_LEFT: u8 = 6;
pub const STRIPE_RIGHT: u8 = 7;
pub const STRIPE_CENTER: u8 = 8;
pub const STRIPE_MIDDLE: u8 = 9;
pub const STRIPE_DOWNRIGHT: u8 = 10;
pub const STRIPE_DOWNLEFT: u8 = 11;
pub const SMALL_STRIPES: u8 = 12;
pub const CROSS: u8 = 13;
pub const STRAIGHT_CROSS: u8 = 14;
pub const TRIANGLE_BOTTOM: u8 = 15;
pub const TRIANGLE_TOP: u8 = 16;
pub const TRIANGLES_BOTTOM: u8 = 17;
pub const TRIANGLES_TOP: u8 = 18;
pub const DIAGONAL_LEFT: u8 = 19;
pub const DIAGONAL_UP_RIGHT: u8 = 20;
pub const DIAGONAL_UP_LEFT: u8 = 21;
pub const DIAGONAL_RIGHT: u8 = 22;
pub const CIRCLE: u8 = 23;
pub const RHOMBUS: u8 = 24;
pub const HALF_VERTICAL: u8 = 25;
pub const HALF_HORIZONTAL: u8 = 26;
pub const HALF_VERTICAL_RIGHT: u8 = 27;
pub const HALF_HORIZONTAL_BOTTOM: u8 = 28;
pub const BORDER: u8 = 29;
pub const GRADIENT: u8 = 30;
pub const GRADIENT_UP: u8 = 31;
/// Les dix motifs a pochoir, dans l'ordre de leurs katagami.
pub const YAMAGATA: u8 = 32;
pub const ISHIGAKI: u8 = 33;
pub const CHOCHIN: u8 = 34;
pub const DOKURO: u8 = 35;
pub const KIKU: u8 = 36;
pub const TOMOE: u8 = 37;
pub const GLOBE: u8 = 38;
pub const INOSHISHI: u8 = 39;
pub const UZUMAKI: u8 = 40;
pub const KAZE: u8 = 41;

/// Le nom de chaque motif, tel que l'infobulle d'une banniere le donne (suivi de sa couleur).
pub const NAMES: [&str; PATTERNS as usize] = [
    "Carré en bas à gauche",
    "Carré en bas à droite",
    "Carré en haut à gauche",
    "Carré en haut à droite",
    "Bande du bas",
    "Bande du haut",
    "Bande de gauche",
    "Bande de droite",
    "Bande verticale",
    "Bande horizontale",
    "Diagonale descendante",
    "Diagonale montante",
    "Rayures shima",
    "Croix en diagonale",
    "Croix droite",
    "Triangle du bas",
    "Triangle du haut",
    "Écailles uroko du bas",
    "Écailles uroko du haut",
    "Moitié en haut à gauche",
    "Moitié en bas à droite",
    "Moitié en bas à gauche",
    "Moitié en haut à droite",
    "Disque hinomaru",
    "Losange hishi",
    "Moitié gauche",
    "Moitié haute",
    "Moitié droite",
    "Moitié basse",
    "Bordure",
    "Dégradé bokashi du haut",
    "Dégradé bokashi du bas",
    "Bordure yamagata",
    "Champ ishigaki",
    "Emblème de la lanterne hantée",
    "Emblème du crâne dokuro",
    "Emblème du chrysanthème kiku",
    "Emblème mitsudomoe",
    "Emblème du globe",
    "Emblème du sanglier inoshishi",
    "Emblème du tourbillon uzumaki",
    "Emblème du vent kaze",
];

/// Ce que chaque katagami porte, pour son nom : « Katagami (bordure yamagata) ».
pub const KATAGAMI_NAMES: [&str; 10] = [
    "Katagami (bordure yamagata)",
    "Katagami (champ ishigaki)",
    "Katagami (lanterne hantée)",
    "Katagami (crâne dokuro)",
    "Katagami (chrysanthème kiku)",
    "Katagami (mitsudomoe)",
    "Katagami (globe)",
    "Katagami (sanglier inoshishi)",
    "Katagami (tourbillon uzumaki)",
    "Katagami (vent kaze)",
];

/// Chaque motif d'une banniere tient dans un chiffre en base `RADIX` : 0 pour rien, sinon 1 + motif x 16 +
/// couleur. Six chiffres font moins de 57 bits.
const RADIX: u64 = 1 + PATTERNS as u64 * 16;

/// La parure d'un bouclier pare d'une banniere garde, au-dessus des motifs (qui tiennent en 57 bits), la couleur
/// du fond : 1 + couleur, a partir du bit 58. Rien pour une banniere : son objet dit sa couleur.
const BASE_SHIFT: u32 = 58;
const LAYERS: u64 = (1 << BASE_SHIFT) - 1;

/// Les motifs seuls d'une parure, sans le fond d'un bouclier.
pub fn layers(art: u64) -> u64 {
    art & LAYERS
}

/// La couleur du fond d'un bouclier pare d'une banniere ; aucune pour un bouclier nu.
pub fn shield_base(art: u64) -> Option<u8> {
    let base = (art >> BASE_SHIFT) & 31;
    (1..=16).contains(&base).then(|| base as u8 - 1)
}

/// La parure d'un bouclier : le fond d'une banniere et ses motifs.
pub fn shield_art(base: u8, art: u64) -> u64 {
    layers(art) | ((base & 15) as u64 + 1) << BASE_SHIFT
}

/// Les motifs d'une parure, du premier pose au dernier : (motif, couleur).
pub fn unpack(art: u64) -> Vec<(u8, u8)> {
    let mut art = layers(art);
    let mut out = Vec::new();
    while out.len() < MAX_LAYERS && art % RADIX != 0 {
        let x = art % RADIX - 1;
        out.push(((x / 16) as u8, (x % 16) as u8));
        art /= RADIX;
    }
    out
}

/// La parure faite de ces motifs (les six premiers, ceux qui existent).
pub fn pack(layers: &[(u8, u8)]) -> u64 {
    let kept: Vec<&(u8, u8)> = layers.iter().filter(|(p, _)| *p < PATTERNS).take(MAX_LAYERS).collect();
    kept.iter().rev().fold(0, |a, (p, c)| a * RADIX + 1 + *p as u64 * 16 + (*c & 15) as u64)
}

/// Combien de motifs porte cette parure.
pub fn count(art: u64) -> usize {
    unpack(art).len()
}

/// La parure avec un motif de plus par-dessus, s'il reste de la place.
pub fn push(art: u64, pattern: u8, color: u8) -> Option<u64> {
    let mut layers = unpack(art);
    if layers.len() >= MAX_LAYERS || pattern >= PATTERNS {
        return None;
    }
    layers.push((pattern, color & 15));
    Some(pack(&layers))
}

/// La parure sans son dernier motif (ce que fait le kama plein d'eau).
pub fn pop(art: u64) -> u64 {
    let mut layers = unpack(art);
    layers.pop();
    pack(&layers)
}

/// La hata des nobushi (la banniere sinistre de Minecraft, que porte le chef d'une bande) : blanche, un losange
/// cyan, une bande grise, une bande noire, un disque gris clair, une tete de mort noire, une bordure noire.
pub fn omen() -> u64 {
    pack(&[(STRIPE_CENTER, 7), (RHOMBUS, 9), (STRIPE_MIDDLE, 15), (CIRCLE, 8), (DOKURO, 15), (BORDER, 15)])
}

/// La hata des nobushi, l'objet.
pub fn omen_stack() -> Stack {
    Stack { art: omen(), ..Stack::new(crate::dyes::banner(0) as Id, 1) }
}

/// Une pile est-elle la hata des nobushi ?
pub fn is_omen(st: &Stack) -> bool {
    banner(st.id) == Some(0) && layers(st.art) == omen()
}

/// Une banniere (l'objet) et sa couleur.
pub fn banner(id: Id) -> Option<u8> {
    crate::dyes::banner_color(id as B)
}

/// Le motif que porte un katagami.
pub fn katagami(id: Id) -> Option<u8> {
    (items::KATAGAMI..items::KATAGAMI + (PATTERNS - FREE) as Id).contains(&id).then(|| FREE + (id - items::KATAGAMI) as u8)
}

/// Le katagami d'un motif a pochoir.
pub fn katagami_of(pattern: u8) -> Option<Id> {
    (FREE..PATTERNS).contains(&pattern).then(|| items::KATAGAMI + (pattern - FREE) as Id)
}

/// Ce que chaque case du metier accepte : la banniere (0), la teinture (1), le katagami (2).
pub fn loom_accepts(slot: u8, id: Id) -> bool {
    match slot {
        0 => banner(id).is_some(),
        1 => crate::dyes::dye_color(id).is_some(),
        2 => katagami(id).is_some(),
        _ => false,
    }
}

/// Les motifs que le metier propose : celui du katagami pose, sinon les trente-deux qui s'en passent.
pub fn selectable(pat: Slot) -> Vec<u8> {
    match pat {
        Some(st) => katagami(st.id).into_iter().collect(),
        None => (0..FREE).collect(),
    }
}

/// Le motif choisi au metier, apres un changement de ses cases (LoomMenu.slotsChanged) : aucun sans banniere ou
/// sans teinture ; le seul propose s'il n'y en a qu'un ; celui d'avant s'il est encore propose ; aucun quand la
/// banniere porte deja ses six motifs.
pub fn selection(prev: Option<u8>, banner_slot: Slot, dye: Slot, pat: Slot) -> Option<u8> {
    let (b, _) = (banner_slot.filter(|s| banner(s.id).is_some())?, dye.filter(|s| crate::dyes::dye_color(s.id).is_some())?);
    let list = selectable(pat);
    let sel = if list.len() == 1 { Some(list[0]) } else { prev.filter(|p| list.contains(p)) };
    sel.filter(|_| count(b.art) < MAX_LAYERS)
}

/// Ce que le metier rend : une banniere pareille a celle posee, avec le motif choisi en plus, de la couleur de la
/// teinture.
pub fn woven(banner_slot: Slot, dye: Slot, sel: Option<u8>) -> Option<Stack> {
    let b = banner_slot.filter(|s| banner(s.id).is_some())?;
    let color = crate::dyes::dye_color(dye?.id)?;
    Some(Stack { n: 1, art: push(b.art, sel?, color)?, ..b })
}

/// La copie d'une banniere a l'etabli (BannerDuplicateRecipe) : deux bannieres de la meme couleur, et rien
/// d'autre, l'une a motifs, l'autre nue. Rend la copie et la case de la banniere a motifs, qui reste.
pub fn duplicate(grid: &[Slot]) -> Option<(Stack, usize)> {
    let used: Vec<(usize, Stack)> = grid.iter().enumerate().filter_map(|(i, s)| s.map(|st| (i, st))).collect();
    let [(i, a), (j, b)] = used[..] else { return None };
    if banner(a.id).is_none() || a.id != b.id {
        return None;
    }
    let (at, source) = match (a.art != 0, b.art != 0) {
        (true, false) => (i, a),
        (false, true) => (j, b),
        _ => return None,
    };
    Some((Stack { n: 1, ..source }, at))
}

/// Le bouclier pare d'une banniere, a l'etabli (ShieldDecorationRecipe) : un bouclier sans motifs et une banniere,
/// et rien d'autre. Il prend le fond et les motifs de la banniere, et garde son usure et ses enchantements ; la
/// banniere est prise. Un bouclier au fond uni (pare d'une banniere nue) se pare de nouveau.
pub fn decorate(grid: &[Slot]) -> Option<Stack> {
    let used: Vec<Stack> = grid.iter().flatten().copied().collect();
    let [a, b] = used[..] else { return None };
    let (shield, cloth) = if a.id == items::SHIELD { (a, b) } else { (b, a) };
    let color = banner(cloth.id)?;
    (shield.id == items::SHIELD && layers(shield.art) == 0).then(|| Stack { n: 1, art: shield_art(color, cloth.art), ..shield })
}

/// Les lignes de l'infobulle d'une banniere : ses motifs, du premier au dernier, avec leur couleur.
pub fn lines(art: u64) -> Vec<String> {
    unpack(art).iter().map(|(p, c)| format!("{} ({})", NAMES[*p as usize], crate::dyes::MASC[*c as usize])).collect()
}

/// Le sens d'une banniere debout, sur seize, pour le regard de qui la pose (BannerBlock.getStateForPlacement) :
/// elle lui fait face. 0 : sa face regarde +z ; les sens tournent vers +x.
pub fn rotation(yaw: f64) -> u8 {
    let turn = (yaw + std::f64::consts::PI) / std::f64::consts::TAU * 16.0;
    ((turn + 0.5).floor() as i64).rem_euclid(16) as u8
}

/// Les six directions, de celle que le regard suit le mieux a celle qu'il suit le moins
/// (Direction.orderedByNearest).
pub fn nearest_directions(look: [f64; 3]) -> [[i32; 3]; 6] {
    let mut dirs = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
    let dot = |d: &[i32; 3]| d[0] as f64 * look[0] + d[1] as f64 * look[1] + d[2] as f64 * look[2];
    dirs.sort_by(|a, b| dot(b).partial_cmp(&dot(a)).unwrap_or(std::cmp::Ordering::Equal));
    dirs
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dyes;

    #[test]
    fn layers_pack_into_one_number() {
        assert_eq!(unpack(0), vec![]);
        let six = [(CIRCLE, dyes::RED), (BORDER, dyes::BLACK), (KAZE, dyes::WHITE), (SQUARE_BOTTOM_LEFT, dyes::WHITE), (GRADIENT_UP, dyes::BLUE), (KIKU, dyes::YELLOW)];
        let art = pack(&six);
        assert_eq!(unpack(art), six.to_vec());
        assert_eq!(count(art), 6);
        // Le plus grand nombre possible tient en 57 bits : il reste de la place au-dessus.
        let top = pack(&[(PATTERNS - 1, 15); 6]);
        assert!(top < 1 << 57);
        assert_eq!(unpack(top), vec![(PATTERNS - 1, 15); 6]);
        // Un septieme motif ne tient pas ; le kama lave le dernier.
        assert_eq!(push(art, CROSS, dyes::RED), None);
        assert_eq!(unpack(pop(art)), six[..5].to_vec());
        assert_eq!(push(0, SQUARE_BOTTOM_LEFT, dyes::WHITE).map(unpack), Some(vec![(SQUARE_BOTTOM_LEFT, dyes::WHITE)]));
        assert_eq!(push(0, PATTERNS, dyes::WHITE), None);
        assert_eq!(pop(0), 0);
        assert_eq!(lines(pack(&[(CIRCLE, dyes::RED), (BORDER, dyes::BLACK)])), vec!["Disque hinomaru (rouge)", "Bordure (noir)"]);
    }

    /// Un bouclier et une banniere, seuls dans la grille : le bouclier prend le fond et les motifs, et garde son
    /// usure et ses enchantements ; un bouclier deja orne de motifs ne se pare plus.
    #[test]
    fn a_banner_decorates_a_shield() {
        let art = pack(&[(CIRCLE, dyes::RED), (BORDER, dyes::BLACK)]);
        let worn = Stack { dur: 100, ench: crate::ench::Ench::NONE.with(crate::ench::UNBREAKING, 2), ..Stack::new(items::SHIELD, 1) };
        let red = Stack { art, ..Stack::new(dyes::banner(dyes::RED) as Id, 3) };
        let mut grid: Vec<Slot> = vec![None; 9];
        (grid[2], grid[6]) = (Some(red), Some(worn));
        let out = decorate(&grid).expect("un bouclier pare");
        assert_eq!((out.id, out.n, out.dur, out.ench), (items::SHIELD, 1, 100, worn.ench));
        assert_eq!((shield_base(out.art), layers(out.art), unpack(out.art)), (Some(dyes::RED), art, unpack(art)));
        assert_eq!(lines(out.art), vec!["Disque hinomaru (rouge)", "Bordure (noir)"]);
        // Dans l'autre ordre aussi ; avec autre chose dans la grille, rien.
        grid.swap(2, 6);
        assert_eq!(decorate(&grid), Some(out));
        grid[0] = Some(Stack::new(items::STICK, 1));
        assert_eq!(decorate(&grid), None);
        grid[0] = None;
        // Un bouclier a motifs ne se pare plus ; un bouclier au fond uni, si (la banniere noire remplace la blanche).
        grid[2] = Some(out);
        assert_eq!(decorate(&grid), None);
        let plain = decorate(&[Some(worn), Some(Stack::new(dyes::banner(dyes::WHITE) as Id, 1))]).expect("fond uni");
        assert_eq!((shield_base(plain.art), layers(plain.art), count(plain.art)), (Some(dyes::WHITE), 0, 0));
        assert_ne!(plain.art, 0, "un fond blanc se distingue d'un bouclier nu");
        let again = decorate(&[Some(plain), Some(Stack::new(dyes::banner(dyes::BLACK) as Id, 1))]).expect("pare de nouveau");
        assert_eq!(shield_base(again.art), Some(dyes::BLACK));
        // Un bouclier nu n'a pas de fond ; deux boucliers, deux bannieres : rien.
        assert_eq!((shield_base(0), shield_base(art)), (None, None));
        assert_eq!(decorate(&[Some(worn), Some(worn)]), None);
        assert_eq!(decorate(&[Some(red), Some(red)]), None);
        // Le fond tient au-dessus des six plus grands motifs sans les toucher.
        let top = pack(&[(PATTERNS - 1, 15); 6]);
        assert_eq!((layers(shield_art(15, top)), shield_base(shield_art(15, top))), (top, Some(15)));
    }

    #[test]
    fn the_loom_weaves_one_layer_at_a_time() {
        let banner_item = Stack::new(dyes::banner(dyes::WHITE) as Id, 3);
        let red = Stack::new(dyes::dye(dyes::RED), 2);
        let kiku = Stack::new(katagami_of(KIKU).unwrap(), 1);
        assert_eq!((banner(banner_item.id), katagami(kiku.id), katagami(red.id)), (Some(dyes::WHITE), Some(KIKU), None));
        assert!(loom_accepts(0, banner_item.id) && loom_accepts(1, red.id) && loom_accepts(2, kiku.id));
        assert!(!loom_accepts(0, red.id) && !loom_accepts(1, kiku.id) && !loom_accepts(2, banner_item.id));
        // Sans pochoir : les trente-deux motifs libres, et rien de choisi d'avance.
        assert_eq!(selectable(None).len(), 32);
        assert_eq!(selection(None, Some(banner_item), Some(red), None), None);
        assert_eq!(selection(Some(CIRCLE), Some(banner_item), Some(red), None), Some(CIRCLE));
        // Un motif a pochoir ne se choisit pas sans lui ; avec un katagami, son motif est choisi d'office.
        assert_eq!(selection(Some(KIKU), Some(banner_item), Some(red), None), None);
        assert_eq!(selection(None, Some(banner_item), Some(red), Some(kiku)), Some(KIKU));
        assert_eq!(selection(Some(CIRCLE), Some(banner_item), Some(red), Some(kiku)), Some(KIKU));
        // Sans banniere ou sans teinture, rien.
        assert_eq!(selection(Some(CIRCLE), None, Some(red), None), None);
        assert_eq!(selection(Some(CIRCLE), Some(banner_item), None, None), None);
        // Une banniere tissee, une seule, avec le motif de plus.
        let out = woven(Some(banner_item), Some(red), Some(CIRCLE)).unwrap();
        assert_eq!((out.id, out.n, unpack(out.art)), (banner_item.id, 1, vec![(CIRCLE, dyes::RED)]));
        assert_eq!(woven(Some(banner_item), Some(red), None), None);
        // Six motifs : le metier ne propose plus rien.
        let full = Stack { art: pack(&[(CIRCLE, 0); 6]), ..banner_item };
        assert_eq!(selection(Some(CIRCLE), Some(full), Some(red), None), None);
        assert_eq!(woven(Some(full), Some(red), Some(CIRCLE)), None);
    }

    #[test]
    fn a_banner_is_copied_onto_a_blank_one() {
        let white = dyes::banner(dyes::WHITE) as Id;
        let art = pack(&[(CIRCLE, dyes::RED)]);
        let mut grid: Vec<Slot> = vec![None; 9];
        grid[2] = Some(Stack { art, ..Stack::new(white, 1) });
        grid[6] = Some(Stack::new(white, 4));
        let (copy, kept) = duplicate(&grid).unwrap();
        assert_eq!((copy.id, copy.n, copy.art, kept), (white, 1, art, 2));
        // Deux bannieres nues, deux a motifs, deux couleurs, ou un troisieme objet : rien.
        grid[2] = Some(Stack::new(white, 1));
        assert!(duplicate(&grid).is_none());
        grid[2] = Some(Stack { art, ..Stack::new(white, 1) });
        grid[6] = Some(Stack { art, ..Stack::new(white, 1) });
        assert!(duplicate(&grid).is_none());
        grid[6] = Some(Stack::new(dyes::banner(dyes::RED) as Id, 1));
        assert!(duplicate(&grid).is_none());
        grid[6] = Some(Stack::new(white, 1));
        grid[0] = Some(Stack::new(items::STICK, 1));
        assert!(duplicate(&grid).is_none());
    }

    #[test]
    fn a_banner_faces_whoever_sets_it() {
        use std::f64::consts::PI;
        // On regarde vers +z : la banniere regarde -z (le sens 8).
        assert_eq!(rotation(0.0), 8);
        assert_eq!(rotation(PI), 0);
        assert_eq!(rotation(PI / 2.0), 12);
        assert_eq!(rotation(-PI / 2.0), 4);
        assert_eq!(rotation(PI / 8.0), 9);
        assert_eq!(rotation(2.0 * PI + 0.01), 8);
        // Le regard plonge un peu vers +x : le sol d'abord, puis +x.
        let d = nearest_directions([0.5, -0.8, 0.1]);
        assert_eq!((d[0], d[1], d[5]), ([0, -1, 0], [1, 0, 0], [0, 1, 0]));
    }
}

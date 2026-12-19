//! G105 : les entités accrochées (HangingEntity, Painting, ItemFrame et GlowItemFrame de Minecraft 26.3). Le
//! kakejiku, la tokonoma et la hotaru-tokonoma ne sont plus des blocs mais des entités tenues contre un bloc :
//! - leur case (`Data::cell`) et leur sens (`Data::meta` : comme `kakejiku::face` pour le kakejiku, comme
//!   `tokonoma::face` et `tokonoma::turn` pour les tokonoma) ; la peinture (`Data::variant`) ; l'objet exposé
//!   (`Data::item` et sa parure `Data::art`, le serveur gardant l'objet entier dans la main de l'entité) ; si elle
//!   est fixe (`Fixed`) ou invisible (`Invisible`) ;
//! - leur boîte : un seizième d'épaisseur contre l'appui, de la taille de la peinture (Painting.calculateBoundingBox),
//!   ou le cadre de douze seizièmes sur douze ;
//! - elles tiennent (survives) tant qu'aucun bloc ne heurte leur boîte, que chaque bloc derrière elles est plein
//!   (BlockState.isSolid : sa boîte de collision mesure en moyenne au moins 0,729 bloc de côté, ou un bloc de haut)
//!   ou une diode (contre un mur seulement pour la tokonoma), et qu'aucune autre ne les chevauche (canCoexist : un
//!   kakejiku ne chevauche aucun kakejiku ni rien de tourné comme lui ; une tokonoma, rien de tourné comme elle) ;
//!   le serveur le vérifie toutes les cent ticks ; la tokonoma fixe tient toujours ;
//! - on les vise, on les frappe, on les touche comme des entités ; un bloc peut se poser dans leur case (elles
//!   tombent ensuite) ; elles ne retiennent pas les corps.
use crate::blocks::{self, B};
use crate::items::Id;
use crate::kakejiku::VARIANTS;
use crate::kazari::Data;

/// Le kakejiku (Painting).
pub const KAKEJIKU: crate::mobs::Espece = 215;
/// La tokonoma (ItemFrame).
pub const TOKONOMA: crate::mobs::Espece = 216;
/// La hotaru-tokonoma (GlowItemFrame).
pub const HOTARU: crate::mobs::Espece = 217;

/// Les sens de Minecraft : à plat (`facing` du tableau : sud, ouest, nord, est) et dans l'espace (`Facing` du
/// cadre : bas, haut, nord, sud, ouest, est).
pub const FACING2: [[i32; 3]; 4] = [[0, 0, 1], [-1, 0, 0], [0, 0, -1], [1, 0, 0]];
pub const FACING3: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// Une entité accrochée ?
pub fn is(kind: crate::mobs::Espece) -> bool {
    (KAKEJIKU..=HOTARU).contains(&kind)
}

/// Une tokonoma (lumineuse ou non) ?
pub fn frame(kind: crate::mobs::Espece) -> bool {
    kind == TOKONOMA || kind == HOTARU
}

/// L'objet qui l'accroche, et qu'elle rend.
pub fn item(kind: crate::mobs::Espece) -> Id {
    match kind {
        KAKEJIKU => crate::kakejiku::KAKEJIKU as Id,
        TOKONOMA => crate::tokonoma::TOKONOMA as Id,
        _ => crate::tokonoma::HOTARU as Id,
    }
}

/// L'entité qu'accroche cet objet.
pub fn of_item(id: Id) -> Option<crate::mobs::Espece> {
    [KAKEJIKU, TOKONOMA, HOTARU].into_iter().find(|k| item(*k) == id)
}

/// Celle que portait l'ancien bloc.
pub fn of_block(b: B) -> Option<crate::mobs::Espece> {
    of_item(b as Id)
}

/// La meta d'un kakejiku qui regarde vers `d` (un des quatre sens de `DIRS4`).
pub fn painting_meta(d: [i32; 3]) -> u8 {
    crate::signal::DIRS4.iter().position(|q| *q == d).unwrap_or(0) as u8
}

/// Le sens où elle regarde (hors de son appui).
pub fn face(kind: crate::mobs::Espece, d: &Data) -> [i32; 3] {
    if kind == KAKEJIKU {
        crate::kakejiku::face(d.meta)
    } else {
        crate::tokonoma::face(d.meta)
    }
}

/// La peinture d'un kakejiku.
pub fn variant(d: &Data) -> usize {
    (d.variant as usize).min(VARIANTS.len() - 1)
}

/// Les cases qu'elle couvre (pour le kakejiku : (case, colonne, rangée) de sa peinture).
pub fn cells(kind: crate::mobs::Espece, d: &Data) -> Vec<([i32; 3], u8, u8)> {
    if kind == KAKEJIKU {
        let v = VARIANTS[variant(d)];
        crate::kakejiku::cells(d.cell, face(kind, d), v.w, v.h)
    } else {
        vec![(d.cell, 0, 0)]
    }
}

/// Les blocs qui la portent : derrière chacune de ses cases.
pub fn support(kind: crate::mobs::Espece, d: &Data) -> Vec<[i32; 3]> {
    let f = face(kind, d);
    cells(kind, d).into_iter().map(|(c, _, _)| [c[0] - f[0], c[1] - f[1], c[2] - f[2]]).collect()
}

/// Sa boîte dans le monde (x0, y0, z0, x1, y1, z1).
pub fn bounds(kind: crate::mobs::Espece, d: &Data) -> [f64; 6] {
    if kind == KAKEJIKU {
        let f = face(kind, d);
        let mut b = [f64::MAX, f64::MAX, f64::MAX, f64::MIN, f64::MIN, f64::MIN];
        for (c, _, _) in cells(kind, d) {
            for a in 0..3 {
                b[a] = b[a].min(c[a] as f64);
                b[a + 3] = b[a + 3].max(c[a] as f64 + 1.0);
            }
        }
        // Un seizième d'épaisseur, contre l'appui.
        for a in 0..3 {
            if f[a] > 0 {
                b[a + 3] = b[a] + 1.0 / 16.0;
            } else if f[a] < 0 {
                b[a] = b[a + 3] - 1.0 / 16.0;
            }
        }
        b
    } else {
        let x = crate::tokonoma::frame(d.meta);
        std::array::from_fn(|k| d.cell[k % 3] as f64 + x[k] as f64)
    }
}

/// Son centre : là où se tient l'entité.
pub fn center(kind: crate::mobs::Espece, d: &Data) -> [f64; 3] {
    let b = bounds(kind, d);
    [(b[0] + b[3]) / 2.0, (b[1] + b[4]) / 2.0, (b[2] + b[5]) / 2.0]
}

/// Deux boîtes se chevauchent-elles (et pas seulement se touchent) ?
pub fn overlap(a: &[f64; 6], b: &[f64; 6]) -> bool {
    (0..3).all(|k| a[k] < b[k + 3] - 1e-6 && b[k] < a[k + 3] - 1e-6)
}

/// Un bloc plein, qui porte une entité accrochée (BlockState.isSolid, ou une diode si `diode`).
pub fn holds(b: B, m: u8, diode: bool) -> bool {
    if matches!(b, blocks::REPEATER | blocks::COMPARATOR) {
        return diode;
    }
    if !blocks::solid(b, m) {
        return false;
    }
    let boxes = blocks::boxes(b, m, true, |_, _| blocks::AIR);
    if boxes.is_empty() {
        return false;
    }
    let mut u = [f32::MAX, f32::MAX, f32::MAX, f32::MIN, f32::MIN, f32::MIN];
    for x in &boxes {
        for a in 0..3 {
            u[a] = u[a].min(x[a]);
            u[a + 3] = u[a + 3].max(x[a + 3]);
        }
    }
    let size = [u[3] - u[0], u[4] - u[1], u[5] - u[2]];
    (size[0] + size[1] + size[2]) / 3.0 >= 0.729_166_6 || size[1] >= 1.0
}

/// Le bloc `b` en `cell` heurte-t-il la boîte `bb` (hasLevelCollision) ?
pub fn collides(b: B, m: u8, cell: [i32; 3], bb: &[f64; 6]) -> bool {
    blocks::solid(b, m) && blocks::boxes(b, m, true, |_, _| blocks::AIR).iter().any(|x| overlap(&std::array::from_fn(|k| cell[k % 3] as f64 + x[k] as f64), bb))
}

/// Les cases où chercher les blocs qui la heurtent.
pub fn touched(bb: &[f64; 6]) -> Vec<[i32; 3]> {
    let mut out = Vec::new();
    for x in bb[0].floor() as i32..bb[3].ceil() as i32 {
        for y in bb[1].floor() as i32..bb[4].ceil() as i32 {
            for z in bb[2].floor() as i32..bb[5].ceil() as i32 {
                out.push([x, y, z]);
            }
        }
    }
    out
}

/// `kind` (données `d`) ne peut pas tenir là où est `other` (canCoexist) : leurs boîtes se chevauchent, et elles
/// regardent dans le même sens, ou ce sont deux kakejiku.
pub fn clashes(kind: crate::mobs::Espece, d: &Data, other: crate::mobs::Espece, od: &Data) -> bool {
    let same = face(kind, d) == face(other, od) || (kind == KAKEJIKU && other == KAKEJIKU);
    same && overlap(&bounds(kind, d), &bounds(other, od))
}

/// Tient-elle là, d'après ses blocs (`at` : le bloc et sa meta, None hors du monde chargé) ? (Pas le
/// chevauchement des autres : voir `clashes`.)
pub fn survives(kind: crate::mobs::Espece, d: &Data, at: impl Fn([i32; 3]) -> Option<(B, u8)>) -> bool {
    if frame(kind) && d.fixed {
        return true;
    }
    let bb = bounds(kind, d);
    if touched(&bb).into_iter().any(|q| at(q).is_some_and(|(b, m)| collides(b, m, q, &bb))) {
        return false;
    }
    let diode = kind == KAKEJIKU || face(kind, d)[1] == 0;
    support(kind, d).into_iter().all(|q| at(q).is_some_and(|(b, m)| holds(b, m, diode)))
}

/// Une peinture par son nom (sans accents ni majuscules) ou son numéro.
pub fn variant_of(word: &str) -> Option<usize> {
    let w = crate::commands::plain(word);
    let w = w.strip_prefix("epicube:").unwrap_or(&w);
    w.parse::<usize>().ok().filter(|k| *k < VARIANTS.len()).or_else(|| VARIANTS.iter().position(|v| crate::commands::plain(v.name) == w))
}

/// Le nom d'une peinture, comme l'écrit /donnees.
pub fn variant_word(k: usize) -> String {
    crate::commands::plain(VARIANTS[k.min(VARIANTS.len() - 1)].name)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G105 : les boîtes de Minecraft (un seizième contre le mur, le cadre de douze seizièmes) ; ce qui porte et ce
    /// qui heurte ; le chevauchement ; les noms des peintures ; les objets.
    #[test]
    fn hanging_entities_like_minecraft() {
        // Un deux-sur-deux tourné vers le nord (-z), accroché en (5, 10, 5) : il s'étend vers la droite de qui le
        // regarde (-x) et vers le haut ; son mur est en z = 6.
        let d = Data { cell: [5, 10, 5], variant: 16, meta: painting_meta([0, 0, -1]), ..Data::default() };
        assert_eq!((VARIANTS[16].w, VARIANTS[16].h), (2, 2));
        let b = bounds(KAKEJIKU, &d);
        assert_eq!(b, [4.0, 10.0, 6.0 - 1.0 / 16.0, 6.0, 12.0, 6.0]);
        assert_eq!(center(KAKEJIKU, &d), [5.0, 11.0, 6.0 - 1.0 / 32.0]);
        let mut wall = support(KAKEJIKU, &d);
        wall.sort();
        assert_eq!(wall, vec![[4, 10, 6], [4, 11, 6], [5, 10, 6], [5, 11, 6]]);
        // La tokonoma posée au sol (elle regarde en haut) : douze sur douze, un seizième d'épais.
        let f = Data { cell: [0, 64, 0], meta: crate::tokonoma::meta([0, 1, 0], 0), ..Data::default() };
        assert_eq!(bounds(TOKONOMA, &f), [0.125, 64.0, 0.125, 0.875, 64.0625, 0.875]);
        // Ce qui porte : la pierre, le demi-bloc (en moyenne 0,83), la palissade (haute d'un bloc et demi) ; pas le
        // tatami-goza, ni l'air ; la diode seulement si permis.
        assert!(holds(blocks::STONE, 0, false));
        assert!(!holds(blocks::AIR, 0, true));
        assert!(holds(blocks::COMPARATOR, 0, true) && !holds(blocks::COMPARATOR, 0, false));
        // Ce qui heurte : la pierre dans sa case ; pas l'air.
        assert!(collides(blocks::STONE, 0, [4, 10, 5], &b));
        assert!(!collides(blocks::AIR, 0, [4, 10, 5], &b));
        let world = |solid: bool| move |q: [i32; 3]| Some(if q[2] == 6 && solid { (blocks::STONE, 0) } else { (blocks::AIR, 0) });
        assert!(survives(KAKEJIKU, &d, world(true)));
        assert!(!survives(KAKEJIKU, &d, world(false)));
        // Deux kakejiku ne se chevauchent jamais ; une tokonoma tournée autrement chevauche un kakejiku.
        let small = Data { cell: [4, 11, 5], variant: 0, meta: d.meta, ..Data::default() };
        assert!(clashes(KAKEJIKU, &small, KAKEJIKU, &d));
        let side = Data { cell: [4, 10, 5], meta: crate::tokonoma::meta([1, 0, 0], 0), ..Data::default() };
        let flat = Data { cell: [4, 10, 5], meta: crate::tokonoma::meta([0, 0, -1], 0), ..Data::default() };
        assert!(!clashes(TOKONOMA, &side, TOKONOMA, &flat));
        assert!(clashes(TOKONOMA, &flat, KAKEJIKU, &d) && clashes(KAKEJIKU, &d, HOTARU, &flat));
        // La tokonoma fixe tient en l'air.
        let fixed = Data { fixed: true, ..flat.clone() };
        assert!(survives(TOKONOMA, &fixed, |_| Some((blocks::AIR, 0))) && !survives(TOKONOMA, &flat, |_| Some((blocks::AIR, 0))));
        assert_eq!(variant_of("Fuji"), Some(16));
        assert_eq!(variant_of("yuhi"), Some(11));
        assert_eq!(variant_of("16"), Some(16));
        assert_eq!(variant_word(11), "yuhi");
        assert_eq!(of_item(item(HOTARU)), Some(HOTARU));
        assert_eq!(of_block(crate::kakejiku::KAKEJIKU), Some(KAKEJIKU));
        assert_eq!(FACING2.iter().position(|q| *q == [0, 0, -1]), Some(2));
        assert_eq!(FACING3.iter().position(|q| *q == [1, 0, 0]), Some(5));
    }
}

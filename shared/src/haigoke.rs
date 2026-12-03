//! La haigoke, la mousse cendree du jardin pale de yanagi (la mousse pale de Minecraft 26.3 : pale_moss_block,
//! MossyCarpetBlock, HangingMossBlock, PaleMossDecorator), et la tache de mousse des deux mousses
//! (VegetationPatchFeature) :
//! - le **bloc de haigoke**, comme la mousse : l'engrais en etend une tache ou poussent tapis et herbes ;
//! - le **tapis de haigoke** : un tapis qui monte le long des murs qu'il touche, bas, ou haut quand un second tapis
//!   le coiffe ; ce second tapis (le haut) ne montre que des pans contre les murs ;
//! - la **haigoke pendante** : elle pend sous une face pleine ou sous sa pareille ; son bout se pose a part ;
//!   l'engrais l'allonge d'un bloc ; elle ne se recolte qu'aux ciseaux ;
//! - le jardin pale : au pied de ses yanagi, une tache de haigoke huit fois sur dix ; sous leur tronc et leurs
//!   feuillages, des haigoke pendantes.
use crate::blocks::*;
use crate::signal::{add, P3, DIRS4};
use crate::util::Rng;

/// Un pan du tapis, contre un mur : aucun, bas, haut.
pub const NONE: u8 = 0;
pub const LOW: u8 = 1;
pub const TALL: u8 = 2;

/// Le pan tourne vers `DIRS4[k]` (2 bits par cote, dans l'ordre de `DIRS4`).
pub fn side(m: u8, k: usize) -> u8 {
    (m >> (2 * k)) & 3
}

pub fn with_side(m: u8, k: usize, v: u8) -> u8 {
    (m & !(3 << (2 * k))) | (v & 3) << (2 * k)
}

/// Un tapis de haigoke, du bas ou du haut.
pub fn is_carpet(b: B) -> bool {
    matches!(b, HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE)
}

/// Le mur qui porte un pan : la face pleine du voisin tournee vers le tapis (MossyCarpetBlock.canSupportAtFace).
pub fn holds_side(get: &dyn Fn(P3) -> (B, u8), p: P3, k: usize) -> bool {
    let d = DIRS4[k];
    crate::tsuta::acceptable(get, add(p, d), d)
}

/// Les pans d'un tapis en `p` (MossyCarpetBlock.getUpdatedState) : contre chaque mur qui le porte ; en bas, haut si
/// le tapis du haut a un pan de ce cote, bas sinon ; en haut, bas, la ou le tapis du bas en a un. `create` : de
/// nouveaux pans peuvent naitre (a la pose) ; sinon un pan disparu ne revient pas.
pub fn updated(get: &dyn Fn(P3) -> (B, u8), p: P3, b: B, m: u8, create: bool) -> u8 {
    let mut out = 0;
    for k in 0..4 {
        if (!create && side(m, k) == NONE) || !holds_side(get, p, k) {
            continue;
        }
        let v = if b == HAIGOKE_SHIKI {
            let (ab, am) = get(add(p, [0, 1, 0]));
            if ab == HAIGOKE_SHIKI_UE && side(am, k) != NONE {
                TALL
            } else {
                LOW
            }
        } else {
            let (bb, bm) = get(add(p, [0, -1, 0]));
            if bb == HAIGOKE_SHIKI && side(bm, k) != NONE {
                LOW
            } else {
                NONE
            }
        };
        out = with_side(out, k, v);
    }
    out
}

/// Le tapis du haut que peut porter le tapis du bas en `p` (createTopperWithSideChance) : ses pans possibles, chacun
/// garde si `keep` le veut ; None s'il n'en garde aucun ou que la place est prise.
pub fn topper(get: &dyn Fn(P3) -> (B, u8), p: P3, base_m: u8, keep: &mut dyn FnMut() -> bool) -> Option<u8> {
    let q = add(p, [0, 1, 0]);
    let (ab, _) = get(q);
    if !(ab == AIR || crate::items::replaceable(ab)) || ab == HAIGOKE_SHIKI_UE {
        return None;
    }
    let mut m = 0;
    for k in 0..4 {
        if side(base_m, k) != NONE && holds_side(get, q, k) && keep() {
            m = with_side(m, k, LOW);
        }
    }
    (m != 0).then_some(m)
}

/// Une haigoke pendante tient-elle sous `above` (HangingMossBlock.canStayAtPosition) ?
pub fn hangs_under(above: B) -> bool {
    above == HAIGOKE_TARE || crate::tsuta::full_face(above, 0, [0, -1, 0])
}

/// Ce que mange une tache de mousse (l'etiquette `moss_replaceable`) : la pierre, l'ardoise, la terre et ce qui en
/// tient lieu, les deux mousses.
pub fn replaceable(b: B) -> bool {
    matches!(b, STONE | SLATE | DIRT | GRASS | SNOW | MOSS | HAIGOKE | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI | HOZUKI | HOZUKI_PLANT)
}

/// Une tache de mousse au sol (VegetationPatchFeature, sol `floor`, profondeur 1, hauteur 5) autour de `origin` :
/// de `radius` + 1 cases de rayon en x et en z, les coins exclus et les bords une fois sur quatre ; le sol a l'air
/// libre devient `ground`, et une case sur `veg` (de 0 a 1) recoit sa vegetation, tiree par `plant`. Rend les blocs
/// a poser, sol d'abord.
pub fn patch(get: &dyn Fn(P3) -> (B, u8), origin: P3, rng: &mut Rng, radius: (i32, i32), ground: B, veg: f32, plant: &dyn Fn(&mut Rng) -> B) -> Vec<(P3, B, u8)> {
    let xr = rng.range(radius.0, radius.1 + 1) + 1;
    let zr = rng.range(radius.0, radius.1 + 1) + 1;
    let mut out = Vec::new();
    let mut surface = Vec::new();
    for dx in -xr..=xr {
        for dz in -zr..=zr {
            let (x_edge, z_edge) = (dx.abs() == xr, dz.abs() == zr);
            if x_edge && z_edge || (x_edge || z_edge) && rng.f() > 0.75 {
                continue;
            }
            let mut q = [origin[0] + dx, origin[1], origin[2] + dz];
            let mut i = 0;
            while i < 5 && get(q).0 == AIR {
                q[1] -= 1;
                i += 1;
            }
            let mut i = 0;
            while i < 5 && get(q).0 != AIR {
                q[1] += 1;
                i += 1;
            }
            let below = add(q, [0, -1, 0]);
            let (bb, bm) = get(below);
            if get(q).0 == AIR && sturdy_up(bb, bm) && (bb == ground || replaceable(bb)) {
                if bb != ground {
                    out.push((below, ground, 0));
                }
                surface.push(q);
            }
        }
    }
    for q in surface {
        if rng.f() < veg {
            let b = plant(rng);
            out.push((q, b, 0));
        }
    }
    out
}

/// La vegetation de la haigoke (pale_moss_vegetation) : un tapis 25 fois sur 60, une herbe 25 fois, une grande herbe
/// 10 fois.
pub fn vegetation(rng: &mut Rng) -> B {
    match rng.range(0, 60) {
        0..25 => HAIGOKE_SHIKI,
        25..50 => TALLGRASS,
        _ => KAYA,
    }
}

/// Une haigoke pendante qui descend de `p` (PaleMossDecorator.addMossHanger) : tant que l'air continue dessous, un
/// bloc de plus une fois sur deux ; son bout en dernier (meta 1). `air(q)` dit si la case est libre.
pub fn hanger(p: P3, rng: &mut Rng, air: &dyn Fn(P3) -> bool) -> Vec<(P3, u8)> {
    let mut out = Vec::new();
    let mut q = p;
    while air(add(q, [0, -1, 0])) && rng.f() >= 0.5 {
        out.push((q, 0));
        q = add(q, [0, -1, 0]);
    }
    out.push((q, 1));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un sol de terre sous y = 0, un mur de pierre en x = 2.
    fn yard(q: P3) -> (B, u8) {
        if q[1] < 0 {
            (DIRT, 0)
        } else if q[0] == 2 {
            (STONE, 0)
        } else {
            (AIR, 0)
        }
    }

    #[test]
    fn carpets_climb_the_walls_they_touch() {
        // Contre le mur (+x, k = 0) : un pan bas ; au milieu : aucun.
        assert_eq!(updated(&yard, [1, 0, 0], HAIGOKE_SHIKI, 0, true), with_side(0, 0, LOW));
        assert_eq!(updated(&yard, [0, 0, 0], HAIGOKE_SHIKI, 0, true), 0);
        // Le tapis du haut garde le pan, et celui du bas devient haut.
        let base = with_side(0, 0, LOW);
        let top = topper(&yard, [1, 0, 0], base, &mut || true).unwrap();
        assert_eq!(top, with_side(0, 0, LOW));
        let stacked = |q: P3| if q == [1, 1, 0] { (HAIGOKE_SHIKI_UE, top) } else if q == [1, 0, 0] { (HAIGOKE_SHIKI, base) } else { yard(q) };
        assert_eq!(updated(&stacked, [1, 0, 0], HAIGOKE_SHIKI, base, false), with_side(0, 0, TALL));
        assert_eq!(updated(&stacked, [1, 1, 0], HAIGOKE_SHIKI_UE, top, false), top);
        // Sans mur, pas de tapis du haut ; un pan perdu ne revient pas sans pose.
        assert_eq!(topper(&yard, [0, 0, 0], 0, &mut || true), None);
        assert_eq!(topper(&yard, [1, 0, 0], base, &mut || false), None);
        assert_eq!(updated(&yard, [1, 0, 0], HAIGOKE_SHIKI, 0, false), 0);
        assert!(hangs_under(STONE) && hangs_under(HAIGOKE_TARE) && !hangs_under(AIR));
        // Ses tuiles suivent les icones des objets de la troisieme page, sans les toucher.
        assert!(t::ITEM_EXTRA + (crate::items::EXTRA_END - crate::items::EXTRA_BASE) <= t::FLORA2 && t::FLORA2 + 42 <= t::PAGE3 + 256);
    }

    #[test]
    fn patches_cover_the_ground_and_hangers_end_in_a_tip() {
        let flat = |q: P3| if q[1] < 0 { (GRASS, 0) } else { (AIR, 0) };
        let out = patch(&flat, [0, 0, 0], &mut Rng::new(4), (2, 4), HAIGOKE, 0.3, &vegetation);
        let ground = out.iter().filter(|o| o.1 == HAIGOKE).count();
        assert!(ground >= 20 && out.iter().filter(|o| o.1 == HAIGOKE).all(|o| o.0[1] == -1), "{ground}");
        assert!(out.iter().filter(|o| o.1 != HAIGOKE).all(|o| o.0[1] == 0 && matches!(o.1, HAIGOKE_SHIKI | TALLGRASS | KAYA)));
        let mut seen = [0; 3];
        for s in 0..600 {
            seen[match vegetation(&mut Rng::new(s)) {
                HAIGOKE_SHIKI => 0,
                TALLGRASS => 1,
                _ => 2,
            }] += 1;
        }
        assert!(seen[0] > 200 && seen[1] > 200 && seen[2] > 50 && seen[2] < 150, "{seen:?}");
        // Une pendante : son bout en dernier, et rien sous le sol.
        let h = hanger([0, 5, 0], &mut Rng::new(2), &|q| q[1] >= 0);
        assert_eq!(h.last().unwrap().1, 1);
        assert!(h.iter().rev().skip(1).all(|x| x.1 == 0) && h.iter().all(|x| x.0[1] >= 0));
        assert_eq!(hanger([0, 0, 0], &mut Rng::new(2), &|q| q[1] >= 0), vec![([0, 0, 0], 1)]);
    }
}

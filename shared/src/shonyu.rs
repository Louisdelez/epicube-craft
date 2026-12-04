//! Le shōnyū-seki, la pierre des concretions (D15f : DripstoneBlock et PointedDripstoneBlock de Minecraft 26.3) :
//! - la roche de shōnyū (quatre concretions) ; la concretion (`blocks::STALACTITE`) pend sous un dessous plein ou
//!   sous une autre qui pend, ou se dresse sur un dessus plein ou sur une autre dressee ; d'une case a l'autre, elle
//!   s'affine de sa base a sa pointe (base, milieu, tronc, pointe), et deux pointes qui se touchent se soudent ;
//! - sans appui, celle qui pend tombe avec tout ce qui pend sous elle, et sa pointe blesse ce qu'elle ecrase
//!   (la longueur, six au moins, par bloc de chute, quarante au plus) ; celle qui se dresse casse ; tomber sur une
//!   pointe dressee blesse deux fois plus, deux blocs et demi plus haut ;
//! - sous une roche de shōnyū qui porte une source d'eau, une concretion qui pend s'allonge, ou en fait pousser une
//!   au sol sous elle (une chance sur 88 par tic) ; elle fait goutter l'eau ou la lave au-dessus de sa racine dans
//!   le kama qui est sous sa pointe, et la boue au-dessus d'elle seche en argile.
//!
//! Meta d'une concretion : bit 0, elle pend ; bits 1 a 3, son epaisseur.
use crate::blocks::{self, B, AIR, LAVA, STALACTITE, WATER};

/// La roche de shōnyū, apres la roche ardente.
pub const SHONYU: B = crate::awa::END;
/// Fin (exclue).
pub const END: B = SHONYU + 1;

/// Meta : elle pend.
pub const DOWN: u8 = 1;
/// Epaisseurs : la pointe, deux pointes soudees, le tronc sous la pointe, le milieu, la base.
pub const TIP: u8 = 0;
pub const TIP_MERGE: u8 = 1;
pub const FRUSTUM: u8 = 2;
pub const MIDDLE: u8 = 3;
pub const BASE: u8 = 4;

/// Les chances par tic : pousser (0,011377778), goutter l'eau, goutter la lave.
pub const GROW_CHANCE: f64 = 0.011377778;
pub const WATER_DRIP: f64 = 0.17578125;
pub const LAVA_DRIP: f64 = 0.05859375;
/// La plus longue qui pousse encore ; la plus longue d'ou l'on goutte ; la hauteur ou l'on cherche le sol.
pub const MAX_GROWTH: i32 = 7;
pub const MAX_DRIP: i32 = 11;
pub const MAX_BELOW: i32 = 10;

/// Pend-elle ?
pub fn down(m: u8) -> bool {
    m & DOWN != 0
}

/// Son epaisseur.
pub fn thickness(m: u8) -> u8 {
    (m >> 1) & 7
}

/// La meta d'une concretion.
pub fn meta(down: bool, thick: u8) -> u8 {
    down as u8 | thick << 1
}

/// Une concretion ou une iō-toge (D15i, qui en suit les formes) ?
pub fn is_spike(b: B) -> bool {
    b == STALACTITE || b == crate::kanketsu::TOGE
}

/// Une concretion dans ce sens ?
pub fn pointed(s: (B, u8), down: bool) -> bool {
    is_spike(s.0) && self::down(s.1) == down
}

/// Une pointe (soudee comprise si `merged`) ?
pub fn is_tip(s: (B, u8), merged: bool) -> bool {
    is_spike(s.0) && (thickness(s.1) == TIP || (merged && thickness(s.1) == TIP_MERGE))
}

fn step(p: [i32; 3], dy: i32) -> [i32; 3] {
    [p[0], p[1] + dy, p[2]]
}

/// Le pas vers la pointe.
fn dir(down: bool) -> i32 {
    if down {
        -1
    } else {
        1
    }
}

/// Le bloc `s` porte-t-il une concretion dans ce sens (un dessous plein pour celle qui pend, un dessus plein pour
/// celle qui se dresse, ou une concretion de meme sens) ?
pub fn holds(down: bool, s: (B, u8)) -> bool {
    pointed(s, down) || if down { blocks::opaque(s.0) } else { blocks::sturdy_up(s.0, s.1) }
}

/// L'epaisseur de la concretion en `p` d'apres ses voisines (PointedDripstoneBlock.calculateDripstoneThickness) :
/// une pointe face a une pointe opposee se soude (si `merge`) ; sans concretion devant, une pointe ; devant une
/// pointe, un tronc ; sinon une base si rien ne la porte de meme sens, un milieu sinon.
pub fn thickness_at(p: [i32; 3], down: bool, merge: bool, get: impl Fn([i32; 3]) -> (B, u8)) -> u8 {
    let front = get(step(p, dir(down)));
    if pointed(front, !down) {
        return if merge { TIP_MERGE } else { TIP };
    }
    if !pointed(front, down) {
        return TIP;
    }
    if matches!(thickness(front.1), TIP | TIP_MERGE) {
        return FRUSTUM;
    }
    if pointed(get(step(p, -dir(down))), down) {
        MIDDLE
    } else {
        BASE
    }
}

/// Les epaisseurs d'une colonne de `len` concretions, de la base a la pointe.
pub fn column(len: usize) -> Vec<u8> {
    (0..len)
        .map(|k| match len - 1 - k {
            0 => TIP,
            1 => FRUSTUM,
            _ if k == 0 => BASE,
            _ => MIDDLE,
        })
        .collect()
}

/// La pointe de la concretion qui passe par `p`, a `max` cases au plus (findTip) ; rien si elle est plus longue.
pub fn tip(p: [i32; 3], down: bool, max: i32, merged: bool, get: impl Fn([i32; 3]) -> (B, u8)) -> Option<[i32; 3]> {
    let mut q = p;
    for _ in 0..max {
        let s = get(q);
        if !pointed(s, down) {
            return None;
        }
        if is_tip(s, merged) {
            return Some(q);
        }
        q = step(q, dir(down));
    }
    None
}

/// La racine d'une concretion qui pend en `p` : le premier bloc au-dessus qui n'en est pas une (findRootBlock).
pub fn root(p: [i32; 3], max: i32, get: impl Fn([i32; 3]) -> (B, u8)) -> Option<[i32; 3]> {
    let mut q = p;
    for _ in 0..max {
        q = step(q, 1);
        if !pointed(get(q), true) {
            return Some(q);
        }
    }
    None
}

/// Ce qui goutte d'une concretion qui pend en `p` (getFluidAboveStalactite) : la case au-dessus de sa racine, et
/// l'eau (une source, ou de la boue hors de Yomi) ou la lave (une source).
pub fn dripping(p: [i32; 3], yomi: bool, get: impl Fn([i32; 3]) -> (B, u8)) -> Option<([i32; 3], B)> {
    let above = step(root(p, MAX_DRIP, &get)?, 1);
    let fluid = match get(above) {
        (WATER, 0) if !yomi => WATER,
        (blocks::DORO, _) if !yomi => WATER,
        (LAVA, 0) => LAVA,
        _ => return None,
    };
    Some((above, fluid))
}

/// La pointe en `t` peut-elle s'allonger (canTipGrow) : devant elle, de l'air, ou une pointe opposee non soudee.
pub(crate) fn tip_can_grow(t: [i32; 3], down: bool, get: &impl Fn([i32; 3]) -> (B, u8)) -> bool {
    let n = get(step(t, dir(down)));
    n.0 == AIR || (pointed(n, !down) && thickness(n.1) == TIP)
}

/// La pointe en `t` s'allonge d'une case (grow) : dans l'air ou l'eau, une nouvelle pointe ; contre une pointe
/// opposee, les deux se soudent. Les cases a poser.
pub(crate) fn grow_at(t: [i32; 3], down: bool, get: &impl Fn([i32; 3]) -> (B, u8)) -> Vec<([i32; 3], u8)> {
    let target = step(t, dir(down));
    let s = get(target);
    if pointed(s, !down) && thickness(s.1) == TIP {
        let (top, low) = if down { (t, target) } else { (target, t) };
        vec![(top, meta(true, TIP_MERGE)), (low, meta(false, TIP_MERGE))]
    } else if s.0 == AIR || s.0 == WATER {
        vec![(target, meta(down, TIP))]
    } else {
        Vec::new()
    }
}

/// Une concretion pousse du sol sous la pointe en `t` (growStalagmiteBelow) : on descend dix cases au plus a
/// travers ce qui laisse passer la goutte ; une pointe dressee s'y allonge, un dessus plein (hors de l'eau) en
/// recoit une.
pub(crate) fn below(t: [i32; 3], get: &impl Fn([i32; 3]) -> (B, u8)) -> Vec<([i32; 3], u8)> {
    let mut q = t;
    for _ in 0..MAX_BELOW {
        q = step(q, -1);
        let s = get(q);
        if matches!(s.0, WATER | LAVA) {
            return Vec::new();
        }
        if pointed(s, false) && thickness(s.1) == TIP && tip_can_grow(q, false, get) {
            return grow_at(q, false, get);
        }
        let under = get(step(q, -1));
        if holds(false, under) && under.0 != WATER {
            return grow_at(step(q, -1), false, get);
        }
        if s.0 != AIR && blocks::solid(s.0, s.1) {
            return Vec::new();
        }
    }
    Vec::new()
}

/// La pousse (growStalactiteOrStalagmiteIfPossible) d'une concretion qui pend en `p`, sous une roche de shōnyū qui
/// porte une source d'eau : sa pointe (a sept cases au plus) s'allonge si `coin`, sinon une concretion pousse sous
/// elle. Les cases a poser (leurs epaisseurs se corrigent ensuite).
pub fn growth(p: [i32; 3], coin: bool, get: impl Fn([i32; 3]) -> (B, u8)) -> Vec<([i32; 3], u8)> {
    if get(step(p, 1)).0 != SHONYU || get(step(p, 2)) != (WATER, 0) {
        return Vec::new();
    }
    let Some(t) = tip(p, true, MAX_GROWTH, false, &get) else { return Vec::new() };
    if !tip_can_grow(t, true, &get) {
        return Vec::new();
    }
    if coin {
        grow_at(t, true, &get)
    } else {
        below(t, &get)
    }
}

/// Les degats de qui tombe sur une pointe dressee (fallOn) : deux fois ceux d'une chute deux blocs et demi plus
/// haute, au-dela des trois blocs sans mal (et du bonus de chute sure).
pub fn spike(fall: f64, safe: f64) -> f64 {
    (((fall + 2.5 - 3.0 - safe) * 2.0) + 1e-6).floor().max(0.0)
}

/// Les degats par bloc de chute de la pointe qui tombe d'une concretion de `len` cases : sa longueur, six au moins.
pub fn hurt_per_block(len: usize) -> f64 {
    len.max(6) as f64
}

/// Ses boites (seiziemes), de la base a la pointe (vers le haut ; retournees pour celle qui pend) : pour arreter
/// les corps, celles de Minecraft ; a voir, des tronçons qui s'affinent.
pub fn boxes(m: u8, collide: bool) -> Vec<[f32; 6]> {
    let parts: &[[f32; 6]] = match (thickness(m), collide) {
        (TIP_MERGE, true) => &[[5.0, 0.0, 5.0, 11.0, 16.0, 11.0]],
        (FRUSTUM, true) => &[[4.0, 0.0, 4.0, 12.0, 16.0, 12.0]],
        (MIDDLE, true) => &[[3.0, 0.0, 3.0, 13.0, 16.0, 13.0]],
        (BASE, true) => &[[2.0, 0.0, 2.0, 14.0, 16.0, 14.0]],
        (_, true) => &[[5.0, 0.0, 5.0, 11.0, 11.0, 11.0]],
        (TIP_MERGE, false) => &[[5.0, 0.0, 5.0, 11.0, 7.0, 11.0], [6.0, 7.0, 6.0, 10.0, 13.0, 10.0], [7.0, 13.0, 7.0, 9.0, 16.0, 9.0]],
        (FRUSTUM, false) => &[[4.0, 0.0, 4.0, 12.0, 8.0, 12.0], [5.0, 8.0, 5.0, 11.0, 16.0, 11.0]],
        (MIDDLE, false) => &[[3.0, 0.0, 3.0, 13.0, 9.0, 13.0], [4.0, 9.0, 4.0, 12.0, 16.0, 12.0]],
        (BASE, false) => &[[2.0, 0.0, 2.0, 14.0, 7.0, 14.0], [3.0, 7.0, 3.0, 13.0, 16.0, 13.0]],
        (_, false) => &[[5.0, 0.0, 5.0, 11.0, 5.0, 11.0], [6.0, 5.0, 6.0, 10.0, 9.0, 10.0], [7.0, 9.0, 7.0, 9.0, 12.0, 9.0]],
    };
    parts
        .iter()
        .map(|b| {
            let b = b.map(|v| v / 16.0);
            if down(m) {
                [b[0], 1.0 - b[4], b[2], b[3], 1.0 - b[1], b[5]]
            } else {
                b
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    fn world(cells: &[([i32; 3], (B, u8))]) -> impl Fn([i32; 3]) -> (B, u8) + '_ {
        let map: HashMap<[i32; 3], (B, u8)> = cells.iter().copied().collect();
        move |q| map.get(&q).copied().unwrap_or((AIR, 0))
    }

    /// D15f : les epaisseurs d'une colonne, la soudure de deux pointes ; l'appui ; la pointe et la racine ; ce qui
    /// goutte ; la pousse ; les degats ; la recette et le nom.
    #[test]
    fn the_shonyu_taper_and_grow() {
        assert_eq!(column(1), vec![TIP]);
        assert_eq!(column(2), vec![FRUSTUM, TIP]);
        assert_eq!(column(4), vec![BASE, MIDDLE, FRUSTUM, TIP]);
        // Trois qui pendent sous la roche, une dressee qui touche la pointe.
        let rock = (SHONYU, 0);
        let cells = [
            ([0, 10, 0], rock),
            ([0, 9, 0], (STALACTITE, meta(true, BASE))),
            ([0, 8, 0], (STALACTITE, meta(true, FRUSTUM))),
            ([0, 7, 0], (STALACTITE, meta(true, TIP))),
            ([0, 6, 0], (STALACTITE, meta(false, TIP))),
            ([0, 5, 0], (blocks::STONE, 0)),
        ];
        let get = world(&cells);
        assert_eq!(thickness_at([0, 9, 0], true, false, &get), BASE);
        assert_eq!(thickness_at([0, 8, 0], true, false, &get), FRUSTUM);
        assert_eq!(thickness_at([0, 7, 0], true, true, &get), TIP_MERGE);
        assert_eq!(thickness_at([0, 7, 0], true, false, &get), TIP);
        assert!(holds(true, rock) && holds(true, (STALACTITE, DOWN)) && !holds(true, (STALACTITE, 0)) && !holds(true, (AIR, 0)));
        assert!(holds(false, (blocks::STONE, 0)) && !holds(false, (STALACTITE, DOWN)));
        assert_eq!(tip([0, 9, 0], true, 7, false, &get), Some([0, 7, 0]));
        assert_eq!(root([0, 7, 0], 11, &get), Some([0, 10, 0]));
        // Ce qui goutte : la source au-dessus de la racine ; la boue ; rien a Yomi pour l'eau.
        let wet = [([0, 11, 0], (WATER, 0)), ([0, 10, 0], rock), ([0, 9, 0], (STALACTITE, meta(true, TIP)))];
        assert_eq!(dripping([0, 9, 0], false, world(&wet)), Some(([0, 11, 0], WATER)));
        assert_eq!(dripping([0, 9, 0], true, world(&wet)), None);
        let mud = [([0, 11, 0], (blocks::DORO, 0)), ([0, 10, 0], rock), ([0, 9, 0], (STALACTITE, meta(true, TIP)))];
        assert_eq!(dripping([0, 9, 0], false, world(&mud)), Some(([0, 11, 0], WATER)));
        // La pousse : la pointe s'allonge, ou une concretion pousse du sol.
        let cave = [([0, 11, 0], (WATER, 0)), ([0, 10, 0], rock), ([0, 9, 0], (STALACTITE, meta(true, TIP))), ([0, 3, 0], (blocks::STONE, 0))];
        assert_eq!(growth([0, 9, 0], true, world(&cave)), vec![([0, 8, 0], meta(true, TIP))]);
        assert_eq!(growth([0, 9, 0], false, world(&cave)), vec![([0, 4, 0], meta(false, TIP))]);
        // Sans eau au-dessus, rien.
        assert!(growth([0, 9, 0], true, world(&cave[1..])).is_empty());
        // Deux pointes a un bloc l'une de l'autre se soudent.
        let close = [([0, 11, 0], (WATER, 0)), ([0, 10, 0], rock), ([0, 9, 0], (STALACTITE, meta(true, TIP))), ([0, 8, 0], (STALACTITE, meta(false, TIP))), ([0, 7, 0], (blocks::STONE, 0))];
        assert_eq!(growth([0, 9, 0], true, world(&close)), vec![([0, 9, 0], meta(true, TIP_MERGE)), ([0, 8, 0], meta(false, TIP_MERGE))]);
        // Les degats.
        assert_eq!((spike(3.0, 0.0), spike(10.0, 0.0)), (5.0, 19.0));
        assert_eq!((hurt_per_block(2), hurt_per_block(9)), (6.0, 9.0));
        // Les boites : celle qui pend est retournee.
        assert_eq!(boxes(meta(false, TIP), true), vec![[5.0 / 16.0, 0.0, 5.0 / 16.0, 11.0 / 16.0, 11.0 / 16.0, 11.0 / 16.0]]);
        assert_eq!(boxes(meta(true, TIP), true)[0][1], 5.0 / 16.0);
        use crate::items::{self as it, Id, Stack};
        assert_eq!(it::name(SHONYU as Id), "Roche de shōnyū");
        let grid = |cells: [Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let s = STALACTITE as Id;
        assert_eq!(crate::craft::result(&grid([s, s, 0, s, s, 0, 0, 0, 0])).map(|s| s.id), Some(SHONYU as Id));
    }
}

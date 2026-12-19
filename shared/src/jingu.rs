//! Le Chika-jingū, le sanctuaire souterrain (E7a : le fort, `stronghold`, de Minecraft 26.3) :
//! - cent vingt-huit sanctuaires en anneaux autour de l'origine (`haichi::rings`), enfouis entre 60 et 30 blocs sous
//!   la mer ; des couloirs de pierre taillee (fendue, moussue, parfois habitee d'ishi-mushi) qui relient des salles :
//!   croisements a fontaine, a pilier ou a reserve, geoles, couloirs a coffre, une bibliotheque de rouleaux a balcon,
//!   et la salle du portail, toujours au bout d'un seul couloir ;
//! - la salle du portail : une estrade sur un bassin de lave, douze daiza tournes vers le centre (chacun porte deja un
//!   oeil une fois sur dix), une stele d'ishi-mushi au pied des marches ;
//! - le daiza (end_portal_frame) : incassable, il recoit un Œil de Ryūjin ; quand les douze d'un anneau de cinq sur
//!   cinq (sans les coins) portent leur oeil et regardent le centre, la porte de lune s'ouvre dans le carre du milieu ;
//! - l'Œil de Ryūjin (ender_eye) : une perle et un cristal de braise ; lance, il file vers le sanctuaire le plus
//!   proche (douze blocs dans sa direction, huit plus haut) et retombe en objet quatre fois sur cinq (voir le serveur).
use crate::blocks::*;
use crate::items::Id;
use crate::util::{hash, Rng};

/// Le daiza, apres le maizōkin.
pub const DAIZA: B = crate::maizokin::END;
/// Fin (exclue).
pub const END: B = DAIZA + 1;

/// L'Œil de Ryūjin, apres le seau de konayuki.
pub const RYUJIN_ME: Id = crate::kori::KONAYUKI_BUCKET + 1;

/// Meta du daiza : le sens (indice dans `signal::DIRS4`) dans les bits 0 et 1, l'oeil dans le bit 2.
pub const EYE: u8 = 4;

pub fn meta(facing: u8, eye: bool) -> u8 {
    (facing & 3) | if eye { EYE } else { 0 }
}

pub fn facing(m: u8) -> u8 {
    m & 3
}

pub fn has_eye(m: u8) -> bool {
    m & EYE != 0
}

/// Les douze places de l'anneau autour du centre, et le sens de chacune (vers le centre).
pub fn ring() -> [([i32; 2], u8); 12] {
    let mut out = [([0, 0], 0); 12];
    let mut k = 0;
    for a in -1..=1 {
        // DIRS4 : +x, -x, +z, -z.
        out[k] = ([-2, a], 0);
        out[k + 1] = ([2, a], 1);
        out[k + 2] = ([a, -2], 2);
        out[k + 3] = ([a, 2], 3);
        k += 4;
    }
    out
}

/// Le centre du portail que ferme ce daiza, si les douze de son anneau portent leur oeil et regardent le centre
/// (EndPortalFrameBlock.getOrCreatePortalShape).
pub fn portal_center(get: impl Fn([i32; 3]) -> Option<(B, u8)>, p: [i32; 3]) -> Option<[i32; 3]> {
    let ring = ring();
    ring.iter().find_map(|(o, _)| {
        let c = [p[0] - o[0], p[1], p[2] - o[1]];
        ring.iter()
            .all(|(q, f)| get([c[0] + q[0], c[1], c[2] + q[1]]).is_some_and(|(b, m)| b == DAIZA && has_eye(m) && facing(m) == *f))
            .then_some(c)
    })
}

/// Les neuf cases du portail autour du centre.
pub fn portal_cells(c: [i32; 3]) -> impl Iterator<Item = [i32; 3]> {
    (-1..=1).flat_map(move |dz| (-1..=1).map(move |dx| [c[0] + dx, c[1], c[2] + dz]))
}

/// La cible d'un oeil lance de `from` vers le sanctuaire `to` (EyeOfEnder.signalTo) : a plus de douze blocs, un
/// point douze blocs dans sa direction et huit plus haut ; sinon, le sanctuaire lui-meme.
pub fn aim(from: [f64; 3], to: [f64; 3]) -> [f64; 3] {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let d = (dx * dx + dz * dz).sqrt();
    if d > 12.0 {
        [from[0] + dx / d * 12.0, from[1] + 8.0, from[2] + dz / d * 12.0]
    } else {
        to
    }
}

/// Un pas d'oeil en vol (EyeOfEnder.tick) : `pos` et `vel` en blocs et blocs par tick.
pub fn fly(pos: &mut [f64; 3], vel: &mut [f64; 3], target: [f64; 3]) {
    let next = [pos[0] + vel[0], pos[1] + vel[1], pos[2] + vel[2]];
    let (dx, dz) = (target[0] - next[0], target[2] - next[2]);
    let dist = (dx * dx + dz * dz).sqrt();
    let angle = dz.atan2(dx);
    let horizontal = (vel[0] * vel[0] + vel[2] * vel[2]).sqrt();
    let mut hs = horizontal + (dist - horizontal) * 0.0025;
    let mut vy = vel[1];
    if dist < 1.0 {
        hs *= 0.8;
        vy *= 0.8;
    }
    let up = if next[1] < target[1] { 1.0 } else { -1.0 };
    *vel = [angle.cos() * hs, vy + (up - vy) * 0.015, angle.sin() * hs];
    *pos = next;
}

/// Duree de vol d'un oeil, en ticks.
pub const FLIGHT: u32 = 80;

// ---------------------------------------------------------------------------------------------------------------
// Le plan du sanctuaire.

/// Cote du quadrillage, en cases de huit blocs.
pub const G: i32 = 9;
/// Cote d'une case.
pub const S: i32 = 8;

/// Les pieces du sanctuaire.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Hall {
    /// Un couloir de trois de large, droit, coude ou en croix.
    Corridor,
    /// Un couloir droit, un coffre dans le mur.
    Chest,
    /// Croisement a fontaine.
    Fountain,
    /// Croisement a pilier et flambeaux.
    Pillar,
    /// Reserve : un coffre, des toiles.
    Store,
    /// Geoles : barreaux et portes de fer.
    Prison,
    /// La bibliotheque de rouleaux (deux cases sur deux), son balcon.
    Library,
    /// La salle du portail (deux cases sur deux).
    Portal,
}

/// Les sens des passages : est (+x), ouest, sud (+z), nord.
const DIRS: [(i32, i32, u8); 4] = [(1, 0, 1), (-1, 0, 2), (0, 1, 4), (0, -1, 8)];

/// Le plan d'un sanctuaire : la piece de chaque case (None : roche), les passages de chaque case vers ses voisines, le
/// coin des salles de deux sur deux.
pub struct Jingu {
    halls: Vec<Option<Hall>>,
    links: Vec<u8>,
    pub start: (i32, i32),
    pub portal: (i32, i32),
    pub library: Option<(i32, i32)>,
}

fn at(i: i32, k: i32) -> usize {
    (k * G + i) as usize
}

impl Jingu {
    pub fn hall(&self, i: i32, k: i32) -> Option<Hall> {
        if i < 0 || k < 0 || i >= G || k >= G {
            return None;
        }
        self.halls[at(i, k)]
    }

    pub fn links(&self, i: i32, k: i32) -> u8 {
        if i < 0 || k < 0 || i >= G || k >= G {
            return 0;
        }
        self.links[at(i, k)]
    }

    /// Le coin et le cote (en cases) de la salle de la case (i, k).
    fn group(&self, i: i32, k: i32) -> ((i32, i32), i32) {
        for corner in [Some(self.portal), self.library].into_iter().flatten() {
            if (corner.0..corner.0 + 2).contains(&i) && (corner.1..corner.1 + 2).contains(&k) {
                return (corner, 2);
            }
        }
        ((i, k), 1)
    }

    /// Le sens de la porte de la salle du portail (son unique passage).
    pub fn portal_door(&self) -> (i32, i32) {
        let (a, b) = self.portal;
        for (i, k) in [(a, b), (a + 1, b), (a, b + 1), (a + 1, b + 1)] {
            for (dx, dz, bit) in DIRS {
                let outside = !(a..a + 2).contains(&(i + dx)) || !(b..b + 2).contains(&(k + dz));
                if outside && self.links(i, k) & bit != 0 {
                    return (dx, dz);
                }
            }
        }
        (0, 1)
    }

    /// Le nombre de cases occupees.
    pub fn size(&self) -> usize {
        self.halls.iter().filter(|h| h.is_some()).count()
    }

    /// Les cases (i, k) occupees.
    pub fn cells(&self) -> impl Iterator<Item = (i32, i32)> + '_ {
        (0..G).flat_map(move |k| (0..G).map(move |i| (i, k))).filter(|&(i, k)| self.hall(i, k).is_some())
    }
}

/// Le plan du sanctuaire de cette graine (garde en memoire).
pub fn plan(seed: u32) -> std::rc::Rc<Jingu> {
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<u32, std::rc::Rc<Jingu>>> = Default::default();
    }
    if let Some(p) = CACHE.with(|c| c.borrow().get(&seed).cloned()) {
        return p;
    }
    let p = std::rc::Rc::new(make(seed));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(seed, p.clone());
    });
    p
}

fn make(seed: u32) -> Jingu {
    let mut rng = Rng::new(seed as u64 ^ 0x51ce_7a11);
    let n = (G * G) as usize;
    let start = (G / 2, G / 2);
    let covers = |c: (i32, i32), p: (i32, i32)| (c.0..c.0 + 2).contains(&p.0) && (c.1..c.1 + 2).contains(&p.1);
    // La salle du portail, loin du depart ; la bibliotheque (sept fois sur dix) ailleurs.
    let far: Vec<(i32, i32)> = (0..G - 1).flat_map(|k| (0..G - 1).map(move |i| (i, k))).filter(|&(i, k)| (i - start.0).abs().max((k - start.1).abs()) >= 3).collect();
    let portal = far[rng.range(0, far.len() as i32) as usize];
    let library = if rng.f() < 0.7 {
        let free: Vec<(i32, i32)> = (0..G - 1)
            .flat_map(|k| (0..G - 1).map(move |i| (i, k)))
            .filter(|&c| !covers(c, start) && [c, (c.0 + 1, c.1), (c.0, c.1 + 1), (c.0 + 1, c.1 + 1)].iter().all(|p| !covers(portal, *p)))
            .collect();
        Some(free[rng.range(0, free.len() as i32) as usize])
    } else {
        None
    };
    // Les groupes : chaque salle de deux sur deux en est un.
    let mut parent: Vec<usize> = (0..n).collect();
    fn root(p: &mut [usize], mut a: usize) -> usize {
        while p[a] != a {
            p[a] = p[p[a]];
            a = p[a];
        }
        a
    }
    for corner in [Some(portal), library].into_iter().flatten() {
        let a = at(corner.0, corner.1);
        for (i, k) in [(1, 0), (0, 1), (1, 1)] {
            let b = at(corner.0 + i, corner.1 + k);
            let rb = root(&mut parent, b);
            parent[rb] = a;
        }
    }
    // Un arbre couvrant au hasard (Kruskal) ; la salle du portail ne prend qu'un passage.
    let mut edges: Vec<(i32, i32, usize)> = Vec::new();
    for k in 0..G {
        for i in 0..G {
            if i + 1 < G {
                edges.push((i, k, 0));
            }
            if k + 1 < G {
                edges.push((i, k, 2));
            }
        }
    }
    for e in (1..edges.len()).rev() {
        edges.swap(e, rng.range(0, e as i32 + 1) as usize);
    }
    let mut links = vec![0u8; n];
    let mut portal_linked = false;
    for (i, k, d) in edges {
        let (dx, dz, bit) = DIRS[d];
        let (a, b) = (at(i, k), at(i + dx, k + dz));
        let (ra, rb) = (root(&mut parent, a), root(&mut parent, b));
        if ra == rb {
            continue;
        }
        let touches = covers(portal, (i, k)) || covers(portal, (i + dx, k + dz));
        if touches && portal_linked {
            continue;
        }
        portal_linked |= touches;
        parent[ra] = rb;
        links[a] |= bit;
        links[b] |= DIRS[d ^ 1].2;
    }
    // On elague les culs-de-sac au hasard jusqu'a trente a quarante cases.
    let group_of = |i: i32, k: i32| -> Option<(i32, i32)> { [Some(portal), library].into_iter().flatten().find(|c| covers(*c, (i, k))) };
    let mut alive = vec![true; n];
    let target = 30 + rng.range(0, 11) as usize;
    loop {
        let count = alive.iter().filter(|a| **a).count();
        if count <= target {
            break;
        }
        let leaves: Vec<(i32, i32)> = (0..G)
            .flat_map(|k| (0..G).map(move |i| (i, k)))
            .filter(|&(i, k)| alive[at(i, k)] && (i, k) != start && group_of(i, k).is_none() && links[at(i, k)].count_ones() == 1)
            .collect();
        if leaves.is_empty() {
            break;
        }
        let (i, k) = leaves[rng.range(0, leaves.len() as i32) as usize];
        alive[at(i, k)] = false;
        for (d, (dx, dz, bit)) in DIRS.iter().enumerate() {
            if links[at(i, k)] & bit != 0 {
                links[at(i + dx, k + dz)] &= !DIRS[d ^ 1].2;
            }
        }
        links[at(i, k)] = 0;
    }
    // Les pieces.
    let mut halls = vec![None; n];
    for k in 0..G {
        for i in 0..G {
            if !alive[at(i, k)] {
                continue;
            }
            let l = links[at(i, k)];
            let r = rng.f();
            halls[at(i, k)] = Some(match group_of(i, k) {
                Some(c) if c == portal => Hall::Portal,
                Some(_) => Hall::Library,
                None if (i, k) == start => Hall::Pillar,
                None if l.count_ones() == 1 && r < 0.35 => Hall::Prison,
                None if l.count_ones() == 1 && r < 0.55 => Hall::Store,
                None if l.count_ones() >= 3 && r < 0.3 => Hall::Fountain,
                None if l.count_ones() >= 3 && r < 0.6 => Hall::Pillar,
                None if (l == 3 || l == 12) && r < 0.2 => Hall::Chest,
                None => Hall::Corridor,
            });
        }
    }
    Jingu { halls, links, start, portal, library }
}

/// Butins des coffres du sanctuaire (voir `gen::chest_loot`).
pub const LOOT_CORRIDOR: u8 = 10;
pub const LOOT_CROSSING: u8 = 11;
pub const LOOT_LIBRARY: u8 = 12;

/// La pierre taillee des murs (SmoothStoneSelector) : fendue une fois sur cinq, moussue trois fois sur dix, habitee
/// d'ishi-mushi une fois sur vingt, sinon nette.
fn stone(x: i32, y: i32, z: i32, seed: u32) -> (B, u8) {
    use crate::ishi::{block, ISHIGAKI, ISHIGAKI_FENDU, ISHIGAKI_MOUSSU};
    let r = hash(x, y, z, seed ^ 0x57) % 100;
    let b = match r {
        0..20 => block(ISHIGAKI_FENDU),
        20..50 => block(ISHIGAKI_MOUSSU),
        50..55 => crate::mushi::infested(block(ISHIGAKI)).unwrap_or(block(ISHIGAKI)),
        _ => block(ISHIGAKI),
    };
    (b, 0)
}

/// Hauteur sous plafond d'une piece.
fn height(h: Hall) -> i32 {
    match h {
        Hall::Library => 10,
        Hall::Portal => 7,
        Hall::Fountain | Hall::Pillar | Hall::Store => 5,
        Hall::Prison => 3,
        Hall::Corridor | Hall::Chest => 3,
    }
}

/// Le bloc du sanctuaire en (x, ly, z) (coordonnees du plan : x, z de 0 a G x S, ly 0 au plancher), ou None (la
/// roche reste).
pub fn block(j: &Jingu, x: i32, ly: i32, z: i32, seed: u32) -> Option<(B, u8)> {
    if x < 0 || z < 0 || x > G * S || z > G * S || ly < 0 {
        return None;
    }
    let (i, k) = (x.div_euclid(S), z.div_euclid(S));
    let (u, v) = (x.rem_euclid(S), z.rem_euclid(S));
    // Une colonne sur un bord appartient aux deux cases : l'ouverture l'emporte, puis le mur.
    let mut out = None;
    for (ci, cu) in if u == 0 { vec![(i - 1, S), (i, 0)] } else { vec![(i, u)] } {
        for (ck, cv) in if v == 0 { vec![(k - 1, S), (k, 0)] } else { vec![(k, v)] } {
            match part(j, ci, ck, cu, ly, cv, x, z, seed) {
                Some((AIR, _)) => return Some((AIR, 0)),
                Some(b) if out.is_none() => out = Some(b),
                _ => {}
            }
        }
    }
    out
}

/// Ce que la case (i, k) met en (u, ly, v), u et v de 0 a S.
#[allow(clippy::too_many_arguments)]
fn part(j: &Jingu, i: i32, k: i32, u: i32, ly: i32, v: i32, x: i32, z: i32, seed: u32) -> Option<(B, u8)> {
    let h = j.hall(i, k)?;
    let r = hash(x, ly, z, seed);
    let wall = || Some(stone(x, ly, z, seed));
    if matches!(h, Hall::Corridor | Hall::Chest) {
        let l = j.links(i, k);
        let arm = |a: i32, b: i32| (3..=5).contains(&b) && (3..=5).contains(&a);
        let open = |a: i32, b: i32| {
            arm(a, b)
                || ((3..=5).contains(&b) && ((l & 1 != 0 && a >= 3) || (l & 2 != 0 && a <= 5)))
                || ((3..=5).contains(&a) && ((l & 4 != 0 && b >= 3) || (l & 8 != 0 && b <= 5)))
        };
        let pass = open(u, v);
        let near = !pass && (-1..=1).any(|a| (-1..=1).any(|b| open(u + a, v + b)));
        if ly > 4 || !(pass || near) {
            return None;
        }
        if !pass || ly == 0 || ly == 4 {
            return wall();
        }
        // Le coffre, dans le mur du couloir droit ; un flambeau dans un coin, parfois.
        if h == Hall::Chest && ly == 1 && (u, v) == if l == 3 { (4, 3) } else { (3, 4) } {
            return Some((CHEST, LOOT_CORRIDOR));
        }
        if ly == 1 && (u, v) == (5, 5) && r % 10 == 0 {
            return Some((TORCH, 0));
        }
        return Some((AIR, 0));
    }
    let (corner, n) = j.group(i, k);
    let (gx, gz) = ((i - corner.0) * S + u, (k - corner.1) * S + v);
    let side = n * S;
    let hh = height(h);
    if ly > hh + 1 {
        return None;
    }
    // Les portes : trois de large, trois de haut, au milieu du bord d'une case qui a son passage de ce cote.
    let door = |gx: i32, gz: i32| {
        let (ci, ck) = (corner.0 + (gx.min(side - 1)) / S, corner.1 + (gz.min(side - 1)) / S);
        let (a, b) = (gx.rem_euclid(S), gz.rem_euclid(S));
        let l = j.links(ci, ck);
        (gx == side && l & 1 != 0 && (3..=5).contains(&b))
            || (gx == 0 && l & 2 != 0 && (3..=5).contains(&b))
            || (gz == side && l & 4 != 0 && (3..=5).contains(&a))
            || (gz == 0 && l & 8 != 0 && (3..=5).contains(&a))
    };
    let edge = gx == 0 || gz == 0 || gx == side || gz == side;
    if ly == 0 || ly == hh + 1 {
        return wall();
    }
    if edge {
        return if ly <= 3 && door(gx, gz) { Some((AIR, 0)) } else { wall() };
    }
    // Devant une porte, rien ne bouche le passage.
    let doorway = ly <= 3 && [(gx - 1, gz), (gx + 1, gz), (gx, gz - 1), (gx, gz + 1)].iter().any(|&(a, b)| (a == 0 || b == 0 || a == side || b == side) && door(a, b));
    let inside = room(j, h, corner, gx, ly, gz, side, r);
    if doorway && inside.is_some_and(|(b, _)| b != AIR) {
        return Some((AIR, 0));
    }
    Some(inside.unwrap_or_else(|| stone(x, ly, z, seed)))
}

/// L'interieur d'une salle (gx, gz de 1 a side - 1).
#[allow(clippy::too_many_arguments)]
fn room(j: &Jingu, h: Hall, corner: (i32, i32), gx: i32, ly: i32, gz: i32, side: i32, r: u32) -> Option<(B, u8)> {
    let air = Some((AIR, 0));
    let brick = Some((crate::ishi::block(crate::ishi::ISHIGAKI), 0));
    let c = side / 2;
    let (dx, dz) = (gx - c, gz - c);
    let rd = dx.abs().max(dz.abs());
    match h {
        Hall::Fountain => match (rd, ly) {
            (0, 1) => Some((WATER, 0)),
            (1, 1) => brick,
            (3, 1) if dx.abs() == dz.abs() => Some((TORCH, 0)),
            _ => air,
        },
        Hall::Pillar => match rd {
            0 => brick,
            1 if ly == 1 && (dx == 0 || dz == 0) => Some((TORCH, 0)),
            _ => air,
        },
        Hall::Store => {
            if ly == 1 && (gx, gz) == (1, 1) {
                return Some((CHEST, LOOT_CROSSING));
            }
            if ly == 1 && (gx, gz) == (side - 1, side - 1) {
                return Some((TORCH, 0));
            }
            if ly >= 4 && rd == 3 && dx.abs() == dz.abs() {
                return Some((COBWEB, 0));
            }
            air
        }
        // Les geoles : une allee depuis la porte, de chaque cote deux cellules derriere des barreaux, une porte de fer
        // chacune ; au fond, le mur.
        Hall::Prison => {
            let l = j.links(corner.0, corner.1);
            let along_x = l & 3 != 0;
            let (a, b) = if along_x { (gx, dz) } else { (gz, dx) };
            // L'allee part de la porte.
            let a = if l & 5 != 0 { side - a } else { a };
            if a <= 1 || b == 0 {
                return air;
            }
            if a >= side - 1 || a == 4 {
                return brick;
            }
            if b.abs() == 1 {
                return bars_or_door(a, b, ly, along_x);
            }
            if ly == 1 && r % 7 == 0 {
                return Some((COBWEB, 0));
            }
            air
        }
        Hall::Library => {
            let d = (gx - 1).min(side - 1 - gx).min(gz - 1).min(side - 1 - gz);
            // L'echelle de corde, contre le mur ouest, du sol au balcon.
            if gx == 2 && gz == 2 && ly <= 6 {
                return Some((ROPE_LADDER, crate::signal::attach_index([-1, 0, 0]) << 1));
            }
            if d == 0 {
                return Some((BOOKSHELF, 0));
            }
            if ly == 5 && d <= 2 {
                return Some((PLANKS, 0));
            }
            if ly == 6 && d == 2 {
                return Some((crate::woods::id(crate::woods::FENCE, crate::woods::HINOKI), 0));
            }
            if ly == 6 && (gx, gz) == (side - 2, c) {
                return Some((CHEST, LOOT_LIBRARY));
            }
            if ly == 1 && (gx, gz) == (c, side - 3) {
                return Some((CHEST, LOOT_LIBRARY));
            }
            // Deux rangees de rayonnages au milieu, un flambeau sur chacune.
            if (gx == c - 3 || gx == c + 3) && dz.abs() <= 3 && d >= 3 {
                return match ly {
                    1..=3 => Some((BOOKSHELF, 0)),
                    4 if dz == 0 => Some((TORCH, 0)),
                    _ => air,
                };
            }
            if ly >= 7 && d >= 3 && r % 13 == 0 {
                return Some((COBWEB, 0));
            }
            air
        }
        Hall::Portal => {
            let (fx, fz) = j.portal_door();
            // L'estrade : deux de haut, une marche autour ; le bassin de lave sous le portail.
            match (rd, ly) {
                (0..=1, 1) => brick,
                (0..=1, 2) => Some((LAVA, 0)),
                (2..=3, 1..=2) | (4, 1) => brick,
                (2, 3) if dx.abs() == 2 && dz.abs() == 2 => air,
                (2, 3) => {
                    let f = crate::jingu::ring().iter().find(|(o, _)| *o == [dx, dz]).map_or(0, |e| e.1);
                    Some((DAIZA, meta(f, r % 10 == 0)))
                }
                (3, 3) if (dx, dz) == (3 * fx, 3 * fz) => Some((SPAWNER, crate::mobs::ISHI_MUSHI as u8)),
                _ => air,
            }
        }
        Hall::Corridor | Hall::Chest => air,
    }
}

/// Une cloison de barreaux, et la porte de fer de chaque cellule (au milieu de sa cloison).
fn bars_or_door(a: i32, b: i32, ly: i32, along_x: bool) -> Option<(B, u8)> {
    if (a == 2 || a == 6) && ly <= 2 {
        // La porte regarde l'allee.
        let dir = match (along_x, b > 0) {
            (true, true) => 3,
            (true, false) => 2,
            (false, true) => 1,
            (false, false) => 0,
        };
        return Some((IRON_DOOR, (dir << DOOR_FACING) | if ly == 2 { DOOR_UPPER } else { 0 }));
    }
    Some((IRON_BARS, 0))
}

/// Les coffres d'un plan (pour les tests et la commande de localisation) : (x, ly, z) et la table.
pub fn chests(j: &Jingu, seed: u32) -> Vec<([i32; 3], u8)> {
    let mut out = Vec::new();
    for z in 0..=G * S {
        for x in 0..=G * S {
            for ly in 0..=11 {
                if let Some((CHEST, t)) = block(j, x, ly, z, seed) {
                    out.push(([x, ly, z], t));
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::idx;
    use std::collections::HashMap;

    const DEEP: crate::gen::Seed = crate::gen::Seed::current(20251);

    /// Les cases reliees a la case de depart, de passage en passage (les salles de deux sur deux d'un tenant).
    fn linked(j: &Jingu) -> usize {
        let mut seen = vec![false; (G * G) as usize];
        let mut todo = vec![j.start];
        while let Some((i, k)) = todo.pop() {
            if j.hall(i, k).is_none() || seen[at(i, k)] {
                continue;
            }
            seen[at(i, k)] = true;
            for (dx, dz, bit) in DIRS {
                let same = j.group(i, k).1 == 2 && j.group(i, k).0 == j.group(i + dx, k + dz).0;
                if j.links(i, k) & bit != 0 || same {
                    todo.push((i + dx, k + dz));
                }
            }
        }
        seen.iter().filter(|s| **s).count()
    }

    /// E7a : le plan d'un Chika-jingū : trente a quarante-huit cases, toutes reliees au depart ; la salle du portail
    /// n'a qu'une porte ; des couloirs, des croisements, des geoles ; souvent une bibliotheque ; les passages vont par
    /// paires.
    #[test]
    fn the_plan_of_the_sanctuary() {
        let mut libraries = 0;
        let mut kinds = std::collections::HashSet::new();
        for seed in 0..40u32 {
            let j = make(seed);
            assert!((30..=48).contains(&j.size()), "{} cases", j.size());
            assert_eq!(linked(&j), j.size(), "graine {seed}");
            let (a, b) = j.portal;
            let doors: u32 = [(a, b), (a + 1, b), (a, b + 1), (a + 1, b + 1)]
                .iter()
                .map(|&(i, k)| DIRS.iter().filter(|(dx, dz, bit)| j.links(i, k) & bit != 0 && !((a..a + 2).contains(&(i + dx)) && (b..b + 2).contains(&(k + dz)))).count() as u32)
                .sum();
            assert_eq!(doors, 1, "une seule porte au portail");
            for (i, k) in j.cells() {
                for (dx, dz, bit) in DIRS {
                    let back = DIRS.iter().find(|d| (d.0, d.1) == (-dx, -dz)).unwrap().2;
                    assert_eq!(j.links(i, k) & bit != 0, j.links(i + dx, k + dz) & back != 0);
                }
                kinds.insert(j.hall(i, k).unwrap());
            }
            libraries += j.library.is_some() as u32;
        }
        assert!((15..=38).contains(&libraries), "{libraries} bibliotheques");
        for h in [Hall::Corridor, Hall::Chest, Hall::Fountain, Hall::Pillar, Hall::Store, Hall::Prison, Hall::Library, Hall::Portal] {
            assert!(kinds.contains(&h), "{h:?}");
        }
    }

    /// E7a : la salle du portail : douze daiza tournes vers le centre sur l'estrade, le bassin de lave dessous, la
    /// stele d'ishi-mushi devant la porte ; un oeil dans un daiza sur dix ; les coffres des couloirs, croisements et
    /// bibliotheques ont leur butin.
    #[test]
    fn the_portal_room() {
        let mut eyes = 0;
        let mut frames = 0;
        for seed in 0..30u32 {
            let j = make(seed);
            let (a, b) = j.portal;
            let c = [a * S + S, 3, b * S + S];
            let get = |p: [i32; 3]| block(&j, p[0], p[1], p[2], seed);
            for (o, f) in ring() {
                let (bk, m) = get([c[0] + o[0], 3, c[2] + o[1]]).unwrap();
                assert_eq!((bk, facing(m)), (DAIZA, f));
                frames += 1;
                eyes += has_eye(m) as u32;
            }
            for p in portal_cells(c) {
                assert_eq!(get(p), Some((AIR, 0)));
                assert_eq!(get([p[0], 2, p[2]]), Some((LAVA, 0)));
            }
            let (fx, fz) = j.portal_door();
            assert_eq!(get([c[0] + 3 * fx, 3, c[2] + 3 * fz]), Some((SPAWNER, crate::mobs::ISHI_MUSHI as u8)));
            // Tous les daiza garnis et droits : le portail se reconnait.
            let full = |p: [i32; 3]| get(p).map(|(bk, m)| if bk == DAIZA { (bk, m | EYE) } else { (bk, m) });
            assert_eq!(portal_center(full, [c[0] - 2, 3, c[2]]), Some(c));
        }
        assert!((frames / 30..=frames / 5).contains(&eyes), "{eyes} yeux sur {frames}");
        let tables: Vec<u8> = (0..10u32).flat_map(|s| chests(&make(s), s).into_iter().map(|c| c.1)).collect();
        for t in [LOOT_CORRIDOR, LOOT_CROSSING, LOOT_LIBRARY] {
            assert!(tables.contains(&t), "table {t}");
            let loot = crate::gen::chest_loot(0, DEEP, [5, 60, 5], t);
            assert!(loot.iter().flatten().count() > 0);
        }
        let library: Vec<_> = (0..20).flat_map(|p| crate::gen::chest_loot(0, DEEP, [p, 60, 0], LOOT_LIBRARY)).flatten().collect();
        assert!(library.iter().any(|st| st.id == crate::items::BOOK));
    }

    /// E7a : dans le monde, le Chika-jingū le plus proche est sur le premier anneau, enfoui sous la mer : sa salle du
    /// portail porte ses douze daiza ; la generation 1 n'en a pas ; l'Œil de Ryūjin se fabrique d'une perle et d'un
    /// cristal de braise ; la porte de lune ne se fabrique plus dans la generation 2 ; le daiza est incassable.
    #[test]
    fn sanctuaries_lie_on_the_rings() {
        // Le sanctuaire d'avant la generation 4 (celle-ci a le fort de Minecraft, voir `kairo`).
        const G3: crate::gen::Seed = crate::gen::Seed::new(20251, 3);
        use crate::structures as st;
        let all = st::sites_in(G3, &[st::JINGU_SET], 0, 0, 4000);
        assert!(!all.is_empty());
        let l = &all[0];
        let d = (l.site.x as f64).hypot(l.site.z as f64);
        assert!(d > 1200.0 && d < 3200.0, "a {d} blocs");
        let sea = G3.sea();
        assert!((sea - 60..=sea - 30).contains(&l.site.y));
        assert!(st::sites_in(crate::gen::Seed::v1(20251), &[st::JINGU_SET], l.site.x, l.site.z, 200).is_empty());
        assert_eq!(st::find(G3, st::Kind::Jingu, 0, 0, 4000).map(|s| (s.x, s.z)), Some((l.site.x, l.site.z)));
        let p = l.pieces[0];
        let j = plan(p.seed);
        let (a, b) = j.portal;
        let c = p.world([a * S + S, 3, b * S + S]);
        let mut cache: HashMap<(i32, i32), crate::chunk::Chunk> = HashMap::new();
        let mut get = |q: [i32; 3]| {
            let ch = cache.entry((q[0].div_euclid(16), q[2].div_euclid(16))).or_insert_with(|| crate::gen::generate(0, G3, q[0].div_euclid(16), q[2].div_euclid(16)));
            let i = idx(q[0].rem_euclid(16) as usize, q[1] as usize, q[2].rem_euclid(16) as usize);
            (ch.b[i], ch.m[i])
        };
        for (o, f) in ring() {
            let (bk, m) = get([c[0] + o[0], c[1], c[2] + o[1]]);
            assert_eq!((bk, facing(m)), (DAIZA, f), "daiza en {o:?}");
        }
        assert_eq!(get([c[0], c[1] - 1, c[2]]).0, LAVA);
        // Le depart, une salle a pilier, au milieu du chunk.
        assert_eq!(get([l.site.x, l.site.y + 1, l.site.z]).0, crate::ishi::block(crate::ishi::ISHIGAKI));
        assert_eq!(get([l.site.x + 2, l.site.y + 2, l.site.z]).0, AIR);
        // L'oeil et la porte de lune.
        let grid = |a: crate::items::Id, b: crate::items::Id| [Some(crate::items::Stack::new(a, 1)), Some(crate::items::Stack::new(b, 1)), None, None, None, None, None, None, None];
        assert_eq!(crate::craft::result(&grid(crate::items::PEARL, crate::items::HONOO_KONA)).map(|s| s.id), Some(RYUJIN_ME));
        assert_eq!(crate::craft::result(&grid(crate::items::PEARL, crate::items::EMBER_CRYSTAL)), None);
        let pe = Some(crate::items::Stack::new(crate::items::PEARL, 1));
        let em = Some(crate::items::Stack::new(crate::items::HONOO_KONA, 1));
        let di = Some(crate::items::Stack::new(crate::items::DIAMOND, 1));
        let gate = [pe, em, pe, em, di, em, pe, em, pe];
        assert_eq!(crate::craft::result_in(&gate, false).map(|s| s.id), Some(ZENITH_PORTAL as Id));
        assert_eq!(crate::craft::result_in(&gate, true), None);
        assert!(crate::props::props(DAIZA).is_some_and(|p| p.hardness < 0.0));
        assert_eq!(crate::items::name(RYUJIN_ME), "Œil de Ryūjin");
        assert_eq!(crate::items::name(DAIZA as Id), "Daiza du sanctuaire");
    }
}

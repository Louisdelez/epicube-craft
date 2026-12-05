//! La forteresse de Yomi (la forteresse du Nether de Minecraft 26.3 : NetherFortressStructure, NetherFortressPieces).
//!
//! Comme dans Minecraft, Yomi est decoupe en regions de 27 chunks de cote (l'ensemble `nether_complexes` : 27 d'ecart,
//! 4 de separation) ; chacune porte un ouvrage, a un chunk tire parmi les 23 premiers de chaque cote : une forteresse
//! deux fois sur cinq, un bastion trois fois sur cinq (les bastions, qui ne se dressent pas dans les coulees de basalte,
//! y laissent la place a la forteresse).
//!
//! La forteresse se construit piece par piece depuis un carrefour de ponts, a 64 de hauteur : chaque piece ouvre des
//! sorties, et chaque sortie tire sa suite au hasard, selon son poids, parmi les pieces de pont (pont droit 30,
//! carrefour 10 jusqu'a 4, salle de carrefour 10 jusqu'a 4, salle d'escalier 10 jusqu'a 3, trone du wanyudo 5 jusqu'a
//! 2, entree du chateau 5, une seule) ou, dans le chateau, parmi les pieces de couloir (couloir 25, carrefour de
//! couloirs 15 jusqu'a 5, tournants a droite et a gauche 5 jusqu'a 10, escalier 10 jusqu'a 3, balcon 7 jusqu'a 2,
//! jardin de reishi 5 jusqu'a 2). Une piece qui heurte une autre, ou qui tomberait trop bas, est refusee ; apres
//! cinq refus, ou au-dela de 30 pieces de profondeur, la sortie se ferme sur un bout de pont effondre ; au-dela de 112
//! blocs du depart, rien. Les sorties en attente se tirent dans le desordre. Le tout est enfin glisse en hauteur pour
//! tenir entre 48 et 70.
//!
//! Les pieces sont de kuro-renga, bordees de palissades ; leurs piles descendent jusqu'a la roche, a travers la lave.
//! Les tournants de couloir cachent un coffre une fois sur trois ; le trone porte une stele de wanyudo ; le jardin,
//! ses reishi sur le sable des ames. Les monstres de la forteresse naissent dans ses pieces (voir `inside`).
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::ishi;
use crate::util::{hash, Rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

/// Cote d'une region, en chunks, et la marge laissee a son bord.
pub const REGION: i32 = 27;
const SEPARATION: i32 = 4;
/// Distance au depart au-dela de laquelle on ne construit plus.
pub const REACH: i32 = 112;
/// Profondeur au-dela de laquelle une sortie se ferme.
const DEPTH: i32 = 30;
/// Les coffres de la forteresse tirent leur butin de cette table (`gen::chest_loot`).
pub const LOOT: u8 = 6;

/// L'ouvrage d'une region.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Complex {
    Fortress,
    Bastion,
}

/// L'ouvrage de la region (rx, rz) et son chunk de depart.
pub fn complex(seed: crate::gen::Seed, rx: i32, rz: i32) -> Option<(Complex, [i32; 2])> {
    let mut rng = Rng::new(hash(rx, 30084, rz, seed.wrapping_add(232)) as u64);
    let cx = rx * REGION + rng.range(0, REGION - SEPARATION);
    let cz = rz * REGION + rng.range(0, REGION - SEPARATION);
    let mut kind = if rng.range(0, 5) < 2 { Complex::Fortress } else { Complex::Bastion };
    if kind == Complex::Bastion && crate::gen::yomi_biome(seed, cx * 16 + 8, cz * 16 + 8) == crate::gen::Yomi::Basalt {
        kind = Complex::Fortress;
    }
    Some((kind, [cx, cz]))
}

/// Les pieces.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    BridgeStraight,
    BridgeEnd,
    BridgeCrossing,
    RoomCrossing,
    StairsRoom,
    Throne,
    Entrance,
    Corridor,
    CorridorCrossing,
    RightTurn,
    LeftTurn,
    CorridorStairs,
    Balcony,
    StalkRoom,
}

/// Une boite, bornes comprises.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Bb {
    pub x0: i32,
    pub y0: i32,
    pub z0: i32,
    pub x1: i32,
    pub y1: i32,
    pub z1: i32,
}

impl Bb {
    pub(crate) fn hits(&self, o: &Bb) -> bool {
        self.x1 >= o.x0 && self.x0 <= o.x1 && self.y1 >= o.y0 && self.y0 <= o.y1 && self.z1 >= o.z0 && self.z0 <= o.z1
    }

    pub fn inside(&self, p: [i32; 3]) -> bool {
        (self.x0..=self.x1).contains(&p[0]) && (self.y0..=self.y1).contains(&p[1]) && (self.z0..=self.z1).contains(&p[2])
    }

    /// La boite d'une piece de `w` x `h` x `l` qui part de (x, y, z) vers `dir`, decalee de (ox, oy, oz) dans son
    /// propre repere (BoundingBox.orientBox).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn orient(x: i32, y: i32, z: i32, ox: i32, oy: i32, oz: i32, w: i32, h: i32, l: i32, dir: u8) -> Bb {
        let (y0, y1) = (y + oy, y + h - 1 + oy);
        match dir {
            NORTH => Bb { x0: x + ox, y0, z0: z - l + 1 + oz, x1: x + w - 1 + ox, y1, z1: z + oz },
            WEST => Bb { x0: x - l + 1 + oz, y0, z0: z + ox, x1: x + oz, y1, z1: z + w - 1 + ox },
            EAST => Bb { x0: x + oz, y0, z0: z + ox, x1: x + l - 1 + oz, y1, z1: z + w - 1 + ox },
            _ => Bb { x0: x + ox, y0, z0: z + oz, x1: x + w - 1 + ox, y1, z1: z + l - 1 + oz },
        }
    }
}

/// Les sens : sud (+z), ouest (-x), nord (-z), est (+x).
pub const SOUTH: u8 = 0;
pub const WEST: u8 = 1;
pub const NORTH: u8 = 2;
pub const EAST: u8 = 3;

/// Une piece posee.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub bb: Bb,
    pub dir: u8,
    pub depth: i32,
    /// Le tournant cache un coffre.
    pub chest: bool,
    /// Son propre hasard (le bout de pont effondre, l'age des reishi).
    pub seed: u32,
}

/// Le decalage et la taille de chaque piece (le `createPiece` de chacune) : (ox, oy, oz, largeur, hauteur, longueur).
fn dims(kind: Kind) -> (i32, i32, i32, i32, i32, i32) {
    match kind {
        Kind::BridgeStraight => (-1, -3, 0, 5, 10, 19),
        Kind::BridgeEnd => (-1, -3, 0, 5, 10, 8),
        Kind::BridgeCrossing => (-8, -3, 0, 19, 10, 19),
        Kind::RoomCrossing => (-2, 0, 0, 7, 9, 7),
        Kind::StairsRoom => (-2, 0, 0, 7, 11, 7),
        Kind::Throne => (-2, 0, 0, 7, 8, 9),
        Kind::Entrance => (-5, -3, 0, 13, 14, 13),
        Kind::Corridor | Kind::CorridorCrossing | Kind::RightTurn | Kind::LeftTurn => (-1, 0, 0, 5, 7, 5),
        Kind::CorridorStairs => (-1, -7, 0, 5, 14, 10),
        Kind::Balcony => (-3, 0, 0, 9, 7, 9),
        Kind::StalkRoom => (-5, -3, 0, 13, 14, 13),
    }
}

/// Le poids d'une piece, combien elle peut servir (0 : sans limite), si elle peut suivre sa pareille.
struct Weight {
    kind: Kind,
    weight: i32,
    max: i32,
    in_row: bool,
    placed: i32,
}

fn weights(castle: bool) -> Vec<Weight> {
    let w = |kind, weight, max, in_row| Weight { kind, weight, max, in_row, placed: 0 };
    if castle {
        vec![
            w(Kind::Corridor, 25, 0, true),
            w(Kind::CorridorCrossing, 15, 5, false),
            w(Kind::RightTurn, 5, 10, false),
            w(Kind::LeftTurn, 5, 10, false),
            w(Kind::CorridorStairs, 10, 3, true),
            w(Kind::Balcony, 7, 2, false),
            w(Kind::StalkRoom, 5, 2, false),
        ]
    } else {
        vec![
            w(Kind::BridgeStraight, 30, 0, true),
            w(Kind::BridgeCrossing, 10, 4, false),
            w(Kind::RoomCrossing, 10, 4, false),
            w(Kind::StairsRoom, 10, 3, false),
            w(Kind::Throne, 5, 2, false),
            w(Kind::Entrance, 5, 1, false),
        ]
    }
}

/// Une forteresse : ses pieces et la boite qui les tient toutes.
pub struct Fort {
    pub pieces: Vec<Piece>,
    pub bb: Bb,
}

impl Fort {
    /// La meme forteresse, deplacee (pour une demo).
    pub fn shift(&mut self, d: [i32; 3]) {
        for b in self.pieces.iter_mut().map(|p| &mut p.bb).chain([&mut self.bb]) {
            *b = Bb { x0: b.x0 + d[0], y0: b.y0 + d[1], z0: b.z0 + d[2], x1: b.x1 + d[0], y1: b.y1 + d[1], z1: b.z1 + d[2] };
        }
    }
}

struct Builder {
    rng: Rng,
    pieces: Vec<Piece>,
    bridge: Vec<Weight>,
    castle: Vec<Weight>,
    prev: Option<Kind>,
    start: (i32, i32),
    pending: Vec<usize>,
}

impl Builder {
    fn free(&self, bb: &Bb) -> bool {
        bb.y0 > 10 && !self.pieces.iter().any(|p| p.bb.hits(bb))
    }

    /// Une piece de ce genre a cet endroit, si elle y tient.
    fn make(&mut self, kind: Kind, x: i32, y: i32, z: i32, dir: u8, depth: i32) -> Option<Piece> {
        let (ox, oy, oz, w, h, l) = dims(kind);
        let bb = Bb::orient(x, y, z, ox, oy, oz, w, h, l, dir);
        if !self.free(&bb) {
            return None;
        }
        let chest = matches!(kind, Kind::RightTurn | Kind::LeftTurn) && self.rng.range(0, 3) == 0;
        let seed = self.rng.next();
        Some(Piece { kind, bb, dir, depth, chest, seed })
    }

    /// Une sortie : la piece qui la prolonge (generateAndAddPiece, generatePiece).
    fn child(&mut self, castle: bool, x: i32, y: i32, z: i32, dir: u8, depth: i32) {
        if (x - self.start.0).abs() > REACH || (z - self.start.1).abs() > REACH {
            return;
        }
        let depth = depth + 1;
        let piece = self.pick(castle, x, y, z, dir, depth).or_else(|| self.make(Kind::BridgeEnd, x, y, z, dir, depth));
        if let Some(p) = piece {
            self.pieces.push(p);
            if p.kind != Kind::BridgeEnd {
                self.pending.push(self.pieces.len() - 1);
            }
        }
    }

    fn pick(&mut self, castle: bool, x: i32, y: i32, z: i32, dir: u8, depth: i32) -> Option<Piece> {
        let list = if castle { &self.castle } else { &self.bridge };
        let total: i32 = list.iter().map(|w| w.weight).sum();
        let limited = list.iter().any(|w| w.max > 0 && w.placed < w.max);
        if !(limited && total > 0 && depth <= DEPTH) {
            return None;
        }
        for _ in 0..5 {
            let mut k = self.rng.range(0, total);
            let list = if castle { &self.castle } else { &self.bridge };
            let Some(i) = list.iter().position(|w| {
                k -= w.weight;
                k < 0
            }) else {
                continue;
            };
            let w = &list[i];
            if (w.max > 0 && w.placed >= w.max) || (self.prev == Some(w.kind) && !w.in_row) {
                continue;
            }
            let kind = w.kind;
            if let Some(p) = self.make(kind, x, y, z, dir, depth) {
                let list = if castle { &mut self.castle } else { &mut self.bridge };
                list[i].placed += 1;
                if list[i].max > 0 && list[i].placed >= list[i].max {
                    list.remove(i);
                }
                self.prev = Some(kind);
                return Some(p);
            }
        }
        None
    }

    /// Les sorties d'une piece (le `addChildren` de chacune).
    fn grow(&mut self, i: usize) {
        let p = self.pieces[i];
        let b = p.bb;
        let fwd = |s: &mut Self, ox: i32, oy: i32, castle: bool| {
            let (x, z) = match p.dir {
                NORTH => (b.x0 + ox, b.z0 - 1),
                WEST => (b.x0 - 1, b.z0 + ox),
                EAST => (b.x1 + 1, b.z0 + ox),
                _ => (b.x0 + ox, b.z1 + 1),
            };
            s.child(castle, x, b.y0 + oy, z, p.dir, p.depth);
        };
        let left = |s: &mut Self, oy: i32, oxz: i32, castle: bool| match p.dir {
            NORTH | SOUTH => s.child(castle, b.x0 - 1, b.y0 + oy, b.z0 + oxz, WEST, p.depth),
            _ => s.child(castle, b.x0 + oxz, b.y0 + oy, b.z0 - 1, NORTH, p.depth),
        };
        let right = |s: &mut Self, oy: i32, oxz: i32, castle: bool| match p.dir {
            NORTH | SOUTH => s.child(castle, b.x1 + 1, b.y0 + oy, b.z0 + oxz, EAST, p.depth),
            _ => s.child(castle, b.x0 + oxz, b.y0 + oy, b.z1 + 1, SOUTH, p.depth),
        };
        match p.kind {
            Kind::BridgeStraight => fwd(self, 1, 3, false),
            Kind::BridgeCrossing => {
                fwd(self, 8, 3, false);
                left(self, 3, 8, false);
                right(self, 3, 8, false);
            }
            Kind::RoomCrossing => {
                fwd(self, 2, 0, false);
                left(self, 0, 2, false);
                right(self, 0, 2, false);
            }
            Kind::StairsRoom => right(self, 6, 2, false),
            Kind::Entrance => fwd(self, 5, 3, true),
            Kind::Corridor | Kind::CorridorStairs => fwd(self, 1, 0, true),
            Kind::CorridorCrossing => {
                fwd(self, 1, 0, true);
                left(self, 0, 1, true);
                right(self, 0, 1, true);
            }
            Kind::RightTurn => right(self, 0, 1, true),
            Kind::LeftTurn => left(self, 0, 1, true),
            Kind::Balcony => {
                // Les deux sorties pres de l'entree, quel que soit le sens ; une fois sur huit, elles retournent aux ponts.
                let i = if matches!(p.dir, WEST | NORTH) { 5 } else { 1 };
                let c = self.rng.range(0, 8) > 0;
                left(self, 0, i, c);
                let c = self.rng.range(0, 8) > 0;
                right(self, 0, i, c);
            }
            Kind::StalkRoom => {
                fwd(self, 5, 3, true);
                left(self, 3, 5, true);
            }
            Kind::BridgeEnd | Kind::Throne => {}
        }
    }
}

/// La forteresse dont le carrefour de depart est au chunk `chunk`.
pub fn plan(seed: crate::gen::Seed, chunk: [i32; 2]) -> Fort {
    let mut rng = Rng::new(hash(chunk[0], 64, chunk[1], seed.wrapping_add(61)) as u64);
    let (x, z) = (chunk[0] * 16 + 2, chunk[1] * 16 + 2);
    let dir = rng.range(0, 4) as u8;
    let start = Piece { kind: Kind::BridgeCrossing, bb: Bb { x0: x, y0: 64, z0: z, x1: x + 18, y1: 73, z1: z + 18 }, dir, depth: 0, chest: false, seed: rng.next() };
    let mut b = Builder { rng, pieces: vec![start], bridge: weights(false), castle: weights(true), prev: None, start: (x, z), pending: Vec::new() };
    b.grow(0);
    while !b.pending.is_empty() {
        let i = b.rng.range(0, b.pending.len() as i32) as usize;
        let p = b.pending.remove(i);
        b.grow(p);
    }
    let mut bb = b.pieces[0].bb;
    for p in &b.pieces {
        bb = Bb { x0: bb.x0.min(p.bb.x0), y0: bb.y0.min(p.bb.y0), z0: bb.z0.min(p.bb.z0), x1: bb.x1.max(p.bb.x1), y1: bb.y1.max(p.bb.y1), z1: bb.z1.max(p.bb.z1) };
    }
    // Glissee pour tenir entre 48 et 70 (moveInsideHeights).
    let room = 70 - 48 + 1 - (bb.y1 - bb.y0 + 1);
    let to = if room > 1 { 48 + b.rng.range(0, room) } else { 48 };
    let dy = to - bb.y0;
    for p in b.pieces.iter_mut() {
        p.bb.y0 += dy;
        p.bb.y1 += dy;
    }
    bb.y0 += dy;
    bb.y1 += dy;
    Fort { pieces: b.pieces, bb }
}

thread_local! {
    static PLANS: RefCell<HashMap<(crate::gen::Seed, i32, i32), Option<Rc<Fort>>>> = RefCell::new(HashMap::new());
}

/// La forteresse de la region (rx, rz), s'il y en a une (gardee en memoire).
pub fn fortress(seed: crate::gen::Seed, rx: i32, rz: i32) -> Option<Rc<Fort>> {
    PLANS.with(|m| {
        let mut m = m.borrow_mut();
        if let Some(f) = m.get(&(seed, rx, rz)) {
            return f.clone();
        }
        if m.len() > 64 {
            m.clear();
        }
        let f = match complex(seed, rx, rz) {
            Some((Complex::Fortress, chunk)) => Some(Rc::new(plan(seed, chunk))),
            _ => None,
        };
        m.insert((seed, rx, rz), f.clone());
        f
    })
}

/// Les forteresses qui peuvent toucher ce bloc (celle de sa region et des huit autour).
fn near(seed: crate::gen::Seed, x: i32, z: i32) -> Vec<Rc<Fort>> {
    let (rx, rz) = (x.div_euclid(16 * REGION), z.div_euclid(16 * REGION));
    let mut v = Vec::new();
    for dz in -1..=1 {
        for dx in -1..=1 {
            if let Some(f) = fortress(seed, rx + dx, rz + dz) {
                v.push(f);
            }
        }
    }
    v
}

/// Ce bloc est-il dans une piece de forteresse ? La ou les monstres de la forteresse remplacent ceux de la contree
/// (StructureSpawnOverride, PIECE).
pub fn inside(seed: crate::gen::Seed, p: [i32; 3]) -> bool {
    near(seed, p[0], p[2]).iter().any(|f| f.bb.inside(p) && f.pieces.iter().any(|q| q.bb.inside(p)))
}

/// Pose les forteresses qui passent par ce chunk de Yomi.
pub fn build(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    for f in near(seed, cx * 16 + 8, cz * 16 + 8) {
        paint(c, &f, cx, cz);
    }
}

/// Pose dans ce chunk les pieces d'une forteresse qui y passent.
pub fn paint(c: &mut Chunk, f: &Fort, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    if f.bb.x1 < x0 || f.bb.x0 > x0 + 15 || f.bb.z1 < z0 || f.bb.z0 > z0 + 15 {
        return;
    }
    for p in &f.pieces {
        if p.bb.x1 >= x0 && p.bb.x0 <= x0 + 15 && p.bb.z1 >= z0 && p.bb.z0 <= z0 + 15 {
            Painter { c, p, x0, z0 }.paint();
        }
    }
}

/// Les blocs de la forteresse.
fn kuro() -> B {
    ishi::block(ishi::KURO)
}

fn stairs() -> B {
    ishi::id(ishi::KURO, ishi::STAIRS).unwrap_or(0)
}

/// Le dessin d'une piece dans un chunk, en coordonnees de la piece : x en travers, y en hauteur, z vers l'avant.
pub(crate) struct Painter<'a> {
    pub(crate) c: &'a mut Chunk,
    pub(crate) p: &'a Piece,
    pub(crate) x0: i32,
    pub(crate) z0: i32,
}

impl Painter<'_> {
    /// La position du monde d'un point de la piece (getWorldX, getWorldZ).
    pub(crate) fn world(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        let b = self.p.bb;
        let (wx, wz) = match self.p.dir {
            NORTH => (b.x0 + x, b.z1 - z),
            WEST => (b.x1 - z, b.z0 + x),
            EAST => (b.x0 + z, b.z0 + x),
            _ => (b.x0 + x, b.z0 + z),
        };
        [wx, b.y0 + y, wz]
    }

    /// Le sens du monde d'un sens de la piece (dx en travers, dz vers l'avant), en indice de `signal::DIRS4`.
    pub(crate) fn turn(&self, dx: i32, dz: i32) -> u8 {
        let (wx, wz) = match self.p.dir {
            NORTH => (dx, -dz),
            WEST => (-dz, dx),
            EAST => (dz, dx),
            _ => (dx, dz),
        };
        crate::signal::DIRS4.iter().position(|d| d[0] == wx && d[2] == wz).unwrap_or(0) as u8
    }

    fn local(&self, w: [i32; 3]) -> Option<(usize, usize, usize)> {
        let (lx, lz) = (w[0] - self.x0, w[2] - self.z0);
        ((0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32 - 1).contains(&w[1])).then_some((lx as usize, w[1] as usize, lz as usize))
    }

    pub(crate) fn put(&mut self, x: i32, y: i32, z: i32, b: B, m: u8) {
        if let Some((lx, ly, lz)) = self.local(self.world(x, y, z)) {
            let i = crate::chunk::idx(lx, ly, lz);
            self.c.b[i] = b;
            self.c.m[i] = m;
        }
    }

    pub(crate) fn get(&self, x: i32, y: i32, z: i32) -> B {
        self.local(self.world(x, y, z)).map(|(lx, ly, lz)| self.c.get(lx, ly, lz)).unwrap_or(AIR)
    }

    /// Une boite pleine (generateBox).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, b: B) {
        for y in y0..=y1 {
            for z in z0..=z1 {
                for x in x0..=x1 {
                    self.put(x, y, z, b, 0);
                }
            }
        }
    }

    /// Une pile qui descend jusqu'a la roche, a travers l'air et la lave (fillColumnDown).
    fn pile(&mut self, x: i32, y: i32, z: i32) {
        self.pile_with(x, y, z, kuro());
    }

    /// Une pile de ce bloc.
    pub(crate) fn pile_with(&mut self, x: i32, y: i32, z: i32, k: B) {
        let mut y = y;
        while y > 1 && matches!(self.get(x, y, z), AIR | LAVA | WATER) {
            self.put(x, y, z, k, 0);
            y -= 1;
        }
    }

    /// Une marche qui monte vers (dx, dz).
    fn step(&mut self, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        self.step_of(stairs(), x, y, z, dx, dz);
    }

    /// Une marche de ces marches-la.
    pub(crate) fn step_of(&mut self, st: B, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        let m = self.turn(dx, dz);
        self.put(x, y, z, st, m);
    }

    /// Une palissade, a relier a ses voisines (le client et le pont les relient d'eux-memes).
    fn fence(&mut self, x: i32, y: i32, z: i32) {
        self.put(x, y, z, KURO_FENCE, 0);
    }

    fn paint(&mut self) {
        let k = kuro();
        match self.p.kind {
            Kind::BridgeStraight => {
                // Le tablier de deux d'epaisseur, les rebords et leurs palissades ; deux piles sous ses arches.
                self.fill(0, 3, 0, 4, 4, 18, k);
                self.fill(1, 5, 0, 3, 9, 18, AIR);
                for x in [0, 4] {
                    self.fill(x, 5, 0, x, 5, 18, k);
                    for z in 0..19 {
                        self.fence(x, 6, z);
                    }
                    self.fill(x, 7, 0, x, 9, 18, AIR);
                }
                for z in [1, 15] {
                    self.fill(0, 2, z, 4, 2, z + 2, k);
                    self.fill(1, 1, z, 3, 1, z + 2, k);
                    for x in 1..=3 {
                        for dz in 0..3 {
                            self.pile(x, 0, z + dz);
                        }
                    }
                }
            }
            Kind::BridgeEnd => {
                // Un pont qui s'arrete net, ses briques tombees au hasard.
                let mut rng = Rng::new(self.p.seed as u64);
                for x in 0..=4 {
                    for y in 3..=4 {
                        let n = rng.range(0, 8);
                        self.fill(x, y, 0, x, y, n, k);
                    }
                }
                for x in [0, 4] {
                    let n = rng.range(0, 8);
                    self.fill(x, 5, 0, x, 5, n, k);
                }
            }
            Kind::BridgeCrossing => {
                // Deux tabliers en croix ; leurs rebords et palissades ; la grande pile du milieu.
                self.fill(7, 3, 0, 11, 4, 18, k);
                self.fill(0, 3, 7, 18, 4, 11, k);
                self.fill(8, 5, 0, 10, 9, 18, AIR);
                self.fill(0, 5, 8, 18, 9, 10, AIR);
                for (a, b) in [(0, 6), (12, 18)] {
                    for x in [7, 11] {
                        self.fill(x, 5, a, x, 5, b, k);
                        for z in a..=b {
                            self.fence(x, 6, z);
                        }
                    }
                    for z in [7, 11] {
                        self.fill(a, 5, z, b, 5, z, k);
                        for x in a..=b {
                            self.fence(x, 6, z);
                        }
                    }
                }
                for x in [7, 11] {
                    for z in [7, 11] {
                        self.fill(x, 5, z, x, 7, z, k);
                    }
                }
                self.fill(7, 2, 7, 11, 2, 11, k);
                for x in 8..=10 {
                    for z in 8..=10 {
                        self.pile(x, 1, z);
                    }
                }
            }
            Kind::RoomCrossing => {
                // Une salle aux quatre portes, son toit, ses fenetres a palissade ; posee sur ses piles.
                self.fill(0, 0, 0, 6, 1, 6, k);
                self.fill(0, 2, 0, 6, 6, 6, k);
                self.fill(1, 2, 1, 5, 5, 5, AIR);
                self.fill(2, 2, 0, 4, 4, 0, AIR);
                self.fill(2, 2, 6, 4, 4, 6, AIR);
                self.fill(0, 2, 2, 0, 4, 4, AIR);
                self.fill(6, 2, 2, 6, 4, 4, AIR);
                self.fill(0, 7, 0, 6, 8, 6, AIR);
                for (x, z) in [(1, 0), (5, 0), (1, 6), (5, 6), (0, 1), (0, 5), (6, 1), (6, 5)] {
                    self.fence(x, 3, z);
                    self.fence(x, 4, z);
                }
                for x in 0..=6 {
                    for z in 0..=6 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::StairsRoom => {
                // Une tour : on y entre en bas, on en sort a droite six blocs plus haut, par deux volees de marches.
                self.fill(0, 0, 0, 6, 1, 6, k);
                self.fill(0, 2, 0, 6, 10, 6, k);
                self.fill(1, 2, 1, 5, 9, 5, AIR);
                self.fill(2, 2, 0, 4, 4, 0, AIR);
                self.fill(6, 8, 2, 6, 10, 4, AIR);
                // Premiere volee, le long de la gauche, vers l'arriere.
                for (i, z) in (1..=4).enumerate() {
                    let y = 2 + i as i32;
                    self.fill(1, 2, z, 2, y - 1, z, k);
                    self.step(1, y, z, 0, 1);
                    self.step(2, y, z, 0, 1);
                }
                // Le palier du fond, puis la seconde volee qui revient vers le palier de la sortie.
                self.fill(1, 2, 5, 5, 5, 5, k);
                for (z, y) in [(4, 6), (3, 7)] {
                    self.fill(4, 2, z, 5, y - 1, z, k);
                    self.step(4, y, z, 0, -1);
                    self.step(5, y, z, 0, -1);
                }
                self.fill(4, 2, 2, 5, 7, 2, k);
                for (x, z) in [(0, 2), (0, 4), (2, 6), (4, 6)] {
                    self.fence(x, 5, z);
                    self.fence(x, 6, z);
                }
                for x in 0..=6 {
                    for z in 0..=6 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::Throne => {
                // A ciel ouvert : l'estrade et ses marches, la stele du wanyudo, les palissades et les quatre poteaux.
                self.fill(0, 0, 0, 6, 1, 8, k);
                self.fill(0, 2, 0, 6, 7, 8, AIR);
                self.fill(1, 2, 3, 5, 2, 7, k);
                for x in 2..=4 {
                    self.step(x, 2, 2, 0, 1);
                }
                self.put(3, 3, 5, SPAWNER, crate::mobs::BRAISIER);
                for z in 0..=8 {
                    self.fence(0, 2, z);
                    self.fence(6, 2, z);
                }
                for x in 0..=6 {
                    self.fence(x, 2, 8);
                }
                for (x, z) in [(0, 0), (6, 0), (0, 8), (6, 8)] {
                    self.fill(x, 2, z, x, 5, z, k);
                }
                for x in 0..=6 {
                    for z in 0..=8 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::Entrance => {
                // L'entree du chateau : une haute salle aux fenetres de palissade, son puits de lave au milieu.
                self.fill(0, 3, 0, 12, 4, 12, k);
                self.fill(0, 5, 0, 12, 13, 12, k);
                self.fill(1, 5, 1, 11, 12, 11, AIR);
                self.fill(5, 5, 0, 7, 7, 0, AIR);
                self.fill(5, 5, 12, 7, 7, 12, AIR);
                for z in (2..=10).step_by(2) {
                    for x in [0, 12] {
                        self.fill(x, 7, z, x, 9, z, AIR);
                        for y in 7..=9 {
                            self.fence(x, y, z);
                        }
                    }
                }
                for x in (2..=10).step_by(2) {
                    for z in [0, 12] {
                        if !(5..=7).contains(&x) {
                            for y in 7..=9 {
                                self.fence(x, y, z);
                            }
                        }
                    }
                }
                for (x, z) in [(5, 5), (6, 5), (7, 5), (5, 6), (7, 6), (5, 7), (6, 7), (7, 7)] {
                    self.put(x, 5, z, k, 0);
                }
                self.put(6, 5, 6, LAVA, 0);
                for x in 0..=12 {
                    for z in 0..=12 {
                        self.pile(x, 2, z);
                    }
                }
            }
            Kind::Corridor | Kind::CorridorCrossing | Kind::RightTurn | Kind::LeftTurn => {
                // Un couloir couvert ; ses fenetres a palissade, ou ses portes de cote.
                self.fill(0, 0, 0, 4, 1, 4, k);
                self.fill(0, 2, 0, 4, 6, 4, k);
                self.fill(1, 2, 0, 3, 5, 4, AIR);
                let (left, right, back) = match self.p.kind {
                    Kind::CorridorCrossing => (true, true, true),
                    Kind::RightTurn => (false, true, false),
                    Kind::LeftTurn => (true, false, false),
                    _ => (false, false, true),
                };
                if !back {
                    self.fill(1, 2, 4, 3, 5, 4, k);
                }
                for (open, x) in [(left, 0), (right, 4)] {
                    if open {
                        self.fill(x, 2, 1, x, 4, 3, AIR);
                    } else {
                        for z in [1, 3] {
                            self.fence(x, 3, z);
                            self.fence(x, 4, z);
                        }
                    }
                }
                if self.p.chest {
                    let x = if self.p.kind == Kind::RightTurn { 1 } else { 3 };
                    self.put(x, 2, 3, CHEST, LOOT);
                }
                for x in 0..=4 {
                    for z in 0..=4 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::CorridorStairs => {
                // Un couloir qui descend de sept blocs, marche apres marche, sous son toit en pente.
                for z in 0..=9 {
                    let walk = (10 - z).clamp(2, 9);
                    self.fill(0, 0, z, 4, walk - 1, z, k);
                    self.fill(0, walk, z, 4, walk + 4, z, k);
                    self.fill(1, walk, z, 3, walk + 3, z, AIR);
                    if (2..=8).contains(&z) {
                        for x in 1..=3 {
                            self.step(x, walk - 1, z, 0, -1);
                        }
                    }
                    if z % 3 == 1 {
                        self.fence(0, walk + 1, z);
                        self.fence(4, walk + 1, z);
                    }
                    self.fill(0, walk + 5, z, 4, 13, z, AIR);
                }
                for x in 0..=4 {
                    for z in 0..=9 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::Balcony => {
                // Un couloir en T : ses deux portes de cote pres de l'entree, le balcon du fond et ses palissades.
                self.fill(0, 0, 0, 8, 1, 8, k);
                self.fill(0, 2, 0, 8, 6, 8, k);
                self.fill(1, 2, 1, 7, 5, 7, AIR);
                self.fill(3, 2, 0, 5, 4, 0, AIR);
                // Les portes de cote, la ou les couloirs s'y rattachent : pres de l'entree, quel que soit le sens.
                self.fill(0, 2, 1, 0, 4, 3, AIR);
                self.fill(8, 2, 1, 8, 4, 3, AIR);
                self.fill(1, 2, 8, 7, 2, 8, k);
                self.fill(1, 3, 8, 7, 5, 8, AIR);
                for x in 1..=7 {
                    self.fence(x, 3, 8);
                    self.fence(x, 4, 8);
                }
                for x in 0..=8 {
                    for z in 0..=8 {
                        self.pile(x, -1, z);
                    }
                }
            }
            Kind::StalkRoom => {
                // Le jardin de reishi : une haute salle, deux lits de sable des ames ou poussent les reishi, bordes de
                // marches, une allee au milieu ; ses portes devant, au fond et a gauche.
                let mut rng = Rng::new(self.p.seed as u64);
                self.fill(0, 3, 0, 12, 4, 12, k);
                self.fill(0, 5, 0, 12, 13, 12, k);
                self.fill(1, 5, 1, 11, 12, 11, AIR);
                self.fill(5, 5, 0, 7, 7, 0, AIR);
                self.fill(5, 5, 12, 7, 7, 12, AIR);
                self.fill(0, 5, 5, 0, 7, 7, AIR);
                for (a, b) in [(1, 3), (9, 11)] {
                    for x in a..=b {
                        for z in 2..=10 {
                            self.put(x, 4, z, SOUL_SAND, 0);
                            self.put(x, 5, z, REISHI, rng.range(0, 4) as u8);
                        }
                    }
                }
                for z in 2..=10 {
                    self.step(4, 5, z, -1, 0);
                    self.step(8, 5, z, 1, 0);
                }
                for z in (2..=10).step_by(2) {
                    for x in [0, 12] {
                        if !(5..=7).contains(&z) || x == 12 {
                            for y in 8..=10 {
                                self.fence(x, y, z);
                            }
                        }
                    }
                }
                for x in 0..=12 {
                    for z in 0..=12 {
                        self.pile(x, 2, z);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: crate::gen::Seed = crate::gen::Seed::v1(12345);

    fn first(seed: crate::gen::Seed) -> Rc<Fort> {
        (-8..8).flat_map(|rx| (-8..8).map(move |rz| (rx, rz))).find_map(|(rx, rz)| fortress(seed, rx, rz)).expect("une forteresse")
    }

    /// D12h : la forteresse se construit piece par piece, sans chevauchement, dans les limites de Minecraft.
    #[test]
    fn the_fortress_grows_piece_by_piece() {
        let mut kinds = HashMap::new();
        let mut forts = 0;
        for rx in -6..6 {
            for rz in -6..6 {
                let Some(f) = fortress(SEED, rx, rz) else { continue };
                forts += 1;
                let start = f.pieces[0];
                assert_eq!(start.kind, Kind::BridgeCrossing);
                assert!(f.bb.y0 >= 48 && f.bb.y1 <= 70 || f.bb.y0 == 48, "{:?}", f.bb);
                for (i, p) in f.pieces.iter().enumerate() {
                    *kinds.entry(format!("{:?}", p.kind)).or_insert(0) += 1;
                    assert!(p.depth <= DEPTH + 1);
                    for q in &f.pieces[i + 1..] {
                        assert!(!p.bb.hits(&q.bb), "{:?} {:?}", p, q);
                    }
                    assert!((p.bb.x0 - start.bb.x0).abs() <= REACH + 20 && (p.bb.z0 - start.bb.z0).abs() <= REACH + 20);
                }
                // Les limites par forteresse.
                let count = |k: Kind| f.pieces.iter().filter(|p| p.kind == k).count();
                assert!(count(Kind::Entrance) <= 1 && count(Kind::Throne) <= 2 && count(Kind::StalkRoom) <= 2 && count(Kind::BridgeCrossing) <= 5);
            }
        }
        // Deux ouvrages sur cinq, environ, sont des forteresses (plus celles des coulees de basalte).
        assert!((40..100).contains(&forts), "{forts}");
        for k in ["BridgeStraight", "BridgeCrossing", "RoomCrossing", "StairsRoom", "Throne", "Entrance", "Corridor", "StalkRoom", "CorridorStairs"] {
            assert!(kinds.get(k).copied().unwrap_or(0) > 0, "{k} : {kinds:?}");
        }
    }

    /// D12h : les pieces se posent dans Yomi ; leurs monstres naissent dedans et pas a cote.
    #[test]
    fn the_fortress_stands_in_yomi() {
        let f = first(SEED);
        let start = f.pieces[0].bb;
        let mid = [start.x0 + 9, start.y0 + 5, start.z0 + 9];
        assert!(inside(SEED, mid) && !inside(SEED, [f.bb.x1 + 40, mid[1], mid[2]]));
        // Le carrefour du depart : son tablier de kuro-renga, l'air au-dessus.
        let (cx, cz) = (mid[0].div_euclid(16), mid[2].div_euclid(16));
        let c = crate::gen::generate(1, SEED, cx, cz);
        let (lx, lz) = (mid[0].rem_euclid(16) as usize, mid[2].rem_euclid(16) as usize);
        assert_eq!(c.get(lx, (start.y0 + 4) as usize, lz), kuro());
        assert_eq!(c.get(lx, (start.y0 + 5) as usize, lz), AIR);
        // Un trone porte la stele du wanyudo ; un jardin, ses reishi ; un tournant, parfois un coffre.
        let mut found = (false, false, false);
        for rx in -6..6 {
            for rz in -6..6 {
                let Some(f) = fortress(SEED, rx, rz) else { continue };
                for p in &f.pieces {
                    let want = match p.kind {
                        Kind::Throne if !found.0 => (SPAWNER, crate::mobs::BRAISIER),
                        Kind::StalkRoom if !found.1 => (REISHI, 255),
                        Kind::RightTurn | Kind::LeftTurn if p.chest && !found.2 => (CHEST, LOOT),
                        _ => continue,
                    };
                    let mut hit = false;
                    for cz in p.bb.z0.div_euclid(16)..=p.bb.z1.div_euclid(16) {
                        for cx in p.bb.x0.div_euclid(16)..=p.bb.x1.div_euclid(16) {
                            let c = crate::gen::generate(1, SEED, cx, cz);
                            for i in 0..c.b.len() {
                                if c.b[i] == want.0 && (want.1 == 255 || c.m[i] == want.1) {
                                    hit = true;
                                }
                            }
                        }
                    }
                    assert!(hit, "{:?}", p.kind);
                    match p.kind {
                        Kind::Throne => found.0 = true,
                        Kind::StalkRoom => found.1 = true,
                        _ => found.2 = true,
                    }
                }
            }
        }
        assert_eq!(found, (true, true, true));
    }
}

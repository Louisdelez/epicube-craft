//! G86 : le Chika-jingū de la generation 4, piece par piece comme le fort de Minecraft (StrongholdStructure,
//! StrongholdPieces).
//!
//! Depuis un escalier de depart (cinq sur onze sur cinq, a la cote 64 de son repere), chaque piece ouvre des
//! sorties, et chaque sortie tire sa suite selon son poids parmi onze pieces : couloir droit 40, geole 5 (5 au plus),
//! tournants a gauche et a droite 20, salle de croisement 10 (6), escalier droit 5 (5), escalier en colimacon 5 (5),
//! carrefour a cinq voies 5 (4), couloir a coffre 5 (4), bibliotheque 10 (2, au-dela de 4 pieces de profondeur),
//! salle du portail 20 (1, au-dela de 5). La premiere suite de l'escalier de depart est toujours le carrefour a cinq
//! voies ; une piece ne suit jamais sa pareille ; cinq tirages au plus, puis un bout de couloir de 1 a 3 cases s'il
//! bute sur une piece de son etage. Rien au-dela de 50 pieces de profondeur ni a plus de 112 blocs du depart, rien
//! dont le bas tomberait a 10 ou moins. Les sorties en attente se tirent dans le desordre ; sans salle du portail,
//! on recommence. Le tout est enfin enfoui sous la mer (son haut a 10 blocs au moins sous elle, au hasard au-dessus
//! du fond).
//!
//! Les murs sont d'ishigaki (pierre taillee) : fendue 20 %, moussue 30 %, habitee d'ishi-mushi 5 % ; ils ne se
//! posent que dans le plein (pas dans les grottes qu'ils traversent). Les portes d'entree : ouverture (2 sur 5),
//! porte de bois, grille de fer, ou porte de fer a sceaux. Les coffres : couloir a coffre, salle de croisement a
//! reserve, bibliotheque (un ou deux). La salle du portail : douze daiza tournes vers le centre (un oeil chacun une
//! fois sur dix ; la porte de lune ouverte s'ils en ont tous), bassins de lave, grilles, stele d'ishi-mushi.

use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::toride::{Bb, EAST, NORTH, SOUTH, WEST};
use crate::util::{hash, Rng};
use std::collections::HashMap;
use std::rc::Rc;

/// Les pieces du fort.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Kind {
    Start,
    Straight,
    Prison,
    LeftTurn,
    RightTurn,
    RoomCrossing,
    StraightStairsDown,
    StairsDown,
    FiveCrossing,
    ChestCorridor,
    Library,
    PortalRoom,
    Filler,
}

/// La porte d'entree d'une piece.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Door {
    Opening,
    Wood,
    Grates,
    Iron,
}

/// Une piece posee : sa boite, son sens, sa profondeur, sa porte et ses tirages.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub bb: Bb,
    pub dir: u8,
    pub depth: i32,
    pub door: Door,
    /// Couloir droit : sorties a gauche et a droite ; carrefour : gauche basse, gauche haute, droite basse, droite
    /// haute.
    pub exits: [bool; 4],
    /// La salle de croisement : pilier (0), fontaine (1), reserve (2), nue (3, 4).
    pub room: i32,
    /// La bibliotheque a son etage.
    pub tall: bool,
    /// Le bout de couloir : sa longueur.
    pub steps: i32,
}

/// Le poids, le nombre au plus (0 : sans limite) et le nombre pose de chaque piece.
const WEIGHTS: [(Kind, i32, i32); 11] = [
    (Kind::Straight, 40, 0),
    (Kind::Prison, 5, 5),
    (Kind::LeftTurn, 20, 0),
    (Kind::RightTurn, 20, 0),
    (Kind::RoomCrossing, 10, 6),
    (Kind::StraightStairsDown, 5, 5),
    (Kind::StairsDown, 5, 5),
    (Kind::FiveCrossing, 5, 4),
    (Kind::ChestCorridor, 5, 4),
    (Kind::Library, 10, 2),
    (Kind::PortalRoom, 20, 1),
];

struct Builder {
    rng: Rng,
    pieces: Vec<Piece>,
    current: Vec<(Kind, i32, i32, i32)>,
    imposed: Option<Kind>,
    previous: Option<Kind>,
    pending: Vec<usize>,
    portal: Option<usize>,
}

impl Builder {
    fn collides(&self, bb: &Bb) -> Option<usize> {
        self.pieces.iter().position(|p| p.bb.hits(bb))
    }

    fn door(&mut self) -> Door {
        match self.rng.range(0, 5) {
            2 => Door::Wood,
            3 => Door::Grates,
            4 => Door::Iron,
            _ => Door::Opening,
        }
    }

    /// La piece `kind` a la sortie (x, y, z) vers `dir` (le `createPiece` de chacune), si elle tient.
    #[allow(clippy::too_many_arguments)]
    fn create(&mut self, kind: Kind, x: i32, y: i32, z: i32, dir: u8, depth: i32) -> Option<Piece> {
        let (ox, oy, w, h, l) = match kind {
            Kind::Straight | Kind::ChestCorridor => (-1, -1, 5, 5, 7),
            Kind::Prison => (-1, -1, 9, 5, 11),
            Kind::LeftTurn | Kind::RightTurn => (-1, -1, 5, 5, 5),
            Kind::RoomCrossing => (-4, -1, 11, 7, 11),
            Kind::StraightStairsDown => (-1, -7, 5, 11, 8),
            Kind::StairsDown | Kind::Start => (-1, -7, 5, 11, 5),
            Kind::FiveCrossing => (-4, -3, 10, 9, 11),
            Kind::Library => (-4, -1, 14, 11, 15),
            Kind::PortalRoom => (-4, -1, 11, 8, 16),
            Kind::Filler => return None,
        };
        let ok = |b: &Builder, bb: &Bb| bb.y0 > 10 && b.collides(bb).is_none();
        let mut bb = Bb::orient(x, y, z, ox, oy, 0, w, h, l, dir);
        if !ok(self, &bb) {
            if kind != Kind::Library {
                return None;
            }
            // La bibliotheque basse, si la haute ne tient pas.
            bb = Bb::orient(x, y, z, ox, oy, 0, w, 6, l, dir);
            if !ok(self, &bb) {
                return None;
            }
        }
        let mut p = Piece { kind, bb, dir, depth, door: Door::Opening, exits: [false; 4], room: 0, tall: false, steps: 0 };
        if kind != Kind::PortalRoom {
            p.door = self.door();
        }
        match kind {
            Kind::Straight => {
                p.exits[0] = self.rng.range(0, 2) == 0;
                p.exits[1] = self.rng.range(0, 2) == 0;
            }
            Kind::RoomCrossing => p.room = self.rng.range(0, 5),
            Kind::FiveCrossing => {
                p.exits = [self.rng.range(0, 2) == 0, self.rng.range(0, 2) == 0, self.rng.range(0, 2) == 0, self.rng.range(0, 3) > 0];
            }
            Kind::Library => p.tall = bb.y1 - bb.y0 + 1 > 6,
            _ => {}
        }
        Some(p)
    }

    /// La suite d'une petite porte (generatePieceFromSmallDoor).
    fn from_small_door(&mut self, x: i32, y: i32, z: i32, dir: u8, depth: i32) -> Option<Piece> {
        if !self.current.iter().any(|w| w.2 > 0 && w.3 < w.2) {
            return None;
        }
        let total: i32 = self.current.iter().map(|w| w.1).sum();
        if let Some(k) = self.imposed.take() {
            if let Some(p) = self.create(k, x, y, z, dir, depth) {
                return Some(p);
            }
        }
        for _ in 0..5 {
            let mut sel = self.rng.range(0, total);
            let mut i = 0;
            while i < self.current.len() {
                sel -= self.current[i].1;
                if sel < 0 {
                    let (k, _, max, placed) = self.current[i];
                    let room = max == 0 || placed < max;
                    let deep = match k {
                        Kind::Library => depth > 4,
                        Kind::PortalRoom => depth > 5,
                        _ => true,
                    };
                    if !room || !deep || Some(k) == self.previous {
                        break;
                    }
                    if let Some(p) = self.create(k, x, y, z, dir, depth) {
                        self.current[i].3 += 1;
                        self.previous = Some(k);
                        if max > 0 && self.current[i].3 >= max {
                            self.current.remove(i);
                        }
                        return Some(p);
                    }
                }
                i += 1;
            }
        }
        // Un bout de couloir jusqu'a la piece de son etage qui barre le chemin (FillerCorridor.findPieceBox).
        let bb = Bb::orient(x, y, z, -1, -1, 0, 5, 5, 4, dir);
        let c = self.collides(&bb)?;
        let other = self.pieces[c].bb;
        if other.y0 != bb.y0 {
            return None;
        }
        for len in (1..=2).rev() {
            let b = Bb::orient(x, y, z, -1, -1, 0, 5, 5, len, dir);
            if !other.hits(&b) {
                let fb = Bb::orient(x, y, z, -1, -1, 0, 5, 5, len + 1, dir);
                return (fb.y0 > 1).then_some(Piece { kind: Kind::Filler, bb: fb, dir, depth, door: Door::Opening, exits: [false; 4], room: 0, tall: false, steps: len + 1 });
            }
        }
        None
    }

    /// Ajoute la suite d'une sortie (generateAndAddPiece).
    fn add(&mut self, x: i32, y: i32, z: i32, dir: u8, depth: i32) {
        let start = self.pieces[0].bb;
        if depth > 50 || (x - start.x0).abs() > 112 || (z - start.z0).abs() > 112 {
            return;
        }
        if let Some(p) = self.from_small_door(x, y, z, dir, depth + 1) {
            self.pieces.push(p);
            self.pending.push(self.pieces.len() - 1);
        }
    }

    fn forward(&mut self, i: usize, xo: i32, yo: i32) {
        let p = self.pieces[i];
        let b = p.bb;
        match p.dir {
            NORTH => self.add(b.x0 + xo, b.y0 + yo, b.z0 - 1, NORTH, p.depth),
            SOUTH => self.add(b.x0 + xo, b.y0 + yo, b.z1 + 1, SOUTH, p.depth),
            WEST => self.add(b.x0 - 1, b.y0 + yo, b.z0 + xo, WEST, p.depth),
            _ => self.add(b.x1 + 1, b.y0 + yo, b.z0 + xo, EAST, p.depth),
        }
    }

    fn left(&mut self, i: usize, yo: i32, zo: i32) {
        let p = self.pieces[i];
        let b = p.bb;
        match p.dir {
            NORTH | SOUTH => self.add(b.x0 - 1, b.y0 + yo, b.z0 + zo, WEST, p.depth),
            _ => self.add(b.x0 + zo, b.y0 + yo, b.z0 - 1, NORTH, p.depth),
        }
    }

    fn right(&mut self, i: usize, yo: i32, zo: i32) {
        let p = self.pieces[i];
        let b = p.bb;
        match p.dir {
            NORTH | SOUTH => self.add(b.x1 + 1, b.y0 + yo, b.z0 + zo, EAST, p.depth),
            _ => self.add(b.x0 + zo, b.y0 + yo, b.z1 + 1, SOUTH, p.depth),
        }
    }

    /// Les sorties d'une piece (addChildren).
    fn children(&mut self, i: usize) {
        let p = self.pieces[i];
        let north_east = p.dir == NORTH || p.dir == EAST;
        match p.kind {
            Kind::Start => {
                self.imposed = Some(Kind::FiveCrossing);
                self.forward(i, 1, 1);
            }
            Kind::StairsDown | Kind::StraightStairsDown | Kind::Prison | Kind::ChestCorridor => self.forward(i, 1, 1),
            Kind::Straight => {
                self.forward(i, 1, 1);
                if p.exits[0] {
                    self.left(i, 1, 2);
                }
                if p.exits[1] {
                    self.right(i, 1, 2);
                }
            }
            Kind::LeftTurn if north_east => self.left(i, 1, 1),
            Kind::LeftTurn => self.right(i, 1, 1),
            Kind::RightTurn if north_east => self.right(i, 1, 1),
            Kind::RightTurn => self.left(i, 1, 1),
            Kind::RoomCrossing => {
                self.forward(i, 4, 1);
                self.left(i, 1, 4);
                self.right(i, 1, 4);
            }
            Kind::FiveCrossing => {
                let (a, b) = if p.dir == WEST || p.dir == NORTH { (5, 3) } else { (3, 5) };
                self.forward(i, 5, 1);
                if p.exits[0] {
                    self.left(i, a, 1);
                }
                if p.exits[1] {
                    self.left(i, b, 7);
                }
                if p.exits[2] {
                    self.right(i, a, 1);
                }
                if p.exits[3] {
                    self.right(i, b, 7);
                }
            }
            Kind::PortalRoom => self.portal = Some(i),
            Kind::Library | Kind::Filler => {}
        }
    }
}

impl Piece {
    /// La case du monde d'une case de la piece (x en travers, y en hauteur, z vers l'avant).
    pub fn world(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        let b = self.bb;
        let (wx, wz) = match self.dir {
            NORTH => (b.x0 + x, b.z1 - z),
            WEST => (b.x1 - z, b.z0 + x),
            EAST => (b.x0 + z, b.z0 + x),
            _ => (b.x0 + x, b.z0 + z),
        };
        [wx, b.y0 + y, wz]
    }
}

/// Un fort : ses pieces, sa salle du portail, et ses cases rangees par chunk.
pub struct Fort {
    pub pieces: Vec<Piece>,
    pub portal: usize,
    cells: HashMap<(i32, i32), Vec<([i32; 3], Cell)>>,
}

impl Fort {
    /// La boite de toutes les pieces.
    pub fn bb(&self) -> Bb {
        let mut bb = self.pieces[0].bb;
        for p in &self.pieces {
            bb = Bb { x0: bb.x0.min(p.bb.x0), y0: bb.y0.min(p.bb.y0), z0: bb.z0.min(p.bb.z0), x1: bb.x1.max(p.bb.x1), y1: bb.y1.max(p.bb.y1), z1: bb.z1.max(p.bb.z1) };
        }
        bb
    }

    /// Ou mene l'Œil de Ryūjin (getLocatorPosition) : le milieu de la salle du portail.
    pub fn locator(&self) -> [i32; 3] {
        let b = self.pieces[self.portal].bb;
        [(b.x0 + b.x1) / 2, (b.y0 + b.y1) / 2, (b.z0 + b.z1) / 2]
    }

    /// Une place sur l'estrade de la salle du portail, face aux daiza.
    pub fn stage(&self) -> [i32; 3] {
        self.pieces[self.portal].world(4, 4, 7)
    }

    /// Le centre de l'anneau des daiza de la salle du portail.
    pub fn ring_center(&self) -> [i32; 3] {
        self.pieces[self.portal].world(5, 3, 10)
    }

    /// Le bloc pose en (x, y, z), s'il y en a un (quelle que soit la roche).
    pub fn block(&self, p: [i32; 3]) -> Option<(B, u8)> {
        self.cells.get(&(p[0].div_euclid(16), p[2].div_euclid(16)))?.iter().rev().find(|(q, _)| *q == p).map(|(_, c)| (c.b, c.m))
    }
}

/// Une case du dessin : son bloc, et s'il ne se pose que dans le plein (les murs qui traversent une grotte).
#[derive(Clone, Copy, Debug)]
struct Cell {
    b: B,
    m: u8,
    solid_only: bool,
}

/// Le fort dont l'escalier de depart est au chunk (cx, cz) (sans le dessin).
pub fn layout(seed: crate::gen::Seed, cx: i32, cz: i32) -> (Vec<Piece>, usize, u64) {
    for tries in 0..64u32 {
        let r = (hash(cx, 8601 + tries as i32, cz, seed.n) as u64) << 32 | hash(cz, 8602, cx, seed.n.wrapping_add(tries)) as u64;
        let mut rng = Rng::new(r);
        let dir = [NORTH, EAST, SOUTH, WEST][rng.range(0, 4) as usize];
        let (x, z) = (cx * 16 + 2, cz * 16 + 2);
        let start = Piece { kind: Kind::Start, bb: Bb { x0: x, y0: 64, z0: z, x1: x + 4, y1: 74, z1: z + 4 }, dir, depth: 0, door: Door::Opening, exits: [false; 4], room: 0, tall: false, steps: 0 };
        let current = WEIGHTS.iter().map(|w| (w.0, w.1, w.2, 0)).collect();
        let mut b = Builder { rng, pieces: vec![start], current, imposed: None, previous: None, pending: Vec::new(), portal: None };
        b.children(0);
        while !b.pending.is_empty() {
            let i = b.rng.range(0, b.pending.len() as i32) as usize;
            let p = b.pending.remove(i);
            b.children(p);
        }
        let Some(portal) = b.portal else { continue };
        // Enfoui sous la mer (moveBelowSeaLevel) : son haut a 10 blocs au moins sous elle, au hasard au-dessus du fond.
        let (mut y0, mut y1) = (i32::MAX, i32::MIN);
        for p in &b.pieces {
            y0 = y0.min(p.bb.y0);
            y1 = y1.max(p.bb.y1);
        }
        let top = crate::sekai::structure_sea(seed) - 10;
        let mut want = y1 - y0 + 1 + 1;
        if want < top {
            want += b.rng.range(0, top - want);
        }
        let dy = want - y1;
        for p in b.pieces.iter_mut() {
            p.bb.y0 += dy;
            p.bb.y1 += dy;
        }
        return (b.pieces, portal, r);
    }
    (Vec::new(), 0, 0)
}

thread_local! {
    static FORTS: std::cell::RefCell<HashMap<(crate::gen::Seed, i32, i32), Option<Rc<Fort>>>> = std::cell::RefCell::new(HashMap::new());
}

/// Le fort du chunk de depart (cx, cz), dessine (garde en memoire).
pub fn fort(seed: crate::gen::Seed, cx: i32, cz: i32) -> Option<Rc<Fort>> {
    if let Some(f) = FORTS.with(|m| m.borrow().get(&(seed, cx, cz)).cloned()) {
        return f;
    }
    let (pieces, portal, r) = layout(seed, cx, cz);
    let f = (!pieces.is_empty()).then(|| Rc::new(draw(pieces, portal, r)));
    FORTS.with(|m| {
        let mut m = m.borrow_mut();
        if m.len() > 16 {
            m.clear();
        }
        m.insert((seed, cx, cz), f.clone());
    });
    f
}

/// Les forts dont un bloc peut tomber dans le chunk (cx, cz) (leurs departs a 9 chunks au plus).
pub fn near(seed: crate::gen::Seed, cx: i32, cz: i32) -> Vec<(i32, i32)> {
    if seed.gen() < 4 || crate::sekai::flat_of(seed).is_some() {
        return Vec::new();
    }
    crate::structures::jingu_starts(seed, cx - 9, cz - 9, cx + 9, cz + 9)
}

/// La case est-elle dans une piece d'un fort (le fort de la generation 4) ?
pub fn inside(seed: crate::gen::Seed, p: [i32; 3]) -> bool {
    near(seed, p[0].div_euclid(16), p[2].div_euclid(16)).into_iter().filter_map(|(sx, sz)| fort(seed, sx, sz)).any(|f| f.pieces.iter().any(|q| q.bb.x0 <= p[0] && p[0] <= q.bb.x1 && q.bb.y0 <= p[1] && p[1] <= q.bb.y1 && q.bb.z0 <= p[2] && p[2] <= q.bb.z1))
}

/// Pose les forts qui passent par ce chunk : les murs dans le plein seulement, le reste partout (sauf la
/// roche-mere).
pub fn build(c: &mut Chunk, seed: crate::gen::Seed, cx: i32, cz: i32) {
    for (sx, sz) in near(seed, cx, cz) {
        build_from(c, seed, sx, sz, cx, cz);
    }
}

/// Pose dans le chunk (cx, cz) ce qui y tombe du fort parti du chunk (sx, sz).
pub fn build_from(c: &mut Chunk, seed: crate::gen::Seed, sx: i32, sz: i32, cx: i32, cz: i32) {
    {
        let Some(f) = fort(seed, sx, sz) else { return };
        let Some(cells) = f.cells.get(&(cx, cz)) else { return };
        for (p, cell) in cells {
            if !(1..H as i32 - 1).contains(&p[1]) {
                continue;
            }
            let (lx, ly, lz) = (p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            let i = crate::chunk::idx(lx, ly, lz);
            if c.b[i] == BEDROCK || (cell.solid_only && c.b[i] == AIR) {
                continue;
            }
            c.b[i] = cell.b;
            c.m[i] = cell.m;
        }
    }
}

/// Le dessin d'une piece, en coordonnees de la piece (x en travers, y en hauteur, z vers l'avant).
struct Drawer<'a> {
    cells: &'a mut HashMap<[i32; 3], Cell>,
    p: Piece,
    rng: Rng,
}

impl Drawer<'_> {
    fn world(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        self.p.world(x, y, z)
    }

    /// Le vecteur du monde d'un sens de la piece. Les sens des blocs de Minecraft, dans le repere de la piece : nord
    /// (0, 1), sud (0, −1), est (1, 0), ouest (−1, 0).
    fn turn(&self, dx: i32, dz: i32) -> [i32; 3] {
        let (wx, wz) = match self.p.dir {
            NORTH => (dx, -dz),
            WEST => (-dz, dx),
            EAST => (dz, dx),
            _ => (dx, dz),
        };
        [wx, 0, wz]
    }

    fn dir4(&self, dx: i32, dz: i32) -> u8 {
        let w = self.turn(dx, dz);
        crate::signal::DIRS4.iter().position(|d| *d == w).unwrap_or(0) as u8
    }

    /// Un bloc (placeBlock : meme hors de la boite de la piece, comme les sceaux de la porte de fer).
    fn put(&mut self, x: i32, y: i32, z: i32, b: B, m: u8) {
        let w = self.world(x, y, z);
        self.cells.insert(w, Cell { b, m, solid_only: false });
    }

    /// Une boite pleine (generateBox, sans tenir compte de l'air).
    #[allow(clippy::too_many_arguments)]
    fn fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, b: B, m: u8) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    self.put(x, y, z, b, m);
                }
            }
        }
    }

    /// Une pierre du fort (SmoothStoneSelector) : fendue 20 %, moussue 30 %, habitee d'ishi-mushi 5 %.
    fn stone(&mut self) -> B {
        use crate::ishi::{block, ISHIGAKI, ISHIGAKI_FENDU, ISHIGAKI_MOUSSU};
        let f = self.rng.f();
        if f < 0.2 {
            block(ISHIGAKI_FENDU)
        } else if f < 0.5 {
            block(ISHIGAKI_MOUSSU)
        } else if f < 0.55 {
            crate::mushi::infested(block(ISHIGAKI)).unwrap_or(block(ISHIGAKI))
        } else {
            block(ISHIGAKI)
        }
    }

    /// Une boite de pierres du fort, creuse (generateBox avec le selecteur) ; `skip_air` : seulement ou il n'y a pas
    /// d'air (le plein de la roche, ou ce que les pieces d'avant y ont pose).
    #[allow(clippy::too_many_arguments)]
    fn walls(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, skip_air: bool) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let w = self.world(x, y, z);
                    let before = self.cells.get(&w).copied();
                    if skip_air && before.is_some_and(|c| !c.solid_only && c.b == AIR) {
                        continue;
                    }
                    let edge = y == y0 || y == y1 || x == x0 || x == x1 || z == z0 || z == z1;
                    let b = if edge { self.stone() } else { AIR };
                    // Dans la roche du monde, le mur ne se pose que dans le plein ; l'air, lui, est de l'air partout.
                    let solid_only = skip_air && b != AIR && before.is_none_or(|c| c.solid_only);
                    self.cells.insert(w, Cell { b, m: 0, solid_only });
                }
            }
        }
    }

    fn brick(&self) -> B {
        crate::ishi::block(crate::ishi::ISHIGAKI)
    }

    fn slab(&self, fam: usize, double: bool) -> (B, u8) {
        (crate::ishi::id(fam, crate::ishi::SLAB).unwrap_or(STONE), if double { 2 } else { 0 })
    }

    /// Une marche qui monte vers le sens (dx, dz) de la piece.
    fn stairs(&mut self, b: B, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        let m = self.dir4(dx, dz);
        self.put(x, y, z, b, m);
    }

    /// Une torche murale tournee vers (dx, dz) : son appui est derriere elle.
    fn wall_torch(&mut self, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        let s = self.turn(-dx, -dz);
        self.put(x, y, z, TORCH, crate::signal::attach_index(s) << 1);
    }

    /// Une echelle de corde tournee vers (dx, dz).
    fn ladder(&mut self, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        let s = self.turn(-dx, -dz);
        self.put(x, y, z, ROPE_LADDER, crate::signal::attach_index(s) << 1);
    }

    /// Une porte (ses deux moities), tournee vers (dx, dz).
    fn door_at(&mut self, b: B, x: i32, y: i32, z: i32, dx: i32, dz: i32) {
        let m = self.dir4(dx, dz) << DOOR_FACING;
        self.put(x, y, z, b, m);
        self.put(x, y + 1, z, b, m | DOOR_UPPER);
    }

    fn chest(&mut self, x: i32, y: i32, z: i32, loot: u8) {
        self.put(x, y, z, CHEST, loot);
    }

    /// La petite porte d'une piece (generateSmallDoor).
    fn small_door(&mut self, door: Door, x: i32, y: i32, z: i32) {
        let brick = self.brick();
        let frame = |d: &mut Self| {
            for (a, b) in [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0)] {
                d.put(x + a, y + b, z, brick, 0);
            }
        };
        match door {
            Door::Opening => self.fill(x, y, z, x + 2, y + 2, z, AIR, 0),
            Door::Wood => {
                frame(self);
                self.door_at(DOOR, x + 1, y, z, 0, 1);
            }
            Door::Grates => {
                self.put(x + 1, y, z, AIR, 0);
                self.put(x + 1, y + 1, z, AIR, 0);
                for (a, b) in [(0, 0), (0, 1), (0, 2), (1, 2), (2, 2), (2, 1), (2, 0)] {
                    self.put(x + a, y + b, z, IRON_BARS, 0);
                }
            }
            Door::Iron => {
                frame(self);
                self.door_at(IRON_DOOR, x + 1, y, z, 0, 1);
                // Les sceaux de part et d'autre, sur le cadre.
                let s = self.turn(0, -1);
                self.put(x + 2, y + 1, z + 1, BUTTON, crate::signal::attach_index(s) << 1);
                let s = self.turn(0, 1);
                self.put(x + 2, y + 1, z - 1, BUTTON, crate::signal::attach_index(s) << 1);
            }
        }
    }

    fn paint(&mut self) {
        let p = self.p;
        let brick = self.brick();
        let (smooth, smooth_m) = self.slab(crate::ishi::LISSE, false);
        let (brick_slab, _) = self.slab(crate::ishi::ISHIGAKI, false);
        let brick_stairs = crate::ishi::id(crate::ishi::ISHIGAKI, crate::ishi::STAIRS).unwrap_or(STONE);
        match p.kind {
            Kind::Start | Kind::StairsDown => {
                self.walls(0, 0, 0, 4, 10, 4, true);
                self.small_door(p.door, 1, 7, 0);
                self.small_door(Door::Opening, 1, 1, 4);
                // Le colimacon de briques et de dalles.
                for (x, y, z, slab) in [(2, 6, 1, false), (1, 5, 1, false), (1, 6, 1, true), (1, 5, 2, false), (1, 4, 3, false), (1, 5, 3, true), (2, 4, 3, false), (3, 3, 3, false), (3, 4, 3, true), (3, 3, 2, false), (3, 2, 1, false), (3, 3, 1, true), (2, 2, 1, false), (1, 1, 1, false), (1, 2, 1, true), (1, 1, 2, false), (1, 1, 3, true)] {
                    if slab {
                        self.put(x, y, z, smooth, smooth_m);
                    } else {
                        self.put(x, y, z, brick, 0);
                    }
                }
            }
            Kind::Straight => {
                self.walls(0, 0, 0, 4, 4, 6, true);
                self.small_door(p.door, 1, 1, 0);
                self.small_door(Door::Opening, 1, 1, 6);
                for (x, z, dx) in [(1, 1, 1), (3, 1, -1), (1, 5, 1), (3, 5, -1)] {
                    if self.rng.f() < 0.1 {
                        self.wall_torch(x, 2, z, dx, 0);
                    }
                }
                if p.exits[0] {
                    self.fill(0, 1, 2, 0, 3, 4, AIR, 0);
                }
                if p.exits[1] {
                    self.fill(4, 1, 2, 4, 3, 4, AIR, 0);
                }
            }
            Kind::Prison => {
                self.walls(0, 0, 0, 8, 4, 10, true);
                self.small_door(p.door, 1, 1, 0);
                self.fill(1, 1, 10, 3, 3, 10, AIR, 0);
                for z in [1, 3, 7, 9] {
                    self.walls(4, 1, z, 4, 3, z, false);
                }
                for y in 1..=3 {
                    for z in 4..=6 {
                        self.put(4, y, z, IRON_BARS, 0);
                    }
                    for x in 5..=7 {
                        self.put(x, y, 5, IRON_BARS, 0);
                    }
                }
                self.put(4, 3, 2, IRON_BARS, 0);
                self.put(4, 3, 8, IRON_BARS, 0);
                self.door_at(IRON_DOOR, 4, 1, 2, -1, 0);
                self.door_at(IRON_DOOR, 4, 1, 8, -1, 0);
            }
            Kind::LeftTurn | Kind::RightTurn => {
                self.walls(0, 0, 0, 4, 4, 4, true);
                self.small_door(p.door, 1, 1, 0);
                let north_east = p.dir == NORTH || p.dir == EAST;
                let left_side = (p.kind == Kind::LeftTurn) == north_east;
                if left_side {
                    self.fill(0, 1, 1, 0, 3, 3, AIR, 0);
                } else {
                    self.fill(4, 1, 1, 4, 3, 3, AIR, 0);
                }
            }
            Kind::RoomCrossing => {
                self.walls(0, 0, 0, 10, 6, 10, true);
                self.small_door(p.door, 4, 1, 0);
                self.fill(4, 1, 10, 6, 3, 10, AIR, 0);
                self.fill(0, 1, 4, 0, 3, 6, AIR, 0);
                self.fill(10, 1, 4, 10, 3, 6, AIR, 0);
                match p.room {
                    0 => {
                        for y in 1..=3 {
                            self.put(5, y, 5, brick, 0);
                        }
                        self.wall_torch(4, 3, 5, -1, 0);
                        self.wall_torch(6, 3, 5, 1, 0);
                        self.wall_torch(5, 3, 4, 0, -1);
                        self.wall_torch(5, 3, 6, 0, 1);
                        for (x, z) in [(4, 4), (4, 5), (4, 6), (6, 4), (6, 5), (6, 6), (5, 4), (5, 6)] {
                            self.put(x, 1, z, smooth, smooth_m);
                        }
                    }
                    1 => {
                        for i in 0..5 {
                            self.put(3, 1, 3 + i, brick, 0);
                            self.put(7, 1, 3 + i, brick, 0);
                            self.put(3 + i, 1, 3, brick, 0);
                            self.put(3 + i, 1, 7, brick, 0);
                        }
                        for y in 1..=3 {
                            self.put(5, y, 5, brick, 0);
                        }
                        self.put(5, 4, 5, WATER, 0);
                    }
                    2 => {
                        for z in 1..=9 {
                            self.put(1, 3, z, COBBLE, 0);
                            self.put(9, 3, z, COBBLE, 0);
                        }
                        for x in 1..=9 {
                            self.put(x, 3, 1, COBBLE, 0);
                            self.put(x, 3, 9, COBBLE, 0);
                        }
                        for (x, y, z) in [(5, 1, 4), (5, 1, 6), (5, 3, 4), (5, 3, 6), (4, 1, 5), (6, 1, 5), (4, 3, 5), (6, 3, 5)] {
                            self.put(x, y, z, COBBLE, 0);
                        }
                        for y in 1..=3 {
                            for (x, z) in [(4, 4), (6, 4), (4, 6), (6, 6)] {
                                self.put(x, y, z, COBBLE, 0);
                            }
                        }
                        self.wall_torch(5, 3, 5, 0, 1);
                        for z in 2..=8 {
                            for x in [2, 3, 7, 8] {
                                self.put(x, 3, z, PLANKS, 0);
                            }
                            if z <= 3 || z >= 7 {
                                for x in 4..=6 {
                                    self.put(x, 3, z, PLANKS, 0);
                                }
                            }
                        }
                        for y in 1..=3 {
                            self.ladder(9, y, 3, -1, 0);
                        }
                        self.chest(3, 4, 8, crate::jingu::LOOT_CROSSING);
                    }
                    _ => {}
                }
            }
            Kind::StraightStairsDown => {
                self.walls(0, 0, 0, 4, 10, 7, true);
                self.small_door(p.door, 1, 7, 0);
                self.small_door(Door::Opening, 1, 1, 7);
                for i in 0..6 {
                    for x in 1..=3 {
                        self.stairs(COBBLE_STAIRS, x, 6 - i, 1 + i, 0, -1);
                        if i < 5 {
                            self.put(x, 5 - i, 1 + i, brick, 0);
                        }
                    }
                }
            }
            Kind::FiveCrossing => {
                self.walls(0, 0, 0, 9, 8, 10, true);
                self.small_door(p.door, 4, 3, 0);
                if p.exits[0] {
                    self.fill(0, 3, 1, 0, 5, 3, AIR, 0);
                }
                if p.exits[2] {
                    self.fill(9, 3, 1, 9, 5, 3, AIR, 0);
                }
                if p.exits[1] {
                    self.fill(0, 5, 7, 0, 7, 9, AIR, 0);
                }
                if p.exits[3] {
                    self.fill(9, 5, 7, 9, 7, 9, AIR, 0);
                }
                self.fill(5, 1, 10, 7, 3, 10, AIR, 0);
                self.walls(1, 2, 1, 8, 2, 6, false);
                self.walls(4, 1, 5, 4, 4, 9, false);
                self.walls(8, 1, 5, 8, 4, 9, false);
                self.walls(1, 4, 7, 3, 4, 9, false);
                self.walls(1, 3, 5, 3, 3, 6, false);
                self.fill(1, 3, 4, 3, 3, 4, smooth, smooth_m);
                self.fill(1, 4, 6, 3, 4, 6, smooth, smooth_m);
                self.walls(5, 1, 7, 7, 1, 8, false);
                self.fill(5, 1, 9, 7, 1, 9, smooth, smooth_m);
                self.fill(5, 2, 7, 7, 2, 7, smooth, smooth_m);
                self.fill(4, 5, 7, 4, 5, 9, smooth, smooth_m);
                self.fill(8, 5, 7, 8, 5, 9, smooth, smooth_m);
                self.fill(5, 5, 7, 7, 5, 9, smooth, 2);
                self.wall_torch(6, 5, 6, 0, -1);
            }
            Kind::ChestCorridor => {
                self.walls(0, 0, 0, 4, 4, 6, true);
                self.small_door(p.door, 1, 1, 0);
                self.small_door(Door::Opening, 1, 1, 6);
                self.fill(3, 1, 2, 3, 1, 4, brick, 0);
                for (x, y, z) in [(3, 1, 1), (3, 1, 5), (3, 2, 2), (3, 2, 4), (2, 1, 2), (2, 1, 3), (2, 1, 4)] {
                    self.put(x, y, z, brick_slab, 0);
                }
                self.chest(3, 2, 3, crate::jingu::LOOT_CORRIDOR);
            }
            Kind::Library => {
                let h = if p.tall { 11 } else { 6 };
                self.walls(0, 0, 0, 13, h - 1, 14, true);
                self.small_door(p.door, 4, 1, 0);
                // Les toiles d'araignee, une case sur quatorze.
                for y in 1..=4 {
                    for x in 2..=11 {
                        for z in 1..=13 {
                            if self.rng.f() <= 0.07 {
                                self.put(x, y, z, COBWEB, 0);
                            }
                        }
                    }
                }
                let fence = crate::woods::id(crate::woods::FENCE, crate::woods::HINOKI);
                for d in 1..=13 {
                    let pillar = (d - 1) % 4 == 0;
                    let b = if pillar { PLANKS } else { BOOKSHELF };
                    self.fill(1, 1, d, 1, 4, d, b, 0);
                    self.fill(12, 1, d, 12, 4, d, b, 0);
                    if pillar {
                        self.wall_torch(2, 3, d, 1, 0);
                        self.wall_torch(11, 3, d, -1, 0);
                    }
                    if p.tall {
                        self.fill(1, 6, d, 1, 9, d, b, 0);
                        self.fill(12, 6, d, 12, 9, d, b, 0);
                    }
                }
                for d in (3..12).step_by(2) {
                    self.fill(3, 1, d, 4, 3, d, BOOKSHELF, 0);
                    self.fill(6, 1, d, 7, 3, d, BOOKSHELF, 0);
                    self.fill(9, 1, d, 10, 3, d, BOOKSHELF, 0);
                }
                if p.tall {
                    // Le balcon, ses palissades, l'echelle et le lustre de torches.
                    self.fill(1, 5, 1, 3, 5, 13, PLANKS, 0);
                    self.fill(10, 5, 1, 12, 5, 13, PLANKS, 0);
                    self.fill(4, 5, 1, 9, 5, 2, PLANKS, 0);
                    self.fill(4, 5, 12, 9, 5, 13, PLANKS, 0);
                    self.put(9, 5, 11, PLANKS, 0);
                    self.put(8, 5, 11, PLANKS, 0);
                    self.put(9, 5, 10, PLANKS, 0);
                    self.fill(3, 6, 3, 3, 6, 11, fence, 0);
                    self.fill(10, 6, 3, 10, 6, 9, fence, 0);
                    self.fill(4, 6, 2, 9, 6, 2, fence, 0);
                    self.fill(4, 6, 12, 7, 6, 12, fence, 0);
                    self.put(3, 6, 2, fence, 0);
                    self.put(3, 6, 12, fence, 0);
                    self.put(10, 6, 2, fence, 0);
                    for i in 0..=2 {
                        self.put(8 + i, 6, 12 - i, fence, 0);
                        if i != 2 {
                            self.put(8 + i, 6, 11 - i, fence, 0);
                        }
                    }
                    for y in 1..=7 {
                        self.ladder(10, y, 13, 0, -1);
                    }
                    for (x, y, z) in [(6, 9, 7), (7, 9, 7), (6, 8, 7), (7, 8, 7), (6, 7, 7), (7, 7, 7), (5, 7, 7), (8, 7, 7), (6, 7, 6), (6, 7, 8), (7, 7, 6), (7, 7, 8)] {
                        self.put(x, y, z, fence, 0);
                    }
                    for (x, z) in [(5, 7), (8, 7), (6, 6), (6, 8), (7, 6), (7, 8)] {
                        self.put(x, 8, z, TORCH, 0);
                    }
                }
                self.chest(3, 3, 5, crate::jingu::LOOT_LIBRARY);
                if p.tall {
                    self.put(12, 9, 1, AIR, 0);
                    self.chest(12, 8, 1, crate::jingu::LOOT_LIBRARY);
                }
            }
            Kind::PortalRoom => {
                self.walls(0, 0, 0, 10, 7, 15, false);
                self.small_door(Door::Grates, 4, 1, 0);
                self.walls(1, 6, 1, 1, 6, 14, false);
                self.walls(9, 6, 1, 9, 6, 14, false);
                self.walls(2, 6, 1, 8, 6, 2, false);
                self.walls(2, 6, 14, 8, 6, 14, false);
                self.walls(1, 1, 1, 2, 1, 4, false);
                self.walls(8, 1, 1, 9, 1, 4, false);
                self.fill(1, 1, 1, 1, 1, 3, LAVA, 0);
                self.fill(9, 1, 1, 9, 1, 3, LAVA, 0);
                self.walls(3, 1, 8, 7, 1, 12, false);
                self.fill(4, 1, 9, 6, 1, 11, LAVA, 0);
                for z in (3..14).step_by(2) {
                    self.fill(0, 3, z, 0, 4, z, IRON_BARS, 0);
                    self.fill(10, 3, z, 10, 4, z, IRON_BARS, 0);
                }
                for x in (2..9).step_by(2) {
                    self.fill(x, 3, 15, x, 4, 15, IRON_BARS, 0);
                }
                self.walls(4, 1, 5, 6, 1, 7, false);
                self.walls(4, 2, 6, 6, 2, 7, false);
                self.walls(4, 3, 7, 6, 3, 7, false);
                for x in 4..=6 {
                    self.stairs(brick_stairs, x, 1, 4, 0, 1);
                    self.stairs(brick_stairs, x, 2, 5, 0, 1);
                    self.stairs(brick_stairs, x, 3, 6, 0, 1);
                }
                // Les douze daiza, tournes vers le centre (5, 3, 10) ; un oeil chacun une fois sur dix.
                let frames = [(4, 8, 0, 1), (5, 8, 0, 1), (6, 8, 0, 1), (4, 12, 0, -1), (5, 12, 0, -1), (6, 12, 0, -1), (3, 9, 1, 0), (3, 10, 1, 0), (3, 11, 1, 0), (7, 9, -1, 0), (7, 10, -1, 0), (7, 11, -1, 0)];
                let eyes: Vec<bool> = (0..12).map(|_| self.rng.f() > 0.9).collect();
                for (k, (x, z, dx, dz)) in frames.iter().enumerate() {
                    let f = self.dir4(*dx, *dz);
                    self.put(*x, 3, *z, crate::jingu::DAIZA, crate::jingu::meta(f, eyes[k]));
                }
                if eyes.iter().all(|e| *e) {
                    for x in 4..=6 {
                        for z in 9..=11 {
                            self.put(x, 3, z, ZENITH_PORTAL, crate::ryujin::OPENED);
                        }
                    }
                }
                self.put(5, 3, 6, SPAWNER, crate::mobs::ISHI_MUSHI as u8);
            }
            Kind::Filler => {
                for i in 0..p.steps {
                    for x in 0..=4 {
                        self.put(x, 0, i, brick, 0);
                        self.put(x, 4, i, brick, 0);
                    }
                    for y in 1..=3 {
                        self.put(0, y, i, brick, 0);
                        self.put(4, y, i, brick, 0);
                        for x in 1..=3 {
                            self.put(x, y, i, AIR, 0);
                        }
                    }
                }
            }
        }
    }
}

/// Dessine toutes les pieces, dans l'ordre, et range leurs cases par chunk.
fn draw(pieces: Vec<Piece>, portal: usize, r: u64) -> Fort {
    let mut cells: HashMap<[i32; 3], Cell> = HashMap::new();
    for (i, p) in pieces.iter().enumerate() {
        let rng = Rng::new(r ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        Drawer { cells: &mut cells, p: *p, rng }.paint();
    }
    let mut by_chunk: HashMap<(i32, i32), Vec<([i32; 3], Cell)>> = HashMap::new();
    for (p, c) in cells {
        by_chunk.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_default().push((p, c));
    }
    for v in by_chunk.values_mut() {
        v.sort_by_key(|e| (e.0[1], e.0[2], e.0[0]));
    }
    Fort { pieces, portal, cells: by_chunk }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: crate::gen::Seed = crate::gen::Seed::current(20251);

    /// G86 : le fort de Minecraft — l'escalier de depart puis le carrefour a cinq voies ; des pieces qui ne se
    /// chevauchent pas, a 50 de profondeur et 112 blocs au plus ; pas plus de geoles, de croisements, d'escaliers,
    /// de carrefours, de couloirs a coffre, de bibliotheques ni de salles du portail que Minecraft n'en tolere ; tout
    /// sous la mer (le carrefour impose apres l'escalier ne compte pas) ; et la salle du portail : douze daiza tournes vers le centre de l'anneau, de la lave dessous.
    #[test]
    fn the_stronghold_is_minecraft_s() {
        let sea = crate::sekai::structure_sea(SEED);
        let mut libraries = 0;
        for (cx, cz) in [(0, 0), (90, -12), (-75, 40), (13, 100), (-60, -66), (7, 7)] {
            let (pieces, portal, _) = layout(SEED, cx, cz);
            assert!(!pieces.is_empty(), "un fort en {cx},{cz}");
            assert_eq!(pieces[0].kind, Kind::Start);
            assert_eq!(pieces[1].kind, Kind::FiveCrossing);
            assert_eq!(pieces[portal].kind, Kind::PortalRoom);
            assert_eq!(pieces.iter().filter(|p| p.kind == Kind::PortalRoom).count(), 1);
            for (k, _, max) in WEIGHTS {
                // Le carrefour impose apres l'escalier de depart ne compte pas.
                let max = max + (k == Kind::FiveCrossing) as i32;
                if max > 0 {
                    assert!(pieces.iter().filter(|p| p.kind == k).count() <= max as usize, "{k:?} en {cx},{cz}");
                }
            }
            libraries += pieces.iter().filter(|p| p.kind == Kind::Library).count();
            let s = pieces[0].bb;
            for (i, p) in pieces.iter().enumerate() {
                assert!(p.depth <= 51 && p.bb.y1 <= sea - 10, "{p:?}");
                assert!((p.bb.x0 - s.x0).abs() <= 112 + 16 && (p.bb.z0 - s.z0).abs() <= 112 + 16, "{p:?}");
                // Un bout de couloir mord d'une rangee sur la piece qui le bute (findPieceBox rend la longueur libre
                // plus un).
                for q in pieces[i + 1..].iter().filter(|q| q.kind != Kind::Filler && p.kind != Kind::Filler) {
                    let hit = p.bb.x0 <= q.bb.x1 && q.bb.x0 <= p.bb.x1 && p.bb.y0 <= q.bb.y1 && q.bb.y0 <= p.bb.y1 && p.bb.z0 <= q.bb.z1 && q.bb.z0 <= p.bb.z1;
                    assert!(!hit, "{p:?} et {q:?}");
                }
            }
            assert!(pieces.iter().filter(|p| p.kind == Kind::Library).all(|p| p.depth > 4));
            assert!(pieces[portal].depth > 5);
            let f = fort(SEED, cx, cz).unwrap();
            let c = f.ring_center();
            for (o, d) in crate::jingu::ring() {
                let (b, m) = f.block([c[0] + o[0], c[1], c[2] + o[1]]).unwrap();
                assert_eq!((b, crate::jingu::facing(m)), (crate::jingu::DAIZA, d), "daiza en {o:?}");
            }
            // Avec un oeil sur chacun, l'anneau ferme bien la porte de lune.
            let full = |q: [i32; 3]| f.block(q).map(|(b, m)| if b == crate::jingu::DAIZA { (b, m | crate::jingu::EYE) } else { (b, m) });
            assert_eq!(crate::jingu::portal_center(full, [c[0] - 2, c[1], c[2]]), Some(c));
            assert_eq!(f.block([c[0], c[1] - 2, c[2]]).map(|x| x.0), Some(LAVA));
            assert_eq!(f.block([c[0], c[1] + 2, c[2]]).map(|x| x.0), Some(AIR));
            assert!(f.block(f.stage()).is_some_and(|x| x.0 == AIR) && f.block([f.stage()[0], f.stage()[1] - 1, f.stage()[2]]).is_some_and(|x| x.0 != AIR));
            assert!(f.cells.len() > 4, "un fort sur plusieurs chunks");
        }
        assert!(libraries > 0);
    }

    /// G86 : dans le monde, le fort est la ou les anneaux mettent leurs departs : l'escalier de depart dans son chunk,
    /// les daiza de la salle du portail poses, et le site a la hauteur de la salle.
    #[test]
    fn the_stronghold_stands_on_the_rings() {
        use crate::structures as st;
        let s = st::find(SEED, st::Kind::Jingu, 0, 0, 4000).expect("un fort");
        let f = fort(SEED, s.x.div_euclid(16), s.z.div_euclid(16)).unwrap();
        assert_eq!(s.y, f.locator()[1]);
        assert_eq!((f.pieces[0].bb.x0, f.pieces[0].bb.z0), (s.x.div_euclid(16) * 16 + 2, s.z.div_euclid(16) * 16 + 2));
        assert!(inside(SEED, f.stage()) && !inside(SEED, [f.stage()[0], 300, f.stage()[2]]));
        let c = f.ring_center();
        let (cx, cz) = (c[0].div_euclid(16), c[2].div_euclid(16));
        let ch = crate::gen::generate(0, SEED, cx, cz);
        let daiza = (0..ch.b.len()).filter(|&i| ch.b[i] == crate::jingu::DAIZA).count();
        assert!(daiza >= 1, "des daiza dans le chunk {cx},{cz}");
        // La generation 3 garde son sanctuaire.
        assert!(near(crate::gen::Seed::new(20251, 3), cx, cz).is_empty());
    }
}

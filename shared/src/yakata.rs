//! G91 : le yashiki hanté de la génération 4, dressé comme le manoir des bois sombres de Minecraft
//! (WoodlandMansionPieces) : une grille de onze sur onze cases de huit blocs ; l'entrée au milieu d'un côté, des
//! couloirs qui partent d'elle en serpentant (recursiveCorridor), les bords nettoyés (cleanEdges), les salles d'une,
//! deux ou quatre cases reconnues au hasard autour des couloirs (identifyRooms), leur porte vers un couloir, ou
//! aucune (les salles secrètes) ; un troisième étage sur une partie du second, que rejoint l'escalier d'une salle de
//! deux cases. Les murs du dehors font le tour de la maison (traverseOuterWalls), les toits la couvrent (createRoof),
//! puis chaque étage pose ses couloirs, leurs tapis, ses cloisons et ses portes, et ses salles tournées vers leur
//! porte, des mêmes sortes et aux mêmes tirages que les gabarits de Minecraft. Les dessins des pièces sont à nous
//! (un yashiki de keyaki, de shikkui et de shōji sous des toits de kawara) ; leurs tailles et leurs places sont
//! celles des gabarits. Sous la maison, des pierres comblent le vide jusqu'au sol (afterPlace).
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::hinagata::transform;
use crate::util::{hash, Rng};
use std::collections::HashMap;
use std::rc::Rc;

// ---------------------------------------------------------------------------------------------------------------
// Les directions de la grille.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Dir {
    N,
    E,
    S,
    W,
    Up,
}
use Dir::*;

/// Direction.Plane.HORIZONTAL, dans son ordre.
const HORIZONTAL: [Dir; 4] = [N, E, S, W];

impl Dir {
    fn sx(self) -> i32 {
        match self {
            E => 1,
            W => -1,
            _ => 0,
        }
    }
    fn sz(self) -> i32 {
        match self {
            S => 1,
            N => -1,
            _ => 0,
        }
    }
    fn cw(self) -> Dir {
        match self {
            N => E,
            E => S,
            S => W,
            W => N,
            Up => Up,
        }
    }
    fn ccw(self) -> Dir {
        match self {
            N => W,
            W => S,
            S => E,
            E => N,
            Up => Up,
        }
    }
    fn opp(self) -> Dir {
        self.cw().cw()
    }
    /// Direction.from2DDataValue.
    fn from2d(i: i32) -> Dir {
        [S, W, N, E][i as usize & 3]
    }
    fn v(self) -> [i32; 3] {
        [self.sx(), 0, self.sz()]
    }
}

// ---------------------------------------------------------------------------------------------------------------
// La grille (MansionGrid).

const CORRIDOR: i32 = 1;
const ROOM: i32 = 2;
const START: i32 = 3;
const BLOCKED: i32 = 5;
const R1X1: i32 = 65536;
const R1X2: i32 = 131072;
const R2X2: i32 = 262144;
const ORIGIN_FLAG: i32 = 1048576;
const DOOR_FLAG: i32 = 2097152;
const STAIRS_FLAG: i32 = 4194304;
const CORRIDOR_FLAG: i32 = 8388608;
const TYPE_MASK: i32 = 983040;
const ID_MASK: i32 = 65535;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    pub w: i32,
    pub h: i32,
    out: i32,
    v: Vec<i32>,
}

impl Grid {
    fn new(w: i32, h: i32, out: i32) -> Grid {
        Grid { w, h, out, v: vec![0; (w * h) as usize] }
    }
    pub fn get(&self, x: i32, y: i32) -> i32 {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.v[(x * self.h + y) as usize]
        } else {
            self.out
        }
    }
    fn set(&mut self, x: i32, y: i32, val: i32) {
        if (0..self.w).contains(&x) && (0..self.h).contains(&y) {
            self.v[(x * self.h + y) as usize] = val;
        }
    }
    fn rect(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, val: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                self.set(x, y, val);
            }
        }
    }
    fn setif(&mut self, x: i32, y: i32, cond: i32, val: i32) {
        if self.get(x, y) == cond {
            self.set(x, y, val);
        }
    }
    fn edges_to(&self, x: i32, y: i32, val: i32) -> bool {
        self.get(x - 1, y) == val || self.get(x + 1, y) == val || self.get(x, y + 1) == val || self.get(x, y - 1) == val
    }
}

/// Une case de la maison : couloir, salle, depart ou essai.
pub fn is_house(g: &Grid, x: i32, y: i32) -> bool {
    matches!(g.get(x, y), 1..=4)
}

/// Le plan du yashiki : la grille du rez-de-chaussee et du premier etage, celle du second, et les salles de chacun.
#[derive(Clone, Debug)]
pub struct Plan {
    pub base: Grid,
    pub third: Grid,
    pub rooms: [Grid; 3],
    pub ex: i32,
    pub ey: i32,
}

fn recursive_corridor(rng: &mut Rng, g: &mut Grid, x: i32, y: i32, heading: Dir, depth: i32) {
    if depth <= 0 {
        return;
    }
    g.set(x, y, CORRIDOR);
    g.setif(x + heading.sx(), y + heading.sz(), 0, CORRIDOR);
    for _ in 0..8 {
        let next = Dir::from2d(rng.range(0, 4));
        if next != heading.opp() && (next != E || !(rng.range(0, 2) == 1)) {
            let (nx, ny) = (x + heading.sx(), y + heading.sz());
            if g.get(nx + next.sx(), ny + next.sz()) == 0 && g.get(nx + next.sx() * 2, ny + next.sz() * 2) == 0 {
                recursive_corridor(rng, g, x + heading.sx() + next.sx(), y + heading.sz() + next.sz(), next, depth - 1);
                break;
            }
        }
    }
    let (cw, ccw) = (heading.cw(), heading.ccw());
    g.setif(x + cw.sx(), y + cw.sz(), 0, ROOM);
    g.setif(x + ccw.sx(), y + ccw.sz(), 0, ROOM);
    g.setif(x + heading.sx() + cw.sx(), y + heading.sz() + cw.sz(), 0, ROOM);
    g.setif(x + heading.sx() + ccw.sx(), y + heading.sz() + ccw.sz(), 0, ROOM);
    g.setif(x + heading.sx() * 2, y + heading.sz() * 2, 0, ROOM);
    g.setif(x + cw.sx() * 2, y + cw.sz() * 2, 0, ROOM);
    g.setif(x + ccw.sx() * 2, y + ccw.sz() * 2, 0, ROOM);
}

fn clean_edges(g: &mut Grid) -> bool {
    let mut touched = false;
    for y in 0..g.h {
        for x in 0..g.w {
            if g.get(x, y) != 0 {
                continue;
            }
            let direct = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter(|(a, b)| is_house(g, x + a, y + b)).count();
            if direct >= 3 {
                g.set(x, y, ROOM);
                touched = true;
            } else if direct == 2 {
                let diagonal = [(1, 1), (-1, 1), (1, -1), (-1, -1)].iter().filter(|(a, b)| is_house(g, x + a, y + b)).count();
                if diagonal <= 1 {
                    g.set(x, y, ROOM);
                    touched = true;
                }
            }
        }
    }
    touched
}

fn identify_rooms(rng: &mut Rng, from: &Grid, rooms: &mut Grid) {
    let mut pos: Vec<(i32, i32)> = Vec::new();
    for y in 0..from.h {
        for x in 0..from.w {
            if from.get(x, y) == ROOM {
                pos.push((x, y));
            }
        }
    }
    // Util.shuffle : de la fin vers le debut.
    for i in (1..pos.len()).rev() {
        pos.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    let mut id = 10;
    for (x, y) in pos {
        if rooms.get(x, y) != 0 {
            continue;
        }
        let (mut x0, mut x1, mut y0, mut y1) = (x, x, y, y);
        let free = |rooms: &Grid, a: i32, b: i32| rooms.get(a, b) == 0 && from.get(a, b) == ROOM;
        let mut ty = R1X1;
        if free(rooms, x + 1, y) && free(rooms, x, y + 1) && free(rooms, x + 1, y + 1) {
            x1 += 1;
            y1 += 1;
            ty = R2X2;
        } else if free(rooms, x - 1, y) && free(rooms, x, y + 1) && free(rooms, x - 1, y + 1) {
            x0 -= 1;
            y1 += 1;
            ty = R2X2;
        } else if free(rooms, x - 1, y) && free(rooms, x, y - 1) && free(rooms, x - 1, y - 1) {
            x0 -= 1;
            y0 -= 1;
            ty = R2X2;
        } else if free(rooms, x + 1, y) {
            x1 += 1;
            ty = R1X2;
        } else if free(rooms, x, y + 1) {
            y1 += 1;
            ty = R1X2;
        } else if free(rooms, x - 1, y) {
            x0 -= 1;
            ty = R1X2;
        } else if free(rooms, x, y - 1) {
            y0 -= 1;
            ty = R1X2;
        }
        let mut dx = if rng.range(0, 2) == 1 { x0 } else { x1 };
        let mut dy = if rng.range(0, 2) == 1 { y0 } else { y1 };
        let mut door = DOOR_FLAG;
        if !from.edges_to(dx, dy, CORRIDOR) {
            dx = if dx == x0 { x1 } else { x0 };
            dy = if dy == y0 { y1 } else { y0 };
            if !from.edges_to(dx, dy, CORRIDOR) {
                dy = if dy == y0 { y1 } else { y0 };
                if !from.edges_to(dx, dy, CORRIDOR) {
                    dx = if dx == x0 { x1 } else { x0 };
                    dy = if dy == y0 { y1 } else { y0 };
                    if !from.edges_to(dx, dy, CORRIDOR) {
                        door = 0;
                        dx = x0;
                        dy = y0;
                    }
                }
            }
        }
        for ry in y0..=y1 {
            for rx in x0..=x1 {
                if (rx, ry) == (dx, dy) {
                    rooms.set(rx, ry, ORIGIN_FLAG | door | ty | id);
                } else {
                    rooms.set(rx, ry, ty | id);
                }
            }
        }
        id += 1;
    }
}

impl Plan {
    fn is_room_id(&self, x: i32, y: i32, floor: usize, id: i32) -> bool {
        (self.rooms[floor].get(x, y) & ID_MASK) == id
    }

    fn room_dir_1x2(&self, x: i32, y: i32, floor: usize, id: i32) -> Option<Dir> {
        HORIZONTAL.into_iter().find(|d| self.is_room_id(x + d.sx(), y + d.sz(), floor, id))
    }

    fn setup_third(&mut self, rng: &mut Rng) {
        let mut potential = Vec::new();
        for y in 0..self.third.h {
            for x in 0..self.third.w {
                let data = self.rooms[1].get(x, y);
                if data & TYPE_MASK == R1X2 && data & DOOR_FLAG == DOOR_FLAG {
                    potential.push((x, y));
                }
            }
        }
        if potential.is_empty() {
            let (w, h) = (self.third.w, self.third.h);
            self.third.rect(0, 0, w, h, BLOCKED);
            return;
        }
        let (rx, ry) = potential[rng.range(0, potential.len() as i32) as usize];
        let data = self.rooms[1].get(rx, ry);
        self.rooms[1].set(rx, ry, data | STAIRS_FLAG);
        let Some(dir) = self.room_dir_1x2(rx, ry, 1, data & ID_MASK) else { return };
        let (ex, ey) = (rx + dir.sx(), ry + dir.sz());
        for y in 0..self.third.h {
            for x in 0..self.third.w {
                if !is_house(&self.base, x, y) {
                    self.third.set(x, y, BLOCKED);
                } else if (x, y) == (rx, ry) {
                    self.third.set(x, y, START);
                } else if (x, y) == (ex, ey) {
                    self.third.set(x, y, START);
                    self.rooms[2].set(x, y, CORRIDOR_FLAG);
                }
            }
        }
        let corridors: Vec<Dir> = HORIZONTAL.into_iter().filter(|d| self.third.get(ex + d.sx(), ey + d.sz()) == 0).collect();
        if corridors.is_empty() {
            let (w, h) = (self.third.w, self.third.h);
            self.third.rect(0, 0, w, h, BLOCKED);
            self.rooms[1].set(rx, ry, data);
        } else {
            let d = corridors[rng.range(0, corridors.len() as i32) as usize];
            recursive_corridor(rng, &mut self.third, ex + d.sx(), ey + d.sz(), d, 4);
            while clean_edges(&mut self.third) {}
        }
    }
}

/// La grille d'un yashiki (MansionGrid).
pub fn grid(rng: &mut Rng) -> Plan {
    let (ex, ey) = (7, 4);
    let mut base = Grid::new(11, 11, BLOCKED);
    base.rect(ex, ey, ex + 1, ey + 1, START);
    base.rect(ex - 1, ey, ex - 1, ey + 1, ROOM);
    base.rect(ex + 2, ey - 2, ex + 3, ey + 3, BLOCKED);
    base.rect(ex + 1, ey - 2, ex + 1, ey - 1, CORRIDOR);
    base.rect(ex + 1, ey + 2, ex + 1, ey + 3, CORRIDOR);
    base.set(ex - 1, ey - 1, CORRIDOR);
    base.set(ex - 1, ey + 2, CORRIDOR);
    base.rect(0, 0, 11, 1, BLOCKED);
    base.rect(0, 9, 11, 11, BLOCKED);
    recursive_corridor(rng, &mut base, ex, ey - 2, W, 6);
    recursive_corridor(rng, &mut base, ex, ey + 3, W, 6);
    recursive_corridor(rng, &mut base, ex - 2, ey - 1, W, 3);
    recursive_corridor(rng, &mut base, ex - 2, ey + 2, W, 3);
    while clean_edges(&mut base) {}
    let mut rooms = [Grid::new(11, 11, BLOCKED), Grid::new(11, 11, BLOCKED), Grid::new(11, 11, BLOCKED)];
    {
        let [r0, r1, _] = &mut rooms;
        identify_rooms(rng, &base, r0);
        identify_rooms(rng, &base, r1);
    }
    rooms[0].rect(ex + 1, ey, ex + 1, ey + 1, CORRIDOR_FLAG);
    rooms[1].rect(ex + 1, ey, ex + 1, ey + 1, CORRIDOR_FLAG);
    let third = Grid::new(base.w, base.h, BLOCKED);
    let mut plan = Plan { base, third, rooms, ex, ey };
    plan.setup_third(rng);
    let third = plan.third.clone();
    identify_rooms(rng, &third, &mut plan.rooms[2]);
    plan
}

// ---------------------------------------------------------------------------------------------------------------
// Les pieces (MansionPiecePlacer).

/// Les sortes de pieces, aux noms des gabarits de Minecraft.
pub mod kind {
    pub const R1A: u8 = 0;
    pub const R1AS: u8 = 1;
    pub const R1B: u8 = 2;
    pub const R2A: u8 = 3;
    pub const R2B: u8 = 4;
    pub const R2C: u8 = 5;
    pub const R2C_STAIRS: u8 = 6;
    pub const R2D: u8 = 7;
    pub const R2D_STAIRS: u8 = 8;
    pub const R2S: u8 = 9;
    pub const R2SE: u8 = 10;
    pub const R4A: u8 = 11;
    pub const R4B: u8 = 12;
    pub const R4S: u8 = 13;
    pub const CARPET_EAST: u8 = 14;
    pub const CARPET_NORTH: u8 = 15;
    pub const CARPET_SOUTH_1: u8 = 16;
    pub const CARPET_SOUTH_2: u8 = 17;
    pub const CARPET_WEST_1: u8 = 18;
    pub const CARPET_WEST_2: u8 = 19;
    pub const CORRIDOR_FLOOR: u8 = 20;
    pub const ENTRANCE: u8 = 21;
    pub const DOOR_1: u8 = 22;
    pub const DOOR_2: u8 = 23;
    pub const WALL_1: u8 = 24;
    pub const WALL_2: u8 = 25;
    pub const ROOF: u8 = 26;
    pub const ROOF_CORNER: u8 = 27;
    pub const ROOF_FRONT: u8 = 28;
    pub const ROOF_INNER_CORNER: u8 = 29;
    pub const SMALL_WALL: u8 = 30;
    pub const SMALL_WALL_CORNER: u8 = 31;
    pub const WALL_CORNER: u8 = 32;
    pub const WALL_FLAT: u8 = 33;
    pub const WALL_WINDOW: u8 = 34;
    /// Combien de dessins a chaque sorte de salle (autant que de gabarits).
    pub const COUNTS: [u8; 14] = [5, 4, 5, 9, 5, 4, 1, 5, 1, 2, 1, 4, 5, 1];
}
use kind::*;

/// La taille (x, y, z) des gabarits de chaque sorte.
pub const SIZES: [[i32; 3]; 35] = [
    [7, 8, 7],
    [7, 8, 7],
    [7, 11, 7],
    [7, 8, 15],
    [7, 8, 15],
    [7, 11, 15],
    [7, 22, 15],
    [7, 11, 15],
    [7, 22, 15],
    [7, 8, 15],
    [7, 11, 15],
    [15, 8, 15],
    [15, 11, 15],
    [15, 11, 15],
    [2, 1, 5],
    [5, 1, 2],
    [8, 8, 3],
    [8, 11, 3],
    [3, 8, 8],
    [3, 11, 8],
    [7, 8, 7],
    [21, 19, 16],
    [1, 8, 8],
    [1, 11, 8],
    [1, 8, 8],
    [1, 11, 8],
    [8, 1, 8],
    [4, 4, 4],
    [4, 4, 8],
    [4, 4, 4],
    [2, 4, 8],
    [2, 4, 2],
    [9, 8, 2],
    [2, 8, 8],
    [2, 8, 8],
];

/// Une piece posee : sa sorte et son numero (de 1 au nombre de dessins), sa place, sa rotation (quarts de tour
/// horaires : NONE, CLOCKWISE_90, CLOCKWISE_180, COUNTERCLOCKWISE_90) et son miroir (0, LEFT_RIGHT 1, FRONT_BACK 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: u8,
    pub n: u8,
    pub pos: [i32; 3],
    pub rot: u8,
    pub mirror: u8,
}

impl Piece {
    pub fn size(&self) -> [i32; 3] {
        SIZES[self.kind as usize]
    }

    /// La case du monde d'une case du gabarit (StructureTemplate.calculateRelativePosition, pivot a l'origine).
    pub fn world(&self, p: [i32; 3]) -> [i32; 3] {
        let t = transform(p, self.mirror, self.rot);
        [self.pos[0] + t[0], self.pos[1] + t[1], self.pos[2] + t[2]]
    }

    /// Sa boite : coin bas, coin haut compris.
    pub fn bb(&self) -> ([i32; 3], [i32; 3]) {
        let (lo, hi) = crate::hinagata::placed_box(self.pos, self.size(), self.mirror, self.rot);
        (lo, [hi[0] - 1, hi[1] - 1, hi[2] - 1])
    }
}

fn rotv(rot: u8, d: Dir) -> [i32; 3] {
    transform(d.v(), 0, rot)
}

fn rel(p: [i32; 3], rot: u8, d: Dir, n: i32) -> [i32; 3] {
    let v = rotv(rot, d);
    [p[0] + v[0] * n, p[1], p[2] + v[2] * n]
}

fn above(p: [i32; 3], n: i32) -> [i32; 3] {
    [p[0], p[1] + n, p[2]]
}

const CW: u8 = 1;
const R180: u8 = 2;
const CCW: u8 = 3;
const LEFT_RIGHT: u8 = 1;
const FRONT_BACK: u8 = 2;

struct Data {
    pos: [i32; 3],
    rot: u8,
    wall: u8,
}

struct Placer<'a> {
    rng: &'a mut Rng,
    sx: i32,
    sy: i32,
    pieces: Vec<Piece>,
}

impl Placer<'_> {
    fn add(&mut self, kind: u8, n: u8, pos: [i32; 3], rot: u8, mirror: u8) {
        self.pieces.push(Piece { kind, n, pos, rot: rot & 3, mirror });
    }

    fn one(&mut self, kind: u8, pos: [i32; 3], rot: u8) {
        self.add(kind, 1, pos, rot, 0);
    }

    /// Le coin d'une case de la grille a cet etage.
    fn cell(&self, origin: [i32; 3], rot: u8, x: i32, y: i32, east: i32) -> [i32; 3] {
        let p = rel(origin, rot, S, 8 + (y - self.sy) * 8);
        rel(p, rot, E, east + (x - self.sx) * 8)
    }

    // Les tirages des salles (FirstFloorRoomCollection, SecondFloorRoomCollection).
    fn r1x1(&mut self, floor: usize) -> (u8, u8) {
        if floor == 0 { (R1A, self.rng.range(0, 5) as u8 + 1) } else { (R1B, self.rng.range(0, 5) as u8 + 1) }
    }
    fn r1x1_secret(&mut self) -> (u8, u8) {
        (R1AS, self.rng.range(0, 4) as u8 + 1)
    }
    fn r1x2_side(&mut self, floor: usize, stairs: bool) -> (u8, u8) {
        if floor == 0 {
            (R2A, self.rng.range(0, 9) as u8 + 1)
        } else if stairs {
            (R2C_STAIRS, 1)
        } else {
            (R2C, self.rng.range(0, 4) as u8 + 1)
        }
    }
    fn r1x2_front(&mut self, floor: usize, stairs: bool) -> (u8, u8) {
        if floor == 0 {
            (R2B, self.rng.range(0, 5) as u8 + 1)
        } else if stairs {
            (R2D_STAIRS, 1)
        } else {
            (R2D, self.rng.range(0, 5) as u8 + 1)
        }
    }
    fn r1x2_secret(&mut self, floor: usize) -> (u8, u8) {
        if floor == 0 { (R2S, self.rng.range(0, 2) as u8 + 1) } else { (R2SE, self.rng.range(0, 1) as u8 + 1) }
    }
    fn r2x2(&mut self, floor: usize) -> (u8, u8) {
        if floor == 0 { (R4A, self.rng.range(0, 4) as u8 + 1) } else { (R4B, self.rng.range(0, 5) as u8 + 1) }
    }

    fn create(&mut self, origin: [i32; 3], rot: u8, m: &Plan) {
        let mut data = Data { pos: origin, rot, wall: WALL_FLAT };
        self.entrance(&mut data);
        let mut second = Data { pos: above(data.pos, 8), rot: data.rot, wall: WALL_WINDOW };
        self.sx = m.ex + 1;
        self.sy = m.ey + 1;
        let (end_x, end_y) = (m.ex + 1, m.ey);
        let (sx, sy) = (self.sx, self.sy);
        self.outer_walls(&mut data, &m.base, S, sx, sy, end_x, end_y);
        self.outer_walls(&mut second, &m.base, S, sx, sy, end_x, end_y);
        let mut third = Data { pos: above(data.pos, 19), rot: data.rot, wall: WALL_WINDOW };
        'found: for y in 0..m.third.h {
            for x in (0..m.third.w).rev() {
                if is_house(&m.third, x, y) {
                    third.pos = rel(third.pos, rot, S, 8 + (y - self.sy) * 8);
                    third.pos = rel(third.pos, rot, E, (x - self.sx) * 8);
                    self.wall_piece(&mut third);
                    self.outer_walls(&mut third, &m.third, S, x, y, x, y);
                    break 'found;
                }
            }
        }
        self.roof(above(origin, 16), rot, &m.base, Some(&m.third));
        self.roof(above(origin, 27), rot, &m.third, None);
        for floor in 0..3usize {
            let fo = above(origin, 8 * floor as i32 + if floor == 2 { 3 } else { 0 });
            let rooms = &m.rooms[floor];
            let g = if floor == 2 { &m.third } else { &m.base };
            let (south, west) = if floor == 0 { (CARPET_SOUTH_1, CARPET_WEST_1) } else { (CARPET_SOUTH_2, CARPET_WEST_2) };
            for y in 0..g.h {
                for x in 0..g.w {
                    if g.get(x, y) != CORRIDOR {
                        continue;
                    }
                    let pos = self.cell(fo, rot, x, y, 0);
                    self.one(CORRIDOR_FLOOR, pos, rot);
                    let linked = |a: i32, b: i32| g.get(a, b) == CORRIDOR || rooms.get(a, b) & CORRIDOR_FLAG == CORRIDOR_FLAG;
                    if linked(x, y - 1) {
                        self.one(CARPET_NORTH, above(rel(pos, rot, E, 1), 1), rot);
                    }
                    if linked(x + 1, y) {
                        self.one(CARPET_EAST, above(rel(rel(pos, rot, S, 1), rot, E, 5), 1), rot);
                    }
                    if linked(x, y + 1) {
                        self.one(south, rel(rel(pos, rot, S, 5), rot, W, 1), rot);
                    }
                    if linked(x - 1, y) {
                        self.one(west, rel(rel(pos, rot, W, 1), rot, N, 1), rot);
                    }
                }
            }
            let (wall, door) = if floor == 0 { (WALL_1, DOOR_1) } else { (WALL_2, DOOR_2) };
            for y in 0..g.h {
                for x in 0..g.w {
                    let mut third_start = floor == 2 && g.get(x, y) == START;
                    if g.get(x, y) != ROOM && !third_start {
                        continue;
                    }
                    let data = rooms.get(x, y);
                    let ty = data & TYPE_MASK;
                    let id = data & ID_MASK;
                    third_start = third_start && data & CORRIDOR_FLAG == CORRIDOR_FLAG;
                    let mut doors = Vec::new();
                    if data & DOOR_FLAG == DOOR_FLAG {
                        for d in HORIZONTAL {
                            if g.get(x + d.sx(), y + d.sz()) == CORRIDOR {
                                doors.push(d);
                            }
                        }
                    }
                    let door_dir = if !doors.is_empty() {
                        Some(doors[self.rng.range(0, doors.len() as i32) as usize])
                    } else if data & ORIGIN_FLAG == ORIGIN_FLAG {
                        Some(Up)
                    } else {
                        None
                    };
                    let room_pos = self.cell(fo, rot, x, y, -1);
                    if is_house(g, x - 1, y) && !m.is_room_id(x - 1, y, floor, id) {
                        self.one(if door_dir == Some(W) { door } else { wall }, room_pos, rot);
                    }
                    if g.get(x + 1, y) == CORRIDOR && !third_start {
                        self.one(if door_dir == Some(E) { door } else { wall }, rel(room_pos, rot, E, 8), rot);
                    }
                    if is_house(g, x, y + 1) && !m.is_room_id(x, y + 1, floor, id) {
                        let pos = rel(rel(room_pos, rot, S, 7), rot, E, 7);
                        self.one(if door_dir == Some(S) { door } else { wall }, pos, rot + CW);
                    }
                    if g.get(x, y - 1) == CORRIDOR && !third_start {
                        let pos = rel(rel(room_pos, rot, N, 1), rot, E, 7);
                        self.one(if door_dir == Some(N) { door } else { wall }, pos, rot + CW);
                    }
                    if ty == R1X1 {
                        self.room_1x1(room_pos, rot, door_dir, floor);
                    } else if ty == R1X2 && door_dir.is_some() {
                        let room_dir = m.room_dir_1x2(x, y, floor, id);
                        let stairs = data & STAIRS_FLAG == STAIRS_FLAG;
                        if let (Some(rd), Some(dd)) = (room_dir, door_dir) {
                            self.room_1x2(room_pos, rot, rd, dd, floor, stairs);
                        }
                    } else if ty == R2X2 && door_dir.is_some() && door_dir != Some(Up) {
                        let dd = door_dir.unwrap();
                        let mut rd = dd.cw();
                        if !m.is_room_id(x + rd.sx(), y + rd.sz(), floor, id) {
                            rd = rd.opp();
                        }
                        self.room_2x2(room_pos, rot, rd, dd, floor);
                    } else if ty == R2X2 && door_dir == Some(Up) {
                        self.add(R4S, 1, rel(room_pos, rot, E, 1), rot, 0);
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn outer_walls(&mut self, data: &mut Data, g: &Grid, mut dir: Dir, sx: i32, sy: i32, end_x: i32, end_y: i32) {
        let (mut gx, mut gy) = (sx, sy);
        let start = dir;
        loop {
            if !is_house(g, gx + dir.sx(), gy + dir.sz()) {
                self.turn(data);
                dir = dir.cw();
                if gx != end_x || gy != end_y || start != dir {
                    self.wall_piece(data);
                }
            } else if is_house(g, gx + dir.sx() + dir.ccw().sx(), gy + dir.sz() + dir.ccw().sz()) {
                self.inner_turn(data);
                gx += dir.sx();
                gy += dir.sz();
                dir = dir.ccw();
            } else {
                gx += dir.sx();
                gy += dir.sz();
                if gx != end_x || gy != end_y || start != dir {
                    self.wall_piece(data);
                }
            }
            if gx == end_x && gy == end_y && start == dir {
                break;
            }
        }
    }

    fn roof(&mut self, origin: [i32; 3], rot: u8, g: &Grid, above_grid: Option<&Grid>) {
        let at = |s: &Self, x: i32, y: i32| s.cell(origin, rot, x, y, 0);
        let up = |x: i32, y: i32| above_grid.is_some_and(|a| is_house(a, x, y));
        for y in 0..g.h {
            for x in 0..g.w {
                let p = at(self, x, y);
                if is_house(g, x, y) && !up(x, y) {
                    self.one(ROOF, above(p, 3), rot);
                    if !is_house(g, x + 1, y) {
                        self.one(ROOF_FRONT, rel(p, rot, E, 6), rot);
                    }
                    if !is_house(g, x - 1, y) {
                        self.one(ROOF_FRONT, rel(rel(p, rot, E, 0), rot, S, 7), rot + R180);
                    }
                    if !is_house(g, x, y - 1) {
                        self.one(ROOF_FRONT, rel(p, rot, W, 1), rot + CCW);
                    }
                    if !is_house(g, x, y + 1) {
                        self.one(ROOF_FRONT, rel(rel(p, rot, E, 6), rot, S, 6), rot + CW);
                    }
                }
            }
        }
        if above_grid.is_some() {
            for y in 0..g.h {
                for x in 0..g.w {
                    let p = at(self, x, y);
                    if !(is_house(g, x, y) && up(x, y)) {
                        continue;
                    }
                    if !is_house(g, x + 1, y) {
                        self.one(SMALL_WALL, rel(p, rot, E, 7), rot);
                    }
                    if !is_house(g, x - 1, y) {
                        self.one(SMALL_WALL, rel(rel(p, rot, W, 1), rot, S, 6), rot + R180);
                    }
                    if !is_house(g, x, y - 1) {
                        self.one(SMALL_WALL, rel(rel(p, rot, W, 0), rot, N, 1), rot + CCW);
                    }
                    if !is_house(g, x, y + 1) {
                        self.one(SMALL_WALL, rel(rel(p, rot, E, 6), rot, S, 7), rot + CW);
                    }
                    if !is_house(g, x + 1, y) {
                        if !is_house(g, x, y - 1) {
                            self.one(SMALL_WALL_CORNER, rel(rel(p, rot, E, 7), rot, N, 2), rot);
                        }
                        if !is_house(g, x, y + 1) {
                            self.one(SMALL_WALL_CORNER, rel(rel(p, rot, E, 8), rot, S, 7), rot + CW);
                        }
                    }
                    if !is_house(g, x - 1, y) {
                        if !is_house(g, x, y - 1) {
                            self.one(SMALL_WALL_CORNER, rel(rel(p, rot, W, 2), rot, N, 1), rot + CCW);
                        }
                        if !is_house(g, x, y + 1) {
                            self.one(SMALL_WALL_CORNER, rel(rel(p, rot, W, 1), rot, S, 8), rot + R180);
                        }
                    }
                }
            }
        }
        for y in 0..g.h {
            for x in 0..g.w {
                let p = at(self, x, y);
                if !(is_house(g, x, y) && !up(x, y)) {
                    continue;
                }
                if !is_house(g, x + 1, y) {
                    let p2 = rel(p, rot, E, 6);
                    if !is_house(g, x, y + 1) {
                        self.one(ROOF_CORNER, rel(p2, rot, S, 6), rot);
                    } else if is_house(g, x + 1, y + 1) {
                        self.one(ROOF_INNER_CORNER, rel(p2, rot, S, 5), rot);
                    }
                    if !is_house(g, x, y - 1) {
                        self.one(ROOF_CORNER, p2, rot + CCW);
                    } else if is_house(g, x + 1, y - 1) {
                        self.one(ROOF_INNER_CORNER, rel(rel(p, rot, E, 9), rot, N, 2), rot + CW);
                    }
                }
                if !is_house(g, x - 1, y) {
                    let p2 = p;
                    if !is_house(g, x, y + 1) {
                        self.one(ROOF_CORNER, rel(p2, rot, S, 6), rot + CW);
                    } else if is_house(g, x - 1, y + 1) {
                        self.one(ROOF_INNER_CORNER, rel(rel(p2, rot, S, 8), rot, W, 3), rot + CCW);
                    }
                    if !is_house(g, x, y - 1) {
                        self.one(ROOF_CORNER, p2, rot + R180);
                    } else if is_house(g, x - 1, y - 1) {
                        self.one(ROOF_INNER_CORNER, rel(p2, rot, S, 1), rot + R180);
                    }
                }
            }
        }
    }

    fn entrance(&mut self, data: &mut Data) {
        self.one(ENTRANCE, rel(data.pos, data.rot, W, 9), data.rot);
        data.pos = rel(data.pos, data.rot, S, 16);
    }

    fn wall_piece(&mut self, data: &mut Data) {
        self.one(data.wall, rel(data.pos, data.rot, E, 7), data.rot);
        data.pos = rel(data.pos, data.rot, S, 8);
    }

    fn turn(&mut self, data: &mut Data) {
        data.pos = rel(data.pos, data.rot, S, -1);
        self.one(WALL_CORNER, data.pos, data.rot);
        data.pos = rel(data.pos, data.rot, S, -7);
        data.pos = rel(data.pos, data.rot, W, -6);
        data.rot = (data.rot + CW) & 3;
    }

    fn inner_turn(&mut self, data: &mut Data) {
        data.pos = rel(data.pos, data.rot, S, 6);
        data.pos = rel(data.pos, data.rot, E, 8);
        data.rot = (data.rot + CCW) & 3;
    }

    fn room_1x1(&mut self, room_pos: [i32; 3], rot: u8, door: Option<Dir>, floor: usize) {
        let mut piece_rot = 0u8;
        let (mut k, mut n) = self.r1x1(floor);
        if door != Some(E) {
            match door {
                Some(N) => piece_rot = CCW,
                Some(W) => piece_rot = R180,
                Some(S) => piece_rot = CW,
                _ => (k, n) = self.r1x1_secret(),
            }
        }
        // getZeroPositionWithTransform((1, 0, 0), NONE, pieceRot, 7, 7).
        let o = match piece_rot {
            CCW => [1, 0, 6],
            CW => [7, 0, 0],
            R180 => [7, 0, 6],
            _ => [1, 0, 0],
        };
        let o = transform(o, 0, rot);
        self.add(k, n, [room_pos[0] + o[0], room_pos[1], room_pos[2] + o[2]], piece_rot + rot, 0);
    }

    fn room_1x2(&mut self, room_pos: [i32; 3], rot: u8, room: Dir, door: Dir, floor: usize, stairs: bool) {
        let p = room_pos;
        match (door, room) {
            (E, S) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(p, rot, E, 1), rot, 0);
            }
            (E, N) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 1), rot, S, 6), rot, LEFT_RIGHT);
            }
            (W, N) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 7), rot, S, 6), rot + R180, 0);
            }
            (W, S) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(p, rot, E, 7), rot, FRONT_BACK);
            }
            (S, E) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(p, rot, E, 1), rot + CW, LEFT_RIGHT);
            }
            (S, W) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(p, rot, E, 7), rot + CW, 0);
            }
            (N, W) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 7), rot, S, 6), rot + CW, FRONT_BACK);
            }
            (N, E) => {
                let (k, n) = self.r1x2_side(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 1), rot, S, 6), rot + CCW, 0);
            }
            (S, N) => {
                let (k, n) = self.r1x2_front(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 1), rot, N, 8), rot, 0);
            }
            (N, S) => {
                let (k, n) = self.r1x2_front(floor, stairs);
                self.add(k, n, rel(rel(p, rot, E, 7), rot, S, 14), rot + R180, 0);
            }
            (W, E) => {
                let (k, n) = self.r1x2_front(floor, stairs);
                self.add(k, n, rel(p, rot, E, 15), rot + CW, 0);
            }
            (E, W) => {
                let (k, n) = self.r1x2_front(floor, stairs);
                self.add(k, n, rel(rel(p, rot, W, 7), rot, S, 6), rot + CCW, 0);
            }
            (Up, E) => {
                let (k, n) = self.r1x2_secret(floor);
                self.add(k, n, rel(p, rot, E, 15), rot + CW, 0);
            }
            (Up, S) => {
                let (k, n) = self.r1x2_secret(floor);
                self.add(k, n, rel(rel(p, rot, E, 1), rot, N, 0), rot, 0);
            }
            _ => {}
        }
    }

    fn room_2x2(&mut self, room_pos: [i32; 3], rot: u8, room: Dir, door: Dir, floor: usize) {
        let (mut east, mut south, mut r, mut mirror) = (0, 0, rot, 0);
        match (door, room) {
            (E, S) => east = -7,
            (E, N) => {
                east = -7;
                south = 6;
                mirror = LEFT_RIGHT;
            }
            (N, E) => {
                east = 1;
                south = 14;
                r = rot + CCW;
            }
            (N, W) => {
                east = 7;
                south = 14;
                r = rot + CCW;
                mirror = LEFT_RIGHT;
            }
            (S, W) => {
                east = 7;
                south = -8;
                r = rot + CW;
            }
            (S, E) => {
                east = 1;
                south = -8;
                r = rot + CW;
                mirror = LEFT_RIGHT;
            }
            (W, N) => {
                east = 15;
                south = 6;
                r = rot + R180;
            }
            (W, S) => {
                east = 15;
                mirror = FRONT_BACK;
            }
            _ => {}
        }
        let pos = rel(rel(room_pos, rot, E, east), rot, S, south);
        let (k, n) = self.r2x2(floor);
        self.add(k, n, pos, r, mirror);
    }
}

/// Les pieces d'un yashiki pose en `origin` avec cette rotation (generateMansion).
pub fn pieces(rng: &mut Rng, origin: [i32; 3], rot: u8) -> (Plan, Vec<Piece>) {
    let plan = grid(rng);
    let mut placer = Placer { rng, sx: 0, sy: 0, pieces: Vec::new() };
    placer.create(origin, rot, &plan);
    let pieces = placer.pieces;
    (plan, pieces)
}

// ---------------------------------------------------------------------------------------------------------------
// Les dessins des pieces, a nous, aux tailles des gabarits.

pub type Cell = Option<(B, u8)>;

fn s(b: B) -> Cell {
    Some((b, 0))
}
fn post() -> Cell {
    s(crate::woods::id(crate::woods::LOG, crate::woods::KEYAKI))
}
fn planks() -> Cell {
    s(crate::woods::id(crate::woods::PLANKS, crate::woods::KEYAKI))
}
fn plaster() -> Cell {
    s(crate::dyes::concrete(crate::dyes::WHITE))
}
fn carpet() -> Cell {
    s(crate::dyes::carpet(crate::dyes::RED))
}
/// La lanterne pendue au plafond.
fn hanging() -> Cell {
    Some((LANTERN, 1))
}
/// Des marches de kawara qui montent vers ce sens (indice de `signal::DIRS4`).
fn tiles(d: u8) -> Cell {
    Some((KAWARA_STAIRS, d))
}

/// Les salles : ce qu'on y trouve. Chaque dessin de Minecraft a le sien (`theme`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Theme {
    /// Zashiki : tatami, tokonoma et sa lanterne.
    Zashiki,
    /// Chashitsu : tatami, irori, tonneaux.
    Tea,
    /// Reserve : tonneaux et coffre.
    Storage,
    /// Jardin d'interieur : mousse, fleurs, lanterne de pierre.
    Garden,
    /// Oratoire : autel vermillon ; un onmyoji y officie (le « Mage »).
    Shrine,
    /// Tresor cache : coffre et or.
    Treasure,
    /// Toiles d'araignee, un coffre dedans.
    Webs,
    /// Armurerie : cibles et mannequins de paille, coffre.
    Armory,
    /// Chambre forte d'obsidienne, coffre.
    Vault,
    /// Chambre : futons, andon.
    Bedroom,
    /// Bibliotheque : rayonnages, pupitre.
    Library,
    /// Salle a manger : longue table basse, coussins.
    Dining,
    /// Dojo : tatami, cibles ; deux sanzoku s'y exercent (les « Warrior »).
    Dojo,
    /// Cuisine : irori, tonneaux, etabli, coffre.
    Kitchen,
    /// Geole : barreaux ; des kesaran captifs (le « Group of Allays »).
    Jail,
    /// Galerie des jizō de pierre.
    Statues,
    /// Salle d'audience : estrade et lanternes ; un sanzoku la garde.
    Audience,
    /// Cabinet des cartes : etablis, pupitre, rayonnages.
    Maps,
    /// L'escalier vers le second etage.
    Stairs,
}

/// Le dessin de chaque gabarit de salle : sorte, numero.
pub fn theme(k: u8, n: u8) -> Theme {
    use Theme::*;
    let pick = |v: &[Theme]| v[(n as usize - 1) % v.len()];
    match k {
        R1A => pick(&[Zashiki, Tea, Storage, Garden, Shrine]),
        R1AS => pick(&[Treasure, Webs, Armory, Vault]),
        R1B => pick(&[Bedroom, Library, Storage, Zashiki, Webs]),
        R2A => pick(&[Dining, Library, Dojo, Kitchen, Jail, Garden, Storage, Statues, Shrine]),
        R2B => pick(&[Audience, Library, Dojo, Dining, Statues]),
        R2C => pick(&[Bedroom, Library, Jail, Maps]),
        R2D => pick(&[Bedroom, Maps, Shrine, Storage, Webs]),
        R2S => pick(&[Treasure, Shrine]),
        R2SE => Webs,
        R4A => pick(&[Audience, Dojo, Garden, Dining]),
        R4B => pick(&[Library, Bedroom, Shrine, Statues, Storage]),
        R4S => Vault,
        _ => Stairs,
    }
}

/// Une case d'une piece (coordonnees du gabarit) ; `None` laisse le monde tel quel.
pub fn draw(p: &Piece, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, sy, sz] = p.size();
    if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) {
        return None;
    }
    match p.kind {
        WALL_FLAT | WALL_WINDOW => {
            if x == 1 {
                return if y == 0 { s(if p.kind == WALL_FLAT { COBBLE } else { KAWARA_SLAB }) } else { None };
            }
            if y == 0 || y == 7 {
                return planks();
            }
            if z == 0 {
                return post();
            }
            if p.kind == WALL_WINDOW && (2..=5).contains(&z) && (2..=4).contains(&y) {
                return s(SHOJI);
            }
            plaster()
        }
        WALL_CORNER => {
            if z == 1 {
                return if y == 0 { s(KAWARA_SLAB) } else { None };
            }
            if x == 8 {
                return if y == 0 { s(COBBLE) } else { None };
            }
            if y == 0 || y == 7 {
                return planks();
            }
            if x == 0 || x == 7 {
                return post();
            }
            plaster()
        }
        WALL_1 | WALL_2 | DOOR_1 | DOOR_2 => {
            if y > 7 {
                return None;
            }
            if y == 0 || y == 7 {
                return planks();
            }
            if z == 7 {
                return post();
            }
            if matches!(p.kind, DOOR_1 | DOOR_2) && (3..=4).contains(&z) && y <= 4 {
                return s(AIR);
            }
            plaster()
        }
        CORRIDOR_FLOOR => match y {
            0 | 7 => planks(),
            6 if (x, z) == (3, 3) => hanging(),
            _ => s(AIR),
        },
        CARPET_NORTH | CARPET_EAST => carpet(),
        CARPET_SOUTH_1 | CARPET_SOUTH_2 => {
            if y > 7 {
                return None;
            }
            if z < 2 {
                return if y == 1 && (2..=6).contains(&x) { carpet() } else { None };
            }
            if x == 0 {
                return post();
            }
            match y {
                0 | 7 => planks(),
                1 if (2..=6).contains(&x) => carpet(),
                _ => s(AIR),
            }
        }
        CARPET_WEST_1 | CARPET_WEST_2 => {
            if y > 7 {
                return None;
            }
            if x > 0 {
                return if y == 1 && (2..=6).contains(&z) { carpet() } else { None };
            }
            if z == 0 {
                return post();
            }
            match y {
                0 | 7 => planks(),
                1 if (2..=6).contains(&z) => carpet(),
                _ => s(AIR),
            }
        }
        ROOF => s(BRICK),
        ROOF_FRONT => {
            if x == 0 || y == 3 {
                return None;
            }
            let edge = 3 - y;
            if x == edge {
                tiles(1)
            } else if x < edge {
                s(BRICK)
            } else {
                None
            }
        }
        ROOF_CORNER => {
            if x == 0 || z == 0 || y == 3 {
                return None;
            }
            let (d, edge) = (x.max(z), 3 - y);
            if d == edge {
                tiles(if x >= z { 1 } else { 3 })
            } else if d < edge {
                s(BRICK)
            } else {
                None
            }
        }
        ROOF_INNER_CORNER => None,
        SMALL_WALL => {
            if x == 1 {
                return None;
            }
            if z == 0 {
                return post();
            }
            if y == 3 { planks() } else { plaster() }
        }
        SMALL_WALL_CORNER => {
            if x == 0 && z == 0 { post() } else { None }
        }
        ENTRANCE => entrance(x, y, z),
        _ => room(p, x, y, z, r),
    }
}

/// Le genkan, l'entree a deux hauteurs : un grand vestibule de keyaki au pilier central, une galerie au premier
/// etage devant les couloirs du nord et du sud, la grande porte a l'est sous son auvent de kawara.
fn entrance(x: i32, y: i32, z: i32) -> Cell {
    // Le perron, devant la porte.
    if x >= 17 {
        if !(3..=12).contains(&z) {
            return None;
        }
        return match y {
            0 => s(COBBLE),
            1..=5 if x == 20 && (z == 3 || z == 12) => post(),
            5 if x == 19 && (z == 5 || z == 10) => hanging(),
            6 => s(KAWARA_SLAB),
            1..=5 => s(AIR),
            _ => None,
        };
    }
    if y == 0 {
        return planks();
    }
    if y == 18 {
        return planks();
    }
    // Le pilier du milieu, au croisement des cases.
    if (x, z) == (8, 7) {
        return post();
    }
    let wall_w = x == 0;
    let wall_e = x == 16;
    let wall_s = z == 15;
    if wall_w || wall_e || wall_s {
        let corner = (wall_w || wall_e) && (z == 0 || z == 15) || (wall_s && (x == 0 || x == 8 || x == 16));
        if corner || (wall_w && z == 7 && y <= 7) {
            return post();
        }
        if y == 7 || y == 8 {
            return planks();
        }
        if wall_e && (6..=9).contains(&z) && y <= 5 {
            return s(AIR);
        }
        if wall_e && ((2..=4).contains(&z) || (11..=13).contains(&z)) && (10..=13).contains(&y) {
            return s(SHOJI);
        }
        if wall_s && (9..=15).contains(&x) && ((1..=6).contains(&y) || (9..=14).contains(&y)) {
            return s(AIR);
        }
        return plaster();
    }
    // Les galeries du premier etage, devant les couloirs du nord et du sud, et leurs barreaux.
    if (9..=15).contains(&x) && (z <= 1 || z >= 13) {
        if y == 8 {
            return planks();
        }
        if y == 9 && (z == 1 || z == 13) {
            return s(IRON_BARS);
        }
    }
    match (x, y, z) {
        (1, 1, 1) | (1, 1, 14) | (15, 1, 1) | (15, 1, 14) => s(LANTERN),
        (4, 17, 4) | (4, 17, 11) | (12, 17, 4) | (12, 17, 11) => hanging(),
        _ => s(AIR),
    }
}

/// Une case d'une salle. Le sol, le plafond a sept cases (l'escalier : le palier a onze, le plafond a dix-huit) ;
/// au-dessus, le comble reste ; les lignes des cases au milieu d'une grande salle restent ouvertes, un poteau a leur
/// croisement. Le mobilier laisse libre le milieu de chaque cote, ou sont les portes.
fn room(p: &Piece, x: i32, y: i32, z: i32, r: u32) -> Cell {
    use Theme::*;
    let [sx, sy, sz] = p.size();
    let t = theme(p.kind, p.n);
    let top = if sy == 22 { 18 } else { 7 };
    if y > top {
        return None;
    }
    let floor = match t {
        Zashiki | Tea | Bedroom | Dojo => s(TATAMI),
        Vault => s(OBSIDIAN),
        _ => planks(),
    };
    if t == Stairs {
        // Une volee droite de x = 2 a 4, de z = 2 (une marche) a z = 12 (le palier, a onze).
        let flight = (2..=4).contains(&x) && (2..=12).contains(&z);
        if y == 0 {
            return floor;
        }
        if y == top {
            return planks();
        }
        if flight && y == z - 1 {
            return Some((PLANK_STAIRS, 2));
        }
        if flight && y < z - 1 {
            return planks();
        }
        if y == 11 {
            return if flight { s(AIR) } else { planks() };
        }
        if y == 7 && !flight {
            return planks();
        }
        if (y == 8 || y == 9 || y == 10) && !flight {
            return None;
        }
        return match (x, y, z) {
            (0, 12, 0) | (6, 12, 14) | (0, 1, 14) => s(LANTERN),
            _ => s(AIR),
        };
    }
    if y == 0 {
        return floor;
    }
    if y == top {
        return planks();
    }
    // Les lignes de cases au milieu des grandes salles.
    let (lx, lz) = (x % 8 == 7, z % 8 == 7);
    if lx && lz {
        return post();
    }
    // Le milieu des cotes, ou sont les portes, reste libre.
    let band = |a: i32| (2..=4).contains(&(a % 8));
    let door_x = (x == 0 || x == sx - 1) && band(z);
    let door_z = (z == 0 || z == sz - 1) && band(x);
    let near_door = door_x || door_z || lx || lz;
    let wall = x == 0 || x == sx - 1 || z == 0 || z == sz - 1;
    let corner = (x == 0 || x == sx - 1) && (z == 0 || z == sz - 1);
    let (cx, cz) = (sx / 2, sz / 2);
    let h = hash(x, y, z, r);
    let air = s(AIR);
    let chest = Some((CHEST, crate::structures::LOOT_MANSION));
    let lantern = s(LANTERN);
    let barrel = Some((crate::blocks::TARU, 2));
    let along_far = x == 0 && !near_door;
    match t {
        Zashiki => match (x, y, z) {
            (0, 1, 3) => planks(),
            (0, 2, 3) => lantern,
            (_, 1, _) if corner => lantern,
            _ => air,
        },
        Tea => match (x, y, z) {
            _ if (x, y, z) == (cx, 1, cz) => s(IRORI),
            (_, 1, _) if corner && (x + z) % 2 == 0 => barrel,
            (_, 1, _) if corner => lantern,
            _ => air,
        },
        Storage => {
            if (x, y, z) == (1, 1, sz - 2) || (sz > 8 && (x, y, z) == (sx - 2, 1, 1)) {
                return chest;
            }
            if wall && !near_door && y <= 2 && h % 3 != 0 {
                return barrel;
            }
            air
        }
        Garden => {
            if y == 1 && !wall && !lx && !lz && (x + z) % 3 == 0 {
                return s(FLOWER);
            }
            match (x, y, z) {
                _ if (x, y, z) == (cx, 1, cz) => s(STONE),
                _ if (x, y, z) == (cx, 2, cz) => lantern,
                _ => air,
            }
        }
        Shrine => match (x, y, z) {
            (0, 1, 2..=4) => s(VERMILION),
            (0, 2, 2) | (0, 2, 4) => lantern,
            (0, 2, 3) => planks(),
            _ => air,
        },
        Treasure => match (x, y, z) {
            _ if (x, y, z) == (cx, 1, cz) => chest,
            (_, 1, _) if corner => s(GOLD_BLOCK),
            _ if (x, y, z) == (cx, 1, cz + 1) => lantern,
            _ => air,
        },
        Webs => {
            if (x, y, z) == (sx - 2, 1, sz - 2) {
                return chest;
            }
            if !near_door && y <= 5 && h % 3 == 0 {
                return s(COBWEB);
            }
            air
        }
        Armory => match (x, y, z) {
            (0, 1, 1) | (0, 1, 5) => s(WARA),
            (0, 2, 1) | (0, 2, 5) => s(TARGET),
            _ if (x, y, z) == (sx - 2, 1, sz - 2) => chest,
            _ => air,
        },
        Vault => match (x, y, z) {
            _ if (x, y, z) == (cx, 1, cz) => chest,
            _ if (x, y, z) == (cx + 2, 1, cz) || (x, y, z) == (cx - 2, 1, cz) => s(GOLD_BLOCK),
            (_, 1, _) if corner => lantern,
            _ => air,
        },
        Bedroom => {
            // Des futons le long du mur du fond, tete au mur.
            if x == 1 && y == 1 && z % 3 == 1 && !door_x && z < sz - 1 {
                return Some((BED, bed_meta(1, true)));
            }
            if x == 2 && y == 1 && z % 3 == 1 && z < sz - 1 {
                return Some((BED, bed_meta(1, false)));
            }
            if (x, y, z) == (sx - 2, 1, sz - 2) {
                return lantern;
            }
            air
        }
        Library => {
            if (x, y, z) == (cx, 1, cz) {
                return s(KENDAI);
            }
            if (along_far || ((z == 0 || z == sz - 1) && !near_door)) && y <= 3 && !lx {
                return s(BOOKSHELF);
            }
            if (x, y, z) == (sx - 2, 1, 1) && sz > 8 {
                return chest;
            }
            air
        }
        Dining => {
            let table = x == cx && (2..=sz - 3).contains(&z) && !lz;
            if table && y == 1 {
                return s(PLANK_SLAB);
            }
            if (x == cx - 1 || x == cx + 1) && (2..=sz - 3).contains(&z) && !lz && y == 1 && z % 2 == 0 {
                return carpet();
            }
            if corner && y == 1 {
                return lantern;
            }
            air
        }
        Dojo => match (x, y, z) {
            (0, 1, _) if !near_door && z % 3 == 1 => s(WARA),
            (0, 2, _) if !near_door && z % 3 == 1 => s(TARGET),
            (_, 1, _) if corner && x > 0 => lantern,
            _ => air,
        },
        Kitchen => {
            if (x, y, z) == (cx, 1, 3) {
                return s(IRORI);
            }
            if (x, y, z) == (0, 1, 1) {
                return s(CRAFT);
            }
            if (x, y, z) == (sx - 2, 1, sz - 2) {
                return chest;
            }
            if along_far && y <= 2 && z > 1 {
                return barrel;
            }
            air
        }
        Jail => {
            // Les barreaux en travers, a deux cases du mur du fond ; les captifs derriere.
            if x == 2 && (1..=3).contains(&y) && !lz {
                return s(IRON_BARS);
            }
            if (x, y, z) == (sx - 2, 1, sz - 2) {
                return lantern;
            }
            air
        }
        Statues => {
            // Des jizō de pierre, deux cases de haut, le long des murs.
            if (x == 1 || x == sx - 2) && z % 4 == 2 && !lz && !near_door {
                return match y {
                    1 => s(STONE),
                    2 => s(COBBLE),
                    3 => s(KAWARA_SLAB),
                    _ => air,
                };
            }
            if (x, y, z) == (cx, 1, cz) {
                return lantern;
            }
            air
        }
        Audience => {
            // L'estrade au fond, son paravent vermillon, deux lanternes.
            if z <= 1 && !lx && x > 0 && x < sx - 1 && y == 1 {
                return planks();
            }
            if z == 0 && x > 0 && x < sx - 1 && !lx && (2..=3).contains(&y) {
                return s(VERMILION);
            }
            if (x == 1 || x == sx - 2) && z == 2 && y == 1 {
                return lantern;
            }
            air
        }
        Maps => match (x, y, z) {
            (0, 1, 1) | (0, 1, 5) => s(CRAFT),
            _ if (x, y, z) == (cx, 1, cz) => s(KENDAI),
            (0, 1..=2, 6..) if !near_door => s(BOOKSHELF),
            _ if (x, y, z) == (sx - 2, 1, sz - 2) => chest,
            _ => air,
        },
        Stairs => air,
    }
}

/// Les habitants d'une salle, en coordonnees du gabarit : les onmyoji (les « Mage »), les sanzoku (les « Warrior »),
/// les kesaran captifs (une a trois, le « Group of Allays »).
pub fn dwellers(p: &Piece, r: u32) -> Vec<([i32; 3], crate::mobs::Espece)> {
    use Theme::*;
    let [sx, _, sz] = p.size();
    if p.kind > R4S {
        return Vec::new();
    }
    match theme(p.kind, p.n) {
        Shrine => vec![([2, 1, 3], crate::mobs::ONMYOJI)],
        Dojo => vec![([3, 1, 3], crate::mobs::SANZOKU), ([3, 1, sz - 4], crate::mobs::SANZOKU)],
        Audience => vec![([sx / 2, 1, 3], crate::mobs::SANZOKU)],
        Jail => (0..1 + r % 3).map(|i| ([1, 1, 1 + 2 * i as i32], crate::mobs::KESARAN)).collect(),
        _ => Vec::new(),
    }
}

// ---------------------------------------------------------------------------------------------------------------
// Le yashiki dresse : ses cases par chunk, ses fondations, ses gens.

/// Un yashiki dresse.
pub struct Mansion {
    pub plan: Plan,
    pub pieces: Vec<Piece>,
    /// Ce que le dessin pose, par chunk, dans l'ordre des pieces (les dernieres l'emportent).
    pub cells: HashMap<(i32, i32), Vec<([i32; 3], (B, u8))>>,
    /// Les colonnes sous les pieces du rez-de-chaussee, par chunk (afterPlace : la pierre jusqu'au sol).
    pub foot: HashMap<(i32, i32), Vec<(i32, i32)>>,
    /// Le bas de la maison.
    pub floor: i32,
    /// Ses gens, en cases du monde.
    pub dwellers: Vec<([i32; 3], crate::mobs::Espece)>,
    pub lo: [i32; 3],
    pub hi: [i32; 3],
}

fn make(seed: u32, origin: [i32; 3], rot: u8) -> Mansion {
    let mut rng = Rng::new(seed as u64 | 0x5941_4b41 << 32);
    let (plan, pieces) = pieces(&mut rng, origin, rot);
    let mut at: HashMap<[i32; 3], (B, u8)> = HashMap::new();
    let mut order: Vec<[i32; 3]> = Vec::new();
    let mut folk = Vec::new();
    let (mut lo, mut hi) = (origin, origin);
    for (i, p) in pieces.iter().enumerate() {
        let r = hash(i as i32, p.kind as i32, p.n as i32, seed);
        let [sx, sy, sz] = p.size();
        let (a, b) = p.bb();
        for k in 0..3 {
            lo[k] = lo[k].min(a[k]);
            hi[k] = hi[k].max(b[k]);
        }
        for x in 0..sx {
            for y in 0..sy {
                for z in 0..sz {
                    let Some((blk, m)) = draw(p, x, y, z, r) else { continue };
                    // Les coffres gardent leur table de butin ; le reste tourne avec la piece.
                    let m = if blk == CHEST { m } else { crate::hinagata::turn_meta(blk, m, p.mirror, p.rot) };
                    let w = p.world([x, y, z]);
                    if at.insert(w, (blk, m)).is_none() {
                        order.push(w);
                    }
                }
            }
        }
        for (d, kind) in dwellers(p, r) {
            folk.push((p.world(d), kind));
        }
    }
    let floor = lo[1];
    let mut cells: HashMap<(i32, i32), Vec<([i32; 3], (B, u8))>> = HashMap::new();
    for w in order {
        cells.entry((w[0].div_euclid(16), w[2].div_euclid(16))).or_default().push((w, at[&w]));
    }
    let mut foot: HashMap<(i32, i32), Vec<(i32, i32)>> = HashMap::new();
    let mut seen = std::collections::HashSet::new();
    for p in &pieces {
        let (a, b) = p.bb();
        if a[1] > floor || b[1] < floor {
            continue;
        }
        for x in a[0]..=b[0] {
            for z in a[2]..=b[2] {
                if seen.insert((x, z)) {
                    foot.entry((x.div_euclid(16), z.div_euclid(16))).or_default().push((x, z));
                }
            }
        }
    }
    Mansion { plan, pieces, cells, foot, floor, dwellers: folk, lo, hi }
}

thread_local! {
    static MANSIONS: std::cell::RefCell<HashMap<(u32, [i32; 3], u8), Rc<Mansion>>> = std::cell::RefCell::new(HashMap::new());
}

/// Le yashiki de cette graine pose en `origin` avec cette rotation (garde en memoire).
pub fn mansion(seed: u32, origin: [i32; 3], rot: u8) -> Rc<Mansion> {
    let key = (seed, origin, rot);
    if let Some(m) = MANSIONS.with(|m| m.borrow().get(&key).cloned()) {
        return m;
    }
    let m = Rc::new(make(seed, origin, rot));
    MANSIONS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 16 {
            c.clear();
        }
        c.insert(key, m.clone());
    });
    m
}

impl Mansion {
    /// Le bloc que le dessin pose en `p`, s'il en pose un.
    pub fn block(&self, p: [i32; 3]) -> Option<(B, u8)> {
        self.cells.get(&(p[0].div_euclid(16), p[2].div_euclid(16)))?.iter().find(|(q, _)| *q == p).map(|(_, c)| *c)
    }
}

/// Pose dans le chunk (cx, cz) ce qui y tombe du yashiki, puis ses fondations : sous les pieces du rez-de-chaussee, de
/// la pierre jusqu'au premier bloc plein (afterPlace).
pub fn build_from(c: &mut Chunk, m: &Mansion, cx: i32, cz: i32) {
    if let Some(cells) = m.cells.get(&(cx, cz)) {
        for (p, (b, meta)) in cells {
            if !(1..H as i32 - 1).contains(&p[1]) {
                continue;
            }
            let i = crate::chunk::idx(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize);
            c.b[i] = *b;
            c.m[i] = *meta;
        }
    }
    if let Some(cols) = m.foot.get(&(cx, cz)) {
        for (x, z) in cols {
            let (lx, lz) = (x.rem_euclid(16) as usize, z.rem_euclid(16) as usize);
            let mut y = m.floor - 1;
            while y > 0 && (y as usize) < H {
                let i = crate::chunk::idx(lx, y as usize, lz);
                if !matches!(c.b[i], AIR | WATER | LAVA) {
                    break;
                }
                c.b[i] = COBBLE;
                c.m[i] = 0;
                y -= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G91 : le yashiki de la generation 4 est le manoir de Minecraft : une entree, des salles d'une, deux ou quatre
    /// cases qui ne se chevauchent pas, l'escalier d'un troisieme etage une fois sur deux ou plus, ses murs, ses
    /// toits, ses coffres et ses gens, sur six chunks au plus autour de son depart, ses fondations sous le rez-de-chaussee.
    #[test]
    fn the_mansion_is_minecraft_s() {
        let (mut thirds, mut themes, mut folk) = (0, std::collections::HashSet::new(), 0);
        for seed in 0..40u32 {
            let rot = (seed % 4) as u8;
            let m = make(seed, [7, 140, 7], rot);
            let count = |k: u8| m.pieces.iter().filter(|p| p.kind == k).count();
            assert_eq!(count(ENTRANCE), 1);
            assert!(count(ROOF) + count(ROOF_FRONT) >= 4, "les toits");
            assert!(count(WALL_FLAT) + count(WALL_CORNER) >= 6, "les murs du rez-de-chaussee");
            assert!(count(WALL_WINDOW) >= 6, "les murs de l'etage");
            assert!(count(CORRIDOR_FLOOR) >= 6, "les couloirs");
            let rooms: Vec<&Piece> = m.pieces.iter().filter(|p| p.kind <= R4S).collect();
            assert!(rooms.len() >= 8, "{} salles", rooms.len());
            for (i, a) in rooms.iter().enumerate() {
                assert!(a.n >= 1 && a.n <= COUNTS[a.kind as usize]);
                themes.insert(theme(a.kind, a.n));
                for b in rooms[i + 1..].iter().filter(|b| b.pos[1] == a.pos[1]) {
                    let ((a0, a1), (b0, b1)) = (a.bb(), b.bb());
                    let apart = (0..3).any(|k| a1[k] < b0[k] || b1[k] < a0[k]);
                    assert!(apart, "{a:?} et {b:?}");
                }
            }
            let stairs = count(R2C_STAIRS) + count(R2D_STAIRS);
            assert!(stairs <= 1);
            thirds += stairs;
            assert!(m.cells.values().flatten().any(|(_, c)| c.0 == CHEST), "des coffres");
            folk += m.dwellers.len();
            assert_eq!(m.floor, 140);
            assert!(m.lo[0] >= -6 * 16 && m.hi[0] < 7 * 16 && m.lo[2] >= -6 * 16 && m.hi[2] < 7 * 16, "{:?} {:?}", m.lo, m.hi);
            // Le dessus du rez-de-chaussee est pris dans le dessin ; le pied de chaque piece du bas a sa fondation.
            let e = m.pieces.iter().find(|p| p.kind == ENTRANCE).unwrap();
            let door = e.world([16, 2, 7]);
            assert_eq!(m.block(door).map(|c| c.0), Some(AIR), "la porte");
            let under = e.world([8, 0, 3]);
            assert!(m.foot.values().flatten().any(|c| *c == (under[0], under[2])), "les fondations");
        }
        assert!(thirds >= 10, "{thirds} troisiemes etages");
        assert!(themes.len() >= 15, "{themes:?}");
        assert!(folk >= 40, "{folk} habitants");
    }
}

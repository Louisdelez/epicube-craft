//! G87 : le Ryūgū-jō de la generation 4, salle par salle comme le monument de Minecraft (OceanMonumentStructure,
//! OceanMonumentPieces).
//!
//! Le palais tient dans une boite de 58 sur 23 sur 58, son coin a 29 blocs a l'ouest et au nord du chunk de depart,
//! son plancher 24 blocs sous la mer, tourne dans l'un des quatre sens. Sous le grand toit, une grille de salles de
//! huit sur quatre sur huit : cinq sur quatre aux deux premiers etages, trois sur deux au troisieme. Chaque salle
//! s'ouvre vers ses voisines ; puis, dans le desordre, chacune tente cinq fois de fermer deux de ses passages, sans
//! jamais couper une salle de l'entree. La salle du tresor (deux sur deux sur deux, huit blocs d'or dans la pierre
//! sombre) prend une place tiree au troisieme rang ; les autres salles se groupent en salles doubles (en largeur et
//! en hauteur, en profondeur et en hauteur, en profondeur, en largeur, en hauteur), en salles du haut fermees, ou
//! restent simples (trois dessins). Deux ailes (deux dessins, une o-shachihoko chacune), le pavillon du toit (la
//! troisieme), les arches et le mur de l'entree, les murs en gradins, et seize piliers qui descendent jusqu'au fond.
//! Pierre de Ryūgū, ses briques, pierre sombre, lanternes de Ryūgū, kaimen gorges d'eau ; l'eau partout ailleurs,
//! et le fond creuse en gradins autour.
use crate::blocks::{B, AIR, GOLD_BLOCK, ICE, LAVA, WATER, AMAMO};
use crate::chunk::{Chunk, H};
use crate::toride::Bb;
use crate::util::{hash, Rng};
use std::collections::HashMap;
use std::rc::Rc;

/// Les six sens de Minecraft (Direction.get3DDataValue).
const DOWN: usize = 0;
const UP: usize = 1;
const NORTH: usize = 2;
const SOUTH: usize = 3;
const WEST: usize = 4;
const EAST: usize = 5;
/// Le pas de chaque sens dans la grille des salles.
const STEP: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];
const OPPOSITE: [usize; 6] = [UP, DOWN, SOUTH, NORTH, EAST, WEST];

/// Les matieres du palais.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Stuff {
    Gray,
    Light,
    Black,
    Lamp,
    Gold,
    Sponge,
}
const BASE_GRAY: Stuff = Stuff::Gray;
const BASE_LIGHT: Stuff = Stuff::Light;
const BASE_BLACK: Stuff = Stuff::Black;
const DOT_DECO_DATA: Stuff = Stuff::Light;
const LAMP_BLOCK: Stuff = Stuff::Lamp;
const GOLD: Stuff = Stuff::Gold;
const SPONGE: Stuff = Stuff::Sponge;

impl Stuff {
    fn block(self) -> B {
        use crate::ishi::{block, RYUGU, RYUGU_BRIQUES, RYUGU_SOMBRE};
        match self {
            Stuff::Gray => block(RYUGU),
            Stuff::Light => block(RYUGU_BRIQUES),
            Stuff::Black => block(RYUGU_SOMBRE),
            Stuff::Lamp => crate::ryugu::TORO,
            Stuff::Gold => GOLD_BLOCK,
            Stuff::Sponge => crate::kaimen::NURE,
        }
    }
}

/// Une salle de la grille (RoomDefinition) : son rang (y * 25 + z * 5 + x ; 1001 et 1002 les ailes, 1003 le toit),
/// ses voisines, ses passages ouverts.
#[derive(Clone, Debug)]
struct Room {
    index: usize,
    conn: [Option<usize>; 6],
    open: [bool; 6],
    claimed: bool,
    source: bool,
    scan: i32,
}

impl Room {
    fn new(index: usize) -> Room {
        Room { index, conn: [None; 6], open: [false; 6], claimed: false, source: false, scan: 0 }
    }

    fn openings(&self) -> usize {
        self.open.iter().filter(|o| **o).count()
    }
}

/// Relie deux salles dans les deux sens.
fn link(rooms: &mut [Room], a: usize, d: usize, b: usize) {
    rooms[a].conn[d] = Some(b);
    rooms[b].conn[OPPOSITE[d]] = Some(a);
}

/// La salle remonte-t-elle a l'entree par ses passages ouverts (findSource) ?
fn find_source(rooms: &mut [Room], i: usize, scan: i32) -> bool {
    if rooms[i].source {
        return true;
    }
    rooms[i].scan = scan;
    for d in 0..6 {
        if let Some(n) = rooms[i].conn[d] {
            if rooms[i].open[d] && rooms[n].scan != scan && find_source(rooms, n, scan) {
                return true;
            }
        }
    }
    false
}

/// Les pieces du palais.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Building,
    Entry,
    Core,
    DoubleX,
    DoubleXY,
    DoubleY,
    DoubleYZ,
    DoubleZ,
    Simple,
    SimpleTop,
    Wing,
    Penthouse,
}

/// Une piece : sa boite, son sens (celui du palais), sa salle de la grille et son dessin.
#[derive(Clone, Copy, Debug)]
pub struct Piece {
    pub kind: Kind,
    pub bb: Bb,
    pub dir: u8,
    room: usize,
    design: i32,
}

impl Piece {
    /// La case du monde d'une case de la piece.
    pub fn world(&self, x: i32, y: i32, z: i32) -> [i32; 3] {
        use crate::toride::{EAST, NORTH, WEST};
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

/// La boite d'une salle de la grille, au repere du palais (OceanMonumentPiece.makeBoundingBox).
fn room_box(dir: u8, index: usize, w: i32, h: i32, d: i32) -> Bb {
    use crate::toride::{EAST, NORTH, SOUTH, WEST};
    let (rx, rz, ry) = ((index % 5) as i32, (index / 5 % 5) as i32, (index / 25) as i32);
    let (sx, sz) = if dir == NORTH || dir == SOUTH { (w * 8, d * 8) } else { (d * 8, w * 8) };
    let (mx, mz) = match dir {
        NORTH => (rx * 8, -(rz + d) * 8 + 1),
        SOUTH => (rx * 8, rz * 8),
        WEST => (-(rz + d) * 8 + 1, rx * 8),
        EAST => (rz * 8, rx * 8),
        _ => unreachable!(),
    };
    Bb { x0: mx, y0: ry * 4, z0: mz, x1: mx + sx - 1, y1: ry * 4 + h * 4 - 1, z1: mz + sz - 1 }
}

/// Un palais : ses pieces (le batiment d'abord), ses salles, ses cases rangees par chunk, ses o-shachihoko.
pub struct Monument {
    pub pieces: Vec<Piece>,
    rooms: Vec<Room>,
    cells: HashMap<(i32, i32), Vec<([i32; 3], Cell)>>,
    pub elders: Vec<[i32; 3]>,
}

/// Une case du dessin : son bloc, et comment le poser.
#[derive(Clone, Copy, Debug)]
struct Cell {
    b: B,
    how: How,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum How {
    /// Partout.
    Put,
    /// L'eau (ou l'air au-dessus de la mer) jetee sur le terrain : la glace et l'eau restent (FILL_KEEP).
    Fill,
    /// Une pile, jusqu'au premier bloc qui ne soit ni air, ni eau, ni lave, ni amamo (fillColumnDown).
    Down,
}

/// Le plan du palais (MonumentBuilding) : la grille des salles, ses passages, et les pieces qui les remplissent.
fn plan(rng: &mut Rng, west: i32, y0: i32, north: i32, dir: u8) -> (Vec<Piece>, Vec<Room>) {
    let building = Piece { kind: Kind::Building, bb: Bb { x0: west, y0, z0: north, x1: west + 57, y1: y0 + 22, z1: north + 57 }, dir, room: usize::MAX, design: 0 };
    let idx = |x: i32, y: i32, z: i32| (y * 25 + z * 5 + x) as usize;
    // La grille (generateRoomGraph).
    let mut rooms: Vec<Room> = Vec::new();
    let mut grid: [Option<usize>; 75] = [None; 75];
    for (y, xs, zs) in [(0, 0..5, 0..4), (1, 0..5, 0..4), (2, 1..4, 0..2)] {
        for x in xs {
            for z in zs.clone() {
                grid[idx(x, y, z)] = Some(rooms.len());
                rooms.push(Room::new(idx(x, y, z)));
            }
        }
    }
    let source = grid[idx(2, 0, 0)].unwrap();
    for x in 0..5 {
        for z in 0..5 {
            for y in 0..3 {
                let Some(a) = grid[idx(x, y, z)] else { continue };
                for d in 0..6 {
                    let (nx, ny, nz) = (x + STEP[d][0], y + STEP[d][1], z + STEP[d][2]);
                    if !(0..5).contains(&nx) || !(0..5).contains(&nz) || !(0..3).contains(&ny) {
                        continue;
                    }
                    let Some(b) = grid[idx(nx, ny, nz)] else { continue };
                    // Le nord de la grille est vers les z croissants.
                    link(&mut rooms, a, if nz == z { d } else { OPPOSITE[d] }, b);
                }
            }
        }
    }
    let grid_count = rooms.len();
    let (roof, left, right) = (rooms.len(), rooms.len() + 1, rooms.len() + 2);
    rooms.push(Room::new(1003));
    rooms.push(Room::new(1001));
    rooms.push(Room::new(1002));
    link(&mut rooms, grid[idx(2, 2, 0)].unwrap(), UP, roof);
    link(&mut rooms, grid[idx(0, 1, 0)].unwrap(), SOUTH, left);
    link(&mut rooms, grid[idx(4, 1, 0)].unwrap(), SOUTH, right);
    for r in [roof, left, right] {
        rooms[r].claimed = true;
    }
    rooms[source].source = true;
    let core = grid[idx(rng.range(0, 4), 0, 2)].unwrap();
    let c = |rooms: &[Room], a: usize, d: usize| rooms[a].conn[d].unwrap();
    let (ce, cn, cu) = (c(&rooms, core, EAST), c(&rooms, core, NORTH), c(&rooms, core, UP));
    let cen = c(&rooms, ce, NORTH);
    let claim = [core, ce, cn, cen, cu, c(&rooms, ce, UP), c(&rooms, cn, UP), c(&rooms, cen, UP)];
    for r in claim {
        rooms[r].claimed = true;
    }
    for r in rooms.iter_mut().take(grid_count) {
        r.open = r.conn.map(|c| c.is_some());
    }
    rooms[roof].open = rooms[roof].conn.map(|c| c.is_some());
    // Dans le desordre, chaque salle tente cinq fois de fermer deux passages, sans couper personne de l'entree.
    let mut order: Vec<usize> = (0..grid_count).collect();
    for i in (2..=order.len()).rev() {
        let j = rng.range(0, i as i32) as usize;
        order.swap(i - 1, j);
    }
    let mut scan = 1;
    for &r in &order {
        let (mut closed, mut tries) = (0, 0);
        while closed < 2 && tries < 5 {
            tries += 1;
            let f = rng.range(0, 6) as usize;
            if rooms[r].open[f] {
                let n = rooms[r].conn[f].unwrap();
                rooms[r].open[f] = false;
                rooms[n].open[OPPOSITE[f]] = false;
                let ok = find_source(&mut rooms, r, scan) && find_source(&mut rooms, n, scan + 1);
                scan += 2;
                if ok {
                    closed += 1;
                } else {
                    rooms[r].open[f] = true;
                    rooms[n].open[OPPOSITE[f]] = true;
                }
            }
        }
    }
    // Les pieces : l'entree, la salle du tresor, puis chaque salle libre selon le premier gabarit qui lui va.
    let mut pieces = vec![building];
    let room = |kind: Kind, r: usize, w: i32, h: i32, d: i32, design: i32, rooms: &[Room]| Piece { kind, bb: room_box(dir, rooms[r].index, w, h, d), dir, room: r, design };
    rooms[source].claimed = true;
    pieces.push(room(Kind::Entry, source, 1, 1, 1, 0, &rooms));
    pieces.push(room(Kind::Core, core, 2, 2, 2, 0, &rooms));
    let order_all: Vec<usize> = order.iter().copied().chain([roof, left, right]).collect();
    for r in order_all {
        if rooms[r].claimed || rooms[r].index >= 75 {
            continue;
        }
        let free = |rooms: &[Room], a: usize, d: usize| rooms[a].open[d] && !rooms[c(rooms, a, d)].claimed;
        let p = if free(&rooms, r, EAST) && free(&rooms, r, UP) && free(&rooms, c(&rooms, r, EAST), UP) {
            let e = c(&rooms, r, EAST);
            for q in [r, e, c(&rooms, r, UP), c(&rooms, e, UP)] {
                rooms[q].claimed = true;
            }
            room(Kind::DoubleXY, r, 2, 2, 1, 0, &rooms)
        } else if free(&rooms, r, NORTH) && free(&rooms, r, UP) && free(&rooms, c(&rooms, r, NORTH), UP) {
            let n = c(&rooms, r, NORTH);
            for q in [r, n, c(&rooms, r, UP), c(&rooms, n, UP)] {
                rooms[q].claimed = true;
            }
            room(Kind::DoubleYZ, r, 1, 2, 2, 0, &rooms)
        } else if free(&rooms, r, NORTH) {
            for q in [r, c(&rooms, r, NORTH)] {
                rooms[q].claimed = true;
            }
            room(Kind::DoubleZ, r, 1, 1, 2, 0, &rooms)
        } else if free(&rooms, r, EAST) {
            for q in [r, c(&rooms, r, EAST)] {
                rooms[q].claimed = true;
            }
            room(Kind::DoubleX, r, 2, 1, 1, 0, &rooms)
        } else if free(&rooms, r, UP) {
            for q in [r, c(&rooms, r, UP)] {
                rooms[q].claimed = true;
            }
            room(Kind::DoubleY, r, 1, 2, 1, 0, &rooms)
        } else if [WEST, EAST, NORTH, SOUTH, UP].iter().all(|d| !rooms[r].open[*d]) {
            rooms[r].claimed = true;
            room(Kind::SimpleTop, r, 1, 1, 1, 0, &rooms)
        } else {
            rooms[r].claimed = true;
            let design = rng.range(0, 3);
            room(Kind::Simple, r, 1, 1, 1, design, &rooms)
        };
        pieces.push(p);
    }
    // Les salles se rangent sous le grand toit, a (9, 0, 22) du palais.
    let o = building.world(9, 0, 22);
    for p in pieces.iter_mut().skip(1) {
        p.bb = Bb { x0: p.bb.x0 + o[0], y0: p.bb.y0 + o[1], z0: p.bb.z0 + o[2], x1: p.bb.x1 + o[0], y1: p.bb.y1 + o[1], z1: p.bb.z1 + o[2] };
    }
    let corners = |a: [i32; 3], b: [i32; 3]| Bb { x0: a[0].min(b[0]), y0: a[1].min(b[1]), z0: a[2].min(b[2]), x1: a[0].max(b[0]), y1: a[1].max(b[1]), z1: a[2].max(b[2]) };
    let wing_random = rng.next() as i32;
    let wing = |a: [i32; 3], b: [i32; 3], design: i32| Piece { kind: Kind::Wing, bb: corners(a, b), dir, room: usize::MAX, design: design & 1 };
    pieces.push(wing(building.world(1, 1, 1), building.world(23, 8, 21), wing_random));
    pieces.push(wing(building.world(34, 1, 1), building.world(56, 8, 21), wing_random.wrapping_add(1)));
    pieces.push(Piece { kind: Kind::Penthouse, bb: corners(building.world(22, 13, 22), building.world(35, 17, 35)), dir, room: usize::MAX, design: 0 });
    (pieces, rooms)
}

/// Le palais dont le chunk de depart est (cx, cz), son plancher a `y0`.
fn make(seed: crate::gen::Seed, cx: i32, cz: i32, y0: i32) -> Monument {
    let r = (hash(cx, 8701, cz, seed.n) as u64) << 32 | hash(cz, 8702, cx, seed.n) as u64;
    let mut rng = Rng::new(r);
    let dir = [crate::toride::NORTH, crate::toride::EAST, crate::toride::SOUTH, crate::toride::WEST][rng.range(0, 4) as usize];
    let (pieces, rooms) = plan(&mut rng, cx * 16 - 29, y0, cz * 16 - 29, dir);
    let sea = crate::sekai::structure_sea(seed);
    let mut cells: HashMap<[i32; 3], Cell> = HashMap::new();
    let mut elders = Vec::new();
    for (i, p) in pieces.iter().enumerate() {
        let rng = Rng::new(r ^ (i as u64 + 1).wrapping_mul(0x9E37_79B9_7F4A_7C15));
        Drawer { cells: &mut cells, elders: &mut elders, rooms: &rooms, p: *p, rng, sea }.paint();
    }
    let mut by_chunk: HashMap<(i32, i32), Vec<([i32; 3], Cell)>> = HashMap::new();
    for (p, c) in cells {
        by_chunk.entry((p[0].div_euclid(16), p[2].div_euclid(16))).or_default().push((p, c));
    }
    for v in by_chunk.values_mut() {
        // Les piles d'abord de haut en bas, apres le reste (elles lisent le terrain pose).
        v.sort_by_key(|e| (e.1.how == How::Down, -e.0[1], e.0[2], e.0[0]));
    }
    Monument { pieces, rooms, cells: by_chunk, elders }
}

thread_local! {
    static MONUMENTS: std::cell::RefCell<HashMap<(crate::gen::Seed, i32, i32, i32), Rc<Monument>>> = std::cell::RefCell::new(HashMap::new());
}

/// Le palais du chunk de depart (cx, cz), son plancher a `y0` (garde en memoire).
pub fn monument(seed: crate::gen::Seed, cx: i32, cz: i32, y0: i32) -> Rc<Monument> {
    if let Some(m) = MONUMENTS.with(|m| m.borrow().get(&(seed, cx, cz, y0)).cloned()) {
        return m;
    }
    let m = Rc::new(make(seed, cx, cz, y0));
    MONUMENTS.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 16 {
            c.clear();
        }
        c.insert((seed, cx, cz, y0), m.clone());
    });
    m
}

impl Monument {
    /// Le nombre de salles de la grille ouvertes vers au moins une voisine.
    pub fn open_rooms(&self) -> usize {
        self.rooms.iter().filter(|r| r.index < 75 && r.openings() > 0).count()
    }

    /// Le bloc pose en (x, y, z) par le dessin, s'il y en a un (les piles exceptees).
    pub fn block(&self, p: [i32; 3]) -> Option<B> {
        self.cells.get(&(p[0].div_euclid(16), p[2].div_euclid(16)))?.iter().find(|(q, c)| *q == p && c.how != How::Down).map(|(_, c)| c.b)
    }
}

/// Pose dans le chunk (cx, cz) ce qui y tombe du palais parti du chunk (sx, sz), son plancher a `y0`.
pub fn build_from(c: &mut Chunk, seed: crate::gen::Seed, sx: i32, sz: i32, y0: i32, cx: i32, cz: i32) {
    let m = monument(seed, sx, sz, y0);
    let Some(cells) = m.cells.get(&(cx, cz)) else { return };
    for (p, cell) in cells {
        if !(1..H as i32 - 1).contains(&p[1]) {
            continue;
        }
        let (lx, lz) = (p[0].rem_euclid(16) as usize, p[2].rem_euclid(16) as usize);
        let i = crate::chunk::idx(lx, p[1] as usize, lz);
        match cell.how {
            How::Put => {}
            How::Fill => {
                if matches!(c.b[i], ICE | WATER) || c.b[i] == crate::kori::ASSHUKU || c.b[i] == crate::kori::AOGORI {
                    continue;
                }
            }
            How::Down => {
                let mut y = p[1];
                while y > 1 {
                    let j = crate::chunk::idx(lx, y as usize, lz);
                    if !matches!(c.b[j], AIR | WATER | LAVA | AMAMO) {
                        break;
                    }
                    c.b[j] = cell.b;
                    c.m[j] = 0;
                    y -= 1;
                }
                continue;
            }
        }
        c.b[i] = cell.b;
        c.m[i] = 0;
    }
}

/// Le dessin d'une piece, en coordonnees de la piece.
struct Drawer<'a> {
    cells: &'a mut HashMap<[i32; 3], Cell>,
    elders: &'a mut Vec<[i32; 3]>,
    rooms: &'a [Room],
    p: Piece,
    rng: Rng,
    sea: i32,
}

impl Drawer<'_> {
    fn put(&mut self, x: i32, y: i32, z: i32, s: Stuff) {
        let w = self.p.world(x, y, z);
        self.cells.insert(w, Cell { b: s.block(), how: How::Put });
    }

    /// generateBox (sans epargner l'air) : la meme matiere partout.
    fn bx(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, s: Stuff) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    self.put(x, y, z, s);
                }
            }
        }
    }

    /// L'eau jetee dans la boite (generateWaterBox) : la glace et l'eau restent ; au-dessus de la mer, de l'air.
    fn water(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let w = self.p.world(x, y, z);
                    let b = if w[1] > self.sea { AIR } else { WATER };
                    match self.cells.get(&w) {
                        Some(c) if c.how != How::Down && (c.b == WATER || c.b == ICE) => {}
                        Some(c) if c.how == How::Put => {
                            self.cells.insert(w, Cell { b, how: How::Put });
                        }
                        _ => {
                            self.cells.insert(w, Cell { b, how: How::Fill });
                        }
                    }
                }
            }
        }
    }

    /// La matiere a la place de l'eau seulement (generateBoxOnFillOnly).
    fn on_fill(&mut self, x0: i32, y0: i32, z0: i32, x1: i32, y1: i32, z1: i32, s: Stuff) {
        for y in y0..=y1 {
            for x in x0..=x1 {
                for z in z0..=z1 {
                    let w = self.p.world(x, y, z);
                    if self.cells.get(&w).is_some_and(|c| c.b == WATER) {
                        self.put(x, y, z, s);
                    }
                }
            }
        }
    }

    /// Le sol d'une salle de huit (generateDefaultFloor) : perce au milieu si elle s'ouvre vers le bas.
    fn floor(&mut self, x: i32, z: i32, down: bool) {
        if down {
            self.bx(x, 0, z, x + 2, 0, z + 7, BASE_GRAY);
            self.bx(x + 5, 0, z, x + 7, 0, z + 7, BASE_GRAY);
            self.bx(x + 3, 0, z, x + 4, 0, z + 2, BASE_GRAY);
            self.bx(x + 3, 0, z + 5, x + 4, 0, z + 7, BASE_GRAY);
            self.bx(x + 3, 0, z + 2, x + 4, 0, z + 2, BASE_LIGHT);
            self.bx(x + 3, 0, z + 5, x + 4, 0, z + 5, BASE_LIGHT);
            self.bx(x + 2, 0, z + 3, x + 2, 0, z + 4, BASE_LIGHT);
            self.bx(x + 5, 0, z + 3, x + 5, 0, z + 4, BASE_LIGHT);
        } else {
            self.bx(x, 0, z, x + 7, 0, z + 7, BASE_GRAY);
        }
    }

    /// Une o-shachihoko (spawnElder).
    fn elder(&mut self, x: i32, y: i32, z: i32) {
        let w = self.p.world(x, y, z);
        self.elders.push(w);
    }

    /// L'etage de la salle de la piece dans la grille.
    fn room_y(&self) -> usize {
        self.rooms[self.p.room].index / 25
    }

    /// Le passage de la salle de la piece vers `d` est-il ouvert ?
    fn opening(&self, d: usize) -> bool {
        self.rooms[self.p.room].open[d]
    }

    /// La salle voisine de `r` vers `d`.
    fn conn(&self, r: usize, d: usize) -> usize {
        self.rooms[r].conn[d].unwrap()
    }

    fn paint(&mut self) {
        match self.p.kind {
            Kind::Building => self.building(),
            Kind::Entry => self.entry(),
            Kind::Core => self.core(),
            Kind::DoubleX => self.double_x(),
            Kind::DoubleXY => self.double_xy(),
            Kind::DoubleY => self.double_y(),
            Kind::DoubleYZ => self.double_yz(),
            Kind::DoubleZ => self.double_z(),
            Kind::Simple => self.simple(),
            Kind::SimpleTop => self.simple_top(),
            Kind::Wing => self.wing(),
            Kind::Penthouse => self.penthouse(),
        }
    }

    /// Le batiment (MonumentBuilding.postProcess) : l'eau jusqu'a la mer, les ailes, l'entree, le toit, les murs, les
    /// seize piliers jusqu'au fond, et le fond creuse en gradins tout autour.
    fn building(&mut self) {
        let height = self.sea.max(crate::chikei::SEA) + 1 - self.p.bb.y0;
        self.water(0, 0, 0, 58, height, 58);
        self.generate_wing(false, 0);
        self.generate_wing(true, 33);
        self.generate_entrance_archs();
        self.generate_entrance_wall();
        self.generate_roof_piece();
        self.generate_lower_wall();
        self.generate_middle_wall();
        self.generate_upper_wall();
        for px in 0..7 {
            let mut pz = 0;
            while pz < 7 {
                if pz == 0 && px == 3 {
                    pz = 6;
                }
                let (bx, bz) = (px * 9, pz * 9);
                for w in 0..4 {
                    for d in 0..4 {
                        self.put(bx + w, 0, bz + d, BASE_LIGHT);
                        let at = self.p.world(bx + w, -1, bz + d);
                        self.cells.insert(at, Cell { b: BASE_LIGHT.block(), how: How::Down });
                    }
                }
                pz += if px != 0 && px != 6 { 6 } else { 1 };
            }
        }
        for i in 0..5 {
            self.water(-1 - i, i * 2, -1 - i, -1 - i, 23, 58 + i);
            self.water(58 + i, i * 2, -1 - i, 58 + i, 23, 58 + i);
            self.water(-i, i * 2, -1 - i, 57 + i, 23, -1 - i);
            self.water(-i, i * 2, 58 + i, 57 + i, 23, 58 + i);
        }
    }

    fn generate_wing(&mut self, is_flipped: bool, xoff: i32) {
        self.bx(xoff + 0, 0, 0, xoff + 24, 0, 20, BASE_GRAY);
        self.water(xoff + 0, 1, 0, xoff + 24, 10, 20);

        for i in 0..4 {
            self.bx(xoff + i, i + 1, i, xoff + i, i + 1, 20, BASE_LIGHT);
            self.bx(xoff + i + 7, i + 5, i + 7, xoff + i + 7, i + 5, 20, BASE_LIGHT);
            self.bx(xoff + 17 - i, i + 5, i + 7, xoff + 17 - i, i + 5, 20, BASE_LIGHT);
            self.bx(xoff + 24 - i, i + 1, i, xoff + 24 - i, i + 1, 20, BASE_LIGHT);
            self.bx(xoff + i + 1, i + 1, i, xoff + 23 - i, i + 1, i, BASE_LIGHT);
            self.bx(xoff + i + 8, i + 5, i + 7, xoff + 16 - i, i + 5, i + 7, BASE_LIGHT);
        }

        self.bx(xoff + 4, 4, 4, xoff + 6, 4, 20, BASE_GRAY);
        self.bx(xoff + 7, 4, 4, xoff + 17, 4, 6, BASE_GRAY);
        self.bx(xoff + 18, 4, 4, xoff + 20, 4, 20, BASE_GRAY);
        self.bx(xoff + 11, 8, 11, xoff + 13, 8, 20, BASE_GRAY);
        self.put(xoff + 12, 9, 12, DOT_DECO_DATA);
        self.put(xoff + 12, 9, 15, DOT_DECO_DATA);
        self.put(xoff + 12, 9, 18, DOT_DECO_DATA);
        let left_pos = xoff + (if is_flipped { 19 } else { 5 });
        let right_pos = xoff + (if is_flipped { 5 } else { 19 });

        for z in (5..=20).rev().step_by(3) {
            self.put(left_pos, 5, z, DOT_DECO_DATA);
        }

        for z in (7..=19).rev().step_by(3) {
            self.put(right_pos, 5, z, DOT_DECO_DATA);
        }

        for i in 0..4 {
            let pos = if is_flipped { xoff + 24 - (17 - i * 3) } else { xoff + 17 - i * 3 };
            self.put(pos, 5, 5, DOT_DECO_DATA);
        }

        self.put(right_pos, 5, 5, DOT_DECO_DATA);
        self.bx(xoff + 11, 1, 12, xoff + 13, 7, 12, BASE_GRAY);
        self.bx(xoff + 12, 1, 11, xoff + 12, 7, 13, BASE_GRAY);
    }

    fn generate_entrance_archs(&mut self) {
        self.water(25, 0, 0, 32, 8, 20);

        for i in 0..4 {
            self.bx(24, 2, 5 + i * 4, 24, 4, 5 + i * 4, BASE_LIGHT);
            self.bx(22, 4, 5 + i * 4, 23, 4, 5 + i * 4, BASE_LIGHT);
            self.put(25, 5, 5 + i * 4, BASE_LIGHT);
            self.put(26, 6, 5 + i * 4, BASE_LIGHT);
            self.put(26, 5, 5 + i * 4, LAMP_BLOCK);
            self.bx(33, 2, 5 + i * 4, 33, 4, 5 + i * 4, BASE_LIGHT);
            self.bx(34, 4, 5 + i * 4, 35, 4, 5 + i * 4, BASE_LIGHT);
            self.put(32, 5, 5 + i * 4, BASE_LIGHT);
            self.put(31, 6, 5 + i * 4, BASE_LIGHT);
            self.put(31, 5, 5 + i * 4, LAMP_BLOCK);
            self.bx(27, 6, 5 + i * 4, 30, 6, 5 + i * 4, BASE_GRAY);
        }
    }

    fn generate_entrance_wall(&mut self) {
        self.bx(15, 0, 21, 42, 0, 21, BASE_GRAY);
        self.water(26, 1, 21, 31, 3, 21);
        self.bx(21, 12, 21, 36, 12, 21, BASE_GRAY);
        self.bx(17, 11, 21, 40, 11, 21, BASE_GRAY);
        self.bx(16, 10, 21, 41, 10, 21, BASE_GRAY);
        self.bx(15, 7, 21, 42, 9, 21, BASE_GRAY);
        self.bx(16, 6, 21, 41, 6, 21, BASE_GRAY);
        self.bx(17, 5, 21, 40, 5, 21, BASE_GRAY);
        self.bx(21, 4, 21, 36, 4, 21, BASE_GRAY);
        self.bx(22, 3, 21, 26, 3, 21, BASE_GRAY);
        self.bx(31, 3, 21, 35, 3, 21, BASE_GRAY);
        self.bx(23, 2, 21, 25, 2, 21, BASE_GRAY);
        self.bx(32, 2, 21, 34, 2, 21, BASE_GRAY);
        self.bx(28, 4, 20, 29, 4, 21, BASE_LIGHT);
        self.put(27, 3, 21, BASE_LIGHT);
        self.put(30, 3, 21, BASE_LIGHT);
        self.put(26, 2, 21, BASE_LIGHT);
        self.put(31, 2, 21, BASE_LIGHT);
        self.put(25, 1, 21, BASE_LIGHT);
        self.put(32, 1, 21, BASE_LIGHT);

        for i in 0..7 {
            self.put(28 - i, 6 + i, 21, BASE_BLACK);
            self.put(29 + i, 6 + i, 21, BASE_BLACK);
        }

        for i in 0..4 {
            self.put(28 - i, 9 + i, 21, BASE_BLACK);
            self.put(29 + i, 9 + i, 21, BASE_BLACK);
        }

        self.put(28, 12, 21, BASE_BLACK);
        self.put(29, 12, 21, BASE_BLACK);

        for i in 0..3 {
            self.put(22 - i * 2, 8, 21, BASE_BLACK);
            self.put(22 - i * 2, 9, 21, BASE_BLACK);
            self.put(35 + i * 2, 8, 21, BASE_BLACK);
            self.put(35 + i * 2, 9, 21, BASE_BLACK);
        }

        self.water(15, 13, 21, 42, 15, 21);
        self.water(15, 1, 21, 15, 6, 21);
        self.water(16, 1, 21, 16, 5, 21);
        self.water(17, 1, 21, 20, 4, 21);
        self.water(21, 1, 21, 21, 3, 21);
        self.water(22, 1, 21, 22, 2, 21);
        self.water(23, 1, 21, 24, 1, 21);
        self.water(42, 1, 21, 42, 6, 21);
        self.water(41, 1, 21, 41, 5, 21);
        self.water(37, 1, 21, 40, 4, 21);
        self.water(36, 1, 21, 36, 3, 21);
        self.water(33, 1, 21, 34, 1, 21);
        self.water(35, 1, 21, 35, 2, 21);
    }

    fn generate_roof_piece(&mut self) {
        self.bx(21, 0, 22, 36, 0, 36, BASE_GRAY);
        self.water(21, 1, 22, 36, 23, 36);

        for i in 0..4 {
            self.bx(21 + i, 13 + i, 21 + i, 36 - i, 13 + i, 21 + i, BASE_LIGHT);
            self.bx(21 + i, 13 + i, 36 - i, 36 - i, 13 + i, 36 - i, BASE_LIGHT);
            self.bx(21 + i, 13 + i, 22 + i, 21 + i, 13 + i, 35 - i, BASE_LIGHT);
            self.bx(36 - i, 13 + i, 22 + i, 36 - i, 13 + i, 35 - i, BASE_LIGHT);
        }

        self.bx(25, 16, 25, 32, 16, 32, BASE_GRAY);
        self.bx(25, 17, 25, 25, 19, 25, BASE_LIGHT);
        self.bx(32, 17, 25, 32, 19, 25, BASE_LIGHT);
        self.bx(25, 17, 32, 25, 19, 32, BASE_LIGHT);
        self.bx(32, 17, 32, 32, 19, 32, BASE_LIGHT);
        self.put(26, 20, 26, BASE_LIGHT);
        self.put(27, 21, 27, BASE_LIGHT);
        self.put(27, 20, 27, LAMP_BLOCK);
        self.put(26, 20, 31, BASE_LIGHT);
        self.put(27, 21, 30, BASE_LIGHT);
        self.put(27, 20, 30, LAMP_BLOCK);
        self.put(31, 20, 31, BASE_LIGHT);
        self.put(30, 21, 30, BASE_LIGHT);
        self.put(30, 20, 30, LAMP_BLOCK);
        self.put(31, 20, 26, BASE_LIGHT);
        self.put(30, 21, 27, BASE_LIGHT);
        self.put(30, 20, 27, LAMP_BLOCK);
        self.bx(28, 21, 27, 29, 21, 27, BASE_GRAY);
        self.bx(27, 21, 28, 27, 21, 29, BASE_GRAY);
        self.bx(28, 21, 30, 29, 21, 30, BASE_GRAY);
        self.bx(30, 21, 28, 30, 21, 29, BASE_GRAY);
    }

    fn generate_lower_wall(&mut self) {
        self.bx(0, 0, 21, 6, 0, 57, BASE_GRAY);
        self.water(0, 1, 21, 6, 7, 57);
        self.bx(4, 4, 21, 6, 4, 53, BASE_GRAY);

        for i in 0..4 {
            self.bx(i, i + 1, 21, i, i + 1, 57 - i, BASE_LIGHT);
        }

        for z in (23..53).step_by(3) {
            self.put(5, 5, z, DOT_DECO_DATA);
        }

        self.put(5, 5, 52, DOT_DECO_DATA);

        for i in 0..4 {
            self.bx(i, i + 1, 21, i, i + 1, 57 - i, BASE_LIGHT);
        }

        self.bx(4, 1, 52, 6, 3, 52, BASE_GRAY);
        self.bx(5, 1, 51, 5, 3, 53, BASE_GRAY);

        self.bx(51, 0, 21, 57, 0, 57, BASE_GRAY);
        self.water(51, 1, 21, 57, 7, 57);
        self.bx(51, 4, 21, 53, 4, 53, BASE_GRAY);

        for i in 0..4 {
            self.bx(57 - i, i + 1, 21, 57 - i, i + 1, 57 - i, BASE_LIGHT);
        }

        for z in (23..53).step_by(3) {
            self.put(52, 5, z, DOT_DECO_DATA);
        }

        self.put(52, 5, 52, DOT_DECO_DATA);
        self.bx(51, 1, 52, 53, 3, 52, BASE_GRAY);
        self.bx(52, 1, 51, 52, 3, 53, BASE_GRAY);

        self.bx(7, 0, 51, 50, 0, 57, BASE_GRAY);
        self.water(7, 1, 51, 50, 10, 57);

        for i in 0..4 {
            self.bx(i + 1, i + 1, 57 - i, 56 - i, i + 1, 57 - i, BASE_LIGHT);
        }
    }

    fn generate_middle_wall(&mut self) {
        self.bx(7, 0, 21, 13, 0, 50, BASE_GRAY);
        self.water(7, 1, 21, 13, 10, 50);
        self.bx(11, 8, 21, 13, 8, 53, BASE_GRAY);

        for i in 0..4 {
            self.bx(i + 7, i + 5, 21, i + 7, i + 5, 54, BASE_LIGHT);
        }

        for z in (21..=45).step_by(3) {
            self.put(12, 9, z, DOT_DECO_DATA);
        }

        self.bx(44, 0, 21, 50, 0, 50, BASE_GRAY);
        self.water(44, 1, 21, 50, 10, 50);
        self.bx(44, 8, 21, 46, 8, 53, BASE_GRAY);

        for i in 0..4 {
            self.bx(50 - i, i + 5, 21, 50 - i, i + 5, 54, BASE_LIGHT);
        }

        for z in (21..=45).step_by(3) {
            self.put(45, 9, z, DOT_DECO_DATA);
        }

        self.bx(14, 0, 44, 43, 0, 50, BASE_GRAY);
        self.water(14, 1, 44, 43, 10, 50);

        for x in (12..=45).step_by(3) {
            self.put(x, 9, 45, DOT_DECO_DATA);
            self.put(x, 9, 52, DOT_DECO_DATA);
            if x == 12 || x == 18 || x == 24 || x == 33 || x == 39 || x == 45 {
                self.put(x, 9, 47, DOT_DECO_DATA);
                self.put(x, 9, 50, DOT_DECO_DATA);
                self.put(x, 10, 45, DOT_DECO_DATA);
                self.put(x, 10, 46, DOT_DECO_DATA);
                self.put(x, 10, 51, DOT_DECO_DATA);
                self.put(x, 10, 52, DOT_DECO_DATA);
                self.put(x, 11, 47, DOT_DECO_DATA);
                self.put(x, 11, 50, DOT_DECO_DATA);
                self.put(x, 12, 48, DOT_DECO_DATA);
                self.put(x, 12, 49, DOT_DECO_DATA);
            }
        }

        for i in 0..3 {
            self.bx(8 + i, 5 + i, 54, 49 - i, 5 + i, 54, BASE_GRAY);
        }

        self.bx(11, 8, 54, 46, 8, 54, BASE_LIGHT);
        self.bx(14, 8, 44, 43, 8, 53, BASE_GRAY);
    }

    fn generate_upper_wall(&mut self) {
        self.bx(14, 0, 21, 20, 0, 43, BASE_GRAY);
        self.water(14, 1, 22, 20, 14, 43);
        self.bx(18, 12, 22, 20, 12, 39, BASE_GRAY);
        self.bx(18, 12, 21, 20, 12, 21, BASE_LIGHT);

        for i in 0..4 {
            self.bx(i + 14, i + 9, 21, i + 14, i + 9, 43 - i, BASE_LIGHT);
        }

        for z in (23..=39).step_by(3) {
            self.put(19, 13, z, DOT_DECO_DATA);
        }

        self.bx(37, 0, 21, 43, 0, 43, BASE_GRAY);
        self.water(37, 1, 22, 43, 14, 43);
        self.bx(37, 12, 22, 39, 12, 39, BASE_GRAY);
        self.bx(37, 12, 21, 39, 12, 21, BASE_LIGHT);

        for i in 0..4 {
            self.bx(43 - i, i + 9, 21, 43 - i, i + 9, 43 - i, BASE_LIGHT);
        }

        for z in (23..=39).step_by(3) {
            self.put(38, 13, z, DOT_DECO_DATA);
        }

        self.bx(21, 0, 37, 36, 0, 43, BASE_GRAY);
        self.water(21, 1, 37, 36, 14, 43);
        self.bx(21, 12, 37, 36, 12, 39, BASE_GRAY);

        for i in 0..4 {
            self.bx(15 + i, i + 9, 43 - i, 42 - i, i + 9, 43 - i, BASE_LIGHT);
        }

        for x in (21..=36).step_by(3) {
            self.put(x, 13, 38, DOT_DECO_DATA);
        }
    }

    fn core(&mut self) {
        self.on_fill(1, 8, 0, 14, 8, 14, BASE_GRAY);
        let mut block = BASE_LIGHT;
        self.bx(0, 7, 0, 0, 7, 15, block);
        self.bx(15, 7, 0, 15, 7, 15, block);
        self.bx(1, 7, 0, 15, 7, 0, block);
        self.bx(1, 7, 15, 14, 7, 15, block);

        for yx in 1..=6 {
            block = BASE_LIGHT;
            if yx == 2 || yx == 6 {
                block = BASE_GRAY;
            }

            for x in (0..=15).step_by(15) {
                self.bx(x, yx, 0, x, yx, 1, block);
                self.bx(x, yx, 6, x, yx, 9, block);
                self.bx(x, yx, 14, x, yx, 15, block);
            }

            self.bx(1, yx, 0, 1, yx, 0, block);
            self.bx(6, yx, 0, 9, yx, 0, block);
            self.bx(14, yx, 0, 14, yx, 0, block);
            self.bx(1, yx, 15, 14, yx, 15, block);
        }

        self.bx(6, 3, 6, 9, 6, 9, BASE_BLACK);
        self.bx(7, 4, 7, 8, 5, 8, GOLD);

        for yx in (3..=6).step_by(3) {
            for x in (6..=9).step_by(3) {
                self.put(x, yx, 6, LAMP_BLOCK);
                self.put(x, yx, 9, LAMP_BLOCK);
            }
        }

        self.bx(5, 1, 6, 5, 2, 6, BASE_LIGHT);
        self.bx(5, 1, 9, 5, 2, 9, BASE_LIGHT);
        self.bx(10, 1, 6, 10, 2, 6, BASE_LIGHT);
        self.bx(10, 1, 9, 10, 2, 9, BASE_LIGHT);
        self.bx(6, 1, 5, 6, 2, 5, BASE_LIGHT);
        self.bx(9, 1, 5, 9, 2, 5, BASE_LIGHT);
        self.bx(6, 1, 10, 6, 2, 10, BASE_LIGHT);
        self.bx(9, 1, 10, 9, 2, 10, BASE_LIGHT);
        self.bx(5, 2, 5, 5, 6, 5, BASE_LIGHT);
        self.bx(5, 2, 10, 5, 6, 10, BASE_LIGHT);
        self.bx(10, 2, 5, 10, 6, 5, BASE_LIGHT);
        self.bx(10, 2, 10, 10, 6, 10, BASE_LIGHT);
        self.bx(5, 7, 1, 5, 7, 6, BASE_LIGHT);
        self.bx(10, 7, 1, 10, 7, 6, BASE_LIGHT);
        self.bx(5, 7, 9, 5, 7, 14, BASE_LIGHT);
        self.bx(10, 7, 9, 10, 7, 14, BASE_LIGHT);
        self.bx(1, 7, 5, 6, 7, 5, BASE_LIGHT);
        self.bx(1, 7, 10, 6, 7, 10, BASE_LIGHT);
        self.bx(9, 7, 5, 14, 7, 5, BASE_LIGHT);
        self.bx(9, 7, 10, 14, 7, 10, BASE_LIGHT);
        self.bx(2, 1, 2, 2, 1, 3, BASE_LIGHT);
        self.bx(3, 1, 2, 3, 1, 2, BASE_LIGHT);
        self.bx(13, 1, 2, 13, 1, 3, BASE_LIGHT);
        self.bx(12, 1, 2, 12, 1, 2, BASE_LIGHT);
        self.bx(2, 1, 12, 2, 1, 13, BASE_LIGHT);
        self.bx(3, 1, 13, 3, 1, 13, BASE_LIGHT);
        self.bx(13, 1, 12, 13, 1, 13, BASE_LIGHT);
        self.bx(12, 1, 13, 12, 1, 13, BASE_LIGHT);
    }

    fn double_x(&mut self) {
        let east = self.conn(self.p.room, EAST);
        let west = self.p.room;
        if self.room_y() > 0 {
            self.floor(8, 0, self.rooms[east].open[DOWN]);
            self.floor(0, 0, self.rooms[west].open[DOWN]);
        }

        if self.rooms[west].conn[UP].is_none() {
            self.on_fill(1, 4, 1, 7, 4, 6, BASE_GRAY);
        }

        if self.rooms[east].conn[UP].is_none() {
            self.on_fill(8, 4, 1, 14, 4, 6, BASE_GRAY);
        }

        self.bx(0, 3, 0, 0, 3, 7, BASE_LIGHT);
        self.bx(15, 3, 0, 15, 3, 7, BASE_LIGHT);
        self.bx(1, 3, 0, 15, 3, 0, BASE_LIGHT);
        self.bx(1, 3, 7, 14, 3, 7, BASE_LIGHT);
        self.bx(0, 2, 0, 0, 2, 7, BASE_GRAY);
        self.bx(15, 2, 0, 15, 2, 7, BASE_GRAY);
        self.bx(1, 2, 0, 15, 2, 0, BASE_GRAY);
        self.bx(1, 2, 7, 14, 2, 7, BASE_GRAY);
        self.bx(0, 1, 0, 0, 1, 7, BASE_LIGHT);
        self.bx(15, 1, 0, 15, 1, 7, BASE_LIGHT);
        self.bx(1, 1, 0, 15, 1, 0, BASE_LIGHT);
        self.bx(1, 1, 7, 14, 1, 7, BASE_LIGHT);
        self.bx(5, 1, 0, 10, 1, 4, BASE_LIGHT);
        self.bx(6, 2, 0, 9, 2, 3, BASE_GRAY);
        self.bx(5, 3, 0, 10, 3, 4, BASE_LIGHT);
        self.put(6, 2, 3, LAMP_BLOCK);
        self.put(9, 2, 3, LAMP_BLOCK);
        if self.rooms[west].open[SOUTH] {
            self.water(3, 1, 0, 4, 2, 0);
        }

        if self.rooms[west].open[NORTH] {
            self.water(3, 1, 7, 4, 2, 7);
        }

        if self.rooms[west].open[WEST] {
            self.water(0, 1, 3, 0, 2, 4);
        }

        if self.rooms[east].open[SOUTH] {
            self.water(11, 1, 0, 12, 2, 0);
        }

        if self.rooms[east].open[NORTH] {
            self.water(11, 1, 7, 12, 2, 7);
        }

        if self.rooms[east].open[EAST] {
            self.water(15, 1, 3, 15, 2, 4);
        }
    }

    fn double_xy(&mut self) {
        let east = self.conn(self.p.room, EAST);
        let west = self.p.room;
        let west_up = self.conn(west, UP);
        let east_up = self.conn(east, UP);
        if self.room_y() > 0 {
            self.floor(8, 0, self.rooms[east].open[DOWN]);
            self.floor(0, 0, self.rooms[west].open[DOWN]);
        }

        if self.rooms[west_up].conn[UP].is_none() {
            self.on_fill(1, 8, 1, 7, 8, 6, BASE_GRAY);
        }

        if self.rooms[east_up].conn[UP].is_none() {
            self.on_fill(8, 8, 1, 14, 8, 6, BASE_GRAY);
        }

        for y in 1..=7 {
            let mut block = BASE_LIGHT;
            if y == 2 || y == 6 {
                block = BASE_GRAY;
            }

            self.bx(0, y, 0, 0, y, 7, block);
            self.bx(15, y, 0, 15, y, 7, block);
            self.bx(1, y, 0, 15, y, 0, block);
            self.bx(1, y, 7, 14, y, 7, block);
        }

        self.bx(2, 1, 3, 2, 7, 4, BASE_LIGHT);
        self.bx(3, 1, 2, 4, 7, 2, BASE_LIGHT);
        self.bx(3, 1, 5, 4, 7, 5, BASE_LIGHT);
        self.bx(13, 1, 3, 13, 7, 4, BASE_LIGHT);
        self.bx(11, 1, 2, 12, 7, 2, BASE_LIGHT);
        self.bx(11, 1, 5, 12, 7, 5, BASE_LIGHT);
        self.bx(5, 1, 3, 5, 3, 4, BASE_LIGHT);
        self.bx(10, 1, 3, 10, 3, 4, BASE_LIGHT);
        self.bx(5, 7, 2, 10, 7, 5, BASE_LIGHT);
        self.bx(5, 5, 2, 5, 7, 2, BASE_LIGHT);
        self.bx(10, 5, 2, 10, 7, 2, BASE_LIGHT);
        self.bx(5, 5, 5, 5, 7, 5, BASE_LIGHT);
        self.bx(10, 5, 5, 10, 7, 5, BASE_LIGHT);
        self.put(6, 6, 2, BASE_LIGHT);
        self.put(9, 6, 2, BASE_LIGHT);
        self.put(6, 6, 5, BASE_LIGHT);
        self.put(9, 6, 5, BASE_LIGHT);
        self.bx(5, 4, 3, 6, 4, 4, BASE_LIGHT);
        self.bx(9, 4, 3, 10, 4, 4, BASE_LIGHT);
        self.put(5, 4, 2, LAMP_BLOCK);
        self.put(5, 4, 5, LAMP_BLOCK);
        self.put(10, 4, 2, LAMP_BLOCK);
        self.put(10, 4, 5, LAMP_BLOCK);
        if self.rooms[west].open[SOUTH] {
            self.water(3, 1, 0, 4, 2, 0);
        }

        if self.rooms[west].open[NORTH] {
            self.water(3, 1, 7, 4, 2, 7);
        }

        if self.rooms[west].open[WEST] {
            self.water(0, 1, 3, 0, 2, 4);
        }

        if self.rooms[east].open[SOUTH] {
            self.water(11, 1, 0, 12, 2, 0);
        }

        if self.rooms[east].open[NORTH] {
            self.water(11, 1, 7, 12, 2, 7);
        }

        if self.rooms[east].open[EAST] {
            self.water(15, 1, 3, 15, 2, 4);
        }

        if self.rooms[west_up].open[SOUTH] {
            self.water(3, 5, 0, 4, 6, 0);
        }

        if self.rooms[west_up].open[NORTH] {
            self.water(3, 5, 7, 4, 6, 7);
        }

        if self.rooms[west_up].open[WEST] {
            self.water(0, 5, 3, 0, 6, 4);
        }

        if self.rooms[east_up].open[SOUTH] {
            self.water(11, 5, 0, 12, 6, 0);
        }

        if self.rooms[east_up].open[NORTH] {
            self.water(11, 5, 7, 12, 6, 7);
        }

        if self.rooms[east_up].open[EAST] {
            self.water(15, 5, 3, 15, 6, 4);
        }
    }

    fn double_y(&mut self) {
        if self.room_y() > 0 {
            self.floor(0, 0, self.opening(DOWN));
        }

        let above = self.conn(self.p.room, UP);
        if self.rooms[above].conn[UP].is_none() {
            self.on_fill(1, 8, 1, 6, 8, 6, BASE_GRAY);
        }

        self.bx(0, 4, 0, 0, 4, 7, BASE_LIGHT);
        self.bx(7, 4, 0, 7, 4, 7, BASE_LIGHT);
        self.bx(1, 4, 0, 6, 4, 0, BASE_LIGHT);
        self.bx(1, 4, 7, 6, 4, 7, BASE_LIGHT);
        self.bx(2, 4, 1, 2, 4, 2, BASE_LIGHT);
        self.bx(1, 4, 2, 1, 4, 2, BASE_LIGHT);
        self.bx(5, 4, 1, 5, 4, 2, BASE_LIGHT);
        self.bx(6, 4, 2, 6, 4, 2, BASE_LIGHT);
        self.bx(2, 4, 5, 2, 4, 6, BASE_LIGHT);
        self.bx(1, 4, 5, 1, 4, 5, BASE_LIGHT);
        self.bx(5, 4, 5, 5, 4, 6, BASE_LIGHT);
        self.bx(6, 4, 5, 6, 4, 5, BASE_LIGHT);
        let mut definition = self.p.room;

        for y in (1..=5).step_by(4) {
            let z = 0;
            if self.rooms[definition].open[SOUTH] {
                self.bx(2, y, z, 2, y + 2, z, BASE_LIGHT);
                self.bx(5, y, z, 5, y + 2, z, BASE_LIGHT);
                self.bx(3, y + 2, z, 4, y + 2, z, BASE_LIGHT);
            } else {
                self.bx(0, y, z, 7, y + 2, z, BASE_LIGHT);
                self.bx(0, y + 1, z, 7, y + 1, z, BASE_GRAY);
            }

            let var13 = 7;
            if self.rooms[definition].open[NORTH] {
                self.bx(2, y, var13, 2, y + 2, var13, BASE_LIGHT);
                self.bx(5, y, var13, 5, y + 2, var13, BASE_LIGHT);
                self.bx(3, y + 2, var13, 4, y + 2, var13, BASE_LIGHT);
            } else {
                self.bx(0, y, var13, 7, y + 2, var13, BASE_LIGHT);
                self.bx(0, y + 1, var13, 7, y + 1, var13, BASE_GRAY);
            }

            let x = 0;
            if self.rooms[definition].open[WEST] {
                self.bx(x, y, 2, x, y + 2, 2, BASE_LIGHT);
                self.bx(x, y, 5, x, y + 2, 5, BASE_LIGHT);
                self.bx(x, y + 2, 3, x, y + 2, 4, BASE_LIGHT);
            } else {
                self.bx(x, y, 0, x, y + 2, 7, BASE_LIGHT);
                self.bx(x, y + 1, 0, x, y + 1, 7, BASE_GRAY);
            }

            let var14 = 7;
            if self.rooms[definition].open[EAST] {
                self.bx(var14, y, 2, var14, y + 2, 2, BASE_LIGHT);
                self.bx(var14, y, 5, var14, y + 2, 5, BASE_LIGHT);
                self.bx(var14, y + 2, 3, var14, y + 2, 4, BASE_LIGHT);
            } else {
                self.bx(var14, y, 0, var14, y + 2, 7, BASE_LIGHT);
                self.bx(var14, y + 1, 0, var14, y + 1, 7, BASE_GRAY);
            }

            definition = above;
        }
    }

    fn double_yz(&mut self) {
        let north = self.conn(self.p.room, NORTH);
        let south = self.p.room;
        let north_up = self.conn(north, UP);
        let south_up = self.conn(south, UP);
        if self.room_y() > 0 {
            self.floor(0, 8, self.rooms[north].open[DOWN]);
            self.floor(0, 0, self.rooms[south].open[DOWN]);
        }

        if self.rooms[south_up].conn[UP].is_none() {
            self.on_fill(1, 8, 1, 6, 8, 7, BASE_GRAY);
        }

        if self.rooms[north_up].conn[UP].is_none() {
            self.on_fill(1, 8, 8, 6, 8, 14, BASE_GRAY);
        }

        for y in 1..=7 {
            let mut block = BASE_LIGHT;
            if y == 2 || y == 6 {
                block = BASE_GRAY;
            }

            self.bx(0, y, 0, 0, y, 15, block);
            self.bx(7, y, 0, 7, y, 15, block);
            self.bx(1, y, 0, 6, y, 0, block);
            self.bx(1, y, 15, 6, y, 15, block);
        }

        for y in 1..=7 {
            let mut block = BASE_BLACK;
            if y == 2 || y == 6 {
                block = LAMP_BLOCK;
            }

            self.bx(3, y, 7, 4, y, 8, block);
        }

        if self.rooms[south].open[SOUTH] {
            self.water(3, 1, 0, 4, 2, 0);
        }

        if self.rooms[south].open[EAST] {
            self.water(7, 1, 3, 7, 2, 4);
        }

        if self.rooms[south].open[WEST] {
            self.water(0, 1, 3, 0, 2, 4);
        }

        if self.rooms[north].open[NORTH] {
            self.water(3, 1, 15, 4, 2, 15);
        }

        if self.rooms[north].open[WEST] {
            self.water(0, 1, 11, 0, 2, 12);
        }

        if self.rooms[north].open[EAST] {
            self.water(7, 1, 11, 7, 2, 12);
        }

        if self.rooms[south_up].open[SOUTH] {
            self.water(3, 5, 0, 4, 6, 0);
        }

        if self.rooms[south_up].open[EAST] {
            self.water(7, 5, 3, 7, 6, 4);
            self.bx(5, 4, 2, 6, 4, 5, BASE_LIGHT);
            self.bx(6, 1, 2, 6, 3, 2, BASE_LIGHT);
            self.bx(6, 1, 5, 6, 3, 5, BASE_LIGHT);
        }

        if self.rooms[south_up].open[WEST] {
            self.water(0, 5, 3, 0, 6, 4);
            self.bx(1, 4, 2, 2, 4, 5, BASE_LIGHT);
            self.bx(1, 1, 2, 1, 3, 2, BASE_LIGHT);
            self.bx(1, 1, 5, 1, 3, 5, BASE_LIGHT);
        }

        if self.rooms[north_up].open[NORTH] {
            self.water(3, 5, 15, 4, 6, 15);
        }

        if self.rooms[north_up].open[WEST] {
            self.water(0, 5, 11, 0, 6, 12);
            self.bx(1, 4, 10, 2, 4, 13, BASE_LIGHT);
            self.bx(1, 1, 10, 1, 3, 10, BASE_LIGHT);
            self.bx(1, 1, 13, 1, 3, 13, BASE_LIGHT);
        }

        if self.rooms[north_up].open[EAST] {
            self.water(7, 5, 11, 7, 6, 12);
            self.bx(5, 4, 10, 6, 4, 13, BASE_LIGHT);
            self.bx(6, 1, 10, 6, 3, 10, BASE_LIGHT);
            self.bx(6, 1, 13, 6, 3, 13, BASE_LIGHT);
        }
    }

    fn double_z(&mut self) {
        let north = self.conn(self.p.room, NORTH);
        let south = self.p.room;
        if self.room_y() > 0 {
            self.floor(0, 8, self.rooms[north].open[DOWN]);
            self.floor(0, 0, self.rooms[south].open[DOWN]);
        }

        if self.rooms[south].conn[UP].is_none() {
            self.on_fill(1, 4, 1, 6, 4, 7, BASE_GRAY);
        }

        if self.rooms[north].conn[UP].is_none() {
            self.on_fill(1, 4, 8, 6, 4, 14, BASE_GRAY);
        }

        self.bx(0, 3, 0, 0, 3, 15, BASE_LIGHT);
        self.bx(7, 3, 0, 7, 3, 15, BASE_LIGHT);
        self.bx(1, 3, 0, 7, 3, 0, BASE_LIGHT);
        self.bx(1, 3, 15, 6, 3, 15, BASE_LIGHT);
        self.bx(0, 2, 0, 0, 2, 15, BASE_GRAY);
        self.bx(7, 2, 0, 7, 2, 15, BASE_GRAY);
        self.bx(1, 2, 0, 7, 2, 0, BASE_GRAY);
        self.bx(1, 2, 15, 6, 2, 15, BASE_GRAY);
        self.bx(0, 1, 0, 0, 1, 15, BASE_LIGHT);
        self.bx(7, 1, 0, 7, 1, 15, BASE_LIGHT);
        self.bx(1, 1, 0, 7, 1, 0, BASE_LIGHT);
        self.bx(1, 1, 15, 6, 1, 15, BASE_LIGHT);
        self.bx(1, 1, 1, 1, 1, 2, BASE_LIGHT);
        self.bx(6, 1, 1, 6, 1, 2, BASE_LIGHT);
        self.bx(1, 3, 1, 1, 3, 2, BASE_LIGHT);
        self.bx(6, 3, 1, 6, 3, 2, BASE_LIGHT);
        self.bx(1, 1, 13, 1, 1, 14, BASE_LIGHT);
        self.bx(6, 1, 13, 6, 1, 14, BASE_LIGHT);
        self.bx(1, 3, 13, 1, 3, 14, BASE_LIGHT);
        self.bx(6, 3, 13, 6, 3, 14, BASE_LIGHT);
        self.bx(2, 1, 6, 2, 3, 6, BASE_LIGHT);
        self.bx(5, 1, 6, 5, 3, 6, BASE_LIGHT);
        self.bx(2, 1, 9, 2, 3, 9, BASE_LIGHT);
        self.bx(5, 1, 9, 5, 3, 9, BASE_LIGHT);
        self.bx(3, 2, 6, 4, 2, 6, BASE_LIGHT);
        self.bx(3, 2, 9, 4, 2, 9, BASE_LIGHT);
        self.bx(2, 2, 7, 2, 2, 8, BASE_LIGHT);
        self.bx(5, 2, 7, 5, 2, 8, BASE_LIGHT);
        self.put(2, 2, 5, LAMP_BLOCK);
        self.put(5, 2, 5, LAMP_BLOCK);
        self.put(2, 2, 10, LAMP_BLOCK);
        self.put(5, 2, 10, LAMP_BLOCK);
        self.put(2, 3, 5, BASE_LIGHT);
        self.put(5, 3, 5, BASE_LIGHT);
        self.put(2, 3, 10, BASE_LIGHT);
        self.put(5, 3, 10, BASE_LIGHT);
        if self.rooms[south].open[SOUTH] {
            self.water(3, 1, 0, 4, 2, 0);
        }

        if self.rooms[south].open[EAST] {
            self.water(7, 1, 3, 7, 2, 4);
        }

        if self.rooms[south].open[WEST] {
            self.water(0, 1, 3, 0, 2, 4);
        }

        if self.rooms[north].open[NORTH] {
            self.water(3, 1, 15, 4, 2, 15);
        }

        if self.rooms[north].open[WEST] {
            self.water(0, 1, 11, 0, 2, 12);
        }

        if self.rooms[north].open[EAST] {
            self.water(7, 1, 11, 7, 2, 12);
        }
    }

    fn entry(&mut self) {
        self.bx(0, 3, 0, 2, 3, 7, BASE_LIGHT);
        self.bx(5, 3, 0, 7, 3, 7, BASE_LIGHT);
        self.bx(0, 2, 0, 1, 2, 7, BASE_LIGHT);
        self.bx(6, 2, 0, 7, 2, 7, BASE_LIGHT);
        self.bx(0, 1, 0, 0, 1, 7, BASE_LIGHT);
        self.bx(7, 1, 0, 7, 1, 7, BASE_LIGHT);
        self.bx(0, 1, 7, 7, 3, 7, BASE_LIGHT);
        self.bx(1, 1, 0, 2, 3, 0, BASE_LIGHT);
        self.bx(5, 1, 0, 6, 3, 0, BASE_LIGHT);
        if self.opening(NORTH) {
            self.water(3, 1, 7, 4, 2, 7);
        }

        if self.opening(WEST) {
            self.water(0, 1, 3, 1, 2, 4);
        }

        if self.opening(EAST) {
            self.water(6, 1, 3, 7, 2, 4);
        }
    }

    fn penthouse(&mut self) {
        self.bx(2, -1, 2, 11, -1, 11, BASE_LIGHT);
        self.bx(0, -1, 0, 1, -1, 11, BASE_GRAY);
        self.bx(12, -1, 0, 13, -1, 11, BASE_GRAY);
        self.bx(2, -1, 0, 11, -1, 1, BASE_GRAY);
        self.bx(2, -1, 12, 11, -1, 13, BASE_GRAY);
        self.bx(0, 0, 0, 0, 0, 13, BASE_LIGHT);
        self.bx(13, 0, 0, 13, 0, 13, BASE_LIGHT);
        self.bx(1, 0, 0, 12, 0, 0, BASE_LIGHT);
        self.bx(1, 0, 13, 12, 0, 13, BASE_LIGHT);

        for i in (2..=11).step_by(3) {
            self.put(0, 0, i, LAMP_BLOCK);
            self.put(13, 0, i, LAMP_BLOCK);
            self.put(i, 0, 0, LAMP_BLOCK);
        }

        self.bx(2, 0, 3, 4, 0, 9, BASE_LIGHT);
        self.bx(9, 0, 3, 11, 0, 9, BASE_LIGHT);
        self.bx(4, 0, 9, 9, 0, 11, BASE_LIGHT);
        self.put(5, 0, 8, BASE_LIGHT);
        self.put(8, 0, 8, BASE_LIGHT);
        self.put(10, 0, 10, BASE_LIGHT);
        self.put(3, 0, 10, BASE_LIGHT);
        self.bx(3, 0, 3, 3, 0, 7, BASE_BLACK);
        self.bx(10, 0, 3, 10, 0, 7, BASE_BLACK);
        self.bx(6, 0, 10, 7, 0, 10, BASE_BLACK);
        let mut x = 3;

        for _ in 0..2 {
            for z in (2..=8).step_by(3) {
                self.bx(x, 0, z, x, 2, z, BASE_LIGHT);
            }

            x = 10;
        }

        self.bx(5, 0, 10, 5, 2, 10, BASE_LIGHT);
        self.bx(8, 0, 10, 8, 2, 10, BASE_LIGHT);
        self.bx(6, -1, 7, 7, -1, 8, BASE_BLACK);
        self.water(6, -1, 3, 7, -1, 4);
        self.elder(6, 1, 6);
    }

    fn simple(&mut self) {
        if self.room_y() > 0 {
            self.floor(0, 0, self.opening(DOWN));
        }

        if self.rooms[self.p.room].conn[UP].is_none() {
            self.on_fill(1, 4, 1, 6, 4, 6, BASE_GRAY);
        }

        let center_pillar = self.p.design != 0
            && self.rng.range(0, 2) == 0
            && !self.opening(DOWN)
            && !self.opening(UP)
            && self.rooms[self.p.room].openings() > 1;
        if self.p.design == 0 {
            self.bx(0, 1, 0, 2, 1, 2, BASE_LIGHT);
            self.bx(0, 3, 0, 2, 3, 2, BASE_LIGHT);
            self.bx(0, 2, 0, 0, 2, 2, BASE_GRAY);
            self.bx(1, 2, 0, 2, 2, 0, BASE_GRAY);
            self.put(1, 2, 1, LAMP_BLOCK);
            self.bx(5, 1, 0, 7, 1, 2, BASE_LIGHT);
            self.bx(5, 3, 0, 7, 3, 2, BASE_LIGHT);
            self.bx(7, 2, 0, 7, 2, 2, BASE_GRAY);
            self.bx(5, 2, 0, 6, 2, 0, BASE_GRAY);
            self.put(6, 2, 1, LAMP_BLOCK);
            self.bx(0, 1, 5, 2, 1, 7, BASE_LIGHT);
            self.bx(0, 3, 5, 2, 3, 7, BASE_LIGHT);
            self.bx(0, 2, 5, 0, 2, 7, BASE_GRAY);
            self.bx(1, 2, 7, 2, 2, 7, BASE_GRAY);
            self.put(1, 2, 6, LAMP_BLOCK);
            self.bx(5, 1, 5, 7, 1, 7, BASE_LIGHT);
            self.bx(5, 3, 5, 7, 3, 7, BASE_LIGHT);
            self.bx(7, 2, 5, 7, 2, 7, BASE_GRAY);
            self.bx(5, 2, 7, 6, 2, 7, BASE_GRAY);
            self.put(6, 2, 6, LAMP_BLOCK);
            if self.opening(SOUTH) {
                self.bx(3, 3, 0, 4, 3, 0, BASE_LIGHT);
            } else {
                self.bx(3, 3, 0, 4, 3, 1, BASE_LIGHT);
                self.bx(3, 2, 0, 4, 2, 0, BASE_GRAY);
                self.bx(3, 1, 0, 4, 1, 1, BASE_LIGHT);
            }

            if self.opening(NORTH) {
                self.bx(3, 3, 7, 4, 3, 7, BASE_LIGHT);
            } else {
                self.bx(3, 3, 6, 4, 3, 7, BASE_LIGHT);
                self.bx(3, 2, 7, 4, 2, 7, BASE_GRAY);
                self.bx(3, 1, 6, 4, 1, 7, BASE_LIGHT);
            }

            if self.opening(WEST) {
                self.bx(0, 3, 3, 0, 3, 4, BASE_LIGHT);
            } else {
                self.bx(0, 3, 3, 1, 3, 4, BASE_LIGHT);
                self.bx(0, 2, 3, 0, 2, 4, BASE_GRAY);
                self.bx(0, 1, 3, 1, 1, 4, BASE_LIGHT);
            }

            if self.opening(EAST) {
                self.bx(7, 3, 3, 7, 3, 4, BASE_LIGHT);
            } else {
                self.bx(6, 3, 3, 7, 3, 4, BASE_LIGHT);
                self.bx(7, 2, 3, 7, 2, 4, BASE_GRAY);
                self.bx(6, 1, 3, 7, 1, 4, BASE_LIGHT);
            }
        } else if self.p.design == 1 {
            self.bx(2, 1, 2, 2, 3, 2, BASE_LIGHT);
            self.bx(2, 1, 5, 2, 3, 5, BASE_LIGHT);
            self.bx(5, 1, 5, 5, 3, 5, BASE_LIGHT);
            self.bx(5, 1, 2, 5, 3, 2, BASE_LIGHT);
            self.put(2, 2, 2, LAMP_BLOCK);
            self.put(2, 2, 5, LAMP_BLOCK);
            self.put(5, 2, 5, LAMP_BLOCK);
            self.put(5, 2, 2, LAMP_BLOCK);
            self.bx(0, 1, 0, 1, 3, 0, BASE_LIGHT);
            self.bx(0, 1, 1, 0, 3, 1, BASE_LIGHT);
            self.bx(0, 1, 7, 1, 3, 7, BASE_LIGHT);
            self.bx(0, 1, 6, 0, 3, 6, BASE_LIGHT);
            self.bx(6, 1, 7, 7, 3, 7, BASE_LIGHT);
            self.bx(7, 1, 6, 7, 3, 6, BASE_LIGHT);
            self.bx(6, 1, 0, 7, 3, 0, BASE_LIGHT);
            self.bx(7, 1, 1, 7, 3, 1, BASE_LIGHT);
            self.put(1, 2, 0, BASE_GRAY);
            self.put(0, 2, 1, BASE_GRAY);
            self.put(1, 2, 7, BASE_GRAY);
            self.put(0, 2, 6, BASE_GRAY);
            self.put(6, 2, 7, BASE_GRAY);
            self.put(7, 2, 6, BASE_GRAY);
            self.put(6, 2, 0, BASE_GRAY);
            self.put(7, 2, 1, BASE_GRAY);
            if !self.opening(SOUTH) {
                self.bx(1, 3, 0, 6, 3, 0, BASE_LIGHT);
                self.bx(1, 2, 0, 6, 2, 0, BASE_GRAY);
                self.bx(1, 1, 0, 6, 1, 0, BASE_LIGHT);
            }

            if !self.opening(NORTH) {
                self.bx(1, 3, 7, 6, 3, 7, BASE_LIGHT);
                self.bx(1, 2, 7, 6, 2, 7, BASE_GRAY);
                self.bx(1, 1, 7, 6, 1, 7, BASE_LIGHT);
            }

            if !self.opening(WEST) {
                self.bx(0, 3, 1, 0, 3, 6, BASE_LIGHT);
                self.bx(0, 2, 1, 0, 2, 6, BASE_GRAY);
                self.bx(0, 1, 1, 0, 1, 6, BASE_LIGHT);
            }

            if !self.opening(EAST) {
                self.bx(7, 3, 1, 7, 3, 6, BASE_LIGHT);
                self.bx(7, 2, 1, 7, 2, 6, BASE_GRAY);
                self.bx(7, 1, 1, 7, 1, 6, BASE_LIGHT);
            }
        } else if self.p.design == 2 {
            self.bx(0, 1, 0, 0, 1, 7, BASE_LIGHT);
            self.bx(7, 1, 0, 7, 1, 7, BASE_LIGHT);
            self.bx(1, 1, 0, 6, 1, 0, BASE_LIGHT);
            self.bx(1, 1, 7, 6, 1, 7, BASE_LIGHT);
            self.bx(0, 2, 0, 0, 2, 7, BASE_BLACK);
            self.bx(7, 2, 0, 7, 2, 7, BASE_BLACK);
            self.bx(1, 2, 0, 6, 2, 0, BASE_BLACK);
            self.bx(1, 2, 7, 6, 2, 7, BASE_BLACK);
            self.bx(0, 3, 0, 0, 3, 7, BASE_LIGHT);
            self.bx(7, 3, 0, 7, 3, 7, BASE_LIGHT);
            self.bx(1, 3, 0, 6, 3, 0, BASE_LIGHT);
            self.bx(1, 3, 7, 6, 3, 7, BASE_LIGHT);
            self.bx(0, 1, 3, 0, 2, 4, BASE_BLACK);
            self.bx(7, 1, 3, 7, 2, 4, BASE_BLACK);
            self.bx(3, 1, 0, 4, 2, 0, BASE_BLACK);
            self.bx(3, 1, 7, 4, 2, 7, BASE_BLACK);
            if self.opening(SOUTH) {
                self.water(3, 1, 0, 4, 2, 0);
            }

            if self.opening(NORTH) {
                self.water(3, 1, 7, 4, 2, 7);
            }

            if self.opening(WEST) {
                self.water(0, 1, 3, 0, 2, 4);
            }

            if self.opening(EAST) {
                self.water(7, 1, 3, 7, 2, 4);
            }
        }

        if center_pillar {
            self.bx(3, 1, 3, 4, 1, 4, BASE_LIGHT);
            self.bx(3, 2, 3, 4, 2, 4, BASE_GRAY);
            self.bx(3, 3, 3, 4, 3, 4, BASE_LIGHT);
        }
    }

    fn simple_top(&mut self) {
        if self.room_y() > 0 {
            self.floor(0, 0, self.opening(DOWN));
        }

        if self.rooms[self.p.room].conn[UP].is_none() {
            self.on_fill(1, 4, 1, 6, 4, 6, BASE_GRAY);
        }

        for x in 1..=6 {
            for z in 1..=6 {
                if self.rng.range(0, 3) != 0 {
                    let y0 = 2 + if self.rng.range(0, 4) == 0 { 0 } else { 1 };
                    let wet_sponge = SPONGE;
                    self.bx(x, y0, z, x, 3, z, wet_sponge);
                }
            }
        }

        self.bx(0, 1, 0, 0, 1, 7, BASE_LIGHT);
        self.bx(7, 1, 0, 7, 1, 7, BASE_LIGHT);
        self.bx(1, 1, 0, 6, 1, 0, BASE_LIGHT);
        self.bx(1, 1, 7, 6, 1, 7, BASE_LIGHT);
        self.bx(0, 2, 0, 0, 2, 7, BASE_BLACK);
        self.bx(7, 2, 0, 7, 2, 7, BASE_BLACK);
        self.bx(1, 2, 0, 6, 2, 0, BASE_BLACK);
        self.bx(1, 2, 7, 6, 2, 7, BASE_BLACK);
        self.bx(0, 3, 0, 0, 3, 7, BASE_LIGHT);
        self.bx(7, 3, 0, 7, 3, 7, BASE_LIGHT);
        self.bx(1, 3, 0, 6, 3, 0, BASE_LIGHT);
        self.bx(1, 3, 7, 6, 3, 7, BASE_LIGHT);
        self.bx(0, 1, 3, 0, 2, 4, BASE_BLACK);
        self.bx(7, 1, 3, 7, 2, 4, BASE_BLACK);
        self.bx(3, 1, 0, 4, 2, 0, BASE_BLACK);
        self.bx(3, 1, 7, 4, 2, 7, BASE_BLACK);
        if self.opening(SOUTH) {
            self.water(3, 1, 0, 4, 2, 0);
        }
    }

    fn wing(&mut self) {
        if self.p.design == 0 {
            for i in 0..4 {
                self.bx(10 - i, 3 - i, 20 - i, 12 + i, 3 - i, 20, BASE_LIGHT);
            }

            self.bx(7, 0, 6, 15, 0, 16, BASE_LIGHT);
            self.bx(6, 0, 6, 6, 3, 20, BASE_LIGHT);
            self.bx(16, 0, 6, 16, 3, 20, BASE_LIGHT);
            self.bx(7, 1, 7, 7, 1, 20, BASE_LIGHT);
            self.bx(15, 1, 7, 15, 1, 20, BASE_LIGHT);
            self.bx(7, 1, 6, 9, 3, 6, BASE_LIGHT);
            self.bx(13, 1, 6, 15, 3, 6, BASE_LIGHT);
            self.bx(8, 1, 7, 9, 1, 7, BASE_LIGHT);
            self.bx(13, 1, 7, 14, 1, 7, BASE_LIGHT);
            self.bx(9, 0, 5, 13, 0, 5, BASE_LIGHT);
            self.bx(10, 0, 7, 12, 0, 7, BASE_BLACK);
            self.bx(8, 0, 10, 8, 0, 12, BASE_BLACK);
            self.bx(14, 0, 10, 14, 0, 12, BASE_BLACK);

            for z in (7..=18).rev().step_by(3) {
                self.put(6, 3, z, LAMP_BLOCK);
                self.put(16, 3, z, LAMP_BLOCK);
            }

            self.put(10, 0, 10, LAMP_BLOCK);
            self.put(12, 0, 10, LAMP_BLOCK);
            self.put(10, 0, 12, LAMP_BLOCK);
            self.put(12, 0, 12, LAMP_BLOCK);
            self.put(8, 3, 6, LAMP_BLOCK);
            self.put(14, 3, 6, LAMP_BLOCK);
            self.put(4, 2, 4, BASE_LIGHT);
            self.put(4, 1, 4, LAMP_BLOCK);
            self.put(4, 0, 4, BASE_LIGHT);
            self.put(18, 2, 4, BASE_LIGHT);
            self.put(18, 1, 4, LAMP_BLOCK);
            self.put(18, 0, 4, BASE_LIGHT);
            self.put(4, 2, 18, BASE_LIGHT);
            self.put(4, 1, 18, LAMP_BLOCK);
            self.put(4, 0, 18, BASE_LIGHT);
            self.put(18, 2, 18, BASE_LIGHT);
            self.put(18, 1, 18, LAMP_BLOCK);
            self.put(18, 0, 18, BASE_LIGHT);
            self.put(9, 7, 20, BASE_LIGHT);
            self.put(13, 7, 20, BASE_LIGHT);
            self.bx(6, 0, 21, 7, 4, 21, BASE_LIGHT);
            self.bx(15, 0, 21, 16, 4, 21, BASE_LIGHT);
            self.elder(11, 2, 16);
        } else if self.p.design == 1 {
            self.bx(9, 3, 18, 13, 3, 20, BASE_LIGHT);
            self.bx(9, 0, 18, 9, 2, 18, BASE_LIGHT);
            self.bx(13, 0, 18, 13, 2, 18, BASE_LIGHT);
            let mut x = 9;

            for _ in 0..2 {
                self.put(x, 6, 20, BASE_LIGHT);
                self.put(x, 5, 20, LAMP_BLOCK);
                self.put(x, 4, 20, BASE_LIGHT);
                x = 13;
            }

            self.bx(7, 3, 7, 15, 3, 14, BASE_LIGHT);
            let mut var14 = 10;

            for _ in 0..2 {
                self.bx(var14, 0, 10, var14, 6, 10, BASE_LIGHT);
                self.bx(var14, 0, 12, var14, 6, 12, BASE_LIGHT);
                self.put(var14, 0, 10, LAMP_BLOCK);
                self.put(var14, 0, 12, LAMP_BLOCK);
                self.put(var14, 4, 10, LAMP_BLOCK);
                self.put(var14, 4, 12, LAMP_BLOCK);
                var14 = 12;
            }

            var14 = 8;

            for _ in 0..2 {
                self.bx(var14, 0, 7, var14, 2, 7, BASE_LIGHT);
                self.bx(var14, 0, 14, var14, 2, 14, BASE_LIGHT);
                var14 = 14;
            }

            self.bx(8, 3, 8, 8, 3, 13, BASE_BLACK);
            self.bx(14, 3, 8, 14, 3, 13, BASE_BLACK);
            self.elder(11, 5, 13);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: crate::gen::Seed = crate::gen::Seed::current(20251);

    /// G87 : le monument de Minecraft — la grille de 46 salles toutes prises une fois (entree, tresor de huit, doubles
    /// de quatre et de deux, simples), toutes reliees a l'entree ; deux ailes, le pavillon, trois o-shachihoko ; les
    /// salles dans la boite du palais ; huit blocs d'or ; des kaimen ; l'eau autour, et rien au-dessus de la mer.
    #[test]
    fn the_monument_is_minecraft_s() {
        let sea = crate::sekai::structure_sea(SEED);
        let mut designs = [0; 3];
        for (cx, cz) in [(0, 0), (40, -7), (-13, 22), (5, 5), (-30, -30), (17, 3)] {
            let m = make(SEED, cx, cz, sea - 24);
            let b = m.pieces[0].bb;
            assert_eq!((b.x0, b.z0, b.x1 - b.x0, b.z1 - b.z0), (cx * 16 - 29, cz * 16 - 29, 57, 57));
            let size = |k: Kind| match k {
                Kind::Core => 8,
                Kind::DoubleXY | Kind::DoubleYZ => 4,
                Kind::DoubleX | Kind::DoubleY | Kind::DoubleZ => 2,
                Kind::Entry | Kind::Simple | Kind::SimpleTop => 1,
                _ => 0,
            };
            assert_eq!(m.pieces.iter().map(|p| size(p.kind)).sum::<i32>(), 46, "{:?}", m.pieces.iter().map(|p| p.kind).collect::<Vec<_>>());
            assert_eq!(m.pieces.iter().filter(|p| p.kind == Kind::Wing).count(), 2);
            assert_eq!(m.pieces.iter().filter(|p| p.kind == Kind::Penthouse).count(), 1);
            assert_eq!(m.elders.len(), 3);
            let mut rooms = m.rooms.clone();
            for (i, r) in m.rooms.iter().enumerate().filter(|(_, r)| r.index < 75) {
                assert!(r.claimed);
                assert!(find_source(&mut rooms, i, 100_000 + i as i32), "salle {} coupee de l'entree", r.index);
            }
            for p in &m.pieces[1..] {
                assert!(p.bb.x0 >= b.x0 && p.bb.x1 <= b.x1 && p.bb.z0 >= b.z0 && p.bb.z1 <= b.z1 && p.bb.y0 >= b.y0 && p.bb.y1 <= b.y1, "{p:?}");
            }
            for p in m.pieces.iter().filter(|p| p.kind == Kind::Simple) {
                designs[p.design as usize] += 1;
            }
            let all: Vec<B> = m.cells.values().flatten().filter(|(_, c)| c.how != How::Down).map(|(_, c)| c.b).collect();
            assert_eq!(all.iter().filter(|b| **b == GOLD_BLOCK).count(), 8);
            assert!(all.contains(&crate::ryugu::TORO));
            assert!(m.cells.values().flatten().all(|(p, c)| p[1] <= sea || c.b == AIR));
            assert!(m.cells.values().flatten().any(|(_, c)| c.how == How::Down));
            let wet = m.cells.values().flatten().filter(|(_, c)| c.b == crate::kaimen::NURE).count();
            let tops = m.pieces.iter().filter(|p| p.kind == Kind::SimpleTop).count();
            assert!(tops == 0 || wet > 0, "{tops} salles du haut, {wet} kaimen");
        }
        assert!(designs.iter().all(|d| *d > 0), "{designs:?}");
    }

    /// G87 : dans le monde, le Ryūgū-jō de la generation 4 a son tresor et ses o-shachihoko ou le dessin les met.
    #[test]
    fn the_monument_stands_in_the_deep_sea() {
        use crate::structures as st;
        let s = st::find(SEED, st::Kind::Ryugu, 0, 0, 3000).expect("un palais");
        let l = st::layout_of(SEED, &s).unwrap();
        let y0 = l.pieces[0].origin[1];
        let m = monument(SEED, s.x.div_euclid(16), s.z.div_euclid(16), y0);
        assert_eq!(m.pieces[0].bb.x0, s.x.div_euclid(16) * 16 - 29);
        let core = m.pieces.iter().find(|p| p.kind == Kind::Core).unwrap();
        let gold = core.world(7, 4, 7);
        let ch = crate::gen::generate(0, SEED, gold[0].div_euclid(16), gold[2].div_euclid(16));
        assert_eq!(ch.b[crate::chunk::idx(gold[0].rem_euclid(16) as usize, gold[1] as usize, gold[2].rem_euclid(16) as usize)], GOLD_BLOCK);
        let res = st::layout_residents(SEED, &l, s.x.div_euclid(16), s.z.div_euclid(16));
        let elders: Vec<_> = (s.x.div_euclid(16) - 3..=s.x.div_euclid(16) + 3)
            .flat_map(|cx| (s.z.div_euclid(16) - 3..=s.z.div_euclid(16) + 3).map(move |cz| (cx, cz)))
            .flat_map(|(cx, cz)| st::layout_residents(SEED, &l, cx, cz))
            .filter(|r| r.1 == crate::mobs::O_SHACHIHOKO)
            .collect();
        assert_eq!(elders.len(), 3, "{res:?}");
    }
}

//! Les galeries de mine de la génération 2 (MineshaftPieces de Minecraft) : une salle de départ au sol de terre, d'où
//! partent des couloirs de trois sur trois, étayés tous les cinq blocs de poteaux et d'une poutre, qui s'enchaînent en
//! couloirs, carrefours (parfois à deux étages) et descentes, jusqu'à huit pièces de profondeur et 80 blocs du départ.
//! Un couloir sur trois a ses rails, un sur vingt-trois est le repaire des jorōgumo (toiles serrées, stèle) ; des
//! daihachi à malle y attendent leur butin. Sous les badlands de Shigaraki, les galeries de keyaki remontent jusqu'au
//! jour (mineshaft_mesa).
use crate::blocks::{AIR, B, COBWEB, DIRT, RAIL, SPAWNER, TORCH};
use crate::chunk::{idx, Chunk, H};
use crate::util::{hash, Rng};
use crate::woods;

/// Ce qu'est une pièce.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Room,
    /// Un couloir : ses rails, son repaire de jorōgumo, ses sections de cinq.
    Corridor { rails: bool, spider: bool, sections: i32 },
    /// Un carrefour, à deux étages ou non.
    Crossing { tall: bool },
    /// Une descente de cinq marches.
    Stairs,
}

/// Une pièce : sa boîte (coins inclus, coordonnées du monde), sa direction (0 +x, 1 -x, 2 +z, 3 -z).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub kind: Kind,
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub dir: usize,
}

impl Piece {
    fn hits(&self, o: &Piece) -> bool {
        (0..3).all(|k| self.lo[k] <= o.hi[k] && self.hi[k] >= o.lo[k])
    }
    fn holds(&self, p: [i32; 3]) -> bool {
        (0..3).all(|k| (self.lo[k]..=self.hi[k]).contains(&p[k]))
    }
}

pub const DIRS: [[i32; 2]; 4] = [[1, 0], [-1, 0], [0, 1], [0, -1]];
/// La gauche et la droite de chaque direction.
const SIDES: [[usize; 2]; 4] = [[3, 2], [2, 3], [0, 1], [1, 0]];

/// Les galeries d'une mine.
#[derive(Clone, Debug, PartialEq)]
pub struct Mine {
    pub pieces: Vec<Piece>,
    pub mesa: bool,
    /// Les daihachi a malle (sur leurs rails ou non).
    pub carts: Vec<[i32; 3]>,
}

/// La boite d'une piece qui part de `p` (le milieu de son seuil, au sol) vers `dir`, de `len` de long, `w` de demi-largeur
/// et `h` de haut.
fn boxed(p: [i32; 3], dir: usize, len: i32, w: i32, h: i32) -> ([i32; 3], [i32; 3]) {
    let [a, b] = DIRS[dir];
    let end = [p[0] + a * (len - 1), p[2] + b * (len - 1)];
    let (x0, x1) = (p[0].min(end[0]) - w * (a == 0) as i32, p[0].max(end[0]) + w * (a == 0) as i32);
    let (z0, z1) = (p[2].min(end[1]) - w * (b == 0) as i32, p[2].max(end[1]) + w * (b == 0) as i32);
    ([x0, p[1], z0], [x1, p[1] + h - 1, z1])
}

struct Builder {
    rng: Rng,
    start: [i32; 3],
    out: Vec<Piece>,
    carts: Vec<[i32; 3]>,
}

impl Builder {
    fn fits(&self, p: &Piece) -> bool {
        p.lo[1] >= 3 && !self.out.iter().any(|o| o.hits(p))
    }

    /// Une piece au hasard au seuil `p` (createRandomShaftPiece) : un carrefour une fois sur cinq, une descente une fois
    /// sur dix, sinon un couloir.
    fn grow(&mut self, p: [i32; 3], dir: usize, depth: u32) {
        if depth > 8 || (p[0] - self.start[0]).abs() > 80 || (p[2] - self.start[2]).abs() > 80 {
            return;
        }
        let r = self.rng.range(0, 100);
        let [a, b] = DIRS[dir];
        if r >= 80 {
            let tall = self.rng.range(0, 4) == 0;
            let (lo, hi) = boxed(p, dir, 5, 2, if tall { 7 } else { 3 });
            let piece = Piece { kind: Kind::Crossing { tall }, lo, hi, dir };
            if !self.fits(&piece) {
                return;
            }
            self.out.push(piece);
            let mid = [p[0] + a * 2, p[1], p[2] + b * 2];
            let mut exits = vec![(dir, [p[0] + a * 5, p[1], p[2] + b * 5])];
            for s in SIDES[dir] {
                let [c, d] = DIRS[s];
                exits.push((s, [mid[0] + c * 3, p[1], mid[2] + d * 3]));
            }
            if tall {
                for (s, q) in exits.clone() {
                    exits.push((s, [q[0], q[1] + 4, q[2]]));
                }
            }
            for (s, q) in exits {
                if self.rng.range(0, 3) != 0 {
                    self.grow(q, s, depth + 1);
                }
            }
        } else if r >= 70 {
            let (lo, hi) = boxed([p[0], p[1] - 5, p[2]], dir, 9, 1, 8);
            let piece = Piece { kind: Kind::Stairs, lo, hi, dir };
            if !self.fits(&piece) {
                return;
            }
            self.out.push(piece);
            self.grow([p[0] + a * 9, p[1] - 5, p[2] + b * 9], dir, depth + 1);
        } else {
            // Le couloir : de quatre a deux sections, la plus longue qui tient (findCorridorSize).
            let want = self.rng.range(2, 5);
            let Some((sections, lo, hi)) = (1..=want).rev().map(|n| (n, boxed(p, dir, n * 5, 1, 3))).find(|(_, (lo, hi))| self.fits(&Piece { kind: Kind::Stairs, lo: *lo, hi: *hi, dir })).map(|(n, (lo, hi))| (n, lo, hi)) else { return };
            let rails = self.rng.range(0, 3) == 0;
            let spider = !rails && self.rng.range(0, 23) == 0;
            self.out.push(Piece { kind: Kind::Corridor { rails, spider, sections }, lo, hi, dir });
            let len = sections * 5;
            // Un daihachi a malle, une fois sur cent par section.
            for k in 0..sections {
                if self.rng.range(0, 100) == 0 {
                    let t = k * 5 + 2 + self.rng.range(-1, 2);
                    self.carts.push([p[0] + a * t, p[1], p[2] + b * t]);
                }
            }
            // La suite au bout : tout droit, a gauche ou a droite.
            let end = [p[0] + a * len, p[1], p[2] + b * len];
            let back = [p[0] + a * (len - 2), p[1], p[2] + b * (len - 2)];
            match self.rng.range(0, 4) {
                1 => {
                    let s = SIDES[dir][0];
                    self.grow([back[0] + DIRS[s][0] * 2, p[1], back[2] + DIRS[s][1] * 2], s, depth + 1);
                }
                2 => {
                    let s = SIDES[dir][1];
                    self.grow([back[0] + DIRS[s][0] * 2, p[1], back[2] + DIRS[s][1] * 2], s, depth + 1);
                }
                _ => self.grow(end, dir, depth + 1),
            }
            // Des embranchements sur les cotes, un sur cinq de chaque cote par section.
            if depth < 8 {
                for k in 0..sections - 1 {
                    let t = k * 5 + 3;
                    let at = [p[0] + a * t, p[1], p[2] + b * t];
                    match self.rng.range(0, 5) {
                        0 | 1 => {
                            let s = SIDES[dir][self.rng.range(0, 2) as usize];
                            self.grow([at[0] + DIRS[s][0] * 2, p[1], at[2] + DIRS[s][1] * 2], s, depth + 1);
                        }
                        _ => {}
                    }
                }
            }
        }
    }
}

/// Le plan de la mine qui part du chunk (cx, cz) : la salle de depart, puis les pieces ; ensuite le tout descend sous
/// la mer (moveBelowSeaLevel : son haut au plus dix blocs sous la mer) ou, a Shigaraki, monte vers le jour.
pub fn plan(seed: u32, cx: i32, cz: i32, sea: i32, mesa: bool) -> Mine {
    let mut rng = Rng::new(hash(cx, 1555, cz, seed) as u64 | 1 << 36);
    let (w, h, d) = (7 + rng.range(0, 6), 4 + rng.range(0, 6), 7 + rng.range(0, 6));
    let y = 114;
    let lo = [cx * 16 + 2, y, cz * 16 + 2];
    let room = Piece { kind: Kind::Room, lo, hi: [lo[0] + w - 1, y + h - 1, lo[2] + d - 1], dir: 0 };
    let mut b = Builder { rng, start: lo, out: vec![room], carts: Vec::new() };
    // Les sorties de la salle, sur ses quatre murs (MineShaftRoom.addChildren).
    for dir in 0..4 {
        let along = if dir < 2 { d } else { w };
        let mut k = 0;
        loop {
            k += b.rng.range(0, along.max(1));
            if k + 3 > along {
                break;
            }
            let fy = y + b.rng.range(0, (h - 2).max(1));
            let p = match dir {
                0 => [room.hi[0] + 1, fy, lo[2] + k + 1],
                1 => [lo[0] - 1, fy, lo[2] + k + 1],
                2 => [lo[0] + k + 1, fy, room.hi[2] + 1],
                _ => [lo[0] + k + 1, fy, lo[2] - 1],
            };
            b.grow(p, dir, 1);
            k += 4;
        }
    }
    let (y0, y1) = (b.out.iter().map(|p| p.lo[1]).min().unwrap(), b.out.iter().map(|p| p.hi[1]).max().unwrap());
    let shift = if mesa {
        // A Shigaraki, la salle de depart entre la mer et vingt blocs au-dessus.
        sea + b.rng.range(0, 21) - y
    } else {
        let top = sea - 10;
        let mut j = (y1 - y0) + 1 + 4;
        if j < top {
            j += b.rng.range(0, top - j);
        }
        j - y1
    };
    let mut pieces = b.out;
    for p in &mut pieces {
        p.lo[1] += shift;
        p.hi[1] += shift;
    }
    let carts = b.carts.iter().map(|c| [c[0], c[1] + shift, c[2]]).collect();
    Mine { pieces, mesa, carts }
}

/// Le plan, garde en memoire (un chunk le demande pour chaque mine qui le touche).
pub fn plan_cached(seed: u32, cx: i32, cz: i32, sea: i32, mesa: bool) -> std::rc::Rc<Mine> {
    type Key = (u32, i32, i32, i32, bool);
    thread_local! {
        static CACHE: std::cell::RefCell<std::collections::HashMap<Key, std::rc::Rc<Mine>>> = Default::default();
    }
    let key = (seed, cx, cz, sea, mesa);
    if let Some(m) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return m;
    }
    let m = std::rc::Rc::new(plan(seed, cx, cz, sea, mesa));
    CACHE.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(key, m.clone());
    });
    m
}

/// Une case d'une piece (coordonnees du monde), `None` si la piece la laisse. `r` : un tirage de la case.
pub fn cell(p: &Piece, q: [i32; 3], mesa: bool, r: u32) -> Option<(B, u8)> {
    if !p.holds(q) {
        return None;
    }
    let wood = if mesa { woods::KEYAKI } else { woods::HINOKI };
    let [x, y, z] = q;
    let [a, b] = DIRS[p.dir];
    // La position le long de la piece et en travers.
    let along = if a != 0 { (x - if a > 0 { p.lo[0] } else { p.hi[0] }).abs() } else { (z - if b > 0 { p.lo[2] } else { p.hi[2] }).abs() };
    let across = if a != 0 { z - (p.lo[2] + p.hi[2]) / 2 } else { x - (p.lo[0] + p.hi[0]) / 2 };
    let dy = y - p.lo[1];
    match p.kind {
        Kind::Room => Some(if dy == 0 { (DIRT, 0) } else { (AIR, 0) }),
        Kind::Crossing { tall } => {
            let corner = across.abs() == 1 && (along == 1 || along == 3);
            if corner && (!tall || dy != 3) {
                return Some((woods::planks(wood), 0));
            }
            Some((AIR, 0))
        }
        Kind::Stairs => {
            // Deux cases a plat en haut, cinq marches, deux cases a plat en bas.
            let floor = 5 - (along - 2).clamp(0, 5);
            if dy < floor || dy > floor + 2 {
                return None;
            }
            Some((AIR, 0))
        }
        Kind::Corridor { rails, spider, .. } => {
            let support = along % 5 == 2;
            if support {
                if dy == 2 {
                    return Some((woods::planks(wood), 0));
                }
                if across.abs() == 1 {
                    return Some((woods::fence(wood), 0));
                }
            }
            // La stele du repaire, au milieu du couloir.
            let len = (p.hi[0] - p.lo[0]).max(p.hi[2] - p.lo[2]) + 1;
            if spider && dy == 0 && across == 0 && along == len / 2 {
                return Some((SPAWNER, crate::mobs::JOROGUMO as u8));
            }
            // Les toiles : serrees dans le repaire, rares ailleurs (en haut).
            let web = if spider { r % 10 < 6 && !(dy == 0 && across == 0) } else { dy == 2 && r % 10 == 0 };
            if web {
                return Some((COBWEB, 0));
            }
            if rails && dy == 0 && across == 0 && r % 10 < 7 {
                return Some((RAIL, (a == 0) as u8));
            }
            if !spider && support && dy == 1 && across.abs() == 1 && r % 23 == 0 {
                return Some((TORCH, 0));
            }
            Some((AIR, 0))
        }
    }
}

/// Inscrit dans le chunk la part de la mine qui lui revient ; sous la mer et a l'air libre, les galeries ne creusent
/// pas l'eau ; un couloir au-dessus du vide se donne un plancher de planches.
pub fn build(c: &mut Chunk, mine: &Mine, cx: i32, cz: i32, seed: u32) {
    let (x0, z0) = (cx * 16, cz * 16);
    let wood = if mine.mesa { woods::KEYAKI } else { woods::HINOKI };
    for p in mine.pieces.iter().filter(|p| p.lo[0] <= x0 + 15 && p.hi[0] >= x0 && p.lo[2] <= z0 + 15 && p.hi[2] >= z0) {
        for x in p.lo[0].max(x0)..=p.hi[0].min(x0 + 15) {
            for z in p.lo[2].max(z0)..=p.hi[2].min(z0 + 15) {
                for y in p.lo[1].max(2)..=p.hi[1].min(H as i32 - 2) {
                    let r = hash(x, y, z, seed.wrapping_add(1555));
                    let Some((b, m)) = cell(p, [x, y, z], mine.mesa, r) else { continue };
                    let i = idx((x - x0) as usize, y as usize, (z - z0) as usize);
                    if matches!(c.b[i], crate::blocks::WATER | crate::blocks::LAVA) {
                        continue;
                    }
                    c.b[i] = b;
                    c.m[i] = m;
                    // Le plancher d'un couloir qui passe au-dessus du vide.
                    if y == p.lo[1] && matches!(p.kind, Kind::Corridor { .. }) && y > 2 {
                        let j = idx((x - x0) as usize, (y - 1) as usize, (z - z0) as usize);
                        if c.b[j] == AIR {
                            c.b[j] = woods::planks(wood);
                            c.m[j] = 0;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E7h : les galeries se ramifient sans se croiser, sous la mer, a 80 blocs au plus ; couloirs, carrefours, descentes,
    /// rails, repaires ; a Shigaraki, elles montent vers le jour.
    #[test]
    fn the_mines_branch_out() {
        let (mut corridors, mut crossings, mut stairs, mut rails, mut spiders, mut total) = (0, 0, 0, 0, 0, 0);
        for k in 0..60 {
            let m = plan(7 + k, k as i32 * 13, -(k as i32) * 7, 127, false);
            total += m.pieces.len();
            for (i, p) in m.pieces.iter().enumerate() {
                assert!(m.pieces[i + 1..].iter().all(|o| !o.hits(p)), "des pieces qui se chevauchent");
                assert!(p.hi[1] <= 117 && p.lo[1] >= 1, "{p:?}");
                match p.kind {
                    Kind::Corridor { rails: r, spider: s, .. } => {
                        corridors += 1;
                        rails += r as u32;
                        spiders += s as u32;
                    }
                    Kind::Crossing { .. } => crossings += 1,
                    Kind::Stairs => stairs += 1,
                    Kind::Room => {}
                }
                let s = m.pieces[0].lo;
                assert!((p.lo[0] - s[0]).abs() <= 100 && (p.lo[2] - s[2]).abs() <= 100);
            }
        }
        assert!(total / 60 >= 8, "{} pieces par mine", total / 60);
        assert!(crossings > 20 && stairs > 10 && corridors > 200, "{corridors} {crossings} {stairs}");
        assert!(rails * 5 > corridors && rails * 2 < corridors, "un sur trois : {rails} / {corridors}");
        assert!(spiders >= 2, "{spiders} repaires");
        // A Shigaraki, la salle de depart au-dessus de la mer.
        let m = plan(3, 0, 0, 127, true);
        assert!(m.pieces[0].lo[1] >= 127);
        // Un couloir : poteaux et poutre tous les cinq, des rails au milieu.
        let p = Piece { kind: Kind::Corridor { rails: true, spider: false, sections: 2 }, lo: [0, 50, -1], hi: [9, 52, 1], dir: 0 };
        assert_eq!(cell(&p, [2, 52, 0], false, 1), Some((woods::planks(woods::HINOKI), 0)));
        assert_eq!(cell(&p, [2, 50, 1], false, 1), Some((woods::fence(woods::HINOKI), 0)));
        assert_eq!(cell(&p, [4, 50, 0], false, 1), Some((RAIL, 0)));
    }
}

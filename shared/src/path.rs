//! Recherche de chemin des creatures qui marchent, sur le modele de Minecraft 26.3 (PathFinder,
//! WalkNodeEvaluator) : un A* sur les colonnes du monde, avec la forme reelle des blocs.
//!
//! - l'estimation de la distance restante est gonflee de moitie (x 1,5) : le chemin est trouve vite, pas
//!   forcement le plus court ;
//! - le nombre de cases examinees est borne (16 par bloc de portee de suivi : 560 pour un oni qui suit a
//!   35 blocs) ; si la cible n'est pas atteinte, le chemin mene au plus pres d'elle ;
//! - on avance dans les huit directions, sans couper les coins ; on monte d'un bloc (en sautant) ; on
//!   descend d'autant que la creature accepte de tomber ;
//! - l'eau coute 8 de plus (une creature terrestre l'evite), les abords de la lave et des cactus aussi ; la
//!   lave elle-meme est interdite.
use crate::blocks::{self, B};
use crate::physics::{d::overlaps, BlockSource};
use glam::DVec3;
use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};

/// Cout en plus des cases a eviter (comme les `PathType` de Minecraft).
const MALUS_WATER: f64 = 8.0;
const MALUS_DANGER: f64 = 8.0;
/// Elan de saut d'une creature : elle franchit un bloc.
const JUMP: f64 = 1.125;

/// Ce que cherche une creature.
pub struct Query {
    /// Demi-largeur et hauteur de la creature.
    pub hw: f64,
    pub h: f64,
    /// Cases examinees au plus.
    pub max_nodes: usize,
    /// Chute acceptee, en blocs.
    pub max_fall: i32,
    /// Longueur de chemin au plus.
    pub max_len: f64,
    /// Distance (de Manhattan, en blocs) a laquelle la cible est tenue pour atteinte.
    pub reach: i32,
    /// Elle passe les portes en bois fermees (l'oni qui les enfonce : GroundPathNavigation.setCanOpenDoors).
    pub doors: bool,
    /// G22 : le cout d'une case de neige poudreuse (PathType.POWDER_SNOW) : negatif, elle n'y entre pas (toutes les
    /// creatures) ; Kuraoni et le kodama y passent pour 8.
    pub powder: f64,
    /// G22 : elle pousse les portes de bois et d'akagane (le villageois, le karakuri : setCanOpenDoors).
    pub opens: bool,
}

/// Le cout de la neige poudreuse pour une creature (Mob.setPathfindingMalus, PathType.POWDER_SNOW).
pub fn powder_malus(kind: crate::mobs::Espece) -> f64 {
    if matches!(kind, crate::mobs::KURAONI | crate::mobs::KODAMA_MOB) { 8.0 } else { -1.0 }
}

#[derive(Clone, Copy, PartialEq)]
struct Open {
    f: f64,
    key: (i32, i32, i32),
}
impl Eq for Open {}
impl Ord for Open {
    fn cmp(&self, o: &Self) -> Ordering {
        o.f.total_cmp(&self.f).then_with(|| o.key.cmp(&self.key))
    }
}
impl PartialOrd for Open {
    fn partial_cmp(&self, o: &Self) -> Option<Ordering> {
        Some(self.cmp(o))
    }
}

struct Node {
    /// Hauteur exacte des pieds (le dessus d'un demi-bloc, d'une marche...).
    feet: f64,
    g: f64,
    walked: f64,
    from: Option<(i32, i32, i32)>,
    closed: bool,
}

fn cell_of(w: &impl BlockSource, x: i32, y: i32, z: i32) -> B {
    w.cell(x, y, z).map_or(blocks::STONE, |c| c.0)
}

/// Ce qu'une recherche a deja examine : une case n'est evaluee qu'une fois.
#[derive(Default)]
struct Memo {
    stand: HashMap<(i32, i32, i32), Option<f64>>,
    malus: HashMap<(i32, i32, i32), f64>,
}

impl Memo {
    fn stand(&mut self, w: &impl BlockSource, q: &Query, x: i32, y: i32, z: i32) -> Option<f64> {
        *self.stand.entry((x, y, z)).or_insert_with(|| stand(w, q, x, y, z))
    }

    fn malus(&mut self, w: &impl BlockSource, q: &Query, x: i32, y: i32, z: i32) -> f64 {
        *self.malus.entry((x, y, z)).or_insert_with(|| malus(w, x, y, z) + if powdered(w, q, x, y, z) { q.powder.max(0.0) } else { 0.0 })
    }
}

/// La creature, debout en (x, y, z), aurait-elle de la neige poudreuse autour du corps ?
fn powdered(w: &impl BlockSource, q: &Query, x: i32, y: i32, z: i32) -> bool {
    (0..q.h.ceil().max(1.0) as i32).any(|dy| cell_of(w, x, y + dy, z) == crate::kori::KONAYUKI)
}

/// Hauteur ou une creature tient debout dans la colonne (x, z), a partir de la case y : sur ce qui est
/// dessous, ou sur un demi-bloc ou une marche de la case meme. None si elle n'y tient pas.
fn stand(w: &impl BlockSource, q: &Query, x: i32, y: i32, z: i32) -> Option<f64> {
    let c = DVec3::new(x as f64 + 0.5, 0.0, z as f64 + 0.5);
    let b = cell_of(w, x, y, z);
    if b == blocks::LAVA || cell_of(w, x, y - 1, z) == blocks::LAVA {
        return None;
    }
    // Une porte fermee barre le passage, meme si son panneau laisse de la place dans la case.
    // L'oni qui enfonce les portes compte passer celles en bois.
    let closed = |y: i32| w.cell(x, y, z).is_some_and(|(b, m)| blocks::closed_door(b, m) && !(q.doors && b == blocks::DOOR) && !(q.opens && blocks::shape(b) == blocks::Shape::Door && b != blocks::IRON_DOOR));
    if closed(y) || closed(y + 1) {
        return None;
    }
    // G22 : la neige poudreuse lui est interdite (cout negatif).
    if q.powder < 0.0 && powdered(w, q, x, y, z) {
        return None;
    }
    // Dans l'eau, on nage : pas besoin d'appui.
    if matches!(b, blocks::WATER | crate::apport::NAPPE_PETROLE) {
        let p = DVec3::new(c.x, y as f64, c.z);
        return (!overlaps(w, p, q.hw, q.h)).then_some(y as f64);
    }
    for lift in [0.0, 0.5, 1.0] {
        let p = DVec3::new(c.x, y as f64 + lift, c.z);
        if !overlaps(w, p, q.hw, q.h) {
            let supported = overlaps(w, p - DVec3::Y * 0.06, q.hw, q.h) || cell_of(w, x, y - 1, z) == blocks::WATER;
            return supported.then_some(p.y);
        }
    }
    None
}

/// Cout en plus de la case ou se tiennent les pieds.
fn malus(w: &impl BlockSource, x: i32, y: i32, z: i32) -> f64 {
    if matches!(cell_of(w, x, y, z), blocks::WATER | crate::apport::NAPPE_PETROLE) {
        return MALUS_WATER;
    }
    for dz in -1..=1 {
        for dx in -1..=1 {
            for dy in -1..=1 {
                if matches!(cell_of(w, x + dx, y + dy, z + dz), blocks::LAVA | blocks::CACTUS | crate::apport::SAGUARO) {
                    return MALUS_DANGER;
                }
            }
        }
    }
    0.0
}

/// Les voisins ou l'on peut aller depuis une case : (case, hauteur des pieds).
fn neighbors(w: &impl BlockSource, q: &Query, memo: &mut Memo, key: (i32, i32, i32), feet: f64) -> Vec<((i32, i32, i32), f64)> {
    let (x, y, z) = key;
    let mut out = Vec::with_capacity(8);
    let mut straight = [None; 4];
    let dirs = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)];
    for (k, (dx, dz)) in dirs.into_iter().enumerate() {
        let (nx, nz) = (x + dx, z + dz);
        if k >= 4 {
            // En diagonale, seulement si les deux cotes sont libres a cette hauteur.
            let a = straight[if dx > 0 { 0 } else { 1 }];
            let b = straight[if dz > 0 { 2 } else { 3 }];
            let same = |s: Option<((i32, i32, i32), f64)>| s.is_some_and(|(c, f)| c.1 == y && (f - feet).abs() < 0.51);
            if !(same(a) && same(b)) {
                continue;
            }
        }
        let mut found = None;
        // Monter d'un bloc en sautant (s'il y a la place au-dessus de la tete), ou rester au meme niveau.
        for ny in [y + 1, y] {
            if let Some(f) = memo.stand(w, q, nx, ny, nz) {
                let up = f - feet;
                let head = DVec3::new(x as f64 + 0.5, feet + up.max(0.0), z as f64 + 0.5);
                if up <= JUMP && (up <= 0.6 || !overlaps(w, head, q.hw, q.h)) {
                    found = Some(((nx, ny, nz), f));
                    break;
                }
            }
        }
        // Sinon, descendre tant que la colonne est libre, sans tomber plus loin qu'accepte.
        if found.is_none() {
            for drop in 1..=q.max_fall + 1 {
                let ny = y - drop;
                let p = DVec3::new(nx as f64 + 0.5, ny as f64 + 1.0, nz as f64 + 0.5);
                if overlaps(w, p, q.hw, q.h.min(1.0)) {
                    break;
                }
                if let Some(f) = memo.stand(w, q, nx, ny, nz) {
                    if feet - f <= q.max_fall as f64 + 0.5 {
                        found = Some(((nx, ny, nz), f));
                    }
                    break;
                }
            }
        }
        if k < 4 {
            straight[k] = found;
        }
        if let Some(n) = found {
            out.push(n);
        }
    }
    out
}

thread_local! {
    /// n° 126 de l'audit Horizon : pendant un tick du serveur, ce qu'une recherche a examine sert aux suivantes (par
    /// taille de creature et facon de passer les portes et la neige) : cent creatures qui cherchent dans le meme
    /// coin n'evaluent chaque case qu'une fois. Oublie a la fin du tick (les blocs changent entre deux).
    static SHARED: std::cell::RefCell<Option<HashMap<[u64; 4], Memo>>> = const { std::cell::RefCell::new(None) };
}

/// Le partage des cases examinees, de la creation a la fin de la garde (un tick).
pub struct SharedTick;

impl SharedTick {
    pub fn begin() -> SharedTick {
        SHARED.with(|s| *s.borrow_mut() = Some(HashMap::new()));
        SharedTick
    }
}

impl Drop for SharedTick {
    fn drop(&mut self) {
        SHARED.with(|s| *s.borrow_mut() = None);
    }
}

/// Le chemin (positions des pieds, depart exclu) de `from` vers `to`, ou vers le plus pres de `to` que la
/// recherche ait atteint. None si la creature ne peut pas bouger d'ou elle est.
pub fn find(w: &impl BlockSource, q: &Query, from: DVec3, to: DVec3) -> Option<Vec<DVec3>> {
    let key = [q.hw.to_bits(), q.h.to_bits(), q.powder.to_bits(), q.doors as u64 | (q.opens as u64) << 1];
    let mut memo = SHARED.with(|s| s.borrow_mut().as_mut().and_then(|m| m.remove(&key))).unwrap_or_default();
    let found = find_in(w, q, from, to, &mut memo);
    // Pas plus de 200 000 cases gardees par sorte de creature.
    if memo.stand.len() < 200_000 {
        SHARED.with(|s| {
            if let Some(m) = s.borrow_mut().as_mut() {
                m.insert(key, memo);
            }
        });
    }
    found
}

fn find_in(w: &impl BlockSource, q: &Query, from: DVec3, to: DVec3, memo: &mut Memo) -> Option<Vec<DVec3>> {
    let start = (from.x.floor() as i32, (from.y + 0.01).floor() as i32, from.z.floor() as i32);
    let goal = (to.x.floor() as i32, (to.y + 0.01).floor() as i32, to.z.floor() as i32);
    let h = |k: (i32, i32, i32)| {
        let d = DVec3::new((k.0 - goal.0) as f64, (k.1 - goal.1) as f64, (k.2 - goal.2) as f64);
        d.length()
    };
    let mut nodes: HashMap<(i32, i32, i32), Node> = HashMap::new();
    let mut open = BinaryHeap::new();
    nodes.insert(start, Node { feet: from.y, g: 0.0, walked: 0.0, from: None, closed: false });
    open.push(Open { f: h(start), key: start });
    let mut best = (h(start), start);
    let mut reached = None;
    let mut count = 0;
    while let Some(Open { key, .. }) = open.pop() {
        count += 1;
        if count >= q.max_nodes {
            break;
        }
        let node = nodes.get_mut(&key)?;
        if node.closed {
            continue;
        }
        node.closed = true;
        let (feet, g, walked) = (node.feet, node.g, node.walked);
        let manhattan = (key.0 - goal.0).abs() + (key.1 - goal.1).abs() + (key.2 - goal.2).abs();
        if manhattan <= q.reach {
            reached = Some(key);
            break;
        }
        if h(key) < best.0 {
            best = (h(key), key);
        }
        if walked >= q.max_len {
            continue;
        }
        for (nk, nfeet) in neighbors(w, q, memo, key, feet) {
            let step = DVec3::new((nk.0 - key.0) as f64, nfeet - feet, (nk.2 - key.2) as f64).length();
            let ng = g + step + memo.malus(w, q, nk.0, nk.1, nk.2);
            let nwalked = walked + step;
            let better = nodes.get(&nk).is_none_or(|n| !n.closed && ng < n.g);
            if nwalked < q.max_len && better {
                nodes.insert(nk, Node { feet: nfeet, g: ng, walked: nwalked, from: Some(key), closed: false });
                open.push(Open { f: ng + h(nk) * 1.5, key: nk });
            }
        }
    }
    let end = reached.unwrap_or(best.1);
    let mut path = Vec::new();
    let mut k = end;
    while let Some(n) = nodes.get(&k) {
        let Some(prev) = n.from else { break };
        path.push(DVec3::new(k.0 as f64 + 0.5, n.feet, k.2 as f64 + 0.5));
        k = prev;
    }
    path.reverse();
    (!path.is_empty() || reached.is_some()).then_some(path)
}

/// Voit-on `to` depuis `from` ? Comme Minecraft, tout bloc qui arrete le corps arrete aussi le regard
/// (le verre compris) ; l'eau, l'herbe et les fleurs non.
pub fn sees(w: &impl BlockSource, from: DVec3, to: DVec3) -> bool {
    let d = to - from;
    let len = d.length();
    if len < 1e-6 {
        return true;
    }
    let dir = d / len;
    let mut cell = from.floor().as_ivec3();
    let end = to.floor().as_ivec3();
    let step = glam::IVec3::new(dir.x.signum() as i32, dir.y.signum() as i32, dir.z.signum() as i32);
    let next = |c: i32, s: i32, o: f64, v: f64| -> f64 {
        if v == 0.0 {
            f64::INFINITY
        } else {
            ((c + if s > 0 { 1 } else { 0 }) as f64 - o) / v
        }
    };
    let mut t = DVec3::new(next(cell.x, step.x, from.x, dir.x), next(cell.y, step.y, from.y, dir.y), next(cell.z, step.z, from.z, dir.z));
    let delta = DVec3::new((1.0 / dir.x).abs(), (1.0 / dir.y).abs(), (1.0 / dir.z).abs());
    for _ in 0..(len as usize * 3 + 8) {
        if cell == end {
            return true;
        }
        if t.x < t.y && t.x < t.z {
            if t.x > len {
                return true;
            }
            cell.x += step.x;
            t.x += delta.x;
        } else if t.y < t.z {
            if t.y > len {
                return true;
            }
            cell.y += step.y;
            t.y += delta.y;
        } else {
            if t.z > len {
                return true;
            }
            cell.z += step.z;
            t.z += delta.z;
        }
        match w.cell(cell.x, cell.y, cell.z) {
            Some((b, m)) if blocks::solid(b, m) => return false,
            None => return false,
            _ => {}
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un monde de test : un sol de pierre en y = 0, et des blocs poses a la main.
    struct Map(HashMap<(i32, i32, i32), B>);
    impl BlockSource for Map {
        fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
            Some((*self.0.get(&(x, y, z)).unwrap_or(&if y <= 0 { blocks::STONE } else { blocks::AIR }), 0))
        }
    }

    fn zombie() -> Query {
        Query { hw: 0.3, h: 1.95, max_nodes: 560, max_fall: 3, max_len: 64.0, reach: 0, doors: false, powder: -1.0, opens: false }
    }

    /// G22 : une creature contourne la neige poudreuse ; Kuraoni la traverse (cout 8).
    #[test]
    fn powder_snow_is_avoided() {
        let mut m = HashMap::new();
        for z in -3..=3 {
            for x in 3..=5 {
                m.insert((x, 1, z), crate::kori::KONAYUKI);
            }
        }
        let w = Map(m);
        let path = find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(8.5, 1.0, 0.5)).unwrap();
        assert!(path.iter().all(|p| w.cell(p.x.floor() as i32, 1, p.z.floor() as i32).unwrap().0 != crate::kori::KONAYUKI), "{path:?}");
        assert!(path.last().unwrap().distance(DVec3::new(8.5, 1.0, 0.5)) < 1.0);
        let oni = Query { powder: powder_malus(crate::mobs::KURAONI), ..zombie() };
        let path = find(&w, &oni, DVec3::new(0.5, 1.0, 0.5), DVec3::new(8.5, 1.0, 0.5)).unwrap();
        assert!(path.last().unwrap().distance(DVec3::new(8.5, 1.0, 0.5)) < 1.0);
        assert_eq!(powder_malus(crate::mobs::YAGI), -1.0);
    }

    #[test]
    fn walks_around_a_wall_and_climbs_one_block() {
        // Un mur de 3 de haut en x = 5, de z = -6 a 6 : il faut en faire le tour.
        let mut m = HashMap::new();
        for z in -6..=6 {
            for y in 1..=3 {
                m.insert((5, y, z), blocks::STONE);
            }
        }
        let w = Map(m);
        let path = find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(9.5, 1.0, 0.5)).unwrap();
        let last = *path.last().unwrap();
        assert_eq!((last.x, last.z), (9.5, 0.5), "le chemin arrive : {path:?}");
        assert!(path.iter().any(|p| p.z.abs() > 6.0), "il contourne le mur");
        // Une marche d'un bloc : on la monte.
        let mut m = HashMap::new();
        for x in 3..10 {
            m.insert((x, 1, 0), blocks::STONE);
        }
        let w = Map(m);
        let path = find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(6.5, 2.0, 0.5)).unwrap();
        assert_eq!(path.last().map(|p| p.y), Some(2.0));
    }

    #[test]
    fn avoids_lava_and_stops_near_an_unreachable_goal() {
        // Une riviere de lave en x = 3, sauf un pont en z = 4.
        let mut m = HashMap::new();
        for z in -8..=8 {
            if z != 4 {
                m.insert((3, 0, z), blocks::LAVA);
            }
        }
        let w = Map(m);
        let path = find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(6.5, 1.0, 0.5)).unwrap();
        let over_lava = |p: &DVec3| p.x.floor() as i32 == 3 && (-8..=8).contains(&(p.z.floor() as i32)) && p.z.floor() as i32 != 4;
        assert!(!path.iter().any(over_lava), "jamais sur la lave : {path:?}");
        assert_eq!(path.last().map(|p| (p.x, p.z)), Some((6.5, 0.5)));
        // Une cible enfermee : le chemin mene au plus pres.
        let mut m = HashMap::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                for y in 1..=4 {
                    if (dx, dz) != (0, 0) {
                        m.insert((10 + dx, y, dz), blocks::STONE);
                    }
                }
            }
        }
        let w = Map(m);
        let path = find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(10.5, 1.0, 0.5)).unwrap();
        let last = *path.last().unwrap();
        assert!(last.distance(DVec3::new(10.5, 1.0, 0.5)) < 2.5, "au plus pres : {last:?}");
    }

    /// Mesure, pas un vrai test : `cargo test --release -p shared -- --ignored --nocapture vitesse_chemin`.
    #[test]
    #[ignore]
    fn vitesse_chemin() {
        // Le pire cas : une cible enfermee, toutes les cases du budget sont examinees.
        let mut m = HashMap::new();
        for dx in -1..=1 {
            for dz in -1..=1 {
                for y in 1..=4 {
                    if (dx, dz) != (0, 0) {
                        m.insert((30 + dx, y, dz), blocks::STONE);
                    }
                }
            }
        }
        let w = Map(m);
        let t = std::time::Instant::now();
        for _ in 0..100 {
            find(&w, &zombie(), DVec3::new(0.5, 1.0, 0.5), DVec3::new(30.5, 1.0, 0.5));
        }
        println!("chemin de 560 cases : {:.3} ms", t.elapsed().as_secs_f64() * 10.0);
    }

    #[test]
    fn sight_is_stopped_by_walls_not_by_air() {
        let mut m = HashMap::new();
        m.insert((3, 2, 0), blocks::GLASS);
        let w = Map(m);
        assert!(sees(&w, DVec3::new(0.5, 2.5, 3.5), DVec3::new(6.5, 2.5, 3.5)));
        assert!(!sees(&w, DVec3::new(0.5, 2.5, 0.5), DVec3::new(6.5, 2.5, 0.5)), "le verre arrete le regard");
    }
}

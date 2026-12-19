//! Le terrain lointain (n° 45 a 54 de l'audit Horizon), comme Horizon le dessine : au-dela des vrais chunks, des
//! **cubes**, les memes blocs que de pres, a l'echelle des blocs ; de loin, on ne voit pas la difference.
//!
//! - Le monde se partage en tuiles carrees, par niveaux : au niveau `l`, une tuile fait `16 << l` blocs de cote et
//!   se partage en 16 x 16 cases de `1 << l` blocs (un bloc au niveau 0, un chunk au niveau 4, 4 194 304 blocs au
//!   niveau 22 : le monde entier). Une tuile se coupe en quatre tant qu'elle est a moins de huit fois sa taille de
//!   la camera (`plan`) : une case garde a peu pres la meme taille a l'ecran, pres comme loin. Au-dela de 1 024
//!   chunks, elle ne se coupe plus qu'a trois fois sa taille (le monde entier tient alors en quelques milliers de
//!   tuiles), et un anneau d'un chunk autour des vrais chunks est toujours au bloc pres.
//! - Chaque case est une colonne de piles de blocs (`Span` : de `min` a `max`, un bloc), de bas en haut, avec des
//!   trous d'air (sous un feuillage, par exemple). Les colonnes viennent :
//!   - pres (niveaux 0 a `DETAIL_LEVEL`, jusqu'a 1 024 blocs), des vrais chunks, generes a part (les arbres, les
//!     villages...) et resumes, puis reduits a la case (`reduce` : la ou une colonne de la case a un bloc, la case en
//!     a un, de la matiere la plus presente) ;
//!   - en attendant, et plus loin, de la graine directement (`sample_grid` : la hauteur du sol, ses blocs de surface,
//!     la mer, et des arbres places comme la generation les seme, en moyenne).
//! - Les faces vues (dessus, dessous, flancs contre l'air ou plus bas) deviennent des quads, fusionnes quand ils se
//!   touchent avec la meme apparence (`mesh`) ; la texture s'y repete bloc par bloc (le shader).
//! - Jamais de trou : tant qu'une tuile n'est pas prete, son ancetre pret le plus proche la remplace (`pick`) ; au
//!   bord d'une tuile, les flancs descendent un peu plus bas (une jupe) pour cacher les fentes entre deux niveaux.
//! - Jamais de saut (n° 50) : une tuile qui apparait se fond sur `FADE`, chunk par chunk, en trame fine fixee au
//!   terrain (`far_faded` dans le shader) ; celles qu'elle remplace restent entieres dessous jusqu'au bout, et une
//!   tuile que rien ne remplace s'efface de meme (`Far::fade`).
//!
//! - Ce que les joueurs ont change (n° 46, l'anneau lointain d'Horizon) : le serveur envoie, au-dela de la vue, les
//!   chunks qu'il a sauves (`ServerMsg::FarChunk`) ; leurs resumes passent avant ceux de la generation
//!   (`ChunkCache::edited`), et les tuiles fines qui les couvrent sont refaites (`Far::edited`). Plus loin que le
//!   detail (1 024 blocs), le terrain reste celui de la graine.
use shared::blocks::{self, Shape, AIR, B, GRASS, ICE, LAVA, SNOW, SNOW_LAYER, STONE, WATER};
use shared::chunk::{Chunk, H};
use shared::gen::{Pays, Seed};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use crate::lointain_disque::DiskCache;

/// Le temps qu'une tuile met a apparaitre (ou a s'effacer), comme Horizon.
pub const FADE: Duration = Duration::from_millis(600);

/// Cases par cote d'une tuile.
pub const CELLS: usize = 16;
/// Le niveau le plus grossier : une tuile de 16 << 22 blocs couvre le monde entier.
pub const MAX_LEVEL: u8 = 22;
/// Les niveaux dont les colonnes viennent des vrais chunks (cases de 1 a 4 blocs).
pub const DETAIL_LEVEL: u8 = 2;
/// Le plus loin, en chunks (comme Horizon : 4 194 304).
pub const MAX_CHUNKS: i64 = 1 << 22;
/// Au-dela (en blocs), les tuiles ne se coupent plus qu'a `WORLD_SPLIT` fois leur taille.
const WORLD_START: i64 = 1024 * 16;
const WORLD_SPLIT: i64 = 3;
/// Une tuile coupee le reste jusqu'a 5 % plus loin (pas de va-et-vient).
const RETURN: (i64, i64) = (20, 19);
/// Les resumes de chunks gardes (un resume : quelques Ko).
const CHUNK_CACHE: usize = 4096;
/// Les tuiles en cours sur les fils, au plus.
const IN_FLIGHT: usize = 24;

/// Une tuile : son niveau et sa place (en tuiles de ce niveau).
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Key {
    pub level: u8,
    pub x: i32,
    pub z: i32,
}

impl Key {
    /// Son cote, en blocs.
    pub fn size(self) -> i64 {
        16i64 << self.level
    }
    /// Le cote d'une case, en blocs.
    pub fn cell(self) -> i32 {
        1 << self.level
    }
    /// Son coin, en blocs du monde.
    pub fn origin(self) -> [i64; 2] {
        [self.x as i64 * self.size(), self.z as i64 * self.size()]
    }
    pub fn parent(self) -> Key {
        Key { level: self.level + 1, x: self.x.div_euclid(2), z: self.z.div_euclid(2) }
    }
    pub fn children(self) -> [Key; 4] {
        std::array::from_fn(|i| Key { level: self.level - 1, x: self.x * 2 + (i & 1) as i32, z: self.z * 2 + (i >> 1) as i32 })
    }
    /// Le carre de la distance a plat de la camera au point le plus proche de la tuile.
    pub fn reach(self, cam: [i64; 2]) -> i64 {
        let [x, z] = self.origin();
        let gap = |c: i64, lo: i64| (lo - c).max(c - lo - self.size()).max(0);
        gap(cam[0], x).pow(2) + gap(cam[1], z).pow(2)
    }
    /// La distance de la camera a la tuile, axe par axe (0 dedans).
    fn distance(self, cam: [i64; 2]) -> i64 {
        let [x, z] = self.origin();
        (x - cam[0]).max(cam[0] - x - self.size()).max(z - cam[1]).max(cam[1] - z - self.size()).max(0)
    }
}

/// Une pile de blocs d'une colonne : de `min` (compris) a `max` (non compris).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Span {
    pub min: i16,
    pub max: i16,
    pub b: B,
}

/// Une colonne : ses piles, de bas en haut, sans chevauchement.
pub type Column = Vec<Span>;

fn push(col: &mut Column, min: i32, max: i32, b: B) {
    if max <= min {
        return;
    }
    if let Some(last) = col.last_mut() {
        if last.max as i32 == min && last.b == b {
            last.max = max as i16;
            return;
        }
    }
    col.push(Span { min: min as i16, max: max as i16, b });
}

/// Ce qu'un bloc devient de loin : un cube de sa matiere, de l'eau, ou rien (l'air, les plantes, les petits objets).
fn far_block(b: B) -> Option<B> {
    match b {
        AIR => None,
        WATER | LAVA | ICE => Some(b),
        _ if shared::woods::is_leaves(b) => Some(b),
        _ => match blocks::shape(b) {
            Shape::Cube | Shape::Slab | Shape::Stairs => Some(b),
            _ => None,
        },
    }
}

/// Le bois et le feuillage : ce qui pousse sur le sol, pas le sol.
fn grows(b: B) -> bool {
    shared::woods::is_leaves(b) || shared::woods::is_log(b)
}

fn fluid(b: B) -> bool {
    b == WATER
}

/// Le resume d'un chunk genere : ses 256 colonnes (x + 16 z). Sous le sol, les grottes sont comblees (on ne les voit
/// pas de loin) ; a plus de 48 blocs sous le sol le plus bas du chunk, tout est de la pierre. Le plus bas du chunk,
/// pas celui de la colonne : ce qui depasse du sol, une falaise ou une tour batie (n° 46), garde ses blocs sur toute
/// sa hauteur.
pub fn summarize(c: &Chunk) -> Vec<Column> {
    let mut out = Vec::with_capacity(256);
    let solid_ground = |x: usize, y: usize, z: usize| {
        let b = c.get(x, y, z);
        far_block(b).is_some_and(|f| !grows(f) && !fluid(f) && f != LAVA) && !c.wet_at(x, y, z)
    };
    let low = (0..256).filter_map(|i| (0..=c.top(i % 16, i / 16).unwrap_or(0)).rev().find(|&y| solid_ground(i % 16, y, i / 16))).min().unwrap_or(0);
    let mut mat: Vec<Option<B>> = vec![None; H];
    for z in 0..16 {
        for x in 0..16 {
            let top = c.top(x, z).unwrap_or(0);
            for (y, m) in mat.iter_mut().enumerate().take(top + 1) {
                let b = c.get(x, y, z);
                *m = far_block(b).or_else(|| (b != AIR && c.wet_at(x, y, z)).then_some(WATER));
            }
            // Une couche de neige sur l'herbe : de loin, de l'herbe enneigee.
            for y in 1..=top {
                if c.get(x, y, z) == SNOW_LAYER && mat[y - 1] == Some(GRASS) {
                    mat[y - 1] = Some(SNOW);
                }
            }
            // Le sol : le premier bloc plein, ni bois ni feuillage ni liquide, en descendant.
            let ground = (0..=top).rev().find(|&y| mat[y].is_some_and(|b| !grows(b) && !fluid(b) && b != LAVA));
            let mut col = Column::new();
            let mut from = 0usize;
            if let Some(g) = ground {
                let deep = g.min(low).saturating_sub(48);
                push(&mut col, 0, deep as i32, STONE);
                let mut last = STONE;
                for (y, m) in mat.iter().enumerate().take(g + 1).skip(deep) {
                    let b = match m {
                        Some(b) if !fluid(*b) => *b,
                        _ => last,
                    };
                    last = b;
                    push(&mut col, y as i32, y as i32 + 1, b);
                }
                from = g + 1;
            }
            for (y, m) in mat.iter().enumerate().take(top + 1).skip(from) {
                if let Some(b) = m {
                    push(&mut col, y as i32, y as i32 + 1, *b);
                }
            }
            out.push(col);
        }
    }
    out
}

/// La colonne d'une case de plusieurs blocs, de leurs colonnes (comme `Column::reduced` d'Horizon) : la ou l'une
/// d'elles a un bloc, la case en a un, de la matiere que la plupart y ont. Un tronc seul sous un houppier le porte
/// encore : rien ne flotte.
pub fn reduce(cols: &[&[Span]]) -> Column {
    if cols.len() == 1 {
        return cols[0].to_vec();
    }
    let mut events: Vec<(i16, B, i32)> = Vec::new();
    for c in cols {
        for s in c.iter() {
            events.push((s.min, s.b, 1));
            events.push((s.max, s.b, -1));
        }
    }
    events.sort_unstable_by_key(|e| e.0);
    let mut votes: Vec<(B, i32)> = Vec::new();
    let mut out = Column::new();
    let mut bottom = i16::MIN;
    let mut occupied = 0;
    for &(y, b, change) in &events {
        if bottom < y && occupied > 0 {
            // La matiere la plus presente ; a egalite, le solide plutot que l'eau, puis le plus petit numero.
            if let Some(&(m, _)) = votes.iter().filter(|v| v.1 > 0).max_by_key(|v| (v.1, !fluid(v.0), std::cmp::Reverse(v.0))) {
                push(&mut out, bottom as i32, y as i32, m);
            }
        }
        bottom = y;
        occupied += change;
        match votes.iter_mut().find(|v| v.0 == b) {
            Some(v) => v.1 += change,
            None => votes.push((b, change)),
        }
    }
    out
}

/// Un nombre au hasard, toujours le meme pour une graine et une place.
fn hash(seed: u64, x: i32, z: i32) -> u64 {
    let mut n = seed ^ (x as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15) ^ (z as u64).wrapping_mul(0xd1b5_4a32_d192_ed03);
    n = (n ^ n >> 30).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ n >> 27).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ n >> 31
}

fn unit(n: u64) -> f64 {
    n as u32 as f64 / u32::MAX as f64
}

/// La hauteur et le rayon du houppier d'une forme d'arbre (`shared::trees`), a peu pres.
fn tree_size(kind: shared::trees::Forme) -> (i32, i32) {
    use shared::trees as tr;
    if let Some(t) = shared::trees::taille(kind) {
        return t;
    }
    match kind {
        tr::GREAT_HINOKI => (11, 4),
        tr::MARSH_HINOKI => (7, 3),
        tr::SHIRAKABA => (7, 2),
        tr::TALL_SHIRAKABA => (10, 2),
        tr::SUGI => (9, 3),
        tr::SLIM_SUGI => (11, 2),
        tr::GIANT_SUGI => (26, 5),
        tr::GIANT_SLIM_SUGI => (26, 4),
        tr::KUSU => (9, 3),
        tr::GIANT_KUSU => (22, 6),
        tr::KUSU_BUSH => (2, 2),
        tr::MATSU | tr::KEYAKI | tr::YANAGI => (8, 4),
        tr::HIRUGI => (8, 3),
        tr::TALL_HIRUGI => (12, 4),
        tr::SAKURA => (8, 4),
        tr::KAEDE | tr::KAEDE_ORANGE | tr::KAEDE_GOLD => (10, 2),
        _ => (6, 2),
    }
}

/// Les arbres d'une case (comme la vegetation des tuiles lointaines d'Horizon) : places comme la generation les
/// seme, en moyenne (`shared::gen::wood` : les formes et leur nombre par colonne). Sur une case de 8 blocs et plus,
/// un arbre type de son bois la remplit, selon la part du sol que le bois couvre ; plus fine, chaque arbre a sa
/// place, sur une grille de 4 blocs.
fn trees(seed: Seed, col: &mut Column, x: i32, z: i32, w: i32, ground: i32, pays: Pays) {
    // Les arbres du Japon suivent ses bois ; ceux d'un autre pays, sa contree.
    let (tries, mix) = match shared::terre::sol(seed.terre) {
        Some(s) => (s.arbres)(pays),
        None => match shared::gen::wood(seed, x + w / 2, z + w / 2, pays.family()) {
            Some(wood) => (wood.tries, wood.mix),
            None => return,
        },
    };
    let real = |m: &&(shared::trees::Forme, u32)| m.0 < shared::trees::KINDS || m.0 >= shared::trees::AILLEURS;
    let total: u32 = mix.iter().filter(real).map(|m| m.1).sum();
    let all: u32 = mix.iter().map(|m| m.1).sum();
    if total == 0 || all == 0 {
        return;
    }
    // Les arbres par colonne (les essais qui donnent un arbre).
    let density = tries as f64 / 10_000.0 * total as f64 / all as f64;
    let choose = |n: u64| -> shared::trees::Forme {
        let mut k = (unit(n) * total as f64) as u32;
        for &(kind, weight) in mix.iter().filter(real) {
            if k < weight {
                return kind;
            }
            k -= weight;
        }
        mix[0].0
    };
    let s = seed.n as u64 ^ 0x7ee5_f00d;
    let mut best: Option<(i32, i32, shared::trees::Forme, bool)> = None;
    if w >= 8 {
        let n = hash(s, x.div_euclid(w), z.div_euclid(w));
        let kind = choose(n.rotate_left(17));
        let (height, radius) = tree_size(kind);
        let cover = 1.0 - (-density * std::f64::consts::PI * (radius * radius) as f64).exp();
        if unit(n) < cover {
            let top = ground + 1 + height;
            best = Some((top, (top - 2 * radius).max(ground + 2), kind, true));
        }
    } else {
        let r = 6;
        for cz in (z - r).div_euclid(4)..=(z + w + r).div_euclid(4) {
            for cx in (x - r).div_euclid(4)..=(x + w + r).div_euclid(4) {
                let n = hash(s, cx, cz);
                if unit(n) >= (density * 16.0).min(1.0) {
                    continue;
                }
                let kind = choose(n.rotate_left(21));
                let (height, radius) = tree_size(kind);
                let tx = cx * 4 + ((n >> 32) & 3) as i32;
                let tz = cz * 4 + ((n >> 34) & 3) as i32;
                // La distance du tronc a la case (0 dedans).
                let dx = (x - tx).max(tx - (x + w - 1)).max(0);
                let dz = (z - tz).max(tz - (z + w - 1)).max(0);
                let d2 = dx * dx + dz * dz;
                if d2 > radius * radius {
                    continue;
                }
                let height = height + ((n >> 40) % 3) as i32 - 1;
                let cap = (((radius * radius - d2) as f32).sqrt().ceil() as i32).min(2);
                let top = ground + 1 + height + cap - 1;
                let bottom = ground + 1 + height - radius;
                let inside = dx == 0 && dz == 0;
                if best.is_none_or(|b| top > b.0) {
                    best = Some((top, bottom, kind, inside));
                }
            }
        }
    }
    if let Some((top, bottom, kind, trunk)) = best {
        let e = shared::trees::essence(kind);
        // Plus large qu'un bloc, un houppier dont le tronc est ailleurs descend jusqu'au sol (comme `reduce` le
        // ferait des vrais chunks) : un houppier sur du vide se verrait de loin comme une boite en l'air.
        let bottom = if trunk || w == 1 { bottom.max(ground + 2) } else { ground + 1 };
        if trunk {
            push(col, ground + 1, bottom, shared::woods::log(e));
        }
        push(col, bottom, top.max(bottom + 1), shared::woods::leaves(e));
    }
}

/// Une case de `w` blocs echantillonnee de la graine, en son milieu : sa colonne. `(h, pays)` : le sol et le pays au
/// milieu (deja lus) ; `steep` : la pente y est raide (la roche nue des montagnes).
fn sampled(seed: Seed, x: i32, z: i32, w: i32, (h, pays): (i32, Pays), steep: bool) -> Column {
    let (cx, cz) = (x + w / 2, z + w / 2);
    let (mut top, filler, fill) = shared::gen::ground_of(seed, cx, cz, h, pays, steep);
    let sea = seed.sea();
    // L'herbe sous la neige des pays froids.
    if top == GRASS && h >= sea && shared::gen::temperature_at(seed, pays, cx, h + 1, cz) < shared::pays::FREEZING {
        top = SNOW;
    }
    let mut col = Column::new();
    let fill = fill.max(1);
    push(&mut col, 0, h - fill + 1, STONE);
    push(&mut col, h - fill + 1, h, filler);
    push(&mut col, h, h + 1, top);
    if h < sea {
        let frozen = shared::gen::temperature_at(seed, pays, cx, sea, cz) < shared::pays::FREEZING;
        push(&mut col, h + 1, sea + 1 - frozen as i32, WATER);
        if frozen {
            push(&mut col, sea, sea + 1, ICE);
        }
    } else if matches!(top, GRASS | SNOW | blocks::DIRT) || (blocks::shape(top) == Shape::Cube && !matches!(top, blocks::SAND | STONE | blocks::GRAVEL)) {
        trees(seed, &mut col, x, z, w, h, pays);
    }
    col
}

/// Les colonnes d'une tuile et de sa bordure : (CELLS + 2)², la case (x, z) de -1 a 16 en `(z + 1) * 18 + x + 1`.
pub type Grid = Vec<Column>;
pub const SIDE: usize = CELLS + 2;

/// Les colonnes d'une tuile, echantillonnees de la graine.
pub fn sample_grid(seed: Seed, key: Key) -> Grid {
    let w = key.cell();
    let [ox, oz] = key.origin();
    let corner = |x: usize, z: usize| (clamp_i32(ox + (x as i64 - 1) * w as i64), clamp_i32(oz + (z as i64 - 1) * w as i64));
    let hp: Vec<(i32, Pays)> = (0..SIDE * SIDE)
        .map(|i| {
            let (wx, wz) = corner(i % SIDE, i / SIDE);
            shared::gen::column_pays(seed, wx + w / 2, wz + w / 2)
        })
        .collect();
    (0..SIDE * SIDE)
        .map(|i| {
            let (x, z) = (i % SIDE, i / SIDE);
            let at = |dx: i32, dz: i32| hp[((z as i32 + dz).clamp(0, SIDE as i32 - 1) * SIDE as i32 + (x as i32 + dx).clamp(0, SIDE as i32 - 1)) as usize].0;
            // La pente raide de Minecraft (4 blocs de denivele sur 2), ici d'une case a ses voisines.
            let steep = (at(0, 1) - at(0, -1)) as f32 >= 4.0 * w as f32 || (at(-1, 0) - at(1, 0)) as f32 >= 4.0 * w as f32;
            let (wx, wz) = corner(x, z);
            sampled(seed, wx, wz, w, hp[i], steep)
        })
        .collect()
}

fn clamp_i32(v: i64) -> i32 {
    v.clamp(i32::MIN as i64 / 2, i32::MAX as i64 / 2) as i32
}

/// Les resumes des chunks generes pour le terrain lointain, partages par les fils (les plus anciens partent).
#[derive(Default)]
pub struct ChunkCache {
    map: HashMap<(i32, i32), Arc<Vec<Column>>>,
    order: VecDeque<(i32, i32)>,
    /// n° 46 : les resumes des chunks que le serveur a envoyes au loin (changes par le monde) : ils passent avant
    /// ceux de la generation, et ne partent jamais (ni du cache, ni quand le terrain lointain s'arrete).
    edited: HashMap<(i32, i32), Arc<Vec<Column>>>,
}

impl ChunkCache {
    fn get(&self, k: (i32, i32)) -> Option<Arc<Vec<Column>>> {
        self.edited.get(&k).or_else(|| self.map.get(&k)).cloned()
    }
    fn put(&mut self, k: (i32, i32), v: Arc<Vec<Column>>) {
        if self.map.insert(k, v).is_none() {
            self.order.push_back(k);
        }
        while self.map.len() > CHUNK_CACHE {
            if let Some(o) = self.order.pop_front() {
                self.map.remove(&o);
            }
        }
    }
}

/// Le resume d'un chunk : du cache, du disque (n° 51), ou genere (une vingtaine de millisecondes) et garde.
fn chunk_summary(seed: Seed, cache: &Mutex<ChunkCache>, disk: Option<&DiskCache>, k: (i32, i32)) -> Arc<Vec<Column>> {
    if let Some(s) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(k) {
        return s;
    }
    let s = match disk.and_then(|d| d.get(k.0, k.1)).filter(|c| c.len() == 256) {
        Some(c) => Arc::new(c),
        None => {
            let s = Arc::new(summarize(&shared::gen::generate(0, seed, k.0, k.1)));
            if let Some(d) = disk {
                d.put(k.0, k.1, &s);
            }
            s
        }
    };
    cache.lock().unwrap_or_else(|e| e.into_inner()).put(k, s.clone());
    s
}

/// Les colonnes d'une tuile fine (niveau 0 a `DETAIL_LEVEL`), des vrais chunks : ceux de la tuile sont generes ; la
/// bordure vient des chunks voisins deja faits, sinon de la graine.
pub fn detail_grid(seed: Seed, key: Key, cache: &Mutex<ChunkCache>, disk: Option<&DiskCache>) -> Grid {
    let w = key.cell();
    let [ox, oz] = key.origin();
    let (ox, oz) = (ox as i32, oz as i32);
    let n = (key.size() / 16) as i32;
    let (c0x, c0z) = (ox.div_euclid(16), oz.div_euclid(16));
    let mine: HashMap<(i32, i32), Arc<Vec<Column>>> = (0..n * n).map(|i| (c0x + i % n, c0z + i / n)).map(|k| (k, chunk_summary(seed, cache, disk, k))).collect();
    let mut border: Option<Grid> = None;
    (0..SIDE * SIDE)
        .map(|i| {
            let (x, z) = ((i % SIDE) as i32 - 1, (i / SIDE) as i32 - 1);
            let (wx, wz) = (ox + x * w, oz + z * w);
            let ck = (wx.div_euclid(16), wz.div_euclid(16));
            let sum = mine.get(&ck).cloned().or_else(|| cache.lock().unwrap_or_else(|e| e.into_inner()).get(ck));
            match sum {
                Some(s) => {
                    let (lx, lz) = (wx.rem_euclid(16), wz.rem_euclid(16));
                    let cols: Vec<&[Span]> = (0..w * w).map(|j| s[((lz + j / w) * 16 + lx + j % w) as usize].as_slice()).collect();
                    reduce(&cols)
                }
                None => border.get_or_insert_with(|| sample_grid(seed, key))[i].clone(),
            }
        })
        .collect()
}

/// Un quad du terrain lointain, tel que la carte le lit (20 octets, une instance par quad) :
/// - `a` : x, z, largeur en x, profondeur en z, en cases de la tuile (0 pour l'axe d'un flanc) ;
/// - `y` : bas et haut, en huitiemes de bloc (egaux pour un dessus ou un dessous) ;
/// - `tile` : la tuile de l'atlas ; `info` : la face (bits 0 a 2, les numeros de `mesh::FACES`), la bordure d'herbe
///   (8), la texture qui tourne (16), l'eau (32), la lave (64), la lumiere du ciel (bits 8 a 11) ;
/// - `tint` : la teinte du pays (128 = telle quelle) ; `slot` : la place de la tuile (son coin) dans la carte.
#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FarQuad {
    pub a: [u8; 4],
    pub y: [i16; 2],
    pub tile: u16,
    pub info: u16,
    pub tint: [u8; 4],
    pub slot: u32,
}

pub const GRASS_SIDE: u16 = 8;
pub const TURN: u16 = 16;
pub const FLUID: u16 = 32;
pub const GLOW: u16 = 64;

/// Le maillage d'une tuile : ses quads opaques, ceux de l'eau, et sa hauteur (bas, haut) en blocs.
#[derive(Default, Clone)]
pub struct Mesh {
    pub solid: Vec<FarQuad>,
    pub water: Vec<FarQuad>,
    pub y: (i32, i32),
    /// Les quads opaques sont ranges par direction, dans l'ordre de `FACE_ORDER` : combien de chacune.
    pub faces: [u32; 6],
}

/// L'ordre des directions des quads opaques d'une tuile (n° de `mesh::FACES`) : dessous, +x, +z, dessus, -z, -x.
/// Une tuile vue de loin montre son dessus, une face x et une face z : ce qu'elle montre se suit le plus souvent
/// (une ou deux plages a dessiner), le reste n'est pas envoye (comme Horizon).
pub const FACE_ORDER: [u8; 6] = [3, 0, 4, 2, 5, 1];

/// Les teintes d'une case : herbe, feuillage, eau (128 = la couleur de la plaine), par pas de 4.
type Tints = [[u8; 4]; 3];

fn tints(seed: Seed, x: i32, z: i32) -> Tints {
    let p = shared::gen::pays_at(seed, x, z);
    let refs = [Pays::Plains.grass_color(), Pays::Plains.foliage_color(), Pays::Plains.water_color()];
    let cols = [p.grass_color(), p.foliage_color(), p.water_color()];
    std::array::from_fn(|k| {
        let c = |i: usize| ((cols[k][i] as f32 / refs[k][i].max(1) as f32 * 128.0 / 4.0).round() * 4.0).clamp(0.0, 252.0) as u8;
        [c(0), c(1), c(2), 255]
    })
}

/// Cache-t-il `b` (pose juste a cote, ou dessus) ? Le plein cache tout ; l'eau ne cache que l'eau.
fn hides(by: B, b: B) -> bool {
    if fluid(by) {
        fluid(b)
    } else {
        true
    }
}

/// Une face a dessiner, avant fusion : sa sorte (les rectangles a part).
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct FaceKey {
    face: u8,
    plane: i32,
    tile: u16,
    info: u16,
    tint: [u8; 4],
    water: bool,
}

/// Les faces de cote : (face, dx, dz) ; +x, -x, +z, -z (les numeros de `mesh::FACES`).
const SIDES: [(u8, i32, i32); 4] = [(0, 1, 0), (1, -1, 0), (4, 0, 1), (5, 0, -1)];

/// A partir de ce niveau, une case fait 64 blocs ou plus : on n'y distingue plus les couches du sol, une colonne
/// n'est plus que sa surface (comme Horizon).
pub const HEIGHTMAP_LEVEL: u8 = 6;

/// Une colonne reduite a sa surface : son plus haut bloc plein descendu jusqu'au bas de la colonne (les flancs vers
/// les voisines plus basses sont alors une seule face, de la matiere de la surface), et l'eau par-dessus.
fn heightmap(col: &[Span]) -> Column {
    let Some((top, below)) = col.split_last() else { return Column::new() };
    let bottom = col[0].min;
    if !fluid(top.b) {
        return vec![Span { min: bottom, ..*top }];
    }
    match below.iter().rev().find(|s| !fluid(s.b)) {
        Some(bed) => vec![Span { min: bottom, ..*bed }, Span { min: bed.max, ..*top }],
        None => vec![*top],
    }
}

/// Fait le maillage d'une tuile de ses colonnes (et de leur bordure).
pub fn mesh(seed: Seed, key: Key, grid: &Grid) -> Mesh {
    let flat: Grid;
    let grid = if key.level >= HEIGHTMAP_LEVEL {
        flat = grid.iter().map(|c| heightmap(c)).collect();
        &flat
    } else {
        grid
    };
    let w = key.cell();
    let [ox, oz] = key.origin();
    let at = |x: i32, z: i32| &grid[((z + 1) * SIDE as i32 + x + 1) as usize];
    let mut faces: HashMap<FaceKey, Vec<[i32; 4]>> = HashMap::new();
    let mut ylo = i32::MAX;
    let mut yhi = i32::MIN;
    // La jupe du bord : les flancs du bord descendent jusqu'a cette profondeur sous la bordure.
    let skirt = (3 * w + 4).min(256) as i16;
    for z in 0..CELLS as i32 {
        for x in 0..CELLS as i32 {
            let col = at(x, z);
            if col.is_empty() {
                continue;
            }
            let t = tints(seed, clamp_i32(ox + (x * w + w / 2) as i64), clamp_i32(oz + (z * w + w / 2) as i64));
            ylo = ylo.min(col[0].min as i32);
            yhi = yhi.max(col.last().map_or(0, |s| s.max as i32));
            for (i, s) in col.iter().enumerate() {
                let water = fluid(s.b);
                let above = col.get(i + 1);
                let top_open = !above.is_some_and(|a| a.min == s.max && hides(a.b, s.b));
                let look = |f: u8| appearance(s.b, f, &t);
                if top_open {
                    let (tile, info, mut tint) = look(2);
                    // L'eau a l'air libre est un peu plus basse que son bloc (comme de pres), et sa profondeur (en
                    // paliers : 1, 2, 4, 8, 16 blocs) l'assombrit comme de pres.
                    if water {
                        let deep = (s.max - s.min).clamp(1, 16) as u8;
                        tint[3] = 1 << (7 - deep.leading_zeros().min(7)).min(4);
                    }
                    let plane = s.max as i32 * 8 - if water { 1 } else { 0 };
                    faces.entry(FaceKey { face: 2, plane, tile, info, tint, water }).or_default().push([x, z, x + 1, z + 1]);
                }
                let below = if i > 0 { Some(col[i - 1]) } else { None };
                if i > 0 && !below.is_some_and(|b| b.max == s.min && hides(b.b, s.b)) {
                    let (tile, info, tint) = look(3);
                    faces.entry(FaceKey { face: 3, plane: s.min as i32 * 8, tile, info, tint, water }).or_default().push([x, z, x + 1, z + 1]);
                }
                let top8 = if water && top_open { s.max as i32 * 8 - 1 } else { s.max as i32 * 8 };
                for &(face, dx, dz) in &SIDES {
                    let (nx, nz) = (x + dx, z + dz);
                    let edge = !(0..CELLS as i32).contains(&nx) || !(0..CELLS as i32).contains(&nz);
                    let nb = at(nx, nz);
                    // Les intervalles de la pile que la voisine ne cache pas.
                    let mut floor = s.min;
                    let mut open: Vec<(i16, i16)> = Vec::new();
                    for n in nb.iter() {
                        let nmax = if edge && !fluid(n.b) { n.max.saturating_sub(skirt).max(n.min) } else { n.max };
                        if nmax <= floor || n.min >= s.max || !hides(n.b, s.b) {
                            continue;
                        }
                        if floor < n.min {
                            open.push((floor, n.min.min(s.max)));
                        }
                        floor = floor.max(nmax);
                        if floor >= s.max {
                            break;
                        }
                    }
                    if floor < s.max {
                        open.push((floor, s.max));
                    }
                    if open.is_empty() {
                        continue;
                    }
                    let (tile, info, tint) = look(face);
                    // Le plan de la face, en cases ; et sa place le long de lui.
                    let (plane, u) = match face {
                        0 => (x + 1, z),
                        1 => (x, z),
                        4 => (z + 1, x),
                        _ => (z, x),
                    };
                    let list = faces.entry(FaceKey { face, plane, tile, info, tint, water }).or_default();
                    for (a, b) in open {
                        let b8 = if b == s.max { top8 } else { b as i32 * 8 };
                        if b8 > a as i32 * 8 {
                            list.push([u, a as i32 * 8, u + 1, b8]);
                        }
                    }
                }
            }
        }
    }
    let mut out = Mesh { y: (ylo.min(yhi), yhi.max(ylo)), ..Default::default() };
    let mut faces: Vec<(FaceKey, Vec<[i32; 4]>)> = faces.into_iter().collect();
    faces.sort_by_key(|(k, _)| (k.water, FACE_ORDER.iter().position(|&f| f == k.face)));
    for (k, mut rects) in faces {
        merge(&mut rects);
        if !k.water {
            if let Some(i) = FACE_ORDER.iter().position(|&f| f == k.face) {
                out.faces[i] += rects.len() as u32;
            }
        }
        let list = if k.water { &mut out.water } else { &mut out.solid };
        for r in rects {
            let (a, y) = match k.face {
                2 | 3 => ([r[0] as u8, r[1] as u8, (r[2] - r[0]) as u8, (r[3] - r[1]) as u8], [k.plane as i16, k.plane as i16]),
                0 | 1 => ([k.plane as u8, r[0] as u8, 0, (r[2] - r[0]) as u8], [r[1] as i16, r[3] as i16]),
                _ => ([r[0] as u8, k.plane as u8, (r[2] - r[0]) as u8, 0], [r[1] as i16, r[3] as i16]),
            };
            list.push(FarQuad { a, y, tile: k.tile, info: k.info | k.face as u16, tint: k.tint, slot: 0 });
        }
    }
    out
}

/// L'apparence d'une face d'un bloc : sa tuile, ses marques, sa teinte.
fn appearance(b: B, f: u8, t: &Tints) -> (u16, u16, [u8; 4]) {
    let tile = blocks::tile(b, 0, f as usize);
    let mut info = 15u16 << 8;
    let mut tint = crate::gfx::NO_TINT;
    if fluid(b) {
        info |= FLUID;
        tint = t[2];
    } else if b == LAVA {
        info |= GLOW;
    } else if let Some(kind) = crate::mesh::tint_kind(b) {
        use crate::mesh::Tint;
        match kind {
            Tint::GrassTop if f == 3 => {}
            Tint::GrassTop if f != 2 => {
                info |= GRASS_SIDE;
                tint = t[0];
            }
            Tint::GrassTop | Tint::Grass => tint = t[0],
            Tint::Foliage => tint = t[1],
            Tint::Water => tint = t[2],
        }
    }
    if crate::mesh::turnable(tile) {
        info |= TURN;
    }
    (crate::pages::place(tile), info, tint)
}

/// Fusionne les rectangles qui se touchent (d'abord le long de u, puis de v), comme Horizon.
fn merge(rects: &mut Vec<[i32; 4]>) {
    rects.sort_unstable_by_key(|r| (r[1], r[3], r[0]));
    let mut end = 0;
    for i in 0..rects.len() {
        let r = rects[i];
        if end > 0 && rects[end - 1][1] == r[1] && rects[end - 1][3] == r[3] && rects[end - 1][2] == r[0] {
            rects[end - 1][2] = r[2];
        } else {
            rects[end] = r;
            end += 1;
        }
    }
    rects.truncate(end);
    rects.sort_unstable_by_key(|r| (r[0], r[2], r[1]));
    end = 0;
    for i in 0..rects.len() {
        let r = rects[i];
        if end > 0 && rects[end - 1][0] == r[0] && rects[end - 1][2] == r[2] && rects[end - 1][3] == r[1] {
            rects[end - 1][3] = r[3];
        } else {
            rects[end] = r;
            end += 1;
        }
    }
    rects.truncate(end);
}

/// Ce que le jeu demande au terrain lointain a chaque image.
pub struct Wish {
    pub seed: Seed,
    /// La camera, en blocs du monde (pas de l'affichage).
    pub cam: [f64; 2],
    /// Jusqu'ou (en blocs), et a partir d'ou (le rayon des vrais chunks).
    pub far: f64,
    pub near: f64,
    /// La distance de vue des vrais chunks, en chunks : un anneau d'un chunk au-dela est au bloc pres.
    pub view: i32,
    /// n° 53 : 1 en detail normal ; 0,5 en detail reduit (les tuiles se coupent deux fois plus pres : un quart des
    /// cases), sur les puces graphiques integrees.
    pub detail: f64,
}

/// Le plan des tuiles (comme le `Plan` d'Horizon) : de la plus grossiere, coupee en quatre tant qu'elle est trop
/// proche pour sa taille.
struct Plan {
    leaves: Vec<Key>,
    split: HashSet<Key>,
}

fn plan(w: &Wish, previous: &HashSet<Key>) -> Plan {
    let cam = [w.cam[0].floor() as i64, w.cam[1].floor() as i64];
    let range = (w.far as i64).min(MAX_CHUNKS * 16);
    let mut level = 0u8;
    while (16i64 << level) < range && level < MAX_LEVEL {
        level += 1;
    }
    let size = 16i64 << level;
    let detail_ring = w.view as i64 * 16 + 16;
    let reduced = w.detail < 0.75;
    let mut p = Plan { leaves: Vec::new(), split: HashSet::new() };
    let mut stack: Vec<Key> = Vec::new();
    for z in (cam[1] - range).div_euclid(size)..=(cam[1] + range).div_euclid(size) {
        for x in (cam[0] - range).div_euclid(size)..=(cam[0] + range).div_euclid(size) {
            stack.push(Key { level, x: x as i32, z: z as i32 });
        }
    }
    let near2 = (w.near * w.near) as i64;
    while let Some(key) = stack.pop() {
        if key.reach(cam) > range * range {
            continue;
        }
        let held = previous.contains(&key);
        let hold = |b: i64| if held { b * RETURN.0 / RETURN.1 } else { b };
        let d = key.distance(cam);
        let world = d >= WORLD_START;
        let k = if world {
            WORLD_SPLIT
        } else {
            let k = if held { 10 } else { 8 };
            if reduced {
                k / 2
            } else {
                k
            }
        };
        let threshold = key.size() * k;
        if key.level > 0 && (d < hold(detail_ring) || d < if world { hold(threshold) } else { threshold }) {
            p.split.insert(key);
            stack.extend(key.children());
        } else if !inside(key, cam, near2) {
            p.leaves.push(key);
        }
    }
    p
}

/// La tuile est-elle tout entiere dans le cercle des vrais chunks (rayon au carre `near2`) ?
fn inside(k: Key, cam: [i64; 2], near2: i64) -> bool {
    let [x0, z0] = k.origin();
    let s = k.size();
    let fx = (cam[0] - x0).abs().max((cam[0] - x0 - s).abs());
    let fz = (cam[1] - z0).abs().max((cam[1] - z0 - s).abs());
    fx * fx + fz * fz < near2
}

/// Une tuile faite, pas encore envoyee a la carte.
pub struct Ready {
    pub key: Key,
    pub detailed: bool,
    pub mesh: Mesh,
}

type Done = (Seed, Key, bool, Mesh);

/// n° 46 : les tuiles fines (niveaux 0 a `DETAIL_LEVEL`) dont les colonnes lisent le chunk `k` (le sien, et la
/// bordure d'une case autour).
fn tiles_over(k: (i32, i32)) -> Vec<Key> {
    let mut out = Vec::new();
    for level in 0..=DETAIL_LEVEL {
        let probe = Key { level, x: 0, z: 0 };
        let (size, cell) = (probe.size(), probe.cell() as i64);
        let span = |c: i32| ((c as i64 * 16 - cell).div_euclid(size), (c as i64 * 16 + 16 + cell - 1).div_euclid(size));
        let ((x0, x1), (z0, z1)) = (span(k.0), span(k.1));
        for x in x0..=x1 {
            for z in z0..=z1 {
                out.push(Key { level, x: x as i32, z: z as i32 });
            }
        }
    }
    out
}

/// Le choix et la fabrication des tuiles (le cote processeur).
pub struct Far {
    seed: Option<Seed>,
    jobs: Option<Sender<Done>>,
    done: Receiver<Done>,
    cache: Arc<Mutex<ChunkCache>>,
    /// n° 51 : les resumes des chunks generes, gardes sur disque (`saves/.lointain`), par graine.
    disk: Option<Arc<DiskCache>>,
    /// Demandees, pas encore faites (vrai : depuis les vrais chunks).
    asked: HashMap<Key, bool>,
    /// Faites, pas encore envoyees a la carte.
    pub ready: Vec<Ready>,
    /// Les tuiles dans la carte (tenu par `gfx`) ; vrai : faites des vrais chunks.
    pub have: HashMap<Key, bool>,
    /// Les tuiles coupees en quatre au dernier plan (pas de va-et-vient).
    split: HashSet<Key>,
    /// Le dernier plan : les tuiles voulues, et ce qui se dessine.
    wanted: Vec<Key>,
    pub draw: Vec<Key>,
    /// La ou le plan a ete fait (refait tous les 16 blocs).
    at: Option<([f64; 2], f64, f64, i32, f64)>,
    cam: [f64; 2],
    /// Quelque chose a change (plan, tuile faite, envoyee ou retiree) : ce qui se dessine et ce qui manque sont a
    /// refaire. Sinon, rien a faire de l'image (2 500 tuiles et leurs 22 ancetres : ≈ 3 ms par image).
    pub dirty: bool,
    /// Change a chaque fois que `draw` est refait.
    pub version: u64,
    /// Depuis quand une tuile de `draw` apparait (oubliee une fois entiere).
    shown: HashMap<Key, Instant>,
    /// Les tuiles sorties de `draw`, gardees le temps du fondu : depuis quand, et si rien ne les remplace (elles
    /// s'effacent ; sinon elles restent entieres sous celles qui apparaissent a leur place).
    pub leaving: HashMap<Key, (Instant, bool)>,
    /// Le banc d'essai : depuis quand le monde est la, et le temps qu'il a fallu pour que tout soit fait (rien en
    /// attente, au moins une tuile des vrais chunks).
    since: Option<Instant>,
    pub complete: Option<f32>,
    /// n° 46 : les chunks venus du serveur, resumes sur les fils, et les tuiles fines a refaire a cause d'eux (une
    /// tuile deja en route quand un chunk arrive sera refaite encore : `stale_again`).
    edits: (Sender<(i32, i32)>, Receiver<(i32, i32)>),
    stale: HashSet<Key>,
    stale_again: HashSet<Key>,
}

impl Default for Far {
    fn default() -> Self {
        Self::new()
    }
}

impl Far {
    pub fn new() -> Far {
        // n° 100 : les fils de la reserve commune (`shared::fils`), au rang le moins urgent : jamais tous a la fois.
        let (tx, done) = channel();
        let ok = shared::fils::reserve_fils() > 0;
        Far {
            seed: None,
            jobs: ok.then_some(tx),
            done,
            cache: Arc::new(Mutex::new(ChunkCache::default())),
            disk: None,
            asked: HashMap::new(),
            ready: Vec::new(),
            have: HashMap::new(),
            split: HashSet::new(),
            wanted: Vec::new(),
            draw: Vec::new(),
            at: None,
            cam: [0.0; 2],
            dirty: true,
            version: 0,
            shown: HashMap::new(),
            leaving: HashMap::new(),
            since: None,
            complete: None,
            edits: channel(),
            stale: HashSet::new(),
            stale_again: HashSet::new(),
        }
    }

    /// n° 46 : un chunk sauve envoye par le serveur au-dela de la vue (`ServerMsg::FarChunk`, coordonnees du monde) :
    /// resume sur un fil, il remplace celui de la generation, et les tuiles fines qui le lisent seront refaites.
    pub fn edited(&mut self, cx: i32, cz: i32, data: Vec<u8>) {
        let (cache, tx) = (self.cache.clone(), self.edits.0.clone());
        let job = move || {
            if let Some(c) = Chunk::decode(&data) {
                let s = Arc::new(summarize(&c));
                cache.lock().unwrap_or_else(|e| e.into_inner()).edited.insert((cx, cz), s);
                let _ = tx.send((cx, cz));
            }
        };
        // Sans fils (le web), sur place ; la reserve n'en refuse pas tant qu'elle a des fils.
        if self.jobs.is_none() {
            job();
        } else {
            shared::fils::confier(shared::fils::Urgence::Lointain, job);
        }
    }

    /// Un autre monde : les chunks envoyes au loin par l'ancien serveur ne valent plus.
    pub fn forget_edits(&mut self) {
        self.cache.lock().unwrap_or_else(|e| e.into_inner()).edited.clear();
        while self.edits.1.try_recv().is_ok() {}
        self.stale.clear();
        self.stale_again.clear();
    }

    /// Plus rien (on quitte le monde, ou on n'en veut plus) ; renvoie vrai si la carte doit tout oublier.
    pub fn clear(&mut self) -> bool {
        let had = !self.have.is_empty();
        self.seed = None;
        self.disk = None;
        self.asked.clear();
        self.ready.clear();
        self.have.clear();
        self.split.clear();
        self.wanted.clear();
        self.draw.clear();
        self.shown.clear();
        self.leaving.clear();
        self.at = None;
        self.dirty = true;
        self.stale.clear();
        self.stale_again.clear();
        let mut cache = self.cache.lock().unwrap_or_else(|e| e.into_inner());
        let edited = std::mem::take(&mut cache.edited);
        *cache = ChunkCache { edited, ..ChunkCache::default() };
        had
    }

    /// Une image : reprend les tuiles faites, refait le plan si la camera a bouge, demande ce qui manque.
    /// Renvoie vrai si la carte doit tout oublier (le monde a change).
    pub fn update(&mut self, w: &Wish) -> bool {
        let mut reset = false;
        if self.seed != Some(w.seed) {
            reset = self.clear();
            self.seed = Some(w.seed);
            self.disk = self.jobs.is_some().then(|| DiskCache::new(std::path::PathBuf::from(crate::saves::DIR).join(".lointain"), w.seed));
            (self.since, self.complete) = (Some(Instant::now()), None);
        }
        self.cam = w.cam;
        // Les fondus finis : une tuile entiere, une tuile partie (ce qui se dessine est a refaire).
        let now = Instant::now();
        self.shown.retain(|_, t| now.saturating_duration_since(*t) < FADE);
        let before = self.leaving.len();
        self.leaving.retain(|k, (t, _)| now.saturating_duration_since(*t) < FADE && self.have.contains_key(k));
        if self.leaving.len() != before {
            self.version += 1;
        }
        while let Ok(k) = self.edits.1.try_recv() {
            for t in tiles_over(k) {
                if self.asked.get(&t) == Some(&true) {
                    self.stale_again.insert(t);
                }
                self.stale.insert(t);
            }
            self.dirty = true;
        }
        while let Ok((seed, key, detailed, mesh)) = self.done.try_recv() {
            self.dirty = true;
            self.asked.remove(&key);
            if detailed && !self.stale_again.remove(&key) {
                self.stale.remove(&key);
            }
            // Une tuile echantillonnee ne remplace pas celle des vrais chunks.
            if Some(seed) == self.seed && (detailed || self.made(&key) != Some(true)) {
                self.ready.retain(|r| r.key != key);
                self.ready.push(Ready { key, detailed, mesh });
            }
        }
        let now = (w.cam, w.far, w.near, w.view, w.detail);
        let moved = self.at.map_or(true, |(c, far, near, view, detail)| (c[0] - w.cam[0]).abs().max((c[1] - w.cam[1]).abs()) > 16.0 || far != w.far || near != w.near || view != w.view || detail != w.detail);
        if moved {
            self.at = Some(now);
            let p = plan(w, &self.split);
            self.split = p.split;
            self.wanted = p.leaves;
            self.dirty = true;
        }
        if std::mem::take(&mut self.dirty) {
            self.pick();
            self.ask(w);
            if self.complete.is_none() && self.asked.is_empty() && self.ready.is_empty() && self.have.values().any(|&d| d) {
                self.complete = self.since.map(|t| t.elapsed().as_secs_f32());
            }
        }
        reset
    }

    /// Ce qui est fait, ou en route vers la carte, et de quelle sorte (vrai : des vrais chunks).
    fn made(&self, k: &Key) -> Option<bool> {
        let r = self.ready.iter().filter(|r| r.key == *k).map(|r| r.detailed).max();
        match (self.have.get(k).copied(), r) {
            (Some(a), Some(b)) => Some(a || b),
            (a, b) => a.or(b),
        }
    }

    /// Demande les tuiles qui manquent, les plus proches d'abord : d'abord echantillonnees (vite), puis, pres, des
    /// vrais chunks.
    fn ask(&mut self, w: &Wish) {
        let Some(jobs) = &self.jobs else { return };
        if self.asked.len() >= IN_FLIGHT {
            return;
        }
        let cam = [w.cam[0].floor() as i64, w.cam[1].floor() as i64];
        let mut miss: Vec<(bool, i64, Key)> = Vec::new();
        // Les tuiles dans le cercle des chunks que le serveur envoie : les vrais arrivent, leur detail (des chunks
        // refaits ici) serait du travail perdu ; elles restent esquissees en attendant.
        let coming = (w.view as i64 - 1).max(0) * 16;
        for &k in &self.wanted {
            if self.asked.contains_key(&k) {
                continue;
            }
            match self.made(&k) {
                None => miss.push((false, k.reach(cam), k)),
                Some(false) if k.level <= DETAIL_LEVEL && !inside(k, cam, coming * coming) => miss.push((true, k.reach(cam), k)),
                Some(true) if self.stale.contains(&k) && !inside(k, cam, coming * coming) => miss.push((true, k.reach(cam), k)),
                _ => {}
            }
        }
        miss.sort_unstable_by_key(|m| (m.0, m.1));
        for (detail, _, k) in miss.into_iter().take(IN_FLIGHT - self.asked.len()) {
            let (tx, seed, cache, disk) = (jobs.clone(), w.seed, self.cache.clone(), self.disk.clone());
            if shared::fils::confier(shared::fils::Urgence::Lointain, move || {
                let grid = if detail { detail_grid(seed, k, &cache, disk.as_deref()) } else { sample_grid(seed, k) };
                let _ = tx.send((seed, k, detail, mesh(seed, k, &grid)));
            }) {
                self.asked.insert(k, detail);
            }
        }
    }

    /// Ce qui se dessine : les tuiles voulues pretes ; a la place d'une absente, son ancetre pret le plus proche
    /// (qui cache alors ses autres descendantes), ou ses quatre enfants s'ils sont tous la.
    fn pick(&mut self) {
        let have = &self.have;
        let mut cover: HashSet<Key> = HashSet::new();
        let mut kids: Vec<Key> = Vec::new();
        for &k in &self.wanted {
            if have.contains_key(&k) {
                continue;
            }
            let mut a = k;
            let mut found = None;
            while a.level < MAX_LEVEL {
                a = a.parent();
                if have.contains_key(&a) {
                    found = Some(a);
                    break;
                }
            }
            if let Some(a) = found {
                cover.insert(a);
            } else if k.level > 0 {
                let c = k.children();
                if c.iter().all(|c| have.contains_key(c)) {
                    kids.extend(c);
                }
            }
        }
        let under = |k: &Key| {
            if cover.is_empty() {
                return false;
            }
            let mut a = *k;
            while a.level < MAX_LEVEL {
                a = a.parent();
                if cover.contains(&a) {
                    return true;
                }
            }
            false
        };
        let mut draw: Vec<Key> = self.wanted.iter().copied().filter(|k| have.contains_key(k) && !under(k)).collect();
        draw.extend(kids.into_iter().filter(|k| !under(k)));
        draw.extend(cover.iter().copied());
        self.fades(&draw, Instant::now());
        self.draw = draw;
        self.version += 1;
    }

    /// n° 50 : ce qui entre dans `draw` apparait, ce qui en sort reste le temps du fondu.
    fn fades(&mut self, draw: &[Key], now: Instant) {
        let new: HashSet<Key> = draw.iter().copied().collect();
        let old: HashSet<Key> = self.draw.iter().copied().collect();
        for k in draw {
            if !old.contains(k) {
                self.shown.insert(*k, now);
                self.leaving.remove(k);
            }
        }
        let gone: HashSet<Key> = old.iter().copied().filter(|k| !new.contains(k) && self.have.contains_key(k)).collect();
        if gone.is_empty() {
            return;
        }
        // Remplacee : par un ancetre, ou par des descendantes (vues en remontant de chacune).
        let top = gone.iter().map(|k| k.level).max().unwrap_or(0);
        let mut replaced: HashSet<Key> = HashSet::new();
        for &n in draw {
            let mut a = n;
            while a.level < top {
                a = a.parent();
                if gone.contains(&a) {
                    replaced.insert(a);
                }
            }
        }
        for k in gone {
            let mut alone = !replaced.contains(&k);
            let mut a = k;
            while alone && a.level < MAX_LEVEL {
                a = a.parent();
                alone = !new.contains(&a);
            }
            self.leaving.insert(k, (now, alone));
        }
    }

    /// Une tuile reprise (refaite des vrais chunks) : la nouvelle apparait sur l'ancienne.
    pub fn restart(&mut self, k: Key) {
        self.shown.insert(k, Instant::now());
    }

    /// Le fondu d'une tuile dessinee (`far_faded` dans le shader), comme Horizon : 0 entiere ; sinon
    /// 1 + niveau x 129 + soixante-quatriemes de `FADE` (1 a 63 en apparaissant, 65 a 128 en s'effacant).
    pub fn fade(&self, k: Key, now: Instant) -> u32 {
        let part = |t: Instant| ((now.saturating_duration_since(t).as_secs_f32() / FADE.as_secs_f32()) * 64.0) as u32 + 1;
        let base = 1 + k.level as u32 * 129;
        if let Some(&(t, alone)) = self.leaving.get(&k) {
            return if alone { base + 64 + part(t).min(64) } else { 0 };
        }
        match self.shown.get(&k) {
            Some(&t) if part(t) < 64 => base + part(t),
            _ => 0,
        }
    }

    /// S'il y a des fondus en cours (sinon toutes les tuiles sont entieres).
    pub fn fading(&self) -> bool {
        !self.shown.is_empty() || !self.leaving.is_empty()
    }

    /// Les tuiles a retirer de la carte : `n` des plus lointaines qu'on ne dessine ni ne veut.
    pub fn evict(&mut self, n: usize) -> Vec<Key> {
        if n == 0 {
            return Vec::new();
        }
        let keep: HashSet<Key> = self.draw.iter().chain(&self.wanted).chain(self.leaving.keys()).copied().collect();
        let cam = [self.cam[0].floor() as i64, self.cam[1].floor() as i64];
        let mut spare: Vec<(i64, Key)> = self.have.keys().filter(|k| !keep.contains(k)).map(|&k| (k.reach(cam), k)).collect();
        spare.sort_unstable_by_key(|s| std::cmp::Reverse(s.0));
        let out: Vec<Key> = spare.into_iter().take(n).map(|(_, k)| k).collect();
        for k in &out {
            self.have.remove(k);
        }
        self.dirty |= !out.is_empty();
        out
    }

    /// Les tuiles faites qui restent a faire ou a envoyer (pour le banc d'essai).
    pub fn pending(&self) -> usize {
        self.asked.len() + self.ready.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wish(far: f64) -> Wish {
        Wish { seed: Seed::current(7), cam: [100.0, -300.0], far, near: 180.0, view: 12, detail: 1.0 }
    }

    #[test]
    fn tiles_cover_the_ring_once() {
        let w = wish(2048.0);
        let p = plan(&w, &HashSet::new());
        let set: HashSet<Key> = p.leaves.iter().copied().collect();
        for &k in &p.leaves {
            let mut a = k;
            while a.level < MAX_LEVEL {
                a = a.parent();
                assert!(!set.contains(&a), "{k:?} sous {a:?}");
            }
        }
        // Au bord des vrais chunks, des cases d'un bloc.
        let cam = [100i64, -300];
        assert!(p.leaves.iter().filter(|k| k.distance(cam) < 12 * 16 + 16).all(|k| k.level == 0));
        // Un point a 1 000 blocs est couvert par une tuile voulue.
        let pt = [1100i64, -300];
        assert!(p.leaves.iter().any(|&k| {
            let [x, z] = k.origin();
            pt[0] >= x && pt[0] < x + k.size() && pt[1] >= z && pt[1] < z + k.size()
        }));
    }

    #[test]
    fn the_whole_world_stays_a_few_thousand_tiles() {
        let w = wish(MAX_CHUNKS as f64 * 16.0);
        let p = plan(&w, &HashSet::new());
        assert!(p.leaves.iter().any(|k| k.level >= 20), "le plan va jusqu'au bout du monde");
        assert!(p.leaves.len() < 12_000, "{}", p.leaves.len());
    }

    #[test]
    fn reduction_keeps_a_trunk_under_its_crown() {
        let ground = vec![Span { min: 0, max: 64, b: STONE }];
        let tree = vec![Span { min: 0, max: 64, b: STONE }, Span { min: 64, max: 70, b: shared::woods::log(0) }, Span { min: 70, max: 74, b: shared::woods::leaves(0) }];
        let cols: Vec<&[Span]> = vec![&ground, &ground, &ground, &tree];
        let r = reduce(&cols);
        assert_eq!(r.first().unwrap().min, 0);
        assert_eq!(r.last().unwrap().max, 74);
        // Pas de trou entre le sol et le feuillage.
        assert!(r.windows(2).all(|p| p[0].max == p[1].min));
    }

    #[test]
    fn a_heightmap_tile_has_far_fewer_quads() {
        // Comme le test d'Horizon : la meme tuile, en colonnes entieres puis en surface seule.
        let seed = Seed::current(7);
        let quads = |level: u8| {
            let key = Key { level, x: 3, z: -2 };
            let grid = sample_grid(seed, key);
            let m = mesh(seed, Key { level: HEIGHTMAP_LEVEL - 1, ..key }, &grid);
            let h = mesh(seed, Key { level: HEIGHTMAP_LEVEL, ..key }, &grid);
            (m.solid.len(), h.solid.len())
        };
        let (voxel, height) = quads(HEIGHTMAP_LEVEL);
        assert!(height * 3 < voxel * 2, "{height} quads contre {voxel}");
    }

    #[test]
    fn solid_quads_come_in_face_order() {
        let seed = Seed::current(7);
        let key = Key { level: 4, x: 1, z: 2 };
        let m = mesh(seed, key, &sample_grid(seed, key));
        assert_eq!(m.faces.iter().sum::<u32>() as usize, m.solid.len());
        let mut at = 0;
        for (i, &n) in m.faces.iter().enumerate() {
            assert!(m.solid[at..at + n as usize].iter().all(|q| (q.info & 7) as u8 == FACE_ORDER[i]));
            at += n as usize;
        }
    }

    #[test]
    fn a_flat_tile_is_one_top_face_with_its_skirt() {
        let col = vec![Span { min: 0, max: 60, b: STONE }];
        let grid: Grid = vec![col; SIDE * SIDE];
        let m = mesh(Seed::current(7), Key { level: 2, x: 0, z: 0 }, &grid);
        let tops: Vec<_> = m.solid.iter().filter(|q| q.info & 7 == 2).collect();
        assert_eq!(tops.len(), 1);
        assert_eq!(tops[0].a, [0, 0, 16, 16]);
        assert_eq!(tops[0].y, [480, 480]);
        // Au bord, la jupe seule : des flancs bas, rien au milieu.
        let sides: Vec<_> = m.solid.iter().filter(|q| q.info & 7 != 2).collect();
        assert_eq!(sides.len(), 4);
        assert!(sides.iter().all(|q| q.y == [480 - (3 * 4 + 4) * 8, 480]), "{sides:?}");
    }

    #[test]
    fn a_summarized_chunk_has_its_ground() {
        let seed = Seed::current(7);
        let c = shared::gen::generate(0, seed, 3, -2);
        let s = summarize(&c);
        assert_eq!(s.len(), 256);
        for (i, col) in s.iter().enumerate() {
            let top = c.top(i % 16, i / 16).unwrap_or(0) as i16;
            assert!(!col.is_empty());
            assert_eq!(col[0].min, 0, "{col:?}");
            assert!(col.last().unwrap().max <= top + 1);
            assert!(col.windows(2).all(|p| p[0].max <= p[1].min));
        }
    }

    /// n° 46 : un chunk change par le monde passe avant celui de la generation dans les tuiles fines.
    #[test]
    fn an_edited_chunk_shows_in_the_detailed_tiles() {
        let seed = Seed::current(7);
        let mut c = shared::gen::generate(0, seed, 1, 0);
        for y in 200..240 {
            c.set(3, y, 5, blocks::GOLD_BLOCK);
        }
        let cache = Mutex::new(ChunkCache::default());
        cache.lock().unwrap().edited.insert((1, 0), Arc::new(summarize(&c)));
        // La tuile du chunk (niveau 0, un bloc par case) : la colonne d'or y est, bordure comprise.
        let grid = detail_grid(seed, Key { level: 0, x: 1, z: 0 }, &cache, None);
        assert!(grid[(3 + 1) + (5 + 1) * SIDE].iter().any(|s| s.b == blocks::GOLD_BLOCK && s.max >= 240));
        // Les tuiles a refaire : celles qui le couvrent, et leurs voisines dont la bordure le lit.
        let t = tiles_over((1, 0));
        assert_eq!(t.iter().filter(|k| k.level == 0).count(), 9);
        assert!(t.contains(&Key { level: 0, x: 1, z: 0 }) && t.contains(&Key { level: 2, x: 0, z: 0 }) && t.contains(&Key { level: 2, x: 0, z: -1 }));
        assert!(!t.contains(&Key { level: 0, x: 3, z: 0 }));
    }

    /// n° 46 : une tuile fine deja faite est redemandee quand un chunk qu'elle lit arrive du serveur.
    #[test]
    fn an_edited_chunk_remakes_its_tiles() {
        let w = wish(4096.0);
        let mut f = Far::new();
        f.update(&w);
        let cam = [w.cam[0] as i64, w.cam[1] as i64];
        let coming = (w.view as i64 - 1) * 16;
        let k = *f.wanted.iter().filter(|k| k.level == DETAIL_LEVEL && !inside(**k, cam, coming * coming)).min_by_key(|k| k.reach(cam)).unwrap();
        // Toutes faites, des vrais chunks : plus rien a demander.
        let all: Vec<Key> = f.wanted.clone();
        for t in all {
            f.have.insert(t, true);
        }
        f.asked.clear();
        f.dirty = true;
        f.update(&w);
        assert!(f.asked.is_empty());
        let [x, z] = k.origin();
        let ck = ((x / 16) as i32, (z / 16) as i32);
        let c = shared::gen::generate(0, w.seed, ck.0, ck.1);
        f.edited(ck.0, ck.1, c.encode());
        let t = Instant::now();
        while f.asked.get(&k) != Some(&true) && t.elapsed() < Duration::from_secs(20) {
            std::thread::sleep(Duration::from_millis(20));
            f.update(&w);
        }
        assert_eq!(f.asked.get(&k), Some(&true), "la tuile est refaite des chunks");
        assert!(f.cache.lock().unwrap().edited.contains_key(&ck));
    }

    #[test]
    fn sampled_ground_matches_the_generated_chunks() {
        // De la graine ou des chunks, le sol est a la meme hauteur (a peu de chose pres : les grottes qui s'ouvrent,
        // les structures).
        let seed = Seed::current(7);
        let key = Key { level: 0, x: 5, z: -3 };
        let a = sample_grid(seed, key);
        let cache = Mutex::new(ChunkCache::default());
        let b = detail_grid(seed, key, &cache, None);
        let ground = |c: &Column| c.iter().rev().find(|s| !grows(s.b) && !fluid(s.b)).map_or(0, |s| s.max);
        let same = (0..SIDE * SIDE).filter(|&i| (ground(&a[i]) - ground(&b[i])).abs() <= 1).count();
        assert!(same * 10 >= SIDE * SIDE * 8, "{same} sur {}", SIDE * SIDE);
    }

    #[test]
    fn a_missing_tile_falls_back_to_a_ready_ancestor() {
        let mut f = Far { jobs: None, ..Far::new() };
        let k = |level, x, z| Key { level, x, z };
        f.wanted = vec![k(0, 0, 0), k(0, 1, 0)];
        f.have.insert(k(0, 1, 0), false);
        f.have.insert(k(1, 0, 0), false);
        f.pick();
        assert_eq!(f.draw, vec![k(1, 0, 0)]);
    }

    #[test]
    fn a_tile_fades_in_over_the_one_it_replaces() {
        let mut f = Far { jobs: None, ..Far::new() };
        let k = |level, x, z| Key { level, x, z };
        f.wanted = vec![k(0, 0, 0), k(0, 1, 0), k(0, 0, 1), k(0, 1, 1), k(3, 5, 5)];
        f.have.insert(k(1, 0, 0), false);
        f.have.insert(k(3, 5, 5), false);
        f.pick();
        let t0 = Instant::now();
        assert!(f.fade(k(1, 0, 0), t0) > 0, "le parent apparait");
        assert_eq!(f.fade(k(1, 0, 0), t0 + FADE), 0, "puis il est entier");
        // Les quatre enfants arrivent : ils apparaissent, le parent reste entier dessous.
        for c in k(1, 0, 0).children() {
            f.have.insert(c, false);
        }
        f.wanted.pop();
        f.pick();
        let t1 = Instant::now();
        assert_eq!(f.leaving.get(&k(1, 0, 0)).map(|l| l.1), Some(false));
        assert_eq!(f.fade(k(1, 0, 0), t1), 0);
        let c = f.fade(k(0, 1, 1), t1 + FADE / 2);
        assert!(c > 1 && (c - 1) % 129 < 64 && (c - 1) / 129 == 0, "{c}");
        // La tuile lointaine qui n'est plus voulue, sans remplacante : elle s'efface.
        assert_eq!(f.leaving.get(&k(3, 5, 5)).map(|l| l.1), Some(true));
        let out = f.fade(k(3, 5, 5), t1 + FADE);
        assert_eq!(((out - 1) / 129, (out - 1) % 129), (3, 128));
    }
}


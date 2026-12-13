//! Le terrain lointain (n° 45 a 54 de l'audit Horizon, comme Distant Horizons) : au-dela de la distance de vue, le
//! relief est dessine en tuiles simplifiees, calculees par le client depuis la graine du monde (la hauteur du sol et
//! le pays de chaque colonne echantillonnee), sur des fils a part.
//!
//! - Les tuiles vont par niveaux : au niveau `l`, un echantillon tous les `4 << l` blocs, 32 x 32 cases par tuile
//!   (de 128 blocs de cote au niveau 0 a 4 096 au niveau 5) ; plus on s'eloigne, plus elles sont grossieres (un
//!   arbre de quatre en quatre, comme un « quadtree »).
//! - Pas de va-et-vient : une tuile coupee en quatre ne se recolle qu'un peu plus loin qu'elle ne s'est coupee.
//! - Jamais de trou : tant qu'une tuile n'est pas prete, on dessine a sa place son ancetre pret le plus proche, ou ses
//!   quatre enfants s'ils le sont tous.
//! - Les tuiles faites restent en memoire (dans la carte graphique) jusqu'a 1 500 ; au-dela, les plus lointaines
//!   qu'on ne dessine pas partent.
//! - Une bordure (« jupe ») qui descend sous chaque tuile cache les fentes entre deux niveaux.
//!
//! Ce que les joueurs ont change n'y est pas : le relief lointain est celui de la generation.
use shared::gen::Seed;
use std::collections::HashSet;
use std::sync::mpsc::{channel, Receiver, Sender};

/// Cases par cote d'une tuile.
pub const N: usize = 32;
/// Le niveau le plus grossier (4 096 blocs de cote, un echantillon tous les 128).
pub const LEVELS: u8 = 6;
/// Tuiles gardees dans la carte graphique.
const KEEP: usize = 1500;

/// Une tuile : son niveau et sa place (en tuiles de ce niveau).
pub type Key = (u8, i32, i32);

pub fn stride(level: u8) -> i32 {
    4 << level
}

pub fn size(level: u8) -> i32 {
    N as i32 * stride(level)
}

/// Un sommet du terrain lointain : sa place dans la tuile (x, z depuis son coin, y la hauteur), sa couleur deja
/// eclairee par la pente.
#[repr(C)]
#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
pub struct FarVtx {
    pub pos: [f32; 3],
    pub color: [u8; 4],
}

/// Sommets de la grille, puis ceux de la jupe (quatre bords).
pub const GRID: usize = (N + 1) * (N + 1);
pub const VERTS: usize = GRID + 4 * (N + 1);

/// Les indices, les memes pour toutes les tuiles.
pub fn indices() -> Vec<u32> {
    let w = (N + 1) as u32;
    let mut out = Vec::with_capacity(N * N * 6 + 4 * N * 6);
    for z in 0..N as u32 {
        for x in 0..N as u32 {
            let (a, b, c, d) = (z * w + x, z * w + x + 1, (z + 1) * w + x + 1, (z + 1) * w + x);
            // Vus du dessus, dans le sens des faces avant du terrain.
            out.extend_from_slice(&[a, d, c, a, c, b]);
        }
    }
    // La jupe : chaque bord de la grille, et sa copie descendue. Vue des deux cotes (le pipeline ne retire rien).
    let edges: [Box<dyn Fn(u32) -> u32>; 4] = [
        Box::new(move |i| i),                 // z = 0
        Box::new(move |i| N as u32 * w + i),  // z = N
        Box::new(move |i| i * w),             // x = 0
        Box::new(move |i| i * w + N as u32),  // x = N
    ];
    for (e, edge) in edges.iter().enumerate() {
        let base = GRID as u32 + e as u32 * w;
        for i in 0..N as u32 {
            let (a, b) = (edge(i), edge(i + 1));
            let (c, d) = (base + i + 1, base + i);
            out.extend_from_slice(&[a, b, c, a, c, d]);
        }
    }
    out
}

/// La couleur du dessus d'une colonne : le sol de son pays, l'eau, le sable des rives, la neige des sommets ; et la
/// hauteur a dessiner (le haut des arbres en foret, la surface de l'eau).
fn column(seed: Seed, x: i32, z: i32) -> ([u8; 3], f32) {
    use shared::gen::Biome;
    let (h, pays) = shared::gen::column_pays(seed, x, z);
    let sea = seed.sea();
    if h < sea {
        // Comme l'eau des vrais chunks vue de loin : sa teinte, eclaircie par le ciel qui s'y reflete.
        let w = pays.water_color();
        let deep = ((sea - h) as f32 / 24.0).clamp(0.0, 1.0);
        let k = 0.8 - 0.15 * deep;
        let c = |i: usize, sky: f32| (w[i] as f32 * k * 0.6 + sky * 0.4) as u8;
        return ([c(0, 120.0), c(1, 170.0), c(2, 215.0)], sea as f32 + 0.875);
    }
    let top = h as f32 + 1.0;
    let fam = pays.family();
    let g = pays.grass_color();
    let f = pays.foliage_color();
    let dim = |c: [u8; 3], k: f32| [(c[0] as f32 * k) as u8, (c[1] as f32 * k) as u8, (c[2] as f32 * k) as u8];
    if h == sea && fam != Biome::Swamp {
        return ([219, 207, 163], top);
    }
    if h > 236 {
        return ([236, 240, 245], top);
    }
    match fam {
        Biome::Desert => ([214, 196, 140], top),
        Biome::Snow => ([232, 238, 244], top),
        Biome::Mountain => (if h > 200 { [225, 230, 236] } else { [122, 122, 118] }, top),
        Biome::Volcano => ([62, 56, 56], top),
        // Les forets : le haut des arbres, a leur couleur.
        Biome::Forest => ([228, 168, 190], top + 3.0),
        Biome::Maple => ([186, 78, 48], top + 3.0),
        // Les textures d'herbe et de feuilles assombrissent leur teinte (leur gris moyen).
        Biome::Cedar => (dim(f, 0.45), top + 5.0),
        Biome::Bamboo => (dim(f, 0.6), top + 4.0),
        Biome::Swamp => (dim(f, 0.5), top + 1.0),
        Biome::Plains => (dim(g, 0.55), top),
    }
}

/// Fait une tuile : ses sommets.
pub fn build(seed: Seed, key: Key) -> Vec<FarVtx> {
    let (l, tx, tz) = key;
    let (s, x0, z0) = (stride(l), tx * size(l), tz * size(l));
    let mut cols = Vec::with_capacity(GRID);
    for z in 0..=N as i32 {
        for x in 0..=N as i32 {
            cols.push(column(seed, x0 + x * s, z0 + z * s));
        }
    }
    let h = |x: usize, z: usize| cols[z.min(N) * (N + 1) + x.min(N)].1;
    let light = glam::Vec3::new(0.35, 1.0, 0.55).normalize();
    let mut out = Vec::with_capacity(VERTS);
    for z in 0..=N {
        for x in 0..=N {
            let (c, y) = cols[z * (N + 1) + x];
            // La pente, des voisines : eclaire comme les faces des blocs (le dessus clair, les flancs plus sombres).
            let dx = h(x + 1, z) - h(x.saturating_sub(1), z);
            let dz = h(x, z + 1) - h(x, z.saturating_sub(1));
            let n = glam::Vec3::new(-dx, 2.0 * s as f32, -dz).normalize();
            // Un grain d'une colonne a l'autre, comme les textures des blocs vues de loin.
            let (wx, wz) = (x0 + x as i32 * s, z0 + z as i32 * s);
            let grain = ((wx.wrapping_mul(73_856_093) ^ wz.wrapping_mul(19_349_663)) as u32 >> 24) as f32 / 255.0;
            let k = (0.6 + 0.4 * n.dot(light).max(0.0)) * (0.93 + 0.14 * grain);
            let col = [(c[0] as f32 * k).min(255.0) as u8, (c[1] as f32 * k).min(255.0) as u8, (c[2] as f32 * k).min(255.0) as u8, 255];
            // Un demi-bloc plus bas : la ou les vrais chunks sont dessines aussi, ils passent devant.
            out.push(FarVtx { pos: [(x as i32 * s) as f32, y - 0.5, (z as i32 * s) as f32], color: col });
        }
    }
    let drop = 8.0 * s as f32;
    for e in 0..4 {
        for i in 0..=N {
            let (x, z) = match e {
                0 => (i, 0),
                1 => (i, N),
                2 => (0, i),
                _ => (N, i),
            };
            let v = out[z * (N + 1) + x];
            let c = v.color;
            out.push(FarVtx { pos: [v.pos[0], v.pos[1] - drop, v.pos[2]], color: [c[0] / 2, c[1] / 2, c[2] / 2, 255] });
        }
    }
    out
}

/// Ce que le jeu demande au terrain lointain a chaque image.
pub struct Wish {
    pub seed: Seed,
    /// La camera, en blocs du monde (pas de l'affichage).
    pub cam: [f64; 2],
    /// Jusqu'ou (en blocs), et a partir d'ou (la distance de vue des vrais chunks).
    pub far: f64,
    pub near: f64,
    /// n° 53 : 1 en detail normal ; 0,5 en detail reduit (les tuiles se coupent deux fois plus pres : un quart des
    /// carres), sur les puces graphiques integrees.
    pub detail: f64,
}

/// Le choix et la fabrication des tuiles (le cote processeur).
pub struct Far {
    seed: Option<Seed>,
    jobs: Option<Sender<(Seed, Key, f64)>>,
    done: Receiver<(Seed, Key, Vec<FarVtx>)>,
    /// Demandees, pas encore faites.
    asked: HashSet<Key>,
    /// Faites, pas encore envoyees a la carte.
    pub ready: Vec<(Key, Vec<FarVtx>)>,
    /// Les tuiles dans la carte (tenu par `gfx`).
    pub have: HashSet<Key>,
    /// Les tuiles coupees en quatre a la derniere selection (pas de va-et-vient).
    split: HashSet<Key>,
    /// La derniere selection : les tuiles voulues, et ce qui se dessine.
    wanted: Vec<Key>,
    pub draw: Vec<Key>,
    /// La ou la selection a ete faite (refaite tous les 32 blocs).
    at: Option<([f64; 2], f64, f64)>,
}

impl Far {
    pub fn new() -> Far {
        let (jobs, rx) = channel::<(Seed, Key, f64)>();
        let (tx, done) = channel();
        let rx = std::sync::Arc::new(std::sync::Mutex::new(rx));
        let workers = shared::fils::aides(3, 3);
        let mut ok = false;
        for i in 0..workers {
            let (rx, tx) = (rx.clone(), tx.clone());
            ok |= std::thread::Builder::new()
                .name(format!("lointain {i}"))
                .spawn(move || {
                    shared::fils::priorite_basse();
                    loop {
                        let job = { rx.lock().ok().and_then(|r| r.recv().ok()) };
                        let Some((seed, key, _)) = job else { return };
                        if tx.send((seed, key, build(seed, key))).is_err() {
                            return;
                        }
                    }
                })
                .is_ok();
        }
        Far {
            seed: None,
            jobs: ok.then_some(jobs),
            done,
            asked: HashSet::new(),
            ready: Vec::new(),
            have: HashSet::new(),
            split: HashSet::new(),
            wanted: Vec::new(),
            draw: Vec::new(),
            at: None,
        }
    }

    /// Plus rien (on quitte le monde, ou on n'en veut plus) ; renvoie vrai si la carte doit tout oublier.
    pub fn clear(&mut self) -> bool {
        let had = !self.have.is_empty();
        self.seed = None;
        self.asked.clear();
        self.ready.clear();
        self.have.clear();
        self.split.clear();
        self.wanted.clear();
        self.draw.clear();
        self.at = None;
        had
    }

    /// Une image : reprend les tuiles faites, refait la selection si la camera a bouge, demande ce qui manque.
    /// Renvoie vrai si la carte doit tout oublier (le monde a change).
    pub fn update(&mut self, w: &Wish) -> bool {
        let mut reset = false;
        if self.seed != Some(w.seed) {
            reset = self.clear();
            self.seed = Some(w.seed);
        }
        while let Ok((seed, key, v)) = self.done.try_recv() {
            self.asked.remove(&key);
            if Some(seed) == self.seed {
                self.ready.push((key, v));
            }
        }
        let moved = self.at.map_or(true, |(c, far, near)| (c[0] - w.cam[0]).abs().max((c[1] - w.cam[1]).abs()) > 32.0 || far != w.far || near != w.near * w.detail);
        if moved {
            self.at = Some((w.cam, w.far, w.near * w.detail));
            self.select(w);
        }
        self.pick();
        // Les plus proches d'abord, quelques-unes a la fois (les fils prennent dans l'ordre).
        if let Some(jobs) = &self.jobs {
            let mut miss: Vec<(f64, Key)> = self.wanted.iter().filter(|k| !self.have.contains(k) && !self.asked.contains(k) && !self.ready.iter().any(|r| r.0 == **k)).map(|&k| (dist(k, w.cam), k)).collect();
            miss.sort_by(|a, b| a.0.total_cmp(&b.0));
            for (d, k) in miss.into_iter().take(24usize.saturating_sub(self.asked.len())) {
                if jobs.send((w.seed, k, d)).is_ok() {
                    self.asked.insert(k);
                }
            }
        }
        reset
    }

    /// Les tuiles voulues : de la plus grossiere, coupee en quatre tant qu'elle est trop proche pour son niveau.
    fn select(&mut self, w: &Wish) {
        let mut out = Vec::new();
        let mut split = HashSet::new();
        let top = LEVELS - 1;
        let s = size(top) as f64;
        let (x0, x1) = (((w.cam[0] - w.far) / s).floor() as i32, ((w.cam[0] + w.far) / s).floor() as i32);
        let (z0, z1) = (((w.cam[1] - w.far) / s).floor() as i32, ((w.cam[1] + w.far) / s).floor() as i32);
        let mut stack: Vec<Key> = Vec::new();
        for tz in z0..=z1 {
            for tx in x0..=x1 {
                stack.push((top, tx, tz));
            }
        }
        while let Some(k) = stack.pop() {
            let d = dist(k, w.cam);
            if d > w.far || far_inside(k, w.cam, w.near) {
                continue;
            }
            let sz = size(k.0) as f64;
            // Coupee a 1,5 fois sa taille ; recollee seulement au-dela de 1,8 fois.
            let limit = if self.split.contains(&k) { 1.8 } else { 1.5 };
            if k.0 > 0 && d < limit * sz * w.detail {
                split.insert(k);
                let (l, tx, tz) = (k.0 - 1, k.1 * 2, k.2 * 2);
                stack.extend([(l, tx, tz), (l, tx + 1, tz), (l, tx, tz + 1), (l, tx + 1, tz + 1)]);
            } else {
                out.push(k);
            }
        }
        self.split = split;
        self.wanted = out;
    }

    /// Ce qui se dessine : les tuiles voulues pretes ; a la place d'une absente, son ancetre pret le plus proche
    /// (qui cache alors ses autres descendantes), ou ses quatre enfants s'ils sont tous la.
    fn pick(&mut self) {
        let have = &self.have;
        let mut cover: HashSet<Key> = HashSet::new();
        let mut kids: Vec<Key> = Vec::new();
        for &k in &self.wanted {
            if have.contains(&k) {
                continue;
            }
            let mut a = k;
            let mut found = None;
            while a.0 + 1 < LEVELS {
                a = (a.0 + 1, a.1.div_euclid(2), a.2.div_euclid(2));
                if have.contains(&a) {
                    found = Some(a);
                    break;
                }
            }
            if let Some(a) = found {
                cover.insert(a);
            } else if k.0 > 0 {
                let (l, tx, tz) = (k.0 - 1, k.1 * 2, k.2 * 2);
                let c = [(l, tx, tz), (l, tx + 1, tz), (l, tx, tz + 1), (l, tx + 1, tz + 1)];
                if c.iter().all(|c| have.contains(c)) {
                    kids.extend(c);
                }
            }
        }
        let under = |k: &Key| {
            let mut a = *k;
            while a.0 + 1 < LEVELS {
                a = (a.0 + 1, a.1.div_euclid(2), a.2.div_euclid(2));
                if cover.contains(&a) {
                    return true;
                }
            }
            false
        };
        let mut draw: Vec<Key> = self.wanted.iter().copied().filter(|k| have.contains(k) && !under(k)).collect();
        draw.extend(kids.into_iter().filter(|k| !under(k)));
        draw.extend(cover.iter().copied());
        self.draw = draw;
    }

    /// Les tuiles a retirer de la carte : au-dela de `KEEP`, les plus lointaines qu'on ne dessine pas.
    pub fn evict(&mut self, cam: [f64; 2]) -> Vec<Key> {
        if self.have.len() <= KEEP {
            return Vec::new();
        }
        let keep: HashSet<Key> = self.draw.iter().chain(&self.wanted).copied().collect();
        let mut spare: Vec<(f64, Key)> = self.have.iter().filter(|k| !keep.contains(k)).map(|&k| (dist(k, cam), k)).collect();
        spare.sort_by(|a, b| b.0.total_cmp(&a.0));
        let out: Vec<Key> = spare.into_iter().take(self.have.len() - KEEP).map(|(_, k)| k).collect();
        for k in &out {
            self.have.remove(k);
        }
        out
    }
}

/// Le coin d'une tuile, en blocs du monde.
pub fn corner(k: Key) -> [i32; 2] {
    [k.1 * size(k.0), k.2 * size(k.0)]
}

/// La distance de la camera a la tuile (0 dedans), a plat.
fn dist(k: Key, cam: [f64; 2]) -> f64 {
    let s = size(k.0) as f64;
    let (x0, z0) = (k.1 as f64 * s, k.2 as f64 * s);
    let dx = (x0 - cam[0]).max(cam[0] - (x0 + s)).max(0.0);
    let dz = (z0 - cam[1]).max(cam[1] - (z0 + s)).max(0.0);
    dx.hypot(dz)
}

/// La tuile est-elle toute entiere dans le cercle des vrais chunks ?
fn far_inside(k: Key, cam: [f64; 2], near: f64) -> bool {
    let s = size(k.0) as f64;
    let (x0, z0) = (k.1 as f64 * s, k.2 as f64 * s);
    let fx = (cam[0] - x0).abs().max((cam[0] - x0 - s).abs());
    let fz = (cam[1] - z0).abs().max((cam[1] - z0 - s).abs());
    fx.hypot(fz) < near
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tiles_cover_the_ring_once() {
        let mut f = Far { jobs: None, ..Far::new() };
        let w = Wish { seed: Seed::current(7), cam: [100.0, -300.0], far: 2048.0, near: 128.0, detail: 1.0 };
        f.select(&w);
        // Aucune tuile n'en recouvre une autre.
        let set: HashSet<Key> = f.wanted.iter().copied().collect();
        for &k in &f.wanted {
            let mut a = k;
            while a.0 + 1 < LEVELS {
                a = (a.0 + 1, a.1.div_euclid(2), a.2.div_euclid(2));
                assert!(!set.contains(&a), "{k:?} sous {a:?}");
            }
        }
        // Les plus fines pres de la camera, les plus grossieres au loin.
        let near0 = f.wanted.iter().filter(|k| k.0 == 0).map(|&k| dist(k, w.cam)).fold(0.0, f64::max);
        // Une tuile de niveau 0 vient d'une de niveau 1 coupee a moins de 384 blocs.
        assert!(near0 < 384.0 + 128.0 * 1.5, "{near0}");
        assert!(f.wanted.iter().any(|k| k.0 >= 3));
        // Un point a 1 000 blocs est couvert par une tuile voulue.
        let p = [1100.0, -300.0];
        assert!(f.wanted.iter().any(|&k| {
            let c = corner(k);
            let s = size(k.0) as f64;
            p[0] >= c[0] as f64 && p[0] < c[0] as f64 + s && p[1] >= c[1] as f64 && p[1] < c[1] as f64 + s
        }));
    }

    #[test]
    fn a_tile_has_its_vertices_and_the_indices_fit() {
        let v = build(Seed::current(7), (2, 3, -1));
        assert_eq!(v.len(), VERTS);
        assert!(indices().iter().all(|&i| (i as usize) < VERTS));
        assert!(v[..GRID].iter().all(|p| p.pos[1] > 0.0 && p.pos[1] < 400.0));
    }

    #[test]
    fn a_missing_tile_falls_back_to_a_ready_ancestor() {
        let mut f = Far { jobs: None, ..Far::new() };
        f.wanted = vec![(0, 0, 0), (0, 1, 0)];
        f.have.insert((0, 1, 0));
        f.have.insert((1, 0, 0));
        f.pick();
        assert_eq!(f.draw, vec![(1, 0, 0)]);
    }
}

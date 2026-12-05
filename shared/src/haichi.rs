//! Le placement des structures de la generation 2 (E5), aux regles de StructureSet, RandomSpreadStructurePlacement,
//! ConcentricRingsStructurePlacement, JigsawPlacement et du Beardifier de Minecraft 26.3 :
//! - chaque ensemble a son espacement et sa separation en chunks et son sel : le monde est decoupe en cases de
//!   `spacing` chunks, chacune tire un chunk de depart dans ses `spacing - separation` premiers chunks, uniformement
//!   (lineaire) ou en moyennant deux tirages (triangulaire, pour les monuments, les manoirs et les cites du Zenith) ;
//! - une frequence eclaircit les departs (avant-postes 0,2 ; tresors enfouis 0,01 ; mines 0,004 a un par chunk) ;
//! - une zone d'exclusion ecarte un ensemble d'un autre (les avant-postes, a plus de 10 chunks d'un village) ;
//! - les anneaux concentriques placent 128 sanctuaires-forts : 3 sur le premier anneau a 32 x 4 chunks, puis des
//!   anneaux de plus en plus peuples tous les 32 x 6 chunks, chaque point glisse vers une terre a 112 blocs au plus ;
//! - l'assemblage par pieces (jigsaw) : depuis une piece de depart, chaque connecteur tire dans son reservoir une
//!   piece dont un connecteur lui fait face, en essayant les quatre quarts de tour ; la piece doit tenir dans le rayon
//!   de la structure sans chevaucher les autres ; passe la profondeur maximale, seul le reservoir de repli (les bouts
//!   de rue) sert encore ; une piece vide laisse le connecteur libre ;
//! - les pieces rigides se posent a la hauteur du sol sous leur connecteur, les autres suivent le terrain ;
//! - la barbe (beard_thin) : le sol monte ou descend sous et autour des pieces rigides, en s'adoucissant sur six blocs.
use crate::hinagata::transform;
use crate::util::{hash, Rng};
use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex, OnceLock};

/// Repartition du chunk de depart dans sa case (RandomSpreadType).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spread {
    Linear,
    Triangular,
}

/// Un ensemble de structures et son placement.
#[derive(Clone, Copy, Debug)]
pub struct Set {
    pub name: &'static str,
    pub spacing: i32,
    pub separation: i32,
    pub salt: u32,
    pub spread: Spread,
    pub frequency: f32,
    /// Ensemble a fuir et distance en chunks (exclusion_zone).
    pub exclusion: Option<(usize, i32)>,
}

const fn set(name: &'static str, spacing: i32, separation: i32, salt: u32) -> Set {
    Set { name, spacing, separation, salt, spread: Spread::Linear, frequency: 1.0, exclusion: None }
}

const fn tri(s: Set) -> Set {
    Set { spread: Spread::Triangular, ..s }
}

const fn rare(s: Set, frequency: f32) -> Set {
    Set { frequency, ..s }
}

pub const VILLAGES: usize = 0;
pub const PYRAMIDS: usize = 1;
pub const IGLOOS: usize = 2;
pub const JUNGLE_TEMPLES: usize = 3;
pub const SWAMP_HUTS: usize = 4;
pub const OUTPOSTS: usize = 5;
pub const MANSIONS: usize = 6;
pub const MONUMENTS: usize = 7;
pub const SHIPWRECKS: usize = 8;
pub const OCEAN_RUINS: usize = 9;
pub const RUINED_PORTALS: usize = 10;
pub const ANCIENT_CITIES: usize = 11;
pub const TRAIL_RUINS: usize = 12;
pub const TRIAL_CHAMBERS: usize = 13;
pub const BURIED_TREASURES: usize = 14;
pub const MINESHAFTS: usize = 15;
pub const SHRINES: usize = 16;
pub const NETHER_COMPLEXES: usize = 17;
pub const NETHER_FOSSILS: usize = 18;
pub const END_CITIES: usize = 19;
/// Les campements de ronin abandonnes (abandoned_camp, 26.x : 37/8).
pub const CAMPS: usize = 20;

/// Les ensembles de Minecraft (espacement, separation, sel), et les sanctuaires propres a Epicube.
pub const SETS: [Set; 21] = [
    set("villages", 34, 8, 10387312),
    set("tombes du désert", 32, 8, 14357617),
    set("kamakura", 32, 8, 14357618),
    set("temples de la jungle", 32, 8, 14357619),
    set("cabanes du marais", 32, 8, 14357620),
    Set { exclusion: Some((VILLAGES, 10)), ..rare(set("avant-postes", 32, 8, 165745296), 0.2) },
    tri(set("manoirs", 80, 20, 10387319)),
    tri(set("palais de Ryūgū", 32, 5, 10387313)),
    set("épaves", 24, 4, 165745295),
    set("ruines marines", 20, 8, 14357621),
    set("torii en ruine", 40, 15, 34222645),
    set("cités de Kurayami", 24, 8, 20083232),
    set("ruines des pistes", 34, 8, 83469867),
    set("dōjō des épreuves", 34, 12, 94251327),
    rare(set("trésors enfouis", 1, 0, 0), 0.01),
    rare(set("mines", 1, 0, 0), 0.004),
    set("sanctuaires", 28, 8, 26090611),
    set("forteresses de Yomi", 27, 4, 30084232),
    set("fossiles de Yomi", 2, 1, 14357921),
    tri(set("cités du Zénith", 20, 11, 10387313)),
    set("campements abandonnés", 37, 8, 70254917),
];

/// Le chunk de depart que tire la case de l'ensemble qui contient le chunk (cx, cz).
pub fn potential(seed: u32, s: &Set, cx: i32, cz: i32) -> (i32, i32) {
    let (gx, gz) = (cx.div_euclid(s.spacing), cz.div_euclid(s.spacing));
    let mut rng = Rng::new(((hash(gx, 7, gz, seed ^ s.salt) as u64) << 32) | hash(gz, 11, gx, seed.wrapping_add(s.salt)) as u64);
    let m = s.spacing - s.separation;
    let mut off = || match s.spread {
        Spread::Linear => rng.range(0, m),
        Spread::Triangular => (rng.range(0, m) + rng.range(0, m)) / 2,
    };
    let (ox, oz) = (off(), off());
    (gx * s.spacing + ox, gz * s.spacing + oz)
}

/// La frequence garde-t-elle ce chunk ? (frequency_reduction_method par defaut : un tirage par chunk.)
fn kept(seed: u32, s: &Set, cx: i32, cz: i32) -> bool {
    s.frequency >= 1.0 || (hash(cx, s.salt as i32, cz, seed ^ 0xF4E9_0E71) as f64 / 4_294_967_296.0) < s.frequency as f64
}

/// Ce chunk est-il un depart de l'ensemble `i` ? Le tirage de sa case, la frequence, puis la zone d'exclusion.
pub fn is_start(seed: u32, i: usize, cx: i32, cz: i32) -> bool {
    let s = &SETS[i];
    if potential(seed, s, cx, cz) != (cx, cz) || !kept(seed, s, cx, cz) {
        return false;
    }
    match s.exclusion {
        Some((other, d)) => starts_in(seed, other, cx - d, cz - d, cx + d, cz + d).is_empty(),
        None => true,
    }
}

/// Les departs de l'ensemble `i` dans le rectangle de chunks [x0, x1] x [z0, z1].
pub fn starts_in(seed: u32, i: usize, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<(i32, i32)> {
    let s = &SETS[i];
    let mut out = Vec::new();
    if s.spacing == 1 {
        for cz in z0..=z1 {
            for cx in x0..=x1 {
                if is_start(seed, i, cx, cz) {
                    out.push((cx, cz));
                }
            }
        }
        return out;
    }
    for gz in z0.div_euclid(s.spacing)..=z1.div_euclid(s.spacing) {
        for gx in x0.div_euclid(s.spacing)..=x1.div_euclid(s.spacing) {
            let (cx, cz) = potential(seed, s, gx * s.spacing, gz * s.spacing);
            if (x0..=x1).contains(&cx) && (z0..=z1).contains(&cz) && is_start(seed, i, cx, cz) {
                out.push((cx, cz));
            }
        }
    }
    out
}

/// Les anneaux des sanctuaires-forts : nombre, distance (en chunks), et pieces du premier anneau.
pub const RING_COUNT: usize = 128;
pub const RING_DISTANCE: i32 = 32;
pub const RING_SPREAD: usize = 3;

/// Les terres ou glisse un sanctuaire-fort (stronghold_biased_to) : ni la mer, ni les rivieres, ni les rivages, ni les
/// marais.
pub fn ring_land(p: crate::pays::Pays) -> bool {
    use crate::pays::Pays::*;
    !p.is_ocean() && !matches!(p, River | FrozenRiver | Beach | SnowyBeach | StonyShore | Swamp | MangroveSwamp)
}

/// Les 128 chunks des sanctuaires-forts d'une graine (ConcentricRingsStructurePlacement), calcules une fois.
pub fn rings(seed: crate::gen::Seed) -> Arc<Vec<(i32, i32)>> {
    static CACHE: OnceLock<Mutex<HashMap<(u32, bool), Arc<Vec<(i32, i32)>>>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(HashMap::new()));
    if let Some(r) = cache.lock().unwrap().get(&(seed.n, seed.deep())) {
        return r.clone();
    }
    let r = Arc::new(ring_positions(seed));
    cache.lock().unwrap().insert((seed.n, seed.deep()), r.clone());
    r
}

fn ring_positions(seed: crate::gen::Seed) -> Vec<(i32, i32)> {
    use std::f64::consts::TAU;
    let mut rng = Rng::new(((seed.n as u64) << 16) ^ 0x5717_0A6E);
    let mut angle = rng.d() * TAU;
    let (mut on_ring, mut ring, mut spread) = (0usize, 0i32, RING_SPREAD);
    let mut out = Vec::with_capacity(RING_COUNT);
    for j in 0..RING_COUNT {
        let dist = (4 * RING_DISTANCE + RING_DISTANCE * ring * 6) as f64 + (rng.d() - 0.5) * RING_DISTANCE as f64 * 2.5;
        let (cx, cz) = ((angle.cos() * dist).round() as i32, (angle.sin() * dist).round() as i32);
        // Glisse vers une terre a 112 blocs au plus (une parmi celles trouvees, au hasard).
        let (bx, bz) = (cx * 16 + 8, cz * 16 + 8);
        let (mut pick, mut found) = ((cx, cz), 0);
        for dz in (-112..=112).step_by(16) {
            for dx in (-112..=112).step_by(16) {
                if ring_land(crate::gen::pays_at(seed, bx + dx, bz + dz)) {
                    if rng.range(0, found + 1) == 0 {
                        pick = ((bx + dx) >> 4, (bz + dz) >> 4);
                    }
                    found += 1;
                }
            }
        }
        out.push(pick);
        angle += TAU / spread as f64;
        on_ring += 1;
        if on_ring == spread {
            ring += 1;
            on_ring = 0;
            spread += 2 * spread / (ring as usize + 1);
            spread = spread.min(RING_COUNT - j);
            angle += rng.d() * TAU;
        }
    }
    out
}

// ---------------------------------------------------------------------------------------------------------------
// Assemblage par pieces.

/// Un connecteur (bloc jigsaw) : sa case et sa direction dans la piece, son nom, le nom qu'il cherche, et le reservoir
/// ou il cherche (`NO_POOL` : un connecteur d'arrivee, qui ne cherche rien).
#[derive(Clone, Copy, Debug)]
pub struct Conn {
    pub at: [i32; 3],
    pub dir: [i32; 3],
    pub name: u8,
    pub target: u8,
    pub pool: u8,
}

pub const NO_POOL: u8 = u8::MAX;
/// La piece vide d'un reservoir.
pub const EMPTY: u16 = u16::MAX;

/// Une piece : sa boite (bornes comprises, autour de son origine), ses connecteurs, rigide ou non, et si le terrain
/// l'epouse (la barbe).
#[derive(Clone, Copy, Debug)]
pub struct Template {
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub conns: &'static [Conn],
    pub rigid: bool,
    pub beard: bool,
}

/// Un reservoir : des pieces ponderees, et le reservoir de repli.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    pub entries: &'static [(u16, u16)],
    pub fallback: Option<u8>,
}

/// Un jeu de pieces. `flat` : les pieces se comparent sur le plan (structures de surface).
pub struct Plan {
    pub templates: &'static [Template],
    pub pools: &'static [Pool],
    pub flat: bool,
}

/// Une piece posee : son genre, son origine, son quart de tour, sa boite dans le monde, sa profondeur et sa graine.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Placed {
    pub t: u16,
    pub origin: [i32; 3],
    pub rot: u8,
    pub lo: [i32; 3],
    pub hi: [i32; 3],
    pub depth: u8,
    pub seed: u32,
}

impl Placed {
    /// La case du monde d'une case de la piece.
    pub fn world(&self, p: [i32; 3]) -> [i32; 3] {
        let t = transform(p, 0, self.rot);
        [self.origin[0] + t[0], self.origin[1] + t[1], self.origin[2] + t[2]]
    }

    /// La case de la piece d'une case du monde.
    pub fn local(&self, p: [i32; 3]) -> [i32; 3] {
        transform([p[0] - self.origin[0], p[1] - self.origin[1], p[2] - self.origin[2]], 0, (4 - self.rot) & 3)
    }

    /// La colonne (x, z) est-elle sous la piece ?
    pub fn covers(&self, x: i32, z: i32) -> bool {
        (self.lo[0]..=self.hi[0]).contains(&x) && (self.lo[2]..=self.hi[2]).contains(&z)
    }

    fn overlaps(&self, o: &Placed, flat: bool) -> bool {
        (0..3).all(|a| (flat && a == 1) || (self.lo[a] <= o.hi[a] && o.lo[a] <= self.hi[a]))
    }
}

/// Pose le genre `t` en `origin` avec ce quart de tour.
pub fn place(plan: &Plan, t: u16, origin: [i32; 3], rot: u8, depth: u8, seed: u32) -> Placed {
    let tp = &plan.templates[t as usize];
    let (a, b) = (transform(tp.lo, 0, rot), transform(tp.hi, 0, rot));
    let lo = std::array::from_fn(|k| origin[k] + a[k].min(b[k]));
    let hi = std::array::from_fn(|k| origin[k] + a[k].max(b[k]));
    Placed { t, origin, rot: rot & 3, lo, hi, depth, seed }
}

fn shuffle<T>(v: &mut [T], rng: &mut Rng) {
    for i in (1..v.len()).rev() {
        v.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
}

/// Les pieces d'un reservoir, chacune autant de fois que son poids, melangees (puis sans les redites).
fn shuffled(pool: &Pool, rng: &mut Rng) -> Vec<u16> {
    let mut v: Vec<u16> = pool.entries.iter().flat_map(|(t, w)| std::iter::repeat_n(*t, *w as usize)).collect();
    shuffle(&mut v, rng);
    v
}

/// Assemble une structure depuis la piece `start` posee en `at` : chaque connecteur, a son tour et dans un ordre
/// tire au sort, cherche une piece qui lui fasse face (JigsawPlacement.Placer). `ground(x, z)` : le sol, pour les
/// pieces rigides accrochees a une piece qui suit le terrain.
pub fn assemble(plan: &Plan, start: u16, at: [i32; 3], max_depth: u8, reach: i32, rng: &mut Rng, ground: &mut dyn FnMut(i32, i32) -> i32) -> Vec<Placed> {
    let rot = rng.range(0, 4) as u8;
    let first = place(plan, start, at, rot, 0, rng.next());
    let mut out = vec![first];
    let mut queue = VecDeque::from([0usize]);
    let inside = |p: &Placed| p.lo[0] >= at[0] - reach && p.hi[0] <= at[0] + reach && p.lo[2] >= at[2] - reach && p.hi[2] <= at[2] + reach;
    while let Some(i) = queue.pop_front() {
        let parent = out[i];
        let tp = &plan.templates[parent.t as usize];
        let mut conns: Vec<&Conn> = tp.conns.iter().filter(|c| c.pool != NO_POOL).collect();
        shuffle(&mut conns, rng);
        'conn: for c in conns {
            let wc = parent.world(c.at);
            let wd = transform(c.dir, 0, parent.rot);
            let tc = [wc[0] + wd[0], wc[1] + wd[1], wc[2] + wd[2]];
            let pool = &plan.pools[c.pool as usize];
            let mut list = Vec::new();
            if parent.depth < max_depth {
                list.extend(shuffled(pool, rng));
            }
            if let Some(fb) = pool.fallback {
                list.extend(shuffled(&plan.pools[fb as usize], rng));
            }
            let mut seen = Vec::new();
            for t in list {
                if t == EMPTY {
                    continue 'conn;
                }
                if seen.contains(&t) {
                    continue;
                }
                seen.push(t);
                let tt = &plan.templates[t as usize];
                let mut rots = [0u8, 1, 2, 3];
                shuffle(&mut rots, rng);
                for r in rots {
                    let mut ks: Vec<&Conn> = tt.conns.iter().filter(|k| k.name == c.target).collect();
                    shuffle(&mut ks, rng);
                    for k in ks {
                        if transform(k.dir, 0, r) != [-wd[0], -wd[1], -wd[2]] {
                            continue;
                        }
                        let ka = transform(k.at, 0, r);
                        let y = if !tt.rigid {
                            ground(tc[0], tc[2])
                        } else if tp.rigid {
                            tc[1] - ka[1]
                        } else {
                            ground(tc[0], tc[2]) - ka[1]
                        };
                        let child = place(plan, t, [tc[0] - ka[0], y, tc[2] - ka[2]], r, parent.depth + 1, hash(tc[0], tc[1], tc[2], rng.next()));
                        if !inside(&child) || out.iter().any(|o| o.overlaps(&child, plan.flat)) {
                            continue;
                        }
                        out.push(child);
                        if parent.depth < max_depth {
                            queue.push_back(out.len() - 1);
                        }
                        continue 'conn;
                    }
                }
            }
        }
    }
    out
}

/// La barbe d'une colonne : le sol que veulent les pieces rigides qui l'entourent (a six blocs au plus), et son poids.
/// Sous une piece, le sol affleure son plancher (que la piece pose a la place du dessus) ; autour, de moins en moins.
pub fn beard_target<'a, 'b>(pieces: impl Iterator<Item = (&'a Placed, &'b Template)>, x: i32, z: i32) -> Option<(i32, f32)> {
    let mut best: Option<(i32, f32)> = None;
    for (p, t) in pieces {
        if !t.rigid || !t.beard {
            continue;
        }
        let dx = (p.lo[0] - x).max(x - p.hi[0]).max(0) as f32;
        let dz = (p.lo[2] - z).max(z - p.hi[2]).max(0) as f32;
        let d = dx.hypot(dz);
        if d > 6.0 {
            continue;
        }
        let k = 1.0 - d / 7.0;
        let w = k * k * (3.0 - 2.0 * k);
        if best.is_none_or(|(_, bw)| w > bw) {
            best = Some((p.origin[1], w));
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    const SEED: u32 = 20251;

    /// E5 : chaque case tire un depart dans sa marge, assez loin de ses voisines ; le tirage triangulaire se resserre
    /// au milieu ; la frequence et la zone d'exclusion eclaircissent les avant-postes.
    #[test]
    fn sets_follow_spacing_separation_and_salt() {
        for (i, s) in SETS.iter().enumerate() {
            if s.spacing == 1 {
                continue;
            }
            let n = 12 * s.spacing;
            let starts: Vec<(i32, i32)> = (0..12).flat_map(|gz| (0..12).map(move |gx| (gx, gz))).map(|(gx, gz)| potential(SEED, s, gx * s.spacing + 3 % s.spacing, gz * s.spacing)).collect();
            for (k, &(cx, cz)) in starts.iter().enumerate() {
                let (gx, gz) = ((k % 12) as i32, (k / 12) as i32);
                assert!((0..s.spacing - s.separation).contains(&(cx - gx * s.spacing)), "{} : {cx}", s.name);
                assert!((0..s.spacing - s.separation).contains(&(cz - gz * s.spacing)));
                assert_eq!(potential(SEED, s, cx, cz), (cx, cz), "le depart est dans sa propre case");
            }
            for a in &starts {
                for b in &starts {
                    if a != b {
                        assert!((a.0 - b.0).abs().max((a.1 - b.1).abs()) > s.separation, "{} trop proches", s.name);
                    }
                }
            }
            if s.frequency >= 1.0 && s.exclusion.is_none() {
                assert_eq!(starts_in(SEED, i, 0, 0, n - 1, n - 1).len(), 144, "{}", s.name);
            }
        }
        // Le sel fait que deux ensembles de meme espacement ne tombent pas au meme endroit.
        let same = (0..40).filter(|g| potential(SEED, &SETS[PYRAMIDS], g * 32, 0) == potential(SEED, &SETS[IGLOOS], g * 32, 0)).count();
        assert!(same < 4);
        // Triangulaire : plus pres du milieu de la marge que le lineaire.
        let spread = |s: &Set| {
            let m = (s.spacing - s.separation) as f32;
            (0..400).map(|g| ((potential(SEED, s, g * s.spacing, 0).0 - g * s.spacing) as f32 - (m - 1.0) / 2.0).abs() / m).sum::<f32>() / 400.0
        };
        assert!(spread(&SETS[MONUMENTS]) < spread(&set("l", 32, 5, 10387313)) * 0.85);
        // Les avant-postes : un sur cinq des tirages, jamais a 10 chunks d'un village.
        let kept = (0..2000).filter(|g| {
            let (cx, cz) = potential(SEED, &SETS[OUTPOSTS], g * 32, 64);
            kept(SEED, &SETS[OUTPOSTS], cx, cz)
        });
        let k = kept.count();
        assert!((300..500).contains(&k), "{k}");
        let outposts = starts_in(SEED, OUTPOSTS, -600, -600, 600, 600);
        assert!(outposts.len() > 30 && outposts.len() < k, "{}", outposts.len());
        for (cx, cz) in outposts {
            assert!(starts_in(SEED, VILLAGES, cx - 10, cz - 10, cx + 10, cz + 10).is_empty());
        }
        // Les tresors enfouis : un chunk sur cent ; les mines, quatre sur mille.
        let t = starts_in(SEED, BURIED_TREASURES, 0, 0, 199, 199).len();
        let m = starts_in(SEED, MINESHAFTS, 0, 0, 199, 199).len();
        assert!((300..500).contains(&t) && (110..210).contains(&m), "{t} {m}");
    }

    /// E5 : 128 sanctuaires-forts, 3 puis 6, 10, 15, 21, 28, 36 et 9 par anneau, aux bonnes distances, sur la terre.
    #[test]
    fn rings_hold_128_forts() {
        let seed = crate::gen::Seed::current(SEED);
        let r = rings(seed);
        assert_eq!(r.len(), 128);
        assert!(Arc::ptr_eq(&r, &rings(seed)), "calcules une fois");
        let mut k = 0;
        for (ring, n) in [3, 6, 10, 15, 21, 28, 36, 9].into_iter().enumerate() {
            let mid = (4 + 6 * ring as i32) * RING_DISTANCE;
            for &(cx, cz) in &r[k..k + n] {
                let d = (cx as f32).hypot(cz as f32);
                assert!((d - mid as f32).abs() <= 40.0 + 8.0, "anneau {ring} : {d}");
            }
            k += n;
        }
        let land = r.iter().filter(|(cx, cz)| ring_land(crate::gen::pays_at(seed, cx * 16 + 8, cz * 16 + 8))).count();
        assert!(land >= 90, "{land} sur la terre");
    }

    static T: [Template; 2] = [
        Template { lo: [-1, 0, -1], hi: [1, 0, 1], conns: &[Conn { at: [1, 0, 0], dir: [1, 0, 0], name: 0, target: 1, pool: 0 }, Conn { at: [0, 0, 1], dir: [0, 0, 1], name: 0, target: 1, pool: 0 }], rigid: false, beard: false },
        Template { lo: [0, 0, -1], hi: [4, 0, 1], conns: &[Conn { at: [0, 0, 0], dir: [-1, 0, 0], name: 1, target: 0, pool: NO_POOL }, Conn { at: [4, 0, 0], dir: [1, 0, 0], name: 0, target: 1, pool: 0 }], rigid: true, beard: true },
    ];
    static P: [Pool; 2] = [Pool { entries: &[(1, 1)], fallback: Some(1) }, Pool { entries: &[(EMPTY, 1)], fallback: None }];

    /// E5 : les pieces s'accrochent face a face, sans se chevaucher, dans le rayon, jusqu'a la profondeur voulue.
    #[test]
    fn pieces_meet_face_to_face() {
        let plan = Plan { templates: &T, pools: &P, flat: true };
        let mut rng = Rng::new(3);
        let out = assemble(&plan, 0, [0, 70, 0], 3, 40, &mut rng, &mut |x, _| 70 + x / 4);
        // Deux branches de trois bras chacune, au plus.
        assert!((3..=7).contains(&out.len()), "{}", out.len());
        assert!(out.iter().all(|p| p.depth <= 4));
        for (i, a) in out.iter().enumerate() {
            for b in &out[i + 1..] {
                assert!(!a.overlaps(b, true));
            }
            // L'arrivee de chaque bras touche la sortie d'une autre piece.
            if a.t == 1 {
                let door = a.world([0, 0, 0]);
                let back = transform([-1, 0, 0], 0, a.rot);
                let before = [door[0] + back[0], door[2] + back[2]];
                assert!(out.iter().any(|o| o != a && o.covers(before[0], before[1])));
                // Rigide accroche a une piece qui suit le terrain : au niveau du sol sous son arrivee ; sinon, au niveau
                // de son parent.
                assert!(a.origin[1] == 70 + door[0] / 4 || out.iter().any(|o| o.t == 1 && o.origin[1] == a.origin[1] && o != a));
            }
        }
        // Profondeur 0 : seul le repli (vide) reste, rien ne s'accroche.
        let one = assemble(&plan, 0, [0, 70, 0], 0, 40, &mut Rng::new(3), &mut |_, _| 70);
        assert_eq!(one.len(), 1);
        // Un rayon trop court refuse les bras.
        let tight = assemble(&plan, 0, [0, 70, 0], 3, 3, &mut Rng::new(3), &mut |_, _| 70);
        assert_eq!(tight.len(), 1);
        // La barbe : 1 sous la piece (le sol a son plancher), de moins en moins autour, rien a sept blocs.
        let p = place(&plan, 1, [0, 80, 0], 0, 1, 0);
        assert_eq!(beard_target([(&p, &T[1])].into_iter(), 2, 0), Some((80, 1.0)));
        let (t, w) = beard_target([(&p, &T[1])].into_iter(), 2, 4).unwrap();
        assert!(t == 80 && w > 0.3 && w < 1.0);
        assert!(beard_target([(&p, &T[1])].into_iter(), 2, 8).is_none());
        // Aller-retour des coordonnees.
        let q = place(&plan, 1, [5, 80, -3], 3, 1, 0);
        assert_eq!(q.local(q.world([4, 0, 1])), [4, 0, 1]);
    }
}

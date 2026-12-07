//! G95 : le dōjō des épreuves de la generation 4, assemble comme la structure jigsaw trial_chambers de Minecraft 26.3 :
//! - au depart, une des deux salles du bout (chamber/end), son coin sur le coin du chunk, le pied de sa boite un cran
//!   sous une cote tiree entre 24 et 44 (Y −40 a −20) ; puis piece par piece jusqu'a la profondeur 20 et 116 blocs du
//!   depart, a dix blocs au moins du fond et du haut du monde (dimension_padding) ;
//! - les couloirs (plaques et tranches, leurs passerelles, escaliers, lanceurs et lustres), les carrefours, l'atrium et
//!   ses reliefs, les entrees, les galeries (droites, coudees, en escalier, piegees, eboulees, les rencontres), les
//!   salles (quatre a plan fixe, l'assemblage, l'eruption, la pente, le piedestal) et leurs ajouts, leurs couvercles ;
//! - les autels : un tirage par dōjō de leurs alias (pool_aliases) : le meme groupe d'archers pour les autels rapides
//!   et lents (squelettes, yuki-bushi ou doro-bushi), une sorte de melee (zombie, suna-oni ou araignee), une petite
//!   (nuppeppo, jorogumo, ishi-mushi ou oni enfant) ;
//! - les coffres scelles (et maudits, entre deux bougies rouges), les coffres de l'entree, des vivres, du carrefour, de
//!   recompense, les tonneaux du couloir et du carrefour, les lanceurs a fleches (table du couloir ou de la salle), les
//!   jarres garnies, les futons des seize couleurs et les bougies, a leurs places des gabarits ;
//! - le processeur des lampes de cuivre : une sur dix oxydee, trois sur dix ternie, trois sur dix exposee.
//!
//! Les tailles, les connecteurs, les reservoirs, les priorites et la place des autels, coffres, tonneaux, lanceurs,
//! jarres, futons et bougies sont ceux des gabarits ; les dessins sont a nous : tuf et cuivre.
use crate::blocks::*;
use crate::copper;
use crate::ishi::{self, MURAILLE_MOUSSUE, OYA, OYA_BRIQUES, OYA_BRIQUES_SCULPTEES, OYA_POLI, OYA_SCULPTE};
use crate::items::{self as it, Id, Stack};
use crate::kumitate::{self, Conn, Part, Pool, FACES};
use crate::util::{hash, Rng};

mod gabarits;
pub use crate::shiren::{LOOT_ENTRANCE, LOOT_SUPPLY, TRAP_CHAMBER, TRAP_CORRIDOR};
pub use gabarits::{ALIAS_MELEE, ALIAS_RANGED, ALIAS_SLOW_RANGED, ALIAS_SMALL_MELEE, POOLS, START_POOL, TEMPLATES};

type Cell = Option<(B, u8)>;

/// Un gabarit : sa sorte (`K_*`), son numero dans la sorte, ses processeurs (1 : les lampes de cuivre), sa taille, ses
/// connecteurs, et ses choses : (case, `T_*`, a, b).
#[derive(Clone, Copy, Debug)]
pub struct Tpl {
    pub kind: u8,
    pub n: u8,
    pub proc: u8,
    pub size: [i32; 3],
    pub conns: &'static [Conn],
    pub things: &'static [([i32; 3], u8, u8, u8)],
}

impl kumitate::Shape for Tpl {
    fn size(&self) -> [i32; 3] {
        self.size
    }
    fn conns(&self) -> &'static [Conn] {
        self.conns
    }
}

/// Les choses des gabarits : un autel (a : son reglage), un coffre scelle (a : maudit, b : son sens), un lanceur (a : son
/// sens dans `signal::DIRS6`, b : sa table), une jarre (a : garnie, b : son sens), un futon (a : sa couleur, b : son
/// sens, 4 pour le chevet), des bougies (a : leur couleur, 16 pour la cire nue, b : leur nombre), un coffre (a : sa
/// table), un tonneau (a : sa table), un hachi (a : 1 pour l'arbuste mort).
pub const T_SPAWNER: u8 = 1;
pub const T_VAULT: u8 = 2;
pub const T_DISPENSER: u8 = 3;
pub const T_POT: u8 = 4;
pub const T_BED: u8 = 5;
pub const T_CANDLE: u8 = 6;
pub const T_CHEST: u8 = 7;
pub const T_BARREL: u8 = 8;
pub const T_FLOWER_POT: u8 = 9;

pub const K_END: u8 = 0;
pub const K_ENTRANCE: u8 = 1;
pub const K_ATRIUM: u8 = 2;
pub const K_PLATE: u8 = 3;
pub const K_SLICE: u8 = 4;
pub const K_INTERSECTION: u8 = 5;
pub const K_CHAMBER: u8 = 6;
pub const K_HALLWAY: u8 = 7;
pub const K_RUBBLE: u8 = 8;
pub const K_CAP: u8 = 9;
pub const K_RELIEF: u8 = 10;
pub const K_GRAND_STAIRS: u8 = 11;
pub const K_WALKWAY: u8 = 12;
pub const K_STAIRS: u8 = 13;
pub const K_COVER: u8 = 14;
pub const K_HANGING: u8 = 15;
pub const K_DISPLAY: u8 = 16;
pub const K_FLOOR: u8 = 17;
pub const K_SUPPLY: u8 = 18;
pub const K_SPAWNER: u8 = 19;
pub const K_VAULT: u8 = 20;
pub const K_DISPENSER: u8 = 21;
pub const K_DECOR: u8 = 22;

/// Les tables des coffres du carrefour (chests/trial_chambers/intersection) et de recompense (reward) ; celles des
/// tonneaux du couloir (corridor) et du carrefour (intersection_barrel), dans les bits 4 et plus du tonneau.
pub const LOOT_INTERSECTION: u8 = 24;
pub const LOOT_REWARD: u8 = 25;
pub const BARREL_CORRIDOR: u8 = 2;
pub const BARREL_INTERSECTION: u8 = 3;

/// La profondeur (size), la portee (max_distance_from_center), la marge du monde (dimension_padding), les cotes du
/// depart (start_height −40 a −20).
pub const SIZE: u8 = 20;
pub const REACH: i32 = 116;
pub const PAD: i32 = 10;
pub const Y_MIN: i32 = 24;
pub const Y_MAX: i32 = 44;

fn pick_pool(pool: &Pool, rng: &mut Rng) -> u16 {
    let total: i32 = pool.entries.iter().map(|e| e.1 as i32).sum();
    let mut k = rng.range(0, total);
    pool.entries
        .iter()
        .find(|e| {
            k -= e.1 as i32;
            k < 0
        })
        .unwrap()
        .0
}

/// La salle du bout, tournee au hasard, son coin (sa case 0) sur le coin `at` du chunk, le pied de sa boite a `y − 1`.
pub fn start(rng: &mut Rng, at: [i32; 2], y: i32) -> Part {
    let rot = rng.range(0, 4) as u8;
    let id = pick_pool(&POOLS[START_POOL], rng);
    Part { id, origin: [at[0], y - 1, at[1]], rot, depth: 0 }
}

/// Le milieu de la boite du depart, a la cote tiree (la ou se regarde le pays, et le centre de la portee).
pub fn center(s: &Part, y: i32) -> [i32; 3] {
    let (lo, hi) = s.bb(TEMPLATES[s.id as usize].size);
    [(lo[0] + hi[0]) / 2, y, (lo[2] + hi[2]) / 2]
}

/// Les reservoirs du dōjō, ses alias tires : le meme groupe d'archers pour les autels rapides et lents.
pub fn pools(rng: &mut Rng) -> Vec<Pool> {
    let mut v = POOLS.to_vec();
    let g = rng.range(0, 3) as usize;
    v[ALIAS_RANGED.0] = POOLS[ALIAS_RANGED.1[g]];
    v[ALIAS_SLOW_RANGED.0] = POOLS[ALIAS_SLOW_RANGED.1[g]];
    v[ALIAS_MELEE.0] = POOLS[ALIAS_MELEE.1[rng.range(0, 3) as usize]];
    v[ALIAS_SMALL_MELEE.0] = POOLS[ALIAS_SMALL_MELEE.1[rng.range(0, 4) as usize]];
    v
}

/// Le reste du dōjō autour de sa salle du bout.
pub fn grow(rng: &mut Rng, start: Part, y: i32) -> Vec<Part> {
    let pools = pools(rng);
    kumitate::assemble(&TEMPLATES, &pools, start, center(&start, y), REACH, SIZE, PAD, rng)
}

/// Assemble un dōjō depuis le coin `at` d'un chunk, a la cote `y`.
pub fn assemble(rng: &mut Rng, at: [i32; 2], y: i32) -> Vec<Part> {
    let s = start(rng, at, y);
    grow(rng, s, y)
}

fn st(f: usize) -> Cell {
    Some((ishi::block(f), 0))
}

fn cu(form: u8, age: u8) -> Cell {
    Some((copper::id(form, age, true), 0))
}

fn bulb() -> Cell {
    Some((copper::id(copper::BULB, 0, true), 1))
}

/// Ce que devient un connecteur.
fn fin(f: u8) -> Cell {
    match f {
        0 => Some((AIR, 0)),
        10 => Some((TRIPWIRE, 0)),
        1 => st(OYA_BRIQUES),
        2 => st(OYA_POLI),
        3 => st(OYA_BRIQUES_SCULPTEES),
        4 => cu(copper::BLOCK, 0),
        5 => cu(copper::BLOCK, 3),
        6 => cu(copper::CUT, 3),
        7 => cu(copper::GRATE, 0),
        8 => cu(copper::GRATE, 3),
        9 => bulb(),
        _ => None,
    }
}

/// La chose d'un gabarit.
fn thing(code: u8, a: u8, b: u8) -> Cell {
    use crate::shiren::{spawner_meta, vault_meta, HOKO, POT_LOOT, SHIREN, V_INACTIVE};
    Some(match code {
        T_SPAWNER => (SHIREN, spawner_meta(a as usize, false)),
        T_VAULT => (HOKO, vault_meta(b, a == 1, V_INACTIVE)),
        T_DISPENSER => (DISPENSER, a | b << 4),
        T_POT => (crate::haniwa::HANIWA, b | if a == 1 { POT_LOOT } else { 0 }),
        T_BED => (crate::dyes::futon(a), bed_meta(b & 3, b & 4 != 0)),
        T_CANDLE => (if a >= 16 { ROSOKU } else { crate::dyes::candle(a) }, b.saturating_sub(1) & 3),
        T_CHEST => (CHEST, a),
        T_BARREL => (TARU, 2 | a << 4),
        _ => (crate::hachi::HACHI, if a == 1 { crate::hachi::meta_of(KAREKI).unwrap_or(0) } else { 0 }),
    })
}

/// Le connecteur est-il sur la face de la boite qu'il regarde, vers le dehors, et de cote ?
fn outward(t: &Tpl, c: &Conn) -> bool {
    let [sx, _, sz] = t.size;
    match c.front {
        0 => c.at[2] == 0,
        1 => c.at[2] == sz - 1,
        2 => c.at[0] == 0,
        3 => c.at[0] == sx - 1,
        _ => false,
    }
}

/// La case est-elle dans une porte : trois de large et cinq de haut autour d'un connecteur de cote tourne vers le dehors
/// (toute la largeur d'un couloir pour un connecteur au ras du sol) ?
fn door(t: &Tpl, x: i32, y: i32, z: i32) -> bool {
    let [sx, sy, sz] = t.size;
    t.conns.iter().any(|c| {
        if !outward(t, c) {
            return false;
        }
        let (across, along) = if c.front < 2 { (x - c.at[0], z - c.at[2]) } else { (z - c.at[2], x - c.at[0]) };
        let side = if c.front < 2 { sx } else { sz };
        let a = if c.front < 2 { x } else { z };
        if along != 0 || a < 1 || a > side - 2 {
            return false;
        }
        if c.at[1] <= 0 {
            across.abs() <= 8 && (1..=17.min(sy - 2)).contains(&y)
        } else {
            across.abs() <= 1 && (c.at[1] - 2).max(1) <= y && y <= (c.at[1] + 2).min(sy - 2)
        }
    })
}

/// Une coque de tuf : sol de tuf poli, murs de briques, colonnes sculptees aux angles, une ceinture de cuivre, des
/// lampes au plafond ; l'air dedans et dans les portes.
fn shell(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if door(t, x, y, z) {
        return Some((AIR, 0));
    }
    let (ex, ez) = (x == 0 || x == sx - 1, z == 0 || z == sz - 1);
    if y == 0 {
        return if (x - sx / 2).abs() <= 1 && (z - sz / 2).abs() <= 1 && sx > 6 && sz > 6 { cu(copper::CUT, 3) } else { st(OYA_POLI) };
    }
    if y == sy - 1 {
        return if !ex && !ez && x % 6 == 3 && z % 6 == 3 { bulb() } else { st(OYA_BRIQUES) };
    }
    if !ex && !ez {
        return Some((AIR, 0));
    }
    if ex && ez {
        return st(OYA_BRIQUES_SCULPTEES);
    }
    if y % 6 == 4 && sy > 8 {
        return cu(copper::BLOCK, 0);
    }
    st(OYA_BRIQUES)
}

/// Les portes d'une galerie : (sa case, le pied de son ouverture, le sens du dehors).
fn doors(t: &Tpl) -> Vec<([i32; 3], i32, u8)> {
    t.conns.iter().filter(|c| outward(t, c) && c.at[1] > 0).map(|c| (c.at, (c.at[1] - 2).max(1), c.front)).collect()
}

/// Une galerie : la coque ; son sol monte en pente douce entre deux portes de hauteurs differentes, ou une echelle de
/// corde mene aux portes trop hautes.
fn hallway(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let base = shell(t, x, y, z);
    let [sx, sy, sz] = t.size;
    if x == 0 || z == 0 || x == sx - 1 || z == sz - 1 || y == 0 || y == sy - 1 {
        return base;
    }
    let ds = doors(t);
    let Some(lo) = ds.iter().map(|d| d.1).min() else { return base };
    let flat = |y: i32| if y < lo { st(OYA_BRIQUES) } else { Some((AIR, 0)) };
    let dist = |a: [i32; 3]| (a[0] - x).abs() + (a[2] - z).abs();
    if ds.len() == 2 && ds[0].1 != ds[1].1 {
        let (a, b) = if ds[0].1 < ds[1].1 { (ds[0], ds[1]) } else { (ds[1], ds[0]) };
        let rise = b.1 - a.1;
        let run = (a.0[0] - b.0[0]).abs() + (a.0[2] - b.0[2]).abs();
        if rise <= run {
            let (da, db) = (dist(a.0), dist(b.0));
            let h = a.1 + (rise * da + (da + db) / 2) / (da + db).max(1);
            return if y < h { st(OYA_BRIQUES) } else { Some((AIR, 0)) };
        }
    }
    // L'echelle devant chaque porte trop haute, accrochee au mur sous elle.
    for (at, foot, front) in &ds {
        let f = FACES[*front as usize];
        if *foot > lo + 1 && [x, z] == [at[0] - f[0], at[2] - f[2]] && (lo..*foot).contains(&y) {
            return Some((ROPE_LADDER, crate::signal::attach_index(f) << 1));
        }
    }
    flat(y)
}

/// Un eboulis qui ferme la galerie : le pas du bas plein, puis les pierres tombees au fond.
fn rubble(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, sy, sz] = t.size;
    if x == 0 || x == sx - 1 || y == 0 || y == sy - 1 {
        return shell(t, x, y, z);
    }
    if sz == 1 {
        return match r % 5 {
            0 => Some((AIR, 0)),
            1 => cu(copper::GRATE, 0),
            2 => cu(copper::BLOCK, 0),
            _ => st(OYA_BRIQUES),
        };
    }
    if z == sz - 1 && !door(t, x, y, z) {
        return shell(t, x, y, z);
    }
    if y == 1 || (y == 2 && z >= 1) {
        return st(OYA);
    }
    if z >= 2 && r % 3 != 0 {
        return if r % 2 == 0 { st(OYA) } else { st(OYA_BRIQUES) };
    }
    Some((AIR, 0))
}

/// Une tranche de couloir : ses deux murs, son sol et sa voute, ouverte devant et derriere ; deux lampes dans chaque mur
/// et une a la voute.
fn slice(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let wall = x == 0 || x == sx - 1;
    if y == 0 || y == sy - 1 {
        return if y == sy - 1 && x == sx / 2 && z == sz / 2 { bulb() } else if y == 0 && x == sx / 2 { cu(copper::CUT, 3) } else { st(if y == 0 { OYA_POLI } else { OYA_BRIQUES }) };
    }
    if wall {
        return if z == sz / 2 && (y == 5 || y == 11) { bulb() } else if y % 6 == 3 { cu(copper::BLOCK, 3) } else { st(OYA_BRIQUES) };
    }
    Some((AIR, 0))
}

/// Une passerelle ou une plate-forme : son plancher de tuf poli et de grille, ses poteaux de cuivre aux angles.
fn walkway(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if y == 0 {
        return if (sx >= 3 && x == sx / 2) || (sz >= 3 && z == sz / 2) { cu(copper::GRATE, 0) } else { st(OYA_POLI) };
    }
    if sy >= 4 && sx >= 3 && sz >= 3 && (x == 0 || x == sx - 1) && (z == 0 || z == sz - 1) {
        return cu(copper::BLOCK, 0);
    }
    None
}

/// Un escalier qui monte sur la longueur de sa boite, vers le cote de son plus haut connecteur (une echelle pour le
/// puits de trois sur trois).
fn stairs(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if sx == 3 && sz == 3 {
        return match (x, z) {
            (1, 1) => Some((ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1)),
            (1, 2) => cu(copper::BLOCK, 0),
            _ => None,
        };
    }
    let along_x = sx > sz;
    let len = if along_x { sx } else { sz };
    let top = t.conns.iter().max_by_key(|c| c.at[1]).map(|c| c.at);
    let rising_up = top.is_none_or(|a| (if along_x { a[0] } else { a[2] }) * 2 >= len - 1);
    let u = if along_x { x } else { z };
    let u = if rising_up { u } else { len - 1 - u };
    let h = if len > 1 { (u * (sy - 1) + (len - 1) / 2) / (len - 1) } else { 0 };
    if y < h {
        return st(OYA_BRIQUES);
    }
    if y == h {
        // La marche monte vers le haut de la volee.
        let f: u8 = match (along_x, rising_up) {
            (true, true) => 0,
            (true, false) => 1,
            (false, true) => 2,
            (false, false) => 3,
        };
        return Some((ishi::id(OYA_BRIQUES, ishi::STAIRS).unwrap_or(ishi::block(OYA_BRIQUES)), f));
    }
    None
}

/// Le grand escalier de l'atrium : treize de large, il monte en s'eloignant de son connecteur.
fn grand_stairs(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let _ = x;
    let [_, sy, sz] = t.size;
    let h = (z * (sy - 1) + (sz - 1) / 2) / (sz - 1).max(1);
    if y < h {
        return st(OYA_BRIQUES);
    }
    if y == h {
        return Some((ishi::id(OYA_POLI, ishi::STAIRS).unwrap_or(ishi::block(OYA_POLI)), 2));
    }
    None
}

/// Un relief de l'atrium : un mur epais au fond, a l'oppose de son connecteur, et sa figure sculptee (un losange de tuf
/// sculpte cercle de cuivre).
fn relief(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let front = t.conns.first().map_or(2, |c| c.front);
    let (depth, len, u, v) = match front {
        0 => (sz - 1 - z, sx, x, y),
        1 => (z, sx, x, y),
        2 => (sx - 1 - x, sz, z, y),
        3 => (x, sz, z, y),
        _ => (sx - 1 - x, sz, z, y),
    };
    if depth > 1 {
        return None;
    }
    let d = (u - len / 2).abs() + (v - sy / 2).abs();
    if depth == 1 && d <= sy / 3 {
        return if d == sy / 3 { cu(copper::BLOCK, 3) } else { st(OYA_SCULPTE) };
    }
    if depth == 0 {
        return st(OYA_BRIQUES);
    }
    None
}

/// Un abri : un bloc de briques de tuf plein, une ceinture de cuivre tous les trois rangs, un dessus de grille.
fn cover(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let inx = sx < 3 || (1..sx - 1).contains(&x);
    let inz = sz < 3 || (1..sz - 1).contains(&z);
    if !inx || !inz {
        return None;
    }
    if y == sy - 1 && sy > 2 {
        return cu(copper::GRATE, 0);
    }
    if y % 3 == 2 {
        return cu(copper::BLOCK, 3);
    }
    st(OYA_BRIQUES)
}

/// Ce qui pend : une chaine au milieu, et en bas une plate-forme de tuf poli autour d'une lampe.
fn hanging(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, _, sz] = t.size;
    let (dx, dz) = (x - sx / 2, z - sz / 2);
    if y == 0 {
        return if (dx, dz) == (0, 0) { bulb() } else if dx.abs() <= 1 && dz.abs() <= 1 { st(OYA_POLI) } else { None };
    }
    if (dx, dz) == (0, 0) {
        return Some((IRON_CHAIN, 0));
    }
    None
}

/// Un massif de l'entree : une bordure de cuivre taille, de la terre, un buisson de feuillage.
fn display(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let edge = x == 0 || z == 0 || x == sx - 1 || z == sz - 1;
    if y == 0 {
        return if edge { cu(copper::CUT, 3) } else { Some((DIRT, 0)) };
    }
    let (cx, cz, cy) = (2 * x - (sx - 1), 2 * z - (sz - 1), 2 * (y - 1) - (sy - 2));
    if !edge && cx * cx + cz * cz + cy * cy <= (sx - 2) * (sx - 2) + 2 {
        return Some((LEAVES, 0));
    }
    None
}

/// Un morceau du sol d'une salle : son dallage, et une rampe pour les morceaux de cinq sur dix ; un pilier sous ce qui
/// est pose plus haut.
fn floor(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if t.things.iter().any(|(p, _, _, _)| p[0] == x && p[2] == z && y < p[1]) {
        return st(OYA_BRIQUES);
    }
    if sx == 5 && sz == 10 && sy == 7 {
        let h = (z * 3 + 4) / 9;
        return if y < h { st(OYA_BRIQUES) } else if y == h { st(OYA_POLI) } else { None };
    }
    if y == 0 {
        return if (x + z) % 4 == 0 { cu(copper::CUT, 3) } else { st(OYA_POLI) };
    }
    None
}

/// Le socle d'un autel, a la matiere de sa creature : sculpte de cuivre aux angles.
fn spawner_base(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let Some(cfg) = t.things.iter().find(|th| th.1 == T_SPAWNER).map(|th| th.2) else { return None };
    let corner = (x == 0 || x == 2) && (z == 0 || z == 2);
    if y == 0 {
        if corner {
            return cu(copper::CHISELED, 0);
        }
        return match cfg {
            0 => st(OYA_SCULPTE),
            1 => st(MURAILLE_MOUSSUE),
            2 => st(ishi::SAGAN_SCULPTE),
            3 | 5 => Some((STONE, 0)),
            4 => Some((COBBLE, 0)),
            6 => st(ishi::ISHIGAKI),
            7 => Some((MOSS, 0)),
            8 | 11 => Some((BONE_BLOCK, 0)),
            9 | 12 => Some((crate::kori::ASSHUKU, 0)),
            _ => Some((crate::blocks::DORO, 0)),
        };
    }
    if y == 1 && corner && matches!(cfg, 3 | 5) {
        return Some((COBWEB, 0));
    }
    None
}

/// Une case d'une piece du dōjō de la generation 4 (coordonnees du gabarit), avant ses processeurs.
pub fn draw(t: &Tpl, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    if let Some((_, code, a, b)) = t.things.iter().find(|th| th.0 == [x, y, z]) {
        return thing(*code, *a, *b);
    }
    if let Some(c) = t.conns.iter().find(|c| c.at == [x, y, z]) {
        return fin(c.fin);
    }
    let r = hash(x, y, z, seed);
    match t.kind {
        K_END | K_ENTRANCE | K_ATRIUM | K_INTERSECTION | K_CHAMBER => {
            // Le bassin du premier carrefour.
            let [sx, _, sz] = t.size;
            if t.kind == K_INTERSECTION && t.n == 1 && y == 1 && (x - sx / 2).abs() <= 4 && (z - sz / 2).abs() <= 4 {
                return Some((WATER, 0));
            }
            shell(t, x, y, z)
        }
        K_HALLWAY => hallway(t, x, y, z),
        K_RUBBLE => rubble(t, x, y, z, r),
        K_PLATE => (y == 0).then(|| (ishi::block(if x == t.size[0] / 2 { OYA_BRIQUES_SCULPTEES } else { OYA_BRIQUES }), 0)),
        K_SLICE => slice(t, x, y, z),
        K_CAP => st(if [x, y] == [2, 2] { OYA_BRIQUES_SCULPTEES } else { OYA_BRIQUES }),
        K_RELIEF => relief(t, x, y, z),
        K_GRAND_STAIRS => grand_stairs(t, x, y, z),
        K_WALKWAY => walkway(t, x, y, z),
        K_STAIRS => stairs(t, x, y, z),
        K_COVER => cover(t, x, y, z),
        K_HANGING => hanging(t, x, y, z),
        K_DISPLAY => display(t, x, y, z),
        K_FLOOR => floor(t, x, y, z),
        K_SUPPLY if t.size[1] == 2 && y == 0 => st(if (x + z) % 2 == 0 { OYA_BRIQUES_SCULPTEES } else { OYA_POLI }),
        K_SPAWNER => spawner_base(t, x, y, z),
        K_VAULT => {
            let v = t.things.iter().find(|th| th.1 == T_VAULT).map(|th| th.0)?;
            if y < v[1] {
                return st(if y == 0 { OYA_POLI } else { OYA_BRIQUES });
            }
            None
        }
        K_DISPENSER => {
            // Le lanceur du couloir et celui du sol se declenchent sur la plaque devant eux ; ceux des murs des salles,
            // par un bouton de pierre de chaque cote.
            let (p, _, d, table) = t.things.iter().find(|th| th.1 == T_DISPENSER)?;
            let f = crate::signal::DIRS6[*d as usize];
            let front = [p[0] + f[0], p[1] + f[1], p[2] + f[2]];
            if f[1] != 0 || *table == TRAP_CORRIDOR {
                return ([x, y, z] == front).then_some((STONE_PLATE, 0));
            }
            let side = [f[2], 0, -f[0]];
            let back = crate::signal::attach_index([-f[0], 0, -f[2]]) << 1;
            [1, -1].iter().any(|k| [x, y, z] == [front[0] + k * side[0], front[1], front[2] + k * side[2]]).then_some((BUTTON, back))
        }
        K_DECOR if t.size == [1, 4, 3] => match (y, z) {
            (0, 1) => bulb(),
            (_, 0 | 2) => st(OYA_BRIQUES),
            _ => None,
        },
        _ => None,
    }
}

/// Le processeur des lampes (trial_chambers_copper_bulb_degradation) : une sur dix oxydee, puis une sur trois ternie,
/// puis une sur deux exposee ; toujours allumees.
fn rules(b: (B, u8), x: i32, y: i32, z: i32, seed: u32) -> (B, u8) {
    if !copper::is_bulb(b.0) {
        return b;
    }
    let r = |k: i32| hash(x, y + 991 * k, z, seed) % 10000;
    let age = if r(1) < 1000 {
        3
    } else if r(2) < 3333 {
        2
    } else if r(3) < 5000 {
        1
    } else {
        0
    };
    (copper::id(copper::BULB, age, true), b.1)
}

/// Une case d'une piece du dōjō de la generation 4 (coordonnees du gabarit) : son dessin et ses processeurs.
pub fn cell4(id: u16, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let t = &TEMPLATES[id as usize];
    if !(0..3).all(|k| (0..t.size[k]).contains(&[x, y, z][k])) {
        return None;
    }
    let b = draw(t, x, y, z, seed)?;
    if t.proc == 1 {
        return Some(rules(b, x, y, z, seed));
    }
    Some(b)
}

fn weighted<T: Copy>(rng: &mut Rng, table: &[(T, i32)]) -> T {
    let total: i32 = table.iter().map(|e| e.1).sum();
    let mut k = rng.range(0, total);
    for e in table {
        k -= e.1;
        if k < 0 {
            return e.0;
        }
    }
    table[0].0
}

/// Un objet use (set_damage : il lui reste de `lo` a `hi` de sa solidite).
fn worn(rng: &mut Rng, id: Id, lo: f32, hi: f32) -> Stack {
    let mut s = Stack::new(id, 1);
    let max = it::max_dur(id);
    if max > 0 {
        s.dur = ((max as f32 * (lo + rng.f() * (hi - lo))) as u16).clamp(1, max);
    }
    s
}

/// Un enchantement tire parmi ceux que l'objet peut porter, a un niveau au hasard (enchant_randomly).
fn enchanted(rng: &mut Rng, mut s: Stack) -> Stack {
    use crate::ench;
    let pool: Vec<u8> = (0..ench::COUNT).filter(|e| ench::fits(*e, s.id)).collect();
    if let Some(&e) = pool.get(rng.range(0, pool.len().max(1) as i32) as usize) {
        s.ench = ench::Ench::NONE.with(e, rng.range(1, ench::DEFS[e as usize].max as i32 + 1) as u8);
    }
    s
}

fn n(rng: &mut Rng, id: Id, lo: i32, hi: i32) -> Stack {
    Stack::new(id, rng.range(lo, hi + 1).min(it::max_stack(id) as i32) as u8)
}

/// Une a trois piles d'une table, chacune dans une case libre tiree.
fn rolls(rng: &mut Rng, mut one: impl FnMut(&mut Rng) -> Stack) -> Vec<Option<Stack>> {
    let mut slots = vec![None; 27];
    for _ in 0..rng.range(1, 4) {
        let s = one(rng);
        let free: Vec<usize> = (0..27).filter(|k| slots[*k].is_none()).collect();
        if let Some(k) = free.get(rng.range(0, free.len().max(1) as i32) as usize) {
            slots[*k] = Some(s);
        }
    }
    slots
}

/// Ce que tient un coffre du dōjō a ces tables : le carrefour (chests/trial_chambers/intersection) et la recompense
/// (reward, celle du coffre scelle).
pub fn chest_loot(table: u8, rng: &mut Rng) -> Option<Vec<Option<Stack>>> {
    match table {
        LOOT_INTERSECTION => Some(rolls(rng, |rng| match weighted(rng, &[(0, 1), (1, 5), (2, 5), (3, 5), (4, 10), (5, 20), (6, 20), (7, 20)]) {
            0 => Stack::new(DIAMOND_BLOCK as Id, 1),
            1 => n(rng, crate::toro::KOBAN_BLOCK as Id, 1, 3),
            2 => worn(rng, it::tool_id(it::AXE, 3), 0.1, 0.5),
            3 => worn(rng, it::tool_id(it::PICK, 3), 0.1, 0.5),
            4 => n(rng, it::DIAMOND, 1, 2),
            5 => n(rng, crate::kagami::KAGAMI as Id, 1, 4),
            6 => n(rng, it::SUISHO, 8, 20),
            _ => n(rng, IRON_BLOCK as Id, 1, 2),
        })),
        LOOT_REWARD => {
            let mut slots = vec![None; 27];
            for s in crate::shiren::vault_loot(rng, false) {
                let free: Vec<usize> = (0..27).filter(|k| slots[*k].is_none()).collect();
                if let Some(k) = free.get(rng.range(0, free.len().max(1) as i32) as usize) {
                    slots[*k] = Some(s);
                }
            }
            Some(slots)
        }
        _ => None,
    }
}

/// Ce que tient un tonneau du dōjō : le couloir (chests/trial_chambers/corridor) ou le carrefour (intersection_barrel).
pub fn barrel_loot(table: u8, rng: &mut Rng) -> Vec<Option<Stack>> {
    use crate::woods::{ema, planks, TAKE};
    if table == BARREL_INTERSECTION {
        return rolls(rng, |rng| match weighted(rng, &[(0, 1), (1, 1), (2, 1), (3, 1), (4, 1), (5, 4), (6, 4), (7, 10), (8, 10)]) {
            0 => {
                let s = worn(rng, it::tool_id(it::AXE, 3), 0.4, 0.9);
                enchanted(rng, s)
            }
            1 => worn(rng, it::tool_id(it::PICK, 3), 0.15, 0.8),
            2 => n(rng, it::DIAMOND, 1, 3),
            3 => Stack::new(it::HOIBAN, 1),
            4 => n(rng, it::BUCKET, 1, 2),
            5 => worn(rng, it::tool_id(it::AXE, 6), 0.15, 0.8),
            6 => worn(rng, it::tool_id(it::PICK, 6), 0.15, 0.8),
            7 => n(rng, planks(TAKE) as Id, 5, 15),
            _ => n(rng, it::EDAMAME, 6, 10),
        });
    }
    rolls(rng, |rng| match weighted(rng, &[(0, 1), (1, 1), (2, 2), (3, 2), (4, 2), (5, 2), (6, 2), (7, 2), (8, 2), (9, 3)]) {
        0 => {
            let s = worn(rng, it::tool_id(it::AXE, 2), 0.4, 0.9);
            enchanted(rng, s)
        }
        1 => n(rng, it::MITSURO, 2, 8),
        2 => worn(rng, it::tool_id(it::AXE, 1), 0.15, 0.8),
        3 => worn(rng, it::tool_id(it::PICK, 1), 0.15, 0.8),
        4 => n(rng, it::PEARL, 1, 2),
        5 => n(rng, ema(TAKE) as Id, 1, 4),
        6 => n(rng, planks(TAKE) as Id, 3, 6),
        7 => n(rng, crate::ashiba::ASHIBA as Id, 2, 10),
        8 => n(rng, TORCH as Id, 3, 6),
        _ => n(rng, ishi::block(OYA) as Id, 8, 20),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G95 : les gabarits et les reservoirs se tiennent ; le dōjō se deploie depuis sa salle du bout jusqu'a ses salles,
    /// ses couloirs et ses autels, dans sa portee, sans pieces qui se chevauchent hors de leur mere.
    #[test]
    fn the_trial_chambers_are_minecraft_s() {
        for p in POOLS.iter() {
            for (t, _) in p.entries {
                assert!(*t == kumitate::EMPTY || (*t as usize) < TEMPLATES.len());
            }
        }
        for t in TEMPLATES.iter() {
            for c in t.conns {
                assert!(c.pool == kumitate::NO_POOL || (c.pool as usize) < POOLS.len());
                assert!((0..3).all(|k| (0..t.size[k]).contains(&c.at[k])));
            }
            for th in t.things {
                assert!((0..3).all(|k| (0..t.size[k]).contains(&th.0[k])));
            }
        }
        let mut kinds = std::collections::HashSet::new();
        let mut spawners = std::collections::HashSet::new();
        let mut total = 0;
        for k in 0..12u64 {
            let mut rng = Rng::new(7 + k);
            let y = rng.range(Y_MIN, Y_MAX + 1);
            let parts = assemble(&mut rng, [0, 0], y);
            assert!(matches!(TEMPLATES[parts[0].id as usize].kind, K_END));
            assert_eq!(parts[0].origin[1], y - 1);
            total += parts.len();
            let c = center(&parts[0], y);
            for p in &parts {
                let t = &TEMPLATES[p.id as usize];
                kinds.insert(t.kind);
                let (lo, hi) = p.bb(t.size);
                assert!(lo[1] >= PAD && hi[1] < crate::chunk::H as i32 - PAD);
                assert!((lo[0] - c[0]).abs() <= REACH && (hi[2] - c[2]).abs() <= REACH && p.depth <= SIZE + 1);
                for th in t.things.iter().filter(|th| th.1 == T_SPAWNER) {
                    spawners.insert(th.2);
                }
            }
        }
        assert!(total > 12 * 40, "{total}");
        for k in [K_END, K_SLICE, K_PLATE, K_HALLWAY, K_CHAMBER, K_SPAWNER, K_VAULT, K_DECOR, K_INTERSECTION] {
            assert!(kinds.contains(&k), "sorte {k}");
        }
        assert!(spawners.len() >= 4, "{spawners:?}");
    }

    /// G95 : les alias : le meme groupe d'archers pour les autels rapides et lents ; les tables des coffres et tonneaux.
    #[test]
    fn the_trial_chambers_aliases_and_loot() {
        for k in 0..30 {
            let v = pools(&mut Rng::new(k));
            let r = ALIAS_RANGED.1.iter().position(|i| v[ALIAS_RANGED.0].entries == POOLS[*i].entries).unwrap();
            let s = ALIAS_SLOW_RANGED.1.iter().position(|i| v[ALIAS_SLOW_RANGED.0].entries == POOLS[*i].entries).unwrap();
            assert_eq!(r, s);
            assert!(!v[ALIAS_MELEE.0].entries.is_empty() && !v[ALIAS_SMALL_MELEE.0].entries.is_empty());
        }
        let mut rng = Rng::new(3);
        for _ in 0..50 {
            let c = barrel_loot(BARREL_CORRIDOR, &mut rng);
            let k = c.iter().flatten().count();
            assert!((1..=3).contains(&k));
            let i = chest_loot(LOOT_INTERSECTION, &mut rng).unwrap();
            assert!(i.iter().flatten().all(|s| s.n >= 1));
            assert!(barrel_loot(BARREL_INTERSECTION, &mut rng).iter().flatten().count() >= 1);
        }
        assert!(chest_loot(LOOT_REWARD, &mut rng).is_some() && chest_loot(LOOT_SUPPLY, &mut rng).is_none());
    }
}

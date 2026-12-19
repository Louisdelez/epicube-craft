//! G96 : l'Onigashima de la generation 4, assemble comme la structure jigsaw bastion_remnant de Minecraft 26.3 :
//! - au depart, l'une des quatre formes a chances egales (les logis, les etables, le tresor, le pont), tournee au hasard,
//!   son coin sur le coin du chunk et le pied de sa boite a la cote 32 (start_height 33) ; puis piece par piece jusqu'a la
//!   profondeur 6 et 80 blocs du depart, sans marge du monde ;
//! - les reservoirs et leurs poids, les connecteurs et leurs joints sont ceux des gabarits : murs, remparts et leurs
//!   plaques, logis a etages, cours, chemins, etables et leurs rampes, poteaux, bassin de lave et son tas d'or, murs,
//!   coins et toits du tresor, ponts, maisons, la porte du pont et ses jambes ;
//! - les gardes : inoshishi-bito (a l'arbalete ou a l'epee), inoshishi-musha et yama-inoshishi, aux places des gabarits
//!   et tires de leurs reservoirs (l'element vide compris) ;
//! - les coffres (tresor, bastion, pont, etables) et la stele des yogan-nuppeppo a leurs places ;
//! - les douze processeurs de degradation, regle par regle et dans leur ordre : briques fendues, sumi-ishi dore, trous ;
//!   celui des hauts remparts creuse de plus en plus haut au-dessus du pied du depart.
//!
//! Les tailles, les connecteurs, les reservoirs et la place des coffres, de la stele et des gardes sont ceux des
//! gabarits ; les dessins sont a nous, en sumi-ishi.
use crate::blocks::*;
use crate::ishi::{self, SUMI, SUMI_BRIQUES, SUMI_DORE, SUMI_FENDU, SUMI_POLI, SUMI_SCULPTE};
use crate::kumitate::{self, Conn, Part, Pool};
use crate::mobs as mk;
use crate::util::{hash, Rng};

mod gabarits;
pub use crate::onigashima::{LOOT_BRIDGE, LOOT_OTHER, LOOT_STABLE, LOOT_TREASURE};
pub use gabarits::{POOLS, START_POOL, TEMPLATES};

type Cell = Option<(B, u8)>;

/// Un gabarit : sa sorte (`K_*`), son numero dans la sorte, son processeur (`P_*`, 0 : aucun), sa taille, ses
/// connecteurs, et ses choses : (case, `T_*`, a).
#[derive(Clone, Copy, Debug)]
pub struct Tpl {
    pub kind: u8,
    pub n: u8,
    pub proc: u8,
    pub size: [i32; 3],
    pub conns: &'static [Conn],
    pub things: &'static [([i32; 3], u8, u8)],
}

impl kumitate::Shape for Tpl {
    fn size(&self) -> [i32; 3] {
        self.size
    }
    fn conns(&self) -> &'static [Conn] {
        self.conns
    }
}

/// Les choses des gabarits : un coffre (a : sa table), la stele (des yogan-nuppeppo), un garde (a : `M_*`).
pub const T_CHEST: u8 = 1;
pub const T_SPAWNER: u8 = 2;
pub const T_MOB: u8 = 3;

pub const M_CROSSBOW: u8 = 0;
pub const M_SWORD: u8 = 1;
pub const M_BRUTE: u8 = 2;
pub const M_HOGLIN: u8 = 3;

pub const K_AIR: u8 = 0;
pub const K_WALL: u8 = 1;
pub const K_RAMPART: u8 = 2;
pub const K_PLATE: u8 = 3;
pub const K_UNIT: u8 = 4;
pub const K_CENTER: u8 = 5;
pub const K_PATH: u8 = 6;
pub const K_STABLE_STAIRS: u8 = 7;
pub const K_STABLE: u8 = 8;
pub const K_POST: u8 = 9;
pub const K_BASIN: u8 = 10;
pub const K_HOARD: u8 = 11;
pub const K_TWALL: u8 = 12;
pub const K_OUTER: u8 = 13;
pub const K_CORNER: u8 = 14;
pub const K_ROOF: u8 = 15;
pub const K_TRAMPART: u8 = 16;
pub const K_EXT_BRIDGE: u8 = 17;
pub const K_HOUSE: u8 = 18;
pub const K_STAIRS: u8 = 19;
pub const K_BRIDGE: u8 = 20;
pub const K_LEG: u8 = 21;
pub const K_GATE: u8 = 22;
pub const K_MOB: u8 = 23;
pub const K_LINK: u8 = 24;

/// Les processeurs : bastion_generic_degradation, bridge, rampart_degradation, entrance_replacement,
/// stable_degradation, side_wall_degradation, treasure_rooms, high_wall, bottom_rampart, high_rampart, roof, housing.
pub const P_GENERIC: u8 = 1;
pub const P_HIGH_RAMPART: u8 = 10;

/// La profondeur (size), la portee (max_distance_from_center), la cote du depart (start_height) ; le pied de la boite
/// du depart est un cran plus bas.
pub const SIZE: u8 = 6;
pub const REACH: i32 = 80;
pub const START_Y: i32 = 33;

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

/// La piece de depart, tournee au hasard, son coin (sa case 0) sur le coin `at` du chunk, le pied de sa boite a 32.
pub fn start(rng: &mut Rng, at: [i32; 2]) -> Part {
    let rot = rng.range(0, 4) as u8;
    let id = pick_pool(&POOLS[START_POOL], rng);
    Part { id, origin: [at[0], START_Y - 1, at[1]], rot, depth: 0 }
}

/// Le milieu de la boite du depart, un cran au-dessus de son pied (a la cote 33 : la ou se regarde le pays, et le
/// centre de la portee).
pub fn center(s: &Part) -> [i32; 3] {
    let (lo, hi) = s.bb(TEMPLATES[s.id as usize].size);
    [(lo[0] + hi[0]) / 2, lo[1] + 1, (lo[2] + hi[2]) / 2]
}

/// Le reste du bastion autour de sa piece de depart.
pub fn grow(rng: &mut Rng, start: Part) -> Vec<Part> {
    kumitate::assemble(&TEMPLATES, &POOLS, start, center(&start), REACH, SIZE, 0, rng)
}

/// Assemble un bastion depuis le coin `at` d'un chunk.
pub fn assemble(rng: &mut Rng, at: [i32; 2]) -> Vec<Part> {
    let s = start(rng, at);
    grow(rng, s)
}

fn st(f: usize) -> Cell {
    Some((ishi::block(f), 0))
}

const AIR_: Cell = Some((AIR, 0));

fn bricks() -> Cell {
    st(SUMI_BRIQUES)
}

fn br_if(c: bool) -> Cell {
    if c {
        bricks()
    } else {
        None
    }
}

/// Ce que devient un connecteur.
fn fin(f: u8) -> Cell {
    match f {
        0 => AIR_,
        1 => bricks(),
        2 => Some((BASALT, 0)),
        3 => st(SUMI),
        4 => st(SUMI_FENDU),
        5 => st(ishi::BASALTE_POLI),
        6 => Some((GOLD_BLOCK, 0)),
        _ => Some((ishi::id(SUMI_BRIQUES, ishi::STAIRS).unwrap_or(ishi::block(SUMI_BRIQUES)), 2)),
    }
}

/// La chose d'un gabarit (les gardes ne sont pas des blocs).
fn thing(code: u8, a: u8) -> Cell {
    match code {
        T_CHEST => Some((CHEST, a)),
        T_SPAWNER => Some((SPAWNER, mk::YOGAN_NUPPE as u8)),
        _ => None,
    }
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

/// La case est-elle dans un passage : trois de large et trois de haut au-dessus d'un connecteur de cote tourne vers le
/// dehors, sur `depth` cases depuis la face ?
fn door(t: &Tpl, x: i32, y: i32, z: i32, depth: i32) -> bool {
    let [sx, _, sz] = t.size;
    t.conns.iter().any(|c| {
        if !outward(t, c) {
            return false;
        }
        let (across, inward) = match c.front {
            0 => (x - c.at[0], z),
            1 => (x - c.at[0], sz - 1 - z),
            2 => (z - c.at[2], x),
            _ => (z - c.at[2], sx - 1 - x),
        };
        let foot = c.at[1].max(1);
        across.abs() <= 1 && inward < depth && (foot..foot + 3).contains(&y)
    })
}

fn edge(v: i32, s: i32) -> bool {
    v == 0 || v == s - 1
}

/// Le creux de depart : une coupole d'air (toute la hauteur pour les etables) dans le roc de Yomi.
fn carve(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let u = (2 * x - (sx - 1)) as f32 / sx as f32;
    let v = (2 * z - (sz - 1)) as f32 / sz as f32;
    let r = if t.n == 2 { 1.0 } else { 1.0 - 0.65 * y as f32 / (sy - 1) as f32 };
    (u * u + v * v <= r * r).then_some((AIR, 0))
}

/// Un mur massif de sumi-ishi brut : deux cases d'epaisseur, une ceinture de briques, ca et la de l'or ; des salles
/// dedans, un plancher tous les six rangs ; une terrasse creneelee ; les passages des connecteurs de cote.
fn wall(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, sy, sz] = t.size;
    if door(t, x, y, z, 3) {
        return AIR_;
    }
    let outer = x < 2 || x >= sx - 2 || z < 2 || z >= sz - 2;
    if y == sy - 1 {
        return if (edge(x, sx) || edge(z, sz)) && (x + z) % 2 == 0 { st(SUMI) } else { AIR_ };
    }
    if y == sy - 2 || y == 0 {
        return st(if y == 0 { SUMI } else { SUMI_POLI });
    }
    if outer {
        if r % 300 == 0 {
            return Some((GOLD_BLOCK, 0));
        }
        return st(if y % 8 == 4 { SUMI_BRIQUES } else { SUMI });
    }
    // La porte du pont : un fosse de lave au pied.
    if t.kind == K_WALL && t.n == 6 && y == 1 && (z - sz / 2).abs() <= 1 {
        return Some((LAVA, 0));
    }
    if y % 6 == 0 {
        return bricks();
    }
    AIR_
}

/// Une tour de rempart : un mur de briques, des piliers de basalte aux angles, des meurtrieres, un plancher tous les
/// huit rangs, des creneaux.
fn tower(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if door(t, x, y, z, 2) {
        return AIR_;
    }
    let (ex, ez) = (edge(x, sx), edge(z, sz));
    if y == sy - 1 {
        return if (ex || ez) && (x + z) % 2 == 0 { bricks() } else { AIR_ };
    }
    if ex && ez {
        return Some((BASALT, 0));
    }
    if ex || ez {
        let along = if ex { z } else { x };
        if y % 8 >= 3 && y % 8 <= 4 && along % 4 == 2 {
            return AIR_;
        }
        return bricks();
    }
    if y % 8 == 0 || y == sy - 2 {
        return st(if y == 0 { SUMI } else { SUMI_POLI });
    }
    AIR_
}

/// Une salle de logis : son sol, son plafond, ses murs de briques aux fenetres, ses piliers de basalte ; le toit,
/// creneele, quand la piece n'a que trois rangs.
fn unit(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let (ex, ez) = (edge(x, sx), edge(z, sz));
    if sy <= 3 {
        return match y {
            0 => bricks(),
            1 if (ex || ez) && (x + z) % 2 == 0 => st(SUMI),
            _ => None,
        };
    }
    if door(t, x, y, z, 1) {
        return AIR_;
    }
    if y == 0 || y == sy - 1 {
        return bricks();
    }
    if ex && ez {
        return Some((BASALT, 0));
    }
    if ex || ez {
        let along = if ex { z } else { x };
        return if (2..=3).contains(&y) && along % 3 == 1 { AIR_ } else { bricks() };
    }
    AIR_
}

/// La cour : un sol de sumi-ishi, des carres de sable des ames ou pousse le reishi, des piliers sculptes aux angles.
fn court(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, _, sz] = t.size;
    let soul = !edge(x, sx) && !edge(z, sz) && (x + z) % 3 == 0;
    match y {
        0 => Some(if soul { (SOUL_SAND, 0) } else { (ishi::block(SUMI), 0) }),
        1 if soul && r % 2 == 0 => Some((REISHI, (r >> 4) as u8 & 3)),
        _ if edge(x, sx) && edge(z, sz) && y <= 3 => st(SUMI_SCULPTE),
        _ => AIR_,
    }
}

/// Une rampe des etables : son tablier monte vers le plus haut connecteur, sur cinq de large ; le reste, un sol plat.
fn ramp(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    let top = t.conns.iter().filter(|c| c.front == 4).max_by_key(|c| c.at[1]).map(|c| c.at);
    let h = match top {
        Some(a) if (z - a[2]).abs() <= 2 => ((sx - 1 - (x - a[0]).abs()) * a[1] + (sx - 1) / 2) / (sx - 1).max(1),
        _ => 0,
    };
    if y < h {
        return br_if(x % 4 == 0 || y == h - 1);
    }
    if y == h {
        return Some((ishi::block(if edge(z, sz) || edge(x, sx) { SUMI } else { SUMI_BRIQUES }), 0));
    }
    (y < sy).then_some((AIR, 0))
}

/// Un enclos : son sol (une bande de basalte tous les quatre), une barriere de briques de deux de haut.
fn stable(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, _, sz] = t.size;
    if door(t, x, y, z, 1) {
        return AIR_;
    }
    if y == 0 {
        return if x % 4 == 0 { Some((BASALT, 0)) } else { bricks() };
    }
    if (edge(x, sx) || edge(z, sz)) && y <= 2 {
        return if edge(x, sx) && edge(z, sz) { Some((BASALT, 0)) } else { bricks() };
    }
    AIR_
}

/// Le bassin du tresor : un fond et un rebord de briques, deux rangs de lave, la stele sur sa pile au-dessus de la
/// lave.
fn basin(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, _, sz] = t.size;
    if let Some((p, _, _)) = t.things.iter().find(|th| th.1 == T_SPAWNER) {
        if x == p[0] && z == p[2] && y < p[1] {
            return bricks();
        }
    }
    if y == 0 {
        return bricks();
    }
    if edge(x, sx) || edge(z, sz) {
        return match y {
            1..=3 => bricks(),
            4 if (x + z) % 2 == 0 => st(SUMI),
            _ => AIR_,
        };
    }
    if y <= 2 {
        return Some((LAVA, 0));
    }
    AIR_
}

/// Le tas d'or : deux rangs de briques, un plateau d'or, un faite d'or.
fn hoard(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, _, sz] = t.size;
    match y {
        0 | 1 => bricks(),
        2 if x >= 1 && x <= sx - 2 && z >= 1 && z <= sz - 2 => Some((GOLD_BLOCK, 0)),
        2 => bricks(),
        3 if x >= 2 && x <= sx - 3 && z >= 2 && z <= sz - 3 => Some((GOLD_BLOCK, 0)),
        _ => AIR_,
    }
}

/// Un mur du tresor : plein sur deux d'epaisseur (des jours tous les six rangs) ; plus epais, une galerie entre deux
/// murs, son sol et son plafond, des piliers de basalte ; l'entree, un pont sur le vide.
fn treasure_wall(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, _] = t.size;
    if sx <= 2 {
        return if y % 6 == 3 && z % 4 == 2 { AIR_ } else { bricks() };
    }
    if t.size == [19, 18, 20] {
        let c = t.conns.first().map_or(5, |c| c.at[2]);
        let d = (z - c).abs();
        return match y {
            0 => None,
            1 if d <= 2 => bricks(),
            2 if d == 2 => st(SUMI),
            _ => AIR_,
        };
    }
    if door(t, x, y, z, 2) {
        return AIR_;
    }
    if y == 0 || y == sy - 1 {
        return bricks();
    }
    if edge(x, sx) {
        if z % 6 == 0 {
            return Some((BASALT, 0));
        }
        return if y % 5 == 2 && z % 6 == 3 { AIR_ } else { bricks() };
    }
    AIR_
}

/// Une tour d'angle du tresor : creuse, ses murs de briques, du basalte aux aretes.
fn corner(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, _, sz] = t.size;
    if door(t, x, y, z, 1) {
        return AIR_;
    }
    let (ex, ez) = (edge(x, sx), edge(z, sz));
    if ex && ez {
        return Some((BASALT, 0));
    }
    if ex || ez || y == 0 {
        return bricks();
    }
    AIR_
}

/// Un rempart du tresor : la tour, et pour les deux remparts du bassin une chute de lave prise dans l'epaisseur du
/// mur ; du magma au pied du rempart du bas.
fn treasure_rampart(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, sy, _] = t.size;
    if sy == 36 && z <= 2 && (x - sx / 2).abs() <= 1 && (1..sy - 2).contains(&y) {
        return if z == 1 && x != sx / 2 + 1 { Some((LAVA, 0)) } else { bricks() };
    }
    if t.proc == 9 && y == 0 && r % 12 == 0 {
        return Some((crate::awa::ARDENT, 0));
    }
    tower(t, x, y, z)
}

/// Une maison du tresor : une boite de briques, son etage, sa porte ; la salle du feu, un foyer de roc sous sa flamme.
fn house(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if door(t, x, y, z, 1) {
        return AIR_;
    }
    let (ex, ez) = (edge(x, sx), edge(z, sz));
    if t.n == 3 {
        let mid = (x - sx / 2).abs() <= 1 && (z - sz / 2).abs() <= 1;
        return match y {
            0 if mid => Some((ABYSS_ROCK, 0)),
            0 => bricks(),
            1 if mid => Some((FIRE, 0)),
            _ if y == sy - 1 => bricks(),
            _ if ex && ez => Some((BASALT, 0)),
            _ if ex || ez => bricks(),
            _ => AIR_,
        };
    }
    if y == 0 || y == sy - 1 || y == 6 || ex || ez {
        return if ex && ez { Some((BASALT, 0)) } else { bricks() };
    }
    AIR_
}

/// Une passerelle du tresor : son tablier, ses bords de basalte, ses garde-corps ; la passerelle couverte, son toit
/// sur quatre piliers.
fn walk(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if sy > 2 {
        let pillar = edge(x, sx) && edge(z, sz);
        return if y == 0 || y == sy - 1 { bricks() } else if pillar { Some((BASALT, 0)) } else { AIR_ };
    }
    let side = if sz >= sx { edge(x, sx) } else { edge(z, sz) };
    match y {
        0 if side => Some((BASALT, 0)),
        0 => bricks(),
        _ if side && (x + z) % 2 == 0 => st(SUMI),
        _ => AIR_,
    }
}

/// Les marches qui descendent vers le bassin.
fn steps(t: &Tpl, y: i32, z: i32) -> Cell {
    let [_, _, sz] = t.size;
    let h = sz - 1 - z;
    if y < h {
        return st(SUMI);
    }
    if y == h {
        return Some((ishi::id(SUMI_BRIQUES, ishi::STAIRS).unwrap_or(ishi::block(SUMI_BRIQUES)), 2));
    }
    AIR_
}

/// Le grand pont : un tablier de trois rangs, ses parapets creneeles, une voute portee par ses deux jambes ; ses
/// rampes d'about, un tablier a la hauteur de leur connecteur.
fn bridge(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if t.n == 1 {
        if !(1..sz - 1).contains(&z) {
            return None;
        }
        if (11..=13).contains(&y) {
            return bricks();
        }
        if y >= 14 {
            return match (z == 1 || z == sz - 2, y) {
                (true, 14) => bricks(),
                (true, 15) if x % 2 == 0 => st(SUMI),
                _ => AIR_,
            };
        }
        if (4..sz - 4).contains(&z) {
            let d = (x - sx / 2).abs() as f32 / 9.0;
            let bottom = if d <= 1.0 { (9.0 * (1.0 - d * d)) as i32 } else { 4 };
            return (y >= bottom).then(|| if (x - 6).abs() <= 1 || (x - 24).abs() <= 1 { (BASALT, 0) } else { (ishi::block(SUMI_BRIQUES), 0) });
        }
        return None;
    }
    let Some(c) = t.conns.first() else { return None };
    if (z - c.at[2]).abs() > 3 {
        return None;
    }
    let h = c.at[1];
    if y == h {
        return if (z - c.at[2]).abs() == 3 { st(SUMI) } else { bricks() };
    }
    if y < h {
        return br_if(x % 4 == 0);
    }
    (y <= h + 3 && y < sy).then_some((AIR, 0))
}

/// La porte du pont : un corps de garde aux murs de deux, des planchers tous les huit rangs, un fosse de lave au pied ;
/// sa facade, un mur creneele aux piliers de basalte.
fn gate(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if t.n == 2 {
        if x == sx - 1 {
            if y == sy - 1 {
                return br_if(z % 2 == 0);
            }
            return if z % 8 == 0 { Some((BASALT, 0)) } else { bricks() };
        }
        return br_if(x == sx - 2 && z % 8 == 0 && y < sy - 1);
    }
    if door(t, x, y, z, 3) {
        return AIR_;
    }
    let thick = x < 2 || x >= sx - 2 || z < 2 || z >= sz - 2;
    if y == sy - 1 {
        return if (edge(x, sx) || edge(z, sz)) && (x + z) % 2 == 0 { bricks() } else { AIR_ };
    }
    if thick {
        return if (edge(x, sx) && edge(z, sz)) || (edge(x, sx) && z % 8 == 0) { Some((BASALT, 0)) } else { bricks() };
    }
    if y == 0 {
        return if (4..=6).contains(&x) { Some((LAVA, 0)) } else { bricks() };
    }
    if y % 8 == 0 {
        return st(SUMI_POLI);
    }
    AIR_
}

/// Une case d'une piece du bastion de la generation 4 (coordonnees du gabarit), avant son processeur.
pub fn draw(t: &Tpl, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    if let Some((_, code, a)) = t.things.iter().find(|th| th.0 == [x, y, z]) {
        if let Some(b) = thing(*code, *a) {
            return Some(b);
        }
    }
    if let Some(c) = t.conns.iter().find(|c| c.at == [x, y, z]) {
        return fin(c.fin);
    }
    // La place debout au-dessus des connecteurs des gardes, l'air au-dessus des coffres.
    let stand = |c: &Conn| c.front == 4 && (c.target == 3 || c.target == 33) && c.at[0] == x && c.at[2] == z && (1..=2).contains(&(y - c.at[1]));
    if t.conns.iter().any(stand) || t.things.iter().any(|th| th.1 == T_CHEST && th.0 == [x, y - 1, z]) {
        return AIR_;
    }
    let r = hash(x, y, z, seed);
    let b = match t.kind {
        K_AIR => carve(t, x, y, z),
        K_WALL => wall(t, x, y, z, r),
        K_RAMPART => tower(t, x, y, z),
        K_PLATE => {
            let [sx, sy, _] = t.size;
            if x >= 2 && sx > 2 {
                AIR_
            } else if y == sy - 1 {
                br_if(z % 2 == 0)
            } else if y % 6 == 0 {
                Some((BASALT, 0))
            } else {
                bricks()
            }
        }
        K_UNIT => unit(t, x, y, z),
        K_CENTER => court(t, x, y, z, r),
        K_PATH => Some(if y == 0 { (ishi::block(SUMI), 0) } else { (AIR, 0) }),
        K_STABLE_STAIRS => ramp(t, x, y, z),
        K_STABLE => stable(t, x, y, z),
        K_POST => {
            let [_, _, sz] = t.size;
            br_if(sz <= 2 || z >= sz - 2)
        }
        K_BASIN => basin(t, x, y, z),
        K_HOARD => hoard(t, x, y, z),
        K_TWALL => treasure_wall(t, x, y, z),
        K_OUTER | K_ROOF => bricks(),
        K_CORNER => corner(t, x, y, z),
        K_TRAMPART => treasure_rampart(t, x, y, z, r),
        K_EXT_BRIDGE => walk(t, x, y, z),
        K_HOUSE => house(t, x, y, z),
        K_STAIRS => steps(t, y, z),
        K_BRIDGE => bridge(t, x, y, z),
        K_LEG => Some(if edge(x, 3) && edge(z, 3) { (BASALT, 0) } else { (ishi::block(SUMI_BRIQUES), 0) }),
        K_GATE => gate(t, x, y, z),
        _ => None,
    };
    // Un coffre ne reste pas en l'air.
    if t.things.iter().any(|th| th.1 == T_CHEST && th.0 == [x, y + 1, z]) && b.is_none_or(|b| b.0 == AIR || b.0 == LAVA) {
        return bricks();
    }
    b
}

// Ce que reconnaissent et donnent les regles des processeurs.
const BRICKS: u8 = 0;
const BLACK: u8 = 1;
const GOLD: u8 = 2;
const GILDED: u8 = 3;
const CHISELED: u8 = 4;
const MAGMA: u8 = 5;
const CRACKED: u8 = 6;
/// Toute case, au hasard de sa hauteur au-dessus du pied du depart (axis_aligned_linear_pos : de 0 a 5 % sur cent
/// blocs).
const ANY_BY_HEIGHT: u8 = 7;
const TO_AIR: u8 = 10;

/// Une regle : ce qu'elle reconnait, sa chance (sur un million), ce qu'elle donne.
type Rule = (u8, u32, u8);

/// Les regles des douze processeurs, dans leur ordre ; la premiere qui prend l'emporte.
fn rules(proc: u8) -> &'static [Rule] {
    match proc {
        1 => &[(BRICKS, 300_000, CRACKED), (BLACK, 100, TO_AIR), (GOLD, 300_000, CRACKED), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        2 => &[(BRICKS, 300_000, CRACKED), (BLACK, 100, TO_AIR)],
        3 => &[(BRICKS, 400_000, CRACKED), (BLACK, 10_000, CRACKED), (BRICKS, 100, TO_AIR), (BLACK, 100, TO_AIR), (GOLD, 300_000, CRACKED), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        4 => &[(CHISELED, 500_000, TO_AIR), (GOLD, 600_000, CRACKED), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        5 => &[(BRICKS, 100_000, CRACKED), (BLACK, 100, TO_AIR), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        6 => &[(CHISELED, 500_000, TO_AIR), (GOLD, 100_000, CRACKED), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        7 => &[(BRICKS, 350_000, CRACKED), (CHISELED, 100_000, CRACKED), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        8 => &[(BRICKS, 10_000, TO_AIR), (BRICKS, 500_000, CRACKED), (BRICKS, 300_000, BLACK), (GILDED, 500_000, BLACK)],
        9 => &[(MAGMA, 750_000, CRACKED), (CRACKED, 150_000, BRICKS), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        10 => &[(GOLD, 300_000, CRACKED), (ANY_BY_HEIGHT, 0, TO_AIR), (GILDED, 500_000, BLACK)],
        11 => &[(BRICKS, 300_000, CRACKED), (BRICKS, 150_000, TO_AIR), (BRICKS, 300_000, BLACK)],
        12 => &[(BRICKS, 300_000, CRACKED), (BLACK, 100, TO_AIR), (GILDED, 500_000, BLACK), (BLACK, 10_000, GILDED)],
        _ => &[],
    }
}

fn matter(b: B) -> Option<u8> {
    if b == GOLD_BLOCK {
        return Some(GOLD);
    }
    if b == crate::awa::ARDENT {
        return Some(MAGMA);
    }
    match ishi::of(b) {
        Some((SUMI_BRIQUES, 0)) => Some(BRICKS),
        Some((SUMI, 0)) => Some(BLACK),
        Some((SUMI_DORE, 0)) => Some(GILDED),
        Some((SUMI_SCULPTE, 0)) => Some(CHISELED),
        Some((SUMI_FENDU, 0)) => Some(CRACKED),
        _ => None,
    }
}

/// Le processeur d'une piece (RuleProcessor) : un tirage par regle dont le bloc est le bon, tous de la meme suite, que
/// seme la place de la case dans le monde ; la premiere regle qui prend donne le bloc. `ref_y` : le pied du depart.
pub fn process(proc: u8, b: (B, u8), w: [i32; 3], ref_y: i32) -> (B, u8) {
    let list = rules(proc);
    if list.is_empty() {
        return b;
    }
    let m = matter(b.0);
    let mut k = 0;
    for &(input, chance, out) in list {
        let hit = match input {
            ANY_BY_HEIGHT => {
                let d = (w[1] - ref_y).abs().min(100) as f64 / 100.0;
                chance_at(w, k) as f64 <= 0.05 * d * 1_000_000.0
            }
            _ if Some(input) == m => chance_at(w, k) < chance,
            _ => continue,
        };
        k += 1;
        if hit {
            return match out {
                TO_AIR => (AIR, 0),
                CRACKED => (ishi::block(SUMI_FENDU), 0),
                BLACK => (ishi::block(SUMI), 0),
                GILDED => (ishi::block(SUMI_DORE), 0),
                _ => (ishi::block(SUMI_BRIQUES), 0),
            };
        }
    }
    b
}

/// Le k-ieme tirage (sur un million) de la suite de cette case du monde.
fn chance_at(w: [i32; 3], k: u32) -> u32 {
    hash(w[0], w[1], w[2], 0x5b1d_0000 ^ k.wrapping_mul(0x9e37_79b9)) % 1_000_000
}

/// Une case d'une piece du bastion de la generation 4 : son dessin (coordonnees du gabarit) et son processeur (a sa
/// place `w` dans le monde).
pub fn cell4(id: u16, p: [i32; 3], w: [i32; 3], ref_y: i32, seed: u32) -> Cell {
    let t = &TEMPLATES[id as usize];
    if !(0..3).all(|k| (0..t.size[k]).contains(&p[k])) {
        return None;
    }
    let b = draw(t, p[0], p[1], p[2], seed)?;
    Some(process(t.proc, b, w, ref_y))
}

/// La case du gabarit d'une piece qui tombe en ce point du monde (l'inverse de `Part::world`).
pub fn local(part: &Part, w: [i32; 3]) -> [i32; 3] {
    let d = [w[0] - part.origin[0], w[1] - part.origin[1], w[2] - part.origin[2]];
    crate::hinagata::transform(d, 0, (4 - part.rot) & 3)
}

/// La creature d'un garde.
pub fn mob(m: u8) -> crate::mobs::Espece {
    match m {
        M_BRUTE => mk::INOSHISHI_MUSHA,
        M_HOGLIN => mk::YAMA_INOSHISHI,
        _ => mk::INOSHISHI_BITO,
    }
}

/// Les gardes de ces pieces : (case du monde ou ils ont pied, creature).
pub fn guards(parts: &[Part]) -> Vec<([i32; 3], crate::mobs::Espece)> {
    let mut out = Vec::new();
    for p in parts {
        for (at, code, a) in TEMPLATES[p.id as usize].things {
            if *code == T_MOB {
                out.push((p.world([at[0], (at[1] - 1).max(0), at[2]]), mob(*a)));
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G96 : les gabarits et les reservoirs se tiennent ; le bastion se deploie depuis l'une de ses quatre formes dans
    /// sa portee, avec ses coffres, ses gardes et, pour le tresor, sa stele.
    #[test]
    fn the_bastion_is_minecraft_s() {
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
        let mut starts = std::collections::HashSet::new();
        let (mut chests, mut guards_n, mut spawners) = (0, 0, 0);
        for k in 0..24u64 {
            let mut rng = Rng::new(11 + k);
            let parts = assemble(&mut rng, [0, 0]);
            starts.insert(parts[0].id);
            assert_eq!(parts[0].origin[1], START_Y - 1);
            assert!(parts.len() >= 4, "{}", parts.len());
            let c = center(&parts[0]);
            for p in &parts {
                let t = &TEMPLATES[p.id as usize];
                let (lo, hi) = p.bb(t.size);
                assert!((lo[0] - c[0]).abs() <= REACH && (hi[2] - c[2]).abs() <= REACH && p.depth <= SIZE + 1);
                chests += t.things.iter().filter(|th| th.1 == T_CHEST).count();
                spawners += t.things.iter().filter(|th| th.1 == T_SPAWNER).count();
            }
            guards_n += guards(&parts).len();
        }
        assert_eq!(starts.len(), 4, "{starts:?}");
        assert!(chests > 24 && guards_n > 24 * 5 && spawners >= 1, "{chests} {guards_n} {spawners}");
    }

    /// G96 : les processeurs : l'ordre de leurs regles, un tirage par regle prise, le haut rempart plus creuse en haut.
    #[test]
    fn the_bastion_processors() {
        let b = (ishi::block(SUMI_BRIQUES), 0);
        let mut cracked = 0;
        for i in 0..20000 {
            let w = [i % 97, 40 + i / 9700, i / 97];
            if process(1, b, w, 32).0 == ishi::block(SUMI_FENDU) {
                cracked += 1;
            }
            // L'or des tresors ne bouge pas avec le processeur des chambres ; le magma du bas rempart se fend.
            assert_eq!(process(7, (GOLD_BLOCK, 0), w, 32).0, GOLD_BLOCK);
        }
        assert!((5400..6600).contains(&cracked), "{cracked}");
        let air = |y: i32| (0..20000).filter(|i| process(10, (ishi::block(SUMI_POLI), 0), [i % 113, y, i / 113], 32).0 == AIR).count();
        let (low, high) = (air(33), air(110));
        assert!(low < 60 && (500..1100).contains(&high), "{low} {high}");
        let magma = (0..4000).filter(|i| process(9, (crate::awa::ARDENT, 0), [*i, 40, 0], 32).0 == ishi::block(SUMI_FENDU)).count();
        assert!((2800..3200).contains(&magma), "{magma}");
        // Une piece se retrouve a sa place, quel que soit son quart de tour.
        for rot in 0..4 {
            let p = Part { id: 77, origin: [5, 32, -7], rot, depth: 0 };
            for q in [[0, 0, 0], [3, 4, 5], [23, 10, 1]] {
                assert_eq!(local(&p, p.world(q)), q);
            }
        }
    }
}

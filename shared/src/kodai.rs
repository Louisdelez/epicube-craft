//! G94 : la Cite de Kurayami de la generation 4, assemblee comme la structure jigsaw ancient_city de Minecraft 26.3 :
//! - au depart, le grand hall de l'Ōmon (trois dessins), pose de sorte que son ancre (city_anchor) tombe a la cote
//!   37 (Y −27 dans Minecraft) sur le coin du chunk ; son enceinte (deux longs murs, deux murs de cote, quatre tours
//!   d'angle), l'avenue d'entree a l'ouest et ses tronçons, puis le reseau des murs (droits, a escalier, a passage, en
//!   pont, croisements, angles, en ruine) qui s'etend jusqu'a la profondeur 7 et 116 blocs du depart ;
//! - de part et d'autre des murs, les maisons (casernes, chambres, himuro, bains, camps, statues, piliers, ruines,
//!   tours en ruine), et sept fois sur vingt-sept rien ; les coffres a la table de la cite (de l'himuro pour la
//!   glaciere) et les feux aux places des gabarits ;
//! - sur les connecteurs du haut, six fois sur sept, une plaque de sasayaki-goke (sculk_patch_ancient_city : une
//!   charge de 32, 64 essais, une a trois sakebi-goke qui appellent Kuraoni, une haha-goke une fois sur deux) ;
//! - les processeurs : 5 % des pierres d'ardoise manquent (sauf au hall), 30 % des briques et des carreaux sont
//!   fendus, 5 % des tsuri-dōrō d'onibi eteints et tombes, 30 % des dalles des murs disparues.
//!
//! Les tailles, les connecteurs, les reservoirs et la place des coffres et des feux sont ceux des gabarits ; les
//! dessins sont a nous : ardoise, ardoise scellee de l'Ōmon, onibi, bougies, mousse.
use crate::blocks::*;
use crate::ishi::{self, ARDOISE_BRIQUES, ARDOISE_BRIQUES_FENDUES, ARDOISE_CARREAUX, ARDOISE_CARREAUX_FENDUS, ARDOISE_MURAILLE, ARDOISE_POLIE, ARDOISE_SCULPTEE};
use crate::kumitate::{self, Conn, Part};
use crate::sasayaki::{GOKE, HAHA, MIMI, SAKEBI, SUMMON};
use crate::util::{hash, Rng};

mod gabarits;
pub use gabarits::{POOLS, TEMPLATES};
pub use kumitate::c;

type Cell = Option<(B, u8)>;

/// Un gabarit : sa sorte (`K_*`), son numero dans la sorte, ses processeurs (0 hall, 1 maisons, 2 murs, 3 aucun), sa
/// taille, ses connecteurs, ses coffres (1 : la table de la cite, 2 : celle de l'himuro, 0 : vide) et ses feux.
#[derive(Clone, Copy, Debug)]
pub struct Tpl {
    pub kind: u8,
    pub n: u8,
    pub proc: u8,
    pub size: [i32; 3],
    pub conns: &'static [Conn],
    pub boxes: &'static [([i32; 3], u8)],
    pub fires: &'static [[i32; 3]],
}

impl kumitate::Shape for Tpl {
    fn size(&self) -> [i32; 3] {
        self.size
    }
    fn conns(&self) -> &'static [Conn] {
        self.conns
    }
}

pub const K_CENTER: u8 = 0;
pub const K_RING_LONG: u8 = 1;
pub const K_RING_SIDE: u8 = 2;
pub const K_RING_CORNER: u8 = 3;
pub const K_GATE: u8 = 4;
pub const K_AVENUE: u8 = 5;
pub const K_WALL: u8 = 6;
pub const K_WALL_BRIDGE: u8 = 7;
pub const K_WALL_PASSAGE: u8 = 8;
pub const K_WALL_STAIRS: u8 = 9;
pub const K_RUINED_STAIRS: u8 = 10;
pub const K_JUNCTION: u8 = 11;
pub const K_RUINED_JUNCTION: u8 = 12;
pub const K_BARRACKS: u8 = 13;
pub const K_CAMP: u8 = 14;
pub const K_CHAMBER: u8 = 15;
pub const K_ICEBOX: u8 = 16;
pub const K_PILLAR: u8 = 17;
pub const K_RUIN: u8 = 18;
pub const K_SAUNA: u8 = 19;
pub const K_STATUE: u8 = 20;
pub const K_TALL_RUIN: u8 = 21;
pub const K_SCULK: u8 = 22;

/// Le nom de l'ancre du hall (city_anchor).
pub const CITY_ANCHOR: u16 = 5;
/// La cote de l'ancre (start_height −27 de Minecraft), la portee (max_distance_from_center) et la profondeur (size).
pub const START_Y: i32 = 37;
pub const REACH: i32 = 116;
pub const SIZE: u8 = 7;

/// Assemble une cite depuis le coin `at` d'un chunk : un des trois halls, tourne au hasard, son ancre au coin a la cote
/// 37 (puis un cran plus bas, le pied de sa boite), et le reste piece par piece.
pub fn assemble(rng: &mut Rng, at: [i32; 2]) -> Vec<Part> {
    let s = start(rng, at);
    grow(rng, s)
}

/// Le hall de depart seul (pour voir ou tombe son milieu avant d'assembler le reste).
pub fn start(rng: &mut Rng, at: [i32; 2]) -> Part {
    let rot = rng.range(0, 4) as u8;
    let starts = POOLS[0].entries;
    let total: i32 = starts.iter().map(|e| e.1 as i32).sum();
    let mut k = rng.range(0, total);
    let id = starts.iter().find(|e| {
        k -= e.1 as i32;
        k < 0
    })
    .unwrap()
    .0;
    let t = &TEMPLATES[id as usize];
    let mut anchors: Vec<&Conn> = t.conns.iter().filter(|c| c.name == CITY_ANCHOR).collect();
    kumitate::shuffle(&mut anchors, rng);
    let a = crate::hinagata::transform(anchors[0].at, 0, rot);
    Part { id, origin: [at[0] - a[0], START_Y - a[1] - 1, at[1] - a[2]], rot, depth: 0 }
}

/// Le reste de la cite autour de son hall.
pub fn grow(rng: &mut Rng, start: Part) -> Vec<Part> {
    let (lo, hi) = start.bb(TEMPLATES[start.id as usize].size);
    let center = [(lo[0] + hi[0]) / 2, START_Y, (lo[2] + hi[2]) / 2];
    kumitate::assemble(&TEMPLATES, &POOLS, start, center, REACH, SIZE, 0, rng)
}

fn st(f: usize) -> Cell {
    Some((ishi::block(f), 0))
}

fn form(f: usize, k: u8) -> Cell {
    Some((ishi::id(f, k).unwrap_or(ishi::block(f)), 0))
}

/// Ce que devient un connecteur (`None` : le vide de structure, qui laisse la place).
fn fin(f: u8) -> Cell {
    match f {
        0 => Some((AIR, 0)),
        2 => Some((SLATE, 0)),
        3 => st(ARDOISE_BRIQUES),
        4 => st(ARDOISE_CARREAUX),
        5 => st(ARDOISE_POLIE),
        6 => st(ARDOISE_MURAILLE),
        7 => Some((crate::kurayami::FUIN, 0)),
        8 => form(ARDOISE_CARREAUX, ishi::SLAB),
        _ => None,
    }
}

/// Le sol des rues : des carreaux, de la pierre polie une fois sur sept.
fn pave(r: u32) -> Cell {
    if r % 7 == 0 {
        st(ARDOISE_POLIE)
    } else {
        st(ARDOISE_CARREAUX)
    }
}

fn lantern() -> Cell {
    Some((crate::tamashii::TORO, 0))
}

fn candle(r: u32) -> Cell {
    Some((ROSOKU, (r % 4) as u8))
}

/// Le dessin d'une piece (a nous), en coordonnees du gabarit, avant ses processeurs.
pub fn draw(t: &Tpl, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let [sx, sy, sz] = t.size;
    if !(0..sx).contains(&x) || !(0..sy).contains(&y) || !(0..sz).contains(&z) || t.kind == K_SCULK {
        return None;
    }
    if let Some(c) = t.conns.iter().find(|c| c.at == [x, y, z]) {
        return fin(c.fin);
    }
    if let Some((_, table)) = t.boxes.iter().find(|b| b.0 == [x, y, z]) {
        let table = match table {
            1 => crate::kurayami::LOOT_CITY,
            2 => crate::kurayami::LOOT_ICEBOX,
            _ => 0,
        };
        if table != 0 {
            return Some((CHEST, table));
        }
    }
    if t.fires.contains(&[x, y, z]) {
        return Some((IRORI, 0));
    }
    // Sous un coffre ou une plaque en hauteur, un socle ou une estrade de briques.
    let under = |p: &[i32; 3]| p[0] == x && p[2] == z && y < p[1] && y >= 1;
    if t.boxes.iter().any(|b| under(&b.0)) || t.conns.iter().any(|c| c.front == 4 && under(&c.at)) {
        return st(ARDOISE_BRIQUES);
    }
    let r = hash(x, y, z, seed);
    match t.kind {
        K_CENTER => center(t, x, y, z, r),
        K_RING_LONG | K_RING_SIDE | K_RING_CORNER => ring(t, x, y, z, r),
        K_GATE | K_AVENUE => avenue(t, x, y, z, r),
        K_WALL | K_WALL_BRIDGE | K_WALL_PASSAGE | K_WALL_STAIRS | K_RUINED_STAIRS => wall(t, x, y, z, r, seed),
        K_JUNCTION | K_RUINED_JUNCTION => junction(t, x, y, z, r, seed),
        K_CAMP => camp(t, x, y, z, r),
        K_PILLAR => pillar(t, x, y, z),
        K_STATUE => statue(x, y, z),
        K_RUIN => house(t, x, y, z, r, seed, 0, true),
        K_TALL_RUIN => house(t, x, y, z, r, seed, sy - 3, true),
        K_BARRACKS => house(t, x, y, z, r, seed, 8, false),
        K_SAUNA => house(t, x, y, z, r, seed, 6, false),
        _ => house(t, x, y, z, r, seed, (sy - 3).max(3), false),
    }
}

/// Le hall de l'Ōmon : un sol de pierre polie sur des briques, l'estrade de carreaux, et dessus le grand torii
/// d'ardoise scellee dont la traverse porte l'ancre et un masque d'oni sculpte ; sous l'arche la mousse, une
/// haha-goke, deux sakebi-goke qui appellent Kuraoni, des mimi-goke ; des bougies au bord de l'estrade, des
/// tsuri-dōrō d'onibi aux coins.
fn center(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, _, sz] = t.size;
    let fuin = Some((crate::kurayami::FUIN, 0));
    let frame = (12..=14).contains(&x);
    let pillar = (8..=11).contains(&z) || (29..=32).contains(&z);
    let dais = (8..=16).contains(&x) && (5..=35).contains(&z);
    match y {
        0 => return st(ARDOISE_BRIQUES),
        1 => return if (x + z) % 9 == 0 { st(ARDOISE_SCULPTEE) } else { st(ARDOISE_POLIE) },
        2 if dais => return st(ARDOISE_CARREAUX),
        _ => {}
    }
    if frame && pillar && (3..=23).contains(&y) {
        return fuin;
    }
    if frame && (20..=24).contains(&y) && (6..=34).contains(&z) {
        return if (21..=22).contains(&y) && (19..=21).contains(&z) { st(ARDOISE_SCULPTEE) } else { fuin };
    }
    if y == 3 && frame && (12..=28).contains(&z) {
        return Some((GOKE, 0));
    }
    match (x, y, z) {
        (10, 3, 20) => return Some((HAHA, 0)),
        (13, 4, 14) | (13, 4, 26) => return Some((SAKEBI, SUMMON)),
        (9, 3, 13) | (9, 3, 27) | (16, 3, 13) | (16, 3, 27) => return Some((MIMI, 0)),
        _ => {}
    }
    if y == 3 && dais && (x == 8 || x == 16 || z == 5 || z == 35) && (x + z) % 4 == 0 {
        return candle(r);
    }
    // Les tsuri-dōrō d'onibi sur leurs poteaux, aux coins du hall.
    let post = (x == 2 || x == sx - 3) && (z == 2 || z == sz - 3);
    if post && (2..=5).contains(&y) {
        return form(ARDOISE_BRIQUES, ishi::WALL);
    }
    if post && y == 6 {
        return lantern();
    }
    Some((AIR, 0))
}

/// L'enceinte du hall : de grands murs de briques crenelees du cote du dehors, a contreforts de pierre polie, percees
/// d'une arche la ou part l'entree ou un mur ; les tours d'angle, pleines jusqu'a leur couronne.
fn ring(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, sy, sz] = t.size;
    // Le cote du dehors : a l'oppose du connecteur qui accroche la piece au hall.
    let attach = t.conns.iter().find(|c| c.name != 0).unwrap();
    let out: Vec<(usize, i32)> = match attach.front {
        0 => vec![(2, sz - 1)],
        1 => vec![(2, 0)],
        2 => vec![(0, sx - 1)],
        3 => vec![(0, 0)],
        _ => vec![],
    };
    if y == 0 {
        return pave(r);
    }
    let p = [x, y, z];
    let top = sy - 3;
    let corner = t.kind == K_RING_CORNER;
    for (axis, v) in out {
        let d = (p[axis] - v).abs();
        if d > 1 && !(corner && d <= 4) {
            continue;
        }
        // L'arche sous un connecteur qui part du dehors.
        let other = if axis == 0 { 2 } else { 0 };
        let arch = t.conns.iter().any(|c| c.pool != kumitate::NO_POOL && c.at[axis] == v && (p[other] - c.at[other]).abs() <= 2 && y <= 6);
        if arch {
            return Some((AIR, 0));
        }
        if y > top {
            return if y == top + 1 && p[other] % 2 == 0 { st(ARDOISE_BRIQUES) } else { Some((AIR, 0)) };
        }
        if p[other] % 6 == 0 {
            return st(ARDOISE_POLIE);
        }
        return if y % 7 == 0 { st(ARDOISE_CARREAUX) } else { st(ARDOISE_BRIQUES) };
    }
    if corner && (x - sx / 2).abs() <= 1 && (z - sz / 2).abs() <= 1 {
        return if y <= top + 2 { st(ARDOISE_POLIE) } else if y == top + 3 { lantern() } else { Some((AIR, 0)) };
    }
    if (x + z) % 8 == 0 && y == 1 {
        return candle(r);
    }
    Some((AIR, 0))
}

/// L'avenue d'entree : une voie de pierre polie entre deux colonnades d'ardoise a chapiteaux sculptes, reliees en
/// haut par des poutres ; des tsuri-dōrō d'onibi pendus entre les colonnes ; la derniere est en ruine.
fn avenue(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [_, _, sz] = t.size;
    let mid = sz / 2;
    let off = (z - mid).abs();
    let ruined = t.kind == K_AVENUE && t.n == 5;
    if y == 0 {
        return if off <= 4 { st(ARDOISE_POLIE) } else { pave(r) };
    }
    let col = (off == 7 || off == 12) && x % 6 == 2;
    let h = if ruined { 3 + (hash(x, 0, z, r) % 6) as i32 } else { 10 };
    if col && y <= h {
        return if y == 10 { st(ARDOISE_SCULPTEE) } else { st(ARDOISE_BRIQUES) };
    }
    if !ruined && y == 11 && (off == 7 || off == 12) {
        return form(ARDOISE_CARREAUX, ishi::SLAB);
    }
    if !ruined && y == 9 && (off == 7 || off == 12) && x % 6 == 5 {
        return lantern();
    }
    if y == 1 && off == 5 && x % 4 == 0 {
        return candle(r);
    }
    Some((AIR, 0))
}

/// Les murs de la cite : une rue pavee de part et d'autre d'un grand mur de briques (dix de haut, un chemin de dalles
/// dessus) ; l'un a une arche de passage, l'autre une arche de pont, d'autres un escalier qui y monte ; ceux en ruine
/// sont ecroules par endroits. Des tsuri-dōrō d'onibi sur leurs poteaux le long des rues.
fn wall(t: &Tpl, x: i32, y: i32, z: i32, r: u32, seed: u32) -> Cell {
    let [sx, _, sz] = t.size;
    let mid = sz / 2;
    if y == 0 {
        return pave(r);
    }
    let ruined = t.kind == K_RUINED_STAIRS;
    let h = if ruined { 4 + (hash(x / 2, 1, 0, seed) % 7) as i32 } else { 10 };
    let body = (z - mid).abs() <= 2;
    if body {
        let arch = match t.kind {
            K_WALL_PASSAGE => (7..=10).contains(&x) && y <= 5,
            K_WALL_BRIDGE => (5..=12).contains(&x) && y <= 6 - ((x - 8).abs() / 3),
            _ => false,
        };
        if arch {
            return Some((AIR, 0));
        }
        if y < h {
            return if (z - mid).abs() == 2 && x % 6 == 0 { st(ARDOISE_POLIE) } else { st(ARDOISE_BRIQUES) };
        }
        if y == h {
            return form(ARDOISE_CARREAUX, ishi::SLAB);
        }
        return Some((AIR, 0));
    }
    // L'escalier, contre le mur au sud, de l'ouest vers l'est.
    if matches!(t.kind, K_WALL_STAIRS | K_RUINED_STAIRS) && (mid + 3..=mid + 4).contains(&z) {
        let step = x - (2 + t.n as i32 % 3);
        if (0..h).contains(&step) && y <= step + 1 && y <= h {
            return if y == step + 1 { form(ARDOISE_BRIQUES, ishi::STAIRS) } else { st(ARDOISE_BRIQUES) };
        }
    }
    let post = (z == 2 || z == sz - 3) && x % 6 == 3 && x < sx - 1;
    if post && (1..=3).contains(&y) {
        return form(ARDOISE_BRIQUES, ishi::WALL);
    }
    if post && y == 4 {
        return lantern();
    }
    if y == 1 && (z - mid).abs() == 3 && x % 5 == 1 {
        return candle(r);
    }
    Some((AIR, 0))
}

/// Les croisements des murs : les bras du mur vers chaque connecteur, une tour au milieu (plus basse et ecroulee
/// dans les ruines).
fn junction(t: &Tpl, x: i32, y: i32, z: i32, r: u32, seed: u32) -> Cell {
    let [sx, _, sz] = t.size;
    let (mx, mz) = (sx / 2, sz / 2);
    if y == 0 {
        return pave(r);
    }
    let ruined = t.kind == K_RUINED_JUNCTION;
    let h = if ruined { 3 + (hash(x / 2, 2, z / 2, seed) % 7) as i32 } else { 10 };
    if (x - mx).abs() <= 2 && (z - mz).abs() <= 2 {
        let top = if ruined { h + 1 } else { 13 };
        return if y < top { st(ARDOISE_BRIQUES) } else if y == top && !ruined { lantern() } else { Some((AIR, 0)) };
    }
    let arm = t.conns.iter().any(|c| match c.front {
        0 => z < mz && (x - mx).abs() <= 2,
        1 => z > mz && (x - mx).abs() <= 2,
        2 => x < mx && (z - mz).abs() <= 2,
        3 => x > mx && (z - mz).abs() <= 2,
        _ => false,
    });
    if arm {
        return if y < h { st(ARDOISE_BRIQUES) } else if y == h { form(ARDOISE_CARREAUX, ishi::SLAB) } else { Some((AIR, 0)) };
    }
    Some((AIR, 0))
}

/// Une maison : un sol de carreaux, des murs de briques a piliers de pierre polie, une porte vers son mur, un toit de
/// carreaux en gradins, un tsuri-dōrō d'onibi sous le toit ; les ruines n'ont que des pans de murs. L'himuro est doublee
/// de glace tassee, les bains ont leurs braseros d'onibi sur le sable des ames, les casernes leurs galeries et leurs
/// couchettes de laine grise.
#[allow(clippy::too_many_arguments)]
fn house(t: &Tpl, x: i32, y: i32, z: i32, r: u32, seed: u32, wall_h: i32, ruined: bool) -> Cell {
    let [sx, sy, sz] = t.size;
    let edge = x == 0 || z == 0 || x == sx - 1 || z == sz - 1;
    let corner = (x == 0 || x == sx - 1) && (z == 0 || z == sz - 1);
    if y == 0 {
        return if edge { st(ARDOISE_BRIQUES) } else if ruined && r % 5 == 0 { Some((SLATE, 0)) } else { pave(r) };
    }
    let door = t.conns.iter().filter(|c| c.front < 4 && c.at[1] == 0).any(|c| {
        let near = match c.front {
            0 | 1 => z == c.at[2] && (x - c.at[0]).abs() <= 1,
            _ => x == c.at[0] && (z - c.at[2]).abs() <= 1,
        };
        near && y <= 3
    });
    let wall_h = if ruined && t.kind == K_RUIN { 1 + (hash(x, 3, z, seed) % 4) as i32 } else { wall_h };
    if edge {
        if door {
            return Some((AIR, 0));
        }
        if y <= wall_h {
            if ruined && t.kind == K_TALL_RUIN && y > wall_h - (hash(x, 5, z, seed) % 8) as i32 {
                return Some((AIR, 0));
            }
            return if corner || (x + z) % 5 == 0 { st(ARDOISE_POLIE) } else { st(ARDOISE_BRIQUES) };
        }
    }
    // Les etages de la tour en ruine, sous ses coffres.
    if t.kind == K_TALL_RUIN && !edge && t.boxes.iter().any(|b| b.0[1] - 1 == y) && (x + z) % 7 != 0 {
        return st(ARDOISE_CARREAUX);
    }
    if !ruined && y > wall_h {
        let inset = y - wall_h;
        let ring = (x == inset || x == sx - 1 - inset || z == inset || z == sz - 1 - inset) && (inset..sx - inset).contains(&x) && (inset..sz - inset).contains(&z);
        if ring {
            return form(ARDOISE_CARREAUX, if (x + z) % 2 == 0 { ishi::SLAB } else { ishi::BLOCK });
        }
        return if y < sy { Some((AIR, 0)) } else { None };
    }
    if edge {
        return Some((AIR, 0));
    }
    let inner = x == 1 || z == 1 || x == sx - 2 || z == sz - 2;
    match t.kind {
        K_ICEBOX if inner || y == 1 && (x + z) % 3 == 0 => return Some((crate::kori::ASSHUKU, 0)),
        K_SAUNA if x % 6 == 3 && z % 6 == 3 => {
            return match y {
                1 => Some((SOUL_SAND, 0)),
                2 => Some((ONIBI, 0)),
                _ => Some((AIR, 0)),
            }
        }
        K_BARRACKS if y == 3 && (z <= 3 || z >= sz - 4) => return form(ARDOISE_CARREAUX, ishi::SLAB),
        K_BARRACKS if y == 1 && z == 1 && x % 3 == 1 => return Some((crate::dyes::wool(crate::dyes::GRAY), 0)),
        _ => {}
    }
    if !ruined && (x, y, z) == (sx / 2, wall_h, sz / 2) {
        return lantern();
    }
    if y == 1 && inner && (x * 3 + z) % 7 == 0 {
        return candle(r);
    }
    Some((AIR, 0))
}

/// Un camp : un cercle de pierre autour du foyer, des bancs de dalles, deux abris de laine grise, des bougies.
fn camp(t: &Tpl, x: i32, y: i32, z: i32, r: u32) -> Cell {
    let [sx, _, sz] = t.size;
    let f = t.fires.first().copied().unwrap_or([sx / 2, 1, sz / 2]);
    let d = (x - f[0]).abs().max((z - f[2]).abs());
    if y == 0 {
        return if d <= 1 { st(ARDOISE_MURAILLE) } else if d <= 6 { pave(r) } else { None };
    }
    if y == 1 && d == 3 && (x + z) % 2 == 0 {
        return form(ARDOISE_CARREAUX, ishi::SLAB);
    }
    // Les abris, de part et d'autre.
    let shelter = (z == 2 || z == sz - 3) && (3..=7).contains(&(x - f[0] + 5));
    if shelter && y <= 2 {
        return Some((crate::dyes::wool(crate::dyes::GRAY), 0));
    }
    if y == 1 && d == 5 && (x * z) % 5 == 0 {
        return candle(r);
    }
    if d <= 6 {
        Some((AIR, 0))
    } else {
        None
    }
}

/// Un pilier : une colonne de briques a bandes de carreaux, chapiteau sculpte.
fn pillar(t: &Tpl, x: i32, y: i32, z: i32) -> Cell {
    let [sx, sy, sz] = t.size;
    if y == 0 {
        return st(ARDOISE_POLIE);
    }
    let (w, d) = ((x - (sx - 1) / 2).abs(), (z - (sz - 1) / 2).abs());
    if w <= 1 && d <= 1 && y < sy - 1 {
        return if y == sy - 2 { st(ARDOISE_SCULPTEE) } else if y % 4 == 0 { st(ARDOISE_CARREAUX) } else { st(ARDOISE_BRIQUES) };
    }
    Some((AIR, 0))
}

/// Une statue : un gardien d'ardoise sur son socle, les bras le long du corps, la tete sculptee.
fn statue(x: i32, y: i32, z: i32) -> Cell {
    Some(match (y, x, z) {
        (0..=1, 2..=7, 2..=5) => (ishi::block(ARDOISE_POLIE), 0),
        (2..=5, 4..=5, 3..=4) => (ishi::block(ARDOISE_BRIQUES), 0),
        (3..=4, 3 | 6, 3..=4) => (ishi::block(ARDOISE_CARREAUX), 0),
        (6..=7, 4..=5, 3..=4) => (ishi::block(ARDOISE_SCULPTEE), 0),
        (0, _, _) => (ishi::block(ARDOISE_CARREAUX), 0),
        _ => (AIR, 0),
    })
}

/// Les processeurs (ancient_city_*_degradation) : hors du hall, 5 % des pierres d'ardoise et de la laine grise manquent
/// (block_rot) ; puis 30 % des briques et des carreaux se fendent, 5 % des tsuri-dōrō d'onibi s'eteignent et tombent,
/// et aux murs 30 % des dalles de carreaux disparaissent.
fn rules(t: &Tpl, b: (B, u8), x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let r = hash(x, y + 777, z, seed);
    let slab = ishi::id(ARDOISE_CARREAUX, ishi::SLAB).unwrap_or(0);
    let replaceable = b.0 == SLATE || b.0 == crate::dyes::wool(crate::dyes::GRAY) || ishi::of(b.0).is_some_and(|(f, _)| matches!(f, ARDOISE_MURAILLE | ARDOISE_BRIQUES | ARDOISE_BRIQUES_FENDUES | ARDOISE_CARREAUX | ARDOISE_CARREAUX_FENDUS));
    if matches!(t.proc, 1 | 2) && replaceable && r % 100 < 5 {
        return None;
    }
    let roll = (r / 100) % 100;
    Some(match b.0 {
        _ if b.0 == ishi::block(ARDOISE_BRIQUES) && roll < 30 => (ishi::block(ARDOISE_BRIQUES_FENDUES), 0),
        _ if b.0 == ishi::block(ARDOISE_CARREAUX) && roll < 30 => (ishi::block(ARDOISE_CARREAUX_FENDUS), 0),
        _ if t.proc == 2 && b.0 == slab && roll < 30 => (AIR, 0),
        _ if b.0 == crate::tamashii::TORO && roll < 5 => (AIR, 0),
        _ => b,
    })
}

/// Une case d'une piece de la cite de la generation 4 (coordonnees du gabarit) : son dessin et ses processeurs.
pub fn cell4(id: u16, x: i32, y: i32, z: i32, seed: u32) -> Cell {
    let t = &TEMPLATES[id as usize];
    let b = draw(t, x, y, z, seed)?;
    if t.proc == 3 || b.0 == AIR || b.0 == CHEST {
        return Some(b);
    }
    rules(t, b, x, y, z, seed)
}

/// Les pierres ou la sasayaki-goke prend (sculk_replaceable_world_gen) : l'ardoise et ses briques, carreaux et pierres,
/// la pierre, la terre.
fn takes(b: B) -> bool {
    b == SLATE || b == STONE || b == DIRT || b == GRAVEL || ishi::of(b).is_some_and(|(f, k)| k == ishi::BLOCK && (ARDOISE_MURAILLE..=ARDOISE_SCULPTEE).contains(&f))
}

/// Une plaque de sasayaki-goke (sculk_patch_ancient_city) en `o`, sur ce que la cite a pose (`at`) : une charge de 32
/// qui court sur le sol en 64 essais et change en mousse les pierres qu'elle touche ; puis une a trois sakebi-goke qui
/// appellent Kuraoni, a deux cases au plus, la ou l'air est pose sur du plein ; une haha-goke au milieu une fois sur
/// deux.
pub fn patch(o: [i32; 3], seed: u32, at: &dyn Fn([i32; 3]) -> Cell) -> Vec<([i32; 3], B, u8)> {
    let mut rng = Rng::new(seed as u64 | 1 << 36);
    let solid = |p: [i32; 3]| at(p).is_some_and(|(b, _)| b != AIR && crate::blocks::opaque(b));
    let below = |p: [i32; 3]| [p[0], p[1] - 1, p[2]];
    let mut out: Vec<([i32; 3], B, u8)> = Vec::new();
    let open = at(o).is_some_and(|(b, _)| b == AIR);
    if !open {
        return out;
    }
    let (mut cur, mut charge) = (o, 32);
    for _ in 0..64 {
        if charge == 0 {
            break;
        }
        let f = below(cur);
        if at(f).is_some_and(|(b, _)| takes(b)) && !out.iter().any(|e| e.0 == f) {
            out.push((f, GOKE, 0));
            charge -= 1;
        }
        let d = [[1, 0], [-1, 0], [0, 1], [0, -1]][rng.range(0, 4) as usize];
        let mut next = [cur[0] + d[0], cur[1], cur[2] + d[1]];
        if solid(next) {
            next[1] += 1;
            if solid(next) {
                continue;
            }
        } else if !solid(below(next)) {
            next[1] -= 1;
            if !solid(below(next)) {
                continue;
            }
        }
        cur = next;
    }
    let n = rng.range(1, 4);
    for _ in 0..n {
        let p = [o[0] + rng.range(0, 5) - 2, o[1], o[2] + rng.range(0, 5) - 2];
        if at(p).is_some_and(|(b, _)| b == AIR) && solid(below(p)) && !out.iter().any(|e| e.0 == p) {
            out.push((p, SAKEBI, SUMMON));
        }
    }
    if rng.f() <= 0.5 && solid(below(o)) {
        out.retain(|e| e.0 != o);
        out.push((o, HAHA, 0));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G94 : l'assemblage de la cite : un hall au depart, son ancre a la cote 37 sur le coin du chunk ; son enceinte
    /// complete (deux longs murs, deux de cote, quatre tours), l'avenue d'entree, des murs et des maisons, des plaques ;
    /// la profondeur 7, la portee 116 ; jamais le gabarit absent du reservoir des murs.
    #[test]
    fn the_ancient_city_is_minecraft_s() {
        assert_eq!(TEMPLATES.len(), 56);
        let mut kinds = std::collections::HashSet::new();
        let mut chests = 0;
        for s in 0..24u64 {
            let mut rng = Rng::new(s);
            let parts = assemble(&mut rng, [0, 0]);
            let t = &TEMPLATES[parts[0].id as usize];
            assert_eq!(t.kind, K_CENTER);
            let anchor = t.conns.iter().find(|c| c.name == CITY_ANCHOR).unwrap();
            let a = parts[0].world(anchor.at);
            assert_eq!(a, [0, START_Y - 1, 0]);
            assert_eq!(parts.iter().filter(|p| matches!(TEMPLATES[p.id as usize].kind, K_RING_LONG | K_RING_SIDE)).count(), 4, "{s}");
            assert_eq!(parts.iter().filter(|p| TEMPLATES[p.id as usize].kind == K_RING_CORNER).count(), 4, "{s}");
            let (lo, hi) = parts[0].bb(t.size);
            let mid = [(lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2];
            for p in &parts {
                let tp = &TEMPLATES[p.id as usize];
                kinds.insert(tp.kind);
                assert!(p.depth <= SIZE);
                let (a, b) = p.bb(tp.size);
                assert!(a[0] >= mid[0] - REACH && b[0] <= mid[0] + REACH && a[2] >= mid[1] - REACH && b[2] <= mid[1] + REACH);
                chests += tp.boxes.iter().filter(|b| b.1 != 0).count();
            }
        }
        for k in [K_GATE, K_AVENUE, K_WALL, K_WALL_STAIRS, K_JUNCTION, K_SCULK, K_BARRACKS, K_CHAMBER, K_SAUNA] {
            assert!(kinds.contains(&k), "sorte {k}");
        }
        assert!(chests > 24, "{chests} coffres");
        // Le dessin : l'Ōmon d'ardoise scellee, la table des coffres, le feu du camp.
        let t = &TEMPLATES[0];
        assert_eq!(draw(t, 13, 10, 9, 1), Some((crate::kurayami::FUIN, 0)));
        assert_eq!(draw(t, 13, 10, 20, 1), Some((AIR, 0)));
        for t in TEMPLATES.iter() {
            for (b, table) in t.boxes {
                if *table != 0 {
                    assert!(matches!(draw(t, b[0], b[1], b[2], 5), Some((CHEST, m)) if m == crate::kurayami::LOOT_CITY || m == crate::kurayami::LOOT_ICEBOX));
                }
            }
            for f in t.fires {
                assert_eq!(draw(t, f[0], f[1], f[2], 5), Some((IRORI, 0)));
            }
        }
    }

    /// G94 : une plaque de mousse sur un sol de carreaux : des cases de mousse (32 au plus), des sakebi-goke qui
    /// appellent Kuraoni a deux cases au plus du milieu, posees sur le sol.
    #[test]
    fn the_sculk_patches() {
        let at = |p: [i32; 3]| -> Cell { Some(if p[1] <= 0 { (ishi::block(ARDOISE_CARREAUX), 0) } else { (AIR, 0) }) };
        let mut shrieks = 0;
        for s in 0..40 {
            let v = patch([0, 1, 0], s, &at);
            let moss = v.iter().filter(|e| e.1 == GOKE).count();
            assert!((10..=32).contains(&moss), "{moss}");
            assert!(v.iter().filter(|e| e.1 == GOKE).all(|e| e.0[1] == 0));
            for e in v.iter().filter(|e| e.1 == SAKEBI) {
                assert_eq!(e.2, SUMMON);
                assert!(e.0[0].abs() <= 2 && e.0[2].abs() <= 2 && e.0[1] == 1);
                shrieks += 1;
            }
        }
        assert!(shrieks >= 40);
    }
}

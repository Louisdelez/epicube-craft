//! Les blocs a fonction (etablis, machines, mecanismes karakuri, autels, tetes, rails, objets poses), au pixel pres :
//! les memes regles que `pixel_art` (une petite gamme par matiere, des amas plutot que des pixels isoles, jamais le
//! ton le plus sombre contre le plus clair, la lumiere en haut a gauche).
//!
//! Chaque bloc garde son dessin : ses faces, ses symboles, ses etats (eteint, allume, plein), ses etapes. Deux
//! facons de dessiner :
//! - `map_art` : un dessin de 16 (une lettre par case). En 16, le dessin tel quel ; au-dela, ses diagonales
//!   rejointes (comme l'ancien agrandissement en 32), chaque matiere prend son grain en amas (le fil du bois, les
//!   taches de la pierre, le poli du metal) et les pieces en relief s'eclairent en haut a gauche et s'ombrent en bas
//!   a droite, d'un trait qui reste fin a toutes les resolutions.
//! - `shape` : un dessin calcule (des cercles, des anneaux, des bandes), en coordonnees du dessin de 32 : la meme
//!   composition a toute resolution, des bords nets, et le meme grain en amas.

use super::art::*;
use super::natif::Art;
use super::{color, Pal};
use shared::blocks::t;

// ---------------------------------------------------------------- outils

#[cfg(test)]
fn luma(c: u32) -> f32 {
    ((c >> 16) & 0xFF) as f32 * 0.299 + ((c >> 8) & 0xFF) as f32 * 0.587 + (c & 0xFF) as f32 * 0.114
}

/// Un melange de deux couleurs (`k` = 0 : `a`, 1 : `b`).
fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Un ton plus clair (`k` > 1, vers le blanc) ou plus sombre (`k` < 1), comme `pixels::tone`.
fn tone(c: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let v = ((c >> s) & 0xFF) as f32;
        let v = if k < 1.0 { v * k } else { v + (255.0 - v) * (k - 1.0) };
        (v.round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// Un cran de grain : `s` crans plus clair (ou plus sombre si negatif), d'un ecart qui depend peu de la clarte (les
/// matieres sombres gardent un grain visible).
fn step(c: u32, s: i32, a: f32) -> u32 {
    if s == 0 {
        return c;
    }
    let ch = |sh: u32| {
        let v = ((c >> sh) & 0xFF) as f32;
        let d = a * (0.6 * v + 50.0);
        ((v + s as f32 * d).round().clamp(0.0, 255.0) as u32) << sh
    };
    ch(16) | ch(8) | ch(0)
}

/// La couleur `ch` d'une palette, sans son opacite.
fn rgb(pal: &Pal, ch: char) -> u32 {
    color(pal, ch) & 0xFF_FFFF
}

/// Le grain d'une matiere.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum G {
    /// Un aplat (un trait, un reflet, une lueur).
    Flat,
    /// Un grain fin et doux (papier, tissu, cire, argile lissee).
    Fine,
    /// Des taches de pierre.
    Stone,
    /// Le fil du bois, en long.
    Wood,
    /// Le fil du bois, debout.
    WoodV,
    /// Un metal poli : de grands reflets a peine marques.
    Metal,
    /// Une matiere qui luit : un grain tres doux.
    Glow,
}

impl G {
    /// Les parts des trois crans (sombre, moyen, clair) et l'ecart d'un cran.
    fn spec(self) -> ([f32; 3], f32) {
        match self {
            G::Flat => ([0.0, 1.0, 0.0], 0.0),
            G::Fine => ([0.2, 0.6, 0.2], 0.05),
            G::Stone => ([0.24, 0.52, 0.24], 0.08),
            G::Wood => ([0.26, 0.5, 0.24], 0.08),
            G::WoodV => ([0.26, 0.5, 0.24], 0.08),
            G::Metal => ([0.14, 0.72, 0.14], 0.06),
            G::Glow => ([0.16, 0.68, 0.16], 0.05),
        }
    }

    /// Le champ dont les amas tirent leurs crans.
    fn field(self, u: f32, v: f32, res: usize, seed: u32) -> f32 {
        let f = fine(res);
        match self {
            G::Flat => 0.5,
            G::Fine | G::Glow => 0.55 * noise(u, v, f, seed) + 0.45 * fbm(u, v, 4, 2, seed + 3),
            G::Stone => 0.5 * fbm(u, v, 4, 2, seed + 5) + 0.5 * noise(u, v, f, seed + 6),
            G::Wood => 0.55 * noise2(u, v, 2, 16, seed + 7) + 0.45 * noise2(u, v, 4, (res as i32 / 2).max(8), seed + 8),
            G::WoodV => 0.55 * noise2(u, v, 16, 2, seed + 7) + 0.45 * noise2(u, v, (res as i32 / 2).max(8), 4, seed + 8),
            G::Metal => 0.7 * noise(u, v, 3, seed + 9) + 0.3 * noise(u, v, f, seed + 10),
        }
    }
}

/// Un pixel du dessin : sa couleur (sans opacite), son grain, sa hauteur (0 au fond, 1 au sommet) et sa brillance.
#[derive(Clone, Copy, Debug)]
pub struct P {
    pub c: u32,
    pub g: G,
    pub h: f32,
    pub s: f32,
}

/// Un pixel d'une couleur et d'un grain.
pub fn px(c: u32, g: G) -> Option<P> {
    Some(P { c: c & 0xFF_FFFF, g, h: 0.55, s: 0.0 })
}

/// Un pixel, sa hauteur et sa brillance.
pub fn pxh(c: u32, g: G, h: f32, s: f32) -> Option<P> {
    Some(P { c: c & 0xFF_FFFF, g, h, s })
}

/// Le dessin fini : chaque matiere prend son grain en amas (trois crans), sans pixel isole.
fn finish(res: usize, seed: u32, wrap: bool, cells: &[Option<P>]) -> Art {
    let n = res * res;
    let mut lvl = vec![1u8; n];
    // Les crans de chaque grain, d'apres son champ, en gardant ses parts.
    for g in [G::Fine, G::Stone, G::Wood, G::WoodV, G::Metal, G::Glow] {
        let idx: Vec<usize> = (0..n).filter(|i| cells[*i].is_some_and(|p| p.g == g)).collect();
        if idx.is_empty() {
            continue;
        }
        let (shares, _) = g.spec();
        let field: Vec<f32> = idx
            .iter()
            .map(|i| {
                let (x, y) = (i % res, i / res);
                g.field((x as f32 + 0.5) / res as f32, (y as f32 + 0.5) / res as f32, res, seed)
            })
            .collect();
        let mut order: Vec<usize> = (0..idx.len()).collect();
        order.sort_by(|a, b| field[*a].total_cmp(&field[*b]));
        let m = idx.len() as f32;
        for (k, j) in order.iter().enumerate() {
            let q = k as f32 / m;
            lvl[idx[*j]] = if q < shares[0] { 0 } else if q < shares[0] + shares[1] { 1 } else { 2 };
        }
    }
    // Pas de pixel seul : un cran sans voisin de la meme couleur au meme cran prend celui de ses voisins.
    let r = res as i32;
    let at = |x: i32, y: i32| -> Option<usize> {
        if wrap {
            Some((y.rem_euclid(r) * r + x.rem_euclid(r)) as usize)
        } else if x < 0 || y < 0 || x >= r || y >= r {
            None
        } else {
            Some((y * r + x) as usize)
        }
    };
    for _ in 0..2 {
        let before = lvl.clone();
        for i in 0..n {
            let Some(me) = cells[i] else { continue };
            if me.g == G::Flat || before[i] == 1 {
                continue;
            }
            let (x, y) = ((i % res) as i32, (i / res) as i32);
            let same = |dx: i32, dy: i32| at(x + dx, y + dy).is_some_and(|j| cells[j].is_some_and(|p| p.c == me.c) && before[j] == before[i]);
            let side = same(1, 0) || same(-1, 0) || same(0, 1) || same(0, -1);
            let diag = res <= 16 && (same(1, 1) || same(-1, 1) || same(1, -1) || same(-1, -1));
            if !side && !diag {
                lvl[i] = 1;
            }
        }
    }
    let mut out = Art::blank(res);
    for i in 0..n {
        let Some(p) = cells[i] else { continue };
        let (_, a) = p.g.spec();
        let s = lvl[i] as i32 - 1;
        out.px[i] = 0xFF00_0000 | step(p.c, s, a);
        out.h[i] = ((p.h + 0.06 * s as f32).clamp(0.0, 1.0) * 255.0).round() as u8;
        out.shine[i] = (p.s.clamp(0.0, 1.0) * 255.0).round() as u8;
    }
    out
}

/// Un dessin calcule : `f` recoit le centre de chaque pixel en coordonnees du dessin de 32 (0 a 32).
pub fn shape(res: usize, seed: u32, wrap: bool, f: impl Fn(f32, f32) -> Option<P>) -> Art {
    let k = 32.0 / res as f32;
    let mut cells = vec![None; res * res];
    for y in 0..res {
        for x in 0..res {
            cells[y * res + x] = f((x as f32 + 0.5) * k, (y as f32 + 0.5) * k);
        }
    }
    finish(res, seed, wrap, &cells)
}

/// La largeur d'un trait fin, en coordonnees du dessin de 32 : un pixel de 32, puis un peu moins a mesure que la
/// resolution monte (les aretes s'affinent).
pub fn thin(res: usize) -> f32 {
    match res {
        0..=16 => 2.0,
        17..=32 => 1.0,
        33..=64 => 1.0,
        _ => 0.75,
    }
}

/// Une matiere d'un dessin de 16 : sa lettre, sa couleur, son grain, son relief (1 en relief, -1 en creux, 0 a
/// plat) et sa piece (les lettres d'une meme piece ne marquent pas d'arete entre elles : un rivet sur sa bande).
#[derive(Clone, Copy)]
pub struct M {
    pub ch: char,
    pub c: u32,
    pub g: G,
    pub r: i8,
    pub part: char,
}

/// Une matiere (sa propre piece).
pub const fn m(ch: char, c: u32, g: G, r: i8) -> M {
    M { ch, c, g, r, part: ch }
}

impl M {
    /// La matiere fait partie de la piece `k`.
    pub const fn of(mut self, k: char) -> M {
        self.part = k;
        self
    }
}

/// Les matieres d'une palette, toutes du meme grain et du meme relief, d'une seule piece.
pub fn mats(pal: &Pal, g: G, r: i8) -> Vec<M> {
    pal.iter().map(|(ch, c)| m(*ch, *c, g, r).of('*')).collect()
}

/// La grille du dessin a la resolution du rendu : en 16, le dessin tel quel ; au-dela, le dessin en 32, ses
/// diagonales rejointes (un coin se remplit quand ses deux voisins sont de la meme lettre).
fn grid_of<S: AsRef<str>>(map: &[S], wrap: bool, smooth: bool, res: usize) -> (Vec<char>, usize) {
    let n = map.len();
    assert_eq!(n, 16, "dessin de 16 attendu");
    let src: Vec<char> = map.iter().flat_map(|r| r.as_ref().chars().collect::<Vec<_>>()).collect();
    assert_eq!(src.len(), 256, "dessin de 16 x 16 attendu");
    if res <= 16 || !smooth {
        return (src, 16);
    }
    let at = |x: i32, y: i32| {
        if wrap {
            src[(y.rem_euclid(16) * 16 + x.rem_euclid(16)) as usize]
        } else {
            // Hors du dessin, son bord se prolonge : un coin du bord ne se creuse pas.
            src[(y.clamp(0, 15) * 16 + x.clamp(0, 15)) as usize]
        }
    };
    let mut g = vec!['.'; 32 * 32];
    for y in 0..16i32 {
        for x in 0..16i32 {
            let c = at(x, y);
            let (up, right, left, down) = (at(x, y - 1), at(x + 1, y), at(x - 1, y), at(x, y + 1));
            let mut quad = [c; 4];
            if left == up && left != down && up != right {
                quad[0] = up;
            }
            if up == right && up != left && right != down {
                quad[1] = right;
            }
            if down == left && down != right && left != up {
                quad[2] = left;
            }
            if right == down && right != up && down != left {
                quad[3] = down;
            }
            for (q, c) in quad.iter().enumerate() {
                g[(y as usize * 2 + q / 2) * 32 + x as usize * 2 + q % 2] = *c;
            }
        }
    }
    (g, 32)
}

/// Un dessin de 16 (voir l'en-tete) : `wrap` s'il se repete d'un bloc a l'autre (sinon, ce qui sort du dessin est
/// vide, et `.` est transparent).
pub fn map_art<S: AsRef<str>>(map: &[S], mats: &[M], wrap: bool, res: usize, seed: u32) -> Art {
    draw16(map, mats, wrap, true, res, seed)
}

/// Un dessin de 16 aux cases carrees (rails, fils) : ses coins ne s'arrondissent pas.
pub fn sharp<S: AsRef<str>>(map: &[S], mats: &[M], wrap: bool, res: usize, seed: u32) -> Art {
    draw16(map, mats, wrap, false, res, seed)
}

fn draw16<S: AsRef<str>>(map: &[S], mats: &[M], wrap: bool, smooth: bool, res: usize, seed: u32) -> Art {
    let (g, gn) = grid_of(map, wrap, smooth, res);
    let r = res as i32;
    let ch_at = |x: i32, y: i32| -> char {
        let (x, y) = if wrap {
            (x.rem_euclid(r), y.rem_euclid(r))
        } else if x < 0 || y < 0 || x >= r || y >= r {
            return '.';
        } else {
            (x, y)
        };
        g[(y as usize * gn / res) * gn + x as usize * gn / res]
    };
    let mat = |ch: char| mats.iter().find(|m| m.ch == ch).copied().unwrap_or_else(|| panic!("lettre {ch:?} sans matiere"));
    let part = |ch: char| if ch == '.' { '.' } else { mat(ch).part };
    let w = (res / 64).max(1) as i32;
    let mut cells = vec![None; res * res];
    for y in 0..r {
        for x in 0..r {
            let ch = ch_at(x, y);
            if ch == '.' {
                continue;
            }
            let mt = mat(ch);
            let mut p = P { c: mt.c & 0xFF_FFFF, g: mt.g, h: 0.5 + 0.2 * mt.r as f32, s: 0.0 };
            if mt.r != 0 && res >= 32 {
                let differs = |dx: i32, dy: i32| (1..=w).any(|d| part(ch_at(x + dx * d, y + dy * d)) != mt.part);
                let lit = differs(0, -1) || differs(-1, 0);
                let dim = differs(0, 1) || differs(1, 0);
                let k = (lit as i32 - dim as i32) * mt.r as i32;
                if k > 0 {
                    p = P { c: tone(p.c, 1.24), g: G::Flat, h: p.h + 0.15, s: 0.0 };
                } else if k < 0 {
                    p = P { c: tone(p.c, 0.72), g: G::Flat, h: p.h - 0.15, s: 0.0 };
                }
            }
            cells[(y * r + x) as usize] = Some(p);
        }
    }
    finish(res, seed, wrap, &cells)
}

// ---------------------------------------------------------------- matieres de fond

/// Les planches (l'ancien `boards` : quatre lames sombres, leur fil), comme les planches des essences.
pub fn boards(pal: &Pal, res: usize, seed: u32) -> Art {
    planks(pal, "abcd", res, seed)
}

/// Une muraille de pierres taillees d'apres son dessin de 16 (`j` le joint, `a` l'ombre, `b` la face, `c` la
/// lumiere) : la meme regle que `art::bricks`, une gamme de six tons tiree de la palette.
pub fn ashlar<S: AsRef<str>>(map: &[S], pal: &Pal, res: usize, seed: u32) -> Art {
    let c = |ch: char| rgb(pal, ch);
    let t = [c('j'), mix(c('j'), c('a'), 0.5), c('a'), c('b'), mix(c('b'), c('c'), 0.5), c('c')];
    let rows: Vec<Vec<char>> = map.iter().map(|l| l.as_ref().chars().collect()).collect();
    let at = |x: i32, y: i32| rows[y.rem_euclid(16) as usize][x.rem_euclid(16) as usize];
    let mut d = Draft::new(res);
    let mut field = vec![0.0; res * res];
    grid(res, |i, u, v| field[i] = 0.5 * fbm(u, v, 4, 2, seed) + 0.5 * noise(u, v, fine(res), seed + 7));
    d.rank(&field, &[0.2, 0.6, 0.2], 0);
    d.clean(2);
    let face = d.idx.clone();
    let unit = (res / 16).max(1);
    let e = (unit / 2).max(1);
    let mut out = Art::blank(res);
    for y in 0..res {
        for x in 0..res {
            let (cx, cy) = ((x / unit) as i32, (y / unit) as i32);
            let (bx, by) = (x % unit, y % unit);
            let i = y * res + x;
            let ch = at(cx, cy);
            let g = face[i] as usize;
            let (k, h) = match ch {
                'j' => (0, 0.1),
                'c' if unit == 1 || (at(cx, cy - 1) == 'j' && by < e) || (at(cx - 1, cy) == 'j' && bx < e) => (5, 0.9),
                'c' => (4, 0.8),
                'a' if unit == 1 || (at(cx, cy + 1) == 'j' && by >= unit - e) || (at(cx + 1, cy) == 'j' && bx >= unit - e) => (1 + g.min(1), 0.45),
                _ => (2 + g, 0.6 + 0.05 * g as f32),
            };
            out.px[i] = 0xFF00_0000 | t[k];
            out.h[i] = (h * 255.0) as u8;
        }
    }
    out
}

/// L'ancien `wall` : la muraille (`WALL`) aux couleurs d'une palette.
pub fn wall(pal: &Pal, res: usize, seed: u32) -> Art {
    ashlar(&super::WALL, pal, res, seed)
}

// ---------------------------------------------------------------- les tuiles

/// Un dessin a toute resolution.
pub type Make = std::sync::Arc<dyn Fn(usize) -> Art + Send + Sync>;

/// La forme d'une tuile : un bloc plein qui se raccorde, un bloc plein encadre (son cadre se voit d'un bloc a
/// l'autre), ou un dessin a jours (un modele, un objet pose : ses pixels transparents restent transparents).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Full,
    Framed,
    Cut,
}

/// Une tuile de l'atlas, son nom (pour la planche), son dessin.
pub struct Tile {
    pub id: shared::blocks::Tile,
    #[cfg_attr(not(test), allow(dead_code))]
    pub name: String,
    #[cfg_attr(not(test), allow(dead_code))]
    pub kind: Kind,
    pub make: Make,
}

struct List(Vec<Tile>);

impl List {
    fn add(&mut self, id: shared::blocks::Tile, name: impl Into<String>, kind: Kind, f: impl Fn(usize) -> Art + Send + Sync + 'static) {
        self.0.push(Tile { id, name: name.into(), kind, make: std::sync::Arc::new(f) });
    }
}

/// Un dessin pose sur un autre.
fn on(base: Art, top: Art) -> Art {
    base.over(&top)
}

/// Les cerclages de fer des mecanismes (`BANDS`) : `i` la bande, `I` ses rivets.
fn bands(i: u32, rivet: u32) -> Vec<M> {
    vec![m('i', i, G::Metal, 1), m('I', rivet, G::Flat, 0).of('i')]
}

/// Les couleurs d'une palette.
fn pc(pal: &Pal, ch: char) -> u32 {
    rgb(pal, ch)
}

/// Toutes les tuiles de ce fichier.
pub fn tiles() -> Vec<Tile> {
    let mut l = List(Vec::new());
    karakuri(&mut l);
    ateliers(&mut l);
    maison(&mut l);
    sanctuaires(&mut l);
    tresors(&mut l);
    l.0
}

/// Les mecanismes karakuri, le daruma guetteur, le cadran, le sceau, les relais, les rails, les fils.
fn karakuri(l: &mut List) {
    use super::{CEDAR_PAL, HINOKI_PAL, KARAKURI_PAL as K};
    let k = |ch: char| pc(K, ch);
    let band = move |r: usize| map_art(&super::BANDS, &bands(k('i'), k('I')), true, r, 701);
    let gear = move |r: usize| map_art(&super::GEAR, &[m('g', k('g'), G::Metal, 1), m('k', k('k'), G::Flat, 0).of('g')], false, r, 702);
    let frame = move |r: usize| map_art(&super::FRAME, &[m('a', k('a'), G::Wood, 1)], false, r, 703);
    let mouth = move |r: usize| map_art(&super::MOUTH, &[m('k', k('k'), G::Flat, 0), m('d', k('d'), G::Flat, -1)], false, r, 704);
    let hole = move |r: usize| map_art(&super::HOLE, &[m('a', k('a'), G::Wood, 1), m('k', k('k'), G::Flat, -1), m('x', k('x'), G::Wood, 1)], false, r, 705);
    // Le poussoir : flancs cercles de fer, dos a engrenage, face encadree (gluante : la glu verte), ouvert, son bras.
    l.add(t::PISTON_SIDE, "poussoir flanc", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 112), band(r)));
    l.add(t::PISTON_BACK, "poussoir dos", Kind::Framed, move |r| on(on(boards(HINOKI_PAL, r, 112), band(r)), gear(r)));
    l.add(t::PISTON_FACE, "poussoir face", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 113), frame(r)));
    let glue = [m('w', k('w'), G::Glow, 1), m('h', k('h'), G::Flat, 0).of('w'), m('g', k('g'), G::Flat, 0).of('w')];
    l.add(t::STICKY_FACE, "poussoir gluant", Kind::Framed, move |r| on(on(boards(HINOKI_PAL, r, 113), frame(r)), map_art(&super::GLUE, &glue, false, r, 706)));
    l.add(t::PISTON_OPEN, "poussoir ouvert", Kind::Framed, hole);
    l.add(t::PISTON_ARM, "poussoir bras", Kind::Full, |r| boards(CEDAR_PAL, r, 114));
    // Le distributeur et le lanceur : flancs cercles, bouche sombre, bouche a l'arc tendu.
    l.add(t::DROPPER_SIDE, "distributeur flanc", Kind::Framed, move |r| on(boards(CEDAR_PAL, r, 117), band(r)));
    l.add(t::DROPPER_FRONT, "distributeur face", Kind::Framed, move |r| on(on(boards(CEDAR_PAL, r, 117), band(r)), mouth(r)));
    let launch = [m('k', k('k'), G::Flat, 0), m('d', k('d'), G::Flat, -1), m('g', k('g'), G::Metal, 1)];
    l.add(t::DISPENSER_FRONT, "lanceur face", Kind::Framed, move |r| on(on(boards(CEDAR_PAL, r, 117), band(r)), map_art(&super::LAUNCH, &launch, false, r, 707)));
    // L'artisan : engrenages aux flancs, la bouche devant, la grille dessus.
    l.add(t::ARTISAN_SIDE, "artisan flanc", Kind::Framed, move |r| on(on(boards(HINOKI_PAL, r, 119), band(r)), gear(r)));
    l.add(t::ARTISAN_FRONT, "artisan face", Kind::Framed, move |r| on(on(boards(HINOKI_PAL, r, 119), band(r)), mouth(r)));
    let grid = [m('g', k('g'), G::Metal, 1), m('k', k('k'), G::Flat, 0).of('g')];
    l.add(t::ARTISAN_TOP, "artisan dessus", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 120), sharp(&super::ARTISAN_GRID, &grid, false, r, 708)));
    // La tremie : son ouverture, ses flancs encadres.
    l.add(t::HOPPER_TOP, "tremie dessus", Kind::Framed, hole);
    l.add(t::HOPPER_SIDE, "tremie flanc", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 122), frame(r)));

    // Le daruma guetteur : le visage, le flanc, le dos (et son signal allume).
    let daruma = |pal: &'static Pal, lit: bool| {
        let c = |ch: char| pc(pal, ch);
        vec![
            m('r', c('r'), G::Fine, 0),
            m('d', c('d'), G::Flat, 0).of('r'),
            m('g', c('g'), G::Metal, 1),
            m('w', c('w'), G::Fine, 1),
            if lit { m('k', c('k'), G::Glow, 0) } else { m('k', c('k'), G::Flat, -1) },
        ]
    };
    let face = {
        let mut v = daruma(super::DARUMA_PAL, false);
        v.retain(|m| m.ch != 'k');
        v.push(m('k', pc(super::DARUMA_PAL, 'k'), G::Flat, 0).of('w'));
        v
    };
    l.add(t::OBSERVER_FRONT, "daruma face", Kind::Framed, move |r| map_art(&super::DARUMA, &face, true, r, 711));
    let side = daruma(super::DARUMA_PAL, false);
    l.add(t::OBSERVER_SIDE, "daruma flanc", Kind::Full, move |r| map_art(&super::DARUMA_SIDE, &side, true, r, 712));
    let back = daruma(super::DARUMA_PAL, false);
    l.add(t::OBSERVER_BACK, "daruma dos", Kind::Framed, move |r| map_art(&super::DARUMA_BACK, &back, true, r, 713));
    let lit = daruma(super::DARUMA_LIT, true);
    l.add(t::OBSERVER_BACK_ON, "daruma dos allume", Kind::Framed, move |r| map_art(&super::DARUMA_BACK, &lit, true, r, 713));

    // Le cadran solaire : le soleil d'or (la lune la nuit) dans son cadre de pierre ; ses flancs de hinoki.
    for (tile, pal, name) in [(t::SUNDIAL_TOP, super::HIDOKEI_DAY, "cadran jour"), (t::SUNDIAL_NIGHT, super::HIDOKEI_NIGHT, "cadran nuit")] {
        let mt = vec![m('s', pc(pal, 's'), G::Stone, 1), m('b', pc(pal, 'b'), G::Fine, 0), m('g', pc(pal, 'g'), G::Metal, 0)];
        l.add(tile, name, Kind::Framed, move |r| map_art(&super::HIDOKEI, &mt, false, r, 715));
    }
    l.add(t::SUNDIAL_SIDE, "cadran flanc", Kind::Full, |r| boards(HINOKI_PAL, r, 116));

    // Le sceau hanko : sa laque rouge.
    let hanko = mats(super::HANKO_PAL, G::Fine, 0);
    l.add(t::BUTTON, "sceau hanko", Kind::Full, move |r| map_art(&super::HANKO, &hanko, true, r, 717));

    // Le relais ofuda : le talisman sur sa plaque laquee, la perle qui glisse d'un cran par battement de retard.
    for on_ in 0..2u32 {
        let pal = if on_ == 1 { super::OFUDA_ON } else { super::OFUDA_OFF };
        let bead = if on_ == 1 { 0xD9C8FF } else { 0xC8382A };
        for delay in 0..4u32 {
            let mt = vec![
                m('s', pc(pal, 's'), G::Stone, 1),
                m('k', pc(pal, 'k'), G::Fine, 0),
                m('w', pc(pal, 'w'), G::Fine, 1),
                m('r', pc(pal, 'r'), G::Flat, 0).of('w'),
                m('g', pc(pal, 'g'), G::Metal, 0),
            ];
            l.add(t::REPEATER0 + on_ * 4 + delay, format!("relais {on_} {delay}"), Kind::Framed, move |r| {
                let x0 = 4.0 + delay as f32 * 4.0;
                let pearl = shape(r, 719, false, |x, y| {
                    let (dx, dy) = (x - x0, y - 25.0);
                    if !(0.0..4.0).contains(&dx) || !(0.0..4.0).contains(&dy) {
                        return None;
                    }
                    let k = if dx < 1.0 || dy < 1.0 { 1.25 } else if dx >= 3.0 || dy >= 3.0 { 0.75 } else { 1.0 };
                    pxh(tone(bead, k), G::Flat, 0.8, 0.4)
                });
                on(map_art(&super::OFUDA, &mt, false, r, 718), pearl)
            });
        }
        // La balance onmyo : le yin et le yang, le temoin de soustraction.
        for sub in 0..2u32 {
            let (white, black) = if on_ == 1 { (0xFFF6E0, 0x7A4AD0) } else { (0xB8B0A0, 0x3A3050) };
            let lamp = if sub == 1 { 0xE8322A } else { 0x4A3A3A };
            let mt = vec![
                m('s', 0x565C67, G::Stone, 1),
                m('k', 0x2A2030, G::Fine, 0),
                m('w', white, G::Fine, 0).of('y'),
                m('b', black, G::Fine, 0).of('y'),
                m('f', lamp, if sub == 1 { G::Glow } else { G::Flat }, 0),
            ];
            l.add(t::COMPARATOR0 + sub * 2 + on_, format!("balance {sub} {on_}"), Kind::Framed, move |r| map_art(&super::ONMYO, &mt, false, r, 721));
        }
    }

    // Les rails : deux fers sur des traverses ; le rail electrique (eteint, alimente), le rail guetteur (sa plaque
    // rougit), le rail d'eveil (son coeur rouge).
    let rail = |pal: &'static Pal| {
        let c = |ch: char| pc(pal, ch);
        vec![
            m('w', c('w'), G::Wood, 1),
            m('I', c('I'), G::Metal, 0).of('I'),
            m('i', c('i'), G::Metal, 0).of('I'),
            m('v', c('v'), G::Flat, 0),
            m('p', c('p'), G::Wood, 1),
        ]
    };
    let wake_off: &'static Pal = &[('w', 0x6B4433), ('I', 0xB6BCC6), ('i', 0x6B727E), ('v', 0x6A1A1E), ('p', 0x86583F)];
    let wake_on: &'static Pal = &[('w', 0x6B4433), ('I', 0xD8DEE8), ('i', 0x8A919C), ('v', 0xFF4A3A), ('p', 0x86583F)];
    for (tile, map, pal, name) in [
        (t::RAIL, &super::RAIL, super::RAIL_PAL, "rail"),
        (t::POWERED_RAIL, &super::RAIL_POWERED, super::RAIL_GOLD_OFF, "rail electrique"),
        (t::POWERED_RAIL_ON, &super::RAIL_POWERED, super::RAIL_GOLD_ON, "rail electrique allume"),
        (t::DETECTOR_RAIL, &super::RAIL_DETECTOR, super::RAIL_PAL, "rail guetteur"),
        (t::DETECTOR_RAIL_ON, &super::RAIL_DETECTOR, super::RAIL_SEEN, "rail guetteur vu"),
        (t::ACTIVATOR_RAIL, &super::RAIL_POWERED, wake_off, "rail d'eveil"),
        (t::ACTIVATOR_RAIL_ON, &super::RAIL_POWERED, wake_on, "rail d'eveil allume"),
    ] {
        let mt = rail(pal);
        l.add(tile, name, Kind::Cut, move |r| sharp(map, &mt, false, r, 723));
    }
    l.add(t::RAIL_CURVE, "rail virage", Kind::Cut, |r| {
        let w = thin(r);
        shape(r, 724, false, move |x, y| {
            let (dx, dy) = (32.0 - x, 32.0 - y);
            let d = dx.hypot(dy);
            if (d - 24.0).abs() < 1.0 || (d - 8.0).abs() < 1.0 {
                px(0xB6BCC6, G::Metal)
            } else if (d - 26.0).abs() < 1.0 || (d - 10.0).abs() < 1.0 {
                px(0x6B727E, G::Metal)
            } else if (4.0..30.0).contains(&d) && ((dy.atan2(dx) / std::f32::consts::FRAC_PI_2 * 4.0 + 0.25).fract() < 0.5) {
                // Les traverses en eventail, leur bord d'en haut a gauche eclaire.
                let t = (dy.atan2(dx) / std::f32::consts::FRAC_PI_2 * 4.0 + 0.25).fract();
                let edge = (t * d * std::f32::consts::FRAC_PI_2 / 4.0).min((0.5 - t) * d * std::f32::consts::FRAC_PI_2 / 4.0);
                let c = if edge < w * 0.5 && t > 0.25 { tone(0x6B4433, 1.22) } else if edge < w * 0.5 { tone(0x6B4433, 0.75) } else { 0x6B4433 };
                px(c, G::Wood)
            } else {
                None
            }
        })
    });

    // Le fil de cuivre : blanc (le shader le teinte de la puissance du signal), un peu plus sombre a ses bords.
    let wire = vec![m('w', 0xFFFFFF, G::Flat, 0)];
    l.add(t::WIRE, "fil", Kind::Cut, move |r| sharp(&super::WIRE, &wire, false, r, 725));
    // Le levier de bambou, baisse et leve (son pommeau luit).
    let lever = |pal: &'static Pal| {
        let c = |ch: char| pc(pal, ch);
        vec![m('r', c('r'), G::Fine, 1), m('t', c('t'), G::WoodV, 1), m('s', c('s'), G::Stone, 1).of('s'), m('c', c('c'), G::Stone, 0).of('s'), m('b', c('b'), G::Stone, 0).of('s')]
    };
    let off = lever(super::LEVER_PAL);
    l.add(t::LEVER, "levier", Kind::Cut, move |r| map_art(&super::LEVER, &off, false, r, 727));
    let lit = lever(super::LEVER_LIT);
    let flipped = super::mirrored(&super::LEVER);
    l.add(t::LEVER_ON, "levier leve", Kind::Cut, move |r| map_art(&flipped, &lit, false, r, 727));
    // La corde shimenawa : la paille tressee, ses shide de papier ; son piquet de cedre.
    let rope = vec![m('y', pc(super::ROPE_PAL, 'y'), G::Fine, 0).of('y'), m('Y', pc(super::ROPE_PAL, 'Y'), G::Flat, 0).of('y'), m('w', pc(super::ROPE_PAL, 'w'), G::Fine, 1)];
    l.add(t::ROPE, "corde shimenawa", Kind::Cut, move |r| sharp(&super::ROPE, &rope, false, r, 729));
    l.add(t::HOOK, "piquet shimenawa", Kind::Full, |r| boards(CEDAR_PAL, r, 121));
}

/// Les ateliers : tatara, kajiba, yumi-shi, ishikiri-dai, taru, bac a compost, gril, irori, tambour, cible, feux
/// d'artifice, portail et voile du torii, stele maudite.
fn ateliers(l: &mut List) {
    use super::{CEDAR_PAL, HINOKI_PAL, KARAKURI_PAL as K};
    let hearth = |pal: &'static Pal, lit: bool| {
        let c = |ch: char| pc(pal, ch);
        vec![
            m('k', c('k'), G::Stone, 1),
            m('d', c('d'), G::Flat, -1),
            m('f', c('f'), if lit { G::Glow } else { G::Flat }, 0).of('d'),
            m('g', c('g'), if lit { G::Glow } else { G::Flat }, 0).of('d'),
        ]
    };
    // Le tatara : l'argile sombre cerclee de fer ; sa bouche eteinte ou rougeoyante, ses tuyeres ; le dessus de fer.
    let tatara_pal: &'static Pal = &[('j', 0x3A2A22), ('a', 0x5A3E30), ('b', 0x6E4C3A), ('c', 0x86604A)];
    let iron = bands(0x2E2C30, 0x8A8E96);
    let tatara = move |r: usize| on(wall(tatara_pal, r, 403), map_art(&super::BANDS, &iron, true, r, 731));
    l.add(t::KURA0 + 14, "tatara flanc", Kind::Framed, tatara.clone());
    for (tile, pal, lit, name) in [(t::KURA0 + 12, super::HEARTH_OFF, false, "tatara eteint"), (t::KURA0 + 13, super::HEARTH_ON, true, "tatara allume")] {
        let (mt, tatara) = (hearth(pal, lit), tatara.clone());
        l.add(tile, name, Kind::Framed, move |r| on(tatara(r), map_art(&super::TATARA_FRONT, &mt, false, r, 732)));
    }
    let top: &'static Pal = &[('i', 0x2E2C30), ('I', 0x8A8E96), ('a', 0x3E3C42), ('b', 0x55545C), ('k', 0x1E1C20), ('d', 0x0E0C0C)];
    let c = |ch: char| pc(top, ch);
    let mt = vec![
        m('i', c('i'), G::Metal, 0).of('i'),
        m('I', c('I'), G::Flat, 0).of('i'),
        m('a', c('a'), G::Metal, 0).of('a'),
        m('b', c('b'), G::Metal, 0).of('a'),
        m('k', c('k'), G::Flat, 0).of('k'),
        m('d', c('d'), G::Flat, 0).of('k'),
    ];
    l.add(t::KURA0 + 15, "tatara dessus", Kind::Framed, move |r| map_art(&super::TATARA_TOP, &mt, true, r, 733));

    // La kajiba : l'enclume d'acier dans son cadre de bois ; les flancs a sangles ; la facade aux outils ; le pied.
    let kp: &'static Pal = &[('w', 0x3E2A20), ('d', 0x5A3A28), ('k', 0x2A2C33), ('r', 0xC8C8D0), ('i', 0x55545C), ('I', 0x7A7A84)];
    let c = |ch: char| pc(kp, ch);
    let mt = vec![
        m('w', c('w'), G::Wood, 0).of('w'),
        m('d', c('d'), G::Wood, 0).of('w'),
        m('k', c('k'), G::Flat, 0).of('k'),
        m('r', c('r'), G::Flat, 0).of('k'),
        m('i', c('i'), G::Metal, 0).of('i'),
        m('I', c('I'), G::Metal, 0).of('i'),
    ];
    l.add(t::KURA0 + 20, "kajiba dessus", Kind::Framed, move |r| map_art(&super::KAJIBA_TOP, &mt, true, r, 735));
    let straps = vec![m('k', 0x2A2C33, G::Metal, 1).of('k'), m('I', 0x8A8E96, G::Flat, 0).of('k')];
    let side = move |r: usize| on(boards(CEDAR_PAL, r, 409), map_art(&super::KAJIBA_SIDE, &straps, true, r, 736));
    let tp = super::TOOLS_PAL;
    let tools = vec![m('s', pc(tp, 's'), G::Metal, 1), m('h', pc(tp, 'h'), G::Metal, 1), m('t', pc(tp, 't'), G::WoodV, 1)];
    l.add(t::KURA0 + 21, "kajiba flanc", Kind::Framed, side.clone());
    l.add(t::KURA0 + 22, "kajiba outils", Kind::Framed, move |r| on(side(r), map_art(&super::TOOLS, &tools, false, r, 737)));
    l.add(t::KURA0 + 23, "kajiba pied", Kind::Full, |r| boards(CEDAR_PAL, r, 410));

    // La table du yumi-shi : des fleches dessus, un arc devant, du hinoki clair.
    let fl: &'static Pal = &[('w', 0xF2EEE4), ('s', 0x6A4A2A), ('t', 0x8A8E96), ('b', 0x3A2418), ('g', 0xC8A040)];
    let fletch = vec![
        m('w', pc(fl, 'w'), G::Fine, 1),
        m('s', pc(fl, 's'), G::Wood, 1),
        m('t', pc(fl, 't'), G::Metal, 1),
        m('b', pc(fl, 'b'), G::Wood, 1).of('b'),
        m('g', pc(fl, 'g'), G::Metal, 0).of('b'),
    ];
    let f2 = fletch.clone();
    l.add(t::KURA0 + 24, "yumishi dessus", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 413), map_art(&super::YUMISHI_TOP, &fletch, false, r, 739)));
    let yb = bands(0x6A4A2A, 0x9C7A4A);
    l.add(t::KURA0 + 25, "yumishi flanc", Kind::Framed, move |r| on(boards(HINOKI_PAL, r, 414), map_art(&super::BANDS, &yb, true, r, 740)));
    l.add(t::KURA0 + 26, "yumishi facade", Kind::Full, move |r| on(boards(HINOKI_PAL, r, 415), map_art(&super::YUMISHI_FRONT, &f2, false, r, 741)));
    l.add(t::KURA0 + 27, "yumishi pied", Kind::Full, |r| boards(HINOKI_PAL, r, 416));

    // L'ishikiri-dai : la dalle de pierre fendue dans son cadre de hinoki ; le flanc ; le dessous ; la lame.
    let ip: &'static Pal = &[('a', 0x858C98), ('b', 0x6B727E), ('k', 0x1A1A20), ('w', 0xC9A56C), ('d', 0x9C7A4A), ('i', 0x3A3C44)];
    let c = |ch: char| pc(ip, ch);
    let top = vec![m('w', c('w'), G::Wood, 1), m('a', c('a'), G::Stone, 0).of('a'), m('b', c('b'), G::Stone, 0).of('a'), m('k', c('k'), G::Flat, -1)];
    l.add(t::KURA0 + 16, "ishikiri dessus", Kind::Framed, move |r| map_art(&super::ISHIKIRI_TOP, &top, true, r, 743));
    let side = vec![
        m('a', c('a'), G::Stone, 0).of('a'),
        m('b', c('b'), G::Stone, 0).of('a'),
        m('w', c('w'), G::Wood, 0).of('w'),
        m('d', c('d'), G::WoodV, 0).of('w'),
        m('i', c('i'), G::Metal, 0).of('i'),
    ];
    l.add(t::KURA0 + 17, "ishikiri flanc", Kind::Cut, move |r| map_art(&super::ISHIKIRI_SIDE, &side, false, r, 744));
    l.add(t::KURA0 + 18, "ishikiri dessous", Kind::Full, |r| boards(HINOKI_PAL, r, 407));
    let saw = vec![
        m('s', 0xB8BEC8, G::Metal, 0).of('s'),
        m('l', 0xDDE2EA, G::Metal, 0).of('s'),
        m('h', 0x4A4E58, G::Flat, 0).of('s'),
        m('t', 0x8A909A, G::Flat, 0).of('s'),
    ];
    l.add(t::KURA0 + 19, "ishikiri lame", Kind::Cut, move |r| map_art(&super::ISHIKIRI_SAW, &saw, false, r, 745));

    // Le taru : couvercle ferme, ouvert, flanc a douelles, fond.
    let tp: &'static Pal = &[('a', 0x5A3C24), ('b', 0x8A6038), ('c', 0x9E7044), ('i', 0x3A3C44), ('s', 0x9EA6B4), ('j', 0x1A120C)];
    for (j, map) in [&super::TARU_TOP, &super::TARU_OPEN, &super::TARU_SIDE, &super::TARU_BOTTOM].into_iter().enumerate() {
        let g = if j == 2 { G::WoodV } else { G::Wood };
        let c = |ch: char| pc(tp, ch);
        let mt = vec![
            m('a', c('a'), g, 0).of('w'),
            m('b', c('b'), g, 0).of('w'),
            m('c', c('c'), g, 0).of('w'),
            m('i', c('i'), G::Metal, if j == 2 { 1 } else { 0 }).of('i'),
            m('s', c('s'), G::Flat, 0).of('i'),
            m('j', c('j'), G::Flat, -1),
        ];
        let name = ["taru couvercle", "taru ouvert", "taru flanc", "taru fond"][j];
        l.add(t::KURA0 + 8 + j as shared::blocks::Tile, name, if j == 2 { Kind::Full } else { Kind::Framed }, move |r| sharp(map, &mt, true, r, 747 + j as u32));
    }

    // Le bac a compost : cercle de fer ; vide (l'ouverture de la tremie), de terre, plein de terreau blanc.
    let kb = bands(pc(K, 'i'), pc(K, 'I'));
    l.add(t::COMPOST_SIDE, "compost flanc", Kind::Framed, move |r| on(boards(CEDAR_PAL, r, 131), map_art(&super::BANDS, &kb, true, r, 751)));
    for (tile, soil, speck, cover, name) in [(t::COMPOST_TOP, 0x4A3320u32, 0x6B4A2Au32, 0.16f32, "compost"), (t::COMPOST_FULL, 0x6B4A2A, 0xE6EED2, 0.21, "compost plein")] {
        l.add(tile, name, Kind::Framed, move |r| compost(soil, speck, cover, r));
    }

    // Le gril shichirin : l'argile cerclee de fer, sa bouche eteinte ou allumee.
    let kb = bands(pc(K, 'i'), pc(K, 'I'));
    let grill = move |r: usize| on(wall(super::CLAY_PAL, r, 134), map_art(&super::BANDS, &kb, true, r, 753));
    l.add(t::SMOKER_SIDE, "gril flanc", Kind::Framed, grill.clone());
    for (tile, pal, lit, name) in [(t::SMOKER_FRONT, super::HEARTH_OFF, false, "gril eteint"), (t::SMOKER_ON, super::HEARTH_ON, true, "gril allume")] {
        let mt = hearth(pal, lit);
        let g = grill.clone();
        l.add(tile, name, Kind::Framed, move |r| on(g(r), map_art(&super::HEARTH, &mt, false, r, 754)));
    }

    // Le foyer irori : son cadre de bois, ses cendres, ses braises (bleues pour celui d'onibi) ; ses flancs.
    l.add(t::IRORI_TOP, "irori", Kind::Framed, |r| irori(None, r));
    l.add(t::IRORI_ON, "irori allume", Kind::Framed, |r| irori(Some([0xFFD95A, 0xF08A24, 0xB8320E]), r));
    l.add(t::TAMASHII1, "irori d'onibi", Kind::Framed, |r| irori(Some([0xD8F8FF, 0x5AD8FF, 0x1E6E9E]), r));
    l.add(t::IRORI_SIDE, "irori flanc", Kind::Full, |r| boards(CEDAR_PAL, r, 135));

    // Le tambour taiko : le corps laque, les clous, le cordage ; sa peau cerclee.
    let tk = super::TAIKO_PAL;
    let taiko = vec![
        m('k', pc(tk, 'k'), G::Flat, 0),
        m('w', pc(tk, 'w'), G::Fine, 0),
        m('g', pc(tk, 'g'), G::Metal, 0).of('g'),
        m('r', pc(tk, 'r'), G::Fine, 0),
        m('y', pc(tk, 'y'), G::Fine, 1),
    ];
    l.add(t::NOTE, "taiko flanc", Kind::Full, move |r| map_art(&super::TAIKO, &taiko, true, r, 757));
    l.add(t::NOTE_TOP, "taiko peau", Kind::Framed, drum_skin);
    l.add(t::TARGET, "cible", Kind::Framed, target);

    // Les feux d'artifice : le baril rouge, sa bande de papier et ses signes.
    let hp = super::HANABI_PAL;
    let hanabi = vec![
        m('r', pc(hp, 'r'), G::Fine, 0).of('r'),
        m('s', pc(hp, 's'), G::Flat, 0).of('r'),
        m('d', pc(hp, 'd'), G::Flat, 0),
        m('w', pc(hp, 'w'), G::Fine, 1).of('w'),
        m('k', pc(hp, 'k'), G::Flat, 0).of('w'),
        m('q', pc(hp, 'q'), G::Flat, 0),
    ];
    l.add(t::EXPLOSIVE, "feux d'artifice", Kind::Full, move |r| map_art(&super::HANABI, &hanabi, true, r, 759));

    // Le portail de l'Abime : le torii vermillon sur la nuit ; le voile violet qui le remplit.
    let tp = super::TORII_PAL;
    let torii = vec![
        m('d', pc(tp, 'd'), G::Fine, 0),
        m('r', pc(tp, 'r'), G::Fine, 1).of('r'),
        m('k', pc(tp, 'k'), G::Flat, 0),
        m('p', pc(tp, 'p'), G::Glow, 0).of('p'),
        m('q', pc(tp, 'q'), G::Glow, 0).of('p'),
    ];
    l.add(t::ABYSS_PORTAL, "portail torii", Kind::Framed, move |r| map_art(&super::TORII, &torii, true, r, 761));
    l.add(t::VEIL, "voile torii", Kind::Full, veil);

    // La stele maudite : la muraille, un sceau rouge grave.
    let curse = vec![m('r', pc(super::CURSE_PAL, 'r'), G::Flat, -1)];
    l.add(t::SPAWNER, "stele maudite", Kind::Framed, move |r| on(wall(super::WALL_PAL, r, 159), map_art(&super::CURSE, &curse, false, r, 763)));
}

/// Le dessus du bac a compost : le cadre de bois, la terre, des grumeaux de `speck` (`cover` : la part qu'ils
/// couvrent).
fn compost(soil: u32, speck: u32, cover: f32, res: usize) -> Art {
    let f = 8; // les amas suivent le dessin, pas la resolution
    shape(res, 765, false, move |x, y| {
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        let (u, v) = (x / 32.0, y / 32.0);
        if edge < 2.0 {
            let lit = x < 2.0 && y < 30.0 || y < 2.0 && x < 30.0;
            pxh(if lit { tone(0x5A3A28, 1.12) } else { tone(0x5A3A28, 0.85) }, G::Wood, 0.8, 0.0)
        } else if edge < 3.0 && (x < 3.0 || y < 3.0) {
            // L'ombre du cadre sur la terre.
            pxh(tone(soil, 0.7), G::Flat, 0.2, 0.0)
        } else if 0.6 * noise(u, v, f, 766) + 0.4 * noise(u, v, 4, 767) > 1.0 - cover * 1.2 - 0.18 {
            pxh(speck, G::Fine, 0.5, 0.0)
        } else {
            pxh(soil, G::Stone, 0.35, 0.0)
        }
    })
}

/// Le dessus du foyer : le cadre de bois, la fosse et ses cendres ; allume, des braises de trois couleurs (claire,
/// vive, sombre).
fn irori(fire: Option<[u32; 3]>, res: usize) -> Art {
    let f = 16; // les amas suivent le dessin, pas la resolution
    shape(res, 768, true, move |x, y| {
        let edge = x.min(y).min(32.0 - x).min(32.0 - y);
        let r = (x - 16.0).hypot(y - 16.0);
        let (u, v) = (x / 32.0, y / 32.0);
        let n = 0.6 * noise(u, v, f, 769) + 0.4 * noise(u, v, 4, 770);
        if edge < 2.0 {
            px(0x3E2A20, G::Wood)
        } else if edge < 4.0 {
            // Le cadre : son bord d'en haut a gauche eclaire.
            let lit = edge < 3.0 && (x < 4.0 || y < 4.0) && x < 30.0 && y < 30.0;
            let dim = edge < 3.0 && (x > 27.0 || y > 27.0);
            px(if lit { tone(0x86583F, 1.18) } else if dim { tone(0x86583F, 0.8) } else { 0x86583F }, G::Wood)
        } else if let Some(c) = fire.filter(|_| r < 4.0) {
            pxh(if n > 0.5 { c[0] } else { c[1] }, G::Glow, 0.6, 0.0)
        } else if r < 7.0 {
            match fire {
                Some(c) if n > 0.62 => pxh(c[1], G::Glow, 0.5, 0.0),
                Some(c) if n > 0.42 => pxh(c[2], G::Flat, 0.4, 0.0),
                _ => pxh(0x2E2A30, G::Fine, 0.3, 0.0),
            }
        } else if edge < 5.0 && (x < 5.0 || y < 5.0) {
            // L'ombre du cadre sur la pierre.
            pxh(0x8E96A4, G::Flat, 0.3, 0.0)
        } else if n > 0.7 {
            pxh(0x8E96A4, G::Fine, 0.4, 0.0)
        } else {
            pxh(0xB8BEC8, G::Stone, 0.45, 0.0)
        }
    })
}

/// La peau du taiko, cerclee de laque et de clous d'or.
fn drum_skin(res: usize) -> Art {
    shape(res, 771, true, |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        if r > 15.5 {
            px(0x1E1830, G::Flat)
        } else if r > 13.0 {
            let stud = ((y - 16.0).atan2(x - 16.0) / std::f32::consts::TAU * 16.0).rem_euclid(1.0) < 0.35;
            if stud { pxh(0xE8B93A, G::Flat, 0.8, 0.6) } else { px(0x8A2A22, G::Fine) }
        } else if r > 11.0 {
            px(0xDDD2B8, G::Fine)
        } else {
            // La peau tendue, plus claire en haut a gauche.
            let lit = (x - 13.0).hypot(y - 13.0) < 6.0;
            px(if lit { tone(0xF2EAD8, 1.08) } else { 0xF2EAD8 }, G::Fine)
        }
    })
}

/// La cible de kyudo : anneaux noirs et blancs, mouche rouge, sur un paillasson.
fn target(res: usize) -> Art {
    shape(res, 773, true, |x, y| {
        let r = (x - 16.0).hypot(y - 16.0);
        if r > 15.0 {
            px(0xC9A56C, G::Wood)
        } else if r < 3.5 {
            px(0xC8382A, G::Fine)
        } else if ((r - 3.5) / 3.0) as u32 % 2 == 0 {
            px(0xF2EEE4, G::Fine)
        } else {
            px(0x1E1830, G::Fine)
        }
    })
}

/// Le voile du torii : des remous violets, quelques etincelles en amas.
fn veil(res: usize) -> Art {
    let f = 16; // les amas suivent le dessin, pas la resolution
    shape(res, 775, true, move |x, y| {
        let (u, v) = (x / 32.0, y / 32.0);
        let tau = std::f32::consts::TAU;
        // Des remous qui se repetent d'un bloc a l'autre.
        let swirl = ((u * tau).sin() * 3.0 + v * 16.0 + (v * tau * 2.0).cos() * 4.0).rem_euclid(8.0);
        if noise(u, v, f, 776) > 0.86 {
            px(0xF2E8FF, G::Flat)
        } else if swirl < 2.5 {
            px(0xB48CFF, G::Glow)
        } else if swirl < 5.0 {
            px(0x7A3AD0, G::Glow)
        } else {
            px(0x4A1E8A, G::Glow)
        }
    })
}

/// Le metier a tisser, le kama, la cloche, l'oeuf de baku, le nid et la ruche, le hachi, le chikuonki, le coeur de
/// kodama, l'humus, les ampoules d'akagane.
fn maison(l: &mut List) {
    // Le metier hataori : son bati de hinoki, la nappe de fils, le peigne, l'etoffe indigo, la navette rouge.
    let hp = super::HATAORI_PAL;
    let c = |ch: char| pc(hp, ch);
    let loom = vec![
        m('a', c('a'), G::Wood, 0).of('a'),
        m('b', c('b'), G::Wood, 0).of('a'),
        m('c', c('c'), G::Wood, 0).of('a'),
        m('d', c('d'), G::Wood, 1),
        m('k', c('k'), G::Flat, 0).of('k'),
        m('w', c('w'), G::Fine, 0).of('w'),
        m('t', c('t'), G::Fine, 0).of('w'),
        m('i', c('i'), G::Fine, 0).of('i'),
        m('I', c('I'), G::Fine, 0).of('i'),
        m('r', c('r'), G::Fine, 1),
    ];
    for (tile, map, name) in [(t::LOOM_FRONT, &super::HATAORI_FRONT, "metier face"), (t::LOOM_SIDE, &super::HATAORI_SIDE, "metier flanc"), (t::LOOM_TOP, &super::HATAORI_TOP, "metier dessus")] {
        let mt = loom.clone();
        l.add(tile, name, Kind::Framed, move |r| map_art(map, &mt, true, r, 781));
    }

    // Le kama : la fonte noire, son rebord, son cerclage de cuivre ; vu d'en haut, son rebord autour du vide.
    let kp = super::KAMA_PAL;
    let c = |ch: char| pc(kp, ch);
    let kama = vec![
        m('k', c('k'), G::Flat, 0).of('k'),
        m('h', c('h'), G::Metal, 0).of('h'),
        m('c', c('c'), G::Metal, 0).of('c'),
        m('a', c('a'), G::Metal, 0).of('a'),
        m('b', c('b'), G::Metal, 0).of('a'),
        m('r', c('r'), G::Flat, 0).of('a'),
        m('d', c('d'), G::Metal, 0).of('d'),
    ];
    let k2 = kama.clone();
    l.add(t::KAMA_SIDE, "kama flanc", Kind::Cut, move |r| map_art(&super::KAMA_SIDE, &kama, false, r, 783));
    l.add(t::KAMA_TOP, "kama dessus", Kind::Cut, move |r| map_art(&super::KAMA_TOP, &k2, false, r, 784));

    // Le bonsho : le bronze patine, ses bandes, ses mamelons ; dessus, l'anse.
    let bp = super::BONSHO_PAL;
    let c = |ch: char| pc(bp, ch);
    let bell = vec![
        m('b', c('b'), G::Metal, 0).of('b'),
        m('n', c('n'), G::Flat, 0).of('b'),
        m('g', c('g'), G::Fine, 0).of('b'),
        m('s', c('s'), G::Fine, 0).of('b'),
        m('k', c('k'), G::Metal, 0).of('k'),
        m('h', c('h'), G::Metal, 0).of('h'),
    ];
    let b2 = bell.clone();
    l.add(t::BONSHO, "bonsho flanc", Kind::Framed, move |r| map_art(&super::BONSHO_SIDE, &bell, false, r, 785));
    l.add(t::BONSHO + 1, "bonsho dessus", Kind::Framed, move |r| map_art(&super::BONSHO_TOP, &b2, false, r, 786));

    // L'oeuf de baku : la coquille rouge brique tachetee de jade, et ses fentes.
    let ep = super::BAKU_EGG_PAL;
    let c = |ch: char| pc(ep, ch);
    let egg = vec![
        m('r', c('r'), G::Fine, 0).of('r'),
        m('o', c('o'), G::Flat, 0).of('r'),
        m('s', c('s'), G::Flat, 0).of('s'),
        m('S', c('S'), G::Flat, 0).of('s'),
        m('k', c('k'), G::Flat, 0).of('k'),
    ];
    for (k, map) in [&super::BAKU_EGG_SIDE0, &super::BAKU_EGG_TOP0, &super::BAKU_EGG_SIDE1, &super::BAKU_EGG_TOP1, &super::BAKU_EGG_SIDE2, &super::BAKU_EGG_TOP2].into_iter().enumerate() {
        let mt = egg.clone();
        l.add(t::BAKU_TAMAGO + k as shared::blocks::Tile, format!("oeuf de baku {k}"), Kind::Framed, move |r| map_art(map, &mt, false, r, 787 + k as u32));
    }

    // Le nid de mitsubachi et la su-bako : leurs flancs, leur entree, le miel qui coule quand ils sont pleins.
    let np = super::NEST_PAL;
    let c = |ch: char| pc(np, ch);
    let nest = vec![
        m('a', c('a'), G::Fine, 0).of('a'),
        m('b', c('b'), G::Fine, 0).of('a'),
        m('c', c('c'), G::Fine, 0).of('a'),
        m('d', c('d'), G::Flat, 0).of('d'),
        m('k', c('k'), G::Flat, -1).of('k'),
        m('h', c('h'), G::Glow, 0),
    ];
    let hp = super::HIVE_PAL;
    let c = |ch: char| pc(hp, ch);
    let hive = vec![
        m('a', c('a'), G::Wood, 0).of('a'),
        m('b', c('b'), G::Flat, 0).of('a'),
        m('c', c('c'), G::Wood, 1).of('c'),
        m('k', c('k'), G::Flat, 0).of('k'),
        m('d', c('d'), G::Flat, -1).of('d'),
        m('h', c('h'), G::Glow, 0),
    ];
    for (tile, map, mt, honey, name, full) in [
        (t::NEST_SIDE, &super::NEST_SIDE, &nest, false, "nid flanc", true),
        (t::NEST_FRONT, &super::NEST_FRONT, &nest, false, "nid entree", false),
        (t::NEST_FRONT_HONEY, &super::NEST_FRONT, &nest, true, "nid miel", false),
        (t::NEST_TOP, &super::NEST_TOP, &nest, false, "nid dessus", false),
        (t::HIVE_SIDE, &super::HIVE_SIDE, &hive, false, "ruche flanc", true),
        (t::HIVE_FRONT, &super::HIVE_FRONT, &hive, false, "ruche entree", false),
        (t::HIVE_FRONT_HONEY, &super::HIVE_FRONT, &hive, true, "ruche miel", false),
        (t::HIVE_TOP, &super::HIVE_TOP, &hive, false, "ruche dessus", false),
    ] {
        let mt = mt.clone();
        l.add(tile, name, if full { Kind::Full } else { Kind::Framed }, move |r| {
            let a = map_art(map, &mt, true, r, 791);
            if honey { on(a, drips(r)) } else { a }
        });
    }

    // Le hachi : la terre cuite de son flanc ; son bord et sa terre vus d'en haut.
    l.add(t::HACHI, "hachi flanc", Kind::Full, |r| {
        shape(r, 793, true, |_, y| {
            let yi = (y.rem_euclid(16.0)) as i32;
            let c = if yi < 2 { 0xE09058 } else if yi == 6 || yi == 11 { 0xA85A30 } else { 0xC8703A };
            px(c, if yi < 2 { G::Flat } else { G::Fine })
        })
    });
    l.add(t::HACHI + 1, "hachi dessus", Kind::Framed, |r| {
        let f = 8; // les amas suivent le dessin, pas la resolution
        shape(r, 794, true, move |x, y| {
            let d = (x - 16.0).abs().max((y - 16.0).abs());
            if d < 4.5 {
                let crumb = noise(x / 32.0, y / 32.0, f, 795) > 0.68;
                px(if crumb { 0x5A3A22 } else { 0x3C2614 }, G::Fine)
            } else if d < 5.5 && (x < 16.0 || y < 16.0) && (x - 16.0).min(y - 16.0) < -4.5 {
                // L'ombre du bord sur la terre.
                px(tone(0xB4602E, 0.8), G::Flat)
            } else {
                px(tone(0xB4602E, 1.06), G::Fine)
            }
        })
    });

    // Le chikuonki : le coffre de keyaki laque, cadre clair, panneau sombre, clous de laiton ; dessus, le plateau
    // noir a sillons, son bord de laiton, son axe.
    l.add(t::CHIKUONKI, "chikuonki flanc", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 797, true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let corner = [(3.0, 3.0), (29.0, 3.0), (3.0, 29.0), (29.0, 29.0)].iter().any(|(cx, cy)| (x - cx).hypot(y - cy) < 1.6);
            if corner {
                pxh(0xE8C060, G::Flat, 0.9, 0.7)
            } else if edge < 4.0 {
                // Le cadre, son bord d'en bas a droite dans l'ombre, puis le creux sombre du panneau.
                let dim = edge >= 4.0 - w && (x > 28.0 || y > 28.0);
                px(if dim { tone(0x8A5A34, 0.82) } else { 0x8A5A34 }, G::Wood)
            } else if edge < 4.0 + w {
                px(0x3A2018, G::Flat)
            } else {
                px(0x5A3420, G::Wood)
            }
        })
    });
    l.add(t::CHIKUONKI + 1, "chikuonki dessus", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 798, true, move |x, y| {
            let d = (x - 16.0).hypot(y - 16.0);
            if d < 1.6 {
                pxh(0xE8C060, G::Flat, 0.9, 0.7)
            } else if d < 4.0 {
                px(0xC83A2E, G::Fine)
            } else if d < 12.5 {
                // Les sillons, et un reflet en biais sur le disque.
                let groove = (d / 2.0) as i32 % 2 == 0;
                let gleam = (x - y).abs() < 2.0 && x < 16.0 && d > 5.0;
                px(if gleam { 0x4A4656 } else if groove { 0x2C2834 } else { 0x1A1820 }, G::Flat)
            } else if d < 13.5 {
                pxh(0xD8A848, G::Flat, 0.8, 0.6)
            } else if d < 13.5 + w {
                px(tone(0x6A4028, 0.8), G::Flat)
            } else {
                px(0x6A4028, G::WoodV)
            }
        })
    });

    // Le coeur de kodama : l'ecorce du yanagi et son visage ; ses bouts, les cernes et son coeur. Deracine, endormi,
    // eveille.
    let look = &super::WOOD_LOOKS[shared::woods::YANAGI as usize];
    let (_, bark_pal, smooth) = look.bark;
    let rings = look.rings;
    let yanagi = move |r: usize| if smooth { super::bois::smooth_bark(bark_pal, r, 781) } else { bark(bark_pal, "abcd", r, 781) };
    for (k, pal) in [super::KODAMA_UPROOTED, super::KODAMA_DORMANT, super::KODAMA_AWAKE].into_iter().enumerate() {
        let lit = k == 2;
        let c = |ch: char| pc(pal, ch);
        let face = vec![m('k', c('k'), G::Flat, -1).of('k'), m('o', c('o'), if lit { G::Glow } else { G::Flat }, 0).of('k'), m('O', c('O'), if lit { G::Glow } else { G::Flat }, 0).of('k')];
        let core = face.clone();
        l.add(t::FLORA2 + 7 + k as shared::blocks::Tile, format!("kodama {k}"), Kind::Framed, move |r| on(yanagi(r), map_art(&super::KODAMA_FACE, &face, false, r, 801)));
        l.add(t::FLORA2 + 10 + k as shared::blocks::Tile, format!("kodama bout {k}"), Kind::Framed, move |r| on(super::art::rings(rings, "bcd", bark_pal, "abc", r, 802), map_art(&super::KODAMA_CORE, &core, false, r, 803)));
    }

    // L'humus fuyodo : un dessus d'aiguilles de sugi rousses sur la terre ; son flanc borde d'humus.
    l.add(t::FLORA2 + 27, "fuyodo", Kind::Full, |r| dim(fuyodo(r), 0.88));
    let cap = vec![m('g', pc(super::CAP_FUYODO, 'g'), G::Fine, 0).of('g'), m('h', pc(super::CAP_FUYODO, 'h'), G::Flat, 0).of('g'), m('d', pc(super::CAP_FUYODO, 'd'), G::Flat, 0).of('g')];
    l.add(t::FLORA2 + 28, "fuyodo flanc", Kind::Framed, move |r| on(dim(dirt(super::DIRT_PAL, r, 805), 0.86), map_art(&super::CAP, &cap, true, r, 806)));

    // Les ampoules d'akagane : une fenetre a croisillons, le temoin du ki ; eteinte, allumee, alimentee, aux quatre
    // patines.
    for age in 0..4usize {
        let [a, b, c, d, _, _] = super::COPPER_AGES[age];
        for k in 0..4u32 {
            let (lit, powered) = (k & 1 == 1, k & 2 == 2);
            let glass = if lit { 0xFFD27A } else { 0x5C3B26 };
            let mt = vec![
                m('c', c, G::Metal, 0).of('f'),
                m('b', b, G::Metal, 0).of('f'),
                m('a', a, G::Metal, 0).of('f'),
                m('d', d, G::Metal, 0).of('f'),
                m('l', glass, if lit { G::Glow } else { G::Fine }, 0).of('l'),
                m('w', if lit { 0xFFF4CC } else { 0x7A5236 }, G::Flat, 0).of('l'),
                m('v', if powered { 0xB48CFF } else { glass }, if powered { G::Flat } else { G::Fine }, 0).of('v'),
            ];
            let name = format!("ampoule {age} {}{}", if lit { "allumee" } else { "eteinte" }, if powered { " alimentee" } else { "" });
            l.add(t::COPPER0 + age as shared::blocks::Tile * 8 + 4 + k, name, Kind::Framed, move |r| map_art(&super::COPPER_BULB_MAP, &mt, true, r, 807 + age as u32));
        }
    }
}

/// Le meme dessin, assombri (k < 1) ou eclairci.
fn dim(mut a: Art, k: f32) -> Art {
    for p in a.px.iter_mut().filter(|p| **p >> 24 != 0) {
        *p = (*p & 0xFF00_0000) | tone(*p & 0xFF_FFFF, k);
    }
    a
}

/// Le miel qui coule de l'entree d'un nid plein : quatre coulees, plus claires a leur bout.
fn drips(res: usize) -> Art {
    shape(res, 811, false, |x, y| {
        let (cx, cy) = ((x / 2.0) as i32, y / 2.0);
        for (col, top, len) in [(3, 7.0, 5.0), (6, 7.0, 3.0), (10, 7.0, 6.0), (12, 7.0, 2.0)] {
            if cx == col && cy >= top && cy < top + len {
                let tip = cy >= top + len - 0.5;
                let lit = x - (2.0 * col as f32) < 0.75;
                return pxh(if tip { 0xF8C85A } else if lit { 0xF8BE48 } else { 0xF2A62A }, G::Flat, 0.8, 0.8);
            }
        }
        None
    })
}

/// Le dessus de l'humus fuyodo : la terre sombre, couverte d'aiguilles de sugi couchees et debout.
fn fuyodo(res: usize) -> Art {
    let fp = super::FUYODO_PAL;
    let c = |ch: char| pc(fp, ch);
    let mut a = dirt(&[('a', c('a')), ('b', c('b')), ('c', c('c')), ('d', c('d'))], res, 809);
    // Les aiguilles : de courts traits, couches et debout, chacun d'un ton.
    let k = res as f32 / 16.0;
    let w = (res / 32).max(1);
    for i in 0..48u32 {
        let (x0, y0) = (rnd(i as i32, 0, 810) * 16.0, rnd(i as i32, 1, 810) * 16.0);
        let len = 1.5 + rnd(i as i32, 2, 810) * 2.0;
        let up = i % 2 == 0;
        let col = if rnd(i as i32, 3, 810) > 0.45 { c('n') } else { c('o') };
        let steps = (len * k) as i32;
        for s in 0..steps.max(2) {
            for d in 0..w as i32 {
                let (px_, py_) = if up { ((x0 * k) as i32 + d, (y0 * k) as i32 + s) } else { ((x0 * k) as i32 + s, (y0 * k) as i32 + d) };
                let i = py_.rem_euclid(res as i32) as usize * res + px_.rem_euclid(res as i32) as usize;
                let tip = s == 0;
                a.px[i] = 0xFF00_0000 | if tip { tone(col, 1.12) } else { col };
                a.h[i] = 170;
            }
        }
    }
    a
}

/// Le relief d'une forme en un point : 1 au bord d'en haut a gauche (eclaire), -1 au bord d'en bas a droite (dans
/// l'ombre), 0 dedans ; `w` la largeur de l'arete, en coordonnees du dessin de 32.
fn rim(inside: impl Fn(f32, f32) -> bool, x: f32, y: f32, w: f32) -> i32 {
    let lit = !inside(x - w, y) || !inside(x, y - w);
    let dim = !inside(x + w, y) || !inside(x, y + w);
    lit as i32 - dim as i32
}

/// Une couleur eclairee (1), dans l'ombre (-1) ou telle quelle.
fn lit(c: u32, k: i32) -> u32 {
    match k {
        k if k > 0 => tone(c, 1.22),
        k if k < 0 => tone(c, 0.74),
        _ => c,
    }
}

/// Des grumeaux d'une autre couleur semes sur un dessin (`cover` : la part qu'ils couvrent), en amas de deux
/// pixels au moins.
fn specks(mut a: Art, col: u32, cover: f32, big: i32, seed: u32) -> Art {
    let res = a.res;
    let mut f = vec![0.0; res * res];
    grid(res, |i, u, v| f[i] = 0.6 * noise(u, v, 8, seed) + 0.4 * noise(u, v, big, seed + 1));
    let mut sorted = f.clone();
    sorted.sort_by(f32::total_cmp);
    let thr = sorted[(((1.0 - cover) * (res * res) as f32) as usize).min(res * res - 1)];
    let idx = |x: i32, y: i32| (y.rem_euclid(res as i32) * res as i32 + x.rem_euclid(res as i32)) as usize;
    let on: Vec<bool> = f.iter().map(|v| *v > thr).collect();
    for y in 0..res as i32 {
        for x in 0..res as i32 {
            let i = idx(x, y);
            if on[i] && [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| on[idx(x + dx, y + dy)]) {
                let edge = !on[idx(x - 1, y)] || !on[idx(x, y - 1)];
                a.px[i] = 0xFF00_0000 | if edge { tone(col, 1.15) } else { col };
                a.h[i] = 170;
            }
        }
    }
    a
}

/// Le dojo des epreuves, le daiza du Chika-jingu, le kagami-mochi, la jarre haniwa, les blocs de commande (hinagata,
/// kumiki, kensa, shiken, meirei-ban), le hoshi-momen, le toro de rappel.
fn sanctuaires(l: &mut List) {
    // L'autel des epreuves : la cage de bronze a croisillons, la bande d'ofuda, et la flamme (braise en attente,
    // flamme orangee en eveil, violette maudite, rien endormi) ; dessus, le treillis et son sceau.
    let lattice = |x: f32, y: f32| x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 || x.rem_euclid(10.0) < 2.0 || y.rem_euclid(10.0) < 2.0;
    for (k, flame) in [(0u32, Some((0x8A3A18u32, 0.45f32))), (1, Some((0xF09030, 1.0))), (2, Some((0x8A5AE8, 1.0))), (3, None)] {
        l.add(t::SHIREN + k, format!("autel des epreuves {k}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 821, true, move |x, y| {
                let paper = (13.0..19.0).contains(&x) && (3.0..11.0).contains(&y);
                let fire = flame.and_then(|(c, a)| {
                    let d = ((x - 16.0) / (5.0 * a + 2.0)).powi(2) + ((y - 21.0) / (7.0 * a + 2.0)).powi(2);
                    (d < 1.0).then(|| if d < 0.3 { tone(c, 1.35) } else { c })
                });
                if paper {
                    if (x - 16.0).abs() < 1.0 && (5.0..9.0).contains(&y) { px(0xB82A22, G::Flat) } else { px(0xEDE2C8, G::Fine) }
                } else if lattice(x, y) {
                    px(lit(0x5A4A36, rim(lattice, x, y, w)), G::Metal)
                } else if let Some(c) = fire {
                    pxh(c, G::Glow, 0.5, 0.0)
                } else {
                    // L'ombre des barreaux sur le fond.
                    let shade = lattice(x - w, y - w);
                    px(if shade { 0x0E0B08 } else { 0x16120E }, G::Flat)
                }
            })
        });
    }
    l.add(t::SHIREN + 4, "autel des epreuves dessus", Kind::Framed, move |r| {
        let w = thin(r);
        shape(r, 822, true, move |x, y| {
            let d = (x - 16.0).hypot(y - 16.0);
            if (5.0..6.5).contains(&d) {
                pxh(lit(0xC8A040, rim(|x, y| (5.0..6.5).contains(&(x - 16.0).hypot(y - 16.0)), x, y, w)), G::Metal, 0.8, 0.6)
            } else if lattice(x, y) {
                px(lit(0x5A4A36, rim(lattice, x, y, w)), G::Metal)
            } else {
                px(0x16120E, G::Flat)
            }
        })
    });

    // Le coffre scelle : la malle de laque rouge cerclee de laiton (noire et violette, maudite), sa serrure eteinte
    // ou qui luit ; ses flancs ; son dessus.
    let brass = |om: bool| if om { 0x8A6AC8 } else { 0xD4A838 };
    let lacquer = |om: bool| if om { 0x24182E } else { 0x8E2420 };
    let band = |x: f32, y: f32, top: bool| x < 2.0 || x > 30.0 || y < 2.0 || y > 30.0 || if top { (14.5..17.5).contains(&x) } else { (14.5..17.5).contains(&y) };
    for k in 0..7u32 {
        let (om, lit_, face, top) = (k >= 2 && k < 4 || k == 5, k % 2 == 1 && k < 4, k < 4, k == 6);
        l.add(t::HOKO + k, format!("coffre scelle {k}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 823, true, move |x, y| {
                let lock = face && (12.0..20.0).contains(&x) && (11.0..21.0).contains(&y);
                let hole = face && (15.0..17.0).contains(&x) && (14.0..19.0).contains(&y);
                if hole {
                    if lit_ { pxh(if om { 0xC89AFF } else { 0xFFD870 }, G::Glow, 0.3, 0.0) } else { pxh(0x120C0A, G::Flat, 0.1, 0.0) }
                } else if lock {
                    let k = rim(|x, y| (12.0..20.0).contains(&x) && (11.0..21.0).contains(&y), x, y, w);
                    pxh(lit(tone(brass(om), 1.1), k), G::Metal, 0.85, 0.7)
                } else if band(x, y, top) {
                    let k = rim(|x, y| band(x, y, top), x, y, w);
                    pxh(lit(brass(om), k), G::Metal, 0.75, 0.6)
                } else {
                    px(lacquer(om), G::Fine)
                }
            })
        });
    }
    // Le coeur de fer : du fer noir a rivets.
    l.add(t::KAKU, "coeur de fer", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 824, true, move |x, y| {
            let rivet = |x: f32, y: f32| ((x - 6.0).abs() < 1.5 || (x - 26.0).abs() < 1.5) && ((y - 6.0).abs() < 1.5 || (y - 26.0).abs() < 1.5);
            if rivet(x, y) {
                pxh(lit(0x9A9EA6, rim(rivet, x, y, w)), G::Flat, 0.9, 0.6)
            } else if x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 {
                px(0x18191C, G::Flat)
            } else {
                let inner = |x: f32, y: f32| !(x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0);
                px(lit(tone(0x34363C, 0.95), rim(inner, x, y, w)), G::Metal)
            }
        })
    });

    // Le daiza : la pierre de jade pale ceinte d'or et de vermillon ; dessus, la coupe de laque, vide ou portant
    // l'oeil de Ryujin ; dessous, la pierre nue.
    let jade = 0xB9CDB4;
    l.add(t::DAIZA, "daiza flanc", Kind::Full, move |r| {
        shape(r, 825, true, move |x, y| {
            if (3.0..4.5).contains(&y) || (27.5..29.0).contains(&y) {
                pxh(0xD4A838, G::Metal, 0.8, 0.6)
            } else if (5.5..8.0).contains(&y) {
                px(0xB83A2E, G::Fine)
            } else if x < 1.5 || x > 30.5 {
                px(tone(jade, 0.8), G::Stone)
            } else {
                px(tone(jade, 0.97), G::Stone)
            }
        })
    });
    for k in 0..2u32 {
        l.add(t::DAIZA + 1 + k, format!("daiza dessus {k}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 826, true, move |x, y| {
                let d = (x - 16.0).hypot(y - 16.0);
                if k == 1 && d < 7.5 {
                    match eye(x, y, 16.0, 16.0, 7.5) {
                        Some(c) => pxh(c, G::Flat, 0.8, 0.8),
                        None => px(0x1C1418, G::Flat),
                    }
                } else if d < 8.5 {
                    px(if d > 8.5 - w && x + y > 32.0 { 0x3A2A30 } else { 0x1C1418 }, G::Flat)
                } else if d < 10.0 {
                    pxh(lit(0xD4A838, if d > 10.0 - w { if x + y < 32.0 { 1 } else { -1 } } else { 0 }), G::Metal, 0.8, 0.6)
                } else if x < 2.0 || y < 2.0 || x > 30.0 || y > 30.0 {
                    px(tone(jade, 0.85), G::Stone)
                } else {
                    px(tone(jade, 0.97), G::Stone)
                }
            })
        });
    }
    l.add(t::DAIZA + 3, "daiza dessous", Kind::Full, move |r| shape(r, 827, true, move |_, _| px(tone(jade, 0.78), G::Stone)));

    // Le kagami-mochi : le flanc (le mochi ceint de papier rouge et d'un cordon dore), le dessus (le petit mochi, la
    // daidai et sa feuille), la coupe (l'anko), le dessous (le papier).
    let mochi = 0xF2EEE2;
    l.add(t::KAGAMI, "kagami flanc", Kind::Framed, move |r| {
        let w = thin(r);
        shape(r, 828, true, move |x, y| {
            if y < 17.0 {
                // Le haut de la tuile reste vide (le mochi ne fait que la moitie basse du bloc) : sa couleur d'origine.
                px(0xFAF8F0, G::Flat)
            } else if (25.0..26.5).contains(&y) {
                pxh(if x.rem_euclid(4.0) < 1.0 { 0xB08A2A } else { 0xE0B84A }, G::Flat, 0.7, 0.5)
            } else if y >= 27.0 {
                px(if y < 27.0 + w { tone(0xC8282E, 1.15) } else { 0xC8282E }, G::Fine)
            } else {
                px(if y < 17.0 + w { tone(mochi, 1.05) } else if y >= 25.0 - w { tone(mochi, 0.9) } else { mochi }, G::Fine)
            }
        })
    });
    l.add(t::KAGAMI + 1, "kagami dessus", Kind::Framed, move |r| {
        let w = thin(r);
        shape(r, 829, true, move |x, y| {
            let d = (x - 16.0).hypot(y - 16.0);
            let leaf = ((x - 19.5) / 3.0).powi(2) + ((y - 12.0) / 1.6).powi(2) < 1.0;
            if d < 3.8 {
                let k = if d < 1.2 { 0xB8561A } else if (x - 15.0).hypot(y - 15.0) < 1.8 { tone(0xF0902A, 1.2) } else if d > 3.8 - w && x + y > 32.0 { tone(0xF0902A, 0.8) } else { 0xF0902A };
                pxh(k, G::Flat, 0.9, 0.3)
            } else if leaf {
                px(if y < 12.0 { 0x5A9A3E } else { 0x3E7A2E }, G::Flat)
            } else if d < 10.0 {
                px(if d > 10.0 - w && x + y > 32.0 { tone(0xFFFDF6, 0.9) } else { 0xFFFDF6 }, G::Fine)
            } else if d < 11.0 {
                px(0xD8D2C2, G::Flat)
            } else {
                px(mochi, G::Fine)
            }
        })
    });
    l.add(t::KAGAMI + 2, "kagami coupe", Kind::Full, move |r| {
        shape(r, 830, true, move |_, y| if y < 18.0 || y >= 28.0 { px(mochi, G::Fine) } else { px(0x5A2828, G::Stone) })
    });
    l.add(t::KAGAMI + 3, "kagami dessous", Kind::Full, move |r| shape(r, 831, true, move |_, _| px(tone(mochi, 0.9), G::Fine)));

    // La jarre haniwa : la terre cuite et ses deux filets ; le dessus et son ouverture ; le dessous ; puis le flanc
    // orne de chaque tesson.
    let clay = 0xC4693E;
    let side = move |r: usize, motif: Option<usize>| {
        shape(r, 832, true, move |x, y| {
            let band = (2.0..3.5).contains(&y) || (28.5..30.0).contains(&y);
            let inner = |x: f32, y: f32| motif.is_some_and(|k| (4.0..28.0).contains(&x) && (4.5..27.5).contains(&y) && crate::hakkutsu::motif(k, (x - 4.0) / 24.0, (y - 4.5) / 23.0));
            if band {
                px(0x7A3A22, G::Flat)
            } else if inner(x, y) {
                // Le trait grave : son bord d'en bas a droite prend la lumiere.
                let k = rim(inner, x, y, thin(r).min(1.0));
                px(if k < 0 { 0x8A4A2E } else { 0x4A2216 }, G::Flat)
            } else {
                px(tone(clay, 0.97), G::Fine)
            }
        })
    };
    l.add(t::HANIWA, "haniwa flanc", Kind::Full, move |r| side(r, None));
    l.add(t::HANIWA + 1, "haniwa dessus", Kind::Framed, move |r| {
        let w = thin(r);
        shape(r, 833, true, move |x, y| {
            let d = (x - 16.0).hypot(y - 16.0);
            if d < 8.0 {
                px(if d > 8.0 - w && x + y < 32.0 { 0x1A0E0A } else { 0x2A1610 }, G::Flat)
            } else if d < 10.0 {
                px(lit(0x7A3A22, if d > 10.0 - w { if x + y < 32.0 { 1 } else { -1 } } else { 0 }), G::Flat)
            } else {
                px(tone(clay, 0.97), G::Fine)
            }
        })
    });
    l.add(t::HANIWA + 2, "haniwa dessous", Kind::Full, move |r| shape(r, 834, true, move |_, _| px(tone(clay, 0.83), G::Fine)));
    for k in 0..shared::hakkutsu::MOTIFS.len() {
        l.add(t::HANIWA_FACES + k as shared::blocks::Tile, format!("haniwa tesson {k}"), Kind::Full, move |r| side(r, Some(k)));
    }

    // Le hinagata : la laque indigo cernee d'or, son signe selon le mode.
    for mode in 0..4u32 {
        l.add(t::HINAGATA + mode, format!("hinagata {mode}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 835, false, move |x, y| {
                let (u, v) = (x - 16.0, y - 16.0);
                let sign = |u: f32, v: f32| match mode {
                    0 => (u.abs() < 1.6 && (-9.0..2.0).contains(&v)) || (v >= 0.0 && v < 6.0 && u.abs() < 6.0 - v) || ((8.0..10.0).contains(&v) && u.abs() < 9.0),
                    1 => (u.abs() < 1.6 && (-2.0..9.0).contains(&v)) || (v < -2.0 && v >= -8.0 && u.abs() < 6.0 + (v + 2.0)) || ((8.0..10.0).contains(&v) && u.abs() < 9.0),
                    2 => ((-9.0..-6.0).contains(&u) && (-9.0..9.0).contains(&v)) || ((6.0..9.0).contains(&v) && (-9.0..9.0).contains(&u)),
                    _ => u.abs() < 9.0 && [-7.0, -3.0, 1.0, 5.0].iter().any(|r| (v - r).abs() < 1.0) && !(v > 4.0 && u > 3.0),
                };
                if x < 2.0 || y < 2.0 || x >= 30.0 || y >= 30.0 {
                    px(0x1E1C28, G::Flat)
                } else if x < 4.0 || y < 4.0 || x >= 28.0 || y >= 28.0 {
                    let k = if x < 2.0 + w || y < 2.0 + w { 1 } else if x >= 30.0 - w || y >= 30.0 - w { -1 } else { 0 };
                    pxh(lit(0xB89038, k), G::Metal, 0.8, 0.6)
                } else if sign(u, v) {
                    px(0xF4E6C0, G::Flat)
                } else if sign(u - w, v - w) {
                    // L'ombre portee du signe.
                    px(0x1A2048, G::Flat)
                } else {
                    px(0x232C58, G::Fine)
                }
            })
        });
    }

    // Le kumiki : le hinoki clair veine ; devant, le tenon en queue d'aronde ; aux flancs, les traits des
    // assemblages ; derriere, la mortaise.
    for face in 0..3u32 {
        l.add(t::KUMIKI + face, format!("kumiki {face}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 836, false, move |x, y| {
                let (u, v) = (x - 16.0, y - 16.0);
                let mark = |u: f32, v: f32| match face {
                    0 => (-10.0..4.0).contains(&v) && u.abs() < 4.0 + (4.0 - v) * 0.45 || ((4.0..10.0).contains(&v) && u.abs() < 3.0),
                    // Les traits : un pixel du dessin de 16, centres sur ses pixels.
                    1 => ((u - 1.0).abs() < 1.0 && v.abs() < 12.0) || ((v - 1.0).abs() < 1.0 && u.abs() < 12.0 && ((u / 4.0) as i32) % 2 == 0),
                    _ => u.abs() < 5.0 && v.abs() < 5.0 && !(u.abs() < 3.0 && v.abs() < 3.0),
                };
                if x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5 {
                    px(0x3A2A1C, G::Flat)
                } else if mark(u, v) {
                    let k = rim(|x, y| mark(x - 16.0, y - 16.0), x, y, w);
                    px(lit(if face == 0 { 0x8A5A30 } else { 0x6E4A2A }, if face == 0 { k } else { -k }), G::Wood)
                } else {
                    px(0xD8B47E, G::Wood)
                }
            })
        });
    }

    // Le kensa : la dalle d'ardoise cerclee de laque ; son sceau dit son mode.
    for mode in 0..4u32 {
        l.add(t::KENSA + mode, format!("kensa {mode}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 837, false, move |x, y| {
                let (u, v) = (x - 16.0, y - 16.0);
                let mark = |u: f32, v: f32| {
                    let d = (u * u + v * v).sqrt();
                    match mode {
                        0 => (u > -8.0 && u < 2.0 && v.abs() < 2.0) || (u >= 2.0 && u < 9.0 && v.abs() < 9.0 - u),
                        1 => (v + 6.0).abs() < 1.2 && u.abs() < 8.0 || v.abs() < 1.2 && u.abs() < 6.0 || (v - 6.0).abs() < 1.2 && u.abs() < 8.0,
                        2 => ((u - v).abs() < 2.2 || (u + v).abs() < 2.2) && d < 10.0,
                        _ => (d - 7.5).abs() < 2.0,
                    }
                };
                let ink = [0x5CC870, 0x6AA8E8, 0xE04A40, 0xF0C850][mode as usize];
                if x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5 {
                    px(0x1A1418, G::Flat)
                } else if x < 3.5 || y < 3.5 || x >= 28.5 || y >= 28.5 {
                    px(lit(0x9A2A26, if x < 1.5 + w || y < 1.5 + w { 1 } else { 0 }), G::Fine)
                } else if mark(u, v) {
                    pxh(ink, G::Flat, 0.6, 0.3)
                } else {
                    px(0x35373F, G::Stone)
                }
            })
        });
    }
    // Le shiken : le cadre de bois sombre autour d'une ardoise ; le rouleau au milieu, son sceau dit l'etat.
    for state in 0..4u32 {
        l.add(t::SHIKEN + state, format!("shiken {state}"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 838, false, move |x, y| {
                let (u, v) = (x - 16.0, y - 16.0);
                let seal = [0xA0A0A8u32, 0xF09A3A, 0x5CC870, 0xE04A40][state as usize];
                let paper = u.abs() < 7.0 && v.abs() < 6.0;
                let rod = u.abs() < 9.0 && (v.abs() - 7.0).abs() < 1.2;
                let line = paper && u.abs() < 5.0 && ((v + 2.0).abs() < 0.8 || (v - 1.0).abs() < 0.8);
                if x < 1.5 || y < 1.5 || x >= 30.5 || y >= 30.5 {
                    px(0x1E140C, G::Flat)
                } else if x < 5.5 || y < 5.5 || x >= 26.5 || y >= 26.5 {
                    let k = if x < 1.5 + w || y < 1.5 + w { 1 } else if (x >= 26.5 && x < 26.5 + w && y >= 5.5) || (y >= 26.5 && y < 26.5 + w && x >= 5.5) { -1 } else { 0 };
                    px(lit(0x5A3E27, k), G::Wood)
                } else if rod {
                    px(if (v.abs() - 7.0) < -0.2 { 0x4A3420 } else { 0x3A2818 }, G::Flat)
                } else if line {
                    px(0x2A2A30, G::Flat)
                } else if paper {
                    if u > 3.0 && v > 2.0 { pxh(seal, G::Flat, 0.6, 0.0) } else { px(0xF2E8D4, G::Fine) }
                } else {
                    px(seal & 0x7F7F7F | 0x202020, G::Fine)
                }
            })
        });
    }

    // Les meirei-ban : des coffrets laques cercles de fer (orange, violet, vert) ; devant, le sceau de l'ordre ;
    // derriere, la grille d'aeration ; aux flancs, la fleche (et le chevron du conditionnel).
    const LACQUER: [[u32; 3]; 3] = [[0x8A4A1C, 0xC8742C, 0xE89A4C], [0x3E2A5E, 0x6A4A96, 0x9274C0], [0x2A5236, 0x4C8A58, 0x76B282]];
    for (k, c) in LACQUER.iter().enumerate() {
        let c = *c;
        let frame = |x: f32, y: f32| x < 2.0 || y < 2.0 || x >= 30.0 || y >= 30.0;
        let rivet = |x: f32, y: f32| ((x - 3.5).abs() < 1.0 || (x - 28.5).abs() < 1.0) && ((y - 3.5).abs() < 1.0 || (y - 28.5).abs() < 1.0);
        // La laque ; l'ombre du cadre sur son bord d'en haut a gauche.
        let body = move |x: f32, y: f32, w: f32| if x < 2.0 + w || y < 2.0 + w { px(tone(c[1], 0.8), G::Flat) } else { px(c[1], G::Fine) };
        let names = ["meirei", "meirei rensa", "meirei kuri"];
        l.add(t::g17(k as shared::blocks::Tile * 4), format!("{} devant", names[k]), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 841 + k as u32, true, move |x, y| {
                let (u, v) = (x - 15.5, y - 15.5);
                if frame(x, y) {
                    px(lit(0x4A4650, rim(|x, y| !frame(x, y), x, y, w) * -1), G::Metal)
                } else if rivet(x, y) {
                    pxh(0xB8B4C0, G::Flat, 0.9, 0.6)
                } else if u.abs() < 9.0 && v.abs() < 9.0 {
                    let edge = u.abs() > 7.0 || v.abs() > 7.0;
                    let glyph = (u.abs() < 1.0 && v.abs() < 5.0) || (v.abs() < 1.0 && u.abs() < 5.0) || ((u - v).abs() < 1.0 && u.abs() < 4.0);
                    if edge || glyph { px(0xC0302A, G::Flat) } else { px(0xF2E6CC, G::Fine) }
                } else {
                    body(x, y, w)
                }
            })
        });
        l.add(t::g17(k as shared::blocks::Tile * 4 + 1), format!("{} dos", names[k]), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 845 + k as u32, true, move |x, y| {
                let vent = |x: f32, y: f32| (6.0..26.0).contains(&x) && (6.0..26.0).contains(&y) && y.rem_euclid(4.0) < 2.0;
                if frame(x, y) {
                    px(lit(0x4A4650, rim(|x, y| !frame(x, y), x, y, w) * -1), G::Metal)
                } else if vent(x, y) {
                    px(if vent(x, y - w) { 0x2A2630 } else { 0x1A1820 }, G::Flat)
                } else if vent(x, y - w) {
                    // Le bord de la fente, du cote de la lumiere.
                    px(tone(c[1], 1.15), G::Flat)
                } else {
                    body(x, y, w)
                }
            })
        });
        for cond in 0..2u32 {
            l.add(t::g17(k as shared::blocks::Tile * 4 + 2 + cond), format!("{} flanc {cond}", names[k]), Kind::Framed, move |r| {
                let w = thin(r);
                shape(r, 849 + k as u32, true, move |x, y| {
                    let arrow = |x: f32, y: f32| {
                        let (u, v) = (x - 15.5, y - 15.5);
                        let shaft = u.abs() < 1.5 && (-6.0..10.0).contains(&v);
                        let head = v < -4.0 && v > -12.0 && (u.abs() - (v + 12.0)).abs() < 1.5;
                        let chevron = cond == 1 && v > 2.0 && v < 10.0 && (u.abs() - (v - 2.0)).abs() < 1.5 && u.abs() > 2.0;
                        shaft || head || chevron
                    };
                    if frame(x, y) {
                        px(lit(0x4A4650, rim(|x, y| !frame(x, y), x, y, w) * -1), G::Metal)
                    } else if arrow(x, y) {
                        px(lit(c[2], rim(arrow, x, y, w).max(0)), G::Flat)
                    } else if arrow(x - w, y - w) {
                        px(c[0], G::Flat)
                    } else {
                        body(x, y, w)
                    }
                })
            });
        }
    }

    // Le hoshi-momen : l'etoffe pliee, plus serree et plus sombre a sec ; le rouleau vu du bout ; son visage, triste a
    // sec, ses joues roses quand il reprend vie.
    const STAGES: [[u32; 4]; 4] = [
        [0x4A443E, 0x6A625A, 0x847A70, 0x9A9086],
        [0x5E5A54, 0x8A847A, 0xA49C90, 0xBCB4A8],
        [0x76726C, 0xB2AEA4, 0xCAC6BA, 0xDEDACE],
        [0x8C8A86, 0xD6D4CC, 0xE8E6DE, 0xF8F6F0],
    ];
    for (k, c) in STAGES.iter().enumerate() {
        let c = *c;
        let wrinkle = 3 - k as i32;
        // Le pli, sur la grille du dessin (de 16, puis de 32 au-dela) : 0 son creux, 1 son dos eclaire, 2 l'etoffe.
        // Quatre plis par bloc, qui ondulent (plus a sec) et se raccordent d'un bloc a l'autre.
        let fold = move |x: f32, y: f32, res: usize| -> u8 {
            let s = if res <= 16 { 2.0 } else { 1.0 };
            let n = (32.0 / s) as i32;
            let (gx, gy) = ((x / s) as i32, (y / s) as i32);
            let wave = ((gx as f32 * std::f32::consts::TAU / n as f32).sin() * (1.0 + wrinkle as f32) / s).round() as i32;
            let f = (gy + wave).rem_euclid(n / 4);
            // A sec, le creux est plus large (en 32).
            let deep = if k == 0 && res > 16 { 2 } else { 1 };
            if f < deep {
                0
            } else if f == deep {
                1
            } else {
                2
            }
        };
        l.add(t::G10_TILES + k as shared::blocks::Tile, format!("momen {k} flanc"), Kind::Framed, move |r| {
            shape(r, 853 + k as u32, true, move |x, y| match fold(x, y, r) {
                0 => px(c[1], G::Flat),
                1 => px(c[3], G::Flat),
                _ => px(c[2], G::Fine),
            })
        });
        l.add(t::G10_TILES + 4 + k as shared::blocks::Tile, format!("momen {k} bout"), Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 857 + k as u32, true, move |x, y| {
                let (u, v) = (x - 16.0, y - 16.0);
                let d = (u * u + v * v).sqrt();
                // Le rouleau : une spirale d'un pas de trois pixels du dessin de 16.
                let turn = (d - v.atan2(u) * 6.0 / std::f32::consts::TAU).rem_euclid(6.0) < w;
                px(if turn { c[1] } else if d > 13.5 { c[2] } else { c[3] }, if turn { G::Flat } else { G::Fine })
            })
        });
        l.add(t::G10_TILES + 8 + k as shared::blocks::Tile, format!("momen {k} visage"), Kind::Framed, move |r| {
            shape(r, 861 + k as u32, true, move |x, y| {
                let (xi, yi) = (x as i32, y as i32);
                for cx in [11, 21] {
                    let dx = xi - cx;
                    let eye = match k {
                        0 => yi == 21 && dx.abs() <= 2 || yi == 20 && dx.abs() == 2,
                        1 => yi == 21 && dx.abs() <= 2 || yi == 22 && dx.abs() <= 1,
                        2 => (20..=22).contains(&yi) && dx.abs() <= 1,
                        _ => (19..=23).contains(&yi) && dx.abs() <= 1 || (20..=22).contains(&yi) && dx.abs() == 2,
                    };
                    if eye {
                        let shine = k >= 2 && dx == 0 && yi == 20;
                        return px(if shine { 0xFFFFFF } else { 0x2A2430 }, G::Flat);
                    }
                    let out = if cx < 16 { -dx } else { dx };
                    if k == 0 && (yi == 17 && (0..=1).contains(&out) || yi == 18 && out == -1) {
                        return px(c[0], G::Flat);
                    }
                    if k >= 2 && (23..=24).contains(&yi) && (2..=3).contains(&out) {
                        return px(0xF0A6B4, G::Flat);
                    }
                }
                if yi == 25 && (15..=16).contains(&xi) {
                    return px(if k >= 2 { 0xA85464 } else { c[0] }, G::Flat);
                }
                if fold(x, y, r) == 0 && !(13..=28).contains(&yi) { px(c[1], G::Flat) } else { px(c[2], G::Fine) }
            })
        });
    }

    // Le toro de rappel : l'obsidienne en larmes, ceinte d'un cadre de pierre sombre, une fente de lumiere au flanc ;
    // dessus, ses quatre fenetres qui s'allument une par charge ; dessous, l'obsidienne et son cadre.
    let tears = |r: usize| {
        shape(r, 865, true, move |x, y| {
            let col = x as i32 / 2;
            let h = shared::util::hash(col, 0, 0, 1301);
            if h % 4 != 0 {
                return None;
            }
            let start = ((h >> 8) % 32) as f32;
            let len = 4.0 + ((h >> 4) % 9) as f32;
            let d = (y - start).rem_euclid(32.0);
            if d < len {
                pxh(if d < 1.5 { 0xE2A8FF } else if d < len * 0.5 { 0xA24CF0 } else { 0x7A2AC8 }, G::Flat, 0.7, 0.6)
            } else {
                None
            }
        })
    };
    let obsidian = |r: usize| stone(super::OBSIDIAN_PAL, r, 41);
    let rim2 = |r: usize| {
        let w = thin(r);
        shape(r, 866, true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            if edge < 2.0 {
                px(0x221A2E, G::Flat)
            } else if edge < 2.0 + w {
                px(0x4A3A66, G::Flat)
            } else {
                None
            }
        })
    };
    l.add(t::TAMASHII1 + 1, "toro de rappel flanc", Kind::Framed, move |r| {
        let slit = shape(r, 867, true, |x, y| {
            if (14.0..18.0).contains(&x) && (8.0..24.0).contains(&y) {
                if (15.0..17.0).contains(&x) { pxh(0xFFC46A, G::Glow, 0.4, 0.0) } else { px(0x7A2AC8, G::Flat) }
            } else {
                None
            }
        });
        on(on(on(obsidian(r), tears(r)), rim2(r)), slit)
    });
    for charge in 0..=4u32 {
        l.add(t::TAMASHII1 + 2 + charge, format!("toro de rappel {charge}"), Kind::Framed, move |r| {
            let w = thin(r);
            let top = shape(r, 868, true, move |x, y| {
                let edge = x.min(y).min(32.0 - x).min(32.0 - y);
                let order = match ((x >= 16.0) as shared::blocks::Tile, (y >= 16.0) as shared::blocks::Tile) {
                    (0, 0) => 0,
                    (1, 0) => 1,
                    (1, 1) => 2,
                    _ => 3,
                };
                let (lx, ly) = (x.rem_euclid(16.0), y.rem_euclid(16.0));
                let window = (5.0..11.0).contains(&lx) && (5.0..11.0).contains(&ly);
                if edge < 2.0 {
                    px(0x221A2E, G::Flat)
                } else if window && order < charge {
                    let core = (7.0..9.0).contains(&lx) && (7.0..9.0).contains(&ly);
                    pxh(if core { 0xFFF0C0 } else { 0xFFA63A }, G::Glow, 0.4, 0.0)
                } else if window {
                    px(if lx < 5.0 + w || ly < 5.0 + w { 0x0A0610 } else { 0x140E1E }, G::Flat)
                } else {
                    None
                }
            });
            on(obsidian(r), top)
        });
    }
    l.add(t::TAMASHII1 + 7, "toro de rappel dessous", Kind::Framed, move |r| on(obsidian(r), rim2(r)));
}

/// L'oeil de Ryujin : une bille d'ambre, sa pupille fendue, son reflet.
fn eye(x: f32, y: f32, cx: f32, cy: f32, r: f32) -> Option<u32> {
    let d = (x - cx).hypot(y - cy);
    if d > r {
        return None;
    }
    Some(if (x - cx).abs() < r * 0.16 && (y - cy).abs() < r * 0.7 {
        0x2A1A10
    } else if (x - cx + r * 0.4).hypot(y - cy + r * 0.4) < r * 0.2 {
        0xFFF4D0
    } else if d > r * 0.8 {
        0xB06A18
    } else {
        0xECA828
    })
}

/// Les tetes et les cranes, le phare toro, le shinbitsu, le shakujo, la glycine celeste, la tama de Ryujin, l'autel
/// d'enchantement, l'enclume, l'alambic yakuen, la meule toishi.
fn tresors(l: &mut List) {
    // Le crane du gashadokuro : son visage au sol (dans le bas de la tuile), adosse (au milieu), son crane nu.
    for (k, top) in [(0u32, Some(16.0f32)), (1, Some(8.0)), (2, None)] {
        l.add(t::DOKURO + k, format!("crane gashadokuro {k}"), Kind::Framed, move |r| head(None, top, r));
    }
    // Les autres tetes, dans l'ordre de `dokuro::HONE` : le samourai, l'oni, le joueur, la chochin, Ryujin,
    // l'inoshishi.
    for kind in 0..6u32 {
        for (k, top) in [(0u32, Some(16.0f32)), (1, Some(8.0)), (2, None)] {
            let name = ["crane samourai", "tete oni", "tete joueur", "tete chochin", "tete ryujin", "tete inoshishi"][kind as usize];
            l.add(t::HEADS + 3 * kind + k, format!("{name} {k}"), Kind::Framed, move |r| head(Some(kind), top, r));
        }
    }

    // Le phare toro : son coeur (l'etoile d'Orochi), sa lanterne de cristal (un cadre clair, a jour).
    l.add(t::TORO + 2, "phare toro", Kind::Full, |r| {
        shape(r, 871, true, |x, y| {
            let (u, v) = (x / 16.0 - 1.0, y / 16.0 - 1.0);
            let star = u.abs().powf(0.6) + v.abs().powf(0.6);
            if star < 0.55 {
                pxh(0xFFFFFF, G::Flat, 0.9, 0.0)
            } else if star < 0.95 {
                px(0xD8F4FF, G::Glow)
            } else {
                px(0x9ADCE8, G::Glow)
            }
        })
    });
    l.add(t::ISHI0 + 85, "phare toro lanterne", Kind::Cut, |r| {
        shape(r, 872, false, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let d = x + y;
            if edge < 1.0 {
                px(0x8CC8D8, G::Flat)
            } else if edge < 2.0 {
                px(0xD8F4FC, G::Flat)
            } else if (d - 17.6).abs() < 1.0 || (d - 24.0).abs() < 0.6 {
                px(0xF0FCFF, G::Flat)
            } else {
                None
            }
        })
    });

    // Le shinbitsu : l'obsidienne violet-noir aux reflets, cerclee de jade ; la ligne du couvercle ; devant, le
    // fermoir de jade et son oeil d'ambre.
    for kind in 0..3u8 {
        l.add(t::SHINBITSU + kind as shared::blocks::Tile, format!("shinbitsu {kind}"), Kind::Framed, move |r| {
            let f = 8; // les amas suivent le dessin, pas la resolution
            let w = thin(r);
            shape(r, 873, true, move |x, y| {
                const JADE: u32 = 0x3CB88A;
                let edge = x.min(y).min(32.0 - x).min(32.0 - y);
                let seam = (y - 32.0 * 0.36).abs() < 1.0;
                let (u, v) = ((x - 16.0).abs(), (y - 32.0 * 0.42).abs());
                if edge < 2.0 {
                    return px(if edge < 1.0 { tone(JADE, 0.6) } else { JADE }, G::Flat);
                }
                match kind {
                    0 if u < 3.0 && v < 4.0 => {
                        return if u < 1.2 && v < 1.6 { pxh(0xF0C040, G::Flat, 0.9, 0.8) } else { pxh(lit(tone(JADE, 1.1), rim(|x, y| (x - 16.0).abs() < 3.0 && (y - 13.44).abs() < 4.0, x, y, w)), G::Flat, 0.8, 0.5) };
                    }
                    1 if edge < 3.0 => return px(tone(JADE, 0.7), G::Flat),
                    0 | 2 if seam => return px(tone(JADE, 0.75), G::Flat),
                    _ => {}
                }
                let gleam = noise(x / 32.0, y / 32.0, f, 874) > 0.8;
                pxh(if gleam { 0x5A3C8C } else { 0x2A1E38 }, G::Fine, 0.5, if gleam { 0.7 } else { 0.3 })
            })
        });
    }

    // Le shakujo celeste : un blanc de nacre, arrondi, l'anneau d'or du socle en bas.
    l.add(t::SHAKUJO, "shakujo", Kind::Framed, |r| {
        shape(r, 875, true, |x, y| {
            if y >= 30.0 {
                pxh(0xE0B858, G::Metal, 0.8, 0.6)
            } else {
                let d = (x - 16.0).abs() / 32.0;
                let k = if d < 0.12 { 1.0 } else if d < 0.32 { 0.94 } else { 0.87 };
                px(tone(0xFAF6FF, k), G::Glow)
            }
        })
    });

    // La glycine celeste : son bouton (quatre grappes de petales clairs au coeur dore), son bouton fane.
    for kind in 1..3u8 {
        l.add(t::GLYCINE + kind as shared::blocks::Tile, format!("glycine {kind}"), Kind::Full, move |r| {
            shape(r, 876, true, move |x, y| {
                let (u, v) = (x.rem_euclid(16.0) - 8.0, y.rem_euclid(16.0) - 8.0);
                let d = (u * u + v * v).sqrt() / 8.0;
                let petal = ((v.atan2(u) * 5.0).cos() * 0.5 + 0.5) * 0.35;
                let (base, g) = if d < 0.22 {
                    (0xF2D88A, G::Flat)
                } else if d < 0.62 + petal {
                    (if d < 0.4 { 0xF4ECFF } else { 0xC8A4EC }, G::Fine)
                } else {
                    (0x8A5CB8, G::Fine)
                };
                if kind == 2 {
                    // Fanee : la couleur s'en va vers un gris de cendre mauve.
                    px(mix(tone(base, 0.72), 0x5A5A5A, 0.33), g)
                } else {
                    px(base, g)
                }
            })
        });
    }

    // La tama de Ryujin : une coquille noire et violette, piquetee de reflets d'ame magenta.
    l.add(t::RYU_TAMA, "tama ryujin", Kind::Full, |r| {
        let a = stone(super::TAMA_PAL, r, 417);
        let a = specks(a, pc(super::TAMA_PAL, 'c'), 0.06, 3, 419);
        specks(a, pc(super::TAMA_PAL, 'm'), 0.035, 4, 418)
    });

    // Le bac de trempe : une auge de chene cerclee de fer, et ses trois bains, l'eau, la saumure et l'huile.
    l.add(t::ENCHANT_TOP, "bac de trempe dessus", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 877, true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let mur = edge < 4.0 || (x - 11.6).abs() < 1.2 || (x - 20.4).abs() < 1.2;
            if edge < 1.2 {
                pxh(if x < 1.2 || y < 1.2 { 0x7A7F88 } else { 0x565B64 }, G::Flat, 0.6, 0.6)
            } else if mur {
                px(if edge >= 4.0 - w && edge < 4.0 { 0x5E4220 } else if (x + y * 0.13).rem_euclid(5.0) < w { 0x7D5A2E } else { 0x9A7340 }, G::Fine)
            } else {
                // L'ombre du bord, puis un reflet.
                let (bain, clair) = if x < 11.0 { (0x3C78A6, 0x8FC4E2) } else if x < 20.0 { (0x6FA6AC, 0xC4E4E2) } else { (0x6E4A14, 0xC08A32) };
                let ombre = y < 5.4 || (x < 5.4 || (12.8..14.2).contains(&x) || (21.6..23.0).contains(&x));
                let reflet = ((x + y * 0.6).rem_euclid(9.0) - 4.5).abs() < 0.5 && (y * 0.5).sin() > 0.2;
                px(if reflet { clair } else if ombre { tone(bain, 0.68) } else { bain }, G::Flat)
            }
        })
    });
    l.add(t::ENCHANT_SIDE, "bac de trempe flanc", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 878, true, move |x, y| {
            if (y - 7.0).abs() < 1.8 || (y - 25.0).abs() < 1.8 {
                let c = if y < 16.0 { 7.0 } else { 25.0 };
                let rivet = (x.rem_euclid(8.0) - 4.0).hypot(y - c) < 0.9;
                pxh(if rivet { 0xA9AEB6 } else if y < c - 1.8 + w { 0x8A8F98 } else if y > c + 1.8 - w { 0x3E424A } else { 0x666B74 }, G::Flat, 0.6, 0.6)
            } else {
                // Les douves.
                let u = x.rem_euclid(5.34);
                px(if u < w { 0x5E4220 } else if u < 2.0 * w { 0xB08850 } else if ((x / 5.34).floor() as i32) % 2 == 0 { 0x9A7340 } else { 0x8E6A3A }, G::Fine)
            }
        })
    });

    // L'enclume : l'acier sombre martele, un reflet en biais, la ligne de la table ; ebrechee, endommagee : des
    // fissures claires.
    for (tile, cracks, name) in [(t::ANVIL, 0usize, "enclume"), (t::ANVIL_CHIPPED, 2, "enclume ebrechee"), (t::ANVIL_DAMAGED, 5, "enclume endommagee")] {
        l.add(tile, name, Kind::Framed, move |r| {
            let w = thin(r);
            shape(r, 879, true, move |x, y| {
                let (u, v) = (x / 32.0, y / 32.0);
                let edge = x.min(y).min(32.0 - x).min(32.0 - y);
                let lines = [(0.2, 0.15, 0.45, 0.4), (0.7, 0.2, 0.55, 0.45), (0.3, 0.6, 0.15, 0.85), (0.8, 0.65, 0.6, 0.9), (0.45, 0.4, 0.62, 0.62)];
                let crack = lines.iter().take(cracks).any(|&(x0, y0, x1, y1): &(f32, f32, f32, f32)| {
                    let (dx, dy) = (x1 - x0, y1 - y0);
                    let k = (((u - x0) * dx + (v - y0) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                    (u - x0 - k * dx).hypot(v - y0 - k * dy) * 32.0 < 0.5 * w.max(1.0)
                });
                if edge < 2.6 {
                    px(if edge < 2.6 - w { 0x1E1E26 } else { 0x2A2A34 }, G::Flat)
                } else if crack {
                    px(0x9A9EAE, G::Flat)
                } else if (y - 16.0).abs() < 1.3 {
                    px(if y < 16.0 { 0x282A34 } else { 0x32343E }, G::Flat)
                } else if ((u - v) + 0.2).abs() / 1.414 < 0.04 {
                    pxh(0x6E7282, G::Metal, 0.7, 0.6)
                } else {
                    pxh(if edge < 2.6 + w && (x < 4.0 || y < 4.0) { 0x545664 } else { 0x464854 }, G::Metal, 0.55, 0.4)
                }
            })
        });
    }

    // L'alambic yakuen : le fourneau de pierre et sa braise, le serpentin de cuivre, trois tokkuri pendus ; dessus,
    // la cuve de cuivre et les trois bouchons.
    l.add(t::YAKUEN, "alambic yakuen", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 881, true, move |x, y| {
            let (u, v) = (x / 32.0, y / 32.0);
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let rect = |u: f32, v: f32, cx: f32, cy: f32, hx: f32, hy: f32| (u - cx).abs() < hx && (v - cy).abs() < hy;
            let still = |u: f32, v: f32| rect(u, v, 0.5, 0.25, 0.05, 0.22);
            let bottle = |u: f32, v: f32| [(0.22, 0.55), (0.5, 0.62), (0.78, 0.55)].iter().any(|&(bx, by): &(f32, f32)| rect(u, v, bx, by + 0.1, 0.09, 0.1));
            let cork = |u: f32, v: f32| [(0.22, 0.55), (0.5, 0.62), (0.78, 0.55)].iter().any(|&(bx, by): &(f32, f32)| rect(u, v, bx, by - 0.03, 0.04, 0.05));
            let pipe = |u: f32, v: f32| {
                [(0.22, 0.55), (0.5, 0.62), (0.78, 0.55)].iter().any(|&(bx, by): &(f32, f32)| {
                    let (ax, ay, ex, ey) = (0.5, 0.3, bx, by - 0.08);
                    let (dx, dy) = (ex - ax, ey - ay);
                    let k = (((u - ax) * dx + (v - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
                    (u - ax - k * dx).hypot(v - ay - k * dy) * 32.0 < 0.7
                })
            };
            let s = 1.0 / 32.0 * w;
            if edge < 1.6 {
                px(0x1E1A1A, G::Flat)
            } else if (u - 0.5).hypot(v - 0.9) < 0.07 {
                pxh(0xFFAA3C, G::Glow, 0.4, 0.0)
            } else if cork(u, v) {
                px(lit(0x3A5A8A, rim(|x, y| cork(x / 32.0, y / 32.0), x, y, w)), G::Flat)
            } else if bottle(u, v) {
                px(lit(0xECE4D6, rim(|x, y| bottle(x / 32.0, y / 32.0), x, y, w)), G::Fine)
            } else if still(u, v) || pipe(u, v) {
                pxh(lit(0xC4783C, rim(|x, y| still(x / 32.0, y / 32.0) || pipe(x / 32.0, y / 32.0), x, y, w)), G::Metal, 0.7, 0.6)
            } else if rect(u, v, 0.5, 0.88, 0.46, 0.1) {
                px(if rect(u, v - s, 0.5, 0.88, 0.46, 0.1) { 0x605854 } else { 0x7A706A }, G::Stone)
            } else {
                px(0x403A38, G::Stone)
            }
        })
    });
    l.add(t::YAKUEN_TOP, "alambic yakuen dessus", Kind::Framed, |r| {
        let w = thin(r);
        shape(r, 882, true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let vat = |x: f32, y: f32| (x - 16.0).hypot(y - 16.0) < 5.8;
            let caps = |x: f32, y: f32| [(8.0, 9.6), (24.0, 9.6), (16.0, 25.0)].iter().any(|&(cx, cy): &(f32, f32)| (x - cx).hypot(y - cy) < 3.2);
            if edge < 1.6 {
                px(0x1E1A1A, G::Flat)
            } else if vat(x, y) {
                pxh(lit(0xC4783C, rim(vat, x, y, w)), G::Metal, 0.7, 0.6)
            } else if caps(x, y) {
                px(lit(0xECE4D6, rim(caps, x, y, w)), G::Fine)
            } else if vat(x - w, y - w) || caps(x - w, y - w) {
                // Leur ombre sur la pierre.
                px(0x403A38, G::Flat)
            } else {
                px(0x5A5450, G::Stone)
            }
        })
    });

    // La meule toishi : la roue de pierre a grain fin cerclee de bois, sur un bati de hinoki ; dessus, la roue vue
    // par la tranche.
    l.add(t::TOISHI, "meule toishi", Kind::Framed, |r| {
        let w = thin(r).min(1.0);
        let wheel = shape(r, 883, true, move |x, y| {
            let d = (x - 16.0).hypot(y - 16.0);
            if d < 2.6 {
                px(lit(0x60422A, if d > 2.6 - w { if x + y < 32.0 { 1 } else { -1 } } else { 0 }), G::Wood)
            } else if d < 11.5 {
                // La face de la meule : plus claire en haut, ses stries de rotation.
                let k = if y < 13.0 { 1.08 } else if y > 20.0 { 0.9 } else { 1.0 };
                let groove = ((d - 4.0).rem_euclid(4.0)) < 1.0;
                px(if groove { 0x7E7A72 } else { tone(0x9E9A92, k) }, G::Stone)
            } else if d < 13.4 {
                px(lit(0x96928A, if d > 13.4 - w { if x + y < 32.0 { 1 } else { -1 } } else { 0 }), G::Flat)
            } else if d < 13.4 + w {
                px(0x1A1428, G::Flat)
            } else {
                None
            }
        });
        let frame = shape(r, 884, true, move |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            if edge < 1.6 { px(0x3C2818, G::Flat) } else { None }
        });
        on(on(boards(super::HINOKI_PAL, r, 885), wheel), frame)
    });
    l.add(t::TOISHI_TOP, "meule toishi dessus", Kind::Framed, |r| {
        let w = thin(r);
        let band = shape(r, 886, true, move |x, y| {
            let u = (x - 16.0).abs();
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            if edge < 1.6 {
                px(0x3C2818, G::Flat)
            } else if u < 2.0 {
                px(0x6E6A64, G::Flat)
            } else if u < 6.0 {
                px(if x < 12.0 { 0xBCB8B0 } else if x >= 20.0 { 0x86827A } else { 0xA4A098 }, G::Stone)
            } else if u < 6.0 + w.min(1.0) {
                px(0x1A1428, G::Flat)
            } else {
                None
            }
        });
        on(boards(super::HINOKI_PAL, r, 887), band)
    });
}

/// Une tete : `kind` (voir `pixels::head`) ou le crane du gashadokuro ; avec `face`, la rangee du haut de son
/// visage (huit pixels de Minecraft, seize ici, au milieu de la tuile).
fn head(kind: Option<shared::blocks::Tile>, face: Option<f32>, res: usize) -> Art {
    let w = thin(res);
    let f = 8; // les amas suivent le dessin, pas la resolution
    let base: u32 = match kind {
        Some(k) => [0xE2DAC6, 0xDC3E38, 0xE8B48A, 0xFFEEC2, 0x40B07E, 0x965C3E][k as usize],
        None => 0x3C3836,
    };
    shape(res, 891 + kind.map_or(9, |k| k as u32), true, move |x, y| {
        let skin = |g: G| px(base, g);
        let mut c = match kind {
            None => px(0x3A3634, G::Stone),
            Some(1) | Some(4) => skin(G::Fine),
            _ => skin(G::Fine),
        };
        // Le dessus et les cotes : les cheveux du joueur, les cotes du papier, les ecailles du dragon, la soie du
        // sanglier.
        match kind {
            Some(2) if face.is_none() || y < face.unwrap_or(0.0) + 4.0 => c = px(0x262020, G::Fine),
            Some(3) if y.rem_euclid(16.0) < 2.0 => c = px(0xA0342C, G::Flat),
            Some(4) if ((x / 4.0) as i32 + (y / 4.0) as i32) % 2 == 0 => {
                let edge = x.rem_euclid(4.0) < w * 0.5 || y.rem_euclid(4.0) < w * 0.5;
                c = px(if edge { 0x3A9870 } else { 0x2A8060 }, G::Flat);
            }
            Some(5) if noise(x / 32.0, y / 32.0, f, 897) > 0.72 => c = px(0x56342A, G::Flat),
            _ => {}
        }
        let Some(top) = face else { return c };
        let (u, v) = ((x - 8.0) / 2.0, (y - top) / 2.0);
        if !(0.0..8.0).contains(&u) || !(0.0..8.0).contains(&v) {
            return c;
        }
        let (i, j) = (u as i32, v as i32);
        let side = matches!(i, 1 | 2) || matches!(i, 5 | 6);
        let flat = |c: u32| px(c, G::Flat);
        match kind {
            None => {
                let eye = (2..=4).contains(&j) && side;
                if eye {
                    flat(if j == 2 { 0x141210 } else { 0x0A0908 })
                } else if j == 5 && matches!(i, 3 | 4) {
                    flat(0x151311)
                } else if j == 6 && (1..=6).contains(&i) {
                    flat(if i % 2 == 0 { 0x6A6460 } else { 0x2A2624 })
                } else if j == 7 {
                    px(tone(0x3A3634, 0.8), G::Stone)
                } else {
                    c
                }
            }
            Some(0) => {
                if (2..=4).contains(&j) && side {
                    flat(0x1A1614)
                } else if j == 5 && matches!(i, 3 | 4) {
                    flat(0x2A2420)
                } else if j == 6 && (1..=6).contains(&i) {
                    flat(if i % 2 == 0 { 0xF4F0E4 } else { 0x4A4440 })
                } else {
                    c
                }
            }
            Some(1) => {
                if j == 3 && side {
                    flat(if matches!(i, 2 | 5) { 0x201010 } else { 0xFFD848 })
                } else if j == 1 && side {
                    flat(0x5A1410)
                } else if j == 6 && (2..=5).contains(&i) {
                    flat(if matches!(i, 2 | 5) { 0xF6EED6 } else { 0x501412 })
                } else if j == 7 && matches!(i, 2 | 5) {
                    flat(0xF6EED6)
                } else {
                    c
                }
            }
            Some(2) => {
                if j < 2 {
                    px(0x262020, G::Fine)
                } else if j == 4 && side {
                    flat(if matches!(i, 1 | 6) { 0xF8F8F8 } else { 0x3A2A60 })
                } else if j == 6 && (3..=4).contains(&i) {
                    flat(0xB87A60)
                } else {
                    px(base, G::Fine)
                }
            }
            Some(3) => {
                if (2..=4).contains(&j) && (2..=5).contains(&i) {
                    flat(if (3..=4).contains(&j) && (3..=4).contains(&i) { 0xFFC43C } else { 0xFFFFFF })
                } else if j >= 6 && (3..=4).contains(&i) {
                    flat(0xE0485A)
                } else if j == 0 || j == 7 {
                    flat(0x2C2630)
                } else {
                    c
                }
            }
            Some(4) => {
                if j == 2 && side {
                    flat(if matches!(i, 2 | 5) { 0x101010 } else { 0xF4CC5C })
                } else if j >= 5 && (1..=6).contains(&i) {
                    flat(if j == 5 && matches!(i, 1 | 6) {
                        0xFAEECC
                    } else if j == 6 {
                        0xF4CC5C
                    } else {
                        0x286048
                    })
                } else {
                    c
                }
            }
            _ => {
                if j == 2 && side {
                    flat(if matches!(i, 2 | 5) { 0xFFC850 } else { 0x3A2018 })
                } else if (4..=6).contains(&j) && (2..=5).contains(&i) {
                    flat(if j == 5 && matches!(i, 3 | 4) { 0x6A3030 } else { 0xECA09C })
                } else if (5..=6).contains(&j) && matches!(i, 1 | 6) {
                    flat(0xF6EED6)
                } else {
                    c
                }
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les blocs pleins n'ont pas de trou, gardent la meme couleur moyenne d'une resolution a l'autre, et ceux qui ne
    /// sont pas encadres se raccordent (la meme regle que `pierres::tests::pierres_sans_raccord`). Les dessins a jours
    /// gardent leurs jours a toutes les resolutions.
    #[test]
    fn objets_sans_raccord() {
        let lum = |c: u32| luma(c) as f64;
        let mut bad = Vec::new();
        for tile in tiles() {
            let (name, make) = (&tile.name, &tile.make);
            let a16 = make(16);
            let opaque = |a: &Art| a.px.iter().filter(|p| **p >> 24 != 0).count() as f64 / a.px.len() as f64;
            let base = a16.px.iter().filter(|p| **p >> 24 != 0).map(|c| lum(*c)).sum::<f64>() / a16.px.iter().filter(|p| **p >> 24 != 0).count().max(1) as f64;
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                if a.res != res {
                    bad.push(format!("{name} : resolution {} au lieu de {res}", a.res));
                    continue;
                }
                if tile.kind == Kind::Cut {
                    let (o, o16) = (opaque(&a), opaque(&a16));
                    if (o - o16).abs() >= 0.12 {
                        bad.push(format!("{name} en {res} : {o:.2} de plein contre {o16:.2} en 16"));
                    }
                    continue;
                }
                if a.px.iter().any(|p| *p == 0) {
                    bad.push(format!("{name} en {res} : un trou"));
                    continue;
                }
                let mean = a.px.iter().map(|c| lum(*c)).sum::<f64>() / (res * res) as f64;
                if (mean - base).abs() >= 10.0 {
                    bad.push(format!("{name} en {res} : {mean:.1} contre {base:.1} en 16"));
                }
                if tile.kind == Kind::Framed {
                    continue;
                }
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let inner = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).fold(0.0, f64::max);
                let inner_r = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).fold(0.0, f64::max);
                if seam > inner * 1.2 + 40.0 || rows > inner_r * 1.2 + 40.0 {
                    bad.push(format!("{name} en {res} : raccord {seam:.0} / {rows:.0} contre {inner:.0} / {inner_r:.0}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Chaque tuile n'est dessinee qu'une fois.
    #[test]
    fn une_tuile_un_dessin() {
        let mut seen = std::collections::HashSet::new();
        for tile in tiles() {
            assert!(seen.insert(tile.id), "tuile {} ({}) dessinee deux fois", tile.id, tile.name);
        }
    }

    /// Une planche pour juger les dessins : par ligne, un bloc ; en colonnes, le dessin en 16, 32, 64 et 128 (chacun
    /// agrandi a 128), puis neuf tuiles de 32 (les raccords).
    /// ART=/chemin/planche.png ART_FILTRE=tatara,kajiba cargo test -p client --lib objets_planche -- --ignored
    #[test]
    #[ignore]
    fn objets_planche() {
        let Ok(path) = std::env::var("ART") else { return };
        let only = std::env::var("ART_FILTRE").unwrap_or_default();
        let rows: Vec<Tile> = tiles().into_iter().filter(|t| only.is_empty() || only.split(',').any(|o| t.name.starts_with(o))).collect();
        let cell = 128usize;
        let cols = 5;
        let (w, h) = (cols * (cell + 6), rows.len().max(1) * (cell + 6));
        let mut out = vec![40u8; w * h * 4];
        for (row, tile) in rows.iter().enumerate() {
            let mut put = |cx: usize, x: usize, y: usize, c: u32| {
                let o = ((row * (cell + 6) + y) * w + cx * (cell + 6) + x) * 4;
                // Les jours : un damier, pour les voir.
                let bg = if (x / 8 + y / 8) % 2 == 0 { 70u8 } else { 90 };
                if c >> 24 > 0 {
                    out[o..o + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
                } else {
                    out[o..o + 4].copy_from_slice(&[bg, bg, bg, 255]);
                }
            };
            for (col, res) in [16, 32, 64, 128].iter().enumerate() {
                let a = (tile.make)(*res);
                let k = cell / res;
                for y in 0..cell {
                    for x in 0..cell {
                        put(col, x, y, a.px[(y / k) * res + x / k]);
                    }
                }
            }
            let a = (tile.make)(32);
            for y in 0..cell {
                for x in 0..cell {
                    let (sx, sy) = ((x * 96 / cell) % 32, (y * 96 / cell) % 32);
                    put(4, x, y, a.px[sy * 32 + sx]);
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }

    /// Outil : la clarte moyenne de chaque tuile de ce fichier dans l'atlas tel qu'il est peint, et celle de son
    /// dessin (pour comparer a l'ancien atlas). OBJETS_CLARTE=1 cargo test -p client --lib objets_clarte -- --ignored --nocapture
    #[test]
    #[ignore]
    fn objets_clarte() {
        let img = crate::atlas::build();
        let (at, tl) = (crate::atlas::AT, crate::atlas::TILE);
        for tile in tiles() {
            let t = tile.id as usize;
            let (page, k) = (t / 1024, t % 1024);
            let (ox, oy) = ((k % 32) * tl, (k / 32) * tl);
            let (mut s, mut n) = (0.0f64, 0.0f64);
            for y in 0..tl {
                for x in 0..tl {
                    let i = ((page * at + oy + y) * at + ox + x) * 4;
                    if img.0[i + 3] > 0 {
                        s += img.0[i] as f64 * 0.299 + img.0[i + 1] as f64 * 0.587 + img.0[i + 2] as f64 * 0.114;
                        n += 1.0;
                    }
                }
            }
            let a = (tile.make)(32);
            let mine: Vec<f64> = a.px.iter().filter(|p| **p >> 24 != 0).map(|p| luma(*p) as f64).collect();
            let m = mine.iter().sum::<f64>() / mine.len().max(1) as f64;
            println!("{} {} : atlas {:.1} dessin {:.1}", tile.id, tile.name, s / n.max(1.0), m);
        }
    }
}

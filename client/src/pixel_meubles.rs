//! Les meubles, les portes et les trappes, les ferrures, et les objets teints (futons, jubako, bougies), au pixel
//! pres : les memes regles que `pixel_art` (une petite gamme par matiere, des amas plutot que des pixels isoles, la
//! lumiere en haut a gauche, le fil du bois en long, des aretes nettes sur le metal).
//!
//! La plupart de ces blocs ont un dessin de 16 qui porte leur composition (cadres, panneaux, fenetres, rivets) et
//! que leurs modeles lisent par endroits : chaque case garde sa place a toutes les resolutions. En 16, le dessin
//! tel quel, ses faces veinees ; au-dela, les aretes s'amincissent (une demi-case du cote du bord), les rivets
//! s'arrondissent, les baguettes prennent leur modele (claires du cote de la lumiere, sombres de l'autre) et les
//! faces leur grain, de plus en plus fin.
#![allow(clippy::too_many_arguments)]
use super::art::*;
use super::natif::Art;
use super::{color, tone, Pal};

// ---------------------------------------------------------------- outils

fn mix(a: u32, b: u32, k: f32) -> u32 {
    let ch = |s: u32| {
        let (x, y) = (((a >> s) & 0xFF) as f32, ((b >> s) & 0xFF) as f32);
        ((x + (y - x) * k).round().clamp(0.0, 255.0) as u32) << s
    };
    ch(16) | ch(8) | ch(0)
}

/// La couleur `ch` d'une palette, sans son opacite.
fn rgb(pal: &Pal, ch: char) -> u32 {
    color(pal, ch) & 0xFF_FFFF
}

/// La taille d'une case du dessin de 16, en pixels.
fn unit(res: usize) -> usize {
    (res / 16).max(1)
}

/// Le grain d'une matiere.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Grain {
    /// Aucun : un aplat.
    Plain,
    /// Le fil du bois couche (les lames d'un tiroir, une traverse).
    Across,
    /// Le fil du bois debout (un montant, une lame de porte).
    Upright,
    /// Des taches douces (le metal, la cire, la laque).
    Blotch,
    /// Des fibres rares (le papier washi).
    Fiber,
    /// Un tissu : de petites bosses serrees.
    Cloth,
    /// Le metal brosse : de longs traits couches.
    Brushed,
}

/// Une matiere : ses tons, du plus sombre au plus clair, son grain, sa brillance.
#[derive(Clone)]
pub struct Mat {
    pub tones: Vec<u32>,
    pub grain: Grain,
    pub shine: f32,
    pub seed: u32,
}

pub fn mat(tones: &[u32], grain: Grain, shine: f32, seed: u32) -> Mat {
    Mat { tones: tones.iter().map(|c| c & 0xFF_FFFF).collect(), grain, shine, seed }
}

/// Ce que fait un caractere du dessin de 16.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// Une face : son ton, et le grain de sa matiere.
    Fill,
    /// Un aplat : son ton, sans grain (un joint, un trou sombre, un trait d'encre).
    Flat,
    /// Une arete (le trait clair ou sombre le long d'un cadre) : au-dela de 16, la moitie de sa case tournee vers
    /// une face de la meme matiere prend le ton de cette face.
    Edge,
    /// Une piece en relief (baguette, barreau, maillon) : sa face et son grain ; au-dela de 16, son bord eclaire
    /// en haut et a gauche, ombre en bas et a droite, la ou elle touche le vide ou une autre matiere.
    Bevel,
    /// Un rivet, un bouton, un clou : un dome eclaire en haut a gauche.
    Stud,
    /// Une lueur : plus claire en son coeur.
    Glow,
}

/// Un caractere du dessin : sa matiere, son ton dans la gamme de la matiere, son role.
#[derive(Clone, Copy, Debug)]
pub struct Pen {
    pub ch: char,
    pub mat: usize,
    pub lvl: u8,
    pub role: Role,
}

pub fn pen(ch: char, mat: usize, lvl: u8, role: Role) -> Pen {
    Pen { ch, mat, lvl, role }
}

/// Le grain d'une matiere sur toute la tuile : -1, 0 ou +1 ton par pixel, en amas (la tuile se repete).
fn grain_field(m: &Mat, res: usize) -> Vec<i8> {
    let n = res * res;
    let (shares, field): (&[f32], Vec<f32>) = match m.grain {
        Grain::Plain => return vec![0; n],
        Grain::Across | Grain::Upright => {
            let mut f = vec![0.0; n];
            let lines = (res as i32 / 2).max(8);
            grid(res, |i, u, v| {
                let (a, b) = if m.grain == Grain::Across { (u, v) } else { (v, u) };
                // Des veines longues, un peu ondulees, puis le fil fin.
                f[i] = 0.55 * noise2(a, b, 2, 16, m.seed) + 0.45 * noise2(a, b, 4, lines, m.seed + 40);
            });
            (&[0.18, 0.64, 0.18], f)
        }
        Grain::Blotch => {
            let mut f = vec![0.0; n];
            // De grandes taches douces, le grain fin a peine marque : les memes amas a toute resolution.
            grid(res, |i, u, v| f[i] = 0.85 * fbm(u, v, 3, 2, m.seed) + 0.15 * noise(u, v, 12, m.seed + 7));
            (&[0.12, 0.76, 0.12], f)
        }
        Grain::Fiber => {
            let mut f = vec![0.0; n];
            // Des fibres couchees, rares, de la meme taille a toute resolution.
            grid(res, |i, u, v| f[i] = 0.75 * noise2(u, v, 3, 12, m.seed) + 0.25 * noise2(u, v, 6, 24, m.seed + 3));
            (&[0.05, 0.88, 0.07], f)
        }
        Grain::Brushed => {
            // Le metal brosse : de longs traits couches, a peine plus clairs ou plus sombres.
            let mut f = vec![0.0; n];
            grid(res, |i, u, v| f[i] = 0.6 * noise2(u, v, 2, 8, m.seed) + 0.4 * noise2(u, v, 3, 16, m.seed + 3));
            (&[0.12, 0.76, 0.12], f)
        }
        Grain::Cloth => {
            let mut f = vec![0.0; n];
            // De petites bosses de la meme taille a toute resolution (un tissu serre), sur de grandes ondes.
            grid(res, |i, u, v| f[i] = 0.4 * fbm(u, v, 3, 2, m.seed) + 0.6 * noise(u, v, 12, m.seed + 5));
            (&[0.14, 0.7, 0.16], f)
        }
    };
    let mut d = Draft::new(res);
    d.rank(&field, shares, 0);
    d.clean(2);
    d.idx.iter().map(|k| *k as i8 - 1).collect()
}

/// Un dessin de 16 (ou de 32) pose sur la tuile.
pub struct Plan {
    rows: Vec<Vec<char>>,
    /// La tuile se repete : ce qui sort d'un bord rentre par l'autre.
    wrap: bool,
}

impl Plan {
    pub fn new<S: AsRef<str>>(map: &[S], wrap: bool) -> Plan {
        let rows: Vec<Vec<char>> = map.iter().map(|l| l.as_ref().chars().collect()).collect();
        assert!(rows.iter().all(|r| r.len() == rows.len()), "dessin de travers : {:?}", rows.iter().map(|r| r.len()).collect::<Vec<_>>());
        Plan { rows, wrap }
    }

    fn n(&self) -> i32 {
        self.rows.len() as i32
    }

    /// Le caractere de la case (`x`, `y`), `.` hors du dessin.
    pub fn at(&self, x: i32, y: i32) -> char {
        let n = self.n();
        if self.wrap {
            self.rows[y.rem_euclid(n) as usize][x.rem_euclid(n) as usize]
        } else if x < 0 || y < 0 || x >= n || y >= n {
            '.'
        } else {
            self.rows[y as usize][x as usize]
        }
    }

    /// La boite (en cases) de l'amas de `ch` qui contient la case (`x`, `y`), sans aller a plus de 3 cases.
    fn blob(&self, x: i32, y: i32) -> (f32, f32, f32, f32) {
        let ch = self.at(x, y);
        let mut seen = vec![(x, y)];
        let mut k = 0;
        while k < seen.len() {
            let (cx, cy) = seen[k];
            k += 1;
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if (nx - x).abs() <= 3 && (ny - y).abs() <= 3 && self.at(nx, ny) == ch && !seen.contains(&(nx, ny)) {
                    seen.push((nx, ny));
                }
            }
        }
        let x0 = seen.iter().map(|p| p.0).min().unwrap() as f32;
        let x1 = seen.iter().map(|p| p.0).max().unwrap() as f32 + 1.0;
        let y0 = seen.iter().map(|p| p.1).min().unwrap() as f32;
        let y1 = seen.iter().map(|p| p.1).max().unwrap() as f32 + 1.0;
        (x0, y0, x1, y1)
    }
}

/// Le dessin d'un plan a la resolution `res` : chaque caractere suivant sa plume (`.` et les caracteres sans plume
/// restent vides).
pub fn paint(plan: &Plan, mats: &[Mat], pens: &[Pen], res: usize) -> Art {
    let n = plan.n() as usize;
    let u = (res / n).max(1);
    let half = u / 2;
    let e = (u / 4).max(1);
    let pen_of = |c: char| pens.iter().find(|p| p.ch == c);
    let grains: Vec<Vec<i8>> = mats.iter().map(|m| grain_field(m, res)).collect();
    let mut out = Art::blank(res);
    // Le rang de chaque pixel dans la gamme de sa matiere (pour le menage des pixels isoles).
    let mut lvl = vec![-1i32; res * res];
    for y in 0..res {
        for x in 0..res {
            let i = y * res + x;
            // En 16 un dessin de 32 se lit une case sur deux.
            let (cx, cy, bx, by) = if res < n { ((x * n / res) as i32, (y * n / res) as i32, 0, 0) } else { ((x / u) as i32, (y / u) as i32, x % u, y % u) };
            let Some(mut p) = pen_of(plan.at(cx, cy)) else { continue };
            let g = grains[p.mat][i] as i32;
            let base = p.lvl as i32;
            let other = |dx: i32, dy: i32| pen_of(plan.at(cx + dx, cy + dy));
            let k = match p.role {
                Role::Flat => base,
                Role::Fill => base + g,
                Role::Edge => {
                    let mut k = base;
                    if u >= 2 {
                        let face = |o: Option<&Pen>| o.is_some_and(|o| o.role == Role::Fill || (o.mat == p.mat && o.role == Role::Bevel));
                        // Entre deux faces, le trait garde sa moitie du bas (ou de droite) : l'ombre de la piece du haut.
                        let (up, left) = (face(other(0, -1)), face(other(-1, 0)));
                        for (dx, dy, inside) in [(0, -1, by < half), (0, 1, by >= u - half && !up), (-1, 0, bx < half), (1, 0, bx >= u - half && !left)] {
                            if let Some(o) = other(dx, dy) {
                                if inside && face(Some(o)) {
                                    // La moitie tournee vers la face prend la matiere et le ton de la face.
                                    p = o;
                                    k = o.lvl as i32 + grains[o.mat][i] as i32;
                                    break;
                                }
                            }
                        }
                    }
                    k
                }
                Role::Bevel => {
                    let mut k = base + g;
                    if u >= 2 {
                        let apart = |dx: i32, dy: i32| other(dx, dy).is_none_or(|o| o.mat != p.mat || o.role == Role::Flat);
                        let lit = (by < e && apart(0, -1)) || (bx < e && apart(-1, 0));
                        let dim = (by >= u - e && apart(0, 1)) || (bx >= u - e && apart(1, 0));
                        if lit && !dim {
                            k = base + 1;
                        } else if dim && !lit {
                            k = base - 1;
                        }
                    }
                    k
                }
                Role::Stud | Role::Glow => {
                    if res <= n {
                        base
                    } else {
                        let (x0, y0, x1, y1) = plan.blob(cx, cy);
                        let (fx, fy) = ((x as f32 + 0.5) / u as f32, (y as f32 + 0.5) / u as f32);
                        // La position dans l'amas, de -1 a 1.
                        let (sx, sy) = ((fx - x0) / (x1 - x0) * 2.0 - 1.0, (fy - y0) / (y1 - y0) * 2.0 - 1.0);
                        if p.role == Role::Stud {
                            let r = sx.hypot(sy);
                            if sx + sy < -0.5 && r < 1.2 {
                                base + 1
                            } else if sx + sy > 0.7 || r > 1.25 {
                                base - 1
                            } else {
                                base
                            }
                        } else if sx.abs().max(sy.abs()) < 0.45 {
                            base + 1
                        } else {
                            base
                        }
                    }
                }
            };
            let m = &mats[p.mat];
            let k = k.clamp(0, m.tones.len() as i32 - 1);
            lvl[i] = k + 16 * p.mat as i32;
            out.px[i] = 0xFF00_0000 | m.tones[k as usize];
            out.h[i] = ((0.2 + 0.65 * k as f32 / (m.tones.len() - 1).max(1) as f32) * 255.0) as u8;
            out.shine[i] = (m.shine * 255.0) as u8;
        }
    }
    // Le menage : un pixel de grain sans voisin du meme ton reprend le ton de sa plume.
    {
        let before = lvl.clone();
        let wrap = plan.wrap;
        for y in 0..res as i32 {
            for x in 0..res as i32 {
                let i = (y as usize) * res + x as usize;
                if before[i] < 0 {
                    continue;
                }
                let (cx, cy) = if res < n { (x * n as i32 / res as i32, y * n as i32 / res as i32) } else { (x / u as i32, y / u as i32) };
                let Some(p) = pen_of(plan.at(cx, cy)) else { continue };
                if !matches!(p.role, Role::Fill | Role::Bevel | Role::Edge) || before[i] == p.lvl as i32 + 16 * p.mat as i32 {
                    continue;
                }
                let r = res as i32;
                let same = |dx: i32, dy: i32| {
                    let (nx, ny) = (x + dx, y + dy);
                    let (nx, ny) = if wrap { (nx.rem_euclid(r), ny.rem_euclid(r)) } else { (nx, ny) };
                    nx >= 0 && ny >= 0 && nx < r && ny < r && before[(ny * r + nx) as usize] == before[i]
                };
                let sides = same(1, 0) || same(-1, 0) || same(0, 1) || same(0, -1);
                let corners = res <= 16 && (same(1, 1) || same(-1, 1) || same(1, -1) || same(-1, -1));
                if !sides && !corners {
                    let m = &mats[p.mat];
                    let k = p.lvl as usize;
                    out.px[i] = 0xFF00_0000 | m.tones[k.min(m.tones.len() - 1)];
                }
            }
        }
    }
    out
}

/// Le plus court : un plan, ses matieres et ses plumes.
pub fn draw<S: AsRef<str>>(map: &[S], wrap: bool, mats: &[Mat], pens: &[Pen], res: usize) -> Art {
    paint(&Plan::new(map, wrap), mats, pens, res)
}

/// Le rang d'une couleur dans une gamme (la plus proche).
fn rank_of(tones: &[u32], c: u32) -> u8 {
    let c = c & 0xFF_FFFF;
    let d = |a: u32| {
        let ch = |s: u32| ((a >> s) & 0xFF) as i32 - ((c >> s) & 0xFF) as i32;
        ch(16).pow(2) + ch(8).pow(2) + ch(0).pow(2)
    };
    (0..tones.len()).min_by_key(|k| d(tones[*k])).unwrap() as u8
}

/// La gamme d'un bois d'apres la palette de ses planches (`a` < `d` < `b` < `c`) : l'ombre du joint, puis les
/// quatre tons des planches, completes d'un entre-deux.
fn wood_tones(pal: &Pal) -> Vec<u32> {
    let (a, b, c, d) = (rgb(pal, 'a'), rgb(pal, 'b'), rgb(pal, 'c'), rgb(pal, 'd'));
    vec![a, d, mix(d, b, 0.5), b, c, mix(c, 0xFFF6DC, 0.25)]
}

// ---------------------------------------------------------------- portes et trappes de bois

/// Le fusuma (la porte de bois et de papier peint) : moitie haute ou basse, d'apres la palette de la porte (`w` le
/// cadre, `p` le papier, `q` la brume, `k` l'encre des montagnes, `r` le soleil, `h` la plinthe et le hikite).
pub fn fusuma(pal: &[(char, u32)], top: bool, res: usize, seed: u32) -> Art {
    let (w, p, q, k, r, h) = (rgb(pal, 'w'), rgb(pal, 'p'), rgb(pal, 'q'), rgb(pal, 'k'), rgb(pal, 'r'), rgb(pal, 'h'));
    let mats = [
        // 0 le cadre : un bois sombre, fil debout.
        mat(&[mix(h, w, 0.5), w, mix(w, p, 0.18), mix(w, p, 0.3)], Grain::Upright, 0.1, seed),
        // 1 le papier : washi, quelques fibres.
        mat(&[q, mix(q, p, 0.55), p, mix(p, 0xFFFFFF, 0.35)], Grain::Fiber, 0.0, seed + 1),
        // 2 l'encre : lavis gris, plus pale au sommet des montagnes.
        mat(&[tone(k, 0.72), k, mix(k, p, 0.28), mix(k, p, 0.45)], Grain::Plain, 0.0, seed + 2),
        // 3 le soleil rouge.
        mat(&[tone(r, 0.8), r, tone(r, 1.22)], Grain::Plain, 0.0, seed + 3),
        // 4 la plinthe et le hikite.
        mat(&[tone(h, 0.8), h, mix(h, w, 0.6)], Grain::Plain, 0.2, seed + 4),
    ];
    let pens = [pen('w', 0, 1, Role::Bevel), pen('p', 1, 2, Role::Fill), pen('q', 1, 1, Role::Fill), pen('k', 2, 1, Role::Bevel), pen('r', 3, 1, Role::Bevel), pen('h', 4, 1, Role::Bevel)];
    draw(if top { &super::FUSUMA_TOP } else { &super::FUSUMA }, true, &mats, &pens, res)
}

/// L'age-buta (la trappe de plancher) dans les planches d'une essence : trois lames debout, deux traverses, le
/// trou ou passe le doigt.
pub fn agebuta(pal: &Pal, res: usize, seed: u32) -> Art {
    let t = wood_tones(pal);
    let mats = [mat(&t, Grain::Upright, 0.0, seed), mat(&t, Grain::Across, 0.0, seed + 5)];
    let r = |ch: char| rank_of(&t, rgb(pal, ch));
    let pens = [pen('a', 0, 0, Role::Flat), pen('b', 0, r('b'), Role::Fill), pen('c', 0, r('c'), Role::Edge), pen('d', 0, r('d'), Role::Edge)];
    // Les traverses (lignes 3-4 et 11-12) ont le fil couche.
    let mut map: Vec<String> = super::AGEBUTA.iter().map(|s| s.to_string()).collect();
    for row in [3usize, 4, 11, 12] {
        map[row] = map[row].chars().map(|c| match c {
            'c' => 'C',
            'd' => 'D',
            o => o,
        }).collect();
    }
    let pens2 = [pens[0], pens[1], pens[2], pens[3], pen('C', 1, r('c'), Role::Fill), pen('D', 1, r('d'), Role::Fill)];
    draw(&map, true, &mats, &pens2, res)
}

// ---------------------------------------------------------------- portes, trappes et ferrures de metal

/// La gamme d'un metal d'apres sa palette (`a` le contour, `d` l'ombre, `b` la face, `c` le reflet) : un ton de
/// plus au-dessus du reflet.
fn metal_tones(a: u32, b: u32, c: u32, d: u32) -> Vec<u32> {
    vec![a, mix(a, d, 0.5), d, mix(d, b, 0.72), b, mix(b, c, 0.4), c, mix(c, 0xFFFFFF, 0.4)]
}

/// Une tole d'apres son dessin (portes et trappes de kura, d'akagane) : `a` le contour, `b` la face (un metal a
/// peine marbre), `c` l'arete claire, `d` l'arete sombre, `s` les rivets, `.` les jours.
pub fn sheet<S: AsRef<str>>(map: &[S], a: u32, b: u32, c: u32, d: u32, s: u32, res: usize, seed: u32) -> Art {
    let t = metal_tones(a, b, c, d);
    let rivet = [tone(s, 0.78), s, mix(s, c, 0.55)];
    let mats = [mat(&t, Grain::Brushed, 0.45, seed), mat(&rivet, Grain::Plain, 0.7, seed + 1)];
    let pens = [pen('a', 0, 0, Role::Flat), pen('b', 0, 4, Role::Fill), pen('c', 0, 6, Role::Edge), pen('d', 0, 2, Role::Edge), pen('s', 1, 1, Role::Stud)];
    draw(map, true, &mats, &pens, res)
}

/// Le koshi, les kusari et la grille : des pieces de metal ajourees (`c` le cote clair, `d` le cote sombre, `b` la
/// face, `a` le contour).
pub fn ironwork<S: AsRef<str>>(map: &[S], wrap: bool, a: u32, b: u32, c: u32, d: u32, res: usize, seed: u32) -> Art {
    let t = metal_tones(a, b, c, d);
    let mats = [mat(&t, Grain::Plain, 0.5, seed)];
    let pens = [pen('a', 0, 0, Role::Bevel), pen('b', 0, 4, Role::Bevel), pen('c', 0, 6, Role::Bevel), pen('d', 0, 2, Role::Bevel)];
    draw(map, wrap, &mats, &pens, res)
}

/// Le tsuri-doro : son metal (`a`, `b`, `c`, `d`), sa lueur `l` et sa flamme `f`.
pub fn tsuridoro(a: u32, b: u32, c: u32, d: u32, glow: u32, flame: u32, res: usize, seed: u32) -> Art {
    let t = metal_tones(a, b, c, d);
    let mats = [mat(&t, Grain::Plain, 0.5, seed), mat(&[tone(glow, 0.8), glow, mix(glow, flame, 0.5), flame], Grain::Plain, 0.0, seed + 1)];
    let pens = [pen('a', 0, 0, Role::Bevel), pen('b', 0, 4, Role::Bevel), pen('c', 0, 6, Role::Bevel), pen('d', 0, 2, Role::Bevel), pen('l', 1, 1, Role::Flat), pen('f', 1, 2, Role::Glow)];
    draw(&super::TSURIDORO, false, &mats, &pens, res)
}

// ---------------------------------------------------------------- meubles de bois

/// Des planches (le dessin des planches deja refait) et, par-dessus, un dessin sur fond transparent.
fn boards_with<S: AsRef<str>>(pal: &Pal, seed: u32, over: Option<(&[S], &[Mat], &[Pen])>, res: usize) -> Art {
    let base = planks(pal, "abcd", res, seed);
    match over {
        Some((map, mats, pens)) => base.over(&draw(map, false, mats, pens, res)),
        None => base,
    }
}

/// Le dessus de l'etabli : un cadre de hinoki, neuf petits panneaux au fil couche.
pub fn bench_top(res: usize) -> Art {
    let pal = super::HINOKI_PAL;
    let t = wood_tones(pal);
    let r = |ch: char| rank_of(&t, rgb(pal, ch));
    let mats = [mat(&t, Grain::Across, 0.0, 94)];
    let pens = [pen('a', 0, 0, Role::Flat), pen('b', 0, r('b'), Role::Fill), pen('c', 0, r('c'), Role::Edge), pen('d', 0, r('d'), Role::Edge)];
    draw(&super::BENCH_TOP, true, &mats, &pens, res)
}

/// Les outils pendus au flanc de l'etabli (la scie, le maillet).
fn tools_mats() -> (Vec<Mat>, Vec<Pen>) {
    let p = super::TOOLS_PAL;
    let (s, h, t) = (rgb(p, 's'), rgb(p, 'h'), rgb(p, 't'));
    let mats = vec![mat(&[tone(h, 0.8), h, s, mix(s, 0xFFFFFF, 0.5)], Grain::Plain, 0.6, 1), mat(&[tone(t, 0.7), t, tone(t, 1.5)], Grain::Plain, 0.0, 2)];
    let pens = vec![pen('s', 0, 2, Role::Bevel), pen('h', 0, 1, Role::Bevel), pen('t', 1, 1, Role::Bevel)];
    (mats, pens)
}

/// Le flanc de l'etabli : des planches de cedre, une scie et un maillet pendus.
pub fn bench_side(res: usize) -> Art {
    let (mats, pens) = tools_mats();
    boards_with(super::CEDAR_PAL, 95, Some((&super::TOOLS[..], &mats[..], &pens[..])), res)
}

/// Le tansu (le coffre a tiroirs) d'apres son dessin : `a` les joints, `b` la face des tiroirs (fil couche), `c`
/// l'arete claire, `i` les ferrures, `s` la poignee et la serrure. `fit` : les ferrures et leur reflet.
pub fn tansu<S: AsRef<str>>(map: &[S], wood: (u32, u32, u32), fit: (u32, u32), pull: u32, res: usize, seed: u32) -> Art {
    let (a, b, c) = wood;
    let t = [a, mix(a, b, 0.55), b, mix(b, c, 0.5), c, mix(c, 0xFFF6DC, 0.2)];
    let iron = [tone(fit.0, 0.8), fit.0, mix(fit.0, fit.1, 0.5), fit.1];
    let ring = [tone(pull, 0.7), pull, mix(pull, 0xFFFFFF, 0.45)];
    let mats = [mat(&t, Grain::Across, 0.0, seed), mat(&iron, Grain::Plain, 0.5, seed + 1), mat(&ring, Grain::Plain, 0.8, seed + 2)];
    let pens = [pen('a', 0, 0, Role::Flat), pen('b', 0, 2, Role::Fill), pen('c', 0, 4, Role::Edge), pen('i', 1, 1, Role::Bevel), pen('s', 2, 1, Role::Stud)];
    draw(map, true, &mats, &pens, res)
}

/// Le shodana (la bibliotheque a cases) : sa facade, ses six cases vides ou pleines de livres (bit `k` pour la case
/// `k`), chacun son dos de couleur, eclaire a gauche, son filet d'or.
pub fn shodana(mask: u8, res: usize) -> Art {
    let books = super::shodana_books(mask);
    let front = &super::SHODANA_FRONT;
    let map: Vec<String> = (0..16).map(|y| front[y].chars().zip(books[y].chars()).map(|(f, b)| if b == '.' { f } else { b }).collect()).collect();
    let shelf = super::CEDAR_PAL;
    let (f, w, k) = (0x3E2A20u32, 0x86583Fu32, 0x1A120Cu32);
    let mut mats = vec![
        mat(&[tone(f, 0.8), f, mix(f, rgb(shelf, 'b'), 0.6), rgb(shelf, 'c')], Grain::Across, 0.0, 411),
        mat(&[k, mix(k, f, 0.5)], Grain::Plain, 0.0, 0),
        mat(&[tone(w, 0.85), w, tone(w, 1.25)], Grain::Across, 0.0, 412),
        mat(&[0xA87A20, 0xE8C860, 0xF8E8A0], Grain::Plain, 0.8, 0),
    ];
    let mut pens = vec![pen('f', 0, 1, Role::Bevel), pen('k', 1, 0, Role::Flat), pen('w', 2, 1, Role::Bevel), pen('a', 3, 1, Role::Flat)];
    for (j, (ch, c)) in [('r', 0x9A2A2A), ('b', 0x2A4A8A), ('g', 0x2E6A3A), ('y', 0xB88A2A), ('p', 0x6A2A7A), ('o', 0x8A5A2A)].into_iter().enumerate() {
        mats.push(mat(&[tone(c, 0.72), c, tone(c, 1.3)], Grain::Plain, 0.0, 0));
        pens.push(pen(ch, 4 + j, 1, Role::Bevel));
    }
    draw(&map, true, &mats, &pens, res)
}

/// Le dessus et les flancs du shodana (et le flanc du kendai) : des planches de cedre dans un cadre sombre.
pub fn rimmed(seed: u32, rim: u32, res: usize) -> Art {
    let mats = [mat(&[tone(rim, 0.8), rim, mix(rim, 0x86583F, 0.5)], Grain::Plain, 0.0, seed)];
    let pens = [pen('f', 0, 1, Role::Bevel)];
    boards_with(super::CEDAR_PAL, seed, Some((&super::SHODANA_RIM[..], &mats[..], &pens[..])), res)
}

/// La tablette du kendai : des planches de cedre cerclees de bois sombre.
pub fn kendai_top(res: usize) -> Art {
    let rim = 0x4A3020;
    let mats = [mat(&[tone(rim, 0.8), rim, mix(rim, 0x86583F, 0.5)], Grain::Plain, 0.0, 417)];
    let pens = [pen('d', 0, 1, Role::Bevel)];
    boards_with(super::CEDAR_PAL, 417, Some((&super::KENDAI_TOP[..], &mats[..], &pens[..])), res)
}

/// Le socle du kendai : des planches de cedre cerclees de deux bandes de bois sombre.
pub fn kendai_base(res: usize) -> Art {
    let mats = [mat(&[0x3A2418, 0x4A3020, 0x6A4A30, 0x84603E], Grain::Plain, 0.0, 420)];
    let pens = [pen('i', 0, 1, Role::Bevel), pen('I', 0, 2, Role::Stud)];
    boards_with(super::CEDAR_PAL, 420, Some((&super::BANDS[..], &mats[..], &pens[..])), res)
}

/// Le livre ouvert du kendai : deux pages de washi, leurs lignes d'encre, la couture, la couverture rouge.
pub fn kendai_book(res: usize) -> Art {
    let mats = [
        mat(&[0x7A2420, 0xA8322A, 0xC8503C], Grain::Plain, 0.0, 0),
        mat(&[0xD8CEBC, 0xE8E0D0, 0xF2EEE4, 0xFAF8F2], Grain::Fiber, 0.0, 57),
        mat(&[0x4A4444, 0x6A6060, 0x8A8282], Grain::Plain, 0.0, 0),
        mat(&[0xA89878, 0xC8B89A], Grain::Plain, 0.0, 0),
    ];
    let pens = [pen('c', 0, 1, Role::Bevel), pen('w', 1, 2, Role::Fill), pen('i', 2, 1, Role::Flat), pen('b', 3, 0, Role::Flat)];
    draw(&super::KENDAI_BOOK, true, &mats, &pens, res)
}

/// L'echelle de corde : deux cordes torsadees, quatre barreaux de bois noues.
pub fn rope_ladder(res: usize) -> Art {
    let p = super::LADDER_PAL;
    let (r, rr, w, ww) = (rgb(p, 'r'), rgb(p, 'R'), rgb(p, 'w'), rgb(p, 'W'));
    let mats = [mat(&[tone(rr, 0.8), rr, mix(rr, r, 0.5), r, tone(r, 1.2)], Grain::Plain, 0.0, 1), mat(&[tone(w, 0.8), w, mix(w, ww, 0.5), ww, tone(ww, 1.2)], Grain::Across, 0.0, 2)];
    let pens = [pen('r', 0, 3, Role::Bevel), pen('R', 0, 1, Role::Bevel), pen('w', 1, 1, Role::Bevel), pen('W', 1, 3, Role::Bevel)];
    draw(&super::ROPE_LADDER, false, &mats, &pens, res)
}

/// Des amas de vert-de-gris (`g`) sur les cases `on` d'un dessin : en 16, des paires ; au-dela, des taches un peu
/// plus grandes, eclairees en haut a gauche.
fn patina<S: AsRef<str>>(mut a: Art, map: &[S], on: &str, g: u32, cover: f32, seed: u32) -> Art {
    if cover <= 0.0 {
        return a;
    }
    let res = a.res;
    let plan = Plan::new(map, true);
    let u = unit(res);
    let mut field = vec![0.0f32; res * res];
    grid(res, |i, x, y| field[i] = 0.7 * noise(x, y, 6, seed) + 0.3 * noise(x, y, fine(res), seed + 1));
    let mut sorted = field.clone();
    sorted.sort_by(|p, q| q.total_cmp(p));
    let thr = sorted[((res * res) as f32 * cover) as usize];
    let tones = [tone(g, 0.82), g, tone(g, 1.18)];
    for y in 0..res {
        for x in 0..res {
            let i = y * res + x;
            if !on.contains(plan.at((x / u) as i32, (y / u) as i32)) || field[i] < thr {
                continue;
            }
            let up = y == 0 || field[i - res] < thr;
            let down = y + 1 == res || field[i + res] < thr;
            let k = if up && res > 16 { 2 } else if down && res > 16 { 0 } else { 1 };
            a.px[i] = 0xFF00_0000 | tones[k];
        }
    }
    a
}

/// Le tansu d'akagane d'une patine : le dessin du tansu dans le cuivre, ses ferrures plus sombres, et ses taches.
pub fn copper_tansu(age: usize, res: usize) -> Art {
    let [a, b, c, d, _, g] = super::COPPER_AGES[age];
    let art = tansu(&super::TANSU, (a, b, c), (d, c), c, res, 410 + age as u32);
    patina(art, &super::TANSU, "b", g, [0.0, 0.03, 0.08, 0.05][age], 410 + age as u32)
}

/// La bibliotheque : des planches de hinoki (les memes que le parquet), deux rayons de livres de hauteurs inegales,
/// chacun son dos de couleur et, pour certains, son filet d'or.
pub fn bookshelf(res: usize) -> Art {
    let mut rows = vec![vec!['.'; 16]; 16];
    let spines = ['r', 'b', 'w', 'g', 'p', 'o', 'n'];
    for shelf in 0..2usize {
        let r0 = 1 + 8 * shelf;
        for book in 0..7usize {
            let x0 = 1 + 2 * book;
            let tall = 4 + (book * 7 + shelf * 5 + 1) % 3;
            let top = r0 + 6 - tall;
            let ch = spines[(book * 5 + shelf * 3 + 3) % 7];
            for (y, row) in rows.iter_mut().enumerate().take(r0 + 6).skip(r0) {
                for c in &mut row[x0..x0 + 2] {
                    *c = if y < top { 'k' } else if y == top + 1 && (book + shelf) % 2 == 0 { 'a' } else { ch };
                }
            }
        }
    }
    let map: Vec<String> = rows.into_iter().map(|r| r.into_iter().collect()).collect();
    let mut mats = vec![mat(&[0x2A1E16, 0x3A2A1E], Grain::Plain, 0.0, 0), mat(&[0xB0901E, 0xE8C860, 0xF8E8A0], Grain::Plain, 0.7, 0)];
    let mut pens = vec![pen('k', 0, 0, Role::Flat), pen('a', 1, 1, Role::Flat)];
    let colors = [0xA02C2C, 0x345C96, 0xD6C496, 0x3E784C, 0x783C82, 0xC48C34, 0x5A463C];
    for (j, ch) in spines.iter().enumerate() {
        let c = colors[j];
        mats.push(mat(&[tone(c, 0.7), c, tone(c, 1.28)], Grain::Plain, 0.0, 0));
        pens.push(pen(*ch, 2 + j, 1, Role::Bevel));
    }
    planks(super::HINOKI_PAL, "abcd", res, 86).over(&draw(&map, false, &mats, &pens, res))
}

/// Une matiere seule sur toute la tuile (la cire, une etoffe unie).
fn plain_art(tones: &[u32], grain: Grain, lvl: u8, res: usize, seed: u32) -> Art {
    let map = vec!["x".repeat(16); 16];
    draw(&map, true, &[mat(tones, grain, 0.0, seed)], &[pen('x', 0, lvl, Role::Fill)], res)
}

/// La cire d'une bougie : unie, a peine coulee en long.
pub fn wax(base: u32, res: usize) -> Art {
    plain_art(&tints(base, &[0.86, 0.94, 1.0, 1.06, 1.12]), Grain::Blotch, 2, res, 760)
}

/// La couette kakebuton : un coton de la couleur, seme de losanges kasuri (`motif`), le meme dessin pour toutes.
pub fn kakebuton(base: u32, motif: u32, res: usize) -> Art {
    let mats = [mat(&tints(base, &[0.8, 0.9, 1.0, 1.1]), Grain::Cloth, 0.0, 741), mat(&[tone(motif, 0.88), motif, tone(motif, 1.12)], Grain::Plain, 0.0, 742)];
    let pens = [pen('i', 0, 2, Role::Fill), pen('w', 1, 1, Role::Bevel)];
    draw(&super::KAKEBUTON, true, &mats, &pens, res)
}

/// Le matelas shikibuton : un coton blanc, pique de loin en loin.
pub fn shikibuton(res: usize) -> Art {
    let w = 0xF2EEE4;
    let mats = [mat(&[tone(w, 0.86), tone(w, 0.93), w, tone(w, 1.3)], Grain::Cloth, 0.0, 743), mat(&[0xB8B0A0, 0xDAD4C6, 0xF2EEE4], Grain::Plain, 0.0, 0)];
    let pens = [pen('w', 0, 2, Role::Fill), pen('q', 1, 1, Role::Stud)];
    draw(&super::SHIKIBUTON, true, &mats, &pens, res)
}

/// L'oreiller makura : la toile ecrue, nouee de rouge.
pub fn makura(res: usize) -> Art {
    let (p, r) = (0xE9DDC0, 0xC8382A);
    let mats = [mat(&[tone(p, 0.86), tone(p, 0.93), p, tone(p, 1.2)], Grain::Cloth, 0.0, 744), mat(&[tone(r, 0.78), r, tone(r, 1.2)], Grain::Upright, 0.0, 745)];
    let pens = [pen('p', 0, 2, Role::Fill), pen('r', 1, 1, Role::Bevel)];
    draw(&super::MAKURA, true, &mats, &pens, res)
}

/// Le bout de l'oreiller : la toile rouge.
pub fn makura_end(res: usize) -> Art {
    plain_art(&tints(0xC8382A, &[0.82, 0.91, 1.0, 1.1]), Grain::Cloth, 2, res, 746)
}

/// Le futon indigo d'autrefois : la couette a petits motifs, l'oreiller blanc.
pub fn old_futon(res: usize) -> Art {
    let p = super::FUTON_PAL;
    let (w, q, i) = (rgb(p, 'w'), rgb(p, 'q'), rgb(p, 'i'));
    let mats = [mat(&tints(i, &[0.78, 0.9, 1.0, 1.14]), Grain::Cloth, 0.0, 747), mat(&[tone(q, 0.9), q, w, tone(w, 1.3)], Grain::Cloth, 0.0, 748)];
    let pens = [pen('i', 0, 2, Role::Fill), pen('w', 1, 2, Role::Bevel), pen('q', 1, 1, Role::Fill)];
    draw(&super::FUTON, true, &mats, &pens, res)
}

/// Une face de jubako : la laque de `base` dans un cadre plus sombre, son lustre en biais, ses coins d'or.
pub fn jubako(base: u32, res: usize) -> Art {
    let map: Vec<String> = (0..16)
        .map(|y: i32| {
            (0..16)
                .map(|x: i32| {
                    let (ex, ey) = (x.min(15 - x), y.min(15 - y));
                    let edge = ex.min(ey);
                    if ex < 3 && ey < 3 && edge < 2 {
                        'g'
                    } else if edge == 0 {
                        'a'
                    } else if edge == 1 {
                        'd'
                    } else if x - y == 2 {
                        'S'
                    } else if (x - y - 2).abs() <= 1 {
                        's'
                    } else if y >= 12 {
                        'e'
                    } else {
                        'b'
                    }
                })
                .collect()
        })
        .collect();
    let gold = 0xD8A838;
    let mats = [mat(&tints(base, &[0.62, 0.84, 0.92, 1.0, 1.18, 1.36]), Grain::Plain, 0.6, 431), mat(&[tone(gold, 0.7), gold, tone(gold, 1.3)], Grain::Plain, 0.8, 432)];
    let pens = [pen('a', 0, 0, Role::Flat), pen('d', 0, 1, Role::Edge), pen('b', 0, 3, Role::Fill), pen('e', 0, 2, Role::Fill), pen('s', 0, 4, Role::Fill), pen('S', 0, 5, Role::Edge), pen('g', 1, 1, Role::Bevel)];
    draw(&map, true, &mats, &pens, res)
}

/// La tokonoma : `back` le fond de soie tissee (ou, la hotaru-tokonoma, de nuit piquee de lueurs), sinon le cadre
/// de laque.
pub fn tokonoma(glow: bool, back: bool, res: usize) -> Art {
    let seed = 451 + glow as u32 * 7 + back as u32;
    let base = match (glow, back) {
        (false, true) => 0xC8A878,
        (true, true) => 0x1A2E48,
        (false, false) => 0x3A2418,
        (true, false) => 0x2A8A8A,
    };
    let a = if back { plain_art(&tints(base, if glow { &[0.94, 1.0, 1.06, 1.12] } else { &[0.86, 0.94, 1.0, 1.06] }), Grain::Cloth, 2, res, seed) } else { plain_art(&tints(base, &[0.8, 0.9, 1.0, 1.12, 1.24]), Grain::Upright, 2, res, seed) };
    if !glow {
        return a;
    }
    // Les lueurs des lucioles : des amas clairs, rares, plus vifs en leur coeur.
    let spark = if back { 0x9AF4E8 } else { 0x8AF0E0 };
    let mut a = a;
    let u = unit(res);
    for (k, (cx, cy)) in [(3, 2), (11, 5), (6, 9), (13, 12), (1, 13), (8, 14), (7, 1), (14, 8), (2, 7), (10, 11)].into_iter().enumerate() {
        if !back && k % 2 == 1 {
            continue;
        }
        // Deux cases cote a cote : en 16 une paire de pixels, au-dela une goutte au coeur plus clair.
        for y in 0..u {
            for x in 0..u * 2 {
                let (px, py) = ((cx * u + x) % res, (cy * u + y) % res);
                let (dx, dy) = ((x as f32 + 0.5) / u as f32 - 1.0, (y as f32 + 0.5) / u as f32 - 0.5);
                if res > 16 && dx.abs() + dy.abs() * 2.0 > 1.25 {
                    continue;
                }
                let core = res > 16 && dx.abs() + dy.abs() < 0.45;
                a.px[py * res + px] = 0xFF00_0000 | if core { mix(spark, 0xFFFFFF, 0.5) } else { spark };
            }
        }
    }
    a
}

/// L'ezu-dai, la table de cartographie, en sugi clair : `face` 0 le dessus (une carte de washi epinglee, ses terres,
/// sa riviere, un pinceau pose en travers), 1 le flanc (des rouleaux de cartes dans un casier), 2 la facade (deux
/// tiroirs a poignee de laiton).
pub fn ezudai(face: u8, res: usize) -> Art {
    const TOP: [&str; 16] = [
        "eeeeeeeeeeeeeeee",
        "ebbbbbbbbbbbbbbe",
        "ebmmmmmmmmmmmmbe",
        "ebmxggpprpppxmbe",
        "elmgggpprppgpmle",
        "ebmpgpprphpggmbe",
        "ebmpppprpphpgmbe",
        "ebmpppprppphpmbe",
        "elmppppprpppkmle",
        "ebmggppprpggpmbe",
        "ebmggpppprggpmbe",
        "ebmpppppprgppmbe",
        "elmxppppprppxmle",
        "ebmmmmmmmmmmmmbe",
        "ebbbbbbbbbbbbbbe",
        "eeeeeeeeeeeeeeee",
    ];
    const SIDE: [&str; 16] = [
        "eeeeeeeeeeeeeeee",
        "ekkoookbbkkoooke",
        "ekowwwobbkowwwoe",
        "ekowowobbkowowoe",
        "ekowwwobbkowwwoe",
        "ekkoookbbkkoooke",
        "ekkkkkkbbkkkkkke",
        "ebbbbbbbbbbbbbbe",
        "elllllllllllllle",
        "ekkoookbbkkoooke",
        "ekowwwobbkowwwoe",
        "ekowowobbkowowoe",
        "ekowwwobbkowwwoe",
        "ekkoookbbkkoooke",
        "ekkkkkkbbkkkkkke",
        "eeeeeeeeeeeeeeee",
    ];
    const FRONT: [&str; 16] = [
        "eeeeeeeeeeeeeeee",
        "ebddddddddddddbe",
        "ebddddddddddddbe",
        "ebdddddhhdddddbe",
        "eldddddhhdddddle",
        "ebddddddddddddbe",
        "ebddddddddddddbe",
        "ebkkkkkkkkkkkkbe",
        "elkkkkkkkkkkkkle",
        "ebddddddddddddbe",
        "ebddddddddddddbe",
        "ebdddddhhdddddbe",
        "eldddddhhdddddle",
        "ebddddddddddddbe",
        "ebddddddddddddbe",
        "eeeeeeeeeeeeeeee",
    ];
    let map: &[&str] = match face {
        0 => &TOP,
        1 => &SIDE,
        _ => &FRONT,
    };
    let wood = 0xB88A58;
    let mats = [
        mat(&[0x6E4A2A, 0x8A6238, tone(wood, 0.9), wood, tone(wood, 1.12)], Grain::Across, 0.0, 501),
        mat(&[0xA89070, 0xC8B48C, 0xEDE2C4, tone(0xEDE2C4, 1.2)], Grain::Fiber, 0.0, 502),
        mat(&[tone(0x8CB45C, 0.82), 0x8CB45C, tone(0x8CB45C, 1.15)], Grain::Plain, 0.0, 0),
        mat(&[tone(0x4A80C8, 0.8), 0x4A80C8, tone(0x4A80C8, 1.25)], Grain::Plain, 0.0, 0),
        mat(&[0x1C1820, 0x8A7030, 0xD8C070, 0xF0E0A0], Grain::Plain, 0.0, 0),
        mat(&[0x801E28, 0xB0303A, 0xE06060], Grain::Plain, 0.0, 0),
        mat(&[0x3A2416, 0x4A3220, 0x5A3A22], Grain::Plain, 0.0, 0),
        mat(&[0x8A6A30, 0xD8B048, 0xF8E090], Grain::Plain, 0.8, 0),
        mat(&[tone(0xA27448, 0.82), tone(0xA27448, 0.92), 0xA27448, tone(0xA27448, 1.12)], Grain::Across, 0.0, 503),
    ];
    let pens = [
        pen('e', 0, 0, Role::Flat),
        pen('l', 0, 1, Role::Flat),
        pen('b', 0, 3, Role::Fill),
        pen('m', 1, 1, Role::Flat),
        pen('p', 1, 2, Role::Fill),
        pen('o', 1, 0, Role::Flat),
        pen('w', 1, 2, Role::Bevel),
        pen('g', 2, 1, Role::Bevel),
        pen('r', 3, 1, Role::Flat),
        pen('h', 4, 2, Role::Flat),
        pen('k', if face == 0 { 4 } else { 6 }, if face == 0 { 0 } else { 1 }, Role::Flat),
        pen('x', 5, 1, Role::Stud),
        pen('d', 8, 2, Role::Fill),
    ];
    let a = draw(map, true, &mats, &pens, res);
    if face == 2 {
        // Les poignees de laiton.
        let brass = [pen('h', 7, 1, Role::Stud)];
        let only: Vec<String> = map.iter().map(|r| r.chars().map(|c| if c == 'h' { 'h' } else { '.' }).collect()).collect();
        return a.over(&draw(&only, false, &mats, &brass, res));
    }
    a
}

/// L'ashiba (l'echafaudage de bambou) : `k` 0 le plancher de lattes, 1 son chant (une tige couchee), 2 les
/// croisillons noues de corde, a jour.
pub fn ashiba(k: u8, res: usize) -> Art {
    let cane = |c: u32| [tone(c, 0.72), tone(c, 0.86), c, tone(c, 1.12), tone(c, 1.24)];
    let rope = 0xC8B080;
    let mats = [
        mat(&cane(0xC8C060), Grain::Across, 0.0, 711),
        mat(&cane(0xB4B050), Grain::Across, 0.0, 712),
        mat(&[tone(rope, 0.7), tone(rope, 0.85), rope, tone(rope, 1.18)], Grain::Plain, 0.0, 713),
        mat(&cane(0xBCB858), Grain::Across, 0.0, 714),
        mat(&cane(0xB8B455), Grain::Plain, 0.0, 715),
        // L'ombre entre deux lattes : en 16 elle prend toute une ligne, au-dela la moitie, plus sombre.
        mat(&[tone(0x7A8A3A, 0.72), tone(0x7A8A3A, 0.85), 0x7A8A3A], Grain::Plain, 0.0, 716),
    ];
    match k {
        0 => {
            let map: Vec<String> = (0..16)
                .map(|y: i32| {
                    let lath = y / 2;
                    (0..16)
                        .map(|x: i32| {
                            if x == 2 || x == 13 {
                                'r'
                            } else if y % 2 == 1 {
                                'e'
                            } else if (x * 2 + lath * 11).rem_euclid(16) < 2 {
                                'n'
                            } else if lath % 2 == 0 {
                                'a'
                            } else {
                                'b'
                            }
                        })
                        .collect()
                })
                .collect();
            let pens = [pen('a', 0, 2, Role::Fill), pen('b', 1, 2, Role::Fill), pen('e', 5, if res <= 16 { 2 } else { 0 }, Role::Edge), pen('n', 3, 1, Role::Flat), pen('r', 2, 1, Role::Bevel)];
            draw(&map, true, &mats, &pens, res)
        }
        1 => {
            let map: Vec<String> = (0..16)
                .map(|y: i32| {
                    (0..16)
                        .map(|x: i32| {
                            let band = y % 8;
                            let knot = if y < 8 { x % 6 == 0 } else { (x + 3) % 6 == 2 };
                            match band {
                                0 | 7 => 'd',
                                1 => 'L',
                                _ if knot => 'n',
                                6 => 'D',
                                _ => 'c',
                            }
                        })
                        .collect()
                })
                .collect();
            let pens = [pen('d', 5, 1, Role::Edge), pen('L', 3, 3, Role::Fill), pen('c', 3, 2, Role::Fill), pen('D', 3, 1, Role::Fill), pen('n', 5, 2, Role::Flat)];
            draw(&map, true, &mats, &pens, res)
        }
        _ => {
            let map: Vec<String> = (0..16)
                .map(|y: i32| {
                    (0..16)
                        .map(|x: i32| {
                            let (d1, d2) = (x - y, x + y - 15);
                            let knot = ((d1.abs() <= 1 && d2.abs() <= 1) && (6..=9).contains(&x)) || ((x < 2 || x > 13) && (y < 2 || y > 12));
                            if knot {
                                'r'
                            } else if (0..=1).contains(&d1) || (-1..=0).contains(&d2) {
                                'c'
                            } else if (13..=14).contains(&y) {
                                'h'
                            } else {
                                '.'
                            }
                        })
                        .collect()
                })
                .collect();
            let pens = [pen('r', 2, 2, Role::Bevel), pen('c', 4, 2, Role::Bevel), pen('h', 4, 1, Role::Bevel)];
            draw(&map, false, &mats, &pens, res)
        }
    }
}

/// L'akari (la lumiere qu'on pose) : une petite lanterne de papier qui luit, son anse et son pied laques.
pub fn akari(res: usize) -> Art {
    const MAP: [&str; 16] = [
        "................",
        "................",
        ".......kk.......",
        ".......kk.......",
        ".....kkkkkk.....",
        "....kyyyyyyk....",
        "...kywwwyyyyk...",
        "...krrrrrrrrk...",
        "...kywwwwyyyk...",
        "...kywwwyyyyk...",
        "...krrrrrrrrk...",
        "...kyyyyyyyyk...",
        "....kyyyyyyk....",
        ".....kkkkkk.....",
        ".....kkkkkk.....",
        "................",
    ];
    let mats = [mat(&[0x1E1C28, 0x2A2228, 0x4A3A44], Grain::Plain, 0.3, 0), mat(&[0xD89A30, 0xF0C050, 0xFFE27A, 0xFFF2B8], Grain::Plain, 0.0, 0)];
    let pens = [pen('k', 0, 1, Role::Bevel), pen('r', 1, 0, Role::Flat), pen('y', 1, 2, Role::Fill), pen('w', 1, 3, Role::Fill)];
    draw(&MAP, false, &mats, &pens, res)
}

/// La porte de la lune (le portail du Zenith) : la pleine lune et ses etoiles dans un cadre vert-de-gris.
pub fn moon_gate(res: usize) -> Art {
    let p = super::MOON_PAL;
    let (t, n, st, m, w) = (rgb(p, 't'), rgb(p, 'n'), rgb(p, 's'), rgb(p, 'm'), rgb(p, 'w'));
    let mats = [
        mat(&[tone(t, 0.7), tone(t, 0.85), t, tone(t, 1.25)], Grain::Plain, 0.3, 1),
        mat(&[tone(n, 0.85), n, tone(n, 1.12)], Grain::Blotch, 0.0, 2),
        mat(&[tone(m, 0.82), w, m, mix(m, 0xFFFFFF, 0.45)], Grain::Blotch, 0.2, 3),
        mat(&[tone(st, 0.8), st, 0xFFFFFF], Grain::Plain, 0.0, 4),
    ];
    let pens = [pen('t', 0, 2, Role::Bevel), pen('n', 1, 1, Role::Fill), pen('m', 2, 2, Role::Bevel), pen('w', 2, 1, Role::Flat), pen('s', 3, 1, Role::Glow)];
    draw(&super::MOON_GATE, true, &mats, &pens, res)
}

/// La porte celeste : une nuit etoilee, plus claire en son coeur, cerclee d'or.
pub fn gateway(res: usize) -> Art {
    const STARS: [(i32, i32, bool); 6] = [(3, 3, true), (10, 2, false), (12, 6, true), (2, 10, false), (6, 12, true), (11, 11, true)];
    let map: Vec<String> = (0..16)
        .map(|y: i32| {
            (0..16)
                .map(|x: i32| {
                    let edge = x.min(y).min(15 - x).min(15 - y);
                    let star = STARS.iter().any(|&(sx, sy, flat)| (x == sx && y == sy) || (flat && x == sx + 1 && y == sy) || (!flat && x == sx && y == sy + 1));
                    let (dx, dy) = (x as f32 - 7.5, y as f32 - 7.5);
                    if edge == 0 {
                        'g'
                    } else if edge == 1 {
                        'd'
                    } else if star {
                        's'
                    } else if dx * dx + dy * dy < 9.5 {
                        'c'
                    } else {
                        'n'
                    }
                })
                .collect()
        })
        .collect();
    let mats = [
        mat(&[0x7A5814, 0xA87A1E, 0xC8962A, 0xE8B93A, 0xFFE38A], Grain::Plain, 0.8, 87),
        mat(&[0x0C1024, 0x121830, 0x1E2848, 0x2E3A6A, 0x3A4A80], Grain::Blotch, 0.0, 88),
        mat(&[0xB8C0D0, 0xF2F4F8, 0xFFFFFF], Grain::Plain, 0.0, 89),
    ];
    let pens = [pen('g', 0, 3, Role::Bevel), pen('d', 0, 1, Role::Edge), pen('n', 1, 1, Role::Fill), pen('c', 1, 3, Role::Fill), pen('s', 2, 1, Role::Glow)];
    draw(&map, true, &mats, &pens, res)
}

#[cfg(test)]
mod tests {
    use super::super::*;
    use super::*;

    type Make = Box<dyn Fn(usize) -> Art>;

    fn lum(c: u32) -> f64 {
        ((c >> 16) & 0xFF) as f64 * 0.299 + ((c >> 8) & 0xFF) as f64 * 0.587 + (c & 0xFF) as f64 * 0.114
    }

    /// L'ancien dessin (pour la couleur moyenne) d'une tuile.
    fn drawn(wrap: bool, f: impl Fn(f32, f32) -> u32) -> Canvas {
        let mut px = vec![0u32; N * N];
        for y in 0..N {
            for x in 0..N {
                px[y * N + x] = f(x as f32 + 0.5, y as f32 + 0.5);
            }
        }
        Canvas { px, wrap, locked: Vec::new() }
    }

    fn old_ashiba(k: u8) -> Canvas {
        drawn(k != 2, move |x, y| {
            let (xi, yi) = (x as i32, y as i32);
            let grain = ((shared::util::hash(xi, yi, 3, 711) & 15) as f32 - 7.5) * 0.012;
            let cane = |c: u32, k: f32| tone(c, k + grain);
            match k {
                // Le plancher : des lattes de bambou de quatre pixels, leurs noeuds, deux liens de corde.
                0 => {
                    let lath = yi / 4;
                    let edge = yi % 4 == 3;
                    let knot = (xi + lath * 11) % 16 == 0;
                    if (xi == 5 || xi == 26) && yi % 4 != 3 {
                        cane(0x9A7A4A, 1.0)
                    } else if edge {
                        cane(0x7A8A3A, 0.8)
                    } else if knot {
                        cane(0x8A9A40, 0.85)
                    } else {
                        cane(if lath % 2 == 0 { 0xC8C060 } else { 0xB4B050 }, 1.0)
                    }
                }
                // Le chant du plancher : une tige couchee.
                1 => {
                    let band = yi % 16;
                    if band < 3 || band > 12 {
                        cane(0x7A8A3A, 0.85)
                    } else if (xi + yi / 16 * 7) % 12 == 0 {
                        cane(0x8A9A40, 0.85)
                    } else {
                        cane(0xBCB858, 1.0)
                    }
                }
                // Les croisillons : deux tiges en X, une traverse en bas, des noeuds de corde ; le reste a jour.
                _ => {
                    let d1 = (x - y).abs();
                    let d2 = (x + y - 31.0).abs();
                    let rope = (d1 < 3.0 && d2 < 3.0) || ((xi < 3 || xi > 28) && (yi > 26 || yi < 3));
                    if rope {
                        0xFFC8_B080
                    } else if d1 < 1.6 || d2 < 1.6 {
                        0xFF00_0000 | cane(0xB8B455, 1.0)
                    } else if yi >= 26 && yi <= 28 {
                        0xFF00_0000 | cane(0xA8A84A, 0.95)
                    } else {
                        0
                    }
                }
            }
        })
    }

    fn old_ezudai(face: u8) -> Canvas {
        drawn(true, move |x, y| {
            let n = N as f32;
            let (xi, yi) = (x as i32, y as i32);
            let grain = ((shared::util::hash(xi, yi / 3, face as i32, 501) & 15) as f32 - 7.5) * 0.025;
            let edge = x.min(y).min(n - 1.0 - x).min(n - 1.0 - y);
            let plank = (y / (n / 4.0)).fract() < 0.06;
            let mut c = tone(0xB88A58, 1.0 + grain);
            if plank {
                c = tone(0x8A6238, 1.0);
            }
            if edge < 1.5 {
                c = tone(0x6E4A2A, 1.0);
            }
            let (u, v) = (x / n, y / n);
            match face {
                0 => {
                    // La carte : un washi creme, ses terres vertes, une riviere bleue, des marques ; le cadre de bois.
                    if (0.14..0.86).contains(&u) && (0.14..0.86).contains(&v) {
                        let land = shared::util::hash(xi / 5, yi / 5, 0, 502) % 5;
                        c = if ((u - 0.5) * 3.0 + (v * 9.0).sin() * 0.25).abs() < 0.12 {
                            tone(0x4A80C8, 1.0 + grain)
                        } else if land < 2 {
                            tone(0x8CB45C, 1.0 + grain)
                        } else {
                            tone(0xEDE2C4, 1.0 + grain)
                        };
                        if (0.14..0.17).contains(&u) || (0.83..0.86).contains(&u) || (0.14..0.17).contains(&v) || (0.83..0.86).contains(&v) {
                            c = tone(0xC8B48C, 1.0);
                        }
                    }
                    // Le pinceau en travers, son manche de bambou et sa pointe noire.
                    if ((u - v) - 0.38).abs() < 0.03 && (0.55..0.9).contains(&u) {
                        c = if u > 0.84 { tone(0x1C1820, 1.0) } else { tone(0xD8C070, 1.0 + grain) };
                    }
                    // Les pointes des coins.
                    for (a, b) in [(0.2, 0.2), (0.8, 0.2), (0.2, 0.8), (0.8, 0.8)] {
                        if (u - a).abs() < 0.025 && (v - b).abs() < 0.025 {
                            c = tone(0xB0303A, 1.0);
                        }
                    }
                }
                1 => {
                    // Le casier : quatre cases sombres, un rouleau de washi dans chacune.
                    let (cu, cv) = ((u * 2.0).fract(), (v * 2.0).fract());
                    if edge >= 2.0 && (0.12..0.88).contains(&cu) && (0.15..0.85).contains(&cv) {
                        let r = ((cu - 0.5).powi(2) + (cv - 0.5).powi(2)).sqrt();
                        c = if r < 0.26 { tone(0xEDE2C4, 1.0 - r + grain) } else if r < 0.3 { tone(0xA89070, 1.0) } else { tone(0x4A3220, 1.0 + grain) };
                    }
                }
                _ => {
                    // Deux tiroirs, une poignee de laiton au milieu de chacun.
                    let dv = (v * 2.0).fract();
                    if edge >= 2.0 && (0.1..0.9).contains(&u) && (0.12..0.88).contains(&dv) {
                        c = tone(0xA27448, 1.0 + grain);
                        if (u - 0.5).abs() < 0.08 && (dv - 0.5).abs() < 0.08 {
                            c = tone(0xD8B048, 1.0);
                        }
                    } else if edge >= 2.0 && (0.1..0.9).contains(&u) {
                        c = tone(0x5A3A22, 1.0);
                    }
                }
            }
            0xFF00_0000 | c
        })
    }

    fn old_jubako(base: u32) -> Canvas {
        const GOLD: u32 = 0xD8A838;
        drawn(true, move |x, y| {
            let n = N as f32;
            let edge = x.min(y).min(n - x).min(n - y);
            let corner = x.min(n - x) < 6.0 && y.min(n - y) < 6.0;
            let c = if corner && edge < 4.0 {
                if edge < 1.0 { tone(GOLD, 0.7) } else { GOLD }
            } else if edge < 2.0 {
                tone(base, 0.55)
            } else if edge < 3.0 {
                tone(base, 0.75)
            } else {
                // Le lustre : une bande claire en biais, et un grain fin de laque.
                let d = (x - y) / n;
                let shine = (-(d - 0.1) * (d - 0.1) * 30.0).exp() * 0.35;
                let grain = ((shared::util::hash(x as i32, y as i32, 0, 431) & 7) as f32 - 3.5) * 0.012;
                tone(base, 1.0 + shine + grain.max(-0.05) - if y > n * 0.75 { 0.08 } else { 0.0 })
            };
            0xFF00_0000 | c
        })
    }

    fn gateway_old() -> Canvas {
        drawn(true, |x, y| {
            let edge = x.min(y).min(32.0 - x).min(32.0 - y);
            let star = hash(x as i32, y as i32, 0, 87) % 19 == 0;
            if edge < 2.0 {
                0xFFE8_B93A
            } else if edge < 4.0 {
                0xFFA8_7A1E
            } else if star {
                0xFFF2_F4F8
            } else if (x - 16.0).hypot(y - 16.0) < 6.0 {
                0xFF2E_3A6A
            } else {
                0xFF12_1830
            }
        })
    }

    /// Toutes les tuiles de ce fichier : leur nom, leur dessin, l'ancien dessin (pour sa couleur moyenne), et si
    /// c'est un bloc plein (sans jour).
    fn all() -> Vec<(String, Make, Option<Canvas>, bool)> {
        let mut v: Vec<(String, Make, Option<Canvas>, bool)> = Vec::new();
        let mut add = |name: &str, make: Make, old: Option<Canvas>, full: bool| v.push((name.to_string(), make, old, full));
        add("fusuma haut", Box::new(|r| fusuma(FUSUMA_PAL, true, r, 1)), Some(Canvas::tiled(&FUSUMA_TOP, FUSUMA_PAL)), false);
        add("fusuma bas", Box::new(|r| fusuma(FUSUMA_PAL, false, r, 1)), Some(Canvas::tiled(&FUSUMA, FUSUMA_PAL)), false);
        add("age-buta", Box::new(|r| agebuta(AGEBUTA_PAL, r, 3)), Some(Canvas::tiled(&AGEBUTA, AGEBUTA_PAL)), false);
        for (e, look) in WOOD_LOOKS.iter().enumerate().skip(1) {
            let wood = |ch: char| color(look.planks, ch) & 0x00FF_FFFF;
            let pal: Vec<(char, u32)> = vec![
                ('w', super::mix(wood('a'), 0x000000, 0.25)),
                ('p', super::mix(0xF2E9D8, wood('c'), 0.18)),
                ('q', super::mix(0xDDD2BE, wood('c'), 0.25)),
                ('k', 0x6B727E),
                ('r', 0xC8382A),
                ('h', super::mix(wood('a'), 0x000000, 0.5)),
            ];
            let name = shared::woods::essence_name(e as u32);
            let (p1, p2) = (pal.clone(), pal.clone());
            add(&format!("fusuma haut {name}"), Box::new(move |r| fusuma(&p1, true, r, 2)), Some(Canvas::tiled(&FUSUMA_TOP, &pal)), false);
            add(&format!("fusuma bas {name}"), Box::new(move |r| fusuma(&p2, false, r, 2)), Some(Canvas::tiled(&FUSUMA, &pal)), false);
            let planks = look.planks;
            add(&format!("age-buta {name}"), Box::new(move |r| agebuta(planks, r, 4)), Some(Canvas::tiled(&AGEBUTA, planks)), false);
        }
        let s = |ch: char| color(STEEL_PAL, ch) & 0xFF_FFFF;
        let (a, b, c, d, sv) = (s('a'), s('b'), s('c'), s('d'), s('s'));
        add("kura haut", Box::new(move |r| sheet(&KURA_TOP, a, b, c, d, sv, r, 5)), Some(Canvas::tiled(&KURA_TOP, STEEL_PAL)), false);
        add("kura bas", Box::new(move |r| sheet(&KURA, a, b, c, d, sv, r, 5)), Some(Canvas::tiled(&KURA, STEEL_PAL)), false);
        add("trappe kura", Box::new(move |r| sheet(&KURA_TRAP, a, b, c, d, sv, r, 6)), Some(Canvas::tiled(&KURA_TRAP, STEEL_PAL)), false);
        add("koshi fer", Box::new(move |r| ironwork(&KOSHI, true, a, b, c, d, r, 9)), Some(Canvas::tiled(&KOSHI, STEEL_PAL)), false);
        add("kusari fer", Box::new(move |r| ironwork(&KUSARI_V, true, a, b, c, d, r, 11)), Some(Canvas::tiled(&KUSARI_V, STEEL_PAL)), false);
        add("kusari couche fer", Box::new(move |r| ironwork(&KUSARI_H, true, a, b, c, d, r, 11)), Some(Canvas::tiled(&KUSARI_H, STEEL_PAL)), false);
        let mut lp = STEEL_PAL.to_vec();
        lp.extend([('l', 0xFFC45A), ('f', 0xFFF1B8)]);
        add("tsuridoro fer", Box::new(move |r| tsuridoro(a, b, c, d, 0xFFC45A, 0xFFF1B8, r, 12)), Some(Canvas::tiled(&TSURIDORO, &lp)), false);
        let mut sp = STEEL_PAL.to_vec();
        sp.extend([('l', 0x5AD8FF), ('f', 0xD8F8FF)]);
        add("tsuridoro onibi", Box::new(move |r| tsuridoro(a, b, c, d, 0x5AD8FF, 0xD8F8FF, r, 12)), Some(Canvas::tiled(&TSURIDORO, &sp)), false);
        let gold: &Pal = &[('a', 0xA87A1E), ('b', 0xE8B93A), ('c', 0xFFE38A), ('d', 0xC8962A), ('s', 0xB8862A)];
        add("plateau leger", Box::new(|r| sheet(&STEEL, 0xA87A1E, 0xE8B93A, 0xFFE38A, 0xC8962A, 0xB8862A, r, 166)), Some(Canvas::tiled(&STEEL, gold)), true);
        for age in 0..4usize {
            let [a, b, c, d, s, g] = COPPER_AGES[age];
            let pal: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('d', d), ('s', s)];
            add(&format!("akagane haut {age}"), Box::new(move |r| sheet(&AKAGANE_DOOR_TOP, a, b, c, d, s, r, 7)), Some(Canvas::tiled(&AKAGANE_DOOR_TOP, &pal)), false);
            add(&format!("akagane bas {age}"), Box::new(move |r| sheet(&AKAGANE_DOOR, a, b, c, d, s, r, 7)), Some(Canvas::tiled(&AKAGANE_DOOR, &pal)), false);
            add(&format!("trappe akagane {age}"), Box::new(move |r| sheet(&AKAGANE_TRAP, a, b, c, d, s, r, 8)), Some(Canvas::tiled(&AKAGANE_TRAP, &pal)), false);
            add(&format!("koshi {age}"), Box::new(move |r| ironwork(&KOSHI, true, a, b, c, d, r, 9)), Some(Canvas::tiled(&KOSHI, &pal)), false);
            add(&format!("grille {age}"), Box::new(move |r| ironwork(&COPPER_GRATE_MAP, true, a, b, c, d, r, 10)), Some(Canvas::tiled(&COPPER_GRATE_MAP, &pal)), false);
            add(&format!("kusari {age}"), Box::new(move |r| ironwork(&KUSARI_V, true, a, b, c, d, r, 11)), Some(Canvas::tiled(&KUSARI_V, &pal)), false);
            add(&format!("kusari couche {age}"), Box::new(move |r| ironwork(&KUSARI_H, true, a, b, c, d, r, 11)), Some(Canvas::tiled(&KUSARI_H, &pal)), false);
            let mut lp = pal.clone();
            lp.extend([('l', 0x6FE3A8), ('f', 0xD9FFE9)]);
            add(&format!("tsuridoro {age}"), Box::new(move |r| tsuridoro(a, b, c, d, 0x6FE3A8, 0xD9FFE9, r, 12)), Some(Canvas::tiled(&TSURIDORO, &lp)), false);
            let cp: Vec<(char, u32)> = vec![('a', a), ('b', b), ('c', c), ('i', d), ('s', c), ('g', g)];
            add(&format!("tansu akagane {age}"), Box::new(move |r| copper_tansu(age, r)), Some(Canvas::tiled(&TANSU, &cp)), true);
        }
        // Les meubles de bois.
        add("bibliotheque", Box::new(bookshelf), None, true);
        add("etabli dessus", Box::new(bench_top), Some(Canvas::tiled(&BENCH_TOP, HINOKI_PAL)), true);
        add("etabli flanc", Box::new(bench_side), Some(Canvas::tiled(&PLANKS, CEDAR_PAL).over(&Canvas::cutout(&TOOLS, TOOLS_PAL))), true);
        let tw = (color(TANSU_PAL, 'a') & 0xFF_FFFF, color(TANSU_PAL, 'b') & 0xFF_FFFF, color(TANSU_PAL, 'c') & 0xFF_FFFF);
        let trapped: &Pal = &[('a', 0x3E2A20), ('b', 0x5A3E2E), ('c', 0x74523C), ('i', 0x2A2C33), ('s', 0xC8382A)];
        for (j, map) in [&TANSU, &TANSU_L, &TANSU_R, &TANSU_SIDE].into_iter().enumerate() {
            add(&format!("tansu {j}"), Box::new(move |r| tansu(map, tw, (0x2A2C33, 0x5A5E68), 0x8E96A4, r, 97)), Some(Canvas::tiled(map, TANSU_PAL)), j == 0 || j == 3);
            add(&format!("tansu clochette {j}"), Box::new(move |r| tansu(map, tw, (0x2A2C33, 0x5A5E68), 0xC8382A, r, 167)), Some(Canvas::tiled(map, trapped)), j == 0 || j == 3);
        }
        let shelf_pal: &Pal = &[('f', 0x3E2A20), ('w', 0x86583F), ('k', 0x1A120C)];
        let book_pal: &Pal = &[('r', 0x9A2A2A), ('b', 0x2A4A8A), ('g', 0x2E6A3A), ('y', 0xB88A2A), ('p', 0x6A2A7A), ('o', 0x8A5A2A), ('a', 0xE8C860)];
        for mask in [0u8, 9, 63] {
            add(&format!("shodana {mask}"), Box::new(move |r| shodana(mask, r)), Some(Canvas::tiled(&SHODANA_FRONT, shelf_pal).over(&Canvas::cutout(&shodana_books(mask), book_pal))), true);
        }
        add("shodana flanc", Box::new(|r| rimmed(411, 0x3E2A20, r)), Some(Canvas::tiled(&PLANKS, CEDAR_PAL).over(&Canvas::cutout(&SHODANA_RIM, shelf_pal))), true);
        add("kendai dessus", Box::new(kendai_top), Some(Canvas::tiled(&PLANKS, CEDAR_PAL).over(&Canvas::cutout(&KENDAI_TOP, &[('d', 0x4A3020)]))), true);
        add("kendai socle", Box::new(kendai_base), Some(Canvas::tiled(&PLANKS, CEDAR_PAL).over(&Canvas::cutout(&BANDS, &[('i', 0x4A3020), ('I', 0x6A4A30)]))), true);
        add("kendai livre", Box::new(kendai_book), Some(Canvas::tiled(&KENDAI_BOOK, &[('c', 0xA8322A), ('w', 0xF2EEE4), ('i', 0x6A6060), ('b', 0xC8B89A)])), true);
        add("echelle de corde", Box::new(rope_ladder), Some(Canvas::cutout(&ROPE_LADDER, LADDER_PAL)), false);
        add("plancher rossignol", Box::new(|r| art::planks(CEDAR_PAL, "abcd", r, 111)), Some(Canvas::tiled(&PLANKS, CEDAR_PAL)), true);
        add("bois vermillon", Box::new(|r| art::planks(VERMILION_PAL, "abcd", r, 181)), Some(Canvas::tiled(&PLANKS, VERMILION_PAL)), true);
        add("kage-shoji", Box::new(|r| art::shoji(0x2A1E18, (0x4A4252, 0x3C3646), 255, r, 92)), Some(Canvas::tiled(&SHOJI, &[('w', 0x2A1E18), ('p', 0x4A4252), ('q', 0x3C3646)])), false);
        for k in 0..3u8 {
            add(&format!("ezu-dai {k}"), Box::new(move |r| ezudai(k, r)), Some(old_ezudai(k)), true);
            add(&format!("ashiba {k}"), Box::new(move |r| ashiba(k, r)), Some(old_ashiba(k)), k != 2);
        }
        for (k, glow) in [false, true].into_iter().enumerate() {
            let (back, wood) = [(0xC8A878u32, 0x3A2418u32), (0x1A2E48, 0x2A8A8A)][k];
            add(&format!("tokonoma fond {k}"), Box::new(move |r| tokonoma(glow, true, r)), Some(drawn(true, move |x, y| {
                let g = (shared::util::hash(x as i32, y as i32, k as i32, 451) & 15) as f32;
                let weave = if (x as i32 / 2 + y as i32 / 2) % 2 == 0 { 1.04 } else { 0.94 };
                0xFF00_0000 | if glow && g > 13.5 { 0x9AF4E8 } else { tone(back, weave + g * 0.006) }
            })), true);
            add(&format!("tokonoma cadre {k}"), Box::new(move |r| tokonoma(glow, false, r)), Some(drawn(true, move |x, y| {
                let g = (shared::util::hash(x as i32, y as i32, k as i32, 452) & 15) as f32;
                let grain = ((y * 0.7 + (x * 0.3).sin() * 2.0) as i32 % 5) as f32;
                0xFF00_0000 | if glow && (x as i32 + y as i32) % 9 == 0 { 0x8AF0E0 } else { tone(wood, 0.85 + grain * 0.05 + g * 0.004) }
            })), true);
        }
        add("akari", Box::new(akari), None, false);
        add("porte lune", Box::new(moon_gate), Some(Canvas::tiled(&MOON_GATE, MOON_PAL)), true);
        add("porte celeste", Box::new(gateway), Some(gateway_old()), true);
        // Les objets teints.
        for c in [0usize, 4, 11, 15] {
            let base = shared::dyes::WOOL_RGB[c];
            let motif = if c == shared::dyes::WHITE as usize { 0x8FA3CC } else { super::mix(base, 0xFFFFFF, if c == shared::dyes::BLACK as usize { 0.45 } else { 0.6 }) };
            add(&format!("futon {c}"), Box::new(move |r| kakebuton(base, motif, r)), Some(Canvas::tiled(&KAKEBUTON, &[('i', base), ('w', motif)])), true);
            let w = wax_color(c);
            add(&format!("bougie {c}"), Box::new(move |r| wax(w, r)), Some(plain(w, 0.05, 14, 760)), true);
            let jb = shared::dyes::RGB[c];
            add(&format!("jubako {c}"), Box::new(move |r| jubako(jb, r)), Some(old_jubako(jb)), true);
        }
        add("jubako nu", Box::new(|r| jubako(0x9868AC, r)), Some(old_jubako(0x9868AC)), true);
        add("rosoku", Box::new(|r| wax(0xEADFB8, r)), Some(plain(0xEADFB8, 0.05, 14, 744)), true);
        add("shikibuton", Box::new(shikibuton), Some(Canvas::tiled(&SHIKIBUTON, BEDDING_PAL)), true);
        add("makura", Box::new(makura), Some(Canvas::tiled(&MAKURA, BEDDING_PAL)), true);
        add("makura bout", Box::new(makura_end), Some(plain(0xC8382A, 0.06, 10, 741)), true);
        add("futon indigo", Box::new(old_futon), Some(Canvas::tiled(&FUTON, FUTON_PAL)), false);
        v
    }

    /// Les tuiles pleines n'ont pas de trou, gardent la couleur moyenne de l'ancien dessin et la meme d'une resolution
    /// a l'autre, et se raccordent d'un bloc a l'autre.
    #[test]
    fn meubles_sans_raccord() {
        let mut bad: Vec<String> = Vec::new();
        for (name, make, old, full) in all() {
            let opaque = |p: &u32| *p >> 24 > 0;
            let a16 = make(16);
            let base: Vec<f64> = a16.px.iter().filter(|p| opaque(p)).map(|c| lum(*c)).collect();
            let base = base.iter().sum::<f64>() / base.len().max(1) as f64;
            if let Some(old) = old {
                let was: Vec<f64> = old.px.iter().filter(|p| **p != 0).map(|c| lum(*c)).collect();
                let was = was.iter().sum::<f64>() / was.len().max(1) as f64;
                if !((base - was).abs() < 10.0) {
                    bad.push(format!("{name} : {base} contre {was} avant"));
                }
            }
            for res in [16usize, 32, 64, 128] {
                let a = make(res);
                let lit: Vec<f64> = a.px.iter().filter(|p| opaque(p)).map(|c| lum(*c)).collect();
                let mean = lit.iter().sum::<f64>() / lit.len().max(1) as f64;
                if !((mean - base).abs() < 10.0) {
                    bad.push(format!("{name} en {res} : {mean} contre {base} en 16"));
                }
                if !full {
                    continue;
                }
                if !(a.px.iter().all(|p| *p >> 24 == 0xFF)) {
                    bad.push(format!("{name} en {res} : un trou"));
                }
                let col = |x: usize, y: usize| lum(a.px[y * res + x]);
                let cols: Vec<f64> = (1..res).map(|x| (0..res).map(|y| (col(x, y) - col(x - 1, y)).abs()).sum::<f64>()).collect();
                let lines: Vec<f64> = (1..res).map(|y| (0..res).map(|x| (col(x, y) - col(x, y - 1)).abs()).sum::<f64>()).collect();
                let seam = (0..res).map(|y| (col(res - 1, y) - col(0, y)).abs()).sum::<f64>();
                let rows = (0..res).map(|x| (col(x, res - 1) - col(x, 0)).abs()).sum::<f64>();
                let inner = cols.iter().cloned().fold(0.0, f64::max);
                let inner_r = lines.iter().cloned().fold(0.0, f64::max);
                if !(seam <= inner * 1.05 + 40.0 && rows <= inner_r * 1.05 + 40.0) {
                    bad.push(format!("{name} en {res} : raccord {seam} / {rows} contre {inner} / {inner_r}"));
                }
            }
        }
        assert!(bad.is_empty(), "{}", bad.join("\n"));
    }

    /// Une planche pour juger les dessins : par ligne, un bloc ; en colonnes, l'ancien dessin, puis le nouveau en 16,
    /// 32, 64 et 128 (chacun agrandi a 128), puis neuf tuiles de 32 cote a cote (raccords).
    /// MEUBLES=fichier.png [MEUBLES_FILTRE=nom,nom] cargo test -p client --lib meubles_planche -- --ignored
    #[test]
    #[ignore]
    fn meubles_planche() {
        let Ok(path) = std::env::var("MEUBLES") else { return };
        let only = std::env::var("MEUBLES_FILTRE").unwrap_or_default();
        let mut rows: Vec<(String, Make, Option<Canvas>)> = all().into_iter().map(|(n, m, o, _)| (n, m, o)).collect();
        // Les planches deja dessinees, pour comparer.
        rows.push(("ref planches hinoki".into(), Box::new(|r| art::planks(HINOKI_PAL, "abcd", r, 86)), None));
        let rows: Vec<_> = rows.into_iter().filter(|(n, _, _)| only.is_empty() || only.split(',').any(|o| n.contains(o))).collect();
        let cell = 128usize;
        let cols = 6;
        let (w, h) = (cols * (cell + 6), rows.len() * (cell + 6));
        let mut out = vec![0u8; w * h * 4];
        for (i, p) in out.chunks_mut(4).enumerate() {
            let (x, y) = (i % w, i / w);
            let c = if (x / 8 + y / 8) % 2 == 0 { 70 } else { 90 };
            p.copy_from_slice(&[c, c, c + 10, 255]);
        }
        let mut put = |cx: usize, cy: usize, x: usize, y: usize, c: u32| {
            let o = ((cy * (cell + 6) + y) * w + cx * (cell + 6) + x) * 4;
            if c >> 24 > 0 {
                out[o..o + 4].copy_from_slice(&[(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
            }
        };
        for (row, (_, make, old)) in rows.iter().enumerate() {
            if let Some(old) = old {
                for y in 0..cell {
                    for x in 0..cell {
                        put(0, row, x, y, old.px[(y * N / cell) * N + x * N / cell]);
                    }
                }
            }
            for (col, res) in [16, 32, 64, 128].iter().enumerate() {
                let a = make(*res);
                let k = cell / res;
                for y in 0..cell {
                    for x in 0..cell {
                        put(col + 1, row, x, y, a.px[(y / k) * res + x / k]);
                    }
                }
            }
            let a = make(32);
            for y in 0..cell {
                for x in 0..cell {
                    let (sx, sy) = ((x * 96 / cell) % 32, (y * 96 / cell) % 32);
                    put(5, row, x, y, a.px[sy * 32 + sx]);
                }
            }
        }
        std::fs::write(path, crate::assets::encode_png(&out, w as u32, h as u32).unwrap()).unwrap();
    }
}

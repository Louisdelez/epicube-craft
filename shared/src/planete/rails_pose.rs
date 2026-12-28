//! Ce que les vrais chemins de fer (`rails`) posent dans le monde (`docs/plan-terre/10-trains.md`) : le ballast et ses
//! talus, les tunnels voutes, les ponts et les viaducs, les deux voies (une par sens), les quais de chaque gare.
//!
//! Tout se calcule colonne par colonne, dans le plan de la face : deux carres voisins disent toujours la meme chose.
//! `Pose::autour` dit ce qui passe pres d'un carre ; `terrasser`, de combien son sol doit bouger ; `batir`, ses blocs.
use super::rails::{Mode, Reseau};
use super::globe;
use crate::apport::{BANC, HORLOGE_GARE, TABLEAU_HEURES};
use crate::blocks::*;
use crate::ishi;
use crate::signal::{RAIL_UP, RAIL_UP_NEG};
use crate::woods as w;
use glam::{DVec2, DVec3};

/// Du milieu de la ligne a chacune de ses deux voies.
pub const ECART: f64 = 2.0;
/// La moitie de la largeur du ballast.
pub const BALLAST: f64 = 4.5;
/// Le quai, de son bord a son dos.
pub const QUAI: [f64; 2] = [4.3, 8.6];
/// Jusqu'ou une ligne remue le sol.
const LOIN: f64 = 26.0;
/// Le vide au-dessus des rails.
const VIDE: i32 = 7;

/// Un bout droit de ligne, dans le plan d'une face.
#[derive(Clone, Copy, Debug)]
struct Seg {
    voie: u32,
    /// Son premier point dans le reseau.
    i: u32,
    a: DVec2,
    b: DVec2,
    s: [f64; 2],
    y: [f64; 2],
    mode: Mode,
    /// Est-ce le premier, le dernier de sa voie ?
    bouts: [bool; 2],
}

/// Une ligne vue d'une colonne.
#[derive(Clone, Copy, Debug)]
pub struct Pres {
    pub voie: u32,
    /// La place sur la voie.
    pub s: f64,
    /// La distance a l'axe, positive a droite.
    pub d: f64,
    /// Le plan des rails.
    pub y: i32,
    pub mode: Mode,
    /// Pres d'une gare : son rang, et la distance a son milieu, le long de la voie.
    pub gare: Option<(u32, f64)>,
    /// On est au-dela du bout de la voie.
    pub dehors: bool,
}

impl Pres {
    fn r(&self) -> f64 {
        self.d.abs()
    }
    /// La demi-largeur de ce qu'elle occupe ici.
    fn large(&self) -> f64 {
        if self.gare.is_some() { QUAI[1] } else { BALLAST }
    }
}

/// Ce que devient le sol d'une colonne.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sol {
    /// Ce plan, exactement.
    Plan(i32),
    /// Pas plus bas que l'un, pas plus haut que l'autre.
    Entre(i32, i32),
}

/// Un bloc a poser : (y, colonne du carre, bloc, etat).
pub type Case = (i16, u8, B, u8);

/// Tout ce que les lignes font d'un carre de seize colonnes sur seize.
pub struct Pose {
    cx: i32,
    cz: i32,
    segs: Vec<Seg>,
    /// Pour chaque colonne, les lignes proches, la plus proche d'abord.
    cols: Vec<Vec<Pres>>,
}

/// De quoi c'est fait, selon le pays.
struct Style {
    pierre: B,
    mur: B,
    tablier: B,
    dalle: B,
    toit: B,
    poteau: B,
    /// Des arches entre les piles ; sinon des poutres droites.
    arches: bool,
    /// D'une pile a l'autre.
    portee: f64,
    bois: w::Essence,
}

fn style(pays: [u8; 2]) -> Style {
    let bl = ishi::block;
    let mur = |f: usize| (0..ishi::FORMS).filter_map(|k| ishi::id(f, k)).find(|b| ishi::is_wall(*b)).unwrap_or(bl(f));
    match &pays {
        b"JP" => Style { pierre: bl(ishi::BETON), mur: mur(ishi::BETON), tablier: bl(ishi::BETON), dalle: bl(ishi::MIKAGE_POLI), toit: bl(ishi::TOLE_ONDULEE), poteau: w::log(w::SUGI), arches: false, portee: 16.0, bois: w::SUGI },
        b"US" => Style { pierre: bl(ishi::GRANITE_GRIS_TAILLE), mur: mur(ishi::GRANITE_GRIS_TAILLE), tablier: bl(ishi::GRANITE_NOIR), dalle: bl(ishi::BRIQUE_BRUNE), toit: bl(ishi::TOIT_ARDOISE), poteau: w::log(w::CHENE_BLANC), arches: false, portee: 20.0, bois: w::CHENE_BLANC },
        _ => Style { pierre: bl(ishi::GNEISS), mur: mur(ishi::GNEISS), tablier: bl(ishi::GNEISS), dalle: bl(ishi::DALLES_GNEISS), toit: bl(ishi::ARDOISE_NOIRE), poteau: w::log(w::MELEZE), arches: true, portee: 14.0, bois: w::MELEZE },
    }
}

fn plat(f: usize, d: DVec3) -> Option<DVec2> {
    let (x, z) = globe::colonne(d);
    if globe::face_de_x(x) == f {
        return Some(DVec2::new(x, z));
    }
    globe::vers_piece(DVec3::new(x, 0.0, z), (f, 0)).map(|p| DVec2::new(p.pos.x, p.pos.z))
}

/// La droite d'un cap : (x, z) tourne d'un quart de tour, l'axe des y en l'air.
fn droite(c: DVec2) -> DVec2 {
    DVec2::new(-c.y, c.x)
}

/// Les bouts de lignes a moins de `rayon` metres de (x, z), tous dans le plan de sa face.
fn bouts(r: &Reseau, x: f64, z: f64, rayon: f64) -> Vec<Seg> {
    let (la, lo) = globe::latlon_de(x, z);
    let f = globe::face_de_x(x);
    let o = DVec2::new(x, z);
    r.segments(la, lo, rayon * 1.6).into_iter().filter_map(|i| {
        let (p, q) = (r.points[i as usize], r.points[i as usize + 1]);
        let (a, b) = (plat(f, p.direction())?, plat(f, q.direction())?);
        let t = ((o - a).dot(b - a) / (b - a).length_squared().max(1e-9)).clamp(0.0, 1.0);
        if o.distance(a.lerp(b, t)) > rayon {
            return None;
        }
        let voie = r.voie_de(i);
        let v = &r.voies[voie as usize];
        Some(Seg { voie, i, a, b, s: [p.s as f64, q.s as f64], y: [p.haut(), q.haut()], mode: p.mode, bouts: [i == v.de, i + 2 == v.a] })
    }).collect()
}

fn pres(r: &Reseau, segs: &[Seg], p: DVec2, loin: f64) -> Vec<Pres> {
    let mut out: Vec<Pres> = Vec::new();
    for g in segs {
        let (ab, ap) = (g.b - g.a, p - g.a);
        let brut = ap.dot(ab) / ab.length_squared().max(1e-9);
        let t = brut.clamp(0.0, 1.0);
        let l = p.distance(g.a + ab * t);
        if l > loin || out.iter().any(|q| q.voie == g.voie && q.r() <= l && (q.s - g.s[0]).abs() < 400.0) {
            continue;
        }
        let cote = if ap.dot(droite(ab)) >= 0.0 { 1.0 } else { -1.0 };
        let dehors = brut < 0.0 && g.bouts[0] || brut > 1.0 && g.bouts[1];
        let s = g.s[0] + (g.s[1] - g.s[0]) * t;
        // La meme voie repasse parfois tout pres d'elle-meme (une spirale) : ce sont deux lignes.
        out.retain(|q| q.voie != g.voie || (q.s - s).abs() >= 400.0);
        out.push(Pres { voie: g.voie, s, d: cote * l, y: (g.y[0] + (g.y[1] - g.y[0]) * t).round() as i32, mode: g.mode, gare: None, dehors });
    }
    for q in &mut out {
        q.gare = r.gares_de(q.voie).map(|i| (i, q.s - r.gares[i as usize].s as f64)).find(|(i, e)| e.abs() <= r.gares[*i as usize].demi());
    }
    out.sort_by(|a, b| a.r().total_cmp(&b.r()).then(a.voie.cmp(&b.voie)));
    out
}

/// Celles qui comptent : pas au-dela du bout, et pas ce que recouvre une voie plus proche a la meme hauteur.
fn utiles(v: &[Pres]) -> impl Iterator<Item = &Pres> {
    v.iter().enumerate().filter(|(k, p)| !p.dehors && !v[..*k].iter().any(|q| !q.dehors && q.r() <= BALLAST && (q.y - p.y).abs() < VIDE)).map(|(_, p)| p)
}

/// Une ligne passe-t-elle si pres de ce rectangle (x0, z0, x1, z1) qu'on ne peut rien y batir ? `segs` : voir `Emprise`.
pub struct Emprise<'a> {
    r: &'a Reseau,
    segs: Vec<Seg>,
}

impl Emprise<'_> {
    pub fn autour(r: &Reseau, x: f64, z: f64, rayon: f64) -> Emprise<'_> {
        Emprise { segs: bouts(r, x, z, rayon), r }
    }
    pub fn vide(&self) -> bool {
        self.segs.is_empty()
    }
    pub fn gene(&self, [x0, z0, x1, z1]: [i32; 4]) -> bool {
        if self.segs.is_empty() {
            return false;
        }
        let pas = |a: i32, b: i32| (a..b).step_by(3).chain([b]).collect::<Vec<i32>>();
        let zs = pas(z0, z1);
        pas(x0, x1).into_iter().any(|x| zs.iter().any(|z| {
            pres(self.r, &self.segs, DVec2::new(x as f64 + 0.5, *z as f64 + 0.5), 30.0).iter().any(|p| match (p.mode, p.gare) {
                // Le batiment de la gare, de son cote.
                (Mode::Sol, Some((g, e))) if e.abs() < 16.0 && self.r.gares[g as usize].cote as f64 * p.d > 0.0 => p.r() < 27.0,
                (Mode::Sol, Some(_)) => p.r() < 19.0,
                (Mode::Sol, None) => p.r() < 14.0,
                (Mode::Pont, g) => p.r() < if g.is_some() { 15.0 } else { 7.0 },
                (Mode::Tunnel, g) => g.is_some() && p.r() < 15.0,
            })
        }))
    }
}

impl Pose {
    /// Ce qui passe pres de ce carre d'une face ; None : rien.
    pub fn autour(r: &Reseau, cx: i32, cz: i32) -> Option<Pose> {
        let (x, z) = (cx as f64 * 16.0 + 8.0, cz as f64 * 16.0 + 8.0);
        let segs = bouts(r, x, z, LOIN + 24.0);
        if segs.is_empty() {
            return None;
        }
        let cols: Vec<Vec<Pres>> = (0..256).map(|k| pres(r, &segs, DVec2::new((cx * 16 + k % 16) as f64 + 0.5, (cz * 16 + k / 16) as f64 + 0.5), LOIN)).collect();
        (cols.iter().any(|c| !c.is_empty())).then_some(Pose { cx, cz, segs, cols })
    }

    /// La colonne est-elle a moins de `m` metres de ce que la ligne occupe a l'air libre ?
    pub fn tient(&self, k: usize, m: f64) -> bool {
        utiles(&self.cols[k]).any(|p| p.mode != Mode::Tunnel && p.r() <= p.large() + m)
    }

    /// Rien ne pousse ni ne se creuse sous le ballast et les quais.
    pub fn nu(&self, k: usize) -> bool {
        utiles(&self.cols[k]).any(|p| p.mode == Mode::Sol && p.r() <= p.large() + 0.5)
    }

    /// Le plus bas de ce qui se batit ici, s'il s'en batit.
    pub fn bas(&self) -> Option<i32> {
        self.cols.iter().flatten().filter(|p| !p.dehors).map(|p| p.y - 3).min()
    }

    pub fn terrasser(&self, k: usize) -> Option<Sol> {
        terrasser(&self.cols[k])
    }
}

/// Le sol d'une colonne pres d'une ligne : plat sous elle, puis un talus d'un pour un.
fn terrasser(v: &[Pres]) -> Option<Sol> {
    let (mut bas, mut haut) = (i32::MIN, i32::MAX);
    for p in utiles(v).filter(|p| p.mode == Mode::Sol) {
        let e = p.r() - p.large();
        if e <= 0.0 {
            return Some(Sol::Plan(p.y));
        }
        let e = e.ceil() as i32;
        // Le long d'un quai, le sol est a sa hauteur.
        let quai = p.gare.is_some() as i32;
        bas = bas.max(p.y - e + 1 + quai);
        haut = haut.min(p.y + e - 1 + quai);
    }
    (bas != i32::MIN).then(|| Sol::Entre(bas.min(haut), haut))
}

/// Ce que montre une ligne vue de loin, pour une tuile d'horizon.
pub struct Loin<'a> {
    r: &'a Reseau,
    segs: Vec<Seg>,
}

impl Loin<'_> {
    pub fn autour(r: &Reseau, x: f64, z: f64, rayon: f64) -> Option<Loin<'_>> {
        let segs = bouts(r, x, z, rayon + LOIN);
        (!segs.is_empty()).then_some(Loin { segs, r })
    }
    /// Le sol a cet endroit, et le tablier du pont ou le ballast qu'on y voit.
    pub fn voir(&self, x: i32, z: i32) -> (Option<Sol>, Option<i32>) {
        let v = pres(self.r, &self.segs, DVec2::new(x as f64 + 0.5, z as f64 + 0.5), LOIN);
        let voie = utiles(&v).find(|p| p.mode != Mode::Tunnel && p.r() <= p.large()).map(|p| p.y);
        (terrasser(&v), voie)
    }
}

/// La forme d'un rail entre le precedent et le suivant ; `monte` : de combien chacun est plus haut.
fn forme(a: [i32; 2], b: [i32; 2], monte: [i32; 2]) -> u8 {
    let droit = a[0] + b[0] == 0 && a[1] + b[1] == 0;
    if droit {
        for (d, m) in [(a, monte[0]), (b, monte[1])] {
            if m == 1 {
                return if d[0] != 0 { 0 } else { 1 } | RAIL_UP | if d[0] + d[1] < 0 { RAIL_UP_NEG } else { 0 };
            }
        }
        return if a[0] != 0 { 0 } else { 1 };
    }
    match (a[0] + b[0], a[1] + b[1]) {
        (1, 1) => 2,
        (1, -1) => 3,
        (-1, 1) => 4,
        _ => 5,
    }
}

impl Pose {
    /// Les cases que suit une des deux voies d'une ligne pres de ce carre, dans l'ordre : de quoi y poser des rails.
    fn chemin(&self, r: &Reseau, voie: u32, cote: f64) -> Vec<Vec<[i32; 2]>> {
        let mut segs: Vec<&Seg> = self.segs.iter().filter(|s| s.voie == voie).collect();
        segs.sort_by_key(|s| s.i);
        let f = globe::face_de_x(self.cx as f64 * 16.0 + 8.0);
        let (x0, z0) = (self.cx as f64 * 16.0 - 6.0, self.cz as f64 * 16.0 - 6.0);
        let (x1, z1) = (x0 + 28.0, z0 + 28.0);
        let v = &r.voies[voie as usize];
        let point = |i: i64| (i >= v.de as i64 && i < v.a as i64).then(|| plat(f, r.points[i as usize].direction())).flatten();
        // Le point decale, au milieu de l'angle.
        let decale = |i: i64| -> Option<DVec2> {
            let p = point(i)?;
            let n = |a: Option<DVec2>, b: Option<DVec2>| Some(droite((b? - a?).normalize_or_zero()));
            let (n0, n1) = (n(point(i - 1), Some(p)), n(Some(p), point(i + 1)));
            let m = match (n0, n1) {
                (Some(a), Some(b)) => (a + b) / (1.0 + a.dot(b)).max(0.5),
                (a, b) => a.or(b)?,
            };
            Some(p + m * cote * ECART)
        };
        let mut out: Vec<Vec<[i32; 2]>> = Vec::new();
        let mut dernier = None;
        for s in segs {
            let (Some(a), Some(b)) = (decale(s.i as i64), decale(s.i as i64 + 1)) else { continue };
            // Le bout du segment qui traverse le carre et ses abords.
            let d = b - a;
            let (mut t0, mut t1) = (0.0f64, 1.0f64);
            for (p, v, lo, hi) in [(a.x, d.x, x0, x1), (a.y, d.y, z0, z1)] {
                if v.abs() < 1e-9 {
                    if p < lo || p > hi {
                        t1 = -1.0;
                    }
                    continue;
                }
                let (u, w) = ((lo - p) / v, (hi - p) / v);
                t0 = t0.max(u.min(w));
                t1 = t1.min(u.max(w));
            }
            if t0 > t1 {
                dernier = None;
                continue;
            }
            if dernier != Some(s.i) || t0 > 0.0 || out.is_empty() {
                out.push(vec![]);
            }
            dernier = Some(s.i + 1);
            let l = out.last_mut().unwrap();
            let (p, fin) = (a + d * t0, a + d * t1);
            let mut c = [p.x.floor() as i32, p.y.floor() as i32];
            let but = [fin.x.floor() as i32, fin.y.floor() as i32];
            let mut mettre = |c: [i32; 2]| {
                // Un crochet d'un bloc se coupe.
                let n = l.len();
                if let Some(k) = (n.saturating_sub(4)..n).find(|k| l[*k] == c) {
                    l.truncate(k);
                }
                l.push(c);
            };
            mettre(c);
            let pas = [d.x.signum() as i32, d.y.signum() as i32];
            for _ in 0..200 {
                if c == but {
                    break;
                }
                // La prochaine arete du quadrillage que coupe la ligne.
                let t = |p: f64, v: f64, c: i32| if v.abs() < 1e-12 { f64::MAX } else { (c as f64 + if v > 0.0 { 1.0 } else { 0.0 } - p) / v };
                if t(a.x, d.x, c[0]) <= t(a.y, d.y, c[1]) { c[0] += pas[0] } else { c[1] += pas[1] }
                mettre(c);
            }
        }
        out
    }

    /// Les blocs de ce carre et ce qu'on y lit. `sol(k)` : le plan du sol d'une colonne (sous l'eau s'il y en a), une fois
    /// terrasse, et le dessus de l'eau ou du sol. `bati` : un village est la, il faut lui reprendre la place.
    pub fn batir(&self, r: &Reseau, sol: &dyn Fn(usize) -> (i32, i32), bati: bool) -> (Vec<Case>, Vec<(i16, u8, String)>) {
        let mut out: Vec<Case> = Vec::new();
        let mut textes = Vec::new();
        for k in 0..256usize {
            // La plus lointaine d'abord : la plus proche a le dernier mot.
            let v: Vec<Pres> = utiles(&self.cols[k]).copied().collect();
            for p in v.iter().rev() {
                self.coupe(r, k, p, sol(k), bati, &mut out);
            }
        }
        // Les rails, par-dessus tout.
        let mut voies: Vec<u32> = self.segs.iter().map(|s| s.voie).collect();
        voies.sort_unstable();
        voies.dedup();
        let plan = |voie: u32, c: [i32; 2]| {
            let v = pres(r, &self.segs, DVec2::new(c[0] as f64 + 0.5, c[1] as f64 + 0.5), 6.0);
            v.iter().find(|p| p.voie == voie && !p.dehors).map(|p| p.y)
        };
        let mut poses: Vec<(i16, u8)> = Vec::new();
        for voie in voies {
            for cote in [1.0, -1.0] {
                for l in self.chemin(r, voie, cote) {
                    for i in 0..l.len() {
                        let c = l[i];
                        let Some(k) = self.dedans(c) else { continue };
                        let Some(y) = plan(voie, c) else { continue };
                        let vers = |j: Option<usize>| j.and_then(|j| l.get(j)).map(|q| [q[0] - c[0], q[1] - c[1]]);
                        let (a, b) = (vers(i.checked_sub(1)), vers(Some(i + 1)));
                        let a = a.or(b.map(|b| [-b[0], -b[1]])).unwrap_or([1, 0]);
                        let b = b.unwrap_or([-a[0], -a[1]]);
                        let h = |d: [i32; 2]| plan(voie, [c[0] + d[0], c[1] + d[1]]).map_or(0, |v| v - y);
                        // A un croisement, le premier rail reste.
                        if !poses.contains(&(y as i16, k)) {
                            poses.push((y as i16, k));
                            out.push((y as i16, k, RAIL, forme(a, b, [h(a), h(b)])));
                        }
                    }
                }
            }
        }
        self.meubler(r, sol, &mut out, &mut textes);
        (out, textes)
    }

    fn dedans(&self, c: [i32; 2]) -> Option<u8> {
        (c[0] >> 4 == self.cx && c[1] >> 4 == self.cz).then(|| ((c[1] & 15) * 16 + (c[0] & 15)) as u8)
    }

    /// Une colonne de la ligne : le ballast, la voute ou le tablier, les quais.
    fn coupe(&self, r: &Reseau, k: usize, p: &Pres, (sol, dessus): (i32, i32), bati: bool, out: &mut Vec<Case>) {
        let st = style(r.voies[p.voie as usize].pays);
        let (d, y) = (p.r(), p.y);
        let quai = p.gare.is_some();
        let large = p.large();
        let mut met = |y: i32, b: B, m: u8| out.push((y as i16, k as u8, b, m));
        let lit = |d: f64| if d <= 3.7 { GRAVEL } else { st.pierre };
        match p.mode {
            Mode::Sol => {
                if d > large {
                    return;
                }
                met(y - 1, lit(d), 0);
                if bati {
                    for h in y..y + VIDE {
                        met(h, AIR, 0);
                    }
                }
            }
            Mode::Tunnel => {
                if d > large + 1.2 {
                    return;
                }
                met(y - 1, lit(d), 0);
                if d > large {
                    for h in y..y + VIDE {
                        met(h, st.pierre, 0);
                    }
                    return;
                }
                // La voute ; au-dessus des quais, un plafond droit.
                let haut = if quai || d <= 2.6 { 6 } else if d <= 3.7 { 5 } else { 4 };
                for h in 0..VIDE {
                    met(y + h, if h < haut { AIR } else { st.pierre }, 0);
                }
                if d <= 0.5 && p.s.rem_euclid(12.0) < 1.0 {
                    met(y + haut - 1, LANTERN, 1);
                }
            }
            Mode::Pont => {
                if d > large + 1.0 {
                    return;
                }
                met(y - 1, lit(d), 0);
                met(y - 2, st.tablier, 0);
                if d > large {
                    // Le parapet.
                    met(y, st.mur, 0);
                    if quai {
                        met(y + 1, st.mur, 0);
                    }
                    return;
                }
                if bati {
                    for h in y..y + VIDE {
                        met(h, AIR, 0);
                    }
                }
                // Les piles, et ce qui va de l'une a l'autre.
                if d > large - 0.8 {
                    return;
                }
                let u = p.s.rem_euclid(st.portee);
                let creux = st.portee - 3.0;
                if u < 3.0 {
                    if d <= 3.7 || quai && (6.0..8.0).contains(&d) {
                        for h in sol..y - 2 {
                            met(h, st.pierre, 0);
                        }
                    }
                } else if st.arches && y - sol > 6 {
                    let (rr, x) = (creux / 2.0, (u - 3.0 - creux / 2.0).abs());
                    let bas = y - 2 - (rr - (rr * rr - x * x).max(0.0).sqrt()).round() as i32;
                    for h in bas.max(dessus)..y - 2 {
                        met(h, st.pierre, 0);
                    }
                } else if y - 3 >= dessus && d > 2.0 {
                    met(y - 3, st.tablier, 0);
                }
            }
        }
        if let Some((g, e)) = p.gare.filter(|_| d > QUAI[0]) {
            let demi = r.gares[g as usize].demi();
            if e.abs() > demi - 1.0 {
                // Une marche au bout du quai.
                met(y, STONE_SLAB, 0);
            } else {
                met(y, if d <= QUAI[0] + 1.0 { ishi::block(ishi::CALCAIRE_TAILLE) } else { st.dalle }, 0);
            }
            // L'abri, au milieu.
            if e.abs() <= if r.gares[g as usize].grande { 18.0 } else { 7.0 } && d >= 5.4 && p.mode != Mode::Tunnel {
                met(y + 5, st.toit, 0);
            }
        }
    }

    /// Les bancs, les lampes, les panneaux, le tableau des heures : a leur place exacte sur chaque quai.
    fn meubler(&self, r: &Reseau, sol: &dyn Fn(usize) -> (i32, i32), out: &mut Vec<Case>, textes: &mut Vec<(i16, u8, String)>) {
        let f = globe::face_de_x(self.cx as f64 * 16.0 + 8.0);
        let mut gares: Vec<u32> = self.cols.iter().flatten().filter_map(|p| p.gare).map(|g| g.0).collect();
        gares.sort_unstable();
        gares.dedup();
        for g in gares {
            let q = &r.gares[g as usize];
            let st = style(q.pays);
            let place = |e: f64, d: f64| -> Option<(u8, i32, Mode, DVec2)> {
                let (la, _, i) = r.place(q.voie, q.s as f64 + e);
                let (o, a, b) = (plat(f, la)?, plat(f, r.points[i as usize].direction())?, plat(f, r.points[i as usize + 1].direction())?);
                let n = droite((b - a).normalize_or_zero());
                let c = o + n * d;
                let k = self.dedans([c.x.floor() as i32, c.y.floor() as i32])?;
                // Le quai est-il bien la ? Une autre voie peut l'avoir coupe.
                let p = *utiles(&self.cols[k as usize]).next()?;
                (p.voie == q.voie && p.gare.is_some_and(|x| x.0 == g) && p.r() > QUAI[0] + 0.7 && p.r() < QUAI[1]).then_some((k, p.y + 1, p.mode, n * -d.signum()))
            };
            // Le sens ou regarde un meuble, vers la voie ; et celui d'un panneau sur son pied.
            let cote = |n: DVec2| if n.x.abs() >= n.y.abs() { if n.x > 0.0 { 0u8 } else { 1 } } else if n.y > 0.0 { 2 } else { 3 };
            let seizieme = |n: DVec2| ((-n.x).atan2(n.y) / std::f64::consts::TAU * 16.0).round().rem_euclid(16.0) as u8;
            let abri = if q.grande { 18.0 } else { 7.0 };
            for bord in [1.0, -1.0] {
                let d = bord * 7.6;
                for e in [-abri + 1.0, abri - 1.0].into_iter().chain(if q.grande { vec![-6.0, 6.0] } else { vec![] }) {
                    if let Some((k, y, m, _)) = place(e, d) {
                        for h in 0..if m == Mode::Tunnel { 5 } else { 4 } {
                            out.push(((y + h) as i16, k, st.poteau, 0));
                        }
                    }
                }
                for e in [-3.0, 3.0] {
                    if let Some((k, y, _, n)) = place(e, d) {
                        out.push((y as i16, k, BANC, cote(n)));
                    }
                    if let Some((k, y, m, _)) = place(e, bord * 6.4) {
                        out.push(((y + if m == Mode::Tunnel { 4 } else { 3 }) as i16, k, LANTERN, 1));
                    }
                }
                if let Some((k, y, _, n)) = place(0.0, d) {
                    out.push((y as i16, k, st.poteau, 0));
                    out.push(((y + 1) as i16, k, TABLEAU_HEURES, cote(n)));
                    out.push(((y + 2) as i16, k, HORLOGE_GARE, cote(n)));
                }
                // Le nom, trois fois ; une lampe tous les douze metres.
                for e in [-q.demi() + 6.0, 4.6, q.demi() - 6.0] {
                    if let Some((k, y, _, n)) = place(e, d) {
                        let mut s = crate::kanban::Sign::default();
                        for face in &mut s.sides {
                            for (l, mot) in lignes(&q.nom).into_iter().enumerate() {
                                face.lines[1 + l] = mot;
                            }
                        }
                        out.push((y as i16, k, w::sign(st.bois), seizieme(n)));
                        textes.push((y as i16, k, s.encode()));
                    }
                }
                for j in 1..=(q.demi() / 12.0) as i32 {
                    for e in [j as f64 * 12.0 + 0.5, -j as f64 * 12.0 - 0.5] {
                        if e.abs() < abri + 2.0 || e.abs() > q.demi() - 3.0 {
                            continue;
                        }
                        if let Some((k, y, m, _)) = place(e, bord * 8.0) {
                            if m == Mode::Tunnel {
                                out.push(((y + 4) as i16, k, LANTERN, 1));
                                continue;
                            }
                            for h in 0..3 {
                                out.push(((y + h) as i16, k, st.mur, 0));
                            }
                            out.push(((y + 3) as i16, k, LANTERN, 0));
                        }
                    }
                }
            }
            self.escaliers(r, g, f, &st, sol, out);
        }
    }

    /// Une gare en l'air ou sous terre a, au bout de chaque quai, une tour ou l'escalier tourne jusqu'au sol.
    fn escaliers(&self, r: &Reseau, g: u32, f: usize, st: &Style, sol: &dyn Fn(usize) -> (i32, i32), out: &mut Vec<Case>) {
        let q = &r.gares[g as usize];
        let e = q.demi() - 7.0;
        let (la, y, i) = r.place(q.voie, q.s as f64 + e);
        let mode = r.points[i as usize].mode;
        let (Some(o), Some(a), Some(b)) = (plat(f, la), plat(f, r.points[i as usize].direction()), plat(f, r.points[i as usize + 1].direction())) else { return };
        if mode == Mode::Sol {
            return;
        }
        let quai = y.round() as i32 + 1;
        let n = droite((b - a).normalize_or_zero());
        for bord in [1.0, -1.0] {
            // Assez loin pour que la tour carree ne morde pas sur le quai.
            let c = o + n * bord * (QUAI[1] + 0.4 + 2.5 * (n.x.abs() + n.y.abs()));
            let (x, z) = (c.x.floor() as i32, c.y.floor() as i32);
            // Le sol de la tour, le meme pour toutes ses colonnes : celui que dit la ligne, a defaut de le lire.
            for k in 0..256usize {
                let (dx, dz) = (self.cx * 16 + (k % 16) as i32 - x, self.cz * 16 + (k / 16) as i32 - z);
                let p = DVec2::new((x + dx) as f64 + 0.5, (z + dz) as f64 + 0.5) - o;
                let (le_long, de_cote) = (p.dot(droite(n)).abs(), p.dot(n) * bord);
                let anneau = dx.abs().max(dz.abs());
                // Le passage du quai a la tour.
                let passage = le_long <= 1.5 && de_cote > QUAI[1] - 0.2 && de_cote < QUAI[1] + 3.5 * (n.x.abs() + n.y.abs());
                if anneau > 2 && !passage {
                    continue;
                }
                let mut met = |y: i32, b: B| out.push((y as i16, k as u8, b, 0));
                if anneau > 2 {
                    met(quai - 1, st.dalle);
                    for h in 0..3 {
                        met(quai + h, AIR);
                    }
                    met(quai + 3, st.pierre);
                    continue;
                }
                let (_, dessus) = sol(k);
                // Une porte au milieu de chaque cote, au niveau du sol.
                let porte = anneau == 2 && (dx == 0 || dz == 0);
                let (bas, haut) = if mode == Mode::Pont { (dessus.min(quai) - 1, quai + 4) } else { (quai - 1, dessus.max(quai) + 4) };
                for h in bas..=haut {
                    let ici = if h == bas || h == haut { st.pierre } else if anneau == 2 {
                        let au_quai = passage && (quai..quai + 3).contains(&h);
                        if au_quai || porte && (dessus..dessus + 3).contains(&h) { AIR } else { st.pierre }
                    } else if anneau == 0 { st.pierre } else { AIR };
                    met(h, ici);
                }
                if anneau == 1 {
                    // Huit demi-marches par tour.
                    let tour = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)].iter().position(|d| *d == (dx, dz)).unwrap_or(0) as i32;
                    let mut h = bas + 1;
                    while h < haut - 3 {
                        // Le pied de l'escalier est au niveau `bas + 1`.
                        let demi = (h - bas - 1) * 2;
                        for v in [demi, demi + 1] {
                            if v.rem_euclid(8) == tour && v > 0 {
                                met(h, if v % 2 == 0 { STONE_SLAB } else { st.dalle });
                            }
                        }
                        h += 1;
                    }
                    if tour == 4 {
                        met(haut - 1, LANTERN);
                        if let Some(c) = out.last_mut() {
                            c.3 = 1;
                        }
                    }
                }
            }
        }
    }
}

/// Un nom sur une ou deux lignes de panneau.
fn lignes(nom: &str) -> Vec<String> {
    const L: usize = 15;
    if nom.chars().count() <= L {
        return vec![nom.into()];
    }
    let mut v = vec![String::new()];
    for m in nom.split_whitespace() {
        let n = v.len() - 1;
        if !v[n].is_empty() && v[n].chars().count() + 1 + m.chars().count() > L && v.len() < 3 {
            v.push(m.into());
        } else {
            if !v[n].is_empty() {
                v[n].push(' ');
            }
            v[n] += m;
        }
    }
    v
}

/// Ou poser le batiment d'une gare, et de quel cote est la voie : (le milieu du batiment, le cap vers la voie).
pub fn batiment(r: &Reseau, g: u32, [long, profond]: [i32; 2]) -> Option<([i32; 2], [i32; 2])> {
    let q = &r.gares[g as usize];
    if q.cote == 0 {
        return None;
    }
    let (d, _, i) = r.place(q.voie, q.s as f64);
    let (x, z) = globe::colonne(d);
    let f = globe::face_de_x(x);
    let (a, b) = (plat(f, r.points[i as usize].direction())?, plat(f, r.points[i as usize + 1].direction())?);
    let n = droite((b - a).normalize_or_zero()) * q.cote as f64;
    // La facade regarde la voie, au plus pres des quatre sens.
    let vers = if n.x.abs() >= n.y.abs() { [-n.x.signum() as i32, 0] } else { [0, -n.y.signum() as i32] };
    let (hx, hz) = if vers[0] != 0 { (profond as f64 / 2.0, long as f64 / 2.0) } else { (long as f64 / 2.0, profond as f64 / 2.0) };
    let c = DVec2::new(x, z) + n * (QUAI[1] + 0.8 + n.x.abs() * hx + n.y.abs() * hz);
    Some(([c.x.floor() as i32, c.y.floor() as i32], vers))
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::planete::rails::reseau;
    use std::collections::{HashMap, HashSet};

    /// Le carre ou passe une voie, a `s` metres de son depart.
    fn carre(voie: u32, s: f64) -> (i32, i32) {
        let (x, z) = globe::colonne(reseau().place(voie, s).0);
        ((x.floor() as i32) >> 4, (z.floor() as i32) >> 4)
    }

    fn poser(cx: i32, cz: i32) -> Option<(Pose, Vec<Case>, Vec<(i16, u8, String)>)> {
        let p = Pose::autour(reseau(), cx, cz)?;
        let (c, t) = p.batir(reseau(), &|_| (-60, -60), false);
        Some((p, c, t))
    }

    /// Ou menent les deux bouts d'un rail : (dx, dz, dy).
    fn bouts_du_rail(m: u8) -> [[i32; 3]; 2] {
        let (h, neg) = ((m & RAIL_UP != 0) as i32, m & RAIL_UP_NEG != 0);
        let (a, b) = (if neg { 0 } else { h }, if neg { h } else { 0 });
        match m & 15 {
            0 => [[1, 0, a], [-1, 0, b]],
            1 => [[0, 1, a], [0, -1, b]],
            2 => [[1, 0, 0], [0, 1, 0]],
            3 => [[1, 0, 0], [0, -1, 0]],
            4 => [[-1, 0, 0], [0, 1, 0]],
            _ => [[-1, 0, 0], [0, -1, 0]],
        }
    }

    /// D'un carre a l'autre, les rails se suivent : chacun touche le precedent et le suivant.
    #[test]
    fn les_rails_se_suivent() {
        let r = reseau();
        let (mut vus, mut coupes) = (0, Vec::new());
        for n in 0..90u32 {
            let voie = (n * 97) % r.voies.len() as u32;
            let long = r.points[r.voies[voie as usize].a as usize - 1].s as f64;
            let s = long * (0.2 + 0.6 * ((n * 37 % 100) as f64 / 100.0));
            // Seule de sa sorte : ni croisement, ni bout.
            if long < 1000.0 || r.pres(r.place(voie, s).0, 90.0).len() > 1 {
                continue;
            }
            let (cx, cz) = carre(voie, s);
            let mut rails: HashMap<[i32; 3], u8> = HashMap::new();
            for (dx, dz) in (-1..=1).flat_map(|x| (-1..=1).map(move |z| (x, z))) {
                let Some((_, cases, _)) = poser(cx + dx, cz + dz) else { continue };
                for (y, k, _, m) in cases.into_iter().filter(|c| c.2 == RAIL) {
                    rails.insert([(cx + dx) * 16 + (k % 16) as i32, y as i32, (cz + dz) * 16 + (k / 16) as i32], m);
                }
            }
            for (p, m) in rails.iter().filter(|(p, _)| p[0] >> 4 == cx && p[2] >> 4 == cz) {
                vus += 1;
                for [dx, dz, dy] in bouts_du_rail(*m) {
                    let suit = (-1..=1).any(|e| {
                        let q = [p[0] + dx, p[1] + dy + e, p[2] + dz];
                        rails.get(&q).is_some_and(|m| bouts_du_rail(*m).iter().any(|b| b[0] == -dx && b[1] == -dz))
                    });
                    if !suit {
                        coupes.push((voie, s as i32, *p, *m));
                    }
                }
            }
        }
        assert!(vus > 600, "{vus} rails");
        assert!(coupes.len() * 200 < vus, "{} coupures sur {vus} rails : {:?}", coupes.len(), &coupes[..coupes.len().min(8)]);
    }

    /// Dans un tunnel, un train passe, et rien n'entre : du vide au-dessus des rails, de la pierre autour.
    #[test]
    fn un_tunnel_est_vide_et_ferme() {
        let r = reseau();
        let mut vus = 0;
        for i in (0..r.points.len()).step_by(4001).filter(|i| r.points[*i].mode == Mode::Tunnel) {
            let voie = r.voie_de(i as u32);
            if i as u32 + 1 >= r.voies[voie as usize].a {
                continue;
            }
            let s = (r.points[i].s + r.points[i + 1].s) as f64 / 2.0;
            let (cx, cz) = carre(voie, s);
            let (p, cases, _) = poser(cx, cz).unwrap();
            let blocs: HashMap<(i16, u8), B> = cases.iter().map(|c| ((c.0, c.1), c.2)).collect();
            for k in 0..256usize {
                let v: Vec<&Pres> = utiles(&p.cols[k]).collect();
                let [q] = v[..] else { continue };
                if q.mode != Mode::Tunnel || q.gare.is_some() {
                    continue;
                }
                let y = q.y as i16;
                if q.r() <= BALLAST {
                    vus += 1;
                    let rail = blocs[&(y, k as u8)];
                    assert!(rail == AIR || rail == RAIL);
                    assert!((1..4).all(|h| blocs[&(y + h, k as u8)] == AIR), "la voie {voie} a {s}");
                    assert!(solid(blocs[&(y + 6, k as u8)], 0) && solid(blocs[&(y - 1, k as u8)], 0));
                } else if q.r() <= BALLAST + 1.0 {
                    assert!((0..6).all(|h| solid(blocs[&(y + h, k as u8)], 0)));
                }
            }
        }
        assert!(vus > 800, "{vus} colonnes");
    }

    /// Chaque gare a deux quais, un tableau des heures par quai, et son nom.
    #[test]
    fn une_gare_a_ses_quais() {
        let r = reseau();
        let mut sans = Vec::new();
        let mut vues = 0;
        for g in (0..r.gares.len()).step_by(211) {
            let q = &r.gares[g];
            // Seule : une autre voie, trop pres, prend parfois la place d'un quai.
            if r.pres(r.quai(g as u32).0, 60.0).len() > 1 {
                continue;
            }
            vues += 1;
            let (cx, cz) = carre(q.voie, q.s as f64);
            let (mut tableaux, mut noms, mut quais) = (0, 0, HashSet::new());
            for (dx, dz) in (-4..=4).flat_map(|x| (-4..=4).map(move |z| (x, z))) {
                let Some((p, cases, t)) = poser(cx + dx, cz + dz) else { continue };
                tableaux += cases.iter().filter(|c| c.2 == TABLEAU_HEURES).count();
                noms += t.len();
                for k in 0..256 {
                    if let Some(p) = utiles(&p.cols[k]).next().filter(|p| p.gare.is_some_and(|x| x.0 == g as u32) && p.r() > QUAI[0]) {
                        quais.insert(p.d > 0.0);
                    }
                }
            }
            if tableaux < 2 || noms < 4 || quais.len() < 2 {
                sans.push((q.nom.clone(), tableaux, noms, quais.len()));
            }
        }
        assert!(vues > 15, "{vues} gares");
        assert!(sans.is_empty(), "{} sur {vues} : {:?}", sans.len(), &sans[..sans.len().min(12)]);
    }

    /// Un village ne se batit pas sur une voie.
    #[test]
    fn l_emprise_garde_la_voie() {
        let r = reseau();
        let (d, _) = r.quai(5);
        let (x, z) = globe::colonne(d);
        let e = Emprise::autour(r, x, z, 100.0);
        let (x, z) = (x as i32, z as i32);
        assert!(!e.vide() && e.gene([x - 4, z - 4, x + 4, z + 4]));
        let (x, z) = globe::colonne_de(0.0, -140.0);
        assert!(Emprise::autour(r, x, z, 100.0).vide());
    }
}

//! La grille d'une planete (lot P1 du plan Terre, `docs/plan-terre/01-mini-planete.md`) : un cube gonfle en sphere.
//! Six faces ; sur chacune, deux parametres `a` et `b` de -1 a 1 ; une direction depuis le centre pour chaque point.
//!
//! Une face garde le monde du jeu tel qu'il est : `a` va le long de l'axe X du monde plat, `b` le long de Z, et le haut
//! (Y) s'eloigne du centre. Les axes de chaque face sont choisis pour que ce repere tourne dans le meme sens que celui
//! du monde plat (`u x haut = v`) : une face de bloc vue de dehors le reste une fois courbee.
//!
//! Plusieurs facons de gonfler le cube existent ; `Projection` les garde toutes pour les mesurer (`mesurer`), et
//! `PROJECTION` est celle que les mesures ont choisie.
//!
//! Les fonctions trigonometriques sont celles de `libm`, ecrites en Rust : la meme case tombe au meme endroit sur toutes
//! les machines (lot S4).
use glam::{DMat3, DVec3};

/// Une face : son centre (la direction de son milieu), et ses deux axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub c: DVec3,
    pub u: DVec3,
    pub v: DVec3,
}

const fn face(c: [f64; 3], u: [f64; 3], v: [f64; 3]) -> Face {
    Face { c: DVec3::new(c[0], c[1], c[2]), u: DVec3::new(u[0], u[1], u[2]), v: DVec3::new(v[0], v[1], v[2]) }
}

/// Les six faces : +X, -X, +Y, -Y, +Z, -Z. Pour chacune, `v = u x c`, donc `u x v = -c` : le repere (u, haut, v)
/// tourne comme (X, Y, Z).
pub const FACES: [Face; 6] = [
    face([1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
    face([-1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]),
    face([0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
    face([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, -1.0]),
    face([0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
    face([0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
];

/// Une facon de gonfler le cube.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Projection {
    /// La plus simple : le point du cube, ramene sur la sphere. Les cases rapetissent beaucoup vers les bords.
    Gnomonique,
    /// Les parametres sont des angles egaux vus du centre (comme Google S2 « tangente »).
    Equiangulaire,
    /// La « spherification » de Nowell : chaque coordonnee du cube corrigee par les deux autres.
    Nowell,
    /// La projection quadratique de Google S2.
    Quadratique,
    /// L'equiangulaire, pliee pres des aretes (`plier`) : les rangees de blocs y arrivent a angle droit, et passent
    /// d'une face a l'autre tout droit, sans cassure.
    Raccordee,
}

/// La largeur de la bande ou `plier` courbe les rangees, en parametre de face (la face va de -1 a 1).
pub const BANDE: f64 = 0.5;
/// L'exposant qui eteint le pli aux huit coins du cube, ou trois faces se rejoignent et ou aucune rangee ne peut
/// arriver a angle droit sur les deux aretes a la fois.
pub const COINS: i32 = 16;

/// La forme du pli en travers de la bande : `t` va de 0 (sur l'arete) a 1 (le bord interieur de la bande). Pente 1 sur
/// l'arete, nulle au bord interieur ; au-dela de l'arete (`t < 0`), une droite, pour lire la face voisine sans cassure.
fn bosse(t: f64) -> f64 {
    if t < 0.0 {
        t
    } else if t < 1.0 {
        t * (1.0 - t) * (1.0 - t)
    } else {
        0.0
    }
}

/// De combien la rangee `s` doit pencher en arrivant sur une arete pour la couper a angle droit (le biais de
/// l'equiangulaire la : sin(pi s / 2) / 2), eteint vers les coins.
///
/// Pres d'un coin, l'autre pli etire deja la rangee en travers de l'arete (de `etirement`) : la pente l'est d'autant,
/// pour que l'angle droit tienne jusqu'aux abords du coin.
fn pente(s: f64) -> f64 {
    // Les puissances par carres successifs : `powi` peut arrondir autrement d'une machine a l'autre.
    let mut x = s.abs().min(1.0);
    for _ in 0..COINS.trailing_zeros() {
        x *= x;
    }
    libm::sin(s * std::f64::consts::FRAC_PI_2) * 0.5 * (1.0 - x) * etirement(s)
}

/// De combien le pli de l'arete voisine etire, sur l'arete, la rangee qui la traverse au parametre `s`.
fn etirement(s: f64) -> f64 {
    1.0 + COINS as f64 * 0.5 * BANDE * bosse((1.0 - s.abs()) / BANDE)
}

/// Le pli de la projection raccordee : les parametres (a, b) d'une case, en parametres de l'equiangulaire. Les aretes
/// restent en place, point par point ; pres d'elles, chaque rangee qui les traverse se courbe un peu pour arriver a
/// angle droit. Hors de la bande, rien ne bouge.
pub fn plier(a: f64, b: f64) -> (f64, f64) {
    let ta = (1.0 - a.abs()) / BANDE;
    let tb = (1.0 - b.abs()) / BANDE;
    (a - pente(a) * BANDE * bosse(tb), b - pente(b) * BANDE * bosse(ta))
}

/// L'inverse de `plier`, par la methode de Newton (le pli est petit : trois ou quatre pas suffisent).
pub fn deplier(a2: f64, b2: f64) -> (f64, f64) {
    let (mut a, mut b) = (a2, b2);
    for _ in 0..30 {
        let (fa, fb) = plier(a, b);
        let (ra, rb) = (fa - a2, fb - b2);
        if ra * ra + rb * rb < 1e-30 {
            break;
        }
        let h = 1e-7;
        let (pa, pb) = (plier(a + h, b), plier(a - h, b));
        let (qa, qb) = (plier(a, b + h), plier(a, b - h));
        let (j11, j21) = ((pa.0 - pb.0) / (2.0 * h), (pa.1 - pb.1) / (2.0 * h));
        let (j12, j22) = ((qa.0 - qb.0) / (2.0 * h), (qa.1 - qb.1) / (2.0 * h));
        let det = j11 * j22 - j12 * j21;
        if det.abs() < 1e-300 {
            break;
        }
        a -= (j22 * ra - j12 * rb) / det;
        b -= (j11 * rb - j21 * ra) / det;
    }
    (a, b)
}

/// La projection de la planete, choisie par les mesures du lot P1 : les blocs les plus carres (voir la fiche 01).
pub const PROJECTION: Projection = Projection::Raccordee;

impl Projection {
    pub const TOUTES: [Projection; 5] = [Projection::Gnomonique, Projection::Equiangulaire, Projection::Nowell, Projection::Quadratique, Projection::Raccordee];

    pub fn nom(self) -> &'static str {
        match self {
            Projection::Gnomonique => "gnomonique",
            Projection::Equiangulaire => "équiangulaire",
            Projection::Nowell => "Nowell",
            Projection::Quadratique => "quadratique (S2)",
            Projection::Raccordee => "équiangulaire raccordée",
        }
    }

    /// Le parametre `t` (de -1 a 1) en coordonnee sur la face du cube, pour les projections qui se font axe par axe.
    /// Hors de [-1, 1], le calcul se prolonge : c'est ce qui permet de lire au-dela d'une arete.
    fn axe(self, t: f64) -> f64 {
        match self {
            Projection::Gnomonique | Projection::Nowell => t,
            Projection::Equiangulaire | Projection::Raccordee => libm::tan(t * std::f64::consts::FRAC_PI_4),
            Projection::Quadratique => {
                // S2 : s de 0 a 1, u = (4s² - 1) / 3 au-dela de la moitie, en miroir en deca.
                let s = (t + 1.0) * 0.5;
                if s >= 0.5 { (4.0 * s * s - 1.0) / 3.0 } else { (1.0 - 4.0 * (1.0 - s) * (1.0 - s)) / 3.0 }
            }
        }
    }

    /// La direction (de longueur 1) du point (a, b) de la face `f`.
    pub fn direction(self, f: usize, a: f64, b: f64) -> DVec3 {
        let fc = &FACES[f];
        match self {
            Projection::Nowell => {
                let p = fc.c + fc.u * a + fc.v * b;
                let (x2, y2, z2) = (p.x * p.x, p.y * p.y, p.z * p.z);
                DVec3::new(
                    p.x * (1.0 - y2 / 2.0 - z2 / 2.0 + y2 * z2 / 3.0).max(0.0).sqrt(),
                    p.y * (1.0 - z2 / 2.0 - x2 / 2.0 + z2 * x2 / 3.0).max(0.0).sqrt(),
                    p.z * (1.0 - x2 / 2.0 - y2 / 2.0 + x2 * y2 / 3.0).max(0.0).sqrt(),
                )
                .normalize()
            }
            Projection::Raccordee => {
                let (a, b) = plier(a, b);
                (fc.c + fc.u * self.axe(a) + fc.v * self.axe(b)).normalize()
            }
            _ => (fc.c + fc.u * self.axe(a) + fc.v * self.axe(b)).normalize(),
        }
    }

    /// L'inverse : la face et les parametres (a, b) d'une direction. La face est celle de la plus grande coordonnee ;
    /// (a, b) se calculent directement pour les projections axe par axe, et par la methode de Newton pour Nowell.
    pub fn case(self, d: DVec3) -> (usize, f64, f64) {
        let f = face_de(d);
        let fc = &FACES[f];
        // Le point du cube (gnomonique) : un depart exact pour les projections axe par axe.
        let p = d / d.dot(fc.c);
        let (gu, gv) = (p.dot(fc.u), p.dot(fc.v));
        match self {
            Projection::Gnomonique => (f, gu, gv),
            Projection::Equiangulaire => (f, libm::atan(gu) / std::f64::consts::FRAC_PI_4, libm::atan(gv) / std::f64::consts::FRAC_PI_4),
            Projection::Raccordee => {
                let (a, b) = deplier(libm::atan(gu) / std::f64::consts::FRAC_PI_4, libm::atan(gv) / std::f64::consts::FRAC_PI_4);
                (f, a, b)
            }
            Projection::Quadratique => (f, inverse_quadratique(gu), inverse_quadratique(gv)),
            Projection::Nowell => {
                let d = d.normalize();
                let (mut a, mut b) = (gu, gv);
                for _ in 0..40 {
                    let r = self.direction(f, a, b) - d;
                    if r.length_squared() < 1e-30 {
                        break;
                    }
                    let h = 1e-7;
                    let da = (self.direction(f, a + h, b) - self.direction(f, a - h, b)) / (2.0 * h);
                    let db = (self.direction(f, a, b + h) - self.direction(f, a, b - h)) / (2.0 * h);
                    // Les moindres carres sur les deux colonnes du jacobien.
                    let (m11, m12, m22) = (da.dot(da), da.dot(db), db.dot(db));
                    let (r1, r2) = (da.dot(r), db.dot(r));
                    let det = m11 * m22 - m12 * m12;
                    if det.abs() < 1e-300 {
                        break;
                    }
                    a -= (m22 * r1 - m12 * r2) / det;
                    b -= (m11 * r2 - m12 * r1) / det;
                }
                (f, a, b)
            }
        }
    }
}

impl Projection {
    /// Les parametres d'une direction sur la face `f`, meme au-dela de ses aretes (|a| ou |b| un peu plus grand que 1).
    /// None si elle en est loin (plus de 15 degres au-dela).
    pub fn case_sur(self, f: usize, d: DVec3) -> Option<(f64, f64)> {
        let fc = &FACES[f];
        let h = d.dot(fc.c);
        if h <= 0.0 {
            return None;
        }
        let (gu, gv) = (d.dot(fc.u) / h, d.dot(fc.v) / h);
        if gu.abs() > 1.732 || gv.abs() > 1.732 {
            return None;
        }
        let (a, b) = (libm::atan(gu) / std::f64::consts::FRAC_PI_4, libm::atan(gv) / std::f64::consts::FRAC_PI_4);
        match self {
            Projection::Equiangulaire => Some((a, b)),
            Projection::Raccordee => Some(deplier(a, b)),
            _ => None,
        }
    }
}

/// Le passage d'une face a l'autre d'un corps (joueur, bete, objet) sorti de la sienne.
#[derive(Clone, Copy, Debug)]
pub struct Passage {
    /// Sa place sur la face ou il entre.
    pub pos: DVec3,
    /// Ce que deviennent ses vecteurs (vitesse, regard) d'un monde plat a l'autre.
    pub m: DMat3,
}

impl Passage {
    /// Le lacet et le tangage d'un regard une fois passe, et de combien la tete a l'air de pencher (a redresser doucement) :
    /// au bord du coeur de la Terre, le haut lui-meme change.
    pub fn regard(&self, lacet: f64, tangage: f64) -> (f64, f64, f64) {
        let vise = |y: f64, p: f64| (DVec3::new(y.sin() * p.cos(), p.sin(), y.cos() * p.cos()), DVec3::new(-y.sin() * p.sin(), p.cos(), -y.cos() * p.sin()));
        let (d, h) = vise(lacet, tangage);
        let (d, h) = ((self.m * d).normalize(), self.m * h);
        let (y, p) = (d.x.atan2(d.z), d.y.clamp(-1.0, 1.0).asin());
        let (_, droit) = vise(y, p);
        let h = (h - d * h.dot(d)).normalize();
        (y, p, d.dot(droit.cross(h)).atan2(droit.dot(h)))
    }

    /// Le lacet (0 vers +Z, un quart de tour vers +X) une fois passe : le regard garde sa direction dans l'espace.
    pub fn lacet(&self, yaw: f64) -> f64 {
        let v = self.m * DVec3::new(yaw.sin(), 0.0, yaw.cos());
        v.x.atan2(v.z)
    }
}

fn inverse_quadratique(u: f64) -> f64 {
    let s = if u >= 0.0 { 0.5 * (1.0 + 3.0 * u).sqrt() } else { 1.0 - 0.5 * (1.0 - 3.0 * u).sqrt() };
    s * 2.0 - 1.0
}

/// La face d'une direction : celle de sa plus grande coordonnee (en valeur absolue).
pub fn face_de(d: DVec3) -> usize {
    let a = d.abs();
    if a.x >= a.y && a.x >= a.z {
        if d.x >= 0.0 { 0 } else { 1 }
    } else if a.y >= a.z {
        if d.y >= 0.0 { 2 } else { 3 }
    } else if d.z >= 0.0 {
        4
    } else {
        5
    }
}

/// Ce que valent les cases d'une grille : le pire ecart entre les deux cotes d'une case, le pire ecart d'un coin a
/// l'angle droit, et le rapport entre la plus grande et la plus petite surface.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mesure {
    pub cotes: f64,
    pub angle_deg: f64,
    pub surfaces: f64,
    /// Le meme ecart d'angle, sans les trois cases de chacun des huit coins (ou trois cases se rejoignent forcement).
    pub angle_hors_coins_deg: f64,
}

/// Mesure les cases d'une face de `n` x `n` cases (toutes les faces sont pareilles). Avec `n` grand, c'est la limite
/// continue : la Terre, ou une case fait un metre sur 9 220 608 par face.
pub fn mesurer(p: Projection, n: usize) -> Mesure {
    let pas = 2.0 / n as f64;
    let coin = |i: usize, j: usize| p.direction(0, -1.0 + i as f64 * pas, -1.0 + j as f64 * pas);
    let mut m = Mesure { cotes: 1.0, angle_deg: 0.0, surfaces: 1.0, angle_hors_coins_deg: 0.0 };
    let (mut smin, mut smax) = (f64::MAX, 0.0f64);
    // La ligne de coins du dessous, gardee d'une rangee a l'autre.
    let mut bas: Vec<DVec3> = (0..=n).map(|i| coin(i, 0)).collect();
    for j in 0..n {
        let haut: Vec<DVec3> = (0..=n).map(|i| coin(i, j + 1)).collect();
        for i in 0..n {
            let (p00, p10, p01, p11) = (bas[i], bas[i + 1], haut[i], haut[i + 1]);
            let (ea, eb) = (p10 - p00, p01 - p00);
            let (la, lb) = ((ea.length() + (p11 - p01).length()) * 0.5, (eb.length() + (p11 - p10).length()) * 0.5);
            m.cotes = m.cotes.max(la.max(lb) / la.min(lb));
            // L'angle a chacun des quatre coins.
            let mut pire = 0.0f64;
            for (x, y) in [(p10 - p00, p01 - p00), (p00 - p10, p11 - p10), (p11 - p01, p00 - p01), (p01 - p11, p10 - p11)] {
                let c = x.dot(y) / (x.length() * y.length());
                pire = pire.max((c.clamp(-1.0, 1.0).acos().to_degrees() - 90.0).abs());
            }
            m.angle_deg = m.angle_deg.max(pire);
            let coin_du_cube = (i == 0 || i == n - 1) && (j == 0 || j == n - 1);
            if !coin_du_cube {
                m.angle_hors_coins_deg = m.angle_hors_coins_deg.max(pire);
            }
            let s = 0.5 * (ea.cross(eb).length() + (p11 - p10).cross(p11 - p01).length());
            smin = smin.min(s);
            smax = smax.max(s);
        }
        bas = haut;
    }
    m.surfaces = smax / smin;
    m
}

/// La pire cassure des rangees de blocs en passant une arete, en degres : sur chacune des 12 aretes, en `n` points, on
/// compare la direction d'une rangee qui arrive sur l'arete et celle de la rangee qui en repart sur la face voisine.
/// `hors_coins` : on laisse de cote cette part de chaque arete, a ses deux bouts (0 : l'arete entiere).
pub fn cassure(p: Projection, n: usize, hors_coins: f64) -> f64 {
    let h = 1e-6;
    let mut pire = 0.0f64;
    for f in 0..6 {
        for k in 0..n {
            let s = -1.0 + (k as f64 + 0.5) / n as f64 * 2.0;
            if s.abs() > 1.0 - hors_coins {
                continue;
            }
            for (sa, sb, ab) in [(1.0, s, true), (-1.0, s, true), (s, 1.0, false), (s, -1.0, false)] {
                let d0 = p.direction(f, sa, sb);
                // La rangee qui arrive, prise juste avant l'arete, vers dehors.
                let dedans = if ab { p.direction(f, sa - sa.signum() * h, sb) } else { p.direction(f, sa, sb - sb.signum() * h) };
                let ta = (d0 - dedans).normalize();
                // La face voisine : la ou l'on tombe un rien plus loin.
                let (g, a2, b2) = p.case((d0 + ta * 1e-9).normalize());
                if g == f {
                    continue;
                }
                let sur_a = (a2.abs() - 1.0).abs() < (b2.abs() - 1.0).abs();
                let (a2, b2) = if sur_a { (a2.signum(), b2) } else { (a2, b2.signum()) };
                let depart = p.direction(g, a2, b2);
                let suite = if sur_a { p.direction(g, a2 - a2.signum() * h, b2) } else { p.direction(g, a2, b2 - b2.signum() * h) };
                let tb = (suite - depart).normalize();
                pire = pire.max(ta.dot(tb).clamp(-1.0, 1.0).acos().to_degrees());
            }
        }
    }
    pire
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_faces_tournent_comme_le_monde_plat() {
        for f in FACES {
            assert!((f.u.cross(f.v) + f.c).length() < 1e-12, "{f:?}");
            assert!(f.u.dot(f.c).abs() < 1e-12 && f.v.dot(f.c).abs() < 1e-12);
        }
    }

    /// L'aller-retour direction -> case -> direction est juste a un millimetre pres a la surface de la Terre, sur un
    /// million de points tires au hasard, pour chaque projection.
    #[test]
    fn aller_retour_au_millimetre() {
        let rayon = 6_371_007.0;
        for p in Projection::TOUTES {
            let mut rng = crate::util::Rng::new(0x9_1a5e ^ p as u64);
            let n = if p == Projection::Nowell { 50_000 } else { 1_000_000 };
            let mut pire = 0.0f64;
            for _ in 0..n {
                let d = DVec3::new(rng.d() * 2.0 - 1.0, rng.d() * 2.0 - 1.0, rng.d() * 2.0 - 1.0);
                if d.length_squared() < 1e-6 {
                    continue;
                }
                let d = d.normalize();
                let (f, a, b) = p.case(d);
                assert!(a.abs() <= 1.0 + 1e-9 && b.abs() <= 1.0 + 1e-9, "{p:?} {d} -> {f} {a} {b}");
                pire = pire.max((p.direction(f, a, b) - d).length() * rayon);
            }
            assert!(pire < 0.001, "{p:?} : {pire} m");
        }
    }

    /// Les huit coins : trois faces s'y touchent ; chaque coin d'une face tombe sur un coin du cube.
    #[test]
    fn huit_coins_ou_trois_faces_se_rejoignent() {
        let mut coins: Vec<DVec3> = Vec::new();
        for f in 0..6 {
            for (a, b) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let d = PROJECTION.direction(f, a, b);
                match coins.iter().position(|c| (*c - d).length() < 1e-12) {
                    Some(_) => {}
                    None => coins.push(d),
                }
            }
        }
        assert_eq!(coins.len(), 8);
        for c in &coins {
            let n = (0..6).flat_map(|f| [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].map(move |(a, b)| PROJECTION.direction(f, a, b))).filter(|d| (*d - *c).length() < 1e-12).count();
            assert_eq!(n, 3);
        }
    }

    /// Les mesures de la fiche 01 : les lancer avec `cargo test -p shared mesures_des_grilles -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn mesures_des_grilles() {
        println!("| Projection | Taille | Côtés (pire rapport) | Angle (pire écart) | Angle hors des 8 coins | Surfaces (plus grande / plus petite) | Cassure aux arêtes | Cassure hors des 10 % des bouts |");
        println!("|---|---|---|---|---|---|---|---|");
        for p in Projection::TOUTES {
            for (nom, n) in [("mini-planète (240)", 240), ("Terre (limite, 4 000)", 4000)] {
                let m = mesurer(p, n);
                println!("| {} | {nom} | {:.3} | {:.1}° | {:.1}° | {:.3} | {:.1}° | {:.1}° |", p.nom(), m.cotes, m.angle_deg, m.angle_hors_coins_deg, m.surfaces, cassure(p, 400, 0.0), cassure(p, 400, 0.1));
            }
        }
    }

    /// La projection choisie fait passer les rangees de blocs d'une face a l'autre sans cassure : moins d'un degre et demi sur
    /// les 80 % du milieu de chaque arete (au lieu de 49° pour l'equiangulaire), tandis que ses cases restent proches
    /// de celles de l'equiangulaire.
    #[test]
    fn la_projection_choisie_passe_les_aretes_sans_cassure() {
        assert!(cassure(Projection::Equiangulaire, 200, 0.2) > 40.0);
        let c = cassure(PROJECTION, 200, 0.2);
        assert!(c < 1.5, "cassure de {c}°");
        let m = mesurer(PROJECTION, 240);
        assert!(m.cotes < 1.8 && m.surfaces < 2.0, "{m:?}");
    }

    /// Le pli garde les aretes en place, point par point, et reste dans la face.
    #[test]
    fn le_pli_garde_les_aretes() {
        for k in 0..=200 {
            let s = -1.0 + k as f64 * 0.01;
            for (a, b) in [(1.0, s), (-1.0, s), (s, 1.0), (s, -1.0)] {
                let (a2, b2) = plier(a, b);
                assert!((a2 - a).abs() < 1e-12 && (b2 - b).abs() < 1e-12, "{a} {b} -> {a2} {b2}");
            }
            for t in 0..=200 {
                let (a2, b2) = plier(s, -1.0 + t as f64 * 0.01);
                assert!(a2.abs() <= 1.0 + 1e-12 && b2.abs() <= 1.0 + 1e-12);
            }
        }
    }
}


#[cfg(test)]
mod meme_pli_dans_le_shader {
    /// Le shader du jeu courbe la planete avec le meme pli : memes nombres des deux cotes.
    #[test]
    fn le_shader_plie_pareil() {
        let wgsl = include_str!("../../../client/src/shader.wgsl");
        assert!(wgsl.contains(&format!("const BANDE: f32 = {:?};", super::BANDE)), "BANDE du shader");
        assert!(wgsl.contains(&format!("let etirement = 1.0 + {:.1} * 0.5 * BANDE", super::COINS as f64)), "COINS du shader");
        assert_eq!(super::COINS, 16, "le shader eteint le pli par x^16 (x8 * x8)");
    }
}

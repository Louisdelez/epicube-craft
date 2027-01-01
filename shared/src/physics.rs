//! Collision d'une boite alignee sur les axes contre les blocs : cubes, demi-blocs, marches, palissades.
//! Un seul calcul, en double precision, sert au client et au serveur ; la version en simple precision
//! du client n'en est qu'une traduction.
use crate::blocks::{self, B};
use glam::{DVec3, Vec3};

pub trait BlockSource {
    /// Le bloc et sa meta ; None pour une zone pas encore chargee, qui arrete tout.
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)>;
    /// Le corps se baisse pour descendre : l'ashiba ne le porte pas (voir `crate::ashiba`).
    fn descending(&self) -> bool {
        false
    }
    /// Le corps tient sur la neige poudreuse (bottes de cuir, pied leger), s'il ne se baisse pas.
    fn powder_walker(&self) -> bool {
        false
    }
}

/// Un monde vu par qui a le pied sur la neige poudreuse (voir `crate::kori`).
pub struct PowderWalker<'a, W: BlockSource>(pub &'a W);

impl<W: BlockSource> BlockSource for PowderWalker<'_, W> {
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
        self.0.cell(x, y, z)
    }
    fn descending(&self) -> bool {
        self.0.descending()
    }
    fn powder_walker(&self) -> bool {
        true
    }
}

/// Un monde vu par qui se baisse : l'ashiba le laisse descendre.
pub struct Descending<'a, W: BlockSource>(pub &'a W);

impl<W: BlockSource> BlockSource for Descending<'_, W> {
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
        self.0.cell(x, y, z)
    }
    fn descending(&self) -> bool {
        true
    }
    fn powder_walker(&self) -> bool {
        self.0.powder_walker()
    }
}

/// Le plancher d'ashiba que le corps a traverse en tombant de `from` a `to` (ScaffoldingBlock.getCollisionShape :
/// on tient dessus en arrivant d'en haut) : sa hauteur, la plus haute. Pour qui a le pied sur la neige poudreuse,
/// son dessus aussi (PowderSnowBlock.getCollisionShape).
fn ashiba_floor(w: &impl BlockSource, from: f64, to: DVec3, hw: f64) -> Option<f64> {
    let powder = w.powder_walker();
    let mut best: Option<f64> = None;
    for y in (to.y.floor() as i32)..=(from.floor() as i32) {
        for z in ((to.z - hw + EPS).floor() as i32)..=((to.z + hw - EPS).floor() as i32) {
            for x in ((to.x - hw + EPS).floor() as i32)..=((to.x + hw - EPS).floor() as i32) {
                let floors = match w.cell(x, y, z) {
                    Some((crate::ashiba::ASHIBA, m)) => crate::ashiba::floors(m),
                    Some((crate::kori::KONAYUKI, _)) if powder => &[1.0][..],
                    _ => continue,
                };
                for f in floors {
                    let top = y as f64 + f;
                    if from >= top - EPS && to.y < top && best.is_none_or(|b| top > b) {
                        best = Some(top);
                    }
                }
            }
        }
    }
    best
}

const EPS: f64 = 1e-3;
/// Hauteur qu'un corps au sol franchit sans sauter : une marche, un demi-bloc, une natte.
pub const STEP: f64 = 0.6;

/// Boites qui chevauchent le corps (centre des pieds `pos`, demi-largeur `hw`, hauteur `h`), en coordonnees
/// du monde. La rangee sous les pieds compte aussi : une palissade y depasse d'un demi-bloc.
fn hits(w: &impl BlockSource, pos: DVec3, hw: f64, h: f64) -> Vec<[f64; 6]> {
    let (lo, hi) = (pos - DVec3::new(hw - EPS, -EPS, hw - EPS), pos + DVec3::new(hw - EPS, h - EPS, hw - EPS));
    let mut out = Vec::new();
    for y in (lo.y.floor() as i32 - 1)..=(hi.y.floor() as i32) {
        for z in (lo.z.floor() as i32)..=(hi.z.floor() as i32) {
            for x in (lo.x.floor() as i32)..=(hi.x.floor() as i32) {
                let (b, m) = match w.cell(x, y, z) {
                    Some(c) => c,
                    // Zone non chargee : un mur, sauf sous les pieds (la rangee de plus).
                    None if y >= lo.y.floor() as i32 => (blocks::STONE, 0),
                    None => continue,
                };
                if !blocks::solid(b, m) {
                    continue;
                }
                // Le cas de loin le plus courant, un cube plein : sa boite directement, sans rien allouer (memes
                // exceptions que `blocks::boxes_near`).
                if blocks::shape(b) == blocks::Shape::Cube && !matches!(b, blocks::CACTUS | blocks::DORO | blocks::KAMA | blocks::SNOW_LAYER | crate::tsuika::MICHI) {
                    let a = [x as f64, y as f64, z as f64, x as f64 + 1.0, y as f64 + 1.0, z as f64 + 1.0];
                    if a[0] < hi.x && a[3] > lo.x && a[1] < hi.y && a[4] > lo.y && a[2] < hi.z && a[5] > lo.z {
                        out.push(a);
                    }
                    continue;
                }
                let near = |dx: i32, dz: i32| w.cell(x + dx, y, z + dz).unwrap_or((blocks::AIR, 0));
                for bx in blocks::boxes_in(b, m, true, near) {
                    let a = [x as f64 + bx[0] as f64, y as f64 + bx[1] as f64, z as f64 + bx[2] as f64, x as f64 + bx[3] as f64, y as f64 + bx[4] as f64, z as f64 + bx[5] as f64];
                    if a[0] < hi.x && a[3] > lo.x && a[1] < hi.y && a[4] > lo.y && a[2] < hi.z && a[5] > lo.z {
                        out.push(a);
                    }
                }
            }
        }
    }
    out
}

/// Le courant dans la case (x, y, z), pour qui le multiplie par la poussee de Minecraft (0,014 bloc par tick, soit 1,4 m/s) :
/// un pour une eau qui court a cette vitesse. Nul en eau calme (voir `liquide::courant`).
pub fn fluid_flow(w: &impl BlockSource, x: i32, y: i32, z: i32) -> DVec3 {
    (crate::liquide::courant(w, x, y, z) / 1.4).clamp_length_max(3.0)
}

/// La pesanteur au sol (m/s2), et la vitesse ou l'air retient un corps d'homme qui tombe (m/s).
pub const G: f64 = 9.81;
pub const LIMITE: f64 = 54.0;
/// La pesanteur d'un tick, pour ce qui compte ses vitesses en metres par tick.
pub const G_TICK: f64 = G / 400.0;
/// Les coups et les bonds se reglaient quand tout tombait trois fois trop vite : a la vraie pesanteur, la meme courbe se fait a cette part
/// de l'elan.
pub const ELAN: f64 = 0.55;
/// Ce que pese un homme (kg), et ce que son bras et son arme jettent dans un coup.
pub const HOMME: f64 = 75.0;
pub const BRAS: f64 = 6.0;
/// La part de son elan qu'un coup transmet quand les poids decident : un ours renverse un homme, une belette non ; un poing ne deplace pas
/// une vache.
pub fn choc(frappe: f64, recoit: f64) -> f64 {
    (1.6 * frappe / (frappe + recoit)).min(1.2)
}
/// L'elan d'un saut sans appel : un demi-metre.
pub const SAUT: f64 = 3.13;
/// On se hisse a la force des bras et d'une jambe sur un rebord au plus a cette hauteur au-dessus des pieds (m), a cette vitesse (m/s).
pub const REBORD: f64 = 1.3;
pub const HISSE: f64 = 2.6;

/// La vitesse verticale apres `dt` secondes de chute dans l'air, et la vitesse moyenne pendant ce temps : la pesanteur `g`, et l'air qui
/// freine comme le carre de la vitesse, jusqu'a `limite`.
pub fn tombe(v: f64, g: f64, limite: f64, dt: f64) -> (f64, f64) {
    let fin = v - g * (1.0 + v * v.abs() / (limite * limite)) * dt;
    (fin, (v + fin) / 2.0)
}

/// Ce que vaut une chute de `h` metres sur un sol dur, sur vingt points de vie : rien sous deux metres et demi, on se casse ; la moitie des
/// gens meurent d'une chute de quinze metres, et personne n'en rechappe guere a vingt.
pub fn mal_de_chute(h: f64) -> f64 {
    ((h - 2.5) * 1.5).max(0.0)
}

/// Dans un liquide de densite `rho` (l'eau : 1), la vitesse verticale vers laquelle va un corps dont cette part trempe, leste de tant de
/// kilos : les poumons pleins il flotte a peine, un sac de fer le coule. `nage` : ce que ses bras et ses jambes portent (-1 a 1).
pub fn flotte(trempe: f64, rho: f64, lest: f64, nage: f64) -> f64 {
    // Ce qu'on porte deplace lui aussi un peu d'eau : la moitie de son poids compte.
    let porte = trempe * rho * 1.03 + nage * 0.18 * trempe.min(1.0) - 1.0 - lest * 0.5 / 75.0;
    porte.signum() * porte.abs().sqrt() * if rho > 1.5 { 0.5 } else { 3.0 }
}
/// Ce que l'eau jusqu'a cette hauteur (m) laisse de son pas a qui marche dedans.
pub fn patauge(haut: f64) -> f64 {
    1.0 / (1.0 + 2.3 * haut * haut)
}

/// En simple precision, pour le client.
pub fn overlaps(w: &impl BlockSource, pos: Vec3, hw: f32, h: f32) -> bool {
    d::overlaps(w, pos.as_dvec3(), hw as f64, h as f64)
}

pub struct MoveResult {
    pub on_ground: bool,
    pub hit_wall: bool,
}

/// Deplace le corps de `vel * dt`, axe par axe, en s'arretant contre les blocs ; au sol, il franchit tout
/// seul ce qui ne depasse pas `step` (0 pour ne rien franchir).
pub fn move_body(w: &impl BlockSource, pos: &mut Vec3, vel: &mut Vec3, hw: f32, h: f32, step: f32, dt: f32) -> MoveResult {
    let (mut p, mut v) = (pos.as_dvec3(), vel.as_dvec3());
    let r = d::move_body(w, &mut p, &mut v, hw as f64, h as f64, step as f64, dt as f64);
    (*pos, *vel) = (p.as_vec3(), v.as_vec3());
    MoveResult { on_ground: r.on_ground, hit_wall: r.hit_wall }
}

/// Ce que la glace prend a la vitesse d'un objet qui file, par seconde.
pub const FROTTE_GLACE: f64 = 0.6;

/// Un pas de simulation d'un objet au sol ; identique sur le client et le serveur.
pub fn step_drop(w: &impl BlockSource, pos: &mut Vec3, vel: &mut Vec3, dt: f32) {
    let (mut p, mut v) = (pos.as_dvec3(), vel.as_dvec3());
    d::step_drop(w, &mut p, &mut v, dt as f64);
    (*pos, *vel) = (p.as_vec3(), v.as_vec3());
}

/// Les collisions en double precision, pour le serveur : a des dizaines de millions de blocs de l'origine,
/// un flottant simple ne sait plus placer une creature a moins de deux blocs pres.
pub mod d {
    use super::{ashiba_floor, hits, BlockSource, EPS};
    use glam::DVec3;

    /// `pos` = centre des pieds, `hw` = demi-largeur, `h` = hauteur.
    pub fn overlaps(w: &impl BlockSource, pos: DVec3, hw: f64, h: f64) -> bool {
        !hits(w, pos, hw, h).is_empty()
    }

    pub struct MoveResult {
        pub on_ground: bool,
        pub hit_wall: bool,
    }

    /// Avance d'un axe ; s'il y a un obstacle, le corps s'arrete contre lui. Vrai si l'axe est bloque.
    fn slide(w: &impl BlockSource, pos: &mut DVec3, vel: &mut DVec3, hw: f64, h: f64, axis: usize, by: f64) -> bool {
        if by == 0.0 {
            return false;
        }
        pos[axis] += by;
        let hs = hits(w, *pos, hw, h);
        if hs.is_empty() {
            return false;
        }
        let half = if axis == 1 { 0.0 } else { hw };
        if by > 0.0 {
            // On recule jusqu'a la face la plus proche ; le corps commence a `pos - half` (ou aux pieds).
            let wall = hs.iter().map(|b| b[axis]).fold(f64::INFINITY, f64::min);
            let size = if axis == 1 { h } else { hw };
            pos[axis] = (wall - size - EPS).min(pos[axis]);
        } else {
            let wall = hs.iter().map(|b| b[axis + 3]).fold(f64::NEG_INFINITY, f64::max);
            pos[axis] = (wall + half + if axis == 1 { 0.0 } else { EPS }).max(pos[axis]);
        }
        vel[axis] = 0.0;
        true
    }

    /// Deplace le corps de `vel * dt`, axe par axe, en s'arretant contre les blocs ; au sol, il franchit tout
    /// seul ce qui ne depasse pas `step`.
    pub fn move_body(w: &impl BlockSource, pos: &mut DVec3, vel: &mut DVec3, hw: f64, h: f64, step: f64, dt: f64) -> MoveResult {
        let mut res = MoveResult { on_ground: false, hit_wall: false };
        let dist = vel.abs().max_element() * dt;
        let steps = (dist / 0.4).ceil().max(1.0) as i32;
        let sdt = dt / steps as f64;
        for _ in 0..steps {
            let falling = vel.y < 0.0;
            let y0 = pos.y;
            if slide(w, pos, vel, hw, h, 1, vel.y * sdt) && falling {
                res.on_ground = true;
            }
            // Sur un ashiba, sauf a se baisser.
            if falling && !w.descending() {
                if let Some(top) = ashiba_floor(w, y0, *pos, hw) {
                    pos.y = top;
                    vel.y = 0.0;
                    res.on_ground = true;
                }
            }
            let grounded = res.on_ground || overlaps(w, *pos - DVec3::Y * 0.02, hw, h);
            let (from, before) = (*pos, *vel);
            let (dx, dz) = (vel.x * sdt, vel.z * sdt);
            let bx = slide(w, pos, vel, hw, h, 0, dx);
            let bz = slide(w, pos, vel, hw, h, 2, dz);
            if (bx || bz) && step > 0.0 && grounded {
                // Une marche : on essaie le meme pas, souleve, puis on redescend sur ce qu'on a franchi.
                let (mut p, mut v) = (from, before);
                let lift = (1..=6).map(|k| step * k as f64 / 6.0).take_while(|y| !overlaps(w, from + DVec3::Y * *y, hw, h)).last();
                if let Some(lift) = lift {
                    p.y += lift;
                    let sx = slide(w, &mut p, &mut v, hw, h, 0, dx);
                    let sz = slide(w, &mut p, &mut v, hw, h, 2, dz);
                    let mut down = DVec3::new(0.0, -1.0, 0.0);
                    slide(w, &mut p, &mut down, hw, h, 1, -lift);
                    let gain = |q: DVec3| (q.x - from.x).powi(2) + (q.z - from.z).powi(2);
                    if p.y > from.y + 1e-6 && gain(p) > gain(*pos) + 1e-9 {
                        *pos = p;
                        vel.x = if sx { 0.0 } else { before.x };
                        vel.z = if sz { 0.0 } else { before.z };
                        res.on_ground = true;
                        res.hit_wall |= sx || sz;
                        continue;
                    }
                }
            }
            res.hit_wall |= bx || bz;
        }
        res
    }

    /// Un pas de simulation d'un objet au sol ; identique sur le client et le serveur.
    pub fn step_drop(w: &impl BlockSource, pos: &mut DVec3, vel: &mut DVec3, dt: f64) {
        vel.y = (vel.y - super::G * dt).max(-40.0);
        let r = move_body(w, pos, vel, 0.125, 0.25, 0.0, dt);
        // Sur la glace, il file (une pierre de curling y fait quinze blocs).
        let glace = r.on_ground && w.cell(pos.x.floor() as i32, (pos.y - 0.1).floor() as i32, pos.z.floor() as i32).is_some_and(|c| crate::suisse::montagne::glace(c.0));
        let k = if glace { 1.0 - super::FROTTE_GLACE * dt } else if r.on_ground { (1.0 - 8.0 * dt).max(0.0) } else { (1.0 - 0.5 * dt).max(0.0) };
        vel.x *= k;
        vel.z *= k;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le courant va de la source vers l'eau plus basse ; une chute le long d'un mur tire vers le bas.
    #[test]
    fn current_flows_down_the_slope() {
        struct Stream;
        impl BlockSource for Stream {
            fn cell(&self, x: i32, y: i32, _z: i32) -> Option<(B, u8)> {
                Some(match (x, y) {
                    (_, y) if y < 0 => (blocks::STONE, 0),
                    (0, 0) => (blocks::WATER, 0),
                    (1, 0) => (blocks::WATER, 1),
                    (2, 0) => (blocks::WATER, 2),
                    (5, 0) => (blocks::WATER, 8),
                    (6, 0) => (blocks::STONE, 0),
                    _ => (blocks::AIR, 0),
                })
            }
        }
        let f = fluid_flow(&Stream, 1, 0, 0);
        assert!(f.x > 0.3 && f.y.abs() < 1e-9, "{f:?}");
        assert!(fluid_flow(&Stream, 5, 0, 0).y < -0.9);
        assert_eq!(fluid_flow(&Stream, 9, 0, 0), DVec3::ZERO);
    }

    /// La chute d'un homme : quinze metres en une seconde trois quarts, deux cents kilometres a l'heure au plus.
    #[test]
    fn un_corps_tombe_comme_en_vrai() {
        let (mut v, mut y, mut t, dt) = (0.0, 0.0, 0.0, 1.0 / 120.0);
        while y > -15.0 {
            let (fin, mi) = tombe(v, G, LIMITE, dt);
            (v, y, t) = (fin, y + mi * dt, t + dt);
        }
        assert!((t - 1.76f64).abs() < 0.05, "{t} s");
        for _ in 0..6000 {
            v = tombe(v, G, LIMITE, dt).0;
        }
        assert!((v + LIMITE).abs() < 0.5, "{v} m/s");
        // Un saut : un demi-metre.
        assert!((SAUT * SAUT / (2.0 * G) - 0.5).abs() < 0.01);
        assert!(mal_de_chute(2.4) == 0.0 && mal_de_chute(4.0) < 3.0 && mal_de_chute(16.0) > 20.0);
    }

    /// Un corps flotte a peine ; en nageant, il tient la tete hors de l'eau ; charge de fer, il coule.
    #[test]
    fn archimede() {
        let equilibre = |rho: f64, lest: f64, nage: f64| (0..=1000).map(|k| k as f64 / 1000.0).find(|f| flotte(*f, rho, lest, nage) >= 0.0);
        let repos = equilibre(1.0, 0.0, 0.0).expect("il flotte");
        assert!((0.94..1.0).contains(&repos), "{repos}");
        let nage = equilibre(1.0, 0.0, 1.0).unwrap() * 1.8;
        assert!((1.35..1.55).contains(&nage), "la surface a {nage} m des pieds, les yeux a 1,62");
        assert!(equilibre(1.0, 40.0, 0.0).is_none(), "charge, il coule");
        assert!(equilibre(1.0, 60.0, 1.0).is_none(), "et trop charge, meme en nageant");
        assert!(equilibre(2.6, 0.0, 0.0).unwrap() < 0.45, "la lave porte");
        assert!(patauge(0.05) > 0.98 && patauge(1.0) < 0.35);
    }

    /// Bassin : sol plein sous y = 0, berge pleine pour x >= 1 jusqu'a y = 1.
    struct Pool;
    impl BlockSource for Pool {
        fn cell(&self, x: i32, y: i32, _z: i32) -> Option<(B, u8)> {
            Some((if y < 0 || (x >= 1 && y < 1) { blocks::STONE } else { blocks::AIR }, 0))
        }
    }

    /// Reproduit la nage du client : on maintient "avancer" et "sauter" contre la berge.
    #[test]
    fn swimmer_climbs_out_onto_the_bank() {
        let surface = 0.875;
        let (mut pos, mut vel) = (Vec3::new(0.5, 0.0, 0.5), Vec3::ZERO);
        let mut hit_wall = false;
        let dt: f32 = 1.0 / 60.0;
        for _ in 0..240 {
            let in_water = pos.x < 1.0 && (pos.y + 0.1 < surface || pos.y + 1.2 < surface);
            vel.x += (4.3 * 0.55 - vel.x) * (14.0 * dt).min(1.0);
            if in_water {
                vel.y = (vel.y - 8.0 * dt).max(-3.0);
                vel.y = (vel.y + 30.0 * dt).min(4.0);
                if hit_wall {
                    vel.y = 7.0;
                }
            } else {
                vel.y = (vel.y - 28.0 * dt).max(-60.0);
            }
            let r = move_body(&Pool, &mut pos, &mut vel, 0.3, 1.8, 0.0, dt);
            hit_wall = r.hit_wall;
        }
        assert!(pos.x > 1.3 && pos.y >= 0.999, "le nageur est reste dans l'eau : {pos:?}");
    }

    /// Un petit monde : sol plein sous y = 0, et les blocs donnes.
    struct Grid(Vec<([i32; 3], B, u8)>);
    impl BlockSource for Grid {
        fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
            if y < 0 {
                return Some((blocks::STONE, 0));
            }
            Some(self.0.iter().find(|(p, _, _)| *p == [x, y, z]).map_or((blocks::AIR, 0), |(_, b, m)| (*b, *m)))
        }
    }

    /// On marche vers +X pendant deux secondes, en sautant si `jump` ; renvoie la position atteinte.
    fn walk(w: &Grid, jump: bool) -> Vec3 {
        let (mut pos, mut vel) = (Vec3::new(0.5, 0.0, 0.5), Vec3::ZERO);
        let dt: f32 = 1.0 / 60.0;
        let mut ground = true;
        for _ in 0..120 {
            vel.x = 4.3;
            // Le saut et la chute du joueur (client) : un bloc et quart de haut.
            vel.y = if jump && ground { 9.2474 } else { -78.4 + (vel.y + 78.4) * 0.98f32.powf(20.0 * dt) };
            let r = move_body(w, &mut pos, &mut vel, 0.3, 1.8, STEP as f32, dt);
            ground = r.on_ground;
        }
        pos
    }

    #[test]
    fn walks_up_slabs_and_stairs_but_not_fences_or_blocks() {
        // Un chemin de demi-blocs : on y monte sans sauter.
        let p = walk(&Grid((2..14).map(|x| ([x, 0, 0], blocks::STONE_SLAB, 0)).collect()), false);
        assert!(p.x > 3.0 && (p.y - 0.5).abs() < 0.01, "demi-bloc : {p:?}");
        // Une marche puis une terrasse a sa hauteur : l'escalier se gravit en marchant.
        let mut v = vec![([2, 0, 0], blocks::STONE_STAIRS, 0)];
        v.extend((3..14).map(|x| ([x, 0, 0], blocks::STONE, 0)));
        let p = walk(&Grid(v), false);
        assert!(p.x > 4.0 && (p.y - 1.0).abs() < 0.01, "marche : {p:?}");
        // Un bloc plein arrete qui marche, pas qui saute.
        let wall = Grid(vec![([2, 0, 0], blocks::STONE, 0)]);
        assert!(walk(&wall, false).x < 1.8);
        assert!(walk(&wall, true).x > 3.0);
        // Une palissade arrete meme qui saute ; un kakine de bois aussi, seul ou relie a ses voisins.
        let fence = Grid(vec![([2, 0, 0], blocks::PALISADE, 0)]);
        let p = walk(&fence, true);
        assert!(p.x < 2.4, "palissade franchie : {p:?}");
        let kakine = crate::woods::fence(crate::woods::SUGI);
        let row = Grid((-1..=1).map(|z| ([2, 0, z], kakine, 0)).collect());
        let p = walk(&row, true);
        assert!(p.x < 2.4, "kakine franchi : {p:?}");
        // Un kido ferme en travers du chemin arrete de meme ; ouvert, on passe sans sauter.
        let kido = crate::woods::gate(crate::woods::SUGI);
        let east = 0 << blocks::DOOR_FACING;
        let p = walk(&Grid(vec![([2, 0, 0], kido, east)]), true);
        assert!(p.x < 2.4, "kido ferme franchi : {p:?}");
        let p = walk(&Grid(vec![([2, 0, 0], kido, east | blocks::DOOR_OPEN)]), false);
        assert!(p.x > 3.0, "kido ouvert : {p:?}");
        // Un escalier qui tourne : la marche en coin sortant ne garde qu'un quart, on la contourne de plain-pied.
        let stairs = crate::woods::stairs(crate::woods::SUGI);
        let corner = Grid(vec![([2, 0, 0], stairs, 3), ([2, 0, -1], stairs, 1)]);
        let near = |dx: i32, dz: i32| corner.cell(2 + dx, 0, dz).unwrap();
        assert_eq!(blocks::stair_form(3, &near), blocks::STAIR_OUTER_LEFT);
        // Une natte se franchit sans y penser, et l'on reste dessus.
        let p = walk(&Grid(vec![([2, 0, 0], blocks::TATAMI, 0), ([3, 0, 0], blocks::TATAMI, 0)]), false);
        assert!(p.x > 3.0, "tatami : {p:?}");
    }
}

#[cfg(test)]
mod raccourci {
    use crate::blocks;

    /// Le raccourci des cubes pleins (`hits`) donne exactement la boite de `blocks::boxes_in`, pour chaque bloc.
    #[test]
    fn les_cubes_pleins_ont_la_boite_entiere() {
        for b in 0..crate::registre::PAYS {
            if blocks::shape(b) != blocks::Shape::Cube || matches!(b, blocks::CACTUS | blocks::DORO | blocks::KAMA | blocks::SNOW_LAYER | crate::tsuika::MICHI) {
                continue;
            }
            for m in [0u8, 1, 7, 15, 255] {
                if blocks::solid(b, m) {
                    assert_eq!(blocks::boxes_in(b, m, true, |_, _| (blocks::AIR, 0)), vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]], "bloc {b} m {m}");
                }
            }
        }
    }
}

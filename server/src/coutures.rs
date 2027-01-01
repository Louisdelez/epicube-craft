//! Lots J1 a J3 du plan de la Terre (`docs/plan-terre/07-jeu-et-service.md`) : vivre par-dessus les coutures. Le monde plat
//! de la Terre est fait de pieces (six faces, neuf couches, un coeur) qui se lisent un peu au-dela de leurs bords. Tout ce
//! qui bouge se tient dans la grille du joueur le plus proche : poursuites, chemins, coups et projectiles y marchent sans
//! rien savoir des coutures. Chacun recoit les places dans sa propre grille (`Client::send`), et agit sur un bloc dans la
//! grille de la vraie case (`Server::depuis`). Un bloc, lui, ne vit que dans une seule grille a la fois (`World::vit`).
use super::*;
use crate::mobs::Mob;
use shared::planete::globe::{self, Passage};

pub(crate) type Piece = (usize, usize);

/// Un corps qui change de grille : ce que deviennent les lieux et les directions qu'il garde en memoire.
pub(crate) struct Couture {
    vers: Piece,
    m: glam::DMat3,
}

impl Couture {
    pub(crate) fn de(t: &Passage) -> Couture {
        Couture { vers: globe::piece(t.pos), m: t.m }
    }

    /// Une direction tourne ; un lieu se lit dans l'autre grille. Aucun lieu de la Terre n'est a moins de mille blocs de
    /// l'origine du monde plat, sinon en pleine mer.
    fn tourner(&self, v: Vec3) -> Vec3 {
        if v.length_squared() < 1.0e6 {
            self.m * v
        } else {
            globe::vers_piece(v, self.vers).map_or(v, |t| t.pos)
        }
    }
}

/// Ce qui se souvient de lieux les relit dans la nouvelle grille.
pub(crate) trait Suit {
    fn suit(&mut self, c: &Couture);
}

macro_rules! sans_lieu {
    ($($t:ty),*) => { $(impl Suit for $t { fn suit(&mut self, _: &Couture) {} })* };
}
sans_lieu!(bool, u8, u32, u64, i32, f64);

impl Suit for Vec3 {
    fn suit(&mut self, c: &Couture) {
        *self = c.tourner(*self);
    }
}
impl Suit for [i32; 3] {
    fn suit(&mut self, c: &Couture) {
        let v = c.tourner(Vec3::new(self[0] as f64 + 0.5, self[1] as f64 + 0.5, self[2] as f64 + 0.5));
        *self = [v.x.floor() as i32, v.y.floor() as i32, v.z.floor() as i32];
    }
}
impl<T: Suit> Suit for Option<T> {
    fn suit(&mut self, c: &Couture) {
        if let Some(v) = self {
            v.suit(c);
        }
    }
}
impl<T: Suit> Suit for Vec<T> {
    fn suit(&mut self, c: &Couture) {
        for v in self {
            v.suit(c);
        }
    }
}
impl<A: Suit, B: Suit> Suit for (A, B) {
    fn suit(&mut self, c: &Couture) {
        self.0.suit(c);
        self.1.suit(c);
    }
}
impl<A: Suit, B: Suit, C: Suit> Suit for (A, B, C) {
    fn suit(&mut self, c: &Couture) {
        self.0.suit(c);
        self.1.suit(c);
        self.2.suit(c);
    }
}
impl<A: Suit, B: Suit, C: Suit, D: Suit> Suit for (A, B, C, D) {
    fn suit(&mut self, c: &Couture) {
        self.0.suit(c);
        self.1.suit(c);
        self.2.suit(c);
        self.3.suit(c);
    }
}

/// `suit!(Genre: champ, champ)` : ces champs gardent des lieux ou des directions.
macro_rules! suit {
    ($t:ty: $($f:ident),+) => {
        impl crate::coutures::Suit for $t {
            fn suit(&mut self, c: &crate::coutures::Couture) {
                $(crate::coutures::Suit::suit(&mut self.$f, c);)+
            }
        }
    };
}
pub(crate) use suit;

/// Loin de toute couture, rien a faire : la plupart des corps, a chaque tick.
fn pres(p: Vec3) -> bool {
    globe::pres_du_bord([(p.x.floor() as i32) >> 4, (p.y.floor() as i32) >> 4, (p.z.floor() as i32) >> 4])
}

fn cle(p: [i32; 3]) -> [i32; 3] {
    p.map(|v| v >> 4)
}

/// Le passage de `p` dans cette piece ; aucun s'il y est deja, ou s'il en est loin.
fn passage(p: Vec3, vers: Piece) -> Option<Passage> {
    if globe::piece(p) == vers {
        return None;
    }
    globe::vers_piece(p, vers)
}

/// Ce qu'un message devient dans la grille de celui qui le recoit.
pub(crate) fn traduire(msg: &mut ServerMsg, vers: Piece) {
    if let ServerMsg::Sound { pos, .. } = msg {
        let p = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        if let Some(t) = passage(p, vers) {
            *pos = [t.pos.x.floor() as i32, t.pos.y.floor() as i32, t.pos.z.floor() as i32];
        }
        return;
    }
    if let ServerMsg::EnginPos { pose, .. } = msg {
        return tourner_la_pose(pose, vers);
    }
    if let ServerMsg::Engin(e) = msg {
        return tourner_la_pose(&mut e.pose, vers);
    }
    let Some((pos, vel, yaw)) = msg.lieu() else { return };
    let Some(t) = passage(Vec3::from(*pos), vers) else { return };
    *pos = t.pos.to_array();
    if let Some(v) = vel {
        *v = (t.m * Vec3::from(*v)).to_array();
    }
    if let Some(y) = yaw {
        *y = t.lacet(*y);
    }
}

/// Un engin, lu dans la grille d'une autre piece : sa place, son orientation et ses vitesses.
fn tourner_la_pose(pose: &mut shared::proto::PoseVue, vers: Piece) {
    let Some(t) = passage(Vec3::from(pose.ou), vers) else { return };
    pose.ou = t.pos.to_array();
    // Les deux grilles ne sont pas tout a fait d'equerre l'une pour l'autre : on n'en garde que la rotation.
    let y = t.m.y_axis.normalize();
    let x = (t.m.x_axis - y * t.m.x_axis.dot(y)).normalize();
    let m = glam::DMat3::from_cols(x, y, x.cross(y));
    let [w, a, b, c] = pose.q.map(|v| v as f64);
    let q = glam::DQuat::from_mat3(&m) * glam::DQuat::from_xyzw(a, b, c, w);
    pose.q = [q.w as f32, q.x as f32, q.y as f32, q.z as f32];
    for v in [&mut pose.v, &mut pose.w] {
        *v = (m * Vec3::new(v[0] as f64, v[1] as f64, v[2] as f64)).to_array().map(|x| x as f32);
    }
}

impl Client {
    /// La grille ou il se voit : celle de sa piece, meme pendant qu'on le fait agir dans une autre (`Server::depuis`).
    pub(crate) fn sa_grille(&self) -> Piece {
        self.grille.unwrap_or_else(|| globe::piece(Vec3::from(self.pos)))
    }

    /// Un lieu, lu dans la grille ou il se tient : de quoi mesurer une distance.
    pub(crate) fn chez_lui(&self, p: Vec3) -> Vec3 {
        if !shared::terre::globe(self.dim) {
            return p;
        }
        lu_de(p, Vec3::from(self.pos))
    }

    /// Combien il y a de ses pieds a ce lieu, ou qu'il soit.
    pub(crate) fn loin_de(&self, p: Vec3) -> f64 {
        self.chez_lui(p).distance(Vec3::from(self.pos))
    }
}

/// Un lieu de la Terre, lu dans la grille ou se tient `de` ; tel quel s'il en est loin.
pub(crate) fn lu_de(p: Vec3, de: Vec3) -> Vec3 {
    passage(p, globe::piece(de)).map_or(p, |t| t.pos)
}

impl World {
    /// Cette case vit-elle ici ? Pres d'une couture, la meme vraie case se lit a plusieurs places du monde plat ; ses
    /// reactions (l'eau, le sable, la pousse) n'en suivent qu'une : la vraie, si un joueur l'a chargee, sinon la premiere
    /// de celles qu'on voit.
    pub(crate) fn vit(&self, p: [i32; 3]) -> bool {
        !shared::terre::globe(self.dim) || !globe::pres_du_bord(cle(p)) || self.place_vivante(p) == Some(p)
    }

    /// La place ou vit cette case ; None si personne ne la voit.
    pub(crate) fn place_vivante(&self, p: [i32; 3]) -> Option<[i32; 3]> {
        let v = globe::bloc(p)?;
        // Un cube charge mais que personne ne voit (le temps d'une ecriture) ne compte que faute de mieux.
        let vue = |q: &[i32; 3]| self.cubes.vus.contains(&cle(*q));
        if vue(&v) {
            return Some(v);
        }
        let r = globe::reflets(v);
        r.iter().copied().filter(vue).min().or_else(|| self.cube_charge(cle(v)).then_some(v)).or_else(|| r.into_iter().filter(|q| self.cube_charge(cle(*q))).min())
    }

    /// Les cases autour de `p` dans toutes les grilles ou on la lit, `d` plus loin : l'eau qui vient d'une grille compte
    /// dans l'autre, sinon elle s'y tarirait et reviendrait sans fin.
    pub(crate) fn autour(&self, p: [i32; 3]) -> Vec<[i32; 3]> {
        if !shared::terre::globe(self.dim) || !globe::pres_du_bord(cle(p)) {
            return vec![p];
        }
        let Some(v) = globe::bloc(p) else { return vec![p] };
        let mut l = vec![p];
        l.extend(std::iter::once(v).chain(globe::reflets(v)).filter(|q| *q != p && self.cube_charge(cle(*q))));
        l
    }
}

/// Jusqu'ou un joueur tient dans sa grille ce qui l'entoure, en blocs.
const AUTOUR_DE_LUI: f64 = 192.0;

impl Mob {
    pub(crate) fn changer_de_grille(&mut self, t: &Passage) {
        let c = Couture::de(t);
        self.suivre(&c);
        (self.pos, self.vel, self.yaw) = (t.pos, t.m * self.vel, t.lacet(self.yaw));
    }
}

impl Server {
    /// Chacun dans la grille du joueur le plus proche ; loin de tous, ce qui passe un bord change de piece comme un joueur.
    pub(crate) fn tick_coutures(&mut self) {
        if !shared::terre::globe(self.dim) {
            return;
        }
        let dim = self.dim;
        if self.tick % 10 == 0 || self.world.cubes.vus.is_empty() {
            self.world.cubes.vus = self.clients.values().filter(|c| c.dim == dim && pres(Vec3::from(c.pos))).flat_map(|c| c.cubes.iter().filter(|k| globe::pres_du_bord(**k)).copied()).collect();
        }
        let joueurs: Vec<(u32, Vec3, Vec3, Piece)> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && c.dim == dim && pres(Vec3::from(c.pos)))
            .map(|(id, c)| (*id, Vec3::from(c.pos), globe::monde(Vec3::from(c.pos)), globe::piece(Vec3::from(c.pos))))
            .collect();
        // `tient` : de combien sa grille d'a present l'emporte, pour qu'une bete entre deux joueurs n'en change pas sans cesse.
        let choisir = |p: Vec3, tient: f64| -> Option<Passage> {
            if !pres(p) {
                return None;
            }
            let (w, ici) = (globe::monde(p), globe::piece(p));
            let mut le_plus_pres: Option<(f64, Piece)> = None;
            for j in &joueurs {
                let d = (j.2 - w).length() + if j.3 == ici { 0.0 } else { tient };
                if d <= AUTOUR_DE_LUI && le_plus_pres.is_none_or(|b| d < b.0) {
                    le_plus_pres = Some((d, j.3));
                }
            }
            match le_plus_pres {
                Some((_, piece)) => passage(p, piece),
                None => globe::traverser(p, 4.0),
            }
        };
        // Un vehicule suit son conducteur ; ses passagers le suivent.
        let conduits: HashMap<u32, Piece> = self
            .mobs
            .iter()
            .filter_map(|m| {
                let c = m.ride.seats.iter().find_map(|s| if let crate::bateau::Seat::Player(p) = s { self.clients.get(p) } else { None })?;
                Some((m.id, globe::piece(Vec3::from(c.pos))))
            })
            .collect();
        for m in self.mobs.iter_mut() {
            let t = match m.seat.or(Some(m.id)).and_then(|v| conduits.get(&v)) {
                Some(piece) => passage(m.pos, *piece),
                None => choisir(m.pos, 6.0),
            };
            if let Some(t) = t {
                m.changer_de_grille(&t);
            }
        }
        for d in &mut self.drops {
            if let Some(t) = choisir(d.pos, 0.0) {
                (d.pos, d.vel) = (t.pos, t.m * d.vel);
            }
        }
        for o in &mut self.world.orbs {
            if let Some(t) = choisir(o.pos, 0.0) {
                (o.pos, o.vel) = (t.pos, t.m * o.vel);
            }
        }
        for n in &mut self.world.clouds {
            if let Some(t) = choisir(n.pos, 6.0) {
                n.pos = t.pos;
            }
        }
        for f in &mut self.world.falling {
            if let Some(t) = choisir(f.pos, 6.0) {
                f.top += t.pos.y - f.pos.y;
                (f.pos, f.vel) = (t.pos, t.m * f.vel);
            }
        }
        for p in &mut self.projs {
            if let Some(t) = choisir(p.pos, 6.0) {
                p.changer_de_grille(&t);
            }
        }
        for r in &mut self.rockets {
            if let Some(t) = choisir(r.pos, 6.0) {
                (r.pos, r.vel) = (t.pos, t.m * r.vel);
            }
        }
        // Le flotteur reste au bout de la ligne de son pecheur.
        for c in self.clients.values_mut().filter(|c| c.dim == dim) {
            let ici = globe::piece(Vec3::from(c.pos));
            if let Some(h) = c.fishing.as_mut() {
                if let Some(t) = passage(h.pos, ici) {
                    (h.pos, h.vel) = (t.pos, t.m * h.vel);
                }
            }
        }
    }

    /// Cette bete dans la grille de ce joueur, avant qu'il la frappe ou s'en occupe.
    pub(crate) fn amener(&mut self, id: u32, mob: u32) {
        if !shared::terre::globe(self.dim) {
            return;
        }
        let Some(ici) = self.clients.get(&id).map(|c| globe::piece(Vec3::from(c.pos))) else { return };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            if let Some(t) = passage(m.pos, ici) {
                m.changer_de_grille(&t);
            }
        }
    }

    /// Le geste d'un joueur sur une case lue au-dela d'une couture se fait dans la grille de la vraie case : les coffres,
    /// les fours, les panneaux n'ont qu'une adresse. Rend la grille, et le geste lu dans cette grille.
    pub(crate) fn geste_vrai(&self, id: u32, msg: &mut ClientMsg) -> Option<Piece> {
        let c = self.clients.get(&id).filter(|c| c.ready && shared::terre::globe(c.dim))?;
        let ici = globe::piece(Vec3::from(c.pos));
        let (p, place) = match msg {
            ClientMsg::Dig { pos } | ClientMsg::Ouvrage { pos, .. } | ClientMsg::Poste { pos, .. } | ClientMsg::Mesure { pos } | ClientMsg::Touches { pos, .. } | ClientMsg::SignText { pos, .. } | ClientMsg::Hinagata { pos, .. } | ClientMsg::Kumiki { pos, .. } | ClientMsg::Kensa { pos, .. } | ClientMsg::Shiken { pos, .. } => (pos, None),
            ClientMsg::Meirei { pos: Some(pos), .. } => (pos, None),
            ClientMsg::Use { target: Some((pos, place)), .. } | ClientMsg::Tas { target: (pos, place), .. } => (pos, Some(place)),
            _ => return None,
        };
        if !globe::pres_du_bord(cle(*p)) {
            return None;
        }
        let v = globe::bloc(*p)?;
        let milieu = |q: [i32; 3]| Vec3::new(q[0] as f64 + 0.5, q[1] as f64 + 0.5, q[2] as f64 + 0.5);
        let la = globe::piece(milieu(v));
        if la == ici {
            return None;
        }
        if let Some(q) = place {
            // La face visee, tournee avec la grille.
            let n = Vec3::new((q[0] - p[0]) as f64, (q[1] - p[1]) as f64, (q[2] - p[2]) as f64);
            let n = globe::vers_piece(milieu(*p), la)?.m * n;
            let a = n.abs();
            let n = if a.x >= a.y && a.x >= a.z { [n.x.signum() as i32, 0, 0] } else if a.y >= a.z { [0, n.y.signum() as i32, 0] } else { [0, 0, n.z.signum() as i32] };
            if *q != *p {
                *q = [v[0] + n[0], v[1] + n[1], v[2] + n[2]];
            } else {
                *q = v;
            }
        }
        *p = v;
        Some(la)
    }

    /// `f`, pendant que ce joueur se tient dans la grille de cette piece ; puis il revient dans la sienne.
    pub(crate) fn depuis(&mut self, id: u32, la: Piece, f: impl FnOnce(&mut Server)) {
        let Some(c) = self.clients.get_mut(&id) else { return };
        let (pos, prev, yaw, pitch, pic) = (c.pos, c.prev, c.yaw, c.pitch, c.fall_peak);
        let Some(t) = passage(Vec3::from(pos), la) else { return f(self) };
        c.grille = Some(globe::piece(Vec3::from(pos)));
        (c.pos, c.prev) = (t.pos.to_array(), t.pos.to_array());
        (c.yaw, c.pitch, _) = t.regard(yaw, pitch);
        c.fall_peak += t.pos.y - pos[1];
        let (y, p, passe) = (c.yaw, c.pitch, c.pos);
        // Les vrais cubes autour de lui : ils restent charges tant qu'il est la.
        let k = [(passe[0].floor() as i32) >> 4, (passe[1].floor() as i32) >> 4, (passe[2].floor() as i32) >> 4];
        for i in 0..27 {
            let q = [k[0] + i % 3 - 1, k[1] + i / 3 % 3 - 1, k[2] + i / 9 - 1];
            self.world.charger_cube(q);
            self.world.cubes.tenus.insert(q, self.tick);
        }
        f(self);
        let Some(c) = self.clients.get_mut(&id) else { return };
        c.grille = None;
        // Le geste l'a envoye ailleurs : il y reste.
        if c.pos == passe {
            (c.pos, c.prev, c.fall_peak) = (pos, prev, pic);
        }
        if (c.yaw, c.pitch) == (y, p) {
            (c.yaw, c.pitch) = (yaw, pitch);
        }
    }
}

#[cfg(test)]
#[path = "coutures_essais.rs"]
mod essais;

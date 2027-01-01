//! Ce que tient un rangement, a sa vraie taille : un coffre d'un metre ouvert en coupe, et dedans chaque unite a sa place, posee sur ce
//! qui est deja la (`shared::rangement`). Rien n'y est compte d'un chiffre ni retreci : on voit ce qu'il y a, et la place qui reste.
use super::chose::{poser, Pose as Facon, Vitrine};
use super::meca::{uni, Mat, Meca};
use crate::fenetres::{mot, mots};
use crate::gfx::Vtx;
use crate::vues::Lot;
use glam::{Mat4, Quat, Vec3};
use shared::items::{Id, Slot, Stack};
use shared::rangement::{self as rg, Dedans, Pose, Refus};
use std::collections::HashMap;
use std::sync::Arc;

/// Unites de la scene par metre.
pub const METRE: f32 = 20.0;

/// Un chargement : son creux, ce qu'il tient, ou est le milieu de son fond.
#[derive(Clone, PartialEq)]
pub struct Charge {
    pub d: Dedans,
    pub l: Vec<Slot>,
    pub ou: Vec3,
}
/// Ce que l'on retient d'un chargement tant qu'il ne change pas.
#[derive(Default)]
pub struct Tas {
    pour: Option<Charge>,
    tours: usize,
    pub poses: Vec<Pose>,
    /// Combien n'ont plus de place : d'un coffre d'avant, trop plein.
    pub dehors: u32,
    pub lot: Option<Lot>,
    formes: HashMap<(Id, u64, [u32; 3], u8), Arc<Vec<Vtx>>>,
    /// Ce qui coule : la case, sa masse.
    nappes: Vec<(usize, crate::tas::Nappe)>,
    essai: Option<(Id, u64, Result<Pose, Refus>)>,
}
impl Tas {
    /// Se refait si le chargement change.
    pub fn suivre(&mut self, c: &Charge, v: &mut Vitrine) {
        let meme = self.pour.as_ref() == Some(c);
        if meme && self.tours == v.tours {
            return;
        }
        if self.tours != v.tours {
            self.formes.clear();
        }
        if !meme {
            (self.poses, self.dehors) = rg::arrimer(&c.d, &c.l);
            self.essai = None;
        }
        (self.pour, self.tours) = (Some(c.clone()), v.tours);
        let mut plein: Vec<Vtx> = Vec::new();
        for (k, p) in self.poses.clone().iter().enumerate().filter(|p| p.1.vue) {
            let Some(st) = c.l.get(p.case as usize).copied().flatten() else { continue };
            if coule(&st) {
                continue;
            }
            let forme = self.forme(v, &st, p.boite, if st.id == shared::apport::CHUTE { (k % 5) as u8 } else { 0 });
            // Deux choses qui se touchent ne se confondent pas : un cheveu les separe.
            let m = Mat4::from_translation(c.ou + Vec3::from(p.ou) * METRE) * Mat4::from_rotation_y(p.tour) * Mat4::from_scale(Vec3::splat(0.985));
            plein.extend(forme.iter().map(|q| Vtx { pos: m.transform_point3(Vec3::from(q.pos)).to_array(), ..*q }));
        }
        // Ce qui coule ne fait qu'une masse.
        self.nappes.clear();
        for (k, st) in c.l.iter().enumerate().filter_map(|(k, s)| Some((k, (*s)?))).filter(|x| coule(&x.1)) {
            let l: Vec<(Vec3, Vec3)> = self.poses.iter().filter(|p| p.case as usize == k).map(|p| (c.ou + Vec3::from(p.ou) * METRE, Vec3::from(p.boite) * METRE / 2.0)).collect();
            let coin = Vec3::new(c.d.dims[0] as f32, 0.0, c.d.dims[2] as f32) * (METRE / 2.0 * 0.995);
            let nappe = crate::tas::Nappe::couler(&l, c.ou - coin, c.ou + coin, c.d.rond, METRE, self.nappes.last().map(|x| &x.1));
            nappe.dessiner(&mut plein, &shared::portage::matiere(&st).0, METRE, [255; 4]);
            self.nappes.push((k, nappe));
        }
        self.lot = Some(crate::scene::lot((plein, Vec::new())));
    }

    /// Une unite dans sa boite : son vrai dessin, couche comme elle est rangee.
    fn forme(&mut self, v: &mut Vitrine, st: &Stack, boite: [f32; 3], tour: u8) -> Arc<Vec<Vtx>> {
        let cle = (st.id, st.art, boite.map(|x| (x * 1e4) as u32), tour);
        if let Some(f) = self.formes.get(&cle) {
            return f.clone();
        }
        let f = Arc::new(dans_sa_boite(v, st, boite, tour));
        if self.formes.len() > 600 {
            self.formes.clear();
        }
        self.formes.insert(cle, f.clone());
        f
    }

    /// Ou irait une unite de plus, ou pourquoi elle n'entre pas.
    pub fn essayer(&mut self, c: &Charge, st: &Stack) -> Result<Pose, Refus> {
        if let Some((id, art, r)) = &self.essai {
            if (*id, *art) == (st.id, st.art) {
                return *r;
            }
        }
        let r = rg::placer(&c.d, &c.l, st);
        self.essai = Some((st.id, st.art, r));
        r
    }

    /// L'unite que touche ce rayon : la plus proche.
    pub fn viser(&self, ou: Vec3, oeil: Vec3, vers: Vec3) -> Option<usize> {
        let mut mieux: Option<(f32, usize)> = None;
        for (case, nappe) in &self.nappes {
            if let Some((t, k)) = nappe.toucher(oeil, vers).zip(self.poses.iter().position(|p| p.case as usize == *case)).filter(|(t, _)| mieux.is_none_or(|m| *t < m.0)) {
                mieux = Some((t, k));
            }
        }
        for (k, p) in self.poses.iter().enumerate().filter(|x| x.1.vue && !self.nappes.iter().any(|n| n.0 == x.1.case as usize)) {
            let q = Quat::from_rotation_y(-p.tour);
            let (o, d) = (q * (oeil - ou - Vec3::from(p.ou) * METRE), q * vers);
            let h = Vec3::from(p.boite) * METRE;
            // (Une bille se vise a un demi-centimetre pres.)
            let g = Vec3::splat(0.12);
            let (a, b) = (Vec3::new(-h.x / 2.0, 0.0, -h.z / 2.0) - g, Vec3::new(h.x / 2.0, h.y, h.z / 2.0) + g);
            let (t0, t1) = ((a - o) / d, (b - o) / d);
            let (entre, sort) = (t0.min(t1).max_element(), t0.max(t1).min_element());
            if entre <= sort && sort > 0.0 && mieux.is_none_or(|m| entre < m.0) {
                mieux = Some((entre, k));
            }
        }
        mieux.map(|m| m.1)
    }
}

/// Une charge de terre, de sable.
pub fn coule(st: &Stack) -> bool {
    st.id == shared::apport::CHUTE && crate::tas::coule(&shared::portage::matiere(st).0)
}
/// Un seau de bois cercle, et ce qu'il y a dedans ; son anse couchee sur le bord. `h` : la moitie de ses cotes.
fn seau(d: &mut Meca, st: &Stack, h: Vec3) {
    use shared::items as it;
    let (r, y) = (h.x.min(h.z), h.y * 2.0);
    let (bas, e) = (r * 0.78, r * 0.09);
    let (bois, fer) = (super::meca::mat("chene"), uni(0.34, 0.35, 0.37));
    d.tour(Vec3::ZERO, Vec3::Y, &[(0.0, 0.0), (bas, 0.0), (r * 0.97, y), (r * 0.97 - e, y), (bas - e, y * 0.08), (0.0, y * 0.08)], bois);
    for k in [0.18, 0.78] {
        let x = bas + (r * 0.97 - bas) * k;
        d.tour(Vec3::Y * y * k, Vec3::Y, &[(x - e * 0.2, 0.0), (x + e * 0.32, 0.0), (x + e * 0.42, y * 0.09), (x - e * 0.2, y * 0.09)], fer);
    }
    let plein = match st.id {
        it::BUCKET => None,
        it::LAVA_BUCKET => Some(uni(0.95, 0.42, 0.10)),
        it::MILK_BUCKET => Some(uni(0.95, 0.94, 0.90)),
        _ => Some(uni(0.20, 0.42, 0.70)),
    };
    if let Some(m) = plein {
        d.tour(Vec3::Y * y * 0.84, Vec3::Y, &[(r * 0.90, 0.0), (0.0, 0.01)], m);
    }
    let n = 10;
    let anse = |k: usize| {
        let a = std::f32::consts::PI * k as f32 / n as f32;
        Vec3::new(a.cos() * r * 0.95, y * 0.94, a.sin() * r * 0.92)
    };
    for k in 0..n {
        d.tube(anse(k), anse(k + 1), e * 0.30, fer);
    }
}
/// Le dessin d'une unite, son plus long cote sur le plus long de sa boite, son plus mince sur le plus mince. L'image plate d'une chose prend
/// l'epaisseur de la chose.
fn dans_sa_boite(v: &mut Vitrine, st: &Stack, boite: [f32; 3], tour: u8) -> Vec<Vtx> {
    let mut m = Meca::default();
    if st.id == shared::apport::CHUTE {
        // Du vrac : ses morceaux, de sa vraie matiere.
        let h = Vec3::from(boite) * METRE / 2.0;
        crate::tas::morceau(&mut m.v, Vec3::Y * h.y, h, &shared::portage::matiere(st).0, tour as u32 + 1, [255; 4]);
        return m.v;
    }
    if matches!(st.id, shared::items::BUCKET | shared::items::WATER_BUCKET | shared::items::LAVA_BUCKET | shared::items::MILK_BUCKET) || shared::items::fish_bucket(st.id).is_some() {
        seau(&mut m, st, Vec3::from(boite) * METRE / 2.0);
        return m.v;
    }
    if shared::taille::roulee(st.id) {
        rouleau(&mut m, st, Vec3::from(boite) * METRE);
        return m.v;
    }
    poser(v, &mut m, &Stack { n: 1, ..*st }, Facon::Couchee, 10.0, 20.0);
    let borne = |f: fn(f32, f32) -> f32, z: f32| m.v.iter().fold([z; 3], |a, q| [f(a[0], q.pos[0]), f(a[1], q.pos[1]), f(a[2], q.pos[2])]);
    let (a, b) = (borne(f32::min, f32::MAX), borne(f32::max, f32::MIN));
    if m.v.is_empty() {
        return m.v;
    }
    let d: [f32; 3] = std::array::from_fn(|k| (b[k] - a[k]).max(1e-3));
    let rangs = |x: [f32; 3]| {
        let mut r = [0usize, 1, 2];
        r.sort_by(|i, j| x[*j].total_cmp(&x[*i]));
        r
    };
    let (de, vers) = (rangs(d), rangs(boite));
    let cote = boite.map(|x| x * METRE);
    // Une seule echelle, pour ne rien deformer ; ce qui est plat s'epaissit jusqu'a remplir sa boite.
    let echelle = (0..3).map(|k| cote[vers[k]] / d[de[k]]).fold(f32::MAX, f32::min);
    let mut l = [Vec3::ZERO; 3];
    for k in 0..3 {
        let propre = cote[vers[k]] / d[de[k]];
        l[de[k]] = Vec3::from(std::array::from_fn(|x| if x == vers[k] { propre.min(echelle * 1.9) } else { 0.0 }));
    }
    // Une seule main : un reflet se redresse.
    if l[0].cross(l[1]).dot(l[2]) < 0.0 {
        l[de[2]] = -l[de[2]];
    }
    let c: [f32; 3] = std::array::from_fn(|k| (a[k] + b[k]) / 2.0);
    let mut r: Vec<Vtx> = m.v.iter().map(|q| Vtx { pos: (l[0] * (q.pos[0] - c[0]) + l[1] * (q.pos[1] - c[1]) + l[2] * (q.pos[2] - c[2])).to_array(), ..*q }).collect();
    // Elle repose sur son dessous.
    let bas = r.iter().map(|q| q.pos[1]).fold(f32::MAX, f32::min);
    r.iter_mut().for_each(|q| q.pos[1] -= bas);
    r
}

/// Une etoffe, une natte : roulee, ses tours se voient au bout.
fn rouleau(d: &mut Meca, st: &Stack, h: Vec3) {
    let (axe, l) = if h.x >= h.y && h.x >= h.z { (Vec3::X, h.x) } else if h.y >= h.z { (Vec3::Y, h.y) } else { (Vec3::Z, h.z) };
    let r = (h.dot(Vec3::ONE) - l) / 4.0;
    let b = st.id as shared::blocks::B;
    let m = match shared::nobori::banner(st.id) {
        Some(c) => {
            let c = shared::dyes::RGB[c as usize & 15];
            uni((c >> 16 & 255) as f32 / 255.0, (c >> 8 & 255) as f32 / 255.0, (c & 255) as f32 / 255.0)
        }
        None => super::meca::tuile(shared::blocks::tile(b, 0, 2)),
    };
    let e = r * 0.10;
    let mut profil = vec![(0.0, e)];
    let tours = 4;
    for k in 0..tours {
        let x = |z: f32| r * (k as f32 + z) / tours as f32;
        profil.extend([(x(0.45), 0.0), (x(0.85), 0.0), (x(1.0), if k + 1 == tours { e * 0.4 } else { e })]);
    }
    let bout: Vec<_> = profil.iter().rev().map(|(r, y)| (*r, l - y)).collect();
    profil.extend(bout);
    d.tour(Vec3::Y * (h.y / 2.0) - axe * (l / 2.0), axe, &profil, m);
}

/// Les aretes de la boite d'une unite.
pub fn aretes(d: &mut Meca, ou: Vec3, p: &Pose, m: Mat) {
    let h = Vec3::from(p.boite) * METRE;
    let e = (h.max_element() * 0.012).clamp(0.05, 0.12);
    d.dans(Mat4::from_translation(ou + Vec3::from(p.ou) * METRE) * Mat4::from_rotation_y(p.tour), |d| {
        let (x, z) = (h.x / 2.0, h.z / 2.0);
        for (i, k) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            for (a, b) in [([x * i, 0.0, z * k], [x * i, h.y, z * k]), ([-x, h.y * (i + 1.0) / 2.0, z * k], [x, h.y * (i + 1.0) / 2.0, z * k]), ([x * k, h.y * (i + 1.0) / 2.0, -z], [x * k, h.y * (i + 1.0) / 2.0, z])] {
                d.boite(Vec3::from(a).min(Vec3::from(b)) - Vec3::splat(e), Vec3::from(a).max(Vec3::from(b)) + Vec3::splat(e), m);
            }
        }
    });
}
/// La boite d'une unite qui n'est pas encore la.
pub fn ombre(d: &mut Meca, ou: Vec3, p: &Pose) {
    let h = Vec3::from(p.boite) * METRE;
    d.dans(Mat4::from_translation(ou + Vec3::from(p.ou) * METRE) * Mat4::from_rotation_y(p.tour), |d| {
        d.boite([-h.x / 2.0, 0.02, -h.z / 2.0], [h.x / 2.0, h.y, h.z / 2.0], uni(0.36, 0.66, 1.0).luit(0.9).voile(0.30));
    });
}
/// Une regle posee sur le bord : un trait tous les dix centimetres, un grand tous les cinquante.
/// `trait_` : de quel cote vont ses traits.
pub fn regle(d: &mut Meca, a: Vec3, sens: Vec3, trait_: Vec3, metres: f32) {
    let n = (metres * 10.0 + 0.01) as usize;
    for k in 0..=n {
        let (p, l) = (a + sens * (k as f32 * METRE / 10.0), if k % 5 == 0 { 1.0 } else { 0.5 });
        let (u, v) = (p - Vec3::splat(0.045), p + Vec3::splat(0.045) + trait_ * l);
        d.boite(u.min(v), u.max(v), uni(0.95, 0.93, 0.86).luit(0.35));
    }
}

/// Pourquoi elle n'entre pas, en clair.
pub fn dire_le_refus(r: Refus, st: &Stack, d: &Dedans) -> String {
    match r {
        Refus::TropGrand => mots("Trop grand : {}", &[&shared::taille::dite(st)]),
        Refus::TropLourd => mots("Trop lourd : {} de plus, il en porte {}", &[&super::cases::poids(shared::pesee::kilos(st)), &super::cases::poids(d.charge)]),
        Refus::Plein => mot("Plus de place"),
    }
}

//! Une vraie chose du sac, posee dans la scene d'un poste : l'epee sur l'enclume, le bol sur l'etagere. Son modele est celui que l'on
//! tient en main ; chauffee, elle rougit.
use super::meca::Meca;
use crate::gfx::Vtx;
use crate::items3d::{forme_de, Shapes};
use crate::models::Model;
use glam::{Mat4, Vec3};
use shared::items::{self, Id, Stack};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Les modeles des choses que montrent les postes. Ceux du jeu vivent chez lui : on les demande, il les donne a l'image suivante.
#[derive(Default)]
pub struct Vitrine {
    faits: HashMap<Id, Option<Arc<Model>>>,
    voulus: HashSet<Id>,
    betes: HashMap<usize, Option<Arc<Model>>>,
    voulues: HashSet<usize>,
    /// Combien de fois elle a recu quelque chose : ce qui est deja dessine se refait alors.
    pub tours: usize,
}
impl Vitrine {
    pub fn garnir(&mut self, shapes: &Shapes, modeles: &[Model]) {
        self.tours += !(self.voulus.is_empty() && self.voulues.is_empty()) as usize;
        for k in self.voulues.drain() {
            self.betes.insert(k, modeles.get(k).map(|m| Arc::new(m.clone())));
        }
        if self.faits.len() > 400 {
            self.faits.clear();
        }
        for id in self.voulus.drain() {
            self.faits.insert(id, forme_de(shapes, id, 0).map(|f| Arc::new((*f).clone())));
        }
    }
    /// Le corps d'une bete ou d'une personne (`models::model_index`), des qu'il est la.
    pub fn bete(&mut self, k: usize) -> Option<Arc<Model>> {
        let m = self.betes.get(&k).cloned();
        if m.is_none() {
            self.voulues.insert(k);
        }
        m.flatten()
    }
    fn modele(&mut self, id: Id) -> Option<Option<Arc<Model>>> {
        let m = self.faits.get(&id).cloned();
        if m.is_none() {
            self.voulus.insert(id);
        }
        m
    }
}

/// Un outil, une arme : ce qui a un manche et un bout, et que l'on couche. (Un manteau, des crampons s'usent aussi : ce ne sont pas des
/// outils.)
pub fn longue(st: &Stack) -> bool {
    if items::jet(st.id) {
        return true;
    }
    if items::max_dur(st.id) == 0 || items::armor(st.id).is_some() || st.id == items::SHIELD {
        return false;
    }
    crate::pages::fixe(items::icon(st.id)) || {
        let [long, large, _] = shared::taille::boite(st);
        long > 2.0 * large
    }
}
/// Sa vraie longueur (unites de cinq centimetres) ; une lance depasse un peu moins de l'image que de l'enclume.
pub fn longueur(st: &Stack) -> f32 {
    match st.id {
        id if shared::blocks::is_block_item(id) => 5.0,
        _ => (shared::taille::boite(st)[0] as f32 * 20.0).clamp(3.0, 26.0),
    }
}
/// Comment elle est posee.
#[derive(Clone, Copy, PartialEq)]
pub enum Pose {
    /// A plat, le manche vers -x, le bout vers +x.
    Couchee,
    /// Debout sur son pied, tournee vers +z.
    Debout,
}

/// Le modele de cet outil se dresse-t-il, le manche en bas ? Sinon ce n'est qu'un dessin, en biais dans son carre.
pub fn dresse(id: Id, art: u64) -> bool {
    crate::pages::fixe(items::icon(id)) || crate::pieces::dessine(id, art) || crate::pieces::bati(id).is_some()
}
/// Les axes d'une chose que l'on couche, le bout vers +x ; un bloc, et ce qui se montre tel qu'on le batit, restent droits.
pub fn couche(st: &Stack) -> [Vec3; 3] {
    let (id, art) = crate::pieces::reel(st.id, st.art);
    let r = std::f32::consts::FRAC_1_SQRT_2;
    match longue(st) {
        true if dresse(id, art) => [Vec3::Z, Vec3::X, Vec3::Y],
        true => [(Vec3::X + Vec3::Z) * r, (Vec3::X - Vec3::Z) * r, Vec3::Y],
        false if !shared::blocks::is_block_item(id) && crate::pieces::bati(id).is_none() => [Vec3::X, -Vec3::Z, Vec3::Y],
        _ => [Vec3::X, Vec3::Y, Vec3::Z],
    }
}

/// Pose cette chose au milieu du repere de `m`, longue de `long`, chaude de `t` degres.
pub fn poser(v: &mut Vitrine, m: &mut Meca, st: &Stack, pose: Pose, long: f32, t: f32) {
    let (id, art) = crate::pieces::reel(st.id, st.art);
    let mut l: Vec<Vtx> = Vec::new();
    let (couche, bout) = (pose == Pose::Couchee, longue(st));
    let basis = if couche { self::couche(st) } else { [Vec3::X, Vec3::Y, Vec3::Z] };
    let taille = long;
    let clair = [255; 4];
    match v.modele(id) {
        None => return,
        Some(Some(p)) => {
            crate::push_item(&mut l, &p, Vec3::ZERO, basis, taille, clair);
            crate::nobori::push_item_cloth(&mut l, Vec3::ZERO, basis, taille, id, art, clair);
        }
        Some(None) => crate::push_box(&mut l, Vec3::ZERO, basis, Vec3::ZERO, Vec3::splat(taille * 0.42), [255; 4], crate::Tex::Tile(items::icon(id)), clair),
    }
    // Un outil couche a la longueur que l'on a dite, et son milieu au milieu.
    if couche && bout {
        let (a, b) = l.iter().map(|q| q.pos[0]).fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(x), b.max(x)));
        if b - a > 1e-3 {
            l.iter_mut().for_each(|q| q.pos = (Vec3::new(q.pos[0] - (a + b) * 0.5, q.pos[1], q.pos[2]) * (long / (b - a))).to_array());
        }
    }
    // Une fois couche, un outil epais repose sur ce qu'il touche.
    let bas = l.iter().map(|q| q.pos[1]).fold(f32::MAX, f32::min);
    let bas = if bas.is_finite() { bas } else { 0.0 };
    let blanc = crate::ui::Ui::white();
    let feu = crate::pieces::lueur((t + 273.15).clamp(1.0, 6e4) as u16).map(|(c, k)| (c.map(|x| x as f32), k.sqrt()));
    let m4: Mat4 = m.m;
    for mut q in l {
        let p = Vec3::from(q.pos) - Vec3::Y * bas;
        q.pos = m4.transform_point3(p).to_array();
        if let Some((c, k)) = feu {
            // Rouge, elle eclaire : son dessin s'efface dans sa lumiere, un manche de bois en dernier.
            let k = k * ((p.x / long + 0.62) * 1.9).clamp(0.0, 1.0);
            if k > 0.55 {
                q.uv = blanc;
            }
            for (x, c) in q.color.iter_mut().zip(c) {
                *x = (*x as f32 * (1.0 - k) + c * k).clamp(0.0, 255.0) as u8;
            }
        }
        m.v.push(q);
    }
}

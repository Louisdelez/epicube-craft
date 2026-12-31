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

/// Un outil, une arme : ce qui a un manche et un bout, et que l'on couche.
pub fn longue(st: &Stack) -> bool {
    items::max_dur(st.id) > 0 && items::armor(st.id).is_none() && st.id != items::SHIELD || items::jet(st.id)
}
/// Sa longueur (unites de cinq centimetres).
pub fn longueur(st: &Stack) -> f32 {
    match st.id {
        id if !longue(st) => if shared::blocks::is_block_item(id) { 5.0 } else { 6.5 },
        items::TANTO => 9.0,
        items::NAGINATA | items::TETSUBO => 23.0,
        id if items::tool(id).is_some_and(|t| t.0 == items::SWORD) => 19.0,
        _ => 15.0,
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

/// Pose cette chose au milieu du repere de `m`, longue de `long`, chaude de `t` degres.
pub fn poser(v: &mut Vitrine, m: &mut Meca, st: &Stack, pose: Pose, long: f32, t: f32) {
    let (id, art) = crate::pieces::reel(st.id, st.art);
    let mut l: Vec<Vtx> = Vec::new();
    let (couche, bout) = (pose == Pose::Couchee, longue(st));
    let r = std::f32::consts::FRAC_1_SQRT_2;
    let dessine = crate::pieces::dessine(id, art);
    // Les outils du jeu sont dessines en biais dans leur carre ; ceux d'un joueur se dressent.
    let (basis, taille) = match (couche, bout) {
        (true, true) if dessine => ([Vec3::Z, Vec3::X, Vec3::Y], long),
        (true, true) => ([(Vec3::X + Vec3::Z) * r, (Vec3::X - Vec3::Z) * r, Vec3::Y], long / 1.34),
        (true, false) if !shared::blocks::is_block_item(id) => ([Vec3::X, -Vec3::Z, Vec3::Y], long),
        _ => ([Vec3::X, Vec3::Y, Vec3::Z], long),
    };
    let clair = [255; 4];
    match v.modele(id) {
        None => return,
        Some(Some(p)) => {
            crate::push_item(&mut l, &p, Vec3::ZERO, basis, taille, clair);
            crate::nobori::push_item_cloth(&mut l, Vec3::ZERO, basis, taille, id, art, clair);
        }
        Some(None) => crate::push_box(&mut l, Vec3::ZERO, basis, Vec3::ZERO, Vec3::splat(taille * 0.42), [255; 4], crate::Tex::Tile(items::icon(id)), clair),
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

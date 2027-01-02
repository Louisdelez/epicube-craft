//! Un objet par terre (docs/plan-realisme.md) : couche la ou il est tombe, a sa vraie taille (`shared::taille`), et il ne bouge plus.
//! Plusieurs font un petit tas, chacun a sa place : ce qui est long se range cote a cote, le reste s'entasse. Un vehicule y est le meme que
//! sur la route ou sur l'eau. Et la meme echelle sert a la main : une epee d'un metre y est longue d'un metre.
use crate::betes_pays::Betes;
use crate::items3d::{forme_de, Shapes};
use crate::models::{self, Model};
use crate::postes::{chose, tas};
use crate::{gfx::Vtx, items, nobori, push_box, push_item, yaw_basis, App, DropView, Ents, Out, Tex};
use glam::Vec3;
use shared::items::{Id, Stack};
use shared::mobs as mk;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

/// Ce que l'on montre au plus d'un tas, et sa hauteur (m).
const MONTRES: usize = 24;
const HAUT: f32 = 0.5;

/// De quoi montrer toute chose : les modeles des objets, ceux des vehicules du jeu, ceux des pays.
#[derive(Clone, Copy)]
pub struct Fonds<'a> {
    pub shapes: &'a Shapes,
    pub corps: &'a [Model],
    pub betes: &'a Betes,
}

/// Comment un objet se couche.
#[derive(Clone)]
enum Facon {
    /// Son modele : ses trois axes dans le repere du sol, et ce qui met son dessous a zero et son milieu au milieu.
    Modele([Vec3; 3], Vec3),
    /// Un seau, un rouleau, un eclat : dessine une fois pour toutes (m).
    Fait(Arc<Vec<Vtx>>),
}

/// Ce que l'on voit de ce vehicule range par terre : lui-meme, et son coffre. Faux : on n'a pas (encore) son modele, ou il y est en pieces.
fn vehicule(out: &mut impl Out, f: Fonds, id: Id, la: Vec3, yaw: f32, l: [u8; 4]) -> bool {
    let Some(k) = mk::vehicle_of_item(id).filter(|k| !matches!(*k, mk::MONTGOLFIERE | mk::WAGON_SALON | mk::LOCO_PACIFIQUE | mk::EXPRESS_CIMES)) else { return false };
    if mk::d_amerique(k) {
        let Some(m) = f.betes.modele(k) else { return false };
        let e = if mk::a_bras(k) { crate::vehicules_bras::essieu(k) } else { [0.0; 2] };
        crate::push_vehicule(out, &m.parts, la, yaw, (0.0, Vec3::new(0.0, e[0], e[1])), 0.0, [255; 4], l);
        return true;
    }
    let essence = items::fune_of(id).map_or(0, |x| x.0);
    let Some(m) = f.corps.get(models::model_index(k, essence as i16)) else { return false };
    let [r, v, b] = if mk::is_boat(k) { models::boat_tint(essence) } else { [255; 3] };
    crate::push_parts(out, &m.parts, la, yaw, 1.0, 0.0, [r, v, b, 255], l);
    if let Some(b) = mk::cargo_block(k) {
        crate::push_charge(out, (k, b, 0), (la, yaw), [255; 4], l);
    }
    true
}

/// Comment un corps tient une chose : dans une main ; a deux bras, devant lui ; une porte, sous le bras, sur son long cote ; sur l'epaule ;
/// un canoe, retourne sur la tete. Ce que personne ne porterait ne s'y tient qu'en echantillon, comme un bloc (en creatif).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Port {
    Main,
    Bras,
    Flanc,
    Epaule,
    Tete,
    Echantillon,
}
fn port(st: &Stack) -> Port {
    use shared::portage as pt;
    let b = shared::taille::boite(st);
    if chose::longue(st) || pt::divise(st).is_some() {
        Port::Main
    } else if pt::lourd(st) {
        Port::Echantillon
    } else if b[0] > 2.3 {
        if mk::vehicle_of_item(st.id).is_some() { Port::Tete } else { Port::Epaule }
    } else if b[1] > 0.35 && matches!(pt::port(st), Some(pt::Port::Bras)) {
        if b[0] > 0.9 && b[1] > 0.6 && b[2] < 0.3 { Port::Flanc } else { Port::Bras }
    } else {
        Port::Main
    }
}
/// Ce que l'on sait d'un modele : a quelle echelle il a la longueur de la chose, ses deux coins, et comment elle se porte.
#[derive(Clone, Copy, Debug)]
pub struct Mesure {
    pub k: f32,
    pub port: Port,
    coins: [Vec3; 2],
}
impl Mesure {
    /// Ce que mesure ce dessin, deja en metres.
    fn de(v: &[Vtx], port: Port) -> Mesure {
        let (a, b) = v.iter().map(|q| Vec3::from(q.pos)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        Mesure { k: 1.0, port, coins: [a, b] }
    }
    /// Ses cotes dans ses propres axes (m).
    pub fn cotes(&self) -> Vec3 {
        (self.coins[1] - self.coins[0]) * self.k
    }
    /// Ou est l'origine du modele quand son milieu est la.
    pub fn depuis_le_milieu(&self, milieu: Vec3, axes: [Vec3; 3]) -> Vec3 {
        let c = (self.coins[0] + self.coins[1]) * 0.5 * self.k;
        milieu - axes[0] * c.x - axes[1] * c.y - axes[2] * c.z
    }
}

/// A quelle echelle ce modele a la longueur de la chose (m). None : un bloc, un morceau : on n'en tient qu'un echantillon.
pub fn echelle(shapes: &Shapes, id: Id, art: u64) -> Option<f32> {
    mesure(shapes, id, art).map(|m| m.k)
}
/// Pose cette chose debout, son dessous en `pied`, a sa taille. Faux : elle n'en a pas.
pub fn debout(out: &mut impl Out, shapes: &Shapes, quoi: (Id, u64), pied: Vec3, yaw: f32, l: [u8; 4]) -> bool {
    let Some(m) = mesure(shapes, quoi.0, quoi.1) else { return false };
    montrer_a(out, shapes, quoi, pied - Vec3::Y * m.coins[0].y * m.k, yaw_basis(yaw), m.k, l);
    true
}
/// Ce que l'on sait de son modele. None : un bloc, un morceau.
pub fn mesure(shapes: &Shapes, id: Id, art: u64) -> Option<Mesure> {
    releve(shapes, id, art).filter(|_| !bloc(id))
}
/// Ce que tout le corps porte, un fauteuil ou un ballot de laine compris. None : cela se tient dans une main.
pub fn porte(shapes: &Shapes, id: Id, art: u64) -> Option<Mesure> {
    releve(shapes, id, art).filter(|m| !matches!(m.port, Port::Main | Port::Echantillon))
}
/// Le meme, et son dessin si c'est un vehicule : on porte celui que l'on met a l'eau ou que l'on pousse.
pub fn porte_tel_quel(f: Fonds, id: Id, art: u64, l: [u8; 4]) -> Option<(Mesure, Vec<Vtx>)> {
    let m = porte(f.shapes, id, art)?;
    let mut v: Vec<Vtx> = Vec::new();
    Some(if vehicule(&mut v, f, id, Vec3::ZERO, 0.0, l) && !v.is_empty() { (Mesure::de(&v, m.port), v) } else { (m, Vec::new()) })
}
fn bloc(id: Id) -> bool {
    shared::blocks::is_block_item(id) && !crate::items3d::mince(id)
}
/// Le meme, mesure une fois pour toutes.
fn releve(shapes: &Shapes, id: Id, art: u64) -> Option<Mesure> {
    type Faits = HashMap<(Id, u64), Option<Mesure>>;
    static FAITS: Mutex<Option<(u64, Faits)>> = Mutex::new(None);
    if id == 0 || matches!(id, shared::apport::CHUTE | shared::apport::LOT) || id == shared::apport::OUVRAGE && !crate::pieces::dessine(id, art) {
        return None;
    }
    let edition = shared::mods::edition() as u64;
    let mut f = FAITS.lock().unwrap_or_else(|e| e.into_inner());
    let (e, f) = f.get_or_insert_with(|| (edition, HashMap::new()));
    if *e != edition || f.len() > 2000 {
        f.clear();
        *e = edition;
    }
    *f.entry((id, art)).or_insert_with(|| {
        let mut v: Vec<Vtx> = Vec::new();
        montrer(&mut v, shapes, (id, art), Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], [0; 4]);
        let d = tas::cotes(&v)?;
        let st = Stack { art, ..Stack::new(id, 1) };
        Some(Mesure { k: shared::taille::boite(&st)[0] as f32 / d.max_element().max(1e-3), ..Mesure::de(&v, port(&st)) })
    })
}

/// Le modele de cet objet dans ce repere ; sans modele, c'est un cube.
fn montrer(out: &mut impl Out, shapes: &Shapes, quoi: (Id, u64), ou: Vec3, axes: [Vec3; 3], l: [u8; 4]) {
    montrer_a(out, shapes, quoi, ou, axes, 1.0, l);
}
/// Le meme, a cette echelle : ce que l'on tient, ce que l'on expose.
pub fn montrer_a(out: &mut impl Out, shapes: &Shapes, (id, art): (Id, u64), ou: Vec3, axes: [Vec3; 3], k: f32, l: [u8; 4]) {
    match forme_de(shapes, id, art) {
        Some(parts) => {
            push_item(out, &parts, ou, axes, k, l);
            nobori::push_item_cloth(out.verts(), ou, axes, k, id, art, l);
        }
        None => push_box(out, ou, axes, Vec3::ZERO, Vec3::splat(0.5 * k), [255; 4], Tex::Tile(items::icon(id)), l),
    }
}

fn coucher(shapes: &Shapes, st: &Stack) -> Facon {
    let [long, large, mince] = shared::taille::boite(st).map(|x| x as f32);
    let cote = [long, mince, large];
    if let Some(mut v) = tas::a_part(st, cote, 0) {
        v.iter_mut().for_each(|q| q.pos = q.pos.map(|x| x / tas::METRE));
        return Facon::Fait(Arc::new(v));
    }
    let base = chose::couche(st);
    // Ce qui se montre tel qu'on le bati reste debout, s'il y tient.
    if let Some(b) = crate::pieces::bati(st.id).filter(|_| !chose::longue(st)) {
        let d = b.boite[1] - b.boite[0];
        if d.y <= 1.6 * d.x.max(d.z) {
            return Facon::Modele(base.map(|a| a * b.grand), Vec3::Y * (d.y * 0.5 * b.grand));
        }
    }
    // On le pose comme dans un rangement, on mesure ce qu'on voit, et on le mene dans sa boite.
    let mut v: Vec<Vtx> = Vec::new();
    match forme_de(shapes, st.id, st.art) {
        Some(parts) => {
            push_item(&mut v, &parts, Vec3::ZERO, base, 1.0, [0; 4]);
            nobori::push_item_cloth(&mut v, Vec3::ZERO, base, 1.0, st.id, st.art, [0; 4]);
        }
        None => push_box(&mut v, Vec3::ZERO, base, Vec3::ZERO, Vec3::splat(0.5), [255; 4], Tex::Tile(items::icon(st.id)), [0; 4]),
    }
    if v.is_empty() {
        return Facon::Modele(base, Vec3::ZERO);
    }
    let (l, c) = tas::ajuster(&v, cote);
    let mene = |p: Vec3| l[0] * p.x + l[1] * p.y + l[2] * p.z;
    let bas = v.iter().map(|q| mene(Vec3::from(q.pos) - c).y).fold(f32::MAX, f32::min);
    Facon::Modele(base.map(mene), -mene(c) - Vec3::Y * bas)
}

/// Ou est la `k`-ieme unite d'un tas, et de combien elle est tournee. None : on ne la montre pas.
fn place(k: usize, boite: [f32; 3]) -> Option<(Vec3, f32)> {
    let [long, large, mince] = boite;
    let g = |s: u32| (shared::util::hash(k as i32, s as i32, 77, 0xA5) % 1000) as f32 / 1000.0 - 0.5;
    let cote_a_cote = long > 2.5 * large;
    let par_rang = if cote_a_cote { ((0.5 / large) as usize).clamp(1, 6) } else if long > 0.45 { 1 } else { 7 };
    let (rang, i) = (k / par_rang, k % par_rang);
    let y = rang as f32 * mince * 0.96;
    if k >= MONTRES || rang > 0 && y + mince > HAUT {
        return None;
    }
    if cote_a_cote || par_rang == 1 {
        let z = (i as f32 - (par_rang.min(MONTRES) - 1) as f32 * 0.5) * large * 1.04;
        return Some((Vec3::new(g(1) * long * 0.08, y, if par_rang == 1 { 0.0 } else { z }), g(2) * if cote_a_cote { 0.16 } else { 1.4 }));
    }
    // Une au milieu, six autour.
    let (a, r) = (i as f32 * std::f32::consts::FRAC_PI_3 + rang as f32 * 0.5, if i == 0 { 0.0 } else { (long + large) * 0.5 });
    Some((Vec3::new(a.cos() * r, y, a.sin() * r), g(3) * 6.0))
}

/// Une unite de cette chose, son dessous en `la`, dans ce repere.
fn un(out: &mut impl Out, f: Fonds, (id, art): (Id, u64), la: Vec3, r: [Vec3; 3], l: [u8; 4]) {
    if vehicule(out, f, id, la, r[2].x.atan2(r[2].z), l) {
        return;
    }
    let shapes = f.shapes;
    static FACONS: Mutex<Option<(u64, HashMap<(Id, u64), Facon>)>> = Mutex::new(None);
    let st = Stack { art, ..Stack::new(id, 1) };
    let facon = {
        let mut f = FACONS.lock().unwrap_or_else(|e| e.into_inner());
        let edition = shared::mods::edition() as u64;
        let (e, m) = f.get_or_insert_with(|| (edition, HashMap::new()));
        if *e != edition || m.len() > 600 {
            m.clear();
            *e = edition;
        }
        m.entry((id, art)).or_insert_with(|| coucher(shapes, &st)).clone()
    };
    let va = |v: Vec3| r[0] * v.x + r[1] * v.y + r[2] * v.z;
    match &facon {
        Facon::Modele(axes, d) => montrer(out, shapes, (id, art), la + va(*d), axes.map(va), l),
        Facon::Fait(v) => out.verts().extend(v.iter().map(|q| Vtx { pos: (la + va(Vec3::from(q.pos))).to_array(), light: l, ..*q })),
    }
}

/// Dessine `n` de ces objets en `ou` (leur dessous), tournes de `tour`. Renvoie combien on en voit.
pub fn dessiner(out: &mut impl Out, f: Fonds, (id, art, n): (Id, u64, usize), ou: Vec3, tour: f32, l: [u8; 4], loin: bool) -> usize {
    let boite = shared::taille::boite(&Stack { art, ..Stack::new(id, 1) }).map(|x| x as f32);
    let sol = yaw_basis(tour);
    for k in 0..n.clamp(1, if loin { 7 } else { MONTRES }) {
        let Some((p, t)) = place(k, boite) else { return k };
        // (Un seul objet est exactement la ou il est tombe.)
        let (p, t) = if n <= 1 { (Vec3::ZERO, 0.0) } else { (p, t) };
        un(out, f, (id, art), ou + sol[0] * p.x + sol[1] * p.y + sol[2] * p.z, yaw_basis(tour + t), l);
    }
    n.clamp(1, MONTRES)
}
/// Ce que l'on voit d'un gros tas de ces objets : ceux du dessus, poses sur un talus de ce rayon et de cette hauteur.
pub fn etaler(out: &mut Ents, f: Fonds, (id, art): (Id, u64), ou: Vec3, [r, h]: [f32; 2], graine: u32, l: [u8; 4], loin: bool) {
    let [long, large, _] = shared::taille::boite(&Stack { art, ..Stack::new(id, 1) }).map(|x| x as f32);
    let n = ((2.2 * r * r / (long * large).max(1e-3)) as usize).clamp(3, if loin { 12 } else { 40 });
    for k in 0..n {
        let g = |s: u32| (shared::util::hash(k as i32, s as i32, 78, graine) % 1000) as f32 / 1000.0;
        let (a, d) = (k as f32 * 2.4 + g(1), ((k as f32 + 0.5) / n as f32).sqrt() * 0.92);
        // Chacun penche comme le flanc ou il est.
        let (x, z, pente) = (a.cos(), a.sin(), 1.6 * d * h / r);
        let haut = Vec3::new(x * pente, 1.0, z * pente).normalize();
        let t = yaw_basis(g(2) * 6.28)[0];
        let long = (t - haut * t.dot(haut)).normalize();
        un(out, f, (id, art), ou + Vec3::new(x * r * d, h * (1.0 - d * d * 0.92), z * r * d), [long, haut, long.cross(haut)], l);
    }
}

impl App {
    /// Vers ou pointe un objet par terre : au hasard, mais ce qui est long se couche le long d'un mur plutot que dedans.
    pub(super) fn tour_au_sol(&self, d: &DropView, id: u32) -> f32 {
        let (t, long) = (id as f32 * 2.4, shared::taille::boite(&Stack { art: d.art, ..Stack::new(d.item, 1) })[0] as f32);
        if long < 0.35 {
            return t;
        }
        let libre = |t: &f32| {
            let v = yaw_basis(*t)[0] * (long * 0.5 - 0.05);
            [v, -v, v * 0.5, v * -0.5].iter().all(|v| !shared::physics::overlaps(&self.world, d.pos + *v + Vec3::Y * 0.02, 0.05, 0.05))
        };
        (0..8).map(|k| t + k as f32 * std::f32::consts::FRAC_PI_8).find(libre).unwrap_or(t)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tous les vehicules des pays, peints.
    fn garage() -> Betes {
        let mut b = Betes::default();
        b.charger(shared::commands::du_jeu().into_iter().filter_map(mk::vehicle_of_item));
        b
    }

    /// Chacun a sa place : aucun ne flotte plus haut que le tas, des batons se rangent cote a cote, et des pommes s'entassent.
    #[test]
    fn un_tas_reste_bas_et_serre() {
        for boite in [[0.09, 0.08, 0.07], [0.8, 0.03, 0.03], [0.9, 0.6, 0.02], [1.0, 1.0, 1.0], [0.3, 0.28, 0.28]] {
            let l: Vec<_> = (0..64).map_while(|k| place(k, boite)).collect();
            assert!(!l.is_empty() && l.len() <= MONTRES && l[0].0.y == 0.0);
            assert!(l.iter().all(|(p, _)| (p.y == 0.0 || p.y + boite[2] <= HAUT) && p.x.hypot(p.z) < 0.6), "{boite:?}");
            println!("{boite:?} : {} montres", l.len());
        }
        let pommes: Vec<_> = (0..7).filter_map(|k| place(k, [0.09, 0.08, 0.07])).collect();
        let proche = |i: usize, j: usize| (pommes[i].0 - pommes[j].0).length();
        assert!((0..7).all(|i| (0..i).all(|j| proche(i, j) > 0.07)), "elles ne se confondent pas");
    }

    /// Du plus long au plus court.
    fn trie(mut d: [f64; 3]) -> [f64; 3] {
        d.sort_by(|a, b| b.total_cmp(a));
        d
    }
    /// Ce que l'on voit de cet objet pose, du plus long au plus court (m).
    fn vu(f: Fonds, id: Id) -> [f64; 3] {
        let mut v: Vec<Vtx> = Vec::new();
        un(&mut v, f, (id, 0), Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], [255; 4]);
        let (a, b) = v.iter().map(|q| Vec3::from(q.pos)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        trie((b - a).to_array().map(|x| x as f64))
    }
    /// Une naginata couchee fait un metre quatre-vingt-cinq, un canoe pres de trois metres : par terre, chaque objet du jeu a sa longueur.
    #[test]
    fn tout_se_pose_a_sa_longueur() {
        let mut img = crate::atlas::build();
        let (shapes, corps, betes) = (crate::items3d::build(&mut img), models::build(&mut img), garage());
        let f = Fonds { shapes: &shapes, corps: &corps, betes: &betes };
        let mut faux: Vec<String> = Vec::new();
        for id in shared::commands::du_jeu().into_iter().filter(|id| !shared::blocks::is_block_item(*id)) {
            // Un ouvrage, un lot, une chute n'ont de taille que par leur parure.
            if [shared::apport::PIECE as Id, shared::apport::OUVRAGE, shared::apport::LOT, shared::apport::CHUTE].contains(&id) {
                continue;
            }
            let (l, vrai) = (vu(f, id)[0], shared::taille::boite(&Stack::new(id, 1))[0]);
            // (Le chariot bache montre aussi son timon, que l'on accroche a part.)
            let timon = if id == shared::apport::CHARIOT_BACHE { 1.5 } else { 0.0 };
            if (l / (vrai + timon) - 1.0).abs() > 0.1 {
                faux.push(format!("{id} {} : {l:.2} m au lieu de {vrai:.2}", shared::items::name(id)));
            }
        }
        assert!(faux.is_empty(), "{} : {:#?}", faux.len(), &faux[..faux.len().min(40)]);
    }

    /// Une pomme dans la main, une brouette a deux bras, un cor des Alpes sur l'epaule, un canoe sur la tete ; et personne ne souleve un
    /// chariot bache. Ce qui se porte a deux bras tient entre les mains et les yeux.
    #[test]
    fn chaque_chose_se_porte_a_sa_facon() {
        use shared::apport as ap;
        let mut img = crate::atlas::build();
        let shapes = crate::items3d::build(&mut img);
        let port = |id: Id| mesure(&shapes, id, 0).map(|m| m.port);
        for (id, p) in [
            (shared::items::APPLE, Port::Main), (shared::blocks::DOOR as Id, Port::Flanc), (shared::items::NAGINATA, Port::Main), (shared::items::YUMI, Port::Main), (ap::BROUETTE, Port::Bras), (ap::LUGE, Port::Bras),
            (ap::COR_DES_ALPES, Port::Epaule), (ap::CANOE_ECORCE, Port::Tete), (ap::CHARIOT_BACHE, Port::Echantillon),
        ] {
            assert_eq!(port(id), Some(p), "{}", shared::items::name(id));
        }
        // Un meuble leger se porte tel qu'il est ; un bloc de pierre ne se montre qu'en echantillon.
        let de = |nom: &str| shared::commands::du_jeu().into_iter().find(|id| shared::items::name(*id) == nom).unwrap();
        for (nom, long) in [("Fauteuil à bascule", 1.0), ("Fourrure blanche", 1.0)] {
            let m = porte(&shapes, de(nom), 0).unwrap_or_else(|| panic!("{nom}"));
            assert!(m.port == Port::Bras && (m.cotes().max_element() - long).abs() < 0.06 && mesure(&shapes, de(nom), 0).is_none(), "{nom} : {m:?}");
        }
        assert!(porte(&shapes, shared::blocks::STONE as Id, 0).is_none());
        for (id, m) in shared::commands::du_jeu().into_iter().filter_map(|id| Some((id, porte(&shapes, id, 0)?))).filter(|x| x.1.port == Port::Bras) {
            let d = m.cotes();
            assert!(d.max_element() <= 2.3 + 1e-3 && d.y < 1.6, "{} : {d:?}", shared::items::name(id));
        }
    }

    /// De combien un outil couche est de biais : `-- --ignored --nocapture voir_le_biais`.
    #[test]
    #[ignore]
    fn voir_le_biais() {
        let mut img = crate::atlas::build();
        let shapes = crate::items3d::build(&mut img);
        for id in shared::commands::du_jeu() {
            let st = Stack::new(id, 1);
            if !chose::longue(&st) {
                continue;
            }
            let mut v: Vec<Vtx> = Vec::new();
            montrer(&mut v, &shapes, (id, 0), Vec3::ZERO, chose::couche(&st), [255; 4]);
            let (a, b) = v.iter().map(|q| Vec3::from(q.pos)).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
            let (l, _) = tas::ajuster(&v, [1.0, 0.01, 0.1]);
            // Ou va l'axe de son manche, dans le repere ou on l'a couche.
            let axe = Vec3::new(l[0].x, l[1].x, l[2].x).normalize();
            println!("BIAIS\t{id}\t{}\t{:.2} {:.2} {:.2}\t{:.2} {:.2} {:.2}\t{}", shared::items::name(id), (b - a).x, (b - a).y, (b - a).z, axe.x, axe.y, axe.z, crate::pages::fixe(items::icon(id)));
        }
    }
    /// Ce que l'on voit de chaque objet pose, a cote de sa vraie boite et de celle de son schema (m) : `-- --ignored --nocapture voir_ce_que`.
    #[test]
    #[ignore]
    fn voir_ce_que_l_on_pose() {
        let mut img = crate::atlas::build();
        let (shapes, corps, betes) = (crate::items3d::build(&mut img), models::build(&mut img), garage());
        let f = Fonds { shapes: &shapes, corps: &corps, betes: &betes };
        for id in shared::commands::du_jeu() {
            let st = Stack::new(id, 1);
            let boite = shared::taille::boite(&st);
            let vu = vu(f, id);
            let (bati, cubes, cases) = shared::modeles::de(id).map_or(([0.0; 3], 0, [0; 3]), |m| (trie(m.dims.map(|n| n as f64 * m.pas as f64 * 1e-9)), m.cubes, m.dims));
            let fixe = crate::pages::fixe(items::icon(id));
            let f = |d: [f64; 3]| format!("{:.3}\t{:.3}\t{:.3}", d[0], d[1], d[2]);
            println!("POSE\t{id}\t{}\t{}\t{}\t{}\t{cubes}", shared::items::name(id), f(boite), f(vu), f(bati));
            let mut nu: Vec<Vtx> = Vec::new();
            montrer(&mut nu, &shapes, (id, 0), Vec3::ZERO, [Vec3::X, Vec3::Y, Vec3::Z], [0; 4]);
            let nu = trie(tas::cotes(&nu).unwrap_or(Vec3::ONE).to_array().map(|x| x as f64));
            println!("CASES\t{id}\t{}\t{}\t{fixe}\t{:?}\t{:.2}\t{:.2}", shared::items::name(id), shared::blocks::is_block_item(id), cases, nu[0] / nu[1], boite[0] / boite[1]);
        }
    }
}

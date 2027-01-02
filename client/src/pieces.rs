//! Les pieces de l'atelier, a l'ecran : les plans connus du client, leur forme en carres, leur dessin dans le monde et en
//! main, leur icone. Une case vaut un seizieme de bloc, comme les pixels des autres blocs ; un morceau chaud rougeoie de la
//! couleur de sa temperature ; un rotor tourne entre deux nouvelles du serveur.
use crate::gfx::{Vtx, NO_TINT};
use crate::mesh::{FACES, SHADE};
use glam::{Mat3, Vec3};
use shared::blocks::Tile;
use shared::proto::PieceVue;
use shared::science::ouvrage::Ouvrage;
use shared::science::{self as sc, geometrie, matieres, plan::*, Analyse, Plan};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock, RwLock};

/// Un carre : ses quatre coins (la piece va de 0 a 1), sa face, sa tuile, la part qu'il en montre, sa couleur.
pub struct Carre {
    pub p: [Vec3; 4],
    /// Vers ou regarde chaque coin, et ce qu'il recoit de lumiere.
    n: [Vec3; 4],
    clair: [f32; 4],
    tuile: Tile,
    uv: [[f32; 2]; 4],
    couleur: [u8; 3],
    /// Sa couleur dans une icone, sans dessin de matiere.
    icone: [u8; 3],
    morceau: u16,
    /// Une matiere transparente : une piece posee la montre a part, a travers.
    pub verre: bool,
    /// De l'etoffe : sur un engin, elle se plie (`toile`).
    toile: bool,
    /// De l'eau dessinee : une piece posee ne la montre pas, elle montre celle qui s'y trouve vraiment.
    pub eau: bool,
    verre_couleur: [u8; 3],
}

pub struct Vue {
    pub plan: Plan,
    /// Son rang dans l'ordre d'arrivee : la tuile de son icone en vient.
    pub rang: u32,
    /// Un outil dessine par un joueur : son icone se voit de face.
    outil: bool,
    /// Un ouvrage entier : la main et le sol le montrent de tout pres.
    fin: Option<Arc<Ouvrage>>,
    analyse: Arc<OnceLock<Option<Analyse>>>,
    /// Les cotes ou elle continue dans le bloc voisin (un bit par face de `FACES`, dans son propre sens).
    suite: u8,
    forme: OnceLock<Vec<Carre>>,
}

#[derive(Default)]
struct Registre {
    vues: HashMap<u64, Arc<Vue>>,
    rangs: Vec<u64>,
    /// Les pieces posees contre d'autres : leur peau se prolonge.
    suites: HashMap<(u64, u8), Arc<Vue>>,
}

static REGISTRE: RwLock<Option<Registre>> = RwLock::new(None);

fn avec<T>(f: impl FnOnce(&mut Registre) -> T) -> T {
    let mut r = REGISTRE.write().unwrap_or_else(|e| e.into_inner());
    f(r.get_or_insert_with(|| {
        let mut r = Registre::default();
        for (k, p) in sc::modeles() {
            r.ajoute(*k, p.clone(), false, None);
        }
        r
    }))
}

impl Registre {
    fn ajoute(&mut self, cle: u64, plan: Plan, outil: bool, fin: Option<Arc<Ouvrage>>) {
        if !self.vues.contains_key(&cle) {
            sc::retenir(&plan);
            let rang = self.rangs.len() as u32;
            self.rangs.push(cle);
            self.vues.insert(cle, Arc::new(Vue { plan, rang, outil, fin, analyse: Default::default(), suite: 0, forme: OnceLock::new() }));
        }
    }
}

/// Un plan que le serveur nous apprend, ou qu'on vient de dessiner.
pub fn apprendre(plan: Plan) -> u64 {
    let k = sc::cle(&plan);
    avec(|r| r.ajoute(k, plan, false, None));
    k
}
/// Un ouvrage que le serveur nous apprend : reduit a seize cubes, il a son icone et se tient a la main.
pub fn apprendre_ouvrage(o: Ouvrage) -> u64 {
    let (p, outil, fin) = (o.en_petit(), shared::outils::usage(&o).is_some(), Arc::new(o.allege(40)));
    let k = shared::ateliers::apprendre(o);
    avec(|r| r.ajoute(sc::cle_de(k), p, outil, Some(fin)));
    k
}
pub fn recevoir(list: &[Vec<u8>]) {
    for p in list.iter().filter_map(|o| Plan::lire(o)) {
        apprendre(p);
    }
}

/// La piece de cette parure.
pub fn vue(art: u64) -> Option<Arc<Vue>> {
    avec(|r| r.vues.get(&sc::cle_de(art)).cloned())
}

/// La piece de cette parure, posee contre d'autres (`suite` : les faces du monde ou il y en a une) : sa peau se prolonge chez elles.
pub fn vue_suivie(art: u64, suite: u8) -> Option<Arc<Vue>> {
    let v = vue(art)?;
    if suite == 0 {
        return Some(v);
    }
    let r = geometrie::tour(shared::science::tour_de(art));
    let suite = (0..6).filter(|f| suite >> geometrie::face_de(geometrie::tourne_i(&r, geometrie::FACES[*f])) & 1 == 1).fold(0, |a, f| a | 1 << f);
    Some(avec(|r| r.suites.entry((sc::cle_de(art), suite)).or_insert_with(|| Arc::new(Vue { plan: v.plan.clone(), rang: v.rang, outil: v.outil, fin: v.fin.clone(), analyse: v.analyse.clone(), suite, forme: OnceLock::new() })).clone()))
}

/// La tuile de l'icone d'une piece.
pub fn tuile(art: u64) -> Tile {
    vue(art).map_or(shared::apport::T_SCIENCE + shared::apport::S_PIECE, |v| shared::apport::T_PLANS + v.rang)
}

/// L'icone d'une taille : dalle, escalier, pente...
pub fn tuile_de_taille(t: u8) -> Tile {
    // Une cle qu'aucun plan ne prend : elles y sont brassees sur soixante-quatre bits.
    let cle = u64::MAX - t as u64;
    shared::apport::T_PLANS + avec(|r| {
        if !r.vues.contains_key(&cle) {
            r.ajoute(cle, Plan::default(), false, None);
            let l = crate::peau::bouts((t, 0)).iter().map(|b| Carre { p: b.p, n: b.n, icone: [206, 210, 218], ..carre(2, Vec3::ZERO, Vec3::ONE, &Corps::massif(2), u16::MAX) }).collect();
            let _ = r.vues[&cle].forme.set(l);
        }
        r.vues[&cle].rang
    })
}

/// Le nom d'une piece : celui de son plan.
pub fn nom(art: u64) -> Option<String> {
    vue(art).map(|v| v.plan.nom.clone()).filter(|n| !n.is_empty())
}

/// Le vide ne se voit pas : il ne se dessine que dans la grille de l'atelier.
pub fn invisible(c: &Corps) -> bool {
    c.m().nature == matieres::Nature::Vide
}

/// L'eau d'un plan : un creux, et ce qu'on y verse en posant la piece.
pub(crate) fn eau(c: &Corps) -> bool {
    c.m().mot == "eau"
}

fn plein(c: &Corps) -> bool {
    c.forme != Forme::Fil && !c.m().transparente
}

impl Vue {
    #[cfg(test)]
    pub fn neuve(plan: Plan) -> Vue {
        Vue { plan, rang: 0, outil: false, fin: None, analyse: Default::default(), suite: 0, forme: OnceLock::new() }
    }
    pub fn analyse(&self) -> Option<&Analyse> {
        self.analyse.get_or_init(|| Analyse::de(&self.plan).ok()).as_ref()
    }
    pub fn a_du_verre(&self) -> bool {
        self.carres().iter().any(|c| c.verre && !c.eau)
    }
    pub fn carres(&self) -> &[Carre] {
        self.forme.get_or_init(|| match &self.fin {
            Some(o) => {
                // Un ouvrage entier, ramene a la taille d'un bloc : assis au sol, au milieu.
                let (a, b) = o.bornes().unwrap_or(([0; 3], [0; 3]));
                let cote = (0..3).map(|k| b[k] - a[k] + 1).max().unwrap_or(1) as f32;
                let bas = Vec3::from(std::array::from_fn::<f32, 3, _>(|k| a[k] as f32 - if k == 1 { 0.0 } else { (cote - (b[k] - a[k] + 1) as f32) / 2.0 }));
                let mut l = carres(&Champ { dims: o.dims, cases: (&o.cases[..]).into(), corps: &o.corps, morceaux: &[] }, 0);
                l.iter_mut().for_each(|c| c.p = c.p.map(|p| (p * 16.0 - bas) / cote));
                l
            }
            None => carres(&Champ { dims: [N; 3], cases: (&self.plan.cases[..]).into(), corps: &self.plan.corps, morceaux: self.analyse().map_or(&[], |a| &a.cases) }, self.suite),
        })
    }
}

/// Les deux axes d'une face, dans l'ordre de sa tuile : u vers la droite, v vers le bas.
fn axes(f: usize) -> (Vec3, Vec3) {
    let c = FACES[f].1.map(Vec3::from);
    (c[1] - c[0], c[0] - c[3])
}

/// La place d'un point dans la tuile de sa face, sur un bloc entier.
pub(crate) fn sur_tuile(f: usize, p: Vec3) -> [f32; 2] {
    let (u, v) = axes(f);
    let o = Vec3::from(FACES[f].1[3]);
    [(p - o).dot(u), (p - o).dot(v)]
}

/// Un volume de cubes a dessiner : une piece, ou un ouvrage entier.
pub(crate) struct Champ<'a> {
    pub dims: [usize; 3],
    pub cases: std::borrow::Cow<'a, [u8]>,
    pub corps: &'a [Corps],
    /// Le morceau de chaque case, plus un (`Analyse::cases`) ; vide : on ne les distingue pas.
    pub morceaux: &'a [u16],
}
impl Champ<'_> {
    fn rang(&self, p: [i32; 3]) -> Option<usize> {
        (0..3).all(|k| (0..self.dims[k] as i32).contains(&p[k])).then(|| p[0] as usize + self.dims[0] * (p[2] as usize + self.dims[2] * p[1] as usize))
    }
    fn place(&self, i: usize) -> [i32; 3] {
        [i % self.dims[0], i / (self.dims[0] * self.dims[2]), i / self.dims[0] % self.dims[2]].map(|x| x as i32)
    }
    fn voisine(&self, i: usize, f: usize) -> Option<usize> {
        let p = self.place(i);
        self.rang(std::array::from_fn(|k| p[k] + FACES[f].0[k]))
    }
    fn corps_de(&self, i: usize) -> Option<&Corps> {
        self.cases[i].checked_sub(1).and_then(|k| self.corps.get(k as usize))
    }
    fn morceau(&self, i: usize) -> u16 {
        // `cases` compte a partir de un : zero est de l'air.
        self.morceaux.get(i).and_then(|m| m.checked_sub(1)).unwrap_or(u16::MAX)
    }
}

/// Tout ce que l'on voit d'un volume. Ce qui est taille dans la masse n'a qu'une peau, lisse : ses cubes ne se voient plus. Un seizieme par
/// cube ; `suite` : les cotes ou il continue chez le voisin.
pub(crate) fn carres(ch: &Champ, suite: u8) -> Vec<Carre> {
    let mut out: Vec<Carre> = crate::peau::peau(ch.dims, &|p| ch.corps_de(ch.rang(p)?).copied(), &|p| ch.rang(p).map_or(u16::MAX, |i| ch.morceau(i)), std::array::from_fn(|f| suite >> f & 1 == 1))
        .into_iter()
        .map(|q| Carre { p: q.p.map(|v| v / 16.0), n: q.n, clair: q.clair, uv: q.uv, ..carre(q.face, Vec3::ZERO, Vec3::ONE, &q.corps, q.groupe) })
        .collect();
    let brut = |c: &Corps| c.forme != Forme::Fil && !invisible(c) && !crate::peau::lissable(c);
    if !ch.corps.iter().any(|c| c.forme == Forme::Fil || brut(c)) {
        return out;
    }
    // Ce qui a son dessin a soi : une toile, un piston, un trou ; en grands rectangles, coupes tous les seize cubes.
    for f in 0..6 {
        let axe = f / 2;
        let (b, c) = [(1, 2), (0, 2), (0, 1)][axe];
        let (nb, nc) = (ch.dims[b], ch.dims[c]);
        for couche in 0..ch.dims[axe] {
            // Ce que montre chaque case de cette couche.
            let mut vu = vec![vec![None::<(u8, u16)>; nc]; nb];
            for (j, ligne) in vu.iter_mut().enumerate() {
                for (k, v) in ligne.iter_mut().enumerate() {
                    let mut p = [0; 3];
                    (p[axe], p[b], p[c]) = (couche as i32, j as i32, k as i32);
                    let Some(i) = ch.rang(p) else { continue };
                    let Some(x) = ch.corps_de(i).filter(|x| brut(x)) else { continue };
                    let voisin = ch.voisine(i, f);
                    if x.forme == Forme::Perce && x.axe as usize / 2 == axe && voisin.is_none_or(|q| ch.cases[q] == 0) {
                        percer(&mut out, f, p, x, ch.morceau(i));
                        continue;
                    }
                    // Ce qui coulisse decouvrira ce qu'il cache.
                    let cache = voisin.and_then(|q| ch.corps_de(q)).filter(|y| y.entier() && (y.forme == Forme::Coulisse) == (x.forme == Forme::Coulisse)).is_some_and(|y| plein(y) || (y.matiere == x.matiere && y.forme != Forme::Fil) || (x.m().transparente && invisible(y)));
                    if !cache {
                        *v = Some((ch.cases[i], ch.morceau(i)));
                    }
                }
            }
            for j in 0..nb {
                for k in 0..nc {
                    let Some(q) = vu[j][k] else { continue };
                    let l = (k..nc.min(k / N * N + N)).take_while(|z| vu[j][*z] == Some(q)).count();
                    let h = (j..nb.min(j / N * N + N)).take_while(|z| vu[*z][k..k + l].iter().all(|v| *v == Some(q))).count();
                    for ligne in &mut vu[j..j + h] {
                        ligne[k..k + l].fill(None);
                    }
                    let (mut mn, mut mx) = ([0.0f32; 3], [0.0f32; 3]);
                    (mn[axe], mx[axe]) = (couche as f32, couche as f32 + 1.0);
                    (mn[b], mx[b]) = (j as f32, (j + h) as f32);
                    (mn[c], mx[c]) = (k as f32, (k + l) as f32);
                    out.push(carre(f, Vec3::from(mn) / 16.0, Vec3::from(mx) / 16.0, &ch.corps[q.0 as usize - 1], q.1));
                }
            }
        }
    }
    // Les fils : une tige fine, un bras vers ce qu'elle touche ; ce qui va tout droit n'est qu'une seule tige.
    for i in 0..ch.cases.len() {
        let Some(x) = ch.corps_de(i).filter(|x| x.forme == Forme::Fil) else { continue };
        let r = (x.mesure as f32 * 1e-6 * 0.5).clamp(0.007, 0.03);
        let au_milieu = |i: usize| (Vec3::from(ch.place(i).map(|k| k as f32)) + 0.5) / 16.0;
        let m = au_milieu(i);
        let pareil = |q: Option<usize>| q.filter(|q| ch.cases[*q] == ch.cases[i] && ch.morceau(*q) == ch.morceau(i));
        let touche = |i: usize, f: usize| ch.voisine(i, f).map_or(true, |q| ch.cases[q] != 0);
        let mut droit = false;
        for a in 0..3 {
            let (av, ar) = (2 * a, 2 * a + 1);
            if pareil(ch.voisine(i, av)).is_none() && pareil(ch.voisine(i, ar)).is_none() {
                continue;
            }
            droit = true;
            // La tige part de son premier bout, et va jusqu'ou elle change ; elle rejoint ce qui la touche a chacun.
            if pareil(ch.voisine(i, ar)).is_some() {
                continue;
            }
            let mut fin = i;
            while let Some(q) = pareil(ch.voisine(fin, av)) {
                fin = q;
            }
            let bout = |j: usize, f: usize| if touche(j, f) { 1.0 / 32.0 } else { r };
            let d = [Vec3::X, Vec3::Y, Vec3::Z][a];
            let cote = (Vec3::ONE - d) * r;
            let (mn, mx) = (m - cote - d * bout(i, ar), au_milieu(fin) + cote + d * bout(fin, av));
            for f in 0..6 {
                out.push(carre(f, mn, mx, x, ch.morceau(i)));
            }
        }
        let bras: Vec<usize> = (0..6).filter(|f| touche(i, *f) && !(droit && (pareil(ch.voisine(i, *f)).is_some() || pareil(ch.voisine(i, *f ^ 1)).is_some()))).collect();
        let mut boite = |mn: Vec3, mx: Vec3, sauf: Option<usize>| {
            for f in (0..6).filter(|f| Some(*f) != sauf) {
                out.push(carre(f, mn, mx, x, ch.morceau(i)));
            }
        };
        if !droit {
            boite(m - r, m + r, None);
        }
        for f in bras {
            let d = Vec3::from(FACES[f].0.map(|v| v as f32));
            let (a, b) = (m + d * r, m + d / 32.0);
            let cote = (Vec3::ONE - d.abs()) * r;
            boite(a.min(b) - cote, a.max(b) + cote, Some(f ^ 1));
        }
    }
    out
}

/// La face d'une case percee : quatre bords, et le trou, un peu en retrait.
fn percer(out: &mut Vec<Carre>, f: usize, p: [i32; 3], x: &Corps, morceau: u16) {
    let axe = f / 2;
    let (b, c) = [(1, 2), (0, 2), (0, 1)][axe];
    let r = (x.mesure as f32 / 62_500.0).clamp(0.12, 0.9) / 2.0;
    let (bas, haut) = (0.5 - r, 0.5 + r);
    let base = Vec3::from(p.map(|v| v as f32));
    let fond = if f % 2 == 0 { (0.0, 0.9) } else { (0.1, 1.0) };
    for (cb, cc, trou) in [((0.0, 1.0), (0.0, bas), false), ((0.0, 1.0), (haut, 1.0), false), ((0.0, bas), (bas, haut), false), ((haut, 1.0), (bas, haut), false), ((bas, haut), (bas, haut), true)] {
        let (mut mn, mut mx) = ([0.0f32; 3], [0.0f32; 3]);
        (mn[axe], mx[axe]) = if trou { fond } else { (0.0, 1.0) };
        (mn[b], mx[b]) = cb;
        (mn[c], mx[c]) = cc;
        let mut q = carre(f, (base + Vec3::from(mn)) / 16.0, (base + Vec3::from(mx)) / 16.0, x, morceau);
        if trou {
            (q.tuile, q.couleur, q.icone) = (shared::apport::T_SCIENCE + shared::apport::S_POLE, [30, 30, 34], [30, 30, 34]);
        }
        out.push(q);
    }
}

/// L'habit d'un cube qui a une sorte : les planches de cerisier ont leur fil, la laine teinte sa teinte. Ce qui n'est pas un bloc plein prend
/// la couleur de son icone.
pub fn habit(c: &Corps, f: usize) -> Option<(Tile, [u8; 3])> {
    use shared::blocks as bl;
    let n = shared::sortes::nuance_de(c);
    if n == 0 {
        return None;
    }
    let id = if shared::craft::is_family(n) { *shared::craft::members(n).first()? } else { n };
    if bl::is_block_item(id) && bl::shape(id as bl::B) == bl::Shape::Cube {
        let t = bl::tile(id as bl::B, 0, f);
        // Le bois d'une grume montre partout son fil.
        return Some((t, [255; 3]));
    }
    Some((shared::apport::T_SCIENCE + shared::apport::S_NEUTRE, teinte(c)))
}
/// La couleur d'un cube, de loin : celle de sa matiere, ou celle de la chose dont il vient.
pub fn teinte(c: &Corps) -> [u8; 3] {
    let n = shared::sortes::nuance_de(c);
    if n == 0 {
        return c.m().couleur;
    }
    let id = if shared::craft::is_family(n) { shared::craft::members(n).first().copied().unwrap_or(n) } else { n };
    thread_local!(static VUES: std::cell::RefCell<HashMap<u32, [u8; 3]>> = Default::default());
    if let Some(k) = VUES.with(|v| v.borrow().get(&id).copied()) {
        return k;
    }
    let icone = shared::items::icon(id);
    let k = crate::pages::moyenne(icone).unwrap_or(c.m().couleur);
    if crate::pages::fixe(icone) {
        return k;
    }
    VUES.with(|v| v.borrow_mut().insert(id, k));
    k
}

fn carre(f: usize, mn: Vec3, mx: Vec3, x: &Corps, morceau: u16) -> Carre {
    let p = FACES[f].1.map(|c| mn + Vec3::from(c) * (mx - mn));
    // Un dessin de matiere couvre seize cubes.
    let coin = (mn + 1e-4).floor();
    let uv = p.map(|q| sur_tuile(f, q - coin));
    let rgb = x.m().couleur;
    let (tuile, couleur) = match x.forme {
        // Les spires tournent autour de l'axe : elles rayent les flancs en travers de lui.
        Forme::Bobine => {
            let (u, _) = axes(f);
            let axe = Vec3::from(FACES[x.axe as usize % 6].0.map(|v| v as f32));
            (shared::apport::T_SCIENCE + if u.dot(axe).abs() > 0.5 { shared::apport::S_SPIRES_DEBOUT } else { shared::apport::S_SPIRES }, rgb)
        }
        // Le nord d'un aimant est rouge, son sud bleu.
        Forme::Aimant if x.axe as usize == f => (shared::apport::T_SCIENCE + shared::apport::S_POLE, [226, 66, 52]),
        Forme::Aimant if x.axe as usize ^ 1 == f => (shared::apport::T_SCIENCE + shared::apport::S_POLE, [58, 104, 214]),
        Forme::Grave => (shared::apport::T_SCIENCE + if x.m().transparente { shared::apport::S_VITRE } else { shared::apport::S_PUCE }, [255; 3]),
        Forme::Imprime => (shared::apport::T_SCIENCE + shared::apport::S_CARTE, [255; 3]),
        _ => habit(x, f).unwrap_or((shared::apport::T_SCIENCE + x.matiere as Tile, [255; 3])),
    };
    let icone = match x.forme {
        Forme::Aimant if x.axe as usize / 2 == f / 2 => couleur,
        Forme::Bobine => rgb.map(|v| (v as f32 * 0.86) as u8),
        Forme::Grave if x.m().transparente => [30, 32, 40],
        Forme::Grave => [58, 62, 84],
        Forme::Imprime => [116, 112, 60],
        _ => teinte(x),
    };
    Carre { p, n: [Vec3::from(FACES[f].0.map(|v| v as f32)); 4], clair: [1.0; 4], tuile, uv, couleur, icone, morceau, verre: x.m().transparente && x.forme == Forme::Massif, toile: x.toile(), eau: eau(x), verre_couleur: rgb }
}

/// La rotation d'une piece posee.
pub fn tour(k: u8) -> Mat3 {
    let t = geometrie::tour(k);
    // `tour` donne ses lignes ; glam veut les colonnes.
    Mat3::from_cols_array_2d(&[0, 1, 2].map(|c| [0, 1, 2].map(|l| t[l][c] as f32)))
}

/// L'ombrage d'une face tournee n'importe comment.
pub(crate) fn ombre(n: Vec3) -> f32 {
    let k = [n.x, n.y, n.z];
    (0..3).map(|a| k[a] * k[a] * SHADE[a * 2 + (k[a] < 0.0) as usize] as f32).sum::<f32>() / 255.0
}

/// La couleur d'un morceau chaud, et la part qu'elle prend.
pub fn lueur(t: u16) -> Option<([u8; 3], f32)> {
    let (c, k) = matieres::rougeoiement(t as f64);
    (k > 0.01).then_some((c, k as f32))
}

/// Le verre d'une piece posee, dans la liste des transparents : clair, un peu plus marque sur les flancs.
pub fn pousser_verre(out: &mut Vec<Vtx>, v: &Vue, m: Mat3, o: Vec3, oeil: Vec3, (chaud, glisses): (&[u16], &[Glisse]), lumiere: [u8; 4]) {
    let uv = crate::ui::Ui::white();
    for c in v.carres().iter().filter(|c| c.verre && !c.eau && chaud.get(c.morceau as usize) != Some(&0)) {
        let o = o + glisse_de(glisses, c.morceau);
        // Les faces tournees vers l'oeil seulement : une paroi ne se voit pas deux fois.
        if (m * c.n.iter().fold(Vec3::ZERO, |a, b| a + *b)).dot(oeil - (o + m * c.p[0])) <= 0.0 {
            continue;
        }
        for k in [0, 1, 2, 0, 2, 3] {
            let s = ombre(m * c.n[k]);
            let [r, g, b] = c.verre_couleur.map(|v| (v as f32 * s) as u8);
            out.push(Vtx { pos: (o + m * c.p[k]).to_array(), uv, color: [r, g, b, 62], light: lumiere, tint: NO_TINT });
        }
    }
}

/// Un morceau qui a coulisse, et de combien.
pub type Glisse = (u16, Vec3);

fn glisse_de(l: &[Glisse], morceau: u16) -> Vec3 {
    l.iter().find(|g| g.0 == morceau).map_or(Vec3::ZERO, |g| g.1)
}

/// Ou en sont les coulisseaux d'une piece, `depuis` secondes apres la nouvelle.
pub fn glisses(etat: Option<&PieceVue>, depuis: f32) -> Vec<Glisse> {
    etat.map_or(Vec::new(), |e| e.glisses.iter().map(|(m, axe, s, v)| (*m, [Vec3::X, Vec3::Y, Vec3::Z][*axe as usize % 3] * (s + v * depuis.min(0.12)))).collect())
}

/// Les cases d'une piece posee, dans le sens du monde, ses coulisseaux ou ils en sont : 0, libre ; 1, plein ; 2, plein, mais on voit
/// au travers.
fn obstacles(a: &Analyse, orientation: u8, etat: &PieceVue) -> Vec<u8> {
    let inverse = geometrie::inverse(&geometrie::tour(orientation));
    let mut cases = vec![0u8; CASES];
    for (i, c) in cases.iter_mut().enumerate() {
        let local = sc::machine::vers_piece(&inverse, place(i));
        if let Some(x) = a.cases[local].checked_sub(1).map(|m| &a.morceaux[m as usize].corps).filter(|x| !matches!(x.forme, Forme::Fil | Forme::Coulisse)) {
            *c = 1 + x.m().transparente as u8;
        }
    }
    for i in 0..CASES {
        let local = sc::machine::vers_piece(&inverse, place(i));
        let Some(m) = a.cases[local].checked_sub(1).filter(|m| a.morceaux[*m as usize].corps.forme == Forme::Coulisse) else { continue };
        let (axe, de) = etat.glisses.iter().find(|g| g.0 == m).map_or((0, 0), |g| (g.1 as usize % 3, (g.2 * 16.0).round() as i32));
        let mut p = place(i).map(|x| x as i32);
        p[axe] += de;
        if p.iter().all(|x| (0..N as i32).contains(x)) {
            cases[rang(p.map(|x| x as usize))] = 1;
        }
    }
    cases
}

/// Le creux qui part de la case `graine`, sous la hauteur `h` (m) : ses cases, et combien de couches.
fn creux(cases: &[u8], graine: u16, h: f32) -> (Vec<bool>, usize) {
    let couches = ((h * 16.0 - 1e-3).ceil().max(1.0) as usize).min(N);
    let mut dedans = vec![false; CASES];
    let mut file = vec![graine as usize % CASES];
    while let Some(i) = file.pop() {
        if cases[i] == 0 && !std::mem::replace(&mut dedans[i], true) {
            file.extend((0..6).filter_map(|f| voisine(i, f)));
        }
    }
    (0..CASES).filter(|i| place(*i)[1] >= couches).for_each(|i| dedans[i] = false);
    // Au-dela du bord d'un bac, l'air du dehors n'en tient rien : une poche qui touche le bord du bloc, sans la graine, n'est pas a lui.
    let mut vues = vec![false; CASES];
    for i in 0..CASES {
        if !dedans[i] || vues[i] {
            continue;
        }
        let (mut poche, mut k) = (vec![i], 0);
        vues[i] = true;
        while let Some(j) = poche.get(k).copied() {
            k += 1;
            for q in (0..6).filter_map(|f| voisine(j, f)) {
                if dedans[q] && !std::mem::replace(&mut vues[q], true) {
                    poche.push(q);
                }
            }
        }
        if !poche.contains(&(graine as usize % CASES)) && poche.iter().any(|j| { let p = place(*j); p[1] == 0 || [p[0], p[2]].iter().any(|x| *x == 0 || *x == N - 1) }) {
            poche.iter().for_each(|j| dedans[*j] = false);
        }
    }
    (dedans, couches)
}

/// L'eau que tient une piece posee en `coin` : elle part de la case que le serveur a dite, et remplit le creux jusqu'a sa
/// hauteur. On en montre le dessus, et ce que le verre laisse voir.
pub fn pousser_eau(out: &mut Vec<Vtx>, v: &Vue, coin: Vec3, orientation: u8, etat: &PieceVue, lumiere: [u8; 4]) {
    let Some(a) = v.analyse() else { return };
    let cases = obstacles(a, orientation, etat);
    let blanc = crate::ui::Ui::white();
    let mut quad = |p: [Vec3; 4], s: f32| {
        for k in [0, 1, 2, 0, 2, 3] {
            out.push(Vtx { pos: (coin + p[k]).to_array(), uv: blanc, color: [(58.0 * s) as u8, (112.0 * s) as u8, (208.0 * s) as u8, 150], light: lumiere, tint: NO_TINT });
        }
    };
    for (graine, h) in &etat.eaux {
        let (mouille, couches) = creux(&cases, *graine, *h);
        let y_de = |y: usize| ((y + 1) as f32 / 16.0).min(*h);
        for y in 0..couches {
            for z in 0..N {
                let dessus = |x: usize| mouille[rang([x, y, z])] && (y + 1 >= couches || !mouille[rang([x, y + 1, z])] && cases[rang([x, y + 1, z])] != 1);
                let mut x = 0;
                while x < N {
                    let l = (x..N).take_while(|x| dessus(*x)).count();
                    if l > 0 {
                        let (x0, x1, z0, z1, h) = (x as f32 / 16.0, (x + l) as f32 / 16.0, z as f32 / 16.0, (z + 1) as f32 / 16.0, y_de(y));
                        quad([Vec3::new(x0, h, z1), Vec3::new(x1, h, z1), Vec3::new(x1, h, z0), Vec3::new(x0, h, z0)], 1.0);
                    }
                    x += l.max(1);
                }
            }
        }
        for i in (0..CASES).filter(|i| mouille[*i]) {
            for f in [0, 1, 4, 5] {
                if voisine(i, f).is_none_or(|q| mouille[q] || cases[q] != 2) {
                    continue;
                }
                let p = place(i);
                let (mn, haut) = (Vec3::from(p.map(|x| x as f32)) / 16.0, y_de(p[1]));
                quad(FACES[f].1.map(|c| Vec3::new(mn.x + c[0] as f32 / 16.0, if c[1] as f32 > 0.5 { haut } else { mn.y }, mn.z + c[2] as f32 / 16.0)), SHADE[f] as f32 / 255.0);
            }
        }
    }
}

/// Les tas que tient une piece posee : des morceaux, un grain par case, et sous eux ou par-dessus, ce qui a fondu, lisse. Ce qui est
/// chaud rougeoie de la couleur de sa temperature.
pub fn pousser_tas(out: &mut Vec<Vtx>, v: &Vue, coin: Vec3, orientation: u8, etat: &PieceVue, lumiere: [u8; 4]) {
    let Some(a) = v.analyse() else { return };
    let cases = obstacles(a, orientation, etat);
    let blanc = crate::ui::Ui::white();
    for t in &etat.tas {
        let mut couche = |substance: u8, de: f32, h: f32, grain: bool| {
            let Some(s) = (substance as usize).checked_sub(1).and_then(|k| sc::substances::SUBSTANCES.get(k)).filter(|_| h > de + 1e-3) else { return };
            let (plein, couches) = creux(&cases, t.case, h);
            // Un tas qui ne brule pas de lui-meme n'eclaire que par sa chaleur ; un feu montre des braises et des morceaux noirs.
            let chaleur = lueur(t.t);
            for i in (0..CASES).filter(|i| plein[*i]) {
                let p = place(i);
                let (bas, haut) = ((p[1] as f32 / 16.0).max(de), ((p[1] + 1) as f32 / 16.0).min(h));
                if haut <= bas {
                    continue;
                }
                let alea = if grain { crate::pixels::art::rnd(p[0] as i32 + 16 * p[1] as i32, p[2] as i32, 9300) } else { 0.5 };
                for f in [0, 1, 2, 4, 5] {
                    let libre = match voisine(i, f) {
                        _ if f == 2 && p[1] + 1 < couches => false,
                        Some(q) => !plein[q] && cases[q] != 1 || f == 2,
                        None => true,
                    };
                    if !libre {
                        continue;
                    }
                    let ombre = SHADE[f] as f32 / 255.0 * if grain { 0.72 + 0.5 * alea } else { 1.0 };
                    let mut rgb = s.couleur.map(|c| (c as f32 * ombre).min(255.0));
                    let mut lum = lumiere;
                    if let Some((g, k)) = chaleur {
                        let k = k.sqrt() * if grain && t.feu { 0.45 + 0.55 * alea } else { 1.0 };
                        rgb = std::array::from_fn(|z| rgb[z] + (g[z] as f32 - rgb[z]) * k);
                        lum[1] = lum[1].max((k * 255.0) as u8);
                        lum[2] = lum[2].max((k * k * 255.0) as u8);
                    }
                    let mn = Vec3::new(p[0] as f32 / 16.0, 0.0, p[2] as f32 / 16.0);
                    let q = FACES[f].1.map(|c| Vec3::new(mn.x + c[0] as f32 / 16.0, if c[1] as f32 > 0.5 { haut } else { bas }, mn.z + c[2] as f32 / 16.0));
                    for k in [0, 1, 2, 0, 2, 3] {
                        out.push(Vtx { pos: (coin + q[k]).to_array(), uv: blanc, color: [rgb[0] as u8, rgb[1] as u8, rgb[2] as u8, 255], light: lum, tint: NO_TINT });
                    }
                }
            }
        };
        couche(t.fondu, 0.0, t.bain, false);
        couche(t.solide, t.bain, t.morceaux, true);
    }
}

/// Ou se pose ce qui cuit dans ce four : la sole la plus haute qui soit a l'abri (la grille, au-dessus de la braise), au milieu, et la
/// place d'une chose a sa droite (m).
pub fn sole(v: &Vue, orientation: u8, etat: &PieceVue) -> Option<(Vec3, f32)> {
    let a = v.analyse()?;
    let mut cases = obstacles(a, orientation, etat);
    // Une grille de fil porte ce que l'on y pose.
    let inverse = geometrie::inverse(&geometrie::tour(orientation));
    let mut fils = vec![false; CASES];
    for i in 0..CASES {
        fils[i] = a.cases[sc::machine::vers_piece(&inverse, place(i))].checked_sub(1).is_some_and(|m| a.morceaux[m as usize].corps.forme == Forme::Fil);
        cases[i] = cases[i].max(fils[i] as u8);
    }
    let mut mieux: Option<(usize, usize, Vec<[usize; 3]>)> = None;
    for y in 1..N - 2 {
        let l: Vec<[usize; 3]> = (0..N * N).map(|k| [k % N, y, k / N]).filter(|p| {
            let c = |y: usize| cases[rang([p[0], y, p[2]])];
            // Dans un four, une sole a l'abri ; a l'air, seule une grille au-dessus des braises.
            c(y - 1) != 0 && c(y) == 0 && c(y + 1) == 0 && (fils[rang([p[0], y - 1, p[2]])] || (y + 2..N).any(|y| c(y) != 0))
        }).collect();
        // Une sole de six cubes suffit ; la plus haute est celle ou l'on pose, l'autre est le foyer.
        if l.len() >= 6 && mieux.as_ref().is_none_or(|m| l.len().min(24) + y >= m.0) {
            mieux = Some((l.len().min(24) + y, y, l));
        }
    }
    let (_, y, l) = mieux?;
    let n = l.len() as f32;
    let m = l.iter().fold(Vec3::ZERO, |s, p| s + Vec3::new(p[0] as f32 + 0.5, 0.0, p[2] as f32 + 0.5)) / n;
    let large = (n.sqrt() / 16.0 * 0.5).clamp(0.12, 0.3);
    Some((Vec3::new(m.x / 16.0, y as f32 / 16.0, m.z / 16.0), large))
}

/// Un lot tenu ou jete : une loupe de metal, ou un petit tas, de la couleur de sa matiere.
pub fn pousser_lot(out: &mut Vec<Vtx>, origin: Vec3, basis: [Vec3; 3], size: f32, art: u64, light: [u8; 4]) {
    let Some(c) = shared::lots::compo(art) else { return };
    let rgb = shared::lots::couleur(&c);
    let [u, v] = crate::ui::Ui::white();
    let faces = [[u, v, u, v]; 6];
    let boites: &[([f32; 3], [f32; 3])] = if shared::lots::de_metal(&c) {
        &[([0.0, -0.22, 0.0], [0.36, 0.12, 0.2]), ([-0.04, -0.06, 0.02], [0.26, 0.06, 0.14])]
    } else {
        &[([0.0, -0.26, 0.0], [0.38, 0.08, 0.32]), ([-0.06, -0.12, 0.04], [0.24, 0.08, 0.2]), ([0.12, -0.1, -0.1], [0.12, 0.08, 0.12]), ([-0.02, 0.0, 0.0], [0.12, 0.06, 0.1])]
    };
    for (k, (at, demi)) in boites.iter().enumerate() {
        let t = 0.88 + 0.12 * (k % 3) as f32;
        let au = origin + (basis[0] * at[0] + basis[1] * at[1] + basis[2] * at[2]) * size;
        crate::push_box(out, au, basis, Vec3::ZERO, Vec3::from(*demi) * size, [(rgb[0] as f32 * t) as u8, (rgb[1] as f32 * t) as u8, (rgb[2] as f32 * t) as u8, 255], crate::Tex::Faces(&faces), light);
    }
}

/// Dessine une piece : `m` et `o` la placent (un point p de la piece va en o + m p).
pub fn pousser(out: &mut Vec<Vtx>, v: &Vue, m: Mat3, o: Vec3, etat: (&[u16], &[Glisse]), lumiere: [u8; 4], verre: bool) {
    pousser_sauf(out, v, m, o, etat, lumiere, |c| c.verre && !verre)
}
/// De meme, sans l'etoffe.
pub fn pousser_sans_toile(out: &mut Vec<Vtx>, v: &Vue, m: Mat3, o: Vec3, etat: (&[u16], &[Glisse]), lumiere: [u8; 4]) {
    pousser_sauf(out, v, m, o, etat, lumiere, |c| c.verre || c.toile)
}
fn pousser_sauf(out: &mut Vec<Vtx>, v: &Vue, m: Mat3, o: Vec3, (chaud, glisses): (&[u16], &[Glisse]), lumiere: [u8; 4], sauf: impl Fn(&Carre) -> bool) {
    let blanc = crate::ui::Ui::white();
    // Une base en miroir (la main en vue subjective) retourne chaque carre.
    let ordre: [usize; 6] = if m.determinant() < 0.0 { [0, 2, 1, 0, 3, 2] } else { [0, 1, 2, 0, 2, 3] };
    let echelle = m.x_axis.length().max(1e-6);
    for c in v.carres().iter().filter(|c| !sauf(c)) {
        let t = chaud.get(c.morceau as usize).copied().unwrap_or(293);
        // Ce qui a cede n'est plus la.
        if t == 0 {
            continue;
        }
        let o = o + glisse_de(glisses, c.morceau);
        let (mut rgb, mut lum, mut uni) = (c.couleur.map(|v| v as f32), lumiere, false);
        // Ce qui rougeoie s'eclaire : son ombre s'efface.
        let mut ombree = 1.0;
        if let Some((g, k)) = lueur(t) {
            // Il rougeoie : sa couleur passe a celle de sa temperature, et il s'eclaire lui-meme.
            uni = k > 0.12;
            let base = v.analyse().and_then(|a| a.morceaux.get(c.morceau as usize)).map_or([128; 3], |x| x.corps.m().couleur);
            for z in 0..3 {
                let froid = if uni { base[z] as f32 } else { rgb[z] };
                rgb[z] = froid + (g[z] as f32 - froid) * k.sqrt();
            }
            ombree = 1.0 - k.sqrt();
            lum[1] = lum[1].max((k.sqrt() * 255.0) as u8);
            lum[2] = lum[2].max((k * 255.0) as u8);
        }
        let (tu, tv) = crate::atlas::tile_uv(c.tuile);
        let sommet = |k: usize| {
            let uv = if uni { blanc } else { [tu + c.uv[k][0].clamp(0.004, 0.996) / 32.0, tv + c.uv[k][1].clamp(0.004, 0.996) / 32.0] };
            let s = 1.0 + (ombre(m * c.n[k] / echelle) * c.clair[k] - 1.0) * ombree;
            let [r, g, b] = rgb.map(|v| (v * s) as u8);
            Vtx { pos: (o + m * c.p[k]).to_array(), uv, color: [r, g, b, 255], light: lum, tint: NO_TINT }
        };
        for k in ordre {
            out.push(sommet(k));
        }
    }
}

/// Les memes, pour une vue de l'atelier : un cube y vaut un, et la lumiere y est toujours pleine.
pub(crate) fn en_scene(l: &[Carre]) -> (Vec<Vtx>, Vec<Vtx>) {
    let (mut plein, mut clair) = (Vec::new(), Vec::new());
    for c in l {
        let (tu, tv) = crate::atlas::tile_uv(c.tuile);
        let coin: [Vtx; 4] = std::array::from_fn(|k| {
            let s = ombre(c.n[k]) * c.clair[k];
            let [r, g, b] = if c.verre { c.verre_couleur } else { c.couleur }.map(|v| (v as f32 * s) as u8);
            Vtx { pos: (c.p[k] * 16.0).to_array(), uv: [tu + c.uv[k][0].clamp(0.004, 0.996) / 32.0, tv + c.uv[k][1].clamp(0.004, 0.996) / 32.0], color: [r, g, b, if c.verre { 105 } else { 255 }], light: [255; 4], tint: NO_TINT }
        });
        let out = if c.verre { &mut clair } else { &mut plein };
        out.extend([0, 1, 2, 0, 2, 3].map(|k| coin[k]));
    }
    (plein, clair)
}

/// La place d'une piece posee en `coin` : son orientation, et la rotation de son rotor `depuis` secondes apres la nouvelle.
pub fn place_de(coin: Vec3, orientation: u8, etat: Option<&PieceVue>, depuis: f32) -> (Mat3, Vec3) {
    let r = tour(orientation);
    let moitie = Vec3::splat(0.5);
    let Some((axe, centre, angle, vitesse)) = etat.and_then(|e| e.rotor) else { return (r, coin + moitie - r * moitie) };
    let a = angle + vitesse * depuis.min(3.0);
    let q = Mat3::from_axis_angle([Vec3::X, Vec3::Y, Vec3::Z][axe as usize % 3], a);
    let c = Vec3::from(centre);
    (q * r, coin + c + q * (moitie - c) - q * r * moitie)
}

/// Une piece tenue, portee ou jetee : `basis` et `size` comme pour les autres objets.
pub fn pousser_objet(out: &mut Vec<Vtx>, origin: Vec3, basis: [Vec3; 3], size: f32, art: u64, light: [u8; 4]) {
    if let Some(v) = vue(art) {
        // Un ouvrage entier est assis au fond de son bloc : la main le prend par son milieu, et le montre un peu plus grand.
        let (k, haut) = if v.fin.is_some() { (1.3, v.carres().iter().flat_map(|c| c.p).map(|p| p.y).fold(0.0, f32::max)) } else { (1.0, 1.0) };
        let m = Mat3::from_cols(basis[0], basis[1], basis[2]) * size * k;
        pousser(out, &v, m, origin - m * Vec3::new(0.5, haut / 2.0, 0.5), (&[], &[]), light, true);
    }
}

/// Un outil dessine par un joueur, dresse comme ceux du jeu : le manche en bas, la tete en haut, ce qui mord du cote des x.
struct Dresse {
    vue: Arc<Vue>,
    /// Un point p de la piece va en `tourne * p - milieu`, dans une boite haute d'un.
    tourne: Mat3,
    milieu: Vec3,
}
fn dresse(art: u64) -> Option<Arc<Dresse>> {
    static FAITS: Mutex<Option<HashMap<u64, Arc<Dresse>>>> = Mutex::new(None);
    let mut f = FAITS.lock().unwrap_or_else(|e| e.into_inner());
    let f = f.get_or_insert_with(HashMap::new);
    if let Some(d) = f.get(&art) {
        return Some(d.clone());
    }
    let (vue, o) = (vue(art)?, shared::ateliers::connu(art)?);
    let [haut, cote] = shared::outils::tenue(&o)?.map(|v| Vec3::from(v.map(|x| x as f32)));
    let tourne = Mat3::from_cols(cote, haut, cote.cross(haut)).transpose();
    let (a, b) = vue.carres().iter().flat_map(|c| c.p).map(|p| tourne * p).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
    let k = 1.0 / (b.y - a.y).max(1e-3);
    let d = Arc::new(Dresse { vue, tourne: tourne * k, milieu: (a + b) * 0.5 * k });
    f.insert(art, d.clone());
    Some(d)
}
/// Cet outil se montre-t-il tel qu'un joueur l'a dessine ?
pub fn dessine(id: shared::items::Id, art: u64) -> bool {
    art != 0 && shared::outils::dessine(&shared::items::Stack { art, ..shared::items::Stack::new(id, 1) }) && dresse(art).is_some()
}
/// Ce four du jeu, pose de ce cote : la piece que l'on voit.
pub fn four(b: shared::blocks::B, m: u8) -> Option<u64> {
    static CLES: [OnceLock<Option<u64>>; 2] = [const { OnceLock::new() }; 2];
    let k = (b == shared::blocks::SMOKER) as usize;
    let cle = (*CLES[k].get_or_init(|| shared::ro::plan_du_four(b).map(|p| apprendre(p.clone()))))?;
    Some(sc::parure(cle, shared::ro::tour_du_four(m)))
}
/// Ce que montre vraiment un objet : un four ne se voit jamais autrement que bati.
pub fn reel(id: shared::items::Id, art: u64) -> (shared::items::Id, u64) {
    match (art == 0 && shared::ro::bati(id)).then(|| four(id, 0)).flatten() {
        Some(a) => (shared::apport::PIECE, a),
        None => (id, art),
    }
}
/// Le meme, tenu, porte ou jete.
pub fn pousser_outil(out: &mut Vec<Vtx>, origin: Vec3, basis: [Vec3; 3], size: f32, art: u64, light: [u8; 4]) {
    if let Some(d) = dresse(art) {
        let m = Mat3::from_cols(basis[0], basis[1], basis[2]) * size;
        pousser(out, &d.vue, m * d.tourne, origin - m * d.milieu, (&[], &[]), light, true);
    }
}

/// Un objet que l'on ne connait que par son dessin plat et par son schema : un canoe, des skis, une hache. On le montre tel qu'on le batit.
pub struct Bati {
    vue: Vue,
    /// Sa plus grande longueur (m), et sa boite quand elle vaut un.
    pub grand: f32,
    pub boite: [Vec3; 2],
}
pub fn bati(id: shared::items::Id) -> Option<Arc<Bati>> {
    type Faits = HashMap<shared::items::Id, Option<Arc<Bati>>>;
    static FAITS: Mutex<Option<(u64, Faits)>> = Mutex::new(None);
    if shared::blocks::is_block_item(id) || crate::pages::fixe(shared::items::icon(id)) {
        return None;
    }
    let mut f = FAITS.lock().unwrap_or_else(|e| e.into_inner());
    let edition = shared::mods::edition() as u64;
    let (e, f) = f.get_or_insert_with(|| (edition, HashMap::new()));
    if *e != edition {
        f.clear();
        *e = edition;
    }
    let neuf = || {
        // (Un schema tire du dessin n'en dit pas plus que lui : seize cubes de cote, et plat.)
        let m = shared::modeles::de(id).filter(|m| m.dims.iter().any(|n| *n > 16) || m.dims.iter().all(|n| *n > 2))?;
        let vue = Vue { plan: Plan::default(), rang: 0, outil: false, fin: Some(Arc::new(m.ouvrage())), analyse: Default::default(), suite: 0, forme: OnceLock::new() };
        let boite = vue.carres().iter().flat_map(|c| c.p).fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(p), b.max(p)));
        Some(Arc::new(Bati { vue, grand: m.grand() as f32, boite: [boite.0, boite.1] }))
    };
    f.entry(id).or_insert_with(neuf).clone()
}
impl Bati {
    /// Un outil se dresse, le manche en bas ; le reste est comme on l'a bati.
    fn tourne(&self, outil: bool) -> Mat3 {
        let d = self.boite[1] - self.boite[0];
        match outil {
            true if d.x > d.y && d.x > d.z => Mat3::from_cols(Vec3::Y, -Vec3::X, Vec3::Z),
            true if d.z > d.y => Mat3::from_cols(Vec3::X, -Vec3::Z, Vec3::Y),
            _ => Mat3::IDENTITY,
        }
    }
    /// Son milieu en `origin`, sa plus grande longueur valant `size`.
    pub fn pousser(&self, out: &mut Vec<Vtx>, id: shared::items::Id, origin: Vec3, basis: [Vec3; 3], size: f32, light: [u8; 4]) {
        let outil = crate::postes::chose::longue(&shared::items::Stack::new(id, 1));
        let m = Mat3::from_cols(basis[0], basis[1], basis[2]) * self.tourne(outil) * size;
        pousser(out, &self.vue, m, origin - m * ((self.boite[0] + self.boite[1]) * 0.5), (&[], &[]), light, true);
    }
}

/// L'icone d'un plan, 32 pixels de cote. Ce qui est mince se voit de face, comme on l'a dessine ; le reste se voit de biais.
pub fn icone(rang_: u32) -> Option<Vec<u32>> {
    let v = avec(|r| r.rangs.get(rang_ as usize).and_then(|k| r.vues.get(k)).cloned())?;
    let biais = || if v.fin.is_some() || v.plan.vide() { vu_de_biais(v.carres(), 0.94) } else { dessin(&v.plan) };
    Some(if v.outil { de_face(&v.plan).unwrap_or_else(biais) } else { biais() })
}
/// Un dessin de seize pixels, vu du cote ou il est mince : le bord d'en haut prend la lumiere, celui d'en bas l'ombre.
fn de_face(plan: &Plan) -> Option<Vec<u32>> {
    let pleins: Vec<[usize; 3]> = (0..shared::science::plan::CASES).filter(|i| plan.corps_de(*i).is_some_and(|c| !invisible(c))).map(place).collect();
    let borne = |k: usize| pleins.iter().fold((99, 0), |(a, b), p| (a.min(p[k]), b.max(p[k])));
    let l = [0, 1, 2].map(|k| { let (a, b) = borne(k); (b + 1).saturating_sub(a) });
    let mince = [2, 0, 1].into_iter().min_by_key(|k| l[*k])?;
    // Couche, on le voit d'en haut ; de profil, du cote des x.
    let case = |x: usize, y: usize, z: usize| match mince { 2 => [x, 15 - y, 15 - z], 0 => [15 - z, 15 - y, 15 - x], _ => [x, 15 - z, y] };
    let face: Vec<Option<[u8; 3]>> = (0..256).map(|i| (0..16).find_map(|z| plan.corps_de(rang(case(i % 16, i / 16, z))).filter(|c| !invisible(c)).map(teinte))).collect();
    // Au milieu de l'icone.
    let (x0, x1, y0, y1) = (0..256).filter(|i| face[*i].is_some()).fold((16, 0, 16, 0), |(a, b, c, d), i| (a.min(i % 16), b.max(i % 16), c.min(i / 16), d.max(i / 16)));
    let (dx, dy) = ((15 - x1) as i32 - x0 as i32, (15 - y1) as i32 - y0 as i32);
    let de = |x: i32, y: i32| (0..16).contains(&x).then_some(()).filter(|_| (0..16).contains(&y)).and_then(|_| face[(y * 16 + x) as usize]);
    let mut img = vec![0u32; 32 * 32];
    for (i, px) in img.iter_mut().enumerate() {
        let (x, y) = (i as i32 % 32 - dx, i as i32 / 32 - dy);
        let (cx, cy) = (x.div_euclid(2), y.div_euclid(2));
        if let Some(c) = de(cx, cy) {
            let clair = de(cx, cy - 1).is_none() || de(cx - 1, cy).is_none();
            let sombre = de(cx, cy + 1).is_none() || de(cx + 1, cy).is_none();
            let k = if clair && !sombre { 1.14 } else if sombre && !clair { 0.72 } else { 0.95 };
            *px = hexa(c.map(|v| v as f32 * k));
        }
    }
    Some(img)
}

/// Un plan vu de biais, 32 pixels de cote.
pub fn dessin(plan: &Plan) -> Vec<u32> {
    vu_de_biais(&carres(&Champ { dims: [N; 3], cases: (&plan.cases[..]).into(), corps: &plan.corps, morceaux: &[] }, 0), 0.55)
}
/// Le dessin de cette peau, vue du coin (1, 1, 1) : seize points par pixel, pour des bords nets et des ronds bien ronds. Il tient au moins
/// cette part de la case.
fn vu_de_biais(l: &[Carre], part: f32) -> Vec<u32> {
    const FIN: usize = 4;
    const L: usize = 32 * FIN;
    let avant = -Vec3::ONE.normalize();
    let droite = Vec3::new(1.0, 0.0, -1.0).normalize();
    let haut = droite.cross(avant);
    let sur = |p: Vec3| {
        let p = (p - 0.5) * 16.0;
        Vec3::new((p.dot(droite) / 13.6 * 15.5 + 16.0) * FIN as f32, (16.0 - p.dot(haut) / 13.6 * 15.5) * FIN as f32, p.dot(avant))
    };
    let (mut a, mut b) = ([f32::MAX; 2], [f32::MIN; 2]);
    l.iter().flat_map(|c| c.p.map(sur)).for_each(|q| for k in 0..2 { (a[k], b[k]) = (a[k].min(q[k]), b[k].max(q[k])) });
    let grand = (b[0] - a[0]).max(b[1] - a[1]).max(1.0);
    let zoom = (part * L as f32 / grand).max(1.0);
    let sur = |p: Vec3| {
        let q = sur(p);
        if zoom == 1.0 { q } else { Vec3::new((q.x - (a[0] + b[0]) / 2.0) * zoom + L as f32 / 2.0, (q.y - (a[1] + b[1]) / 2.0) * zoom + L as f32 / 2.0, q.z) }
    };
    let mut fond = vec![(f32::MAX, [0.0f32; 3]); L * L];
    let mut verre = vec![(f32::MAX, [0.0f32; 3]); L * L];
    for c in l {
        let q = c.p.map(sur);
        let teinte: [[f32; 3]; 4] = std::array::from_fn(|k| {
            let n = c.n[k];
            // Le dessus en pleine lumiere, un flanc a mi-ombre, l'autre dans l'ombre ; un biais, entre les deux.
            let s = (n.y.max(0.0).powi(2) + 0.8 * n.x.max(0.0).powi(2) + 0.62 * n.z.max(0.0).powi(2) + 0.5 * n.min(Vec3::ZERO).length_squared()) * c.clair[k];
            c.icone.map(|v| v as f32 * s)
        });
        let img = if c.verre { &mut verre } else { &mut fond };
        for t in [[0, 1, 2], [0, 2, 3]] {
            let [a, b, d] = t.map(|k| q[k]);
            let aire = (b.x - a.x) * (d.y - a.y) - (b.y - a.y) * (d.x - a.x);
            // Ce qui tourne le dos ne se voit pas.
            if aire > -1e-6 {
                continue;
            }
            let borne = |x: f32| x.clamp(0.0, L as f32 - 1.0) as usize;
            for y in borne(a.y.min(b.y).min(d.y))..=borne(a.y.max(b.y).max(d.y)) {
                for x in borne(a.x.min(b.x).min(d.x))..=borne(a.x.max(b.x).max(d.x)) {
                    let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                    let u = ((b.x - px) * (d.y - py) - (b.y - py) * (d.x - px)) / aire;
                    let v = ((d.x - px) * (a.y - py) - (d.y - py) * (a.x - px)) / aire;
                    let w = 1.0 - u - v;
                    if u < -1e-4 || v < -1e-4 || w < -1e-4 {
                        continue;
                    }
                    let z = u * a.z + v * b.z + w * d.z;
                    let case = &mut img[y * L + x];
                    if z < case.0 {
                        *case = (z, std::array::from_fn(|k| u * teinte[t[0]][k] + v * teinte[t[1]][k] + w * teinte[t[2]][k]));
                    }
                }
            }
        }
    }
    (0..32 * 32).map(|i| {
        let (x, y) = (i % 32, i / 32);
        let (mut n, mut seul, mut c) = (0, 0, [0.0; 3]);
        for k in 0..FIN * FIN {
            let j = (y * FIN + k / FIN) * L + x * FIN + k % FIN;
            let (f, v) = (fond[j], verre[j]);
            let devant = v.0 < f.0;
            let t = match (f.0 < f32::MAX, devant) {
                (true, true) => [0, 1, 2].map(|z| f.1[z] * 0.72 + v.1[z] * 0.28),
                (true, false) => f.1,
                (false, true) => { seul += 1; v.1 }
                _ => continue,
            };
            n += 1;
            (0..3).for_each(|z| c[z] += t[z]);
        }
        if n * 2 < FIN * FIN {
            return 0;
        }
        // Rien que du verre : un reflet de loin en loin.
        let k = if seul * 2 <= n { 1.0 } else if (x + y) % 11 < 2 { 1.25 } else { 0.86 };
        hexa(c.map(|v| v / n as f32 * k))
    }).collect()
}

fn hexa(c: [f32; 3]) -> u32 {
    let [r, g, b] = c.map(|v| v.clamp(0.0, 255.0) as u32);
    0xFF00_0000 | r << 16 | g << 8 | b
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque modele a une forme et une icone ; les faces de deux cases voisines n'y sont pas, et un bloc plein n'a que six
    /// carres.
    #[test]
    fn chaque_modele_se_dessine() {
        for (k, p) in sc::modeles() {
            let v = vue(*k).unwrap();
            assert!(!v.carres().is_empty() && v.carres().len() < 6000, "{} : {}", p.nom, v.carres().len());
            assert!(v.carres().iter().all(|c| c.p.iter().all(|q| q.min_element() > -1e-4 && q.max_element() < 1.0001)), "{}", p.nom);
            assert!(dessin(p).iter().filter(|c| **c != 0).count() > 20, "{}", p.nom);
            assert_eq!(nom(*k).as_deref(), Some(p.nom.as_str()));
            // Chaque carre montre la chaleur de son propre morceau, pas celle du voisin ; et rien du vide.
            let a = v.analyse().unwrap();
            for c in v.carres().iter().filter(|c| !c.eau) {
                let x = a.morceaux[c.morceau as usize].corps;
                assert!(!invisible(&x) && x.m().transparente == (c.verre || x.forme != Forme::Massif && x.m().transparente), "{}", p.nom);
                assert!(!(shared::apport::T_SCIENCE..shared::apport::T_SCIENCE + shared::apport::S_SPIRES).contains(&c.tuile) || c.tuile - shared::apport::T_SCIENCE == x.matiere as Tile, "{}", p.nom);
            }
        }
        let mut plan = Plan::nouveau("bloc");
        plan.remplir(Corps::massif(2), |_| true);
        assert_eq!(Vue::neuve(plan).carres().len(), 6);
    }

    /// Une piece tournee reste dans son bloc, et la rotation d'un rotor garde son axe en place.
    #[test]
    fn une_piece_tourne_autour_de_son_axe() {
        for k in 0..24 {
            let (m, o) = place_de(Vec3::ZERO, k, None, 0.0);
            assert!((m.determinant() - 1.0).abs() < 1e-5);
            for c in [Vec3::ZERO, Vec3::ONE] {
                let p = o + m * c;
                assert!(p.min_element() > -1e-4 && p.max_element() < 1.0001, "{k} {p}");
            }
        }
        let e = PieceVue { pos: [0; 3], rotor: Some((0, [0.5, 0.5, 0.5], 1.0, 2.0)), chaud: vec![], glisses: vec![], eaux: vec![], tas: vec![], mets: vec![] };
        let (m, o) = place_de(Vec3::ZERO, 0, Some(&e), 0.5);
        assert!((o + m * Vec3::new(0.2, 0.5, 0.5) - Vec3::new(0.2, 0.5, 0.5)).length() < 1e-5);
        assert!((o + m * Vec3::new(0.2, 1.0, 0.5) - Vec3::new(0.2, 0.5 + 0.5 * 2f32.cos(), 0.5 + 0.5 * 2f32.sin())).length() < 1e-5);
    }
}

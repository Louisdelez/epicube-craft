//! Les pieces de l'atelier, a l'ecran : les plans connus du client, leur forme en carres, leur dessin dans le monde et en
//! main, leur icone. Une case vaut un seizieme de bloc, comme les pixels des autres blocs ; un morceau chaud rougeoie de la
//! couleur de sa temperature ; un rotor tourne entre deux nouvelles du serveur.
use crate::gfx::{Vtx, NO_TINT};
use crate::mesh::{FACES, SHADE};
use glam::{Mat3, Vec3};
use shared::blocks::Tile;
use shared::proto::PieceVue;
use shared::science::{self as sc, geometrie, matieres, plan::*, Analyse, Plan};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock, RwLock};

/// Un carre : ses quatre coins (la piece va de 0 a 1), sa face, sa tuile, la part qu'il en montre, sa couleur.
pub struct Carre {
    pub p: [Vec3; 4],
    pub face: usize,
    tuile: Tile,
    uv: [[f32; 2]; 4],
    couleur: [u8; 3],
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
    forme: OnceLock<(Option<Analyse>, Vec<Carre>)>,
}

#[derive(Default)]
struct Registre {
    vues: HashMap<u64, Arc<Vue>>,
    rangs: Vec<u64>,
}

static REGISTRE: RwLock<Option<Registre>> = RwLock::new(None);

fn avec<T>(f: impl FnOnce(&mut Registre) -> T) -> T {
    let mut r = REGISTRE.write().unwrap_or_else(|e| e.into_inner());
    f(r.get_or_insert_with(|| {
        let mut r = Registre::default();
        for (k, p) in sc::modeles() {
            r.ajoute(*k, p.clone());
        }
        r
    }))
}

impl Registre {
    fn ajoute(&mut self, cle: u64, plan: Plan) {
        if !self.vues.contains_key(&cle) {
            let rang = self.rangs.len() as u32;
            self.rangs.push(cle);
            self.vues.insert(cle, Arc::new(Vue { plan, rang, forme: OnceLock::new() }));
        }
    }
}

/// Un plan que le serveur nous apprend, ou qu'on vient de dessiner.
pub fn apprendre(plan: Plan) -> u64 {
    let k = sc::cle(&plan);
    avec(|r| r.ajoute(k, plan));
    k
}
/// Un ouvrage que le serveur nous apprend : reduit a seize cubes, il a son icone et se tient a la main.
pub fn apprendre_ouvrage(o: shared::science::ouvrage::Ouvrage) -> u64 {
    let p = o.en_petit();
    let k = shared::ateliers::apprendre(o);
    avec(|r| r.ajoute(sc::cle_de(k), p));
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

/// La tuile de l'icone d'une piece.
pub fn tuile(art: u64) -> Tile {
    vue(art).map_or(shared::apport::T_SCIENCE + shared::apport::S_PIECE, |v| shared::apport::T_PLANS + v.rang)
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
fn eau(c: &Corps) -> bool {
    c.m().mot == "eau"
}

fn plein(c: &Corps) -> bool {
    c.forme != Forme::Fil && !c.m().transparente
}

impl Vue {
    pub fn neuve(plan: Plan) -> Vue {
        Vue { plan, rang: 0, forme: OnceLock::new() }
    }
    fn forme(&self) -> &(Option<Analyse>, Vec<Carre>) {
        self.forme.get_or_init(|| {
            let a = Analyse::de(&self.plan).ok();
            let c = carres(&self.plan, a.as_ref());
            (a, c)
        })
    }
    pub fn analyse(&self) -> Option<&Analyse> {
        self.forme().0.as_ref()
    }
    pub fn a_du_verre(&self) -> bool {
        self.carres().iter().any(|c| c.verre && !c.eau)
    }
    pub fn carres(&self) -> &[Carre] {
        &self.forme().1
    }
}

/// Les deux axes d'une face, dans l'ordre de sa tuile : u vers la droite, v vers le bas.
fn axes(f: usize) -> (Vec3, Vec3) {
    let c = FACES[f].1.map(Vec3::from);
    (c[1] - c[0], c[0] - c[3])
}

/// La place d'un point dans la tuile de sa face, sur un bloc entier.
fn sur_tuile(f: usize, p: Vec3) -> [f32; 2] {
    let (u, v) = axes(f);
    let o = Vec3::from(FACES[f].1[3]);
    [(p - o).dot(u), (p - o).dot(v)]
}

/// Les faces visibles d'un plan, reunies en grands rectangles ; les fils, en tiges.
fn carres(plan: &Plan, a: Option<&Analyse>) -> Vec<Carre> {
    // `cases` compte a partir de un : zero est de l'air.
    let morceau = |i: usize| a.and_then(|a| a.cases.get(i)?.checked_sub(1)).unwrap_or(u16::MAX);
    let mut out = Vec::new();
    for f in 0..6 {
        let n = FACES[f].0;
        let axe = f / 2;
        let (b, c) = [(1, 2), (0, 2), (0, 1)][axe];
        for couche in 0..N {
            // Ce que montre chaque case de cette couche.
            let mut vu = [[None::<(u8, u16)>; N]; N];
            for (j, ligne) in vu.iter_mut().enumerate() {
                for (k, v) in ligne.iter_mut().enumerate() {
                    let mut p = [0; 3];
                    (p[axe], p[b], p[c]) = (couche, j, k);
                    let i = rang(p);
                    let Some(x) = plan.corps_de(i).filter(|x| x.forme != Forme::Fil && !invisible(x)) else { continue };
                    if x.forme == Forme::Perce && x.axe as usize / 2 == axe && voisine(i, f).is_none_or(|q| plan.cases[q] == 0) {
                        percer(&mut out, f, p, x, morceau(i));
                        continue;
                    }
                    // Ce qui coulisse decouvrira ce qu'il cache.
                    let cache = voisine(i, f).and_then(|q| plan.corps_de(q)).filter(|y| (y.forme == Forme::Coulisse) == (x.forme == Forme::Coulisse)).is_some_and(|y| plein(y) || (y.matiere == x.matiere && y.forme != Forme::Fil) || (x.m().transparente && invisible(y)));
                    if !cache {
                        *v = Some((plan.cases[i], morceau(i)));
                    }
                }
            }
            for j in 0..N {
                for k in 0..N {
                    let Some(q) = vu[j][k] else { continue };
                    let l = (k..N).take_while(|z| vu[j][*z] == Some(q)).count();
                    let h = (j..N).take_while(|z| vu[*z][k..k + l].iter().all(|v| *v == Some(q))).count();
                    for ligne in &mut vu[j..j + h] {
                        ligne[k..k + l].fill(None);
                    }
                    let (mut mn, mut mx) = ([0.0f32; 3], [0.0f32; 3]);
                    (mn[axe], mx[axe]) = (couche as f32, couche as f32 + 1.0);
                    (mn[b], mx[b]) = (j as f32, (j + h) as f32);
                    (mn[c], mx[c]) = (k as f32, (k + l) as f32);
                    let x = plan.corps[q.0 as usize - 1];
                    out.push(carre(f, Vec3::from(mn) / 16.0, Vec3::from(mx) / 16.0, &x, q.1, n));
                }
            }
        }
    }
    // Les fils : une tige fine, un bras vers ce qu'elle touche ; ce qui va tout droit n'est qu'une seule tige.
    for i in 0..CASES {
        let Some(x) = plan.corps_de(i).filter(|x| x.forme == Forme::Fil) else { continue };
        let r = (x.mesure as f32 * 1e-6 * 0.5).clamp(0.007, 0.03);
        let m = (Vec3::from(place(i).map(|k| k as f32)) + 0.5) / 16.0;
        let pareil = |q: Option<usize>| q.filter(|q| plan.cases[*q] == plan.cases[i] && morceau(*q) == morceau(i));
        let touche = |i: usize, f: usize| voisine(i, f).map_or(true, |q| plan.cases[q] != 0);
        let mut droit = false;
        for a in 0..3 {
            let (av, ar) = (2 * a, 2 * a + 1);
            if pareil(voisine(i, av)).is_none() && pareil(voisine(i, ar)).is_none() {
                continue;
            }
            droit = true;
            // La tige part de son premier bout, et va jusqu'ou elle change ; elle rejoint ce qui la touche a chacun.
            if pareil(voisine(i, ar)).is_some() {
                continue;
            }
            let mut fin = i;
            while let Some(q) = pareil(voisine(fin, av)) {
                fin = q;
            }
            let bout = |j: usize, f: usize| if touche(j, f) { 1.0 / 32.0 } else { r };
            let d = [Vec3::X, Vec3::Y, Vec3::Z][a];
            let n = (Vec3::from(place(fin).map(|k| k as f32)) + 0.5) / 16.0;
            let cote = (Vec3::ONE - d) * r;
            let (mn, mx) = (m - cote - d * bout(i, ar), n + cote + d * bout(fin, av));
            for f in 0..6 {
                out.push(carre(f, mn, mx, x, morceau(i), FACES[f].0));
            }
        }
        let bras: Vec<usize> = (0..6).filter(|f| touche(i, *f) && !(droit && (pareil(voisine(i, *f)).is_some() || pareil(voisine(i, *f ^ 1)).is_some()))).collect();
        let mut boite = |mn: Vec3, mx: Vec3, sauf: Option<usize>| {
            for f in (0..6).filter(|f| Some(*f) != sauf) {
                out.push(carre(f, mn, mx, x, morceau(i), FACES[f].0));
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
fn percer(out: &mut Vec<Carre>, f: usize, p: [usize; 3], x: &Corps, morceau: u16) {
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
        let mut q = carre(f, (base + Vec3::from(mn)) / 16.0, (base + Vec3::from(mx)) / 16.0, x, morceau, FACES[f].0);
        if trou {
            (q.tuile, q.couleur) = (shared::apport::T_SCIENCE + shared::apport::S_POLE, [30, 30, 34]);
        }
        out.push(q);
    }
}

fn carre(f: usize, mn: Vec3, mx: Vec3, x: &Corps, morceau: u16, _n: [i32; 3]) -> Carre {
    let p = FACES[f].1.map(|c| mn + Vec3::from(c) * (mx - mn));
    let uv = p.map(|q| sur_tuile(f, q));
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
        _ => (shared::apport::T_SCIENCE + x.matiere as Tile, [255; 3]),
    };
    Carre { p, face: f, tuile, uv, couleur, morceau, verre: x.m().transparente && x.forme == Forme::Massif, toile: x.toile(), eau: eau(x), verre_couleur: rgb }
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
        let n = m * Vec3::from(FACES[c.face].0.map(|v| v as f32));
        // Les faces tournees vers l'oeil seulement : une paroi ne se voit pas deux fois.
        if n.dot(oeil - (o + m * c.p[0])) <= 0.0 {
            continue;
        }
        let s = ombre(n);
        let [r, g, b] = c.verre_couleur.map(|v| (v as f32 * s) as u8);
        for k in [0, 1, 2, 0, 2, 3] {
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
        let n = m * Vec3::from(FACES[c.face].0.map(|v| v as f32)) / echelle;
        let s = ombre(n);
        let (mut rgb, mut lum, mut uni) = (c.couleur.map(|v| (v as f32 * s) as u8), lumiere, false);
        if let Some((g, k)) = lueur(t) {
            // Il rougeoie : sa couleur passe a celle de sa temperature, et il s'eclaire lui-meme.
            uni = k > 0.12;
            let base = v.analyse().and_then(|a| a.morceaux.get(c.morceau as usize)).map_or([128; 3], |x| x.corps.m().couleur);
            for z in 0..3 {
                let froid = if uni { base[z] as f32 * s } else { rgb[z] as f32 };
                rgb[z] = (froid + (g[z] as f32 - froid) * k.sqrt()) as u8;
            }
            lum[1] = lum[1].max((k.sqrt() * 255.0) as u8);
            lum[2] = lum[2].max((k * 255.0) as u8);
        }
        let (tu, tv) = crate::atlas::tile_uv(c.tuile);
        let sommet = |k: usize| {
            let uv = if uni { blanc } else { [tu + c.uv[k][0].clamp(0.004, 0.996) / 32.0, tv + c.uv[k][1].clamp(0.004, 0.996) / 32.0] };
            Vtx { pos: (o + m * c.p[k]).to_array(), uv, color: [rgb[0], rgb[1], rgb[2], 255], light: lum, tint: NO_TINT }
        };
        for k in ordre {
            out.push(sommet(k));
        }
    }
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
        let m = Mat3::from_cols(basis[0], basis[1], basis[2]) * size;
        pousser(out, &v, m, origin - m * Vec3::splat(0.5), (&[], &[]), light, true);
    }
}

/// L'icone d'un plan, 32 pixels de cote : la piece vue de biais, une case apres l'autre.
pub fn icone(rang_: u32) -> Option<Vec<u32>> {
    let v = avec(|r| r.rangs.get(rang_ as usize).and_then(|k| r.vues.get(k)).cloned())?;
    Some(dessin(&v.plan))
}

pub fn dessin(plan: &Plan) -> Vec<u32> {
    // On regarde du coin (1, 1, 1) vers le centre.
    let avant = -Vec3::ONE.normalize();
    let droite = Vec3::new(1.0, 0.0, -1.0).normalize();
    let haut = droite.cross(avant);
    let mut img = vec![0u32; 32 * 32];
    for y in 0..32 {
        for x in 0..32 {
            let (a, b) = ((x as f32 - 15.5) / 15.5 * 13.6, (15.5 - y as f32) / 15.5 * 13.6);
            let depart = Vec3::splat(8.0) + droite * a + haut * b - avant * 20.0;
            let (mut verre, mut avant_case) = (None::<[f32; 3]>, None);
            for pas in 0..320 {
                let p = depart + avant * (pas as f32 * 0.125);
                let c = p.floor();
                if c.min_element() < 0.0 || c.max_element() > 15.0 {
                    avant_case = Some(c);
                    continue;
                }
                let i = rang([c.x as usize, c.y as usize, c.z as usize]);
                if let Some(q) = plan.corps_de(i).filter(|q| !invisible(q)) {
                    // La face par ou l'on entre dit l'ombrage.
                    let d = avant_case.map_or(Vec3::Y, |k: Vec3| k - c);
                    let s = if d.y > 0.5 { 1.0 } else if d.x > 0.5 { 0.8 } else { 0.62 };
                    let base = match q.forme {
                        Forme::Aimant if d.y > 0.5 && q.axe == 2 || d.x > 0.5 && q.axe == 0 || d.z > 0.5 && q.axe == 4 => [226, 66, 52],
                        Forme::Aimant if d.y > 0.5 && q.axe == 3 || d.x > 0.5 && q.axe == 1 || d.z > 0.5 && q.axe == 5 => [58, 104, 214],
                        Forme::Bobine if (c.x + c.y + c.z) as i32 % 2 == 0 => q.m().couleur.map(|v| (v as f32 * 0.72) as u8),
                        _ => q.m().couleur,
                    };
                    let base = match q.forme {
                        Forme::Grave if q.m().transparente => [30, 32, 40],
                        Forme::Grave => [58, 62, 84],
                        Forme::Imprime if (c.x + 2.0 * c.y + c.z) as i32 % 5 < 2 => [206, 132, 72],
                        _ => base,
                    };
                    let rgb = base.map(|v| v as f32 * s);
                    let clair = q.m().transparente && q.forme != Forme::Grave;
                    if clair && verre.is_none() {
                        verre = Some(rgb);
                    } else if !clair {
                        let c = verre.map_or(rgb, |g| [0, 1, 2].map(|k| rgb[k] * 0.72 + g[k] * 0.28));
                        img[y * 32 + x] = hexa(c);
                        break;
                    }
                }
                avant_case = Some(c);
            }
            if img[y * 32 + x] == 0 {
                // Rien que du verre : un reflet de loin en loin, et son bord.
                if let Some(g) = verre {
                    img[y * 32 + x] = hexa(if (x + y) % 11 < 2 { g.map(|v| (v * 1.25).min(255.0)) } else { g.map(|v| v * 0.86) });
                }
            }
        }
    }
    img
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
                assert!(!(shared::apport::T_SCIENCE..shared::apport::T_SCIENCE + 64).contains(&c.tuile) || c.tuile - shared::apport::T_SCIENCE == x.matiere as Tile, "{}", p.nom);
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
        let e = PieceVue { pos: [0; 3], rotor: Some((0, [0.5, 0.5, 0.5], 1.0, 2.0)), chaud: vec![], glisses: vec![], eaux: vec![], tas: vec![] };
        let (m, o) = place_de(Vec3::ZERO, 0, Some(&e), 0.5);
        assert!((o + m * Vec3::new(0.2, 0.5, 0.5) - Vec3::new(0.2, 0.5, 0.5)).length() < 1e-5);
        assert!((o + m * Vec3::new(0.2, 1.0, 0.5) - Vec3::new(0.2, 0.5 + 0.5 * 2f32.cos(), 0.5 + 0.5 * 2f32.sin())).length() < 1e-5);
    }
}

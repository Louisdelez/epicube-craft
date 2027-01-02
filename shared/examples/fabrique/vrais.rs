//! Ce dont chaque chose est vraiment faite (`outils/fabrique/vrais.txt`) : tant de kilos de ceci, tant de cela. Son dessin dit ou chaque
//! matiere va, son poids dit combien. La ou elle ne remplit pas ses cubes, elle s'y met en feuille, en planche ou en barre, contre la
//! face du dehors : un poele de fonte a un metre de cote et pese cent kilos.
use crate::entrees::*;
use crate::vehicules::plaque;
use crate::voxels::*;
use crate::{repartir, rond};
use shared::blocks::{self as bl, Shape, B};
use shared::craft;
use shared::items::{self as it, Id};
use shared::science::geometrie::FACES;
use shared::science::matieres::{Nature, MATIERES};
use shared::science::ouvrage::{Ouvrage, RENARD};
use shared::science::plan::{Corps, Forme};
use shared::sortes::{self, kilos_du_cube, matiere_de, utile, Sorte};
use shared::woods;
use std::collections::HashMap;

#[derive(Clone, Copy, PartialEq)]
pub enum Taille {
    /// Un metre de cote, comme on le pose.
    Bloc,
    /// A l'echelle de ce qu'il pese.
    Poids,
    /// De cette longueur (m).
    Long(f64),
}
#[derive(Clone)]
pub struct Vrai {
    pub taille: Taille,
    pub l: Vec<Ingr>,
}
/// Les familles, par leur nom de tous les jours.
const FAMILLES: [(&str, Id); 6] =
    [("Planches", craft::ANY_PLANKS), ("Tronc", craft::ANY_LOG), ("Demi-bloc", craft::ANY_WOOD_SLAB), ("Pierre", craft::ANY_STONE), ("Braise", craft::ANY_COAL), ("Oeuf", craft::ANY_EGG)];

pub fn lire(t: &str, e: &Entrees) -> HashMap<Id, Vrai> {
    let mut noms: HashMap<String, Id> = HashMap::new();
    shared::commands::du_jeu().for_each(|id| { noms.entry(it::name(id)).or_insert(id); });
    let trouve = |nom: &str| FAMILLES.iter().find(|f| f.0 == nom).map(|f| f.1).or_else(|| noms.get(nom).copied()).unwrap_or_else(|| panic!("vrais.txt : {nom} ?"));
    let part = |x: &str| -> Ingr {
        let (nom, n) = x.trim().rsplit_once(' ').unwrap();
        let n: f64 = n.parse().unwrap_or_else(|_| panic!("vrais.txt : {x}"));
        if let Some(nom) = nom.strip_prefix('@') {
            let id = trouve(nom);
            return Ingr { s: Sorte::de("piece", id), kg: utile(id).unwrap_or(0.1) * n, compte: n, id, col: e.couleur(id) };
        }
        if let Some(m) = MATIERES.iter().find(|m| m.nom == nom) {
            return Ingr { s: Sorte::de(m.mot, 0), kg: n, compte: 0.0, id: 0, col: m.couleur.map(|c| c as f32) };
        }
        let id = trouve(nom);
        Ingr { s: Sorte { m: matiere_de(id), n: id }, kg: n, compte: 0.0, id, col: e.couleur(id) }
    };
    let mut r = HashMap::new();
    for l in t.lines().filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let p: Vec<&str> = l.split('|').map(str::trim).collect();
        let id: Id = p[0].parse().unwrap_or_else(|_| panic!("vrais.txt : {l}"));
        assert_eq!(it::name(id), p[1], "vrais.txt : {l}");
        let taille = match p[2] {
            "bloc" => Taille::Bloc,
            "poids" => Taille::Poids,
            m => Taille::Long(m.parse().unwrap_or_else(|_| panic!("vrais.txt : {l}"))),
        };
        assert!(r.insert(id, Vrai { taille, l: p[3].split(" + ").map(part).collect() }).is_none(), "vrais.txt : {l}, deux fois");
    }
    r
}
/// Une porte, une trappe, une tablette, une enseigne : du bois de trois centimetres, pas un madrier.
fn leger(e: &Entrees, d: &Devis) -> Option<Vrai> {
    let kg = match woods::of(d.id as B).filter(|_| bl::is_block_item(d.id))?.0 {
        woods::DOOR => 26.0,
        woods::TRAPDOOR => 12.0,
        woods::SHELF => 20.0,
        woods::EMA => 9.0,
        _ => return None,
    };
    let mut l = e.ingredients(d, true, 4);
    let gros = l.iter_mut().max_by(|a, b| a.kg.total_cmp(&b.kg))?;
    // (Le bambou est creux.)
    gros.kg = if gros.s.mot() == "bambou" { kg * 0.4 } else { kg };
    Some(Vrai { taille: Taille::Bloc, l })
}

/// Se met-il en feuille, de l'epaisseur que l'on veut ?
fn en_feuille(x: &Ingr) -> bool {
    x.s.matiere().nature == Nature::Metal && x.s.n == 0 || matches!(x.s.mot(), "papier" | "cuir" | "coton") && !bl::is_block_item(x.id)
}
/// La face par ou ce cube voit le dehors : la plus loin du milieu.
fn dehors(v: &Vox, c: usize) -> (usize, bool) {
    // (Ce qui est plat montre sa face.)
    if let Some(k) = (0..3).find(|k| v.d[*k] <= 2 && v.d.iter().any(|d| *d > 4)) {
        return (k, v.p(c)[k] + 1 == v.d[k] && v.d[k] > 1);
    }
    let p = v.p(c).map(|x| x as i32);
    let axe = |f: &[i32; 3]| (0..3).find(|k| f[*k] != 0).unwrap_or(1);
    let bord = |f: &[i32; 3]| { let k = axe(f); if f[k] > 0 { v.d[k] as i32 - 1 - p[k] } else { p[k] } };
    let f = FACES.iter().filter(|f| !v.plein([p[0] + f[0], p[1] + f[1], p[2] + f[2]])).min_by_key(|f| (bord(f), [0, 2, 1][axe(f)])).copied().unwrap_or([0, 1, 0]);
    let k = axe(&f);
    // (Les planches debout sont du cote du dedans : elles touchent celles d'a cote, et la caisse est close.)
    (k, (f[k] > 0) == (k == 1))
}
/// Les epaisseurs d'un cube de bois ou de pierre, de la plus lourde a la plus legere ; la derniere est une barre debout.
const EPAISSEURS: [(&str, f64); 4] = [("Cube", 1.0), ("Dalle", 0.5), ("Planche", 0.25), ("Planche fine", 0.125)];

pub fn faire(e: &Entrees, id: Id) -> Option<Ouvrage> {
    let d = e.devis.get(&id)?;
    let x = e.vrais.get(&id).cloned().or_else(|| leger(e, d))?;
    let bloc = bl::is_block_item(id);
    let (mut v, pas) = match e.kits.get(&id).filter(|_| !bloc) {
        Some(k) => (du_kit(k, 14), 0),
        None if !bloc => (du_dessin(e, it::icon(id), false), 0),
        None => {
            let forme = bl::shape(id as B);
            let large = if matches!(forme, Shape::Cube | Shape::Door | Shape::Trapdoor | Shape::Bed) { 2 } else { large_pour(id as B) };
            (du_bloc(e, id as B, large), large as u32 * 62_500_000)
        }
    };
    if v.compte() == 0 {
        v = du_dessin(e, it::icon(id), false);
    }
    Some(batir(&d.nom, v, &x, pas))
}

fn batir(nom: &str, mut v: Vox, x: &Vrai, bloc: u32) -> Ouvrage {
    let l = &x.l;
    // La place que prend chaque matiere (m3). Un cube de planches est une caisse : il pese moins que du bois plein.
    let place = |i: &Ingr, pas: u32| match i {
        i if i.s.entiere() || i.s.couche() => 0.0,
        i if pas == 0 || en_feuille(i) => i.kg / i.s.matiere().densite,
        i => i.kg * (pas as f64 * 1e-9).powi(3) / kilos_du_cube(pas, &i.s.corps()),
    };
    let tout: f64 = l.iter().map(|i| place(i, 0)).sum();
    // Un bloc qui tient dans sa peau est creux.
    if x.taille == Taille::Bloc {
        let mut peau = v.clone();
        peau.creuser();
        let dedans = peau.compte() as f64 * (bloc as f64 * 1e-9).powi(3);
        if tout < 0.5 * dedans || l.iter().map(|i| place(i, bloc)).sum::<f64>() < 1.05 * dedans {
            v = peau;
        }
    }
    let cubes = v.compte();
    let pieces: usize = l.iter().filter(|i| i.s.entiere()).map(|i| i.compte.round() as usize).sum();
    let vise = match x.taille {
        Taille::Bloc => bloc as f64 * 1e-9,
        Taille::Long(m) => m / v.etendue() as f64,
        Taille::Poids => (tout / cubes.saturating_sub(pieces).max(1) as f64).cbrt(),
    };
    let pas = if x.taille == Taille::Bloc { bloc } else { *RENARD.iter().min_by(|a, b| (**a as f64 * 1e-9 / vise).ln().abs().total_cmp(&(**b as f64 * 1e-9 / vise).ln().abs())).unwrap() };
    let a = pas as f64 * 1e-9;
    // (Ce qui ne remplit pas la moitie de ses cubes s'y met en planches : elles sont pleines, elles.)
    let mince = l.iter().map(|i| place(i, 0)).sum::<f64>() < 0.5 * cubes as f64 * a.powi(3);
    let m3 = |i: &Ingr| place(i, if mince { 0 } else { pas });
    let tout: f64 = l.iter().map(m3).sum();
    // Combien de cubes chacun prend : une piece en prend un, une couche sa surface, le reste se partage au volume.
    let mut n: Vec<usize> = l.iter().map(|i| match i {
        i if i.s.entiere() => i.compte.round() as usize,
        i if i.s.couche() => ((i.kg / (sortes::COUCHE * a * a)).round() as usize).clamp(1, cubes / 4 + 1),
        _ => 0,
    }).collect();
    let mut libre = cubes.saturating_sub(n.iter().sum()).max(1) as f64;
    // Ce qui ne se met pas en feuille garde un quart de cube d'epaisseur, quitte a tenir moins de place ; la tole couvre le reste.
    let tole = |i: &Ingr| m3(i) > 0.0 && en_feuille(i);
    let mince = tout < 0.25 * libre * a.powi(3) && l.iter().any(tole);
    for (k, i) in l.iter().enumerate().filter(|(_, i)| mince && m3(i) > 0.0 && !tole(i)) {
        n[k] = ((m3(i) / (0.25 * a.powi(3))).round() as usize).max(1);
        libre = (libre - n[k] as f64).max(1.0);
    }
    let reste: f64 = l.iter().filter(|i| !mince || tole(i)).map(m3).sum();
    for (k, i) in l.iter().enumerate().filter(|(_, i)| m3(i) > 0.0 && (!mince || tole(i))) {
        n[k] = ((m3(i) / reste * libre).round() as usize).max(1);
    }
    let gros = (0..l.len()).filter(|k| !mince || tole(&l[*k])).max_by(|a, b| m3(&l[*a]).total_cmp(&m3(&l[*b]))).unwrap();
    let exact: Vec<Option<usize>> = (0..l.len()).map(|k| l[k].s.entiere().then_some(n[k])).collect();
    let min: Vec<usize> = (0..l.len()).map(|k| if k == gros { 1 } else { n[k] }).collect();
    let max: Vec<usize> = (0..l.len()).map(|k| if k == gros { usize::MAX } else { n[k] }).collect();
    let qui = repartir(&v, l, &exact, &min, &max);
    let mut o = Ouvrage::neuf(nom, pas, v.d);
    for (k, i) in l.iter().enumerate() {
        let mut ici: Vec<usize> = (0..qui.len()).filter(|c| qui[*c] as usize == k + 1).collect();
        if ici.is_empty() {
            continue;
        }
        let corps = i.s.corps();
        let chacun = i.kg / ici.len() as f64;
        let mut pose = |c: usize, corps: Corps| {
            let j = o.i(v.p(c));
            o.cases[j] = o.numero(corps).expect("palette");
        };
        if i.s.entiere() || i.s.couche() || chacun > 0.9 * kilos_du_cube(pas, &corps) {
            ici.into_iter().for_each(|c| pose(c, corps));
        } else if en_feuille(i) {
            let um = rond((chacun / (i.s.matiere().densite * a * a) * 1e6).clamp(50.0, 60_000.0));
            ici.into_iter().for_each(|c| pose(c, Corps { matiere: i.s.m, forme: Forme::Feuille, mesure: um, axe: 2 * dehors(&v, c).0 as u8, taille: (0, 0) }));
        } else {
            // Entre deux epaisseurs : la plus forte en bas, autant qu'il en faut pour que le poids y soit.
            let taille = |j: usize, c: usize| match EPAISSEURS.get(j) {
                Some(("Cube", _)) => corps,
                Some(t) => { let (axe, haut) = dehors(&v, c); plaque(corps, *t, axe, haut) }
                None => corps.en(crate::auteurs::taille_ou("Barre", |x, _, z| (x - 0.5).abs().max((z - 0.5).abs()) < 0.125)),
            };
            let w: Vec<f64> = (0..=EPAISSEURS.len()).map(|j| kilos_du_cube(pas, &taille(j, ici[0]))).collect();
            let j = (0..w.len() - 1).rfind(|j| w[*j] >= chacun).unwrap_or(0);
            let part = ((chacun - w[j + 1]) / (w[j] - w[j + 1]).max(1e-12)).clamp(0.0, 1.0);
            ici.sort_by_key(|c| v.p(*c)[1]);
            let fort = (part * ici.len() as f64).round() as usize;
            for (r, c) in ici.into_iter().enumerate() {
                pose(c, taille(if r < fort { j } else { j + 1 }, c));
            }
        }
    }
    o
}

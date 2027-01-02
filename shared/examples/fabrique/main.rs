//! La fabrique des schemas : de l'ancien devis de chaque objet du jeu (ses ingredients), de son modele en volume et de ses textures,
//! elle fait un ouvrage que l'on monte cube par cube, avec de vraies cotes et de vrais poids. Elle ne sert qu'a ecrire
//! `shared/data/schemas.bin` : cargo run -p shared --example fabrique --profile verif -- outils/fabrique shared/data/schemas.bin [planches]
mod auteurs;
mod cotes;
mod entrees;
mod maison;
mod vehicules;
mod voxels;
mod vrais;

use entrees::*;
use shared::blocks::{self as bl, Shape, B};
use shared::items::{self as it, Id};
use shared::modeles;
use shared::science::matieres::Nature;
use shared::science::ouvrage::{Ouvrage, RENARD};
use shared::science::plan::{Corps, Forme};
use shared::sortes::{self, kilos_du_cube};
use std::collections::HashMap;
use voxels::*;

pub const MM: u32 = 1_000_000;

fn metal(x: &Ingr) -> bool {
    x.s.matiere().nature == Nature::Metal
}
/// Se met-il en feuille, de l'epaisseur que l'on veut ?
fn en_feuille(x: &Ingr) -> bool {
    metal(x) && x.s.n == 0 || matches!(x.s.mot(), "papier" | "cuir" | "coton" | "corde" | "laine" | "quartz") && !bl::is_block_item(x.id) && x.id != it::BOOK && x.id != shared::apport::TOILE_CIREE
}
fn ecart(u: &Unite, x: &Ingr) -> f32 {
    let d: f32 = (0..3).map(|k| (u.col[k] - x.col[k]) * [0.55, 0.75, 0.45][k]).map(|x| x * x).sum::<f32>().sqrt() + 6.0;
    let bois = matches!(x.s.mot(), "pin" | "chene" | "bambou");
    d * if u.metal { if metal(x) { 0.5 } else { 1.5 } } else if u.grain { if bois { 0.4 } else { 1.4 } } else if metal(x) || bois { 1.1 } else { 1.0 }
}

/// Donne un ingredient a chaque cube : le plus proche par la couleur, mais chacun a sa part ; `exact` : ce qui se compte a la piece.
pub fn repartir(v: &Vox, l: &[Ingr], exact: &[Option<usize>], min: &[usize], max: &[usize]) -> Vec<u8> {
    let mut qui = vec![0u8; v.c.len()];
    let vrac: Vec<usize> = (0..l.len()).filter(|k| exact[*k].is_none()).collect();
    let cout: Vec<Vec<f32>> = v.u.iter().map(|u| l.iter().map(|x| ecart(u, x)).collect()).collect();
    let coeur = vrac.iter().copied().max_by(|a, b| l[*a].kg.total_cmp(&l[*b].kg));
    let centre = [0, 1, 2].map(|k| (v.d[k] as f32 - 1.0) / 2.0);
    let peau: Vec<bool> = (0..v.c.len()).map(|i| v.c[i] != 0 && v.surface(i)).collect();
    for i in 0..v.c.len() {
        if v.c[i] == 0 {
            continue;
        }
        let c = &cout[v.c[i] as usize - 1];
        let k = if peau[i] { vrac.iter().copied().min_by(|a, b| c[*a].total_cmp(&c[*b])) } else { coeur };
        qui[i] = k.map_or(0, |k| k as u8 + 1);
    }
    // Ce qu'il en coute de donner ce cube a un autre : sa couleur, et s'il se voit de face, au milieu.
    let loin = |i: usize| {
        let p = v.p(i);
        let d = [0, 1, 2].map(|k| (p[k] as f32 - centre[k]) / v.d[k].max(2) as f32);
        (d[0] * d[0] + d[1] * d[1]).sqrt() * 30.0 - d[2] * 24.0 + if peau[i] { 0.0 } else { 60.0 }
    };
    // Ce qui est rare ne couvre pas tout : le trop va a un autre, de sa couleur s'il se peut.
    for k in vrac.iter().copied().filter(|k| max[*k] < usize::MAX) {
        let mut l_: Vec<usize> = (0..qui.len()).filter(|i| qui[*i] as usize == k + 1).collect();
        let c = |i: usize| &cout[v.c[i] as usize - 1];
        l_.sort_by(|a, b| (c(*a)[k] + loin(*a) * 0.3).total_cmp(&(c(*b)[k] + loin(*b) * 0.3)));
        for i in l_.into_iter().skip(max[k]) {
            let autre = vrac.iter().copied().filter(|j| *j != k && max[*j] == usize::MAX).min_by(|a, b| c(i)[*a].total_cmp(&c(i)[*b]));
            if let Some(j) = autre {
                qui[i] = j as u8 + 1;
            }
        }
    }
    let mut pris = vec![false; v.c.len()];
    let mut ordre: Vec<usize> = (0..l.len()).collect();
    ordre.sort_by_key(|k| (exact[*k].is_none(), min[*k]));
    for k in ordre {
        let faut = exact[k].unwrap_or(min[k]);
        let mut a = qui.iter().filter(|q| **q as usize == k + 1).count();
        while a < faut {
            let mut combien = vec![0usize; l.len() + 1];
            qui.iter().for_each(|q| combien[*q as usize] += 1);
            // Le voisin de ce qui est deja a lui passe devant : une piece d'un seul tenant.
            let voisin = |i: usize| {
                let p = v.p(i).map(|x| x as i32);
                shared::science::geometrie::FACES.iter().any(|f| {
                    let q = [p[0] + f[0], p[1] + f[1], p[2] + f[2]];
                    v.plein(q) && qui[v.i(q.map(|x| x as usize))] as usize == k + 1
                })
            };
            let bon = (0..v.c.len()).filter(|i| v.c[*i] != 0 && !pris[*i] && qui[*i] as usize != k + 1).filter(|i| {
                let q = qui[*i] as usize;
                q == 0 || combien[q] > min[q - 1].max(1)
            });
            let Some(i) = bon.min_by(|a, b| {
                let f = |i: usize| {
                    let c = &cout[v.c[i] as usize - 1];
                    c[k] - if qui[i] > 0 { c[qui[i] as usize - 1] * 0.5 } else { 0.0 } + loin(i) - if voisin(i) { 25.0 } else { 0.0 }
                };
                f(*a).total_cmp(&f(*b))
            }) else { break };
            qui[i] = k as u8 + 1;
            pris[i] = exact[k].is_some();
            a += 1;
        }
    }
    // Rien que des pieces : la premiere prend le reste.
    for i in 0..v.c.len() {
        if v.c[i] != 0 && qui[i] == 0 {
            qui[i] = 1;
        }
    }
    qui
}

/// Combien de cubes chaque ingredient prend au moins et au plus, et ceux qui se comptent a la piece. `a` : le cote d'un cube (m) ; `kg` : ce
/// que pese l'objet.
fn parts(l: &[Ingr], a: f64, cubes: usize, kg: f64) -> (Vec<Option<usize>>, Vec<usize>, Vec<usize>) {
    let tout: f64 = l.iter().map(|x| x.kg).sum::<f64>().max(1e-9);
    let gros = l.iter().map(|x| x.kg).fold(0.0, f64::max);
    let juste = if tout > 1.3 * kg { kg / tout } else { 1.0 };
    let mut exact = Vec::new();
    let mut min = Vec::new();
    let mut max = Vec::new();
    for x in l {
        let un = kilos_du_cube((a * 1e9).round() as u32, &x.s.corps()).max(1e-9);
        let a_la_piece = x.s.entiere() || !x.s.couche() && !en_feuille(x) && x.s.n != 0 && x.kg < gros * 0.999 && !matches!(x.s.mot(), "pin" | "chene" | "bambou" | "granite" | "laine" | "verre" | "sel") && x.kg < 0.6 * un;
        exact.push(a_la_piece.then(|| (x.compte.ceil() as usize).clamp(1, cubes / 2 + 1)));
        max.push(if a_la_piece || x.s.couche() || en_feuille(x) || x.kg >= gros * 0.999 { usize::MAX } else { ((1.6 * x.kg * juste / un).ceil() as usize).max(1) });
        min.push(if x.s.couche() { (cubes / 40).max(1) } else { ((x.kg / tout * cubes as f64 * 0.3) as usize).clamp(1, cubes / l.len().max(1)) });
    }
    if exact.iter().all(|e| e.is_some()) && l.iter().any(|x| !x.s.entiere()) {
        let k = (0..l.len()).filter(|k| !l[*k].s.entiere()).max_by(|a, b| l[*a].kg.total_cmp(&l[*b].kg)).unwrap();
        exact[k] = None;
        max[k] = usize::MAX;
    }
    for k in 0..l.len() {
        min[k] = min[k].min(max[k]);
    }
    (exact, min, max)
}

pub fn ouvrage(nom: &str, pas: u32, v: &Vox, qui: &[u8], l: &[Ingr], exact: &[Option<usize>], minces: bool) -> Ouvrage {
    let mut o = Ouvrage::neuf(nom, pas, v.d);
    let a = pas as f64 * 1e-9;
    let mut combien = vec![0usize; l.len()];
    qui.iter().filter(|q| **q > 0).for_each(|q| combien[*q as usize - 1] += 1);
    let corps: Vec<Corps> = l.iter().enumerate().map(|(k, x)| {
        if exact[k].is_some() {
            return Corps::nuance(sortes::Sorte::de("piece", 1).m, x.id);
        }
        let entier = x.s.matiere().densite * a.powi(3) * combien[k] as f64;
        if minces && en_feuille(x) && entier > 1.15 * x.kg {
            let um = (x.kg / (x.s.matiere().densite * a * a * combien[k].max(1) as f64) * 1e6).clamp(50.0, 60_000.0);
            return Corps { matiere: x.s.m, forme: Forme::Feuille, mesure: rond(um), axe: 0, taille: (0, 0) };
        }
        x.s.corps()
    }).collect();
    for i in 0..qui.len() {
        if qui[i] > 0 {
            let j = o.i(v.p(i));
            o.cases[j] = o.numero(corps[qui[i] as usize - 1]).expect("palette");
        }
    }
    o
}
/// Une epaisseur qui se vend : deux chiffres (micrometres).
pub fn rond(um: f64) -> u16 {
    let d = 10f64.powf(um.max(1.0).log10().floor() - 1.0).max(1.0);
    ((um / d).round() * d) as u16
}

/// Ce qui n'est fait que de choses entieres, qu'on ne retaille pas : elles se posent l'une contre l'autre, dans l'ordre du devis ; ce qui
/// les enduit les entoure.
fn assemble(d: &Devis, l: &[Ingr]) -> Option<Ouvrage> {
    if l.is_empty() || !l.iter().any(|x| x.s.entiere()) || !l.iter().all(|x| x.s.entiere() || x.s.couche()) {
        return None;
    }
    let mut pieces: Vec<&Ingr> = Vec::new();
    // Autant de pieces que le devis en demande pour ses `n` objets.
    l.iter().filter(|x| x.s.entiere()).for_each(|x| (0..((x.compte * d.n as f64).round() as usize).clamp(1, 27)).for_each(|_| pieces.push(x)));
    let k = pieces.len();
    let w = (1..=9).find(|w| w * w >= k).unwrap();
    let h = k.div_ceil(w);
    let enduit = l.iter().any(|x| x.s.couche());
    let m = enduit as usize;
    // Une case tient la plus grande des pieces.
    let grand = pieces.iter().map(|x| shared::taille::boite(&it::Stack::new(x.id, 1))[0]).fold(0.001, f64::max);
    let pas = RENARD.iter().copied().find(|p| *p as f64 * 1e-9 >= 0.96 * grand).unwrap_or(250 * MM);
    let mut o = Ouvrage::neuf(&d.nom, pas, [w + 2 * m, h + 2 * m, 1 + 2 * m]);
    let nu = o.etape("L'assemblage", "");
    for (i, x) in pieces.iter().enumerate() {
        let j = o.i([m + i % w, m + i / w, m]);
        (o.cases[j], o.quand[j]) = (o.numero(Corps::nuance(sortes::Sorte::de("piece", 1).m, x.id))?, nu);
    }
    let couches: Vec<&Ingr> = l.iter().filter(|x| x.s.couche()).collect();
    if enduit {
        let q = o.etape("L'enduit", "Frotter à chaud, toutes les faces.");
        let pleins: Vec<[usize; 3]> = (0..o.cases.len()).filter(|i| o.cases[*i] != 0).map(|i| o.p(i)).collect();
        let mut n = 0;
        for p in pleins {
            for f in shared::science::geometrie::FACES {
                let j = o.i([0, 1, 2].map(|k| (p[k] as i32 + f[k]) as usize));
                if o.cases[j] == 0 {
                    (o.cases[j], o.quand[j]) = (o.numero(couches[n % couches.len()].s.corps())?, q);
                    n += 1;
                }
            }
        }
    }
    Some(o)
}

/// Un objet : son modele en volume, a l'echelle qui lui donne son poids, ou sa vraie longueur.
fn objet(e: &Entrees, d: &Devis) -> Option<Ouvrage> {
    let l = e.ingredients(d, false, 4);
    if let Some(o) = assemble(d, &l) {
        return Some(o);
    }
    let kit = e.kits.get(&d.id);
    let reel = cotes::de(d.id);
    let cible = reel.kg.unwrap_or(d.kg).max(0.004);
    let mut mieux: Option<(f64, Ouvrage)> = None;
    for n in reel.n.0..=reel.n.1 {
        // (Une image n'a que seize colonnes, et ne les remplit pas toutes.)
        let (mut v, n) = match kit {
            Some(k) => (du_kit(k, n), n),
            None if n == reel.n.0 => { let v = du_dessin(e, it::icon(d.id), false); let n = v.etendue(); (v, n) }
            None => break,
        };
        if reel.creux {
            v.creuser();
        }
        let cubes = v.compte();
        let densite = |qui: &[u8], exact: &[Option<usize>]| -> (f64, f64) {
            let (mut r, mut fixe) = (0.0, 0.0);
            for q in qui.iter().filter(|q| **q > 0) {
                let x = &l[*q as usize - 1];
                if exact[*q as usize - 1].is_some() { fixe += sortes::utile(x.id).unwrap_or(0.1) } else if !x.s.couche() { r += x.s.matiere().densite }
            }
            (r, fixe)
        };
        // Un premier partage donne la densite, donc l'echelle ; un second, a cette echelle, est le bon.
        let mut pas = 10 * MM;
        let mut qui = Vec::new();
        let mut exact = Vec::new();
        for _ in 0..3 {
            let (x, m, plus) = parts(&l, pas as f64 * 1e-9, cubes, cible);
            exact = x;
            qui = repartir(&v, &l, &exact, &m, &plus);
            let (r, fixe) = densite(&qui, &exact);
            let ideal = match reel.long {
                Some(long) => long / n as f64 * 1e9,
                None if r == 0.0 => (cible / (sortes::COUCHE * cubes as f64)).sqrt() * 1e9,
                None => ((cible - fixe).max(cible * 0.3) / r.max(1.0)).cbrt() * 1e9,
            };
            pas = *RENARD.iter().min_by(|a, b| (**a as f64 / ideal).ln().abs().total_cmp(&(**b as f64 / ideal).ln().abs())).unwrap();
        }
        let o = ouvrage(&d.nom, pas, &v, &qui, &l, &exact, reel.long.is_some());
        let kg: f64 = shared::ateliers::masse(&o);
        let faute = match reel.long {
            Some(long) => 3.0 * (n as f64 * pas as f64 * 1e-9 / long).ln().abs(),
            None => 2.0 * (kg / cible).ln().abs(),
        } + 0.25 * (cubes as f64 / reel.cubes).ln().abs();
        if mieux.as_ref().is_none_or(|m| faute < m.0) {
            mieux = Some((faute, o));
        }
    }
    mieux.map(|x| x.1)
}

/// Une matiere qui se casse, se taille ou se coud d'un seul morceau : la pierre, le bois, la laine.
fn creux(b: B, l: &[Ingr]) -> bool {
    use shared::blocks as bl;
    matches!(b, bl::CHEST | bl::COMPOSTER) || l.iter().any(metal) || l.len() > 1 && l.iter().any(|x| matches!(x.s.mot(), "pin" | "chene" | "piece" | "verre"))
}

/// Un bloc : sa vraie taille, les couleurs de ses faces.
fn bloc(e: &Entrees, d: &Devis, essai: usize) -> Option<Ouvrage> {
    let b = d.id as B;
    let l = e.ingredients(d, true, 4);
    if let Some(o) = assemble(d, &l) {
        return Some(o);
    }
    let forme = bl::shape(b);
    let plat = matches!(forme, Shape::Cross | Shape::Flat | Shape::Vine | Shape::Sign | Shape::Ladder);
    let (mut v, large) = if plat && forme != Shape::Sign && forme != Shape::Ladder {
        (du_dessin(e, bl::tile(b, 0, 4), forme == Shape::Flat), 1)
    } else {
        let mut large = large_pour(b);
        if forme == Shape::Cube {
            large = if l.len() == 1 && essai == 0 && e.matiere_premiere(d.id) { 4 } else { 2 };
        } else if matches!(forme, Shape::Door | Shape::Trapdoor | Shape::Bed | Shape::Banner) {
            large = 2;
        }
        (du_bloc(e, b, large), large)
    };
    if v.compte() == 0 {
        v = du_dessin(e, it::icon(d.id), false);
    }
    // Un bloc d'une seule matiere : son dessin s'y grave.
    if l.len() == 1 && forme == Shape::Cube && essai > 0 {
        graver(&mut v, essai);
    }
    let plein: f64 = l.iter().map(|x| x.kg).sum();
    let massif = l.iter().max_by(|a, b| a.kg.total_cmp(&b.kg)).map_or(0.0, |x| kilos_du_cube(large as u32 * 62_500_000, &x.s.corps()) * v.compte() as f64);
    if (creux(b, &l) || massif > 4.0 * plein && !e.matiere_premiere(d.id)) && matches!(forme, Shape::Cube | Shape::Pod) && large <= 2 {
        v.creuser();
    }
    let a = large as f64 / 16.0;
    let cubes = v.compte();
    let (exact, min, max) = parts(&l, a, cubes, d.kg);
    let qui = repartir(&v, &l, &exact, &min, &max);
    let o = ouvrage(&d.nom, large as u32 * 62_500_000, &v, &qui, &l, &exact, true);
    // Ce qui n'est fait que de choses rares et lourdes n'a pas un metre de cote : on le batit petit, a son poids.
    let kg = shared::ateliers::masse(&o);
    let batiment = matches!(forme, Shape::Slab | Shape::Stairs | Shape::Wall | Shape::Fence | Shape::Gate | Shape::Door | Shape::Trapdoor | Shape::Pane | Shape::Mat);
    if kg > 3.5 * d.kg && !batiment && (forme != Shape::Cube || !l.iter().any(|x| bl::is_block_item(x.id) || shared::craft::is_family(x.id))) {
        let mut mieux = o;
        for pas in RENARD.iter().rev().filter(|p| **p < large as u32 * 62_500_000) {
            let (exact, min, max) = parts(&l, *pas as f64 * 1e-9, cubes, d.kg);
            let qui = repartir(&v, &l, &exact, &min, &max);
            mieux = ouvrage(&d.nom, *pas, &v, &qui, &l, &exact, true);
            if shared::ateliers::masse(&mieux) < 1.5 * d.kg {
                break;
            }
        }
        return Some(mieux);
    }
    Some(o)
}
/// Enleve les cubes les plus sombres des faces : les joints des briques, le trait du sculpteur.
fn graver(v: &mut Vox, essai: usize) {
    let lum = |c: Col| c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11;
    let mut peau: Vec<(f32, usize)> = (0..v.c.len()).filter(|i| v.surface(*i)).map(|i| (lum(v.u[v.c[i] as usize - 1].col), i)).collect();
    peau.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let n = peau.len() * [0, 14, 22, 8, 30, 5, 36][essai.min(6)] / 100;
    // Des cubes de meme ombre partent ensemble.
    let seuil = peau[n.min(peau.len() - 1)].0;
    let part: Vec<usize> = peau.iter().filter(|x| x.0 < seuil).map(|x| x.1).collect();
    part.into_iter().for_each(|i| v.c[i] = 0);
}

/// Range un ouvrage en etapes que l'on suit : par tranches, du bas vers le haut, d'une centaine de cubes.
/// Ce que la terre ou la plante donne tel quel a deja son poids : son schema y arrive, une couche de plus au dos si l'image est trop mince.
const NATURELS: [Id; 5] = [it::COAL, it::RAW_IRON, bl::URUSHI_KAI as Id, shared::apport::SAPHIR, shared::apport::TOPAZE];
fn etoffer(o: Ouvrage, kg: f64) -> Ouvrage {
    let mut o = o;
    for _ in 0..4 {
        let manque = kg * 1.002 - modeles::ranger(it::COAL, 1, &o).kg;
        if manque <= 0.0 {
            break;
        }
        let (z, d) = (o.dims[2], o.dims);
        o = o.retaille([d[0], d[1], z + 1]);
        let milieu = [d[0] as f64 / 2.0 - 0.5, d[1] as f64 / 2.0 - 0.5];
        let mut l: Vec<[usize; 2]> = (0..d[0]).flat_map(|x| (0..d[1]).map(move |y| [x, y])).filter(|p| o.cases[o.i([p[0], p[1], z - 1])] != 0).collect();
        l.sort_by(|a, b| { let r = |p: &[usize; 2]| (p[0] as f64 - milieu[0]).hypot(p[1] as f64 - milieu[1]); r(a).total_cmp(&r(b)) });
        let mut reste = manque;
        for p in l {
            if reste <= 0.0 {
                break;
            }
            let c = o.cases[o.i([p[0], p[1], z - 1])];
            let i = o.i([p[0], p[1], z]);
            o.cases[i] = c;
            reste -= kilos_du_cube(o.pas, &o.corps[c as usize - 1]);
        }
    }
    o
}

fn etapes(o: &mut Ouvrage, note: &str) {
    if o.etapes.len() > 1 || o.etapes[0].nom != "" {
        return;
    }
    let couche = |o: &Ouvrage, y: usize| (0..o.dims[0] * o.dims[2]).filter(|k| o.cases[y * o.dims[0] * o.dims[2] + k] != 0).count();
    let total = o.pleins();
    let vise = (total / 6).clamp(60, 220);
    let mut tranches: Vec<(usize, usize, usize)> = Vec::new();
    for y in 0..o.dims[1] {
        let n = couche(o, y);
        match tranches.last_mut() {
            Some(t) if t.2 + n / 2 <= vise => (t.1, t.2) = (y, t.2 + n),
            _ => tranches.push((y, y, n)),
        }
    }
    let k = tranches.len();
    for (j, (a, b, _)) in tranches.into_iter().enumerate() {
        let nom = match (j, k) {
            (_, 1) => "Le montage",
            (0, _) => "Le bas",
            (j, k) if j + 1 == k => "Le haut",
            _ => "Le milieu",
        };
        let q = o.etape(nom, if j == 0 { note } else { "" });
        for y in a..=b {
            for i in 0..o.dims[0] * o.dims[2] {
                let i = y * o.dims[0] * o.dims[2] + i;
                if o.cases[i] != 0 {
                    o.quand[i] = q;
                }
            }
        }
    }
}

fn main() {
    let arg: Vec<String> = std::env::args().collect();
    let t0 = std::time::Instant::now();
    // Ce qu'elle a ecrit la fois d'avant dit ce que pese chaque chose dont une autre est faite : on la relance jusqu'a ce que rien ne bouge.
    if let Ok(d) = std::fs::read(&arg[2]) {
        modeles::semer(d);
    }
    let e = lire(std::path::Path::new(&arg[1]));
    let mut ids: Vec<Id> = e.devis.keys().copied().collect();
    ids.extend(auteurs::en_plus().into_iter().filter(|id| !e.devis.contains_key(id)));
    // Le vieux tatara, qui fondait par magie, est devenu trois vraies pieces.
    ids.retain(|id| *id != bl::TATARA as Id);
    // Ce qui prend l'effet d'une fiole ou d'une fleur se finit (`shared::finitions`) : un schema ne saurait pas lequel.
    ids.retain(|id| ![it::TIPPED_ARROW, it::AYASHI_JIRU].contains(id));
    let seul: Option<Vec<Id>> = std::env::var("SEUL").ok().map(|s| s.split(',').map(|x| x.parse().unwrap()).collect());
    if let Some(s) = &seul {
        ids.retain(|i| s.contains(i));
    }
    let faire = |id: Id, essai: usize| -> Option<Ouvrage> {
        let mut o = match auteurs::ouvrage(&e, id).filter(|_| std::env::var("KIT").is_err()) {
            Some(o) => o,
            None if bl::is_block_item(id) => vrais::faire(&e, id).or_else(|| bloc(&e, &e.devis[&id], essai))?,
            None if e.vrais.contains_key(&id) => vrais::faire(&e, id)?,
            None => objet(&e, &e.devis[&id])?,
        };
        if NATURELS.contains(&id) {
            o = etoffer(o, e.devis.get(&id).map_or(0.0, |d| d.kg));
        }
        let note = cotes::note(&o);
        etapes(&mut o, note);
        o.ranger();
        Some(o)
    };
    // Huit fils, chacun sa part.
    let fils = 8;
    let faits: Vec<(Id, Ouvrage)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..fils).map(|k| {
            let (ids, faire) = (&ids, &faire);
            s.spawn(move || ids.iter().skip(k).step_by(fils).filter_map(|id| Some((*id, faire(*id, 0)?))).collect::<Vec<_>>())
        }).collect();
        h.into_iter().flat_map(|h| h.join().unwrap()).collect()
    });
    let mut faits: Vec<(Id, Ouvrage)> = faits;
    faits.sort_by_key(|x| x.0);
    // Deux objets ne se ressemblent pas au point de se confondre : le second se grave plus fort.
    let mut vus: HashMap<u64, Id> = HashMap::new();
    let mut confondus = Vec::new();
    for (id, o) in &mut faits {
        let mut essai = 0;
        loop {
            let k = modeles::empreinte(o).0;
            let Some(autre) = vus.get(&k) else {
                vus.insert(k, *id);
                break;
            };
            essai += 1;
            if essai > 6 || auteurs::ouvrage(&e, *id).is_some() {
                confondus.push(format!("{id} {} = {autre} {}", it::name(*id), it::name(*autre)));
                break;
            }
            if !bl::is_block_item(*id) || essai > 6 {
                auteurs::marquer(o, essai);
            } else if let Some(x) = faire(*id, essai) {
                *o = x;
                if essai > 3 {
                    auteurs::marquer(o, essai);
                }
            }
        }
    }
    println!("{} confondus : {}", confondus.len(), confondus.join(" ; "));
    let mut l = Vec::new();
    let mut lignes = String::new();
    for (id, o) in &faits {
        let m = modeles::ranger(*id, 1, o);
        let avant = e.devis.get(id).map_or(0.0, |d| d.kg);
        let cout: Vec<String> = m.cout.iter().map(|(s, kg)| format!("{} [{}] {:.3}", s.nom(), s.mot(), kg)).collect();
        lignes += &format!("{id} | {} | {} cubes de {} mm, {}x{}x{} | {:.3} kg (avant {:.3}) | {} | {}\n", it::name(*id), m.cubes, m.pas as f64 / 1e6, m.dims[0], m.dims[1], m.dims[2], m.kg, avant,
            shared::ateliers::pour(o).map_or("AUCUNE MACHINE".to_string(), |k| shared::ateliers::MACHINES[k].nom.into()), cout.join(" + "));
        l.push((m, shared::modeles::compresser(o)));
    }
    let bin = modeles::ecrire(&l);
    std::fs::write(&arg[2], &bin).unwrap();
    println!("{} schemas, {} octets, {:.1} s", l.len(), bin.len(), t0.elapsed().as_secs_f32());
    if let Some(dir) = arg.get(3) {
        std::fs::create_dir_all(dir).unwrap();
        std::fs::write(format!("{dir}/liste.txt"), lignes).unwrap();
        auteurs::planches(&e, &faits, dir);
    }
}

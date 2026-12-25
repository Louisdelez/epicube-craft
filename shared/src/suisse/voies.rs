//! Les trains de la Suisse (lot G8). La ligne du col court d'un village au suivant, sur des viaducs de pierre, avec ses
//! trous a reparer, comme en Amerique (le moteur est `crate::voies`). La cremaillere, elle, part d'un port, d'un village
//! de chalets ou d'une station et grimpe droit jusqu'a une cime : son trace suit la pente la plus douce du terrain, et
//! la ou elle ne suffit pas, il fait un tour complet et se croise lui-meme.
use super::bourgs::b;
use crate::apport::*;
use crate::blocks::*;
use crate::gen::Seed;
use crate::ishi::{self, *};
use crate::trade::profession_of_site;
use crate::usa::bourgs::meuble;
use crate::util::hash;
use crate::villages::{self, Maquette, MX, MZ, Z};
use crate::voies::{gare as pose_gare, profil, Lignes, Voie, QUAI};
use crate::woods as w;
use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};
use std::rc::Rc;

pub(crate) static LIGNES: Lignes = Lignes {
    terrain: |seed, x, z| {
        let c = super::eaux::colonne(seed, x, z);
        (c.h, c.eau)
    },
    gare: petite_gare,
    bois: w::MELEZE,
    pierre: Some(ishi::GNEISS),
    montagne: Some(cremaillere),
    horaire: true,
};

/// La cremaillere monte d'un bloc tous les deux rails.
pub(crate) const PENTE: f32 = 0.5;
/// Ce qu'une cime doit avoir de plus que le village, en blocs.
const MONTEE: i32 = 55;
/// Le pas de la recherche.
const G: i32 = 6;

/// La petite gare de pierre : l'auvent sur le quai, l'horloge, le guichet, le tableau des heures.
fn petite_gare(g: u32) -> Rc<Maquette> {
    let mut q = Maquette::new(13, 11, 8);
    q.toit = TAVILLONS;
    q.bois = w::MELEZE;
    q.plein([0, 1, 0], [12, 10, 7], AIR);
    q.plein([0, 0, 0], [12, 0, 7], b(MOLASSE_TAILLEE));
    q.murs([1, 1, 2], [11, 4, 7], b(if g % 2 == 0 { CREPI_BLANC } else { MOLASSE }));
    for (x, z) in [(1, 2), (11, 2), (1, 7), (11, 7)] {
        q.plein([x, 1, z], [x, 4, z], b(CALCAIRE_JAUNE_TAILLE));
    }
    q.plein([2, 5, 3], [10, 5, 6], w::planks(w::MELEZE));
    super::bourgs::toit_doux(&mut q, [0, 0, 12, 7], 5, TAVILLONS, b(CREPI_BLANC), false);
    for x in [1, 11] {
        q.plein([x, 1, 0], [x, 4, 0], w::log(w::MELEZE));
    }
    q.porte(6, 1, 2, w::MELEZE, Z);
    for x in [3, 9] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 2, 7], [x, 3, 7], GLASS);
    }
    q.met(6, 4, 1, HORLOGE_GARE, MZ);
    meuble(&mut q, 2, 1, 4, POSTE_GUICHET, MZ);
    q.metier = profession_of_site(POSTE_GUICHET);
    meuble(&mut q, 9, 2, 6, TABLEAU_HEURES, MZ);
    meuble(&mut q, 4, 2, 1, TABLEAU_HEURES, MZ);
    meuble(&mut q, 9, 1, 1, BANC, MZ);
    meuble(&mut q, 10, 1, 4, POELE, MX);
    meuble(&mut q, 10, 1, 6, BAGAGES, MX);
    q.lit(4, 1, 6, MX);
    q.pend(6, 4, 4);
    Rc::new(q)
}

/// Ce qui passe par la : (la place, le sens d'arrivee).
type Noeud = ([i32; 2], usize);
const SENS: [[i32; 2]; 4] = [[1, 0], [0, 1], [-1, 0], [0, -1]];

/// La cremaillere de cette case, si une cime y attend : elle part de la rive d'un lac s'il y en a un, sinon d'un village.
/// Elle ne sort jamais de sa case : deux lignes ne se croisent donc pas.
fn cremaillere(seed: Seed, gx: i32, gz: i32) -> Option<Voie> {
    let v = villages::de_la_case(seed, gx, gz);
    let g = hash(gx, 0x7D1, gz, seed.n);
    let cote = super::villages::URBANISME.cases.spacing * 16;
    let boite = [gx * cote + 12, gz * cote + 12, (gx + 1) * cote - 13, (gz + 1) * cote - 13];
    let dedans = |p: [i32; 2], m: i32| p[0] >= boite[0] + m && p[1] >= boite[1] + m && p[0] <= boite[2] - m && p[1] <= boite[3] - m;
    let bati = |p: [i32; 2], m: i32| v.as_ref().is_some_and(|v| v.tient(p[0], p[1], m));
    let mut vus: HashMap<[i32; 2], (i32, i32)> = HashMap::new();
    let mut sol = |p: [i32; 2]| *vus.entry(p).or_insert_with(|| (LIGNES.terrain)(seed, p[0], p[1]));
    const PAS: i32 = 18;
    let grille: Vec<[i32; 2]> = (boite[0] + 12..boite[2] - 12).step_by(PAS as usize).flat_map(|x| (boite[1] + 12..boite[3] - 12).step_by(PAS as usize).map(move |z| [x, z])).collect();
    // Les departs possibles : (le bout du quai, son sens, la hauteur du quai, le lieu desservi).
    let mut departs: Vec<([i32; 2], usize, i32, [i32; 3])> = Vec::new();
    let mer = seed.sea();
    let mut lac = |p: [i32; 2]| { let (h, eau) = sol(p); eau == mer && h < mer - 3 };
    if grille.iter().filter(|p| lac(**p)).count() >= 14 {
        // La rive : un replat bas de dix-huit blocs, l'eau a deux pas.
        for p in &grille {
            let pres = SENS.iter().any(|d| { let (h, eau) = sol([p[0] + d[0] * PAS, p[1] + d[1] * PAS]); eau == mer && h < mer - 1 });
            let h0 = sol(*p).0;
            if !pres || h0 <= mer || h0 > mer + 14 || bati(*p, 12) {
                continue;
            }
            for (s, d) in SENS.iter().enumerate() {
                let hs: Vec<(i32, i32)> = (0..=24).step_by(6).map(|k| sol([p[0] + d[0] * k, p[1] + d[1] * k])).collect();
                let (bas, haut) = (hs.iter().map(|h| h.0).min().unwrap(), hs.iter().map(|h| h.0).max().unwrap());
                if hs.iter().all(|h| h.0 >= h.1) && haut - bas <= 9 && !bati([p[0] + d[0] * 24, p[1] + d[1] * 24], 12) {
                    departs.push((*p, s, hs[1].0.max(mer + 1), [p[0], h0, p[1]]));
                }
            }
        }
    }
    let au_lac = !departs.is_empty();
    if let Some(v) = v.as_ref().filter(|_| !au_lac) {
        let part = match v.sorte.nom {
            "port du lac" | "station de montagne" => 1,
            "village de chalets" | "village engadinois" | "village de pierre" => 2,
            _ => return None,
        };
        if g % part != 0 {
            return None;
        }
        // La sortie du village, dans les quatre sens.
        let site = [v.site[0], v.site[2]];
        for (s, d) in SENS.iter().enumerate() {
            let travers = [d[1], d[0]];
            let bord = (40..150).rev().find(|k| (-4..=12).step_by(4).any(|o| v.tient(site[0] + d[0] * k + travers[0] * o, site[1] + d[1] * k + travers[1] * o, 5))).unwrap_or(40) + 5;
            let debut = [site[0] + d[0] * bord, site[1] + d[1] * bord];
            if (0..=18).step_by(6).all(|k| { let (h, eau) = sol([debut[0] + d[0] * k, debut[1] + d[1] * k]); h >= eau }) {
                departs.push((debut, s, sol([debut[0] + d[0] * 8, debut[1] + d[1] * 8]).0, v.site));
            }
        }
    }
    if departs.is_empty() {
        return None;
    }
    // Les plus hautes cimes de la case.
    let mut cimes: Vec<(i32, [i32; 2])> = grille.iter().filter_map(|p| { let (h, eau) = sol(*p); (h > eau && h - mer >= MONTEE && !bati(*p, 30)).then_some((h, *p)) }).collect();
    cimes.sort();
    for (h, cime) in cimes.iter().rev().take(3) {
        let loin = |p: &[i32; 2]| (p[0] - cime[0]).abs() + (p[1] - cime[1]).abs();
        let mut ici: Vec<_> = departs.iter().filter(|d| h - d.2 >= MONTEE && loin(&d.0) > 120 && {
            // Le quai ne tourne pas le dos a la cime.
            let s = SENS[d.1];
            s[0] * (cime[0] - d.0[0]) + s[1] * (cime[1] - d.0[1]) > 0
        }).collect();
        ici.sort_by_key(|d| loin(&d.0));
        for (debut, s, ya, lieu) in ici.into_iter().take(2) {
            let d = SENS[*s];
            let depart = [debut[0] + d[0] * (QUAI as i32 + 2), debut[1] + d[1] * (QUAI as i32 + 2)];
            if !dedans(depart, 8) {
                continue;
            }
            let Some(coins) = chemin(&mut sol, depart, *s, *cime, &|p| dedans(p, 6) && !bati(p, 12)) else { continue };
            if let Some(voie) = poser(seed, [gx, gz], *debut, *ya, &coins, *cime, &mut sol, &dedans, *lieu, g) {
                return Some(voie);
            }
        }
    }
    None
}

/// Le chemin le plus doux de `a` (en partant dans le sens `s`) jusqu'aupres de `but`, de `G` en `G` blocs.
fn chemin(sol: &mut impl FnMut([i32; 2]) -> (i32, i32), a: [i32; 2], s: usize, but: [i32; 2], libre: &dyn Fn([i32; 2]) -> bool) -> Option<Vec<[i32; 2]>> {
    let loin = |p: [i32; 2]| (p[0] - but[0]).abs() + (p[1] - but[1]).abs();
    let mut file = BinaryHeap::from([Reverse((loin(a) * 10, 0, a, s))]);
    let mut mieux: HashMap<Noeud, (i32, Noeud)> = HashMap::from([((a, s), (0, (a, s)))]);
    while let Some(Reverse((_, cout, p, s))) = file.pop() {
        if mieux.get(&(p, s)).is_some_and(|m| m.0 < cout) {
            continue;
        }
        if loin(p) <= 2 * G {
            let mut route = vec![p];
            let mut n = (p, s);
            while n != mieux[&n].1 {
                n = mieux[&n].1;
                route.push(n.0);
            }
            route.reverse();
            return Some(route);
        }
        let (h, _) = sol(p);
        for (t, d) in SENS.iter().enumerate() {
            if (t + 2) % 4 == s {
                continue;
            }
            let q = [p[0] + d[0] * G, p[1] + d[1] * G];
            if !libre(q) {
                continue;
            }
            let (h2, eau) = sol(q);
            let pente = (h2 - h).abs();
            // Un virage coute, l'eau aussi ; une pente trop raide coute ce qu'il faudra de viaduc ou de tunnel.
            let c = cout + G * 10 + if t == s { 0 } else { 70 } + if h2 < eau { 90 } else { 0 } + (pente - G / 2).max(0) * 22 + (h - h2).max(0) * 6;
            if mieux.get(&(q, t)).is_none_or(|m| c < m.0) {
                mieux.insert((q, t), (c, (p, s)));
                file.push(Reverse((c + loin(q) * 10, c, q, t)));
            }
        }
    }
    None
}

#[allow(clippy::too_many_arguments)]
fn poser(seed: Seed, case: [i32; 2], debut: [i32; 2], ya: i32, coins: &[[i32; 2]], cime: [i32; 2], sol: &mut impl FnMut([i32; 2]) -> (i32, i32), dedans: &impl Fn([i32; 2], i32) -> bool, village: [i32; 3], g: u32) -> Option<Voie> {
    // Rail par rail, du quai du bas au quai du haut.
    let mut plan = vec![debut];
    let aller = |plan: &mut Vec<[i32; 2]>, p: [i32; 2]| {
        while *plan.last().unwrap() != p {
            let a = *plan.last().unwrap();
            plan.push([a[0] + (p[0] - a[0]).signum(), if a[0] == p[0] { a[1] + (p[1] - a[1]).signum() } else { a[1] }]);
        }
    };
    for c in coins {
        aller(&mut plan, *c);
    }
    let n = plan.len();
    let fin = [plan[n - 1][0] - plan[n - 2][0], plan[n - 1][1] - plan[n - 2][1]];
    let bout = [plan[n - 1][0] + fin[0] * (QUAI as i32 + 4), plan[n - 1][1] + fin[1] * (QUAI as i32 + 4)];
    if !dedans(bout, 0) {
        return None;
    }
    aller(&mut plan, bout);
    let virages: Vec<usize> = (QUAI + 4..plan.len() - QUAI - 4).filter(|&i| plan[i + 1][0] - plan[i][0] != plan[i][0] - plan[i - 1][0]).collect();
    // Une spirale de preference, sinon aucune, sinon deux : la premiere qui passe.
    for tours in [1usize, 0, 2] {
        let mut p = plan.clone();
        let ou: Vec<usize> = match tours {
            0 => vec![],
            1 => virages.iter().copied().min_by_key(|i| i.abs_diff(plan.len() / 2)).into_iter().collect(),
            _ => {
                let v: Vec<usize> = [plan.len() / 3, plan.len() * 2 / 3].iter().filter_map(|k| virages.iter().copied().min_by_key(|i| i.abs_diff(*k))).collect();
                if v.len() < 2 || v[1] < v[0] + 30 { continue } else { v }
            }
        };
        if ou.len() < tours {
            continue;
        }
        for i in ou.into_iter().rev() {
            // Au lieu de tourner d'un quart, la voie tourne des trois autres et se recoupe a angle droit.
            const L: i32 = 22;
            let (c, d) = (p[i], [p[i][0] - p[i - 1][0], p[i][1] - p[i - 1][1]]);
            let e = [p[i + 1][0] - c[0], p[i + 1][1] - c[1]];
            let mut boucle = vec![c];
            aller(&mut boucle, [c[0] + d[0] * L, c[1] + d[1] * L]);
            aller(&mut boucle, [c[0] + d[0] * L - e[0] * L, c[1] + d[1] * L - e[1] * L]);
            aller(&mut boucle, [c[0] - e[0] * L, c[1] - e[1] * L]);
            aller(&mut boucle, c);
            p.splice(i..i + 1, boucle);
        }
        if p.iter().any(|q| !dedans(*q, 0)) {
            continue;
        }
        let n = p.len();
        let mut hs: Vec<i32> = p.iter().map(|q| { let (h, eau) = sol(*q); h.max(eau + 2) + 1 }).collect();
        // Le quai du haut : au niveau moyen de la crete, pour que la gare s'y tienne.
let moyenne = p[n - QUAI..].iter().map(|q| sol(*q).0).sum::<i32>() / QUAI as i32;
        let yb = ((sol(cime).0 + moyenne) / 2).max(sol(cime).0 - 12) + 1;
        if yb - ya < 40 {
            return None;
        }
        for k in 0..QUAI {
            hs[k] = ya + 1;
            hs[n - 1 - k] = yb;
        }
        let Some(ys) = profil(&p, &hs, PENTE) else { continue };
        let pts: Vec<[i32; 3]> = p.iter().zip(&ys).map(|(q, y)| [q[0], *y, q[1]]).collect();
        if se_touche(&pts) {
            continue;
        }
        let tete = |k: usize| {
            let (i, y) = if k == 0 { (QUAI / 2, pts[0][1] - 1) } else { (n - 1 - QUAI / 2, pts[n - 1][1] - 1) };
            let sens = if pts[i][0] != pts[i + 1][0] { 0 } else { 1 };
            Rc::new(pose_gare(&LIGNES, sens, pts[i], y, hash(pts[i][0], 0x7D2, pts[i][2], seed.n) ^ g))
        };
        let gares = vec![tete(0), tete(1)];
        let bornes = |k: usize| (pts.iter().map(|p| p[k]).min().unwrap_or(0), pts.iter().map(|p| p[k]).max().unwrap_or(0));
        let ((x0, x1), (z0, z1)) = (bornes(0), bornes(2));
        let sommet = pts[n - 1 - QUAI / 2];
        return Some(Voie { nom: (case[0], case[1], 2), pts, manques: vec![], villes: [village, sommet], gares, boite: [x0 - 14, z0 - 14, x1 + 14, z1 + 14] });
    }
    None
}

/// Deux brins de la voie sont-ils trop pres l'un de l'autre, l'un au-dessus de l'autre ou cote a cote ?
fn se_touche(pts: &[[i32; 3]]) -> bool {
    let mut par: HashMap<(i32, i32), Vec<usize>> = HashMap::new();
    for (i, p) in pts.iter().enumerate() {
        for (dx, dz) in (-2..=2).flat_map(|a| (-2..=2).map(move |b| (a, b))) {
            if let Some(l) = par.get(&(p[0] + dx, p[2] + dz)) {
                if l.iter().any(|&j| i - j > 12 && (pts[j][1] - p[1]).abs() < 9) {
                    return true;
                }
            }
        }
        par.entry((p[0], p[2])).or_default().push(i);
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::Chunk;
    use crate::voies::{autour, voie};

    fn lignes_de(g: u32) -> (Seed, Vec<Rc<Voie>>) {
        let seed = crate::terre::graine(Seed::current(g), crate::terre::SUISSE);
        let v = (-7..7).flat_map(|x| (-3..13).map(move |z| (x, z, 2))).filter_map(|n| voie(seed, n)).collect();
        (seed, v)
    }

    /// G8 : des cremailleres montent des villages aux cimes, d'un seul tenant, et l'une part du bord d'un lac.
    #[test]
    fn un_train_relie_un_lac_a_une_cime() {
        let graines = [3u32, 7, 41];
        let r = crate::util::en_parallele(&graines, |&g| {
            let t = std::time::Instant::now();
            let (seed, v) = lignes_de(g);
            let (mut spirales, mut lacs, mut haut) = (0, 0, 0);
            for l in &v {
                for (i, w) in l.pts.windows(2).enumerate() {
                    let d = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                    assert_eq!(d[0].abs() + d[2].abs(), 1, "{:?} au rail {i}", l.nom);
                    assert!(d[1].abs() <= 1, "{:?} au rail {i}", l.nom);
                }
                let monte = l.pts.last().unwrap()[1] - l.pts[0][1];
                assert!(monte >= 38, "{:?} ne monte que de {monte}", l.nom);
                haut = haut.max(monte);
                let mut vus = std::collections::HashSet::new();
                spirales += l.pts.iter().any(|p| !vus.insert((p[0], p[2]))) as i32;
                // Un lac a moins de 160 blocs de la gare du bas.
                let p = l.pts[0];
                lacs += (l.villes[0][1] < seed.sea() + 40 && (-16..=16).any(|a| (-16..=16).any(|b| { let c = super::super::eaux::colonne(seed, p[0] + a * 10, p[2] + b * 10); c.h < seed.sea() - 3 && c.eau == seed.sea() }))) as i32;
            }
            println!("graine {g} : {} cremailleres, {spirales} spirales, {lacs} depuis un lac, {haut} blocs au plus, {:?}", v.len(), t.elapsed());
            (v.len(), spirales, lacs)
        });
        assert!(r.iter().all(|x| x.0 >= 4 && x.1 >= 1 && x.2 >= 1), "{r:?}");
    }

    /// Le trace se lit dans les chunks : chaque rail sur un lit solide, trois blocs libres au-dessus, la spirale
    /// comprise ; et la ligne du col a toujours ses trous a combler.
    #[test]
    fn la_cremaillere_est_posee() {
        let (seed, v) = lignes_de(7);
        let l = v.iter().filter(|l| { let mut vus = std::collections::HashSet::new(); l.pts.iter().any(|p| !vus.insert((p[0], p[2]))) }).min_by_key(|l| l.pts.len()).expect("une spirale");
        let mut chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        for (i, p) in l.pts.iter().enumerate() {
            let k = (p[0] >> 4, p[2] >> 4);
            let c = chunks.entry(k).or_insert_with(|| super::super::chunk(seed, k.0, k.1));
            let lit = |y: i32| c.get((p[0] & 15) as usize, y as usize, (p[2] & 15) as usize);
            if i > 0 && i + 1 < l.pts.len() {
                assert_eq!(lit(p[1]), RAIL, "rail {i} sur {} en {p:?}", l.pts.len());
            }
            assert!(opaque(lit(p[1] - 1)), "le lit du rail {i} en {p:?}");
            assert!((1..4).all(|k| !opaque(lit(p[1] + k))), "le train ne passe pas au rail {i} en {p:?}");
        }
        let cols = autour(seed, -3000, -2000, 3000, 5000);
        let cols: Vec<_> = cols.iter().filter(|v| v.nom.2 < 2).collect();
        println!("{} lignes du col", cols.len());
        assert!(cols.len() >= 5 && cols.iter().all(|v| !v.manques.is_empty()));
    }
}

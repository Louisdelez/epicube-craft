//! Des puces dans une piece : ou elles sont, quels conducteurs font leurs broches, et la vitre qu'elles montrent.
use super::moteur::Dessin;
use super::procede::{rendement, Procede, FINESSES};
use crate::analyse::{Analyse, Morceau};
use crate::matieres::Nature;
use crate::plan::*;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

#[derive(Clone, Debug)]
pub struct Puce {
    pub morceau: usize,
    pub dessin: Arc<Dessin>,
    /// La prise de chaque broche ; la broche un d'abord.
    pub broches: Vec<usize>,
    /// La part des exemplaires sans defaut, et combien la plaquette en porte.
    pub rendement: (f64, f64),
    pub vitre: Option<Vitre>,
}

/// La face par ou l'on voit un ecran ou un clavier, et le rectangle de cases qu'il occupe. `haut` et `droite` : ses axes, comme on les voit
/// de dehors ; `coin` : sa case en haut a gauche.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vitre {
    pub face: u8,
    pub coin: [i32; 3],
    pub droite: [i32; 3],
    pub bas: [i32; 3],
    pub large: u8,
    pub hautes: u8,
}

type Touches = BTreeMap<(usize, usize), Vec<(usize, usize)>>;

/// Les puces d'une piece ; en erreur, pourquoi on ne peut pas les graver.
pub fn lire(plan: &Plan, morceaux: &[Morceau], touches: &Touches) -> Result<Vec<(usize, Arc<Dessin>, Vec<usize>, (f64, f64))>, String> {
    let mut l = Vec::new();
    for (n, m) in morceaux.iter().enumerate().filter(|x| x.1.corps.forme == Forme::Grave) {
        let c = m.corps.m();
        let verre = c.mot == "verre";
        if !verre && !(c.mot.starts_with("silicium") && matches!(c.nature, Nature::SemiN | Nature::SemiP)) {
            return Err("On ne grave que du silicium ou du verre.".into());
        }
        if !(FINESSES.0..=FINESSES.1).contains(&m.corps.mesure) {
            return Err("Ce trait ne se grave pas : il faut de 1 à 40 µm.".into());
        }
        let Some(g) = &plan.gravure else { return Err("La plaquette est vierge : écrivez son circuit.".into()) };
        let pr = Procede { trait_: m.corps.mesure as f64 * 1e-9, verre };
        let dessin = super::graver(g, pr)?;
        // Un panneau n'est qu'un seul exemplaire, aussi grand que sa vitre ; une plaquette en porte autant qu'il y tient.
        let plaque = m.cases.len() as f64 * cube() * cube();
        let (part, nombre) = rendement(&dessin.bilan, &pr, plaque);
        let nombre = if verre { nombre.min(1.0) } else { nombre };
        if nombre < 1.0 {
            return Err("Le circuit est plus grand que sa plaquette : il faut un trait plus fin.".into());
        }
        if part * nombre < if verre { 0.2 } else { 1.0 } {
            return Err("Trop de défauts : aucune puce ne sortirait bonne. Un trait plus large, ou un circuit plus petit.".into());
        }
        // Ses cartes, de proche en proche, et les conducteurs qu'elles touchent : la premiere case touchee donne l'ordre.
        let (mut dessus, mut pile) = (BTreeSet::from([n]), vec![n]);
        let mut broches: BTreeMap<usize, usize> = BTreeMap::new();
        while let Some(a) = pile.pop() {
            for ((_, b), cases) in touches.range((a, 0)..(a + 1, 0)) {
                if morceaux[*b].corps.forme == Forme::Imprime {
                    if dessus.insert(*b) {
                        pile.push(*b);
                    }
                } else if morceaux[*b].conduit() && !morceaux[*b].bobine() {
                    let ou = cases.iter().filter_map(|(i, f)| voisine(*i, *f)).min().unwrap_or(0);
                    broches.entry(*b).and_modify(|x| *x = ou.min(*x)).or_insert(ou);
                }
            }
        }
        let mut broches: Vec<(usize, usize)> = broches.into_iter().map(|(m, ou)| (ou, m)).collect();
        broches.sort();
        let veut = dessin.puce.broches() as usize;
        if broches.len() < veut {
            return Err(format!("La puce a {veut} broches, et la pièce ne la touche que par {} conducteurs.", broches.len()));
        }
        l.push((n, dessin, broches.into_iter().map(|x| x.1).collect(), (part, nombre)));
    }
    Ok(l)
}

/// La vitre d'un panneau : sa face la plus degagee, et ses axes.
pub fn vitre(a: &Analyse, n: usize) -> Option<Vitre> {
    use crate::geometrie::FACES;
    let m = &a.morceaux[n];
    let axe = m.normale? as usize;
    let clair = |c: usize, f: usize| voisine(c, f).is_none_or(|j| a.plan.corps_de(j).is_none_or(|c| c.m().transparente));
    let face = [2 * axe + 1, 2 * axe].into_iter().max_by_key(|f| (m.cases.iter().filter(|c| clair(**c as usize, *f)).count(), *f % 2))?;
    // Debout, le haut est vers le ciel ; a plat, vers l'avant de la piece.
    let vers = FACES[face].map(|x| -x);
    let haut = if axe == 1 { [1, 0, 0] } else { [0, 1, 0] };
    let droite = if axe == 1 { [0, 0, -vers[1]] } else { [vers[1] * haut[2] - vers[2] * haut[1], vers[2] * haut[0] - vers[0] * haut[2], vers[0] * haut[1] - vers[1] * haut[0]] };
    let bas = haut.map(|x| -x);
    let le_long = |c: usize, d: [i32; 3]| (0..3).map(|k| place(c)[k] as i32 * d[k]).sum::<i32>();
    let bornes = |d: [i32; 3]| m.cases.iter().map(|c| le_long(*c as usize, d)).fold((i32::MAX, i32::MIN), |(a, b), x| (a.min(x), b.max(x)));
    let ((g, d), (h, b)) = (bornes(droite), bornes(bas));
    let fond = place(m.cases[0] as usize)[axe] as i32;
    let mut coin = [0; 3];
    for k in 0..3 {
        coin[k] = if k == axe { fond } else if droite[k] != 0 { g * droite[k] } else { h * bas[k] };
    }
    Some(Vitre { face: face as u8, coin, droite, bas, large: (d - g + 1) as u8, hautes: (b - h + 1) as u8 })
}

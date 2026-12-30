//! Ce qui flotte : un assemblage pose sur l'eau, combien il s'y enfonce, et s'il s'y tient droit (Archimede, Bouguer).
//! L'eau entre partout ou elle le peut : une coque percee sous sa flottaison ne porte que sa matiere.
use crate::analyse::Analyse;
use crate::geometrie::*;
use crate::plan::*;
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flottaison {
    /// La masse (kg), et ce que l'assemblage peut deplacer d'eau avant qu'elle n'entre par le haut (kg).
    pub masse: f64,
    pub portee: f64,
    /// Ce qui s'enfonce, du plus bas de l'assemblage (m) ; `None` : il coule.
    pub tirant: Option<f64>,
    /// La hauteur du metacentre au-dessus du centre de gravite (m) : au-dessous de zero, il se couche.
    pub metacentre: f64,
}

/// L'assemblage : ou est chaque piece, ce qu'elle est, comment elle est tournee. `rho` : l'eau (kg/m3).
pub fn flottaison(pieces: &[(P3, &Analyse, u8)], rho: f64) -> Option<Flottaison> {
    let n = N as i32;
    let bas: P3 = [0, 1, 2].map(|k| pieces.iter().map(|p| p.0[k]).min().unwrap_or(0));
    let haut: P3 = [0, 1, 2].map(|k| pieces.iter().map(|p| p.0[k]).max().unwrap_or(0) + 1);
    // Une case de large tout autour, pour que l'eau passe.
    let taille = [0, 1, 2].map(|k| ((haut[k] - bas[k]) * n + 2) as usize);
    if pieces.is_empty() || taille.iter().product::<usize>() > 1 << 23 {
        return None;
    }
    let ici = |c: [usize; 3]| c[0] + taille[0] * (c[2] + taille[2] * c[1]);
    let mut plein = vec![false; taille.iter().product()];
    let (mut masse, mut moment) = (0.0, [0.0; 3]);
    let places: BTreeMap<P3, usize> = pieces.iter().enumerate().map(|(k, p)| (p.0, k)).collect();
    for (ou, k) in &places {
        let (_, an, t) = pieces[*k];
        let (direct, inv) = (tour(t), inverse(&tour(t)));
        masse += an.masse;
        let centre = tourne(&direct, an.centre);
        for a in 0..3 {
            moment[a] += an.masse * ((ou[a] - bas[a]) as f64 + 0.5 + centre[a] + cube());
        }
        for i in 0..CASES {
            let local = crate::machine::vers_piece(&inv, place(i));
            if an.cases[local] != 0 || an.pompe(local) {
                let q = place(i);
                plein[ici([0, 1, 2].map(|a| ((ou[a] - bas[a]) * n) as usize + q[a] + 1))] = true;
            }
        }
    }
    if masse <= 0.0 {
        return None;
    }
    // Les cases seches quand l'eau du dehors monte a cette couche : (combien par couche, rien que sous l'eau).
    let seches = |h: usize| -> Vec<bool> {
        let mut eau = vec![false; plein.len()];
        let mut pile: Vec<[usize; 3]> = Vec::new();
        for x in 0..taille[0] {
            for z in 0..taille[2] {
                if h > 0 {
                    pile.push([x, 0, z]);
                    eau[ici([x, 0, z])] = true;
                }
            }
        }
        while let Some(c) = pile.pop() {
            for k in 0..3 {
                for avance in [true, false] {
                    if !avance && c[k] == 0 || avance && c[k] + 1 >= taille[k] {
                        continue;
                    }
                    let mut q = c;
                    if avance { q[k] += 1 } else { q[k] -= 1 }
                    if q[1] < h && !eau[ici(q)] && !plein[ici(q)] {
                        eau[ici(q)] = true;
                        pile.push(q);
                    }
                }
            }
        }
        (0..plein.len()).map(|i| i / (taille[0] * taille[2]) < h && !eau[i]).collect()
    };
    let v = cube().powi(3);
    let compte = |h: usize| seches(h).iter().filter(|x| **x).count() as f64 * v * rho;
    // Plus l'eau monte, plus il deplace, jusqu'a ce qu'elle passe par-dessus bord.
    let (mut portee, mut trouve) = (0.0f64, None);
    for h in 1..=taille[1] {
        // Par blocs entiers d'abord : une couche a la fois seulement pres du but.
        let c = compte(h);
        if c >= masse && trouve.is_none() {
            trouve = Some((h, portee, c));
        }
        if c < 0.5 * portee {
            break;
        }
        portee = portee.max(c);
    }
    let Some((h, avant, apres)) = trouve else {
        return Some(Flottaison { masse, portee, tirant: None, metacentre: 0.0 });
    };
    let part = ((masse - avant) / (apres - avant).max(1e-9)).clamp(0.0, 1.0);
    let ligne = (h as f64 - 1.0 + part) * cube();
    // Le centre de ce qui est deplace, et l'inertie de la surface de flottaison.
    let sec = seches(h);
    let (mut volume, mut centre) = (0.0, [0.0; 3]);
    let mut pont: Vec<(f64, f64)> = Vec::new();
    for (i, _) in sec.iter().enumerate().filter(|x| *x.1) {
        let c = [i % taille[0], i / (taille[0] * taille[2]), i / taille[0] % taille[2]];
        let dernier = c[1] == h - 1;
        let w = if dernier { part } else { 1.0 };
        let m = c.map(|x| (x as f64 + 0.5) * cube());
        volume += w;
        let y = if dernier { (c[1] as f64 + 0.5 * part) * cube() } else { m[1] };
        for (s, x) in centre.iter_mut().zip([m[0], y, m[2]]) {
            *s += w * x;
        }
        if dernier {
            pont.push((m[0], m[2]));
        }
    }
    let centre = centre.map(|x| x / volume);
    let milieu = |f: &dyn Fn(&(f64, f64)) -> f64| pont.iter().map(f).sum::<f64>() / pont.len().max(1) as f64;
    let (mx, mz) = (milieu(&|p| p.0), milieu(&|p| p.1));
    let moindre = pont.iter().map(|p| (p.0 - mx).powi(2)).sum::<f64>().min(pont.iter().map(|p| (p.1 - mz).powi(2)).sum::<f64>()) * cube() * cube();
    let gravite = moment[1] / masse;
    // Du plus bas de la matiere a la ligne d'eau.
    let fond = plein.iter().position(|x| *x).unwrap_or(0) / (taille[0] * taille[2]);
    Some(Flottaison { masse, portee, tirant: Some(ligne - fond as f64 * cube()), metacentre: centre[1] + moindre / (volume * v) - gravite })
}

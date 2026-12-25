//! Le chemin de fer d'Amerique (lot H11) : le moteur est commun (`crate::voies`) ; ici, la petite gare de bois et les
//! treteaux de sugi, des gens venus du Japon.
use super::bourgs::{Avant, Patron, Style, Toit};
use crate::apport::SIGNAL;
use crate::blocks::*;
use crate::ishi;
pub use crate::voies::*;
use crate::woods as w;

pub(super) static LIGNES: Lignes = Lignes {
    terrain: |seed, x, z| {
        let c = super::relief::colonne(seed, x, z);
        (c.h, c.eau)
    },
    // Le porche donne sur le quai.
    gare: |g| {
        let s = Style { mur: w::planks(w::PACANIER), coin: w::planks(w::SUGI), sol: w::planks(w::HINOKI), toit: ishi::ARDOISE_BRIQUES, bois: w::SUGI, vitre: GLASS, cheminee: BRICK };
        Patron { s, l: 11, p: 6, etages: 1, toit: Toit::Long, avant: Avant::Porche, metier: None, enseigne: Some("DEPOT"), g }.metier(SIGNAL).batir()
    },
    bois: w::SUGI,
    pierre: None,
    montagne: None,
    horaire: false,
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chunk::Chunk;
    use crate::gen::Seed;
    use std::collections::HashMap;

    fn graines() -> Vec<Seed> {
        [3u32, 7, 41].map(|g| crate::terre::graine(Seed::current(g), crate::terre::USA)).to_vec()
    }

    /// H11 : des voies d'une ville a l'autre, d'un seul tenant, sans pente de plus d'un bloc, avec des trous a combler,
    /// et elles se trouvent partout ou il y a des villes.
    #[test]
    fn des_voies_relient_les_villes() {
        let t = std::time::Instant::now();
        let (mut combien, mut long, mut trous, mut rails) = (0, 0, 0, 0);
        for seed in graines() {
            for (gx, gz, s) in (-9..3).flat_map(|x| (-4..4).flat_map(move |z| [(x, z, 0), (x, z, 1)])) {
                let Some(v) = voie(seed, (gx, gz, s)) else { continue };
                combien += 1;
                long += v.pts.len();
                trous += v.manques.len();
                rails += v.manques.iter().map(|m| m[1] - m[0] + 1).sum::<usize>();
                for (i, w) in v.pts.windows(2).enumerate() {
                    let d = [w[1][0] - w[0][0], w[1][1] - w[0][1], w[1][2] - w[0][2]];
                    assert_eq!(d[0].abs() + d[2].abs(), 1, "{:?} au rail {i}", v.nom);
                    assert!(d[1].abs() <= 1, "{:?} au rail {i} : {d:?}", v.nom);
                }
                assert!(!v.manques.is_empty() && v.manques.windows(2).all(|m| m[0][1] + 20 < m[1][0]), "{:?} {:?}", v.nom, v.manques);
                let (p, yaw) = v.place(v.pts.len() as f64 / 2.0);
                assert!(p.iter().all(|c| c.is_finite()) && yaw.is_finite());
            }
        }
        println!("{combien} voies, {} rails en moyenne, {} trous, {} a poser, {:?}", long / combien.max(1), trous / combien.max(1), rails / combien.max(1), t.elapsed());
        assert!(combien >= 40, "{combien} voies");
    }

    /// La voie se lit dans les chunks : chaque rail est la ou le plan le dit, sur un lit solide, et le train passe.
    #[test]
    fn la_voie_est_posee() {
        let seed = graines()[0];
        let v = (-9..3).flat_map(|x| (-4..4).flat_map(move |z| [(x, z, 0), (x, z, 1)])).find_map(|n| voie(seed, n)).unwrap();
        let mut chunks: HashMap<(i32, i32), Chunk> = HashMap::new();
        for (i, p) in v.pts.iter().enumerate() {
            let k = (p[0] >> 4, p[2] >> 4);
            let c = chunks.entry(k).or_insert_with(|| super::super::chunk(seed, k.0, k.1));
            let lit = |y: i32| (c.get((p[0] & 15) as usize, y as usize, (p[2] & 15) as usize), c.m[crate::chunk::idx((p[0] & 15) as usize, y as usize, (p[2] & 15) as usize)]);
            if i > 0 && i + 1 < v.pts.len() {
                assert_eq!(lit(p[1]), if v.trou(i).is_some() { (AIR, 0) } else { (RAIL, v.meta(i)) }, "rail {i} sur {} en {p:?}", v.pts.len());
            }
            assert!(v.trou(i).is_some() || opaque(lit(p[1] - 1).0), "le lit du rail {i}");
            assert!((1..4).all(|k| !opaque(lit(p[1] + k).0)), "le train ne passe pas au rail {i} : {:?}", lit(p[1] + 1));
        }
    }
}

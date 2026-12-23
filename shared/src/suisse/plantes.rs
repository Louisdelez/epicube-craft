//! Les fleurs des etages (lot A10) : chaque etage a les siennes, posees en plus des herbes de sa contree.
//! - les collines du Tessin : le camelia (le tsubaki du Japon, venu d'Asie avec lui) et, au bord des lacs du sud, le
//!   palmier des jardins (une plante de deux blocs ; il sera un cadeau du Japon, voir le plan des gens) ;
//! - la montagne : le narcisse, en nappes blanches dans les pres des Prealpes ;
//! - sous les cimes : le rhododendron, en landes ;
//! - l'alpage : la gentiane bleue, et l'edelweiss sur les eboulis et les cretes ;
//! - les neiges : l'edelweiss seul, sur le gravier et les replats sans neige.
//!
//! La gentiane jaune, la vigne, les vergers et le safran sont des cultures (lot B2), pas d'ici.
use super::contrees::{self as co, Etage};
use crate::apport::{EDELWEISS, GENTIANE_BLEUE, NARCISSE, PALMIER, RHODODENDRON};
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::flowers::TSUBAKI;
use crate::gen::{set_m, Pays, Seed};
use crate::util::{hash, noise2};

/// Les fleurs d'un etage, dans une contree : (bloc, pour mille colonnes).
pub fn fleurs(e: Etage, p: Pays) -> &'static [(B, u32)] {
    match (e, p) {
        (Etage::Collines, co::CAMELIAS) => &[(TSUBAKI, 30), (PALMIER, 4)],
        (Etage::Collines, co::LAC_DU_SUD | co::PLAINE_DU_SUD) => &[(PALMIER, 6), (TSUBAKI, 6)],
        (Etage::Collines, co::CHATAIGNERAIE) => &[(TSUBAKI, 8)],
        (Etage::Montagne, co::PRES_NARCISSES) => &[(NARCISSE, 160)],
        (Etage::Montagne, co::ALPAGE | co::PATURAGE_BOISE | co::VALLEE_GLACIAIRE) => &[(NARCISSE, 18)],
        (Etage::SousLesCimes, co::LANDE_RHODODENDRONS | co::AROLES | co::PESSIERE | co::MELEZIN) => &[(RHODODENDRON, 24), (GENTIANE_BLEUE, 3)],
        (Etage::SousLesCimes, co::ALPAGE | co::PRES_NARCISSES) => &[(GENTIANE_BLEUE, 8), (RHODODENDRON, 6)],
        (Etage::Alpage, co::ALPAGE | co::LANDE_RHODODENDRONS) => &[(GENTIANE_BLEUE, 36), (EDELWEISS, 3)],
        (Etage::Alpage, co::EBOULIS | co::CRETES_CALCAIRES | co::VALLEE_GRANIT) => &[(EDELWEISS, 22), (GENTIANE_BLEUE, 6)],
        (Etage::Neiges, co::CIMES) => &[(EDELWEISS, 14)],
        _ => &[],
    }
}

/// Pose les fleurs des etages de ce chunk, la ou il n'y a encore rien.
pub(super) fn poser(c: &mut Chunk, seed: Seed, x0: i32, z0: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], chemins: &[[bool; 16]; 16]) {
    let mer = seed.sea();
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
        let hu = h as usize;
        if h <= mer || hu + 3 >= H || chemins[lz][lx] || c.get(lx, hu + 1, lz) != AIR || !opaque(c.get(lx, hu, lz)) {
            continue;
        }
        let sortes = fleurs(co::etage(seed, x, z, h - mer), pays[lz][lx]);
        if sortes.is_empty() {
            continue;
        }
        // Par taches : une fleur vient rarement seule.
        let tache = noise2(x as f64 / 19.0, z as f64 / 19.0, seed.wrapping_add(0x5E60)) as f64;
        let r = hash(x, 0x5E61, z, seed.n);
        let mut k = r % 1000;
        let Some(&(b, _)) = sortes.iter().find(|s| {
            let part = (s.1 as f64 * (1.0 + tache * 0.9)).max(0.0) as u32;
            if k < part { true } else { k -= part; false }
        }) else {
            continue;
        };
        if !crate::items::support_ok(b, c.get(lx, hu, lz)) {
            continue;
        }
        if crate::apport::haute(b) {
            if c.get(lx, hu + 2, lz) != AIR {
                continue;
            }
            c.set(lx, hu + 1, lz, b);
            set_m(c, lx, hu + 2, lz, b, DOOR_UPPER);
        } else {
            c.set(lx, hu + 1, lz, b);
        }
    }
}

/// Un arbre peut-il pousser ici ? Ni dans un torrent ou son lac, ni au jour d'une grotte.
pub fn pousse(seed: Seed, x: i32, z: i32) -> bool {
    !super::eaux::mouille(seed, x, z) && !super::grottes::ouvre(seed, x, z)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};
    use std::collections::BTreeMap as HashMap;

    /// A10 : chaque etage a ses fleurs, et chacune vient surtout a son etage.
    #[test]
    fn chaque_etage_a_les_siennes() {
        let seed = graine(Seed::current(2026), SUISSE);
        let mer = seed.sea();
        // Une traversee entiere, du Jura au Tessin, sur quelques chunks de large.
        let places: Vec<(i32, i32)> = (0..448).flat_map(|k| (0..3).map(move |j| (j * 7 - 30, k - 80))).collect();
        let comptes = crate::util::en_parallele(&places, |&(cx, cz)| {
            let c = super::super::chunk(seed, cx, cz);
            let mut n: HashMap<(Etage, B), u32> = HashMap::new();
            for lz in 0..16 {
                for lx in 0..16 {
                    let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
                    let h = super::super::colonne(seed, x, z).0;
                    let b = c.get(lx, (h + 1).clamp(0, H as i32 - 1) as usize, lz);
                    if [EDELWEISS, GENTIANE_BLEUE, NARCISSE, PALMIER, RHODODENDRON, TSUBAKI].contains(&b) {
                        *n.entry((co::etage(seed, x, z, h - mer), b)).or_default() += 1;
                    }
                }
            }
            n
        });
        let mut tout: HashMap<(Etage, B), u32> = HashMap::new();
        for n in comptes {
            for (k, v) in n {
                *tout.entry(k).or_default() += v;
            }
        }
        let n = |e: Etage, b: B| tout.get(&(e, b)).copied().unwrap_or(0);
        let total = |b: B| tout.iter().filter(|((_, c), _)| *c == b).map(|(_, v)| *v).sum::<u32>();
        println!("{tout:?}");
        // Chaque etage a les siennes.
        assert!(n(Etage::Collines, TSUBAKI) > 0 && n(Etage::Collines, PALMIER) > 0, "collines");
        assert!(n(Etage::Montagne, NARCISSE) > 20, "montagne");
        assert!(n(Etage::SousLesCimes, RHODODENDRON) > 20, "sous les cimes");
        assert!(n(Etage::Alpage, GENTIANE_BLEUE) > 20 && n(Etage::Alpage, EDELWEISS) > 0, "alpage");
        assert!(n(Etage::Neiges, EDELWEISS) + n(Etage::Alpage, EDELWEISS) > 10, "neiges");
        // Et chacune vient surtout chez elle.
        assert!(n(Etage::Montagne, NARCISSE) * 10 >= total(NARCISSE) * 6);
        assert!((n(Etage::Alpage, EDELWEISS) + n(Etage::Neiges, EDELWEISS)) * 10 >= total(EDELWEISS) * 8);
        assert!((n(Etage::Alpage, GENTIANE_BLEUE) + n(Etage::SousLesCimes, GENTIANE_BLEUE)) * 10 >= total(GENTIANE_BLEUE) * 8);
        assert_eq!(n(Etage::Collines, PALMIER), total(PALMIER));
    }
}

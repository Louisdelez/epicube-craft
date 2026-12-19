//! Les USA, en chantier : un relief doux, de l'herbe, des lacs et des plages, rien d'autre (lot P2 du plan). Les vraies
//! regions, leurs arbres et leur sous-sol viennent a l'etape 3 (docs/plan-usa/03) ; elles remplaceront ces trois
//! fonctions, que le reste du jeu n'appelle que par la fiche du pays (`terre::Sol`).
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::{Pays, Seed};
use crate::util::fbm2;

/// Le sol a (x, z) : de grandes ondulations, ou la mer entre dans les creux, et des collines.
fn hauteur(seed: Seed, x: i32, z: i32) -> i32 {
    let (fx, fz) = (x as f64, z as f64);
    let large = fbm2(fx * 0.0012, fz * 0.0012, seed.wrapping_add(0x105A), 3);
    let collines = fbm2(fx * 0.009, fz * 0.009, seed.wrapping_add(0x205A), 4);
    let h = seed.sea() as f32 + 10.0 + large * 34.0 + collines * (5.0 + 6.0 * large.max(0.0));
    (h.round() as i32).clamp(seed.sea() - 28, seed.sea() + 60)
}

/// Le sol d'une colonne et sa contree.
pub fn colonne(seed: Seed, x: i32, z: i32) -> (i32, Pays) {
    let (h, sea) = (hauteur(seed, x, z), seed.sea());
    let pays = if h < sea {
        Pays::Ocean
    } else if h <= sea + 1 {
        Pays::Beach
    } else {
        Pays::Plains
    };
    (h, pays)
}

/// Le dessus d'une colonne au sol `h`, son remplissage et l'epaisseur du remplissage.
pub fn dessus(seed: Seed, h: i32) -> (B, B, i32) {
    if h <= seed.sea() + 1 { (SAND, SAND, 4) } else { (GRASS, DIRT, 4) }
}

pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    for z in 0..16usize {
        for x in 0..16usize {
            let h = hauteur(seed, cx * 16 + x as i32, cz * 16 + z as i32);
            let (top, filler, fill) = dessus(seed, h);
            for y in 0..=h.max(seed.sea()) {
                let b = match y {
                    0 => BEDROCK,
                    y if y > h => WATER,
                    y if y == h => top,
                    y if y > h - fill => filler,
                    y if y < crate::gen::SLATE_Y => SLATE,
                    _ => STONE,
                };
                c.set(x, y as usize, z, b);
            }
        }
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, USA};

    /// De l'herbe et de l'eau, un sol continu, et la colonne annoncee est bien celle du chunk.
    #[test]
    fn de_l_herbe_et_rien_d_autre() {
        let seed = graine(Seed::current(7), USA);
        let mut vus = std::collections::BTreeSet::new();
        let (mut terre, mut mer) = (0, 0);
        for (cx, cz) in (-12..12).flat_map(|a| [(a * 9, a * 5), (a * 31, 40 - a)]) {
            let c = crate::gen::generate(USA, seed, cx, cz);
            for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
                let (wx, wz) = (cx * 16 + x as i32, cz * 16 + z as i32);
                let (h, p) = crate::gen::column_pays(seed, wx, wz);
                assert_eq!((c.get(x, h as usize, z), c.get(x, 0, z)), (dessus(seed, h).0, BEDROCK));
                assert_eq!(c.get(x, h as usize + 1, z), if h < seed.sea() { WATER } else { AIR });
                assert_eq!(p, crate::gen::pays_at(seed, wx, wz));
                assert!((h - hauteur(seed, wx + 1, wz)).abs() <= 2, "un sol sans falaise");
                if h < seed.sea() { mer += 1 } else { terre += 1 }
                vus.insert(c.get(x, h as usize, z));
            }
        }
        assert_eq!(vus, [SAND, GRASS].into());
        assert!(terre > mer, "{terre} colonnes de terre, {mer} de mer");
        assert!(crate::structures::nearest(seed, 0, 0, 3000).is_none() && crate::structures::find(seed, crate::structures::Kind::Village, 0, 0, 4000).is_none());
        assert_eq!(crate::gen::cavern_at(seed, 8, 30, 8, 130), crate::gen::Cavern::Plain);
    }
}

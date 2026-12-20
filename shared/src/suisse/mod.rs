//! La Suisse, encore en chantier (lot F6 de son plan) : des collines nues, des lacs et de la roche, pour y aller et en
//! revenir. Ses regions, ses etages et ses trente-huit contrees viennent a l'etape 2 (`docs/plan-suisse/02-terre.md`).
//! Le reste du jeu n'y entre que par la fiche du pays (`terre::Nation`).
use crate::blocks::*;
use crate::chunk::Chunk;
use crate::gen::{Biome, Pays, Seed};
use crate::pays::Contree;
use crate::registre::PAYS;
use crate::terre::{Nation, Sol, SUISSE, VIERGE};
use crate::util::fbm2;

/// La premiere contree du pays, apres les quarante-huit des USA.
pub const COLLINES_CULTIVEES: Pays = Pays::Autre(PAYS + 48);

pub static CONTREES: &[Contree] = &[Contree {
    numero: PAYS + 48,
    mot: "collines_cultivees",
    nom: "Collines cultivées",
    famille: Biome::Plains,
    temperature: 0.6,
    humidite: 0.7,
    pluie: true,
    mer: false,
    herbe: 0x7CB04C,
    feuillage: 0x5E9A40,
    eau: 0x3A7AA8,
    fond: 0x0C2A44,
}];

/// La fiche de la Suisse.
pub const NATION: Nation = Nation {
    terre: SUISSE,
    mot: "suisse",
    nom: "Suisse",
    avec_article: "la Suisse",
    sceau: crate::portail::SCEAU_SUISSE,
    voile: crate::portail::VOILE_SUISSE,
    couleurs: [0xC8102E, 0xE8586A, 0xFFFFFF],
    // Seize heures d'avance, c'est-a-dire huit de retard : l'ecart de l'hiver.
    decalage: 16.0 / 24.0,
    sol: Some(Sol {
        chunk,
        colonne,
        dessus,
        arbres: |_| (0, &[]),
        habitant: crate::mobs::VILLAGER,
        villages: None,
        lieux: Vec::new,
        chercher: |_, _, _, _| None,
        village: |_, _, _, _| None,
        boites: |_, _| Vec::new(),
        betes: |_, _, _| Vec::new(),
    }),
    contrees: CONTREES,
    ..VIERGE
};

/// La hauteur du sol : de longues collines, et des creux que l'eau remplit.
fn hauteur(seed: Seed, x: i32, z: i32) -> i32 {
    let n = |echelle: f64, sel: u32, oct: u32| fbm2(x as f64 / echelle, z as f64 / echelle, seed.wrapping_add(0x5C00 + sel), oct) as f64;
    seed.sea() + (9.0 + n(420.0, 0, 4) * 34.0 + n(90.0, 1, 3) * 7.0).round() as i32
}

/// Le sol d'une colonne et sa contree.
pub fn colonne(seed: Seed, x: i32, z: i32) -> (i32, Pays) {
    (hauteur(seed, x, z), COLLINES_CULTIVEES)
}

/// Le dessus d'une colonne au sol `h`, son remplissage et l'epaisseur du remplissage.
pub fn dessus(seed: Seed, _x: i32, _z: i32, h: i32, _pays: Pays, raide: bool) -> (B, B, i32) {
    match h - seed.sea() {
        ..=0 => (GRAVEL, GRAVEL, 3),
        _ if raide => (STONE, STONE, 1),
        _ => (GRASS, DIRT, 4),
    }
}

pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    let (x0, z0, mer) = (cx * 16, cz * 16, seed.sea());
    let hs: [[i32; 16]; 16] = std::array::from_fn(|lz| std::array::from_fn(|lx| hauteur(seed, x0 + lx as i32, z0 + lz as i32)));
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let h = hs[lz][lx];
        let (dessus, terre, n) = dessus(seed, x0 + lx as i32, z0 + lz as i32, h, COLLINES_CULTIVEES, false);
        for y in 0..=h.max(mer) {
            let b = match y {
                0 => BEDROCK,
                y if y > h => WATER,
                y if y == h => dessus,
                y if y > h - n => terre,
                y if y < crate::gen::SLATE_Y => SLATE,
                _ => STONE,
            };
            c.set(lx, y as usize, lz, b);
        }
    }
    let familles = [[Biome::Plains; 16]; 16];
    crate::gen::freeze_top(&mut c, seed, &familles, &[[COLLINES_CULTIVEES; 16]; 16], &hs, (x0, z0));
    c
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{self, USA};

    /// F6 : un pays en chantier, a la suite des USA, dont le sol est plein et se parcourt a pied.
    #[test]
    fn la_suisse_est_en_chantier() {
        assert!(!NATION.pret && terre::nation(SUISSE).is_some_and(|n| n.mot == "suisse"));
        assert!((0..3000).all(|g| terre::naissance(g, None) != SUISSE), "elle ne sort pas au tirage");
        assert_eq!(terre::naissance(5, Some(SUISSE)), SUISSE, "mais se choisit");
        // Rien de ce qu'elle ajoute ne prend la place d'un autre pays.
        let des_usa = terre::nation(USA).unwrap().contrees;
        assert!(des_usa.iter().all(|c| CONTREES.iter().all(|s| s.numero > c.numero)));
        assert_eq!(crate::pays::contree(PAYS + 48).map(|c| c.mot), Some("collines_cultivees"));

        let seed = terre::graine(Seed::current(7), SUISSE);
        let (mut sec, mut lacs) = (0, 0);
        for (cx, cz) in (-20..20).flat_map(|x| (-20..20).map(move |z| (x * 7, z * 7))) {
            let c = chunk(seed, cx, cz);
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            let (h, p) = colonne(seed, x, z);
            assert_eq!((c.get(8, 0, 8), p), (BEDROCK, COLLINES_CULTIVEES));
            assert!(solid(c.get(8, h as usize, 8), 0) && (1..h as usize).all(|y| c.get(8, y, 8) != AIR));
            assert!((hauteur(seed, x + 1, z) - h).abs() <= 2 && (hauteur(seed, x, z + 1) - h).abs() <= 2, "pas de mur");
            if h > seed.sea() { sec += 1 } else { lacs += 1 }
        }
        assert!(sec > lacs * 2 && lacs > 20, "{sec} a pied, {lacs} dans l'eau");
        assert!(chunk(seed, 3, -2).encode() == chunk(seed, 3, -2).encode());
    }
}

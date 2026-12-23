//! L'alpage (lot B5 de son plan) : la poya, la desalpe, les cloches et les reines.
//!
//! Sur un cycle de soixante-quatre jours, les troupeaux passent seize jours en bas, montent a l'alpage (la poya, deux
//! jours de marche), y passent l'ete, et redescendent (la desalpe, deux jours), fleuris, cloches au cou. Le serveur
//! (`suisse_alpage`) rassemble les betes de ferme proches en troupeaux, leur donne une reine et les mene.
//!
//! Les reines : les vaches d'Herens luttent d'elles-memes, front contre front, pour mener le troupeau. La force de
//! chacune change chaque jour (`force`) ; la vaincue s'en va, aucune n'est blessee. La reine guide les autres : qu'un
//! joueur la mene, tout le troupeau vient.
use super::betes::{FERME, VACHE_D_HERENS};
use crate::apport::*;
use crate::gen::Seed;
use crate::items::Id;
use crate::mobs::Espece;

/// La longueur du cycle, en jours de jeu.
pub const CYCLE: u64 = 64;
/// Le jour du cycle ou la poya commence, et celui de la desalpe.
pub const POYA: u64 = 16;
pub const DESALPE: u64 = 48;
/// Les jours de marche de l'une et de l'autre.
pub const MARCHE: u64 = 2;
/// La lutte de deux reines, en ticks.
pub const LUTTE: u32 = 100;
/// Jusqu'ou l'on cherche l'alpage (ou la plaine) autour d'un troupeau, en blocs.
pub const LOIN: i32 = 256;

/// Ou en est l'annee d'un troupeau.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Saison {
    /// En bas, au village.
    Plaine,
    /// La montee a l'alpage.
    Poya,
    /// L'ete la-haut.
    Alpage,
    /// La descente, fleuris.
    Desalpe,
}

/// La saison d'un jour de jeu.
pub fn saison(jour: u64) -> Saison {
    match jour % CYCLE {
        j if j < POYA => Saison::Plaine,
        j if j < POYA + MARCHE => Saison::Poya,
        j if j < DESALPE => Saison::Alpage,
        j if j < DESALPE + MARCHE => Saison::Desalpe,
        _ => Saison::Plaine,
    }
}

/// Le numero du cycle d'un jour : une poya par cycle.
pub fn cycle(jour: u64) -> u64 {
    jour / CYCLE
}

/// Une bete qui fait partie d'un troupeau : les cinq de la ferme suisse.
pub fn du_troupeau(e: Espece) -> bool {
    (FERME..FERME + super::betes::BETES_DE_FERME.len() as Espece).contains(&e)
}

/// Une bete qui peut devenir reine : la vache d'Herens.
pub fn lutteuse(e: Espece) -> bool {
    e == VACHE_D_HERENS
}

/// La force d'une lutteuse ce jour-la : nulle ne gagne toujours.
pub fn force(id: u32, jour: u64) -> u32 {
    crate::util::hash(id as i32, 0x5E7, jour as i32, 0xA1BA)
}

/// La meneuse d'un troupeau sans vache d'Herens : la vache de plus petit numero, sinon la premiere bete.
pub fn meneuse(betes: &[(u32, Espece)], jour: u64) -> Option<u32> {
    let herens = betes.iter().filter(|b| lutteuse(b.1)).max_by_key(|b| (force(b.0, jour), b.0)).map(|b| b.0);
    let vache = betes.iter().filter(|b| b.1 == super::betes::VACHE_BRUNE || b.1 == super::betes::VACHE_TACHETEE).map(|b| b.0).min();
    herens.or(vache).or_else(|| betes.iter().map(|b| b.0).min())
}

/// Ou monter (ou descendre) depuis (x, z) : la colonne la plus proche dont le sol est a l'alpage (`haut`), ou au bas
/// des pentes ; sa position, juste au-dessus du sol. Une spirale de huit en huit blocs.
pub fn chercher(seed: Seed, x: i32, z: i32, haut: bool) -> Option<[i32; 3]> {
    let mer = seed.sea();
    let bon = |h: i32| if haut { (super::betes::ALPAGE..super::betes::ALPAGE + 40).contains(&(h - mer)) } else { (1..super::betes::MONTAGNE).contains(&(h - mer)) };
    for r in (0..=LOIN).step_by(8) {
        let pas = (r / 8).max(1) * 8;
        let mut best: Option<(i32, [i32; 3])> = None;
        for k in 0..(r.max(1) * 8 / pas).max(1) {
            let a = k as f64 / (r.max(1) * 8 / pas).max(1) as f64 * std::f64::consts::TAU;
            let (qx, qz) = (x + (a.cos() * r as f64) as i32, z + (a.sin() * r as f64) as i32);
            let h = super::colonne(seed, qx, qz).0;
            if bon(h) && best.is_none() {
                best = Some((r, [qx, h + 1, qz]));
            }
        }
        if let Some((_, p)) = best {
            return Some(p);
        }
    }
    None
}

pub fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::items::{COPPER_INGOT, LEATHER};
    crate::craft::add(v, &["L", "C"], &[('L', LEATHER), ('C', COPPER_INGOT)], SONNAILLE as Id, 1);
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::betes::*;

    /// Le cycle : seize jours en bas, deux de poya, l'ete, deux de desalpe, le reste en bas ; et il recommence.
    #[test]
    fn le_cycle_de_soixante_quatre_jours() {
        assert_eq!([0, 15, 16, 17, 18, 47, 48, 49, 50, 63].map(saison), [Saison::Plaine, Saison::Plaine, Saison::Poya, Saison::Poya, Saison::Alpage, Saison::Alpage, Saison::Desalpe, Saison::Desalpe, Saison::Plaine, Saison::Plaine]);
        assert_eq!(saison(64 + 16), Saison::Poya);
        assert_eq!((cycle(63), cycle(64)), (0, 1));
        assert!(du_troupeau(VACHE_BRUNE) && du_troupeau(NEZ_NOIR) && !du_troupeau(crate::usa::betes::VACHE) && lutteuse(VACHE_D_HERENS) && !lutteuse(VACHE_BRUNE));
    }

    /// La reine : la plus forte des Herens ce jour-la ; sans Herens, une vache ; la force change d'un jour a l'autre.
    #[test]
    fn la_reine_et_la_meneuse() {
        let betes = [(1, NEZ_NOIR), (2, VACHE_D_HERENS), (3, VACHE_BRUNE), (4, VACHE_D_HERENS)];
        let r = meneuse(&betes, 5).unwrap();
        assert!(r == 2 || r == 4);
        assert_eq!(meneuse(&betes[..1], 5), Some(1));
        assert_eq!(meneuse(&[(7, CHEVRE_COL_NOIR), (5, VACHE_TACHETEE)], 0), Some(5));
        let gagne: std::collections::HashSet<bool> = (0..40).map(|j| force(2, j) > force(4, j)).collect();
        assert_eq!(gagne.len(), 2, "chacune gagne un jour");
    }

    /// L'alpage se trouve au-dessus de cent vingt-cinq blocs, la plaine en bas.
    #[test]
    fn chercher_l_alpage_et_la_plaine() {
        let seed = crate::terre::graine(crate::gen::Seed::current(7), crate::terre::SUISSE);
        let mer = seed.sea();
        let mut vus = 0;
        for (x, z) in [(0, 0), (3000, -2000), (-5000, 4000)] {
            if let Some(p) = chercher(seed, x, z, true) {
                assert!(p[1] - 1 - mer >= ALPAGE);
                vus += 1;
            }
            if let Some(p) = chercher(seed, x, z, false) {
                assert!(p[1] - 1 - mer < MONTAGNE);
            }
        }
        assert!(vus > 0, "des alpages quelque part");
    }
}

//! Les machines des USA (lot O5) et les trois gestes de cuisine (O8) : fumer, frire, secher. Une machine se sert comme
//! un four (la meme fenetre, les memes tremies, voir `ro`), avec ses propres recettes. Celles qu'on tourne a la main ou
//! que le soleil travaille n'ont pas besoin de feu. Le derrick, lui, pompe le suintement de petrole qu'il a sous lui.
use crate::apport::*;
use crate::blocks::B;
use crate::dyes;
use crate::items::{self, Id};
use crate::temps::{HEURE, JOUR, MINUTE};
use crate::woods as w;

/// Une recette : ce qui entre, ce qui sort et combien, et les secondes qu'elle prend : celles du monde (`crate::temps`), ou
/// celles du joueur pour ce qu'on fait a la manivelle (`a_la_main`).
pub struct Recette {
    pub machine: B,
    pub entre: Id,
    pub sort: Id,
    pub n: u8,
    pub temps: f64,
}

const fn r(machine: B, entre: Id, sort: Id, n: u8, temps: f64) -> Recette {
    Recette { machine, entre, sort, n, temps }
}

pub static RECETTES: &[Recette] = &[
    r(PRESSE_POMMES, items::APPLE, CIDRE, 1, 6.0),
    r(PRESSE_POMMES, GRAINES_TOURNESOL, HUILE, 1, 6.0),
    r(PRESSE_POMMES, ARACHIDES, HUILE, 1, 6.0),
    // Un seau de seve bout une demi-heure ; deux sirops par seau.
    r(EVAPORATEUR, SEAU_SEVE, SIROP_ERABLE, 2, 30.0 * MINUTE),
    r(MOULIN_MAIS, GRAINS_MAIS, SEMOULE, 2, 4.0),
    r(MOULIN_MAIS, EPI_MAIS, SEMOULE, 4, 8.0),
    r(MOULIN_MAIS, GRAINS_BLE, FARINE, 1, 4.0),
    r(MOULIN_MAIS, GERBE_BLE, FARINE, 2, 6.0),
    // Fumer : c'est long, et c'est meilleur.
    r(FUMOIR, BOEUF_CRU, POITRINE, 1, 12.0 * HEURE),
    r(FUMOIR, items::RAW_MEAT, SAUCISSE, 1, 3.0 * HEURE),
    r(FUMOIR, PORC_CRU, TRAVERS, 1, 5.0 * HEURE),
    r(FUMOIR, items::RAW_SAKE, SAUMON_FUME, 1, 4.0 * HEURE),
    r(FUMOIR, GIBIER_CRU, SAUCISSE, 2, 3.0 * HEURE),
    // Frire.
    r(FRITEUSE, items::RAW_BIRD, POULET_FRIT, 1, 14.0 * MINUTE),
    r(FRITEUSE, DINDE_CRUE, POULET_FRIT, 1, 14.0 * MINUTE),
    r(FRITEUSE, POISSON_CHAT, POISSON_FRIT, 1, 5.0 * MINUTE),
    r(FRITEUSE, ACHIGAN, POISSON_FRIT, 1, 5.0 * MINUTE),
    r(FRITEUSE, items::RAW_FISH, POISSON_FRIT, 1, 5.0 * MINUTE),
    r(FRITEUSE, PATATE_DOUCE, FRITES, 1, 8.0 * MINUTE),
    r(FRITEUSE, FARINE, BEIGNETS, 1, 4.0 * MINUTE),
    // Secher, au soleil et au vent : une semaine pour des lanieres, dix jours pour un cuir ou un petit fromage.
    r(SECHOIR, BOEUF_GRILLE, BOEUF_SECHE, 2, 5.0 * JOUR),
    r(SECHOIR, BISON_GRILLE, BISON_SECHE, 2, 5.0 * JOUR),
    r(SECHOIR, items::MILK_BUCKET, FROMAGE, 3, 10.0 * JOUR),
    r(SECHOIR, CUIR_BISON, items::LEATHER, 2, 10.0 * JOUR),
];

/// Les recettes de toutes les machines, d'Amerique et de Suisse.
fn toutes() -> impl Iterator<Item = &'static Recette> {
    RECETTES.iter().chain(crate::suisse::fromage::RECETTES).chain(crate::suisse::cuisine::RECETTES)
}

/// Une machine fait-elle cela ?
pub fn sort(id: Id) -> bool {
    toutes().any(|r| r.sort == id)
}

/// La recette de ce qu'on met dans cette machine. La machine a coudre coupe les seize etoffes en toile a repriser.
pub fn recette(machine: B, entre: Id) -> Option<Recette> {
    if machine == MACHINE_COUDRE {
        return (0..16u8).find(|c| dyes::wool(*c) as Id == entre).map(|c| r(MACHINE_COUDRE, entre, dyes::carpet(c) as Id, 3, 4.0));
    }
    toutes().find(|x| x.machine == machine && x.entre == entre).map(|x| Recette { ..*x })
}

/// Tout ce qu'une machine prend.
pub fn entrees(machine: B) -> Vec<Id> {
    if machine == MACHINE_COUDRE {
        return (0..16u8).map(|c| dyes::wool(c) as Id).collect();
    }
    toutes().filter(|x| x.machine == machine).map(|x| x.entre).collect()
}

/// Les machines qui tournent sans feu : a la main, ou au soleil.
pub fn sans_feu(machine: B) -> bool {
    matches!(machine, PRESSE_POMMES | MOULIN_MAIS | SECHOIR | MACHINE_COUDRE | DERRICK) || crate::suisse::fromage::sans_feu(machine) || crate::suisse::cuisine::sans_feu(machine)
}

/// Les machines a manivelle : quelqu'un la tourne (sa fenetre ouverte), ou un vrai courant.
pub fn a_bras(machine: B) -> bool {
    sans_feu(machine) && machine != SECHOIR
}

/// Celles qui vont a l'heure du joueur, quelle que soit l'echelle du temps : le geste de presser, de moudre, de coudre. Les autres
/// (la presse a fromage qui serre toute une nuit, la conche, le derrick) comptent en temps du monde.
pub fn a_la_main(machine: B) -> bool {
    matches!(machine, PRESSE_POMMES | MOULIN_MAIS | MACHINE_COUDRE | BROYEUR)
}

/// Ce que donne un bras a une manivelle, longtemps (W) ; et ce qu'un moteur rend de son courant.
pub const BRAS: f64 = 75.0;
pub const MOTEUR: f64 = 0.7;

/// Ce que rend le recipient qu'on y a vide.
pub fn rendu(entre: Id) -> Option<Id> {
    matches!(entre, SEAU_SEVE | items::MILK_BUCKET).then_some(items::BUCKET).or_else(|| crate::suisse::fromage::rendu(entre))
}

/// Le derrick : un petrole (dix litres) toutes les tant de secondes du monde, soit deux barils et demi par jour, un petit puits ;
/// et jusqu'ou il cherche le suintement sous lui.
pub const POMPE_TEMPS: f64 = 36.0 * MINUTE;
pub const POMPE_FOND: i32 = 12;

/// L'ecorce d'un bouleau a papier, d'un tronc qu'on ecorce.
pub fn ecorce(b: B) -> Option<Id> {
    (w::of(b).map(|x| x.1) == Some(w::BOULEAU_PAPIER)).then_some(ECORCE_BOULEAU)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// O5 : chaque machine a ses recettes, et aucune ne prend deux fois la meme chose.
    #[test]
    fn chaque_machine_a_ses_recettes() {
        for m in (BLOCS..BLOCS_END).filter(|b| machine_de(*b) && *b != DERRICK) {
            let e = entrees(m);
            assert!(!e.is_empty(), "{}", neuf(m).unwrap().mot);
            for x in &e {
                let q = recette(m, *x).unwrap();
                assert!(q.n >= 1 && q.temps > 0.0 && e.iter().filter(|y| *y == x).count() == 1);
                assert!(!items::name(q.sort).is_empty());
            }
            assert!(crate::craft::recipes().iter().any(|r| r.out == m as Id), "{} ne se fabrique pas", neuf(m).unwrap().mot);
        }
        assert!(sans_feu(DERRICK) && !sans_feu(FUMOIR) && !sans_feu(FRITEUSE));
    }
}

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

/// Le foyer d'une machine a feu : ce qu'elle chauffe, et ce qui s'en perd.
pub struct Foyer {
    /// Ce qu'il faut pour l'echauffer d'un degre (J/K) : son metal et ce qu'elle tient, l'huile d'une friteuse, cinquante litres de lait.
    pub masse: f64,
    /// Ce qu'elle perd par degre au-dessus de l'air (W/K).
    pub pertes: f64,
    /// Ce qui lui arrive de son feu, prise d'air grande ouverte (W).
    pub force: f64,
    /// Le charbon que tient son foyer (kg).
    pub plein: f64,
    /// Entre quelles chaleurs elle travaille bien ; et celle ou ce qu'elle tient brule tout de suite.
    pub bon: (f64, f64),
    pub brule: f64,
}
/// La part de la chaleur du feu qui va ou il faut : le reste part avec la fumee. Ce que donne un kilo de charbon (J).
pub const RENDEMENT: f64 = 0.35;
pub const CHARBON: f64 = 32.8e6;
/// Ce que garde un feu dont on a ferme la prise d'air : il fuit toujours un peu.
pub const COUVERT: f64 = 0.06;

pub fn foyer(machine: B) -> Option<Foyer> {
    let f = |masse, pertes, force, plein, bon, brule| Some(Foyer { masse, pertes, force, plein, bon, brule });
    match machine {
        // Dix litres d'huile. Trop chaude, elle noircit ce qu'on y jette ; vers 230 degres, elle fume.
        FRITEUSE => f(22e3, 12.0, 4500.0, 3.0, (155.0, 192.0), 215.0),
        // La seve bout : elle ne depasse pas cent quatre degres tant qu'il lui reste de l'eau.
        EVAPORATEUR => f(60e3, 25.0, 9000.0, 6.0, (99.0, 110.0), 135.0),
        FUMOIR => f(45e3, 14.0, 3200.0, 4.0, (95.0, 140.0), 175.0),
        // Deux litres d'eau dans une cucurbite de cuivre : ils fremissent, ils ne bouillent pas a gros bouillons.
        crate::blocks::YAKUEN => f(10e3, 5.0, 1400.0, 1.0, (86.0, 103.0), 125.0),
        // Cinquante litres de lait : le caille se brasse vers cinquante degres. Au-dela de soixante, les ferments meurent.
        CHAUDRON_CUIVRE => f(210e3, 30.0, 8000.0, 5.0, (44.0, 58.0), 78.0),
        TORREFACTEUR => f(12e3, 9.0, 3500.0, 2.5, (118.0, 152.0), 180.0),
        POELE => f(20e3, 10.0, 4000.0, 4.0, (165.0, 235.0), 300.0),
        _ => None,
    }
}
impl Foyer {
    /// Ce que son feu lui donne, la prise d'air ouverte de tant (W).
    pub fn watts(&self, air: f64) -> f64 {
        self.force * (COUVERT + (1.0 - COUVERT) * air.clamp(0.0, 1.0))
    }
    /// La prise d'air qui la tient a cette chaleur.
    pub fn air_pour(&self, t: f64, dehors: f64) -> f64 {
        ((self.pertes * (t - dehors) / self.force - COUVERT) / (1.0 - COUVERT)).clamp(0.0, 1.0)
    }
    /// Sa chaleur apres `dt` secondes sous ce feu.
    pub fn apres(&self, t: f64, watts: f64, dehors: f64, dt: f64) -> f64 {
        let but = dehors + watts / self.pertes;
        but + (t - but) * (-dt * self.pertes / self.masse).exp()
    }
    /// L'allure du travail a cette chaleur : un dans ses bonnes chaleurs, moins en dessous, plus au-dessus.
    pub fn allure(&self, t: f64) -> f64 {
        let (a, b) = self.bon;
        let froid = a - 0.25 * (a - 15.0);
        if t <= froid { 0.0 } else if t < a { (t - froid) / (a - froid) } else { 1.0 + ((t - b) / (self.brule - b)).max(0.0) }
    }
    /// De combien brule, par duree de travail, ce qui chauffe trop.
    pub fn exces(&self, t: f64) -> f64 {
        4.0 * ((t - self.bon.1) / (self.brule - self.bon.1)).clamp(0.0, 3.0).powi(2)
    }
}
/// Le charbon que vaut un kilo de cette matiere : du bois en donne moins de la moitie.
pub fn vaut_charbon(c: &crate::lots::Compo) -> f64 {
    c.iter().map(|(s, part)| match crate::science::substances::SUBSTANCES[*s as usize].mot { "carbone" | "pyrite" => *part as f64, "bois" => 0.46 * *part as f64, _ => 0.0 }).sum()
}
/// Ce que demande un tour de manivelle (J) : les meules pesent plus que l'aiguille.
pub fn tour(machine: B) -> f64 {
    match machine {
        PRESSE_POMMES => 60.0,
        MACHINE_COUDRE => 12.0,
        DERRICK => 90.0,
        CONCHE => 40.0,
        _ => 45.0,
    }
}
/// Ce que seche l'air, pour un beau jour ordinaire (vingt degres, soixante pour cent d'eau, trois metres de vent par seconde, au soleil).
pub fn seche(t: f64, humide: f64, vent: f64, soleil: bool, pluie: bool) -> f64 {
    if pluie {
        return 0.0;
    }
    let manque = |t: f64, h: f64| 0.611 * (17.27 * t / (t + 237.3)).exp() * (1.0 - h.clamp(0.0, 1.0));
    (manque(t, humide) / manque(20.0, 0.6) * (0.4 + 0.2 * vent.clamp(0.0, 12.0)) * if soleil { 1.0 } else { 0.7 }).clamp(0.0, 3.0)
}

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
            assert!(crate::modeles::de(m as Id).is_some(), "{} ne se fabrique pas", neuf(m).unwrap().mot);
        }
        assert!(sans_feu(DERRICK) && !sans_feu(FUMOIR) && !sans_feu(FRITEUSE));
    }

    /// Un feu bien regle tient sa chaleur ; ouvert en grand, il brule ce qu'il cuit ; ferme, il ne cuit plus.
    #[test]
    fn un_foyer_se_regle_a_sa_prise_d_air() {
        for m in (BLOCS..BLOCS_END).filter(|b| machine_de(*b) && !sans_feu(*b)) {
            let f = foyer(m).unwrap();
            let milieu = (f.bon.0 + f.bon.1) / 2.0;
            let regle = |air: f64| (0..4000).fold(15.0, |t, _| f.apres(t, f.watts(air), 15.0, 60.0));
            let t = regle(f.air_pour(milieu, 15.0));
            assert!((t - milieu).abs() < 1.0 && f.allure(t) == 1.0 && f.exces(t) == 0.0, "{} : {t}", neuf(m).unwrap().mot);
            assert!(regle(1.0) > f.brule && f.exces(f.brule) >= 4.0 && f.allure(20.0) == 0.0);
            // De quoi chauffer en moins d'une heure, prise d'air ouverte.
            assert!((0..60).fold(15.0, |t, _| f.apres(t, f.watts(1.0), 15.0, 60.0)) > f.bon.0);
        }
        assert!((seche(20.0, 0.6, 3.0, true, false) - 1.0).abs() < 1e-9 && seche(20.0, 0.6, 3.0, true, true) == 0.0);
        assert!(seche(30.0, 0.3, 5.0, true, false) > 2.0 && seche(2.0, 0.9, 1.0, false, false) < 0.1);
    }
}

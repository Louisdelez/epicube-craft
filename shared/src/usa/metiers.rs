//! Les seize metiers des villes d'Amerique (lots H5, H6 et H11) : un poste chacun, cinq niveaux, et le dollar d'argent pour
//! monnaie. Tout le reste (niveaux, reassort, demande, reputation) est celui de `trade`. Dans les offres, « koban »
//! veut dire la monnaie du metier : `trade::roll_en` paie en dollars.
//!
//! Les prix se tiennent : ce qu'un marchand vend, du Japon ou d'Amerique, ne se rachete jamais plus cher ailleurs,
//! meme taille, cuit ou assemble (voir l'essai `aucun_echange_en_boucle`).
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::items::*;
use crate::potion as po;
use crate::registre::PAYS;
use crate::trade::{d, g, tool, worn, Deal, Gen::*, Metier, ANY_BANNER, ANY_WOOL, DYES_A, DYES_E, DYES_J};
use crate::woods as w;

pub struct Fiche {
    pub nom: &'static str,
    pub poste: B,
    /// L'allure du tsukimono qu'il devient (voir `trade::look`).
    pub allure: u8,
    /// Ce qu'il offre au heros du village.
    pub cadeaux: &'static [Id],
    /// Son tablier ou son gilet, et le ruban de son chapeau.
    pub tenue: [[u8; 3]; 2],
    pub offres: fn(u8) -> Vec<Deal>,
}

const fn m(nom: &'static str, poste: B, allure: u8, cadeaux: &'static [Id], tenue: [[u8; 3]; 2], offres: fn(u8) -> Vec<Deal>) -> Fiche {
    Fiche { nom, poste, allure, cadeaux, tenue, offres }
}

/// On ajoute a la fin : le rang fait le numero (`PAYS` + rang).
pub static METIERS: &[Fiche] = &[
    m("Fermier", POSTE_FERMIER, 0, &[PAIN, PAIN_MAIS, EPI_MAIS], [[64, 92, 140], [200, 60, 50]], fermier),
    m("Forgeron", POSTE_FORGERON, 2, &[IRON_INGOT, COAL], [[62, 48, 40], [40, 40, 44]], forgeron),
    m("Marchand", POSTE_MARCHAND, 3, &[SEL, TORCH as Id], [[240, 236, 226], [120, 30, 40]], marchand),
    m("Menuisier", POSTE_MENUISIER, 0, &[STICK, RONDINS as Id], [[170, 122, 72], [110, 78, 46]], menuisier),
    m("Éleveur", POSTE_ELEVEUR, 0, &[LEATHER, BOEUF_GRILLE], [[134, 84, 48], [84, 50, 30]], eleveur),
    m("Meunier", POSTE_MEUNIER, 0, &[PAIN, GRAINS_BLE], [[236, 230, 214], [200, 190, 160]], meunier),
    m("Tisserand", POSTE_TISSERAND, 0, &[STRING, COTON_FIL], [[150, 60, 110], [236, 200, 210]], tisserand),
    m("Trappeur", POSTE_TRAPPEUR, 1, &[CUIR_BISON, ARROW], [[112, 80, 50], [150, 110, 70]], trappeur),
    m("Orpailleur", POSTE_ORPAILLEUR, 2, &[GOLD_NUGGET], [[150, 60, 44], [214, 176, 70]], orpailleur),
    m("Docteur", POSTE_DOCTEUR, 3, &[ECHINACEE as Id, SEL], [[40, 42, 52], [20, 20, 24]], docteur),
    m("Instituteur", POSTE_INSTITUTRICE, 3, &[BOOK, WASHI], [[70, 90, 70], [40, 60, 44]], instituteur),
    m("Télégraphiste", POSTE_TELEGRAPHISTE, 3, &[VOLT_DUST, WASHI], [[36, 56, 92], [214, 176, 70]], telegraphiste),
    m("Cuisinier", POSTE_CUISINIER, 0, &[BOEUF_GRILLE, PAIN, PORC_GRILLE], [[244, 244, 240], [190, 50, 50]], cuisinier),
    // Ceux des ports, des cabarets et du rail (H6, H11).
    m("Pêcheur", CASIER_HOMARDS, 0, &[HOMARD_CUIT, PALOURDES, POISSON_CHAT_GRILLE], [[226, 190, 60], [36, 56, 92]], pecheur),
    m("Musicien", PIANO, 4, &[NOTE as Id, BEIGNETS], [[96, 36, 72], [214, 176, 70]], musicien),
    m("Cheminot", SIGNAL, 2, &[RAIL as Id, COAL], [[52, 74, 116], [40, 40, 44]], cheminot),
];

/// Ceux de la ville de la prairie : les treize premiers.
pub const PRAIRIE: usize = 13;

pub fn fiche(p: Metier) -> Option<&'static Fiche> {
    METIERS.get(p.checked_sub(PAYS)? as usize)
}

pub fn tous() -> impl Iterator<Item = Metier> {
    (0..METIERS.len() as u32).map(|k| PAYS + k)
}

pub fn du_poste(b: B) -> Option<Metier> {
    tous().zip(METIERS).find(|(_, f)| f.poste == b).map(|(p, _)| p)
}

fn fermier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(EPI_MAIS, 22), 16, 2), d(Buy(HARICOTS, 26), 16, 2), d(Buy(GERBE_BLE, 20), 16, 2), d(Buy(TOPINAMBOUR_TUBERCULE, 24), 16, 2), d(Sell(1, PAIN, 6), 16, 1)],
        2 => vec![d(Buy(COURGE_FRUIT, 10), 12, 10), d(Sell(1, GRAINS_MAIS, 12), 12, 5), d(Sell(1, PAIN_MAIS, 5), 16, 5)],
        3 => vec![d(Sell(1, GRAINES_COTON, 6), 12, 10), d(Buy(BOTTE_BLE as Id, 3), 12, 20)],
        4 => vec![d(Buy(GRAINES_TOURNESOL, 32), 12, 30), d(Sell(1, COURGE_ROTIE, 6), 12, 15), d(Sell(2, SOUPE_TROIS_SOEURS, 1), 12, 15)],
        _ => vec![d(Sell(3, PEMMICAN, 4), 12, 30), d(Sell(3, GOLDEN_DAIKON, 3), 12, 30)],
    }
}

fn forgeron(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(COAL, 15), 16, 2), g(Sell(1, tool(SHOVEL, 1), 1), 12, 1), g(Sell(1, tool(PICK, 1), 1), 12, 1), g(Sell(4, BATEE, 1), 12, 1)],
        2 => vec![d(Buy(IRON_INGOT, 4), 12, 10), g(Sell(3, COUTEAU, 1), 12, 5), d(Sell(1, RAIL as Id, 6), 12, 5)],
        3 => vec![d(Buy(BORAX, 14), 12, 20), g(Sell(7, HACHE_BUCHERON, 1), 6, 10), d(Sell(1, ishi::block(TOLE_ONDULEE) as Id, 6), 12, 10)],
        4 => vec![d(Buy(DIAMOND, 1), 12, 30), g(Enchanted(3, tool(PICK, 2)), 3, 15), g(Enchanted(12, tool(AXE, 3)), 3, 15)],
        _ => vec![g(Enchanted(13, tool(PICK, 3)), 3, 30), g(Enchanted(5, tool(SHOVEL, 3)), 3, 30)],
    }
}

/// Le marchand tient le change : un koban pour un dollar, dans les deux sens, au meme prix pour tout le monde.
fn marchand(n: u8) -> Vec<Deal> {
    let change = |gen| Deal { gen, uses: 64, xp: 1, mult: 0.0 };
    match n {
        1 => vec![change(Pay(KOBAN, 1, 1)), change(Sell(1, KOBAN, 1))],
        2 => vec![d(Sell(1, SEL, 8), 12, 5), d(Buy(COTON_FIL, 20), 16, 10), d(Sell(1, LANTERN as Id, 1), 12, 5), d(Sell(1, BILLET, 2), 16, 5)],
        3 => vec![d(Sell(4, HOIBAN, 1), 12, 10), d(Buy(TURQUOISE, 6), 12, 20)],
        4 => vec![d(Sell(5, WADOKEI, 1), 12, 15), d(Buy(CUIR_BISON, 5), 12, 30), d(Sell(2, PETROLE, 5), 12, 15)],
        _ => vec![g(Sell(6, SADDLE, 1), 6, 30), d(Sell(20, NAFUDA, 1), 6, 30)],
    }
}

fn menuisier(n: u8) -> Vec<Deal> {
    let clin = |c: usize| d(Sell(1, ishi::block(CLIN + c) as Id, 8), 16, 10);
    match n {
        1 => vec![d(Buy(STICK, 32), 16, 2), d(Sell(1, w::planks(w::HICKORY) as Id, 8), 16, 1), d(Sell(1, ishi::block(BARDEAUX) as Id, 8), 16, 1)],
        2 => vec![d(Buy(w::log(w::CHENE_BLANC) as Id, 16), 16, 10), d(Buy(w::log(w::PONDEROSA) as Id, 16), 16, 10), d(Sell(1, RONDINS as Id, 6), 16, 5)],
        3 => vec![clin(0), clin(14), clin(11)],
        4 => vec![d(Sell(2, w::sapling(w::ERABLE) as Id, 1), 12, 15), d(Sell(2, w::sapling(w::CORNOUILLER) as Id, 1), 12, 15), d(Sell(3, w::sapling(w::SEQUOIA) as Id, 1), 12, 15)],
        _ => vec![d(Sell(4, LIT as Id, 1), 12, 30), g(Sell(12, CLOCHE as Id, 1), 6, 30)],
    }
}

fn eleveur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(LEATHER, 6), 16, 2), d(Sell(1, BOEUF_CRU, 3), 16, 1), d(Sell(2, SHEARS, 1), 12, 1)],
        2 => vec![d(Buy(PORC_CRU, 8), 16, 10), g(Sell(3, LASSO, 1), 12, 5)],
        3 => vec![d(Buy(FEATHER, 24), 16, 20), d(Sell(1, BOTTE_BLE as Id, 1), 12, 10)],
        4 => vec![d(Buy(CUIR_BISON, 5), 12, 30), g(Dyed(6, BAJO_LEATHER), 12, 15)],
        _ => vec![g(Sell(6, SADDLE, 1), 12, 30), d(Sell(20, NAFUDA, 1), 6, 30)],
    }
}

fn meunier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(GRAINS_BLE, 30), 16, 2), d(Buy(EPI_MAIS, 20), 16, 2), d(Sell(1, PAIN, 6), 16, 1)],
        2 => vec![d(Buy(GERBE_BLE, 18), 16, 10), d(Sell(1, PAIN_MAIS, 6), 16, 5)],
        3 => vec![d(Buy(GRAINS_MAIS, 40), 16, 20), d(Sell(1, MAIS_GRILLE, 6), 12, 10)],
        4 => vec![d(Buy(SEL, 16), 12, 30), d(Sell(2, SOUPE_TROIS_SOEURS, 1), 12, 15)],
        _ => vec![d(Buy(BOTTE_BLE as Id, 2), 12, 30), d(Sell(1, PAIN, 8), 12, 30)],
    }
}

fn tisserand(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(COTON_FIL, 18), 16, 2), d(Sell(1, STRING, 4), 16, 1), d(SellOne(1, ANY_WOOL, 1), 16, 1)],
        2 => vec![d(BuyOne(DYES_A, 12), 16, 10), d(Sell(1, GRAINES_COTON, 4), 12, 5), d(BuyOne(DYES_E, 12), 16, 10)],
        3 => vec![d(Sell(4, LIT as Id, 1), 12, 10), d(SellOne(3, ANY_BANNER, 1), 12, 10)],
        4 => vec![d(BuyOne(DYES_J, 12), 12, 30), d(Sell(2, BALLE_COTON as Id, 1), 12, 15)],
        _ => vec![g(Dyed(5, worn(HEAD, 0)), 12, 30), g(Dyed(7, worn(BODY, 0)), 12, 30)],
    }
}

fn trappeur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(CUIR_BISON, 6), 16, 2), d(Buy(USAGI_HIDE, 9), 16, 2), d(Sell(1, ARROW, 16), 12, 1)],
        2 => vec![d(Buy(DINDE_CRUE, 8), 16, 10), g(Sell(5, TOMAHAWK, 1), 12, 5)],
        3 => vec![d(Buy(FEATHER, 24), 16, 20), g(Sell(4, HARPON, 1), 12, 10)],
        4 => vec![d(Buy(BISON_CRU, 8), 12, 30), d(Enchanted(2, YUMI), 3, 15)],
        _ => vec![d(Sell(2, CUIR_BISON, 1), 12, 30), g(Dyed(4, worn(FEET, 0)), 12, 30)],
    }
}

fn orpailleur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(GOLD_NUGGET, 27), 16, 2), d(Buy(BORAX, 16), 16, 2), g(Sell(4, BATEE, 1), 12, 1)],
        2 => vec![d(Buy(COPPER_INGOT, 12), 16, 10), d(Sell(1, BORAX, 4), 12, 5)],
        3 => vec![d(Buy(GOLD_INGOT, 3), 12, 20), d(Sell(1, TURQUOISE, 1), 12, 10)],
        4 => vec![d(Buy(DIAMOND, 1), 12, 30), d(Sell(2, PETROLE, 5), 12, 15)],
        _ => vec![d(Sell(8, BLOC_TURQUOISE as Id, 1), 12, 30), d(Sell(5, GOLD_INGOT, 4), 12, 30)],
    }
}

fn docteur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(ECHINACEE as Id, 14), 16, 2), d(Brew(3, po::HEALING), 12, 1), d(Sell(1, SEL, 8), 12, 1)],
        2 => vec![d(Buy(TOKKURI, 9), 12, 10), d(Brew(4, po::REGENERATION), 12, 5)],
        3 => vec![d(Buy(BAIES_CANNEBERGE, 20), 12, 20), d(Brew(4, po::FIRE_RESISTANCE), 12, 10)],
        4 => vec![d(Buy(BORAX, 12), 12, 30), d(Brew(5, po::STRONG_HEALING), 12, 15)],
        _ => vec![d(Sell(3, XP_BOTTLE, 1), 12, 30), d(Brew(6, po::LONG_REGENERATION), 12, 30)],
    }
}

fn instituteur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(WASHI, 24), 16, 2), g(Book, 12, 1), d(Sell(1, GLASS as Id, 4), 12, 1)],
        2 => vec![d(Buy(BOOK, 4), 12, 10), g(Book, 12, 5), d(Sell(1, LANTERN as Id, 1), 12, 5)],
        3 => vec![d(Buy(INK_SAC, 5), 12, 20), g(Book, 12, 10)],
        4 => vec![d(Buy(WRITABLE_BOOK, 2), 12, 30), g(Book, 12, 15), d(Sell(9, BOOKSHELF as Id, 1), 12, 15)],
        _ => vec![g(Sell(12, CLOCHE as Id, 1), 6, 30), g(Book, 12, 30)],
    }
}

fn telegraphiste(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(WASHI, 24), 16, 2), d(Buy(COPPER_INGOT, 12), 16, 2), d(Sell(1, VOLT_DUST, 2), 12, 1)],
        2 => vec![d(Sell(7, EZU_SHIRO, 1), 12, 5), d(Sell(1, REPEATER as Id, 1), 12, 5)],
        3 => vec![d(Sell(4, HOIBAN, 1), 12, 10), d(Buy(GLASS as Id, 14), 16, 20)],
        4 => vec![d(Sell(2, COMPARATOR as Id, 1), 12, 15), d(Buy(VOLT_DUST, 24), 12, 30)],
        _ => vec![d(Sell(5, WADOKEI, 1), 12, 30), d(Sell(3, POWERED_RAIL as Id, 4), 12, 30)],
    }
}

fn cuisinier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(BOEUF_CRU, 8), 16, 2), d(Buy(PORC_CRU, 8), 16, 2), d(Buy(HARICOTS, 24), 16, 2), d(Sell(1, BOEUF_GRILLE, 4), 16, 1)],
        2 => vec![d(Buy(COAL, 15), 16, 10), d(Sell(1, PORC_GRILLE, 5), 16, 5)],
        3 => vec![d(Buy(DINDE_CRUE, 8), 16, 20), d(Buy(BISON_CRU, 8), 16, 20), d(Sell(1, DINDE_ROTIE, 5), 12, 10)],
        4 => vec![d(Buy(SEL, 14), 12, 30), d(Sell(2, SOUPE_TROIS_SOEURS, 1), 12, 15)],
        _ => vec![d(Buy(BAIES_CANNEBERGE, 16), 12, 30), d(Sell(3, PEMMICAN, 5), 12, 30)],
    }
}

fn pecheur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(STRING, 22), 16, 2), d(Buy(COAL, 15), 16, 2), d(Sell(1, PALOURDES, 6), 16, 1)],
        2 => vec![d(Buy(POISSON_CHAT, 13), 16, 10), d(Buy(ACHIGAN, 13), 16, 10), d(Sell(1, HOMARD_CUIT, 3), 16, 5)],
        3 => vec![d(Buy(HOMARD_CRU, 9), 12, 20), g(Enchanted(3, FISHING_ROD), 3, 10), d(Sell(2, CASIER_HOMARDS as Id, 1), 12, 10)],
        4 => vec![d(Buy(CRABE_CRU, 10), 12, 30), d(Sell(2, CHAUDREE, 1), 12, 15)],
        _ => vec![g(Sell(6, HARPON, 1), 6, 30), d(Sell(3, HOMARD_BEURRE, 2), 12, 30)],
    }
}

fn musicien(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(STRING, 22), 16, 2), d(Buy(w::planks(w::ERABLE) as Id, 48), 16, 2), d(Sell(1, NOTE as Id, 2), 12, 1)],
        2 => vec![d(Buy(LEATHER, 7), 12, 10), d(Sell(1, COLLIER_PERLES, 6), 16, 5)],
        3 => vec![d(Sell(6, BANJO, 1), 12, 10), d(Buy(GOLD_NUGGET, 28), 12, 20)],
        4 => vec![d(Sell(1, BEIGNETS, 4), 16, 15), d(Sell(3, TABOURET as Id, 2), 12, 15)],
        _ => vec![d(Sell(12, PIANO as Id, 1), 6, 30), d(Sell(20, NAFUDA, 1), 6, 30)],
    }
}

fn cheminot(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(COAL, 15), 16, 2), d(Sell(1, RAIL as Id, 6), 16, 1), d(Sell(1, BILLET, 2), 16, 1)],
        2 => vec![d(Buy(IRON_INGOT, 4), 12, 10), d(Sell(2, CART, 1), 12, 5)],
        3 => vec![d(Sell(3, POWERED_RAIL as Id, 4), 12, 10), d(Buy(w::log(w::CHENE_BLANC) as Id, 16), 16, 20)],
        4 => vec![d(Sell(3, SIGNAL as Id, 1), 12, 15), d(Sell(1, LANTERN as Id, 1), 12, 15)],
        _ => vec![d(Sell(4, CHEST_CART, 1), 6, 30), d(Sell(5, WADOKEI, 1), 12, 30)],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::trade::{self as t, new_offers_of, Offer};
    use std::collections::HashMap;

    /// H5, H6, H11 : seize metiers, un poste chacun, cinq niveaux qui ont toujours deux offres, payees en dollars.
    #[test]
    fn seize_metiers_de_cinq_niveaux() {
        assert_eq!(tous().count(), 16);
        for p in tous() {
            let f = fiche(p).unwrap();
            assert_eq!((t::job_site(p), t::profession_of_site(f.poste), t::profession_name(p)), (Some(f.poste), Some(p), f.nom));
            assert!(t::commerce(p) && t::look(p) < 5 && !f.cadeaux.is_empty());
            for n in 1..=5 {
                for graine in 0..60u64 {
                    let o = new_offers_of(p, n, graine * 7919, 0);
                    assert_eq!(o.len(), 2, "{} {n}", f.nom);
                    for x in o {
                        assert!(x.cost.id == DOLLAR || x.out.id == DOLLAR, "{x:?}");
                        assert!(x.cost.n >= 1 && x.out.n >= 1 && x.max_uses >= 1);
                    }
                }
            }
        }
        // Le change, des le premier niveau, un pour un, quoi qu'en disent la demande et la reputation.
        let o = new_offers_of(t::profession_of_site(POSTE_MARCHAND).unwrap(), 1, 5, 0);
        let vu: Vec<_> = o.iter().map(|x| (x.cost.id, x.out.id)).collect();
        assert!(vu.contains(&(KOBAN, DOLLAR)) && vu.contains(&(DOLLAR, KOBAN)));
        for mut x in o {
            x.demand = 500;
            assert_eq!((x.price(0, 0), x.price(-100, 0), x.price(100, 0), x.out.n), (1, 1, 1, 1));
        }
    }

    /// Toutes les offres d'un pays, a leur meilleur prix.
    fn offres(metiers: impl Iterator<Item = Metier>) -> Vec<Offer> {
        let mut v = Vec::new();
        for p in metiers {
            for n in 1..=5 {
                for x in t::deals(p, n) {
                    v.extend((0..80u64).map(|g| t::roll_en(&x, g * 104_729, t::monnaie(p))));
                }
            }
        }
        v
    }

    /// Le cout le plus bas de chaque chose, achetee, taillee ou cuite ; puis ce que gagne la meilleure revente.
    fn gains(offres: &[Offer]) -> HashMap<Id, f64> {
        let argent = |id: Id| id == KOBAN || id == DOLLAR;
        let mut cout: HashMap<Id, f64> = HashMap::from([(KOBAN, 1.0), (DOLLAR, 1.0)]);
        loop {
            let mut change = false;
            let mut mettre = |c: &mut HashMap<Id, f64>, id: Id, v: f64| {
                if !argent(id) && c.get(&id).is_none_or(|x| v < x - 1e-9) {
                    c.insert(id, v);
                    change = true;
                }
            };
            for o in offres {
                let prix = cout.get(&o.cost.id).map(|x| x * o.cost.n as f64).zip(o.cost2.map_or(Some(0.0), |c| cout.get(&c.id).map(|x| x * c.n as f64)));
                if let Some((a, b)) = prix {
                    mettre(&mut cout, o.out.id, (a + b) / o.out.n as f64);
                }
            }
            for r in crate::craft::recipes() {
                let total: Option<f64> = r.cells.iter().filter(|c| **c != 0).map(|c| crate::craft::members(*c).iter().chain([c]).filter_map(|m| cout.get(m)).copied().reduce(f64::min)).sum();
                if let Some(total) = total {
                    mettre(&mut cout, r.out, total / r.n as f64);
                }
            }
            for (id, v) in cout.clone() {
                if let Some(x) = crate::craft::smelt(id) {
                    mettre(&mut cout, x, v);
                }
            }
            if !change {
                break;
            }
        }
        let mut g: HashMap<Id, f64> = HashMap::new();
        for o in offres.iter().filter(|o| argent(o.out.id) && !argent(o.cost.id)) {
            if let Some(c) = cout.get(&o.cost.id) {
                let gain = o.out.n as f64 - c * o.cost.n as f64;
                if gain > 1e-9 {
                    let x = g.entry(o.cost.id).or_default();
                    *x = x.max(gain);
                }
            }
        }
        g
    }

    /// H5 : acheter, tailler, cuire, changer et revendre ne rapporte jamais : ni en Amerique, ni d'une rive a l'autre
    /// (on compare au Japon seul, dont les prix sont ceux de Minecraft).
    #[test]
    fn aucun_echange_en_boucle() {
        let (japon, usa) = (offres(t::ARMORER..=t::WEAPONSMITH), offres(tous()));
        let deja = gains(&japon);
        assert!(gains(&usa).is_empty(), "{:?}", gains(&usa).iter().map(|(k, v)| (crate::items::name(*k), v)).collect::<Vec<_>>());
        let ensemble: Vec<Offer> = japon.into_iter().chain(usa).collect();
        let neufs: Vec<_> = gains(&ensemble).into_iter().filter(|(k, v)| deja.get(k).is_none_or(|d| *v > d + 1e-9)).map(|(k, v)| (crate::items::name(k), v)).collect();
        assert!(neufs.is_empty(), "{neufs:?}");
        // Et l'essai voit bien une boucle : du pain moitie moins cher que ce qu'un autre en donnerait.
        let mut faux = ensemble;
        faux.push(t::roll_en(&d(Buy(PAIN, 3), 12, 1), 1, DOLLAR));
        assert!(gains(&faux).contains_key(&PAIN));
    }
}

//! Les metiers de la Suisse (lot G2) : un poste chacun, cinq niveaux, payes en francs d'argent. Tout le reste (niveaux,
//! reassort, demande, reputation) est celui de `trade`. Dans les offres, « koban » veut dire la monnaie du metier :
//! `trade::roll_en` paie en francs. Un franc vaut un koban et un dollar ; le marchand de change est le postier.
//!
//! Les prix se tiennent : ce que vend un habitant ne se rachete jamais plus cher ailleurs (voir l'essai
//! `metiers::tests::aucun_echange_en_boucle_si_nombreux_que_soient_les_pays`). Les habitants rachetent surtout ce que
//! le pays tire de sa terre, et en grand nombre pour un franc.
use crate::apport::*;
use crate::blocks::*;
use crate::items::*;
use crate::metiers::{change, Fiche};
use crate::trade::{d, g, tool, Deal, Gen::*};
use crate::woods as w;

const fn m(nom: &'static str, poste: B, allure: u8, cadeaux: &'static [Id], tenue: [[u8; 3]; 2], offres: fn(u8) -> Vec<Deal>) -> Fiche {
    Fiche { nom, poste, allure, cadeaux, tenue, offres }
}

/// Le premier numero des metiers suisses : apres ceux des USA, avec de la place.
pub const PREMIER: u32 = crate::registre::PAYS + 64;

/// On ajoute a la fin : le rang fait le numero (`PREMIER` + rang).
pub static METIERS: &[Fiche] = &[
    m("Vacher", BANC_TRAITE, 0, &[MILK_BUCKET, BREAD], [[40, 60, 110], [236, 232, 220]], vacher),
    m("Vigneron", PRESSOIR_VIN, 0, &[PAIN_SEIGLE], [[120, 40, 60], [90, 120, 60]], vigneron),
    m("Guide de montagne", BUREAU_GUIDES, 1, &[CARTE_COLS, BREAD], [[150, 40, 40], [60, 60, 64]], guide),
    m("Cristallier", ETAU_CRISTAUX, 2, &[CRISTAL_ROCHE], [[110, 100, 90], [200, 220, 230]], cristallier),
    m("Chocolatier", CONCHE, 3, &[BISCOME], [[100, 60, 36], [240, 230, 210]], chocolatier),
    m("Boulanger", FOUR_PAIN, 0, &[PAIN_SEIGLE, TRESSE], [[244, 240, 232], [200, 160, 100]], boulanger),
    m("Sculpteur sur bois", ETABLI_GOUGES, 0, &[STICK, MASQUE_FETE], [[150, 110, 70], [90, 60, 40]], sculpteur),
    m("Brodeuse", METIER_BRODER, 3, &[DENTELLE, STRING], [[236, 236, 240], [200, 40, 50]], brodeuse),
    m("Forestier", CHEVALET, 1, &[STICK, APPLE], [[60, 90, 50], [110, 80, 50]], forestier),
    m("Postier", POSTE_GUICHET, 3, &[COLIS, WASHI], [[220, 180, 40], [30, 30, 34]], postier),
    m("Hôtelier", RECEPTION, 3, &[TRESSE, BREAD], [[30, 40, 70], [214, 176, 70]], hotelier),
    m("Fromager", CHAUDRON_CUIVRE, 0, &[PATE_MOLLE_JEUNE, BREAD], [[236, 232, 220], [60, 90, 140]], fromager),
    m("Horloger", ETABLI_HORLOGER, 2, &[RESSORT, ROUAGE], [[40, 44, 52], [190, 140, 42]], horloger),
];

/// L'horloger vend ses pieces, puis ses montres ; il n'achete rien qu'on puisse revendre ailleurs.
fn horloger(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Sell(2, RESSORT, 2), 12, 1), d(Sell(2, ROUAGE, 2), 12, 1)],
        2 => vec![d(Sell(3, CADRAN, 1), 12, 5), d(Sell(3, ECHAPPEMENT, 1), 12, 5)],
        3 => vec![d(Sell(10, MONTRE_POCHE, 1), 6, 10)],
        4 => vec![d(Sell(14, MONTRE_LUNE, 1), 6, 15), d(Sell(8, MOUVEMENT, 1), 6, 15)],
        _ => vec![d(Sell(20, MONTRE_REPETITION, 1), 3, 30)],
    }
}

/// Le fromager rachete le lait des trois etages et vend ses meules a tous les ages.
fn fromager(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(LAIT_PLAINE, 1), 16, 2), d(Sell(2, PATE_MOLLE_JEUNE, 1), 12, 1)],
        2 => vec![d(Buy(LAIT_MONTAGNE, 1), 16, 10), d(Sell(4, RACLER_MI_VIEUX, 1), 12, 5)],
        3 => vec![d(Buy(LAIT_ALPAGE, 1), 12, 20), d(Sell(3, PRESURE, 2), 12, 10)],
        4 => vec![d(Sell(6, ALPAGE_MI_VIEILLE, 1), 12, 15), d(Sell(3, ETAGERE_CAVE as Id, 1), 12, 15)],
        _ => vec![d(Sell(10, ALPAGE_VIEILLE, 1), 6, 30)],
    }
}

fn vacher(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(GRAINS_ORGE, 24), 16, 2), d(Sell(3, MILK_BUCKET, 1), 12, 1)],
        2 => vec![d(Buy(LEATHER, 9), 12, 10), d(Sell(3, CLOCHE as Id, 1), 12, 5), d(Sell(2, SONNAILLE, 1), 12, 5)],
        3 => vec![d(Sell(6, SADDLE, 1), 6, 10), d(Buy(GERBE_BLE, 24), 16, 20), d(Sell(3, FAUX, 1), 6, 10)],
        4 => vec![d(Sell(2, ABREUVOIR as Id, 1), 12, 15), d(Buy(FOIN, 24), 16, 15)],
        _ => vec![d(Sell(8, CLOCHE as Id, 2), 6, 30)],
    }
}

fn vigneron(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(w::log(w::CERISIER) as Id, 16), 16, 2), d(Sell(1, w::sapling(w::CERISIER) as Id, 1), 12, 1), d(Sell(1, SARMENT, 2), 12, 1)],
        2 => vec![d(Sell(2, w::sapling(w::NOYER) as Id, 1), 12, 5), d(Buy(BONE, 20), 12, 10)],
        3 => vec![d(Sell(3, PRESSE_POMMES as Id, 1), 6, 10), d(Sell(2, w::sapling(w::ABRICOTIER) as Id, 1), 12, 10), d(Sell(4, BULBE_SAFRAN, 1), 12, 10)],
        4 => vec![d(Sell(2, w::sapling(w::CHATAIGNIER) as Id, 1), 12, 15), d(Sell(1, JUS_RAISIN, 1), 12, 15)],
        _ => vec![d(Sell(6, TARU as Id, 1), 6, 30)],
    }
}

fn guide(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Sell(2, CARTE_COLS, 1), 12, 1), d(Buy(STRING, 20), 16, 2)],
        2 => vec![d(Sell(2, TSUNA, 2), 12, 5), d(Buy(LEATHER, 9), 12, 10), d(Sell(2, GRAINES_GENTIANE, 2), 12, 5)],
        3 => vec![g(Sell(4, tool(PICK, 2), 1), 6, 10)],
        4 => vec![d(Sell(4, HOIBAN, 1), 6, 15)],
        _ => vec![g(Enchanted(10, tool(PICK, 3)), 3, 30)],
    }
}

fn cristallier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(CRISTAL_ROCHE, 8), 16, 2), d(Sell(2, LENTILLE, 1), 12, 1)],
        2 => vec![d(Buy(QUARTZ_FUME, 5), 12, 10), d(Sell(4, BLOC_CRISTAL as Id, 1), 12, 5)],
        3 => vec![d(Buy(FLUORITE, 5), 12, 20), g(Sell(3, tool(PICK, 2), 1), 6, 10)],
        4 => vec![d(Sell(6, LENTILLE, 2), 12, 15)],
        _ => vec![d(Sell(12, BLOC_CRISTAL as Id, 2), 6, 30)],
    }
}

/// Le chocolatier : son chocolat attend la cuisine (M11) ; il vend ses biscomes et achete le sucre et le lait.
fn chocolatier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(MILK_BUCKET, 1), 16, 2), d(Sell(1, BISCOME, 2), 16, 1)],
        2 => vec![d(Buy(KAKAO_MAME, 6), 12, 10), d(Sell(2, BISCOME, 3), 12, 5)],
        3 => vec![d(Sell(5, KAKAO_MAME, 1), 6, 10)],
        4 => vec![d(Sell(3, TRESSE, 2), 12, 15)],
        _ => vec![d(Sell(9, KAKAO_MAME, 2), 6, 30)],
    }
}

fn boulanger(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(GRAINS_SEIGLE, 24), 16, 2), d(Sell(1, PAIN_SEIGLE, 1), 16, 1), d(Sell(1, GRAINS_SEIGLE, 6), 12, 1)],
        2 => vec![d(Sell(1, TRESSE, 1), 12, 5), d(Buy(EGG, 20), 12, 10), d(Sell(1, GRAINS_EPEAUTRE, 6), 12, 5)],
        3 => vec![d(Sell(1, BISCOME, 2), 12, 10), d(Sell(1, GRAINS_ORGE, 6), 12, 10), d(Sell(2, HACHIMITSU, 1), 12, 10)],
        // Le mais passe le col deja moulu : la polenta se cuit donc sans aller en Amerique.
        4 => vec![d(Sell(2, TRESSE, 2), 12, 15), d(Sell(1, SEMOULE, 3), 12, 15)],
        _ => vec![d(Sell(3, PAIN_SEIGLE, 2), 12, 30)],
    }
}

fn sculpteur(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(w::log(w::EPICEA) as Id, 16), 16, 2), d(Sell(1, TABOURET as Id, 1), 12, 1)],
        2 => vec![d(Sell(2, CHAISE as Id, 1), 12, 5), d(Buy(w::log(w::AROLE) as Id, 8), 12, 10)],
        3 => vec![d(Sell(4, MASQUE_FETE, 1), 6, 10)],
        4 => vec![d(Sell(5, HORLOGE_HAUTE as Id, 1), 6, 15)],
        _ => vec![d(Sell(10, MASQUE_FETE, 2), 6, 30)],
    }
}

fn brodeuse(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Buy(STRING, 20), 16, 2), d(Sell(2, DENTELLE, 1), 12, 1), d(Sell(1, GRAINES_LIN, 4), 12, 1)],
        2 => vec![d(Buy(WOOL as Id, 20), 12, 10), d(Sell(3, DENTELLE, 2), 12, 5)],
        3 => vec![d(Sell(3, LIT as Id, 1), 6, 10)],
        4 => vec![d(Sell(5, DENTELLE, 3), 12, 15)],
        _ => vec![d(Sell(8, DENTELLE, 4), 6, 30)],
    }
}

fn forestier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Sell(1, w::sapling(w::EPICEA) as Id, 1), 12, 1), d(Sell(1, w::sapling(w::SAPIN_BLANC) as Id, 1), 12, 1), d(Buy(w::log(w::SAPIN_BLANC) as Id, 16), 16, 2)],
        2 => vec![d(Sell(1, w::sapling(w::MELEZE) as Id, 1), 12, 5), d(Sell(1, w::sapling(w::HETRE) as Id, 1), 12, 5)],
        3 => vec![d(Sell(3, w::sapling(w::AROLE) as Id, 1), 12, 10), g(Sell(2, tool(AXE, 1), 1), 6, 10)],
        4 => vec![d(Sell(1, w::sapling(w::FRENE) as Id, 1), 12, 15), d(Sell(1, w::sapling(w::TILLEUL) as Id, 1), 12, 15)],
        _ => vec![g(Enchanted(8, tool(AXE, 3)), 3, 30), d(Sell(1, w::sapling(w::SYCOMORE) as Id, 1), 12, 30)],
    }
}

/// Le postier tient le change : un franc pour un koban, dans les deux sens, au meme prix pour tout le monde.
fn postier(n: u8) -> Vec<Deal> {
    match n {
        // Le billet de la cremaillere s'achete au guichet, comme celui du bateau et de la diligence.
        1 => { let mut v = change(KOBAN).to_vec(); v.extend([d(Sell(1, BILLET_MONTAGNE, 2), 16, 1), d(Sell(1, BILLET, 2), 16, 1)]); v }
        2 => change(DOLLAR).to_vec(),
        3 => vec![d(Sell(2, COLIS, 1), 12, 10), d(Buy(WASHI, 24), 12, 10)],
        4 => vec![d(Sell(1, BOOK, 1), 12, 15)],
        _ => vec![d(Sell(3, CARTE_COLS, 1), 6, 30)],
    }
}

fn hotelier(n: u8) -> Vec<Deal> {
    match n {
        1 => vec![d(Sell(1, BREAD, 2), 16, 1), d(Buy(APPLE, 16), 16, 2), d(Sell(1, POMME_DE_TERRE, 4), 12, 1)],
        2 => vec![d(Sell(2, LIT as Id, 1), 6, 5), d(Sell(1, TRESSE, 1), 12, 5)],
        3 => vec![d(Sell(3, LAMPE_PETROLE as Id, 1), 12, 10), d(Sell(1, GRAINES_CHOU, 4), 12, 10), d(Sell(1, GRAINES_POIREAU, 4), 12, 10)],
        4 => vec![d(Sell(4, BILLET, 1), 12, 15), d(Sell(1, OIGNON, 4), 12, 15), d(Sell(1, GRAINES_BETTERAVE, 4), 12, 15)],
        // Le riz, lui, n'arrive que cuisine.
        _ => vec![d(Sell(6, HORLOGE_HAUTE as Id, 1), 6, 30), d(Sell(2, RISOTTO_SAFRAN, 1), 12, 30)],
    }
}

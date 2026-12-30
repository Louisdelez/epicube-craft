//! Ce que chaque mets du jeu est pour un corps (fiche S8) : son poids, et de quoi il est fait. Les valeurs de chaque aliment (eau,
//! proteines, graisses, sucres, vitamines) sont dans `science::vivant::aliment` ; ici, seulement les recettes et les portions.
use crate::apport as ap;
use crate::items::{self as it, Id};
use ::science::vivant::aliment::{self as al, Aliment};
use ::science::vivant::conserve::Denree;
use std::collections::HashMap;
use std::sync::{OnceLock, RwLock};

/// Comme on le mange : cru ou tel quel, cuit, ou seche.
const CRU: u8 = 0;
const CUIT: u8 = 1;
const SEC: u8 = 2;

type Mets<K> = (K, u16, u8, &'static [(Aliment, f64)]);

/// Les mets des pays, par leur mot : la portion (g), la cuisson, et les parts.
#[rustfmt::skip]
const METS: &[Mets<&str>] = &[
    ("epi_de_mais", 200, CRU, &[(al::MAIS, 0.35), (al::EAU, 0.65)]),
    ("haricots", 80, CRU, &[(al::HARICOT, 0.40), (al::EAU, 0.60)]),
    ("courge", 300, CRU, &[(al::COURGE, 1.00)]),
    ("graines_de_tournesol", 30, CRU, &[(al::NOIX, 1.00)]),
    ("topinambour", 150, CRU, &[(al::POMME_DE_TERRE, 1.00)]),
    ("pain", 250, CRU, &[(al::PAIN, 1.00)]),
    ("mais_grille", 200, CRU, &[(al::MAIS, 0.40), (al::EAU, 0.60)]),
    ("topinambour_cuit", 200, CUIT, &[(al::POMME_DE_TERRE, 1.00)]),
    ("courge_rotie", 350, CUIT, &[(al::COURGE, 0.95), (al::BEURRE, 0.05)]),
    ("soupe_des_trois_soeurs", 500, CUIT, &[(al::MAIS, 0.12), (al::HARICOT, 0.12), (al::COURGE, 0.30), (al::EAU, 0.46)]),
    ("pain_de_mais", 220, CRU, &[(al::MAIS_CHAULE, 0.60), (al::LAIT, 0.25), (al::OEUF, 0.10), (al::BEURRE, 0.05)]),
    ("boeuf_cru", 250, CRU, &[(al::BOEUF, 1.00)]),
    ("boeuf_grille", 200, CUIT, &[(al::BOEUF, 1.00)]),
    ("porc_cru", 250, CRU, &[(al::PORC, 1.00)]),
    ("porc_grille", 200, CUIT, &[(al::PORC, 1.00)]),
    ("dinde_crue", 250, CRU, &[(al::VOLAILLE, 1.00)]),
    ("dinde_rotie", 220, CUIT, &[(al::VOLAILLE, 1.00)]),
    ("bison_cru", 250, CRU, &[(al::BOEUF, 1.00)]),
    ("bison_grille", 200, CUIT, &[(al::BOEUF, 1.00)]),
    ("pop_corn_au_soja", 60, CRU, &[(al::MAIS, 0.85), (al::BEURRE, 0.15)]),
    ("graisse_de_bison", 60, CRU, &[(al::LARD, 1.00)]),
    ("figue_de_barbarie", 120, CRU, &[(al::BAIE, 1.00)]),
    ("agave_confit", 150, CRU, &[(al::POMME, 0.60), (al::MIEL, 0.40)]),
    ("noix_de_pecan", 40, CRU, &[(al::NOIX, 1.00)]),
    ("avocat", 180, CRU, &[(al::AVOCAT, 1.00)]),
    ("myrtilles", 120, CRU, &[(al::BAIE, 1.00)]),
    ("tomate", 130, CRU, &[(al::LEGUME, 1.00)]),
    ("piment", 30, CRU, &[(al::LEGUME, 1.00)]),
    ("gombo", 100, CRU, &[(al::LEGUME, 1.00)]),
    ("arachides", 50, CRU, &[(al::NOIX, 0.80), (al::HARICOT, 0.20)]),
    ("patate_douce", 200, CRU, &[(al::PATATE_DOUCE, 1.00)]),
    ("patate_douce_rotie", 200, CUIT, &[(al::PATATE_DOUCE, 1.00)]),
    ("bol_de_manoomin", 350, CUIT, &[(al::RIZ_COMPLET, 0.35), (al::EAU, 0.65)]),
    ("sirop_d_erable", 60, CRU, &[(al::MIEL, 1.00)]),
    ("mikan", 130, CRU, &[(al::AGRUME, 1.00)]),
    ("gumbo", 500, CUIT, &[(al::RIZ, 0.12), (al::CRUSTACE, 0.20), (al::VOLAILLE, 0.10), (al::LEGUME, 0.25), (al::BEURRE, 0.03), (al::EAU, 0.30)]),
    ("guacamole", 200, CRU, &[(al::AVOCAT, 0.80), (al::LEGUME, 0.20)]),
    ("tarte_aux_pecans", 200, CRU, &[(al::PAIN, 0.35), (al::NOIX, 0.25), (al::MIEL, 0.30), (al::OEUF, 0.10)]),
    ("tarte_aux_myrtilles", 220, CRU, &[(al::PAIN, 0.45), (al::BAIE, 0.40), (al::SUCRE_BLANC, 0.10), (al::BEURRE, 0.05)]),
    ("crepes_au_sirop", 250, CRU, &[(al::PAIN, 0.40), (al::LAIT, 0.25), (al::OEUF, 0.10), (al::MIEL, 0.20), (al::BEURRE, 0.05)]),
    ("gibier_cru", 250, CRU, &[(al::BOEUF, 1.00)]),
    ("gibier_grille", 200, CUIT, &[(al::BOEUF, 1.00)]),
    ("alligator_cru", 250, CRU, &[(al::VOLAILLE, 1.00)]),
    ("alligator_grille", 200, CUIT, &[(al::VOLAILLE, 1.00)]),
    ("homard_cru", 250, CRU, &[(al::CRUSTACE, 1.00)]),
    ("homard_cuit", 220, CUIT, &[(al::CRUSTACE, 1.00)]),
    ("crabe_cru", 200, CRU, &[(al::CRUSTACE, 1.00)]),
    ("crabe_cuit", 170, CUIT, &[(al::CRUSTACE, 1.00)]),
    ("poisson_chat", 200, CRU, &[(al::POISSON, 1.00)]),
    ("poisson_chat_grille", 170, CUIT, &[(al::POISSON, 1.00)]),
    ("achigan", 200, CRU, &[(al::POISSON, 1.00)]),
    ("achigan_grille", 170, CUIT, &[(al::POISSON, 1.00)]),
    ("fromage", 60, CRU, &[(al::FROMAGE, 1.00)]),
    ("palourdes", 100, CRU, &[(al::CRUSTACE, 1.00)]),
    ("cidre", 330, CRU, &[(al::CIDRE, 1.00)]),
    ("saucisse_fumee", 150, CUIT, &[(al::PORC, 0.80), (al::LARD, 0.20)]),
    ("viande_sechee", 80, SEC, &[(al::BOEUF, 1.00)]),
    ("bison_seche", 80, SEC, &[(al::BOEUF, 1.00)]),
    ("saumon_fume", 120, CUIT, &[(al::POISSON, 1.00)]),
    ("poitrine_fumee", 250, CUIT, &[(al::BOEUF, 0.85), (al::LARD, 0.15)]),
    ("travers_de_porc", 300, CUIT, &[(al::PORC, 0.90), (al::MIEL, 0.10)]),
    ("poulet_frit", 250, CUIT, &[(al::VOLAILLE, 0.80), (al::PAIN, 0.12), (al::LARD, 0.08)]),
    ("poisson_frit", 220, CUIT, &[(al::POISSON, 0.80), (al::PAIN, 0.12), (al::LARD, 0.08)]),
    ("frites_de_patate_douce", 200, CUIT, &[(al::PATATE_DOUCE, 0.90), (al::LARD, 0.10)]),
    ("beignets", 150, CRU, &[(al::PAIN, 0.70), (al::SUCRE_BLANC, 0.15), (al::LARD, 0.15)]),
    ("chaudree_de_palourdes", 450, CUIT, &[(al::CRUSTACE, 0.20), (al::POMME_DE_TERRE, 0.25), (al::LAIT, 0.45), (al::BEURRE, 0.03), (al::EAU, 0.07)]),
    ("homard_au_beurre", 250, CUIT, &[(al::CRUSTACE, 0.88), (al::BEURRE, 0.12)]),
    ("tarte_aux_pommes", 220, CRU, &[(al::PAIN, 0.45), (al::POMME, 0.40), (al::SUCRE_BLANC, 0.10), (al::BEURRE, 0.05)]),
    ("tarte_a_la_courge", 220, CRU, &[(al::PAIN, 0.40), (al::COURGE, 0.35), (al::LAIT, 0.10), (al::OEUF, 0.05), (al::SUCRE_BLANC, 0.10)]),
    ("sauce_aux_canneberges", 100, CRU, &[(al::BAIE, 0.70), (al::SUCRE_BLANC, 0.30)]),
    ("biscuits_en_sauce", 300, CRU, &[(al::PAIN, 0.45), (al::PORC, 0.20), (al::LAIT, 0.30), (al::BEURRE, 0.05)]),
    ("haricots_aux_yeux_noirs", 350, CUIT, &[(al::HARICOT, 0.30), (al::PORC, 0.08), (al::EAU, 0.62)]),
    ("jambalaya", 450, CUIT, &[(al::RIZ, 0.22), (al::CRUSTACE, 0.12), (al::PORC, 0.12), (al::LEGUME, 0.20), (al::EAU, 0.34)]),
    ("chili", 450, CUIT, &[(al::HARICOT, 0.15), (al::BOEUF, 0.25), (al::LEGUME, 0.30), (al::EAU, 0.30)]),
    ("haricots_de_cow_boy", 400, CUIT, &[(al::HARICOT, 0.25), (al::PORC, 0.12), (al::MIEL, 0.03), (al::EAU, 0.60)]),
    ("galette_de_mais", 100, CRU, &[(al::MAIS_CHAULE, 0.70), (al::EAU, 0.30)]),
    ("tamales", 300, CUIT, &[(al::MAIS_CHAULE, 0.40), (al::PORC, 0.20), (al::LARD, 0.05), (al::EAU, 0.35)]),
    ("ragout_de_piment_vert", 400, CUIT, &[(al::PORC, 0.30), (al::LEGUME, 0.40), (al::EAU, 0.30)]),
    ("manoomin_aux_baies", 350, CRU, &[(al::RIZ_COMPLET, 0.30), (al::BAIE, 0.20), (al::EAU, 0.50)]),
    ("saumon_sur_planche", 250, CUIT, &[(al::POISSON, 1.00)]),
    ("hamburger", 280, CUIT, &[(al::PAIN, 0.40), (al::BOEUF, 0.45), (al::LEGUME, 0.15)]),
    ("hot_dog", 220, CUIT, &[(al::PAIN, 0.50), (al::PORC, 0.45), (al::LEGUME, 0.05)]),
    ("bagel", 180, CRU, &[(al::PAIN, 0.90), (al::FROMAGE, 0.10)]),
    ("pizza", 300, CUIT, &[(al::PAIN, 0.60), (al::FROMAGE, 0.20), (al::LEGUME, 0.20)]),
    ("pain_au_levain", 280, CRU, &[(al::PAIN, 1.00)]),
    ("salade_d_agrumes", 250, CRU, &[(al::AGRUME, 1.00)]),
    ("milk_shake", 300, CRU, &[(al::LAIT, 0.85), (al::SUCRE_BLANC, 0.10), (al::BAIE, 0.05)]),
    ("soda", 330, CRU, &[(al::EAU, 0.90), (al::SUCRE_BLANC, 0.10)]),
    ("pomme_d_amour", 180, CRU, &[(al::POMME, 0.80), (al::SUCRE_BLANC, 0.20)]),
    ("bonbons", 20, CRU, &[(al::SUCRE_BLANC, 1.00)]),
    ("larmes_de_squonk", 50, CRU, &[(al::EAU, 1.00)]),
    ("bento_du_voyageur", 250, CRU, &[(al::RIZ, 0.30), (al::POISSON, 0.20), (al::OEUF, 0.08), (al::LEGUME, 0.12), (al::EAU, 0.30)]),
    ("rouleau_a_l_avocat", 200, CRU, &[(al::RIZ, 0.32), (al::AVOCAT, 0.20), (al::ALGUE, 0.02), (al::POISSON, 0.10), (al::EAU, 0.36)]),
    ("daifuku_a_la_canneberge", 80, CRU, &[(al::RIZ, 0.40), (al::HARICOT, 0.15), (al::SUCRE_BLANC, 0.20), (al::BAIE, 0.10), (al::EAU, 0.15)]),
    ("crepes_au_the_vert", 250, CRU, &[(al::PAIN, 0.45), (al::LAIT, 0.30), (al::OEUF, 0.10), (al::SUCRE_BLANC, 0.10), (al::BEURRE, 0.05)]),
    ("pain_de_seigle", 260, CRU, &[(al::PAIN, 1.00)]),
    ("tresse", 220, CRU, &[(al::PAIN, 0.82), (al::BEURRE, 0.10), (al::OEUF, 0.08)]),
    ("biscome", 80, CRU, &[(al::PAIN, 0.55), (al::MIEL, 0.45)]),
    ("pate_molle_jeune", 80, CRU, &[(al::FROMAGE, 0.80), (al::LAIT, 0.20)]),
    ("pate_molle_mi_vieille", 80, CRU, &[(al::FROMAGE, 0.85), (al::LAIT, 0.15)]),
    ("pate_molle_vieille", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("fromage_a_racler_jeune", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("fromage_a_racler_mi_vieux", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("fromage_a_racler_vieux", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("meule_d_alpage_jeune", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("meule_d_alpage_mi_vieille", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("meule_d_alpage_vieille", 80, CRU, &[(al::FROMAGE, 1.00)]),
    ("pomme_de_terre", 170, CRU, &[(al::POMME_DE_TERRE, 1.00)]),
    ("pomme_de_terre_cuite", 200, CUIT, &[(al::POMME_DE_TERRE, 1.00)]),
    ("chou", 250, CRU, &[(al::CHOU, 1.00)]),
    ("poireau", 150, CRU, &[(al::LEGUME, 1.00)]),
    ("oignon", 110, CRU, &[(al::LEGUME, 1.00)]),
    ("betterave", 180, CRU, &[(al::CAROTTE, 1.00)]),
    ("riz_gratine", 350, CRU, &[(al::RIZ, 0.25), (al::FROMAGE, 0.15), (al::LAIT, 0.30), (al::EAU, 0.30)]),
    ("burger_au_fromage_d_alpage", 280, CUIT, &[(al::PAIN, 0.40), (al::BOEUF, 0.35), (al::FROMAGE, 0.15), (al::LEGUME, 0.10)]),
    ("raisin", 150, CRU, &[(al::POMME, 1.00)]),
    ("jus_de_raisin", 250, CRU, &[(al::POMME, 0.80), (al::EAU, 0.20)]),
    ("cerises", 120, CRU, &[(al::BAIE, 1.00)]),
    ("abricot", 120, CRU, &[(al::BAIE, 1.00)]),
    ("noix", 40, CRU, &[(al::NOIX, 1.00)]),
    ("chataigne", 60, CRU, &[(al::POMME_DE_TERRE, 1.00)]),
    ("chataignes_grillees", 150, CUIT, &[(al::POMME_DE_TERRE, 0.70), (al::RIZ, 0.30)]),
    ("remede_de_gentiane", 40, CRU, &[(al::EAU, 1.00)]),
    ("chocolat_noir", 50, CRU, &[(al::CHOCOLAT, 1.00)]),
    ("chocolat_au_lait", 50, CRU, &[(al::CHOCOLAT, 0.70), (al::LAIT, 0.05), (al::SUCRE_BLANC, 0.25)]),
    ("rosti", 280, CUIT, &[(al::POMME_DE_TERRE, 0.92), (al::BEURRE, 0.08)]),
    ("emince_a_la_creme", 350, CUIT, &[(al::BOEUF, 0.40), (al::LAIT, 0.35), (al::BEURRE, 0.07), (al::CHAMPIGNON, 0.18)]),
    ("muesli", 250, CRU, &[(al::BLE, 0.25), (al::LAIT, 0.50), (al::POMME, 0.20), (al::NOIX, 0.05)]),
    ("soupe_a_l_orge", 450, CUIT, &[(al::BLE, 0.12), (al::LEGUME, 0.15), (al::PORC, 0.05), (al::EAU, 0.68)]),
    ("choucroute_garnie", 500, CUIT, &[(al::CHOU, 0.55), (al::PORC, 0.30), (al::POMME_DE_TERRE, 0.15)]),
    ("papet_aux_poireaux", 450, CUIT, &[(al::LEGUME, 0.40), (al::POMME_DE_TERRE, 0.35), (al::PORC, 0.20), (al::LAIT, 0.05)]),
    ("filets_de_perche", 280, CUIT, &[(al::POISSON, 0.85), (al::BEURRE, 0.08), (al::PAIN, 0.07)]),
    ("gateau_au_fromage", 250, CUIT, &[(al::PAIN, 0.40), (al::FROMAGE, 0.30), (al::LAIT, 0.20), (al::OEUF, 0.10)]),
    ("taille", 150, CRU, &[(al::PAIN, 0.70), (al::BEURRE, 0.20), (al::PORC, 0.10)]),
    ("malakoff", 120, CUIT, &[(al::FROMAGE, 0.65), (al::PAIN, 0.20), (al::OEUF, 0.10), (al::LARD, 0.05)]),
    ("soupe_aux_legumes", 450, CUIT, &[(al::LEGUME, 0.40), (al::POMME_DE_TERRE, 0.15), (al::HARICOT, 0.03), (al::EAU, 0.42)]),
    ("macaronis_du_vacher", 400, CRU, &[(al::BLE, 0.25), (al::FROMAGE, 0.10), (al::LAIT, 0.15), (al::POMME_DE_TERRE, 0.15), (al::EAU, 0.35)]),
    ("raclette", 350, CUIT, &[(al::FROMAGE, 0.40), (al::POMME_DE_TERRE, 0.60)]),
    ("meringues_a_la_creme_double", 120, CRU, &[(al::SUCRE_BLANC, 0.45), (al::LAIT, 0.20), (al::BEURRE, 0.20), (al::OEUF, 0.15)]),
    ("serac_grille", 120, CUIT, &[(al::FROMAGE, 0.60), (al::LAIT, 0.40)]),
    ("assiette_de_viande_sechee", 120, SEC, &[(al::BOEUF, 0.80), (al::FROMAGE, 0.20)]),
    ("cholera_aux_pommes_de_terre", 350, CUIT, &[(al::PAIN, 0.30), (al::POMME_DE_TERRE, 0.30), (al::FROMAGE, 0.15), (al::POMME, 0.15), (al::LEGUME, 0.10)]),
    ("tarte_aux_abricots", 220, CRU, &[(al::PAIN, 0.45), (al::BAIE, 0.40), (al::SUCRE_BLANC, 0.10), (al::OEUF, 0.05)]),
    ("risotto_au_safran", 350, CRU, &[(al::RIZ, 0.27), (al::FROMAGE, 0.07), (al::BEURRE, 0.04), (al::EAU, 0.62)]),
    ("capuns", 300, CUIT, &[(al::BLE, 0.20), (al::PORC, 0.15), (al::CHOU, 0.25), (al::LAIT, 0.30), (al::FROMAGE, 0.10)]),
    ("soupe_d_orge_des_grisons", 450, CUIT, &[(al::BLE, 0.12), (al::PORC, 0.08), (al::LEGUME, 0.20), (al::LAIT, 0.05), (al::EAU, 0.55)]),
    ("viande_des_grisons", 80, SEC, &[(al::BOEUF, 1.00)]),
    ("pizokel", 350, CUIT, &[(al::BLE, 0.28), (al::LAIT, 0.20), (al::OEUF, 0.10), (al::FROMAGE, 0.10), (al::CHOU, 0.22), (al::BEURRE, 0.04), (al::EAU, 0.06)]),
    ("tourte_aux_noix", 180, CRU, &[(al::PAIN, 0.45), (al::NOIX, 0.25), (al::SUCRE_BLANC, 0.20), (al::LAIT, 0.10)]),
    ("polenta", 350, CUIT, &[(al::MAIS, 0.22), (al::BEURRE, 0.03), (al::EAU, 0.75)]),
    ("brasato", 400, CUIT, &[(al::BOEUF, 0.60), (al::LEGUME, 0.25), (al::EAU, 0.15)]),
    ("pain_de_chataignes", 250, CRU, &[(al::PAIN, 0.80), (al::POMME_DE_TERRE, 0.20)]),
    ("minestrone", 450, CUIT, &[(al::LEGUME, 0.35), (al::HARICOT, 0.08), (al::BLE, 0.05), (al::EAU, 0.52)]),
    ("tourte_au_pain", 220, CRU, &[(al::PAIN, 0.50), (al::LAIT, 0.20), (al::SUCRE_BLANC, 0.15), (al::NOIX, 0.08), (al::OEUF, 0.07)]),
    ("pain_d_anis", 60, CRU, &[(al::BLE, 0.50), (al::SUCRE_BLANC, 0.40), (al::OEUF, 0.10)]),
    ("soupe_du_premier_aout", 450, CUIT, &[(al::HARICOT, 0.10), (al::BLE, 0.05), (al::PORC, 0.08), (al::LEGUME, 0.20), (al::EAU, 0.57)]),
    ("gateau_des_rois", 200, CRU, &[(al::PAIN, 0.75), (al::BEURRE, 0.10), (al::SUCRE_BLANC, 0.10), (al::BAIE, 0.05)]),
    ("chocolat_au_the_vert", 50, CRU, &[(al::CHOCOLAT, 1.00)]),
    ("tablette_aux_pacanes", 60, CRU, &[(al::CHOCOLAT, 0.70), (al::NOIX, 0.30)]),
    ("chocolat_chaud_a_l_erable", 250, CRU, &[(al::LAIT, 0.80), (al::CHOCOLAT, 0.12), (al::MIEL, 0.08)]),
    ("baies_de_canneberge", 120, CRU, &[(al::BAIE, 1.00)]),
];

/// Ceux du Japon.
#[rustfmt::skip]
const JAPON: &[Mets<Id>] = &[
    (it::APPLE, 180, CRU, &[(al::POMME, 1.00)]),
    (it::PEACH, 180, CRU, &[(al::POMME, 1.00)]),
    (it::KIN_RINGO, 180, CRU, &[(al::POMME, 1.00)]),
    (it::KIN_RINGO_KAMI, 180, CRU, &[(al::POMME, 1.00)]),
    (it::NORI, 10, SEC, &[(al::ALGUE, 1.00)]),
    (it::HOZUKI_MI, 80, CRU, &[(al::BAIE, 1.00)]),
    (it::KUKKI, 40, CRU, &[(al::BLE, 0.50), (al::SUCRE_BLANC, 0.25), (al::BEURRE, 0.15), (al::CHOCOLAT, 0.10)]),
    (it::SOJA_NOIRCI, 60, CRU, &[(al::SOJA, 1.00)]),
    (it::KABU_ITEM, 150, CRU, &[(al::LEGUME, 1.00)]),
    (it::SUIKA_SLICE, 250, CRU, &[(al::LEGUME, 0.60), (al::POMME, 0.40)]),
    (it::KOKEMOMO_MI, 100, CRU, &[(al::BAIE, 1.00)]),
    (it::KABOCHA_PAI, 220, CRU, &[(al::PAIN, 0.40), (al::COURGE, 0.40), (al::OEUF, 0.08), (al::SUCRE_BLANC, 0.12)]),
    (it::HACHIMITSU, 100, CRU, &[(al::MIEL, 1.00)]),
    (it::GOLDEN_DAIKON, 150, CRU, &[(al::LEGUME, 1.00)]),
    (it::SPIDER_EYE, 20, CRU, &[(al::VOLAILLE, 1.00)]),
    (it::AYASHI_JIRU, 350, CUIT, &[(al::CHAMPIGNON, 0.30), (al::LEGUME, 0.10), (al::EAU, 0.60)]),
    (it::BREAD, 250, CRU, &[(al::PAIN, 1.00)]),
    (it::CARROT_ITEM, 150, CRU, &[(al::LEGUME, 1.00)]),
    (it::RAW_MEAT, 250, CRU, &[(al::BOEUF, 1.00)]),
    (it::RAW_USAGI, 220, CRU, &[(al::VOLAILLE, 1.00)]),
    (it::RAW_MUTTON, 220, CRU, &[(al::BOEUF, 1.00)]),
    (it::COOKED_MUTTON, 200, CUIT, &[(al::BOEUF, 1.00)]),
    (it::COOKED_USAGI, 200, CUIT, &[(al::VOLAILLE, 1.00)]),
    (it::COOKED_MEAT, 200, CUIT, &[(al::BOEUF, 1.00)]),
    (it::ROTTEN, 150, CRU, &[(al::BOEUF, 1.00)]),
    (it::COOKED_RICE, 200, CRU, &[(al::RIZ, 0.36), (al::EAU, 0.64)]),
    (it::SOY_BEANS, 50, CRU, &[(al::SOJA, 1.00)]),
    (it::EDAMAME, 200, CUIT, &[(al::SOJA, 1.00)]),
    (it::TOFU, 250, CRU, &[(al::TOFU, 1.00)]),
    (it::MISO_SOUP, 350, CRU, &[(al::TOFU, 0.15), (al::HARICOT, 0.04), (al::ALGUE, 0.02), (al::LEGUME, 0.10), (al::EAU, 0.69)]),
    (it::KINOKO_JIRU, 350, CUIT, &[(al::CHAMPIGNON, 0.30), (al::TOFU, 0.10), (al::EAU, 0.60)]),
    (it::KABU_JIRU, 350, CUIT, &[(al::LEGUME, 0.40), (al::HARICOT, 0.04), (al::EAU, 0.56)]),
    (it::NABE, 600, CUIT, &[(al::POISSON, 0.20), (al::TOFU, 0.12), (al::CHOU, 0.25), (al::CHAMPIGNON, 0.08), (al::EAU, 0.35)]),
    (it::RAW_BIRD, 220, CRU, &[(al::VOLAILLE, 1.00)]),
    (it::YAKITORI, 200, CUIT, &[(al::VOLAILLE, 1.00)]),
    (it::RAW_FISH, 200, CRU, &[(al::POISSON, 1.00)]),
    (it::RAW_SAKE, 200, CRU, &[(al::POISSON, 1.00)]),
    (it::COOKED_FISH, 180, CUIT, &[(al::POISSON, 1.00)]),
    (it::COOKED_SABA, 180, CUIT, &[(al::POISSON, 1.00)]),
    (it::FUGU, 150, CRU, &[(al::POISSON, 1.00)]),
    (it::NETTAIGYO, 60, CRU, &[(al::POISSON, 1.00)]),
    (it::SUSHI, 200, CRU, &[(al::RIZ, 0.30), (al::POISSON, 0.25), (al::ALGUE, 0.02), (al::EAU, 0.43)]),
    (it::KABOCHA_SLICE, 150, CRU, &[(al::COURGE, 1.00)]),
    (it::ROAST_KABOCHA, 250, CUIT, &[(al::COURGE, 1.00)]),
    (it::TAMAGOYAKI, 150, CUIT, &[(al::OEUF, 0.92), (al::SUCRE_BLANC, 0.08)]),
    (it::BENTO, 550, CRU, &[(al::RIZ, 0.25), (al::POISSON, 0.20), (al::OEUF, 0.08), (al::LEGUME, 0.15), (al::EAU, 0.32)]),
    (it::GREEN_TEA, 250, CRU, &[(al::EAU, 1.00)]),
];

fn faire((g, c, l): (u16, u8, &[(Aliment, f64)])) -> (Aliment, f64) {
    let a = Aliment::melange(l);
    let a = match c {
        CUIT => a.cuit(0.6),
        SEC => a.seche(0.75),
        _ => a,
    };
    (a, g as f64 / 1000.0)
}

/// Ce qu'est ce mets, et combien pese une portion (kg). Le lait et l'eau se boivent : voir `boisson`. Un mets de mod, dont on ne
/// sait que les points de faim, compte pour un plat ordinaire de quarante-cinq grammes par point.
pub fn aliment(id: Id) -> Option<(Aliment, f64)> {
    static TABLE: OnceLock<HashMap<Id, (Aliment, f64)>> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mots: HashMap<&str, Id> = ap::objets().filter_map(|i| ap::objet_de(i).map(|o| (o.mot, i))).collect();
        METS.iter()
            .filter_map(|(m, g, c, l)| mots.get(m).map(|i| (*i, faire((*g, *c, l)))))
            .chain(JAPON.iter().map(|(i, g, c, l)| (*i, faire((*g, *c, l)))))
            .collect()
    });
    t.get(&id).copied().or_else(|| {
        let points = it::meal(id)?.0;
        (points > 0.0).then(|| (plat(), 0.045 * points))
    })
}

/// Comment un vivre se garde.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Garde {
    /// Des annees : le grain sec, la viande sechee, le miel, le sucre, l'alcool.
    Toujours,
    /// Un fruit ou un legume entier vit encore, et respire : tant de jours a vingt degres.
    Vivant(f64),
    /// Tout le reste nourrit des microbes.
    Denree(Denree),
}

/// Ce qu'un fruit ou un legume entier tient a vingt degres (jours) : l'ordre de grandeur des tables de conservation d'apres
/// recolte (UC Davis), ramenees a cette chaleur.
const VIVANTS: [(Aliment, f64); 11] = [
    (al::POMME, 30.0), (al::BAIE, 4.0), (al::AGRUME, 20.0), (al::LEGUME, 8.0), (al::CAROTTE, 20.0), (al::COURGE, 90.0),
    (al::PATATE_DOUCE, 60.0), (al::POMME_DE_TERRE, 60.0), (al::CHOU, 20.0), (al::AVOCAT, 5.0), (al::CHAMPIGNON, 3.0),
];

/// La respiration d'un fruit double et demi tous les dix degres ; au froid, il dure d'autant plus.
const Q10: f64 = 2.5;

fn garde_de(mot: &str, c: u8, l: &[(Aliment, f64)]) -> Garde {
    let a = Aliment::melange(l);
    let part = |x: Aliment| l.iter().filter(|y| y.0 == x).map(|y| y.1).sum::<f64>();
    let eau = part(al::EAU);
    if c == SEC || a.eau < 20.0 || a.alcool > 3.0 || eau > 0.85 {
        return Garde::Toujours;
    }
    if c == CRU && l.len() == 1 {
        if let Some((_, j)) = VIVANTS.iter().find(|v| v.0 == l[0].0) {
            return Garde::Vivant(*j);
        }
    }
    // Un epi ou des gousses fraiches : du grain vert, plein d'eau.
    if c == CRU && l.len() == 2 && eau > 0.5 {
        return Garde::Vivant(5.0);
    }
    Garde::Denree(if part(al::FROMAGE) >= 0.8 {
        // Le sel et l'acide tiennent les bacteries ; la croute moisit lentement.
        Denree { bacteries: 0.0, moisissures: 0.0, pret: [0.05, 0.05], eau: 0.92, ph: 5.3, air: true }
    } else if part(al::PAIN) >= 0.35 && a.eau < 45.0 {
        Denree::pain()
    } else if mot.contains("fum") {
        // Sale et fume : moins d'eau libre.
        Denree { bacteries: 1.0, ..Denree::viande() }.sechee(0.965)
    } else if c == CUIT {
        // La cuisson a tout tue ; la louche et l'air en ramenent un peu.
        Denree { bacteries: 1.5, ..Denree::viande() }
    } else if part(al::LAIT) > 0.4 || part(al::TOFU) > 0.5 {
        Denree::lait_pasteurise()
    } else if part(al::BOEUF) + part(al::VOLAILLE) + part(al::PORC) + part(al::POISSON) + part(al::CRUSTACE) > 0.8 {
        Denree { bacteries: if part(al::POISSON) + part(al::CRUSTACE) > 0.5 { 4.0 } else { 3.0 }, ..Denree::viande() }
    } else {
        Denree { bacteries: 2.0, ..Denree::viande() }
    })
}

/// Comment ce vivre se garde ; None si ce n'en est pas un.
pub fn garde(id: Id) -> Option<Garde> {
    static TABLE: OnceLock<HashMap<Id, Garde>> = OnceLock::new();
    let t = TABLE.get_or_init(|| {
        let mots: HashMap<&str, Id> = ap::objets().filter_map(|i| ap::objet_de(i).map(|o| (o.mot, i))).collect();
        METS.iter()
            .filter_map(|(m, _, c, l)| mots.get(m).map(|i| (*i, garde_de(m, *c, l))))
            .chain(JAPON.iter().map(|(i, _, c, l)| (*i, garde_de("", *c, l))))
            // Un œuf tient trois a quatre semaines dans sa coquille ; le lait, comme du lait ; la viande avariee l'est deja.
            .chain([(it::EGG, Garde::Vivant(25.0)), (it::MILK_BUCKET, Garde::Denree(Denree::lait_pasteurise())), (it::ROTTEN, Garde::Toujours)])
            .collect()
    });
    t.get(&id).copied()
}

/// Combien de jours ce vivre se garde a `t` degres : l'infini s'il se garde toujours.
pub fn duree(id: Id, t: f64) -> f64 {
    static FAIT: OnceLock<RwLock<HashMap<(Id, i8), f64>>> = OnceLock::new();
    let t = t.round().clamp(-40.0, 60.0);
    match garde(id) {
        None | Some(Garde::Toujours) => f64::INFINITY,
        // (Gele, rien n'y vit plus.)
        Some(Garde::Vivant(_)) if t <= -7.0 => f64::INFINITY,
        Some(Garde::Vivant(j)) => j * Q10.powf((20.0 - t.max(0.0)) / 10.0),
        Some(Garde::Denree(d)) => {
            let fait = FAIT.get_or_init(Default::default);
            if let Some(x) = fait.read().unwrap().get(&(id, t as i8)) {
                return *x;
            }
            let j = d.se_garde(t, 400.0);
            let j = if j >= 400.0 { f64::INFINITY } else { j.max(0.25) };
            fait.write().unwrap().insert((id, t as i8), j);
            j
        }
    }
}

/// Du grain, ou ce qui en est surtout fait : son prix suit les recoltes.
pub fn cereale(id: Id) -> bool {
    static MOTS: OnceLock<Vec<Id>> = OnceLock::new();
    let grains = MOTS.get_or_init(|| {
        let grain = |a: &Aliment| [al::BLE, al::PAIN, al::RIZ, al::RIZ_COMPLET, al::MAIS, al::MAIS_CHAULE].contains(a);
        let mots: HashMap<&str, Id> = ap::objets().filter_map(|i| ap::objet_de(i).map(|o| (o.mot, i))).collect();
        let secs = |l: &[(Aliment, f64)]| {
            let (g, tout) = l.iter().filter(|x| x.0 != al::EAU).fold((0.0, 0.0), |(g, t), x| (if grain(&x.0) { g + x.1 } else { g }, t + x.1));
            tout > 0.0 && g / tout >= 0.7
        };
        METS.iter()
            .filter(|m| secs(m.3))
            .filter_map(|m| mots.get(m.0).copied())
            .chain(JAPON.iter().filter(|m| secs(m.3)).map(|m| m.0))
            .chain(["grains_de_ble", "gerbe_de_ble", "farine", "farine_de_ble", "orge", "seigle", "epeautre", "grains_de_mais"].iter().filter_map(|m| mots.get(m).copied()))
            .chain([it::WHEAT_ITEM])
            .collect()
    });
    grains.contains(&id)
}

/// Un plat ordinaire : du pain, un peu de viande, des legumes.
pub fn plat() -> Aliment {
    Aliment::melange(&[(al::PAIN, 0.4), (al::BOEUF, 0.2), (al::LEGUME, 0.3), (al::BEURRE, 0.03), (al::EAU, 0.07)])
}

/// Un seau de lait se boit par demi-litres ; ce qu'on en avale d'un trait (kg).
pub const LAMPEE: f64 = 0.5;

#[cfg(test)]
mod tests {
    use super::*;

    /// Les durees connues : la viande un jour ou deux a la chaleur, une semaine au frais, toujours au gel ; le pain une
    /// semaine ; la pomme un mois, l'hiver a la cave ; le grain sec, la viande sechee et le miel, toujours.
    #[test]
    fn ce_qui_se_garde() {
        let mots: HashMap<&str, Id> = ap::objets().filter_map(|i| ap::objet_de(i).map(|o| (o.mot, i))).collect();
        let ici = |id: Id, t: f64, a: f64, b: f64| {
            let j = duree(id, t);
            println!("{} a {t} : {j:.1} jours", it::name(id));
            assert!((a..=b).contains(&j), "{} a {t} : {j}", it::name(id));
        };
        ici(it::RAW_MEAT, 20.0, 0.7, 3.0);
        ici(it::RAW_MEAT, 4.0, 4.0, 12.0);
        ici(it::RAW_FISH, 4.0, 2.0, 8.0);
        assert!(duree(it::RAW_FISH, 4.0) < duree(it::RAW_MEAT, 4.0) && duree(it::RAW_MEAT, -18.0).is_infinite());
        ici(it::NABE, 4.0, 4.0, 14.0);
        ici(it::NABE, 20.0, 0.7, 3.5);
        ici(it::MILK_BUCKET, 4.0, 6.0, 16.0);
        ici(it::BREAD, 20.0, 4.0, 12.0);
        ici(it::APPLE, 20.0, 20.0, 40.0);
        ici(it::APPLE, 2.0, 100.0, 200.0);
        ici(mots["pomme_de_terre"], 8.0, 120.0, 270.0);
        ici(mots["fromage"], 10.0, 30.0, 400.0);
        for id in [mots["viande_sechee"], it::HACHIMITSU, mots["bonbons"], it::NORI, mots["cidre"]] {
            assert!(duree(id, 25.0).is_infinite(), "{}", it::name(id));
        }
        assert!(cereale(it::BREAD) && cereale(it::WHEAT_ITEM) && cereale(it::COOKED_RICE) && !cereale(it::APPLE) && !cereale(it::RAW_MEAT));
        println!("cereales : {}", (0..70_000).chain(ap::objets()).filter(|i| cereale(*i)).map(it::name).collect::<Vec<_>>().join(", "));
    }

    /// Tout ce qui se mange a sa composition ; aucune portion n'est absurde, et les mets de la table existent tous.
    #[test]
    fn tout_ce_qui_se_mange_est_connu() {
        let mots: Vec<&str> = ap::objets().filter_map(ap::objet_de).map(|o| o.mot).collect();
        let perdus: Vec<&str> = METS.iter().map(|m| m.0).filter(|m| !mots.contains(m)).collect();
        assert!(perdus.is_empty(), "mets inconnus : {perdus:?}");
        let connus: Vec<Id> = METS.iter().filter_map(|m| ap::objets().find(|i| ap::objet_de(*i).is_some_and(|o| o.mot == m.0))).chain(JAPON.iter().map(|j| j.0)).collect();
        let oublies: Vec<String> = (0..70_000).chain(ap::objets()).filter(|i| !crate::mods::is_mod_item(*i) && it::meal(*i).is_some_and(|m| m.0 > 0.0) && !connus.contains(i)).map(it::name).collect();
        assert!(oublies.is_empty(), "sans composition : {oublies:?}");
        let mut l: Vec<(f64, String)> = connus.iter().map(|i| { let (a, kg) = aliment(*i).unwrap(); (10.0 * kg * a.energie() / al::KCAL, it::name(*i)) }).collect();
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        println!("{}", l.iter().map(|(k, n)| format!("{n} {k:.0}")).collect::<Vec<_>>().join(", "));
        assert!(l.iter().all(|(k, _)| *k < 1300.0), "aucune portion ne vaut la moitie d'une journee de bucheron");
        // Trois vrais repas font la journee d'un adulte.
        let jour: f64 = [it::BREAD, it::NABE, it::BENTO].iter().map(|i| l.iter().find(|x| x.1 == it::name(*i)).unwrap().0).sum();
        println!("pain, nabe et bento : {jour:.0} kcal");
        assert!((1300.0..2800.0).contains(&jour));
    }
}

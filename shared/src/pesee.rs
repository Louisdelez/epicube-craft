//! La pesee : ce que pese chaque objet et chaque bloc du jeu, et de quoi il est fait (docs/plan-science/04-audit.md).
//! - un **lingot** est un cube de cinq centimetres : un huitieme de litre, 984 grammes de fer, 2,4 kilos d'or ; une pepite en
//!   est le neuvieme ; un **bloc** de metal, ses neuf lingots battus en tole sur les six faces d'un cube ;
//! - un **minerai brut** est ce qu'on trie a la main dans un metre cube de roche, a la teneur d'un riche filon ;
//! - ce qui se fabrique pese ce qu'on y a mis : ses metaux jusqu'au dernier gramme ; du bois et de la pierre, les copeaux et les
//!   eclats restent par terre.
//!
//! Le vrai four, l'atelier, les poussoirs et les feux lisent tous cette table-ci : il n'y en a pas d'autre.
use crate::apport as ap;
use crate::blocks::{self as bl, Shape, B};
use crate::craft;
use crate::ishi;
use crate::items::{self as it, Id};
use crate::woods;
use ::science::substances::{self as su, Groupe, SUBSTANCES};
use std::collections::HashMap;
use std::sync::OnceLock;

/// Le volume d'un lingot (m3).
pub const LINGOT: f64 = 1.0 / 8000.0;
/// Le bois : 600 kilos le metre cube ; quatre blocs de planches par tronc, montes sur un cadre.
pub const TRONC: f64 = 600.0;
pub const PLANCHES: f64 = TRONC / 4.0;
/// Un bloc de verre : six vitres de quatre millimetres.
pub const VERRE: f64 = 60.0;

/// Une fiche : son poids, et les substances qu'on y connait (kg). Le reste (le cuir, la laine, l'eau d'un fruit) ne compte que
/// dans le poids.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Fiche {
    pub kg: f64,
    pub de: Vec<(u8, f64)>,
}

impl Fiche {
    fn pure(mot: &str, kg: f64) -> Fiche {
        Fiche { kg, de: vec![(su::de(mot) as u8, kg)] }
    }
    /// Ces parts de la masse (elles font un).
    fn melee(kg: f64, l: &[(&str, f64)]) -> Fiche {
        let s: f64 = l.iter().map(|x| x.1).sum();
        Fiche { kg, de: l.iter().map(|(m, x)| (su::de(m) as u8, x / s * kg)).collect() }
    }
    fn autre(kg: f64) -> Fiche {
        Fiche { kg, de: Vec::new() }
    }
    fn plus(&mut self, f: &Fiche, n: f64) {
        self.kg += f.kg * n;
        for (k, x) in &f.de {
            match self.de.iter_mut().find(|y| y.0 == *k) {
                Some(y) => y.1 += x * n,
                None => self.de.push((*k, x * n)),
            }
        }
    }
    fn fois(&self, n: f64) -> Fiche {
        Fiche { kg: self.kg * n, de: self.de.iter().map(|x| (x.0, x.1 * n)).collect() }
    }
    /// Ses kilos de metal.
    pub fn metal(&self) -> f64 {
        self.de.iter().filter(|x| metal(x.0)).map(|x| x.1).sum()
    }
}

pub fn metal(k: u8) -> bool {
    matches!(SUBSTANCES[k as usize].groupe, Groupe::Fer | Groupe::Metal)
}

/// Les metaux qui se tiennent en lingot : l'objet, son bloc, la substance.
pub const METAUX: &[(Id, B, &str)] = &[
    (it::IRON_INGOT, bl::IRON_BLOCK, "fer"),
    (it::COPPER_INGOT, bl::COPPER_BLOCK, "cuivre"),
    (it::GOLD_INGOT, bl::GOLD_BLOCK, "or"),
    (ap::LINGOT_ARGENT, ap::BLOC_ARGENT, "argent"),
    (ap::LINGOT_ETAIN, ap::BLOC_ETAIN, "etain"),
    (ap::LINGOT_PLOMB, ap::BLOC_PLOMB, "plomb"),
    (ap::LINGOT_ZINC, ap::BLOC_ZINC, "zinc"),
    (ap::LINGOT_NICKEL, ap::BLOC_NICKEL, "nickel"),
    (ap::LINGOT_COBALT, ap::BLOC_COBALT, "cobalt"),
    (ap::LINGOT_CHROME, ap::BLOC_CHROME, "chrome"),
    (ap::LINGOT_PLATINE, ap::BLOC_PLATINE, "platine"),
    (ap::LINGOT_TITANE, ap::BLOC_TITANE, "titane"),
    (ap::LINGOT_ALUMINIUM, ap::BLOC_ALUMINIUM, "aluminium"),
    (ap::LINGOT_TUNGSTENE, ap::BLOC_TUNGSTENE, "tungstene"),
    (ap::LINGOT_MOLYBDENE, ap::BLOC_MOLYBDENE, "molybdene"),
    (ap::LINGOT_MANGANESE, ap::BLOC_MANGANESE, "manganese"),
    (ap::LINGOT_VANADIUM, ap::BLOC_VANADIUM, "vanadium"),
    (ap::LINGOT_NIOBIUM, ap::BLOC_NIOBIUM, "niobium"),
    (ap::LINGOT_TANTALE, ap::BLOC_TANTALE, "tantale"),
    (ap::LINGOT_ANTIMOINE, ap::BLOC_ANTIMOINE, "antimoine"),
    (ap::LINGOT_LITHIUM, ap::BLOC_LITHIUM, "lithium"),
    (ap::LINGOT_URANIUM, ap::BLOC_URANIUM, "uranium"),
    (ap::LINGOT_TERRES_RARES, ap::BLOC_TERRES_RARES, "neodyme"),
];

/// Les minerais : le brut, son bloc de roche, le metal, combien un metre cube de riche filon en contient (kg), ses substances
/// utiles, et la gangue qui reste apres le tri (sa part de la masse).
type Minerai = (Id, B, &'static str, f64, &'static [(&'static str, f64)], &'static [(&'static str, f64)]);
pub const MINERAIS: &[Minerai] = &[
    (it::RAW_IRON, bl::IRON_ORE, "fer", 300.0, &[("hematite", 1.0)], &[("silice", 0.10), ("alumine", 0.03)]),
    (it::RAW_COPPER, bl::COPPER_ORE, "cuivre", 135.0, &[("malachite", 1.0)], &[("silice", 0.12)]),
    // Un kilo d'or a la tonne : une poche de bonanza, comme celles de la ruee.
    (it::RAW_GOLD, bl::GOLD_ORE, "or", 2.415, &[("or", 1.0)], &[("silice", 0.30)]),
    (ap::ARGENT_BRUT, ap::MINERAI_ARGENT, "argent", 1.35, &[("argentite", 1.0)], &[("silice", 0.15)]),
    (ap::ETAIN_BRUT, ap::MINERAI_ETAIN, "etain", 27.0, &[("cassiterite", 1.0)], &[("silice", 0.12)]),
    // La galene tient presque toujours un peu d'argent.
    (ap::PLOMB_BRUT, ap::MINERAI_PLOMB, "plomb", 216.0, &[("galene", 0.998), ("argentite", 0.002)], &[("silice", 0.08)]),
    (ap::ZINC_BRUT, ap::MINERAI_ZINC, "zinc", 270.0, &[("blende", 1.0)], &[("silice", 0.10)]),
    (ap::NICKEL_BRUT, ap::MINERAI_NICKEL, "nickel", 54.0, &[("millerite", 1.0)], &[("silice", 0.15)]),
    (ap::COBALT_BRUT, ap::MINERAI_COBALT, "cobalt", 13.5, &[("oxyde_cobalt", 1.0)], &[("silice", 0.15)]),
    (ap::CHROME_BRUT, ap::MINERAI_CHROME, "chrome", 270.0, &[("oxyde_chrome", 0.68), ("wustite", 0.32)], &[("magnesie", 0.08)]),
    (ap::PLATINE_BRUT, ap::MINERAI_PLATINE, "platine", 2.69, &[("platine", 1.0)], &[("silice", 0.30)]),
    (ap::TITANE_BRUT, ap::MINERAI_TITANE, "titane", 135.0, &[("rutile", 1.0)], &[("silice", 0.08)]),
    (ap::TUNGSTENE_BRUT, ap::MINERAI_TUNGSTENE, "tungstene", 27.0, &[("oxyde_tungstene", 1.0)], &[("silice", 0.15)]),
    (ap::MOLYBDENE_BRUT, ap::MINERAI_MOLYBDENE, "molybdene", 13.5, &[("molybdenite", 1.0)], &[("silice", 0.15)]),
    (ap::MANGANESE_BRUT, ap::MINERAI_MANGANESE, "manganese", 270.0, &[("pyrolusite", 1.0)], &[("silice", 0.10)]),
    (ap::VANADIUM_BRUT, ap::MINERAI_VANADIUM, "vanadium", 27.0, &[("oxyde_vanadium", 1.0)], &[("silice", 0.15)]),
    (ap::NIOBIUM_BRUT, ap::MINERAI_NIOBIUM, "niobium", 27.0, &[("oxyde_niobium", 1.0)], &[("silice", 0.12)]),
    (ap::TANTALE_BRUT, ap::MINERAI_TANTALE, "tantale", 2.7, &[("oxyde_tantale", 1.0)], &[("silice", 0.12)]),
    (ap::ANTIMOINE_BRUT, ap::MINERAI_ANTIMOINE, "antimoine", 135.0, &[("stibine", 1.0)], &[("silice", 0.12)]),
    // Le sel de lithium des salars, avec le sel commun qui l'accompagne.
    (ap::LITHIUM_BRUT, ap::MINERAI_LITHIUM, "lithium", 19.0, &[("chlorure_lithium", 0.6), ("sel", 0.4)], &[]),
    (ap::URANIUM_BRUT, ap::MINERAI_URANIUM, "uranium", 27.0, &[("uraninite", 1.0)], &[("silice", 0.12)]),
    (ap::TERRES_RARES_BRUT, ap::MINERAI_TERRES_RARES, "neodyme", 135.0, &[("oxyde_neodyme", 1.0)], &[("silice", 0.10)]),
];

/// La part du metal dans une substance (en masse).
fn part(mot: &str, metal: &str) -> f64 {
    let e = su::fiches()[su::de(metal)].atomes[0].0;
    su::fiches()[su::de(mot)].atomes.iter().filter(|a| a.0 == e).map(|a| a.1).sum::<f64>() * su::molaire(su::de(metal)) / su::molaire(su::de(mot))
}

const GRANITE: &[(&str, f64)] = &[("silice", 0.75), ("alumine", 0.17), ("wustite", 0.03), ("chaux", 0.03), ("magnesie", 0.02)];
const BASALTE: &[(&str, f64)] = &[("silice", 0.52), ("alumine", 0.16), ("wustite", 0.12), ("chaux", 0.11), ("magnesie", 0.09)];
const ARGILE: &[(&str, f64)] = &[("silice", 0.62), ("alumine", 0.32), ("hematite", 0.06)];

/// Ce qui ne se deduit pas : les matieres premieres, et ce que l'on tient en main.
fn premieres() -> HashMap<Id, Fiche> {
    let mut t: HashMap<Id, Fiche> = HashMap::new();
    let dense = |m: &str| SUBSTANCES[su::de(m)].densite;
    for (l, b, m) in METAUX {
        let kg = dense(m) * LINGOT;
        t.insert(*l, Fiche::pure(m, kg));
        t.insert(*b as Id, Fiche::pure(m, 9.0 * kg));
    }
    for (l, m) in [(it::IRON_NUGGET, "fer"), (it::COPPER_NUGGET, "cuivre"), (it::GOLD_NUGGET, "or"), (it::VOLT_DUST, "zinc")] {
        t.insert(l, Fiche::pure(m, dense(m) * LINGOT / 9.0));
    }
    for (brut, bloc, metal, kg, utile, gangue) in MINERAIS {
        let g: f64 = gangue.iter().map(|x| x.1).sum();
        let l: Vec<(&str, f64)> = utile.iter().map(|(m, x)| (*m, x * (1.0 - g))).chain(gangue.iter().copied()).collect();
        let teneur: f64 = l.iter().map(|(m, x)| x * part(m, metal)).sum();
        let f = Fiche::melee(kg / teneur, &l);
        // Le bloc entier, au Toucher de soie : le filon et sa roche.
        let mut b = Fiche::melee((2700.0 - f.kg).max(500.0), GRANITE);
        b.plus(&f, 1.0);
        t.insert(*brut, f);
        t.insert(*bloc as Id, b);
    }
    // Une fourchee de foin sec, ce qu'un andain ramasse sur quatre metres carres ; neuf font la petite botte, dix-huit kilos.
    t.insert(ap::FOIN, Fiche::autre(2.0));
    // La blende du sous-sol, allumee ou non, est le meme minerai ; la turquoise se taille, elle ne fond pas.
    let blende = t[&(ap::MINERAI_ZINC as Id)].clone();
    t.insert(bl::VOLT_ORE as Id, blende.clone());
    t.insert(bl::VOLT_ORE_LIT as Id, blende);
    for (l, b) in [(it::RAW_IRON, bl::RAW_IRON_BLOCK), (it::RAW_COPPER, bl::RAW_COPPER_BLOCK), (it::RAW_GOLD, bl::RAW_GOLD_BLOCK)] {
        let f = t[&l].fois(9.0);
        t.insert(b as Id, f);
    }
    let mut met = |id: Id, kg: f64, l: &[(&str, f64)]| {
        t.insert(id, if l.is_empty() { Fiche::autre(kg) } else { Fiche::melee(kg, l) });
    };
    // L'acier de sable de fer : un pour cent de carbone.
    let acier = &[("fer", 0.99), ("carbone_dissous", 0.01)];
    met(it::TAMA_SHARD, 0.25, acier);
    met(it::TAMAHAGANE, 1.0, acier);
    met(crate::toro::TAMAHAGANE_BLOCK as Id, 9.0, acier);
    met(bl::SATETSU as Id, 2400.0, &[("magnetite", 0.8), ("silice", 0.2)]);
    // Le metal natif : trie a la main, a peine de la roche avec.
    met(ap::CUIVRE_NATIF as Id, 150.0, &[("cuivre", 0.9), ("silice", 0.1)]);
    met(ap::OR_FILON as Id, 3.45, &[("or", 0.7), ("silice", 0.3)]);
    // Un koban vrai pesait dix-huit grammes, moitie or, moitie argent.
    met(it::KOBAN, 0.018, &[("or", 0.6), ("argent", 0.4)]);
    met(crate::toro::KOBAN_BLOCK as Id, 0.162, &[("or", 0.6), ("argent", 0.4)]);
    met(ap::DOLLAR, 0.027, &[("argent", 0.9), ("cuivre", 0.1)]);
    met(ap::FRANC, 0.025, &[("argent", 0.9), ("cuivre", 0.1)]);
    met(ap::MERCURE, 13_546.0 * 1e-3, &[("mercure", 1.0)]);
    // Ce qui brule. Le charbon de bois : quatre fagots sur cinq partent en fumee et en feu.
    met(it::CHARCOAL, 44.0, &[("carbone", 0.95), ("chaux", 0.02), ("silice", 0.03)]);
    let houille = &[("carbone", 0.85), ("silice", 0.08), ("alumine", 0.05), ("pyrite", 0.02)];
    met(it::COAL, 150.0, houille);
    met(bl::COAL_BLOCK as Id, 1350.0, houille);
    met(ap::GRAPHITE, 244.0, &[("carbone", 1.0)]);
    met(it::IO, 100.0, &[("soufre", 1.0)]);
    met(ap::PETROLE, 8.5, &[]);
    met(ap::GAZ_NATUREL, 7.0, &[]);
    met(ap::ASPHALTE, 260.0, &[]);
    // Les roches utiles et les sels.
    met(ap::BAUXITE as Id, 2000.0, &[("gibbsite", 0.80), ("goethite", 0.13), ("silice", 0.05), ("rutile", 0.02)]);
    met(ap::MAGNESITE, 334.0, &[("magnesite", 1.0)]);
    met(ap::CINABRE, 18.0, &[("cinabre", 0.9), ("silice", 0.1)]);
    met(ap::KAOLIN, 650.0, &[("silice", 0.54), ("alumine", 0.46)]);
    met(ap::SEL, 100.0, &[("sel", 1.0)]);
    met(ap::BORAX, 20.0, &[]);
    // La croute des lacs sales, comme celle du lac Owens : moitie sel, moitie natron.
    met(ap::CROUTE_SEL as Id, 1300.0, &[("sel", 0.55), ("natron", 0.45)]);
    met(bl::SAND as Id, 1600.0, &[("silice", 1.0)]);
    met(bl::AKASUNA as Id, 1600.0, &[("silice", 0.96), ("hematite", 0.04)]);
    met(bl::GRAVEL as Id, 1700.0, GRANITE);
    met(it::FLINT, 0.5, &[("silice", 1.0)]);
    met(ap::GYPSE as Id, 2320.0, &[("gypse", 1.0)]);
    met(ap::SABLE_GYPSE as Id, 1500.0, &[("gypse", 1.0)]);
    met(ap::SABLE_CORAIL as Id, 1300.0, &[("calcaire", 1.0)]);
    met(ap::NAPPE_PETROLE as Id, 870.0, &[]);
    met(ap::HERBE_BRULEE as Id, 1300.0, &[]);
    met(ap::COMPOST_MUR, 7.0, &[]);
    met(ishi::block(ishi::PLATRE) as Id, 1200.0, &[("anhydrite", 1.0)]);
    met(crate::yomi::SEKIEI, 5.0, &[("silice", 1.0)]);
    met(ap::CRISTAL_ROCHE, 5.0, &[("silice", 1.0)]);
    met(bl::ICE as Id, 917.0, &[]);
    met(bl::SNOW as Id, 300.0, &[]);
    for f in [ishi::CALCAIRE, ishi::CALCAIRE_JAUNE, ishi::MARBRE_BLANC, ishi::HOKAI] {
        met(ishi::block(f) as Id, 2600.0, &[("calcaire", 1.0)]);
    }
    met(bl::STALACTITE as Id, 120.0, &[("calcaire", 1.0)]);
    met(it::NENDO_BALL, 425.0, ARGILE);
    met(bl::NENDO as Id, 1700.0, ARGILE);
    met(it::KAWARA_HEN, 400.0, ARGILE);
    met(it::NAFUDA, 0.06, &[]);
    // Dix litres de lait font un kilo de fromage, et du petit-lait ; en cave, il seche.
    for (l, kg) in [
        ([ap::CAILLE_PLAINE, ap::CAILLE_MONTAGNE, ap::CAILLE_ALPAGE], 1.6),
        ([ap::MEULE_PLAINE as Id, ap::MEULE_MONTAGNE as Id, ap::MEULE_ALPAGE as Id], 1.1),
        ([ap::PATE_MOLLE_JEUNE, ap::RACLER_JEUNE, ap::ALPAGE_JEUNE], 1.05),
        ([ap::PATE_MOLLE_MI_VIEILLE, ap::RACLER_MI_VIEUX, ap::ALPAGE_MI_VIEILLE], 1.0),
        ([ap::PATE_MOLLE_VIEILLE, ap::RACLER_VIEUX, ap::ALPAGE_VIEILLE], 0.95),
    ] {
        l.iter().for_each(|id| met(*id, kg, &[]));
    }
    // L'ecorce d'un metre de tronc, levee d'un seul tenant.
    met(ap::ECORCE_BOULEAU, 2.8, &[]);
    // Dix litres de seve font un quart de litre de sirop.
    met(ap::SIROP_ERABLE, 0.33, &[]);
    // Le bard d'un cheval : ses plaques, sur leur cuir.
    for (k, kg, de) in [(1, 22.0, "fer"), (2, 44.0, "or"), (3, 22.0, "fer"), (4, 22.0, "fer")] {
        met(it::BAJO_BASE + k, kg, &[(de, 0.93)]);
    }
    met(it::BAJO_COPPER, 25.0, &[("cuivre", 0.93)]);
    met(bl::GLASS as Id, VERRE, &[("silice", 0.58), ("silicate_soude", 0.27), ("wollastonite", 0.15)]);
    for b in (0..crate::dyes::COUNT).map(crate::dyes::glass) {
        met(b as Id, VERRE, &[("silice", 0.58), ("silicate_soude", 0.27), ("wollastonite", 0.15)]);
    }
    // Les plantes des vases sales, dont on tirait la soude des verriers.
    met(ap::SALICORNE as Id, 20.0, &[("bois", 0.93), ("natron", 0.05), ("sel", 0.02)]);
    met(bl::KOMBU as Id, 15.0, &[("bois", 0.94), ("natron", 0.03), ("sel", 0.03)]);
    // La laine : une toison d'un kilo, quatre echeveaux de deux cent cinquante grammes.
    for c in 0..crate::dyes::COUNT {
        met(crate::dyes::wool(c) as Id, 1.0, &[]);
    }
    // Le bois.
    let bois: &[(&str, f64)] = &[("bois", 1.0)];
    for e in woods::toutes() {
        // Une botte de neuf bambous est creuse : trois kilos la tige, au metre.
        let creux = if e == woods::TAKE { 0.09 } else { 1.0 };
        for b in woods::log_forms(e) {
            met(b as Id, if e == woods::TAKE { 27.0 } else { TRONC }, bois);
        }
        met(woods::planks(e) as Id, PLANCHES * creux, bois);
        met(woods::slab(e) as Id, PLANCHES * creux / 2.0, bois);
        met(woods::stairs(e) as Id, PLANCHES * creux * 0.75, bois);
        met(woods::door(e) as Id, 40.0 * creux.max(0.3), bois);
        met(woods::trapdoor(e) as Id, 20.0 * creux.max(0.3), bois);
        met(woods::plate(e) as Id, 8.0 * creux.max(0.3), bois);
        met(woods::button(e) as Id, 0.2, bois);
        met(woods::sapling(e) as Id, 0.5, bois);
        met(woods::leaves(e) as Id, 6.0, bois);
    }
    met(it::STICK, 0.4, bois);
    met(bl::BAMBOO as Id, 3.0, bois);
    met(it::BOWL, 0.2, bois);
    met(bl::OCHIBA as Id, 2.0, bois);
    met(bl::KAREKI as Id, 3.0, bois);
    // Les mineraux du monde : dix litres de chacun ; les elements : un cube de cinq centimetres, comme un lingot.
    for (k, m) in crate::planete::mineraux::tous().iter().enumerate() {
        let d = if m.densite > 0.0 { m.densite as f64 * 1000.0 } else { 3000.0 };
        met(crate::planete::mineraux::objet(k), d * 0.01, &[]);
    }
    for e in crate::planete::elements::tous() {
        let d: f64 = e.densite.replace(',', ".").parse().unwrap_or(5.0);
        met(crate::planete::elements::objet(e.z), (d * 1000.0 * LINGOT).max(0.001), &[]);
    }
    for (id, k) in crate::lots::par_formule() {
        let f = if crate::planete::elements::de_objet(id).is_some() { LINGOT } else { 0.01 };
        t.insert(id, Fiche::pure(SUBSTANCES[k].mot, SUBSTANCES[k].densite * f));
    }
    t
}

/// Ce que l'on tient en main et qui n'est ni un bloc ni un metal : a peu pres, au kilo.
fn en_main(id: Id) -> f64 {
    // Une plaquette de cypres peinte ; une gourde de terre et le tiers de litre qu'elle tient ; un cahier releve.
    if crate::ema::kind_of(id).is_some() {
        return 0.06;
    }
    if matches!(id, it::POTION | it::SPLASH_POTION | it::LINGERING_POTION | it::XP_BOTTLE | it::RYUJIN_BREATH | it::OMINOUS_BOTTLE) {
        return 0.8;
    }
    if it::omugai_yoroi(id).is_some() {
        return 8.0;
    }
    if it::meal(id).is_some() && craft::remainder(id).is_none() {
        return 0.3;
    }
    if it::is_egg(id) || id == it::SNOWBALL {
        return 0.06;
    }
    match id {
        // Dix litres : d'eau et de ce qui y nage, de lait, de seve ; de neige fraiche ; de lave.
        it::WATER_BUCKET | it::MILK_BUCKET | it::IO_MOCHI_BUCKET | ap::SEAU_SEVE => 10.0,
        ap::LAIT_PLAINE | ap::LAIT_MONTAGNE | ap::LAIT_ALPAGE | ap::EMPRESURE_PLAINE | ap::EMPRESURE_MONTAGNE | ap::EMPRESURE_ALPAGE => 10.3,
        _ if it::fish_bucket(id).is_some() => 10.0,
        crate::kori::KONAYUKI_BUCKET => 1.2,
        it::LAVA_BUCKET => 27.0,
        it::DIAMOND => 0.02,
        ap::TURQUOISE | ap::EMERAUDE | ap::RUBIS | ap::SAPHIR | ap::OPALE | ap::JADE | ap::AMETHYSTE | ap::TOPAZE | ap::GRENAT => 0.25,
        ap::PHOSPHATE | ap::POTASSE | ap::BARYTINE | ap::MICA | ap::TALC => 600.0,
        ap::AMIANTE | ap::ZIRCON | ap::BERYL => 50.0,
        it::GUNJO => 0.5,
        it::LEATHER | ap::CUIR_BISON => 2.0,
        it::STRING => 0.25,
        it::WRITTEN_BOOK | crate::kaseki::DENSHO => 1.24,
        it::EZU => 0.28,
        it::MAKIMONO => 0.15,
        // La fleche pese ce que pese une fleche, et ce dont on l'a enduite.
        it::TIPPED_ARROW => 0.035,
        it::USAGI_FOOT | crate::shiren::KAGI | crate::shiren::KAGI_MAGA => 0.05,
        it::OMAMORI => 0.02,
        it::SENZANKO_UROKO => 0.03,
        // Une conque de triton, longue comme l'avant-bras.
        it::HORAGAI => 1.2,
        it::HAGOROMO => 1.5,
        ap::BILLET | ap::BILLET_MONTAGNE => 0.005,
        ap::PLAN_TELEGRAPHE => 0.08,
        ap::SONNETTE => 0.01,
        ap::SARMENT => 0.1,
        ap::LASSO_PECOS => 2.0,
        ap::BESACE_JOHNNY => 0.7,
        ap::FER_BALEINE => 3.5,
        ap::CHAUDRON_EMIGRANT => 6.0,
        ap::MONTRE_TRAITE => 0.1,
        ap::ARBALETE_TELL => 3.6,
        ap::CORNE_ROLLIBOCK => 0.6,
        ap::CLEF_HORLOGER => 0.04,
        // Une lance a sa hampe de chene et son fer ; la masse d'un foreur, neuf livres ; la cognee d'un geant.
        it::YARI => 2.2,
        ap::MARTEAU_HENRY => 4.8,
        ap::HACHE_BUNYAN => 5.5,
        ap::COTON_FIL => 0.5,
        it::SPORE | it::WASHI => 0.05,
        // Une penne d'oie.
        it::FEATHER => 0.002,
        it::HACHIMITSU => 0.35,
        it::WHEAT_ITEM | ap::GERBE_BLE => 1.0,
        it::BONE => 0.5,
        _ => 0.25,
    }
}

/// Le volume que remplit un bloc de cette forme (m3).
fn place(b: B) -> f64 {
    let v = |f: f64| f;
    match bl::shape(b) {
        Shape::None | Shape::Fluid => 0.0,
        Shape::Cube => v(1.0),
        Shape::Stairs => 0.75,
        Shape::Slab => 0.5,
        Shape::Wall => 0.4,
        Shape::Door | Shape::Trapdoor | Shape::Bed | Shape::Bush => 0.19,
        Shape::Fence | Shape::Gate | Shape::Shelf => 0.13,
        Shape::Pane => 0.06,
        Shape::Mat | Shape::MossyMat | Shape::Bamboo | Shape::Pod | Shape::Thin | Shape::Ladder | Shape::Sign => 0.03,
        Shape::Flat | Shape::Cross | Shape::Vine | Shape::Leaf | Shape::Candle | Shape::Banner => 0.003,
        Shape::Model => bl::boxes(b, 0, false, |_, _| bl::AIR).iter().map(|q| ((q[3] - q[0]) * (q[4] - q[1]) * (q[5] - q[2])) as f64).sum::<f64>().clamp(0.01, 1.0) * 0.5,
    }
}

/// Un bloc brut, d'apres l'outil qui l'entame et la place qu'il tient.
fn bloc(b: B) -> Fiche {
    use crate::props as pr;
    let v = place(b);
    if crate::dyes::wool_color(b).is_some() {
        return Fiche::autre(v);
    }
    let f = ishi::of(b).map(|x| x.0);
    if f.is_some_and(|f| [ishi::BASALTE_POLI, ishi::BASALTE_LISSE, ishi::GABBRO, ishi::PERIDOTITE].contains(&f)) || b == bl::BASALT {
        return Fiche::melee(2900.0 * v, BASALTE);
    }
    if f.is_some_and(|f| [ishi::CALCAIRE, ishi::CALCAIRE_TAILLE, ishi::CALCAIRE_JAUNE, ishi::CALCAIRE_JAUNE_TAILLE, ishi::MARBRE_BLANC, ishi::MARBRE_POLI, ishi::HOKAI].contains(&f)) {
        return Fiche::melee(2600.0 * v, &[("calcaire", 1.0)]);
    }
    if f.is_some_and(|f| [ishi::SEKIEI, ishi::SEKIEI_LISSE, ishi::SEKIEI_BRIQUES, ishi::SEKIEI_PILIER, ishi::SEKIEI_SCULPTE, ishi::SAGAN, ishi::SAGAN_LISSE, ishi::SAGAN_TAILLE, ishi::SAGAN_SCULPTE].contains(&f)) {
        return Fiche::melee(2300.0 * v, &[("silice", 1.0)]);
    }
    if f == Some(ishi::FER_DU_NOYAU) {
        return Fiche::melee(7900.0 * v, &[("fer", 0.94), ("nickel", 0.06)]);
    }
    if f.is_some() && f != Some(ishi::MURAILLE) && !ishi::FAMS[f.unwrap_or(0)].bois {
        return Fiche::melee(2500.0 * v, GRANITE);
    }
    match pr::props(b).map_or(pr::T_AUCUN, |p| p.tool) {
        pr::T_PIOCHE => Fiche::melee(2700.0 * v, GRANITE),
        pr::T_PELLE => Fiche::autre(1600.0 * v),
        pr::T_HACHE => Fiche::pure("bois", TRONC * v),
        pr::T_HOUE => Fiche::autre(60.0 * v),
        _ if matches!(bl::shape(b), Shape::Cross | Shape::Flat | Shape::Vine | Shape::Leaf | Shape::Pod | Shape::Bush) => Fiche::autre(0.3),
        _ => Fiche::autre(500.0 * v),
    }
}

/// Un kilo de cette matiere pure, en substances ; ce qu'on n'y connait pas ne compte que dans le poids.
fn matiere_pure(mot: &str) -> Fiche {
    match mot {
        "acier" => Fiche::melee(1.0, &[("fer", 0.992), ("carbone", 0.008)]),
        "inox" => Fiche::melee(1.0, &[("fer", 0.74), ("chrome", 0.18), ("nickel", 0.08)]),
        "bronze" => Fiche::melee(1.0, &[("cuivre", 0.9), ("etain", 0.1)]),
        "laiton" => Fiche::melee(1.0, &[("cuivre", 0.65), ("zinc", 0.35)]),
        "charbon" | "charbon_bois" => Fiche::pure("carbone", 1.0),
        "pin" | "chene" => Fiche::pure("bois", 1.0),
        _ => match SUBSTANCES.iter().position(|x| x.mot == mot).filter(|k| metal(*k as u8)) {
            Some(_) => Fiche::pure(mot, 1.0),
            None => Fiche::autre(1.0),
        },
    }
}

/// Le lait que l'on empresure reste dans son seau : le vase vient avec lui, on ne le paie pas a part.
fn deja_en_vase(m: &crate::modeles::Modele) -> bool {
    craft::remainder(m.id).is_some_and(|vase| m.cout.iter().any(|(s, _)| s.entiere() && craft::remainder(s.n) == Some(vase)))
}

/// La table entiere : les matieres premieres, puis tout ce qui se construit, au poids de son schema, puis ce que le feu en fait.
fn table() -> &'static HashMap<Id, Fiche> {
    static T: OnceLock<HashMap<Id, Fiche>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = premieres();
        // Ce que l'on batit pese ce que pesent ses cubes, quoi qu'on en ait dit plus haut, s'il fallait plus que ce qu'on y met.
        let mut dits: HashMap<Id, Fiche> = HashMap::new();
        let mut payes: HashMap<Id, f64> = HashMap::new();
        let mut deja: std::collections::HashSet<Id> = Default::default();
        for m in crate::modeles::catalogue() {
            let paye: f64 = m.cout.iter().map(|x| x.1).sum::<f64>() / m.n.max(1) as f64;
            payes.insert(m.id, paye);
            if deja_en_vase(m) {
                deja.insert(m.id);
            }
            if craft::remainder(m.id).is_none() && t.get(&m.id).is_some_and(|f| f.kg > paye * 1.0001) {
                dits.insert(m.id, t.remove(&m.id).unwrap());
            }
        }
        let faits: HashMap<Id, &crate::modeles::Modele> = crate::modeles::catalogue().iter().map(|m| (m.id, *m)).filter(|(id, _)| !t.contains_key(id) && craft::remainder(*id).is_none()).collect();
        // Ce que le feu cuit : il en sort un peu plus leger qu'il n'y est entre.
        let cuits: Vec<(Id, Id)> = crate::commands::du_jeu().filter_map(|id| Some((id, craft::smelt(id)?))).filter(|(_, o)| !t.contains_key(o) && !faits.contains_key(o)).collect();
        let sorti: std::collections::HashSet<Id> = cuits.iter().map(|c| c.1).collect();
        let main = |id: Id| if bl::is_block_item(id) { bloc(id as B) } else { Fiche::autre(en_main(id)) };
        // Ce qui ne se construit pas se pese d'abord ; ce qui tient dans un vase attend de connaitre le vase.
        for id in crate::commands::du_jeu().chain(craft::families().iter().flat_map(|f| craft::members(*f))) {
            if !faits.contains_key(&id) && !sorti.contains(&id) && !t.contains_key(&id) && craft::remainder(id).is_none() {
                t.insert(id, main(id));
            }
        }
        // Le plus leger de chaque famille : un schema ne cree rien, quel que soit celui qu'on y met.
        let ingredient = |t: &HashMap<Id, Fiche>, c: Id| -> Option<Fiche> {
            let mut m: Option<Fiche> = None;
            for x in craft::members(c) {
                let f = t.get(&x)?;
                if m.as_ref().is_none_or(|y| f.kg < y.kg) {
                    m = Some(f.clone());
                }
            }
            m
        };
        // Un schema pese ce que pesent ses cubes ; ses substances sont celles de ce dont on les taille.
        let peser = |t: &HashMap<Id, Fiche>, m: &crate::modeles::Modele| -> Option<Fiche> {
            let mut f = Fiche::default();
            for (s, kg) in &m.cout {
                let un = if s.n == 0 { matiere_pure(s.mot()) } else { ingredient(t, s.n).filter(|f| f.kg > 0.0).map(|f| f.fois(1.0 / f.kg))? };
                f.plus(&un, *kg);
            }
            let mut f = f.fois(1.0 / m.n.max(1) as f64);
            if m.id == bl::VOLT_BLOCK as Id {
                // Le soufre brule est devenu de l'acide.
                f.de.retain(|x| metal(x.0));
                let reste = f.kg - f.metal();
                f.de.push((su::de("acide_sulfurique") as u8, reste * 0.25));
            }
            Some(f)
        };
        let vases: Vec<Id> = crate::commands::du_jeu().filter(|id| craft::remainder(*id).is_some()).collect();
        loop {
            let mut neuves: HashMap<Id, Fiche> = HashMap::new();
            for id in vases.iter().copied().filter(|id| !t.contains_key(id)) {
                if let Some(vase) = craft::remainder(id).and_then(|v| t.get(&v)) {
                    let mut f = vase.clone();
                    f.plus(&Fiche::autre(payes.get(&id).map_or(en_main(id), |kg| en_main(id).min(if deja.contains(&id) { *kg } else { kg - vase.kg })).max(0.01)), 1.0);
                    neuves.insert(id, f);
                }
            }
            for (id, m) in faits.iter().filter(|x| !t.contains_key(x.0)) {
                if let Some(f) = peser(&t, m) {
                    neuves.insert(*id, f);
                }
            }
            for (id, o) in cuits.iter().filter(|c| !t.contains_key(&c.1)) {
                let Some(f) = t.get(id).map(|f| f.fois(0.93)) else { continue };
                if neuves.get(o).is_none_or(|y| f.kg < y.kg) {
                    neuves.insert(*o, f);
                }
            }
            if neuves.is_empty() {
                // Ce qui tourne en rond (la gemme se tire du bloc, le bloc se fait de gemmes) : le premier objet se pese a la main.
                let mut l: Vec<Id> = faits.keys().copied().chain(cuits.iter().map(|c| c.1)).filter(|id| !t.contains_key(id)).collect();
                l.sort_by_key(|id| (bl::is_block_item(*id), *id));
                let Some(id) = l.first() else { break };
                let f = dits.get(id).cloned().unwrap_or_else(|| main(*id));
                neuves.insert(*id, match payes.get(id) { Some(kg) if f.kg > 0.0 => f.fois(kg / f.kg), _ => f });
            }
            t.extend(neuves);
        }
        // Le vert-de-gris ne change rien au poids du cuivre ; la cire non plus.
        use crate::copper as cu;
        t.insert(cu::id(cu::STATUE, 0, false) as Id, Fiche::pure("cuivre", 27.0));
        for forme in 0..cu::FORMS {
            let Some(f) = t.get(&(cu::id(forme, 0, false) as Id)).cloned() else { continue };
            for age in 1..cu::AGES {
                let id = cu::id(forme, age, false) as Id;
                if !faits.contains_key(&id) {
                    t.insert(id, f.clone());
                }
            }
        }
        t.values_mut().for_each(|f| f.de.sort_by_key(|x| x.0));
        t
    })
}

/// La fiche d'un objet ; celui d'un mod, ou inconnu : None.
pub fn fiche(id: Id) -> Option<&'static Fiche> {
    table().get(&id)
}

/// Les kilos d'un objet ; un mod qui ne dit rien des siens les fait d'un quart de kilo, et ses blocs, de bois.
pub fn kilos(s: &it::Stack) -> f64 {
    a_vide(s) + crate::rangement::dedans_kg(s)
}
/// Ceux d'un sac ou d'une boite, sans son contenu.
fn a_vide(s: &it::Stack) -> f64 {
    if s.id == ap::LOT {
        return crate::lots::masse(s.art);
    }
    if let Some((_, kg)) = crate::sortes::chute(s) {
        return kg;
    }
    if let Some((kg, _)) = (s.id == ap::PIECE as crate::items::Id && s.art != 0).then(|| crate::science::pesee_de(s.art)).flatten() {
        return kg;
    }
    if let Some(o) = (s.id == ap::OUVRAGE || crate::outils::dessine(s)).then(|| crate::ateliers::connu(s.art)).flatten() {
        return crate::ateliers::masse(&o);
    }
    fiche(s.id).map_or(if bl::is_block_item(s.id) { TRONC } else { 0.25 }, |f| f.kg)
}

/// Les kilos d'un bloc du monde.
pub fn du_bloc(b: B) -> f64 {
    fiche(b as Id).map_or_else(|| bloc(b).kg, |f| f.kg)
}

/// Ce que vaut un feu (J par kg) : la houille, le charbon de bois, le bois sec, l'huile et le petrole.
pub fn chaleur(f: &Fiche) -> f64 {
    f.de.iter().map(|(k, x)| match SUBSTANCES[*k as usize].mot {
        "carbone" => 32.8e6 * x,
        "bois" => 15.5e6 * x,
        _ => 0.0,
    }).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kg(id: Id) -> f64 {
        fiche(id).unwrap_or_else(|| panic!("{}", it::name(id))).kg
    }

    /// Chaque objet et chaque bloc du jeu a son poids, et aucun n'est absurde.
    #[test]
    fn tout_se_pese() {
        let mut lourds = Vec::new();
        for id in crate::commands::du_jeu() {
            let f = fiche(id).unwrap_or_else(|| panic!("{} ({id}) n'a pas de poids", it::name(id)));
            assert!(f.kg > 0.0 && f.kg.is_finite() && f.kg < 20_000.0, "{} : {}", it::name(id), f.kg);
            assert!(f.de.iter().map(|x| x.1).sum::<f64>() <= f.kg * 1.0001 + 1e-9, "{} : {f:?}", it::name(id));
            if bl::is_block_item(id) && matches!(bl::shape(id as B), Shape::Cube) && f.kg > 7900.0 {
                lourds.push(it::name(id));
            }
        }
        assert!(lourds.is_empty(), "{lourds:?}");
        // Les poids que l'on peut verifier sur une balance.
        for (id, bas, haut) in [
            (it::IRON_INGOT, 0.98, 0.99),
            (it::GOLD_INGOT, 2.40, 2.43),
            (it::tool_id(it::PICK, 2), 2.5, 4.5),
            (it::tool_id(it::SWORD, 2), 1.0, 1.6),
            (it::armor_id(it::BODY, 2), 6.0, 10.0),
            (bl::ANVIL as Id, 25.0, 60.0),
            (it::KUNAI, 0.1, 0.4),
            (it::ARROW, 0.02, 0.04),
            (bl::VOLT_BLOCK as Id, 8.0, 30.0),
            (bl::RAIL as Id, 2.0, 60.0),
            // Deux millimetres et demi carres, un metre.
            (bl::WIRE as Id, 0.021, 0.024),
            (bl::CHEST as Id, 20.0, 120.0),
        ] {
            assert!((bas..haut).contains(&kg(id)), "{} : {} kg", it::name(id), kg(id));
        }
    }

    /// Aucun schema, aucun four ne cree de matiere : un objet pese ce que pesent ses cubes, son metal est celui qu'on y a mis.
    #[test]
    fn rien_ne_se_cree() {
        let mut fautes = Vec::new();
        for m in crate::modeles::catalogue() {
            let vase = craft::remainder(m.id).filter(|_| deja_en_vase(m)).map_or(0.0, kg);
            let paye: f64 = m.cout.iter().map(|x| x.1).sum::<f64>() + vase;
            let f = fiche(m.id).unwrap().fois(m.n as f64);
            if f.kg > paye * 1.01 + 1e-6 && !crate::fictif::chose(m.id) {
                fautes.push(format!("{} x{} : {:.3} kg pour {paye:.3}", it::name(m.id), m.n, f.kg));
            }
        }
        for id in crate::commands::du_jeu() {
            if let Some(o) = craft::smelt(id) {
                if kg(o) > kg(id) * 1.001 && !crate::fictif::chose(id) && !crate::fictif::chose(o) {
                    fautes.push(format!("au four, {} ({:.2} kg) -> {} ({:.2} kg)", it::name(id), kg(id), it::name(o), kg(o)));
                }
            }
        }
        fautes.sort();
        println!("{}", fautes.join("\n"));
        assert!(fautes.is_empty(), "{} fautes", fautes.len());
    }

    #[test]
    #[ignore]
    fn ecrire_les_poids() {
        for id in crate::commands::du_jeu() {
            let f = fiche(id).unwrap();
            let de: Vec<String> = f.de.iter().map(|x| format!("{} {:.3}", SUBSTANCES[x.0 as usize].mot, x.1)).collect();
            println!("POIDS {id};{};{:.3};{}", it::name(id), f.kg, de.join(", "));
        }
    }
}

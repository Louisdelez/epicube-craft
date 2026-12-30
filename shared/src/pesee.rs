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
use crate::craft::{self, Recipe};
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
    /// Le reste (bois, pierre, cuir) ramene a `kg`, s'il en a plus : ce que l'ouvrier laisse par terre.
    fn taillee(mut self, kg: f64) -> Fiche {
        let m = self.metal();
        let reste = self.kg - m;
        if reste > kg {
            let f = kg / reste;
            self.de.iter_mut().filter(|x| !metal(x.0)).for_each(|x| x.1 *= f);
            self.kg = m + kg;
        }
        self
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
    if it::meal(id).is_some() && craft::remainder(id).is_none() {
        return 0.3;
    }
    if it::is_egg(id) || id == it::SNOWBALL {
        return 0.06;
    }
    match id {
        it::WATER_BUCKET | it::MILK_BUCKET => 10.0,
        it::LAVA_BUCKET => 27.0,
        it::DIAMOND => 0.02,
        ap::TURQUOISE | ap::EMERAUDE | ap::RUBIS | ap::SAPHIR | ap::OPALE | ap::JADE | ap::AMETHYSTE | ap::TOPAZE | ap::GRENAT => 0.25,
        ap::PHOSPHATE | ap::POTASSE | ap::BARYTINE | ap::MICA | ap::TALC => 600.0,
        ap::AMIANTE | ap::ZIRCON | ap::BERYL => 50.0,
        it::GUNJO => 0.5,
        it::LEATHER | ap::CUIR_BISON => 2.0,
        it::STRING => 0.25,
        ap::COTON_FIL => 0.5,
        it::FEATHER | it::SPORE | it::WASHI => 0.05,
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

/// Ce qu'une piece ouvragee garde au plus de son bois, de sa pierre ou de son cuir (kg) ; ses metaux y restent tous.
fn plafond(r: &Recipe) -> f64 {
    let out = r.out;
    if !bl::is_block_item(out) {
        return match out {
            it::CART | it::CHEST_CART | it::HOPPER_CART | it::TNT_CART | it::FURNACE_CART => 60.0,
            ap::CHARIOT_BACHE | ap::BOB | ap::GRANDE_CABINE | ap::WAGON_SALON | ap::LOCO_PACIFIQUE => 900.0,
            ap::COMPOST => 5.0,
            it::TOKKURI => 0.5,
            // Une barque de cinq planches, et sa malle.
            x if it::fune_of(x).is_some_and(|f| f.1) => 120.0,
            x if it::fune_of(x).is_some() => 80.0,
            x if it::meal(x).is_some() => 0.5,
            _ => 2.0,
        };
    }
    let b = out as B;
    let v = place(b);
    // Dix litres d'acide et son bac.
    if b == bl::VOLT_BLOCK {
        return 14.0;
    }
    // D'une seule matiere, et sans perte : le bloc est plein (des briques, un pave, un tas).
    let seule = r.cells.iter().filter(|c| **c != 0).all(|c| *c == r.cells.iter().copied().find(|c| *c != 0).unwrap_or(0));
    match crate::props::props(b).map_or(0, |p| p.tool) {
        crate::props::T_HACHE if seule && matches!(bl::shape(b), Shape::Cube) && !crate::ro::is_oven(b) && r.n >= 1 && bl::shape(b) == Shape::Cube && craft::is_family(r.cells[0]) && r.cells.len() > 4 => 90.0,
        crate::props::T_HACHE => (TRONC * v).min(90.0),
        crate::props::T_PIOCHE if seule => 2700.0 * v,
        crate::props::T_PIOCHE => (2700.0 * v).min(1300.0),
        crate::props::T_PELLE => 1700.0 * v,
        _ => (300.0 * v).max(0.5),
    }
}

/// La table entiere : les matieres premieres, puis ce qui s'en deduit par les recettes, puis le reste.
fn table() -> &'static HashMap<Id, Fiche> {
    static T: OnceLock<HashMap<Id, Fiche>> = OnceLock::new();
    T.get_or_init(|| {
        let mut t = premieres();
        let recettes: Vec<&Recipe> = craft::du_jeu().iter().filter(|r| !t.contains_key(&r.out) && craft::remainder(r.out).is_none()).collect();
        // Ce que le feu cuit : il en sort un peu plus leger qu'il n'y est entre.
        let cuits: Vec<(Id, Id)> = crate::commands::du_jeu().filter_map(|id| Some((id, craft::smelt(id)?))).filter(|(_, o)| !t.contains_key(o) && !recettes.iter().any(|r| r.out == *o)).collect();
        // Le plus leger de chaque famille d'ingredients : une recette ne cree rien, quel que soit celui qu'on y met.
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
        let faits: std::collections::HashSet<Id> = recettes.iter().map(|r| r.out).chain(cuits.iter().map(|c| c.1)).collect();
        // Ce qui n'a pas de recette se pese d'abord ; ce qui tient dans un vase attend de connaitre le vase.
        for id in crate::commands::du_jeu().chain(recettes.iter().flat_map(|r| r.cells.iter().copied()).filter(|c| *c != 0).flat_map(craft::members)) {
            if !faits.contains(&id) && !t.contains_key(&id) && craft::remainder(id).is_none() {
                t.insert(id, if bl::is_block_item(id) { bloc(id as B) } else { Fiche::autre(en_main(id)) });
            }
        }
        // Une recette dont on connait tous les ingredients pese son produit.
        let peser = |t: &HashMap<Id, Fiche>, r: &Recipe| -> Option<Fiche> {
            let mut f = Fiche::default();
            for c in r.cells.iter().filter(|c| **c != 0) {
                f.plus(&ingredient(t, *c)?, 1.0);
            }
            // Le seau vide revient.
            for x in r.cells.iter().filter(|c| **c != 0).filter_map(|c| craft::remainder(*c)) {
                f = f.moins(t.get(&x)?);
            }
            let mut f = f.fois(1.0 / r.n.max(1) as f64).taillee(plafond(r));
            if r.out == bl::VOLT_BLOCK as Id {
                // Le soufre brule est devenu de l'acide : pres de trois kilos dans huit d'eau, comme pour soixante amperes-heures.
                f.de.retain(|x| metal(x.0));
                f.de.push((su::de("acide_sulfurique") as u8, 2.9));
            }
            Some(f)
        };
        let moindre = |a: &Fiche, b: &Fiche| a.metal() < b.metal() - 1e-9 || (a.metal() - b.metal()).abs() < 1e-9 && a.kg < b.kg - 1e-9;
        loop {
            let mut neuves: HashMap<Id, Fiche> = HashMap::new();
            for id in [it::WATER_BUCKET, it::MILK_BUCKET, it::LAVA_BUCKET, it::HACHIMITSU].into_iter().filter(|id| !t.contains_key(id)) {
                if let Some(vase) = craft::remainder(id).and_then(|v| t.get(&v)) {
                    let mut f = vase.clone();
                    f.plus(&Fiche::autre(en_main(id)), 1.0);
                    neuves.insert(id, f);
                }
            }
            for r in recettes.iter().filter(|r| !t.contains_key(&r.out)) {
                let Some(f) = peser(&t, r) else { continue };
                if neuves.get(&r.out).is_none_or(|y| moindre(&f, y)) {
                    neuves.insert(r.out, f);
                }
            }
            for (id, o) in cuits.iter().filter(|c| !t.contains_key(&c.1)) {
                let Some(f) = t.get(id).map(|f| f.fois(0.93)) else { continue };
                if neuves.get(o).is_none_or(|y| moindre(&f, y)) {
                    neuves.insert(*o, f);
                }
            }
            if neuves.is_empty() {
                // Des recettes qui tournent en rond (neuf gemmes font un bloc, un bloc fait neuf gemmes) : on pese la gemme, a la main.
                let reste = |r: &&&Recipe| !t.contains_key(&r.out);
                let main = |r: &&&Recipe| !bl::is_block_item(r.out);
                let seul = |r: &&&Recipe| r.cells.iter().filter(|c| **c != 0).count() == 1;
                let l: Vec<Id> = recettes.iter().filter(reste).filter(main).filter(seul).map(|r| r.out).collect();
                let l = if l.is_empty() { cuits.iter().map(|c| c.1).filter(|o| !t.contains_key(o)).take(1).collect() } else { l };
                let l = if l.is_empty() { recettes.iter().filter(reste).max_by_key(|r| (!bl::is_block_item(r.out), std::cmp::Reverse(r.out))).map(|r| r.out).into_iter().collect() } else { l };
                if l.is_empty() {
                    break;
                }
                neuves.extend(l.into_iter().map(|id| (id, if bl::is_block_item(id) { bloc(id as B) } else { Fiche::autre(en_main(id)) })));
            }
            t.extend(neuves);
        }
        // Un objet a plusieurs recettes : il pese ce que donne la plus maigre.
        for _ in 0..24 {
            let mut change = false;
            let cuisson = cuits.iter().map(|(id, o)| (*o, Some(t[id].fois(0.93)))).collect::<Vec<_>>();
            for (o, f) in recettes.iter().map(|r| (r.out, peser(&t, r))).chain(cuisson).collect::<Vec<_>>() {
                if let Some(f) = f.filter(|f| moindre(f, &t[&o])) {
                    t.insert(o, f);
                    change = true;
                }
            }
            if !change {
                break;
            }
        }
        // Le vert-de-gris ne change rien au poids du cuivre ; la cire non plus.
        use crate::copper as cu;
        t.insert(cu::id(cu::STATUE, 0, false) as Id, Fiche::pure("cuivre", 27.0));
        for forme in 0..cu::FORMS {
            let Some(f) = t.get(&(cu::id(forme, 0, false) as Id)).cloned() else { continue };
            for (age, cire) in (0..cu::AGES).flat_map(|a| [(a, false), (a, true)]) {
                t.insert(cu::id(forme, age, cire) as Id, f.clone());
            }
        }
        t.values_mut().for_each(|f| f.de.sort_by_key(|x| x.0));
        t
    })
}

impl Fiche {
    fn moins(mut self, f: &Fiche) -> Fiche {
        self.kg = (self.kg - f.kg).max(0.0);
        for (k, x) in &f.de {
            if let Some(y) = self.de.iter_mut().find(|y| y.0 == *k) {
                y.1 = (y.1 - x).max(0.0);
            }
        }
        self
    }
}

/// La fiche d'un objet ; celui d'un mod, ou inconnu : None.
pub fn fiche(id: Id) -> Option<&'static Fiche> {
    table().get(&id)
}

/// Les kilos d'un objet ; un mod qui ne dit rien des siens les fait d'un quart de kilo, et ses blocs, de bois.
pub fn kilos(s: &it::Stack) -> f64 {
    if s.id == ap::LOT {
        return crate::lots::masse(s.art);
    }
    if let Some(o) = (s.id == ap::OUVRAGE).then(|| crate::ateliers::connu(s.art)).flatten() {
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
            (it::tool_id(it::SWORD, 2), 1.5, 3.0),
            (it::armor_id(it::BODY, 2), 6.0, 10.0),
            (bl::ANVIL as Id, 25.0, 60.0),
            (it::KUNAI, 0.1, 0.4),
            (it::ARROW, 0.01, 0.6),
            (bl::VOLT_BLOCK as Id, 8.0, 30.0),
            (bl::RAIL as Id, 2.0, 60.0),
            (bl::WIRE as Id, 0.085, 0.1),
            (bl::CHEST as Id, 20.0, 120.0),
        ] {
            assert!((bas..haut).contains(&kg(id)), "{} : {} kg", it::name(id), kg(id));
        }
    }

    /// Aucune recette, aucun four ne cree de matiere : ni un gramme de metal, ni un kilo du reste.
    #[test]
    fn rien_ne_se_cree() {
        let mut fautes = Vec::new();
        for r in craft::du_jeu() {
            // Les choses des contes ont leurs propres lois.
            if crate::fictif::chose(r.out) || r.cells.iter().any(|c| crate::fictif::chose(*c)) {
                continue;
            }
            let mut pire = Fiche::default();
            let mut kg_min = 0.0;
            for c in r.cells.iter().filter(|c| **c != 0) {
                let f = craft::members(*c).into_iter().filter_map(fiche).min_by(|a, b| a.kg.total_cmp(&b.kg)).unwrap();
                pire.plus(f, 1.0);
                kg_min += f.kg;
            }
            let f = fiche(r.out).unwrap().fois(r.n as f64);
            for (k, x) in f.de.iter().filter(|x| metal(x.0)) {
                let avant = pire.de.iter().filter(|y| y.0 == *k).map(|y| y.1).sum::<f64>();
                if *x > avant * 1.0001 + 1e-9 {
                    fautes.push(format!("{} x{} : {x:.3} kg de {} pour {avant:.3}", it::name(r.out), r.n, SUBSTANCES[*k as usize].nom));
                }
            }
            if f.kg > kg_min * 1.001 + 1e-9 {
                fautes.push(format!("{} x{} : {:.2} kg pour {kg_min:.2} : {:?}", it::name(r.out), r.n, f.kg, r.cells.iter().map(|c| it::name(*c)).collect::<Vec<_>>()));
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
        fautes.dedup();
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

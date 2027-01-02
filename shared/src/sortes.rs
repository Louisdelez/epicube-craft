//! De quoi est fait chaque cube, et avec quoi on le paie (docs/plan-fabrication.md). Une **sorte** est une matiere du noyau (le bois,
//! le granite, la laine) et sa nuance : l'objet du jeu dont on la tire (ce bois-ci, cette pierre-la), ou une famille (n'importe quelle
//! planche). Tout se compte en kilos : un objet du sac paie ce qu'il pese, et ce que l'on n'a pas employe revient en **chute**.
use crate::apport as ap;
use crate::blocks::{self as bl, Shape, B};
use crate::craft;
use crate::ishi;
use crate::items::{self as it, Id, Stack};
use crate::usa::dits::dit;
use crate::woods;
use ::science::matieres::{self, matiere, rang, Matiere, Nature};
use ::science::plan::{cube, Corps, Echelle, Forme};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::OnceLock;

#[derive(Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Debug, Default, Serialize, Deserialize)]
pub struct Sorte {
    /// Son rang dans `matieres::MATIERES`.
    pub m: u8,
    /// L'objet, ou la famille d'objets, dont on la tire ; 0 : tout ce qui est de cette matiere.
    pub n: Id,
}

/// Une couche de couleur, de laque ou de cire se compte au metre carre (kg) : un cube de teinture est une peau, pas une masse.
pub const COUCHE: f64 = 0.3;
/// Une ecorce de bouleau : quatre millimetres, l'epaisseur que l'arbre lui a donnee (kg/m2).
const ECORCE: f64 = 2.8;
/// A partir de ce cote (m), un cube est taille dans le bloc tel qu'on le pose : des planches montees sur leur cadre, un verre creux.
const DU_BLOC: f64 = 0.0624;

impl From<&Corps> for Sorte {
    fn from(c: &Corps) -> Sorte {
        Sorte { m: c.matiere, n: nuance_de(c) }
    }
}
/// Un corps ecrit sa nuance sur vingt-quatre bits. Les blocs et les objets des mods ont de plus grands numeros : ils s'y rangent en haut,
/// par leur rang.
const BLOCS_DE_MODS: u32 = 0xE0_0000;
const OBJETS_DE_MODS: u32 = 0xF0_0000;
fn court(n: Id) -> Option<u32> {
    let (bloc, objet) = (crate::mods::MORE_BLOCKS as u32, crate::mods::MORE_ITEMS as u32);
    match n {
        n if n < BLOCS_DE_MODS => Some(n),
        n if n >= objet => (n - objet < 1 << 20).then(|| OBJETS_DE_MODS + n - objet),
        n if n >= bloc => (n - bloc < 1 << 20).then(|| BLOCS_DE_MODS + n - bloc),
        _ => None,
    }
}
/// L'objet dont ce corps est fait ; 0 : sa matiere, quelle qu'en soit la sorte.
pub fn nuance_de(c: &Corps) -> Id {
    match c.sorte() {
        n if n >= OBJETS_DE_MODS => crate::mods::MORE_ITEMS as Id + (n - OBJETS_DE_MODS) as Id,
        n if n >= BLOCS_DE_MODS => crate::mods::MORE_BLOCKS as Id + (n - BLOCS_DE_MODS) as Id,
        n => n as Id,
    }
}
impl Sorte {
    pub fn de(mot: &str, n: Id) -> Sorte {
        Sorte { m: rang(mot).unwrap_or_else(|| panic!("matiere {mot}")), n }
    }
    pub fn matiere(self) -> &'static Matiere {
        matiere(self.m)
    }
    pub fn mot(self) -> &'static str {
        self.matiere().mot
    }
    /// Comment on l'appelle : l'objet dont on la tire, ou sa matiere.
    pub fn nom(self) -> String {
        if self.n == 0 { dit(self.matiere().nom, &[]) } else { craft::need_name(self.n) }
    }
    pub fn corps(self) -> Corps {
        Corps::nuance(self.m, court(self.n).unwrap_or(0))
    }
    /// Ce qui peut manquer sans que l'on y regarde (kg) : un grain de matiere, un millieme de ce que l'on compte a l'objet.
    pub fn grain(self, kg: f64) -> f64 {
        if self.n == 0 { crate::lots::GRAIN } else { crate::lots::GRAIN.min(kg * 1e-3) }
    }
    /// Une piece deja faite se rapporte entiere : un cube, un objet.
    pub fn entiere(self) -> bool {
        self.mot() == "piece"
    }
    /// Une couche, qui se compte a la surface.
    pub fn couche(self) -> bool {
        matches!(self.mot(), "pigment" | "laque")
    }
}

/// Ce que pese un cube de ce corps, large de `pas` (kg).
pub fn kilos_du_cube(pas: u32, c: &Corps) -> f64 {
    let _e = Echelle::de(pas);
    let s = Sorte::from(c);
    if c.forme == Forme::Massif {
        if s.entiere() {
            return utile(s.n).unwrap_or(0.25);
        }
        if s.n == ap::ECORCE_BOULEAU && c.volume() <= 0.25 {
            return ECORCE * cube().powi(2);
        }
        // (Une poudre versee en tas, elle, se compte au volume.)
        if s.couche() && !matches!(::science::taille::TAILLES[c.taille.0 as usize].nom, "Dôme" | "Cône") {
            return (COUCHE * cube().powi(2)).min(c.m().densite * cube().powi(3));
        }
        if s.n != 0 && cube() > DU_BLOC {
            if let Some(kg) = du_bloc(s.n) {
                // (Un bloc monte sur un cadre est leger pour sa taille ; la planche que l'on en scie, elle, est pleine.)
                let kg = if c.entier() { kg } else { kg.min(c.volume() * c.m().densite) };
                return kg * cube().powi(3);
            }
        }
    }
    c.volume() * cube().powi(3) * c.m().densite
}
/// Le metre cube d'un bloc plein (kg) : lui-meme, ou le premier de sa famille.
fn du_bloc(n: Id) -> Option<f64> {
    let id = if craft::is_family(n) { *craft::members(n).first()? } else { n };
    (bl::is_block_item(id) && bl::shape(id as B) == Shape::Cube).then(|| crate::pesee::fiche(id).map(|f| f.kg)).flatten()
}
/// Ce qu'un objet donne de matiere (kg) : son poids, moins le vase qu'on en rend.
pub fn utile(id: Id) -> Option<f64> {
    let id = if craft::is_family(id) { *craft::members(id).first()? } else { id };
    let kg = match crate::pesee::fiche(id) {
        Some(f) => f.kg,
        None if crate::mods::is_mod_item(id) || crate::mods::is_mod_block(id as B) => crate::pesee::kilos(&Stack::new(id, 1)),
        None => return None,
    };
    Some(match craft::remainder(id).and_then(crate::pesee::fiche) {
        Some(vase) if vase.kg < kg => kg - vase.kg,
        _ => kg,
    })
}

// ---- La matiere de chaque objet ----

/// La matiere d'un objet du jeu (son rang) : tous en ont une, et ce que l'on ne sait pas tailler est une piece rapportee.
pub fn matiere_de(id: Id) -> u8 {
    static T: OnceLock<HashMap<Id, u8>> = OnceLock::new();
    let t = T.get_or_init(|| crate::commands::du_jeu().chain(craft::families().iter().copied()).map(|id| (id, rang(mot_de(id)).unwrap_or_else(|| panic!("{}", mot_de(id))))).collect());
    t.get(&id).copied().unwrap_or_else(|| rang(if bl::is_block_item(id) { "granite" } else { "piece" }).unwrap())
}
/// Les bois lourds et durs ; les autres se rangent avec le pin.
fn dur(e: woods::Essence) -> bool {
    e >= woods::PREMIERE && !matches!(woods::neuve(e).map(|n| n.mot), Some("pin_a_longues_aiguilles" | "cypres_chauve" | "tremble" | "pin_ponderosa" | "sapin_de_douglas" | "sequoia_geant" | "sequoia_cotier" | "epicea" | "sapin_blanc" | "meleze" | "arole" | "pin_sylvestre" | "tilleul" | "baobab" | "fromager" | "araucaria" | "cedre" | "genevrier" | "palmier" | "fougere_arborescente" | "kauri" | "aulne"))
        || matches!(e, woods::KUSU | woods::KEYAKI | woods::HIRUGI | woods::SAKURA | woods::KAEDE)
        || woods::is_yomi(e)
}
fn du_bois(e: woods::Essence) -> &'static str {
    if e == woods::TAKE { "bambou" } else if dur(e) { "chene" } else { "pin" }
}
fn mot_de(id: Id) -> &'static str {
    use craft::*;
    match id {
        ANY_PLANKS | ANY_LOG | ANY_WOOD_SLAB => return "pin",
        ANY_STONE => return "granite",
        ANY_COAL => return "charbon",
        ANY_EGG => return "fromage",
        _ if is_family(id) => return woods::of(members(id)[0] as B).map_or("pin", |x| du_bois(x.1)),
        it::VOLT_DUST => return "zinc",
        it::IRON_NUGGET => return "fer",
        it::GOLD_NUGGET => return "or",
        it::COPPER_NUGGET => return "cuivre",
        it::TAMA_SHARD | it::TAMAHAGANE => return "acier",
        it::KOBAN => return "or",
        ap::DOLLAR | ap::FRANC => return "argent",
        ap::MERCURE => return "mercure",
        it::COAL => return "charbon",
        it::CHARCOAL => return "charbon_bois",
        ap::GRAPHITE => return "graphite",
        it::DIAMOND => return "diamant",
        it::FLINT => return "silex",
        it::STICK => return "pin",
        it::LEATHER | ap::CUIR_BISON | ap::FOURRURE => return "cuir",
        it::FEATHER => return "plume",
        it::BONE => return "os",
        it::STRING | it::TSUNA => return "corde",
        it::SPORE => return "propergol",
        it::SNOWBALL => return "neige",
        it::NENDO_BALL => return "argile",
        it::KAWARA_HEN | it::TOKKURI => return "brique",
        it::MITSURO => return "cire",
        it::IO => return "soufre",
        it::WASHI | it::BOOK | ap::PAPIER_CHIFFON => return "papier",
        it::WATER_BUCKET => return "eau",
        it::MILK_BUCKET | ap::LAIT_PLAINE | ap::LAIT_MONTAGNE | ap::LAIT_ALPAGE | ap::PRESURE | ap::FROMAGE => return "fromage",
        it::LAVA_BUCKET => return "basalte",
        it::BOWL => return "pin",
        ap::COTON_FIL | ap::TOILE_CIREE | ap::FIBRE_LIN => return "coton",
        ap::LAINE_NEZ_NOIR => return "laine",
        it::WHEAT_ITEM | ap::GERBE_BLE | ap::FOIN => return "paille",
        ap::PETROLE => return "petrole",
        ap::ASPHALTE => return "bitume",
        ap::SEL | ap::BORAX | ap::PHOSPHATE | ap::POTASSE => return "sel",
        ap::MICA => return "mica",
        ap::KAOLIN => return "argile",
        ap::ECORCE_BOULEAU => return "papier",
        ap::TURQUOISE | ap::EMERAUDE | ap::RUBIS | ap::SAPHIR | ap::OPALE | ap::JADE | ap::AMETHYSTE | ap::TOPAZE | ap::GRENAT | ap::FLUORITE | it::GUNJO | it::PEARL | it::EMBER_CRYSTAL => return "gemme",
        ap::CRISTAL_ROCHE | ap::QUARTZ_FUME | crate::yomi::SEKIEI => return "quartz",
        _ => {}
    }
    if let Some(m) = crate::pesee::METAUX.iter().find(|x| x.0 == id || x.1 as Id == id) {
        return if rang(m.2).is_some_and(|k| matiere(k).nature == Nature::Metal) { m.2 } else { "neodyme" };
    }
    if crate::dyes::dye_color(id).is_some() {
        return "pigment";
    }
    if bl::is_block_item(id) {
        return du_bloc_mot(id as B);
    }
    if id >= ap::ELEMENTS {
        return crate::lots::brut(id).and_then(|(_, c)| crate::lots::matiere(&c)).map_or(if id >= ap::MINERAUX { "gemme" } else { "piece" }, |k| matiere(k).mot);
    }
    if crate::pesee::MINERAIS.iter().any(|x| x.0 == id) {
        return "granite";
    }
    let nom = it::name(id).to_lowercase();
    let dit = |l: &[&str]| l.iter().any(|m| nom.contains(m));
    if it::meal(id).is_some() || dit(&["graine", "grains", "semoule", "farine", "soja", "riz", "thé", "the seche", "chocolat", "cacao", "kakao", "fève", "safran", "sirop", "houblon", "gentiane", "kabu", "huile", "seau de sève"]) {
        return if dit(&["viande", "bœuf", "boeuf", "porc", "saba", "sake", "usagi", "mouton", "volaille", "poulet", "tori", "dinde", "bison", "alligator", "homard", "crabe", "palourde", "saucisse", "jambon", "saumon", "poisson", "achigan", "truite", "perche", "gibier", "poitrine", "travers", "fugu", "oeil", "chair", "ika"]) {
            "chair"
        } else if dit(&["fromage", "oeuf", "œuf", "tamago", "pâte molle", "meule", "caillé", "lait empr"]) {
            "fromage"
        } else if dit(&["graine", "grains", "semoule", "farine", "soja", "riz", "manoomin", "edamame", "haricot"]) {
            "grain"
        } else if dit(&["pain", "pâte", "biscuit", "tresse", "bagel", "mochi", "galette"]) {
            "pate"
        } else if dit(&["sirop", "miel", "hachimitsu", "kuromitsu", "chocolat", "cacao", "kakao", "sucre", "sève"]) {
            "sucre"
        } else if dit(&["huile", "beurre", "graisse"]) {
            "huile"
        } else {
            "vegetal"
        };
    }
    if dit(&["écaille", "coquille", "corne", "manche de kama"]) {
        "corne"
    } else if dit(&["peau d'usagi", "cuir"]) {
        "cuir"
    } else if dit(&["éclat", "cristal"]) {
        "quartz"
    } else if dit(&["encre"]) {
        "pigment"
    } else if dit(&["brique", "renga"]) {
        "brique"
    } else if dit(&["fibre", "toile"]) {
        "coton"
    } else {
        "piece"
    }
}
fn du_bloc_mot(b: B) -> &'static str {
    use crate::dyes as dy;
    use crate::props as pr;
    if let Some((forme, e)) = woods::of(b) {
        return if forme == woods::LEAVES || forme == woods::SAPLING { "feuillage" } else { du_bois(e) };
    }
    if dy::wool_any(b).is_some() || dy::carpet_color(b).is_some() || dy::futon_color(b).is_some() || dy::banner_any(b).is_some() {
        return "laine";
    }
    if dy::is_glass(b) || dy::is_pane(b) {
        return "verre";
    }
    if dy::terracotta_color(b).is_some() || dy::glazed_color(b).is_some() {
        return "brique";
    }
    if dy::powder_color(b).is_some() || dy::concrete_any(b).is_some() {
        return "platre";
    }
    if crate::copper::of(b).is_some() {
        return "cuivre";
    }
    if let Some((f, _)) = ishi::of(b) {
        let k = ishi::FAMS[f].key;
        let dit = |l: &[&str]| l.iter().any(|m| k.contains(m));
        return if ishi::FAMS[f].bois {
            "pin"
        } else if dit(&["urushi"]) {
            "laque"
        } else if dit(&["tole", "fer_du"]) {
            "fer"
        } else if dit(&["cuivre"]) {
            "cuivre"
        } else if dit(&["adobe", "brique_", "tuile", "doro", "renga", "terre_cuite", "metro"]) {
            "brique"
        } else if dit(&["ardoise"]) {
            "ardoise"
        } else if dit(&["calcaire", "marbre", "hokai"]) {
            "calcaire"
        } else if dit(&["sagan", "gres", "molasse", "oya_ishi"]) {
            "gres"
        } else if dit(&["basalte", "gabbro", "peridotite", "sumi_ishi"]) {
            "basalte"
        } else if dit(&["beton"]) {
            "beton"
        } else if dit(&["stuc", "platre", "crepi", "sgraffito"]) {
            "platre"
        } else if dit(&["sekiei", "ryugu", "jade", "celestes"]) {
            "quartz"
        } else {
            "granite"
        };
    }
    match b {
        bl::GLASS | bl::SHOJI => return "verre",
        bl::ICE => return "glace",
        bl::SNOW | bl::SNOW_BLOCK => return "neige",
        bl::OBSIDIAN => return "obsidienne",
        bl::BASALT => return "basalte",
        bl::STALACTITE => return "calcaire",
        bl::BRICK | ap::CATELLES => return "brique",
        bl::NENDO => return "argile",
        bl::SAND | bl::AKASUNA | bl::SOUL_SAND | bl::GRAVEL => return "sable",
        bl::WOOL => return "laine",
        bl::WARA => return "paille",
        bl::BONE_BLOCK => return "os",
        bl::COAL_BLOCK => return "charbon",
        bl::DIAMOND_BLOCK => return "diamant",
        bl::BAMBOO => return "bambou",
        bl::VERMILION => return "pin",
        ap::CROUTE_SEL => return "sel",
        ap::SABLE_CORAIL => return "calcaire",
        ap::NAPPE_PETROLE => return "petrole",
        ap::GYPSE | ap::SABLE_GYPSE => return "platre",
        _ => {}
    }
    match pr::props(b).map_or(pr::T_AUCUN, |p| p.tool) {
        pr::T_PIOCHE => "granite",
        pr::T_PELLE => "terre",
        pr::T_HACHE => "pin",
        pr::T_HOUE => "feuillage",
        _ if matches!(bl::shape(b), Shape::Cross | Shape::Flat | Shape::Vine | Shape::Leaf | Shape::Bush | Shape::Bamboo | Shape::Pod | Shape::Thin | Shape::Mat | Shape::MossyMat) => "feuillage",
        _ if crate::items::meal(b as Id).is_some() => "vegetal",
        _ => "granite",
    }
}

// ---- Ce qui paie quoi ----

/// Ce que vaut un objet reduit a sa matiere : un bloc de charbon est du charbon, une planche de sugi est du sugi. Une chose faite
/// d'une seule matiere que l'on sait retailler (pierre, bois, verre, gemme) vaut cette matiere.
pub fn racine(id: Id) -> Id {
    let pas = |id: Id| -> Option<Id> {
        if bl::is_block_item(id) {
            if let Some((_, e)) = woods::of(id as B).filter(|x| woods::LOG_FORMS.contains(&x.0) || woods::is_planks(id as B)) {
                return Some(woods::log(e) as Id);
            }
        }
        match crate::modeles::de(id)?.cout[..] {
            [(s, _)] if s.n != 0 && !craft::is_family(s.n) && s.matiere().retaille() => Some(s.n),
            _ => None,
        }
    };
    // La gemme se tire du bloc, le bloc se fait de gemmes : de ceux qui tournent en rond, le premier parle pour tous.
    let mut vus = vec![id];
    while let Some(n) = pas(*vus.last().unwrap()) {
        if let Some(k) = vus.iter().position(|v| *v == n) {
            return *vus[k..].iter().min().unwrap();
        }
        vus.push(n);
    }
    *vus.last().unwrap()
}
/// La chose dont on tire un pigment : elle-meme, ou ce dont elle est le bloc.
fn source(id: Id) -> Option<Id> {
    [id, racine(id)].into_iter().find(|s| crate::dyes::couleur_de(*s).is_some())
}
/// Ce que cet objet donne de cette nuance (kg) : tout ce qu'il pese, ou, d'une fleur, d'une encre, le pigment qu'elle porte.
fn donne(n: Id, id: Id) -> Option<f64> {
    let kg = utile(id)?;
    if crate::dyes::dye_color(n).is_none() || crate::dyes::dye_color(id).is_some() {
        return Some(kg);
    }
    let s = source(id)?;
    let blocs = (kg / utile(s).filter(|x| *x > 0.0)?).round().max(1.0);
    Some(kg.min(utile(n)? * crate::dyes::combien(s) * blocs))
}
/// Cet objet paie-t-il cette nuance ?
pub fn nuance(n: Id, id: Id) -> bool {
    if craft::fits(n, id) {
        return true;
    }
    // Un pigment se tire de tout ce qui a sa couleur.
    if let Some(c) = crate::dyes::dye_color(n) {
        return source(id).is_some_and(|s| crate::dyes::couleur_de(s) == Some(c));
    }
    // Une feuille est une feuille, de murier ou de chiffon ; une fibre a filer, une fibre, de coton ou de lin.
    if [n, id].iter().all(|x| matches!(*x, it::WASHI | ap::PAPIER_CHIFFON)) || [n, id].iter().all(|x| matches!(*x, ap::COTON_FIL | ap::FIBRE_LIN)) {
        return true;
    }
    // De la viande cuite : du boeuf, du porc, du bison ou du gibier.
    if n == it::COOKED_MEAT && matches!(id, ap::BOEUF_GRILLE | ap::PORC_GRILLE | ap::BISON_GRILLE | ap::GIBIER_GRILLE) {
        return true;
    }
    if craft::is_family(n) {
        // Un tronc se debite en planches ; toute planche, tout tronc est du bois.
        let bois = |id: Id| bl::is_block_item(id) && woods::of(id as B).is_some_and(|x| woods::LOG_FORMS.contains(&x.0) || woods::is_planks(id as B));
        return match n {
            craft::ANY_PLANKS | craft::ANY_LOG | craft::ANY_WOOD_SLAB => bois(id) || id == it::STICK,
            craft::ANY_STONE => craft::members(n).contains(&racine(id)),
            _ => craft::members(n).first().is_some_and(|m| bois(id) && racine(*m) == racine(id)),
        };
    }
    racine(n) == racine(id)
}

/// Les kilos de cette sorte que donne UN de ces objets (un lot, une chute : tout ce qu'il pese) ; None s'il n'en est pas.
pub fn vaut(s: Sorte, st: &Stack) -> Option<f64> {
    if let Some((id, kg)) = chute(st) {
        return (s.n != 0 && nuance(s.n, id) || s.n == 0 && de_matiere(s.m, id)).then_some(kg);
    }
    if s.n != 0 {
        return (st.id != ap::LOT && nuance(s.n, st.id)).then(|| donne(s.n, st.id)).flatten();
    }
    crate::science::vaut(s.m, st).or_else(|| (st.id != ap::LOT && de_matiere(s.m, st.id)).then(|| utile(st.id)).flatten())
}
/// Un objet brut de cette matiere, sans egard a sa nuance. Le bois est du bois ; un objet deja fabrique ne se retaille que s'il est
/// d'une seule matiere.
fn de_matiere(m: u8, id: Id) -> bool {
    if matiere(m).mot == "piece" || id == ap::OUVRAGE || id == ap::PIECE as Id {
        return false;
    }
    let bois = |k: u8| matches!(matiere(k).mot, "pin" | "chene");
    let meme = |k: u8| k == m || bois(k) && bois(m);
    match crate::modeles::de(id) {
        // Un fil de coton, un silex : d'une seule chose, et de cette matiere-la. Le metal, lui, se refond.
        Some(x) => matches!(x.cout[..], [(s, _)] if meme(s.m) && s.matiere().retaille() || matiere_de(id) == m && matiere(m).nature != Nature::Metal),
        None => meme(matiere_de(id)),
    }
}

// ---- Les chutes ----

/// Une chute : ce qui reste d'un objet entame. Sa parure dit de quoi (24 bits) et combien de grammes (24 bits).
pub fn chute(st: &Stack) -> Option<(Id, f64)> {
    (st.id == ap::CHUTE && st.art >> 24 != 0).then(|| ((st.art >> 24 & 0xFF_FFFF) as Id, (st.art & 0xFF_FFFF) as f64 * 1e-3))
}
pub fn en_chute(id: Id, kg: f64) -> Option<Stack> {
    let g = (kg * 1e3).round().clamp(0.0, 0xFF_FFFF as f64) as u64;
    if g == 0 || id >= 1 << 24 {
        return None;
    }
    // Reste-t-il l'objet entier ? Alors c'est lui.
    if utile(id).is_some_and(|un| (kg - un).abs() < 5e-4 * un) && craft::remainder(id).is_none() {
        return Some(Stack::new(id, 1));
    }
    Some(Stack { art: (id as u64) << 24 | g, ..Stack::new(ap::CHUTE, 1) })
}
/// Reunit deux chutes de la meme chose ; ce qui fait des objets entiers le redevient (rendu a part).
pub fn reunir(a: &Stack, b: &Stack) -> Option<(Option<Stack>, Option<Stack>)> {
    let ((x, p), (y, q)) = (chute(a)?, chute(b)?);
    if x != y {
        return None;
    }
    let kg = p + q;
    let un = utile(x).filter(|_| craft::remainder(x).is_none()).unwrap_or(f64::MAX);
    let n = ((kg + 5e-4) / un).floor().min(it::max_stack(x) as f64);
    Some((en_chute(x, kg - n * un), (n >= 1.0).then(|| Stack::new(x, n as u8))))
}

/// Paie ces sortes, au kilo : d'abord les lots et les chutes, puis les objets entiers, du plus leger au plus lourd ; rend les chutes et
/// les vases vides. S'il en manque, rien n'est pris, et l'on dit quoi.
pub fn payer(inv: &mut [Option<Stack>], voulu: Vec<(Sorte, f64)>) -> Result<Vec<Stack>, Vec<(Sorte, f64)>> {
    let mut neuf = inv.to_vec();
    let (mut manque, mut rendus) = (Vec::new(), Vec::new());
    // Ce qui est nomme passe avant ce qui prend n'importe quoi de sa matiere.
    let mut voulu = voulu;
    voulu.sort_by_key(|x| (x.0.n == 0, craft::is_family(x.0.n)));
    for (s, mut kg) in voulu {
        let assez = s.grain(kg);
        let mut l: Vec<(bool, f64, usize)> = neuf.iter().enumerate().filter_map(|(i, x)| {
            let x = x.as_ref()?;
            Some((x.id != ap::LOT && x.id != ap::CHUTE, vaut(s, x)?, i))
        }).collect();
        l.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap());
        for (entier, un, i) in l {
            if kg <= assez || un <= 0.0 {
                continue;
            }
            let Some(st) = neuf[i] else { continue };
            if !entier {
                let pris = kg.min(un);
                kg -= pris;
                neuf[i] = if st.id == ap::LOT { crate::lots::objet(crate::lots::cle_de(st.art), un - pris) } else { chute(&st).and_then(|(id, _)| en_chute(id, un - pris)) };
                continue;
            }
            let pris = ((kg / un - 1e-9).ceil().max(1.0) as u32).min(st.n as u32);
            kg -= pris as f64 * un;
            neuf[i] = (st.n as u32 > pris).then(|| Stack { n: st.n - pris as u8, ..st });
            // (Une piece entiere s'emploie avec son vase.)
            if let Some(vase) = craft::remainder(st.id).filter(|_| !s.entiere()) {
                rendus.push(Stack::new(vase, pris as u8));
            }
            if kg < 0.0 {
                let lot = crate::lots::brut(st.id).filter(|(k, c)| (k - un).abs() < 1e-9 && s.matiere().nature == Nature::Metal && crate::lots::convient(c, s.m));
                rendus.extend(match lot {
                    Some((_, c)) => crate::lots::objet(crate::lots::apprendre((*c).clone()), -kg),
                    None => en_chute(st.id, -kg),
                });
                kg = 0.0;
            }
        }
        // Le pigment qui manque se mele de deux autres.
        if kg > assez && meler(&mut neuf, s, kg, &mut rendus) {
            continue;
        }
        if kg > assez {
            manque.push((s, kg));
        }
    }
    if manque.is_empty() {
        inv.copy_from_slice(&neuf);
        Ok(rendus)
    } else {
        Err(manque)
    }
}
/// La couleur qu'est cette sorte, si c'est un pigment.
fn pigment(s: Sorte) -> Option<u8> {
    crate::dyes::dye_color(s.n)
}
/// Fait ce pigment de deux autres, moitie-moitie : du rouge et du jaune font de l'orange.
fn meler(inv: &mut Vec<Option<Stack>>, s: Sorte, kg: f64, rendus: &mut Vec<Stack>) -> bool {
    use crate::dyes::{dye, mix, COUNT};
    let Some(c) = pigment(s) else { return false };
    (0..COUNT).flat_map(|a| (a + 1..COUNT).map(move |b| (a, b))).filter(|(a, b)| mix(*a, *b) == Some(c)).any(|(a, b)| {
        let mut essai = inv.clone();
        let Ok(r) = payer(&mut essai, [a, b].map(|x| (Sorte { n: dye(x), ..s }, kg / 2.0)).to_vec()) else { return false };
        *inv = essai;
        rendus.extend(r);
        true
    })
}
/// Peut-on avoir de cette sorte, avec les choses que voici ? Un pigment se mele aussi.
pub fn trouvable(s: Sorte, a: &impl Fn(Id) -> bool) -> bool {
    let direct = |s: Sorte| fournisseurs(s).iter().any(|x| a(x.0));
    direct(s) || pigment(s).is_some_and(|c| crate::dyes::parts(c).iter().any(|p| (0..crate::dyes::COUNT).filter(|k| p[*k as usize] > 0.0).all(|k| direct(Sorte { n: crate::dyes::dye(k), ..s }))))
}
/// Les objets du jeu qui donnent cette sorte, et les kilos de chacun.
pub fn fournisseurs(s: Sorte) -> std::sync::Arc<Vec<(Id, f64)>> {
    if let Some(l) = FOURNISSEURS.lock().unwrap_or_else(|e| e.into_inner()).as_ref().and_then(|t| t.get(&s)) {
        return l.clone();
    }
    let l = std::sync::Arc::new(crate::commands::all_items().into_iter().filter_map(|id| Some((id, vaut(s, &Stack::new(id, 1))?))).filter(|x| x.1 > 0.0).collect::<Vec<_>>());
    FOURNISSEURS.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_default().insert(s, l.clone());
    l
}
type Fournisseurs = std::collections::HashMap<Sorte, std::sync::Arc<Vec<(Id, f64)>>>;
static FOURNISSEURS: std::sync::Mutex<Option<Fournisseurs>> = std::sync::Mutex::new(None);
/// D'autres mods : les objets du jeu ne sont plus les memes.
pub(crate) fn oublier() {
    *FOURNISSEURS.lock().unwrap_or_else(|e| e.into_inner()) = None;
}
/// Ce que le sac a de cette sorte (kg).
pub fn dans_le_sac(inv: &[Option<Stack>], s: Sorte) -> f64 {
    let tel_quel = |s: Sorte| -> f64 { inv.iter().flatten().filter_map(|x| Some(vaut(s, x)? * if x.id == ap::LOT || x.id == ap::CHUTE { 1.0 } else { x.n as f64 })).sum() };
    let Some(c) = pigment(s) else { return tel_quel(s) };
    // Et ce que l'on peut en meler.
    let l: Vec<f64> = (0..crate::dyes::COUNT).map(|k| tel_quel(Sorte { n: crate::dyes::dye(k), ..s })).collect();
    l[c as usize] + crate::dyes::parts(c).iter().map(|p| p.iter().zip(&l).filter(|x| *x.0 > 0.0).map(|(p, a)| a / p).fold(f64::MAX, f64::min)).fold(0.0, f64::max)
}
/// Toutes les matieres que l'on peut choisir a l'atelier.
pub fn matieres_du_choix() -> impl Iterator<Item = u8> {
    (1..matieres::MATIERES.len() as u8).filter(|k| matiere(*k).mot != "piece")
}
/// Le cube que donne cette pile : la matiere pure, ou la nuance de l'objet.
pub fn du_stack(st: &Stack) -> Option<Corps> {
    if st.id == ap::LOT {
        let m = crate::lots::matiere(&*crate::lots::compo(st.art)?)?;
        return Some(Corps::massif(m));
    }
    let id = chute(st).map_or(st.id, |c| c.0);
    let m = matiere_de(id);
    if utile(id)? <= 0.0 {
        return None;
    }
    Some(if matiere(m).nature == Nature::Metal && de_matiere(m, id) { Corps::massif(m) } else { Sorte { m, n: racine(id) }.corps() })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Qui arrive les mains vides peut faire sa premiere hache et sa premiere pioche : ce qu'il leur faut se ramasse sans outil.
    #[test]
    fn on_commence_a_mains_nues() {
        let mains: Vec<Stack> = [bl::GRAVEL, bl::DIRT, bl::GRASS, bl::SAND, bl::TALLGRASS, bl::LEAVES]
            .into_iter()
            .filter(|b| it::a_mains_nues(*b, 0))
            .flat_map(|b| {
                let mut rng = crate::util::Rng::new(5);
                (0..8).flat_map(move |_| [it::drops(b, 0, &mut rng), it::cailloux(b, &mut rng).into_iter().collect()].concat()).collect::<Vec<_>>()
            })
            .collect();
        for (k, t) in [(it::AXE, 1), (it::PICK, 1)] {
            let m = crate::modeles::de(it::tool_id(k, t)).expect("un schema");
            for (s, kg) in &m.cout {
                let la: f64 = mains.iter().filter_map(|st| Some(vaut(*s, st)? * st.n as f64)).sum();
                println!("{} : {} {kg:.2} kg ; ramasse {la:.2} kg", m.nom(), s.nom());
                assert!(la >= *kg, "{} : il manque de quoi trouver {}", m.nom(), s.nom());
            }
        }
    }

    /// Du rouge et du jaune font de l'orange, au poids ; et toute fleur rouge donne du rouge.
    #[test]
    fn les_pigments_se_melent() {
        use crate::dyes::{self as dy, dye};
        let p = |c: u8| Sorte::de("pigment", dye(c));
        let mut sac = vec![Some(Stack::new(bl::FLOWER as Id, 4)), Some(Stack::new(crate::flowers::TANPOPO as Id, 4)), None];
        let (rouge, jaune) = (dans_le_sac(&sac, p(dy::RED)), dans_le_sac(&sac, p(dy::YELLOW)));
        let tient = dans_le_sac(&sac, p(dy::ORANGE));
        assert!(rouge > 0.0 && (tient - 2.0 * rouge.min(jaune)).abs() < 1e-6, "{tient}");
        assert!(payer(&mut sac.clone(), vec![(p(dy::BLUE), 0.1)]).is_err());
        assert!(payer(&mut sac, vec![(p(dy::ORANGE), tient * 0.99)]).is_ok());
        assert!(dans_le_sac(&sac, p(dy::RED)) < 0.02 * rouge);
        // Une fleur donne une teinture, une poche d'encre aussi, si lourde qu'elle soit.
        for (quoi, c) in [(bl::FLOWER as Id, dy::RED), (it::INK_SAC, dy::BLACK), (it::GUNJO, dy::BLUE)] {
            let n = vaut(p(c), &Stack::new(quoi, 1)).unwrap() / utile(dye(c)).unwrap();
            assert!((0.99..1.01).contains(&n), "{} : {n}", it::name(quoi));
        }
        // Le violet et le rose font du magenta ; chacun se mele a son tour.
        let a = [bl::FLOWER as Id, it::GUNJO, it::BONE];
        assert!(trouvable(p(dy::MAGENTA), &|id| a.contains(&id)) && !trouvable(p(dy::GREEN), &|id| a.contains(&id)));
    }
    /// Un tas de cubes rouges et jaunes, bati a la main, est une teinture orange.
    #[test]
    fn un_tas_bati_de_deux_pigments_en_fait_un_troisieme() {
        use crate::dyes::{self as dy, dye};
        let mut o = crate::modeles::de(dye(dy::ORANGE)).unwrap().ouvrage();
        let [a, b] = [dy::RED, dy::YELLOW].map(|c| o.numero(Sorte::de("pigment", dye(c)).corps()).unwrap() - 1);
        o.corps.remove(0);
        o.cases.iter_mut().filter(|n| **n != 0).enumerate().for_each(|(k, n)| *n = if k % 2 == 0 { a } else { b });
        assert_eq!(crate::modeles::reconnaitre(&o).map(|m| m.id), Some(dye(dy::ORANGE)));
    }
}

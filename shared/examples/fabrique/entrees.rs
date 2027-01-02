//! Ce que lit la fabrique : le devis (ce que chaque objet du jeu demandait), les modeles en volume des objets, les textures.
use shared::apport as ap;
use shared::blocks::{self as bl, Shape, Tile, B};
use shared::craft;
use shared::items::{self as it, Id};
use shared::sortes::{matiere_de, utile, Sorte};
use std::collections::{BTreeMap, HashMap};

pub type Col = [f32; 3];
pub type Dessin = Vec<Option<Col>>;

pub struct Devis {
    pub id: Id,
    pub nom: String,
    pub kg: f64,
    pub n: u32,
    pub w: usize,
    pub cells: Vec<Id>,
}
/// Une boite d'un modele : centre, taille (seiziemes), rotation, couleurs, motif.
#[derive(Clone)]
pub struct Boite {
    pub c: [f32; 3],
    pub s: [f32; 3],
    pub q: [f32; 4],
    pub col: Col,
    pub motif: String,
}
pub struct Entrees {
    pub devis: BTreeMap<Id, Devis>,
    pub kits: HashMap<Id, Vec<Boite>>,
    pub tuiles: HashMap<Tile, Dessin>,
    /// Ce dont une chose est vraiment faite, quand son image le dirait mal.
    pub vrais: HashMap<Id, crate::vrais::Vrai>,
}
fn hexa(s: &str) -> Col {
    let v = u32::from_str_radix(s, 16).unwrap();
    [(v >> 16 & 255) as f32, (v >> 8 & 255) as f32, (v & 255) as f32]
}
pub fn lire(dir: &std::path::Path) -> Entrees {
    let t = |n: &str| std::fs::read_to_string(dir.join(n)).unwrap_or_else(|e| panic!("{n} : {e}"));
    let mut devis = BTreeMap::new();
    for l in t("recettes2.txt").lines().filter(|l| l.starts_with("R ")) {
        let p: Vec<&str> = l[2..].split(" | ").collect();
        let (forme, cells) = p[5].split_once(':').unwrap();
        let f: Vec<usize> = forme.trim_end_matches('s').split('x').map(|x| x.parse().unwrap()).collect();
        let id: Id = p[0].parse().unwrap();
        devis.insert(id, Devis { id, nom: it::name(id), kg: p[3].parse().unwrap(), n: f[0] as u32, w: f[1], cells: cells.split(',').map(|x| x.parse().unwrap()).collect() });
    }
    let mut kits: HashMap<Id, Vec<Boite>> = HashMap::new();
    let mut id = 0;
    for l in t("objets3d.txt").lines() {
        let p: Vec<&str> = l.split(' ').collect();
        if p[0] == "B" {
            id = p[1].parse().unwrap();
            kits.insert(id, Vec::new());
            continue;
        }
        let f: Vec<f32> = p[..10].iter().map(|x| x.parse().unwrap()).collect();
        let (a, b) = (hexa(p[10]), hexa(p[11]));
        kits.get_mut(&id).unwrap().push(Boite { c: [f[0], f[1], f[2]], s: [f[3], f[4], f[5]], q: [f[6], f[7], f[8], f[9]], col: std::array::from_fn(|k| a[k] * 0.75 + b[k] * 0.25), motif: p[12].into() });
    }
    let mut tuiles = HashMap::new();
    for l in t("tuiles.txt").lines() {
        let (k, d) = l.split_once(' ').unwrap();
        tuiles.insert(k.parse().unwrap(), (0..256).map(|i| &d[i * 6..i * 6 + 6]).map(|x| (x != "......").then(|| hexa(x))).collect());
    }
    let mut e = Entrees { devis, kits, tuiles, vrais: HashMap::new() };
    e.vrais = crate::vrais::lire(&t("vrais.txt"), &e);
    e
}
pub fn moyenne(d: &Dessin) -> Col {
    let (mut s, mut n) = ([0.0; 3], 0.001);
    for c in d.iter().flatten() {
        n += 1.0;
        (0..3).for_each(|k| s[k] += c[k]);
    }
    s.map(|x| x / n)
}

/// Un ingredient, ramene a ce qui se taille ou se pose : sa sorte, ses kilos et son compte pour UN objet, sa couleur.
#[derive(Clone, Debug)]
pub struct Ingr {
    pub s: Sorte,
    pub kg: f64,
    pub compte: f64,
    pub id: Id,
    pub col: Col,
}

impl Entrees {
    pub fn couleur(&self, id: Id) -> Col {
        let id = if craft::is_family(id) { craft::members(id)[0] } else { id };
        if let Some(l) = self.kits.get(&id) {
            let (mut s, mut n) = ([0.0; 3], 0.001);
            for b in l {
                let v = b.s[0] * b.s[1] + b.s[1] * b.s[2] + b.s[0] * b.s[2];
                n += v;
                (0..3).for_each(|k| s[k] += b.col[k] * v);
            }
            return s.map(|x| x / n);
        }
        self.tuiles.get(&it::icon(id)).map_or([128.0; 3], moyenne)
    }
    /// Une matiere que l'on prepare d'abord, puis que l'on emploie telle quelle : des planches, de la laine teinte, du papier, un pain.
    pub fn matiere_premiere(&self, id: Id) -> bool {
        if !self.devis.contains_key(&id) {
            return true;
        }
        if bl::is_block_item(id) {
            use shared::{dyes as dy, ishi, woods};
            let b = id as B;
            return bl::shape(b) == Shape::Cube
                && (woods::of(b).is_some() || ishi::of(b).is_some() || shared::copper::of(b).is_some() || dy::wool_any(b).is_some() || dy::is_glass(b) || dy::terracotta_color(b).is_some() || dy::powder_color(b).is_some() || dy::concrete_any(b).is_some()
                    || matches!(b, ap::CATELLES | bl::BRICK | bl::COAL_BLOCK | bl::SNOW_BLOCK | bl::WARA | bl::DIAMOND_BLOCK));
        }
        let mot = shared::science::matieres::matiere(matiere_de(id)).mot;
        shared::dyes::dye_color(id).is_some()
            || (it::meal(id).is_some() && mot != "piece")
            || matches!(mot, "papier" | "corde" | "coton" | "laine" | "cuir" | "grain" | "pate" | "sucre" | "huile" | "propergol" | "cire" | "plume" | "os" | "gemme" | "quartz" | "diamant" | "soufre" | "sel" | "bitume" | "argile" | "brique")
    }
    /// De quoi est fait un de ces objets, de proche en proche.
    pub fn resoudre(&self, id: Id, bloc: bool, fond: u8) -> Vec<Ingr> {
        let col = self.couleur(id);
        let un = |m: &str, n: Id, kg: f64| vec![Ingr { s: Sorte::de(m, n), kg, compte: 1.0, id, col }];
        let mot = shared::science::matieres::matiere(matiere_de(id)).mot;
        let kg = utile(id).unwrap_or(0.25);
        match id {
            it::STICK => return un("pin", craft::ANY_PLANKS, 0.4),
            it::WATER_BUCKET => return un("eau", 0, 10.0),
            // L'encre est un pigment noir, d'ou qu'il vienne.
            it::INK_SAC => return un("pigment", shared::dyes::dye(shared::dyes::BLACK), 0.3),
            it::MITSURO if bloc => return un("laque", id, kg),
            // Un mouvement se monte d'abord, seul, sous la loupe ; une batte se tourne avant de se laquer.
            ap::MOUVEMENT | ap::BATTE | ap::ROUAGE | ap::RESSORT | ap::ECHAPPEMENT | ap::COR_POSTILLON | it::MOCHI | it::TOKKURI | it::BOWL | it::BUCKET | it::HOIBAN => return un("piece", id, kg),
            _ if id == ap::PYLONE as Id => return un("piece", id, kg),
            it::STRING | it::TSUNA => return un("corde", it::STRING, kg),
            _ => {}
        }
        // Un essence neuve n'a pas de famille assez courte pour s'ecrire : son tronc la dit.
        if craft::is_family(id) && id >= 1 << 24 {
            return un(mot, craft::members(id)[0], kg);
        }
        if craft::is_family(id) {
            return un(mot, id, kg);
        }
        let metal = shared::pesee::METAUX.iter().any(|x| x.0 == id || x.1 as Id == id) || matches!(id, it::IRON_NUGGET | it::GOLD_NUGGET | it::COPPER_NUGGET | it::VOLT_DUST);
        if metal {
            return un(mot, 0, kg);
        }
        if id == it::TAMAHAGANE {
            return un("acier", id, kg);
        }
        if fond == 0 || self.matiere_premiere(id) {
            // Un objet de metal deja fait (une lanterne ternie) s'emploie d'une piece : il ne se retaille pas.
            let fait = shared::science::matieres::matiere(matiere_de(id)).nature == shared::science::matieres::Nature::Metal && !(bl::is_block_item(id) && bl::shape(id as B) == Shape::Cube);
            return un(if fait { "piece" } else { mot }, id, kg);
        }
        let d = &self.devis[&id];
        let mut l = self.ingredients(d, bloc, fond - 1);
        // Un objet compose pese ce qu'il pese : ses parts s'y rapportent.
        let tout: f64 = l.iter().map(|x| x.kg).sum();
        if tout > 1.3 * d.kg {
            l.iter_mut().for_each(|x| x.kg *= d.kg / tout);
        }
        l
    }
    pub fn ingredients(&self, d: &Devis, bloc: bool, fond: u8) -> Vec<Ingr> {
        // Une teinture est un petit tas de son pigment : la fleur, l'encre, la racine dont on le tire se choisit en le payant.
        if shared::dyes::dye_color(d.id).is_some() {
            return vec![Ingr { s: Sorte::de("pigment", d.id), kg: 0.16, compte: 1.0, id: d.id, col: self.couleur(d.id) }];
        }
        let mut l: Vec<Ingr> = Vec::new();
        // Un gabarit se copie en le regardant : il ne se met pas dans sa copie.
        for c in d.cells.iter().filter(|c| **c != 0 && **c != d.id) {
            for mut x in self.resoudre(*c, bloc, fond) {
                x.kg /= d.n as f64;
                x.compte /= d.n as f64;
                match l.iter_mut().find(|y| y.s == x.s) {
                    Some(y) => {
                        y.kg += x.kg;
                        y.compte += x.compte;
                    }
                    None => l.push(x),
                }
            }
        }
        // Le sel sale : un sac de sel n'entre pas tout entier dans un pain.
        let reste: f64 = l.iter().filter(|x| x.s.mot() != "sel").map(|x| x.kg).sum();
        if reste > 0.0 {
            l.iter_mut().filter(|x| x.s.mot() == "sel").for_each(|x| x.kg = x.kg.min(0.02 * reste));
        }
        // Une pate se mouille, elle ne se noie pas : un seau de lait y verse son verre.
        let farine: f64 = l.iter().filter(|x| x.s.mot() == "grain").map(|x| x.kg).sum();
        if farine > 0.0 && shared::science::matieres::matiere(matiere_de(d.id)).mot == "pate" {
            l.iter_mut().filter(|x| x.s.mot() == "fromage").for_each(|x| x.kg = x.kg.min(0.6 * farine));
        }
        l
    }
}

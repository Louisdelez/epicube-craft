//! Les dix-huit petits lieux de la Suisse (lot G7) : ce qu'on trouve au bord du chemin, entre deux villages. Le moteur
//! est celui de tous les pays (`crate::haltes`) ; ici, les batiments et leurs contrees.
use super::bourgs::{b, cabane_d_alpage, chateau_sur_l_eau, grenier, toit_doux, Chalet, COFFRE};
use super::coffres::{COFFRE_CHATEAU, COFFRE_REFUGE};
use super::contrees::*;
use crate::apport::*;
use crate::blocks::*;
use crate::gen::{Pays, Seed};
use crate::haichi::{Set, Spread};
use crate::haltes::{Halte, Pose, Semis, Terrain};
use crate::ishi::GNEISS;
use crate::ishi::*;
use crate::trade::profession_of_site;
use crate::usa::bourgs::{echelle, meuble, moulin_a_eau, Style};
use crate::usa::haltes::{disque, tamponner};
use crate::util::hash;
use crate::villages::{forme, Lampe, Maquette, Sorte, Village, MX, MZ, X, Z};
use crate::woods as w;
use std::rc::Rc;

const fn halte(mot: &'static str, nom: &'static str, contrees: &'static [Pays], pose: Pose, batir: fn(u32, i32) -> Rc<Maquette>) -> Halte {
    Halte { mot, sorte: Sorte { nom, contrees, part: 1, rue: [GRAVEL, GRAVEL], lampe: Lampe::Aucune, marche: None, plat: None, nation: false, batir: |_| {} }, pose, batir }
}

/// On en ajoute a la fin.
pub static HALTES: &[Halte] = &[
    halte("chateau_sur_le_lac", "Château sur le lac", &[RIVE_ROSEAUX, LAC_FALAISES, LAC_DU_SUD, COTEAU_VIGNES, CAMELIAS], Pose::Large, |g, _| chateau_sur_l_eau(g)),
    halte("hospice_du_col", "Hospice du col", &[ALPAGE, LANDE_RHODODENDRONS, EBOULIS, CIMES, PESSIERE], Pose::Chemin, hospice),
    halte("cabane_de_montagne", "Cabane de montagne", &[EBOULIS, CIMES, LANDE_RHODODENDRONS, ALPAGE], Pose::Sol, refuge),
    halte("pont_du_diable", "Pont du Diable", &[VALLEE_GRANIT, VALLEE_GLACIAIRE, PESSIERE, SAPINS_EPICEAS, PRES_NARCISSES, HAUTE_VALLEE_LACS, PLAINE_FLEUVE], Pose::Pont, pont_du_diable),
    halte("pont_couvert", "Pont couvert", &[EMMENTAL, PLAINE_NOIRE, COLLINES_CULTIVEES, VERGERS, HETRAIE, RIVE_ROSEAUX], Pose::Pont, pont_couvert),
    halte("moulin", "Moulin", &[COLLINES_CULTIVEES, VERGERS, HETRAIE, PLAINE_NOIRE, RIVE_ROSEAUX, COTEAU_VIGNES], Pose::Rive, moulin),
    halte("bisse_suspendu", "Bisse suspendu", &[STEPPE_ROCHEUSE, VIGNES_MURS, PINEDE_CLAIRE, ABRICOTIERS], Pose::Sol, bisse),
    halte("chalet_d_alpage", "Chalet d'alpage", &[ALPAGE, LANDE_RHODODENDRONS, PRES_NARCISSES, MARAIS_ALTITUDE, CRETES_CALCAIRES], Pose::Sol, alpage),
    halte("raccard", "Raccard", &[PLAINE_FLEUVE, STEPPE_ROCHEUSE, PINEDE_CLAIRE, ABRICOTIERS, VIGNES_MURS, VALLEE_GLACIAIRE], Pose::Sol, |_, _| grenier(w::MELEZE, b(MADRIER_NOIRCI), TOIT_ARDOISE_NOIRE)),
    halte("ruine_de_chateau", "Ruine de château", &[HETRAIE, COLLINES_CULTIVEES, FALAISES_BLANCHES, CRETES_SAPINS, PINEDE_CLAIRE, CHATAIGNERAIE, VERGERS], Pose::Sol, ruine),
    halte("village_sur_pilotis", "Village sur pilotis", &[RIVE_ROSEAUX, LAC_FALAISES, COTEAU_VIGNES], Pose::Large, pilotis),
    halte("kiosque_a_musique", "Kiosque à musique", &[CAMELIAS, COTEAU_VIGNES, PLAINE_NOIRE, PLAINE_DU_SUD, COLLINES_CULTIVEES], Pose::Sol, kiosque_a_musique),
    halte("buvette", "Buvette", &[ALPAGE, SAPINS_EPICEAS, PATURAGE_BOISE, PRES_NARCISSES, CRETES_SAPINS], Pose::Sol, buvette),
    halte("poste_de_douane", "Poste de douane", &[CRETES_SAPINS, FALAISES_BLANCHES, PLAINE_DU_SUD, MELEZIN, VALLEE_GRANIT, COMBE], Pose::Sol, douane),
    halte("telescope_de_terrasse", "Télescope de terrasse", &[CRETES_CALCAIRES, ALPAGE, COMBE, FALAISES_BLANCHES, CAMELIAS], Pose::Sol, belvedere),
    halte("glaciere", "Glacière", &[TOURBIERE, COMBE, HAUTE_VALLEE_LACS, MARAIS_ALTITUDE, PATURAGE_BOISE, AROLES], Pose::Sol, glaciere),
    halte("oratoire", "Oratoire", &[CHATAIGNERAIE, MELEZIN, PLAINE_FLEUVE, VALLEE_GLACIAIRE, PESSIERE, AROLES, VALLEE_GRANIT, EMMENTAL], Pose::Sol, oratoire),
    halte("four_a_pain", "Four à pain commun", &[CHATAIGNERAIE, EMMENTAL, PLAINE_FLEUVE, VERGERS, MELEZIN, PLAINE_NOIRE, ABRICOTIERS], Pose::Sol, four),
];

/// Ceux qui, dans l'ancienne Suisse, etaient des donjons : sur la Terre, de vrais batiments, sans rien qui les garde.
pub(crate) static GRANDS: &[Halte] = &[
    halte("chateau_fort", "Château fort", &[], Pose::Sol, |g, _| super::donjons::chateau(g)),
    halte("manufacture", "Manufacture", &[], Pose::Sol, |g, _| super::donjons::manufacture(g)),
    halte("grand_hotel", "Grand Hôtel", &[], Pose::Sol, |g, _| super::donjons::hotel(g)),
];

const CASES: Set = Set { name: "haltes de la Suisse", spacing: 13, separation: 5, salt: 0x0A5B_1926, spread: Spread::Linear, frequency: 1.0, exclusion: None };
const PORTEE: i32 = 34;

static SEMIS: Semis = Semis {
    haltes: HALTES,
    cases: CASES,
    portee: PORTEE,
    terrain: |seed, x, z| {
        let c = super::eaux::colonne(seed, x, z);
        Terrain { h: c.h, eau: c.eau, riviere: c.riviere }
    },
    contree: |seed, x, z| super::colonne(seed, x, z).1,
    // La montagne penche : le sol epouse le lieu.
    marge: |p| if matches!(p, EBOULIS | CIMES | ALPAGE | LANDE_RHODODENDRONS | PESSIERE | VALLEE_GLACIAIRE | VALLEE_GRANIT | CRETES_CALCAIRES | FALAISES_BLANCHES | CHATAIGNERAIE | AROLES | MELEZIN) { 14 } else { 10 },
    torrents: true,
    chemin: |seed, x, z| super::relief::chemin(seed, x, z, &super::regions::lieu(seed, x, z)).0,
    voie: crate::voies::pres,
};

pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Village>> {
    SEMIS.autour(seed, x0, z0, x1, z1)
}

/// Le lieu de ce nom le plus proche, a `r` blocs au plus.
pub fn chercher(seed: Seed, mot: &str, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    SEMIS.chercher(seed, mot, x, z, r)
}

/// Les planches de relecture et les essais : chaque lieu, bati une fois.
pub fn maquettes(g: u32) -> Vec<(&'static str, Rc<Maquette>)> {
    HALTES.iter().map(|h| (h.mot, (h.batir)(g, 21))).collect()
}

// ---------------------------------------------------------------- les lieux

fn nu(l: i32, h: i32, p: i32) -> Maquette {
    let mut q = Maquette::new(l, h, p);
    q.plein([0, 1, 0], [l - 1, h - 1, p - 1], AIR);
    q
}

/// L'hospice : une longue maison de pierre, haute, aux petites fenetres, sa cloche des brumes et son dortoir.
fn hospice(g: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(23, 20, 15);
    q.toit = DALLES_GNEISS;
    q.bois = w::AROLE;
    let (mur, taille) = (b(CREPI_BLANC), b(GNEISS));
    q.plein([1, 0, 2], [21, 0, 13], b(DALLES_GNEISS));
    q.murs([1, 1, 2], [21, 8, 13], mur);
    q.murs([1, 1, 2], [21, 1, 13], taille);
    for (x, z) in [(1, 2), (21, 2), (1, 13), (21, 13)] {
        q.plein([x, 1, z], [x, 8, z], taille);
    }
    q.plein([2, 4, 3], [20, 4, 12], w::planks(w::AROLE));
    q.plein([2, 8, 3], [20, 8, 12], w::planks(w::AROLE));
    q.toit_x(0, 22, 1, 14, 9, mur);
    for x in (3..20).step_by(3) {
        for y in [2, 6] {
            if x != 12 || y > 2 {
                q.mets(x, y, 2, GLASS);
            }
            q.mets(x, y, 13, GLASS);
        }
    }
    q.porte(11, 1, 2, w::AROLE, Z);
    // La cloche des brumes, sous son auvent.
    q.met(11, 5, 1, CLOCHE, 0);
    q.mets(11, 6, 1, w::planks(w::AROLE));
    // La salle : le poele, la longue table, la marmite.
    meuble(&mut q, 20, 1, 7, POELE, MX);
    q.mets(20, 2, 7, CATELLES);
    for x in 5..=9 {
        meuble(&mut q, x, 1, 7, TABLE_FERME, MZ);
        if x % 2 == 1 {
            meuble(&mut q, x, 1, 6, CHAISE, Z);
            meuble(&mut q, x, 1, 8, CHAISE, MZ);
        }
    }
    q.met(7, 2, 7, CAQUELON, 0);
    meuble(&mut q, 13, 1, 12, VAISSELIER, MZ);
    meuble(&mut q, 16, 1, 5, RECEPTION, MZ);
    q.metier = profession_of_site(RECEPTION);
    q.met(18, 1, 12, CHEST, COFFRE_REFUGE);
    // Le dortoir de l'etage : huit lits pour qui passe.
    echelle(&mut q, 2, 12, 1, 5);
    for x in (5..=17).step_by(4) {
        q.lit(x, 5, 4, MX);
        q.lit(x, 5, 11, MX);
    }
    for (x, y) in [(7, 3), (15, 3), (7, 7), (15, 7)] {
        q.pend(x, y, 7);
    }
    q.betes.push(([11, 1, 5], super::betes::SAINT_BERNARD));
    if g % 2 == 0 {
        meuble(&mut q, 4, 1, 1, BANC, Z);
    }
    Rc::new(q)
}

/// La cabane du club : un cube de pierre et ses volets rayes, le dortoir en haut, le livre, la terrasse et sa corde.
fn refuge(g: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(13, 14, 13);
    q.bois = w::AROLE;
    q.toit = TOIT_ARDOISE_NOIRE;
    q.plein([0, 0, 0], [12, 0, 12], b(PIERRE_SECHE));
    q.murs([1, 1, 4], [11, 7, 12], b(GNEISS));
    q.plein([2, 0, 5], [10, 0, 11], w::planks(w::AROLE));
    q.plein([2, 4, 5], [10, 4, 11], w::planks(w::AROLE));
    q.plein([1, 8, 4], [11, 8, 12], b(TOIT_ARDOISE_NOIRE));
    q.murs([0, 8, 3], [12, 8, 12], forme(TOIT_ARDOISE_NOIRE, SLAB));
    q.porte(6, 1, 4, w::AROLE, Z);
    for x in [3, 9] {
        for y in [2, 6] {
            q.mets(x, y, 4, GLASS);
            meuble(&mut q, x - 1, y, 3, VOLET, MZ);
            meuble(&mut q, x + 1, y, 3, VOLET, MZ);
        }
    }
    for x in [1, 11] {
        q.mets(x, 6, 8, GLASS);
    }
    meuble(&mut q, 10, 1, 6, POELE, MX);
    for z in [6, 7] {
        meuble(&mut q, 2, 1, z, BANC_COIN, X);
    }
    meuble(&mut q, 4, 1, 7, TABLE_FERME, MZ);
    q.mets(4, 2, 7, LAMPE_PETROLE);
    meuble(&mut q, 8, 1, 11, BUREAU_GUIDES, MZ);
    q.metier = profession_of_site(BUREAU_GUIDES);
    q.met(6, 1, 11, CHEST, COFFRE_REFUGE);
    echelle(&mut q, 10, 11, 1, 5);
    for x in [3, 7] {
        q.lit(x, 5, 6, MX);
        q.lit(x, 5, 10, MX);
    }
    q.pend(6, 3, 8);
    q.pend(6, 7, 8);
    // La terrasse : le banc, la longue-vue, le mat et sa lanterne qu'on voit de loin.
    meuble(&mut q, 3, 1, 2, BANC, MZ);
    meuble(&mut q, 9, 1, 0, TELESCOPE, MZ);
    q.plein([0, 1, 0], [0, 6, 0], w::fence(w::AROLE));
    q.mets(0, 7, 0, LANTERN);
    q.plein([10, 9, 11], [10, 11, 11], b(GNEISS));
    if g % 3 == 0 {
        q.betes.push(([5, 1, 9], super::betes::SAINT_BERNARD));
    }
    Rc::new(q)
}

/// Le vieux pont de granit : une seule arche haute, son dos rond, ses murets.
fn pont_du_diable(_: u32, long: i32) -> Rc<Maquette> {
    let n = long.max(13);
    let mut q = Maquette::new(5, 13, n);
    q.creux = 8;
    q.leger = true;
    let (roc, dalle) = (b(GNEISS), b(DALLES_GNEISS));
    let demi = n as f32 / 2.0 - 0.5;
    for z in 0..n {
        let t = (z as f32 - demi) / demi;
        // L'arche : une demi-ellipse de huit blocs, et le tablier qui monte de deux au milieu.
        let dos = 8 + (2.0 * (1.0 - t * t)).round() as i32;
        let vide = if t.abs() < 0.86 { ((1.0 - (t / 0.86).powi(2)).max(0.0).sqrt() * 8.6) as i32 } else { -1 };
        for x in 0..5 {
            for y in (vide + 1).max(0)..=dos {
                q.mets(x, y, z, if y == dos { dalle } else if hash(x, y, z, 9) % 5 == 0 { b(PIERRE_SECHE) } else { roc });
            }
            for y in dos + 1..13 {
                q.mets(x, y, z, AIR);
            }
        }
        for x in [0, 4] {
            q.mets(x, dos + 1, z, forme(GNEISS, WALL));
        }
    }
    Rc::new(q)
}

/// Le pont couvert : le tablier, les croix de bois, le toit de tavillons, un banc au milieu et des tableaux aux fermes.
fn pont_couvert(_: u32, long: i32) -> Rc<Maquette> {
    let n = long.max(13);
    let mut q = Maquette::new(9, 13, n);
    q.leger = true;
    let (bois, planche) = (w::log(w::EPICEA), w::planks(w::EPICEA));
    q.plein([0, 1, 0], [8, 12, n - 1], AIR);
    q.plein([2, 0, 0], [6, 0, n - 1], planche);
    for z in 1..n - 1 {
        for x in [1, 7] {
            q.met(x, 0, z, bois, w::AXIS_Z);
            q.mets(x, 1, z, planche);
            q.mets(x, 2, z, if z % 4 == 1 { bois } else { w::fence(w::EPICEA) });
            q.mets(x, 3, z, if z % 4 == 1 { bois } else { AIR });
            q.met(x, 4, z, bois, w::AXIS_Z);
        }
    }
    q.toit = TAVILLONS;
    toit_doux_long(&mut q, 9, n, 5);
    for z in (5..n - 3).step_by(6) {
        q.plein([2, 5, z], [6, 5, z], planche);
        // Une image peinte sous la ferme.
        q.mets(4, 6, z, crate::dyes::wool([14, 11, 4, 13][(z / 6) as usize % 4]));
        q.pend(4, 4, z);
    }
    for z in [n / 2 - 1, n / 2 + 1] {
        meuble(&mut q, 2, 1, z, BANC, X);
    }
    Rc::new(q)
}

/// Un toit doux dont le faite suit la longueur, sans pignon : celui des ponts.
fn toit_doux_long(q: &mut Maquette, l: i32, n: i32, y: i32) {
    let mi = l / 2;
    for z in 0..n {
        for k in 0..=mi {
            let bl = if k % 2 == 0 { forme(TAVILLONS, SLAB) } else { b(TAVILLONS) };
            for x in [k, l - 1 - k] {
                q.mets(x, y + k / 2, z, bl);
            }
        }
    }
}

pub fn moulin(g: u32, _: i32) -> Rc<Maquette> {
    let s = Style { mur: b(CREPI_BLANC), coin: b(MOLASSE_TAILLEE), sol: w::planks(w::HETRE), toit: TUILE_PLATE, bois: w::HETRE, vitre: GLASS, cheminee: b(MOLASSE_TAILLEE) };
    let mut q = Rc::try_unwrap(moulin_a_eau(s, g)).ok().unwrap();
    q.textes.iter_mut().for_each(|t| t.1 = "MOULIN");
    // Ici on moud le grain des boulangers.
    for c in q.cases.iter_mut().flatten() {
        if c.0 == POSTE_MEUNIER {
            *c = (FOUR_PAIN, 0);
        } else if c.0 == CHEST {
            c.1 = COFFRE;
        }
    }
    q.metier = profession_of_site(FOUR_PAIN);
    Rc::new(q)
}

/// Le bisse suspendu : un canal de planches accroche a la falaise, et la planche ou marche son gardien.
fn bisse(g: u32, _: i32) -> Rc<Maquette> {
    let (l, h, n) = (33, 17, 12);
    let mut q = Maquette::new(l, h, n);
    for z in 0..n {
        for x in 0..l {
            let bout = ((x - l / 2).abs() as f32 / (l as f32 / 2.0)).powi(4);
            let sommet = (14.0 - bout * 12.0 + (hash(x / 3, 1, z / 3, g) % 3) as f32) as i32;
            let face = 5 + (hash(x / 4, 2, 0, g) % 2) as i32;
            for y in 0..h {
                if z >= face && y <= sommet {
                    let roc = if (y / 3 + x / 9) % 4 == 0 { b(CALCAIRE_JAUNE) } else { b(GNEISS) };
                    q.mets(x, y, z, if y == sommet { DIRT } else { roc });
                } else if y > 0 {
                    q.mets(x, y, z, AIR);
                }
            }
        }
    }
    // Le canal, a sept blocs du sol, et ses bras qui le portent.
    let y = 7;
    for x in 1..l - 1 {
        q.plein([x, y - 1, 4], [x, y - 1, 5], w::planks(w::MELEZE));
        q.mets(x, y, 4, w::planks(w::MELEZE));
        q.mets(x, y, 5, if x == 1 || x == l - 2 { w::planks(w::MELEZE) } else { WATER });
        q.plein([x, y + 1, 3], [x, y + 3, 5], AIR);
        q.mets(x, y - 1, 3, w::slab(w::MELEZE));
        q.mets(x, y, 3, AIR);
        q.mets(x, y, 6, b(GNEISS));
        if x % 5 == 1 {
            q.plein([x, y - 3, 5], [x, y - 2, 5], w::log(w::MELEZE));
            q.met(x, y - 2, 4, w::log(w::MELEZE), w::AXIS_Z);
            q.mets(x, y, 2, AIR);
            q.met(x, y - 2, 3, w::log(w::MELEZE), w::AXIS_Z);
        }
    }
    // L'echelle du garde, et sa guerite avec le marteau a eau.
    for k in 1..=y {
        q.mets(3, k, 4, b(GNEISS));
    }
    q.mets(3, y, 4, w::planks(w::MELEZE));
    for k in 1..y {
        q.met(3, k, 3, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
    }
    q.met(3, y - 1, 3, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
    q.met(l - 4, 1, 3, CHEST, COFFRE);
    q.plein([l - 6, 1, 1], [l - 6, 3, 1], w::log(w::MELEZE));
    q.plein([l - 2, 1, 1], [l - 2, 3, 1], w::log(w::MELEZE));
    q.plein([l - 7, 4, 0], [l - 1, 4, 4], forme(TOIT_ARDOISE_NOIRE, SLAB));
    meuble(&mut q, l - 3, 1, 2, BANC, MZ);
    Rc::new(q)
}

fn alpage(g: u32, _: i32) -> Rc<Maquette> {
    let m = cabane_d_alpage(g, Some(CHAUDRON_CUIVRE));
    let mut q = nu(m.dim[0] + 8, m.dim[1], m.dim[2] + 3);
    tamponner(&mut q, &m, [0, 0, 0]);
    q.metier = m.metier;
    // Le parc de pierre seche, et la source.
    let (a, z) = (m.dim[0], q.dim[2] - 1);
    for k in 1..=z {
        q.mets(a + 7, 1, k, forme(PIERRE_SECHE, WALL));
    }
    for x in a..=a + 7 {
        q.mets(x, 1, z, forme(PIERRE_SECHE, WALL));
        if x != a + 3 {
            q.mets(x, 1, 1, forme(PIERRE_SECHE, WALL));
        }
    }
    for x in 0..3 {
        meuble(&mut q, a + 3 + x, 1, z - 2, BASSIN_TRONC, MZ);
    }
    q.betes = vec![([a + 2, 1, 4], super::betes::VACHE_BRUNE), ([a + 4, 1, 6], super::betes::VACHE_BRUNE), ([a + 3, 1, 8], super::betes::CHEVRE_COL_NOIR)];
    Rc::new(q)
}

/// La ruine : un donjon creve, un pan de courtine, le lierre.
fn ruine(g: u32, _: i32) -> Rc<Maquette> {
    let n = 23;
    let mut q = nu(n, 21, n);
    let mur = |x: i32, y: i32, z: i32| if hash(x, y, z, g) % 4 == 0 { b(MURAILLE_MOUSSUE) } else { b(CALCAIRE_JAUNE) };
    let casse = |x: i32, z: i32, haut: i32| haut - (hash(x / 2, 3, z / 2, g) % 6) as i32 - (hash(x, 4, z, g) % 2) as i32;
    // La courtine, plus basse, ouverte devant.
    for k in 0..n {
        for (x, z) in [(k, 0), (k, n - 1), (0, k), (n - 1, k)] {
            if z == 0 && (9..=13).contains(&x) {
                continue;
            }
            for y in 0..=casse(x, z, 6).max(0) {
                let bl = mur(x, y, z);
                q.mets(x, y, z, bl);
            }
        }
    }
    // Le donjon.
    for x in 12..=20 {
        for z in 12..=20 {
            let bord = x == 12 || z == 12 || x == 20 || z == 20;
            q.mets(x, 0, z, COBBLE);
            if bord {
                for y in 1..=casse(x, z, 18 - (x < 15 && z < 15) as i32 * 8) {
                    let bl = mur(x, y, z);
                    q.mets(x, y, z, bl);
                }
            } else if hash(x, 5, z, g) % 3 != 0 {
                q.mets(x, 5, z, w::planks(w::CHENE_BLANC));
            }
        }
    }
    for y in 1..=3 {
        q.mets(16, y, 12, AIR);
    }
    for y in [7, 11] {
        q.plein([16, y, 20], [16, y + 1, 20], AIR);
        q.plein([12, y, 16], [12, y + 1, 16], AIR);
    }
    q.met(19, 1, 19, CHEST, COFFRE_CHATEAU);
    // Des pierres tombees, un arbre qui a pousse dans la cour.
    for k in 0..14 {
        let (x, z) = (2 + (hash(k, 6, 0, g) % 9) as i32, 2 + (hash(k, 7, 0, g) % 18) as i32);
        q.mets(x, 1, z, if k % 3 == 0 { b(CALCAIRE_JAUNE) } else { forme(CALCAIRE_JAUNE, SLAB) });
    }
    crate::usa::bourgs::arbre(&mut q, 6, 15, w::HETRE, 6);
    Rc::new(q)
}

/// Le village d'il y a trois mille ans : quatre maisons de bois et de roseau sur leurs pieux, une passerelle.
fn pilotis(g: u32, _: i32) -> Rc<Maquette> {
    let (l, n) = (29, 33);
    let mut q = Maquette::new(l, 12, n);
    q.leger = true;
    let bois = w::CHENE_BLANC;
    let pieu = |q: &mut Maquette, x: i32, z: i32| q.plein([x, 0, z], [x, 1, z], w::log(bois));
    // La passerelle depuis la rive.
    for z in 0..14 {
        for x in 13..=15 {
            q.mets(x, 2, z, w::slab(bois));
        }
        if z % 3 == 0 {
            pieu(&mut q, 13, z);
            pieu(&mut q, 15, z);
        }
    }
    q.mets(14, 1, 0, w::planks(bois));
    // Le tablier commun.
    for z in 12..n {
        for x in 1..l - 1 {
            q.mets(x, 2, z, w::planks(bois));
            if (x % 4 == 1 || x == l - 2) && (z % 4 == 0 || z == n - 1) {
                pieu(&mut q, x, z);
            }
        }
    }
    for (k, (x0, z0)) in [(2, 14), (18, 14), (2, 23), (18, 23)].into_iter().enumerate() {
        let (x1, z1) = (x0 + 8, z0 + 7);
        q.murs([x0, 3, z0], [x1, 5, z1], w::planks(w::FRENE));
        q.plein([x0 + 1, 3, z0 + 1], [x1 - 1, 5, z1 - 1], AIR);
        // Le toit de roseau.
        for i in 0..=4 {
            q.plein([x0 + i, 6 + i, z0 - 1], [x1 - i, 6 + i, z1 + 1], BOTTE_FOIN);
            if i < 4 {
                q.plein([x0 + i + 1, 6 + i, z0 + 1], [x1 - i - 1, 6 + i, z1 - 1], AIR);
            }
        }
        // La porte regarde l'allee du milieu.
        let xp = if x0 < 10 { x1 } else { x0 };
        q.plein([xp, 3, z0 + 3], [xp, 4, z0 + 3], AIR);
        q.met(x0 + 2, 3, z1 - 1, CHEST, COFFRE);
        q.lit(x0 + 5, 3, z1 - 1, MX);
        q.plein([x0 + 4, 3, z0 + 2], [x0 + 4, 3, z0 + 2], if (g >> k) % 2 == 0 { crate::blocks::FURNACE } else { TARU });
        if k == 3 {
            q.met(x0 + 2, 3, z1 - 1, TARU, 0);
        }
    }
    Rc::new(q)
}

pub fn kiosque_a_musique(_: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(17, 14, 17);
    for i in 0..17 {
        for k in 0..17 {
            let d = (i - 8i32).abs().max((k - 8i32).abs());
            q.mets(i, 0, k, if d == 7 || i == 8 || k == 8 { GRAVEL } else { GRASS });
        }
    }
    crate::usa::bourgs::kiosque(&mut q, w::MELEZE, CUIVRE_VERT);
    for k in [2, 14] {
        meuble(&mut q, 5, 1, k, BANC, if k < 8 { Z } else { MZ });
        meuble(&mut q, 11, 1, k, BANC, if k < 8 { Z } else { MZ });
        q.met(k, 1, 2, REVERBERE, 0);
        q.met(k, 2, 2, REVERBERE, DOOR_UPPER);
    }
    q.met(1, 1, 14, CHEST, COFFRE);
    Rc::new(q)
}

fn buvette(g: u32, _: i32) -> Rc<Maquette> {
    let c = Chalet { l: 9, p: 8, etages: 1, socle: b(PIERRE_SECHE), mur: w::planks(w::EPICEA), bois: w::EPICEA, toit: TAVILLONS, pierres: true, fleurs: true, poste: Some(CHAUDRON_CUIVRE), nom: Some("BUVETTE"), g }.batir();
    let mut q = nu(c.dim[0] + 2, c.dim[1], c.dim[2] + 6);
    q.plein([0, 0, 0], [q.dim[0] - 1, 0, 6], GRAVEL);
    tamponner(&mut q, &c, [1, 0, 6]);
    q.metier = c.metier;
    for x in [2, 7, 11] {
        meuble(&mut q, x, 1, 3, TABLE_FERME, MZ);
        meuble(&mut q, x, 1, 2, BANC, Z);
        meuble(&mut q, x, 1, 4, BANC, MZ);
    }
    q.met(7, 2, 3, DEMI_MEULE, 0);
    Rc::new(q)
}

/// La douane : la guerite, la barriere levee, le registre et la malle ouverte.
fn douane(g: u32, _: i32) -> Rc<Maquette> {
    let c = Chalet { l: 7, p: 8, etages: 2, socle: b(CALCAIRE_JAUNE_TAILLE), mur: b(CREPI_BLANC), bois: w::SAPIN_BLANC, toit: TUILE_PLATE, pierres: false, fleurs: false, poste: Some(POSTE_GUICHET), nom: Some("DOUANE"), g }.batir();
    let mut q = nu(c.dim[0] + 8, c.dim[1], c.dim[2]);
    tamponner(&mut q, &c, [0, 0, 0]);
    q.metier = c.metier;
    let a = c.dim[0];
    q.plein([a, 0, 0], [a + 7, 0, c.dim[2] - 1], GRAVEL);
    // La barriere rayee.
    q.plein([a + 1, 1, 5], [a + 1, 2, 5], b(CALCAIRE_JAUNE_TAILLE));
    for x in a + 2..=a + 7 {
        q.mets(x, 2, 5, if x % 2 == 0 { crate::dyes::concrete(14) } else { crate::dyes::concrete(0) });
    }
    q.plein([a + 5, 2, 5], [a + 7, 2, 5], AIR);
    q.plein([a + 7, 1, 5], [a + 7, 1, 5], b(CALCAIRE_JAUNE_TAILLE));
    meuble(&mut q, a + 1, 1, 3, BAGAGES, X);
    q.met(a + 1, 1, 7, LANTERN, 0);
    Rc::new(q)
}

/// Le belvedere : une terrasse ronde, sa balustrade, la longue-vue et la table des sommets.
fn belvedere(_: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(15, 7, 15);
    disque(&mut q, [7, 7], 0, 6.6, b(DALLES_GNEISS));
    for z in 0..15 {
        for x in 0..15 {
            let d = (((x - 7i32).pow(2) + (z - 7i32).pow(2)) as f32).sqrt();
            if (5.8..6.7).contains(&d) && !(z > 11 && (x - 7).abs() < 2) {
                q.mets(x, 1, z, BALCON_FER);
            }
        }
    }
    meuble(&mut q, 7, 1, 2, TELESCOPE, MZ);
    q.mets(7, 1, 7, forme(MARBRE_BLANC, WALL));
    q.mets(7, 2, 7, forme(MARBRE_POLI, SLAB));
    meuble(&mut q, 4, 1, 10, BANC, MZ);
    meuble(&mut q, 10, 1, 10, BANC, MZ);
    q.met(3, 1, 9, CHEST, COFFRE);
    q.met(11, 1, 4, REVERBERE, 0);
    q.met(11, 2, 4, REVERBERE, DOOR_UPPER);
    Rc::new(q)
}

/// La glaciere : un puits rond couvert de paille, plein de glace taillee l'hiver.
fn glaciere(_: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(13, 18, 13);
    q.creux = 8;
    let c = [6, 6];
    for y in 0..=9 {
        disque(&mut q, c, y, 4.6, b(PIERRE_SECHE));
        if y > 0 {
            disque(&mut q, c, y, 3.6, if y < 4 { crate::kori::ASSHUKU } else { AIR });
        }
    }
    disque(&mut q, c, 4, 3.6, BOTTE_FOIN);
    q.plein([6, 4, 6], [7, 4, 7], crate::kori::ASSHUKU);
    // Le toit de tavillons, en cone.
    for k in 0..6 {
        disque(&mut q, c, 10 + k, 5.4 - k as f32, b(TAVILLONS));
        if k < 4 {
            disque(&mut q, c, 10 + k, 4.2 - k as f32, AIR);
        }
    }
    q.plein([6, 9, 1], [6, 10, 2], AIR);
    q.porte(6, 9, 2, w::EPICEA, Z);
    // L'echelle descend le long du mur du fond.
    for y in 5..=9 {
        q.met(6, y, 9, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
        q.mets(6, y, 10, b(PIERRE_SECHE));
    }
    q.plein([5, 8, 3], [7, 8, 8], w::planks(w::EPICEA));
    q.plein([6, 8, 9], [6, 8, 9], AIR);
    q.met(6, 8, 9, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
    q.met(4, 5, 7, CHEST, COFFRE);
    q.pend(6, 11, 6);
    q.mets(6, 12, 6, w::planks(w::EPICEA));
    Rc::new(q)
}

/// L'oratoire : quatre murs, un autel fleuri, un banc, une cloche grande comme la main.
fn oratoire(g: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(7, 12, 9);
    q.toit = DALLES_GNEISS;
    q.plein([0, 0, 0], [6, 0, 8], b(DALLES_GNEISS));
    q.murs([1, 1, 2], [5, 4, 7], b(CREPI_BLANC));
    q.toit_z(0, 6, 1, 8, 5, b(CREPI_BLANC));
    q.plein([2, 1, 2], [4, 3, 2], AIR);
    q.met(2, 1, 2, GRILLE_FONTE, 0);
    q.met(4, 1, 2, GRILLE_FONTE, 0);
    q.mets(3, 3, 7, VITRAIL_DORE);
    q.plein([2, 1, 6], [4, 1, 6], b(MARBRE_BLANC));
    meuble(&mut q, 2, 2, 6, GERANIUMS, Z);
    q.mets(3, 2, 6, LANTERN);
    meuble(&mut q, 4, 2, 6, GERANIUMS, Z);
    q.met(3, 6, 1, CLOCHE, 0);
    q.mets(3, 7, 1, b(DALLES_GNEISS));
    meuble(&mut q, if g % 2 == 0 { 0 } else { 6 }, 1, 1, BANC, MZ);
    Rc::new(q)
}

/// Le four a pain du village : la voute, son auvent, le bois empile et la planche des miches.
pub fn four(_: u32, _: i32) -> Rc<Maquette> {
    let mut q = nu(11, 11, 10);
    q.plein([0, 0, 0], [10, 0, 9], b(PIERRE_SECHE));
    q.murs([1, 1, 3], [9, 4, 8], b(PIERRE_SECHE));
    toit_doux(&mut q, [0, 0, 10, 9], 5, DALLES_GNEISS, b(PIERRE_SECHE), false);
    for x in [1, 9] {
        q.plein([x, 1, 1], [x, 4, 1], w::log(w::CHATAIGNIER));
    }
    q.plein([3, 1, 3], [7, 3, 3], AIR);
    // La voute, sa gueule et sa cheminee.
    q.plein([3, 1, 5], [7, 4, 8], BRICK);
    q.plein([4, 2, 5], [6, 2, 7], AIR);
    meuble(&mut q, 5, 1, 4, FOUR_PAIN, MZ);
    q.metier = profession_of_site(FOUR_PAIN);
    q.plein([5, 5, 7], [5, 10, 7], b(PIERRE_SECHE));
    meuble(&mut q, 2, 1, 5, TABLE_FERME, X);
    meuble(&mut q, 2, 1, 6, TABLE_FERME, X);
    for y in 1..=2 {
        for z in 5..=7 {
            q.met(8, y, z, w::log(w::CHATAIGNIER), w::AXIS_X);
        }
    }
    q.met(2, 1, 7, CHEST, COFFRE);
    q.lit(3, 1, 4, MX);
    q.pend(5, 4, 2);
    Rc::new(q)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G7 : chaque lieu se trouve en moins de vingt minutes de marche (a 5,6 blocs par seconde) d'ou qu'on parte dans
    /// ses contrees.
    #[test]
    fn chaque_lieu_se_trouve_en_moins_de_vingt_minutes() {
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::SUISSE);
        let loin: Vec<_> = crate::util::en_parallele(&HALTES.iter().collect::<Vec<_>>(), |h| {
            let (mut departs, mut pire) = (0, 0);
            for k in 0..20_000i32 {
                let (x, z) = ((hash(k, 1, 0, 21) % 12_000) as i32 - 6_000, (hash(k, 2, 0, 21) % 12_000) as i32 - 3_000);
                if !h.sorte.contrees.contains(&super::super::colonne(seed, x, z).1) {
                    continue;
                }
                departs += 1;
                pire = pire.max(chercher(seed, h.mot, x, z, 6_720).map_or(i32::MAX, |p| (p[0] - x).abs().max((p[2] - z).abs())));
                if departs >= 5 || pire > 6_720 {
                    break;
                }
            }
            (h.mot, departs, pire)
        });
        println!("{loin:?}");
        let fautes: Vec<_> = loin.into_iter().filter(|l| l.1 == 0 || l.2 > 6_720).collect();
        assert!(fautes.is_empty(), "{fautes:?}");
    }

    #[test]
    fn les_lieux_se_batissent() {
        assert_eq!(HALTES.len(), 18);
        for g in 0..6 {
            for (mot, q) in maquettes(g * 77) {
                assert!(q.dim[0].max(q.dim[2]) <= 2 * PORTEE, "{mot} est trop grand");
                assert!(q.cases.iter().flatten().count() > 60, "{mot} est vide");
            }
        }
    }
}

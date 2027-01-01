//! Les villages des premieres nations (lot H3). Ils sont la avant tout le monde, et ils sont la aujourd'hui.
//!
//! Les regles, sans exception (`docs/plan-usa/05-peuples.md`, paragraphe 2) : on dit le nom de la nation ; personne n'y
//! est un ennemi ni un butin (il n'y a **pas un coffre** dans ces maquettes) ; ni masque, ni coiffe, ni ceremonie.
//! **Des lecteurs de ces nations relisent cette partie avant qu'elle soit publiee** : tant que ce n'est pas fait,
//! `OUVERTES` reste faux, aucun de ces villages ne se fonde et aucun de leurs textes ne s'affiche. Pour les relire en
//! jeu, on lance le jeu avec `EPICUBE_NATIONS=1`.
use super::bourgs::{arbre, meuble};
use super::villages::*;
use crate::apport::*;
use crate::blocks::*;
use crate::ishi::{self, *};
use crate::trade::profession_of_site;
use crate::util::hash;
use crate::woods as w;
use std::rc::Rc;
use std::sync::OnceLock;

/// A passer a `true` quand les lecteurs des nations auront relu les villages et les textes, et pas avant.
pub const OUVERTES: bool = false;

pub fn ouvertes() -> bool {
    static V: OnceLock<bool> = OnceLock::new();
    OUVERTES || *V.get_or_init(|| std::env::var("EPICUBE_NATIONS").is_ok_and(|v| v == "1"))
}

fn b(f: usize) -> B {
    ishi::block(f)
}

/// Une place d'herbe, son feu, ce que `milieu` y ajoute. La cloche y tient lieu de point de ralliement du village : ici,
/// c'est le feu qui la porte (une cloche de cuivre de traite, posee bas).
fn place(sol: [B; 2], g: u32, milieu: impl Fn(&mut Maquette)) -> Rc<Maquette> {
    let mut q = Maquette::new(17, 14, 17);
    for z in 0..17 {
        for x in 0..17 {
            let d = (x - 8i32).pow(2) + (z - 8i32).pow(2);
            q.mets(x, 0, z, sol[(d < 20 || hash(x, 0x78, z, g) % 7 == 0) as usize]);
        }
    }
    q.plein([0, 1, 0], [16, 13, 16], AIR);
    q.mets(8, 1, 8, IRORI);
    for (x, z, a) in [(5, 8, w::AXIS_Z), (11, 8, w::AXIS_Z), (8, 5, w::AXIS_X), (8, 11, w::AXIS_X)] {
        q.met(x, 1, z, w::log(w::CHENE_BLANC), a);
    }
    q.met(13, 1, 13, CLOCHE, 0);
    milieu(&mut q);
    Rc::new(q)
}

/// Un sechoir de perches : poisson, viande ou peaux.
fn sechoir(q: &mut Maquette, x: i32, z: i32, l: i32) {
    for k in [0, l - 1] {
        q.plein([x + k, 1, z], [x + k, 2, z], w::fence(w::BOULEAU_PAPIER));
    }
    q.plein([x, 3, z], [x + l - 1, 3, z], w::fence(w::BOULEAU_PAPIER));
    for k in 1..l - 1 {
        q.met(x + k, 1, z, SECHOIR, 0);
    }
}

/// Le jardin des Trois Soeurs : mais, haricot, courge, en buttes.
fn trois_soeurs() -> Rc<Maquette> {
    Rc::new(champ(2))
}

/// Une maison a voute : une boite d'arceaux couverte d'ecorce ou de nattes, longue de `n`. `portes` : aux deux bouts.
fn voute(l: i32, h: i32, n: i32, mur: B, toit: B, foyers: i32, poste: Option<B>) -> Rc<Maquette> {
    let mut q = Maquette::new(l, h + 2, n);
    let r = (l - 1) as f32 / 2.0;
    let dans = |x: i32, y: i32, e: f32| ((x as f32 - r).abs() / (r - e)).powi(3) + (y.max(0) as f32 / (h as f32 - e)).powi(3) <= 1.0;
    q.plein([0, 0, 0], [l - 1, 0, n - 1], DIRT);
    for z in 0..n {
        for y in 1..=h {
            for x in 0..l {
                let bout = z == 0 || z == n - 1;
                if dans(x, y, 0.0) {
                    let creux = dans(x, y, 1.0) && !bout;
                    q.mets(x, y, z, if creux { AIR } else if y as f32 > h as f32 * 0.6 || z % 4 == 0 && !bout { toit } else { mur });
                }
            }
        }
    }
    let m = l / 2;
    q.plein([m, 1, 0], [m, 2, 0], AIR);
    if n > 14 {
        q.plein([m, 1, n - 1], [m, 2, n - 1], AIR);
    }
    // Un foyer tous les six blocs, sa trouee de fumee ; les couchettes le long des murs.
    for k in 0..foyers {
        let z = 4 + k * 6;
        if z < n - 2 {
            q.mets(m, 1, z, IRORI);
            q.mets(m, h, z, w::trapdoor(w::BOULEAU_PAPIER));
            for x in [1, l - 2] {
                q.lit(x, 1, z, Z);
            }
        }
    }
    if let Some(p) = poste {
        q.met(m + 1, 1, n - 3, p, MZ);
        q.metier = profession_of_site(p);
    }
    Rc::new(q)
}

/// Une tente conique de `r` blocs de rayon : les perches croisees, la peau peinte d'une bande.
fn tipi(r: i32, bande: u8, poste: Option<B>) -> Rc<Maquette> {
    let n = 2 * r + 1;
    let h = 2 * r + 2;
    let mut q = Maquette::new(n, h + 4, n);
    for z in 0..n {
        for x in 0..n {
            let d = (((x - r).pow(2) + (z - r).pow(2)) as f32).sqrt();
            for y in 0..=h {
                let rayon = r as f32 * (1.0 - y as f32 / (h as f32 + 1.0)) + 0.35;
                if d <= rayon {
                    let creux = d <= rayon - 1.0 && y < h - 1;
                    q.mets(x, y, z, if y == 0 { DIRT } else if creux { AIR } else if y == 2 || y == h - 2 { crate::dyes::wool(bande) } else { crate::dyes::wool(0) });
                }
            }
        }
    }
    for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
        q.plein([r + dx, h + (dx == 0 && dz == 0) as i32, r + dz], [r + dx, h + 2, r + dz], w::fence(w::PONDEROSA));
    }
    q.plein([r, 1, 0], [r, 2, 1], AIR);
    q.mets(r, 1, r, IRORI);
    q.lit(r - 2, 1, r, Z);
    if r > 3 {
        q.lit(r + 2, 1, r, Z);
    }
    if let Some(p) = poste {
        q.met(r, 1, n - 2, p, MZ);
        q.metier = profession_of_site(p);
    }
    Rc::new(q)
}

/// Une maison ronde sous un dome bas : la hutte de terre, le hogan. `dehors` couvre, `dedans` se voit de l'interieur.
fn dome(r: i32, h: i32, dehors: B, dedans: B, poste: Option<B>, lits: i32) -> Rc<Maquette> {
    let n = 2 * r + 1;
    let mut q = Maquette::new(n, h + 3, n + 2);
    let c = [r, r + 2];
    let f = |x: i32, z: i32, e: f32| (((x - c[0]).pow(2) + (z - c[1]).pow(2)) as f32).sqrt() / (r as f32 + 0.4 - e);
    for z in 0..n + 2 {
        for x in 0..n {
            for y in 0..=h {
                let v = y as f32 / h as f32;
                let mur = |e: f32| f(x, z, e).powi(2) + (v * (h as f32) / (h as f32 - e)).powi(3) <= 1.0;
                if y == 0 && f(x, z, 0.0) <= 1.0 {
                    q.mets(x, 0, z, DIRT);
                } else if y > 0 && mur(0.0) {
                    q.mets(x, y, z, if mur(2.0) { AIR } else if mur(1.0) { dedans } else { dehors });
                }
            }
        }
    }
    // Le couloir d'entree, le foyer et sa trouee, les poteaux.
    for z in 0..4 {
        q.murs([r - 1, 1, z], [r + 1, 3, z], dedans);
        q.plein([r, 1, z], [r, 2, z], AIR);
        q.mets(r, 0, z, DIRT);
    }
    q.mets(r, 1, c[1], IRORI);
    q.plein([r, h - 1, c[1]], [r, h, c[1]], AIR);
    for k in 0..lits {
        let (x, z) = [(r - r + 2, c[1]), (r + r - 2, c[1]), (r - 2, c[1] + r - 3), (r + 2, c[1] + r - 3)][k as usize];
        q.lit(x, 1, z, if k < 2 { Z } else { MZ });
    }
    if let Some(p) = poste {
        q.met(r, 1, c[1] + r - 2, p, MZ);
        q.metier = profession_of_site(p);
    }
    Rc::new(q)
}

/// Pose un campement en cercle : la place au milieu, les maisons tout autour, la porte vers le feu.
fn cercle(c: &mut Chantier, place: Rc<Maquette>, maisons: Vec<Rc<Maquette>>, rayon: i32) {
    c.poser(&place, [-8, -8], 0, [0, 0]);
    let mut r = rayon;
    let mut reste: Vec<Rc<Maquette>> = maisons;
    while !reste.is_empty() && r < RAYON - 12 {
        let mut suite = Vec::new();
        let n = ((r as f32 * 6.28) / 18.0) as usize;
        let mut k = 0;
        for q in reste {
            let mut pose = false;
            while k < n && !pose {
                let a = (k as f32 + (r % 2) as f32 * 0.5) / n as f32 * std::f32::consts::TAU;
                // En double precision, puis arrondi : en simple, les derniers chiffres changent sous Windows, et une maison au ras
                // d'un bloc s'y posait un bloc a cote.
                let (u, v) = (((a as f64).cos() as f32 * r as f32) as i32, ((a as f64).sin() as f32 * r as f32) as i32);
                // La facade regarde le feu.
                let tour = if v.abs() >= u.abs() { if v > 0 { 0 } else { 2 } } else if u > 0 { 3 } else { 1 };
                let (l, p) = if tour % 2 == 0 { (q.dim[0], q.dim[2]) } else { (q.dim[2], q.dim[0]) };
                pose = c.poser(&q, [u - l / 2, v - p / 2], tour, [u / 2, v / 2]);
                k += 1;
            }
            if !pose {
                suite.push(q);
            }
        }
        reste = suite;
        r += 14;
    }
    // Deux sentes, qui traversent.
    let d = r.min(RAYON - 10);
    for (a, z) in [([9, -1], [d, 1]), ([-d, -1], [-9, 1]), ([-1, 9], [1, d]), ([-1, -d], [1, -9])] {
        c.v.rues.push(c.cadre(a, z));
    }
}

/// Les Haudenosaunee : les maisons longues d'ecorce d'orme dans leur palissade, les Trois Soeurs autour.
pub(super) fn haudenosaunee(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        sechoir(q, 2, 3, 5);
        for k in 0..17 {
            for (x, z) in [(k, 0), (k, 16), (0, k), (16, k)] {
                if (k - 8i32).abs() > 3 {
                    q.plein([x, 1, z], [x, 3 + (k % 2), z], w::log(w::CHENE_BLANC));
                }
            }
        }
    });
    let longue = |n: i32, poste| voute(9, 7, n, w::planks(w::CHENE_BLANC), w::log(w::HICKORY), n / 6, poste);
    let lots = vec![longue(32, Some(POSTE_FERMIER)), longue(26, Some(POSTE_TISSERAND)), trois_soeurs(), longue(26, None), longue(32, Some(POSTE_TRAPPEUR)), trois_soeurs(), longue(20, Some(POSTE_MENUISIER)), trois_soeurs()];
    cercle(c, p, lots, 28);
}

/// Les Wampanoag : des wigwams de nattes au bord de l'eau, le mais, les sechoirs a poisson, les pieges.
pub(super) fn wampanoag(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        sechoir(q, 1, 2, 6);
        sechoir(q, 10, 2, 5);
        q.met(3, 1, 13, CASIER_HOMARDS, 0);
    });
    let wetu = |poste| voute(7, 5, 7, crate::dyes::terracotta(0), BOTTE_BLE, 1, poste);
    let mut lots = vec![wetu(Some(CASIER_HOMARDS)), wetu(Some(POSTE_FERMIER)), trois_soeurs(), voute(9, 6, 20, w::log(w::BOULEAU_PAPIER), BOTTE_BLE, 3, Some(POSTE_TISSERAND)), wetu(Some(POSTE_DOCTEUR))];
    lots.extend((0..6).map(|k| if k % 3 == 2 { trois_soeurs() } else { wetu(None) }));
    cercle(c, p, lots, 22);
}

/// Les Ojibwes : des wigwams d'ecorce de bouleau, les canoes retournes, les chaudrons du sucre d'erable, le manoomin.
pub(super) fn ojibwe(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        // Un canoe retourne sur ses treteaux.
        for z in 2..=6 {
            q.mets(3, 1, z, if z == 2 || z == 6 { w::fence(w::BOULEAU_PAPIER) } else { AIR });
            q.mets(3, 2, z, w::log(w::BOULEAU_PAPIER));
        }
        meuble(q, 13, 1, 3, EVAPORATEUR, MZ);
        arbre(q, 14, 6, w::ERABLE, 5);
        sechoir(q, 2, 13, 5);
    });
    let wiigwaam = |poste| voute(7, 5, 8, w::log(w::BOULEAU_PAPIER), w::log(w::BOULEAU_PAPIER), 1, poste);
    let mut lots = vec![wiigwaam(Some(POSTE_MENUISIER)), wiigwaam(Some(CASIER_HOMARDS)), wiigwaam(Some(POSTE_CUISINIER)), wiigwaam(Some(POSTE_TRAPPEUR)), wiigwaam(Some(POSTE_DOCTEUR))];
    lots.extend((0..6).map(|_| wiigwaam(None)));
    cercle(c, p, lots, 22);
}

/// Les Cherokees : des maisons de bois et de torchis autour de la maison du conseil a sept cotes, la balle au panier.
pub(super) fn cherokee(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        // Le grand poteau du jeu de balle, et son but au sommet.
        q.plein([3, 1, 3], [3, 9, 3], w::log(w::HICKORY));
        q.mets(3, 10, 3, w::fence(w::HICKORY));
        sechoir(q, 10, 3, 5);
    });
    let asi = |poste| maison_de_torchis(poste);
    let conseil = dome(9, 8, GRASS, w::log(w::HICKORY), Some(KENDAI_POSTE), 2);
    let mut lots = vec![conseil, asi(Some(POSTE_FERMIER)), asi(Some(POSTE_TISSERAND)), trois_soeurs(), asi(Some(POSTE_MENUISIER)), asi(Some(POSTE_DOCTEUR))];
    lots.extend((0..6).map(|k| if k % 3 == 2 { trois_soeurs() } else { asi(None) }));
    cercle(c, p, lots, 24);
}

/// La maison du conseil accueille l'instituteur : le syllabaire de Sequoyah s'y apprend.
const KENDAI_POSTE: B = POSTE_INSTITUTRICE;

fn maison_de_torchis(poste: Option<B>) -> Rc<Maquette> {
    let mut q = Maquette::new(11, 9, 8);
    q.toit = BARDEAUX;
    q.plein([1, 0, 1], [9, 0, 6], DIRT);
    q.murs([1, 1, 1], [9, 3, 6], b(ADOBE));
    q.plein([2, 1, 2], [8, 3, 5], AIR);
    for (x, z) in [(1, 1), (5, 6), (9, 1), (1, 6), (9, 6)] {
        q.plein([x, 1, z], [x, 3, z], w::log(w::HICKORY));
    }
    q.toit_x(0, 10, 0, 7, 4, b(ADOBE));
    q.plein([5, 1, 1], [5, 2, 1], AIR);
    q.mets(5, 1, 3, IRORI);
    q.lit(3, 1, 5, MX);
    q.lit(7, 1, 5, X);
    if let Some(p) = poste {
        q.met(2, 1, 2, p, X);
        q.metier = profession_of_site(p);
    }
    Rc::new(q)
}

/// Les Seminoles : des chickees sur pilotis, ouverts a tous les vents, au toit de palmes.
pub(super) fn seminole(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        sechoir(q, 2, 3, 5);
        for z in 11..=15 {
            q.mets(3, 1, z, w::log(w::CYPRES));
        }
    });
    let chickee = |poste: Option<B>, lits: i32| {
        let mut q = Maquette::new(9, 9, 9);
        q.toit = BARDEAUX;
        for (x, z) in [(1, 1), (7, 1), (1, 7), (7, 7), (1, 4), (7, 4)] {
            q.plein([x, 1, z], [x, 4, z], w::log(w::CYPRES));
        }
        q.plein([1, 2, 1], [7, 2, 7], w::slab(w::CYPRES));
        q.mets(4, 1, 0, w::slab(w::CYPRES));
        let palme = w::leaves(w::CYPRES);
        for k in 0..5 {
            q.plein([k, 5 + k * 3 / 4, 0], [8 - k, 5 + k * 3 / 4, 8], if k % 2 == 0 { BOTTE_BLE } else { palme });
        }
        for k in 0..lits {
            q.plein([2, 2, 3 + 3 * k], [3, 2, 3 + 3 * k], w::planks(w::CYPRES));
            q.lit(3, 3, 3 + 3 * k, MX);
        }
        if let Some(p) = poste {
            q.mets(6, 2, 5, w::planks(w::CYPRES));
            q.met(6, 3, 5, p, MX);
            q.metier = profession_of_site(p);
        }
        Rc::new(q)
    };
    let mut lots = vec![chickee(Some(POSTE_TISSERAND), 2), chickee(Some(POSTE_CUISINIER), 1), chickee(Some(CASIER_HOMARDS), 2), chickee(Some(POSTE_DOCTEUR), 1), trois_soeurs()];
    lots.extend((0..6).map(|k| chickee(None, 1 + k % 2)));
    cercle(c, p, lots, 20);
}

fn plaines(c: &mut Chantier, bandes: [u8; 3], n: usize) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        sechoir(q, 2, 3, 6);
        sechoir(q, 2, 13, 6);
        // Un travois, et les selles.
        q.plein([12, 1, 3], [12, 1, 6], w::fence(w::PONDEROSA));
        q.plein([14, 1, 3], [14, 1, 6], w::fence(w::PONDEROSA));
        q.mets(13, 1, 6, crate::dyes::wool(12));
        q.betes = vec![([14, 1, 9], crate::mobs::UMA), ([12, 1, 10], crate::mobs::UMA), ([2, 1, 8], crate::mobs::UMA)];
    });
    let postes = [POSTE_ELEVEUR, POSTE_TRAPPEUR, POSTE_TISSERAND, POSTE_DOCTEUR, POSTE_CUISINIER];
    let lots = (0..n).map(|k| tipi(if k % 4 == 0 { 5 } else { 4 }, bandes[(k + g as usize) % 3], postes.get(k).copied())).collect();
    cercle(c, p, lots, 22);
}

/// Les Lakotas : le cercle des tipis, ouvert vers l'est, les chevaux, les sechoirs a viande.
pub(super) fn lakota(c: &mut Chantier) {
    plaines(c, [14, 15, 4], 16);
}

/// Les Cheyennes.
pub(super) fn cheyenne(c: &mut Chantier) {
    plaines(c, [11, 4, 13], 14);
}

/// Les Mandans et les Hidatsas : les grandes huttes de terre sur la terrasse du Missouri, les jardins, les bateaux ronds.
pub(super) fn mandan(c: &mut Chantier) {
    let g = c.graine;
    let p = place([GRASS, crate::tsuika::MICHI], g, |q| {
        sechoir(q, 2, 3, 5);
        // Un bateau rond en peau de bison, retourne.
        q.plein([12, 1, 3], [14, 1, 5], crate::dyes::wool(12));
        q.mets(13, 2, 4, crate::dyes::wool(12));
        // Un grenier sur pieds, plein de mais.
        for (x, z) in [(2, 11), (4, 11), (2, 13), (4, 13)] {
            q.plein([x, 1, z], [x, 3, z], w::fence(w::PONDEROSA));
        }
        q.plein([2, 4, 11], [4, 4, 13], BOTTE_BLE);
    });
    let hutte = |poste, lits| dome(8, 7, GRASS, w::log(w::PONDEROSA), poste, lits);
    let mut lots = vec![hutte(Some(POSTE_FERMIER), 4), hutte(Some(POSTE_MARCHAND), 3), trois_soeurs(), hutte(Some(POSTE_TISSERAND), 4), hutte(Some(POSTE_TRAPPEUR), 3), trois_soeurs()];
    lots.extend((0..5).map(|k| if k % 2 == 0 { hutte(None, 4) } else { trois_soeurs() }));
    cercle(c, p, lots, 24);
}

/// Les Pueblos : un village de terre a etages, ses terrasses en gradins, ses echelles, ses fours ronds.
pub(super) fn pueblo(c: &mut Chantier) {
    let g = c.graine;
    let p = place([b(ADOBE), SAND], g, |q| {
        // Deux fours de terre.
        for (x, z) in [(3, 3), (13, 3)] {
            q.plein([x - 1, 1, z - 1], [x + 1, 1, z + 1], b(ADOBE));
            q.mets(x, 2, z, b(ADOBE));
            q.met(x, 1, z + 1, FURNACE, 0);
        }
        sechoir(q, 2, 13, 5);
    });
    let postes = [POSTE_ORPAILLEUR, POSTE_FERMIER, POSTE_TISSERAND, POSTE_CUISINIER, POSTE_MENUISIER, POSTE_DOCTEUR];
    let mut lots: Vec<Rc<Maquette>> = (0..4).map(|k| gradins(3 + (k == 0) as i32, 25 - 4 * (k % 2), postes.get(k as usize).copied(), g >> k)).collect();
    lots.extend((0..3).map(|k| gradins(1 + k % 2, 13, postes.get(4 + k as usize).copied(), g >> (k + 4))));
    lots.extend([trois_soeurs(), trois_soeurs()]);
    cercle(c, p, lots, 26);
}

/// Un corps de batiment de `n` etages, chacun en retrait sur celui du dessous ; on monte par des echelles dehors.
fn gradins(n: i32, l: i32, poste: Option<B>, g: u32) -> Rc<Maquette> {
    let p = 5 + 5 * n;
    let mut q = Maquette::new(l, 4 * n + 4, p);
    let (mur, poutre) = (b(ADOBE), w::log(w::PONDEROSA));
    for e in 0..n {
        let (z0, z1, y) = (1 + 5 * e, p - 1, 4 * e);
        let (a, z) = (e, l - 1 - e);
        q.plein([a, y, z0], [z, y, z1], mur);
        q.murs([a, y + 1, z0], [z, y + 4, z1], mur);
        q.plein([a + 1, y + 1, z0 + 1], [z - 1, y + 3, z1 - 1], AIR);
        q.plein([a, y + 4, z0], [z, y + 4, z1], mur);
        // Les poutres qui depassent, les fenetres bleues, la porte.
        for x in (a + 2..z - 1).step_by(3) {
            q.met(x, y + 4, z0 - 1, poutre, w::AXIS_Z);
            if (x + g as i32) % 2 == 0 {
                q.mets(x, y + 2, z0, SHOJI);
            }
        }
        let xm = a + 4 + (g >> e) as i32 % 3;
        q.porte(xm, y + 1, z0, w::PONDEROSA, Z);
        // Des cloisons tous les six blocs : une famille par piece.
        for x in (a + 7..z - 2).step_by(7) {
            q.plein([x, y + 1, z0 + 1], [x, y + 3, z0 + 4], mur);
            q.plein([x, y + 1, z0 + 2], [x, y + 2, z0 + 2], AIR);
        }
        for x in (a + 2..z - 2).step_by(7) {
            q.lit(x, y + 1, z0 + 3, Z);
            q.pend(x + 2, y + 3, z0 + 2);
        }
        // L'echelle contre le mur de l'etage du dessus.
        if e + 1 < n {
            for k in 1..=4 {
                q.met(z - 1, y + k, z0 - 1, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
            }
            q.mets(z - 1, y + 4, z0 - 1, AIR);
            q.met(z - 1, y + 4, z0 - 1, ROPE_LADDER, crate::signal::attach_index([0, 0, 1]) << 1);
        }
    }
    if let Some(k) = poste {
        q.met(1, 1, 3, k, X);
        q.metier = profession_of_site(k);
    }
    Rc::new(q)
}

/// Les Dine : des hogans de rondins et de terre, loin les uns des autres, la porte a l'est, les moutons, le metier a tisser.
pub(super) fn dine(c: &mut Chantier) {
    let g = c.graine;
    let p = place([crate::tsuika::MICHI, SAND], g, |q| {
        // Le metier dresse dehors, sa couverture a moitie faite.
        for x in [2, 6] {
            q.plein([x, 1, 3], [x, 4, 3], w::fence(w::PONDEROSA));
        }
        q.plein([2, 5, 3], [6, 5, 3], w::fence(w::PONDEROSA));
        for (y, t) in [(1, 14), (2, 0), (3, 15)] {
            q.plein([3, y, 3], [5, y, 3], crate::dyes::wool(t));
        }
        for k in 10..=15 {
            q.mets(k, 1, 2, CLOTURE_RANCH);
            q.mets(k, 1, 7, CLOTURE_RANCH);
            if k > 10 {
                q.mets(15, 1, k - 8, CLOTURE_RANCH);
                q.mets(10, 1, k - 8, CLOTURE_RANCH);
            }
        }
        q.betes = vec![([12, 1, 4], super::betes::MOUTON), ([13, 1, 5], super::betes::MOUTON), ([12, 1, 6], super::betes::MOUTON)];
    });
    let hogan = |poste, lits| dome(6, 6, b(ADOBE), w::log(w::PONDEROSA), poste, lits);
    let mut lots = vec![hogan(Some(POSTE_TISSERAND), 3), hogan(Some(POSTE_ORPAILLEUR), 2), hogan(Some(POSTE_ELEVEUR), 3), hogan(Some(POSTE_DOCTEUR), 2), trois_soeurs()];
    lots.extend((0..4).map(|_| hogan(None, 4)));
    cercle(c, p, lots, 30);
}

/// Une grande maison de planches de cedre, longue de `n` : plusieurs familles, un feu chacune.
fn planches(n: i32, fronton: bool, poste: Option<B>) -> Rc<Maquette> {
    let mut q = Maquette::new(15, 13, n);
    q.toit = BARDEAUX;
    let mur = w::planks(w::SEQUOIA);
    q.plein([1, 0, 1], [13, 0, n - 2], DIRT);
    q.plein([0, 1, 0], [14, 12, n - 1], AIR);
    q.murs([1, 1, 1], [13, 5, n - 2], mur);
    q.toit_z(0, 14, 0, n - 1, 6, mur);
    for z in (1..n - 1).step_by(6) {
        for x in [1, 13] {
            q.plein([x, 1, z], [x, 5, z], w::log(w::SEQUOIA));
        }
    }
    q.plein([7, 1, 1], [7, 2, 1], AIR);
    if fronton {
        for x in [4, 10] {
            q.plein([x, 1, 1], [x, 8, 1], w::log(w::SEQUOIA));
        }
    }
    for (k, z) in (4..n - 4).step_by(6).enumerate() {
        q.mets(7, 1, z, IRORI);
        q.plein([2, 1, z], [3, 1, z + 2], w::planks(w::SEQUOIA));
        q.plein([11, 1, z], [12, 1, z + 2], w::planks(w::SEQUOIA));
        q.lit(2, 2, z, Z);
        q.lit(12, 2, z, Z);
        if k % 2 == 1 {
            sechoir(&mut q, 5, z + 2, 5);
        }
    }
    if let Some(p) = poste {
        q.met(7, 1, n - 3, p, MZ);
        q.metier = profession_of_site(p);
    }
    Rc::new(q)
}

fn cote(c: &mut Chantier, makah: bool) {
    let g = c.graine;
    let p = place([GRASS, GRAVEL], g, |q| {
        // Une grande pirogue taillee dans un seul tronc.
        for z in 2..=13 {
            let d = (z == 2 || z == 13) as i32;
            for x in [2 + d, 4 - d] {
                q.mets(x, 1, z, w::log(w::SEQUOIA));
            }
            q.mets(3, 1, z, w::slab(w::SEQUOIA));
        }
        q.mets(3, 2, 2, w::log(w::SEQUOIA));
        sechoir(q, 10, 2, 6);
        sechoir(q, 10, 4, 6);
        if makah {
            q.plein([7, 1, 14], [11, 1, 14], BONE_BLOCK);
        }
    });
    let postes = [CASIER_HOMARDS, POSTE_MENUISIER, POSTE_TISSERAND, POSTE_MARCHAND, POSTE_CUISINIER];
    let lots = (0..7).map(|k| planches(if k % 2 == 0 { 28 } else { 20 }, !makah && k % 2 == 0, postes.get(k).copied())).collect();
    cercle(c, p, lots, 28);
}

/// Les Makahs : les longues maisons de planches de cedre face a l'ocean, les pirogues, les os de baleine.
pub(super) fn makah(c: &mut Chantier) {
    cote(c, true);
}

/// Les Chinooks : les maisons de planches du grand fleuve, carrefour de tous les commerces de la cote.
pub(super) fn chinook(c: &mut Chantier) {
    cote(c, false);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::Seed;

    /// H3 : les douze villages se batissent sur leur contree, logent leurs gens, ont leurs metiers, et n'offrent rien a
    /// piller ; tant que leurs lecteurs n'ont pas relu, aucun ne se fonde.
    #[test]
    fn les_villages_des_nations_se_batissent_sans_rien_a_piller() {
        assert!(!OUVERTES, "les lecteurs des nations ont-ils relu ?");
        let seed = crate::terre::graine(Seed::current(2026), crate::terre::USA);
        let nations: Vec<_> = SORTES.iter().filter(|s| s.nation()).collect();
        assert_eq!(nations.len(), 12);
        for s in nations {
            let mut mieux = (0, 0, 0);
            let mut n = 0;
            for k in 0..60_000i32 {
                let (x, z) = (-((hash(k, 1, 0, 11) % 12_000) as i32), (hash(k, 2, 0, 11) % 4_000) as i32 - 2_000);
                let (h, p) = crate::usa::colonne(seed, x, z);
                if h <= seed.sea() + 2 || !s.contrees.contains(&p) {
                    continue;
                }
                n += 1;
                if n > 12 {
                    break;
                }
                let v = batir(seed, s, x, z);
                assert!(v.batis.iter().all(|b| b.maquette.cases.iter().flatten().all(|c| c.0 != CHEST && c.0 != TARU)), "{} : un coffre", s.nom);
                let (lits, metiers) = v.compte();
                if v.batis.len() > mieux.0 {
                    mieux = (v.batis.len(), lits, metiers.len());
                }
            }
            assert!(mieux.0 >= 7 && mieux.1 > mieux.2 && mieux.2 >= 4, "{} : {mieux:?}", s.nom);
        }
    }
}

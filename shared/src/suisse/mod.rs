//! La Suisse (`docs/plan-suisse.md`) : une traversee des Alpes, du Jura au Tessin puis en miroir (`regions`), le
//! relief de chaque region et ses cols (`relief`), trente-huit contrees sur cinq etages (`contrees`), son sous-sol
//! (`mines`). Le reste du jeu n'y entre que par la fiche du pays (`terre::Nation`).
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::{Pays, Seed};
use crate::terre::{Nation, Sol, SUISSE, VIERGE};
use crate::trees::{self as tr, Cell};
use crate::util::{hash, Rng};
use crate::woods::LEAF_WILD;
use std::collections::HashMap;

pub mod avalanches;
pub mod bourgs;
pub mod ciel;
pub mod cite;
pub mod coffres;
pub mod contrees;
pub mod croisees;
pub mod meubles;
pub mod habits;
pub mod haltes;
pub mod cuisine;
pub mod donjons;
pub mod langues;
pub mod airs;
pub mod carnet;
pub mod dits;
pub mod jass;
pub mod ouvrages;
pub mod metiers;
pub mod mines;
pub mod regions;
pub mod relief;
pub mod ski;
pub mod villages;
pub mod voies;
pub mod bateaux;
pub mod betes;
pub mod faune;
pub mod cultures;
pub mod fromage;
pub mod horlogerie;
pub mod montagne;
// Etape 3, alpage : les vignes et les vergers, le bisse, le foin, l'alpage (B2, B3, B5).
pub mod alpage;
pub mod bisse;
pub mod foin;
pub mod vergers;
// Etape 3, eaux et glaces (A6 a A10).
pub mod eaux;
pub mod glaciers;
pub mod grottes;
pub mod merveilles;
pub mod plantes;

pub use contrees::{COLLINES_CULTIVEES, CONTREES};

/// La fiche de la Suisse.
pub const NATION: Nation = Nation {
    terre: SUISSE,
    mot: "suisse",
    nom: "Suisse",
    avec_article: "la Suisse",
    // Zermatt, au pied du Cervin.
    foyer: (46.0207, 7.7491),
    frontiere: "Suisse",
    sceau: crate::portail::SCEAU_SUISSE,
    voile: crate::portail::VOILE_SUISSE,
    couleurs: [0xC8102E, 0xE8586A, 0xFFFFFF],
    // Seize heures d'avance, c'est-a-dire huit de retard : l'ecart de l'hiver.
    decalage: 16.0 / 24.0,
    sol: Some(Sol {
        chunk,
        colonne,
        dessus,
        arbres: |p| contrees::terrain(p).arbres,
        habitant: betes::HABITANT,
        villages: Some(&villages::URBANISME),
        lieux,
        chercher,
        village: crate::villages::chercher,
        boites: crate::villages::boites,
        betes: crate::villages::habitants,
    }),
    contrees: CONTREES,
    metiers: &[(metiers::PREMIER, metiers::METIERS)],
    monnaie: crate::apport::FRANC,
    recettes: |v| {
        recettes(v);
        fromage::recettes(v);
        horlogerie::recettes(v);
        montagne::recettes(v);
        croisees::recettes(v);
        ski::recettes(v);
        vergers::recettes(v);
        bisse::recettes(v);
        foin::recettes(v);
        alpage::recettes(v);
        meubles::recettes(v);
        cuisine::recettes(v);
        habits::recettes(v);
    },
    // Les betes de ferme et les chiens (B4, B6), les creatures de la nuit (B11) et les betes sauvages (B7 a B10),
    // chacune dans sa tranche ; le fromage et les champs
    // ont leurs recettes (M5, B1), l'horlogerie (M6) et la montagne (M8) aussi.
    betes: &[(betes::NUITS_DEBUT, betes::NUITS), (betes::FERME, betes::BETES_DE_FERME), (faune::FAUNE, faune::SAUVAGES), (betes::LEGENDES_DEBUT, betes::LEGENDES), (betes::AIDES_DEBUT, betes::AIDES)],
    ferme: Some(&betes::FERME_SUISSE),
    cuit: |id| fromage::cuit(id).or_else(|| vergers::cuit(id)),
    ciel: Some(&crate::ciel::Ciel { temps: ciel::temps, tornades: ciel::tornades, geyser: ciel::geyser, teintes: &ciel::TEINTES, avalanches: true }),
    // Etape 2 : on peut y vivre, elle entre au tirage du pays de depart.
    pret: true,
    coffres: coffres::table,
    lignes: Some(&voies::LIGNES),
    commune: Some(&ouvrages::COMMUNE),
    carnet: Some(&carnet::CARNET),
    ..VIERGE
};

/// Les lieux que `/sagasu` trouve ici : les villages, les petits lieux, les donjons, les merveilles, les grottes.
fn lieux() -> Vec<String> {
    let villes = villages::SORTES.iter().map(|s| s.mot().to_string());
    villes.chain(haltes::HALTES.iter().map(|h| h.mot.to_string())).chain(donjons::DONJONS.iter().map(|d| d.mot.to_string())).chain(merveilles::SORTES.iter().map(|m| m.mot().to_string())).chain(grottes::SORTES.iter().map(|g| g.mot().to_string())).collect()
}

fn chercher(seed: Seed, mot: &str, x: i32, z: i32) -> Option<(&'static str, Option<[i32; 3]>)> {
    if let Some(m) = merveilles::SORTES.into_iter().find(|m| m.mot() == mot) {
        return Some((m.nom(), merveilles::chercher(seed, m, x, z)));
    }
    if let Some(g) = grottes::SORTES.into_iter().find(|g| g.mot() == mot) {
        return Some((g.nom(), grottes::chercher(seed, g, x, z, 6400)));
    }
    if let Some(d) = donjons::DONJONS.iter().find(|d| d.mot == mot) {
        return Some((d.sorte.nom, donjons::chercher(seed, mot, x, z, 12_800)));
    }
    if let Some(h) = haltes::HALTES.iter().find(|h| h.mot == mot) {
        return Some((h.sorte.nom, haltes::chercher(seed, mot, x, z, 6400)));
    }
    let s = villages::SORTES.iter().find(|s| s.mot() == mot)?;
    Some((s.nom, crate::villages::chercher_sorte(seed, x, z, 12_800, |v| std::ptr::eq(v, s))))
}

/// Le sol d'une colonne et sa contree.
pub fn colonne(seed: Seed, x: i32, z: i32) -> (i32, Pays) {
    let c = eaux::colonne(seed, x, z);
    (c.h, contrees::contree(seed, x, z, &c))
}

/// Le dessus d'une colonne au sol `h`, son remplissage et l'epaisseur du remplissage.
pub fn dessus(seed: Seed, x: i32, z: i32, h: i32, pays: Pays, raide: bool) -> (B, B, i32) {
    contrees::dessus(seed, x, z, h, pays, raide)
}

/// Les colonnes autour d'un chunk, calculees une fois.
struct Autour {
    seed: Seed,
    vues: std::cell::RefCell<HashMap<(i32, i32), (i32, Pays)>>,
}

impl Autour {
    fn colonne(&self, x: i32, z: i32) -> (i32, Pays) {
        if let Some(c) = self.vues.borrow().get(&(x, z)) {
            return *c;
        }
        let c = colonne(self.seed, x, z);
        self.vues.borrow_mut().insert((x, z), c);
        c
    }
}

/// Jusqu'ou un arbre voisin deborde sur le chunk.
const LOIN: i32 = 9;
/// Le plus large des houppiers.
const HOUPPIER: i32 = 7;
/// Le plus serre des bois, en essais pour dix mille colonnes.
const SERRE: u32 = 240;

/// L'arbre qui pousse a cette colonne, sans regarder ses voisins : sa forme et son tirage.
fn graine_d_arbre(a: &Autour, x: i32, z: i32) -> Option<(tr::Forme, u32)> {
    let r = hash(x, 0x5E1, z, a.seed.n);
    if r % 10_000 >= SERRE {
        return None;
    }
    let (h, pays) = a.colonne(x, z);
    let (essais, sortes) = contrees::terrain(pays).arbres;
    if r % 10_000 >= essais || sortes.is_empty() || h <= a.seed.sea() {
        return None;
    }
    let total: u32 = sortes.iter().map(|s| s.1).sum();
    let mut k = hash(x, 0x5E2, z, a.seed.n) % total;
    let kind = sortes.iter().find(|s| if k < s.1 { true } else { k -= s.1; false })?.0;
    let (top, _, _) = contrees::dessus(a.seed, x, z, h, pays, false);
    (is_dirt(top) || matches!(top, GRASS | MOSS)).then_some((kind, r))
}

/// L'arbre de cette colonne, s'il n'est pas a l'ombre d'un plus fort que lui.
fn arbre(a: &Autour, x: i32, z: i32) -> Option<tr::Forme> {
    let (kind, r) = graine_d_arbre(a, x, z)?;
    let c = tr::crown(kind);
    for dz in -HOUPPIER..=HOUPPIER {
        for dx in -HOUPPIER..=HOUPPIER {
            if (dx, dz) == (0, 0) || hash(x + dx, 0x5E1, z + dz, a.seed.n) % 10_000 >= SERRE {
                continue;
            }
            let Some((k2, r2)) = graine_d_arbre(a, x + dx, z + dz) else { continue };
            if (r2, dx, dz) < (r, 0, 0) && dx * dx + dz * dz <= (c.max(tr::crown(k2))).pow(2) {
                return None;
            }
        }
    }
    Some(kind)
}

pub fn chunk(seed: Seed, cx: i32, cz: i32) -> Chunk {
    let mut c = Chunk::new();
    let (x0, z0, mer) = (cx * 16, cz * 16, seed.sea());
    let autour = Autour { seed, vues: Default::default() };
    let mut hs = [[0i32; 16]; 16];
    let mut pays = [[COLLINES_CULTIVEES; 16]; 16];
    let mut regions = [[regions::Region::Plateau; 16]; 16];
    let mut lits = [[false; 16]; 16];
    let mut eaux = [[mer; 16]; 16];
    let mut chemins = [[false; 16]; 16];
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let col = eaux::colonne(seed, x, z);
        let p = contrees::contree(seed, x, z, &col);
        (hs[lz][lx], pays[lz][lx], lits[lz][lx], eaux[lz][lx], regions[lz][lx]) = (col.h, p, col.riviere, col.eau, col.lieu.region);
        chemins[lz][lx] = col.trait_ == relief::Trait::Chemin;
        autour.vues.borrow_mut().insert((x, z), (col.h, p));
    }
    let bourgs = crate::villages::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    let voies = crate::voies::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    let raide = |lx: usize, lz: usize| {
        let h = |x: usize, z: usize| hs[z.min(15)][x.min(15)];
        h(lx, lz + 1) - h(lx, lz.saturating_sub(1)) >= 4 || h(lx.saturating_sub(1), lz) - h(lx + 1, lz) >= 4 || h(lx, lz.saturating_sub(1)) - h(lx, lz + 1) >= 5 || h(lx + 1, lz) - h(lx.saturating_sub(1), lz) >= 5
    };
    // La roche, l'eau et les grottes.
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
        let eau = eaux[lz][lx];
        for y in 0..=h.max(eau) {
            let b = match y {
                0 => BEDROCK,
                y if y > h => WATER,
                y if y < crate::gen::SLATE_Y => SLATE,
                _ => STONE,
            };
            c.set(lx, y as usize, lz, b);
        }
        let nappe = crate::gen::water_table(seed, x, z);
        // Sous l'eau et sous le chemin des cols, les grottes restent loin du sol.
        let haut = if h <= mer + 2 || eau > mer { h - 12 } else if chemins[lz][lx] { h - 8 } else if bourgs.iter().any(|v| v.tient(x, z, 10)) { h - 16 } else { h };
        for y in 1..=haut {
            if crate::gen::cave_deep(seed, x, y, z, h) || crate::gen::ravine(seed, x, y, z, h) {
                c.set(lx, y as usize, lz, if y <= 10 { LAVA } else if y <= nappe { WATER } else { AIR });
            }
        }
    }
    crate::gen::ores_deep(&mut c, seed, cx, cz, &hs);
    // La roche du pays et son sol.
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h, p) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx], pays[lz][lx]);
        let (mut top, mut fill, n) = contrees::dessus(seed, x, z, h, p, raide(lx, lz));
        if chemins[lz][lx] && h > mer {
            // Le chemin muletier : de la terre battue, du gravier la ou rien ne pousse.
            (top, fill) = if contrees::etage(seed, x, z, h - mer) >= contrees::Etage::Alpage { (GRAVEL, GRAVEL) } else { (crate::tsuika::MICHI, DIRT) };
        }
        let creux = (hash(x >> 2, 0x5E3, z >> 2, seed.n) % 5) as i32;
        for y in (1..=h).rev() {
            let fond = h - y;
            let cur = c.get(lx, y as usize, lz);
            if matches!(cur, AIR | WATER | LAVA) {
                continue;
            }
            let b = if fond == 0 {
                top
            } else if fond < n {
                fill
            } else if matches!(cur, STONE | SLATE) {
                match contrees::roche_a(p, fond + creux) {
                    Some(r) => r,
                    None if fond > 52 => break,
                    None => continue,
                }
            } else {
                continue;
            };
            c.set(lx, y as usize, lz, b);
        }
        // Le lit du fleuve : des galets.
        if lits[lz][lx] && c.get(lx, h as usize, lz) != AIR {
            c.set(lx, h as usize, lz, GRAVEL);
            c.set(lx, h as usize - 1, lz, GRAVEL);
        }
        // La glace bleue au coeur du glacier.
        if p == contrees::GRAND_GLACIER && !raide(lx, lz) {
            for y in h - 6..h - 2 {
                if y > 0 && hash(x, y, z, seed.n) % 3 == 0 {
                    c.set(lx, y as usize, lz, crate::kori::AOGORI);
                }
            }
        }
    }
    glaciers::poser(&mut c, seed, cx, cz, &hs, &pays, &autour);
    // Le terrain epouse les villages avant que rien n'y pousse.
    for v in &bourgs {
        crate::villages::barbe(&mut c, v, cx, cz, mer, &mut hs);
    }
    mines::poser(&mut c, seed, cx, cz, &hs, &regions);
    grottes::poser(&mut c, seed, cx, cz, &hs, &regions);
    plantes(&mut c, seed, x0, z0, &hs, &pays, &chemins, &bourgs);
    plantes::poser(&mut c, seed, x0, z0, &hs, &pays, &chemins);
    // Les arbres, ceux des colonnes voisines compris ; jamais sur le chemin, ni dans un couloir d'avalanche (A13).
    let couloirs = avalanches::couloirs_dans(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    for z in z0 - LOIN..z0 + 16 + LOIN {
        for x in x0 - LOIN..x0 + 16 + LOIN {
            if bourgs.iter().any(|v| v.tient(x, z, 8)) || avalanches::dans(&couloirs, x, z) || voies.iter().any(|v| v.touche([x - 4, z - 4, x + 4, z + 4])) {
                continue;
            }
            let Some(kind) = arbre(&autour, x, z) else { continue };
            if !plantes::pousse(seed, x, z) {
                continue;
            }
            if (z - z0).clamp(0, 15) == z - z0 && (x - x0).clamp(0, 15) == x - x0 && chemins[(z - z0) as usize][(x - x0) as usize] {
                continue;
            }
            if relief::chemin(seed, x, z, &regions::lieu(seed, x, z)).0 < 3.5 {
                continue;
            }
            planter(&mut c, &autour, x0, z0, (x, z), kind);
        }
    }
    for v in &voies {
        crate::voies::poser(&mut c, seed, v, cx, cz, &hs);
    }
    for v in &bourgs {
        crate::villages::dresser(&mut c, seed, v, cx, cz, mer, &hs);
    }
    bateaux::poser_relais(&mut c, seed, cx, cz, &hs);
    let familles = pays.map(|r| r.map(|p| p.family()));
    crate::gen::freeze_top(&mut c, seed, &familles, &pays, &hs, (x0, z0));
    c
}

/// Les recettes de la Suisse.
fn recettes(v: &mut Vec<crate::craft::Recipe>) {
    use crate::apport::*;
    use crate::craft::{add, add_any};
    use crate::items::*;
    // La pierre a batir se taille a l'etabli comme au tailleur (`ishikiri`) ; le crepi et le sgraffito se font a la
    // chaux.
    let b = |f: usize| crate::ishi::block(f) as Id;
    add(v, &["SS", "SS"], &[('S', b(crate::ishi::CALCAIRE_JAUNE))], b(crate::ishi::CALCAIRE_JAUNE_TAILLE), 4);
    add(v, &["SS", "SS"], &[('S', b(crate::ishi::MOLASSE))], b(crate::ishi::MOLASSE_TAILLEE), 4);
    add(v, &["SS", "SS"], &[('S', b(crate::ishi::MARBRE_BLANC))], b(crate::ishi::MARBRE_POLI), 4);
    add(v, &["SS", "SS"], &[('S', b(crate::ishi::GNEISS))], b(crate::ishi::DALLES_GNEISS), 4);
    add(v, &["SS", "SS"], &[('S', b(crate::ishi::ARDOISE_NOIRE))], b(crate::ishi::TOIT_ARDOISE_NOIRE), 4);
    add_any(v, &[COBBLE as Id, COBBLE as Id, GRAVEL as Id], b(crate::ishi::PIERRE_SECHE), 2);
    add_any(v, &[b(crate::ishi::CALCAIRE_JAUNE), SAND as Id, WATER_BUCKET], b(crate::ishi::CREPI_BLANC), 4);
    add_any(v, &[b(crate::ishi::CREPI_BLANC), CHARCOAL], b(crate::ishi::SGRAFFITO), 1);
    add(v, &["B B", "BBB"], &[('B', crate::blocks::BRICK as Id)], b(crate::ishi::TUILE_PLATE), 8);
    add(v, &["I I", "III"], &[('I', COPPER_INGOT)], b(crate::ishi::CUIVRE_VERT), 1);
    add_any(v, &[crate::woods::log(crate::woods::EPICEA) as Id, CHARCOAL], b(crate::ishi::MADRIER_NOIRCI), 2);
    add(v, &["PSP", "SPS", "PSP"], &[('P', crate::woods::planks(crate::woods::EPICEA) as Id), ('S', b(crate::ishi::CREPI_BLANC))], b(crate::ishi::COLOMBAGE), 5);
    add(v, &["PP"], &[('P', crate::woods::slab(crate::woods::MELEZE) as Id)], b(crate::ishi::TAVILLONS), 4);
    // Ce que vendent les metiers se fait aussi a la main.
    add_any(v, &[WHEAT as Id, WHEAT as Id, WHEAT as Id, SEL], PAIN_SEIGLE, 2);
    // Les postes des metiers, chacun dans son bois.
    let p = |e| crate::woods::planks(e) as Id;
    use crate::woods::*;
    add(v, &["PPP", "S S"], &[('P', p(EPICEA)), ('S', STICK)], BANC_TRAITE as Id, 1);
    add(v, &["PIP", "P P", "PPP"], &[('P', p(CHATAIGNIER)), ('I', IRON_INGOT)], PRESSOIR_VIN as Id, 1);
    add(v, &["TTT", "PPP"], &[('T', TSUNA), ('P', p(MELEZE))], BUREAU_GUIDES as Id, 1);
    add(v, &["III", " C ", "PPP"], &[('I', IRON_INGOT), ('C', CRISTAL_ROCHE), ('P', p(AROLE))], ETAU_CRISTAUX as Id, 1);
    add(v, &["I I", "IKI", "PPP"], &[('I', IRON_INGOT), ('K', KAKAO_MAME), ('P', p(NOYER))], CONCHE as Id, 1);
    add(v, &["MMM", "M M", "MMM"], &[('M', b(crate::ishi::MOLASSE))], FOUR_PAIN as Id, 1);
    add(v, &["II", "PP"], &[('I', IRON_INGOT), ('P', p(TILLEUL))], ETABLI_GOUGES as Id, 1);
    add(v, &["SSS", "PPP"], &[('S', STRING), ('P', p(CERISIER))], METIER_BRODER as Id, 1);
    add(v, &["LL", "SS"], &[('L', crate::woods::log(SAPIN_BLANC) as Id), ('S', STICK)], CHEVALET as Id, 1);
    add(v, &["BB", "PP"], &[('B', BOOK), ('P', p(HETRE))], RECEPTION as Id, 1);
    add_any(v, &[WHEAT as Id, WHEAT as Id, EGG, MILK_BUCKET], TRESSE, 2);
    add_any(v, &[WHEAT as Id, crate::items::KAKAO_MAME, HACHIMITSU], BISCOME, 2);
    add_any(v, &[CRISTAL_ROCHE, CRISTAL_ROCHE], LENTILLE, 1);
    add_any(v, &[STRING, STRING, STRING], DENTELLE, 1);
    add_any(v, &[crate::woods::planks(crate::woods::AROLE) as Id, crate::dyes::dye(14)], MASQUE_FETE, 1);
    // Le papier de lin d'ici vaut le washi.
    for papier in [WASHI, PAPIER_CHIFFON] {
        add(v, &["WWW", "PPP"], &[('W', papier), ('P', p(FRENE))], POSTE_GUICHET as Id, 1);
        add_any(v, &[papier, STRING], COLIS, 1);
        add_any(v, &[papier, CRISTAL_ROCHE, INK_SAC], CARTE_COLS, 1);
    }
}

/// Pose sur ce chunk ce qui lui revient de l'arbre au pied en (`x`, `z`).
fn planter(c: &mut Chunk, a: &Autour, x0: i32, z0: i32, (x, z): (i32, i32), kind: tr::Forme) {
    let h = a.colonne(x, z).0;
    let mer = a.seed.sea();
    let at = |p: [i32; 3]| {
        let y = h + 1 + p[1];
        if y <= a.colonne(x + p[0], z + p[2]).0 {
            Cell::Hard
        } else if y <= mer {
            Cell::Water
        } else {
            Cell::Air
        }
    };
    let mut rng = Rng::new((hash(x, 0x5E4, z, a.seed.n) as u64) << 32 | hash(z, 0x5E5, x, a.seed.n) as u64);
    let Some(t) = tr::build(kind, &mut rng, h + 1, H as i32, &at) else { return };
    let place = |p: [i32; 3]| {
        let (lx, y, lz) = (x + p[0] - x0, h + 1 + p[1], z + p[2] - z0);
        ((0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32).contains(&y)).then_some((lx as usize, y as usize, lz as usize))
    };
    let tendre = |b: B| b == AIR || b == TALLGRASS || b == WARABI || crate::apport::plante_de(b) || crate::kusa::double(b) || crate::flowers::any(b);
    for s in &t.soil {
        if let Some((ux, uy, uz)) = place(*s) {
            let cur = c.get(ux, uy, uz);
            if cur != AIR && cur != WATER && t.turns_soil(cur) {
                c.set(ux, uy, uz, t.soil_block());
            }
        }
    }
    for p in &t.leaves {
        if let Some((ux, uy, uz)) = place(*p).filter(|q| tendre(c.get(q.0, q.1, q.2))) {
            crate::gen::set_m(c, ux, uy, uz, t.leaf(), LEAF_WILD);
        }
    }
    for (p, axe) in &t.logs {
        if let Some((ux, uy, uz)) = place(*p) {
            let cur = c.get(ux, uy, uz);
            if tendre(cur) || foliage(cur) || cur == WATER {
                crate::gen::set_m(c, ux, uy, uz, t.log(), *axe);
            }
        }
    }
    for (p, b, m) in &t.extra {
        if let Some((ux, uy, uz)) = place(*p) {
            if c.get(ux, uy, uz) == AIR {
                crate::gen::set_m(c, ux, uy, uz, *b, *m);
            }
        }
    }
}

/// Les herbes et les fleurs, par taches ; les herbes de l'eau peu profonde.
fn plantes(c: &mut Chunk, seed: Seed, x0: i32, z0: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], chemins: &[[bool; 16]; 16], bourgs: &[std::rc::Rc<crate::villages::Village>]) {
    let mer = seed.sea();
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h, p) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx], pays[lz][lx]);
        let r = hash(x, 0x5E6, z, seed.n);
        let r2 = hash(x, 0x5E7, z, seed.n);
        let hu = h as usize;
        if !opaque(c.get(lx, hu, lz)) || hu + 45 >= H || chemins[lz][lx] {
            continue;
        }
        if h < mer {
            if r % 4 == 0 && (2..20).contains(&(mer - h)) {
                crate::gen::set_m(c, lx, hu + 1, lz, WATER, AMAMO_SHORT);
            }
            continue;
        }
        if c.get(lx, hu + 1, lz) != AIR {
            continue;
        }
        let (part, sortes) = contrees::terrain(p).herbes;
        if sortes.is_empty() {
            continue;
        }
        let tache = crate::util::noise2(x as f64 * 0.045, z as f64 * 0.045, seed.wrapping_add(0x5E8)) as f64;
        if (r % 1000) as f64 >= part as f64 * (1.0 + tache * 0.6) {
            continue;
        }
        let total: u32 = sortes.iter().map(|s| s.1).sum();
        let mut k = if r2 % 3 == 0 { ((tache * 0.5 + 0.5).clamp(0.0, 0.999) * total as f64) as u32 } else { r2 / 3 % total };
        let Some(&(b, _)) = sortes.iter().find(|s| if k < s.1 { true } else { k -= s.1; false }) else { continue };
        if !crate::items::support_ok(b, c.get(lx, hu, lz)) {
            continue;
        }
        if crate::kusa::double(b) {
            if bourgs.iter().any(|v| v.tient(x, z, 5)) {
                continue;
            }
            c.set(lx, hu + 1, lz, b);
            crate::gen::set_m(c, lx, hu + 2, lz, b, DOOR_UPPER);
        } else {
            crate::gen::set_m(c, lx, hu + 1, lz, b, if crate::apport::agee(b) { 2 + (r2 >> 9 & 1) as u8 } else { 0 });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registre::PAYS;
    use crate::terre::{self, USA};

    /// F6 et fin de l'etape 2 : un pays pret, a la suite des USA, dont le sol est plein et se parcourt a pied.
    #[test]
    fn la_suisse_sort_au_tirage() {
        assert!(NATION.pret && terre::nation(SUISSE).is_some_and(|n| n.mot == "suisse"));
        // Trois pays prets : chacun a sa part du tirage.
        let nes = (0..3000).filter(|g| terre::naissance(*g, None) == SUISSE).count();
        assert!((700..1300).contains(&nes), "{nes} parties sur 3000 naissent en Suisse");
        assert_eq!(terre::naissance(5, Some(SUISSE)), SUISSE, "et elle se choisit");
        // On y nait sur le Plateau.
        assert_eq!(regions::lieu(terre::graine(Seed::current(7), SUISSE), 0, 0).region, regions::Region::Plateau);
        // Rien de ce qu'elle ajoute ne prend la place d'un autre pays.
        let des_usa = terre::nation(USA).unwrap().contrees;
        assert!(des_usa.iter().all(|c| CONTREES.iter().all(|s| s.numero > c.numero)));
        assert_eq!(crate::pays::contree(PAYS + 48).map(|c| c.mot), Some("collines_cultivees"));

        let seed = terre::graine(Seed::current(7), SUISSE);
        let (mut sec, mut lacs, mut ravines) = (0, 0, 0);
        for (cx, cz) in (-12..12).flat_map(|x| (-12..12).map(move |z| (x * 9, z * 23))) {
            let c = chunk(seed, cx, cz);
            let (x, z) = (cx * 16 + 8, cz * 16 + 8);
            let (h, p) = colonne(seed, x, z);
            assert!(contrees::rang(p).is_some());
            assert_eq!(c.get(8, 0, 8), BEDROCK);
            // Une ravine peut ouvrir la colonne jusqu'au fond : rarement.
            if !(h - 12..=h).any(|y| c.get(8, y as usize, 8) != AIR) {
                ravines += 1;
            }
            if h > seed.sea() { sec += 1 } else { lacs += 1 }
        }
        assert!(sec > lacs * 2 && lacs > 5, "{sec} a pied, {lacs} dans l'eau");
        assert!(ravines <= 4, "{ravines} colonnes vides");
        assert!(chunk(seed, 3, -2).encode() == chunk(seed, 3, -2).encode());
    }

    /// A11 : la neige suit les etages. Au-dessus de 175 blocs, elle couvre tout ; sous 115, jamais, meme en haute
    /// montagne. Le Japon et les USA gardent leur neige (rien de leur generation n'a change).
    #[test]
    fn la_neige_par_etage() {
        let seed = terre::graine(Seed::current(7), SUISSE);
        let (mut haut, mut haut_blanc, mut bas, mut bas_blanc) = (0, 0, 0, 0);
        let places: Vec<(i32, i32)> = (0..40).flat_map(|i| (0..30).map(move |j| (i * 3 - 60, 160 + j * 2))).collect();
        let vus = crate::util::en_parallele(&places, |&(cx, cz)| {
            let c = chunk(seed, cx, cz);
            let (h, _) = colonne(seed, cx * 16 + 8, cz * 16 + 8);
            let y = (1..H - 1).rev().find(|y| c.get(8, *y, 8) != AIR).unwrap();
            let blanc = matches!(c.get(8, y, 8), SNOW | SNOW_LAYER | crate::kori::ASSHUKU);
            (h - seed.sea(), blanc)
        });
        for (h, blanc) in vus {
            if h > 175 {
                haut += 1;
                haut_blanc += blanc as i32;
            } else if h < 115 {
                bas += 1;
                bas_blanc += blanc as i32;
            }
        }
        assert!(haut > 20 && haut_blanc * 10 >= haut * 9, "{haut_blanc} blancs sur {haut} en haut");
        assert!(bas > 20 && bas_blanc == 0, "{bas_blanc} blancs sur {bas} en bas");
    }

    /// A14 : par temps clair, du Plateau, on voit les cimes : une cime ou un glacier au bout d'une ligne de vue que nul
    /// relief ne coupe, a mille cinq cents blocs au plus. La plus proche est a onze cents blocs.
    #[test]
    fn les_cimes_se_voient_du_plateau() {
        let seed = terre::graine(Seed::current(7), SUISSE);
        let vue = |x: i32| {
            let hs: Vec<(i32, Pays)> = (0..3000).step_by(8).map(|z| colonne(seed, x, z)).collect();
            (0..hs.len()).step_by(4).filter(|i| regions::lieu(seed, x, *i as i32 * 8).region == regions::Region::Plateau).any(|i| {
                let oeil = hs[i].0 as f64 + 2.0;
                let mut pente = f64::MIN;
                (i + 1..hs.len().min(i + 188)).any(|j| {
                    let p = (hs[j].0 as f64 + 1.0 - oeil) / (j - i) as f64;
                    let libre = p > pente;
                    pente = pente.max(p);
                    libre && matches!(hs[j].1, contrees::CIMES | contrees::GRAND_GLACIER)
                })
            })
        };
        let vues = (-2048..=2048).step_by(256).filter(|x| vue(*x)).count();
        assert!(vues >= 6, "{vues} lignes de vue sur 17");
    }

    /// Pour les photos en jeu (A3) : un endroit de chaque contree pres du depart, et le premier bourg, pour la graine
    /// 7. `cargo test -p shared -- --ignored ou_photographier --nocapture`.
    #[test]
    #[ignore]
    fn ou_photographier() {
        let seed = terre::graine(Seed::current(7), SUISSE);
        let v = crate::villages::chercher(seed, 0, 0, 6000).unwrap();
        println!("bourg {} {} {}", v[0], v[1], v[2]);
        let mut vus = std::collections::HashMap::new();
        for r in 0..240 {
            for k in 0..(8 * r.max(1)) {
                let a = k as f64 / (8 * r.max(1)) as f64 * std::f64::consts::TAU;
                let (x, z) = ((a.cos() * r as f64 * 32.0) as i32, (a.sin() * r as f64 * 32.0) as i32);
                let (h, p) = colonne(seed, x, z);
                vus.entry(p).or_insert((x, z, h));
            }
        }
        for c in CONTREES {
            match vus.get(&Pays::Autre(c.numero)) {
                Some((x, z, h)) => println!("contree {} {x} {z} {h}", c.mot),
                None => println!("absente {}", c.mot),
            }
        }
    }

    /// Pour les photos de l'etape 3 : les merveilles, les grottes, la harde, un couloir d'avalanche, et les jours de
    /// chaque temps. `cargo test -p shared -- --ignored ou_photographier_la_montagne --nocapture`.
    #[test]
    #[ignore]
    fn ou_photographier_la_montagne() {
        let seed = terre::graine(Seed::current(7), SUISSE);
        for m in merveilles::SORTES {
            println!("{} {:?}", m.mot(), merveilles::chercher(seed, m, 0, 0));
        }
        for g in grottes::SORTES {
            println!("{} {:?}", g.mot(), grottes::chercher(seed, g, 0, 0, 6400));
        }
        println!("harde {:?} parc {:?}", faune::harde(seed), faune::parc(seed));
        for t in eaux::autour(seed, -600, 2000, 600, 2900).iter().filter(|t| t.glacier).take(3) {
            println!("torrent front {:?} bout {:?} lac {:?}", t.front(), t.bout(), t.lac.is_some());
        }
        let mut c = avalanches::couloirs_dans(seed, -1200, 2000, 1200, 2800);
        c.sort_by_key(|c| std::cmp::Reverse(c.points.len()));
        for c in c.iter().take(4) {
            let jours: Vec<_> = (0..12).filter_map(|j| avalanches::depart(c, j).map(|t| (j, (t * 24_000.0) as i32))).collect();
            println!("couloir de {:?} a {:?} long {} departs {jours:?}", c.points[0], c.point(c.longueur()), c.longueur());
        }
        for j in 0..8 {
            let t = |p, h| ciel::temps(p, false, false, false, h, j);
            println!("jour {j} mer {} bise {} orage {} embrase {}", t(contrees::COLLINES_CULTIVEES, 0.08).mer, t(contrees::COLLINES_CULTIVEES, 0.2).bise, t(contrees::CIMES, 0.42).orage, t(contrees::CIMES, 0.5).embrase);
        }
    }

    /// Combien coute un chunk, lieu par lieu (a froid, puis les voisins). `-- --ignored le_prix_des_chunks --nocapture`.
    #[test]
    #[ignore]
    fn le_prix_des_chunks() {
        let seed = terre::graine(Seed::current(7), SUISSE);
        for (nom, x, z) in [("plateau", 0, 600), ("prealpes", 518, 1782), ("grand glacier", 263, 2488), ("cimes", -656, 2770), ("grandes vallees", 240, 3615), ("dent", 1172, 4637), ("tessin", 0, 5248)] {
            let t = std::time::Instant::now();
            crate::gen::generate(SUISSE, seed, x >> 4, z >> 4);
            let premier = t.elapsed();
            let t = std::time::Instant::now();
            for k in 0..100 {
                crate::gen::generate(SUISSE, seed, (x >> 4) + k % 10, (z >> 4) + 1 + k / 10);
            }
            println!("{nom} : le premier {} ms, puis {:.1} ms le chunk", premier.as_millis(), t.elapsed().as_secs_f64() * 10.0);
        }
    }
}

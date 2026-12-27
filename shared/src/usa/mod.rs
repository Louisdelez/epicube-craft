//! Les USA : neuf regions d'est en ouest (`regions`), leur relief (`relief`), leurs quarante-huit contrees
//! (`contrees`), leurs arbres (`arbres`), leurs champs (`cultures`) et leur sous-sol (`mines`). Le reste du jeu n'y entre
//! que par la fiche du pays (`terre::Sol`).
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::ciel::Ciel;
use crate::gen::{Pays, Seed};
use crate::registre::PAYS;
use crate::terre::{Nation, Nature, Sol, USA, VIERGE};
use crate::trees::{self as tr, Cell};
use crate::util::{hash, Rng};
use crate::woods::LEAF_WILD;
use std::collections::HashMap;

pub mod arbres;
pub mod betes;
pub mod ciel;
pub mod coffres;
pub mod contrees;
pub mod cultures;
pub mod eaux;
pub mod faune;
pub mod grottes;
pub mod merveilles;
pub mod machines;
pub mod metiers;
pub mod meubles;
pub mod mines;
pub mod airs;
pub mod carnet;
pub mod dits;
pub mod ouvrages;
pub mod plantes;
pub mod recettes;
pub mod regions;
pub mod relief;
pub mod bourgs;
pub mod cite;
pub mod habits;
pub mod haltes;
pub mod donjons;
pub mod voies;
pub mod nations;
pub mod villages;
#[cfg(test)]
mod empreinte;

/// La fiche des USA.
pub const NATION: Nation = Nation {
    terre: USA,
    mot: "usa",
    nom: "USA",
    avec_article: "les USA",
    // Le bord sud du Grand Canyon.
    foyer: (36.0540, -112.1400),
    frontiere: "États-Unis",
    sceau: crate::portail::SCEAU_USA,
    voile: crate::portail::VOILE_USA,
    couleurs: [0x22408E, 0x4A78D0, 0xF4F6FF],
    decalage: 0.5,
    pret: true,
    sol: Some(Sol {
        chunk,
        colonne,
        dessus,
        arbres: |p| contrees::terrain(p).arbres,
        habitant: betes::HABITANT,
        villages: Some(&villages::URBANISME),
        lieux: mots_des_lieux,
        chercher,
        village: villages::chercher,
        boites: villages::boites,
        betes: villages::habitants,
    }),
    contrees: contrees::CONTREES,
    betes: &[(PAYS, betes::BETES)],
    metiers: &[(PAYS, metiers::METIERS)],
    monnaie: crate::apport::DOLLAR,
    coffres: coffres::table,
    recettes: recettes::toutes,
    cuit: recettes::cuit,
    roches: &recettes::ROCHES,
    carnet: Some(&carnet::CARNET),
    commune: Some(&ouvrages::COMMUNE),
    ciel: Some(&Ciel { temps: ciel::temps, tornades: ciel::tornades, geyser: merveilles::geyser_proche, teintes: &ciel::TEINTES, avalanches: false }),
    nature: Nature { oeuf: betes::POULE, poissons: &[crate::apport::POISSON_CHAT, crate::apport::ACHIGAN], rivage: Some(crate::apport::PALOURDES) },
    lignes: Some(&voies::LIGNES),
    pont: Some((crate::woods::SAKURA, "port_baleinier")),
    ferme: Some(&betes::FERME),
    ..VIERGE
};

/// Les lieux que `/localiser` trouve ici : les villages, les petits lieux, les donjons, les merveilles, les grottes.
fn mots_des_lieux() -> Vec<String> {
    let s = |m: &str| m.to_string();
    let villes = villages::SORTES.iter().filter(|v| (villages::URBANISME.ouverte)(v)).map(|v| v.mot());
    villes.chain(haltes::HALTES.iter().map(|h| s(h.mot))).chain(donjons::DONJONS.iter().map(|d| s(d.mot))).chain(merveilles::SORTES.iter().map(|v| s(v.mot()))).chain(grottes::SORTES.iter().map(|g| s(g.mot()))).collect()
}

fn chercher(seed: Seed, mot: &str, x: i32, z: i32) -> Option<(&'static str, Option<[i32; 3]>)> {
    if let Some(s) = merveilles::SORTES.into_iter().find(|s| s.mot() == mot) {
        return Some((s.nom(), merveilles::chercher(seed, s, x, z)));
    }
    if let Some(s) = grottes::SORTES.into_iter().find(|s| s.mot() == mot) {
        return Some((s.nom(), grottes::chercher(seed, s, x, z, 6400)));
    }
    if let Some(h) = haltes::HALTES.iter().find(|h| h.mot == mot) {
        return Some((h.sorte.nom, haltes::chercher(seed, mot, x, z, 6400)));
    }
    if let Some(d) = donjons::DONJONS.iter().find(|d| d.mot == mot) {
        return Some((d.sorte.nom, donjons::chercher(seed, mot, x, z, 12_800)));
    }
    let s = villages::SORTES.iter().find(|s| s.mot() == mot && (villages::URBANISME.ouverte)(s))?;
    Some((s.nom, villages::chercher_sorte(seed, x, z, 12_800, |v| std::ptr::eq(v, s))))
}

/// Le sol d'une colonne et sa contree.
pub fn colonne(seed: Seed, x: i32, z: i32) -> (i32, Pays) {
    let c = relief::colonne(seed, x, z);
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
/// Le plus large des houppiers (`arbres::houppier`, et le paletuvier).
const HOUPPIER: i32 = 7;
/// Le plus serre des bois, en essais pour dix mille colonnes.
const SERRE: u32 = 240;

/// L'arbre qui pousse a cette colonne, sans regarder ses voisins : sa forme et son tirage.
fn graine_d_arbre(a: &Autour, x: i32, z: i32) -> Option<(tr::Forme, u32)> {
    let r = hash(x, 0x3A1, z, a.seed.n);
    if r % 10_000 >= SERRE {
        return None;
    }
    let (h, pays) = a.colonne(x, z);
    let (essais, sortes) = contrees::terrain(pays).arbres;
    if r % 10_000 >= essais || sortes.is_empty() {
        return None;
    }
    let total: u32 = sortes.iter().map(|s| s.1).sum();
    let mut k = hash(x, 0x3A2, z, a.seed.n) % total;
    let kind = sortes.iter().find(|s| if k < s.1 { true } else { k -= s.1; false })?.0;
    // Le cypres et le paletuvier ont les pieds dans l'eau ; les autres restent au sec.
    let pieds = if matches!(pays, contrees::BAYOU | contrees::EVERGLADES | contrees::MANGROVE) { 3 } else { -1 };
    if h < a.seed.sea() - pieds {
        return None;
    }
    let (top, _, _) = contrees::dessus(a.seed, x, z, h, pays, false);
    (is_dirt(top) || matches!(top, GRASS | DORO | SAND)).then_some((kind, r))
}

/// L'arbre de cette colonne, s'il n'est pas a l'ombre d'un plus fort que lui.
fn arbre(a: &Autour, x: i32, z: i32) -> Option<tr::Forme> {
    let (kind, r) = graine_d_arbre(a, x, z)?;
    let c = tr::crown(kind);
    for dz in -HOUPPIER..=HOUPPIER {
        for dx in -HOUPPIER..=HOUPPIER {
            if (dx, dz) == (0, 0) || hash(x + dx, 0x3A1, z + dz, a.seed.n) % 10_000 >= SERRE {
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
    let mut pays = [[contrees::HERBES_HAUTES; 16]; 16];
    let mut lits = [[false; 16]; 16];
    let mut eaux = [[mer; 16]; 16];
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z) = (x0 + lx as i32, z0 + lz as i32);
        let col = relief::colonne(seed, x, z);
        let p = contrees::contree(seed, x, z, &col);
        (hs[lz][lx], pays[lz][lx], lits[lz][lx], eaux[lz][lx]) = (col.h, p, col.riviere, col.eau);
        autour.vues.borrow_mut().insert((x, z), (col.h, p));
    }
    let raide = |lx: usize, lz: usize| {
        let h = |x: usize, z: usize| hs[z.min(15)][x.min(15)];
        h(lx, lz + 1) - h(lx, lz.saturating_sub(1)) >= 4 || h(lx.saturating_sub(1), lz) - h(lx + 1, lz) >= 4 || h(lx, lz.saturating_sub(1)) - h(lx, lz + 1) >= 5 || h(lx + 1, lz) - h(lx.saturating_sub(1), lz) >= 5
    };
    let villages = villages::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    let voies = voies::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    let merveilles = merveilles::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    let grottes = grottes::autour(seed, x0 - LOIN, z0 - LOIN, x0 + 15 + LOIN, z0 + 15 + LOIN);
    // Rien ne pousse au-dessus d'un gouffre ni sur une merveille.
    let reserve = |x: i32, z: i32, marge: i32| voies.iter().any(|v| v.touche([x - 3, z - 3, x + 3, z + 3])) || villages.iter().any(|v| v.tient(x, z, marge)) || merveilles.iter().any(|m| m.tient(x, z, 3)) || grottes.iter().any(|g| g.ouvre(x, z, 3));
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
        // Sous l'eau, les grottes restent loin du fond.
        // Sous une ville, le sol reste plein : ni gouffre au bout de la rue, ni grotte sous un plancher.
        // Sous une merveille non plus : l'eau de la chute et du geyser ne fuit pas.
        let haut = if merveilles.iter().any(|m| m.tient(x, z, 8)) { h.min(mer) - 16 } else if h <= mer + 2 || eau > mer { h - 12 } else if villages.iter().any(|v| v.tient(x, z, 10)) { h - 16 } else { h };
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
        let pente = raide(lx, lz);
        let (top, fill, n) = contrees::dessus(seed, x, z, h, p, pente);
        // La limite de la roche ondule, pour ne pas faire une tranche droite.
        let creux = (hash(x >> 2, 0x3B1, z >> 2, seed.n) % 5) as i32;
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
                match contrees::roche_a(p, y, fond + creux) {
                    Some(r) => r,
                    None if fond > 50 => break,
                    None => continue,
                }
            } else {
                continue;
            };
            c.set(lx, y as usize, lz, b);
        }
        // Les lits : du gravier, et l'or des torrents de la Sierra.
        if lits[lz][lx] && c.get(lx, h as usize, lz) != AIR {
            let or = matches!(p, contrees::SEQUOIAS | contrees::GRANITE | contrees::COLLINES_DOREES | contrees::VALLEE_CENTRALE) && hash(x, 0x3B2, z, seed.n) % 6 == 0;
            if !matches!(p, contrees::BAYOU | contrees::EVERGLADES | contrees::MANGROVE | contrees::MARAIS_SALES) {
                c.set(lx, h as usize, lz, if or { crate::apport::GRAVIER_OR } else { GRAVEL });
                c.set(lx, h as usize - 1, lz, GRAVEL);
            } else if hash(x >> 2, 0x3B3, z >> 2, seed.n) % 3 == 0 {
                c.set(lx, h as usize, lz, NENDO);
            }
        }
    }
    // Le terrain epouse les villages avant que rien n'y pousse.
    for v in &villages {
        villages::barbe(&mut c, v, cx, cz, mer, &mut hs);
    }
    mines::poser(&mut c, seed, cx, cz, &hs, &pays, &|x, z| villages.iter().any(|v| v.tient(x, z, 10)));
    lieux(&mut c, seed, cx, cz, &hs, &pays, &|x, z| merveilles.iter().any(|m| m.tient(x, z, 12)));
    grottes::poser(&mut c, seed, cx, cz, &hs, &pays, &grottes);
    merveilles::poser(&mut c, seed, cx, cz, &hs, &merveilles);
    plantes(&mut c, seed, x0, z0, &hs, &pays, &villages);
    // Les saguaros et les arbres de Josue, bras compris.
    plantes::semer(&mut c, &autour, x0, z0, &|x, z| reserve(x, z, 6));
    // Les arbres, ceux des colonnes voisines compris.
    for z in z0 - LOIN..z0 + 16 + LOIN {
        for x in x0 - LOIN..x0 + 16 + LOIN {
            if reserve(x, z, 8) {
                continue;
            }
            let Some(kind) = arbre(&autour, x, z) else { continue };
            planter(&mut c, &autour, x0, z0, (x, z), kind);
        }
    }
    for v in &voies {
        voies::poser(&mut c, seed, v, cx, cz, &hs);
    }
    for v in &villages {
        villages::dresser(&mut c, seed, v, cx, cz, mer, &hs);
    }
    eaux::debarcadere(&mut c, seed, cx, cz, &hs);
    let familles = pays.map(|r| r.map(|p| p.family()));
    crate::gen::freeze_top(&mut c, seed, &familles, &pays, &hs, (x0, z0));
    c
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
    let mut rng = Rng::new((hash(x, 0x3A3, z, a.seed.n) as u64) << 32 | hash(z, 0x3A4, x, a.seed.n) as u64);
    let Some(t) = tr::build(kind, &mut rng, h + 1, H as i32, &at) else { return };
    let place = |p: [i32; 3]| {
        let (lx, y, lz) = (x + p[0] - x0, h + 1 + p[1], z + p[2] - z0);
        ((0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32).contains(&y)).then_some((lx as usize, y as usize, lz as usize))
    };
    let tendre = |b: B| b == AIR || b == TALLGRASS || b == WARABI || crate::apport::plante_de(b) || crate::kusa::double(b);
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
            let cur = c.get(ux, uy, uz);
            if match *b {
                DORO_NE => matches!(cur, DORO | DORO_NE),
                MOSS_CARPET | crate::apport::MOUSSE_ESPAGNOLE => cur == AIR,
                _ => tendre(cur) || foliage(cur) || cur == WATER,
            } {
                crate::gen::set_m(c, ux, uy, uz, *b, *m);
            }
        }
    }
}

/// Les herbes, les fleurs, les algues et les nenuphars.
fn plantes(c: &mut Chunk, seed: Seed, x0: i32, z0: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], villages: &[std::rc::Rc<villages::Village>]) {
    let mer = seed.sea();
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h, p) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx], pays[lz][lx]);
        let r = hash(x, 0x3C1, z, seed.n);
        let r2 = hash(x, 0x3C2, z, seed.n);
        let hu = h as usize;
        if !opaque(c.get(lx, hu, lz)) || hu + 45 >= H {
            continue;
        }
        if h < mer {
            let fond = mer - h;
            match p {
                // Le varech geant monte du fond jusqu'a la surface.
                contrees::VARECH if fond > 6 && r % 5 == 0 => {
                    for y in h + 1..mer - (r2 % 3) as i32 {
                        crate::gen::set_m(c, lx, y as usize, lz, WATER, KELP + if y == mer - 1 { 20 } else { (r2 % 20) as u8 });
                    }
                }
                contrees::GOLFE if fond > 3 && fond < 22 && crate::util::noise2(x as f64 * 0.06, z as f64 * 0.06, seed.wrapping_add(0x3C3)) > 0.35 => {
                    // Le recif : des bosses de corail, des eventails.
                    let couleur = (hash(x >> 2, 0x3C4, z >> 2, seed.n) % 5) as u8;
                    let n = 1 + (r % 3) as i32;
                    for y in h + 1..(h + 1 + n).min(mer) {
                        c.set(lx, y as usize, lz, crate::sango::block(crate::sango::Form::Block, couleur, false));
                    }
                    if h + 1 + n < mer && r2 % 3 != 0 {
                        let form = if r2 % 2 == 0 { crate::sango::Form::Plant } else { crate::sango::Form::Fan };
                        let (b, m) = crate::sango::place(crate::sango::Coral { form, color: couleur, dead: false, wall: None, wet: true });
                        crate::gen::set_m(c, lx, (h + 1 + n) as usize, lz, b, m);
                    }
                }
                contrees::MANOOMIN if fond <= 2 && r % 5 < 3 => {
                    // Le riz sauvage depasse de l'eau : on le recolte en barque (lot V6).
                    if r2 % 7 == 0 {
                        c.set(lx, mer as usize + 1, lz, LOTUS);
                    } else {
                        crate::gen::set_m(c, lx, mer as usize + 1, lz, crate::apport::PLANT_MANOOMIN, 3);
                    }
                }
                contrees::BAYOU | contrees::EVERGLADES if r % 9 == 0 => c.set(lx, mer as usize + 1, lz, LOTUS),
                _ if r % 4 == 0 && fond >= 2 && fond < 24 => crate::gen::set_m(c, lx, hu + 1, lz, WATER, AMAMO_SHORT),
                _ => {}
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
        // Les fleurs viennent par taches : le tirage glisse avec un bruit lent.
        let tache = crate::util::noise2(x as f64 * 0.045, z as f64 * 0.045, seed.wrapping_add(0x3C5)) as f64;
        if (r % 1000) as f64 >= part as f64 * (1.0 + tache * 0.6) {
            continue;
        }
        let total: u32 = sortes.iter().map(|s| s.1).sum();
        let mut k = if r2 % 3 == 0 { ((tache * 0.5 + 0.5).clamp(0.0, 0.999) * total as f64) as u32 } else { r2 / 3 % total };
        let Some(&(b, _)) = sortes.iter().find(|s| if k < s.1 { true } else { k -= s.1; false }) else { continue };
        let sol = c.get(lx, hu, lz);
        if !crate::items::support_ok(b, sol) {
            continue;
        }
        if b == CACTUS {
            let seul = [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)].iter().all(|d| {
                let (nx, nz) = (lx as i32 + d.0, lz as i32 + d.1);
                (0..16).contains(&nx) && (0..16).contains(&nz) && c.get(nx as usize, hu + 1, nz as usize) == AIR && hs[nz as usize][nx as usize] <= h
            });
            if seul {
                for k in 0..2 + (r2 >> 8) % 3 {
                    c.set(lx, hu + 1 + k as usize, lz, CACTUS);
                }
            }
        } else if crate::kusa::double(b) {
            // Au pied des maisons, on fauche.
            if villages.iter().any(|v| v.tient(x, z, 5)) {
                continue;
            }
            c.set(lx, hu + 1, lz, b);
            crate::gen::set_m(c, lx, hu + 2, lz, b, DOOR_UPPER);
        } else {
            crate::gen::set_m(c, lx, hu + 1, lz, b, if crate::apport::agee(b) { 2 + (r2 >> 9 & 1) as u8 } else { 0 });
        }
    }
}

/// Les lieux de la nature : les arches du plateau rouge, les cheminees des badlands, les geysers.
fn lieux(c: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], pris: &dyn Fn(i32, i32) -> bool) {
    let (x0, z0) = (cx * 16, cz * 16);
    // Une arche par carre de 96 blocs, la ou le plateau rouge s'y prete ; elle deborde sur ses voisins.
    const PAS: i32 = 96;
    for kx in (x0 - 24).div_euclid(PAS)..=(x0 + 39).div_euclid(PAS) {
        for kz in (z0 - 24).div_euclid(PAS)..=(z0 + 39).div_euclid(PAS) {
            let r = hash(kx, 0x3D1, kz, seed.n);
            let (px, pz) = (kx * PAS + 24 + (r % 48) as i32, kz * PAS + 24 + (r / 48 % 48) as i32);
            if px + 24 < x0 || px - 24 > x0 + 15 || pz + 24 < z0 || pz - 24 > z0 + 15 {
                continue;
            }
            let (h, p) = colonne(seed, px, pz);
            if p != contrees::PLATEAU_ROUGE || pris(px, pz) {
                continue;
            }
            let (rayon, haut, angle) = (7.0 + (r >> 12 & 7) as f64, 9.0 + (r >> 15 & 7) as f64, (r >> 20 & 255) as f64 / 255.0 * std::f64::consts::PI);
            let (co, si) = (angle.cos(), angle.sin());
            for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
                let (dx, dz) = ((x0 + lx as i32 - px) as f64, (z0 + lz as i32 - pz) as f64);
                let (a, b) = (dx * co + dz * si, -dx * si + dz * co);
                if b.abs() > 2.4 || a.abs() > rayon + 3.0 {
                    continue;
                }
                for y in hs[lz][lx] + 1..h + haut as i32 + 4 {
                    let v = (y - h) as f64;
                    let d = ((a / rayon).powi(2) + (v.max(0.0) / haut).powi(2)).sqrt();
                    let gros = 0.2 + 0.06 * crate::util::noise2(a * 0.4, v * 0.4, seed.wrapping_add(r)) as f64;
                    if (d - 1.0).abs() < gros && y < H as i32 {
                        c.set(lx, y as usize, lz, contrees::strate(y));
                    }
                }
            }
        }
    }
    // Un geyser par chunk du bassin, une fois sur trois : une vasque, sa source chaude sous elle.
    let r = hash(cx, 0x3D2, cz, seed.n);
    if r % 3 == 0 && !pris(x0 + 8, z0 + 8) && (3..13).all(|k| pays[k][k] == contrees::GEYSERS && pays[k][15 - k] == contrees::GEYSERS) {
        let h = (4..12).flat_map(|z| (4..12).map(move |x| (z, x))).map(|(z, x): (usize, usize)| hs[z][x]).min().unwrap_or(0);
        for (z, x) in (3..13usize).flat_map(|z| (3..13usize).map(move |x| (z, x))) {
            let d = ((x as f64 - 7.5).powi(2) + (z as f64 - 7.5).powi(2)).sqrt();
            if d > 4.6 {
                continue;
            }
            for y in h + 1..=hs[z][x] {
                c.set(x, y as usize, z, AIR);
            }
            let (eau, bord) = (d < 3.1, d < 3.9);
            for y in h - 4..=h {
                c.set(x, y as usize, z, crate::apport::GYPSE);
            }
            if eau {
                c.set(x, h as usize, z, WATER);
            } else if bord {
                c.set(x, h as usize, z, crate::dyes::terracotta(1));
            }
        }
        for (x, z) in [(7usize, 7usize), (8, 7), (7, 8), (8, 8)] {
            c.set(x, h as usize - 1, z, crate::kanketsu::FUNKI);
            c.set(x, h as usize - 2, z, if r % 2 == 0 { LAVA } else { SLATE });
        }
    }
    // Les cheminees de fee des badlands.
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        if pays[lz][lx] != contrees::BADLANDS || pris(x0 + lx as i32, z0 + lz as i32) {
            continue;
        }
        let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
        let n = crate::util::noise2(x as f64 / 4.2, z as f64 / 4.2, seed.wrapping_add(0x3D3)) * 0.6 + crate::util::noise2(x as f64 / 19.0, z as f64 / 19.0, seed.wrapping_add(0x3D4)) * 0.6;
        for y in h + 1..=h + ((n - 0.62) * 46.0).clamp(0.0, 13.0) as i32 {
            c.set(lx, y as usize, lz, contrees::strate(y));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, USA};

    /// La colonne annoncee est celle du chunk, la mer est pleine, et deux chunks voisins se raccordent : un arbre qui
    /// deborde n'est pas coupe (chaque feuillage tient a une buche proche, d'un chunk a l'autre).
    #[test]
    fn les_chunks_suivent_les_colonnes() {
        let seed = graine(Seed::current(7), USA);
        let places: Vec<(i32, i32)> = (0..48).map(|k| (-k * 16 + 5, k * 11 % 256 - 128)).collect();
        let faux: usize = crate::util::en_parallele(&places, |&(cx, cz)| {
            let c = crate::gen::generate(USA, seed, cx, cz);
            let mut n = 0;
            for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
                let (wx, wz) = (cx * 16 + x as i32, cz * 16 + z as i32);
                let (h, p) = crate::gen::column_pays(seed, wx, wz);
                assert_eq!(c.get(x, 0, z), BEDROCK);
                assert_eq!(p, crate::gen::pays_at(seed, wx, wz));
                if h < seed.sea() && matches!(c.get(x, h as usize + 1, z), AIR) {
                    n += 1;
                }
                if !opaque(c.get(x, h as usize, z)) && h > seed.sea() {
                    n += 1;
                }
            }
            n
        })
        .into_iter()
        .sum();
        assert!(faux < places.len() * 256 / 12, "{faux} colonnes percees");
    }

    /// Dessine la traversee (une image par graine) : `cargo test -p shared dessiner_les_usa -- --ignored`, avec
    /// `CARTE_USA` pour dossier.
    #[test]
    #[ignore]
    fn dessiner_les_usa() {
        let Ok(dossier) = std::env::var("CARTE_USA") else { return };
        let pas: i32 = std::env::var("PAS").ok().and_then(|v| v.parse().ok()).unwrap_or(12);
        let (ox, oz): (i32, i32) = std::env::var("COIN").ok().and_then(|v| v.split_once(',').map(|(a, b)| (a.parse().unwrap(), b.parse().unwrap()))).unwrap_or((600, -3072));
        let (l, h) = (12_864 / 12, 6144 / 12);
        let seed = graine(Seed::current(12345), USA);
        let mut px = vec![0u8; (l * h * 3) as usize];
        for j in 0..h {
            for i in 0..l {
                // L'ouest a gauche.
                let (x, z) = (ox - (l - 1 - i) * pas, oz + j * pas);
                let (y, p) = colonne(seed, x, z);
                let k = contrees::rang(p).unwrap() as u32;
                let f = p.fiche().unwrap();
                let base = if y < seed.sea() { f.eau } else if std::env::var("TEINTES").is_ok() { (k * 0x3F1A2D + 0x402010) & 0xFFFFFF } else { f.herbe };
                let ombre = 1.0 + (y - colonne(seed, x + pas.min(4), z + pas.min(4)).0) as f32 * 0.06;
                let clair = ombre.clamp(0.55, 1.4) * (0.72 + (y - 127).max(-60) as f32 * 0.0022);
                for (c, d) in [16, 8, 0].into_iter().enumerate() {
                    px[((h - 1 - j) * l * 3 + i * 3 + 2 - c as i32) as usize] = (((base >> d) & 255) as f32 * clair).clamp(0.0, 255.0) as u8;
                }
            }
        }
        let n = px.len() as u32;
        let mut f = b"BM".to_vec();
        for v in [54 + n, 0, 54, 40, l as u32, h as u32, 1 | 24 << 16, 0, n, 2835, 2835, 0, 0] {
            f.extend(v.to_le_bytes());
        }
        f.extend(&px);
        std::fs::write(format!("{dossier}/usa.bmp"), f).unwrap();
    }
}

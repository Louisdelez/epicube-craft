//! L'equilibre entre les pays (lot O15) : une partie commencee aux USA va aussi loin qu'une partie commencee au Japon,
//! Yomi mis a part. L'essai rassemble ce que le pays donne (son sol, ses betes, ses coffres, sa peche, ses marchands),
//! puis taille et cuit tout ce qui peut l'etre.

use shared::blocks::{self, B};
use shared::gen::Seed;
use shared::items::{self, Id};
use shared::terre::{self, USA};
use shared::util::Rng;
use std::collections::HashSet;

/// Ce que donne le pays a qui n'en sort jamais.
fn ce_que_donnent_les_usa() -> HashSet<Id> {
    let seed = terre::graine(Seed::current(2026), USA);
    let mut rng = Rng::new(15);
    let mut tout: HashSet<Id> = HashSet::new();
    // Le sol : quelques morceaux de chaque contree, et un bourg de chaque sorte.
    let mut ou_ = Vec::new();
    let mut vus: std::collections::HashMap<String, usize> = Default::default();
    for k in 0..60_000i32 {
        let cx = -((shared::util::hash(k, 1, 0, 7) % 3000) as i32);
        let cz = (shared::util::hash(k, 2, 0, 7) % 1600) as i32 - 800;
        let n = vus.entry(format!("{:?}", shared::gen::pays_at(seed, cx * 16 + 8, cz * 16 + 8))).or_default();
        if *n < 4 {
            *n += 1;
            ou_.push((cx, cz));
        }
    }
    for s in shared::usa::villages::SORTES.iter().filter(|s| !s.nation()) {
        if let Some(p) = shared::usa::villages::chercher_sorte(seed, -3000, 0, 12_800, |v| std::ptr::eq(v, s)) {
            ou_.extend((-2..=2).flat_map(|a| (-2..=2).map(move |b| (p[0].div_euclid(16) + a, p[2].div_euclid(16) + b))));
        }
    }
    let sols: Vec<HashSet<(B, u8)>> = shared::util::en_parallele(&ou_, |(cx, cz)| {
        let c = shared::gen::generate(USA, seed, *cx, *cz);
        c.b.iter().copied().zip(c.m.iter().copied()).collect()
    });
    let sol: HashSet<(B, u8)> = sols.into_iter().flatten().collect();
    let pioche = Some(items::tool_id(items::PICK, 3));
    for (b, m) in sol {
        for tient in [None, pioche, Some(items::SHEARS)] {
            for _ in 0..40 {
                tout.extend(items::drops_by(b, m, &mut rng, Default::default(), tient).iter().map(|s| s.id));
            }
        }
    }
    // Les betes, la peche, les coffres, les marchands.
    tout.extend(shared::usa::betes::BETES.iter().flat_map(|b| b.butin.iter().map(|x| x.0)));
    tout.extend((0..20_000).map(|_| crate::farm::fishing_loot(&mut rng, 0).id));
    for table in 0..=255u8 {
        if (26..=36).contains(&table) {
            for k in 0..300 {
                tout.extend(shared::gen::chest_loot(USA, seed, [k * 7 - 3000, 70, k], table).into_iter().flatten().map(|s| s.id));
            }
        }
    }
    for p in shared::metiers::tous() {
        for x in (1..=5).flat_map(|n| shared::trade::deals(p, n)) {
            tout.extend((0..80u64).map(|g| shared::trade::roll_en(&x, g * 104_729, shared::trade::monnaie(p)).out.id));
        }
    }
    // Ce que la main en tire : l'eau, la lave, le lait, l'oeuf, l'obsidienne.
    tout.extend([items::EGG, blocks::OBSIDIAN as Id, items::COAL]);
    // Ce que les gestes rapportent : la cueillette, la seve, les palourdes, l'ecorce.
    tout.extend({
        use shared::apport::*;
        [PALOURDES, ECORCE_BOULEAU, FIGUE_BARBARIE, COEUR_AGAVE, NOIX_PECAN, AVOCAT, MYRTILLES, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MANOOMIN, SEAU_SEVE, MIKAN]
    });
    loop {
        let avant = tout.len();
        tout.extend(shared::usa::machines::RECETTES.iter().filter(|r| tout.contains(&r.entre)).map(|r| r.sort).collect::<Vec<_>>());
        let ecorces: Vec<Id> = tout.iter().filter_map(|id| shared::woods::stripped(*id as B)).map(|b| b as Id).collect();
        tout.extend(ecorces);
        for r in shared::craft::recipes() {
            if !tout.contains(&r.out) && r.cells.iter().all(|c| *c == 0 || shared::craft::members(*c).iter().any(|m| tout.contains(m))) {
                tout.insert(r.out);
            }
        }
        let cuits: Vec<Id> = tout.iter().filter_map(|id| shared::craft::smelt(*id)).collect();
        tout.extend(cuits);
        if tout.contains(&items::BUCKET) {
            tout.extend([items::WATER_BUCKET, items::LAVA_BUCKET, items::MILK_BUCKET]);
        }
        if tout.len() == avant {
            return tout;
        }
    }
}

#[test]
fn une_partie_commencee_aux_usa_va_aussi_loin() {
    use items::*;
    let tout = ce_que_donnent_les_usa();
    // Les paliers de l'armure : cuir, fer, or, diamant.
    let outils = |t: u8| [PICK, AXE, SHOVEL, SWORD, HOE].map(|k| tool_id(k, t));
    let mut cles: Vec<Id> = (0..4).flat_map(outils).chain((0..4).flat_map(|p| [0, 2, 3, 4].map(|m| armor_id(p, m)))).collect();
    cles.retain(|id| !name(*id).is_empty());
    cles.extend([
        // Se battre, pecher, monter, voyager.
        YUMI, ARROW, FISHING_ROD, SHEARS, LIGHTER, SADDLE, HOIBAN, EZU_SHIRO, TSUNA, PEARL, BUCKET, CART,
        // Enchanter et forger : jusqu'au diamant et au-dela.
        BOOK, MAKIMONO, WRITABLE_BOOK, TAMA_SHARD, KIN_RINGO, GUNJO, VOLT_DUST, blocks::ENCHANT_TABLE as Id, blocks::BOOKSHELF as Id, blocks::ANVIL as Id, blocks::OBSIDIAN as Id,
        // Batir et automatiser.
        blocks::NENDO as Id, blocks::BRICK as Id, blocks::PISTON as Id, blocks::STICKY_PISTON as Id, blocks::RAIL as Id, blocks::POWERED_RAIL as Id, blocks::EXPLOSIVE as Id, blocks::CHEST as Id,
    ]);
    cles.extend((0..16).map(shared::dyes::dye));
    let manque: Vec<String> = cles.iter().filter(|i| !tout.contains(i)).map(|i| name(*i)).collect();
    assert!(manque.is_empty(), "introuvable en restant aux USA : {}", manque.join(", "));
    // Et chaque chose des USA qui n'est pas un objet des deux rives s'y fait, sans rien devoir au Japon.
    let croises: Vec<Id> = shared::usa::recettes::liste_croisee().iter().map(|x| x.0).collect();
    let email = (shared::apport::EMAIL as Id)..(shared::apport::EMAIL as Id + 16);
    // Ce qui vient d'un autre pays (la Suisse...) se fait chez lui.
    let d_amerique = |id: Id| shared::apport::pays_de(id).is_none_or(|p| p == "usa");
    let voulu: Vec<String> = shared::craft::recipes()
        .iter()
        .filter(|r| r.out >= shared::registre::PAYS && d_amerique(r.out) && !tout.contains(&r.out) && !croises.contains(&r.out) && !email.contains(&r.out))
        .map(|r| name(r.out))
        .collect();
    assert!(voulu.is_empty(), "une chose des USA demande le Japon : {}", voulu.join(", "));
    // Les objets des deux rives demandent le voyage, sauf huit : le quartier japonais a son sugi et son hinoki, les
    // tresors une perle et un eclat de tamahagane, et deux se trouvent tout faits dans un coffre de donjon.
    let sans_voyage = {
        use shared::apport::*;
        [BOUSSOLE_RIVES, ATLAS, SOUDURE, POP_CORN, WAGON_SALON, LOCO_PACIFIQUE, SHOJI_VERRE as Id, BAIN_BOIS as Id]
    };
    let faciles: Vec<String> = croises.iter().filter(|i| tout.contains(i) && !sans_voyage.contains(i)).map(|i| name(*i)).collect();
    assert!(faciles.is_empty(), "se fait sans le Japon : {}", faciles.join(", "));
}

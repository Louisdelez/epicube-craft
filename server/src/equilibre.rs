//! L'equilibre entre les pays (lot O15 des USA, M18 de la Suisse) : une partie commencee aux USA ou en Suisse va aussi
//! loin qu'une partie commencee au Japon, Yomi mis a part. L'essai rassemble ce que le pays donne (son sol, ses betes, ses coffres, sa peche, ses marchands),
//! puis taille et cuit tout ce qui peut l'etre.

use shared::blocks::{self, B};
use shared::gen::Seed;
use shared::items::{self, Id};
use shared::terre::{self, Terre, SUISSE, USA};
use shared::util::Rng;
use std::collections::HashSet;

/// Ce que donne ce pays a qui n'en sort jamais. `sortes_` : ses villages ; `tables` : ses coffres ; `gestes` : ce que
/// rapporte la main, sans outil ni etabli.
fn ce_que_donne(pays: Terre, sortes_: &'static [shared::villages::Sorte], tables: &[u8], gestes: &[Id]) -> HashSet<Id> {
    let seed = terre::graine(Seed::current(2026), pays);
    let mut rng = Rng::new(15);
    let mut tout: HashSet<Id> = HashSet::new();
    // Le sol : quelques morceaux de chaque contree, et un bourg de chaque sorte. Les USA se traversent d'est en ouest.
    let mut ou_ = Vec::new();
    let mut vus: std::collections::HashMap<String, usize> = Default::default();
    if pays == USA {
        for k in 0..60_000i32 {
            let (cx, cz) = (-((shared::util::hash(k, 1, 0, 7) % 3000) as i32), (shared::util::hash(k, 2, 0, 7) % 1600) as i32 - 800);
            let n = vus.entry(format!("{:?}", shared::gen::pays_at(seed, cx * 16 + 8, cz * 16 + 8))).or_default();
            if *n < 4 {
                *n += 1;
                ou_.push((cx, cz));
            }
        }
    } else {
        // La Suisse dessine ses vallees par grandes tuiles : on les suit dans l'ordre, une rangee par fil.
        let rangees: Vec<i32> = (-28..28).collect();
        for v in shared::util::en_parallele(&rangees, |z| (-300..300).step_by(3).map(|x| (format!("{:?}", shared::gen::pays_at(seed, x * 16 + 8, z * 176 + 8)), (x, z * 11))).collect::<Vec<_>>()) {
            for (contree, c) in v {
                let n = vus.entry(contree).or_default();
                if *n < 12 {
                    *n += 1;
                    ou_.push(c);
                }
            }
        }
    }
    let sortes: Vec<usize> = (0..sortes_.len()).filter(|k| !sortes_[*k].nation()).collect();
    let villes = shared::util::en_parallele(&sortes, |k| shared::villages::chercher_sorte(seed, if pays == USA { -3000 } else { 0 }, 0, 12_800, |v| std::ptr::eq(v, &sortes_[*k])));
    for p in villes.into_iter().flatten() {
        ou_.extend((-2..=2).flat_map(|a| (-2..=2).map(move |b| (p[0].div_euclid(16) + a, p[2].div_euclid(16) + b))));
    }
    let sols: Vec<HashSet<(B, u8)>> = shared::util::en_parallele(&ou_, |(cx, cz)| {
        let c = shared::gen::generate(pays, seed, *cx, *cz);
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
    tout.extend(shared::betes::de(pays).filter_map(shared::betes::fiche).flat_map(|b| b.butin.iter().map(|x| x.0)));
    tout.extend((0..20_000).map(|_| crate::farm::fishing_loot(&mut rng, 0).id));
    for table in 0..=255u8 {
        if tables.contains(&table) {
            for k in 0..300 {
                tout.extend(shared::gen::chest_loot(pays, seed, [k * 7 - 3000, 70, k], table).into_iter().flatten().map(|s| s.id));
            }
        }
    }
    for p in shared::metiers::de(pays) {
        for x in (1..=5).flat_map(|n| shared::trade::deals(p, n)) {
            tout.extend((0..80u64).map(|g| shared::trade::roll_en(&x, g * 104_729, shared::trade::monnaie(p)).out.id));
        }
    }
    // Ce que la main en tire : l'eau, la lave, le lait, l'oeuf, l'obsidienne.
    tout.extend([items::EGG, blocks::OBSIDIAN as Id, items::COAL]);
    tout.extend(gestes);
    loop {
        let avant = tout.len();
        let mut faits: Vec<Id> = if pays == USA { shared::usa::machines::RECETTES.iter().filter(|r| tout.contains(&r.entre)).map(|r| r.sort).collect() } else { Vec::new() };
        if pays == SUISSE {
            use shared::suisse::{cuisine, cultures, fromage};
            faits.extend(fromage::RECETTES.iter().filter(|r| tout.contains(&r.entre)).map(|r| r.sort));
            // Ce que l'on seme pousse.
            faits.extend(cultures::GRAINES.iter().filter(|g| tout.contains(g)).filter_map(|g| cultures::plant(*g)).flat_map(|b| (0..8).flat_map(move |m: u8| shared::items::drops(b, m, &mut Rng::new(m as u64 + 1)))).map(|s| s.id));
            faits.extend(fromage::MEULES.iter().filter(|b| tout.contains(&(**b as Id))).flat_map(|b| (1..=3).filter_map(|age| fromage::fromage(*b, age))));
            faits.extend(cuisine::RECETTES.iter().filter(|r| tout.contains(&r.entre)).map(|r| r.sort));
        }
        tout.extend(faits);
        let ecorces: Vec<Id> = tout.iter().filter_map(|id| shared::woods::stripped(*id as B)).map(|b| b as Id).collect();
        tout.extend(ecorces);
        tout.extend(shared::modeles::faisables(&tout));
        let cuits: Vec<Id> = tout.iter().filter_map(|id| shared::craft::smelt(*id)).collect();
        tout.extend(cuits);
        // Le vrai four : le metal de chaque minerai qu'on a, l'acier du fer, le verre du sable, de la soude et de la chaux.
        if tout.contains(&(shared::apport::ATELIER as Id)) && tout.contains(&(shared::blocks::BRICK as Id)) && tout.contains(&items::CHARCOAL) {
            use shared::science::substances as su;
            let mut elements: HashSet<usize> = HashSet::new();
            let mut corps: HashSet<&str> = HashSet::new();
            for (_, c) in tout.iter().filter(|id| shared::apport::pays_de(**id).is_some() || **id < shared::registre::PAYS).filter_map(|id| shared::lots::brut(*id)) {
                for (k, x) in c.iter().filter(|x| x.1 > 0.04) {
                    corps.insert(su::SUBSTANCES[*k as usize].mot);
                    if *x > 0.3 {
                        elements.extend(su::fiches()[*k as usize].atomes.iter().map(|a| a.0));
                    }
                }
            }
            tout.extend(shared::pesee::METAUX.iter().filter(|m| elements.contains(&su::fiches()[su::de(m.2)].atomes[0].0)).map(|m| m.0));
            if tout.contains(&items::IRON_INGOT) {
                tout.insert(items::TAMA_SHARD);
                // Et le fer trop chaud, reste au charbon, coule : c'est la fonte, et tout ce que l'on en moule.
                let fonte = |s: &shared::sortes::Sorte| s.n == 0 && s.mot() == "fonte";
                let coules: Vec<Id> = shared::modeles::catalogue().iter().filter(|m| m.cout.iter().any(|x| fonte(&x.0)) && m.cout.iter().all(|x| fonte(&x.0) || shared::sortes::trouvable(x.0, &|id| tout.contains(&id)))).map(|m| m.id).collect();
                tout.extend(coules);
            }
            if corps.contains("silice") && corps.contains("natron") && corps.contains("calcaire") {
                tout.insert(shared::blocks::GLASS as Id);
            }
        }
        if tout.contains(&items::BUCKET) {
            tout.extend([items::WATER_BUCKET, items::LAVA_BUCKET, items::MILK_BUCKET]);
        }
        if tout.len() == avant {
            return tout;
        }
    }
}

/// Les cles d'une partie entiere : ce qu'il faut trouver sans quitter son pays. Rend ce qui manque.
fn manque(tout: &HashSet<Id>) -> Vec<String> {
    use items::*;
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
    cles.iter().filter(|i| !tout.contains(i)).map(|i| format!("{}{}", name(*i), sans(*i, tout))).collect()
}
/// Les matieres de son schema que l'on n'a pas.
fn sans(id: Id, tout: &HashSet<Id>) -> String {
    let l: Vec<String> = shared::modeles::de(id).map_or(&[][..], |m| &m.cout[..]).iter().filter(|(s, _)| !shared::sortes::trouvable(*s, &|id| tout.contains(&id))).map(|(s, _)| s.nom()).collect();
    if l.is_empty() { String::new() } else { format!(" (sans {})", l.join(", ")) }
}

#[test]
fn une_partie_commencee_aux_usa_va_aussi_loin() {
    use items::*;
    use shared::apport::*;
    let tout = ce_que_donne(USA, shared::usa::villages::SORTES, &(26..=36).collect::<Vec<u8>>(), &[PALOURDES, ECORCE_BOULEAU, FIGUE_BARBARIE, COEUR_AGAVE, NOIX_PECAN, AVOCAT, MYRTILLES, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MANOOMIN, SEAU_SEVE, MIKAN]);
    let manque = manque(&tout);
    assert!(manque.is_empty(), "introuvable en restant aux USA : {}", manque.join(", "));
    // Et chaque chose des USA qui n'est pas un objet des deux rives s'y fait, sans rien devoir au Japon.
    let croises: Vec<Id> = shared::usa::recettes::liste_croisee().iter().map(|x| x.0).collect();
    let email = (shared::apport::EMAIL as Id)..(shared::apport::EMAIL as Id + 16);
    // Ce qui vient d'un autre pays (la Suisse...) se fait chez lui.
    let d_amerique = |id: Id| shared::apport::pays_de(id).is_none_or(|p| p == "usa");
    let voulu: Vec<String> = shared::modeles::catalogue()
        .iter()
        .filter(|m| m.id >= shared::registre::PAYS && d_amerique(m.id) && !tout.contains(&m.id) && !croises.contains(&m.id) && !email.contains(&m.id))
        .map(|m| format!("{}{}", name(m.id), sans(m.id, &tout)))
        .collect();
    assert!(voulu.is_empty(), "une chose des USA demande le Japon : {}", voulu.join(", "));
    // Les objets des deux rives demandent le voyage, sauf huit : le quartier japonais a son sugi et son hinoki, les
    // tresors une perle et un eclat de tamahagane, et deux se trouvent tout faits dans un coffre de donjon. Et cinq autres,
    // dont la matiere est la meme des deux cotes : de la paille, du papier, une algue, du riz. La poudre noire aussi, qu'un
    // coffre de mine garde encore.
    let sans_voyage = {
        use shared::apport::*;
        [BOUSSOLE_RIVES, ATLAS, SOUDURE, POP_CORN, WAGON_SALON, LOCO_PACIFIQUE, SHOJI_VERRE as Id, BAIN_BOIS as Id, SAC_COUCHAGE, MANTEAU_PLUIE, LAMPE_TEMPETE as Id, ROULEAU_AVOCAT, DAIFUKU, HANABI_VERT]
    };
    let faciles: Vec<String> = croises.iter().filter(|i| tout.contains(i) && !sans_voyage.contains(i)).map(|i| name(*i)).collect();
    assert!(faciles.is_empty(), "se fait sans le Japon : {}", faciles.join(", "));
}

/// M18 : de meme en Suisse. Et rien de ce qui est suisse ne demande un autre pays, sauf les recettes croisees.
#[test]
fn une_partie_commencee_en_suisse_va_aussi_loin() {
    use shared::suisse::{betes as sb, croisees, villages};
    let mut gestes: Vec<Id> = sb::BETES_DE_FERME.iter().enumerate().flat_map(|(k, _)| [0, 50, 200].map(|h| shared::ferme::lait(sb::FERME + k as u32, h)).into_iter().chain(shared::ferme::toison(sb::FERME + k as u32))).collect();
    // La monnaie des habitants ; les fruits des arbres dont le vigneron vend le plant.
    gestes.extend([shared::suisse::NATION.monnaie, shared::apport::CHATAIGNE, shared::apport::NOIX, shared::apport::CERISES, shared::apport::ABRICOT]);
    let tables: Vec<u8> = (0..=255u8).filter(|t| (shared::suisse::NATION.coffres)(*t).is_some()).collect();
    let tout = ce_que_donne(SUISSE, villages::SORTES, &tables, &gestes);
    let manque = manque(&tout);
    assert!(manque.is_empty(), "introuvable en restant en Suisse : {}", manque.join(", "));
    let croises: Vec<Id> = croisees::liste_croisee().iter().chain(&croisees::liste_seconde()).map(|x| x.0).chain(croisees::trois_pays().iter().map(|x| x.0)).collect();
    let voulu: Vec<String> = shared::modeles::catalogue()
        .iter()
        .filter(|m| shared::apport::pays_de(m.id) == Some("suisse") && !tout.contains(&m.id) && !croises.contains(&m.id))
        .map(|m| format!("{}{}", items::name(m.id), sans(m.id, &tout)))
        .collect();
    assert!(voulu.is_empty(), "une chose de Suisse demande un autre pays : {}", voulu.join(", "));
    // Les croisees demandent le voyage, sauf sept : la gare a son horloge et la station ses lanternes, les coffres du
    // refuge et du col gardent trois objets tout faits, les tresors une perle et un eclat de tamahagane, et la servante
    // rend sa boite. Et six autres, dont la matiere est la meme partout : de la paille, du papier, du cuir, du riz, ou le hickory
    // d'un abreuvoir que l'on retaille.
    use shared::apport::*;
    let sans_voyage = [
        HORLOGE_GARE as Id, LANTERNE_NEIGE as Id, LUNETTES_NEIGE, PIOLET_ARETE, COUVERTURE_REFUGE, CLOCHETTE_CIMES, SERVANTE_THE,
        RIZ_GRATINE, TABLE_CAQUELON as Id, PARAVENT as Id, BOB, PONT_SUSPENDU, POSTE_MONDES as Id,
    ];
    let faciles: Vec<String> = croises.iter().filter(|i| tout.contains(i) && !sans_voyage.contains(i)).map(|i| items::name(*i)).collect();
    assert!(faciles.is_empty(), "se fait sans voyager : {}", faciles.join(", "));
}

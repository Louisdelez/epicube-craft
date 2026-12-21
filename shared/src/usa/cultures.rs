//! Le climat des cultures (lot V1) et les champs d'Amerique (lot V3).
//!
//! Chaque culture a sa plage : elle s'y plait (pousse normale), elle survit (quatre fois plus lent), ou elle ne prend
//! pas (la graine reste en main). Les cultures du Japon gardent leur vitesse partout au Japon : seuls les autres pays
//! leur appliquent la plage. Les cultures d'Amerique, elles, y sont soumises partout.
use crate::apport::*;
use crate::blocks::*;
use crate::items::{self, Id, Stack};
use crate::pays::Pays;
use crate::terre::{self, Terre};
use crate::util::Rng;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reponse {
    /// Elle s'y plait.
    Pousse,
    /// Elle survit : quatre fois plus lent.
    Lente,
    /// Elle ne prend pas, et pourquoi.
    Refus(&'static str),
}

/// Une plage : les temperatures et l'humidite minimale ou la culture se plait, et celles ou elle survit.
struct Plage {
    aime: (f32, f32, f32),
    survit: (f32, f32, f32),
    /// Ce que dit la graine au survol.
    dit: &'static str,
}

const fn p(aime: (f32, f32, f32), survit: (f32, f32, f32), dit: &'static str) -> Option<Plage> {
    Some(Plage { aime, survit, dit })
}

fn plage(b: B) -> Option<Plage> {
    match b {
        MAIS => p((0.45, 1.1, 0.3), (0.2, 2.0, 0.1), "Aime la chaleur douce ; craint la neige"),
        HARICOT => p((0.5, 1.1, 0.35), (0.25, 2.0, 0.15), "Aime la chaleur douce"),
        COURGE => p((0.45, 1.2, 0.3), (0.2, 2.0, 0.0), "Aime la chaleur"),
        TOURNESOL => p((0.45, 1.2, 0.2), (0.2, 2.0, 0.0), "Aime le soleil"),
        TOPINAMBOUR => p((0.2, 1.1, 0.2), (0.0, 2.0, 0.0), "Pousse presque partout"),
        BLE => p((0.3, 1.0, 0.25), (0.1, 1.3, 0.1), "Aime les plaines au climat doux"),
        COTON => p((0.8, 1.3, 0.35), (0.6, 2.0, 0.15), "Aime la chaleur"),
        // Les cultures du sud (V5).
        TOMATIER => p((0.6, 1.1, 0.3), (0.4, 2.0, 0.1), "Aime la chaleur douce"),
        PIMENTIER => p((0.7, 1.3, 0.2), (0.5, 2.0, 0.1), "Aime la chaleur"),
        PLANT_GOMBO => p((0.8, 1.2, 0.5), (0.65, 1.4, 0.35), "Aime la chaleur et la pluie"),
        PLANT_ARACHIDE => p((0.75, 1.2, 0.4), (0.6, 1.4, 0.25), "Aime la chaleur"),
        PLANT_PATATE => p((0.7, 1.3, 0.35), (0.5, 2.0, 0.15), "Aime la chaleur"),
        // Les baies, les vergers (V4, V7) : la myrtille et la canneberge au frais, le reste au chaud.
        MYRTILLIER => p((0.2, 0.9, 0.65), (0.1, 1.0, 0.5), "Aime les sols acides et la pluie"),
        CANNEBERGIER => p((0.2, 0.65, 0.7), (0.1, 0.8, 0.6), "Aime les tourbières fraîches"),
        AGAVE => p((0.8, 2.0, 0.0), (0.6, 2.0, 0.0), "Aime les terres sèches et chaudes"),
        FIGUIER => p((0.6, 2.0, 0.0), (0.4, 2.0, 0.0), "Aime les terres sèches"),
        POMMES_BRANCHE => p((0.25, 0.85, 0.4), (0.15, 1.0, 0.3), "Aime les hivers froids"),
        PECANS_BRANCHE => p((0.65, 1.0, 0.35), (0.5, 1.2, 0.25), "Aime les longs étés"),
        AVOCATS_BRANCHE => p((0.85, 1.2, 0.2), (0.75, 1.4, 0.15), "Craint le gel"),
        MIKANS_BRANCHE => p((0.75, 1.0, 0.5), (0.6, 1.2, 0.25), "Aime la chaleur et la pluie"),
        PLANT_MANOOMIN => p((0.1, 0.5, 0.6), (0.0, 0.6, 0.5), "Pousse dans les lacs froids des USA"),
        KUZU_RACINE => p((0.7, 1.0, 0.6), (0.4, 1.2, 0.4), "Aime la chaleur et la pluie"),
        // Le riz : le bayou, la cote du Golfe, la vallee centrale et ses canaux.
        WHEAT => p((0.8, 1.0, 0.38), (0.5, 1.2, 0.35), "Aime la chaleur et l'eau"),
        SOY => p((0.45, 1.0, 0.3), (0.25, 1.3, 0.2), "Aime les plaines"),
        CARROT | KABU => p((0.2, 1.1, 0.25), (0.0, 2.0, 0.05), "Pousse presque partout"),
        STEM => p((0.4, 1.1, 0.3), (0.2, 2.0, 0.1), "Aime la chaleur douce"),
        SUIKA_STEM => p((0.7, 1.3, 0.3), (0.45, 2.0, 0.1), "Aime la chaleur"),
        TEA => p((0.7, 1.0, 0.7), (0.5, 1.0, 0.5), "Aime la chaleur et la brume"),
        BAMBOO | TAKENOKO => p((0.7, 1.0, 0.8), (0.5, 1.0, 0.6), "Aime la chaleur et l'eau"),
        SATOKIBI => p((0.8, 2.0, 0.0), (0.5, 2.0, 0.0), "Aime la chaleur et l'eau"),
        KOKEMOMO => p((-0.5, 0.5, 0.5), (-0.5, 0.7, 0.4), "Aime le froid"),
        // Celles des autres pays ont leur table.
        _ => crate::suisse::cultures::plage(b).map(|(aime, survit, dit)| Plage { aime, survit, dit }),
    }
}

/// Que fait cette culture dans cette contree de ce pays ?
pub fn reponse(dim: Terre, contree: Pays, b: B) -> Reponse {
    let d_ici = culture_de(b) || agee(b) || b == KUZU_RACINE;
    // Le manoomin ne quitte pas les lacs ou il nourrit les Anishinaabe.
    if b == PLANT_MANOOMIN && dim != terre::USA {
        return Reponse::Refus("Le manoomin ne pousse que dans les lacs froids des USA");
    }
    // Le Japon ne change rien a ses cultures ; Yomi, Takamagahara et les mondes des mods non plus.
    if !d_ici && (dim == terre::JAPON || terre::nation(dim).is_none()) {
        return Reponse::Pousse;
    }
    let Some(pl) = plage(b) else { return Reponse::Pousse };
    let (t, h) = (contree.temperature(), contree.downfall());
    let dans = |(a, z, e): (f32, f32, f32)| t >= a && t <= z && h >= e;
    if dans(pl.aime) {
        Reponse::Pousse
    } else if dans(pl.survit) {
        Reponse::Lente
    } else if t < pl.survit.0 {
        Reponse::Refus("La terre est trop froide")
    } else if t > pl.survit.1 {
        Reponse::Refus("La terre est trop chaude")
    } else {
        Reponse::Refus("La terre est trop sèche")
    }
}

/// Ce que dit une graine au survol.
pub fn conseil(id: Id) -> Option<&'static str> {
    plage(items::place_block(id)?).map(|p| p.dit)
}

/// La culture que seme un objet d'Amerique.
pub fn plant(id: Id) -> Option<B> {
    Some(match id {
        GRAINS_MAIS => MAIS,
        HARICOTS => HARICOT,
        GRAINES_COURGE => COURGE,
        GRAINS_BLE => BLE,
        GRAINES_COTON => COTON,
        GRAINES_TOURNESOL => TOURNESOL,
        TOPINAMBOUR_TUBERCULE => TOPINAMBOUR,
        TOMATE => TOMATIER,
        PIMENT => PIMENTIER,
        GOMBO => PLANT_GOMBO,
        ARACHIDES => PLANT_ARACHIDE,
        PATATE_DOUCE => PLANT_PATATE,
        _ => return super::plantes::plant(id).or_else(|| crate::suisse::cultures::plant(id)),
    })
}

/// La graine d'une culture d'Amerique.
pub fn graine(b: B) -> Option<Id> {
    if let Some(g) = crate::suisse::cultures::graine(b) {
        return Some(g);
    }
    [GRAINS_MAIS, HARICOTS, GRAINES_COURGE, GRAINS_BLE, GRAINES_COTON, GRAINES_TOURNESOL, TOPINAMBOUR_TUBERCULE, TOMATE, PIMENT, GOMBO, ARACHIDES, PATATE_DOUCE, MYRTILLES, BAIES_CANNEBERGE, MANOOMIN, GRAINES_KUZU].into_iter().find(|g| plant(*g) == Some(b))
}

/// Les cultures qui prennent deux blocs, a partir de quel stade.
pub fn double_des(b: B) -> Option<u8> {
    (b == MAIS).then_some(4)
}

/// Les Trois Sœurs : le mais, le haricot et la courge, cote a cote, poussent une fois et demie plus vite. `autour` :
/// ce qui pousse dans les huit cases voisines.
pub fn trois_soeurs(b: B, autour: impl Iterator<Item = B>) -> bool {
    const SOEURS: [B; 3] = [MAIS, HARICOT, COURGE];
    let Some(moi) = SOEURS.iter().position(|s| *s == b) else { return false };
    let mut vues = 1u8 << moi;
    for v in autour {
        if let Some(k) = SOEURS.iter().position(|s| *s == v) {
            vues |= 1 << k;
        }
    }
    vues == 7
}

/// Ce que rend une culture cassee.
pub fn recolte(b: B, m: u8, rng: &mut Rng, fortune: i32) -> Vec<Stack> {
    if m & DOOR_UPPER != 0 {
        return vec![];
    }
    if let Some(v) = crate::suisse::cultures::recolte(b, m, rng, fortune) {
        return v;
    }
    let mure = crop_stage(m) == CROP_RIPE;
    let Some(graine) = graine(b) else { return vec![] };
    if !mure {
        return vec![Stack::new(graine, 1)];
    }
    let plus = (0..3 + fortune.max(0)).filter(|_| rng.chance(0.5714286)).count() as u8;
    match b {
        MAIS => vec![Stack::new(EPI_MAIS, 1 + (plus + 1) / 2), Stack::new(GRAINS_MAIS, 1)],
        COURGE => vec![Stack::new(COURGE_FRUIT, 1 + plus / 2), Stack::new(GRAINES_COURGE, 1 + plus / 2)],
        BLE => vec![Stack::new(GERBE_BLE, 1), Stack::new(GRAINS_BLE, 1 + plus)],
        COTON => vec![Stack::new(COTON_FIL, 1 + plus), Stack::new(GRAINES_COTON, 1)],
        _ => vec![Stack::new(graine, 2 + plus)],
    }
}

/// Le composteur : les graines et les plantes d'Amerique.
pub fn compost(id: Id) -> Option<f64> {
    if let Some(c) = crate::suisse::cultures::compost(id) {
        return Some(c);
    }
    if let Some(o) = objet_de(id) {
        return Some(match id {
            GRAINS_MAIS | GRAINES_COURGE | GRAINS_BLE | GRAINES_COTON | GRAINES_TOURNESOL | BAIES_CANNEBERGE | MYRTILLES | GRAINES_KUZU | MANOOMIN => 0.3,
            EPI_MAIS | HARICOTS | COURGE_FRUIT | GERBE_BLE | COTON_FIL | TOPINAMBOUR_TUBERCULE | FIGUE_BARBARIE | COEUR_AGAVE | NOIX_PECAN | AVOCAT | TOMATE | PIMENT | GOMBO | ARACHIDES | PATATE_DOUCE | MIKAN => 0.65,
            PAIN | PAIN_MAIS | MAIS_GRILLE | TOPINAMBOUR_CUIT | COURGE_ROTIE | PATATE_DOUCE_ROTIE | AGAVE_CONFIT | TARTE_PECANS | TARTE_MYRTILLES | CREPES => 0.85,
            _ => {
                let _ = o;
                0.0
            }
        });
    }
    if matches!(genre(id), Some(Genre::Cactus | Genre::Baies)) {
        return Some(0.5);
    }
    if plante_de(id) {
        return Some(if haute(id) { 0.65 } else { 0.5 });
    }
    matches!(id, BOTTE_BLE).then_some(0.85)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::usa::contrees as c;

    /// V1 : une contree par reponse, pour chaque culture ; le Japon garde les siennes telles quelles.
    #[test]
    fn les_trois_reponses() {
        use Reponse::*;
        let usa = |b, p| reponse(terre::USA, p, b);
        for (b, oui, lent, non) in [
            (MAIS, c::HERBES_HAUTES, c::SONORA, c::SOMMETS),
            (HARICOT, c::CHENES, c::CHAPARRAL, c::SOMMETS),
            (COURGE, c::CHENES, c::SONORA, c::SOMMETS),
            (TOURNESOL, c::HERBES_COURTES, c::VALLEE_BRULANTE, c::SOMMETS),
            (TOPINAMBOUR, c::BOIS_DU_NORD, c::SONORA, c::SOMMETS),
            (BLE, c::HERBES_HAUTES, c::GRAND_BASSIN, c::SONORA),
            (COTON, c::BAYOU, c::CHENES, c::MAINE),
            (WHEAT, c::BAYOU, c::HERBES_HAUTES, c::MAINE),
            (SOY, c::HERBES_HAUTES, c::BOIS_DU_NORD, c::SOMMETS),
            (TEA, c::PINEDE, c::FUMANTES, c::SONORA),
            (TOMATIER, c::CHENES, c::NOUVELLE_ANGLETERRE, c::SOMMETS),
            (PIMENTIER, c::TEXAS, c::SONORA, c::MAINE),
            (PLANT_GOMBO, c::BAYOU, c::CHENES, c::SONORA),
            (PLANT_ARACHIDE, c::PINEDE, c::CHENES, c::MAINE),
            (PLANT_PATATE, c::PINEDE, c::SONORA, c::MAINE),
            (MYRTILLIER, c::MAINE, c::HERBES_HAUTES, c::SONORA),
            (CANNEBERGIER, c::CAP_DE_SABLE, c::CHENES, c::SONORA),
            (PECANS_BRANCHE, c::SAVANE, c::NOUVELLE_ANGLETERRE, c::SOMMETS),
            (AVOCATS_BRANCHE, c::CHAPARRAL, c::SAVANE, c::MAINE),
            (MIKANS_BRANCHE, c::COTE_DU_GOLFE, c::CHAPARRAL, c::MAINE),
            (PLANT_MANOOMIN, c::MANOOMIN, c::FUMANTES, c::BAYOU),
            (KUZU_RACINE, c::PINEDE, c::NOUVELLE_ANGLETERRE, c::SONORA),
        ] {
            assert_eq!(usa(b, oui), Pousse, "{}", crate::props::props(b).unwrap().key);
            assert_eq!(usa(b, lent), Lente, "{}", crate::props::props(b).unwrap().key);
            assert!(matches!(usa(b, non), Refus(_)), "{}", crate::props::props(b).unwrap().key);
        }
        // Rien ne change au Japon, meme dans la neige ; une culture d'Amerique y suit sa plage.
        for pays in crate::pays::ALL {
            for b in [WHEAT, CARROT, SOY, KABU, STEM, SUIKA_STEM, TEA, BAMBOO, SATOKIBI, KOKEMOMO] {
                assert_eq!(reponse(terre::JAPON, pays, b), Pousse);
            }
        }
        assert_eq!(reponse(terre::JAPON, Pays::Plains, MAIS), Pousse);
        assert_eq!(reponse(terre::JAPON, Pays::SnowyPlains, MAIS), Refus("La terre est trop froide"));
    }

    #[test]
    fn la_recolte_rend_de_quoi_resemer() {
        let mut rng = Rng::new(3);
        for b in [MAIS, HARICOT, COURGE, BLE, COTON, TOURNESOL, TOPINAMBOUR, TOMATIER, PIMENTIER, PLANT_GOMBO, PLANT_ARACHIDE, PLANT_PATATE] {
            let g = graine(b).unwrap();
            assert_eq!((items::place_block(g), items::pick(b)), (Some(b), Some(g)));
            assert_eq!(recolte(b, crop_meta(2), &mut rng, 0), vec![Stack::new(g, 1)]);
            let v = recolte(b, crop_meta(CROP_RIPE), &mut rng, 0);
            assert!(v.iter().any(|s| s.id == g) && v.iter().map(|s| s.n as u32).sum::<u32>() >= 2);
            assert!(conseil(g).is_some());
        }
        assert!(trois_soeurs(MAIS, [HARICOT, AIR, COURGE].into_iter()) && !trois_soeurs(MAIS, [HARICOT, MAIS].into_iter()) && !trois_soeurs(BLE, [HARICOT, MAIS, COURGE].into_iter()));
    }
}

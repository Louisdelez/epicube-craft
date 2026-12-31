//! Les betes de ferme de la Suisse (lot B4 de son plan) : ou elles naissent. Leurs gestes sont ceux de leur base (la
//! vache, la chevre, le mouton) ; leur lait et leur laine passent par `shared::ferme`.
//!
//! Chaque contree sans ligne a elle trouve ses betes par sa temperature : la plaine (douce) garde les vaches brunes
//! et tachetees, la montagne la vache d'Herens, la chevre et le nez-noir, l'alpage (froid) surtout la chevre et le
//! nez-noir ; la neige, personne. Une contree qui veut autre chose ajoute sa ligne dans `PAR_CONTREE`.
use super::amerique::Naissance;
use shared::gen::Pays;
use shared::suisse::betes::*;

/// Les contrees qui ont leur propre troupeau (par leur mot).
const PAR_CONTREE: &[(&str, &[Naissance])] = &[
    ("collines_cultivees", &[(VACHE_BRUNE, 10, 2, 4), (VACHE_TACHETEE, 10, 2, 4), (NEZ_NOIR, 6, 2, 4), (CHEVRE_COL_NOIR, 3, 1, 3)]),
    // L'Emmental et la plaine noire : le pays des tachetees.
    ("collines_de_l_emmental", &[(VACHE_TACHETEE, 14, 2, 5), (VACHE_BRUNE, 6, 2, 4)]),
    ("plaine_noire", &[(VACHE_TACHETEE, 10, 2, 4), (VACHE_BRUNE, 6, 2, 4)]),
    ("vergers_a_hautes_tiges", &[(VACHE_BRUNE, 8, 2, 4), (VACHE_TACHETEE, 6, 2, 4), (NEZ_NOIR, 4, 2, 3)]),
    // Le Jura : les tachetees sous les sapins isoles.
    ("paturage_boise", &[(VACHE_TACHETEE, 12, 2, 5), (VACHE_BRUNE, 4, 2, 3)]),
    ("pres_a_narcisses", &[(VACHE_BRUNE, 8, 2, 4), (VACHE_TACHETEE, 6, 2, 4)]),
    // L'alpage : on y monte toutes les betes.
    ("alpage_fleuri", &[(VACHE_BRUNE, 10, 2, 5), (VACHE_D_HERENS, 6, 2, 4), (CHEVRE_COL_NOIR, 6, 2, 4), (NEZ_NOIR, 6, 2, 4)]),
    // Le Valais : la vache d'Herens, la chevre a col noir et le nez-noir.
    ("vallee_glaciaire", &[(VACHE_D_HERENS, 10, 2, 4), (NEZ_NOIR, 8, 2, 4), (CHEVRE_COL_NOIR, 6, 2, 4)]),
    ("haute_vallee_aux_lacs", &[(VACHE_D_HERENS, 8, 2, 4), (NEZ_NOIR, 8, 2, 4)]),
    ("plaine_du_fleuve", &[(VACHE_D_HERENS, 8, 2, 4), (VACHE_BRUNE, 4, 2, 3)]),
    ("steppe_rocheuse", &[(CHEVRE_COL_NOIR, 10, 2, 5), (NEZ_NOIR, 6, 2, 4)]),
    ("vignes_en_murs_secs", &[(CHEVRE_COL_NOIR, 4, 1, 3)]),
    ("coteau_de_vignes", &[(CHEVRE_COL_NOIR, 3, 1, 2)]),
    // Le Tessin : les chevres sous les chataigniers.
    ("chataigneraie", &[(CHEVRE_COL_NOIR, 10, 2, 5), (VACHE_BRUNE, 3, 2, 3)]),
    ("plaine_du_sud", &[(VACHE_BRUNE, 8, 2, 4), (CHEVRE_COL_NOIR, 4, 2, 3)]),
    // Ni betes ni troupeau sur la glace, les eboulis, les cimes, l'eau et les marais.
    ("grand_glacier", &[]),
    ("cimes_eternelles", &[]),
    ("eboulis_et_moraines", &[]),
    ("grand_lac", &[]),
    ("lac_des_falaises", &[]),
    ("lac_du_sud", &[]),
    ("haute_tourbiere", &[]),
    ("marais_d_altitude", &[]),
];

/// Les animaux d'une contree de Suisse.
pub(crate) fn betes_de(p: Pays) -> Vec<Naissance> {
    let fiche = match p {
        Pays::Autre(n) => shared::pays::contree(n),
        _ => None,
    };
    if let Some(l) = fiche.and_then(|c| PAR_CONTREE.iter().find(|x| x.0 == c.mot)) {
        return l.1.to_vec();
    }
    par_le_climat(p.temperature())
}

/// Le troupeau d'une contree sans ligne a elle, selon sa temperature.
pub(crate) fn par_le_climat(t: f32) -> Vec<Naissance> {
    if t >= 0.45 {
        vec![(VACHE_BRUNE, 10, 2, 4), (VACHE_TACHETEE, 8, 2, 4), (NEZ_NOIR, 4, 2, 4)]
    } else if t >= 0.2 {
        vec![(VACHE_D_HERENS, 8, 2, 4), (CHEVRE_COL_NOIR, 8, 2, 4), (NEZ_NOIR, 8, 2, 4), (VACHE_BRUNE, 3, 2, 3)]
    } else if t >= 0.0 {
        vec![(CHEVRE_COL_NOIR, 10, 2, 5), (NEZ_NOIR, 8, 2, 5), (VACHE_D_HERENS, 3, 2, 3)]
    } else {
        Vec::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::Mob;
    use crate::{Client, Server};
    use shared::blocks::*;
    use shared::items::{self, Stack};
    use shared::mobs as mk;
    use shared::terre::SUISSE;
    use glam::DVec3 as Vec3;
    use std::sync::mpsc;

    /// Un pre de Suisse dans le ciel, comme celui des USA.
    fn pre() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        // (L'ancienne regle ; les vraies betes ont leurs essais dans `etable`.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.enter(SUISSE);
        for (x, z) in (-24..=24).flat_map(|a| (-24..=24).map(move |b| (a, b))) {
            srv.world.ensure((x >> 4, z >> 4));
            srv.world.set([x, 300, z], GRASS, 0);
            for y in 301..=308 {
                srv.world.set([x, y, z], AIR, 0);
            }
        }
        srv.world.updates.clear();
        srv.time = 0.25;
        (srv, Vec3::new(0.5, 301.0, 0.5))
    }

    fn joueur(srv: &mut Server, pos: Vec3, tient: Option<shared::items::Id>) -> mpsc::Receiver<shared::proto::ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, pos.to_array());
        (c.ready, c.dim, c.sel) = (true, srv.dim, 0);
        c.account = [1; 16];
        c.inv[0] = tient.map(|id| Stack::new(id, 16));
        srv.clients.insert(1, c);
        rx
    }

    fn nait(srv: &mut Server, e: shared::mobs::Espece, pos: Vec3) -> u32 {
        srv.spawn_mob(e, pos, 0.0, mk::max_hp(e));
        srv.mobs.last().unwrap().id
    }

    fn mob(srv: &mut Server, id: u32) -> &mut Mob {
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap()
    }

    const CINQ: [shared::mobs::Espece; 5] = [VACHE_BRUNE, VACHE_TACHETEE, VACHE_D_HERENS, CHEVRE_COL_NOIR, NEZ_NOIR];

    /// B4 : les cinq mangent, font des petits de leur espece, qui se gardent d'une partie a l'autre.
    #[test]
    fn les_cinq_font_des_petits() {
        for e in CINQ {
            let (mut srv, c) = pre();
            let mange = shared::betes::fiche(e).unwrap().mange[0];
            let _rx = joueur(&mut srv, c, Some(mange));
            let (a, b) = (nait(&mut srv, e, c + Vec3::X * 2.0), nait(&mut srv, e, c - Vec3::X * 2.0));
            assert_eq!((mob(&mut srv, a).espece(), mob(&mut srv, a).max_hp()), (e, mk::max_hp(e)));
            srv.interact(1, a);
            srv.interact(1, b);
            assert!(mob(&mut srv, a).love > 0.0 && mob(&mut srv, b).love > 0.0, "{}", mk::label(e));
            for t in 0..20 * 20 {
                srv.tick_mobs();
                if t % 20 == 0 {
                    srv.breed_cycle();
                }
            }
            srv.mettre_bas();
            let petits: Vec<u32> = srv.mobs.iter().filter(|m| m.age < 0.0).map(|m| m.espece()).collect();
            assert_eq!(petits, vec![e], "un petit {}", mk::label(e));
            let saves = srv.mob_saves();
            let (mut autre, _) = pre();
            saves.into_iter().for_each(|s| autre.restore_mob(s));
            assert_eq!(autre.mobs.iter().filter(|m| m.espece() == e).count(), 3);
        }
    }

    /// Le lait garde son etage ; le nez-noir donne sa laine, a la tonte et a sa mort.
    #[test]
    fn le_lait_de_chaque_etage_et_la_laine() {
        use shared::apport::*;
        let (mut srv, c) = pre();
        let mer = srv.world.graine().sea() as f64;
        for (e, h, lait) in [(VACHE_BRUNE, 10.0, LAIT_PLAINE), (VACHE_D_HERENS, 60.0, LAIT_MONTAGNE), (CHEVRE_COL_NOIR, 140.0, LAIT_ALPAGE), (VACHE_TACHETEE, 200.0, LAIT_ALPAGE)] {
            let _rx = joueur(&mut srv, c, Some(items::BUCKET));
            let v = nait(&mut srv, e, c + Vec3::X * 2.0);
            mob(&mut srv, v).pos.y = mer + h;
            srv.clients.get_mut(&1).unwrap().pos = [c.x, mer + h, c.z];
            assert!(srv.milk_interact(1, v), "{}", mk::label(e));
            let cl = &srv.clients[&1];
            assert!(cl.inv.iter().flatten().any(|s| s.id == lait), "{} a {h} : {:?}", mk::label(e), cl.inv[0]);
            srv.mobs.retain(|m| m.id != v);
        }
        // Le nez-noir ne se trait pas ; un petit non plus.
        let _rx = joueur(&mut srv, c, Some(items::BUCKET));
        let nez = nait(&mut srv, NEZ_NOIR, c + Vec3::X * 2.0);
        mob(&mut srv, nez).pos.y = c.y;
        assert!(!srv.milk_interact(1, nez));
        assert_eq!(mob(&mut srv, nez).shear_wool(), Some(LAINE_NEZ_NOIR));
        assert_eq!(mob(&mut srv, nez).shear_wool(), None, "deja tondu");
        let autre = nait(&mut srv, NEZ_NOIR, c - Vec3::X * 2.0);
        let mut rng = shared::util::Rng::new(3);
        let butin = crate::mobs::amerique::butin(mob(&mut srv, autre), 0, &mut rng).unwrap();
        assert!(butin.iter().any(|s| s.id == LAINE_NEZ_NOIR), "{butin:?}");
    }

    /// Elles naissent dans les collines ; chaque contree a son troupeau, a sa ligne ou selon son climat.
    #[test]
    fn ou_elles_naissent() {
        let v = betes_de(shared::suisse::COLLINES_CULTIVEES);
        assert!(CINQ.iter().filter(|e| **e != VACHE_D_HERENS).all(|e| v.iter().any(|n| n.0 == *e)));
        let vivant = crate::pays::vivant(SUISSE).expect("la Suisse fait vivre ses betes");
        // La ferme passe avec les chiens et les sauvages (voir `suisse_faune`).
        let tout = (vivant.betes)(shared::suisse::COLLINES_CULTIVEES);
        assert!(v.iter().all(|n| tout.contains(n)) && tout.len() > v.len());
        // Les monstres de la nuit ne sont pas des betes de ferme.
        assert!((vivant.monstres)(shared::suisse::COLLINES_CULTIVEES).iter().all(|n| !CINQ.contains(&n.0)));
        // Chaque contree a son troupeau, et personne sur la glace.
        assert!(betes_de(shared::suisse::contrees::GRAND_GLACIER).is_empty() && betes_de(shared::suisse::contrees::EMMENTAL).iter().any(|n| n.0 == VACHE_TACHETEE));
        for t in [0.8, 0.3, 0.1] {
            assert!(!par_le_climat(t).is_empty() && par_le_climat(t).iter().all(|n| CINQ.contains(&n.0)));
        }
        assert!(par_le_climat(-0.4).is_empty(), "rien dans les neiges");
        assert!(par_le_climat(0.1).iter().any(|n| n.0 == CHEVRE_COL_NOIR) && par_le_climat(0.8).iter().all(|n| n.0 != CHEVRE_COL_NOIR));
    }
}

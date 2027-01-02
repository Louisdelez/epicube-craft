//! La garde : le serveur verifie chaque deplacement qu'un joueur annonce, avec la meme physique que le
//! client (`shared::physics`).
//!
//! Quatre regles, reglees pour ne jamais gener un joueur honnete :
//! - **les murs** : le trajet annonce est rejoue contre les blocs ; s'il en traverse un, le joueur est remis
//!   ou il etait. Deux ordres sont essayes (hauteur d'abord, ou d'abord a plat), pour qu'un saut sur un bloc
//!   ou une descente d'un rebord passent toujours ;
//! - **le sol** : « je touche le sol » n'est cru que s'il y a vraiment un bloc sous les pieds. Sans cela, un
//!   tricheur n'aurait jamais de degats de chute ;
//! - **la vitesse** : une reserve de distance se remplit avec le temps (12 blocs par seconde a pied, 32 en
//!   vol creatif, 50 en vol plane) et chaque pas la vide. Elle absorbe les messages arrives en paquet, et
//!   un recul recu la remplit d'autant ;
//! - **l'air** : rester plus de deux secondes en l'air sans redescendre ramene au dernier sol.
//!
//! Le spectateur et le cavalier n'y sont pas soumis. Le joueur venu de Roblox (dont Roblox fait la physique)
//! n'est soumis qu'a la vitesse, au plafond du vol : un client qui se dit Roblox ne peut donc pas se teleporter
//! ni filer, meme s'il echappe aux murs et a l'air.
use super::*;
use shared::physics::d::{move_body, overlaps};

const DEMI_LARGEUR: f64 = 0.3;
const HAUTEUR: f64 = 1.8;
/// Ecart toleré entre le trajet rejoue et la position annoncee.
const ECART: f64 = 0.35;
/// Temps en l'air, sans redescendre, au-dela duquel on est ramene au sol.
const EN_L_AIR: f64 = 2.0;

#[derive(Default)]
pub(crate) struct Garde {
    /// Distance encore permise, en blocs.
    reserve: f64,
    /// Heure du dernier deplacement recu.
    t: Option<Instant>,
    /// Temps passe en l'air sans redescendre.
    plane: f64,
    /// Dernier endroit ou le joueur touchait vraiment le sol.
    sol: Option<[f64; 3]>,
    /// Deplacements refuses, pour ne pas inonder le journal.
    refus: u32,
}

impl Garde {
    /// Le serveur vient de lancer le joueur (recul d'un coup) a `vitesse` blocs par seconde : le trajet qui
    /// suit est permis, et le vol aussi.
    pub(crate) fn elan(&mut self, vitesse: f64) {
        self.reserve += vitesse;
        self.plane = 0.0;
    }
}

pub(crate) enum Verdict {
    /// Le deplacement est accepte ; `sol` : le joueur touche vraiment le sol.
    Accepte { sol: bool },
    /// Refuse : le joueur est renvoye a cette position.
    Refuse([f64; 3]),
}

impl Server {
    /// Juge le deplacement du joueur `id` vers `to`, qui dit toucher le sol ou non.
    pub(crate) fn garde(&mut self, id: u32, to: [f64; 3], sol_annonce: bool) -> Verdict {
        let now = Instant::now();
        // La regle `controle_du_vol_plane` coupee : le vol plane n'est plus limite en vitesse (elytraMovementCheck).
        let check_glide = self.game.on(shared::gamerules::ELYTRA_MOVEMENT_CHECK);
        let pese = shared::planete::profondeur::pesanteur(self.dim, Vec3::from(to));
        let porte = self.pres_d_un_engin(Vec3::from(to));
        let world = &self.world;
        let Some(c) = self.clients.get_mut(&id) else { return Verdict::Accepte { sol: sol_annonce } };
        let premier = c.garde.t.is_none();
        let dt = c.garde.t.map_or(0.0, |t| now.duration_since(t).as_secs_f64()).min(1.0);
        c.garde.t = Some(now);
        let roblox = c.platform == shared::proto::platform::ROBLOX;
        let max = if c.fly || roblox {
            32.0
        } else if c.gliding {
            50.0
        } else {
            12.0
        };
        let plafond = max + 3.0;
        let libre = c.dead || c.mode == shared::rules::SPECTATOR || c.riding.is_some() || porte;
        if libre || premier {
            c.garde.reserve = plafond;
            c.garde.plane = 0.0;
            if sol_annonce {
                c.garde.sol = Some(to);
            }
            return Verdict::Accepte { sol: sol_annonce };
        }
        let ici = c.pos;
        let (from, dest) = (Vec3::from(ici), Vec3::from(to));
        let refuse = |c: &mut Client, pourquoi: &str, vers: [f64; 3]| {
            if c.garde.refus % 20 == 0 {
                eprintln!("Deplacement refuse pour {} : {pourquoi}", c.name);
            }
            c.garde.refus += 1;
            Verdict::Refuse(vers)
        };

        // La vitesse : la reserve se remplit avec le temps ; un elan recu peut la faire depasser le plafond.
        if c.garde.reserve < plafond {
            c.garde.reserve = (c.garde.reserve + max * dt).min(plafond);
        }
        let a_plat = ((dest.x - from.x).powi(2) + (dest.z - from.z).powi(2)).sqrt();
        if !(c.gliding && !check_glide) {
            c.garde.reserve -= a_plat;
        }
        // Roblox : pas de rejeu des murs ni de l'air, donc la hauteur compte aussi dans la vitesse.
        if roblox {
            c.garde.reserve -= (dest.y - from.y).abs();
        }
        if c.garde.reserve < 0.0 {
            c.garde.reserve = 0.0;
            return refuse(c, "trop vite", ici);
        }
        if roblox {
            c.garde.plane = 0.0;
            return Verdict::Accepte { sol: sol_annonce };
        }

        // Les murs. Un corps deja pris dans un bloc (sable tombe dessus, bloc pose par un autre) doit pouvoir
        // en sortir : on ne rejoue alors rien.
        if !overlaps(world, from, DEMI_LARGEUR, HAUTEUR) {
            let hauteur_d_abord = {
                let (mut p, mut v) = (from, dest - from);
                move_body(world, &mut p, &mut v, DEMI_LARGEUR, HAUTEUR, shared::physics::STEP, 1.0);
                p
            };
            let a_plat_d_abord = {
                let (mut p, mut v) = (from, Vec3::new(dest.x - from.x, 0.0, dest.z - from.z));
                move_body(world, &mut p, &mut v, DEMI_LARGEUR, HAUTEUR, shared::physics::STEP, 1.0);
                let mut v = Vec3::new(0.0, dest.y - p.y, 0.0);
                move_body(world, &mut p, &mut v, DEMI_LARGEUR, HAUTEUR, 0.0, 1.0);
                p
            };
            if hauteur_d_abord.distance(dest) > ECART && a_plat_d_abord.distance(dest) > ECART {
                return refuse(c, "a travers un bloc", ici);
            }
        }

        // Le sol : il faut un bloc sous les pieds.
        let sol = sol_annonce && overlaps(world, dest - Vec3::Y * 0.1, DEMI_LARGEUR, HAUTEUR);
        let porte = [0.1, 1.2].into_iter().any(|dy| {
            let p = [to[0].floor() as i32, (to[1] + dy).floor() as i32, to[2].floor() as i32];
            world.get(p).is_some_and(|(b, _)| shared::liquide::liquide(b) || blocks::climbable(b))
        }) || shared::suisse::montagne::accroche(c.held(), to, |q| world.get(q).map_or(AIR, |x| x.0));

        // L'air : en vol, a l'eau, a l'echelle ou au sol, rien a dire ; sinon il faut redescendre.
        // Pres du centre de la Terre, on flotte.
        if sol || porte || c.fly || c.gliding || pese < 0.3 {
            c.garde.plane = 0.0;
            if sol {
                c.garde.sol = Some(to);
            }
        } else if dest.y - from.y < -0.05 * pese {
            c.garde.plane = 0.0;
        } else {
            c.garde.plane += dt;
            if c.garde.plane * pese.min(1.0).powi(2) > EN_L_AIR {
                c.garde.plane = 0.0;
                let vers = c.garde.sol.unwrap_or(ici);
                return refuse(c, "reste en l'air", vers);
            }
        }
        Verdict::Accepte { sol }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une dalle de pierre en y = 300, un mur en z = 12 (deux blocs de haut), un bloc seul en (10, 301, 8).
    fn terrain() -> (Server, Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -7..=7 {
            for dx in -7..=7 {
                srv.world.set([8 + dx, 300, 8 + dz], blocks::STONE, 0);
                for dy in 1..=12 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        for dx in -7..=7 {
            srv.world.set([8 + dx, 301, 12], blocks::STONE, 0);
            srv.world.set([8 + dx, 302, 12], blocks::STONE, 0);
        }
        srv.world.set([10, 301, 8], blocks::STONE, 0);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 8.5]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        (srv, rx)
    }

    /// Envoie un deplacement, comme s'il arrivait `dt` secondes apres le precedent.
    fn va(srv: &mut Server, to: [f64; 3], sol: bool, dt: f64) {
        if let Some(t) = srv.clients.get_mut(&1).unwrap().garde.t.as_mut() {
            *t -= Duration::from_secs_f64(dt);
        }
        srv.on_pos(1, to, 0.0, 0.0, sol);
    }

    fn renvoye(rx: &Receiver<ServerMsg>) -> bool {
        rx.try_iter().any(|m| matches!(m, ServerMsg::Teleport { .. }))
    }

    /// Marcher, courir, sauter sur un bloc, longer un mur : rien n'est jamais refuse.
    #[test]
    fn un_joueur_honnete_passe_toujours() {
        let (mut srv, rx) = terrain();
        srv.on_pos(1, [8.5, 301.0, 8.5], 0.0, 0.0, true);
        // Course vers +Z jusqu'au mur, un pas de 0,28 bloc par vingtieme de seconde.
        let mut z = 8.5;
        while z < 11.68 {
            z = (z + 0.28f64).min(11.69);
            va(&mut srv, [8.5, 301.0, z], true, 0.05);
        }
        // Retour au milieu, puis saut sur le bloc seul : monter d'abord, puis avancer dessus.
        while z > 8.5 {
            z = (z - 0.28f64).max(8.5);
            va(&mut srv, [8.5, 301.0, z], true, 0.05);
        }
        for (x, y) in [(8.6, 301.45), (8.9, 301.9), (9.3, 302.2), (9.75, 302.25), (10.2, 302.0)] {
            va(&mut srv, [x, y, 8.5], false, 0.05);
        }
        va(&mut srv, [10.5, 302.0, 8.5], true, 0.05);
        // Descente du rebord en avancant.
        for (x, y) in [(10.9, 302.0), (11.35, 301.85), (11.7, 301.45), (12.0, 301.0)] {
            va(&mut srv, [x, y, 8.5], y == 302.0 || y == 301.0, 0.05);
        }
        assert!(!renvoye(&rx), "un joueur honnete ne doit jamais etre renvoye");
        assert_eq!(srv.clients[&1].pos, [12.0, 301.0, 8.5]);
        // Des messages arrives en paquet passent aussi.
        for k in 1..=10 {
            va(&mut srv, [12.0, 301.0, 8.5 - 0.25 * k as f64], true, 0.0);
        }
        assert!(!renvoye(&rx));
    }

    #[test]
    fn traverser_un_mur_ramene_en_arriere() {
        let (mut srv, rx) = terrain();
        srv.on_pos(1, [8.5, 301.0, 11.6], 0.0, 0.0, true);
        va(&mut srv, [8.5, 301.0, 13.4], true, 0.05);
        assert!(renvoye(&rx));
        assert_eq!(srv.clients[&1].pos, [8.5, 301.0, 11.6]);
    }

    #[test]
    fn trop_vite_est_refuse() {
        let (mut srv, rx) = terrain();
        srv.on_pos(1, [4.5, 301.0, 4.5], 0.0, 0.0, true);
        let mut x = 4.5;
        for _ in 0..30 {
            x += 1.5; // 30 blocs par seconde
            if x > 14.0 {
                x = 4.5;
            }
            va(&mut srv, [x, 301.0, 4.5], true, 0.05);
        }
        assert!(renvoye(&rx));
    }

    /// Se dire joueur Roblox n'ouvre pas la teleportation : la vitesse reste controlee (hauteur comprise).
    #[test]
    fn se_dire_roblox_ne_permet_pas_de_se_teleporter() {
        let (mut srv, rx) = terrain();
        srv.clients.get_mut(&1).unwrap().platform = shared::proto::platform::ROBLOX;
        srv.on_pos(1, [8.5, 301.0, 8.5], 0.0, 0.0, true);
        va(&mut srv, [8.5, 301.0, 9.0], true, 0.05);
        assert!(!renvoye(&rx), "un pas normal passe");
        va(&mut srv, [8.5, 380.0, 9.0], false, 0.05);
        assert!(renvoye(&rx), "un bond de 79 blocs est refuse");
    }

    /// G11 : en vol plane, 150 blocs par seconde sont refuses ; la regle `controle_du_vol_plane` coupee les laisse
    /// passer.
    #[test]
    fn le_vol_plane_suit_sa_regle() {
        for (check, sent_back) in [(true, true), (false, false)] {
            let (mut srv, rx) = terrain();
            srv.game.set(shared::gamerules::ELYTRA_MOVEMENT_CHECK, if check { "true" } else { "false" }).unwrap();
            srv.on_pos(1, [4.5, 305.0, 4.5], 0.0, 0.0, false);
            srv.clients.get_mut(&1).unwrap().gliding = true;
            let mut x = 4.5;
            for _ in 0..10 {
                x = if x > 11.0 { 4.5 } else { x + 7.5 };
                va(&mut srv, [x, 305.0, 4.5], false, 0.05);
                srv.clients.get_mut(&1).unwrap().gliding = true;
            }
            assert_eq!(renvoye(&rx), sent_back, "controle {check}");
        }
    }

    #[test]
    fn rester_en_l_air_ramene_au_sol_et_le_sol_annonce_est_verifie() {
        let (mut srv, rx) = terrain();
        srv.on_pos(1, [6.5, 301.0, 6.5], 0.0, 0.0, true);
        va(&mut srv, [6.5, 302.0, 6.5], false, 0.05);
        // Flotter a 8 blocs du sol en pretendant le toucher.
        let mut ramene = false;
        for k in 0..60 {
            va(&mut srv, [6.5, 303.0 + (k as f64 * 0.1).min(6.0), 6.5], true, 0.05);
            if renvoye(&rx) {
                ramene = true;
                break;
            }
        }
        assert!(ramene, "flotter ramene au sol");
        assert_eq!(srv.clients[&1].pos, [6.5, 301.0, 6.5]);
        // Le pretendu sol en l'air ne protege pas de la chute : il n'a jamais remis le compte a zero.
        let (mut srv, _rx) = terrain();
        srv.on_pos(1, [6.5, 301.0, 6.5], 0.0, 0.0, true);
        for k in 1..=9 {
            va(&mut srv, [6.5, 301.0 + k as f64, 6.5], false, 0.05);
        }
        for k in (0..9).rev() {
            va(&mut srv, [6.5, 301.0 + k as f64, 6.5], k == 0 || k == 5, 0.05);
        }
        assert_eq!(srv.clients[&1].hp, 11.0, "neuf metres de chute, neuf points (`physics::mal_de_chute`)");
    }
}

//! La robe de plumes hagoromo, comme l'elytre de Minecraft 26.3 (ElytraItem, LivingEntity.updateFallFlying) :
//! - elle ne vole que portee sur le torse, et tant qu'il lui reste plus d'un cran ; a un cran elle ne casse pas,
//!   mais ne se deploie plus (on la repare a l'enclume avec un voile de yurei, ou par le Raccommodage) ;
//! - elle se deploie d'une pression sur Espace en l'air, hors de l'eau, sans monture ni levitation ;
//! - en vol, elle s'use d'un cran toutes les vingt ticks (la Solidite l'epargne une fois sur niveau + 1), sauf en
//!   creatif ; elle se replie au sol, dans l'eau, ou quand elle n'est plus bonne ;
//! - heurter un mur en volant blesse de ce que la vitesse a perdu : (avant - apres) en blocs par tick, fois 10,
//!   moins 3 ; l'armure ne retient rien.
use super::*;

/// Le degat d'un choc en vol, d'apres la vitesse d'avant et d'apres (en blocs par seconde), a l'horizontale.
pub(crate) fn wall_hit(before: Vec3, after: Vec3) -> f64 {
    let h = |v: Vec3| (v.x * v.x + v.z * v.z).sqrt() / TPS as f64;
    (h(before) - h(after)) * 10.0 - 3.0
}

impl Server {
    /// La robe en vol : elle s'use, et se replie des qu'elle n'est plus portee ou plus bonne.
    pub(crate) fn tick_gliders(&mut self) {
        let tick = self.tick;
        for (id, c) in self.clients.iter_mut().filter(|(_, c)| c.gliding) {
            let body = items::BODY as usize;
            if !items::can_glide(c.armor[body]) || c.riding.is_some() || c.effects.has(shared::effects::LEVITATION) {
                c.gliding = false;
                continue;
            }
            c.glide_acc += DT;
            if c.glide_acc < 1.0 - 1e-9 {
                continue;
            }
            c.glide_acc = 0.0;
            if c.mode == shared::rules::CREATIVE {
                continue;
            }
            let Some(st) = c.armor[body].as_mut() else { continue };
            // La Solidite : un cran perdu une fois sur (niveau + 1).
            let roll = (shared::util::hash(tick as i32, *id as i32, 0, 491u32) % 1000) as f64 / 1000.0;
            if roll < 1.0 / (st.ench.level(shared::ench::UNBREAKING) as f64 + 1.0) {
                st.dur = st.dur.saturating_sub(1).max(1);
                c.inv_dirty = true;
            }
            if st.dur <= 1 {
                c.gliding = false;
            }
        }
    }

    /// Un mur heurte en volant : le degat, s'il y a bien un bloc devant, dans le sens ou l'on filait.
    pub(crate) fn fly_into_wall(&mut self, id: u32, pos: [f64; 3], before: Vec3, dmg: f64) {
        let h = Vec3::new(before.x, 0.0, before.z).normalize_or_zero();
        let ahead = [pos[0] + h.x * 0.45, pos[1] + 0.3, pos[2] + h.z * 0.45];
        let cell = [ahead[0].floor() as i32, ahead[1].floor() as i32, ahead[2].floor() as i32];
        if self.world.get(cell).is_some_and(|(b, m)| blocks::solid(b, m)) {
            self.hurt(id, dmg, blessure::Dmg::FlyIntoWall, Vec3::ZERO, false, shared::proto::blow::PLAIN);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    /// D13m : portee sur le torse seulement ; un cran toutes les vingt ticks ; a un cran elle reste mais ne vole
    /// plus ; la Solidite l'epargne ; un mur heurte en volant blesse de la vitesse perdue, sans armure.
    #[test]
    fn the_hagoromo_glides_like_wings() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv) as i32;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [0.5, y as f64 + 20.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let robe = Stack::new(items::HAGOROMO, 1);
        let full = items::max_dur(items::HAGOROMO);
        assert_eq!(full, 432);
        // Dans le sac, elle ne vole pas.
        srv.clients.get_mut(&1).unwrap().inv[3] = Some(robe);
        srv.on_msg(1, ClientMsg::Glide(true));
        assert!(!srv.clients[&1].gliding);
        // Portee : elle vole, et s'use d'un cran par seconde.
        srv.clients.get_mut(&1).unwrap().armor[items::BODY as usize] = Some(robe);
        srv.on_msg(1, ClientMsg::Glide(true));
        assert!(srv.clients[&1].gliding);
        for _ in 0..(3 * TPS) {
            srv.tick += 1;
            srv.tick_gliders();
        }
        assert_eq!(srv.clients[&1].armor[items::BODY as usize].map(|s| s.dur), Some(full - 3));
        // A deux crans, elle en perd un et se replie ; elle reste, mais ne se deploie plus.
        srv.clients.get_mut(&1).unwrap().armor[items::BODY as usize] = Some(Stack { dur: 2, ..robe });
        for _ in 0..TPS {
            srv.tick += 1;
            srv.tick_gliders();
        }
        assert_eq!(srv.clients[&1].armor[items::BODY as usize].map(|s| s.dur), Some(1));
        assert!(!srv.clients[&1].gliding);
        srv.on_msg(1, ClientMsg::Glide(true));
        assert!(!srv.clients[&1].gliding, "a un cran, elle ne vole plus");
        // La Solidite III : sur cent secondes, a peu pres un quart des crans.
        let tough = Stack { ench: shared::ench::Ench::NONE.with(shared::ench::UNBREAKING, 3), ..robe };
        srv.clients.get_mut(&1).unwrap().armor[items::BODY as usize] = Some(tough);
        srv.on_msg(1, ClientMsg::Glide(true));
        for _ in 0..(100 * TPS) {
            srv.tick += 1;
            srv.tick_gliders();
        }
        let lost = full - srv.clients[&1].armor[items::BODY as usize].unwrap().dur;
        assert!((12..=40).contains(&lost), "{lost}");
        // Le choc : 30 blocs par seconde (1,5 par tick) arretes net, 12 de degat, sans que l'armure y fasse rien.
        assert!((wall_hit(Vec3::new(30.0, -5.0, 0.0), Vec3::ZERO) - 12.0).abs() < 1e-9);
        assert!(wall_hit(Vec3::new(5.0, 0.0, 0.0), Vec3::ZERO) < 0.0, "a petite vitesse, rien");
        srv.world.set([3, y + 20, 0], blocks::STONE, 0);
        {
            let c = srv.clients.get_mut(&1).unwrap();
            c.pos = [2.5, y as f64 + 20.0, 0.5];
            c.armor[2] = Some(Stack::new(items::armor_id(2, 4), 1));
        }
        srv.fly_into_wall(1, [2.6, y as f64 + 20.0, 0.5], Vec3::new(30.0, 0.0, 0.0), 12.0);
        assert_eq!(srv.clients[&1].hp, 8.0);
        // Rien devant : pas de choc.
        srv.fly_into_wall(1, [2.6, y as f64 + 20.0, 0.5], Vec3::new(-30.0, 0.0, 0.0), 12.0);
        assert_eq!(srv.clients[&1].hp, 8.0);
    }
}

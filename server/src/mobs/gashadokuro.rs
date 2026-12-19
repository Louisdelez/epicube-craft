//! Le gashadokuro, le grand squelette noir des forteresses de Yomi (le squelette wither de Minecraft 26.3 :
//! WitherSkeleton, AbstractSkeleton) :
//! - 20 PV, 0,7 x 2,4, 0,25 de vitesse (1,2 fois plus vite quand il court sur sa proie : MeleeAttackGoal 1,2) ;
//! - il nait un katana de pierre a la main, jamais d'armure (populateDefaultEquipmentSlots) ; son poing vaut 4
//!   (finalizeSpawn), le katana 4 de plus : 8 de coup, une fois par seconde ;
//! - son coup fletrit : fletrissement pendant 10 s (doHurtTarget) ; ni le feu ni la lave ne le blessent, ni le
//!   fletrissement (canBeAffected) ; il fuit l'okami comme tout samourai squelette ;
//! - tue, il laisse 0 a 1 charbon une fois sur trois et 0 a 2 os (plus 0 a 1 par niveau de Butin chacun), et, abattu
//!   par un joueur, son crane une fois sur quarante (plus 1 % par niveau de Butin) ; 5 points d'experience ;
//! - il voit deux fois moins loin qui porte son crane ;
//! - il nait dans les pieces des forteresses (8, par cinq), dans le noir de Yomi.
use super::*;

/// La duree du fletrissement qu'il inflige, en ticks.
pub(crate) const WITHER_TICKS: i32 = 200;

/// Son katana de pierre.
pub(crate) fn sword() -> Stack {
    Stack::new(items::tool_id(items::SWORD, 1), 1)
}

/// Ce qu'il laisse : 0 a 1 charbon une fois sur trois, 0 a 2 os, plus 0 a 1 par niveau de Butin chacun ; son crane
/// a 2,5 % (plus 1 % par niveau de Butin) s'il est abattu par un joueur.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let extra = |rng: &mut Rng| (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    let coal = rng.range(-1, 2) + extra(rng);
    let bones = rng.range(0, 3) + extra(rng);
    let skull = (by_player && rng.d() < 0.025 + 0.01 * looting as f64) as i32;
    [(items::COAL, coal), (items::BONE, bones), (shared::dokuro::GASHA as shared::items::Id, skull)].into_iter().filter(|(_, n)| *n > 0).map(|(id, n)| Stack::new(id, n as u8)).collect()
}

impl Server {
    /// Le coup du gashadokuro fletrit le joueur qu'il touche (sauf derriere son bouclier).
    pub(crate) fn gasha_wither(&mut self, mob_id: u32, player: u32) {
        if !self.mobs.iter().any(|m| m.id == mob_id && m.kind == mk::GASHADOKURO) {
            return;
        }
        if self.clients.get(&player).is_none_or(|c| c.blocking || c.dead) {
            return;
        }
        self.give_effect(player, shared::effects::Effect::new(shared::effects::WITHER, 0, WITHER_TICKS));
        self.sound(cell(Vec3::from(self.clients[&player].pos)), shared::proto::sound::GASHADOKURO, 0);
    }

    /// La demo du gashadokuro : deux grands squelettes sur la roche de Yomi, katana au poing, devant un wanyudo.
    pub(crate) fn demo_gashadokuro(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..14 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { ABYSS_ROCK } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (x, z, kind) in [(-1.6, 5.5, mk::GASHADOKURO), (1.8, 6.5, mk::GASHADOKURO), (0.0, 10.0, mk::BRAISIER)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 + if kind == mk::BRAISIER { 1.2 } else { 0.0 }, o[2] as f64 + z), 0.0, mk::max_hp(kind));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI;
                if kind == mk::GASHADOKURO {
                    m.hand = Some(sword());
                } else {
                    m.wanyudo.charged = true;
                }
            }
        }
    }
}

impl Server {
    /// Des cranes pour la photo : au sol dans cinq directions, adosses a un mur.
    pub(crate) fn demo_dokuro(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 4];
        for z in -6..=8 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::SOUL_SAND, 0);
                for dy in 0..8 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        for (k, r) in [8u8, 10, 12, 14, 6, 4].into_iter().enumerate() {
            self.world.set([o[0] - 5 + 2 * k as i32, o[1], o[2]], shared::dokuro::GASHA, r);
        }
        for x in -3..=3 {
            for dy in 0..3 {
                self.world.set([o[0] + x, o[1] + dy, o[2] + 3], blocks::BRICK, 0);
            }
        }
        for x in [-2, 0, 2] {
            self.world.set([o[0] + x, o[1] + 1, o[2] + 2], shared::dokuro::GASHA, shared::dokuro::wall_meta(3));
        }
        // G43 et G44 : les tetes de Ryūjin et d'inoshishi-bito, tournees d'un cran, au mur, et sous le ki.
        use shared::dokuro::{INOSHISHI, POWERED, RYUJIN};
        for (k, (b, m)) in [(RYUJIN, 8), (INOSHISHI, 6), (RYUJIN, 9 | POWERED), (INOSHISHI, 10 | POWERED)].into_iter().enumerate() {
            self.world.set([o[0] - 4 + 3 * k as i32, o[1], o[2] - 1], b, m);
        }
        self.world.set([o[0] - 3, o[1] + 1, o[2] + 2], RYUJIN, shared::dokuro::wall_meta(3));
        self.world.set([o[0] + 3, o[1] + 1, o[2] + 2], INOSHISHI, shared::dokuro::wall_meta(3));
        // G49 : des tetes de joueur a profil (un joueur absent : la peau par defaut), au mur et au sol ; une sans.
        let kuro = shared::dokuro::profile_key("Kuro");
        for (p, m) in [([o[0] - 1, o[1] + 1, o[2] + 2], shared::dokuro::wall_meta(3)), ([o[0] + 8, o[1], o[2] - 1], 8)] {
            self.world.set(p, shared::dokuro::HITO, m);
            self.world.set_art(p, kuro);
        }
        self.world.set([o[0] + 1, o[1] + 1, o[2] + 2], shared::dokuro::HITO, shared::dokuro::wall_meta(3));
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    /// D12d : le gashadokuro nait katana de pierre au poing, sans armure ; il court, frappe de 8 et fletrit ; le feu
    /// ne le blesse pas ; il laisse charbon et os.
    #[test]
    fn the_gashadokuro_cuts_and_withers() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        assert_eq!((mk::max_hp(mk::GASHADOKURO), mk::size(mk::GASHADOKURO)), (20.0, (0.35, 2.4)));
        assert!(mk::fire_immune(mk::GASHADOKURO) && mk::hostile(mk::GASHADOKURO) && crate::undead(mk::GASHADOKURO));
        assert_eq!(mk::melee(mk::GASHADOKURO) + oni::weapon_bonus(&sword()), 8.0);
        for _ in 0..40 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::GASHADOKURO, Vec3::new(8.5, y, 6.5), 0.0, 20.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            assert_eq!(m.hand.map(|s| s.id), Some(sword().id));
            assert!(m.head.is_none() && m.wear.iter().all(|w| w.is_none()) && m.age >= 0.0);
            srv.mobs.clear();
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 16.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::GASHADOKURO, Vec3::new(8.5, y, 6.5), 0.0, 20.0);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hand = Some(sword());
        let mut hit = None;
        for t in 0..300 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.clients[&1].hp < 20.0 {
                hit = Some((t, 20.0 - srv.clients[&1].hp));
                break;
            }
        }
        let (_, dmg) = hit.expect("il frappe");
        assert!((dmg - 8.0).abs() < 0.01, "{dmg}");
        assert!(srv.clients[&1].effects.has(shared::effects::WITHER), "il fletrit");
        // Le feu et la lave ne le blessent pas.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.fire = 200;
        let hp = m.hp;
        srv.clients.clear();
        for _ in 0..60 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hp, hp);
        // Son butin : un charbon une fois sur trois, un os par tete en moyenne.
        let mut rng = Rng::new(4);
        let n = 30_000;
        let (mut coal, mut bones) = (0, 0);
        for _ in 0..n {
            for st in loot(false, 0, &mut rng) {
                if st.id == items::COAL {
                    coal += st.n as u32;
                } else {
                    assert_eq!(st.id, items::BONE);
                    bones += st.n as u32;
                }
            }
        }
        assert!((coal as f64 / n as f64 - 1.0 / 3.0).abs() < 0.02 && (bones as f64 / n as f64 - 1.0).abs() < 0.03, "{coal} {bones}");
    }

    /// D13f : son crane, a 2,5 % (plus 1 % par niveau de Butin) abattu par un joueur ; pose au sol tourne vers qui le
    /// pose, adosse a un mur ; porte, il cache a demi des gashadokuro.
    #[test]
    fn the_gashadokuro_skull() {
        let skull = shared::dokuro::GASHA as shared::items::Id;
        let rate = |by: bool, looting: i32| {
            let mut rng = Rng::new(9);
            (0..40_000).filter(|_| loot(by, looting, &mut rng).iter().any(|st| st.id == skull)).count() as f64 / 40_000.0
        };
        assert_eq!(rate(false, 3), 0.0);
        assert!((rate(true, 0) - 0.025).abs() < 0.004 && (rate(true, 3) - 0.055).abs() < 0.006);
        assert_eq!(items::armor_slot_of(skull), Some(items::HEAD));
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let yi = y as i32;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, y, 4.5]);
        c.ready = true;
        c.inv[0] = Some(Stack::new(skull, 2));
        // Il regarde vers -z, vers le crane qu'il pose.
        c.yaw = std::f64::consts::PI;
        srv.clients.insert(1, c);
        // Au sol, au sud du joueur : il le regarde (vers +z).
        srv.on_msg(1, ClientMsg::Use { target: Some(([0, yi - 1, 0], [0, yi, 0])), hit: [128; 3] });
        let (b, m) = srv.world.get([0, yi, 0]).unwrap();
        assert_eq!((b, shared::dokuro::front(m)), (shared::dokuro::GASHA, 4));
        // Contre le flanc est d'un bloc : adosse, il regarde vers l'est.
        srv.world.set([3, yi, 3], blocks::STONE, 0);
        srv.on_msg(1, ClientMsg::Use { target: Some(([3, yi, 3], [4, yi, 3])), hit: [128; 3] });
        assert_eq!(srv.world.get([4, yi, 3]), Some((shared::dokuro::GASHA, shared::dokuro::wall_meta(0))));
        // A 12 blocs, un gashadokuro le voit ; coiffe du crane (8 blocs), plus.
        srv.world.set([0, yi, 0], AIR, 0);
        srv.world.set([4, yi, 3], AIR, 0);
        srv.world.set([3, yi, 3], AIR, 0);
        let sees = |srv: &mut Server| {
            srv.mobs.clear();
            let id = srv.next_drop;
            srv.spawn_mob(mk::GASHADOKURO, Vec3::new(0.5, y, 16.5), 0.0, 20.0);
            for _ in 0..80 {
                srv.tick += 1;
                srv.tick_mobs();
                srv.clients.get_mut(&1).unwrap().pos = [0.5, y, 4.5];
                srv.mobs.iter_mut().for_each(|m| m.pos = Vec3::new(0.5, y, 16.5));
            }
            srv.mobs.iter().find(|m| m.id == id).unwrap().target == Some(1)
        };
        assert!(sees(&mut srv));
        srv.clients.get_mut(&1).unwrap().armor[items::HEAD as usize] = Some(Stack::new(skull, 1));
        assert!(!sees(&mut srv));
    }
}

//! Le gashadokuro, le grand squelette noir des forteresses de Yomi (le squelette wither de Minecraft 26.3 :
//! WitherSkeleton, AbstractSkeleton) :
//! - 20 PV, 0,7 x 2,4, 0,25 de vitesse (1,2 fois plus vite quand il court sur sa proie : MeleeAttackGoal 1,2) ;
//! - il nait un katana de pierre a la main, jamais d'armure (populateDefaultEquipmentSlots) ; son poing vaut 4
//!   (finalizeSpawn), le katana 4 de plus : 8 de coup, une fois par seconde ;
//! - son coup fletrit : fletrissement pendant 10 s (doHurtTarget) ; ni le feu ni la lave ne le blessent, ni le
//!   fletrissement (canBeAffected) ; il fuit l'okami comme tout samourai squelette ;
//! - tue, il laisse 0 a 1 charbon une fois sur trois et 0 a 2 os (plus 0 a 1 par niveau de Butin chacun) ; 5 points
//!   d'experience ;
//! - il nait dans les pieces des forteresses (8, par cinq), dans le noir de Yomi.
use super::*;

/// La duree du fletrissement qu'il inflige, en ticks.
pub(crate) const WITHER_TICKS: i32 = 200;

/// Son katana de pierre.
pub(crate) fn sword() -> Stack {
    Stack::new(items::tool_id(items::SWORD, 1), 1)
}

/// Ce qu'il laisse : 0 a 1 charbon une fois sur trois, 0 a 2 os, plus 0 a 1 par niveau de Butin chacun.
pub(crate) fn loot(looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let extra = |rng: &mut Rng| (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    let coal = rng.range(-1, 2) + extra(rng);
    let bones = rng.range(0, 3) + extra(rng);
    [(items::COAL, coal), (items::BONE, bones)].into_iter().filter(|(_, n)| *n > 0).map(|(id, n)| Stack::new(id, n as u8)).collect()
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
            for st in loot(0, &mut rng) {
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
}

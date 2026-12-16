//! La tama-mushi, le scarabee-joyau qui sort d'une perle d'esprit (l'endermite de Minecraft 26.3, Endermite) :
//! 8 PV, 2 de morsure, 0,25 de vitesse, 0,4 x 0,3 ; un arthropode. Une perle d'esprit lancee en fait naitre une fois
//! sur vingt, la ou se tenait son lanceur (ThrownEnderpearl.onHit, hors du mode paisible). Elle s'en va au bout de
//! 2400 ticks si rien ne la retient (Endermite.aiStep). Le yurei la hait : il la chasse a vue, a 64 blocs, et la
//! mord comme il mord un joueur (EnderMan, NearestAttackableTargetGoal<Endermite>).
use super::*;

/// Sa vie : 2400 ticks (deux minutes).
pub(crate) const LIFE: u32 = 2400;
/// Le yurei la voit a 64 blocs (sa portee de suivi).
const SIGHT: f64 = 64.0;
/// Une morsure du yurei par seconde (MeleeAttackGoal).
const HIT_CD: i32 = 20;

/// L'etat d'une tama-mushi (sa vie) et du yurei qui la chasse (son temps entre deux coups).
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Tama {
    pub(crate) life: u32,
    pub(crate) hit_cd: i32,
}

impl Server {
    /// Une perle d'esprit est retombee : une fois sur vingt, une tama-mushi nait la ou se tenait le lanceur.
    pub(crate) fn pearl_mite(&mut self, from: Vec3) {
        if self.rules.difficulty == shared::rules::PEACEFUL || !self.game.on(shared::gamerules::SPAWN_MOBS) || self.rng.range(0, 20) != 0 {
            return;
        }
        let yaw = self.rng.range(0, 360) as f64;
        let id = self.next_drop;
        self.spawn_mob(mk::TAMA_MUSHI, from, 0.0, mk::max_hp(mk::TAMA_MUSHI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.yaw = yaw.to_radians();
        }
    }

}

impl crate::tour::Tour<'_> {
    /// Le yurei sans cible chasse la tama-mushi la plus proche qu'il voit.
    pub(super) fn yurei_hunt(&mut self, m: &mut Mob, scene: &compagnons::Scene, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.tama.hit_cd -= 1;
        let eye = m.pos + Vec3::Y * 2.55;
        let prey = scene
            .bodies
            .iter()
            .filter(|b| b.kind == mk::TAMA_MUSHI && b.pos.distance(m.pos) <= SIGHT)
            .filter(|b| shared::path::sees(&self.srv.world, eye, b.pos + Vec3::Y * b.h * 0.5))
            .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))?;
        let flat = Vec3::new(prey.pos.x - m.pos.x, 0.0, prey.pos.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        let hw = mk::size(m.kind).0;
        let want = if flat.length() > hw + prey.hw + 0.3 { steer(&self.srv.world, m, prey.pos, speed, self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
        if flat.length() < hw + prey.hw + 0.8 && (prey.pos.y - m.pos.y).abs() < 2.0 && m.tama.hit_cd <= 0 {
            m.tama.hit_cd = HIT_CD;
            acts.push(Act::Hack(prey.id, m.melee(), dir * 4.0 + Vec3::Y * 2.0, m.id));
        }
        Some((want, Some(dir)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    /// D13a : la tama-mushi nait d'une perle une fois sur vingt, mord, s'en va passe 2400 ticks ; le yurei la chasse.
    #[test]
    fn the_tama_mushi_comes_from_pearls_and_the_yurei_hunts_it() {
        let s = mk::sheet(mk::TAMA_MUSHI);
        assert_eq!((s.hp, s.melee, s.size), (8.0, 2.0, (0.2, 0.3)));
        assert!(mk::hostile(mk::TAMA_MUSHI) && crate::arthropod(mk::TAMA_MUSHI));
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv);
        let at = Vec3::new(0.5, y, 0.5);
        for _ in 0..2000 {
            srv.pearl_mite(at);
        }
        let n = srv.mobs.iter().filter(|m| m.kind == mk::TAMA_MUSHI).count();
        assert!((60..150).contains(&n), "{n}");
        srv.mobs.clear();
        // Elle s'en va passe sa vie.
        srv.spawn_mob(mk::TAMA_MUSHI, at, 0.0, 8.0);
        srv.mobs[0].tama.life = LIFE - 1;
        srv.tick += 1;
        srv.tick_mobs();
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::TAMA_MUSHI && !m.dead));
        // Le yurei la voit et la tue.
        srv.mobs.clear();
        srv.spawn_mob(mk::TAMA_MUSHI, at + Vec3::new(6.0, 0.0, 0.0), 0.0, 8.0);
        srv.spawn_mob(mk::SHADE, at, 0.0, 40.0);
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.kind == mk::TAMA_MUSHI && m.hp > 0.0) {
                break;
            }
        }
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::TAMA_MUSHI && m.hp > 0.0));
    }
}

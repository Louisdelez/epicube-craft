//! Le yamauba, la sorciere des montagnes (la Witch de Minecraft 26.3) :
//! - 26 PV ; elle tient sa cible a 10 blocs et lui jette une fiole eclatante toutes les 60 ticks (RangedAttackGoal 1,0,
//!   60, 10) : de lenteur si la cible est a 8 blocs ou plus, de poison si elle a 8 PV ou plus, de faiblesse une fois
//!   sur quatre a 3 blocs ou moins, sinon de degats (Witch.performRangedAttack) ;
//! - elle boit : de respiration sous l'eau (15 %, les yeux dans l'eau), de resistance au feu (15 %, en feu), de soin
//!   (5 %, blessee), de rapidite (50 %, sa cible a plus de 11 blocs) ; 32 ticks a boire, a 75 % de sa vitesse, sans
//!   rien jeter (Witch.aiStep) ;
//! - la magie (fioles, poison) ne lui fait que 15 % de ses degats ;
//! - elle laisse 1 a 3 tirages : mousse lumineuse, kuromitsu, poudre de reiseki, oeil d'araignee, tokkuri, spores
//!   (0 a 2 chacun, plus Butin), ou des baguettes (deux fois plus souvent) ;
//! - le villageois frappe par la foudre devient yamauba (Villager.thunderHit), sauf en paisible.
use super::*;
use shared::potion as pot;

/// La duree d'une gorgee (une fiole se boit en 32 ticks).
const DRINK: i32 = 32;
/// La portee et le rythme de ses jets.
const RANGE: f64 = 10.0;
const EVERY: i32 = 60;

/// Ce qu'elle porte de plus qu'une autre creature.
#[derive(Clone, Copy, Default)]
pub(crate) struct Yama {
    /// La fiole qu'elle boit, et les ticks qui restent.
    pub(crate) drink: Option<(pot::Potion, i32)>,
    /// Ses effets : rapidite, resistance au feu, respiration (ticks).
    pub(crate) speed_t: i32,
    pub(crate) fire_t: i32,
    pub(crate) breath_t: i32,
    /// Depuis combien de ticks elle voit sa cible, et le compte avant son prochain jet.
    see: i32,
    throw: Option<i32>,
    /// G9 : les ticks avant de pouvoir soigner un autre assaillant (NearestHealableRaiderTargetGoal : 200).
    heal_cd: i32,
}

/// La portee de ses soins : sa portee de suivi (16 blocs).
const HEAL_RANGE: f64 = 16.0;

/// La fiole qu'elle jette, selon sa cible (distance a plat, PV, effets deja portes).
pub(crate) fn pick_throw(dist: f64, hp: f64, slowed: bool, poisoned: bool, weak: bool, rng: &mut Rng) -> pot::Potion {
    if dist >= 8.0 && !slowed {
        pot::SLOWNESS
    } else if hp >= 8.0 && !poisoned {
        pot::POISON
    } else if dist <= 3.0 && !weak && rng.d() < 0.25 {
        pot::WEAKNESS
    } else {
        pot::HARMING
    }
}

/// Son butin : 1 a 3 tirages.
pub(crate) fn loot(looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = Vec::new();
    for _ in 0..rng.range(1, 4) {
        let pick = rng.range(0, 8);
        let id = match pick {
            0 => shared::blocks::GLOW_MOSS as shared::items::Id,
            1 => items::KUROMITSU,
            2 => items::VOLT_DUST,
            3 => items::SPIDER_EYE,
            4 => items::TOKKURI,
            5 => items::SPORE,
            _ => items::STICK,
        };
        let n = rng.range(0, 3) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
        if n > 0 {
            out.push(Stack::new(id, n as u8));
        }
    }
    out
}

impl Server {
    /// La foudre sur un villageois : il devient yamauba (pas en paisible).
    pub(crate) fn villager_struck(&mut self, ids: &[u32]) {
        if self.rules.difficulty == shared::rules::PEACEFUL {
            return;
        }
        for id in ids {
            let Some(i) = self.mobs.iter().position(|m| m.id == *id && m.kind == mk::VILLAGER) else { continue };
            let (pos, yaw) = (self.mobs[i].pos, self.mobs[i].yaw);
            self.mobs.swap_remove(i);
            self.broadcast(ServerMsg::MobRemove { id: *id }, None);
            let witch = self.next_drop;
            self.spawn_mob(mk::YAMAUBA, pos, 0.0, mk::max_hp(mk::YAMAUBA));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == witch) {
                (m.yaw, m.pet.kept) = (yaw, true);
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// G9 : pendant un raid, sans joueur a viser, elle soigne l'assaillant blesse le plus proche qu'elle voit
    /// (NearestHealableRaiderTargetGoal, puis Witch.performRangedAttack : soin s'il n'a plus que 4 PV, sinon
    /// regeneration), puis attend 200 ticks.
    pub(super) fn yama_heal(&mut self, m: &mut Mob, hurt: &[(u32, Vec3, f64)], acts: &mut Vec<Act>) {
        m.yama.heal_cd = (m.yama.heal_cd - 1).max(0);
        if m.raid.is_none() || m.target.is_some() || m.yama.heal_cd > 0 || m.yama.drink.is_some() {
            return;
        }
        let eye = m.pos + Vec3::Y * (m.dims().1 - 0.1);
        let Some(&(_, at, hp)) = hurt
            .iter()
            .filter(|(id, p, _)| *id != m.id && p.distance(m.pos) <= HEAL_RANGE && shared::path::sees(&self.srv.world, eye, *p + Vec3::Y))
            .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
        else {
            return;
        };
        m.yama.heal_cd = 200;
        let potion = if hp <= 4.0 { pot::HEALING } else { pot::REGENERATION };
        let flat = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).length();
        let mut aim = Vec3::new(at.x - m.pos.x, at.y + 1.62 - 1.1 - m.pos.y, at.z - m.pos.z);
        aim.y += flat * 0.2;
        m.yaw = aim.x.atan2(aim.z);
        acts.push(Act::Brew(eye, aim.normalize_or_zero() * 15.0, potion, m.id));
        self.sound(cell(m.pos), shared::proto::sound::YAMAUBA, 1);
    }

    /// Witch.aiStep : elle choisit une fiole a boire, ou finit celle qu'elle boit. Renvoie le facteur de sa vitesse.
    pub(super) fn yama_step(&mut self, m: &mut Mob, target: Option<Vec3>) -> f64 {
        let y = &mut m.yama;
        y.speed_t = (y.speed_t - 1).max(0);
        y.fire_t = (y.fire_t - 1).max(0);
        y.breath_t = (y.breath_t - 1).max(0);
        if y.fire_t > 0 {
            m.fire = 0;
            m.burn_t = 0.0;
        }
        if let Some((potion, t)) = y.drink {
            if t <= 0 {
                y.drink = None;
                m.hand = None;
                for e in pot::effects(potion) {
                    match e.kind {
                        shared::effects::INSTANT_HEALTH => m.hp = (m.hp + 4.0 * 2f64.powf(e.amp as f64)).min(m.max_hp()),
                        shared::effects::SPEED => m.yama.speed_t = m.yama.speed_t.max(e.ticks),
                        shared::effects::FIRE_RESISTANCE => m.yama.fire_t = m.yama.fire_t.max(e.ticks),
                        shared::effects::WATER_BREATHING => m.yama.breath_t = m.yama.breath_t.max(e.ticks),
                        _ => {}
                    }
                }
            } else {
                y.drink = Some((potion, t - 1));
            }
        } else {
            let (_, h) = m.dims();
            let eyes = cell(m.pos + Vec3::Y * (h * 0.85));
            let wet = self.srv.world.get(eyes).is_some_and(|(b, _)| b == WATER);
            let far = target.is_some_and(|t| t.distance_squared(m.pos) > 121.0);
            let choice = if self.rng.d() < 0.15 && wet && m.yama.breath_t == 0 {
                Some(pot::WATER_BREATHING)
            } else if self.rng.d() < 0.15 && m.fire > 0 && m.yama.fire_t == 0 {
                Some(pot::FIRE_RESISTANCE)
            } else if self.rng.d() < 0.05 && m.hp < m.max_hp() {
                Some(pot::HEALING)
            } else if self.rng.d() < 0.5 && far && m.yama.speed_t == 0 {
                Some(pot::SWIFTNESS)
            } else {
                None
            };
            if let Some(p) = choice {
                m.yama.drink = Some((p, DRINK));
                m.hand = Some(pot::stack(items::POTION, p));
                self.sound(cell(m.pos), shared::proto::sound::YAMAUBA, 0);
            }
        }
        // En buvant, son attribut perd 0,25 et tombe a 0 : elle s'arrete ; la rapidite I lui donne 20 % d'attribut,
        // soit 44 % de pas (voir `mk::pace`).
        let mut k = if m.yama.drink.is_some() { 0.0 } else { 1.0 };
        if m.yama.speed_t > 0 {
            k *= mk::pace(1.2);
        }
        k
    }

    /// RangedAttackGoal : elle approche tant qu'elle est a plus de 10 blocs ou ne voit pas sa cible depuis 5 ticks,
    /// et jette une fiole toutes les 60 ticks si elle la voit (pas en buvant). Renvoie sa vitesse voulue.
    pub(super) fn yama_throw(&mut self, m: &mut Mob, pid: u32, ppos: Vec3, speed: f64, difficulty: u8, paths: &mut u32, acts: &mut Vec<Act>) -> Vec3 {
        let dist = ppos.distance(m.pos);
        let seen = m.unseen == 0;
        m.yama.see = if seen { m.yama.see.max(0) + 1 } else { m.yama.see.min(0) - 1 };
        let want = if dist <= RANGE && m.yama.see >= 5 { Vec3::ZERO } else { steer(&self.srv.world, m, ppos, speed, difficulty, &mut self.rng, paths) };
        let t = m.yama.throw.unwrap_or(-1) - 1;
        m.yama.throw = Some(t);
        if t == 0 {
            if !seen {
                return want;
            }
            m.yama.throw = Some(EVERY);
            if m.yama.drink.is_some() {
                return want;
            }
            let Some(c) = self.srv.clients.get(&pid) else { return want };
            let (slowed, poisoned, weak) = (c.effects.get(shared::effects::SLOWNESS).is_some(), c.effects.get(shared::effects::POISON).is_some(), c.effects.get(shared::effects::WEAKNESS).is_some());
            let flat = Vec3::new(ppos.x - m.pos.x, 0.0, ppos.z - m.pos.z).length();
            let potion = pick_throw(dist, c.hp, slowed, poisoned, weak, &mut self.rng);
            // ThrownPotion.shoot : vers les yeux de la cible moins 1,1, releve de 0,2 par bloc, a 0,75 bloc par tick,
            // un jeu de 8.
            let from = m.pos + Vec3::Y * (m.dims().1 - 0.1);
            let mut aim = Vec3::new(ppos.x - m.pos.x, ppos.y + 1.62 - 1.1 - m.pos.y, ppos.z - m.pos.z);
            aim.y += flat * 0.2;
            let spread = 0.0172275 * 8.0;
            let noise = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * spread;
            acts.push(Act::Brew(from, (aim.normalize_or_zero() + noise).normalize_or_zero() * 15.0, potion, m.id));
            self.sound(cell(m.pos), shared::proto::sound::YAMAUBA, 1);
        } else if t < 0 {
            m.yama.throw = Some(EVERY);
        }
        want
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D10i : le choix des fioles, les gorgees, les jets, la resistance a la magie, le butin, la foudre.
    #[test]
    fn the_yamauba_throws_drinks_and_resists() {
        let mut rng = Rng::new(1);
        assert_eq!(pick_throw(9.0, 20.0, false, false, false, &mut rng), pot::SLOWNESS);
        assert_eq!(pick_throw(9.0, 20.0, true, false, false, &mut rng), pot::POISON);
        assert_eq!(pick_throw(5.0, 6.0, true, true, false, &mut rng), pot::HARMING);
        let weak = (0..4000).filter(|_| pick_throw(2.0, 6.0, false, true, false, &mut rng) == pot::WEAKNESS).count();
        assert!((850..1150).contains(&weak), "{weak}");
        // Le butin : 1 a 3 tirages, des baguettes deux fois plus souvent.
        let (mut sticks, mut moss) = (0, 0);
        for _ in 0..20_000 {
            for st in loot(0, &mut rng) {
                assert!(st.n <= 2);
                sticks += (st.id == items::STICK) as u32;
                moss += (st.id == shared::blocks::GLOW_MOSS as shared::items::Id) as u32;
            }
        }
        assert!((sticks as f64 / moss as f64 - 2.0).abs() < 0.2, "{sticks} {moss}");
        assert_eq!(mk::max_hp(mk::YAMAUBA), 26.0);

        let mut srv = Server::new(5, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 30;
        for dz in -8..=30 {
            for dx in -8..=24 {
                for dy in -2..=10 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        let yf = y as f64;
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, yf, 17.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.time = 0.75;
        // Blessee, elle finit par boire une fiole de soin : 32 ticks, a 75 % de sa vitesse, puis 4 PV de plus.
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMAUBA, Vec3::new(8.5, yf, 8.5), 0.0, 26.0);
        let i = srv.mobs.iter().position(|m| m.id == id).unwrap();
        let mut m = srv.mobs.swap_remove(i);
        m.hp = 10.0;
        let mut drank = None;
        for t in 0..400 {
            let k = srv.en_tour(0, |t| t.yama_step(&mut m, None));
            if m.yama.drink.is_some() && drank.is_none() {
                drank = Some(t);
                assert_eq!(k, 0.0);
                assert_eq!(m.hand.map(|s| s.id), Some(items::POTION));
            }
            if drank.is_some() && m.yama.drink.is_none() {
                break;
            }
        }
        assert!(drank.is_some() && m.hp == 14.0 && m.hand.is_none(), "{drank:?} {}", m.hp);
        // Sa cible loin : de la rapidite (3 min), 20 % plus vite.
        m.hp = 26.0;
        for _ in 0..200 {
            srv.en_tour(0, |t| t.yama_step(&mut m, Some(Vec3::new(8.5, yf, 30.5))));
            if m.yama.speed_t > 0 {
                break;
            }
        }
        assert!(m.yama.speed_t > 3500 && srv.en_tour(0, |t| t.yama_step(&mut m, None)) > 1.19);
        // Les jets : toutes les 60 ticks, une fiole de lenteur sur la cible a 9 blocs.
        let (mut acts, mut paths, mut throws) = (Vec::new(), 8, Vec::new());
        m.target = Some(1);
        for t in 0..200 {
            let n = acts.len();
            srv.en_tour(0, |t| t.yama_throw(&mut m, 1, Vec3::new(8.5, yf, 17.5), 2.0, 2, &mut paths, &mut acts));
            if acts.len() > n {
                throws.push(t);
            }
        }
        assert_eq!(throws, vec![60, 120, 180]);
        assert!(matches!(acts[0], Act::Brew(_, v, p, _) if p == pot::SLOWNESS && v.z > 5.0));
        // La magie : 15 % des degats d'une fiole.
        srv.mobs.push(m);
        srv.mob_effect(id, shared::effects::Effect::new(shared::effects::INSTANT_DAMAGE, 1, 1), 1.0);
        let hp = srv.mobs.iter().find(|m| m.id == id).unwrap().hp;
        assert!((hp - (26.0 - 12.0 * 0.15)).abs() < 1e-9, "{hp}");
        // La foudre change le villageois en yamauba.
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(4.5, yf, 4.5), 0.0, 20.0);
        srv.villager_struck(&[v]);
        assert!(srv.mobs.iter().all(|m| m.kind != mk::VILLAGER));
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::YAMAUBA).count(), 2);
    }
}

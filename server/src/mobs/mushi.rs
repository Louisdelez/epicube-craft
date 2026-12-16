//! L'ishi-mushi, le ver de pierre (le Silverfish de Minecraft 26.3, InfestedBlock, InfestedMobEffect) :
//! - 8 PV, 0,4 bloc de large sur 0,3, une morsure de 1 ; il chasse le joueur, et frappe ou non le jour ;
//! - frappe par une creature ou par la magie, il reveille ses freres une seconde plus tard
//!   (SilverfishWakeUpFriendsGoal) : il fouille les pierres a 10 blocs autour de lui et 5 en hauteur, des plus
//!   proches aux plus lointaines ; chaque pierre a ishi-mushi trouvee se brise et libere son ver (sans la regle
//!   `mobGriefing`, elle redevient sa pierre, sans ver), et la fouille s'arrete une fois sur deux ;
//! - frappe, il appelle aussi les ishi-mushi alentour contre qui l'a frappe (HurtByTargetGoal.setAlertOthers) ;
//! - oisif et sans proie, il se glisse dans la pierre voisine, une chance sur dix par tick
//!   (SilverfishMergeWithStoneGoal) : elle devient pierre a ishi-mushi (pas sans la regle `mobGriefing`) ;
//! - une pierre a ishi-mushi cassee sans Toucher de soie libere son ver, si la regle `doTileDrops` le permet ;
//! - l'effet Mushi-tsuki (infested) : chaque blessure a une chance sur dix de faire sortir un ou deux ishi-mushi.
use super::*;

/// Ce que l'ishi-mushi porte en plus.
#[derive(Clone, Copy, Default)]
pub(crate) struct Mushi {
    /// Les ticks avant qu'il ne reveille ses freres (0 : rien a faire).
    pub(crate) call: i32,
}

/// Le delai avant le reveil (adjustedTickDelay(20)).
const CALL: i32 = 20;

/// Les ecarts de la fouille : 0, 1, -1, 2, -2... jusqu'a `n` (l'ordre de Minecraft).
fn spiral(n: i32) -> impl Iterator<Item = i32> {
    (0..=2 * n).map(|k| if k % 2 == 1 { k / 2 + 1 } else { -(k / 2) })
}

/// Les six voisins d'une case.
const SIDES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

impl Mob {
    /// Frappe : il reveillera ses freres.
    pub(crate) fn mushi_hurt(&mut self) {
        if self.kind == mk::ISHI_MUSHI && self.mushi.call == 0 {
            self.mushi.call = CALL;
        }
    }
}

impl Server {
    /// L'ishi-mushi entre dans la pierre `p` : elle devient pierre a ishi-mushi.
    pub(super) fn mushi_merge(&mut self, p: [i32; 3]) {
        if let Some(i) = self.world.get(p).and_then(|(b, _)| shared::mushi::infested(b)) {
            self.world.set(p, i, 0);
        }
    }

    /// Le reveil : les pierres a ishi-mushi autour de `at` se brisent et liberent leurs vers, la fouille s'arretant une
    /// fois sur deux apres chacune.
    pub(super) fn mushi_wake(&mut self, at: [i32; 3]) {
        let griefing = self.game.on(shared::gamerules::MOB_GRIEFING);
        for dy in spiral(5) {
            for dx in spiral(10) {
                for dz in spiral(10) {
                    let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                    let Some(host) = self.world.get(p).and_then(|(b, _)| shared::mushi::host(b)) else { continue };
                    if griefing {
                        self.break_block(p, true);
                    } else {
                        self.world.set(p, host, 0);
                    }
                    if self.rng.range(0, 2) == 0 {
                        return;
                    }
                }
            }
        }
    }

    /// La pierre a ishi-mushi `p` vient de se briser : son ver en sort (InfestedBlock.spawnInfestation).
    pub(crate) fn mushi_release(&mut self, p: [i32; 3]) {
        let yaw = self.rng.d() * std::f64::consts::TAU;
        self.spawn_mob(mk::ISHI_MUSHI, Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5), 0.0, mk::max_hp(mk::ISHI_MUSHI));
        if let Some(m) = self.mobs.last_mut().filter(|m| m.kind == mk::ISHI_MUSHI) {
            m.yaw = yaw;
        }
    }

    /// Le joueur `id`, sous Mushi-tsuki, vient d'etre blesse : une fois sur dix, un ou deux ishi-mushi sortent de lui
    /// et s'ecartent (InfestedMobEffect.onMobHurt : a mi-hauteur, lances a 0,3 bloc par tick).
    pub(crate) fn mushi_infested_hurt(&mut self, id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if c.effects.get(shared::effects::INFESTED).is_none() || self.rng.d() > 0.1 {
            return;
        }
        let (at, yaw) = (Vec3::from(c.pos) + Vec3::Y * 0.9, c.yaw as f64);
        for _ in 0..self.rng.range(1, 3) {
            let a = yaw + (self.rng.d() - 0.5) * std::f64::consts::PI;
            let id = self.next_drop;
            self.spawn_mob(mk::ISHI_MUSHI, at, 0.0, mk::max_hp(mk::ISHI_MUSHI));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.vel = Vec3::new(-a.sin(), 0.0, a.cos()) * 6.0;
                m.yaw = a;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'ishi-mushi : le reveil attendu, ou la pierre ou se glisser.
    pub(super) fn mushi_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.kind != mk::ISHI_MUSHI || m.hp <= 0.0 {
            return;
        }
        if m.mushi.call > 0 {
            m.mushi.call -= 1;
            if m.mushi.call == 0 {
                acts.push(Act::Wake(cell(m.pos)));
            }
        }
        // Sans proie, a l'arret, au sol : une chance sur dix de se glisser dans la pierre d'un cote tire au hasard.
        if m.target.is_some() || m.wander != Vec3::ZERO || !m.on_ground || !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        if self.rng.range(0, 10) != 0 {
            return;
        }
        let d = SIDES[self.rng.range(0, 6) as usize];
        let base = cell(m.pos + Vec3::Y * 0.5);
        let p = [base[0] + d[0], base[1] + d[1], base[2] + d[2]];
        if self.srv.world.get(p).is_some_and(|(b, _)| shared::mushi::infested(b).is_some()) {
            m.dead = true;
            acts.push(Act::Infest(p));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_search_goes_from_near_to_far() {
        assert_eq!(spiral(2).collect::<Vec<_>>(), vec![0, 1, -1, 2, -2]);
        assert_eq!(spiral(10).count(), 21);
        assert_eq!((mk::max_hp(mk::ISHI_MUSHI), mk::size(mk::ISHI_MUSHI), mk::melee(mk::ISHI_MUSHI)), (8.0, (0.2, 0.3), 1.0));
        assert!(mk::hostile(mk::ISHI_MUSHI) && crate::arthropod(mk::ISHI_MUSHI));
    }
}

#[cfg(test)]
mod world_tests {
    use super::*;

    fn ground(srv: &mut Server) -> i32 {
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -16..=24 {
            for dx in -16..=24 {
                for dy in -2..=20 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        y
    }

    fn mushi(srv: &Server) -> usize {
        srv.mobs.iter().filter(|m| m.kind == mk::ISHI_MUSHI && !m.dead).count()
    }

    /// D10j : la pierre cassee libere son ver, sauf au Toucher de soie ; frappe, il reveille ses freres ; oisif, il se
    /// glisse dans la pierre.
    #[test]
    fn the_ishi_mushi_hides_wakes_and_bursts_out() {
        let mut srv = Server::new(17, None);
        srv.spawning = false;
        let y = ground(&mut srv);
        let stone = shared::mushi::infested(STONE).unwrap();
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 20.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        // Cassee : rien a ramasser, un ver.
        srv.world.set([4, y, 4], stone, 0);
        let drops = srv.drops.len();
        srv.break_block([4, y, 4], true);
        assert_eq!((mushi(&srv), srv.drops.len()), (1, drops));
        // Au Toucher de soie : la pierre, sans ver.
        srv.world.set([5, y, 4], stone, 0);
        srv.dig_ench = shared::ench::Ench::NONE.with(shared::ench::SILK_TOUCH, 1);
        srv.break_block([5, y, 4], true);
        srv.dig_ench = shared::ench::Ench::NONE;
        assert_eq!(mushi(&srv), 1);
        assert!(srv.drops[drops..].iter().any(|d| d.stack == Stack::new(STONE, 1)));
        // Sans la regle doTileDrops : pas de ver.
        srv.world.set([6, y, 4], stone, 0);
        srv.game.set(shared::gamerules::BLOCK_DROPS, "faux").unwrap();
        srv.break_block([6, y, 4], true);
        srv.game.set(shared::gamerules::BLOCK_DROPS, "vrai").unwrap();
        assert_eq!(mushi(&srv), 1);
        srv.mobs.clear();

        // Le reveil : une seconde apres le coup, les pierres alentour se brisent (une fois sur deux on s'arrete).
        let id = srv.next_drop;
        srv.spawn_mob(mk::ISHI_MUSHI, Vec3::new(8.5, y as f64, 8.5), 0.0, 8.0);
        for k in 0..6 {
            srv.world.set([6 + k, y - 1, 10], stone, 0);
        }
        srv.monster_struck(id, 1);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).map(|m| (m.target, m.mushi.call)), Some((Some(1), CALL)));
        for _ in 0..CALL {
            srv.tick_mobs();
        }
        let woken = mushi(&srv) - 1;
        let left = (0..6).filter(|k| srv.world.get([6 + k, y - 1, 10]).is_some_and(|(b, _)| b == stone)).count();
        assert!(woken >= 1 && woken + left == 6, "{woken} {left}");
        srv.mobs.clear();

        // Oisif, il se glisse dans la pierre sous lui : il disparait, la pierre devient sienne.
        srv.world.set([8, y - 1, 16], STONE, 0);
        let id = srv.next_drop;
        srv.spawn_mob(mk::ISHI_MUSHI, Vec3::new(8.5, y as f64, 16.5), 0.0, 8.0);
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y as f64, 60.5];
        let mut merged = false;
        for _ in 0..2000 {
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                (m.wander, m.timer, m.target) = (Vec3::ZERO, 10.0, None);
                m.pos = Vec3::new(8.5, y as f64, 16.5);
            }
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.id == id) {
                merged = true;
                break;
            }
        }
        assert!(merged);
        assert!((-1..=1).any(|d| [[8 + d, y - 1, 16], [8, y - 1, 16 + d]].iter().any(|p| srv.world.get(*p).is_some_and(|(b, _)| shared::mushi::is(b)))));
    }
}

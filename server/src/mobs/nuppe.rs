//! Le nuppeppo, l'amas de chair qui saute (le Slime de Minecraft 26.3) :
//! - il nait de taille 1, 2 ou 4 (un tiers chacune, la difficulte locale grossit les petits), a le carre de sa taille
//!   en PV, frappe de sa taille (pas la taille 1), va a 0,2 + 0,1 x taille, et sa boite fait 0,52 x taille ;
//! - il n'avance qu'en sautant : au sol, il attend 10 a 29 ticks (trois fois moins quand il chasse) puis bondit droit
//!   devant ; sans proie, il change de cap toutes les 40 a 99 ticks (SlimeMoveControl, SlimeRandomDirectionGoal) ;
//! - il frappe qui le touche, au plus tous les dix ticks (Slime.playerTouch, dealDamage) ;
//! - a sa mort, s'il est plus grand que 1, il se divise en 2 a 4 nuppeppo de taille moitie (Slime.remove) ;
//! - le plus petit laisse 0 a 2 mochi (la boule de slime ; plus 0 a 1 par niveau de Butin) ; il rapporte sa taille
//!   en experience ;
//! - il nait dans les marais, entre 13 blocs sous la mer et 7 au-dessus, la nuit selon la lune, dans le noir ; et
//!   partout sous la mer moins 23, dans un chunk sur dix (les chunks a nuppeppo), une fois sur dix
//!   (Slime.checkSlimeSpawnRules).
use super::*;
use shared::mobs::nuppe;

impl Mob {
    /// Sa boite : demi-largeur et hauteur (celle du nuppeppo suit sa taille).
    pub(crate) fn dims(&self) -> (f64, f64) {
        if self.kind == mk::NUPPEPPO {
            nuppe::dims(self.size.max(1))
        } else {
            mk::size(self.kind)
        }
    }
}

/// Un chunk a nuppeppo : un sur dix, d'apres la graine du monde.
pub(crate) fn nuppe_chunk(seed: u32, cx: i32, cz: i32) -> bool {
    shared::util::hash(cx, 987_234_911, cz, seed ^ 0x3AD1_F0B7).is_multiple_of(10)
}

/// Ce que laisse le plus petit : 0 a 2 mochi, plus 0 a 1 par niveau de Butin.
pub(crate) fn loot(size: u8, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if size > 1 {
        return Vec::new();
    }
    let n = rng.range(0, 3) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::MOCHI, n as u8)).into_iter().collect()
}

/// Ce que les joueurs voient d'un nuppeppo : sa taille.
pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::NUPPEPPO || m.pet.shown == m.size as i16 {
        return None;
    }
    m.pet.shown = m.size as i16;
    Some(m.size as i16)
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::NUPPEPPO).then_some(m.size.max(1) as i16)
}

impl Server {
    /// La taille de naissance : 1, 2 ou 4 ; une fois sur deux x le multiplicateur, la petite taille tiree grossit.
    pub(crate) fn nuppe_finalize(&mut self, id: u32) {
        let special = self.special_multiplier();
        let mut i = self.rng.range(0, 3);
        if i < 2 && self.rng.d() < 0.5 * special {
            i += 1;
        }
        self.set_nuppe_size(id, 1 << i);
    }

    pub(crate) fn set_nuppe_size(&mut self, id: u32, size: u8) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::NUPPEPPO) {
            m.size = size.max(1);
            m.hp = m.max_hp();
        }
    }

    /// Ses bonds : au sol il attend, puis saute droit devant ; il frappe qui le touche.
    pub(super) fn nuppe_hop(&mut self, m: &mut Mob, prey: Option<(u32, Vec3)>, want: &mut Vec3, face: &mut Option<Vec3>, acts: &mut Vec<Act>) {
        let size = m.size.max(1);
        let speed = nuppe::speed(size) * if m.slow_t > 0.0 { 0.4 } else { 1.0 };
        // Son cap : vers sa proie, sinon au hasard, renouvele toutes les 40 a 99 ticks.
        let dir = match prey {
            Some((_, at)) => Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z).normalize_or_zero(),
            None => {
                m.phase_t -= DT;
                if m.phase_t <= 0.0 {
                    m.phase_t = (40 + self.rng.range(0, 60)) as f64 / 20.0;
                    m.yaw = self.rng.d() * std::f64::consts::TAU;
                }
                Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos())
            }
        };
        *face = Some(dir);
        if m.on_ground {
            if m.hop > 0 {
                m.hop -= 1;
                *want = Vec3::ZERO;
            } else {
                m.hop = 10 + self.rng.range(0, 20);
                if prey.is_some() {
                    m.hop /= 3;
                }
                m.vel.y = 8.4;
                *want = dir * speed;
                self.sound(cell(m.pos), shared::proto::sound::NUPPE, size);
            }
        } else {
            *want = dir * speed;
        }
        // Le contact : sa taille en degats, tous les dix ticks au plus.
        let Some((pid, at)) = prey else { return };
        let (hw, h) = m.dims();
        let d = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
        if nuppe::damage(size) > 0.0 && m.atk_cd <= 0.0 && d.length() < hw + 0.3 + 0.83 && at.y < m.pos.y + h && at.y + 1.8 > m.pos.y && m.unseen == 0 {
            m.atk_cd = 0.5;
            acts.push(Act::Hurt(pid, nuppe::damage(size), d.normalize_or_zero() * 7.0 + Vec3::Y * 4.5, m.id));
        }
    }

    /// Sa mort : 2 a 4 nuppeppo de taille moitie, en carre autour de lui.
    pub(crate) fn nuppe_split(&mut self, at: Vec3, size: u8, target: Option<u32>) {
        if size <= 1 {
            return;
        }
        let half = size / 2;
        let f = size as f64 / 4.0;
        let n = 2 + self.rng.range(0, 3);
        for l in 0..n {
            let off = Vec3::new(((l % 2) as f64 - 0.5) * f, 0.5, ((l / 2) as f64 - 0.5) * f);
            let id = self.next_drop;
            self.spawn_mob(mk::NUPPEPPO, at + off, 0.0, nuppe::hp(half));
            self.set_nuppe_size(id, half);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yaw = self.rng.d() * std::f64::consts::TAU;
                m.target = target;
            }
        }
    }

    /// Slime.checkSlimeSpawnRules : les marais au clair de lune, ou les chunks a nuppeppo en profondeur.
    pub(crate) fn nuppe_spawn_rule(&mut self, p: [i32; 3], swamp: bool) -> bool {
        if self.rules.difficulty == shared::rules::PEACEFUL {
            return false;
        }
        let sea = shared::chunk::SEA;
        if swamp && p[1] > sea - 13 && p[1] < sea + 7 && self.rng.d() < 0.5 && self.rng.d() < self.moon_brightness() {
            let (sky, block) = self.light_levels(p, true, 0);
            if sky.saturating_sub(self.sky_darken()).max(block) <= self.rng.range(0, 8) as u8 {
                return true;
            }
        }
        p[1] < sea - 23 && nuppe_chunk(self.world.seed, p[0] >> 4, p[2] >> 4) && self.rng.range(0, 10) == 0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D10h : tailles, bonds, contact, division, gelee, naissance.
    #[test]
    fn the_nuppeppo_hops_hits_and_splits() {
        assert_eq!((nuppe::hp(4), nuppe::damage(1), nuppe::damage(2), nuppe::dims(4)), (16.0, 0.0, 2.0, (1.04, 2.08)));
        let mut srv = Server::new(9, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 30;
        for dz in -8..=24 {
            for dx in -8..=24 {
                for dy in -2..=10 {
                    srv.world.set([dx, y + dy, dz], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        let yf = y as f64;
        // Les tailles de naissance : 1, 2 et 4, un tiers chacune au plus bas de la difficulte locale.
        let mut sizes = [0u32; 5];
        for _ in 0..3000 {
            let id = srv.next_drop;
            srv.spawn_mob(mk::NUPPEPPO, Vec3::new(8.5, yf, 8.5), 0.0, 1.0);
            srv.monster_finalize(id);
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            assert_eq!(m.hp, nuppe::hp(m.size));
            sizes[m.size as usize] += 1;
            srv.mobs.clear();
        }
        assert!(sizes[1] > 800 && sizes[2] > 800 && sizes[4] > 800 && sizes[3] == 0, "{sizes:?}");
        // Il n'avance qu'en sautant.
        let id = srv.next_drop;
        srv.spawn_mob(mk::NUPPEPPO, Vec3::new(8.5, yf, 8.5), 0.0, 4.0);
        srv.set_nuppe_size(id, 2);
        let (mut hops, mut was_up, start) = (0, false, Vec3::new(8.5, yf, 8.5));
        for _ in 0..200 {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            let up = m.pos.y > yf + 0.3;
            hops += (up && !was_up) as u32;
            was_up = up;
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!((5..=20).contains(&hops), "{hops} bonds");
        assert!(Vec3::new(m.pos.x - start.x, 0.0, m.pos.z - start.z).length() > 1.0, "il a avance");
        // Au contact d'un joueur, le moyen frappe de 2.
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [m.pos.x, yf, m.pos.z + 0.6]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().target = Some(1);
        let mut hurt = false;
        for _ in 0..40 {
            srv.tick_mobs();
            hurt |= srv.clients[&1].hp < 20.0;
        }
        assert!(hurt, "il frappe au contact");
        // A sa mort, il se divise en 2 a 4 petits.
        srv.mobs.clear();
        srv.clients.clear();
        for _ in 0..30 {
            srv.nuppe_split(Vec3::new(8.5, yf, 8.5), 4, None);
            let n = srv.mobs.len();
            assert!((2..=4).contains(&n) && srv.mobs.iter().all(|m| m.size == 2 && m.hp == 4.0), "{n}");
            srv.mobs.clear();
        }
        srv.nuppe_split(Vec3::new(8.5, yf, 8.5), 1, None);
        assert!(srv.mobs.is_empty());
        // Le mochi : seulement le plus petit.
        let mut rng = Rng::new(2);
        assert!(loot(2, 3, &mut rng).is_empty());
        let n = 30_000;
        let got: u32 = (0..n).map(|_| loot(1, 0, &mut rng).first().map_or(0, |s| s.n as u32)).sum();
        assert!((got as f64 / n as f64 - 1.0).abs() < 0.03, "{got}");
        // La naissance : en profondeur, dans un chunk sur dix seulement.
        let chunks = (0..100).flat_map(|x| (0..100).map(move |z| (x, z))).filter(|(x, z)| nuppe_chunk(9, *x, *z)).count();
        assert!((800..1200).contains(&chunks), "{chunks}");
        let deep = shared::chunk::SEA - 30;
        let (sx, sz) = (0..100).flat_map(|x| (0..100).map(move |z| (x, z))).find(|(x, z)| nuppe_chunk(srv.world.seed, *x, *z)).unwrap();
        let (nx, nz) = (0..100).flat_map(|x| (0..100).map(move |z| (x, z))).find(|(x, z)| !nuppe_chunk(srv.world.seed, *x, *z)).unwrap();
        let tries = 2000;
        let yes = (0..tries).filter(|_| srv.nuppe_spawn_rule([sx * 16, deep, sz * 16], false)).count();
        assert!((140..260).contains(&yes), "{yes}");
        assert!(!(0..tries).any(|_| srv.nuppe_spawn_rule([nx * 16, deep, nz * 16], false)));
        assert!(!(0..tries).any(|_| srv.nuppe_spawn_rule([sx * 16, shared::chunk::SEA, sz * 16], false)), "pas en surface hors des marais");
    }
}

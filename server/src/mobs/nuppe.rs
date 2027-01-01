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
//!
//! Le yogan-nuppeppo, son cousin de lave (le cube de magma, MagmaCube) :
//! - memes tailles, memes PV, meme allure ; 3 d'armure par taille ; il frappe de sa taille plus 2, meme le plus petit ;
//! - il attend quatre fois plus longtemps entre deux bonds, mais bondit plus haut (0,1 bloc par tick et par taille) ;
//! - dans la lave, il remonte et nage (FloatGoal, jumpInLiquid) ; ni le feu ni la lave ne le blessent ;
//! - les deux grands laissent 0 a 1 creme de braise, une fois sur quatre (plus 0 a 1 par niveau de Butin), le petit
//!   rien ; il rapporte sa taille en experience ;
//! - il nait a Yomi, a toute lumiere : les friches (2, par quatre), les deltas de basalte (100, par deux a cinq) et les
//!   forteresses (3, par quatre).
use super::*;
use shared::mobs::nuppe;

impl Mob {
    /// Sa boite : demi-largeur et hauteur (celle du nuppeppo suit sa taille).
    pub(crate) fn dims(&self) -> (f64, f64) {
        if mk::nuppe_kind(self.kind) {
            nuppe::dims(self.size.max(1))
        } else if self.kind == mk::YOROI_KAKE {
            // G23 : le petit yoroi-kake, moitie moins.
            shared::yoroikake::size(self.stand.as_ref().map_or(0, |s| s.look.flags))
        } else if self.kind == mk::ITTAN_MOMEN && self.age < 0.0 {
            // Le petit ittan-momen, a 0,2375 fois l'adulte.
            let (hw, h) = mk::size(self.kind);
            (hw * shared::momen::BABY_SCALE, h * shared::momen::BABY_SCALE)
        } else {
            mk::size(self.espece())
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

/// Ce que laisse le yogan-nuppeppo : les deux grands, 0 a 1 creme de braise une fois sur quatre, plus 0 a 1 par niveau
/// de Butin ; le petit, rien.
pub(crate) fn magma_loot(size: u8, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if size < 2 {
        return Vec::new();
    }
    let n = rng.range(-2, 2) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::EMBER_CREAM, n as u8)).into_iter().collect()
}

/// Ce que les joueurs voient d'un nuppeppo : sa taille.
pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if !mk::nuppe_kind(m.kind) || m.pet.shown == m.size as i16 {
        return None;
    }
    m.pet.shown = m.size as i16;
    Some(m.size as i16)
}

pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    mk::nuppe_kind(m.kind).then_some(m.size.max(1) as i16)
}

impl Server {
    /// La taille de naissance : 1, 2 ou 4 ; une fois sur deux x le multiplicateur, la petite taille tiree grossit.
    pub(crate) fn nuppe_finalize(&mut self, id: u32) {
        let special = self.special_multiplier(self.mob_at(id));
        let mut i = self.rng.range(0, 3);
        if i < 2 && self.rng.d() < 0.5 * special {
            i += 1;
        }
        self.set_nuppe_size(id, 1 << i);
    }

    pub(crate) fn set_nuppe_size(&mut self, id: u32, size: u8) {
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && mk::nuppe_kind(m.kind)) {
            m.size = size.max(1);
            m.hp = m.max_hp();
        }
    }

    /// Sa mort : 2 a 4 nuppeppo (de son genre) de taille moitie, en carre autour de lui.
    pub(crate) fn nuppe_split(&mut self, kind: shared::mobs::Espece, at: Vec3, size: u8, target: Option<u32>) {
        if size <= 1 {
            return;
        }
        let half = size / 2;
        let f = size as f64 / 4.0;
        let n = 2 + self.rng.range(0, 3);
        for l in 0..n {
            let off = Vec3::new(((l % 2) as f64 - 0.5) * f, 0.5, ((l / 2) as f64 - 0.5) * f);
            let id = self.next_drop;
            self.spawn_mob(kind, at + off, 0.0, nuppe::hp(half));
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
        let sea = self.world.graine().sea();
        if swamp && p[1] > sea - 13 && p[1] < sea + 7 && self.rng.d() < 0.5 && self.rng.d() < self.moon_brightness() {
            let (sky, block) = self.light_levels(p, true, 0);
            if sky.saturating_sub(self.sky_darken()).max(block) <= self.rng.range(0, 8) as u8 {
                return true;
            }
        }
        p[1] < sea - 23 && nuppe_chunk(self.world.seed, p[0] >> 4, p[2] >> 4) && self.rng.range(0, 10) == 0
    }

    /// La demo du yogan-nuppeppo : un grand, un moyen et un petit sur la roche de Yomi, au bord d'une mare de lave.
    pub(crate) fn demo_yogan(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -10i32..=10 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..12 {
                    let lava = dy == -1 && (x - 5).abs() <= 2 && (z - 9).abs() <= 2;
                    self.world.set([p[0], o[1] + dy, p[1]], if lava { LAVA } else if dy < 0 { ABYSS_ROCK } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        for (x, z, size) in [(-2.5, 8.0, 4u8), (2.0, 6.5, 2), (-0.2, 5.0, 1)] {
            let id = self.next_drop;
            self.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + z), 0.0, nuppe::hp(size));
            self.set_nuppe_size(id, size);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI;
                m.hop = 1_000_000;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Ses bonds : au sol il attend, puis saute droit devant ; il frappe qui le touche. Le yogan-nuppeppo attend quatre
    /// fois plus, bondit plus haut et frappe plus fort.
    pub(super) fn nuppe_hop(&mut self, m: &mut Mob, prey: Option<(u32, Vec3)>, want: &mut Vec3, face: &mut Option<Vec3>, acts: &mut Vec<Act>) {
        let size = m.size.max(1);
        let magma = m.kind == mk::YOGAN_NUPPE;
        let speed = nuppe::speed(size) * m.fx.speed_factor();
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
                m.hop = (10 + self.rng.range(0, 20)) * if magma { 4 } else { 1 };
                if prey.is_some() {
                    m.hop /= 3;
                }
                m.vel.y = if magma { 8.4 + 2.0 * size as f64 } else { 8.4 } * shared::physics::ELAN;
                *want = dir * speed;
                self.sound(cell(m.pos), if magma { shared::proto::sound::YOGAN_NUPPE } else { shared::proto::sound::NUPPE }, size);
            }
        } else {
            *want = dir * speed;
        }
        // Le contact : sa taille en degats, tous les dix ticks au plus.
        let Some((pid, at)) = prey else { return };
        let (hw, h) = m.dims();
        let d = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
        let damage = if magma { nuppe::magma_damage(size) } else { nuppe::damage(size) };
        if damage > 0.0 && m.atk_cd <= 0.0 && d.length() < hw + 0.3 + 0.83 && at.y < m.pos.y + h && at.y + 1.8 > m.pos.y && m.unseen == 0 {
            m.atk_cd = 0.5;
            acts.push(Act::Hurt(pid, damage, d.normalize_or_zero() * 7.0 + Vec3::Y * 4.5, m.id));
        }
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
        // (Sous la vraie pesanteur, un bond dure.)
        assert!((3..=20).contains(&hops), "{hops} bonds");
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
            srv.nuppe_split(mk::NUPPEPPO, Vec3::new(8.5, yf, 8.5), 4, None);
            let n = srv.mobs.len();
            assert!((2..=4).contains(&n) && srv.mobs.iter().all(|m| m.size == 2 && m.hp == 4.0), "{n}");
            srv.mobs.clear();
        }
        srv.nuppe_split(mk::NUPPEPPO, Vec3::new(8.5, yf, 8.5), 1, None);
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

    /// D12c : le yogan-nuppeppo a l'armure de sa taille, bondit plus rarement et plus haut, frappe meme petit, nage
    /// dans la lave sans s'y bruler, se divise en yogan-nuppeppo et laisse sa creme de braise.
    #[test]
    fn the_yogan_nuppeppo_bounds_high_and_swims_in_lava() {
        assert_eq!((nuppe::magma_damage(1), nuppe::magma_damage(4), nuppe::magma_armor(4)), (3.0, 6.0, 12.0));
        let mut srv = Server::new(9, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let yf = crate::mobs::sanzoku::tests::ground(&mut srv);
        let y = yf as i32;
        // Sa taille a la naissance, ses PV et son armure.
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(8.5, yf, 8.5), 0.0, 1.0);
        srv.monster_finalize(id);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(matches!(m.size, 1 | 2 | 4) && m.hp == nuppe::hp(m.size));
        srv.set_nuppe_size(id, 4);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!((m.hp, m.dims(), montures::defense(&srv.world, m).0), (16.0, (1.04, 2.08), 12.0));
        srv.mobs.clear();
        // Ses bonds : rares (40 a 116 ticks au sol), mais hauts.
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(8.5, yf, 8.5), 0.0, 4.0);
        srv.set_nuppe_size(id, 2);
        let (mut hops, mut was_up, mut top) = (0, false, yf);
        for _ in 0..600 {
            srv.tick += 1;
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
            let up = m.pos.y > yf + 0.3;
            hops += (up && !was_up) as u32;
            was_up = up;
            top = top.max(m.pos.y);
        }
        assert!((4..=13).contains(&hops), "{hops} bonds");
        assert!(top > yf + 2.0, "il bondit haut : {}", top - yf);
        // Le plus petit frappe de 3 au contact.
        srv.mobs.clear();
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(8.5, yf, 8.5), 0.0, 1.0);
        srv.set_nuppe_size(id, 1);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, yf, 8.9]);
        c.ready = true;
        srv.clients.insert(1, c);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().target = Some(1);
        let mut hurt = 0.0;
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
            hurt = f64::max(hurt, 20.0 - srv.clients[&1].hp);
        }
        assert!(hurt >= 2.9, "le petit frappe de 3 : {hurt}");
        srv.clients.clear();
        srv.mobs.clear();
        // Dans une mare de lave profonde de trois blocs, il remonte et ne brule pas.
        for z in 4..=12 {
            for x in 4..=12 {
                for dy in -3..0 {
                    srv.world.set([x, y + dy, z], LAVA, 0);
                }
            }
        }
        let id = srv.next_drop;
        srv.spawn_mob(mk::YOGAN_NUPPE, Vec3::new(8.5, yf - 3.0, 8.5), 0.0, 4.0);
        srv.set_nuppe_size(id, 2);
        let mut high = f64::MIN;
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_mobs();
            high = high.max(srv.mobs.iter().find(|m| m.id == id).unwrap().pos.y);
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert_eq!(m.hp, 4.0, "la lave ne le blesse pas");
        assert!(high > yf - 1.5, "il remonte : {}", high - yf);
        srv.mobs.clear();
        // A sa mort, des yogan-nuppeppo de taille moitie.
        srv.nuppe_split(mk::YOGAN_NUPPE, Vec3::new(8.5, yf, 20.5), 4, None);
        assert!(srv.mobs.len() >= 2 && srv.mobs.iter().all(|m| m.kind == mk::YOGAN_NUPPE && m.size == 2 && m.hp == 4.0));
        // La creme de braise : une fois sur quatre chez les grands, jamais chez le petit.
        let mut rng = Rng::new(3);
        assert!((0..200).all(|_| magma_loot(1, 3, &mut rng).is_empty()));
        let n = 40_000;
        let got: u32 = (0..n).map(|_| magma_loot(2, 0, &mut rng).first().map_or(0, |s| { assert_eq!(s.id, items::EMBER_CREAM); s.n as u32 })).sum();
        assert!((got as f64 / n as f64 - 0.25).abs() < 0.02, "{got}");
    }
}

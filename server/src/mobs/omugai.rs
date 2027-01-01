//! L'omugai, le nautile (Nautilus de Minecraft 26.3 : AbstractNautilus, Nautilus, NautilusAi) :
//! - 15 PV, 0,875 x 0,95, coup de 3 (2,5 en facile, 4,5 en difficile) ; il ne craint pas le poison ;
//! - il nait dans la mer, entre 5 et 25 blocs sous la surface : par 1 a 3 (1 dans la mer des neiges) ; il s'en va
//!   comme les betes de la mer, tant qu'aucun joueur ne l'a touche ;
//! - hors de l'eau, il ne bouge plus, et etouffe comme elles (300 ticks d'air, puis 2 points par seconde) ;
//! - neutre : frappe, il se rue sur son agresseur ; adulte, il se rue parfois sur un fugu ; petit ou apprivoise,
//!   il ne frappe pas. La ruee blesse ce qu'elle traverse ;
//! - il suit a 10 blocs qui tient un poisson ou un seau de poisson ;
//! - le fugu (ou son seau) l'apprivoise une fois sur trois ; tout poisson le soigne (deux fois ce qu'il nourrit :
//!   fugu 2, saba et sake crus 4, saba grille 10, sake grille 12), fait grandir un petit d'un dixieme, et met en
//!   amour l'adulte apprivoise en pleine sante ; un seau rend le seau d'eau ;
//! - apprivoise et adulte, il prend la selle et une armure d'omugai (akagane 4, fer 5, or 7, diamant 11,
//!   tamahagane 19 points) ; les cisailles otent l'armure, puis la selle ; Maj + clic droit ouvre son harnachement ;
//! - selle, il se mene : sous l'eau il va ou regarde son cavalier, et prend de la vitesse en ligne droite jusqu'a
//!   6,5 blocs par seconde ; a terre, 0,88 au plus. La touche de saut prepare une ruee (12 blocs a pleine force,
//!   2 secondes de repos) ; son cavalier recoit le souffle de l'omugai, qui garde son air ;
//! - mort, une coquille d'omugai une fois sur vingt (plus 1 % par niveau de butin), s'il est tue par un joueur ;
//!   1 a 3 points d'experience ; sa selle et son armure.
//!
//! Le kusare-omugai, le nautile mort-vivant (ZombieNautilus), et le sango-omugai, sa variante des mers chaudes
//! couverte de corail : un dixieme plus vifs (7,15 et 0,97 menes), ils ne craignent pas l'air mais brulent au soleil
//! (l'armure d'omugai les abrite), ne se reproduisent pas, ne suivent que le fugu ; mort-vivants (Chatiment, soin et
//! degats inverses) ; ils laissent 0 a 3 chairs putrides (plus 0 a 1 par niveau de Butin). Le funayurei qui nait
//! arme d'un yari (adulte, hors des rivieres) en monte un une fois sur deux, et le mene ; sans lui, il redevient
//! neutre, et s'apprivoise comme l'omugai.
use super::*;
use compagnons::owner_key;
use montures::{armor_tier, saddled, ARMOR_SLOT, SADDLE_SLOT};

/// Les bruits de l'omugai (`sound::OMUGAI`).
pub const S_CLACK: u8 = 0;
pub const S_EAT: u8 = 1;
pub const S_DASH: u8 = 2;
pub const S_READY: u8 = 3;
pub const S_TAME: u8 = 4;

/// L'air d'une bete de la mer hors de l'eau (WaterAnimal).
pub const MAX_AIR: i32 = 300;
/// Le repos apres une ruee, et sa duree.
pub const DASH_REST: i32 = 40;
const DASH_TICKS: i32 = 10;
/// La ruee a pleine force : 1,2 bloc par tick, freinee de 10 % par tick, soit 12 blocs.
const DASH_SPEED: f64 = 24.0;
/// Les vitesses menees : sous l'eau, a terre (blocs par seconde).
pub const SWIM_MAX: f64 = 6.5;
pub const LAND_MAX: f64 = 0.88;
/// L'elan gagne par tick en ligne droite sous l'eau.
const SWIM_GAIN: f64 = 0.2;
/// L'allure de la nage au hasard et de la suite.
/// (2,2 × k, k valant 1,0 et 1,3.)
const CRUISE: f64 = 2.2;
const FOLLOW: f64 = 2.86;

#[derive(Clone, Debug)]
pub(crate) struct Omugai {
    pub(crate) air: i32,
    /// Le joueur sur qui il se rue.
    pub(crate) foe: Option<u32>,
    /// Le fugu qu'il vise.
    prey: Option<u32>,
    pub(crate) dash_cd: i32,
    pub(crate) dash_t: i32,
    /// Ce que la ruee a deja touche.
    struck: Vec<u32>,
    /// La vitesse menee (blocs par seconde), et la direction d'avant.
    pub(crate) pace: f64,
    heading: Vec3,
    seen_hp: f64,
    want: Vec3,
}
crate::coutures::suit!(Omugai: heading, want);

impl Default for Omugai {
    fn default() -> Self {
        Omugai { air: MAX_AIR, foe: None, prey: None, dash_cd: 0, dash_t: 0, struck: Vec::new(), pace: 0.0, heading: Vec3::ZERO, seen_hp: -1.0, want: Vec3::ZERO }
    }
}

fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

/// Ce qu'un poisson rend de vie a l'omugai : deux fois ce qu'il nourrit (un seau, comme son poisson).
pub(crate) fn heal_of(id: shared::items::Id) -> f64 {
    let fish = items::fish_bucket(id).map_or(id, |k| match k {
        mk::FUGU => items::FUGU,
        mk::SAKE => items::RAW_SAKE,
        mk::NETTAIGYO => items::NETTAIGYO,
        _ => items::RAW_FISH,
    });
    2.0 * items::meal(fish).map_or(1.0, |f| f.0)
}

/// Le regard d'un cavalier : lacet et tangage (positif vers le haut).
fn look(yaw: f64, pitch: f64) -> Vec3 {
    Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos())
}

/// Ce que laisse le nautile mort-vivant, tue par un joueur : 0 a 3 chairs putrides, plus 0 a 1 par niveau de Butin.
pub(crate) fn kusare_loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return vec![];
    }
    let n = rng.range(0, 4) + (0..looting).map(|_| rng.range(0, 2)).sum::<i32>();
    (n > 0).then(|| Stack::new(items::ROTTEN, n as u8)).into_iter().collect()
}

impl Server {
    /// La ruee : un elan dans cette direction (`power` de 0 a 1), 2 secondes de repos.
    fn omugai_rush(&mut self, m: &mut Mob, dir: Vec3, power: f64) {
        rush(m, dir, power);
        self.sound(cell(m.pos), shared::proto::sound::OMUGAI, S_DASH);
    }

    /// Le cavalier lache la touche de saut : la ruee, vers son regard, d'autant plus forte qu'elle a ete preparee.
    pub(crate) fn omugai_dash(&mut self, id: u32, power: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (Some(v), yaw, pitch) = (c.riding, c.yaw, c.pitch) else { return false };
        let saddle = saddled(&self.world, v);
        let Some(i) = self.mobs.iter().position(|m| m.id == v && mk::omugai_kind(m.kind)) else { return false };
        let m = &self.mobs[i];
        let driver = matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Player(p)) if *p == id);
        if !saddle || m.pet.owner.is_none() || !driver || m.omugai.dash_cd > 0 || power == 0 {
            return true;
        }
        let mut m = self.mobs.swap_remove(i);
        let wet = water(&self.world, m.pos + Vec3::Y * 0.5);
        let dir = look(yaw, if wet { pitch } else { pitch.max(0.0) * 0.5 });
        self.omugai_rush(&mut m, dir, 0.4 + 0.6 * power.min(100) as f64 / 100.0);
        self.mobs.push(m);
        let last = self.mobs.len() - 1;
        self.mobs.swap(i, last);
        true
    }

    /// Clic droit sur un omugai (AbstractNautilus.mobInteract). Vrai si c'est traite ici.
    pub(crate) fn omugai_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && mk::omugai_kind(m.kind) && m.hp > 0.0) else { return false };
        let name = if m.kind == mk::OMUGAI { "L'ōmugai" } else { "Le kusare-ōmugai" };
        let undead = mk::kusare_omugai(m.kind);
        // Touche par un joueur, il ne s'en va plus.
        m.pet.kept = true;
        if c.riding == Some(mob_id) {
            self.set_ride(id, None);
            return true;
        }
        if c.dead || c.eye().distance(m.pos) > 6.0 {
            return true;
        }
        let (item, sneaking, creative, key) = (c.held(), c.sneaking, c.mode == shared::rules::CREATIVE, owner_key(&c.account));
        let (baby, tame, ridden) = (m.age < 0.0, m.pet.owner.is_some(), !m.ride.seats.is_empty());
        let saddle = saddled(&self.world, mob_id);
        let armored = armor_tier(&self.world, mob_id) > 0;
        if ridden {
            return true;
        }
        if tame && sneaking && !baby {
            self.open_steed(id, mob_id);
            return true;
        }
        if let Some(h) = item.filter(|h| mk::food(mk::OMUGAI, *h)) {
            let max = m.max_hp();
            let at = m.pos;
            let used = if !tame {
                // Le fugu l'apprivoise une fois sur trois.
                if h != items::FUGU && h != items::FUGU_BUCKET {
                    return true;
                }
                let won = self.rng.range(0, 3) == 0;
                if won {
                    let m = self.mobs.iter_mut().find(|m| m.id == mob_id).expect("omugai");
                    m.pet.owner = Some(key);
                    m.omugai.foe = None;
                }
                self.sound(cell(at), shared::proto::sound::OMUGAI, if won { S_TAME } else { S_EAT });
                if won {
                    self.emaki_tame(id, mk::OMUGAI);
                }
                self.info(id, &format!("{name} {}", if won { "vous fait confiance" } else { "se méfie encore" }));
                true
            } else {
                let m = self.mobs.iter_mut().find(|m| m.id == mob_id).expect("omugai");
                if m.age < 0.0 {
                    if m.age_lock {
                        return true;
                    }
                    m.mange_et_grandit();
                    true
                } else if m.hp < max {
                    m.hp = (m.hp + heal_of(h)).min(max);
                    true
                } else if !undead && m.love <= 0.0 && m.breed_cd <= 0.0 {
                    m.love = mk::LOVE_TIME;
                    m.love_by = Some(key);
                    true
                } else {
                    false
                }
            };
            if used {
                self.sound(cell(at), shared::proto::sound::OMUGAI, S_EAT);
                if !creative {
                    if let Some(c) = self.clients.get_mut(&id) {
                        c.inv[c.sel] = match c.inv[c.sel] {
                            _ if items::fish_bucket(h).is_some() => Some(Stack::new(items::WATER_BUCKET, 1)),
                            Some(st) if st.n > 1 => Some(Stack { n: st.n - 1, ..st }),
                            _ => None,
                        };
                        c.inv_dirty = true;
                    }
                }
            }
            return true;
        }
        if !tame || baby {
            return false;
        }
        match item {
            Some(items::SADDLE) if !saddle => self.put_gear(id, mob_id, SADDLE_SLOT),
            Some(h) if items::omugai_yoroi(h).is_some() && !armored => self.put_gear(id, mob_id, ARMOR_SLOT),
            Some(items::SHEARS) if armored || saddle => self.shear_gear(id, mob_id),
            _ if saddle => self.mount(id, mob_id),
            _ => return false,
        }
        true
    }

    /// Le funayurei adulte ne arme d'un yari monte un kusare-omugai une fois sur deux (Drowned.finalizeSpawn) ; dans
    /// les recifs chauds (le pays des recifs d'Okinawa, comme le `warm_ocean` de ZombieNautilusVariants), un sango-omugai.
    /// Hors des pays (petits mondes), les mers chaudes sont celles sous les dunes, les bambous et les terres volcaniques.
    pub(crate) fn funa_jockey(&mut self, rider: u32) {
        let Some(at) = self.mobs.iter().find(|m| m.id == rider && m.kind == mk::FUNAYUREI && m.age >= 0.0 && m.hand.is_some_and(|st| st.id == items::YARI)).map(|m| m.pos) else { return };
        if self.rng.range(0, 2) != 0 {
            return;
        }
        use shared::gen::Biome;
        let seed = self.world.graine();
        let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
        let warm = if seed.deep() { shared::gen::pays_at(seed, x, z) == shared::pays::Pays::WarmOcean } else { matches!(shared::gen::column(seed, x, z).1, Biome::Desert | Biome::Bamboo | Biome::Volcano) };
        let kind = if warm { mk::SANGO_OMUGAI } else { mk::KUSARE_OMUGAI };
        let mount = self.next_drop;
        self.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        let Some(n) = self.mobs.iter_mut().find(|m| m.id == mount && m.kind == kind) else { return };
        n.ride.seats.push(crate::bateau::Seat::Mob(rider));
        if let Some(f) = self.mobs.iter_mut().find(|m| m.id == rider) {
            f.seat = Some(mount);
        }
    }

    /// EPICUBE_DEMO=omugai : un bassin de mer devant le joueur ; un omugai sauvage, un petit, et un omugai
    /// apprivoise, selle, en armure d'or.
    pub(crate) fn demo_omugai(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = z >= 2 && x.abs() <= 7;
                for dy in -6..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if !pool => SAND,
                        -4..=-1 if pool => WATER,
                        _ => SAND,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, baby, tame) in [(-3.0, 7.0, false, false), (0.5, 5.0, true, false), (-0.5, 1.4, false, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::OMUGAI, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64 + if z < 2.0 { 0.0 } else { -1.3 }, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 15.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                m.yaw = std::f64::consts::PI * 0.8;
                if tame {
                    m.pet.owner = Some(montures::NO_MASTER.to_string());
                }
            }
            if tame {
                self.world.cargo.insert(id, vec![Some(Stack::new(items::SADDLE, 1)), Some(Stack::new(items::OMUGAI_YOROI_GOLD, 1))]);
            }
        }
        // Un kusare-omugai monte par un funayurei arme d'un yari, et un sango-omugai libre.
        for (x, z, kind) in [(3.5, 6.0, mk::KUSARE_OMUGAI), (4.0, 2.6, mk::SANGO_OMUGAI)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 - 1.3, o[2] as f64 + z), 0.0, 15.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.pet.kept, m.yaw) = (true, std::f64::consts::PI * 1.2);
            }
            if kind == mk::KUSARE_OMUGAI {
                let f = self.next_drop;
                self.spawn_mob(mk::FUNAYUREI, Vec3::new(o[0] as f64 + x, o[1] as f64 - 0.8, o[2] as f64 + z), 0.0, 20.0);
                if let Some(r) = self.mobs.iter_mut().find(|m| m.id == f) {
                    (r.hand, r.seat, r.pet.kept) = (Some(Stack::new(items::YARI, 1)), Some(id), true);
                }
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    m.ride.seats.push(crate::bateau::Seat::Mob(f));
                }
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    fn omugai_rush(&mut self, m: &mut Mob, dir: Vec3, power: f64) {
        rush(m, dir, power);
        self.sound(cell(m.pos), shared::proto::sound::OMUGAI, S_DASH);
    }

    /// Un tick d'omugai ; `rider` : son cavalier, s'il en a un.
    pub(super) fn omugai_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], rider: Option<&montures::Rider>, acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let k = if m.age < 0.0 { 0.5 } else { 1.0 };
        let (hw, h) = (hw * k, h * k);
        let wet = water(&self.srv.world, m.pos + Vec3::Y * (h * 0.5));
        let undead = mk::kusare_omugai(m.kind);
        if undead {
            self.kusare_sun(m, wet, h, acts);
        }
        let o = &mut m.omugai;
        o.dash_cd -= 1;
        if o.dash_cd == 0 && rider.is_some() {
            self.sound(cell(m.pos), shared::proto::sound::OMUGAI, S_READY);
        }
        let tame = m.pet.owner.is_some();
        // Frappe par un joueur : il se rue sur lui (adulte sauvage, hors paisible).
        if o.seen_hp < 0.0 {
            o.seen_hp = m.hp;
        }
        if m.hp < o.seen_hp && !tame && m.age >= 0.0 && self.srv.rules.difficulty != shared::rules::PEACEFUL {
            if let Some((who, _)) = m.slayer {
                o.foe = Some(who);
            }
        }
        o.seen_hp = m.hp;
        // L'air, comme les betes de la mer (le mort-vivant n'en a pas besoin).
        if wet || undead {
            o.air = MAX_AIR;
        } else {
            o.air -= 1;
            if o.air <= -20 {
                o.air = 0;
                m.hp -= 2.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        // La ruee blesse ce qu'elle traverse, une fois chacun.
        if m.omugai.dash_t > 0 {
            m.omugai.dash_t -= 1;
            let reach = hw + 0.6;
            let center = m.pos + Vec3::Y * h * 0.5;
            let dir = m.vel.normalize_or_zero();
            let hit: Vec<u32> = players.iter().filter(|p| !p.3 && rider.is_none_or(|r| r.id != p.0) && !m.omugai.struck.contains(&p.0) && (p.1 + Vec3::Y * 0.9).distance(center) < reach + 0.5).map(|p| p.0).collect();
            for p in hit {
                m.omugai.struck.push(p);
                acts.push(Act::Hurt(p, m.melee(), dir * 6.0 + Vec3::Y * 2.0, m.id));
            }
            let bodies: Vec<u32> = scene.bodies.iter().filter(|b| b.id != m.id && (b.pos + Vec3::Y * b.h * 0.5).distance(center) < reach + b.hw).map(|b| b.id).collect();
            for b in bodies {
                if !m.omugai.struck.contains(&(b | 1 << 31)) {
                    m.omugai.struck.push(b | 1 << 31);
                    acts.push(Act::Bite(b, m.melee(), dir, m.id));
                }
            }
        }
        // Mene par son cavalier : il garde son souffle, et va ou il regarde.
        if let Some(r) = rider.filter(|_| tame && m.age >= 0.0 && saddled(&self.srv.world, m.id)) {
            let left = self.srv.clients.get(&r.id).and_then(|c| c.effects.get(shared::effects::BREATH)).map_or(0, |e| e.ticks);
            if (0..20).contains(&left) {
                self.give_effect(r.id, shared::effects::Effect::new(shared::effects::BREATH, 0, 40));
            }
            self.omugai_ridden(m, r, wet, hw, h);
            return;
        }
        // Monte par un funayurei : il va ou le mene son cavalier.
        if matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Mob(_))) {
            let (w, f) = m.steed.led.take().unwrap_or((Vec3::ZERO, None));
            // G23 : sa propre cervelle tourne toujours (ZombieNautilusAi) : dans l'eau, il se rue a 6 blocs sur qui l'a
            // frappe, que son cavalier le mene ou non.
            if m.omugai.foe.is_some() && (self.srv.rules.difficulty == shared::rules::PEACEFUL || !players.iter().any(|p| Some(p.0) == m.omugai.foe && !p.3 && p.1.distance(m.pos) < 32.0)) {
                m.omugai.foe = None;
            }
            if let Some(to) = m.omugai.foe.and_then(|fo| players.iter().find(|p| p.0 == fo)).map(|p| p.1 + Vec3::Y * 0.9).filter(|_| wet) {
                let d = to - (m.pos + Vec3::Y * h * 0.5);
                if d.length() < 6.0 && m.omugai.dash_cd <= 0 {
                    self.omugai_rush(m, d.normalize_or_zero(), 0.7);
                }
            }
            if m.omugai.dash_t > 0 {
                m.vel *= 0.9;
                self.omugai_turn(m);
                let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.5, DT);
                m.on_ground = r.on_ground;
                return;
            }
            let want = if wet { w * FOLLOW * 1.6 } else { Vec3::new(w.x, 0.0, w.z) * LAND_MAX * 1.1 };
            m.vel += (want - m.vel) * if wet { 0.25 } else { 0.5 };
            if !wet {
                m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
            }
            if let Some(f) = f.filter(|f| f.length() > 0.1) {
                m.yaw = f.x.atan2(f.z);
            } else {
                self.omugai_turn(m);
            }
            let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.5, DT);
            m.on_ground = r.on_ground;
            return;
        }
        m.omugai.pace = 0.0;
        if !wet {
            // A terre, il ne bouge plus (il tombe).
            m.vel.x *= 0.5;
            m.vel.z *= 0.5;
            m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
            let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
            m.on_ground = r.on_ground;
            return;
        }
        let speed = mk::speed(m.kind);
        let mut goal: Option<(Vec3, f64)> = None;
        // Son agresseur : il le suit et se rue sur lui a 6 blocs.
        if m.omugai.foe.is_some() && (tame || self.srv.rules.difficulty == shared::rules::PEACEFUL || !players.iter().any(|p| Some(p.0) == m.omugai.foe && !p.3 && p.1.distance(m.pos) < 32.0)) {
            m.omugai.foe = None;
        }
        let target = m.omugai.foe.and_then(|f| players.iter().find(|p| p.0 == f)).map(|p| p.1 + Vec3::Y * 0.9).or_else(|| {
            // Adulte, il se rue parfois sur un fugu a 8 blocs.
            if m.omugai.prey.is_some_and(|id| scene.body(id).is_none_or(|b| b.pos.distance(m.pos) > 16.0)) {
                m.omugai.prey = None;
            }
            if m.omugai.prey.is_none() && m.age >= 0.0 && !tame && self.rng.range(0, 400) == 0 {
                m.omugai.prey = scene.bodies.iter().filter(|b| b.kind == mk::FUGU && b.pos.distance(m.pos) < 8.0).map(|b| b.id).next();
            }
            m.omugai.prey.and_then(|id| scene.body(id)).map(|b| b.pos + Vec3::Y * b.h * 0.5)
        });
        if let Some(to) = target {
            let d = to - (m.pos + Vec3::Y * h * 0.5);
            if d.length() < 6.0 && m.omugai.dash_cd <= 0 {
                self.omugai_rush(m, d.normalize_or_zero(), 0.7);
                if m.omugai.prey.is_some() {
                    m.omugai.prey = None;
                }
            }
            goal = Some((to, FOLLOW));
        }
        // Un poisson tenu a 10 blocs : il le suit.
        if goal.is_none() {
            // Le mort-vivant ne suit que le fugu.
            let fishy = |h: Option<shared::items::Id>| h.is_some_and(|h| if undead { matches!(h, items::FUGU | items::FUGU_BUCKET) } else { mk::food(mk::OMUGAI, h) });
            if let Some(p) = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 10.0 && scene.hands.get(&p.0).is_some_and(|h| fishy(h.0) || fishy(h.1))).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))) {
                goal = Some((p.1 + Vec3::Y * 0.6, if p.1.distance(m.pos) > 2.5 { FOLLOW } else { 0.0 }));
            }
        }
        if self.rng.range(0, 500) == 0 {
            self.sound(cell(m.pos), shared::proto::sound::OMUGAI, S_CLACK);
        }
        let want = match goal {
            Some((to, pace)) => (to - m.pos).normalize_or_zero() * pace * speed / 6.0,
            None => {
                if self.rng.range(0, 80) == 0 {
                    m.omugai.want = Vec3::ZERO;
                    let c = cell(m.pos);
                    for _ in 0..10 {
                        let p = [c[0] + self.rng.range(-10, 11), c[1] + self.rng.range(-3, 4), c[2] + self.rng.range(-10, 11)];
                        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
                        if water(&self.srv.world, at) && water(&self.srv.world, at + Vec3::Y) {
                            m.omugai.want = (at - m.pos).normalize_or_zero() * CRUISE;
                            break;
                        }
                    }
                }
                m.omugai.want
            }
        };
        if m.omugai.dash_t > 0 {
            m.vel *= 0.9;
        } else {
            m.vel += (want - m.vel) * 0.1;
        }
        self.omugai_turn(m);
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        if r.hit_wall {
            m.omugai.want = Vec3::ZERO;
        }
    }

    /// Le nautile mort-vivant brule au soleil, comme l'oni (isSunBurnTick), sauf sous l'eau ou sous la pluie ; son
    /// armure l'abrite. En feu, un point par seconde ; l'eau l'eteint.
    fn kusare_sun(&mut self, m: &mut Mob, wet: bool, h: f64, acts: &mut Vec<Act>) {
        let c = cell(m.pos);
        let head = cell(m.pos + Vec3::Y * h);
        if self.is_day() && !wet && self.precip_at(c) != crate::meteo::Precip::Rain && self.top_solid(c[0], c[2]).is_none_or(|top| top < head[1]) && self.rng.d() * 30.0 < 1.2 && armor_tier(&self.srv.world, m.id) == 0 {
            m.fire = m.fire.max(160);
        }
        if m.fire > 0 {
            m.fire -= 1;
            if wet {
                m.fire = 0;
            } else if m.fire % 20 == 0 {
                let d = taken(m, 1.0);
                m.hp -= d;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
    }

    fn omugai_turn(&mut self, m: &mut Mob) {
        if m.vel.x.abs() + m.vel.z.abs() > 0.2 {
            let goal = m.vel.x.atan2(m.vel.z);
            let turn = (goal - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += turn * 0.3;
        }
    }

    /// Mene : sous l'eau, vers le regard de son cavalier, l'elan croissant en ligne droite ; a terre, lentement.
    fn omugai_ridden(&mut self, m: &mut Mob, r: &montures::Rider, wet: bool, hw: f64, h: f64) {
        use shared::proto::steer::*;
        let axis = |a: u8, b: u8| (r.keys & a != 0) as i32 as f64 - (r.keys & b != 0) as i32 as f64;
        let (strafe, mut fwd) = (axis(LEFT, RIGHT) * 0.5, axis(FORWARD, BACK));
        if fwd < 0.0 {
            fwd *= 0.25;
        }
        m.yaw = r.yaw;
        let ahead = look(r.yaw, if wet { r.pitch } else { 0.0 });
        let side = Vec3::new(r.yaw.cos(), 0.0, -r.yaw.sin());
        let mut dir = ahead * fwd + side * strafe;
        if dir.length() > 1.0 {
            dir = dir.normalize();
        }
        let o = &mut m.omugai;
        if wet {
            // L'elan monte en ligne droite et retombe quand il tourne ou qu'on le lache.
            let straight = o.heading == Vec3::ZERO || dir.normalize_or_zero().dot(o.heading) > 0.95;
            let top = SWIM_MAX * if mk::kusare_omugai(m.kind) { 1.1 } else { 1.0 };
            o.pace = if dir.length() < 0.1 { o.pace * 0.8 } else if straight { (o.pace + SWIM_GAIN).min(top) } else { (o.pace * 0.85).max(1.0) };
            o.heading = dir.normalize_or_zero();
            let want = dir * o.pace.max(if dir.length() > 0.1 { 1.0 } else { 0.0 });
            if o.dash_t > 0 {
                m.vel *= 0.9;
            } else {
                m.vel += (want - m.vel) * 0.25;
            }
        } else {
            o.pace = 0.0;
            o.heading = Vec3::ZERO;
            let want = Vec3::new(dir.x, 0.0, dir.z) * LAND_MAX * if mk::kusare_omugai(m.kind) { 1.1 } else { 1.0 };
            m.vel.x += (want.x - m.vel.x) * 0.5;
            m.vel.z += (want.z - m.vel.z) * 0.5;
            m.vel.y = (m.vel.y - shared::physics::G * DT).max(-50.0);
        }
        let res = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.5, DT);
        m.on_ground = res.on_ground;
        if res.hit_wall {
            m.omugai.pace *= 0.5;
        }
    }
}

/// La ruee : un elan dans cette direction (`power` de 0 a 1), 2 secondes de repos.
fn rush(m: &mut Mob, dir: Vec3, power: f64) {
    m.vel = dir * DASH_SPEED * power.clamp(0.0, 1.0);
    m.omugai.dash_cd = DASH_REST;
    m.omugai.dash_t = DASH_TICKS;
    m.omugai.struck.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Client;
    use std::sync::mpsc;

    /// Une mer de 8 blocs de fond, sur 25 de cote.
    fn sea() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -14i32..=14 {
            for dx in -14i32..=14 {
                for dy in -9..=6 {
                    let rim = dx.abs() > 12 || dz.abs() > 12;
                    let b = if dy <= -9 || (rim && dy < 0) {
                        STONE
                    } else if dy < 0 {
                        WATER
                    } else {
                        AIR
                    };
                    srv.world.set([8 + dx, 100 + dy, 8 + dz], b, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 95.0, 8.5))
    }

    fn fin(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    fn run(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
        }
    }

    /// Comme `run`, les cavaliers suivant leur monture.
    fn ride(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_seats();
        }
    }

    fn join(srv: &mut Server, at: Vec3) {
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, at.to_array());
        cl.ready = true;
        srv.clients.insert(1, cl);
    }

    fn hold(srv: &mut Server, id: shared::items::Id, n: u8) {
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(id, n));
    }

    /// D9t : le fugu l'apprivoise ; la selle et l'armure se posent ; mene, il prend de la vitesse en ligne droite
    /// et son cavalier garde son souffle ; la ruee le lance.
    #[test]
    fn tamed_saddled_and_ridden() {
        let (mut srv, at) = sea();
        let id = srv.next_drop;
        srv.spawn_mob(mk::OMUGAI, at, 0.0, 15.0);
        join(&mut srv, at + Vec3::new(0.0, 0.0, -2.0));
        // Un saba ne l'apprivoise pas ; le fugu, une fois sur trois.
        hold(&mut srv, items::RAW_FISH, 1);
        srv.interact(1, id);
        assert!(fin(&srv, id).pet.owner.is_none());
        for _ in 0..40 {
            hold(&mut srv, items::FUGU, 1);
            srv.interact(1, id);
            if fin(&srv, id).pet.owner.is_some() {
                break;
            }
        }
        assert!(fin(&srv, id).pet.owner.is_some(), "apprivoise");
        hold(&mut srv, items::SADDLE, 1);
        srv.interact(1, id);
        hold(&mut srv, items::OMUGAI_YOROI_DIAMOND, 1);
        srv.interact(1, id);
        assert!(saddled(&srv.world, id));
        assert_eq!(montures::defense(&srv.world, fin(&srv, id)), (11.0, 2.0), "armure de diamant");
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        srv.interact(1, id);
        assert_eq!(srv.clients[&1].riding, Some(id), "en selle");
        // En avant, droit : la vitesse monte jusqu'a 6,5.
        let c = srv.clients.get_mut(&1).unwrap();
        c.steer = shared::proto::steer::FORWARD;
        c.yaw = 0.0;
        c.pitch = 0.0;
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pos = at - Vec3::Z * 10.0;
        run(&mut srv, 40);
        let m = fin(&srv, id);
        assert!((m.omugai.pace - SWIM_MAX).abs() < 1e-6, "pleine vitesse ({})", m.omugai.pace);
        assert!(m.pos.z > at.z - 4.0, "il avance ({})", m.pos.z);
        assert!(srv.clients[&1].effects.get(shared::effects::BREATH).is_some(), "souffle de l'omugai");
        // La ruee, puis le repos.
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().pos = at;
        srv.ride_jump(1, 100);
        assert_eq!(fin(&srv, id).omugai.dash_cd, DASH_REST);
        assert!(fin(&srv, id).vel.length() > 20.0);
        srv.ride_jump(1, 100);
        assert_eq!(fin(&srv, id).omugai.dash_cd, DASH_REST, "pas deux ruees de suite");
    }

    /// D9t : frappe, il se rue sur son agresseur ; le poisson le soigne puis l'eprend ; il etouffe a sec ; il laisse
    /// sa selle a sa mort.
    #[test]
    fn rushes_back_heals_and_dries() {
        let (mut srv, at) = sea();
        let id = srv.next_drop;
        srv.spawn_mob(mk::OMUGAI, at, 0.0, 15.0);
        join(&mut srv, at + Vec3::new(0.0, 0.0, 4.0));
        run(&mut srv, 1);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.hp -= 2.0;
        m.slayer = Some((1, 0));
        let hp = srv.clients[&1].hp;
        run(&mut srv, 100);
        assert_eq!(fin(&srv, id).omugai.foe, Some(1));
        assert!(srv.clients[&1].hp < hp, "la ruee le frappe");
        // Apprivoise : le poisson le soigne, puis l'eprend ; le seau rend le seau d'eau.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pet.owner = Some("*".into());
        m.hp = 9.0;
        hold(&mut srv, items::COOKED_FISH, 1);
        srv.interact(1, id);
        assert_eq!(fin(&srv, id).hp, 15.0, "sake grille : 12");
        hold(&mut srv, items::SABA_BUCKET, 1);
        srv.interact(1, id);
        assert!(fin(&srv, id).love > 0.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.id), Some(items::WATER_BUCKET));
        // A sec, il etouffe.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pos = Vec3::new(8.5, 100.0, 8.5 + 13.0);
        m.omugai.air = 2;
        let hp = m.hp;
        run(&mut srv, 30);
        assert_eq!(fin(&srv, id).hp, hp - 2.0);
        // Sa selle tombe a sa mort.
        srv.world.cargo.insert(id, vec![Some(Stack::new(items::SADDLE, 1)), None]);
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().hp = 0.0;
        run(&mut srv, 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::SADDLE));
    }

    /// D10q : le funayurei au yari monte un kusare-omugai et le mene ; mort son cavalier, le mort-vivant s'apprivoise
    /// au fugu ; a l'air, il n'etouffe pas mais brule au soleil ; chair putride.
    #[test]
    fn the_drowned_rides_its_zombie_nautilus() {
        let (mut srv, at) = sea();
        srv.rules.difficulty = shared::rules::NORMAL;
        srv.weather.rain = false;
        srv.time = 0.75;
        join(&mut srv, at + Vec3::new(0.0, 0.0, 10.0));
        let mut pair = None;
        for _ in 0..40 {
            let f = srv.next_drop;
            srv.spawn_mob(mk::FUNAYUREI, at + Vec3::new(0.0, 0.0, -10.0), 0.0, 20.0);
            srv.mobs.iter_mut().find(|m| m.id == f).unwrap().hand = Some(Stack::new(items::YARI, 1));
            srv.funa_jockey(f);
            if let Some(n) = srv.mobs.iter().find(|m| mk::kusare_omugai(m.kind) && matches!(m.ride.seats.first(), Some(crate::bateau::Seat::Mob(x)) if *x == f)) {
                pair = Some((n.id, f));
                break;
            }
            srv.mobs.retain(|m| m.id != f);
        }
        let (n, f) = pair.expect("un funayurei monte");
        assert_eq!(fin(&srv, f).seat, Some(n));
        assert!(crate::undead(fin(&srv, n).kind));
        // Il le mene vers le joueur, dans l'eau.
        let player = at + Vec3::new(0.0, 0.0, 10.0);
        let d0 = fin(&srv, n).pos.distance(player);
        ride(&mut srv, 60);
        assert!(fin(&srv, n).pos.distance(player) < d0 - 2.0, "{} {d0}", fin(&srv, n).pos.distance(player));
        // Son cavalier mort, il redevient libre et s'apprivoise au fugu.
        srv.mobs.iter_mut().find(|m| m.id == f).unwrap().hp = 0.0;
        ride(&mut srv, 2);
        assert!(fin(&srv, n).ride.seats.is_empty());
        let near = fin(&srv, n).pos - Vec3::new(0.0, 0.0, 2.0);
        srv.clients.get_mut(&1).unwrap().pos = near.to_array();
        hold(&mut srv, items::FUGU, 64);
        for _ in 0..40 {
            srv.omugai_interact(1, n);
            if fin(&srv, n).pet.owner.is_some() {
                break;
            }
        }
        assert!(fin(&srv, n).pet.owner.is_some(), "apprivoise");
        // Sur la rive, au soleil : il n'etouffe pas, mais prend feu.
        srv.time = 0.25;
        for y in 100..shared::chunk::H as i32 {
            srv.world.set([21, y, 8], AIR, 0);
        }
        let k = srv.next_drop;
        srv.spawn_mob(mk::KUSARE_OMUGAI, Vec3::new(8.5 + 13.0, 100.0, 8.5), 0.0, 15.0);
        run(&mut srv, 300);
        let m = fin(&srv, k);
        assert_eq!(m.omugai.air, MAX_AIR);
        assert!(m.hp < 15.0, "il brule : {}", m.hp);
        // Chair putride : 0 a 3, tue par un joueur.
        let mut rng = Rng::new(5);
        assert!((0..30).all(|_| kusare_loot(true, 0, &mut rng).first().is_none_or(|st| st.id == items::ROTTEN && st.n <= 3)));
        assert!(kusare_loot(false, 3, &mut rng).is_empty());
    }

    /// G23 : monte par un funayurei, le kusare-omugai garde sa propre ruee sur qui l'a frappe (ZombieNautilusAi).
    #[test]
    fn the_ridden_zombie_nautilus_still_charges() {
        let (mut srv, at) = sea();
        srv.rules.difficulty = shared::rules::NORMAL;
        join(&mut srv, at + Vec3::new(0.0, 0.0, 4.0));
        let f = srv.next_drop;
        srv.spawn_mob(mk::FUNAYUREI, at, 0.0, 20.0);
        let n = srv.next_drop;
        srv.spawn_mob(mk::KUSARE_OMUGAI, at, 0.0, 15.0);
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().ride.seats.push(crate::bateau::Seat::Mob(f));
        srv.mobs.iter_mut().find(|m| m.id == f).unwrap().seat = Some(n);
        srv.mobs.iter_mut().find(|m| m.id == n).unwrap().omugai.foe = Some(1);
        let mut rushed = false;
        for _ in 0..40 {
            ride(&mut srv, 1);
            rushed |= fin(&srv, n).omugai.dash_t > 0;
        }
        assert!(rushed, "il se rue malgre son cavalier");
        assert_eq!(fin(&srv, n).ride.seats.first(), Some(&crate::bateau::Seat::Mob(f)));
    }
}

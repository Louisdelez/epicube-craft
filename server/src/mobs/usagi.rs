//! L'usagi, le lapin (Rabbit de Minecraft 26.3 : RabbitMoveControl, RabbitJumpControl, RabbitPanicGoal,
//! RabbitAvoidEntityGoal, RaidGardenGoal) :
//! - 3 PV ; il ne va que par bonds : au sol, il attend dix ticks entre deux sauts (un seul quand il fuit), puis
//!   bondit de 0,3 bloc par tick (0,5 pour monter une marche) et n'avance qu'en l'air ;
//! - il fuit les joueurs (hors creatif et spectateur) qu'il voit a 8 blocs, l'okami a 10, les monstres a 4, a 2,2
//!   fois son pas ; frappe, il panique a 2,2 ; le daikon, le daikon dore et la tanpopo l'attirent (avant la fuite)
//!   et le font s'accoupler ;
//! - il a envie de daikon : tous les 200 a 400 ticks, il cherche un daikon mur a 16 blocs (un bloc plus haut ou
//!   plus bas), y va a 0,7 de son pas et le grignote d'un stade (si la regle des degats des creatures le permet) ;
//!   l'envie revient en 40 ticks environ (moreCarrotTicks, qui baisse de 0 a 2 par tick) ;
//! - six robes selon son pays (`shared::mobs::usagi_robe`) ; un groupe qui nait partage la sienne ; un petit prend
//!   celle de l'un de ses parents, une fois sur vingt celle de son pays ;
//! - mort : 0 ou 1 peau, 0 ou 1 chair (grillee s'il brulait), un de plus au plus par niveau de Butin ; sa patte
//!   une fois sur dix, 3 % de plus par niveau ; 1 a 3 points d'experience. L'okami et le neko sauvages le chassent.
use super::*;

/// Le bruit de l'usagi (`sound::HOP`) : un bond.
pub const S_HOP: u8 = 0;
/// L'envie de daikon revient en 40 ticks (Rabbit.moreCarrotTicks).
const CARROT_TICKS: i32 = 40;
/// Ou il cherche un daikon : 16 blocs alentour, un plus haut ou plus bas (MoveToBlockGoal).
const RAID_RANGE: i32 = 16;
/// Il renonce a un daikon qu'il n'atteint pas en 1200 ticks.
const RAID_GIVE_UP: i32 = 1200;

/// Ce qui fait d'un usagi un lapin.
#[derive(Clone, Debug, Default)]
pub(crate) struct Usagi {
    /// Ticks a attendre au sol avant le prochain bond (jumpDelayTicks).
    delay: i32,
    /// Il fuit : il rebondit aussitot.
    fast: bool,
    /// Ticks avant d'avoir de nouveau envie de daikon (moreCarrotTicks).
    pub(crate) carrot: i32,
    /// Le daikon mur qu'il vise, les ticks passes a y aller, et ceux avant d'en chercher un autre.
    raid: Option<[i32; 3]>,
    raid_t: i32,
    raid_cd: i32,
}
crate::coutures::suit!(Usagi: raid);

/// La robe d'un usagi qui nait en `pos` (selon son biome).
pub(super) fn birth_robe(srv: &mut Server, pos: Vec3) -> u8 {
    use shared::gen::Biome;
    let biome = (srv.dim == shared::terre::JAPON).then(|| shared::gen::column(srv.world.graine(), pos.x.floor() as i32, pos.z.floor() as i32).1);
    let roll = srv.rng.range(0, 100) as u32;
    mk::usagi_robe(matches!(biome, Some(Biome::Snow | Biome::Mountain)), biome == Some(Biome::Desert), roll)
}

/// Le butin d'un usagi : sa peau, sa chair (grillee s'il brulait), sa patte une fois sur dix.
pub(super) fn loot(burning: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = Vec::new();
    let mut some = |id: shared::items::Id, rng: &mut Rng| {
        let n = rng.range(0, 2) + rng.range(0, looting + 1);
        if n > 0 {
            out.push(Stack::new(id, n as u8));
        }
    };
    some(items::USAGI_HIDE, rng);
    some(if burning { items::COOKED_USAGI } else { items::RAW_USAGI }, rng);
    if rng.d() < 0.1 + 0.03 * looting as f64 {
        out.push(Stack::new(items::USAGI_FOOT, 1));
    }
    out
}

impl Server {
    /// Ce que fuit l'usagi : le plus proche des joueurs vulnerables qu'il voit a 8 blocs, des okami a 10, des
    /// monstres a 4.
    fn usagi_threat(&self, m: &Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)]) -> Option<Vec3> {
        // G23 : le kubikiri-usagi ne fuit rien.
        if m.pet.variant == mk::USAGI_KILLER {
            return None;
        }
        let eye = m.pos + Vec3::Y * 0.47;
        let player = players
            .iter()
            .filter(|p| !p.3 && p.1.distance(m.pos) < 8.0)
            .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
            .filter(|p| shared::path::sees(&self.world, eye, p.1 + Vec3::Y * 1.62))
            .map(|p| p.1);
        let wolf = scene.nearest(mk::OKAMI, m.pos, 10.0);
        let monster = scene
            .bodies
            .iter()
            .filter(|b| mk::hostile(b.kind) && b.kind != mk::WYRM && b.pos.distance(m.pos) < 4.0)
            .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
            .map(|b| b.pos);
        [player, wolf, monster].into_iter().flatten().min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)))
    }

}

impl Server {
    /// Vitrine (`EPICUBE_DEMO=usagi`) : un pre devant le joueur, les six robes en rang, un carre de daikon murs.
    pub(crate) fn demo_usagi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let field = x.abs() <= 2 && (12..=14).contains(&z);
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 1 => AIR,
                        0 if field => CARROT,
                        0 => AIR,
                        -1 if field => FARMLAND,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    let meta = if b == CARROT { shared::blocks::crop_meta(7) } else { 0 };
                    self.world.set([p[0], o[1] + dy, p[1]], b, meta);
                }
            }
        }
        self.world.updates.clear();
        for robe in 0..6u8 {
            self.spawn_mob(mk::USAGI, Vec3::new(o[0] as f64 - 4.5 + robe as f64 * 1.8, o[1] as f64, o[2] as f64 + 9.5), 0.0, 3.0);
            if let Some(m) = self.mobs.last_mut() {
                m.pet.variant = robe;
                m.yaw = std::f64::consts::PI;
            }
        }
    }
}

/// Un daikon mur (au dernier stade).
fn is_ripe(world: &World, p: [i32; 3]) -> bool {
    world.get(p).is_some_and(|(b, cm)| b == CARROT && shared::blocks::crop_stage(cm) == shared::blocks::CROP_RIPE)
}

/// Le plus proche des daikon murs alentour (MoveToBlockGoal.findNearestBlock : par couches, de pres a loin).
fn ripe_carrot(world: &World, at: [i32; 3]) -> Option<[i32; 3]> {
    let mut best: Option<([i32; 3], i32)> = None;
    for dy in [0, 1, -1] {
        for dz in -RAID_RANGE..=RAID_RANGE {
            for dx in -RAID_RANGE..=RAID_RANGE {
                let p = [at[0] + dx, at[1] + dy, at[2] + dz];
                let d = dx * dx + dz * dz + dy * dy;
                if best.is_none_or(|b| d < b.1) && is_ripe(world, p) {
                    best = Some((p, d));
                }
            }
        }
    }
    best.map(|b| b.0)
}

impl crate::tour::Tour<'_> {
    /// Un tick d'usagi, quand ni un partenaire ni la nourriture tenue ne l'appellent : la fuite, puis le daikon.
    /// Renvoie sa vitesse voulue et son regard quand l'un l'emporte.
    pub(super) fn usagi_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if m.pet.variant == mk::USAGI_KILLER {
            if let Some(hunt) = self.usagi_kill(m, scene, players, speed, acts) {
                return Some(hunt);
            }
        }
        if let Some(from) = self.usagi_threat(m, scene, players) {
            let away = Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
            m.usagi.fast = true;
            m.usagi.raid = None;
            return Some((away * speed * 2.2, Some(away)));
        }
        let griefing = self.srv.game.on(shared::gamerules::MOB_GRIEFING);
        let u = &mut m.usagi;
        if !griefing {
            u.raid = None;
            return None;
        }
        if u.raid.is_none() {
            u.raid_cd -= 1;
            if u.carrot > 0 || u.raid_cd > 0 {
                return None;
            }
            u.raid_cd = 200 + self.rng.range(0, 200);
            u.raid = ripe_carrot(&self.srv.world, cell(m.pos));
            u.raid_t = 0;
        }
        let p = u.raid?;
        u.raid_t += 1;
        if u.raid_t > RAID_GIVE_UP || !is_ripe(&self.srv.world, p) {
            u.raid = None;
            return None;
        }
        let goal = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        if goal.distance(m.pos) < 1.0 && !self.touche(p) {
            // Il grignote : un stade de moins (une pousse nue disparait).
            let stage = self.srv.world.get(p).map_or(0, |(_, cm)| shared::blocks::crop_stage(cm));
            if stage == 0 {
                self.poser(p, AIR, 0);
            } else {
                self.poser(p, CARROT, shared::blocks::crop_meta(stage - 1));
            }
            let u = &mut m.usagi;
            u.carrot = CARROT_TICKS;
            u.raid = None;
            u.raid_cd = 10;
            return Some((Vec3::ZERO, None));
        }
        let want = steer(&self.srv.world, m, goal, speed * mk::pace(0.7), self.srv.rules.difficulty, &mut self.rng, paths);
        Some((want, None))
    }

    /// G23 : le kubikiri-usagi (Rabbit.Variant.EVIL) : il riposte a qui le frappe, et sinon chasse le joueur ou l'okami
    /// le plus proche a 16 blocs (sa portee de suivi), qu'il voit ; il bondit vers lui a 1,4 fois son pas et mord
    /// une fois par seconde (MeleeAttackGoal). En paisible, ses coups ne portent pas : il ne chasse pas.
    fn usagi_kill(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        if self.srv.rules.difficulty == shared::rules::PEACEFUL {
            return None;
        }
        let range = m.attrs.value(shared::zokusei::FOLLOW_RANGE, 16.0);
        let eye = m.pos + Vec3::Y * 0.47;
        let foe = m.slayer.map(|s| s.0).and_then(|who| players.iter().find(|p| p.0 == who && !p.3 && p.1.distance(m.pos) < 32.0)).map(|p| (Some(p.0), None, p.1));
        let player = players
            .iter()
            .filter(|p| !p.3 && p.1.distance(m.pos) < range && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62))
            .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
            .map(|p| (Some(p.0), None, p.1));
        let wolf = scene.bodies.iter().filter(|b| b.kind == mk::OKAMI && b.pos.distance(m.pos) < range).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos))).map(|b| (None, Some(b.id), b.pos));
        let (pid, wid, at) = foe.or_else(|| [player, wolf].into_iter().flatten().min_by(|a, b| a.2.distance(m.pos).total_cmp(&b.2.distance(m.pos))))?;
        let flat = Vec3::new(at.x - m.pos.x, 0.0, at.z - m.pos.z);
        let dir = flat.normalize_or_zero();
        m.target = pid;
        m.usagi.fast = true;
        m.usagi.raid = None;
        if flat.length() < 1.0 && (at.y - m.pos.y).abs() < 1.5 && m.atk_cd <= 0.0 {
            m.atk_cd = 1.0;
            let knock = dir * 4.0 + Vec3::Y * 2.0;
            match (pid, wid) {
                (Some(p), _) => acts.push(Act::Hurt(p, m.melee(), knock, m.id)),
                (_, Some(w)) => acts.push(Act::Bite(w, m.melee(), knock, m.id)),
                _ => {}
            }
            self.sound(cell(m.pos), shared::proto::sound::HOP, S_HOP);
        }
        Some((dir * speed * 1.4, Some(dir)))
    }

    /// Le bond de l'usagi, juste avant qu'il bouge : au sol, il attend ; puis il saute s'il veut avancer. L'envie
    /// de daikon passe aussi.
    pub(super) fn usagi_hop(&mut self, m: &mut Mob, want: &mut Vec3, panic: bool) {
        let u = &mut m.usagi;
        if u.carrot > 0 {
            u.carrot = (u.carrot - self.rng.range(0, 3)).max(0);
        }
        let fast = std::mem::take(&mut u.fast) || panic;
        if !m.on_ground {
            return;
        }
        if u.delay > 0 {
            u.delay -= 1;
            *want = Vec3::ZERO;
            return;
        }
        if want.length_squared() > 0.01 {
            // Trente centimetres ; un metre et vingt pour gravir une marche.
            m.vel.y = if m.leap || m.stuck > 0.0 { super::BOND } else { 2.4 };
            u.delay = if fast { 1 } else { 10 };
            self.sound(cell(m.pos), shared::proto::sound::HOP, S_HOP);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Un pre de 24 blocs, d'herbe sur pierre, en altitude.
    fn meadow(srv: &mut Server) {
        for dz in -1..=2 {
            for dx in -1..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -8..40 {
            for x in -8..40 {
                srv.world.set([x, 299, z], STONE, 0);
                srv.world.set([x, 300, z], GRASS, 0);
                for y in 301..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
    }

    fn usagi(srv: &mut Server, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::USAGI, at, 0.0, mk::max_hp(mk::USAGI));
        id
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("l'usagi")
    }

    /// D9d : il va par bonds ; il fuit le joueur qu'il voit a 8 blocs, mais suit le daikon tenu.
    #[test]
    fn the_usagi_hops_and_flees() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        meadow(&mut srv);
        let u = usagi(&mut srv, Vec3::new(16.5, 301.0, 16.5));
        // Seul, il flane par bonds : il ne quitte jamais longtemps le sol, mais il en decolle.
        let (mut airborne, mut longest) = (0, 0);
        let mut run = 0;
        for _ in 0..400 {
            srv.tick_mobs();
            if mob(&srv, u).pos.y > 301.05 {
                airborne += 1;
                run += 1;
                longest = longest.max(run);
            } else {
                run = 0;
            }
        }
        assert!(airborne > 10 && longest < 16, "{airborne} {longest}");
        // Un joueur a 5 blocs : il s'en eloigne.
        let start = mob(&srv, u).pos;
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [start.x + 5.0, 301.0, start.z]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        for _ in 0..60 {
            srv.tick_mobs();
        }
        let after = mob(&srv, u).pos;
        assert!(after.x < start.x - 3.0, "il fuit : {start} -> {after}");
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::HOP, .. })));
        // Le daikon tenu le fait venir.
        let near = mob(&srv, u).pos;
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos = [near.x + 6.0, 301.0, near.z];
        c.inv[c.sel] = Some(Stack::new(items::CARROT_ITEM, 1));
        for _ in 0..80 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, u).pos.x > near.x + 2.0, "il suit le daikon");
    }

    /// G23 : le kubikiri-usagi (robe 99 par /donnees ou /invoquer) : son nom, 8 de coup et 8 d'armure ; il fonce sur
    /// le joueur et le mord au lieu de fuir.
    #[test]
    fn the_killer_usagi_hunts() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        meadow(&mut srv);
        let u = usagi(&mut srv, Vec3::new(16.5, 301.0, 16.5));
        let v = shared::snbt::parse("{RabbitType:99}").unwrap();
        srv.ent_write_pub(crate::ordres::Ent::Mob(u), &v).unwrap();
        let m = mob(&srv, u);
        assert_eq!((m.pet.variant, m.name.as_deref(), m.melee(), m.armor_pts()), (mk::USAGI_KILLER, Some(mk::USAGI_KILLER_NAME), 8.0, 8.0));
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [21.5, 301.0, 16.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let hp = srv.clients[&1].hp;
        for _ in 0..120 {
            srv.tick_mobs();
        }
        assert!(mob(&srv, u).pos.x > 19.0, "il fonce : {}", mob(&srv, u).pos);
        assert!(srv.clients[&1].hp < hp, "il mord");
        // Une robe ordinaire reste une robe.
        let v = shared::snbt::parse("{RabbitType:3}").unwrap();
        srv.ent_write_pub(crate::ordres::Ent::Mob(u), &v).unwrap();
        assert_eq!((mob(&srv, u).pet.variant, mob(&srv, u).melee()), (3, mk::melee(mk::USAGI)));
    }

    /// D9d : il grignote un daikon mur d'un stade, puis attend.
    #[test]
    fn the_usagi_nibbles_ripe_carrots() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        meadow(&mut srv);
        let crop = [20, 301, 16];
        srv.world.set([20, 300, 16], FARMLAND, 0);
        srv.world.set(crop, CARROT, shared::blocks::crop_meta(7));
        let u = usagi(&mut srv, Vec3::new(12.5, 301.0, 16.5));
        let mut eaten = false;
        for _ in 0..1500 {
            srv.tick_mobs();
            if srv.world.get(crop).is_some_and(|(_, m)| shared::blocks::crop_stage(m) == 6) {
                eaten = true;
                break;
            }
        }
        assert!(eaten, "le daikon grignote ({})", mob(&srv, u).pos);
        assert!(mob(&srv, u).usagi.carrot > 0);
        // Sans la regle des degats des creatures, il n'y touche pas.
        srv.world.set(crop, CARROT, shared::blocks::crop_meta(7));
        srv.game.set(shared::gamerules::MOB_GRIEFING, "faux").unwrap();
        for _ in 0..1500 {
            srv.tick_mobs();
        }
        assert_eq!(srv.world.get(crop).map(|(_, m)| shared::blocks::crop_stage(m)), Some(7));
    }

    /// D9d : le neko sauvage le chasse ; un groupe partage sa robe.
    #[test]
    fn the_wild_neko_hunts_the_usagi() {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        meadow(&mut srv);
        let u = usagi(&mut srv, Vec3::new(16.5, 301.0, 16.5));
        srv.spawn_mob(mk::NEKO, Vec3::new(20.5, 301.0, 16.5), 0.0, mk::max_hp(mk::NEKO));
        let mut caught = false;
        for _ in 0..600 {
            srv.tick_mobs();
            if srv.mobs.iter().find(|m| m.id == u).is_none_or(|m| m.hp < mk::max_hp(mk::USAGI)) {
                caught = true;
                break;
            }
        }
        assert!(caught, "le neko l'attrape");
        let mut robe = None;
        let ids: Vec<u32> = (0..3).map(|k| usagi(&mut srv, Vec3::new(4.5 + k as f64, 301.0, 30.5))).collect();
        for id in &ids {
            srv.herd_robe(*id, &mut robe);
        }
        let robes: Vec<u8> = ids.iter().map(|id| mob(&srv, *id).pet.variant).collect();
        assert!(robes.iter().all(|r| *r == robes[0] && *r < 6), "{robes:?}");
    }

    /// D9d : le butin, et la robe selon le pays.
    #[test]
    fn the_usagi_drops_and_robes() {
        let mut rng = Rng::new(3);
        let (mut feet, mut hides) = (0, 0);
        for _ in 0..2000 {
            for st in loot(false, 0, &mut rng) {
                assert!(st.n == 1 && st.id != items::COOKED_USAGI);
                feet += (st.id == items::USAGI_FOOT) as u32;
                hides += (st.id == items::USAGI_HIDE) as u32;
            }
        }
        assert!((140..260).contains(&feet) && (850..1150).contains(&hides), "{feet} {hides}");
        assert!(loot(true, 0, &mut rng).iter().all(|s| s.id != items::RAW_USAGI));
        assert_eq!((mk::usagi_robe(true, false, 10), mk::usagi_robe(true, false, 90), mk::usagi_robe(false, true, 5)), (1, 3, 4));
        assert_eq!((mk::usagi_robe(false, false, 10), mk::usagi_robe(false, false, 60), mk::usagi_robe(false, false, 95)), (0, 5, 2));
    }
}

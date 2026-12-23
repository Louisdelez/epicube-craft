//! Le yamaneko, le chat sauvage d'Iriomote (Ocelot de Minecraft 26.3 : Ocelot.mobInteract, OcelotTemptGoal,
//! OcelotAvoidEntityGoal, OcelotAttackGoal, LeapAtTargetGoal, Ocelot.removeWhenFarAway) :
//! - 10 PV, 0,6 x 0,7, vitesse 0,3, griffe de 3 ; il ne craint pas les chutes ;
//! - il nait dans la bambouseraie (2 sur 172 de ses animaux : ici 1 sur 75), par 1 a 3, sur l'herbe, a la lumiere,
//!   au-dessus de la mer ; une tentative sur trois echoue ;
//! - mefiant, il fuit les joueurs a 16 blocs (a 0,8 fois son pas, 1,33 a moins de 7), sauf qui tient du poisson cru
//!   immobile : il approche alors (a 0,6) ; qui bouge ou tourne la tete a 6 blocs l'effraie, et il ne revient pas
//!   avant 5 secondes ;
//! - le poisson cru (saba, sake) donne a 3 blocs au plus : une chance sur trois qu'il fasse confiance ; en confiance,
//!   il ne fuit plus, ne s'en va plus, et le poisson le fait s'accoupler (ou grandir) ;
//! - il chasse la grue et le petit de l'umigame (a 15 blocs), a pas de loup (0,6) ; il bondit sur sa proie de 2 a 4
//!   blocs ;
//! - la lanterne hantee le fuit a 6 blocs, comme le neko ;
//! - mefiant, il s'en va passe 2 minutes loin des joueurs ;
//! - mort, rien ; 1 a 3 points d'experience.
use super::*;

/// Les bruits du yamaneko (`sound::YAMANEKO`).
pub const S_HISS: u8 = 0;
pub const S_SMOKE: u8 = 1;
pub const S_TRUST: u8 = 2;

/// Il ne revient pas avant 5 secondes (TemptGoal.calmDown : 100 ticks).
const CALM_DOWN: i32 = 100;

#[derive(Clone, Debug, Default)]
pub(crate) struct Yamaneko {
    pub(crate) trusting: bool,
    /// Ticks de vie : mefiant, il s'en va passe 2 400 (Ocelot.removeWhenFarAway).
    pub(crate) lived: u32,
    calm: i32,
    /// La place et le regard du joueur qui le tente, au tick ou il etait plus loin que 6 blocs.
    seen: Option<(u32, Vec3, f64, f64)>,
    prey: Option<u32>,
}
crate::coutures::suit!(Yamaneko: seen);

impl Server {
    /// Le poisson cru donne a un yamaneko mefiant (Ocelot.mobInteract) : a 3 blocs au plus, une chance sur trois
    /// qu'il fasse confiance. Vrai s'il a ete traite.
    pub(crate) fn yamaneko_interact(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let (pos, creative, held) = (Vec3::from(c.pos), c.mode == shared::rules::CREATIVE, c.held());
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::YAMANEKO && !m.yamaneko.trusting) else { return false };
        if !held.is_some_and(|h| mk::food(mk::YAMANEKO, h)) {
            return false;
        }
        // Trop loin : rien ne se passe (et le poisson ne le fait pas s'accoupler).
        if m.pos.distance(pos) >= 3.0 {
            return true;
        }
        let at = m.pos;
        let won = self.rng.range(0, 3) == 0;
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
            m.yamaneko.trusting = won;
        }
        self.sound(cell(at), shared::proto::sound::YAMANEKO, if won { S_TRUST } else { S_SMOKE });
        self.info(id, if won { "Le yamaneko vous fait confiance" } else { "Le yamaneko se méfie encore" });
        if !creative {
            if let Some(c) = self.clients.get_mut(&id) {
                if let Some(st) = c.inv[c.sel] {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                    c.inv_dirty = true;
                }
            }
        }
        true
    }

    /// EPICUBE_DEMO=yamaneko : une clairiere de bambous devant le joueur ; deux yamaneko en confiance et un petit.
    pub(crate) fn demo_yamaneko(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 => GRASS,
                        _ => DIRT,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, z, baby) in [(-2.0, 5.0, false), (1.5, 6.0, false), (0.0, 4.0, true)] {
            let id = self.next_drop;
            self.spawn_mob(mk::YAMANEKO, Vec3::new(o[0] as f64 + x + 0.5, o[1] as f64, o[2] as f64 + z), if baby { -mk::BABY_TIME } else { 0.0 }, 10.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.yamaneko.trusting = true;
                m.yaw = std::f64::consts::PI * 0.8;
                m.wander = Vec3::ZERO;
                m.timer = 1e9;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de yamaneko ; `busy` : un partenaire l'appelle.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn yamaneko_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], offhands: &HashMap<u32, shared::items::Id>, speed: f64, paths: &mut u32, acts: &mut Vec<Act>, busy: bool) -> Option<(Vec3, Option<Vec3>)> {
        m.yamaneko.lived = m.yamaneko.lived.saturating_add(1);
        m.yamaneko.calm -= 1;
        // La chasse passe avant tout : une chance sur dix par tick de choisir sa proie, a 15 blocs.
        if m.yamaneko.prey.is_some_and(|p| scene.body(p).is_none_or(|b| b.pos.distance(m.pos) > 15.0)) {
            m.yamaneko.prey = None;
        }
        if m.yamaneko.prey.is_none() && m.age >= 0.0 && !busy && self.rng.range(0, 10) == 0 {
            m.yamaneko.prey = scene
                .bodies
                .iter()
                .filter(|b| (b.kind == mk::CHICKEN || (b.kind == mk::UMIGAME && b.baby)) && b.pos.distance(m.pos) <= 15.0)
                .min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)))
                .map(|b| b.id);
        }
        if let Some(b) = m.yamaneko.prey.and_then(|id| scene.body(id)) {
            let to = Vec3::new(b.pos.x - m.pos.x, 0.0, b.pos.z - m.pos.z);
            let (flat, dir) = (to.length(), to.normalize_or_zero());
            // LeapAtTargetGoal (0,3) : de 2 a 4 blocs, une fois sur cinq.
            if m.on_ground && (2.0..4.0).contains(&flat) && self.rng.range(0, 5) == 0 {
                m.vel = dir * 6.0 + Vec3::Y * 6.0;
            }
            let reach = m.dims().0 * 2.0 + b.hw;
            if flat < reach && (b.pos.y - m.pos.y).abs() < 1.5 && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                acts.push(Act::Bite(b.id, m.melee(), dir, m.id));
                self.sound(cell(m.pos), shared::proto::sound::YAMANEKO, S_HISS);
            }
            // OcelotAttackGoal : il bondit (1,33) a moins de 4 blocs, hors de portee de griffe ; a pas de loup (0,6)
            // a 15 blocs ; plus loin, au pas (0,8).
            let pace = if flat > reach && flat < 4.0 { 1.33 } else if flat < 15.0 { 0.6 } else { 0.8 };
            return Some((steer(&self.srv.world, m, b.pos, speed * mk::pace(pace), self.srv.rules.difficulty, &mut self.rng, paths), Some(dir)));
        }
        if m.yamaneko.trusting || busy {
            return None;
        }
        // Le joueur qui le tente : du poisson cru en main, a 10 blocs, immobile a moins de 6.
        let holds = |pid: u32, held: Option<shared::items::Id>| held.is_some_and(|h| mk::food(mk::YAMANEKO, h)) || offhands.get(&pid).is_some_and(|h| mk::food(mk::YAMANEKO, *h));
        let tempter = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < m.tempt_range() && holds(p.0, p.2)).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)));
        if let (Some(p), true) = (tempter, m.yamaneko.calm <= 0) {
            let (yaw, pitch) = scene.poses.get(&p.0).map_or((0.0, 0.0), |q| (q.1, q.2));
            let near = p.1.distance(m.pos) < 6.0;
            let scared = match m.yamaneko.seen {
                Some((id, at, y, x)) if near && id == p.0 => at.distance_squared(p.1) > 0.01 || (y - yaw).to_degrees().abs() > 5.0 || (x - pitch).to_degrees().abs() > 5.0,
                _ => false,
            };
            if scared {
                m.yamaneko.calm = CALM_DOWN;
                m.yamaneko.seen = None;
            } else {
                if !near || m.yamaneko.seen.is_none_or(|s| s.0 != p.0) {
                    m.yamaneko.seen = Some((p.0, p.1, yaw, pitch));
                }
                let dir = Vec3::new(p.1.x - m.pos.x, 0.0, p.1.z - m.pos.z).normalize_or_zero();
                let want = if p.1.distance(m.pos) > 2.5 { steer(&self.srv.world, m, p.1, speed * mk::pace(0.6), self.srv.rules.difficulty, &mut self.rng, paths) } else { Vec3::ZERO };
                return Some((want, Some(dir)));
            }
        } else {
            m.yamaneko.seen = None;
        }
        // OcelotAvoidEntityGoal : il fuit les joueurs (ni creatifs ni spectateurs) a 16 blocs.
        let threat = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < 16.0).map(|p| p.1).min_by(|a, b| a.distance(m.pos).total_cmp(&b.distance(m.pos)));
        if let Some(t) = threat {
            let away = Vec3::new(m.pos.x - t.x, 0.0, m.pos.z - t.z).normalize_or_zero();
            let pace = if t.distance(m.pos) < 7.0 { 1.33 } else { 0.8 };
            return Some((away * speed * mk::pace(pace), Some(away)));
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn glade() -> (Server, Vec3) {
        let mut srv = Server::new(7, None);
        srv.spawning = false;
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -20..=20 {
            for dx in -20..=20 {
                srv.world.set([8 + dx, 299, 8 + dz], GRASS, 0);
                for dy in 0..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, Vec3::new(8.5, 300.0, 8.5))
    }

    fn cat(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// D9q : il fuit le joueur ; le poisson donne de pres le met en confiance (une fois sur trois), puis le fait
    /// s'accoupler ; en confiance, il ne fuit plus.
    #[test]
    fn fish_earns_its_trust() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMANEKO, at, 0.0, 10.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.wander = Vec3::ZERO;
        m.timer = 1e9;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 5.0, at.y, at.z]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(cat(&srv, id).pos.distance(at + Vec3::new(5.0, 0.0, 0.0)) > 6.0, "il fuit");
        let p = cat(&srv, id).pos;
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos = [p.x + 1.5, p.y, p.z];
        c.inv[0] = Some(Stack::new(items::RAW_FISH, 64));
        let mut fed = 0;
        while !cat(&srv, id).yamaneko.trusting && fed < 60 {
            srv.interact(1, id);
            fed += 1;
        }
        assert!(cat(&srv, id).yamaneko.trusting, "en confiance apres {fed} poissons");
        srv.interact(1, id);
        assert!(cat(&srv, id).love > 0.0, "le poisson le fait s'accoupler");
        // De loin, le poisson ne sert a rien a un mefiant.
        let other = srv.next_drop;
        srv.spawn_mob(mk::YAMANEKO, at + Vec3::new(-8.0, 0.0, 0.0), 0.0, 10.0);
        srv.clients.get_mut(&1).unwrap().pos = [at.x - 2.0, at.y, at.z];
        srv.interact(1, other);
        assert!(!cat(&srv, other).yamaneko.trusting);
        // En confiance, il ne fuit pas.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.pos = at;
        m.vel = Vec3::ZERO;
        m.love = 0.0;
        srv.clients.get_mut(&1).unwrap().pos = [at.x + 3.0, at.y, at.z];
        srv.clients.get_mut(&1).unwrap().inv[0] = None;
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(cat(&srv, id).pos.distance(at) < 2.0, "il ne fuit plus");
    }

    /// D9q : qui tient du poisson sans bouger le voit approcher ; qui bouge a 6 blocs l'effraie.
    #[test]
    fn still_fish_holders_tempt_it() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMANEKO, at, 0.0, 10.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.wander = Vec3::ZERO;
        m.timer = 1e9;
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [at.x + 8.0, at.y, at.z]);
        cl.ready = true;
        cl.inv[0] = Some(Stack::new(items::RAW_SAKE, 1));
        srv.clients.insert(1, cl);
        for _ in 0..80 {
            srv.tick_mobs();
        }
        let d = cat(&srv, id).pos.distance(at + Vec3::new(8.0, 0.0, 0.0));
        assert!(d < 4.0, "il approche ({d})");
        assert_eq!(cat(&srv, id).yamaneko.calm.max(0), 0);
        srv.clients.get_mut(&1).unwrap().pos[2] += 0.5;
        srv.tick_mobs();
        assert!(cat(&srv, id).yamaneko.calm > 90, "effraye");
        let before = cat(&srv, id).pos.distance(Vec3::from(srv.clients[&1].pos));
        for _ in 0..20 {
            srv.tick_mobs();
        }
        assert!(cat(&srv, id).pos.distance(Vec3::from(srv.clients[&1].pos)) > before + 1.0, "il s'enfuit");
    }

    /// D9q : il chasse la grue.
    #[test]
    fn it_hunts_cranes() {
        let (mut srv, at) = glade();
        let id = srv.next_drop;
        srv.spawn_mob(mk::YAMANEKO, at, 0.0, 10.0);
        let crane = srv.next_drop;
        srv.spawn_mob(mk::CHICKEN, at + Vec3::new(6.0, 0.0, 0.0), 0.0, 4.0);
        for m in srv.mobs.iter_mut() {
            m.wander = Vec3::ZERO;
            m.timer = 1e9;
        }
        let _ = id;
        let mut caught = false;
        for _ in 0..600 {
            srv.tick_mobs();
            if !srv.mobs.iter().any(|m| m.id == crane) {
                caught = true;
                break;
            }
        }
        assert!(caught, "la grue est prise");
    }
}

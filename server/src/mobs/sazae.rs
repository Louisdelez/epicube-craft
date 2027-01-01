//! La sazae-oni, l'oni de la coquille turban (le shulker de Minecraft 26.3, Shulker) : 30 PV, une boite d'un bloc
//! tenue au sol, qui ne bouge que pour se teleporter.
//! - Fermee (rawPeekAmount 0), elle a 20 d'armure de plus et les fleches rebondissent sur elle (Shulker.hurt :
//!   AbstractArrow) ; c'est ainsi qu'on la trouve au repos.
//! - Sans cible, une fois sur quarante elle s'entrouvre (30) pendant 20, 40 ou 60 ticks (ShulkerPeekGoal).
//! - Elle prend pour cible le joueur le plus proche qu'elle voit dans une boite de 16 blocs autour d'elle et de 4 de
//!   haut (ShulkerNearestAttackGoal), une fois sur dix ticks ; celui qui la blesse aussi (HurtByTargetGoal). Elle le
//!   garde a 16 blocs tant qu'elle ne l'a pas perdu de vue trois secondes.
//! - Avec une cible, elle s'ouvre grand (100) et tire une balle toutes les 20 + 10 x [0, 9] ticks (ShulkerAttackGoal).
//! - Blessee sous la moitie de sa vie, une fois sur quatre elle se teleporte (teleportSomewhere : cinq essais a
//!   8 blocs au plus, sur un sol, dans l'air libre) ; de meme quand son appui disparait.
//! - Ouverte et touchee par une balle (et pas teleportee pour sa blessure), elle se teleporte et laisse a sa place une
//!   petite soeur, sauf avec une chance de (n - 1) / 5, n etant le nombre de sazae-oni a 8 blocs
//!   (hitByShulkerBullet).
//! - Elle laisse sa coquille une fois sur deux, 6,25 % de plus par niveau de Butin ; 5 points d'experience.
//! - En paisible, elle s'en va, ses balles aussi.
//! La balle (ShulkerBullet) avance par lignes droites le long des axes vers sa proie, a 0,15 bloc par tick gagnant
//! 2,5 % par tick ; elle change d'axe tous les 10 a 50 ticks, ou en arrivant contre un bloc ou dans l'axe de sa proie.
//! Sans proie, elle tombe. Elle blesse de 4 et fait leviter 10 secondes (Levitation, 200 ticks) ; un coup la detruit.
use super::*;

/// Le genre de la balle de la sazae-oni.
pub(crate) const BULLET: shared::mobs::Espece = 15;
/// Ses degats.
const HIT: f64 = 4.0;
/// Sa Levitation : 200 ticks.
pub(super) const LEVITATE: i32 = 200;
/// L'armure de plus de la sazae-oni fermee (Shulker.COVERED_ARMOR_MODIFIER).
pub(crate) const COVERED_ARMOR: f64 = 20.0;
/// Entrouverte, grande ouverte.
const PEEK: u8 = 30;
const OPEN: u8 = 100;
/// Sa vue : 16 blocs (attribut de suivi), 4 de haut.
const SIGHT: f64 = 16.0;
const SIGHT_Y: f64 = 4.0;
/// Au-dela de 20 blocs, elle lache sa cible (ShulkerAttackGoal : 400).
const LOSE: f64 = 20.0;

/// L'etat d'une sazae-oni.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Sazae {
    /// Son ouverture voulue, de 0 (fermee) a 100 (rawPeekAmount).
    pub(crate) peek: u8,
    /// Les ticks qu'elle reste encore entrouverte.
    peek_t: i32,
    /// Les ticks avant son prochain tir.
    attack_t: i32,
    /// Sa vie au tick precedent : ce qu'elle a perdu depuis.
    last_hp: f64,
    /// Une balle l'a touchee depuis le tick precedent.
    pub(crate) struck: bool,
    /// L'etat que les joueurs en voient.
    shown: i16,
    /// La face ou elle s'accroche (voir `FACES` : 0 au sol, 1 au plafond, puis les murs).
    pub(crate) face: u8,
}

/// Ou elle peut s'accrocher, dans l'ordre ou elle les essaie (Direction.values : bas, haut, nord, sud, ouest, est) :
/// la direction du bloc qui la porte.
pub(crate) const FACES: [[i32; 3]; 6] = [[0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]];

/// La premiere face pleine autour de la case `c` (Shulker.findAttachableSurface).
fn attach(world: &World, c: [i32; 3]) -> Option<u8> {
    FACES.iter().position(|d| world.get([c[0] + d[0], c[1] + d[1], c[2] + d[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm))).map(|f| f as u8)
}

/// La course d'une balle : sa proie, l'axe qu'elle suit, les ticks avant d'en changer, la vitesse vers laquelle elle
/// tend (en blocs par tick).
#[derive(Clone, Debug)]
pub(crate) struct Homing {
    pub(crate) target: Option<u32>,
    dir: Option<u8>,
    steps: i32,
    delta: Vec3,
}
crate::coutures::suit!(Homing: delta);

/// Les six directions : est, ouest, haut, bas, sud, nord.
const DIRS: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];

/// Fermee : ni entrouverte ni ouverte.
pub(crate) fn shut(m: &Mob) -> bool {
    m.kind == mk::SAZAE_ONI && m.sazae.peek == 0
}

/// Ce que les joueurs en voient : son ouverture (bits 0 a 6), sa teinture (bits 8 a 12, 0 pour sa couleur
/// naturelle), sa face d'accroche (bit 7 et bits 13 a 14).
pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    let f = m.sazae.face as i16;
    (m.kind == mk::SAZAE_ONI).then(|| m.sazae.peek.min(100) as i16 | ((f & 1) << 7) | ((m.pet.variant as i16 & 31) << 8) | ((f >> 1) << 13))
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    let s = shown_state(m)?;
    (s != m.sazae.shown).then(|| {
        m.sazae.shown = s;
        s
    })
}

/// Ce qu'elle laisse : sa coquille, une fois sur deux, 6,25 % de plus par niveau de Butin.
pub(crate) fn loot(looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if rng.d() < 0.5 + 0.0625 * looting as f64 {
        vec![Stack::new(items::SAZAE_GARA, 1)]
    } else {
        Vec::new()
    }
}

/// Une case ou se poser : de l'air, personne, et une face pleine ou s'accrocher (sol, plafond ou mur) : laquelle.
fn free_spot(world: &World, c: [i32; 3], busy: &[Vec3]) -> Option<u8> {
    if c[1] <= 0 || !world.get(c).is_some_and(|(b, _)| b == AIR) || busy.iter().any(|p| cell(*p) == c) {
        return None;
    }
    attach(world, c)
}

impl Server {
    /// Une petite soeur nait la ou se tenait la sazae-oni dedoublee, sauf avec une chance de (n - 1) / 5.
    pub(super) fn sazae_bud(&mut self, at: Vec3, variant: u8) {
        let n = self.mobs.iter().filter(|m| m.kind == mk::SAZAE_ONI && m.hp > 0.0 && (m.pos - at).abs().max_element() <= 8.5).count();
        if (self.rng.d() as f32) < (n as f32 - 1.0) / 5.0 {
            return;
        }
        let id = self.next_drop;
        self.spawn_mob(mk::SAZAE_ONI, at, 0.0, mk::max_hp(mk::SAZAE_ONI));
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.pet.variant = variant;
        }
    }

    /// Une balle part vers sa proie, d'abord hors de l'axe vertical (ShulkerBullet : son axe d'accroche).
    pub(super) fn sazae_bullet(&mut self, from: Vec3, by: u32, target: u32) {
        let id = self.next_drop;
        self.next_drop += 1;
        let mut aim = Homing { target: Some(target), dir: Some(2), steps: 0, delta: Vec3::ZERO };
        let goal = self.clients.get(&target).map(|c| Vec3::from(c.pos));
        turn(&self.world, &mut self.rng, from, &mut aim, goal, Some(1));
        let vel = Vec3::ZERO;
        self.broadcast(ServerMsg::ProjSpawn { id, pos: from.to_array(), vel: vel.to_array(), kind: BULLET }, None);
        let tireur = self.auteur(by);
        self.projs.push(Proj { id, pos: from, vel, age: 0.0, kind: BULLET, dmg: HIT, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: Some(aim), by: Some(by), tireur });
        self.sound(cell(from), shared::proto::sound::SAZAE, 2);
    }

    /// Un coup dans le vide detruit la balle a portee du bras, sous le regard (ShulkerBullet.hurtServer).
    pub(crate) fn strike_bullet(&mut self, player: u32) -> bool {
        let Some(c) = self.clients.get(&player).filter(|c| !c.dead) else { return false };
        let eye = c.eye();
        let look = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let best = self
            .projs
            .iter()
            .filter(|p| p.kind == BULLET)
            .map(|p| (p.id, p.pos, (p.pos - eye).dot(look)))
            .filter(|(_, pos, t)| (0.0..=okubi::REACH + 0.5).contains(t) && (eye + look * *t).distance(*pos) <= 0.6)
            .min_by(|a, b| a.2.total_cmp(&b.2));
        let Some((id, pos, _)) = best else { return false };
        self.projs.retain(|p| p.id != id);
        self.broadcast(ServerMsg::ProjRemove { id }, None);
        self.sound(cell(pos), shared::proto::sound::SAZAE, 4);
        true
    }

    /// Des sazae-oni pour la photo : une fermee, une entrouverte, une ouverte, teintes diverses.
    pub(crate) fn demo_sazae(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..12 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { ZENITH_STONE } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        // Le joueur de la photo est en creatif : elles ne le visent pas, et gardent l'ouverture donnee.
        self.rules.mode = shared::rules::CREATIVE;
        for (k, (dx, peek, variant)) in [(-3.0, 0u8, 0u8), (0.0, PEEK, 0), (3.0, 99, 0), (-1.5, 99, 1 + shared::dyes::RED as u8), (1.5, 60, 1 + shared::dyes::LIGHT_BLUE as u8)].into_iter().enumerate() {
            let id = self.next_drop;
            let z = if k < 3 { 6.5 } else { 9.5 };
            self.spawn_mob(mk::SAZAE_ONI, Vec3::new(o[0] as f64 + 0.5 + dx, o[1] as f64, o[2] as f64 + z), 0.0, 30.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.sazae.peek = peek;
                m.sazae.peek_t = i32::MAX;
                m.pet.variant = variant;
                m.yaw = std::f64::consts::PI;
            }
        }
    }
}

/// Le dessous d'une balle, au debut de chaque tick : son axe, puis sa vitesse (ShulkerBullet.tick). `goal` : les
/// pieds de sa proie ; sans proie elle tombe.
pub(super) fn steer(world: &World, rng: &mut Rng, pos: Vec3, vel: &mut Vec3, aim: &mut Homing, goal: Option<Vec3>) {
    let Some(goal) = goal else {
        aim.target = None;
        vel.y -= shared::physics::G * DT;
        return;
    };
    // L'axe : il en change au bout de ses pas, contre un bloc, ou dans l'axe de sa proie.
    if aim.steps > 0 {
        aim.steps -= 1;
        if aim.steps == 0 {
            let axis = aim.dir.map(|d| d / 2);
            turn(world, rng, pos, aim, Some(goal), axis);
        }
    }
    if let Some(d) = aim.dir {
        let here = cell(pos);
        let s = DIRS[d as usize];
        let next = [here[0] + s[0], here[1] + s[1], here[2] + s[2]];
        let target = cell(goal + Vec3::Y * 0.9);
        let axis = d / 2;
        if world.get(next).is_none_or(|(b, bm)| blocks::solid(b, bm)) || here[axis as usize] == target[axis as usize] {
            turn(world, rng, pos, aim, Some(goal), Some(axis));
        }
    }
    // La vitesse tend vers celle de son axe, qui croit de 2,5 % par tick jusqu'a un bloc par tick.
    aim.delta = (aim.delta * 1.025).clamp(Vec3::splat(-1.0), Vec3::splat(1.0));
    let v = *vel * DT;
    *vel = (v + (aim.delta - v) * 0.2) / DT;
}

/// Choisit l'axe suivant hors de l'axe `skip` (selectNextMoveDirection) : vers sa proie si la voie est libre, sinon au
/// hasard ; a moins de 2 blocs de sa proie, droit sur elle.
fn turn(world: &World, rng: &mut Rng, pos: Vec3, aim: &mut Homing, goal: Option<Vec3>, skip: Option<u8>) {
    let (target, ty) = match goal {
        Some(g) => (cell(g + Vec3::Y * 0.9), 0.9),
        None => {
            let c = cell(pos);
            ([c[0], c[1] - 1, c[2]], 0.5)
        }
    };
    let mut to = Vec3::new(target[0] as f64 + 0.5, target[1] as f64 + ty, target[2] as f64 + 0.5);
    let centre = Vec3::new(target[0] as f64 + 0.5, target[1] as f64 + 0.5, target[2] as f64 + 0.5);
    let mut pick = None;
    if centre.distance(pos) >= 2.0 {
        let here = cell(pos);
        let air = |d: usize| {
            let s = DIRS[d];
            world.get([here[0] + s[0], here[1] + s[1], here[2] + s[2]]).is_some_and(|(b, _)| b == AIR)
        };
        let mut options = Vec::new();
        for axis in 0..3usize {
            if skip == Some(axis as u8) {
                continue;
            }
            if here[axis] < target[axis] && air(axis * 2) {
                options.push(axis * 2);
            } else if here[axis] > target[axis] && air(axis * 2 + 1) {
                options.push(axis * 2 + 1);
            }
        }
        let mut d = rng.range(0, 6) as usize;
        if options.is_empty() {
            let mut tries = 5;
            while !air(d) && tries > 0 {
                d = rng.range(0, 6) as usize;
                tries -= 1;
            }
        } else {
            d = options[rng.range(0, options.len() as i32) as usize];
        }
        let s = DIRS[d];
        to = pos + Vec3::new(s[0] as f64, s[1] as f64, s[2] as f64);
        pick = Some(d as u8);
    }
    aim.dir = pick;
    let diff = to - pos;
    let len = diff.length();
    aim.delta = if len == 0.0 { Vec3::ZERO } else { diff / len * 0.15 };
    aim.steps = 10 + rng.range(0, 5) * 10;
}

/// Ce que fait une balle qui touche un joueur : 4 de degats (selon la difficulte), et la Levitation s'il est blesse.
impl Server {
    pub(super) fn bullet_hits_player(&mut self, id: u32, knock: Vec3) {
        self.blame = Some(crate::sommeil::Auteur::espece(mk::SAZAE_ONI));
        let dmg = shared::rules::scale_damage(HIT, self.rules.difficulty);
        if dmg > 0.0 && self.hurt(id, dmg, crate::blessure::Dmg::Projectile, knock, false, shared::proto::blow::PLAIN) == crate::Struck::Hurt {
            self.give_effect(id, shared::effects::Effect::new(shared::effects::LEVITATION, 0, LEVITATE));
        }
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick de sazae-oni. `busy` : ou se tiennent les autres creatures.
    pub(super) fn sazae_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], busy: &[Vec3], acts: &mut Vec<Act>) {
        m.vel = Vec3::ZERO;
        if self.srv.rules.difficulty == shared::rules::PEACEFUL {
            m.dead = true;
            return;
        }
        // Son appui disparu, elle s'accroche a une autre face de sa case, sinon elle va ailleurs
        // (Shulker.findNewAttachment).
        let c = cell(m.pos);
        let d = FACES[m.sazae.face.min(5) as usize];
        if m.hp > 0.0 && !self.srv.world.get([c[0] + d[0], c[1] + d[1], c[2] + d[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm)) {
            match attach(&self.srv.world, c) {
                Some(f) => m.sazae.face = f,
                None => {
                    self.sazae_blink(m, busy);
                }
            }
        }
        // Blessee : la teleportation, sinon le dedoublement ; et sa riposte.
        let struck = std::mem::take(&mut m.sazae.struck);
        if m.sazae.last_hp > 0.0 && m.hp < m.sazae.last_hp && m.hp > 0.0 {
            let from = m.pos;
            if m.hp < m.max_hp() * 0.5 && self.rng.range(0, 4) == 0 {
                self.sazae_blink(m, busy);
            } else if struck && m.sazae.peek > 0 && self.sazae_blink(m, busy) {
                acts.push(Act::SazaeBud(from, m.pet.variant));
            }
            if let Some((who, _)) = m.slayer.filter(|(w, _)| players.iter().any(|p| p.0 == *w && !p.3)) {
                m.target = Some(who);
                m.unseen = 0;
            }
        }
        m.sazae.last_hp = m.hp;
        let eye = m.pos + Vec3::Y * 0.5;
        // Sa cible : a portee, vue au moins toutes les trois secondes.
        if let Some(t) = m.target {
            match players.iter().find(|p| p.0 == t && !p.3 && p.1.distance(m.pos) <= SIGHT) {
                Some(p) => {
                    if shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62) {
                        m.unseen = 0;
                    } else {
                        m.unseen += 1;
                    }
                    if m.unseen > 60 {
                        m.target = None;
                    }
                }
                None => m.target = None,
            }
        }
        if m.target.is_none() && self.rng.range(0, 10) == 0 {
            m.target = players
                .iter()
                .filter(|p| !p.3 && (p.1.x - m.pos.x).abs() <= SIGHT + 0.5 && (p.1.z - m.pos.z).abs() <= SIGHT + 0.5 && (p.1.y - m.pos.y).abs() <= SIGHT_Y + 1.0)
                .filter(|p| shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62))
                .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                .map(|p| p.0);
            m.unseen = 0;
        }
        let before = m.sazae.peek;
        let prey = m.target.and_then(|t| players.iter().find(|p| p.0 == t)).map(|p| p.1);
        match prey {
            Some(at) => {
                // Elle s'ouvre grand et tire (ShulkerAttackGoal).
                if m.sazae.peek != OPEN {
                    m.sazae.peek = OPEN;
                    m.sazae.peek_t = 0;
                    m.sazae.attack_t = 20;
                }
                m.yaw = (at.x - m.pos.x).atan2(at.z - m.pos.z);
                m.sazae.attack_t -= 1;
                if at.distance(m.pos) < LOSE {
                    if m.sazae.attack_t <= 0 {
                        m.sazae.attack_t = 20 + self.rng.range(0, 10) * 10;
                        acts.push(Act::SazaeShot(m.pos + Vec3::Y * 0.5, m.id, m.target.unwrap_or(0)));
                    }
                } else {
                    m.target = None;
                }
            }
            None => {
                if m.sazae.peek == OPEN {
                    m.sazae.peek = 0;
                }
                // Elle s'entrouvre un moment (ShulkerPeekGoal).
                if m.sazae.peek_t > 0 {
                    m.sazae.peek_t -= 1;
                    if m.sazae.peek_t == 0 {
                        m.sazae.peek = 0;
                    }
                } else if self.rng.range(0, 40) == 0 {
                    m.sazae.peek_t = 20 * (self.rng.range(0, 3) + 1);
                    m.sazae.peek = PEEK;
                }
            }
        }
        if (before == 0) != (m.sazae.peek == 0) {
            self.sound(cell(eye), shared::proto::sound::SAZAE, if before == 0 { 0 } else { 1 });
        }
    }

    /// Se teleporte : cinq essais a 8 blocs au plus (Shulker.teleportSomewhere). Vrai si elle est partie.
    pub(super) fn sazae_blink(&mut self, m: &mut Mob, busy: &[Vec3]) -> bool {
        let c = cell(m.pos);
        for _ in 0..5 {
            let t = [c[0] + self.rng.range(-8, 9), c[1] + self.rng.range(-8, 9), c[2] + self.rng.range(-8, 9)];
            let Some(face) = free_spot(&self.srv.world, t, busy).filter(|_| t != c) else { continue };
            m.sazae.face = face;
            m.pos = Vec3::new(t[0] as f64 + 0.5, t[1] as f64, t[2] as f64 + 0.5);
            m.sazae.peek = 0;
            m.sazae.peek_t = 0;
            m.target = None;
            self.sound(t, shared::proto::sound::SAZAE, 3);
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn sazae(srv: &mut Server, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(mk::SAZAE_ONI, at, 0.0, mk::max_hp(mk::SAZAE_ONI));
        id
    }

    fn join(srv: &mut Server, at: [f64; 3]) -> (u32, std::sync::mpsc::Receiver<ServerMsg>) {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        (1, rx)
    }

    fn place(srv: &mut Server, id: u32, at: [f64; 3]) {
        if let Some(c) = srv.clients.get_mut(&id) {
            c.pos = at;
        }
    }

    fn find(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).unwrap()
    }

    /// D13d : fermee, la sazae-oni a 20 d'armure et repousse les fleches ; elle s'entrouvre seule, s'ouvre et tire sur
    /// un joueur a sa vue, dont la balle le suit, le blesse de 4 et le fait leviter.
    #[test]
    fn the_sazae_oni_hides_peeks_and_shoots() {
        let s = mk::sheet(mk::SAZAE_ONI);
        assert_eq!((s.hp, s.size), (30.0, (0.5, 1.0)));
        assert!(mk::hostile(mk::SAZAE_ONI) && !crate::naissance::despawns(mk::SAZAE_ONI));
        let mut srv = Server::new(7, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let at = Vec3::new(0.5, y, 0.5);
        let id = sazae(&mut srv, at);
        assert_eq!(montures::defense(&srv.world, find(&srv, id)).0, COVERED_ARMOR);
        // Seule, elle s'entrouvre de temps en temps, et reste a sa place.
        let mut peeked = 0;
        for _ in 0..800 {
            srv.tick += 1;
            srv.tick_mobs();
            if find(&srv, id).sazae.peek == PEEK {
                peeked += 1;
            }
        }
        assert!(peeked > 40 && peeked < 700, "{peeked}");
        assert_eq!(cell(find(&srv, id).pos), cell(at));
        // Un joueur a 6 blocs : elle s'ouvre et tire.
        let (p, rx) = join(&mut srv, [6.5, y, 0.5]);
        let hp = srv.clients[&p].hp;
        let mut shots = 0;
        for _ in 0..120 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_projs();
            shots = shots.max(srv.projs.iter().filter(|q| q.kind == BULLET).count());
        }
        assert_eq!(find(&srv, id).sazae.peek, OPEN);
        assert!(montures::defense(&srv.world, find(&srv, id)).0 < 1.0, "ouverte, elle n'a plus son armure");
        assert!(shots >= 1);
        // La balle finit par le toucher (parfois des le premier tir) : blesse, il levite.
        let mut levitating = false;
        for _ in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_projs();
            if srv.clients[&p].effects.has(shared::effects::LEVITATION) {
                levitating = true;
                break;
            }
            place(&mut srv, p, [6.5, y, 0.5]);
        }
        assert!(levitating && srv.clients[&p].hp < hp, "{}", srv.clients[&p].hp);
        drop(rx);
    }

    /// Un coup dans le vide detruit la balle ; la balle sans proie tombe ; en paisible tout s'en va.
    #[test]
    fn the_bullet_is_struck_and_falls() {
        let mut srv = Server::new(7, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let (p, _rx) = join(&mut srv, [0.5, y, 0.5]);
        if let Some(c) = srv.clients.get_mut(&p) {
            (c.yaw, c.pitch) = (0.0, 0.0);
        }
        let eye = srv.clients[&p].eye();
        srv.sazae_bullet(eye + Vec3::Z * 2.0, 999, p);
        assert!(srv.strike_bullet(p));
        assert!(srv.projs.is_empty());
        // Sans proie, elle tombe au sol.
        srv.sazae_bullet(Vec3::new(20.5, y + 6.0, 20.5), 999, 12345);
        for _ in 0..80 {
            srv.tick += 1;
            srv.tick_projs();
        }
        assert!(srv.projs.is_empty());
        // En paisible.
        let id = sazae(&mut srv, Vec3::new(5.5, y, 5.5));
        srv.rules.difficulty = shared::rules::PEACEFUL;
        srv.tick += 1;
        srv.tick_mobs();
        assert!(srv.mobs.iter().all(|m| m.id != id));
    }

    /// Une balle qui touche une sazae-oni ouverte la teleporte et fait naitre une soeur a sa place ; fermee, les
    /// fleches rebondissent sur elle ; son appui ote, elle s'en va ailleurs.
    #[test]
    fn a_bullet_lifts_the_creature_it_hits() {
        let mut srv = Server::new(7, None);
        let y = ground(&mut srv);
        let at = Vec3::new(0.5, y, 0.5);
        srv.spawn_mob(mk::COW, at, 0.0, 10.0);
        let cow = srv.mobs.last().unwrap().id;
        srv.projs.push(Proj { id: 77, pos: at + Vec3::new(-1.5, 0.7, 0.0), vel: Vec3::X * 10.0, age: 0.0, kind: BULLET, dmg: HIT, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(999), tireur: None });
        for _ in 0..4 {
            srv.tick_projs();
        }
        let m = find(&srv, cow);
        assert_eq!(m.hp, 6.0);
        assert!(m.fx.list.iter().any(|e| e.kind == shared::effects::LEVITATION && e.ticks == LEVITATE));
    }

    #[test]
    fn the_sazae_oni_buds_and_blinks() {
        let mut srv = Server::new(7, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let at = Vec3::new(0.5, y, 0.5);
        let id = sazae(&mut srv, at);
        srv.tick += 1;
        srv.tick_mobs();
        // Fermee : la fleche rebondit.
        srv.projs.push(Proj { id: 77, pos: at + Vec3::new(-2.0, 0.5, 0.0), vel: Vec3::X * 40.0, age: 0.0, kind: 0, dmg: 2.0, crit: false, owner: Some(4242), stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: None, tireur: None });
        for _ in 0..3 {
            srv.tick_projs();
        }
        assert_eq!(find(&srv, id).hp, 30.0);
        // Ouverte et touchee d'une balle : elle part (si elle trouve ou), une soeur reste (sauf malchance).
        let mut budded = false;
        for k in 0..40 {
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                (m.pos, m.hp, m.sazae.last_hp, m.sazae.peek, m.sazae.peek_t) = (at, 30.0, 30.0, OPEN, i32::MAX);
            }
            srv.mobs.retain(|m| m.id == id);
            srv.projs.clear();
            srv.projs.push(Proj { id: 78 + k, pos: at + Vec3::new(-1.5, 0.5, 0.0), vel: Vec3::X * 10.0, age: 0.0, kind: BULLET, dmg: HIT, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(999), tireur: None });
            for _ in 0..4 {
                srv.tick_projs();
            }
            assert_eq!(find(&srv, id).hp, 26.0, "ouverte, elle prend les 4");
            srv.tick += 1;
            srv.tick_mobs();
            let all: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::SAZAE_ONI).collect();
            if all.len() == 2 {
                assert_ne!(cell(find(&srv, id).pos), cell(at), "l'ainee est partie");
                assert!(all.iter().any(|m| cell(m.pos) == cell(at)));
                budded = true;
                break;
            }
        }
        assert!(budded, "une soeur est nee");
        // Son appui ote, elle s'accroche a une autre face de sa case (un mur, le plafond), sinon elle s'en va (elle
        // essaie a chaque tick) : elle tient toujours a un bloc plein.
        let c = cell(find(&srv, id).pos);
        let d = FACES[find(&srv, id).sazae.face as usize];
        srv.world.set([c[0] + d[0], c[1] + d[1], c[2] + d[2]], AIR, 0);
        for _ in 0..100 {
            srv.tick += 1;
            srv.tick_mobs();
            let m = find(&srv, id);
            let (now, d) = (cell(m.pos), FACES[m.sazae.face as usize]);
            if srv.world.get([now[0] + d[0], now[1] + d[1], now[2] + d[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm)) {
                break;
            }
        }
        let m = find(&srv, id);
        let (now, d) = (cell(m.pos), FACES[m.sazae.face as usize]);
        assert!(srv.world.get([now[0] + d[0], now[1] + d[1], now[2] + d[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm)));
        // Sa coquille, une fois sur deux.
        let mut rng = Rng::new(3);
        let n: usize = (0..1000).map(|_| loot(0, &mut rng).len()).sum();
        assert!((440..560).contains(&n), "{n}");
        let n: usize = (0..1000).map(|_| loot(3, &mut rng).len()).sum();
        assert!((620..760).contains(&n), "{n}");
    }
}

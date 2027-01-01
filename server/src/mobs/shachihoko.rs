//! Le shachihoko et son aine, l'o-shachihoko (Guardian et ElderGuardian de Minecraft 26.3 : GuardianAttackGoal,
//! GuardianMoveControl, Guardian.travel, ElderGuardian.customServerAiStep) :
//! - 30 PV, 0,85 de cote ; l'aine 80 PV, 1,9975 ; ils nagent (vitesse 0,5 et 0,3 : la poussee monte d'un huitieme
//!   par tick vers elle, un dixieme de la poussee par tick, frein 0,9), vers un point d'eau tire a 4 blocs alentour
//!   une fois sur quatre-vingts par tick ; arretes, ils coulent doucement ;
//! - hostiles, ils visent le joueur (hors createur et spectateur), l'ika, la hotaru-ika ou l'osanshouo (qui ne fait
//!   pas le mort) le plus proche qu'ils voient a 16 blocs ; le shachihoko seulement au-dela de 3 blocs, et il s'en
//!   ecarte si elle approche ;
//! - le rayon : immobiles, ils le chargent 10 ticks puis 80 (l'aine 60) ; s'ils perdent leur cible de vue, elle
//!   sort de portee ou (le shachihoko) passe a 3 blocs, le rayon s'eteint ; au bout, il blesse d'un coup magique
//!   (1, plus 2 en difficile, plus 2 pour l'aine) puis de leur attaque (6 et 8, a l'echelle de la difficulte),
//!   qui n'ajoute que son ecart au premier (le joueur est encore invulnerable) : 4, 6, 9 selon la difficulte, 5, 8,
//!   12 pour l'aine ; ils se reposent ensuite 60 ticks ;
//! - leurs epines sortent quand ils ne nagent pas : qui les frappe au corps a corps prend 2 (3 en difficile) ;
//! - hors de l'eau, ils se debattent : au sol, un bond de 0,5 et de 0,4 au hasard de cote ; ils n'etouffent pas ;
//! - l'aine, toutes les 1 200 ticks, donne la fatigue de minage III pour 5 minutes aux joueurs en survie et en
//!   aventure a 50 blocs, sauf a qui l'a deja pour une minute au moins ;
//! - morts de la main d'un joueur, 0 a 2 eclats de Ryugu (plus 0 a 1 par niveau de Butin) ; puis, a parts egales,
//!   un saba cru (grille s'ils brulaient), une perle de Ryugu ou rien (une part de plus pour rien chez le
//!   shachihoko : deux sur cinq chacun), chacun plus 0 a 1 par niveau de Butin ; 10 points d'experience.
use super::*;
use shared::proto::Tether;

/// La charge du rayon apres l'amorce : 80 ticks, 60 pour l'aine (getAttackDuration).
pub(crate) fn beam_ticks(kind: shared::mobs::Espece) -> i32 {
    if kind == mk::O_SHACHIHOKO {
        60
    } else {
        80
    }
}
/// L'amorce du rayon (GuardianAttackGoal.start : attackTime = -10).
const LEAD_IN: i32 = 10;
/// Le repos apres un rayon.
const REST: i32 = 60;
/// La portee du rayon (la portee de suivi).
const RANGE: f64 = 16.0;
/// Le shachihoko ne vise qu'au-dela de 3 blocs.
const TOO_CLOSE: f64 = 3.0;
/// Etat montre : les epines sorties.
pub(crate) const SPIKES: i16 = 1;

/// Ce que porte un shachihoko.
#[derive(Clone, Copy, Default)]
pub(crate) struct Shachi {
    /// Ce qu'il vise.
    pub(crate) beam: Option<Tether>,
    /// La charge du rayon, de -10 a la duree.
    pub(crate) t: i32,
    /// Le repos apres un rayon.
    pub(crate) rest: i32,
    /// Ou il nage.
    pub(crate) goal: Option<Vec3>,
    /// Sa poussee (Mob.speed).
    pub(crate) pace: f64,
    /// Ce qu'en voient les joueurs : les epines, le rayon.
    shown: (i16, Option<Tether>),
}
crate::coutures::suit!(Shachi: goal);

/// L'etat a montrer a qui arrive : les epines sorties.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (mk::shachi_kind(m.kind) && m.shachi.goal.is_none()).then_some(SPIKES)
}

/// Le rayon a montrer a qui arrive.
pub(super) fn shown_beam(m: &Mob) -> Option<ServerMsg> {
    let b = m.shachi.beam.filter(|_| mk::shachi_kind(m.kind) && m.shachi.t >= 0)?;
    Some(ServerMsg::Beam { id: m.id, to: Some(b) })
}

/// Ce qu'il laisse : les eclats, puis le saba, la perle ou rien.
pub(crate) fn loot(kind: shared::mobs::Espece, by_player: bool, burning: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    if !by_player {
        return Vec::new();
    }
    let extra = |rng: &mut Rng| if looting > 0 { rng.range(0, looting + 1) } else { 0 };
    let mut out = Vec::new();
    let shards = rng.range(0, 3) + extra(rng);
    if shards > 0 {
        out.push(Stack::new(items::RYUGU_KAKERA, shards as u8));
    }
    let empty = if kind == mk::O_SHACHIHOKO { 2 } else { 1 };
    let pick = rng.range(0, 4 + empty);
    let n = 1 + extra(rng) as u8;
    match pick {
        0 | 1 => out.push(Stack::new(if burning { items::COOKED_FISH } else { items::RAW_FISH }, n)),
        2 | 3 => out.push(Stack::new(items::RYUGU_TAMA, n)),
        _ => {}
    }
    // L'o-shachihoko laisse toujours un kaimen gorge d'eau.
    if kind == mk::O_SHACHIHOKO {
        out.push(Stack::new(shared::kaimen::NURE as items::Id, 1));
        // Le gabarit maki-e de la maree, une fois sur cinq.
        if rng.chance(0.2) {
            out.push(Stack::new(shared::makie::template(shared::makie::TIDE), 1));
        }
    }
    out
}

impl Server {
    /// Un shachihoko peut naitre ici : dans l'eau, de l'eau dessous, sa place libre, et une fois sur vingt s'il voit
    /// le ciel a travers l'eau (Guardian.checkGuardianSpawnRules).
    pub(crate) fn shachi_spawn_rule(&mut self, p: [i32; 3]) -> bool {
        let wet = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == WATER);
        if !wet(p) || !wet([p[0], p[1] - 1, p[2]]) {
            return false;
        }
        let (hw, h) = mk::size(mk::SHACHIHOKO);
        let pos = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        if overlaps(&self.world, pos, hw, h) {
            return false;
        }
        let sky = self.top_solid(p[0], p[2]).is_none_or(|top| top < p[1]);
        !sky || self.rng.range(0, 20) == 0
    }

    /// Un joueur frappe un shachihoko aux epines sorties : elles le piquent (Guardian.hurtServer, 2 points).
    pub(crate) fn shachi_spikes(&mut self, mob_id: u32, player: u32) {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && mk::shachi_kind(m.kind) && m.shachi.goal.is_none()) else { return };
        let from = m.pos;
        let Some(c) = self.clients.get(&player) else { return };
        let away = Vec3::new(c.pos[0] - from.x, 0.0, c.pos[2] - from.z).normalize_or_zero();
        self.blame = Some(crate::sommeil::Auteur::espece(mk::SHACHIHOKO));
        self.hurt_player_as(player, 2.0, away * 4.0, crate::blessure::Dmg::Thorns);
        self.sound(cell(from), shared::proto::sound::SHACHI, 1);
    }

    /// Vitrine : un bassin, un shachihoko et son aine.
    pub(crate) fn demo_shachi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=16 {
            for x in -9i32..=9 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                let pool = z >= 2 && x.abs() <= 8;
                for dy in -8..30 {
                    let b = match dy {
                        _ if dy >= 0 => AIR,
                        -1 if !pool => SAND,
                        -7..=-1 if pool => WATER,
                        _ => SAND,
                    };
                    self.world.set([p[0], o[1] + dy, p[1]], b, 0);
                }
            }
        }
        self.world.updates.clear();
        for (x, y, z, kind) in [(-2.5, -3.0, 7.5, mk::SHACHIHOKO), (3.5, -5.5, 10.5, mk::O_SHACHIHOKO)] {
            let id = self.next_drop;
            self.spawn_mob(kind, Vec3::new(o[0] as f64 + x, o[1] as f64 + y, o[2] as f64 + z), 0.0, mk::max_hp(kind));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.pet.kept, m.yaw, m.shachi.rest) = (true, std::f64::consts::PI, 400);
            }
        }
    }
}

/// Ce que vise un shachihoko, hors des joueurs : l'ika, la hotaru-ika, l'osanshouo qui ne fait pas le mort
/// (GuardianAttackSelector).
fn prey(kind: shared::mobs::Espece) -> bool {
    matches!(kind, mk::IKA | mk::HOTARU_IKA | mk::OSANSHOUO)
}

/// De l'eau la.
fn water(world: &World, p: Vec3) -> bool {
    world.get(cell(p)).is_some_and(|(b, _)| b == WATER)
}

impl crate::tour::Tour<'_> {
    /// Un tick de shachihoko : l'aura de l'aine, la cible, le rayon, la nage ou le bond hors de l'eau.
    pub(super) fn shachi_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], scene: &compagnons::Scene, acts: &mut Vec<Act>) {
        let elder = m.kind == mk::O_SHACHIHOKO;
        let (hw, h) = m.dims();
        let eye = m.pos + Vec3::Y * h * 0.5;
        let wet = water(&self.srv.world, eye);
        if elder && (self.srv.tick + m.id as u64) % 1200 == 0 {
            self.elder_curse(m.pos);
        }
        m.shachi.rest = (m.shachi.rest - 1).max(0);
        // La cible : celle qu'il tient, tant qu'il la voit, a portee (et, pour le shachihoko, pas trop pres).
        let where_is = |t: Tether| -> Option<Vec3> {
            match t {
                Tether::Player(p) => players.iter().find(|q| q.0 == p && !q.3).map(|q| q.1 + Vec3::Y * 1.62),
                Tether::Mob(o) => scene.body(o).filter(|b| prey(b.kind)).map(|b| b.pos + Vec3::Y * b.h * 0.5),
                Tether::Knot(_) => None,
            }
        };
        let ok = |at: Vec3, world: &World| {
            let d = at.distance(eye);
            d <= RANGE && (elder || d > TOO_CLOSE) && shared::path::sees(world, eye, at)
        };
        let held = m.shachi.beam.and_then(|t| where_is(t).map(|at| (t, at))).filter(|(_, at)| ok(*at, &self.srv.world));
        if held.is_none() && m.shachi.beam.is_some() {
            m.shachi.beam = None;
            m.shachi.t = -LEAD_IN;
        }
        // Une nouvelle cible, une fois sur dix ticks, apres le repos.
        if m.shachi.beam.is_none() && m.shachi.rest == 0 && (self.srv.tick + m.id as u64) % 10 == 0 {
            let mut best: Option<(Tether, f64)> = None;
            for p in players.iter().filter(|p| !p.3) {
                let at = p.1 + Vec3::Y * 1.62;
                if ok(at, &self.srv.world) && best.is_none_or(|b| at.distance(eye) < b.1) {
                    best = Some((Tether::Player(p.0), at.distance(eye)));
                }
            }
            for b in scene.bodies.iter().filter(|b| prey(b.kind) && b.id != m.id) {
                let at = b.pos + Vec3::Y * b.h * 0.5;
                if ok(at, &self.srv.world) && best.is_none_or(|x| at.distance(eye) < x.1) {
                    best = Some((Tether::Mob(b.id), at.distance(eye)));
                }
            }
            if let Some((t, _)) = best {
                m.shachi.beam = Some(t);
                m.shachi.t = -LEAD_IN;
            }
        }
        // Le rayon se charge ; au bout, il frappe.
        let mut aim = None;
        if let Some(t) = m.shachi.beam {
            let at = where_is(t).unwrap_or(eye);
            aim = Some(at);
            m.shachi.goal = None;
            m.shachi.t += 1;
            if m.shachi.t == 0 {
                self.sound(cell(m.pos), shared::proto::sound::SHACHI, 0);
            }
            if m.shachi.t >= beam_ticks(m.kind) {
                let magic = 1.0 + if self.srv.rules.difficulty == shared::rules::HARD { 2.0 } else { 0.0 } + if elder { 2.0 } else { 0.0 };
                let attack = m.melee();
                match t {
                    Tether::Player(p) => {
                        let auteur = crate::sommeil::Auteur::creature(m);
                        self.plus(move |s| {
                            s.blame = Some(auteur);
                            s.hurt(p, magic, crate::blessure::Dmg::Magic, Vec3::ZERO, false, shared::proto::blow::PLAIN);
                        });
                        acts.push(Act::Hurt(p, attack, Vec3::ZERO, m.id));
                    }
                    Tether::Mob(o) => acts.push(Act::Bite(o, magic + attack, Vec3::ZERO, m.id)),
                    Tether::Knot(_) => {}
                }
                m.shachi.beam = None;
                m.shachi.t = -LEAD_IN;
                m.shachi.rest = REST;
            }
        }
        // Le shachihoko s'ecarte de ce qui l'approche a 3 blocs.
        if !elder && m.shachi.beam.is_none() && wet {
            let close = players.iter().filter(|p| !p.3).map(|p| p.1 + Vec3::Y * 1.62).find(|at| at.distance(eye) <= TOO_CLOSE);
            if let Some(at) = close {
                let away = (eye - at).normalize_or_zero();
                let to = eye + away * 6.0;
                if water(&self.srv.world, to) {
                    m.shachi.goal = Some(to);
                }
            }
        }
        let mut v = m.vel / 20.0;
        if wet {
            if m.shachi.goal.is_some_and(|g| g.distance(eye) < 1.0) {
                m.shachi.goal = None;
            }
            if m.shachi.goal.is_none() && m.shachi.beam.is_none() && self.rng.range(0, 80) == 0 {
                m.shachi.goal = self.shachi_goal(eye);
            }
            let top = mk::speed(m.kind) / 18.0;
            let want = if m.shachi.goal.is_some() { top } else { 0.0 };
            m.shachi.pace += (want - m.shachi.pace) * 0.125;
            if let Some(g) = m.shachi.goal {
                v += (g - eye).normalize_or_zero() * 0.1 * m.shachi.pace;
            } else if m.shachi.beam.is_none() {
                v.y -= 0.005;
            }
            v *= 0.9;
        } else {
            // Hors de l'eau, il se debat.
            m.shachi.goal = None;
            m.shachi.pace = 0.0;
            if m.on_ground {
                v = Vec3::new((self.rng.d() * 2.0 - 1.0) * 0.2, 0.22, (self.rng.d() * 2.0 - 1.0) * 0.2);
                m.yaw = self.rng.d() * std::f64::consts::TAU;
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::SHACHI, pitch: 2 }));
            }
            v.y -= shared::physics::G_TICK;
            v *= 0.98;
        }
        // Il regarde sa cible, ou la ou il nage.
        let look = aim.map(|a| a - eye).or(m.shachi.goal.map(|g| g - eye)).unwrap_or(Vec3::new(v.x, 0.0, v.z));
        if look.x.abs() + look.z.abs() > 1e-4 {
            let goal = look.x.atan2(look.z);
            let turn = (goal - m.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
            m.yaw += turn * 0.3;
        }
        m.vel = v * 20.0;
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        // Ce qu'en voient les joueurs.
        let state = shown_state(m).unwrap_or(0);
        let beam = m.shachi.beam.filter(|_| m.shachi.t >= 0);
        if (state, beam) != m.shachi.shown {
            if state != m.shachi.shown.0 {
                acts.push(Act::Send(ServerMsg::MobState { id: m.id, state, metier: 0 }));
            }
            if beam != m.shachi.shown.1 {
                acts.push(Act::Send(ServerMsg::Beam { id: m.id, to: beam }));
            }
            m.shachi.shown = (state, beam);
        }
    }

    /// Un point d'eau ou nager (RandomStrollGoal : 4 blocs alentour, 3 de haut), s'il en trouve un en dix essais.
    fn shachi_goal(&mut self, from: Vec3) -> Option<Vec3> {
        for _ in 0..10 {
            let p = from + Vec3::new(self.rng.range(-4, 5) as f64, self.rng.range(-3, 4) as f64, self.rng.range(-4, 5) as f64);
            if water(&self.srv.world, p) {
                let c = cell(p);
                return Some(Vec3::new(c[0] as f64 + 0.5, c[1] as f64 + 0.5, c[2] as f64 + 0.5));
            }
        }
        None
    }

    /// L'aine maudit les joueurs a 50 blocs : la fatigue de minage III pour 5 minutes (MobEffectUtil.addEffectToPlayersAround).
    fn elder_curse(&mut self, at: Vec3) {
        let fatigue = shared::effects::MINING_FATIGUE;
        let who: Vec<u32> = self
            .clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == self.srv.dim && matches!(c.mode, shared::rules::SURVIVAL | shared::rules::ADVENTURE))
            .filter(|(_, c)| c.loin_de(at) < 50.0)
            .filter(|(_, c)| c.effects.get(fatigue).is_none_or(|e| e.amp < 2 || (e.ticks >= 0 && e.ticks < 1200)))
            .map(|(id, _)| *id)
            .collect();
        for id in who {
            self.give_effect(id, shared::effects::Effect::new(fatigue, 2, 6000));
            if let Some(c) = self.srv.clients.get(&id) {
                let p = c.pos;
                self.sound([p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32], shared::proto::sound::SHACHI, 3);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pool(srv: &mut Server) -> f64 {
        for dz in -2..=3 {
            for dx in -2..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for dz in -8..=40 {
            for dx in -8..=40 {
                for dy in -12..=30 {
                    let b = if dy < -10 { STONE } else if dy < 0 { WATER } else { AIR };
                    srv.world.set([dx, y + dy, dz], b, 0);
                }
            }
        }
        srv.world.updates.clear();
        y as f64
    }

    fn tick(srv: &mut Server) {
        srv.tick += 1;
        srv.tick_mobs();
    }

    /// D10s : le rayon se charge 10 + 80 ticks puis frappe ; perdu de vue, il s'eteint ; les epines piquent quand il
    /// ne nage pas ; l'aine maudit a 50 blocs ; hors de l'eau, il se debat sans etouffer.
    #[test]
    fn the_shachihoko_charges_its_beam() {
        let mut srv = Server::new(31, None);
        srv.spawning = false;
        let y = pool(&mut srv);
        srv.time = 0.25;
        let s = srv.next_drop;
        srv.spawn_mob(mk::SHACHIHOKO, Vec3::new(8.5, y - 5.0, 8.5), 0.0, 30.0);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y - 5.0, 18.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
        let hp = |srv: &Server| srv.clients[&1].hp;
        let full = hp(&srv);
        // Il prend sa cible en 10 ticks au plus, puis charge 90 ticks : rien avant, le coup au bout.
        let mut started = None;
        for t in 0..120 {
            tick(&mut srv);
            let m = srv.mobs.iter().find(|m| m.id == s).unwrap();
            if started.is_none() && m.shachi.beam.is_some() {
                started = Some(t);
            }
            if let Some(t0) = started {
                if t - t0 < LEAD_IN + beam_ticks(mk::SHACHIHOKO) - 1 {
                    assert_eq!(hp(&srv), full, "pas avant la fin de la charge ({t})");
                }
            }
        }
        assert!(started.is_some_and(|t| t <= 10));
        // 1 magique, puis 6 (normal) dans la foulee : seul l'ecart passe (invulnerabilite), 6 en tout.
        assert!((full - hp(&srv) - 6.0).abs() < 0.01, "{}", full - hp(&srv));
        let m = srv.mobs.iter().find(|m| m.id == s).unwrap();
        assert!(m.shachi.beam.is_none() && m.shachi.rest > 0);

        // Un mur de pierre entre eux : le rayon s'eteint.
        for _ in 0..80 {
            tick(&mut srv);
        }
        assert!(srv.mobs.iter().find(|m| m.id == s).unwrap().shachi.beam.is_some());
        let mz = srv.mobs.iter().find(|m| m.id == s).unwrap().pos.z.floor() as i32;
        for dx in -8..=24 {
            for dy in -12..=10 {
                srv.world.set([dx, y as i32 + dy, mz + 3], STONE, 0);
            }
        }
        tick(&mut srv);
        assert!(srv.mobs.iter().find(|m| m.id == s).unwrap().shachi.beam.is_none(), "perdu de vue");

        // Immobile, ses epines piquent qui le frappe (2).
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == s) {
            m.shachi.goal = None;
        }
        // (le tick des joueurs, qui use l'invulnerabilite, ne tourne pas ici)
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        let before = hp(&srv);
        srv.shachi_spikes(s, 1);
        assert!((before - hp(&srv) - 2.0).abs() < 0.01);
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == s) {
            m.shachi.goal = Some(m.pos + Vec3::X * 3.0);
        }
        let before = hp(&srv);
        srv.shachi_spikes(s, 1);
        assert_eq!(hp(&srv), before, "il nage : epines rentrees");

        // L'aine maudit a 50 blocs : la fatigue III pour 5 minutes.
        let e = srv.next_drop;
        srv.spawn_mob(mk::O_SHACHIHOKO, Vec3::new(20.5, y - 6.0, 8.5), 0.0, 80.0);
        while (srv.tick + e as u64) % 1200 != 1199 {
            srv.tick += 1;
        }
        tick(&mut srv);
        let fx = srv.clients[&1].effects.get(shared::effects::MINING_FATIGUE).map(|f| (f.amp, f.ticks));
        assert!(fx.is_some_and(|(a, t)| a == 2 && t > 5900), "{fx:?}");

        // Hors de l'eau, il bondit et n'etouffe pas.
        let land = srv.next_drop;
        srv.spawn_mob(mk::SHACHIHOKO, Vec3::new(30.5, y, 30.5), 0.0, 30.0);
        for dz in 28..=33 {
            for dx in 28..=33 {
                srv.world.set([dx, y as i32 - 1, dz], STONE, 0);
            }
        }
        let mut hops = 0;
        for _ in 0..400 {
            tick(&mut srv);
            if srv.mobs.iter().find(|m| m.id == land).is_some_and(|m| m.vel.y > 2.0) {
                hops += 1;
            }
        }
        let m = srv.mobs.iter().find(|m| m.id == land).unwrap();
        assert!(hops > 3 && m.hp == 30.0, "{hops} {}", m.hp);
    }

    /// Le butin : des eclats tue par un joueur, rien sinon.
    #[test]
    fn the_shachihoko_drops_ryugu_shards() {
        let mut rng = Rng::new(5);
        let mut shards = 0;
        for _ in 0..300 {
            for st in loot(mk::SHACHIHOKO, true, false, 0, &mut rng) {
                assert!(matches!(st.id, items::RYUGU_KAKERA | items::RYUGU_TAMA | items::RAW_FISH) && st.n <= 2);
                if st.id == items::RYUGU_KAKERA {
                    shards += st.n as u32;
                }
            }
        }
        assert!((240..=360).contains(&shards), "{shards}");
        assert!(loot(mk::O_SHACHIHOKO, false, false, 3, &mut rng).is_empty());
    }
}

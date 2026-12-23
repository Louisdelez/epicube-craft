//! L'onmyoji renegat et ses sorts (l'evocateur de Minecraft 26.3 : Evoker, SpellcasterIllager, Vex, EvokerFangs) :
//! - l'onmyoji : 24 PV, 0,5 de vitesse, 12 blocs de suivi ; il vise le joueur en vue (qu'il oublie passe 300 ticks
//!   hors de vue), les villageois, le gyoshonin, le Nio ; il fuit tout joueur en vue a 8 blocs (a 0,6 de son pas, a
//!   1,0 sous 7 blocs) ; il ne frappe jamais, il jette ses sorts, immobile tant qu'il les jette :
//!   - les shikigami (20 ticks de preparation, 100 de sort, puis 340 de repos) : trois esprits de papier a 2 blocs,
//!     si 1 a 8 tire au sort depasse le nombre de shikigami a 16 blocs ;
//!   - les kiba (20, 40, 100) : sa cible a moins de 3 blocs, un cercle de cinq crocs a 1,5 bloc et un de huit a
//!     2,5 ; plus loin, une ligne de seize crocs vers elle, un tous les 1,25 bloc, chacun un tick apres l'autre ;
//!   - le tanuki rouge (40, 60, 140), sans cible et si les creatures peuvent toucher au monde : un tanuki bleu a
//!     16 blocs devient rouge ;
//!   - tue, il laisse toujours son omamori d'immortalite, et 0 a 1 koban (plus 0 a 1 par niveau de Butin) tue par
//!     un joueur ; 10 points d'experience ;
//! - le shikigami : 14 PV, il vole a travers les murs ; il prend la cible de son onmyoji, sinon le joueur en vue ; une
//!   fois sur sept par tick, a plus de 2 blocs, il fond sur elle (VexChargeAttackGoal) et frappe de 9 ; sinon il
//!   erre a 7 blocs du lieu de son appel ; passe 30 a 119 secondes, il perd un point par seconde ;
//! - les kiba : ils sortent du sol apres leur delai, mordent de 6 au huitieme tick (sauf l'onmyoji et les siens) et
//!   rentrent au vingt-deuxieme.
use super::*;
use compagnons::Foe;

/// La portee de suivi de l'onmyoji.
const FOLLOW: f64 = 12.0;
/// Il fuit les joueurs a 8 blocs (AvoidEntityGoal), au pas de course sous 7.
const AVOID: f64 = 8.0;
/// Les sorts : (preparation, duree, repos) en ticks.
const SUMMON: (i32, i32, u64) = (20, 100, 340);
const FANGS: (i32, i32, u64) = (20, 40, 100);
const WOLOLO: (i32, i32, u64) = (40, 60, 140);
/// La vie des kiba apres leur sortie, et le tick ou ils mordent.
const KIBA_LIFE: i32 = 22;
const KIBA_BITE: i32 = -8;
/// La morsure des kiba.
const KIBA_DAMAGE: f64 = 6.0;

/// Le sort que jette un onmyoji.
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub(crate) enum Spell {
    #[default]
    None,
    Summon,
    Fangs,
    Wololo,
    /// G19 : les sorts du kitsune-tsuki (voir `kitsunetsuki`).
    Mirror,
    Blind,
}

/// L'etat de l'onmyoji, de ses shikigami et de ses kiba.
#[derive(Clone, Copy, Default)]
pub(crate) struct Ill {
    pub(crate) spell: Spell,
    /// Ticks de sort restants (il reste immobile), et de preparation.
    pub(crate) cast: i32,
    pub(crate) warm: i32,
    /// Le tick ou chaque sort pourra revenir : shikigami, kiba, tanuki.
    pub(crate) next: [u64; 3],
    /// Le tanuki que vise le tanuki rouge ; pour le kitsune-tsuki, la derniere cible aveuglee.
    pub(crate) wololo: Option<u32>,
    /// Le shikigami et les kiba : leur onmyoji.
    pub(crate) owner: Option<u32>,
    /// Le lieu ou le shikigami a ete appele : il erre autour.
    origin: Option<Vec3>,
    /// Le temps du shikigami (0 : sans limite) ; passe, un point par seconde.
    pub(crate) life: i32,
    charging: bool,
    /// Ou il vole, et a quel pas.
    wanted: Option<(Vec3, f64)>,
    /// Les kiba : leur delai, puis leur vie, et le sol d'ou ils sortent.
    pub(crate) delay: i32,
    left: i32,
    base: f64,
    /// Le temps avant le prochain coup (sanzoku).
    pub(crate) hit_cd: i32,
}
crate::coutures::suit!(Ill: origin, wanted);

/// Ce qu'il laisse : son omamori toujours ; tue par un joueur, 0 a 1 koban, plus 0 a Butin.
pub(crate) fn loot(by_player: bool, looting: i32, rng: &mut Rng) -> Vec<Stack> {
    let mut out = vec![Stack::new(items::OMAMORI, 1)];
    if by_player {
        let n = rng.range(0, 2) + rng.range(0, looting + 1);
        if n > 0 {
            out.push(Stack::new(items::KOBAN, n as u8));
        }
    }
    out
}

/// La hauteur des kiba au tick `age` de leur sortie : ils jaillissent, mordent, puis rentrent.
fn kiba_rise(age: i32) -> f64 {
    let p = age as f64 / 20.0;
    let s = if p < 0.2 { p / 0.2 } else if p < 0.8 { 1.0 } else { ((1.0 - p) / 0.2).max(0.0) };
    -0.8 * (1.0 - s)
}

impl Server {
    /// La morsure des kiba : 6, magiques ; la creature mordue s'en prend a l'onmyoji.
    pub(super) fn kiba_bite(&mut self, foe: Foe, owner: u32) {
        let caster = self.mobs.iter().find(|m| m.id == owner && m.hp > 0.0).map(|m| m.pos);
        match foe {
            Foe::Player(p) => {
                self.blame = Some(crate::sommeil::Auteur::espece(mk::KIBA));
                self.hurt_player_as(p, KIBA_DAMAGE, Vec3::ZERO, crate::blessure::Dmg::Magic);
            }
            Foe::Mob(v) => {
                let Some(m) = self.mobs.iter_mut().find(|m| m.id == v && m.hp > 0.0) else { return };
                if m.hurt_cd > 0.0 {
                    return;
                }
                m.hp -= taken(m, KIBA_DAMAGE);
                m.hurt_cd = 0.5;
                if let Some(from) = caster.filter(|_| !mk::hostile(m.kind) && m.kind != mk::NIO) {
                    (m.panic, m.flee_from) = (4.0, from);
                }
                self.broadcast(ServerMsg::MobHurt { id: v }, None);
                if caster.is_some() {
                    self.nio_struck(v, Foe::Mob(owner));
                    self.trader_struck(v, Foe::Mob(owner));
                }
            }
        }
    }

    /// Une creature pour la photo : un onmyoji, ses shikigami, des kiba ; deux sanzoku a cote.
    pub(crate) fn demo_onmyoji(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=12 {
            for x in -8i32..=8 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
        let place = |srv: &mut Server, kind: shared::mobs::Espece, dx: f64, dy: f64, dz: f64| {
            let at = Vec3::new(o[0] as f64 + 0.5 + dx, o[1] as f64 + dy, o[2] as f64 + dz);
            let id = srv.next_drop;
            srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
            if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == id) {
                m.pet.kept = true;
                (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
                m.yaw = std::f64::consts::PI;
                m.ill.delay = 1_000_000;
            }
            id
        };
        place(self, mk::ONMYOJI, 0.0, 0.0, 6.0);
        place(self, mk::SANZOKU, -2.2, 0.0, 6.5);
        place(self, mk::SANZOKU, 2.4, 0.0, 6.8);
        for (dx, dy) in [(-1.2, 2.1), (1.3, 2.4), (0.1, 2.9)] {
            place(self, mk::SHIKIGAMI, dx, dy, 5.0);
        }
        for i in 0..5 {
            let id = place(self, mk::KIBA, -2.0 + i as f64, 0.0, 3.0);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                m.ill.base = m.pos.y;
            }
        }
    }
}

impl crate::tour::Tour<'_> {
    /// L'onmyoji : sa cible, ses sorts, sa fuite ; sans rien de cela, il flane.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn onmyoji_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        m.panic = 0.0;
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
            m.nob.seen = 0;
        }
        let (_, mh) = m.dims();
        let eye = m.pos + Vec3::Y * mh * 0.85;
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h)),
        };
        // La cible : perdue au-dela de 12 blocs ; un joueur, passe 300 ticks hors de vue.
        if let Some(f) = m.nob.foe {
            match at(f) {
                Some((p, _)) if p.distance(m.pos) > FOLLOW => m.nob.foe = None,
                Some((p, h)) if matches!(f, Foe::Player(_)) => {
                    if shared::path::sees(&self.srv.world, eye, p + Vec3::Y * h * 0.85) {
                        m.nob.seen = 0;
                    } else {
                        m.nob.seen += 1;
                        if m.nob.seen > 300 {
                            m.nob.foe = None;
                        }
                    }
                }
                Some(_) => {}
                None => m.nob.foe = None,
            }
        }
        if m.nob.foe.is_none() {
            m.nob.foe = self.raider_pick(m, scene, players, FOLLOW, false);
            m.nob.seen = 0;
        }
        let pos = m.pos;
        let flat = move |to: Vec3| Vec3::new(to.x - pos.x, 0.0, to.z - pos.z).normalize_or_zero();
        // Il jette un sort : immobile, tourne vers ce qu'il vise.
        if m.ill.cast > 0 {
            m.ill.cast -= 1;
            let aim = match m.ill.spell {
                Spell::Wololo => m.ill.wololo.and_then(|id| scene.body(id)).map(|b| b.pos),
                _ => m.nob.foe.and_then(at).map(|x| x.0),
            };
            if m.ill.warm > 0 {
                match aim {
                    // Sa cible perdue avant la fin de la preparation, le sort tombe.
                    None => (m.ill.cast, m.ill.warm, m.ill.spell) = (0, 0, Spell::None),
                    Some(a) => {
                        m.ill.warm -= 1;
                        if m.ill.warm == 0 {
                            self.cast_spell(m, a, acts);
                        }
                    }
                }
            }
            if m.ill.cast <= 0 {
                m.ill.spell = Spell::None;
            }
            return Some((Vec3::ZERO, aim.map(flat)));
        }
        // Un sort a commencer ?
        let now = self.srv.tick;
        let start = |m: &mut Mob, spell: Spell, (warm, cast, rest): (i32, i32, u64), k: usize| {
            m.ill.spell = spell;
            (m.ill.warm, m.ill.cast) = (warm, cast);
            m.ill.next[k] = now + rest;
        };
        if let Some(foe) = m.nob.foe {
            let summon = now >= m.ill.next[0] && {
                let near = scene.bodies.iter().filter(|b| b.kind == mk::SHIKIGAMI && (b.pos - m.pos).abs().max_element() <= 16.0).count() as i32;
                self.rng.range(0, 8) + 1 > near
            };
            if summon {
                start(m, Spell::Summon, SUMMON, 0);
            } else if now >= m.ill.next[1] {
                start(m, Spell::Fangs, FANGS, 1);
            }
            if m.ill.spell != Spell::None {
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 0);
                return Some((Vec3::ZERO, at(foe).map(|x| flat(x.0))));
            }
        } else if now >= m.ill.next[2] && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            let blue: Vec<u32> = scene.blue.iter().filter(|(_, p)| (p.x - m.pos.x).abs() <= 16.0 && (p.z - m.pos.z).abs() <= 16.0 && (p.y - m.pos.y).abs() <= 4.0).map(|(id, _)| *id).collect();
            if !blue.is_empty() {
                m.ill.wololo = Some(blue[self.rng.range(0, blue.len() as i32) as usize]);
                start(m, Spell::Wololo, WOLOLO, 2);
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 0);
                return Some((Vec3::ZERO, None));
            }
        }
        // Il fuit le joueur en vue a 8 blocs.
        let close = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) < AVOID && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62)).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)));
        if let Some(p) = close {
            let away = Vec3::new(m.pos.x - p.1.x, 0.0, m.pos.z - p.1.z).normalize_or_zero();
            let k = if p.1.distance(m.pos) < 7.0 { 1.0 } else { 0.6 };
            let want = steer(&self.srv.world, m, m.pos + away * 8.0, speed * mk::pace(k), self.srv.rules.difficulty, &mut self.rng, paths);
            return Some((want, Some(away)));
        }
        self.raid_walk(m, speed, paths)
    }

    /// Le sort, la preparation finie.
    fn cast_spell(&mut self, m: &mut Mob, aim: Vec3, acts: &mut Vec<Act>) {
        match m.ill.spell {
            Spell::Summon => {
                let base = cell(m.pos);
                for _ in 0..3 {
                    let p = [base[0] - 2 + self.rng.range(0, 5), base[1] + 1, base[2] - 2 + self.rng.range(0, 5)];
                    let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
                    let life = 20 * (30 + self.rng.range(0, 90));
                    let owner = m.id;
                    self.plus(move |s| {
                        let id = s.next_drop;
                        s.spawn_mob(mk::SHIKIGAMI, at, 0.0, mk::max_hp(mk::SHIKIGAMI));
                        if let Some(v) = s.mobs.iter_mut().find(|v| v.id == id) {
                            v.ill.owner = Some(owner);
                            v.ill.origin = Some(Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
                            v.ill.life = life;
                        }
                    });
                }
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 1);
            }
            Spell::Fangs => {
                let (low, high) = (aim.y.min(m.pos.y), aim.y.max(m.pos.y) + 1.0);
                let f = (aim.z - m.pos.z).atan2(aim.x - m.pos.x);
                let mut spots: Vec<(f64, f64, f64, i32)> = Vec::new();
                if m.pos.distance_squared(aim) < 9.0 {
                    for i in 0..5 {
                        let a = f + i as f64 * std::f64::consts::PI * 0.4;
                        spots.push((m.pos.x + a.cos() * 1.5, m.pos.z + a.sin() * 1.5, a, 0));
                    }
                    for i in 0..8 {
                        let a = f + i as f64 * std::f64::consts::PI * 2.0 / 8.0 + 1.256_637_1;
                        spots.push((m.pos.x + a.cos() * 2.5, m.pos.z + a.sin() * 2.5, a, 3));
                    }
                } else {
                    for i in 0..16 {
                        let d = 1.25 * (i + 1) as f64;
                        spots.push((m.pos.x + f.cos() * d, m.pos.z + f.sin() * d, f, i));
                    }
                }
                for (x, z, a, delay) in spots {
                    self.raise_kiba(x, z, low, high, a, delay, m.id);
                }
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 2);
            }
            Spell::Wololo => {
                if let Some(t) = m.ill.wololo.take() {
                    acts.push(Act::Wololo(t));
                }
                self.sound(cell(m.pos), shared::proto::sound::ONMYOJI, 3);
            }
            _ => {}
        }
    }

    /// Un croc en (x, z), pose sur le premier sol entre `high` et `low` (EvokerAttackSpellGoal.createSpellEntity).
    #[allow(clippy::too_many_arguments)]
    fn raise_kiba(&mut self, x: f64, z: f64, low: f64, high: f64, yaw: f64, delay: i32, owner: u32) {
        let (bx, bz) = (x.floor() as i32, z.floor() as i32);
        let mut y = high.floor() as i32;
        let floor = low.floor() as i32 - 1;
        let solid = |w: &World, p: [i32; 3]| w.get(p).is_some_and(|(b, m)| blocks::solid(b, m));
        let found = loop {
            if solid(&self.srv.world, [bx, y - 1, bz]) && !solid(&self.srv.world, [bx, y, bz]) {
                break Some(y as f64);
            }
            y -= 1;
            if y < floor {
                break None;
            }
        };
        let Some(ground) = found else { return };
        self.plus(move |s| {
            let id = s.next_drop;
            s.spawn_mob(mk::KIBA, Vec3::new(x, ground - 0.8, z), 0.0, 1.0);
            if let Some(k) = s.mobs.iter_mut().find(|k| k.id == id) {
                k.ill.owner = Some(owner);
                k.ill.delay = delay;
                k.ill.left = KIBA_LIFE;
                k.ill.base = ground;
                k.yaw = std::f64::consts::FRAC_PI_2 - yaw;
            }
        });
    }

    /// Les kiba : ils attendent, sortent, mordent, rentrent.
    pub(super) fn kiba_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], scene: &compagnons::Scene, acts: &mut Vec<Act>) {
        m.ill.delay -= 1;
        if m.ill.delay >= 0 {
            return;
        }
        if m.ill.delay == -1 {
            self.sound(cell(m.pos), shared::proto::sound::KIBA, 0);
        }
        if m.ill.delay == KIBA_BITE {
            let owner = m.ill.owner.unwrap_or(0);
            let (x0, x1, z0, z1) = (m.pos.x - 0.45, m.pos.x + 0.45, m.pos.z - 0.45, m.pos.z + 0.45);
            let (y0, y1) = (m.ill.base, m.ill.base + 0.8);
            let hits = |p: Vec3, hw: f64, h: f64| p.x + hw > x0 && p.x - hw < x1 && p.z + hw > z0 && p.z - hw < z1 && p.y < y1 && p.y + h > y0;
            for p in players.iter().filter(|p| !p.3 && hits(p.1, 0.3, 1.8)) {
                acts.push(Act::Fang(Foe::Player(p.0), owner));
            }
            for b in scene.bodies.iter().filter(|b| b.id != owner && !mk::raider_friend(b.kind) && !mk::spectral(b.kind) && hits(b.pos, b.hw, b.h)) {
                acts.push(Act::Fang(Foe::Mob(b.id), owner));
            }
        }
        m.ill.left -= 1;
        if m.ill.left < 0 {
            m.dead = true;
            return;
        }
        m.pos.y = m.ill.base + kiba_rise(KIBA_LIFE - m.ill.left);
        if m.pos.distance_squared(m.sent) > 0.0009 {
            m.sent = m.pos;
            m.sent_yaw = m.yaw;
            acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
        }
    }

    /// Le shikigami : sa cible, sa charge, son errance ; il vole a travers tout.
    pub(super) fn shikigami_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], owners: &HashMap<u32, Foe>, acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        // Son temps passe, il perd un point par seconde.
        if m.ill.life > 0 {
            m.ill.life -= 1;
            if m.ill.life == 0 {
                m.ill.life = 20;
                m.hp -= 1.0;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        if let Some(p) = m.target.take() {
            m.nob.foe = Some(Foe::Player(p));
        }
        // La cible de son onmyoji d'abord (VexCopyOwnerTargetGoal).
        if let Some(f) = m.ill.owner.and_then(|o| owners.get(&o)) {
            m.nob.foe = Some(*f);
        }
        let at = |f: Foe| match f {
            Foe::Player(p) => players.iter().find(|x| x.0 == p && !x.3).map(|x| (x.1, 1.8, 0.3)),
            Foe::Mob(id) => scene.body(id).map(|b| (b.pos, b.h, b.hw)),
        };
        if m.nob.foe.is_some_and(|f| at(f).is_none_or(|(p, _, _)| p.distance(m.pos) > 16.0)) {
            m.nob.foe = None;
        }
        if m.nob.foe.is_none() && self.rng.range(0, 10) == 0 {
            let eye = m.pos + Vec3::Y * h * 0.5;
            m.nob.foe = players
                .iter()
                .filter(|p| !p.3 && p.1.distance(m.pos) <= 16.0 && shared::path::sees(&self.srv.world, eye, p.1 + Vec3::Y * 1.62))
                .min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos)))
                .map(|p| Foe::Player(p.0));
        }
        let foe = m.nob.foe.and_then(|f| at(f).map(|x| (f, x)));
        // La charge : au contact, il frappe ; a moins de 3 blocs, il vise a nouveau.
        if m.ill.charging {
            match foe {
                Some((f, (p, th, thw))) if m.ill.wanted.is_some() => {
                    let touch = (p.x - m.pos.x).abs() < hw + thw && (p.z - m.pos.z).abs() < hw + thw && p.y < m.pos.y + h && p.y + th > m.pos.y;
                    if touch {
                        let dir = Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z).normalize_or_zero();
                        let knock = dir * 7.0 + Vec3::Y * 4.5;
                        acts.push(match f {
                            Foe::Player(id) => Act::Hurt(id, m.melee(), knock, m.id),
                            Foe::Mob(v) => Act::Hack(v, m.melee(), knock, m.id),
                        });
                        m.ill.charging = false;
                    } else if m.pos.distance_squared(p) < 9.0 {
                        m.ill.wanted = Some((p + Vec3::Y * th * 0.85, 1.0));
                    }
                }
                _ => m.ill.charging = false,
            }
        }
        if !m.ill.charging && m.ill.wanted.is_none() {
            match foe {
                Some((_, (p, th, _))) if self.rng.range(0, 7) == 0 && m.pos.distance_squared(p) > 4.0 => {
                    m.ill.wanted = Some((p + Vec3::Y * th * 0.85, 1.0));
                    m.ill.charging = true;
                    self.sound(cell(m.pos), shared::proto::sound::SHIKIGAMI, 0);
                }
                _ if self.rng.range(0, 7) == 0 => {
                    let o = m.ill.origin.unwrap_or_else(|| Vec3::new(m.pos.x.floor(), m.pos.y.floor(), m.pos.z.floor()));
                    for _ in 0..3 {
                        let p = o + Vec3::new((self.rng.range(0, 15) - 7) as f64, (self.rng.range(0, 11) - 5) as f64, (self.rng.range(0, 15) - 7) as f64);
                        if self.srv.world.get(cell(p)).is_some_and(|(b, _)| b == AIR) {
                            m.ill.wanted = Some((p + Vec3::splat(0.5), 0.25));
                            break;
                        }
                    }
                }
                _ => {}
            }
        }
        // Le vol (VexMoveControl) : il accelere vers son but et s'y arrete.
        if let Some((w, sp)) = m.ill.wanted {
            let d = w - m.pos;
            if d.length() < (hw * 2.0 + h + hw * 2.0) / 3.0 {
                m.ill.wanted = None;
                m.vel *= 0.5;
            } else {
                m.vel += d / d.length() * sp * 0.05 * 20.0;
            }
        }
        match foe {
            Some((_, (p, _, _))) => m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z),
            None if m.vel.length_squared() > 0.01 => m.yaw = m.vel.x.atan2(m.vel.z),
            None => {}
        }
        m.pos += m.vel * DT;
        m.vel *= 0.91;
        m.on_ground = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D11i : l'onmyoji appelle ses shikigami, fait sortir les kiba, et fuit le joueur trop proche.
    #[test]
    fn the_onmyoji_summons_and_raises_fangs() {
        let mut srv = Server::new(37, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 18.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::ONMYOJI, Vec3::new(8.5, y, 8.5), 0.0, mk::max_hp(mk::ONMYOJI));
        let mut summoned = None;
        let mut fangs = None;
        for t in 0..400 {
            srv.tick += 1;
            srv.tick_mobs();
            // Le joueur reste a sa place, hors de portee de fuite.
            let c = srv.clients.get_mut(&1).unwrap();
            (c.pos, c.hp) = ([8.5, y, 18.5], 20.0);
            if summoned.is_none() && srv.mobs.iter().filter(|m| m.kind == mk::SHIKIGAMI).count() == 3 {
                summoned = Some(t);
            }
            if fangs.is_none() && srv.mobs.iter().any(|m| m.kind == mk::KIBA) {
                fangs = Some(t);
            }
            if summoned.is_some() && fangs.is_some() {
                break;
            }
        }
        let s = summoned.expect("trois shikigami");
        assert!(s >= SUMMON.0 as usize - 1, "{s}");
        let f = fangs.expect("des kiba");
        assert!(f > s + SUMMON.1 as usize - SUMMON.0 as usize - 2, "{s} {f}");
        // Les shikigami : leur onmyoji, un temps limite, la cible de leur maitre.
        for v in srv.mobs.iter().filter(|m| m.kind == mk::SHIKIGAMI) {
            assert_eq!(v.ill.owner, Some(id));
            assert!((600 - 200..2400).contains(&v.ill.life), "{}", v.ill.life);
        }
        // Au loin, une ligne de seize crocs au plus, vers le joueur.
        let kiba: Vec<&Mob> = srv.mobs.iter().filter(|m| m.kind == mk::KIBA).collect();
        assert!(!kiba.is_empty() && kiba.len() <= 16);
        let o = srv.mobs.iter().find(|m| m.id == id).unwrap().pos;
        let to = Vec3::new(8.5 - o.x, 0.0, 18.5 - o.z).normalize();
        assert!(kiba.iter().all(|k| Vec3::new(k.pos.x - o.x, 0.0, k.pos.z - o.z).normalize().dot(to) > 0.95));
        // Les kiba mordent le joueur : 6 de magie, mis a l'echelle de la difficulte.
        srv.mobs.retain(|m| m.kind != mk::SHIKIGAMI && m.kind != mk::KIBA);
        srv.en_tour(0, |t| t.raise_kiba(8.5, 18.5, y, y + 1.0, 0.0, 0, id));
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        let hp = srv.clients[&1].hp;
        for _ in 0..12 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 18.5];
        }
        assert!(srv.clients[&1].hp <= hp - 5.9, "{}", srv.clients[&1].hp);
        for _ in 0..20 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| m.kind != mk::KIBA), "les kiba rentrent");
        // Le joueur a 5 blocs : il fuit.
        srv.mobs.iter_mut().find(|m| m.id == id).unwrap().ill.next = [u64::MAX; 3];
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 13.5];
        let before = srv.mobs.iter().find(|m| m.id == id).unwrap().pos;
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.clients.get_mut(&1).unwrap().pos = [8.5, y, 13.5];
        }
        let after = srv.mobs.iter().find(|m| m.id == id).unwrap().pos;
        assert!(after.distance(Vec3::new(8.5, y, 13.5)) > before.distance(Vec3::new(8.5, y, 13.5)) + 1.0, "{before} {after}");
        // Butin : l'omamori toujours.
        let mut rng = Rng::new(2);
        assert!(loot(false, 0, &mut rng).iter().any(|s| s.id == items::OMAMORI));
    }

    /// D11i : l'omamori tenu en main sauve de la mort, une fois ; il ne sauve pas du vide.
    #[test]
    fn the_omamori_saves_its_bearer_once() {
        use crate::blessure::Dmg;
        let mut srv = Server::new(47, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [0.5, 80.0, 0.5]);
        c.ready = true;
        c.offhand = Some(Stack::new(items::OMAMORI, 1));
        srv.clients.insert(1, c);
        assert_eq!(items::max_stack(items::OMAMORI), 1);
        srv.give_effect(1, shared::effects::Effect::new(shared::effects::POISON, 0, 600));
        srv.hurt(1, 40.0, Dmg::Magic, Vec3::ZERO, false, 0);
        let c = &srv.clients[&1];
        assert_eq!(c.hp, 1.0);
        assert!(c.offhand.is_none());
        assert!(!c.effects.has(shared::effects::POISON));
        assert_eq!(c.effects.amp(shared::effects::REGENERATION), Some(1));
        assert_eq!(c.effects.amp(shared::effects::ABSORPTION), Some(1));
        assert!(c.effects.has(shared::effects::FIRE_RESISTANCE));
        // Sans omamori, la mort ; dans le vide, l'omamori n'y peut rien.
        let c = srv.clients.get_mut(&1).unwrap();
        (c.inv_t, c.absorb) = (0.0, 0.0);
        let sel = c.sel;
        c.inv[sel] = Some(Stack::new(items::OMAMORI, 1));
        srv.hurt(1, 40.0, Dmg::Void, Vec3::ZERO, false, 0);
        assert!(srv.clients[&1].hp <= 0.0);
        assert!(srv.clients[&1].inv[sel].is_some());
    }

    /// D11i : sans cible, l'onmyoji fait rouge un tanuki bleu.
    #[test]
    fn the_onmyoji_turns_the_blue_tanuki_red() {
        let mut srv = Server::new(41, None);
        srv.spawning = false;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        srv.spawn_mob(mk::ONMYOJI, Vec3::new(8.5, y, 8.5), 0.0, mk::max_hp(mk::ONMYOJI));
        let sheep = srv.next_drop;
        srv.spawn_mob(mk::SHEEP, Vec3::new(12.5, y, 8.5), 0.0, mk::max_hp(mk::SHEEP));
        srv.mobs.iter_mut().find(|m| m.id == sheep).unwrap().pet.variant = shared::dyes::BLUE;
        for _ in 0..120 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == sheep).unwrap().pet.variant & 15, shared::dyes::RED);
    }

    /// D11i : le shikigami fond sur le joueur et le frappe, puis se defait passe son temps.
    #[test]
    fn the_shikigami_charges_and_fades() {
        let mut srv = Server::new(43, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = super::super::sanzoku::tests::ground(&mut srv);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y, 14.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        let id = srv.next_drop;
        srv.spawn_mob(mk::SHIKIGAMI, Vec3::new(8.5, y + 3.0, 6.5), 0.0, mk::max_hp(mk::SHIKIGAMI));
        let hp = srv.clients[&1].hp;
        for _ in 0..600 {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.clients[&1].hp < hp {
                break;
            }
        }
        assert!(srv.clients[&1].hp < hp, "il frappe");
        // Passe son temps, un point par seconde.
        let v = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        (v.ill.life, v.hp) = (1, 14.0);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        for _ in 0..41 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hp, 11.0);
    }
}

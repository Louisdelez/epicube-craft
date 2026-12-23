//! Orochi, le serpent-dragon a trois tetes (le wither de Minecraft 26.3 : WitherBoss, WitherSkull,
//! WitherSkullBlock.checkSpawn) :
//! - il s'eveille quand on pose le dernier de trois cranes de gashadokuro au-dessus de quatre sable des ames en T
//!   (les cranes en haut, puis trois sable des ames, puis un sous celui du milieu, de l'air a ses cotes), dans
//!   n'importe quel sens, jamais en paisible ; les sept blocs disparaissent et il nait au pied du T ;
//! - 300 PV, 4 d'armure, 0,9 x 3,5, 40 blocs de suivi ; il vole ; ni le feu, ni la chute, ni la noyade, ni le
//!   fletrissement ne le blessent ; un mort-vivant ;
//! - eveil : 220 ticks invulnerable et immobile, nait au tiers de sa vie et regagne 10 PV tous les 10 ticks ; au bout,
//!   il explose (puissance 7, sans feu) et son cri s'entend de partout ;
//! - il prend pour cible ce qui vit et n'est pas un mort-vivant, joueur ou creature, le plus proche a 40 blocs, et qui
//!   le blesse ; il monte au-dessus de sa cible (cinq blocs plus haut tant qu'il a plus de la moitie de sa vie), et
//!   la rejoint a l'horizontale jusqu'a trois blocs (aiStep) ; sans cible, il flane ;
//! - la tete du milieu crache un crane sur sa cible toutes les 40 ticks, si elle la voit ; les deux autres, tous les
//!   10 a 19 ticks, choisissent une proie a 20 blocs (8 de haut) et lui crachent un crane si elle est a 30 blocs en
//!   vue (puis 40 a 59 ticks de repos) ; en normal et difficile, une tete restee seize fois sans tirer crache un crane
//!   bleu au hasard autour de lui ; la tete du milieu tire un crane bleu une fois sur mille ;
//! - blesse, il brise 20 ticks plus tard les blocs (hors l'etiquette `wither_immune`) sur 3 x 4 x 3 autour de lui, si
//!   les creatures touchent au monde, et ses tetes s'impatientent ; il regagne 1 PV par seconde ;
//! - sous la moitie de sa vie, fleches, kunai et lances rebondissent sur lui ;
//! - le crane va droit, prend 0,1 bloc par tick d'elan et en perd 5 % (27 % le bleu) ; il blesse de 8 ce qu'il touche
//!   (5 sans Orochi), fletrit 10 s en normal, 40 s en difficile, puis explose (puissance 1) ; le crane bleu brise
//!   presque tout (resistance ramenee a 0,8). S'il tue, Orochi regagne 5 PV et un kuro-higanbana pousse la ;
//! - il ne s'en va jamais, sauf en paisible ; il laisse l'etoile d'Orochi et 50 points d'experience ; sa barre de
//!   vie s'affiche a 64 blocs.
use super::*;
use compagnons::Foe;

/// Les genres de ses cranes (des projectiles) : le noir, le bleu.
pub(crate) const SKULL: shared::mobs::Espece = 16;
pub(crate) const BLUE_SKULL: shared::mobs::Espece = 17;
/// Sa vie.
pub(crate) const HP: f64 = 300.0;
/// La duree de son eveil.
pub(crate) const WAKE: i32 = 220;
/// L'elan d'un crane (0,1 bloc par tick, en blocs par seconde), son inertie par tick.
const ACCEL: f64 = 2.0;
const INERTIA: f64 = 0.95;
const BLUE_INERTIA: f64 = 0.73;
/// Ce que blesse un crane, d'Orochi ou sans lui.
const BITE: f64 = 8.0;
const STRAY_BITE: f64 = 5.0;
/// La hauteur de ses yeux.
const EYE: f64 = 2.975;

/// Un crane d'Orochi.
pub(crate) fn is_skull(kind: shared::mobs::Espece) -> bool {
    matches!(kind, SKULL | BLUE_SKULL)
}

/// L'etat d'Orochi : son eveil, ses tetes (leurs cibles, leur prochain regard, leur impatience), son tir, les blocs
/// qu'il va briser, sa flanerie.
#[derive(Clone, Copy, Default)]
pub(crate) struct Orochi {
    pub(crate) wake: i32,
    heads: [Option<Foe>; 3],
    next: [i64; 2],
    idle: [i32; 2],
    attack: i32,
    seen: i32,
    destroy: i32,
    /// Blesse ce tick (voir `taken`).
    pub(crate) struck: bool,
    roam: Option<Vec3>,
    shown: i16,
    /// Tenu en place (pour la photo).
    pub(crate) still: bool,
}
crate::coutures::suit!(Orochi: roam);

/// Il s'eveille encore : rien ne le blesse.
pub(crate) fn waking(m: &Mob) -> bool {
    m.kind == mk::OROCHI && m.orochi.wake > 0
}

/// Sous la moitie de sa vie : son armure de sang (les tirs rebondissent).
pub(crate) fn armored(m: &Mob) -> bool {
    m.kind == mk::OROCHI && m.orochi.wake <= 0 && m.hp <= HP / 2.0
}

/// Son etat visible : les ticks d'eveil qui restent (1 a 220), ou `ARMORED` sous son armure.
pub(super) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::OROCHI).then(|| if m.orochi.wake > 0 { m.orochi.wake as i16 } else if armored(m) { shared::mobs::OROCHI_ARMORED } else { 0 })
}

pub(super) fn state_change(m: &mut Mob) -> Option<i16> {
    if m.kind != mk::OROCHI {
        return None;
    }
    let s = shown_state(m).unwrap_or(0);
    // L'eveil ne se redit que tous les dix ticks.
    let worth = !(1..=WAKE as i16).contains(&s) || !(1..=WAKE as i16).contains(&m.orochi.shown) || (s - m.orochi.shown).abs() >= 10;
    (s != m.orochi.shown && worth).then(|| {
        m.orochi.shown = s;
        s
    })
}

/// Ce qu'Orochi ne brise pas (l'etiquette `wither_immune`), ni ses cranes bleus.
pub(crate) fn immune(b: B) -> bool {
    matches!(b, AIR | BEDROCK | ZENITH_PORTAL | GATEWAY | WATER | LAVA | FIRE)
}

/// La place d'une tete : celle du milieu sur le dessus, les deux autres de part et d'autre, plus bas.
pub(crate) fn head(m: &Mob, i: usize) -> Vec3 {
    if i == 0 {
        return m.pos + Vec3::Y * 3.0;
    }
    let side = Vec3::new(m.yaw.cos(), 0.0, -m.yaw.sin()) * if i == 1 { 1.3 } else { -1.3 };
    m.pos + side + Vec3::Y * 2.2
}

/// Les sept cases du T dans le sens (`r` le long des cranes, `d` vers le bas), les cranes partant de `a` : les
/// cranes, les sable des ames, les deux cases d'air ; et le pied du T.
fn pattern(a: [i32; 3], r: [i32; 3], d: [i32; 3]) -> ([[i32; 3]; 3], [[i32; 3]; 4], [[i32; 3]; 2], [i32; 3]) {
    let at = |c: i32, row: i32| [a[0] + r[0] * c + d[0] * row, a[1] + r[1] * c + d[1] * row, a[2] + r[2] * c + d[2] * row];
    ([at(0, 0), at(1, 0), at(2, 0)], [at(0, 1), at(1, 1), at(2, 1), at(1, 2)], [at(0, 2), at(2, 2)], at(1, 2))
}

impl Server {
    /// Le crane pose en `at` acheve-t-il un T ? Alors Orochi s'eveille (WitherSkullBlock.checkSpawn).
    pub(crate) fn orochi_summon(&mut self, at: [i32; 3]) -> bool {
        if self.rules.difficulty == shared::rules::PEACEFUL {
            return false;
        }
        let get = |q: [i32; 3]| self.world.get(q).map_or(AIR, |x| x.0);
        let dirs = shared::signal::DIRS6;
        let mut found = None;
        'search: for r in dirs {
            for d in dirs {
                if r == d || r == shared::signal::neg(d) {
                    continue;
                }
                for c in 0..3 {
                    let a = [at[0] - r[0] * c, at[1] - r[1] * c, at[2] - r[2] * c];
                    let (skulls, sand, air, foot) = pattern(a, r, d);
                    if skulls.iter().all(|q| get(*q) == shared::dokuro::GASHA) && sand.iter().all(|q| get(*q) == blocks::SOUL_SAND) && air.iter().all(|q| get(*q) == AIR) {
                        found = Some((skulls, sand, foot, r));
                        break 'search;
                    }
                }
            }
        }
        let Some((skulls, sand, foot, r)) = found else { return false };
        for q in skulls.iter().chain(sand.iter()) {
            self.world.set(*q, AIR, 0);
        }
        let id = self.next_drop;
        let yaw = if r[0] != 0 { 0.0 } else { std::f64::consts::FRAC_PI_2 };
        self.spawn_mob(mk::OROCHI, Vec3::new(foot[0] as f64 + 0.5, foot[1] as f64 + 0.55, foot[2] as f64 + 0.5), 0.0, HP / 3.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            (m.orochi.wake, m.yaw) = (WAKE, yaw);
        }
        true
    }

    /// L'explosion de son eveil : puissance 7, sans feu, qu'il ne craint pas ; son cri de partout.
    pub(super) fn orochi_wake(&mut self, at: Vec3) {
        self.blast = 2;
        self.blast_skull = 1;
        self.explode_with(at, 7.0, false);
        // Son cri, de partout sous la regle `sons_pour_tous` (WITHER_SPAWNED, global).
        self.global_sound(cell(at), shared::proto::sound::OROCHI, 4);
    }

    /// Il brise les blocs sur 3 x 4 x 3 autour de lui.
    pub(super) fn orochi_break(&mut self, at: Vec3) {
        let c = cell(at);
        let mut any = false;
        for y in 0..=3 {
            for x in -1..=1 {
                for z in -1..=1 {
                    let q = [c[0] + x, c[1] + y, c[2] + z];
                    if self.world.get(q).is_some_and(|(b, _)| !immune(b)) {
                        self.break_block(q, true);
                        any = true;
                    }
                }
            }
        }
        if any {
            self.sound(c, shared::proto::sound::OROCHI, 5);
        }
    }

    /// Un crane d'Orochi, de `from` vers `to`.
    pub(super) fn orochi_skull(&mut self, from: Vec3, to: Vec3, by: u32, blue: bool) {
        let id = self.next_drop;
        self.next_drop += 1;
        let kind = if blue { BLUE_SKULL } else { SKULL };
        let vel = (to - from).normalize_or_zero() * ACCEL;
        self.broadcast(ServerMsg::ProjSpawn { id, pos: from.to_array(), vel: vel.to_array(), kind }, None);
        let tireur = self.auteur(by);
        self.projs.push(Proj { id, pos: from, vel, age: 0.0, kind, dmg: BITE, crit: false, owner: None, stack: None, ench: shared::ench::Ench::NONE, tip: None, planted: None, pierce: 0, pierced: Vec::new(), slain: Vec::new(), bolt: false, aim: None, by: Some(by), tireur });
        self.sound(cell(from), shared::proto::sound::OROCHI, 3);
    }

    /// La course des cranes : ils vont droit, prennent de l'elan, et touchent un bloc, un joueur ou une creature
    /// (pas Orochi qui l'a crache) ; sans Orochi, ils s'evanouissent (AbstractHurtingProjectile.tick).
    pub(super) fn orochi_skulls(&mut self) {
        let alive: HashSet<u32> = self.mobs.iter().filter(|m| m.kind == mk::OROCHI && m.hp > 0.0).map(|m| m.id).collect();
        let mut gone = Vec::new();
        // (ou, bleu, Orochi, joueur touche, creature touchee)
        let mut bursts: Vec<(Vec3, bool, Option<u32>, Option<u32>, Option<u32>)> = Vec::new();
        for p in self.projs.iter_mut().filter(|p| is_skull(p.kind)) {
            p.age += DT;
            let owner = p.by.filter(|b| alive.contains(b));
            if owner.is_none() || p.age > 60.0 {
                gone.push(p.id);
                continue;
            }
            let blue = p.kind == BLUE_SKULL;
            let mut hit = None;
            for _ in 0..2 {
                let before = p.pos;
                p.pos += p.vel * DT * 0.5;
                if self.world.get(cell(p.pos)).is_none_or(|(b, m)| blocks::solid(b, m)) {
                    hit = Some((before, None, None));
                    break;
                }
                let victim = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && c.mode != shared::rules::SPECTATOR).find(|(_, c)| {
                    let d = p.pos - Vec3::from(c.pos);
                    d.x.abs() < 0.46 && d.z.abs() < 0.46 && d.y > -0.16 && d.y < 1.96
                });
                if let Some((id, _)) = victim {
                    hit = Some((p.pos, Some(*id), None));
                    break;
                }
                let beast = self.mobs.iter().filter(|m| m.hp > 0.0 && Some(m.id) != p.by && !mk::vehicle(m.kind) && !mk::spectral(m.kind)).find(|m| {
                    let (hw, h) = m.dims();
                    let d = p.pos - m.pos;
                    d.x.abs() < hw + 0.16 && d.z.abs() < hw + 0.16 && d.y > -0.16 && d.y < h + 0.16
                });
                if let Some(m) = beast {
                    hit = Some((p.pos, None, Some(m.id)));
                    break;
                }
            }
            if let Some((at, who, beast)) = hit {
                gone.push(p.id);
                bursts.push((at, blue, owner, who, beast));
                continue;
            }
            let wet = self.world.get(cell(p.pos)).is_some_and(|(b, _)| b == WATER);
            let u = p.vel.normalize_or_zero();
            p.vel = (p.vel + u * ACCEL) * if wet { 0.8 } else if blue { BLUE_INERTIA } else { INERTIA };
        }
        self.projs.retain(|p| !gone.contains(&p.id));
        for id in gone {
            self.broadcast(ServerMsg::ProjRemove { id }, None);
        }
        let wither = match self.rules.difficulty {
            shared::rules::NORMAL => 200,
            shared::rules::HARD => 800,
            _ => 0,
        };
        for (at, blue, owner, who, beast) in bursts {
            let bite = if owner.is_some() { BITE } else { STRAY_BITE };
            let mut slain = None;
            if let Some(id) = who {
                self.blame = Some(crate::sommeil::Auteur::espece(mk::OROCHI));
                self.hurt_player_as(id, bite, Vec3::ZERO, crate::blessure::Dmg::Projectile);
                match self.clients.get(&id) {
                    Some(c) if c.dead => slain = Some(Vec3::from(c.pos)),
                    Some(_) if wither > 0 => self.give_effect(id, shared::effects::Effect::new(shared::effects::WITHER, 1, wither)),
                    _ => {}
                }
            }
            if let Some(id) = beast {
                if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                    let (armor, tough) = montures::defense(&self.world, m);
                    let d = taken(m, items::mitigate(bite, armor, tough));
                    m.hp -= d;
                    m.hurt_cd = 0.35;
                    if m.hp <= 0.0 {
                        slain = Some(m.pos);
                    } else if wither > 0 && super::kusuri::can_take(m.kind, shared::effects::WITHER) {
                        // Le crane fletrit aussi les creatures (WitherSkull.onHitEntity).
                        m.fx.add(shared::effects::Effect::new(shared::effects::WITHER, 1, wither));
                    }
                    self.broadcast(ServerMsg::MobHurt { id }, None);
                }
            }
            if let Some(spot) = slain {
                if let Some(o) = owner.and_then(|o| self.mobs.iter_mut().find(|m| m.id == o)) {
                    o.hp = (o.hp + 5.0).min(HP);
                }
                self.kuro_higanbana(spot);
            }
            self.blast = 2;
            self.blast_skull = if blue { 2 } else { 1 };
            self.explode_with(at, 1.0, false);
        }
    }

    /// Un kuro-higanbana la ou Orochi a tue (LivingEntity.createWitherRose) : pose si les creatures touchent au monde
    /// et qu'il y tient, sinon en objet.
    pub(crate) fn kuro_higanbana(&mut self, at: Vec3) {
        let c = cell(at);
        let rose = shared::flowers::KURO_HIGANBANA;
        let below = self.world.get([c[0], c[1] - 1, c[2]]).map_or(AIR, |x| x.0);
        if self.game.on(shared::gamerules::MOB_GRIEFING) && self.world.get(c).is_some_and(|x| x.0 == AIR) && items::support_ok(rose, below) {
            self.world.set(c, rose, 0);
        } else {
            self.spawn_drop(at + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(rose as shared::items::Id, 1), 0.5);
        }
    }

    /// La barre de vie d'Orochi, a 64 blocs (hors de Takamagahara tant que le Ryujin y vole).
    pub(crate) fn orochi_bar(&mut self) {
        if self.dim == shared::terre::TAKAMA && self.mobs.iter().any(|m| m.kind == mk::WYRM) {
            return;
        }
        let snakes: Vec<(Vec3, f64)> = self.mobs.iter().filter(|m| m.kind == mk::OROCHI && m.hp > 0.0).map(|m| (m.pos, m.hp)).collect();
        if snakes.is_empty() {
            if std::mem::take(&mut self.orochi_shown) {
                self.broadcast(ServerMsg::Boss { hp: None, kind: mk::OROCHI }, None);
            }
            return;
        }
        self.orochi_shown = true;
        if self.tick % 10 != 0 {
            return;
        }
        let dim = self.dim;
        for c in self.clients.values().filter(|c| c.ready && c.dim == dim) {
            let me = Vec3::from(c.pos);
            let hp = snakes.iter().filter(|s| s.0.distance(me) <= 64.0).min_by(|a, b| a.0.distance(me).total_cmp(&b.0.distance(me))).map(|s| (s.1 / HP).clamp(0.0, 1.0));
            c.send(ServerMsg::Boss { hp, kind: mk::OROCHI });
        }
    }

    /// Orochi pour la photo : eveille, au-dessus d'un sol de sable des ames, un T pret a cote.
    pub(crate) fn demo_orochi(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32 + 7];
        for z in -9..=8 {
            for x in -9..=9 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::SOUL_SAND, 0);
                for dy in 0..10 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // Un T a gauche, ses cranes poses.
        for (x, y) in [(5, 0), (4, 1), (5, 1), (6, 1)] {
            self.world.set([o[0] + x, o[1] + y, o[2] - 2], blocks::SOUL_SAND, 0);
        }
        for x in 4..=6 {
            self.world.set([o[0] + x, o[1] + 2, o[2] - 2], shared::dokuro::GASHA, 8);
        }
        let id = self.next_drop;
        self.spawn_mob(mk::OROCHI, Vec3::new(o[0] as f64 - 1.0, o[1] as f64 + 1.0, o[2] as f64 + 0.5), 0.0, HP);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            (m.pet.kept, m.orochi.still, m.yaw) = (true, true, std::f64::consts::PI);
        }
        self.rules.mode = shared::rules::CREATIVE;
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick d'Orochi. `prey` : les creatures qu'il peut prendre pour cibles (id, pieds, hauteur).
    pub(super) fn orochi_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], prey: &[(u32, Vec3, f64)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        // En paisible, il s'en va (WitherBoss.checkDespawn).
        if self.srv.rules.difficulty == shared::rules::PEACEFUL {
            m.dead = true;
            return;
        }
        let tick = self.srv.tick as i64;
        // L'eveil : immobile, il regagne sa vie, puis explose.
        if m.orochi.wake > 0 {
            let left = m.orochi.wake - 1;
            if left <= 0 {
                acts.push(Act::OrochiWake(m.pos + Vec3::Y * EYE));
            }
            m.orochi.wake = left;
            if tick % 10 == 0 {
                m.hp = (m.hp + 10.0).min(HP);
            }
            m.vel = Vec3::ZERO;
            return;
        }
        // Blesse : il brisera les blocs autour de lui, ses tetes s'impatientent ; qui l'a blesse devient sa cible.
        if std::mem::take(&mut m.orochi.struck) {
            if m.orochi.destroy <= 0 {
                m.orochi.destroy = 20;
            }
            for k in m.orochi.idle.iter_mut() {
                *k += 3;
            }
            if let Some((p, _)) = m.slayer.filter(|(p, _)| players.iter().any(|q| q.0 == *p && !q.3)) {
                m.orochi.heads[0] = Some(Foe::Player(p));
            }
        }
        // Ou est une proie (ses pieds, la hauteur de ses yeux) ; None si elle n'est plus la.
        let locate = |f: Foe| -> Option<(Vec3, f64)> {
            match f {
                Foe::Player(id) => players.iter().find(|p| p.0 == id && !p.3).map(|p| (p.1, 1.62)),
                Foe::Mob(id) => prey.iter().find(|q| q.0 == id).map(|q| (q.1, q.2 * 0.85)),
            }
        };
        let eye = m.pos + Vec3::Y * EYE;
        // Sa cible : gardee a 40 blocs, sinon la plus proche (NearestAttackableTargetGoal).
        let range = m.follow_range();
        if m.orochi.heads[0].and_then(locate).is_none_or(|(p, _)| p.distance(m.pos) > range) {
            let near_player = players.iter().filter(|p| !p.3 && p.1.distance(m.pos) <= range).map(|p| (Foe::Player(p.0), p.1.distance(m.pos)));
            let near_mob = prey.iter().filter(|q| q.1.distance(m.pos) <= range).map(|q| (Foe::Mob(q.0), q.1.distance(m.pos)));
            m.orochi.heads[0] = near_player.chain(near_mob).min_by(|a, b| a.1.total_cmp(&b.1)).map(|x| x.0);
        }
        m.target = match m.orochi.heads[0] {
            Some(Foe::Player(p)) => Some(p),
            _ => None,
        };
        let main = m.orochi.heads[0].and_then(locate);
        // Les deux tetes de cote (customServerAiStep).
        let hard = matches!(self.srv.rules.difficulty, shared::rules::NORMAL | shared::rules::HARD);
        for i in 1..3 {
            if tick < m.orochi.next[i - 1] {
                continue;
            }
            m.orochi.next[i - 1] = tick + 10 + self.rng.range(0, 10) as i64;
            if hard {
                let k = m.orochi.idle[i - 1];
                m.orochi.idle[i - 1] += 1;
                if k > 15 {
                    let mut r = |span: f64| (self.rng.d() * 2.0 - 1.0) * span;
                    let spot = m.pos + Vec3::new(r(10.0), r(5.0), r(10.0));
                    acts.push(Act::OrochiSkull(head(m, i), spot, m.id, true));
                    m.orochi.idle[i - 1] = 0;
                }
            }
            match m.orochi.heads[i] {
                Some(f) => {
                    let from = head(m, i);
                    match locate(f).filter(|(p, e)| p.distance_squared(m.pos) <= 900.0 && shared::path::sees(&self.srv.world, eye, *p + Vec3::Y * *e)) {
                        Some((p, e)) => {
                            acts.push(Act::OrochiSkull(from, p + Vec3::Y * e * 0.5, m.id, false));
                            m.orochi.next[i - 1] = tick + 40 + self.rng.range(0, 20) as i64;
                            m.orochi.idle[i - 1] = 0;
                        }
                        None => m.orochi.heads[i] = None,
                    }
                }
                None => {
                    let near = |p: Vec3| (p.x - m.pos.x).abs() <= 20.0 && (p.y - m.pos.y).abs() <= 8.0 && (p.z - m.pos.z).abs() <= 20.0 && p.distance(m.pos) <= 20.0;
                    let list: Vec<Foe> = players.iter().filter(|p| !p.3 && near(p.1)).map(|p| Foe::Player(p.0)).chain(prey.iter().filter(|q| near(q.1)).map(|q| Foe::Mob(q.0))).collect();
                    if !list.is_empty() {
                        m.orochi.heads[i] = Some(list[self.rng.range(0, list.len() as i32) as usize]);
                    }
                }
            }
        }
        // La tete du milieu (RangedAttackGoal : toutes les 40 ticks, si elle voit sa cible).
        match main {
            Some((p, e)) => {
                let sees = shared::path::sees(&self.srv.world, eye, p + Vec3::Y * e);
                m.orochi.seen = if sees { m.orochi.seen + 1 } else { 0 };
                m.orochi.attack -= 1;
                if m.orochi.attack == 0 {
                    if sees {
                        let blue = self.rng.d() < 0.001;
                        acts.push(Act::OrochiSkull(head(m, 0), p + Vec3::Y * e * 0.5, m.id, blue));
                        m.orochi.attack = 40;
                    }
                } else if m.orochi.attack < 0 {
                    m.orochi.attack = 40;
                }
            }
            None => (m.orochi.attack, m.orochi.seen) = (-1, 0),
        }
        // Son vol (WitherBoss.aiStep), en blocs par tick.
        if m.orochi.still {
            m.vel = Vec3::ZERO;
            return;
        }
        let powered = armored(m);
        let mut v = m.vel / 20.0;
        v.y *= 0.6;
        match main {
            Some((p, _)) => {
                if m.pos.y < p.y || (!powered && m.pos.y < p.y + 5.0) {
                    let dy = v.y.max(0.0);
                    v.y = dy + 0.3 - dy * 0.6;
                } else if powered || m.orochi.seen < 5 {
                    // Il redescend vers elle (FlyingMoveControl).
                    v.y -= 0.02;
                }
                let d = Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z);
                if d.length_squared() > 9.0 {
                    let n = d.normalize();
                    v.x += n.x * 0.3 - v.x * 0.6;
                    v.z += n.z * 0.3 - v.z * 0.6;
                }
                m.orochi.roam = None;
            }
            None => {
                // La flanerie (WaterAvoidingRandomFlyingGoal) : un point a 8 blocs, une fois sur 120.
                if m.orochi.roam.is_none() && self.rng.range(0, 120) == 0 {
                    let mut r = |span: f64| (self.rng.d() * 2.0 - 1.0) * span;
                    m.orochi.roam = Some(m.pos + Vec3::new(r(8.0), r(4.0), r(8.0)));
                }
                if let Some(w) = m.orochi.roam {
                    let d = w - m.pos;
                    if d.length() < 1.0 {
                        m.orochi.roam = None;
                    } else {
                        v += d.normalize() * 0.02;
                    }
                }
            }
        }
        if v.x * v.x + v.z * v.z > 0.05 {
            m.yaw = v.x.atan2(v.z);
        }
        if let Some((p, _)) = main {
            m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z);
        }
        m.vel = v * 20.0;
        let before = m.vel;
        move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        if m.vel.x != before.x || m.vel.z != before.z {
            m.orochi.roam = None;
        }
        m.vel.x *= 0.91;
        m.vel.z *= 0.91;
        m.vel.y *= 0.98;
        // Les blocs qu'il brise, 20 ticks apres la blessure.
        if m.orochi.destroy > 0 {
            m.orochi.destroy -= 1;
            if m.orochi.destroy == 0 && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
                acts.push(Act::OrochiBreak(m.pos));
            }
        }
        if tick % 20 == 0 {
            m.hp = (m.hp + 1.0).min(HP);
        }
        if self.rng.range(0, 160) == 0 {
            self.sound(cell(eye), shared::proto::sound::OROCHI, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs::sanzoku::tests::ground;

    fn join(srv: &mut Server, at: [f64; 3]) -> std::sync::mpsc::Receiver<ServerMsg> {
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        srv.clients.insert(1, c);
        rx
    }

    fn run(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_projs();
        }
    }

    /// Le T : trois cranes sur quatre sable des ames, de l'air de part et d'autre du pied.
    fn build(srv: &mut Server, o: [i32; 3], last: bool) {
        for (x, y) in [(1, 0), (0, 1), (1, 1), (2, 1)] {
            srv.world.set([o[0] + x, o[1] + y, o[2]], blocks::SOUL_SAND, 0);
        }
        for x in 0..if last { 3 } else { 2 } {
            srv.world.set([o[0] + x, o[1] + 2, o[2]], shared::dokuro::GASHA, 0);
        }
    }

    /// D13g : le T eveille Orochi (pas en paisible, pas sans air au pied) ; 220 ticks d'eveil invulnerable, au tiers
    /// de sa vie, puis l'explosion ; il ne s'en va pas au loin.
    #[test]
    fn the_t_wakes_orochi() {
        let mut srv = Server::new(5, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv) as i32;
        let o = [0, y, 0];
        let _rx = join(&mut srv, [1.5, y as f64, 4.5]);
        // En paisible, rien.
        srv.rules.difficulty = shared::rules::PEACEFUL;
        build(&mut srv, o, true);
        assert!(!srv.orochi_summon([2, y + 2, 0]));
        srv.rules.difficulty = shared::rules::NORMAL;
        // Un bloc a cote du pied : rien.
        srv.world.set([0, y, 0], blocks::STONE, 0);
        assert!(!srv.orochi_summon([2, y + 2, 0]));
        srv.world.set([0, y, 0], AIR, 0);
        // Pose du dernier crane par un joueur.
        srv.world.set([2, y + 2, 0], AIR, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(shared::dokuro::GASHA as shared::items::Id, 1));
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::PI;
        srv.on_msg(1, ClientMsg::Use { target: Some(([2, y + 1, 0], [2, y + 2, 0])), hit: [128; 3] });
        let m = srv.mobs.iter().find(|m| m.kind == mk::OROCHI).expect("Orochi s'eveille");
        assert_eq!((m.hp, m.orochi.wake), (100.0, WAKE));
        assert!((m.pos - Vec3::new(1.5, y as f64 + 0.55, 0.5)).length() < 1e-9);
        for q in [[0, y + 1, 0], [1, y, 0], [1, y + 2, 0], [2, y + 2, 0]] {
            assert_eq!(srv.world.get(q).map(|x| x.0), Some(AIR));
        }
        // Couche sur le flanc, le T marche aussi.
        let mut srv2 = Server::new(5, None);
        srv2.rules.difficulty = shared::rules::NORMAL;
        let y2 = ground(&mut srv2) as i32 + 3;
        for (x, z) in [(0, 0), (1, 0), (2, 0), (1, 1)] {
            srv2.world.set([x, y2, z], blocks::SOUL_SAND, 0);
        }
        for x in 0..3 {
            srv2.world.set([x, y2, 0 - 1], shared::dokuro::GASHA, 0);
        }
        assert!(srv2.orochi_summon([1, y2, -1]));
        // Invulnerable pendant l'eveil, il regagne sa vie ; au bout, l'explosion casse le sol.
        let id = srv.mobs.iter().find(|m| m.kind == mk::OROCHI).unwrap().id;
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        assert_eq!(taken(m, 50.0), 0.0);
        let below = [1, y - 1, 0];
        run(&mut srv, 219);
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.orochi.wake == 1 && (m.hp - HP).abs() < 1e-9 && srv.world.get(below).is_some_and(|x| x.0 != AIR));
        run(&mut srv, 1);
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().orochi.wake, 0);
        assert!(srv.world.get([1, y, 0]).is_some_and(|x| x.0 == AIR) && srv.world.get(below).is_some_and(|x| x.0 == AIR), "l'explosion creuse");
        assert_eq!(srv.mobs.iter().find(|m| m.id == id).unwrap().hp, HP, "son explosion ne le blesse pas");
        // Il ne s'en va pas au loin ; en paisible, si.
        srv.clients.get_mut(&1).unwrap().pos = [500.0, y as f64, 500.0];
        run(&mut srv, 40);
        assert!(srv.mobs.iter().any(|m| m.id == id));
        srv.rules.difficulty = shared::rules::PEACEFUL;
        run(&mut srv, 1);
        assert!(!srv.mobs.iter().any(|m| m.id == id));
    }

    /// D13g : il vise et crache des cranes qui blessent de 8 et fletrissent ; il monte au-dessus de sa cible ; blesse,
    /// il brise les blocs autour de lui ; sous la moitie, les fleches rebondissent ; il laisse son etoile.
    #[test]
    fn orochi_fights() {
        let mut srv = Server::new(5, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let _rx = join(&mut srv, [0.5, y, 0.5]);
        let id = srv.next_drop;
        srv.spawn_mob(mk::OROCHI, Vec3::new(0.5, y + 1.0, 14.5), 0.0, HP);
        assert!(crate::undead(mk::OROCHI) && mk::fire_immune(mk::OROCHI) && mk::max_hp(mk::OROCHI) == 300.0);
        // Il vole vers le joueur et se tient au-dessus de lui.
        let mut hit = false;
        for _ in 0..200 {
            run(&mut srv, 1);
            srv.clients.get_mut(&1).unwrap().pos = [0.5, y, 0.5];
            if srv.clients[&1].hp < 20.0 {
                hit = true;
            }
            srv.clients.get_mut(&1).unwrap().hp = 20.0;
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.pos.y > y + 3.0 && Vec3::new(m.pos.x - 0.5, 0.0, m.pos.z - 0.5).length() < 4.5, "{:?}", m.pos);
        assert!(hit, "ses cranes touchent");
        assert!(srv.clients[&1].effects.has(shared::effects::WITHER));
        // Blesse, il brise les blocs autour de lui 20 ticks plus tard.
        let at = cell(srv.mobs.iter().find(|m| m.id == id).unwrap().pos);
        srv.clients.get_mut(&1).unwrap().pos = [0.5, 200.0, 0.5];
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.vel = Vec3::ZERO;
        let d = taken(m, 1.0);
        m.hp -= d;
        let spot = [at[0], at[1] + 1, at[2]];
        srv.world.set(spot, blocks::PLANKS, 0);
        srv.world.set([at[0] + 1, at[1], at[2]], BEDROCK, 0);
        let pin = |srv: &mut Server| {
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.pos = Vec3::new(at[0] as f64 + 0.5, at[1] as f64, at[2] as f64 + 0.5);
        };
        for _ in 0..22 {
            pin(&mut srv);
            run(&mut srv, 1);
        }
        assert_eq!(srv.world.get(spot).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.get([at[0] + 1, at[1], at[2]]).map(|x| x.0), Some(BEDROCK));
        // Sous la moitie, une fleche rebondit.
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.hp = 100.0;
        let target = m.pos + Vec3::Y * 1.5;
        assert!(armored(m));
        srv.spawn_shot(target - Vec3::X * 3.0, Vec3::X * 40.0, 0, 2.0, Some(1), None);
        for _ in 0..4 {
            srv.tick_projs();
        }
        let m = srv.mobs.iter().find(|m| m.id == id).unwrap();
        assert!(m.hp >= 100.0, "{}", m.hp);
        // Tue : son etoile, qui ne disparait jamais.
        srv.drops.clear();
        let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
        m.hp = 0.0;
        run(&mut srv, 30);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::OROCHI_HOSHI));
        for d in srv.drops.iter_mut() {
            d.age = 400.0;
        }
        srv.tick_drops();
        assert!(srv.drops.iter().any(|d| d.stack.id == items::OROCHI_HOSHI));
    }

    /// D13g : un crane qui tue une creature fait pousser un kuro-higanbana et soigne Orochi de 5 ; le crane bleu
    /// brise l'obsidienne.
    #[test]
    fn orochi_skulls_kill_and_bloom() {
        let mut srv = Server::new(5, None);
        srv.spawning = false;
        srv.rules.difficulty = shared::rules::NORMAL;
        let y = ground(&mut srv);
        let snake = srv.next_drop;
        srv.spawn_mob(mk::OROCHI, Vec3::new(0.5, y + 6.0, 0.5), 0.0, 200.0);
        let cow = srv.next_drop;
        srv.spawn_mob(mk::COW, Vec3::new(0.5, y, 6.5), 0.0, 1.0);
        srv.world.set([0, y as i32 - 1, 6], blocks::GRASS, 0);
        srv.orochi_skull(Vec3::new(0.5, y + 1.0, 3.5), Vec3::new(0.5, y + 0.6, 6.5), snake, false);
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == cow).is_none_or(|m| m.hp <= 0.0));
        assert!(srv.mobs.iter().find(|m| m.id == snake).unwrap().hp >= 205.0);
        assert!(srv.world.get([0, y as i32, 6]).is_some_and(|x| x.0 == shared::flowers::KURO_HIGANBANA) || srv.drops.iter().any(|d| d.stack.id == shared::flowers::KURO_HIGANBANA as shared::items::Id));
        // Le crane bleu brise l'obsidienne.
        let wall = [10, y as i32 + 1, 0];
        srv.world.set(wall, OBSIDIAN, 0);
        srv.orochi_skull(Vec3::new(5.5, y + 1.5, 0.5), Vec3::new(10.5, y + 1.5, 0.5), snake, true);
        for _ in 0..200 {
            srv.tick_projs();
        }
        assert_eq!(srv.world.get(wall).map(|x| x.0), Some(AIR));
        // G22 : une creature tuee par le seul souffle du crane laisse aussi sa fleur.
        let pig = srv.next_drop;
        srv.spawn_mob(mk::PIG, Vec3::new(-7.5, y, -7.5), 0.0, 1.0);
        srv.world.set([-8, y as i32 - 1, -9], blocks::GRASS, 0);
        srv.world.set([-9, y as i32 - 1, -8], blocks::GRASS, 0);
        srv.world.set([-8, y as i32 - 1, -8], blocks::GRASS, 0);
        srv.blast_skull = 1;
        srv.explode_with(Vec3::new(-7.5, y + 0.2, -6.9), 1.0, false);
        assert!(srv.mobs.iter().find(|m| m.id == pig).is_none_or(|m| m.hp <= 0.0));
        let bloom = |s: &Server| s.world.get([-8, y as i32, -8]).is_some_and(|x| x.0 == shared::flowers::KURO_HIGANBANA) || s.drops.iter().any(|d| d.stack.id == shared::flowers::KURO_HIGANBANA as shared::items::Id && d.pos.x < -4.0);
        assert!(bloom(&srv));
    }
}

//! Le Ryujin, le dragon de Takamagahara, et ses cristaux reiseki : l'EnderDragon de Minecraft 26.3, ses phases
//! (DragonPhaseManager), son combat (EndDragonFight) et l'EndCrystal.
//!
//! Le Ryujin (200 PV) tourne autour de l'ile par douze points a 60 blocs du centre. Tous les trois points, il
//! choisit : se poser sur l'autel une fois sur (cristaux + 3), sinon fondre sur un joueur (selon sa distance, et une
//! fois sur (cristaux + 2)) pour lui cracher une boule de souffle quand il le tient dans l'axe depuis 5 ticks. Pose,
//! il guette 25 ticks le joueur le plus proche a 20 blocs, rugit 40 ticks, puis souffle 200 ticks une nappe de
//! brume sur le sol devant lui ; quatre souffles, ou plus de 50 points de degats encaisses, et il s'envole ; sans
//! personne a 20 blocs pendant 100 ticks, il s'envole et charge le joueur le plus proche. Pose, il laisse rebondir
//! les tirs. En vol, sa tete mord (10) et ses ailes repoussent (5) ; il brise ce qu'il traverse, sauf la roche-mere,
//! l'obsidienne, la pierre de Takamagahara, les barreaux et les voiles.
//!
//! Le cristal le plus proche a 32 blocs le soigne d'un point tous les dix ticks ; qu'on brise ce cristal-la, et le
//! Ryujin perd 10 points. Un cristal eclate au moindre coup, fleche ou boule de neige (puissance 6) ; souffle par
//! une explosion, il disparait sans eclater. Mort, le Ryujin s'eleve pendant 200 ticks en semant son experience
//! (12 000 la premiere fois, 500 ensuite), puis l'autel s'emplit du voile du retour et une porte celeste s'ouvre.
use super::*;
use shared::ryujin as arena;

/// La boule de souffle du Ryujin (DragonFireball).
pub(crate) const RYU_FIREBALL: shared::mobs::Espece = 14;
/// Sa mort dure 200 ticks.
pub(crate) const DEATH_TICKS: i32 = 200;
/// Le quart de sa vie : encaisse pose, il s'envole.
const SIT_LIMIT: f64 = 50.0;
/// La couleur de son souffle.
pub(crate) const BREATH_COLOR: u32 = 0xB45AE6;

#[derive(Clone, Copy, Default, Debug, PartialEq, Eq)]
pub(crate) enum Phase {
    /// Il tourne autour de l'ile (HoldingPattern).
    #[default]
    Holding,
    /// Il fond sur un joueur pour lui cracher son souffle (StrafePlayer).
    Strafe,
    /// Il gagne le dessus de l'autel (LandingApproach), puis s'y pose (Landing).
    Approach,
    Landing,
    /// Pose : il guette (SittingScanning), rugit (SittingAttacking), souffle (SittingFlaming).
    Scanning,
    Roaring,
    Flaming,
    /// Il reprend son vol (Takeoff), ou charge un joueur (ChargingPlayer).
    Takeoff,
    Charging,
    /// Il meurt (Dying).
    Dying,
}

/// L'etat du Ryujin.
#[derive(Clone, Copy, Default, Debug)]
pub(crate) struct Ryu {
    pub(crate) phase: Phase,
    /// Ticks passes dans la phase.
    pub(crate) t: i32,
    /// Le point vise sur le grand cercle, le sens, les points passes depuis le dernier choix.
    pub(crate) node: i32,
    pub(crate) back: bool,
    pub(crate) hops: u8,
    /// Le joueur qu'il poursuit, le point qu'il charge.
    pub(crate) prey: Option<u32>,
    pub(crate) aim: Vec3,
    /// Ticks passes a tenir sa proie dans l'axe.
    pub(crate) seen: i32,
    /// Souffles depuis qu'il s'est pose ; degats encaisses pose ; sa vie au tick precedent.
    pub(crate) flames: u8,
    pub(crate) sat: f64,
    pub(crate) last: f64,
    /// Le cristal qui le soigne.
    pub(crate) crystal: Option<u32>,
    pub(crate) clock: u32,
    /// Ticks avant de mordre ou de repousser de nouveau.
    pub(crate) bite: i32,
    /// Un cristal reiseki que rien ne brise, le temps du rappel (SpikeFeature, `crystalInvulnerable`).
    pub(crate) shield: bool,
    /// Le coup qui vient touche sa tete (sinon le corps n'en prend que le quart, plus un).
    pub(crate) head_hit: bool,
}
crate::coutures::suit!(Ryu: aim);

/// Sa tete, a 3,5 blocs devant lui (la partie `head` de l'EnderDragon).
pub(crate) fn head_of(m: &Mob) -> Vec3 {
    m.pos + Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()) * 3.5 + Vec3::Y
}

/// Le coup parti de `from` dans la direction `dir` touche-t-il la tete du Ryujin (sa boite de deux blocs) ?
/// On le note pour `share`.
pub(crate) fn aim_head(m: &mut Mob, from: Vec3, dir: Vec3) {
    if m.kind != mk::WYRM {
        return;
    }
    let h = head_of(m);
    let dir = dir.normalize_or_zero();
    let t = (h - from).dot(dir).max(0.0);
    m.ryu.head_hit = (from + dir * t).distance(h) <= 1.2;
}

/// La part que prend le Ryujin : pleine a la tete, le quart plus un point (au plus le coup) ailleurs
/// (EnderDragon.hurt : `damage / 4 + min(damage, 1)` hors de la tete).
pub(crate) fn share(m: &mut Mob, d: f64) -> f64 {
    if m.kind != mk::WYRM {
        return d;
    }
    let head = std::mem::take(&mut m.ryu.head_hit);
    if head || d <= 0.0 {
        d
    } else {
        d / 4.0 + d.min(1.0)
    }
}

/// Est-il pose sur l'autel ?
pub(crate) fn sitting(m: &Mob) -> bool {
    m.kind == mk::WYRM && matches!(m.ryu.phase, Phase::Scanning | Phase::Roaring | Phase::Flaming)
}

/// Meurt-il encore (sa vie est a zero, mais il s'eleve) ?
pub(crate) fn dying(m: &Mob) -> bool {
    m.kind == mk::WYRM && m.ryu.phase == Phase::Dying && m.ryu.t < DEATH_TICKS
}

fn set(m: &mut Mob, p: Phase) {
    m.ryu.phase = p;
    m.ryu.t = 0;
    m.ryu.seen = 0;
}

/// Le point `i` du grand cercle (douze points a 60 blocs, a 73 de haut au moins, cinq au-dessus du sol).
fn node(i: i32, ground: f64) -> Vec3 {
    let a = 2.0 * (-std::f64::consts::PI + std::f64::consts::PI / 12.0 * i as f64);
    Vec3::new((60.0 * a.cos()).floor() + 0.5, 73f64.max(ground + 5.0), (60.0 * a.sin()).floor() + 0.5)
}

/// Ce que le Ryujin ne brise pas (l'etiquette `dragon_immune`).
fn immune(b: B) -> bool {
    matches!(b, AIR | BEDROCK | OBSIDIAN | ZENITH_STONE | ZENITH_PORTAL | GATEWAY | IRON_BARS | WATER | LAVA | FIRE)
}

impl Server {
    /// Le Ryujin est mort : l'autel s'emplit du voile du retour, la porte celeste suivante s'ouvre.
    pub(super) fn ryujin_slain(&mut self) {
        // L'emaki de chacun de ceux qui etaient la-haut (EndDragonFight : tous les joueurs du combat).
        let there: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && c.dim == shared::terre::TAKAMA).map(|(id, _)| *id).collect();
        for id in there {
            self.emaki_event(id, shared::emaki::ev::KILL_DRAGON);
        }
        let first = !self.world.boss_dead;
        self.world.set_boss_dead();
        let pod = gen::podium(self.world.graine());
        for z in -4..=4 {
            for x in -4..=4 {
                for dy in -1..=3 {
                    if let Some(b) = arena::podium_block(x, dy, z, true) {
                        self.world.ensure(((x).div_euclid(16), (z).div_euclid(16)));
                        self.world.set([x, pod[1] + dy, z], b, if b == ZENITH_PORTAL { arena::OPENED } else { 0 });
                    }
                }
            }
        }
        // La tama du Ryujin, la premiere fois, sur le pilier de l'autel.
        if first {
            let top = (pod[1] + 4..pod[1] + 40).find(|y| self.world.get([0, *y, 0]).is_some_and(|(b, _)| b == AIR)).unwrap_or(pod[1] + 4);
            self.world.set([0, top, 0], RYU_TAMA, 0);
        }
        for g in arena::gateways(self.world.graine()) {
            self.world.ensure((g[0].div_euclid(16), g[2].div_euclid(16)));
            if self.world.get(g).is_some_and(|(b, _)| b == GATEWAY) {
                continue;
            }
            self.sound(g, shared::proto::sound::BLOC, shared::proto::sound::BLOC_PORTE_CELESTE);
            for dy in -2..=2 {
                for dz in -1..=1 {
                    for dx in -1..=1 {
                        let (fx, fy, fz, far) = (dx == 0, dy == 0, dz == 0, i32::abs(dy) == 2);
                        let b = if fx && fy && fz {
                            GATEWAY
                        } else if (far && fx && fz) || ((fx || fz) && !far && !fy) {
                            BEDROCK
                        } else {
                            AIR
                        };
                        self.world.set([g[0] + dx, g[1] + dy, g[2] + dz], b, 0);
                    }
                }
            }
            break;
        }
        self.broadcast(ServerMsg::Boss { hp: None, kind: mk::WYRM }, None);
        self.broadcast(ServerMsg::Info { text: "Ryujin est vaincu ! L'autel s'emplit du voile du retour, une porte celeste s'ouvre...".to_string() }, None);
    }

    /// Un cristal est frappe : il eclate (puissance 6), sauf s'il est souffle par une explosion ; s'il soignait le
    /// Ryujin, celui-ci perd 10 points ; brise par un joueur, il attire le Ryujin qui tourne.
    pub(crate) fn crystal_struck(&mut self, id: u32, by: Option<u32>, blast: bool) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == id && m.kind == mk::REISEKI && m.hp > 0.0 && !m.ryu.shield) else { return };
        m.hp = 0.0;
        m.dead = true;
        let at = m.pos;
        self.broadcast(ServerMsg::MobRemove { id }, None);
        if !blast {
            self.blast = 0;
            self.explode(at, 6.0);
        }
        // L'un des quatre cristaux du rappel : le rappel s'interrompt, l'autel se rallume (onCrystalDestroyed).
        if self.world.recall.as_ref().is_some_and(|r| r.crystals.contains(&id)) {
            self.world.recall = None;
            self.unshield_crystals();
            self.paint_altar(true);
        }
        if let Some(w) = self.mobs.iter_mut().find(|w| w.kind == mk::WYRM && w.hp > 0.0 && w.ryu.crystal == Some(id)) {
            w.hp -= 10.0;
            w.ryu.crystal = None;
            let wid = w.id;
            self.broadcast(ServerMsg::MobHurt { id: wid }, None);
        }
        let player = by.filter(|p| self.clients.get(p).is_some_and(|c| !shared::rules::invulnerable(c.mode)));
        if let Some(p) = player {
            if let Some(w) = self.mobs.iter_mut().find(|w| w.kind == mk::WYRM && w.hp > 0.0 && w.ryu.phase == Phase::Holding) {
                set(w, Phase::Strafe);
                w.ryu.prey = Some(p);
            }
        }
    }

    /// Pose un cristal reiseki tenu sur l'obsidienne ou la roche-mere visee, si deux blocs d'air la surmontent et que
    /// rien ne s'y tient (EndCrystalItem.useOn).
    pub(crate) fn place_crystal(&mut self, id: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| st.id == items::REISEKI) else { return false };
        if !self.world.get(pos).is_some_and(|(b, _)| matches!(b, OBSIDIAN | BEDROCK)) {
            return false;
        }
        let up = [pos[0], pos[1] + 1, pos[2]];
        if (1..=2).any(|k| !self.world.get([pos[0], pos[1] + k, pos[2]]).is_some_and(|(b, _)| b == AIR)) {
            return false;
        }
        let at = Vec3::new(up[0] as f64 + 0.5, up[1] as f64, up[2] as f64 + 0.5);
        if self.mobs.iter().any(|m| m.hp > 0.0 && (m.pos - at).abs().max_element() < 1.0 + mk::size(m.kind).0) {
            return false;
        }
        let creative = c.mode == shared::rules::CREATIVE;
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        self.spawn_mob(mk::REISEKI, at, 0.0, 1.0);
        self.try_recall();
        if self.world.recall.is_some() {
            self.emaki_event(id, shared::emaki::ev::RESPAWN_DRAGON);
        }
        true
    }

    /// L'autel du retour, empli du voile (`active`) ou vide.
    fn paint_altar(&mut self, active: bool) {
        let pod = gen::podium(self.world.graine());
        for z in -4..=4 {
            for x in -4..=4 {
                self.world.ensure((i32::div_euclid(x, 16), i32::div_euclid(z, 16)));
                for dy in -1..=3 {
                    if let Some(b) = arena::podium_block(x, dy, z, active) {
                        if self.world.get([x, pod[1] + dy, z]).is_some_and(|(o, _)| o != b) {
                            self.world.set([x, pod[1] + dy, z], b, if b == ZENITH_PORTAL { arena::OPENED } else { 0 });
                        }
                    }
                }
            }
        }
    }

    fn unshield_crystals(&mut self) {
        for m in self.mobs.iter_mut().filter(|m| m.kind == mk::REISEKI) {
            m.ryu.shield = false;
        }
    }

    /// Quatre cristaux poses au bord de l'autel vide, sur les quatre cotes, rappellent le Ryujin vaincu
    /// (EndDragonFight.tryRespawn) : chacun doit toucher la case a deux blocs du pilier, au-dessus du voile.
    pub(crate) fn try_recall(&mut self) {
        if self.dim != shared::terre::TAKAMA || !self.world.boss_dead || self.world.recall.is_some() || self.mobs.iter().any(|m| m.kind == mk::WYRM) {
            return;
        }
        let pod = gen::podium(self.world.graine());
        let mut crystals = Vec::new();
        for (dx, dz) in [(2, 0), (-2, 0), (0, 2), (0, -2)] {
            let c = Vec3::new(dx as f64 + 0.5, pod[1] as f64 + 1.5, dz as f64 + 0.5);
            let near = |m: &&Mob| m.kind == mk::REISEKI && m.hp > 0.0 && (m.pos.x - c.x).abs() < 1.5 && (m.pos.z - c.z).abs() < 1.5 && m.pos.y < c.y + 0.5 && m.pos.y + 2.0 > c.y - 0.5;
            let Some(m) = self.mobs.iter().find(near) else { return };
            crystals.push(m.id);
        }
        self.world.recall = Some(crate::world::Recall { stage: 0, t: 0, crystals });
        self.paint_altar(false);
        self.broadcast(ServerMsg::Info { text: "Les cristaux appellent le Ryujin...".to_string() }, None);
    }

    /// Un tick du rappel (DragonRespawnAnimation) : l'appel (100 ticks), la preparation (100), les dix aiguilles
    /// relevees une a une toutes les 40 ticks avec un cristal neuf que rien ne brise, puis l'invocation (100) : les
    /// quatre cristaux eclatent et le Ryujin renait au-dessus de l'autel.
    pub(crate) fn recall_tick(&mut self) {
        let Some(mut r) = self.world.recall.take() else { return };
        let seed = self.world.graine();
        match r.stage {
            0 | 1 => {
                if r.t >= 100 {
                    (r.stage, r.t) = (r.stage + 1, 0);
                    self.world.recall = Some(r);
                    return;
                }
            }
            2 => {
                let j = (r.t / 40) as usize;
                let spikes = arena::spikes(seed);
                if r.t % 40 == 39 && j < spikes.len() {
                    self.raise_spike(spikes[j]);
                } else if r.t % 40 == 0 && j >= spikes.len() {
                    (r.stage, r.t) = (3, 0);
                    self.world.recall = Some(r);
                    return;
                }
            }
            _ => {
                if r.t >= 100 {
                    self.unshield_crystals();
                    for id in &r.crystals {
                        let Some(m) = self.mobs.iter_mut().find(|m| m.id == *id && m.hp > 0.0) else { continue };
                        (m.hp, m.dead) = (0.0, true);
                        let at = m.pos;
                        self.broadcast(ServerMsg::MobRemove { id: *id }, None);
                        self.blast = 3;
                        self.explode(at, 6.0);
                    }
                    let pod = gen::podium(seed);
                    self.spawn_mob(mk::WYRM, Vec3::new(0.5, pod[1] as f64 + 40.0, 0.5), 0.0, mk::WYRM_HP);
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.kind == mk::WYRM) {
                        m.ryu.last = mk::WYRM_HP;
                    }
                    self.world.set_recalled(true);
                    self.broadcast(ServerMsg::Info { text: "Ryujin renait de ses cendres !".to_string() }, None);
                    return;
                }
            }
        }
        r.t += 1;
        self.world.recall = Some(r);
    }

    /// Releve une aiguille (SpikeFeature.placeSpike) : un souffle (5) sans degat pour les blocs, l'obsidienne jusqu'a
    /// son sommet, sa cage, et un cristal neuf sur son socle, que rien ne brise jusqu'a la fin du rappel.
    fn raise_spike(&mut self, s: arena::Spike) {
        let top = Vec3::new(s.x as f64 + 0.5, s.h as f64 + 1.0, s.z as f64 + 0.5);
        self.blast = 3;
        self.explode(top, 5.0);
        for cz in (s.z - s.r - 2).div_euclid(16)..=(s.z + s.r + 2).div_euclid(16) {
            for cx in (s.x - s.r - 2).div_euclid(16)..=(s.x + s.r + 2).div_euclid(16) {
                self.world.ensure((cx, cz));
            }
        }
        for dz in -s.r - 2..=s.r + 2 {
            for dx in -s.r - 2..=s.r + 2 {
                let (x, z) = (s.x + dx, s.z + dz);
                if dx * dx + dz * dz <= s.r * s.r + 1 {
                    for y in 1..s.h + 10 {
                        let b = if y < s.h { OBSIDIAN } else { AIR };
                        if self.world.get([x, y, z]).is_some_and(|(o, _)| o != b) {
                            self.world.set([x, y, z], b, 0);
                        }
                    }
                }
                if (dx, dz) == (0, 0) {
                    self.world.set([x, s.h, z], BEDROCK, 0);
                }
                if s.caged && dx.abs() <= 2 && dz.abs() <= 2 {
                    for dy in 0..=3 {
                        if dx.abs() == 2 || dz.abs() == 2 || dy == 3 {
                            self.world.set([x, s.h + dy, z], IRON_BARS, 0);
                        }
                    }
                }
            }
        }
        let old: Vec<u32> = self.mobs.iter().filter(|m| m.kind == mk::REISEKI && m.hp > 0.0 && (m.pos - top).abs().max_element() < 2.0).map(|m| m.id).collect();
        for id in old {
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                (m.hp, m.dead) = (0.0, true);
            }
            self.broadcast(ServerMsg::MobRemove { id }, None);
        }
        let id = self.next_drop;
        self.spawn_mob(mk::REISEKI, top, 0.0, 1.0);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.ryu.shield = true;
            m.pet.kept = true;
        }
    }

    /// La tama du Ryujin, frappee ou touchee, saute (DragonEggBlock.teleport) : mille essais au plus, chacun a
    /// (16 - 16, 8 - 8, 16 - 16) blocs au hasard, vers une case d'air.
    pub(crate) fn egg_hop(&mut self, pos: [i32; 3]) -> bool {
        if !self.world.get(pos).is_some_and(|(b, _)| b == RYU_TAMA) {
            return false;
        }
        for _ in 0..1000 {
            let (dx, dy, dz) = (self.rng.range(0, 16) - self.rng.range(0, 16), self.rng.range(0, 8) - self.rng.range(0, 8), self.rng.range(0, 16) - self.rng.range(0, 16));
            let to = [pos[0] + dx, pos[1] + dy, pos[2] + dz];
            if to[1] < 1 || to[1] >= shared::chunk::H as i32 - 1 {
                continue;
            }
            if self.world.get(to).is_some_and(|(b, _)| b == AIR) {
                self.world.set(pos, AIR, 0);
                self.world.set(to, RYU_TAMA, 0);
                self.sound(to, shared::proto::sound::RYU, 3);
                return true;
            }
        }
        true
    }
}

impl Server {
    /// Vitrine (EPICUBE_DEMO=ryujin) : l'arene du Zenith recopiee devant le point d'apparition, ses aiguilles, ses
    /// cristaux et son autel, vue du sud a trente blocs au-dessus de l'autel ; un cristal pose a portee de main.
    pub(crate) fn demo_ryujin(&mut self) {
        let seed = self.world.graine();
        let pod = gen::podium(seed);
        let eye = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        let (bx, bz) = (eye[0] >> 4, (eye[2] + 75) >> 4);
        let dy = eye[1] - 30 - pod[1];
        let h = shared::chunk::H as i32;
        for cz in -6..=3 {
            for cx in -4..=3 {
                let src = shared::gen::generate(2, seed, cx, cz);
                self.world.ensure((bx + cx, bz + cz));
                self.world.encoded.remove(&(bx + cx, bz + cz));
                let Some(sc) = self.world.chunks.get_mut(&(bx + cx, bz + cz)) else { continue };
                for lz in 0..16 {
                    for lx in 0..16 {
                        for y in 0..h {
                            let from = y - dy;
                            let i = shared::chunk::idx(lx, y as usize, lz);
                            (sc.c.b[i], sc.c.m[i]) = if (0..h).contains(&from) {
                                let j = shared::chunk::idx(lx, from as usize, lz);
                                (src.b[j], src.m[j])
                            } else {
                                (AIR, 0)
                            };
                        }
                    }
                }
                sc.modified = true;
            }
        }
        let (ox, oz) = (bx * 16, bz * 16);
        for s in shared::ryujin::spikes(seed) {
            let [x, y, z] = s.crystal();
            self.spawn_mob(mk::REISEKI, Vec3::new((ox + x) as f64 + 0.5, (y + dy) as f64, (oz + z) as f64 + 0.5), 0.0, 1.0);
        }
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.world.set([eye[0] + dx, eye[1] - 1, eye[2] + dz], OBSIDIAN, 0);
            }
        }
        self.world.set([eye[0] + 1, eye[1] - 1, eye[2] + 4], OBSIDIAN, 0);
        self.spawn_mob(mk::REISEKI, Vec3::new(eye[0] as f64 + 1.5, eye[1] as f64, eye[2] as f64 + 4.5), 0.0, 1.0);
        // Et la tama du Ryujin, a cote.
        self.world.set([eye[0] - 1, eye[1] - 1, eye[2] + 3], OBSIDIAN, 0);
        self.world.set([eye[0] - 1, eye[1], eye[2] + 3], RYU_TAMA, 0);
        self.world.updates.clear();
        self.time = 6000.0 / 24000.0;
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick du Ryujin. `crystals` : les cristaux de ce monde.
    pub(super) fn wyrm_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], crystals: &[(u32, Vec3)], acts: &mut Vec<Act>) {
        let pod = gen::podium(self.srv.world.graine());
        let center = Vec3::new(0.5, pod[1] as f64, 0.5);
        m.ryu.clock += 1;
        let lost = (m.ryu.last - m.hp).max(0.0);
        m.ryu.last = m.hp;
        if m.hp <= 0.0 && m.ryu.phase != Phase::Dying {
            set(m, Phase::Dying);
            m.hp = 0.0;
        }
        if m.ryu.phase == Phase::Dying {
            return self.wyrm_dying(m);
        }
        // Le cristal le plus proche a 32 blocs le soigne d'un point tous les dix ticks.
        if m.ryu.clock % 10 == 0 {
            if !m.ryu.crystal.is_some_and(|id| crystals.iter().any(|c| c.0 == id)) {
                let within = |c: &&(u32, Vec3)| (c.1 - m.pos).abs().max_element() <= 32.0;
                m.ryu.crystal = crystals.iter().filter(within).min_by(|a, b| a.1.distance(m.pos).total_cmp(&b.1.distance(m.pos))).map(|c| c.0);
            }
            if m.ryu.crystal.is_some() && m.hp < mk::WYRM_HP {
                m.hp = (m.hp + 1.0).min(mk::WYRM_HP);
                m.ryu.last = m.hp;
            }
        }
        let alive = crystals.len() as i32;
        let prey_of = |id: u32| players.iter().find(|p| p.0 == id && !p.3).map(|p| p.1);
        let nearest = |r: f64, from: Vec3| players.iter().filter(|p| !p.3 && p.1.distance(from) <= r).min_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from))).map(|p| (p.0, p.1));
        let forward = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
        let head = m.pos + forward * 3.5 + Vec3::Y;
        m.ryu.t += 1;
        // Pose, il compte ce qu'il encaisse : au-dela du quart de sa vie, il s'envole.
        if sitting(m) {
            m.ryu.sat += lost;
            if m.ryu.sat > SIT_LIMIT {
                m.ryu.sat = 0.0;
                set(m, Phase::Takeoff);
            }
        }
        let ground = pod[1] as f64 - 1.0;
        let (goal, speed) = match m.ryu.phase {
            Phase::Holding => {
                if node(m.ryu.node, ground).distance(m.pos) < 10.0 {
                    m.ryu.node = (m.ryu.node + if m.ryu.back { 11 } else { 1 }) % 12;
                    m.ryu.hops += 1;
                    if m.ryu.hops >= 3 {
                        m.ryu.hops = 0;
                        if self.rng.range(0, alive + 3) == 0 {
                            set(m, Phase::Approach);
                        } else if let Some((id, p)) = nearest(150.0, center) {
                            let d = (p.distance_squared(m.pos) / 512.0) as i32;
                            if self.rng.range(0, d.abs() + 2) == 0 || self.rng.range(0, alive + 2) == 0 {
                                set(m, Phase::Strafe);
                                m.ryu.prey = Some(id);
                            }
                        }
                    }
                }
                (node(m.ryu.node, ground), 16.0)
            }
            Phase::Strafe => match m.ryu.prey.and_then(prey_of) {
                Some(p) if m.ryu.t <= 400 && p.distance(m.pos) <= 150.0 => {
                    let aim = p + Vec3::Y;
                    let to = aim - head;
                    let facing = forward.dot(Vec3::new(to.x, 0.0, to.z).normalize_or_zero()) > 10f64.to_radians().cos();
                    if to.length() <= 64.0 && facing && shared::path::sees(&self.srv.world, head, aim) {
                        m.ryu.seen += 1;
                    } else if m.ryu.seen > 0 {
                        m.ryu.seen -= 1;
                    }
                    if m.ryu.seen >= 5 {
                        acts.push(Act::Shoot(head, to.normalize_or_zero() * 2.0, RYU_FIREBALL, m.id));
                        acts.push(Act::Send(ServerMsg::Sound { pos: cell(head), kind: shared::proto::sound::RYU, pitch: 0 }));
                        set(m, Phase::Holding);
                    }
                    (aim + Vec3::Y * (to.length() * 0.15).min(10.0), 16.0)
                }
                _ => {
                    set(m, Phase::Holding);
                    (node(m.ryu.node, ground), 16.0)
                }
            },
            Phase::Approach => {
                let above = center + Vec3::Y * 20.0;
                if above.distance(m.pos) < 10.0 {
                    set(m, Phase::Landing);
                }
                (above, 16.0)
            }
            Phase::Landing => {
                let perch = center + Vec3::Y * 4.0;
                if perch.distance(m.pos) < 1.5 {
                    set(m, Phase::Scanning);
                    m.pos = perch;
                    m.vel = Vec3::ZERO;
                    m.ryu.flames = 0;
                    m.ryu.sat = 0.0;
                }
                (perch, 8.0)
            }
            Phase::Scanning => {
                let near = nearest(20.0, m.pos).filter(|(_, p)| shared::path::sees(&self.srv.world, head, *p + Vec3::Y));
                if let Some((_, p)) = near {
                    m.yaw = (p.x - m.pos.x).atan2(p.z - m.pos.z);
                    if m.ryu.t >= 25 {
                        set(m, Phase::Roaring);
                        acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::RYU, pitch: 1 }));
                    }
                } else if m.ryu.t >= 100 {
                    set(m, Phase::Takeoff);
                    if let Some((id, p)) = nearest(150.0, center) {
                        set(m, Phase::Charging);
                        m.ryu.prey = Some(id);
                        m.ryu.aim = p + Vec3::Y;
                    }
                }
                (m.pos, 0.0)
            }
            Phase::Roaring => {
                if m.ryu.t >= 40 {
                    set(m, Phase::Flaming);
                }
                (m.pos, 0.0)
            }
            Phase::Flaming => {
                // Dix ticks pour prendre son souffle, puis une nappe de brume de 5 blocs sur le sol devant lui.
                if m.ryu.t == 10 {
                    let spot = head + forward * 1.5;
                    let floor = (0..12).map(|k| spot - Vec3::Y * k as f64).find(|p| self.srv.world.get(cell(*p - Vec3::Y)).is_some_and(|(b, s)| blocks::solid(b, s))).unwrap_or(spot);
                    acts.push(Act::Breath(floor, 5.0, 0.0, 200));
                    acts.push(Act::Send(ServerMsg::Sound { pos: cell(floor), kind: shared::proto::sound::RYU, pitch: 2 }));
                }
                if m.ryu.t >= 200 {
                    m.ryu.flames += 1;
                    set(m, if m.ryu.flames >= 4 { Phase::Takeoff } else { Phase::Scanning });
                }
                (m.pos, 0.0)
            }
            Phase::Takeoff => {
                let up = center + Vec3::Y * 24.0 + forward * 12.0;
                if m.pos.y > center.y + 18.0 {
                    set(m, Phase::Holding);
                    m.ryu.node = (0..12).min_by(|a, b| node(*a, ground).distance(m.pos).total_cmp(&node(*b, ground).distance(m.pos))).unwrap_or(0);
                }
                (up, 12.0)
            }
            Phase::Charging => {
                if m.ryu.aim.distance(m.pos) < 10.0 || m.ryu.t > 200 {
                    set(m, Phase::Holding);
                }
                (m.ryu.aim, 22.0)
            }
            Phase::Dying => (m.pos, 0.0),
        };
        if sitting(m) {
            m.vel = Vec3::ZERO;
            m.pos = center + Vec3::Y * 4.0;
            return;
        }
        let dir = (goal - m.pos).normalize_or_zero();
        m.vel += (dir * speed - m.vel) * (2.5 * DT).min(1.0);
        m.pos += m.vel * DT;
        if m.vel.length_squared() > 0.01 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        }
        // En vol : sa tete mord, ses ailes repoussent, une fois par demi-seconde.
        m.ryu.bite -= 1;
        if m.ryu.bite <= 0 {
            for p in players.iter().filter(|p| !p.3) {
                let body = Vec3::new(p.1.x - m.pos.x, 0.0, p.1.z - m.pos.z);
                if (p.1 + Vec3::Y).distance(head) < 3.0 {
                    m.ryu.bite = 10;
                    acts.push(Act::Hurt(p.0, 10.0, forward * 10.0 + Vec3::Y * 4.0, m.id));
                } else if body.length() < 4.5 && (p.1.y - m.pos.y).abs() < 3.0 {
                    m.ryu.bite = 10;
                    acts.push(Act::Hurt(p.0, 5.0, body.normalize_or_zero() * 20.0 + Vec3::Y * 4.0, m.id));
                }
            }
        }
        // Il brise ce qu'il traverse.
        if self.srv.dim == shared::terre::TAKAMA && self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            let c = cell(m.pos);
            for y in 0..=2 {
                for z in -2..=2 {
                    for x in -2..=2 {
                        let p = [c[0] + x, c[1] + y, c[2] + z];
                        if self.srv.world.get(p).is_some_and(|(b, _)| !immune(b)) {
                            self.poser(p, AIR, 0);
                        }
                    }
                }
            }
        }
    }

    /// Sa mort : il s'eleve de 0,1 bloc par tick et seme son experience (8 % tous les cinq ticks passe 150, et 20 %
    /// a la fin).
    fn wyrm_dying(&mut self, m: &mut Mob) {
        m.ryu.t += 1;
        m.vel = Vec3::ZERO;
        m.pos.y += 0.1;
        let total = if self.srv.world.boss_dead { 500.0 } else { 12_000.0 };
        if self.srv.game.on(shared::gamerules::MOB_DROPS) {
            if m.ryu.t > 150 && m.ryu.t % 5 == 0 {
                self.spawn_xp(m.pos, (total * 0.08) as u32);
            }
            if m.ryu.t == DEATH_TICKS {
                self.spawn_xp(m.pos, (total * 0.2) as u32);
            }
        }
    }

    /// Un tick de cristal : il ne bouge pas ; a Takamagahara, un feu brule sous lui.
    pub(super) fn crystal_tick(&mut self, m: &mut Mob) {
        if m.hp <= 0.0 {
            m.dead = true;
            return;
        }
        m.vel = Vec3::ZERO;
        let c = cell(m.pos);
        if self.srv.dim == shared::terre::TAKAMA && self.srv.world.get(c).is_some_and(|(b, _)| b == AIR) && self.srv.world.get([c[0], c[1] - 1, c[2]]).is_some_and(|(b, _)| b == BEDROCK) {
            self.poser(c, FIRE, 0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn player(srv: &mut Server, pos: [f64; 3]) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = crate::Client::new(tx, pos);
        c.ready = true;
        c.name = "Test".into();
        srv.clients.insert(1, c);
        rx
    }

    fn arena(srv: &mut Server) -> [i32; 3] {
        srv.enter(2);
        let pod = gen::podium(srv.world.graine());
        for cz in -7..=6 {
            for cx in -7..=6 {
                srv.world.ensure((cx, cz));
            }
        }
        srv.settle_guards();
        pod
    }

    /// D13b : les cristaux naissent sur les aiguilles, soignent le Ryujin, eclatent ; il tourne, se pose, souffle,
    /// meurt en s'elevant, et l'autel s'ouvre avec une porte celeste.
    #[test]
    fn the_ryujin_fight() {
        let mut srv = Server::new(12345, None);
        let pod = arena(&mut srv);
        let crystals: Vec<(u32, Vec3)> = srv.mobs.iter().filter(|m| m.kind == mk::REISEKI).map(|m| (m.id, m.pos)).collect();
        assert_eq!(crystals.len(), 10);
        for (_, p) in &crystals {
            assert_eq!(srv.world.get([p.x.floor() as i32, p.y as i32 - 1, p.z.floor() as i32]).map(|x| x.0), Some(BEDROCK));
        }
        let _rx = player(&mut srv, [0.5, pod[1] as f64 + 1.0, 8.5]);
        srv.clients.get_mut(&1).unwrap().dim = 2;
        srv.spawn_cycle();
        let wyrm = srv.mobs.iter().find(|m| m.kind == mk::WYRM).map(|m| m.id).expect("le Ryujin");
        // Il vole et se soigne au cristal le plus proche.
        let near = crystals[0];
        {
            let w = srv.mobs.iter_mut().find(|m| m.id == wyrm).unwrap();
            w.pos = near.1 + Vec3::new(5.0, 6.0, 0.0);
            w.hp = 100.0;
            w.ryu.last = 100.0;
        }
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let w = srv.mobs.iter().find(|m| m.id == wyrm).unwrap();
        assert!(w.hp > 100.0 && w.ryu.crystal.is_some(), "{} {:?}", w.hp, w.ryu.crystal);
        // Son cristal brise : il perd 10 points.
        let healer = w.ryu.crystal.unwrap();
        let hp = w.hp;
        srv.crystal_struck(healer, Some(1), false);
        let w = srv.mobs.iter().find(|m| m.id == wyrm).unwrap();
        assert!(w.hp <= hp - 10.0 + 0.01, "{} {}", w.hp, hp);
        assert_eq!(w.ryu.phase, Phase::Strafe);
        // Une fleche dans un autre cristal le fait eclater.
        let other = crystals.iter().find(|c| c.0 != healer).unwrap();
        srv.spawn_shot(other.1 + Vec3::new(0.0, 1.0, -3.0), Vec3::new(0.0, 0.0, 30.0), 0, 2.0, Some(1), None);
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert!(!srv.mobs.iter().any(|m| m.id == other.0 && m.hp > 0.0));
        // Il se pose sur l'autel, guette, rugit, souffle sa brume.
        {
            let w = srv.mobs.iter_mut().find(|m| m.id == wyrm).unwrap();
            set(w, Phase::Approach);
            w.pos = Vec3::new(0.5, pod[1] as f64 + 30.0, 0.5);
        }
        let mut breathed = false;
        for _ in 0..600 {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_clouds();
            breathed |= srv.world.clouds.iter().any(|c| c.breath);
        }
        assert!(breathed);
        // Pose, il laisse rebondir les fleches.
        // Mort : il s'eleve, seme son experience, puis l'autel s'ouvre.
        srv.mobs.iter_mut().find(|m| m.id == wyrm).unwrap().hp = 0.0;
        let y0 = srv.mobs.iter().find(|m| m.id == wyrm).unwrap().pos.y;
        for _ in 0..(DEATH_TICKS + 2) {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::WYRM));
        let _ = y0;
        assert!(srv.world.boss_dead);
        assert_eq!(srv.world.get([1, pod[1], 1]), Some((ZENITH_PORTAL, arena::OPENED)));
        assert!(shared::items::break_time_at(ZENITH_PORTAL, arena::OPENED, None, 0).is_none());
        let g = arena::gateways(srv.world.graine())[0];
        assert_eq!(srv.world.get(g).map(|x| x.0), Some(GATEWAY));
        assert_eq!(srv.world.get([0, pod[1] + 4, 0]).map(|x| x.0), Some(RYU_TAMA), "la tama sur le pilier");
        let xp: u32 = srv.world.orbs.iter().map(|o| o.value * o.count.max(1)).sum();
        assert!(xp >= 11_000, "{xp}");

        // D13c : la tama frappee saute ailleurs, sur une case d'air.
        let tama = [0, pod[1] + 4, 0];
        srv.clients.get_mut(&1).unwrap().pos = [0.5, pod[1] as f64 + 1.0, 3.5];
        srv.on_msg(1, ClientMsg::Dig { pos: tama });
        assert_eq!(srv.world.get(tama).map(|x| x.0), Some(AIR));
        let hops = (-16..=16)
            .flat_map(|x| (-8..=8).flat_map(move |y| (-16..=16).map(move |z| [x, pod[1] + 4 + y, z])))
            .filter(|p| srv.world.get(*p).is_some_and(|(b, _)| b == RYU_TAMA))
            .count();
        assert_eq!(hops, 1);

        // D13c : quatre cristaux au bord de l'autel rappellent le Ryujin : l'autel s'eteint, les dix aiguilles se
        // relevent avec des cristaux que rien ne brise, puis les quatre eclatent et il renait.
        srv.world.orbs.clear();
        let _ = srv.mobs.iter_mut().filter(|m| m.kind == mk::REISEKI).map(|m| m.hp = 0.0).count();
        srv.tick_mobs();
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::REISEKI, 4));
        srv.clients.get_mut(&1).unwrap().sel = 0;
        for (i, (x, z)) in [(3, 0), (-3, 0), (0, 3), (0, -3)].into_iter().enumerate() {
            assert_eq!(srv.world.get([x, pod[1], z]).map(|b| b.0), Some(BEDROCK));
            assert!(srv.place_crystal(1, [x, pod[1], z]));
            assert_eq!(srv.world.recall.is_some(), i == 3, "le rappel part au quatrieme cristal");
        }
        assert_eq!(srv.world.get([1, pod[1], 1]).map(|x| x.0), Some(AIR), "l'autel s'eteint");
        let four = srv.world.recall.as_ref().unwrap().crystals.clone();
        for _ in 0..(101 + 101 + 401 + 101 + 3) {
            srv.tick += 1;
            srv.tick_mobs();
            if srv.world.recall.as_ref().is_some_and(|r| r.stage == 2 && r.t == 100) {
                // Pendant le rappel, les cristaux des aiguilles ne se brisent pas.
                let c = srv.mobs.iter().find(|m| m.kind == mk::REISEKI && m.hp > 0.0 && !four.contains(&m.id)).map(|m| m.id).expect("un cristal releve");
                srv.crystal_struck(c, Some(1), false);
                assert!(srv.mobs.iter().any(|m| m.id == c && m.hp > 0.0));
            }
        }
        assert!(srv.world.recall.is_none() && srv.world.recalled);
        assert!(srv.mobs.iter().any(|m| m.kind == mk::WYRM && m.hp > 0.0), "il renait");
        assert!(!srv.mobs.iter().any(|m| four.contains(&m.id) && m.hp > 0.0), "les quatre ont eclate");
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::REISEKI && m.hp > 0.0 && !m.ryu.shield).count(), 10);
        // Vaincu de nouveau : 500 points, plus de tama, une autre porte.
        srv.mobs.iter_mut().find(|m| m.kind == mk::WYRM).unwrap().hp = 0.0;
        for _ in 0..(DEATH_TICKS + 2) {
            srv.tick += 1;
            srv.tick_mobs();
        }
        let xp: u32 = srv.world.orbs.iter().map(|o| o.value * o.count.max(1)).sum();
        assert!((400..=600).contains(&xp), "{xp}");
        assert!(!srv.world.recalled);
        let g = arena::gateways(srv.world.graine())[1];
        assert_eq!(srv.world.get(g).map(|x| x.0), Some(GATEWAY));
    }

    /// D13c : briser l'un des quatre cristaux du rappel l'interrompt, et l'autel se rallume.
    #[test]
    fn a_broken_crystal_stops_the_recall() {
        let mut srv = Server::new(12345, None);
        let pod = arena(&mut srv);
        let _rx = player(&mut srv, [0.5, pod[1] as f64 + 1.0, 8.5]);
        srv.clients.get_mut(&1).unwrap().dim = 2;
        srv.world.boss_dead = true;
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::REISEKI, 4));
        for (x, z) in [(3, 0), (-3, 0), (0, 3), (0, -3)] {
            assert!(srv.place_crystal(1, [x, pod[1], z]));
        }
        let first = srv.world.recall.as_ref().unwrap().crystals[0];
        for _ in 0..150 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        srv.crystal_struck(first, Some(1), false);
        assert!(srv.world.recall.is_none());
        assert_eq!(srv.world.get([1, pod[1], 1]).map(|x| x.0), Some(ZENITH_PORTAL));
        assert!(!srv.mobs.iter().any(|m| m.kind == mk::WYRM));
    }

    /// D13b : un cristal se pose sur l'obsidienne, deux blocs d'air au-dessus ; une explosion le souffle sans qu'il
    /// eclate a son tour.
    #[test]
    fn crystals_are_placed_and_blown() {
        let mut srv = Server::new(7, None);
        let y = crate::mobs::sanzoku::tests::ground(&mut srv) as i32;
        let _rx = player(&mut srv, [0.5, y as f64, 0.5]);
        srv.world.set([3, y - 1, 0], OBSIDIAN, 0);
        srv.world.set([3, y, 0], AIR, 0);
        srv.world.set([3, y + 1, 0], AIR, 0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::REISEKI, 2));
        assert!(srv.place_crystal(1, [3, y - 1, 0]));
        assert!(!srv.place_crystal(1, [3, y - 1, 0]), "deja occupe");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(1));
        let c = srv.mobs.iter().find(|m| m.kind == mk::REISEKI).map(|m| m.id).unwrap();
        srv.blast = 0;
        srv.explode(Vec3::new(3.5, y as f64, 2.5), 2.0);
        assert!(!srv.mobs.iter().any(|m| m.id == c && m.hp > 0.0));
    }
}

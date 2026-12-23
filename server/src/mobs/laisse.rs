//! La tsuna, la laisse de Minecraft (Leashable, LeadItem, LeashFenceKnotEntity), et la caravane des kamoshika
//! (LlamaFollowCaravanGoal).
//!
//! Une tsuna attache une creature (ou une barque) a un joueur, a une autre creature, a une barque, ou au noeud
//! qu'elle fait sur une palissade. Quand le point d'attache de la creature (le devant de son corps, a mi-hauteur)
//! est a plus de 6 blocs de celui de qui la tient (le milieu de son corps), elle tire comme un ressort amorti : un
//! bloc par bloc de trop, trois dixiemes seulement si la creature va deja dans ce sens, 0,8 a l'horizontale et 0,2
//! a la verticale, plus 0,11 de la vitesse de l'un par rapport a l'autre ; elle la fait aussi tourner (dix fois le
//! couple, en degres, amorti comme la glisse du sol). En deca, la creature marche vers ce qui la tient jusqu'a
//! 2 blocs (la kamoshika a deux fois sa vitesse). Au-dela de 12 blocs entre les deux corps, la tsuna casse et tombe.
//!
//! Les kamoshika en liberte suivent a la queue leu leu celle qu'on mene : une chaine de huit au plus, chacune a
//! 2 blocs de celle de devant, a 2,1 fois sa vitesse, et plus vite (x 1,2, jusqu'a passer 3) quand elle se trouve
//! distancee de plus de 26 blocs ; elle lache la caravane si elle reste a la traine 40 ticks de plus.

use super::*;
use crate::bateau::Seat;
use crate::world::LeashSave;
use shared::proto::Tether;

/// La tsuna casse au-dela de 12 blocs (leashSnapDistance) et tire au-dela de 6 (leashElasticDistance).
pub(crate) const SNAP: f64 = 12.0;
pub(crate) const SLACK: f64 = 6.0;
/// Le noeud (LeashFenceKnotEntity) : pose a 0,375 du bas de la palissade, 0,375 de large et 0,5 de haut.
pub(crate) const KNOT_Y: f64 = 0.375;
const KNOT_W: f64 = 0.375;
const KNOT_H: f64 = 0.5;
/// On cherche les creatures a attacher dans un cube de 32 blocs de cote (Leashable.leashableInArea).
const AREA: f64 = 16.0;
/// La creature suit ce qui la tient jusqu'a 2 blocs (PathfinderMob.closeRangeLeashBehaviour).
const NEAR: f64 = 2.0;
/// Une laisse lue dans la sauvegarde attend ce qui la tenait 100 ticks, puis tombe.
const RELINK: u32 = 100;
/// La caravane : 2,1 fois la vitesse, huit kamoshika au plus derriere celle qu'on mene, 26 blocs de retard.
const TRAIL_PACE: f64 = 2.1;
const CARAVAN_LIMIT: u32 = 8;
const LAG2: f64 = 676.0;

/// La laisse d'une creature et sa place dans une caravane.
#[derive(Clone, Debug, Default)]
pub(crate) struct Leash {
    /// Qui la tient.
    pub to: Option<Tether>,
    /// C'est un lasso (voir `gestes`) : pas de tsuna, une corde plus longue, et seul un joueur le tient.
    pub lasso: bool,
    /// Elle tire ce chariot, a cette place (voir `attelage`).
    pub attele: Option<(u32, u8)>,
    /// L'elan de rotation que lui donne la laisse (degres par tick).
    pub spin: f64,
    /// Ou elle va, et a combien de fois sa vitesse, quand la laisse est lache (ce tick).
    pub toward: Option<(Vec3, f64)>,
    /// La laisse lue dans la sauvegarde, pas encore renouee, et depuis combien de ticks.
    pub saved: Option<LeashSave>,
    pub waited: u32,
    /// Ce que les joueurs en savent.
    pub shown: Option<Tether>,
    /// La caravane : celle qu'elle suit, celle qui la suit, si elle suit (le but en cours), son allure, son delai.
    pub head: Option<u32>,
    pub tail: Option<u32>,
    pub trailing: bool,
    pub pace: f64,
    pub lag: u32,
    /// Ou elle va dans la caravane, et a quelle allure (ce tick).
    pub trail: Option<(Vec3, f64)>,
}
crate::coutures::suit!(Leash: toward, trail);

/// Le corps de ce qui tient une laisse : ses pieds, sa vitesse (blocs par seconde), sa largeur et sa hauteur.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Body {
    pub pos: Vec3,
    pub vel: Vec3,
    pub w: f64,
    pub h: f64,
}

impl Body {
    fn center(&self) -> Vec3 {
        self.pos + Vec3::Y * (self.h * 0.5)
    }
}

/// Ce qui tient une laisse : la, ailleurs (un joueur dans une autre dimension : rien ne se passe), ou plus la.
enum Hold {
    Here(Body),
    Away,
    Gone,
}

/// Peut-on passer une laisse a cette creature (Mob.canBeLeashed) ? Pas aux monstres ni aux villageois ; pas a l'okami
/// en colere ; au kusare-uma monte par un oni, seulement s'il est apprivoise. Aux barques, oui ; aux chariots, non.
pub(crate) fn leashable(m: &Mob) -> bool {
    if m.hp <= 0.0 || m.dead {
        return false;
    }
    match m.kind {
        k if mk::is_boat(k) => true,
        k if mk::vehicle(k) => false,
        mk::VILLAGER | mk::GYOSHONIN => false,
        mk::OKAMI => m.pet.anger <= 0,
        mk::KUSARE_UMA => montures::tamed(m) || !matches!(m.ride.seats.first(), Some(Seat::Mob(_))),
        k => !mk::hostile(k),
    }
}

/// Le corps d'une creature, pour la laisse.
fn body(m: &Mob) -> Body {
    let (hw, h) = m.dims();
    Body { pos: m.pos, vel: m.vel, w: hw * 2.0, h }
}

/// G23 : la longueur lache et la longueur de rupture de la laisse d'une creature (leashElasticDistance,
/// leashSnapDistance) : 6 et 12 blocs, 10 et 16 pour l'ittan-momen.
pub(crate) fn reach(kind: shared::mobs::Espece) -> (f64, f64) {
    if kind == mk::ITTAN_MOMEN { (10.0, 16.0) } else { (SLACK, SNAP) }
}

/// G23 : ce qui s'attache par ses quatre coins a un ittan-momen (supportQuadLeash) : la barque, les equides (pas la
/// kamoshika), le baku.
pub(crate) fn quad(kind: shared::mobs::Espece) -> bool {
    mk::is_boat(kind) || (mk::equine(kind) && kind != mk::KAMOSHIKA) || kind == mk::BAKU
}

/// Un point d'attache, en fractions de la boite (x a gauche, z devant), dans le monde.
fn attach(b: &Body, yaw: f64, p: Vec3) -> Vec3 {
    let left = Vec3::new(yaw.cos(), 0.0, -yaw.sin());
    let ahead = Vec3::new(yaw.sin(), 0.0, yaw.cos());
    left * (p.x * b.w) + Vec3::Y * (p.y * b.h) + ahead * (p.z * b.w)
}

/// Un ressort amorti entre un point d'attache et son pivot (computeDampenedSpringInteraction).
fn wrench(m: &Body, lever: Vec3, pivot: Vec3, slack: f64) -> Option<(Vec3, f64)> {
    let at = m.pos + lever;
    let d = at.distance(pivot);
    if d < slack {
        return None;
    }
    let mut force = (pivot - at).normalize_or_zero() * (d - slack);
    let torque = lever.z * force.x - lever.x * force.z;
    if m.vel.dot(force) >= 0.0 {
        force *= 0.3;
    }
    Some((force, torque))
}

/// La traction de la laisse (computeElasticInteraction, computeDampenedSpringInteraction) : la force (en blocs par
/// tick) et le couple, ou rien quand le point d'attache est a moins de 6 blocs de celui de qui tient la laisse.
pub(crate) fn spring(m: &Body, yaw: f64, holder: &Body) -> Option<(Vec3, f64)> {
    wrench(m, attach(m, yaw, Vec3::new(0.0, 0.5, 0.5)), holder.center(), SLACK)
}

/// G23 : la traction a quatre cordes, coin a coin (SHARED_QUAD_ATTACHMENT_POINTS), la somme reduite au quart.
pub(crate) fn spring_quad(m: &Body, yaw: f64, holder: &Body, holder_yaw: f64, slack: f64) -> Option<(Vec3, f64)> {
    let corners = [Vec3::new(-0.5, 0.5, 0.5), Vec3::new(-0.5, 0.5, -0.5), Vec3::new(0.5, 0.5, -0.5), Vec3::new(0.5, 0.5, 0.5)];
    let all: Vec<(Vec3, f64)> = corners.iter().filter_map(|&c| wrench(m, attach(m, yaw, c), holder.pos + attach(holder, holder_yaw, c), slack)).collect();
    if all.is_empty() {
        return None;
    }
    let (f, t) = all.iter().fold((Vec3::ZERO, 0.0), |(f, t), w| (f + w.0, t + w.1));
    Some((f * 0.25, t * 0.25))
}

/// Deux boites (leurs centres) dans le cube de 32 blocs de cote ?
fn in_area(a: Vec3, b: Vec3) -> bool {
    (a.x - b.x).abs() <= AREA && (a.y - b.y).abs() <= AREA && (a.z - b.z).abs() <= AREA
}

impl Server {
    /// Le corps de ce qui tient une laisse, s'il est encore la (canInteractWithLevel : vivant, pas spectateur ; le
    /// noeud, tant que sa palissade tient).
    fn hold(&self, t: Tether) -> Hold {
        match t {
            Tether::Player(p) => match self.clients.get(&p) {
                Some(c) if c.ready && !c.dead && c.mode != shared::rules::SPECTATOR => {
                    if c.dim != self.dim {
                        Hold::Away
                    } else {
                        Hold::Here(Body { pos: Vec3::from(c.pos), vel: c.known, w: 0.6, h: if c.sneaking { 1.5 } else { 1.8 } })
                    }
                }
                _ => Hold::Gone,
            },
            Tether::Mob(id) => match self.mobs.iter().find(|m| m.id == id && m.hp > 0.0 && !m.dead) {
                Some(m) => Hold::Here(body(m)),
                None => Hold::Gone,
            },
            Tether::Knot(p) => {
                if self.world.get(p).is_some_and(|(b, _)| blocks::shape(b) == blocks::Shape::Fence) {
                    Hold::Here(Body { pos: Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + KNOT_Y, p[2] as f64 + 0.5), vel: Vec3::ZERO, w: KNOT_W, h: KNOT_H })
                } else {
                    Hold::Gone
                }
            }
        }
    }

    /// Le centre de ce qui tient une laisse, s'il est la.
    fn hold_center(&self, t: Tether) -> Option<Vec3> {
        match self.hold(t) {
            Hold::Here(b) => Some(b.center()),
            _ => None,
        }
    }

    /// La creature `i` peut-elle etre attachee a `t` (canHaveALeashAttachedTo) : pas a elle-meme, a 12 blocs au plus.
    fn can_tie(&self, i: usize, t: Tether) -> bool {
        let m = &self.mobs[i];
        if t == Tether::Mob(m.id) || !leashable(m) || (m.leash.lasso && !matches!(t, Tether::Player(_))) {
            return false;
        }
        self.hold_center(t).is_some_and(|c| c.distance(body(m).center()) <= reach(m.kind).1)
    }

    /// Attache la creature `i` a `t` (setLeashedTo) ; assise dans un vehicule, elle en descend.
    pub(crate) fn tie(&mut self, i: usize, t: Tether) {
        let m = &mut self.mobs[i];
        m.leash.lasso = false;
        m.leash.to = Some(t);
        m.leash.saved = None;
        m.seat = None;
    }

    /// Detache la creature `i` (dropLeash, removeLeash) ; la tsuna tombe a ses pieds si `drop`.
    pub(crate) fn untie(&mut self, i: usize, drop: bool) {
        let m = &mut self.mobs[i];
        if m.leash.to.take().is_none() {
            return;
        }
        m.leash.toward = None;
        let at = m.pos;
        if drop && !std::mem::take(&mut m.leash.lasso) {
            let (dx, dz) = (self.rng.d() - 0.5, self.rng.d() - 0.5);
            self.spawn_drop(at + Vec3::Y * 0.1, Vec3::new(dx, 2.0, dz), Stack::new(items::TSUNA, 1), 0.5);
        }
    }

    /// Les creatures que tient `t` (leashableLeashedTo, dans le cube de 32 blocs autour de `center`).
    fn leashed_to(&self, t: Tether, center: Vec3) -> Vec<usize> {
        (0..self.mobs.len()).filter(|&j| self.mobs[j].leash.to == Some(t) && in_area(body(&self.mobs[j]).center(), center)).collect()
    }

    pub(crate) fn leash_sound(&self, at: Vec3, what: u8) {
        self.sound([at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32], shared::proto::sound::LEASH, what);
    }

    /// Le clic droit sur une creature ou une barque (Entity.interact) : accroupi, on lui attache ses propres
    /// creatures ; aux ciseaux, on coupe toutes ses laisses ; si on la tient, on la detache ; une tsuna en main, on
    /// l'attache a soi (en retirant celle qui la tenait a autre chose qu'un joueur). Vrai si quelque chose s'est fait.
    pub(crate) fn leash_interact(&mut self, p: u32, target: u32) -> bool {
        let Some(c) = self.clients.get(&p) else { return false };
        if c.dead || c.mode == shared::rules::SPECTATOR {
            return false;
        }
        let (sneaking, held, creative, eye) = (c.sneaking, c.held(), c.mode == shared::rules::CREATIVE, c.eye());
        let Some(ti) = self.mobs.iter().position(|m| m.id == target && m.hp > 0.0 && !m.dead) else { return false };
        if eye.distance(self.mobs[ti].pos) > 6.0 {
            return false;
        }
        let center = body(&self.mobs[ti]).center();
        // Le chariot : on y attelle les betes que l'on mene ; accroupi et les mains vides, on les detelle.
        if self.mobs[ti].kind == mk::CHARIOT && self.atteler(p, target) || sneaking && held.is_none() && self.deteler(p, target) {
            self.leash_sound(center, 0);
            return true;
        }
        // Accroupi : les creatures qu'on tient passent a celle-ci (qui ne doit pas etre un petit).
        if sneaking && leashable(&self.mobs[ti]) && self.mobs[ti].age >= 0.0 {
            let mut any = false;
            for j in self.leashed_to(Tether::Player(p), center) {
                if j != ti && self.can_tie(j, Tether::Mob(target)) {
                    self.tie(j, Tether::Mob(target));
                    any = true;
                }
            }
            if any {
                self.leash_sound(center, 0);
                return true;
            }
        }
        // Les ciseaux coupent sa laisse et celles qu'elle tient (shearOffAllLeashConnections).
        if held == Some(items::SHEARS) {
            let mut cut = self.leashed_to(Tether::Mob(target), center);
            if self.mobs[ti].leash.to.is_some() {
                cut.push(ti);
            }
            if !cut.is_empty() {
                for j in cut {
                    self.untie(j, true);
                }
                self.wear_held(p);
                self.leash_sound(center, 3);
                return true;
            }
        }
        // On la tenait : on la lache (en creatif, la tsuna ne tombe pas).
        if self.mobs[ti].leash.to == Some(Tether::Player(p)) {
            self.untie(ti, !creative);
            self.leash_sound(center, 1);
            return true;
        }
        // Une tsuna en main : on l'attache a soi.
        if held == Some(items::TSUNA) && !matches!(self.mobs[ti].leash.to, Some(Tether::Player(_))) && self.can_tie(ti, Tether::Player(p)) {
            if self.mobs[ti].leash.to.is_some() {
                self.untie(ti, true);
            }
            self.tie(ti, Tether::Player(p));
            if let Some(c) = self.clients.get_mut(&p) {
                c.inv[c.sel] = c.inv[c.sel].and_then(|st| (st.n > 1).then_some(Stack { n: st.n - 1, ..st }));
                c.inv_dirty = true;
            }
            self.leash_sound(center, 0);
            // L'emaki : un gama de chaque robe en laisse (leash_all_frog_variants).
            if self.mobs[ti].kind == mk::GAMA {
                let v = self.mobs[ti].pet.variant.min(2) as usize;
                self.emaki_set(p, shared::emaki::set::GAMA, v);
            }
            return true;
        }
        false
    }

    /// Le clic droit sur une palissade (FenceBlock.useWithoutItem, LeadItem.useOn, LeashFenceKnotEntity.interact) :
    /// les creatures qu'on tient y sont nouees ; sinon, s'il y a deja un noeud et qu'on ne s'accroupit pas, on reprend
    /// celles qui y sont nouees ; aux ciseaux, on les detache toutes. Vrai si quelque chose s'est fait.
    pub(crate) fn fence_leash(&mut self, p: u32, pos: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&p) else { return false };
        if c.dead || c.mode == shared::rules::SPECTATOR {
            return false;
        }
        let (sneaking, held) = (c.sneaking, c.held());
        let knot = Tether::Knot(pos);
        let center = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
        let tied: Vec<usize> = (0..self.mobs.len()).filter(|&j| self.mobs[j].leash.to == Some(knot)).collect();
        // Le noeud et les ciseaux : toutes les laisses tombent.
        if held == Some(items::SHEARS) && !tied.is_empty() {
            for j in tied {
                self.untie(j, true);
            }
            self.wear_held(p);
            self.leash_sound(center, 3);
            return true;
        }
        // Accroupi, seule la tsuna en main noue ses creatures (LeadItem.useOn) ; debout, toute main.
        if !sneaking || held == Some(items::TSUNA) {
            let mut any = false;
            for j in self.leashed_to(Tether::Player(p), center) {
                if self.can_tie(j, knot) {
                    self.tie(j, knot);
                    any = true;
                }
            }
            if any {
                self.leash_sound(center, 0);
                return true;
            }
        }
        // Le noeud : on reprend ce qui y est noue.
        if !sneaking && !tied.is_empty() {
            let mut any = false;
            for j in tied {
                if self.can_tie(j, Tether::Player(p)) {
                    self.tie(j, Tether::Player(p));
                    any = true;
                }
            }
            if any {
                self.leash_sound(center, 0);
                return true;
            }
        }
        false
    }

    /// Un tick des laisses (Leashable.tickLeash) et des caravanes, avant les creatures.
    pub(crate) fn tick_leashes(&mut self) {
        let drops = self.game.on(shared::gamerules::ENTITY_DROPS);
        for i in 0..self.mobs.len() {
            self.relink(i);
            self.mobs[i].leash.toward = None;
            let Some(t) = self.mobs[i].leash.to else { continue };
            let m = &self.mobs[i];
            // Une creature qui monte dans un vehicule lache sa laisse (Mob.startRiding).
            if m.seat.is_some() || m.hp <= 0.0 || m.dead {
                self.untie(i, true);
                continue;
            }
            // Attelee, elle est tenue par le timon.
            if m.leash.attele.is_some() && matches!(t, Tether::Mob(v) if self.mobs.iter().any(|o| o.id == v && o.hp > 0.0)) {
                continue;
            }
            let b = match self.hold(t) {
                Hold::Here(b) => b,
                Hold::Away => continue,
                Hold::Gone => {
                    self.untie(i, drops);
                    continue;
                }
            };
            let me = body(&self.mobs[i]);
            let d = me.center().distance(b.center());
            let (slack, snap) = if self.mobs[i].leash.lasso { gestes::LASSO_CORDE } else { reach(self.mobs[i].kind) };
            if d > snap {
                self.leash_sound(b.center(), 2);
                self.untie(i, true);
                continue;
            }
            // G23 : tenue par un ittan-momen, la barque (l'equide, le baku) l'est par ses quatre coins.
            let quad_yaw = match t {
                Tether::Mob(h) if quad(self.mobs[i].kind) => self.mobs.iter().find(|o| o.id == h && o.kind == mk::ITTAN_MOMEN).map(|o| o.yaw),
                _ => None,
            };
            let pulled = if d <= slack - b.w - me.w {
                None
            } else if let Some(hy) = quad_yaw {
                spring_quad(&me, self.mobs[i].yaw, &b, hy, slack)
            } else if slack != SLACK {
                wrench(&me, attach(&me, self.mobs[i].yaw, Vec3::new(0.0, 0.5, 0.5)), b.center(), slack)
            } else {
                spring(&me, self.mobs[i].yaw, &b)
            };
            let m = &mut self.mobs[i];
            if let Some((force, torque)) = pulled {
                m.leash.spin += 10.0 * torque;
                m.vel += Vec3::new(force.x * 0.8, force.y * 0.2, force.z * 0.8) * TPS as f64 + (b.vel - m.vel) * 0.11;
                // Tire, l'equide cesse de brouter (AbstractHorse.onElasticLeashPull).
                m.steed.eat = 0;
            } else if !mk::vehicle(m.kind) && m.panic <= 0.0 && m.kind != mk::ITTAN_MOMEN {
                // L'ittan-momen ne vient pas a qui le tient (shouldStayCloseToLeashHolder).
                let pace = if m.kind == mk::KAMOSHIKA { 2.0 } else { 1.0 };
                m.leash.toward = Some((b.pos, pace));
            }
            // L'elan de rotation : en degres par tick, amorti comme la glisse du sol (0,6 x 0,91, la glace 0,98 x
            // 0,91), 0,8 dans l'eau, 0,91 en l'air.
            m.yaw += m.leash.spin.to_radians();
            let below = self.world.get(cell(m.pos - Vec3::Y * 0.5)).map_or(AIR, |x| x.0);
            let inside = self.world.get(cell(m.pos + Vec3::Y * 0.1)).map_or(AIR, |x| x.0);
            let friction = if matches!(inside, WATER | LAVA) {
                0.8
            } else if m.on_ground || mk::vehicle(m.kind) {
                if below == blocks::ICE { 0.98 * 0.91 } else { 0.6 * 0.91 }
            } else {
                0.91
            };
            m.leash.spin *= friction;
        }
        if self.tick % 2 == 0 {
            self.tick_caravans();
        }
        for i in 0..self.mobs.len() {
            self.mobs[i].leash.trail = None;
            let m = &self.mobs[i];
            if !m.leash.trailing || matches!(m.leash.to, Some(Tether::Knot(_))) {
                continue;
            }
            let Some(head) = m.leash.head.and_then(|h| self.mobs.iter().find(|o| o.id == h)) else { continue };
            let to = head.pos;
            let m = &mut self.mobs[i];
            m.leash.trail = Some((to, m.leash.pace));
        }
        // Les joueurs voient les laisses changer.
        for i in 0..self.mobs.len() {
            let m = &mut self.mobs[i];
            if m.leash.to != m.leash.shown {
                m.leash.shown = m.leash.to;
                let msg = ServerMsg::Leash { id: m.id, to: m.leash.to };
                self.broadcast(msg, None);
            }
        }
    }

    /// Une laisse lue dans la sauvegarde se renoue a ce qui la tenait (le noeud, la creature, le joueur des qu'il
    /// est la) ; passe 100 ticks, elle tombe.
    fn relink(&mut self, i: usize) {
        let Some(saved) = self.mobs[i].leash.saved.clone() else { return };
        let to = match &saved {
            LeashSave::Knot(p) => Some(Tether::Knot(*p)),
            LeashSave::Mob(k) => self.world.restored.get(*k as usize).copied().filter(|id| self.mobs.iter().any(|o| o.id == *id)).map(Tether::Mob),
            LeashSave::Player(key) => self.clients.iter().find(|(_, c)| c.ready && compagnons::owner_key(&c.account) == *key).map(|(id, _)| Tether::Player(*id)),
        };
        if let Some(t) = to {
            self.mobs[i].leash.saved = None;
            self.mobs[i].leash.to = Some(t);
            return;
        }
        self.mobs[i].leash.waited += 1;
        if self.mobs[i].leash.waited > RELINK {
            self.mobs[i].leash.saved = None;
            let at = self.mobs[i].pos;
            self.spawn_drop(at + Vec3::Y * 0.1, Vec3::Y * 2.0, Stack::new(items::TSUNA, 1), 0.5);
        }
    }

    /// Ce que l'on enregistre de la laisse de la creature `m` ; `rank` donne le rang des creatures enregistrees.
    pub(crate) fn leash_save(&self, m: &Mob, rank: &HashMap<u32, u32>) -> Option<LeashSave> {
        if let Some(s) = &m.leash.saved {
            return Some(s.clone());
        }
        // Le lasso ne se garde pas : sa bete est libre au chargement.
        if m.leash.lasso {
            return None;
        }
        match m.leash.to? {
            Tether::Knot(p) => Some(LeashSave::Knot(p)),
            // Une creature qui n'est pas enregistree : la laisse tombera au chargement.
            Tether::Mob(id) => Some(LeashSave::Mob(rank.get(&id).copied().unwrap_or(u32::MAX))),
            Tether::Player(p) => self.clients.get(&p).map(|c| LeashSave::Player(compagnons::owner_key(&c.account))),
        }
    }

    /// Les caravanes (LlamaFollowCaravanGoal), un tick sur deux comme les buts de Minecraft.
    fn tick_caravans(&mut self) {
        let llama = |m: &Mob| m.kind == mk::KAMOSHIKA && m.hp > 0.0 && !m.dead;
        // Les queues disparues se liberent.
        for i in 0..self.mobs.len() {
            if let Some(t) = self.mobs[i].leash.tail {
                if !self.mobs.iter().any(|o| o.id == t && llama(o) && o.leash.head == Some(self.mobs[i].id)) {
                    self.mobs[i].leash.tail = None;
                }
            }
        }
        // n° 120 : une kamoshika ne se joint qu'a une tete de caravane ou a une kamoshika menee, sans personne
        // derriere : s'il n'y en a aucune, inutile que chacune parcoure toutes les creatures.
        let lead = |o: &Mob| o.kind == mk::KAMOSHIKA && o.hp > 0.0 && !o.dead && o.leash.tail.is_none() && (o.leash.head.is_some() || o.leash.to.is_some());
        let mut leads = self.mobs.iter().any(lead);
        for i in 0..self.mobs.len() {
            if !llama(&self.mobs[i]) {
                continue;
            }
            if self.mobs[i].leash.trailing && !self.keep_trailing(i) {
                self.leave_caravan(i);
                leads = self.mobs.iter().any(lead);
            }
            if !self.mobs[i].leash.trailing && leads {
                self.join_caravan(i);
                if self.mobs[i].leash.head.is_some() {
                    leads = self.mobs.iter().any(lead);
                }
            }
        }
    }

    /// La kamoshika `i` suit-elle toujours sa caravane (canContinueToUse) ?
    fn keep_trailing(&mut self, i: usize) -> bool {
        let Some(head) = self.mobs[i].leash.head.and_then(|h| self.mobs.iter().find(|o| o.id == h && o.hp > 0.0 && !o.dead)) else { return false };
        let head_pos = head.pos;
        if !self.first_is_leashed(self.mobs[i].id, 0) {
            return false;
        }
        let l = &mut self.mobs[i].leash;
        if l.pace == 0.0 {
            l.pace = TRAIL_PACE;
        }
        if self.mobs[i].pos.distance_squared(head_pos) > LAG2 {
            let l = &mut self.mobs[i].leash;
            if l.pace <= 3.0 {
                l.pace *= 1.2;
                l.lag = 20;
                return true;
            }
            if l.lag == 0 {
                return false;
            }
        }
        let l = &mut self.mobs[i].leash;
        l.lag = l.lag.saturating_sub(1);
        true
    }

    /// La tete de la caravane de `id`, en remontant au plus huit kamoshika, est-elle tenue en laisse ?
    fn first_is_leashed(&self, id: u32, mut counter: u32) -> bool {
        let mut cur = id;
        loop {
            if counter > CARAVAN_LIMIT {
                return false;
            }
            let Some(head) = self.mobs.iter().find(|m| m.id == cur).and_then(|m| m.leash.head) else { return false };
            let Some(h) = self.mobs.iter().find(|m| m.id == head) else { return false };
            if h.leash.to.is_some() {
                return true;
            }
            cur = head;
            counter += 1;
        }
    }

    /// La kamoshika `i` quitte sa caravane (stop, Llama.leaveCaravan).
    fn leave_caravan(&mut self, i: usize) {
        let me = self.mobs[i].id;
        if let Some(h) = self.mobs[i].leash.head.take() {
            if let Some(o) = self.mobs.iter_mut().find(|o| o.id == h && o.leash.tail == Some(me)) {
                o.leash.tail = None;
            }
        }
        let l = &mut self.mobs[i].leash;
        l.trailing = false;
        l.pace = TRAIL_PACE;
        l.trail = None;
    }

    /// Une kamoshika libre, hors caravane, cherche dans 9 blocs (4 en hauteur) une caravane dont la derniere n'a
    /// personne derriere elle, ou a defaut une kamoshika menee ; a plus de 2 blocs, si la tete est menee, elle se met
    /// derriere (canUse, Llama.joinCaravan).
    fn join_caravan(&mut self, i: usize) {
        let m = &self.mobs[i];
        if m.leash.to.is_some() || m.leash.head.is_some() {
            return;
        }
        let (me, pos) = (m.id, m.pos);
        let (hw, h) = mk::size(mk::KAMOSHIKA);
        let near: Vec<usize> = (0..self.mobs.len())
            .filter(|&j| {
                let o = &self.mobs[j];
                o.id != me
                    && o.kind == mk::KAMOSHIKA
                    && o.hp > 0.0
                    && !o.dead
                    && (o.pos.x - pos.x).abs() < 9.0 + 2.0 * hw
                    && (o.pos.z - pos.z).abs() < 9.0 + 2.0 * hw
                    && o.pos.y < pos.y + h + 4.0
                    && o.pos.y + h > pos.y - 4.0
            })
            .collect();
        let closest = |pick: &dyn Fn(&Mob) -> bool| near.iter().copied().filter(|&j| pick(&self.mobs[j])).min_by(|&a, &b| self.mobs[a].pos.distance_squared(pos).total_cmp(&self.mobs[b].pos.distance_squared(pos)));
        let Some(j) = closest(&|o: &Mob| o.leash.head.is_some() && o.leash.tail.is_none()).or_else(|| closest(&|o: &Mob| o.leash.to.is_some() && o.leash.tail.is_none())) else { return };
        if self.mobs[j].pos.distance_squared(pos) < 4.0 {
            return;
        }
        if self.mobs[j].leash.to.is_none() && !self.first_is_leashed(self.mobs[j].id, 1) {
            return;
        }
        let head = self.mobs[j].id;
        self.mobs[j].leash.tail = Some(me);
        let l = &mut self.mobs[i].leash;
        l.head = Some(head);
        l.trailing = true;
        if l.pace == 0.0 {
            l.pace = TRAIL_PACE;
        }
    }
}

/// Le pas d'une creature en laisse lache, ou dans sa caravane : vers ce qu'elle suit, jusqu'a 2 blocs.
pub(super) fn follow(world: &World, m: &mut Mob, to: Vec3, pace: f64, speed: f64, difficulty: u8, rng: &mut Rng, paths: &mut u32) -> (Vec3, Option<Vec3>) {
    let d = m.pos.distance(to);
    let dir = (to - m.pos).normalize_or_zero();
    let face = Vec3::new(dir.x, 0.0, dir.z).normalize_or_zero();
    if d <= NEAR {
        m.path.clear();
        return (Vec3::ZERO, None);
    }
    let goal = m.pos + dir * (d - NEAR);
    (steer(world, m, goal, speed * mk::pace(pace), difficulty, rng, paths), Some(face))
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::proto::ClientMsg;
    use std::sync::mpsc;

    /// Une prairie d'herbe a perte de vue, un joueur au milieu.
    fn meadow() -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        for dz in -3..=3 {
            for dx in -3..=3 {
                srv.world.ensure((dx, dz));
            }
        }
        for z in -40..40 {
            for x in -40..40 {
                srv.world.set([x, 299, z], GRASS, 0);
                for y in 300..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.spawning = false;
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [0.5, 300.0, 0.5]);
        c.ready = true;
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn spawn(srv: &mut Server, kind: shared::mobs::Espece, at: Vec3) -> u32 {
        let id = srv.next_drop;
        srv.spawn_mob(kind, at, 0.0, mk::max_hp(kind));
        id
    }

    fn hold(srv: &mut Server, item: shared::items::Id, n: u8) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.inv[c.sel] = Some(Stack { dur: items::max_dur(item), ..Stack::new(item, n) });
    }

    fn mob(srv: &Server, id: u32) -> &Mob {
        srv.mobs.iter().find(|m| m.id == id).expect("creature")
    }

    fn run(srv: &mut Server, ticks: usize) {
        for _ in 0..ticks {
            srv.tick += 1;
            srv.tick_leashes();
            srv.tick_mobs();
            srv.tick_seats();
        }
    }

    fn put(srv: &mut Server, at: [f64; 3]) {
        let c = srv.clients.get_mut(&1).unwrap();
        c.pos = at;
        c.known = Vec3::ZERO;
    }

    fn tsunas(srv: &Server) -> usize {
        srv.drops.iter().filter(|d| d.stack.id == items::TSUNA).count()
    }

    /// Quatre fils autour d'un mochi (la boule de slime), un en bas a droite, donnent deux tsuna ; cinq fils, rien.
    #[test]
    fn four_strings_and_a_mochi_make_two_tsuna() {
        let s = Some(Stack::new(items::STRING, 1));
        let g = Some(Stack::new(items::MOCHI, 1));
        let grid = [s, s, None, s, g, None, None, None, s];
        assert_eq!(shared::craft::result(&grid), Some(Stack::new(items::TSUNA, 2)));
        let grid = [s, s, None, s, s, None, None, None, s];
        assert_eq!(shared::craft::result(&grid), None);
    }

    /// Qui peut porter une laisse : les animaux et les barques, pas les monstres, les villageois ni les chariots.
    #[test]
    fn who_takes_a_leash() {
        let (mut srv, _rx) = meadow();
        let ok = |srv: &mut Server, kind: shared::mobs::Espece| {
            let id = spawn(srv, kind, Vec3::new(3.5, 300.0, 0.5));
            leashable(mob(srv, id))
        };
        for kind in [mk::COW, mk::SHEEP, mk::BEE, mk::UMA, mk::OKAMI, mk::NEKO, mk::KAMOSHIKA, mk::HONE_UMA, mk::KUSARE_UMA, mk::BOAT] {
            assert!(ok(&mut srv, kind), "{kind}");
        }
        for kind in [mk::ZOMBIE, mk::SKELETON, mk::SPIDER, mk::VILLAGER, mk::CART] {
            assert!(!ok(&mut srv, kind), "{kind}");
        }
    }

    /// Une tsuna en main, un clic droit attache l'uma (la tsuna est prise) ; un autre clic le detache et la tsuna
    /// tombe. Lache, il suit jusqu'a 2 blocs ; au-dela de 6, la laisse le tire ; au-dela de 12, elle casse.
    #[test]
    fn tsuna_ties_pulls_and_snaps() {
        let (mut srv, _rx) = meadow();
        let u = spawn(&mut srv, mk::UMA, Vec3::new(2.5, 300.0, 0.5));
        hold(&mut srv, items::TSUNA, 2);
        srv.interact(1, u);
        assert_eq!(mob(&srv, u).leash.to, Some(Tether::Player(1)));
        assert_eq!(srv.clients[&1].inv[srv.clients[&1].sel].map(|s| s.n), Some(1));
        // Il suit a 2 blocs.
        put(&mut srv, [-4.5, 300.0, 0.5]);
        run(&mut srv, 120);
        let d = mob(&srv, u).pos.distance(Vec3::new(-4.5, 300.0, 0.5));
        assert!(d < 3.0, "il suit ({d})");
        // Lache : la tsuna tombe.
        srv.interact(1, u);
        assert_eq!(mob(&srv, u).leash.to, None);
        assert_eq!(tsunas(&srv), 1);
        // De nouveau en laisse, puis le joueur s'eloigne d'un coup de 9 blocs : la laisse le tire vers lui.
        srv.interact(1, u);
        let before = mob(&srv, u).pos;
        put(&mut srv, [before.x - 9.0, 300.0, before.z]);
        srv.tick += 1;
        srv.tick_leashes();
        assert!(mob(&srv, u).vel.x < -1.0, "la laisse tire ({})", mob(&srv, u).vel.x);
        // A 15 blocs, elle casse et tombe.
        put(&mut srv, [before.x - 15.0, 300.0, before.z]);
        srv.tick_leashes();
        assert_eq!(mob(&srv, u).leash.to, None);
        assert_eq!(tsunas(&srv), 2);
    }

    /// Ni monstre ni villageois en laisse : la tsuna reste dans la main.
    #[test]
    fn monsters_refuse_the_tsuna() {
        let (mut srv, _rx) = meadow();
        let z = spawn(&mut srv, mk::ZOMBIE, Vec3::new(2.5, 300.0, 0.5));
        hold(&mut srv, items::TSUNA, 1);
        srv.leash_interact(1, z);
        assert_eq!(mob(&srv, z).leash.to, None);
        assert!(srv.clients[&1].inv[srv.clients[&1].sel].is_some());
    }

    /// Un clic sur une palissade y noue ce qu'on tient ; un autre clic le reprend ; la palissade cassee, la tsuna
    /// tombe. Nouee, la creature reste a 2 blocs du noeud.
    #[test]
    fn fence_knots() {
        let (mut srv, _rx) = meadow();
        let fence = [2, 300, 0];
        srv.world.set(fence, blocks::PALISADE, 0);
        let s = spawn(&mut srv, mk::SHEEP, Vec3::new(4.5, 300.0, 3.5));
        hold(&mut srv, items::TSUNA, 1);
        srv.interact(1, s);
        hold(&mut srv, items::STICK, 1);
        srv.on_msg(1, ClientMsg::Use { target: Some((fence, [2, 301, 0])), hit: [128; 3] });
        assert_eq!(mob(&srv, s).leash.to, Some(Tether::Knot(fence)));
        put(&mut srv, [-20.5, 300.0, 0.5]);
        run(&mut srv, 200);
        assert!(mob(&srv, s).pos.distance(Vec3::new(2.5, 300.0, 0.5)) < 3.5, "il reste au noeud");
        assert_eq!(mob(&srv, s).leash.to, Some(Tether::Knot(fence)));
        // On le reprend.
        put(&mut srv, [0.5, 300.0, 0.5]);
        srv.on_msg(1, ClientMsg::Use { target: Some((fence, [2, 301, 0])), hit: [128; 3] });
        assert_eq!(mob(&srv, s).leash.to, Some(Tether::Player(1)));
        // Renoue, puis la palissade disparait : la laisse tombe.
        srv.on_msg(1, ClientMsg::Use { target: Some((fence, [2, 301, 0])), hit: [128; 3] });
        srv.world.set(fence, AIR, 0);
        run(&mut srv, 1);
        assert_eq!(mob(&srv, s).leash.to, None);
        assert_eq!(tsunas(&srv), 1);
    }

    /// Accroupi, on attache ses creatures a une autre (ou a une barque) ; les ciseaux coupent tout.
    #[test]
    fn sneak_ties_to_another_and_shears_cut() {
        let (mut srv, _rx) = meadow();
        let a = spawn(&mut srv, mk::COW, Vec3::new(2.5, 300.0, 0.5));
        let b = spawn(&mut srv, mk::COW, Vec3::new(0.5, 300.0, 3.5));
        let boat = spawn(&mut srv, mk::BOAT, Vec3::new(-2.5, 300.0, 0.5));
        hold(&mut srv, items::TSUNA, 2);
        srv.interact(1, a);
        srv.interact(1, boat);
        assert_eq!(mob(&srv, boat).leash.to, Some(Tether::Player(1)));
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.interact(1, b);
        assert_eq!(mob(&srv, a).leash.to, Some(Tether::Mob(b)));
        assert_eq!(mob(&srv, boat).leash.to, Some(Tether::Mob(b)));
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        hold(&mut srv, items::SHEARS, 1);
        srv.interact(1, b);
        assert_eq!((mob(&srv, a).leash.to, mob(&srv, boat).leash.to), (None, None));
        assert_eq!(tsunas(&srv), 2);
    }

    /// Une creature qui monte dans un vehicule lache sa laisse ; celle qui meurt la laisse tomber ; en laisse, le
    /// kusare-uma sauvage ne s'en va plus.
    #[test]
    fn riding_and_dying_drop_the_leash() {
        let (mut srv, _rx) = meadow();
        let s = spawn(&mut srv, mk::SHEEP, Vec3::new(2.5, 300.0, 0.5));
        hold(&mut srv, items::TSUNA, 2);
        srv.interact(1, s);
        srv.mobs.iter_mut().find(|m| m.id == s).unwrap().seat = Some(999);
        srv.tick_leashes();
        assert_eq!(mob(&srv, s).leash.to, None);
        let k = spawn(&mut srv, mk::KUSARE_UMA, Vec3::new(-2.5, 300.0, 0.5));
        srv.interact(1, k);
        assert!(!montures::fleeting(mob(&srv, k)));
        srv.mobs.iter_mut().find(|m| m.id == k).unwrap().hp = 0.0;
        run(&mut srv, 2);
        assert!(srv.mobs.iter().all(|m| m.id != k));
        assert_eq!(tsunas(&srv), 2);
    }

    /// Les laisses survivent a la sauvegarde : au noeud, d'une creature a l'autre, au joueur qui revient.
    #[test]
    fn leashes_survive_a_restart() {
        let (mut srv, _rx) = meadow();
        let fence = [2, 300, 0];
        srv.world.set(fence, blocks::PALISADE, 0);
        let a = spawn(&mut srv, mk::COW, Vec3::new(3.5, 300.0, 1.5));
        let b = spawn(&mut srv, mk::SHEEP, Vec3::new(-2.5, 300.0, 0.5));
        let c = spawn(&mut srv, mk::PIG, Vec3::new(0.5, 300.0, -2.5));
        hold(&mut srv, items::TSUNA, 3);
        srv.interact(1, a);
        srv.on_msg(1, ClientMsg::Use { target: Some((fence, [2, 301, 0])), hit: [128; 3] });
        srv.interact(1, b);
        srv.clients.get_mut(&1).unwrap().sneaking = true;
        srv.interact(1, c);
        srv.clients.get_mut(&1).unwrap().sneaking = false;
        srv.interact(1, c);
        assert_eq!((mob(&srv, a).leash.to, mob(&srv, b).leash.to, mob(&srv, c).leash.to), (Some(Tether::Knot(fence)), Some(Tether::Mob(c)), Some(Tether::Player(1))));
        let saves = srv.mob_saves();
        let (mut two, _rx2) = meadow();
        two.world.set(fence, blocks::PALISADE, 0);
        for s in saves {
            two.restore_mob(s);
        }
        two.tick_leashes();
        let of = |srv: &Server, kind: shared::mobs::Espece| srv.mobs.iter().find(|m| m.kind == kind).map(|m| (m.id, m.leash.to)).unwrap();
        let (pig, _) = of(&two, mk::PIG);
        assert_eq!(of(&two, mk::COW).1, Some(Tether::Knot(fence)));
        assert_eq!(of(&two, mk::SHEEP).1, Some(Tether::Mob(pig)));
        assert_eq!(of(&two, mk::PIG).1, Some(Tether::Player(1)), "le meme compte");
        // Sans son joueur, la laisse tombe passe 100 ticks.
        let saves = two.mob_saves();
        let (mut three, _rx3) = meadow();
        three.world.set(fence, blocks::PALISADE, 0);
        three.clients.clear();
        for s in saves {
            three.restore_mob(s);
        }
        for _ in 0..102 {
            three.tick_leashes();
        }
        assert_eq!(of(&three, mk::PIG).1, None);
        assert_eq!(tsunas(&three), 1);
    }

    /// Une caravane : les kamoshika libres se mettent l'une derriere l'autre derriere celle qu'on mene, et la suivent ;
    /// en caravane, elles ne crachent pas.
    #[test]
    fn kamoshika_follow_in_caravan() {
        let (mut srv, _rx) = meadow();
        let lead = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(3.5, 300.0, 0.5));
        let b = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(8.5, 300.0, 0.5));
        let c = spawn(&mut srv, mk::KAMOSHIKA, Vec3::new(10.5, 300.0, 4.5));
        hold(&mut srv, items::TSUNA, 1);
        srv.interact(1, lead);
        run(&mut srv, 4);
        assert_eq!(mob(&srv, b).leash.head, Some(lead));
        assert_eq!(mob(&srv, c).leash.head, Some(b));
        assert_eq!(mob(&srv, lead).leash.tail, Some(b));
        // Le joueur s'en va pas a pas, toujours a 5 blocs de celle qu'il mene : toute la file suit.
        // (Menee a 2,0, elle va a 5,4 blocs par seconde : douze pas suffisent, la prairie a un bord.)
        for _ in 0..12 {
            let pos = mob(&srv, lead).pos;
            put(&mut srv, [pos.x - 5.0, 300.0, pos.z]);
            run(&mut srv, 10);
        }
        assert!(mob(&srv, lead).pos.x < -10.0, "on la mene ({})", mob(&srv, lead).pos.x);
        assert_eq!(mob(&srv, b).leash.head, Some(lead));
        assert!(mob(&srv, b).pos.x < -5.0 && mob(&srv, c).pos.x < -2.0, "la file suit ({}, {})", mob(&srv, b).pos.x, mob(&srv, c).pos.x);
        assert!(mob(&srv, b).pos.distance(mob(&srv, lead).pos) < 4.0);
        // Lachee, la tete libere la caravane.
        srv.interact(1, lead);
        run(&mut srv, 4);
        assert_eq!((mob(&srv, b).leash.head, mob(&srv, c).leash.head), (None, None));
    }
}

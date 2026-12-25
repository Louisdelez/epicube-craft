//! Armes : tir a l'arc, armes de jet, bouclier, et tests du combat.
//!
//! Le corps a corps suit trois regles : une arme doit revenir en garde pour frapper fort
//! (un coup porte trop tot ne fait qu'un cinquieme des degats) ; un coup porte en retombant
//! d'un saut est critique (x 1,5) ; un katana a pleine charge fauche aussi les voisins de la cible.
use super::*;

/// Vitesse d'une fleche tiree a pleine tension, en blocs par seconde (3 blocs par tick, comme Minecraft).
const ARROW_SPEED: f64 = 60.0;
/// Vitesse du trait du dokyu (CrossbowItem : 3,15 blocs par tick).
const DOKYU_SPEED: f64 = 63.0;
/// Une fusee tiree du dokyu, en blocs par tick.
const DOKYU_ROCKET_SPEED: f64 = 1.6;

impl Server {
    /// Lance la boule de neige, l'oeuf, la perle ou la fiole d'experience tenue (ThrowableItemProjectile) : 1,5 bloc
    /// par tick dans le regard (la fiole d'experience, 0,7 bloc par tick, vingt degres plus haut). La perle
    /// demande une seconde de repos entre deux lancers.
    pub(crate) fn throw_held(&mut self, id: u32, item: shared::items::Id) {
        let now = Instant::now();
        let Some(c) = self.clients.get_mut(&id) else { return };
        if c.dead {
            return;
        }
        if item == items::PEARL {
            if now < c.next_pearl {
                return;
            }
            c.next_pearl = now + Duration::from_secs(1);
        }
        if item == items::KAZEDAMA {
            if now < c.next_wind {
                return;
            }
            c.next_wind = now + Duration::from_millis(500);
        }
        let Some(st) = c.inv[c.sel].filter(|st| st.id == item) else { return };
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
        }
        c.inv_dirty = true;
        let (kind, speed, lift) = match item {
            items::SNOWBALL => (6, 30.0, 0.0),
            items::EGG | items::AO_TAMAGO | items::CHA_TAMAGO => (7, 30.0, 0.0),
            items::PEARL => (8, 30.0, 0.0),
            // Le kazedama : 1,5 bloc par tick, tout droit (WindCharge).
            items::KAZEDAMA => (crate::mobs::kamaitachi::KAZEDAMA, 30.0, 0.0),
            _ => (9, 14.0, 20f64.to_radians()),
        };
        let pitch = c.pitch + lift;
        let dir = Vec3::new(c.yaw.sin() * pitch.cos(), pitch.sin(), c.yaw.cos() * pitch.cos());
        let from = c.eye() + dir * 0.3 - Vec3::Y * 0.1;
        let jitter = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * 0.0172275;
        self.spawn_shot(from, (dir + jitter).normalize_or_zero() * speed, kind, 0.0, Some(id), Some(Stack { n: 1, ..st }));
    }

    /// Tire avec l'arc tenu, ou jette la lance ou le kunai tenu.
    pub(crate) fn shoot(&mut self, id: u32, charge: f64) {
        let now = Instant::now();
        // Une fiole eclatante ou de brume se lance ; boules de neige, oeufs, perles et fioles d'experience aussi.
        match self.clients.get(&id).and_then(|c| c.held()) {
            Some(items::SPLASH_POTION | items::LINGERING_POTION) => {
                self.throw_potion(id);
                return;
            }
            Some(h) if items::throwable(h) => {
                self.throw_held(id, h);
                return;
            }
            _ => {}
        }
        // Mouille (dans l'eau ou sous la pluie) : la lance d'Impulsion emporte son porteur.
        let wet = self.clients.get(&id).is_some_and(|c| {
            let p = Vec3::from(c.pos);
            let cell = |dy: f64| [p.x.floor() as i32, (p.y + dy).floor() as i32, p.z.floor() as i32];
            [0.1, 1.5].iter().any(|dy| self.world.get(cell(*dy)).is_some_and(|(b, _)| b == WATER)) || self.precip_at(cell(1.0)) == crate::meteo::Precip::Rain
        });
        let Some(c) = self.clients.get_mut(&id) else { return };
        let Some(st) = c.inv[c.sel] else { return };
        if c.dead || !charge.is_finite() || now.duration_since(c.last_hit).as_secs_f64() < 0.25 {
            return;
        }
        // En creatif, ni fleche depensee, ni arme lancee perdue (comme dans Minecraft).
        let creative = c.mode == shared::rules::CREATIVE;
        let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
        let from = c.eye() + dir * 0.5 - Vec3::Y * 0.1;
        let (vel, kind, dmg, stack) = match st.id {
            items::DOKYU => {
                let Some((arrow, n)) = items::dokyu_loaded(&st) else {
                    // Bande assez longtemps : il prend une fleche (sans la depenser en creatif) et la garde.
                    let need = items::dokyu_charge(st.ench.level(shared::ench::QUICK_CHARGE));
                    // Une fusee tenue dans la main gauche passe avant les fleches (CrossbowItem : les hanabi ne se
                    // prennent que dans une main ; tenu en main gauche, le
                    // dokyu les prend dans l'autre, qui s'y trouve alors).
                    let rocket = c.offhand.filter(|s| s.id == items::HANABI).map(|s| Stack { n: 1, ..s });
                    let arrow = rocket.or_else(|| c.next_arrow());
                    if charge + 0.05 < need || (arrow.is_none() && !creative) {
                        return;
                    }
                    let arrow = arrow.unwrap_or(Stack::new(items::ARROW, 1));
                    if !creative && arrow.id == items::HANABI {
                        c.offhand = c.offhand.filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
                    } else if !creative {
                        c.take_arrow(&arrow);
                    }
                    let n = if st.ench.level(shared::ench::MULTISHOT) > 0 { 3 } else { 1 };
                    c.inv[c.sel] = Some(Stack { art: items::dokyu_load(&arrow, n), ..st });
                    c.inv_dirty = true;
                    let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
                    self.sound(at, shared::proto::sound::DOKYU, 1);
                    return;
                };
                // Bande : il tire, a 3,15 blocs par tick, une fleche toujours critique ; Tir multiple en lache trois,
                // a dix degres l'une de l'autre (les deux de cote ne se ramassent pas) et l'use de trois.
                c.inv[c.sel] = Some(Stack { art: 0, ..st });
                c.last_hit = now;
                c.inv_dirty = true;
                let (yaw, pitch) = (c.yaw, c.pitch);
                let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
                // Chaque trait use le dokyu d'un point ; une fusee, de trois (CrossbowItem.getDurabilityUse).
                let wear = n as u16 * if arrow.id == items::HANABI { 3 } else { 1 };
                let roll = self.rng.d();
                if let Some(c) = self.clients.get_mut(&id) {
                    c.wear(wear, roll);
                }
                // Une fusee part en biais a 1,6 bloc par tick, et eclate sur ce qu'elle touche.
                if arrow.id == items::HANABI {
                    for turn in [0.0f64, -10.0, 10.0].into_iter().take(n as usize) {
                        let y = yaw + turn.to_radians();
                        let dir = Vec3::new(y.sin() * pitch.cos(), pitch.sin(), y.cos() * pitch.cos());
                        let jitter = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * 0.0172275;
                        self.launch_rocket(from, (dir + jitter).normalize_or_zero() * DOKYU_ROCKET_SPEED, arrow.art, Some(id), None, true);
                    }
                    self.sound(at, shared::proto::sound::DOKYU, 2);
                    return;
                }
                let pierce = st.ench.level(shared::ench::PIERCING);
                for (i, turn) in [0.0f64, -10.0, 10.0].into_iter().take(n as usize).enumerate() {
                    let y = yaw + turn.to_radians();
                    let dir = Vec3::new(y.sin() * pitch.cos(), pitch.sin(), y.cos() * pitch.cos());
                    let jitter = Vec3::new(self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d(), self.rng.d() - self.rng.d()) * 0.0172275;
                    let keep = (i == 0 && !creative).then_some(arrow);
                    self.spawn_shot_crit(from, (dir + jitter).normalize_or_zero() * DOKYU_SPEED, 0, 2.0, true, Some(id), keep);
                    self.enchant_last_proj(st.ench);
                    if let Some(p) = self.projs.last_mut() {
                        p.pierce = pierce;
                        p.bolt = true;
                    }
                    if arrow.id == items::TIPPED_ARROW {
                        self.tip_last_proj(arrow.dur);
                    }
                    if arrow.id == items::HOTARU_YA {
                        self.tip_last_proj(crate::mobs::HOTARU_TIP);
                    }
                }
                self.sound(at, shared::proto::sound::DOKYU, 2);
                self.emaki_event(id, shared::emaki::ev::OL_BETSY);
                return;
            }
            items::YUMI => {
                let power = items::draw_power(charge);
                let arrow = c.next_arrow();
                if power < 0.1 || (arrow.is_none() && !creative) {
                    return;
                }
                let arrow = arrow.unwrap_or(Stack::new(items::ARROW, 1));
                // Infinite : la fleche simple n'est pas depensee (et ne se ramasse pas) ; une ya enduite, si.
                let endless = creative || (st.ench.level(shared::ench::INFINITY) > 0 && arrow.id == items::ARROW);
                if !endless {
                    c.take_arrow(&arrow);
                }
                // Comme Minecraft : degats de base 2, plus 0,5 par niveau de Puissance et 0,5 ; la vitesse suit la
                // tension (60 blocs par seconde a fond) ; tiree a fond, la fleche est critique.
                let base = 2.0 + match st.ench.level(shared::ench::POWER) {
                    0 => 0.0,
                    l => 0.5 * l as f64 + 0.5,
                };
                let crit = power >= 1.0;
                let endless_stack = (!endless).then_some(arrow);
                c.last_hit = now;
                c.inv_dirty = true;
                c.exhaustion += 0.05;
                self.wear_held(id);
                self.spawn_shot_crit(from, dir * ARROW_SPEED * power, 0, base, crit, Some(id), endless_stack);
                self.enchant_last_proj(st.ench);
                if arrow.id == items::TIPPED_ARROW {
                    self.tip_last_proj(arrow.dur);
                }
                if arrow.id == items::HOTARU_YA {
                    self.tip_last_proj(crate::mobs::HOTARU_TIP);
                }
                return;
            }
            items::YARI => {
                // Impulsion : la lance ne part pas, elle emporte son porteur s'il est mouille (3 x (1 + niveau) / 4
                // blocs par tick), et ne sert a rien au sec.
                let riptide = st.ench.level(shared::ench::RIPTIDE);
                if riptide > 0 {
                    if wet {
                        let vel = dir * 3.0 * (1.0 + riptide as f64) / 4.0 * 20.0;
                        c.last_hit = now;
                        c.fall_peak = c.pos[1];
                        c.garde.elan(vel.length());
                        c.send(ServerMsg::Knock { vel: vel.to_array() });
                        c.exhaustion += 0.05;
                        self.wear_held(id);
                    }
                    return;
                }
                // La lance part avec son usure : on la retrouve plantee la ou elle tombe.
                if !creative {
                    c.inv[c.sel] = None;
                }
                let left = st.dur.saturating_sub(1);
                (dir * 50.0, 2, 8.0, (left > 0 && !creative).then_some(Stack { dur: left, ..st }))
            }
            items::KUNAI => {
                if !creative {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                }
                (dir * 32.0, 3, 4.0, (!creative).then(|| Stack::new(items::KUNAI, 1)))
            }
            shared::apport::TOMAHAWK => {
                if !creative {
                    c.inv[c.sel] = None;
                }
                let left = st.dur.saturating_sub(1);
                (dir * 32.0, shared::apport::TOMAHAWK, 7.0, (left > 0 && !creative).then_some(Stack { dur: left, ..st }))
            }
            shared::apport::BALLE | shared::apport::FER_LANCER => {
                if !creative {
                    c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                }
                (dir * if st.id == shared::apport::BALLE { 24.0 } else { 14.0 }, st.id, 0.0, (!creative).then(|| Stack::new(st.id, 1)))
            }
            shared::apport::PIERRE_BERGER => return self.jeter_la_pierre(id),
            shared::apport::HARPON | shared::apport::FER_BALEINE => return self.harpon(id),
            _ => return,
        };
        c.last_hit = now;
        c.inv_dirty = true;
        c.exhaustion += 0.05;
        if st.id == items::YUMI {
            self.wear_held(id);
        }
        self.spawn_shot(from, vel, kind, dmg, Some(id), stack);
        self.enchant_last_proj(st.ench);
        if st.id == items::YARI {
            self.emaki_event(id, shared::emaki::ev::THROW_TRIDENT);
        }
    }

    /// Bouclier leve : pare ce qui vient de face. `knock` indique d'ou vient le coup.
    /// Renvoie vrai si le coup est pare ; le bouclier s'use d'autant. Il ne pare qu'un quart de seconde
    /// apres avoir ete leve, et une hache (`axe`) l'abat : il reste baisse cinq secondes.
    pub(crate) fn shield_blocks(&mut self, id: u32, dmg: f64, knock: Vec3, axe: bool) -> bool {
        let Some(c) = self.clients.get_mut(&id) else { return false };
        if !c.blocking || !c.has_shield() || c.block_since.elapsed().as_secs_f64() < 0.25 {
            return false;
        }
        let push = Vec3::new(knock.x, 0.0, knock.z);
        let look = Vec3::new(c.yaw.sin(), 0.0, c.yaw.cos());
        // Le recul pousse dans le dos de qui fait face a l'attaquant : comme dans Minecraft, le bouclier pare
        // tout ce qui arrive a moins de 90 degres du regard.
        if push.length_squared() < 0.01 || look.dot(push.normalize()) > 0.0 {
            return false;
        }
        // Il ne s'use que pour un coup d'au moins 3 points : de 1 + les degats, arrondi en dessous.
        let wear = if dmg < 3.0 { 0 } else { (1.0 + dmg).floor() as u16 };
        if let Some(slot) = c.shield_slot().filter(|_| wear > 0) {
            if let Some(st) = slot.as_mut() {
                st.dur = st.dur.saturating_sub(wear);
                if st.dur == 0 {
                    *slot = None;
                }
            }
            if slot.is_none() {
                c.blocking = false;
            }
            c.inv_dirty = true;
        }
        c.inv_t = 0.3;
        c.last_dmg = dmg;
        if axe {
            c.blocking = false;
            c.shield_off = 5.0;
            c.send(ServerMsg::ShieldDown { secs: 5.0 });
            self.act(id, shared::proto::act::GUARD_DOWN);
        }
        let Some(c) = self.clients.get(&id) else { return true };
        let at = [c.pos[0].floor() as i32, c.pos[1].floor() as i32 + 1, c.pos[2].floor() as i32];
        self.sound(at, if axe { shared::proto::sound::SHIELD_DOWN } else { shared::proto::sound::PARRY }, 0);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;
    use shared::mobs as mk;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -7..=7 {
            for dx in -7..=7 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, c: [i32; 3], held: Stack) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        cl.ready = true;
        cl.on_ground = true;
        cl.inv[0] = Some(held);
        // Regarde vers +Z.
        cl.yaw = 0.0;
        srv.clients.insert(1, cl);
        rx
    }

    /// Fait apparaitre une creature a `dz` blocs devant le joueur et renvoie son identifiant.
    fn target(srv: &mut Server, c: [i32; 3], dx: f64, dz: f64, kind: shared::mobs::Espece) -> u32 {
        srv.spawn_mob(kind, Vec3::new(c[0] as f64 + 0.5 + dx, c[1] as f64, c[2] as f64 + 0.5 + dz), 0.0, 100.0);
        srv.mobs.last().unwrap().id
    }

    fn hp(srv: &Server, id: u32) -> f64 {
        srv.mobs.iter().find(|m| m.id == id).map(|m| m.hp).unwrap_or(0.0)
    }

    /// Laisse l'arme revenir en garde et la creature redevenir vulnerable.
    fn rest(srv: &mut Server, secs: f64) {
        if let Some(c) = srv.clients.get_mut(&1) {
            c.last_hit = Instant::now() - Duration::from_secs_f64(secs);
        }
        for m in srv.mobs.iter_mut() {
            m.hurt_cd = 0.0;
        }
    }

    #[test]
    fn cooldown_crit_and_sweep() {
        let (mut srv, c) = lab();
        let katana = items::tool_id(items::SWORD, 2);
        let _rx = player(&mut srv, c, Stack::new(katana, 1));
        let a = target(&mut srv, c, 0.0, 2.0, mk::SKELETON);
        let b = target(&mut srv, c, 1.0, 2.5, mk::SKELETON);

        // A pleine charge : 6 points, et le voisin est fauche (1 point).
        rest(&mut srv, 5.0);
        srv.attack(1, a);
        assert_eq!(hp(&srv, a), 94.0);
        assert_eq!(hp(&srv, b), 99.0, "le katana fauche le voisin");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(katana) - 1));

        // Coup porte trop tot : une fraction des degats seulement, et pas de fauchage.
        rest(&mut srv, 0.15);
        srv.attack(1, a);
        let weak = 94.0 - hp(&srv, a);
        assert!(weak > 1.0 && weak < 2.0, "coup precipite : {weak}");
        assert_eq!(hp(&srv, b), 99.0);

        // En retombant d'un saut : coup critique, moitie de degats en plus.
        rest(&mut srv, 5.0);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.on_ground = false;
            cl.fall_peak = cl.pos[1] + 1.0;
        }
        let before = hp(&srv, a);
        srv.attack(1, a);
        assert!((before - hp(&srv, a) - 9.0).abs() < 0.01, "critique : {}", before - hp(&srv, a));

        // Une hache frappe plus fort, mais s'use de deux crans par coup.
        let axe = items::tool_id(items::AXE, 2);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(axe, 1));
        srv.clients.get_mut(&1).unwrap().on_ground = true;
        rest(&mut srv, 5.0);
        let before = hp(&srv, a);
        srv.attack(1, a);
        assert_eq!(before - hp(&srv, a), 9.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(axe) - 2));
    }

    #[test]
    fn reach_and_heavy_weapons() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::tool_id(items::SWORD, 2), 1));
        // A 6,5 blocs : hors de portee du katana, a portee de la naginata.
        let far = target(&mut srv, c, 0.0, 6.5, mk::SKELETON);
        rest(&mut srv, 5.0);
        srv.attack(1, far);
        assert_eq!(hp(&srv, far), 100.0);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::NAGINATA, 1));
        rest(&mut srv, 5.0);
        srv.attack(1, far);
        assert_eq!(hp(&srv, far), 94.0);

        // Massue tetsubo : frappee en tombant de haut, elle ecrase.
        let near = target(&mut srv, c, 0.0, 2.0, mk::SKELETON);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::TETSUBO, 1));
            cl.on_ground = false;
            cl.fall_peak = cl.pos[1] + 4.5;
        }
        rest(&mut srv, 5.0);
        srv.attack(1, near);
        // Comme la masse de Minecraft : (6 + 12 pour 3 blocs + 2 x 1,5 bloc de plus) x 1,5 (critique).
        assert!((100.0 - hp(&srv, near) - (6.0 + 15.0) * 1.5).abs() < 0.01, "ecrasement : {}", 100.0 - hp(&srv, near));
        assert_eq!(srv.clients[&1].fall_peak, srv.clients[&1].pos[1], "le coup amortit la chute");
    }

    /// D11h : le dokyu se bande (1,25 s, moins avec Charge rapide), garde son trait, tire fort ; Tir multiple en lache
    /// trois, Perforation traverse.
    #[test]
    fn the_dokyu_loads_fires_and_pierces() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::DOKYU, 1));
        let a = target(&mut srv, c, 0.0, 4.0, mk::SKELETON);
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(items::ARROW, 5));
        srv.clients.get_mut(&1).unwrap().pitch = -0.12;
        // Trop peu bande : rien ; assez : une fleche prise et gardee.
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.art), Some(0));
        srv.shoot(1, 1.25);
        let held = srv.clients[&1].inv[0].unwrap();
        assert_eq!(items::dokyu_loaded(&held).map(|(f, n)| (f.id, n)), Some((items::ARROW, 1)));
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), 4);
        assert!(srv.projs.is_empty());
        // Il tire : 3,15 blocs par tick, toujours critique (7 a 12).
        rest(&mut srv, 5.0);
        srv.shoot(1, 0.0);
        assert_eq!(srv.projs.len(), 1);
        assert!((srv.projs[0].vel.length() - 63.0).abs() < 1.5);
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.art, s.dur)), Some((0, items::max_dur(items::DOKYU) - 1)));
        for _ in 0..20 {
            srv.tick_projs();
        }
        let dmg = 100.0 - hp(&srv, a);
        assert!((7.0..=12.0).contains(&dmg), "{dmg}");
        // Charge rapide III : un demi-seconde suffit.
        assert_eq!((items::dokyu_charge(0), items::dokyu_charge(3)), (1.25, 0.5));
        // Tir multiple : trois traits pour une fleche, trois crans d'usure.
        let mut multi = Stack::new(items::DOKYU, 1);
        multi.ench = multi.ench.with(shared::ench::MULTISHOT, 1);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(multi);
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.3);
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), 3);
        rest(&mut srv, 5.0);
        srv.shoot(1, 0.0);
        assert_eq!(srv.projs.len(), 3);
        assert_eq!(srv.projs.iter().filter(|p| p.stack.is_some()).count(), 1, "les traits de cote ne se ramassent pas");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(items::DOKYU) - 3));
        for _ in 0..40 {
            srv.tick_projs();
        }
        // Perforation I : le trait traverse le premier et touche le second.
        srv.mobs.clear();
        let a = target(&mut srv, c, 0.0, 3.0, mk::SKELETON);
        let b = target(&mut srv, c, 0.0, 5.0, mk::SKELETON);
        let mut pierce = Stack::new(items::DOKYU, 1);
        pierce.ench = pierce.ench.with(shared::ench::PIERCING, 1);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(pierce);
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.3);
        rest(&mut srv, 5.0);
        srv.shoot(1, 0.0);
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert!(hp(&srv, a) < 100.0 && hp(&srv, b) < 100.0, "{} {}", hp(&srv, a), hp(&srv, b));
        // D13o : une fusee tenue dans la main gauche passe avant les fleches ; elle part en biais, eclate sur le
        // squelette qu'elle touche (5 + 2 par etoile, moins avec la distance) et use le dokyu de trois.
        srv.mobs.clear();
        let a = target(&mut srv, c, 0.0, 6.0, mk::SKELETON);
        let star = shared::hanabi::Star { shape: shared::hanabi::SMALL, colors: 1, fades: 0, trail: false, twinkle: false, palette: 0, figure: 0 }.code();
        let art = shared::hanabi::register(1, &[star]);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::DOKYU, 1));
            cl.offhand = Some(Stack { art, ..Stack::new(items::HANABI, 2) });
        }
        let arrows = items::count(&srv.clients[&1].inv, items::ARROW);
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.3);
        assert_eq!(srv.clients[&1].offhand.map(|s| s.n), Some(1));
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), arrows, "la fusee passe avant les fleches");
        let held = srv.clients[&1].inv[0].unwrap();
        assert_eq!(items::dokyu_loaded(&held).map(|(r, _)| (r.id, r.art)), Some((items::HANABI, art)));
        rest(&mut srv, 5.0);
        srv.shoot(1, 0.0);
        assert_eq!((srv.rockets.len(), srv.projs.len()), (1, 0));
        assert_eq!(srv.clients[&1].inv[0].map(|s| (s.art, s.dur)), Some((0, items::max_dur(items::DOKYU) - 3)));
        for _ in 0..10 {
            srv.tick_rockets();
        }
        assert!(srv.rockets.is_empty(), "elle a eclate sur le squelette");
        let dmg = 100.0 - hp(&srv, a);
        assert!(dmg > 3.0 && dmg <= 7.0, "{dmg}");
        // Le dokyu se pose sur l'autel : Tir multiple, Charge rapide, Perforation.
        assert!(shared::ench::fits(shared::ench::QUICK_CHARGE, items::DOKYU) && !shared::ench::fits(shared::ench::POWER, items::DOKYU));
    }

    #[test]
    fn bow_spear_and_kunai() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::YUMI, 1));
        let foe = target(&mut srv, c, 0.0, 5.0, mk::SKELETON);
        // Sans fleche, rien ne part.
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.0);
        assert!(srv.projs.is_empty());
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(items::ARROW, 2));
        // Vise un peu vers le bas, le torse de la cible.
        srv.clients.get_mut(&1).unwrap().pitch = -0.12;
        srv.shoot(1, 1.0);
        assert_eq!(srv.projs.len(), 1);
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), 1);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(items::YUMI) - 1));
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert!(srv.projs.is_empty());
        let full = 100.0 - hp(&srv, foe);
        assert!((9.0..=11.0).contains(&full), "fleche a pleine tension : {full}");

        // Corde a peine tendue : la fleche est molle.
        rest(&mut srv, 5.0);
        srv.shoot(1, 0.3);
        for _ in 0..40 {
            srv.tick_projs();
        }
        let weak = 100.0 - full - hp(&srv, foe);
        assert!(weak < full * 0.5, "fleche molle : {weak}");

        // La lance quitte la main, blesse, et se retrouve au sol, un peu plus usee.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::YARI, 1));
        rest(&mut srv, 5.0);
        let before = hp(&srv, foe);
        srv.shoot(1, 1.0);
        assert!(srv.clients[&1].inv[0].is_none());
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert_eq!(before - hp(&srv, foe), 8.0);
        let spear = srv.drops.iter().find(|d| d.stack.id == items::YARI).map(|d| d.stack.dur);
        assert_eq!(spear, Some(items::max_dur(items::YARI) - 1));

        // Kunai : un de moins dans la pile ; s'il manque sa cible, on le ramasse.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::KUNAI, 3));
        srv.clients.get_mut(&1).unwrap().yaw = std::f64::consts::PI;
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2));
        for _ in 0..60 {
            srv.tick_projs();
        }
        assert!(srv.drops.iter().any(|d| d.stack.id == items::KUNAI));
    }

    #[test]
    fn arrows_stick_and_are_picked_up() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::YUMI, 1));
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(items::ARROW, 1));
        // Tire vers le sol, devant soi.
        srv.clients.get_mut(&1).unwrap().pitch = -0.7;
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.0);
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), 0);
        for _ in 0..20 {
            srv.tick_projs();
        }
        // Plantee dans la pierre, la pointe dedans : elle reste la, sans objet au sol.
        assert_eq!(srv.projs.len(), 1);
        let (pos, at) = (srv.projs[0].pos, srv.projs[0].planted.map(|p| p.1));
        assert_eq!(at.map(|b| b[1]), Some(300), "{pos}");
        assert!(pos.y > 300.9 && pos.y < 301.3, "{pos}");
        assert!(srv.drops.is_empty());
        // Le bloc casse, elle retombe ; elle se replante plus bas.
        let b = at.unwrap();
        srv.world.set(b, AIR, 0);
        srv.tick_projs();
        assert!(srv.projs[0].planted.is_none());
        srv.world.set(b, STONE, 0);
        for _ in 0..10 {
            srv.tick_projs();
        }
        assert!(srv.projs[0].planted.is_some());
        // On passe dessus : on la ramasse.
        let p = srv.projs[0].pos;
        srv.clients.get_mut(&1).unwrap().pos = [p.x + 1.0, 301.0, p.z];
        srv.tick_projs();
        assert!(srv.projs.is_empty());
        assert_eq!(items::count(&srv.clients[&1].inv, items::ARROW), 1);
    }

    #[test]
    fn hotaru_ya_makes_its_target_glow() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::YUMI, 1));
        let foe = target(&mut srv, c, 0.0, 5.0, mk::SKELETON);
        srv.clients.get_mut(&1).unwrap().inv[5] = Some(Stack::new(items::HOTARU_YA, 1));
        srv.clients.get_mut(&1).unwrap().pitch = -0.12;
        rest(&mut srv, 5.0);
        srv.shoot(1, 1.0);
        assert_eq!(srv.projs[0].stack.map(|s| s.id), Some(items::HOTARU_YA));
        for _ in 0..20 {
            srv.tick_projs();
        }
        let m = srv.mobs.iter().find(|m| m.id == foe).unwrap();
        assert!(m.fx.list.iter().any(|e| e.kind == shared::effects::GLOWING && e.ticks > 150));
    }

    #[test]
    fn shield_blocks_the_front_only() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::SHIELD, 1));
        srv.clients.get_mut(&1).unwrap().blocking = true;
        // Coup venu de face (le joueur regarde +Z, le recul le pousse vers -Z).
        srv.hurt_player(1, 5.0, Vec3::new(0.0, 3.0, -6.0));
        assert_eq!(srv.clients[&1].hp, 20.0);
        // Il s'use de 1 + les degats (5) : 6.
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(items::SHIELD) - 6));
        // Un petit coup (moins de 3) ne l'use pas ; un coup venu presque de cote (80 degres) est pare.
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        let side = Vec3::new(-(80f64.to_radians().sin()), 0.5, -(80f64.to_radians().cos())) * 6.0;
        srv.hurt_player(1, 2.0, side);
        assert_eq!(srv.clients[&1].hp, 20.0);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(items::SHIELD) - 6));
        // Coup dans le dos : le bouclier n'y peut rien.
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.hurt_player(1, 5.0, Vec3::new(0.0, 3.0, 6.0));
        assert_eq!(srv.clients[&1].hp, 15.0);
        // Bouclier baisse : il ne pare plus.
        srv.clients.get_mut(&1).unwrap().inv_t = 0.0;
        srv.clients.get_mut(&1).unwrap().blocking = false;
        srv.hurt_player(1, 5.0, Vec3::new(0.0, 3.0, -6.0));
        assert_eq!(srv.clients[&1].hp, 10.0);
    }

    /// Un second joueur, `dz` blocs devant le premier (et `dx` sur le cote), tourne vers lui.
    fn rival(srv: &mut Server, c: [i32; 3], id: u32, dx: f64, dz: f64, held: Option<Stack>) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5 + dx, c[1] as f64, c[2] as f64 + 0.5 + dz]);
        cl.ready = true;
        cl.on_ground = true;
        cl.inv[0] = held;
        cl.yaw = std::f64::consts::PI;
        srv.clients.insert(id, cl);
        rx
    }

    /// Deux joueurs face a face, le premier arme d'un katana revenu en garde.
    fn duel() -> (Server, [i32; 3], Receiver<ServerMsg>, Receiver<ServerMsg>) {
        let (mut srv, c) = lab();
        srv.pvp = true;
        srv.rules.difficulty = shared::rules::NORMAL;
        let rx1 = player(&mut srv, c, Stack::new(items::tool_id(items::SWORD, 2), 1));
        let rx2 = rival(&mut srv, c, 2, 0.0, 2.0, None);
        rest(&mut srv, 5.0);
        (srv, c, rx1, rx2)
    }

    /// Remet tout le monde en etat de frapper et d'encaisser.
    fn again(srv: &mut Server) {
        rest(srv, 5.0);
        for c in srv.clients.values_mut() {
            (c.hp, c.inv_t, c.last_dmg) = (20.0, 0.0, 0.0);
        }
    }

    fn knock(rx: &Receiver<ServerMsg>) -> Option<Vec3> {
        rx.try_iter().filter_map(|m| if let ServerMsg::Knock { vel } = m { Some(Vec3::from(vel)) } else { None }).last()
    }

    /// Comme dans Minecraft, la difficulte ne regle que les coups des creatures : entre joueurs, un katana
    /// de fer frappe pareil en Facile, en Normal ou en Difficile (et blesse meme en Paisible).
    #[test]
    fn difficulty_does_not_touch_pvp() {
        let mut lost = Vec::new();
        for difficulty in [shared::rules::PEACEFUL, shared::rules::EASY, shared::rules::NORMAL, shared::rules::HARD] {
            let (mut srv, _c, _rx1, _rx2) = duel();
            srv.rules.difficulty = difficulty;
            srv.hit_player(1, 2, false);
            lost.push(20.0 - srv.clients[&2].hp);
        }
        assert!(lost[0] > 0.0 && lost.iter().all(|l| *l == lost[0]), "{lost:?}");
        // Une creature, elle, frappe plus fort en Difficile.
        let (mut srv, _c, _rx1, _rx2) = duel();
        srv.rules.difficulty = shared::rules::HARD;
        srv.hurt_player(2, 4.0, Vec3::ZERO);
        assert_eq!(srv.clients[&2].hp, 14.0);
    }

    #[test]
    fn pvp_sprint_hit_knocks_further_and_is_never_critical() {
        let (mut srv, _c, _rx1, rx2) = duel();
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 14.0);
        let plain = knock(&rx2).expect("recul");
        again(&mut srv);
        srv.hit_player(1, 2, true);
        let sprint = knock(&rx2).expect("recul");
        assert!(sprint.z > plain.z * 1.5, "un coup porte en courant repousse plus loin : {sprint} contre {plain}");
        // En retombant : critique a l'arret, pas en courant.
        again(&mut srv);
        let fall = |srv: &mut Server| {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.on_ground = false;
            cl.fall_peak = cl.pos[1] + 1.0;
        };
        fall(&mut srv);
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 11.0, "critique : 6 x 1,5");
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::PlayerHurt { id: 2, kind: shared::proto::blow::CRIT })));
        again(&mut srv);
        fall(&mut srv);
        srv.hit_player(1, 2, true);
        assert_eq!(srv.clients[&2].hp, 14.0);
    }

    #[test]
    fn pvp_knockback_lifts_only_from_the_ground() {
        let (mut srv, _c, _rx1, rx2) = duel();
        srv.hit_player(1, 2, false);
        let grounded = knock(&rx2).unwrap();
        again(&mut srv);
        srv.clients.get_mut(&2).unwrap().on_ground = false;
        srv.hit_player(1, 2, false);
        let airborne = knock(&rx2).unwrap();
        assert!(airborne.y < grounded.y * 0.5 && (airborne.z - grounded.z).abs() < 1e-9);
    }

    #[test]
    fn pvp_sweep_grazes_the_neighbours() {
        let (mut srv, c, _rx1, _rx2) = duel();
        let _rx3 = rival(&mut srv, c, 3, 1.0, 2.0, None);
        srv.hit_player(1, 2, false);
        assert_eq!((srv.clients[&2].hp, srv.clients[&3].hp), (14.0, 19.0));
        // En courant, la lame ne fauche pas.
        again(&mut srv);
        srv.hit_player(1, 2, true);
        assert_eq!(srv.clients[&3].hp, 20.0);
    }

    #[test]
    fn invulnerability_lets_only_a_stronger_blow_through() {
        let (mut srv, _c, _rx1, _rx2) = duel();
        assert_eq!(srv.strike(2, 4.0, Vec3::Z, false, 0), Struck::Hurt);
        assert_eq!(srv.strike(2, 3.0, Vec3::Z, false, 0), Struck::Missed);
        assert_eq!(srv.clients[&2].hp, 16.0);
        // Un coup plus fort passe pour la difference.
        assert_eq!(srv.strike(2, 6.0, Vec3::Z, false, 0), Struck::Hurt);
        assert_eq!(srv.clients[&2].hp, 14.0);
    }

    #[test]
    fn an_axe_knocks_the_shield_down() {
        let (mut srv, c, rx1, _rx2) = duel();
        let rx2 = rival(&mut srv, c, 2, 0.0, 2.0, Some(Stack::new(items::SHIELD, 1)));
        srv.on_msg(2, ClientMsg::Block(true));
        // A peine leve, le bouclier ne pare pas encore.
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 14.0);
        // Leve depuis un moment : il pare le katana, et renvoie un peu l'attaquant.
        again(&mut srv);
        srv.clients.get_mut(&2).unwrap().block_since = Instant::now() - Duration::from_secs(1);
        let _ = knock(&rx1);
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 20.0);
        assert!(srv.clients[&2].blocking);
        assert!(knock(&rx1).is_some_and(|k| k.z < 0.0));
        // Une hache l'abat : cinq secondes sans pouvoir le relever.
        again(&mut srv);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::tool_id(items::AXE, 2), 1));
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 20.0);
        assert!(!srv.clients[&2].blocking && srv.clients[&2].shield_off > 4.0);
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::ShieldDown { .. })));
        srv.on_msg(2, ClientMsg::Block(true));
        assert!(!srv.clients[&2].blocking);
    }

    #[test]
    fn a_swing_or_a_new_weapon_resets_the_guard() {
        let (mut srv, _c, _rx1, _rx2) = duel();
        srv.on_msg(1, ClientMsg::Swing { miss: true });
        srv.on_msg(1, ClientMsg::Hit { id: 2, sprint: false });
        assert_eq!(srv.clients[&2].hp, 20.0, "frapper aussitot apres un coup dans le vide ne porte pas");
        rest(&mut srv, 5.0);
        srv.clients.get_mut(&1).unwrap().inv[1] = Some(Stack::new(items::tool_id(items::AXE, 2), 1));
        srv.on_msg(1, ClientMsg::Select(1));
        srv.on_msg(1, ClientMsg::Hit { id: 2, sprint: false });
        assert_eq!(srv.clients[&2].hp, 20.0);
    }

    #[test]
    fn enchantments_change_the_fight() {
        use shared::ench as e;
        let (mut srv, _c, _rx1, rx2) = duel();
        let katana = srv.clients[&1].inv[0].unwrap();
        // Tranchant III : 2 points de plus. Recul II : la cible part plus loin.
        srv.hit_player(1, 2, false);
        let plain = knock(&rx2).unwrap();
        again(&mut srv);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack { ench: e::Ench::NONE.with(e::SHARPNESS, 3).with(e::KNOCKBACK, 2), ..katana });
        srv.hit_player(1, 2, false);
        assert_eq!(srv.clients[&2].hp, 12.0);
        assert!(knock(&rx2).unwrap().z > plain.z * 2.0);
        // Protection IV sur les quatre pieces : 64 % de moins, en plus de l'armure.
        again(&mut srv);
        let bare = {
            let v = srv.clients.get_mut(&2).unwrap();
            for slot in 0..4u8 {
                v.armor[slot as usize] = Some(Stack::new(items::armor_id(slot, 2), 1));
            }
            srv.strike(2, 10.0, Vec3::Z, false, 0);
            20.0 - srv.clients[&2].hp
        };
        again(&mut srv);
        for st in srv.clients.get_mut(&2).unwrap().armor.iter_mut().flatten() {
            st.ench = e::Ench::NONE.with(e::PROTECTION, 4);
        }
        srv.strike(2, 10.0, Vec3::Z, false, 0);
        let guarded = 20.0 - srv.clients[&2].hp;
        assert!((guarded - bare * 0.36).abs() < 1e-9, "{guarded} contre {bare}");
        // Solidite III : l'arme ne s'use qu'un coup sur quatre environ.
        let tough = Stack { ench: e::Ench::NONE.with(e::UNBREAKING, 3), ..katana };
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(tough);
        for _ in 0..200 {
            let roll = srv.rng.d();
            srv.clients.get_mut(&1).unwrap().wear(1, roll);
        }
        let used = tough.dur - srv.clients[&1].inv[0].unwrap().dur;
        assert!((25..=80).contains(&used), "usure : {used}");
    }

    /// Une chute de neuf blocs : six points, que l'armure ne retient pas mais que ses enchantements
    /// amortissent, et que l'invulnerabilite d'un coup recu juste avant retient.
    #[test]
    fn falls_ignore_armour_but_not_its_enchantments() {
        use shared::ench as e;
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::STICK, 1));
        let fall = |srv: &mut Server| -> f64 {
            let v = srv.clients.get_mut(&1).unwrap();
            (v.hp, v.inv_t) = (20.0, 0.0);
            let (x, y, z) = (v.pos[0], c[1] as f64, v.pos[2]);
            srv.on_pos(1, [x, y + 9.0, z], 0.0, 0.0, false);
            srv.on_pos(1, [x, y, z], 0.0, 0.0, true);
            20.0 - srv.clients[&1].hp
        };
        assert_eq!(fall(&mut srv), 6.0, "un point par bloc au-dela de trois");
        // Une armure de fer complete n'y change rien, et ne s'use pas.
        for slot in 0..4u8 {
            srv.clients.get_mut(&1).unwrap().armor[slot as usize] = Some(Stack::new(items::armor_id(slot, 2), 1));
        }
        let worn: Vec<u16> = srv.clients[&1].armor.iter().flatten().map(|st| st.dur).collect();
        assert_eq!(fall(&mut srv), 6.0, "l'armure ne retient rien d'une chute");
        assert_eq!(srv.clients[&1].armor.iter().flatten().map(|st| st.dur).collect::<Vec<_>>(), worn);
        // Chute amortie IV (12 points) et Protection II sur une piece (2 points) : 56 % de moins.
        let a = &mut srv.clients.get_mut(&1).unwrap().armor;
        a[0].as_mut().unwrap().ench = e::Ench::NONE.with(e::FEATHER_FALLING, 4);
        a[1].as_mut().unwrap().ench = e::Ench::NONE.with(e::PROTECTION, 2);
        assert!((fall(&mut srv) - 6.0 * 0.44).abs() < 1e-9);
        // Juste apres un coup de 10 points, la chute (6) ne passe pas.
        let v = srv.clients.get_mut(&1).unwrap();
        v.armor = Default::default();
        let (x, y, z) = (v.pos[0], c[1] as f64, v.pos[2]);
        srv.on_pos(1, [x, y + 9.0, z], 0.0, 0.0, false);
        srv.strike(1, 10.0, Vec3::ZERO, false, 0);
        let after_blow = srv.clients[&1].hp;
        srv.on_pos(1, [x, y, z], 0.0, 0.0, true);
        assert_eq!(srv.clients[&1].hp, after_blow, "l'invulnerabilite retient la chute");
        // En creatif, rien.
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        assert_eq!(fall(&mut srv), 0.0);
    }

    /// Le chemin unique des blessures et les effets, avec les chiffres de Minecraft.
    #[test]
    fn hurts_and_effects_follow_minecraft() {
        use crate::blessure::Dmg;
        use shared::effects::{self as fx, Effect};
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::STICK, 1));
        let reset = |srv: &mut Server| {
            let v = srv.clients.get_mut(&1).unwrap();
            (v.hp, v.inv_t, v.last_dmg, v.fire, v.absorb) = (20.0, 0.0, 0.0, 0, 0.0);
            // Faim 17, sans satiete : la vie ne remonte pas toute seule pendant l'essai.
            (v.hunger, v.saturation) = (17.0, 0.0);
            v.effects.clear();
        };
        // Resistance I : 20 % de moins ; V : rien ne passe.
        reset(&mut srv);
        srv.give_effect(1, Effect::new(fx::RESISTANCE, 0, 200));
        srv.hurt(1, 10.0, Dmg::Attack, Vec3::ZERO, false, 0);
        assert!((srv.clients[&1].hp - 12.0).abs() < 1e-9);
        reset(&mut srv);
        srv.give_effect(1, Effect::new(fx::RESISTANCE, 4, 200));
        srv.hurt(1, 10.0, Dmg::Attack, Vec3::ZERO, false, 0);
        assert_eq!(srv.clients[&1].hp, 20.0);
        // Absorption I : quatre points dores partent avant la vie.
        reset(&mut srv);
        srv.give_effect(1, Effect::new(fx::ABSORPTION, 0, 2400));
        srv.hurt(1, 6.0, Dmg::Magic, Vec3::ZERO, false, 0);
        assert_eq!((srv.clients[&1].hp, srv.clients[&1].absorb), (18.0, 0.0));
        // G22 : l'absorption max (attribut) garde ses coeurs dores une fois l'effet parti, jusqu'a elle.
        reset(&mut srv);
        let more = shared::zokusei::Modifier { id: "epicube:essai".into(), amount: 2.0, op: shared::zokusei::ADD_VALUE };
        srv.clients.get_mut(&1).unwrap().attrs.put(shared::zokusei::MAX_ABSORPTION, more);
        srv.give_effect(1, Effect::new(fx::ABSORPTION, 0, 2400));
        assert_eq!(srv.clients[&1].absorb, 4.0);
        srv.clear_effects(1, Some(fx::ABSORPTION));
        assert_eq!(srv.clients[&1].absorb, 2.0);
        srv.clients.get_mut(&1).unwrap().attrs = Default::default();
        // Dans la lave : 4 points par demi-seconde et le feu pour 15 s ; dans l'eau, il s'eteint.
        reset(&mut srv);
        let feet = [c[0], c[1], c[2]];
        srv.world.set(feet, LAVA, 0);
        for _ in 0..20 {
            srv.tick_survival();
        }
        let v = &srv.clients[&1];
        assert!(v.fire > 250 && v.hp <= 12.0 && v.hp >= 10.0, "feu {} vie {}", v.fire, v.hp);
        srv.world.set(feet, AIR, 0);
        reset(&mut srv);
        srv.clients.get_mut(&1).unwrap().fire = 100;
        for _ in 0..41 {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].hp < 20.0, "le feu brule");
        srv.world.set(feet, WATER, 0);
        srv.tick_survival();
        assert_eq!(srv.clients[&1].fire, 0, "l'eau eteint");
        srv.world.set(feet, AIR, 0);
        // Resistance au feu : la lave ne blesse plus.
        reset(&mut srv);
        srv.give_effect(1, Effect::new(fx::FIRE_RESISTANCE, 0, 3600));
        srv.hurt(1, 4.0, Dmg::Lava, Vec3::ZERO, false, 0);
        assert_eq!(srv.clients[&1].hp, 20.0);
        // Poison II pendant 60 s : la vie descend, jamais sous un point.
        reset(&mut srv);
        srv.give_effect(1, Effect::new(fx::POISON, 1, 1200));
        for _ in 0..1200 {
            srv.tick_survival();
        }
        assert_eq!(srv.clients[&1].hp, 1.0);
        assert!(!srv.clients[&1].effects.has(fx::POISON), "l'effet s'arrete");
        // Le vide tue meme en creatif.
        reset(&mut srv);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        srv.hurt(1, 4.0, Dmg::Attack, Vec3::ZERO, false, 0);
        assert_eq!(srv.clients[&1].hp, 20.0);
        srv.hurt(1, 4.0, Dmg::Void, Vec3::ZERO, false, 0);
        assert_eq!(srv.clients[&1].hp, 16.0);
        // G2 : le vide aussi attend la demi-seconde.
        srv.hurt(1, 4.0, Dmg::Void, Vec3::ZERO, false, 0);
        assert_eq!(srv.clients[&1].hp, 16.0, "pas deux fois dans la demi-seconde");
        // Un coup qui entame la vie fatigue de 0,1 ; une chute, non.
        reset(&mut srv);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        let tired = srv.clients[&1].exhaustion;
        srv.hurt(1, 3.0, Dmg::Attack, Vec3::ZERO, false, 0);
        assert!((srv.clients[&1].exhaustion - tired - 0.1).abs() < 1e-9);
        reset(&mut srv);
        let tired = srv.clients[&1].exhaustion;
        srv.hurt(1, 3.0, Dmg::Fall, Vec3::ZERO, false, 0);
        assert!((srv.clients[&1].exhaustion - tired).abs() < 1e-9);
        // La tete dans la pierre : un point par demi-seconde.
        reset(&mut srv);
        let p = srv.clients[&1].pos;
        let head = [p[0].floor() as i32, (p[1] + 1.62).floor() as i32, p[2].floor() as i32];
        srv.world.set(head, shared::blocks::STONE, 0);
        for _ in 0..20 {
            srv.tick_survival();
        }
        assert_eq!(srv.clients[&1].hp, 18.0, "deux points en une seconde");
        srv.world.set(head, shared::blocks::AIR, 0);
    }

    /// Force II : +6 au coup ; faiblesse I : -4.
    #[test]
    fn strength_and_weakness_change_blows() {
        use shared::effects::{self as fx, Effect};
        let (mut srv, _c, _rx1, _rx2) = duel();
        srv.hit_player(1, 2, false);
        let plain = 20.0 - srv.clients[&2].hp;
        again(&mut srv);
        srv.give_effect(1, Effect::new(fx::STRENGTH, 1, 600));
        srv.hit_player(1, 2, false);
        assert!(((20.0 - srv.clients[&2].hp) - (plain + 6.0)).abs() < 1e-9);
        again(&mut srv);
        srv.clear_effects(1, None);
        srv.give_effect(1, Effect::new(fx::WEAKNESS, 0, 600));
        srv.hit_player(1, 2, false);
        assert!(((20.0 - srv.clients[&2].hp) - (plain - 4.0).max(0.0)).abs() < 1e-9);
    }

    /// Un oni voit le joueur de l'autre cote d'une riviere de lave, en fait le tour par le pont et le
    /// rejoint sans jamais marcher dans la lave. Cache derriere un mur, le joueur est oublie apres 3 s.
    #[test]
    fn oni_finds_its_way_and_forgets_what_it_cannot_see() {
        let mut srv = Server::new(7, None);
        srv.rules.difficulty = shared::rules::NORMAL;
        // La nuit : l'oni ne brule pas au soleil.
        srv.time = 0.6;
        for cx in -1..=2 {
            for cz in -1..=2 {
                srv.world.ensure((cx, cz));
            }
        }
        // Une dalle de 24 x 24 en y = 300, et une riviere de lave en x = 12, sauf un pont en z = 18.
        for x in 0..24 {
            for z in 0..24 {
                let b = if x == 12 && z != 18 { LAVA } else { STONE };
                srv.world.set([x, 300, z], b, 0);
                for y in 301..306 {
                    srv.world.set([x, y, z], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [18.5, 301.0, 6.5]);
        (cl.ready, cl.on_ground) = (true, true);
        srv.clients.insert(1, cl);
        srv.spawn_mob(mk::ZOMBIE, Vec3::new(5.5, 301.0, 6.5), 0.0, 20.0);
        let mut close = false;
        for _ in 0..(40 * 20) {
            srv.tick_mobs();
            let m = srv.mobs.iter().find(|m| m.kind == mk::ZOMBIE).expect("l'oni vit");
            assert!(!(m.pos.x.floor() as i32 == 12 && m.pos.z.floor() as i32 != 18 && m.pos.y < 301.5), "dans la lave : {:?}", m.pos);
            if m.pos.distance(Vec3::new(18.5, 301.0, 6.5)) < 2.0 {
                close = true;
                break;
            }
        }
        assert!(close, "l'oni n'a pas rejoint le joueur");
        // Un mur entre eux : apres trois secondes sans le voir, l'oni le perd.
        let m = srv.mobs.iter_mut().find(|m| m.kind == mk::ZOMBIE).unwrap();
        m.pos = Vec3::new(18.5, 301.0, 2.5);
        for x in 14..24 {
            for y in 301..306 {
                srv.world.set([x, y, 4], STONE, 0);
            }
        }
        for _ in 0..30 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.kind == mk::ZOMBIE).unwrap().target.is_some(), "il s'en souvient encore");
        for _ in 0..50 {
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.kind == mk::ZOMBIE).unwrap().target.is_none(), "il l'a oublie");
    }

    #[test]
    fn experience_altar_and_anvil() {
        use shared::ench as e;
        let (mut srv, c) = lab();
        let rx = player(&mut srv, c, Stack::new(items::tool_id(items::PICK, 2), 1));
        // L'experience monte, et le Raccommodage en prend sa part pour reparer.
        srv.give_xp(1, e::points_for(30));
        assert_eq!(e::level_of(srv.clients[&1].xp).0, 30);
        // Un autel entoure de quinze bibliotheques propose jusqu'au niveau 30.
        let altar = [c[0], c[1], c[2] + 1];
        srv.world.set(altar, ENCHANT_TABLE, 0);
        let mut ring = 0;
        for dz in -2..=2i32 {
            for dx in -2..=2i32 {
                if (dx.abs() == 2 || dz.abs() == 2) && ring < 15 {
                    srv.world.set([altar[0] + dx, altar[1], altar[2] + dz], BOOKSHELF, 0);
                    ring += 1;
                }
            }
        }
        assert_eq!(srv.shelves(altar), 15);
        // G22 : un bloc plein entre l'autel et ses etageres les fait taire (il faut de l'air entre eux).
        srv.world.set([altar[0] + 1, altar[1], altar[2]], STONE, 0);
        assert_eq!(srv.shelves(altar), 12);
        srv.world.set([altar[0] + 1, altar[1], altar[2]], AIR, 0);
        assert_eq!(srv.shelves(altar), 15);
        // Le gong d'un palier de cinq niveaux, pas plus d'une fois en cinq secondes.
        srv.tick = 1000;
        while rx.try_recv().is_ok() {}
        srv.give_xp(1, 1);
        srv.give_xp(1, 1);
        let gongs = std::iter::from_fn(|| rx.try_recv().ok()).filter(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::XP, pitch, .. } if *pitch > 0)).count();
        assert_eq!(gongs, 1);
        srv.open_window(1, Win::Enchant(altar));
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.craft[0] = cl.inv[0].take();
            cl.craft[1] = Some(Stack::new(items::GUNJO, 3));
            cl.inv_dirty = true;
        }
        srv.flush();
        let offers = rx.try_iter().filter_map(|m| if let ServerMsg::Offers { offers, shelves: 15 } = m { Some(offers) } else { None }).last().expect("offres de l'autel");
        assert_eq!((offers.len(), offers[2].cost), (3, 30));
        // Le cristal de roche ne paie plus : il faut du gunjo, comme le lapis-lazuli de Minecraft.
        srv.clients.get_mut(&1).unwrap().craft[1] = Some(Stack::new(CRYSTAL as shared::items::Id, 3));
        srv.on_msg(1, ClientMsg::Enchant { index: 2 });
        assert_eq!(srv.clients[&1].craft[0].unwrap().ench, e::Ench::NONE, "le cristal de roche ne paie pas");
        srv.clients.get_mut(&1).unwrap().craft[1] = Some(Stack::new(items::GUNJO, 3));
        srv.on_msg(1, ClientMsg::Enchant { index: 2 });
        let got = srv.clients[&1].craft[0].unwrap();
        assert_eq!(got.ench, offers[2].ench);
        assert!(srv.clients[&1].craft[1].is_none(), "trois gunjo payes");
        assert_eq!(e::level_of(srv.clients[&1].xp).0, 27, "trois niveaux payes");
        // Deja enchante : l'autel ne propose plus rien.
        srv.on_msg(1, ClientMsg::Enchant { index: 0 });
        assert_eq!(srv.clients[&1].craft[0].unwrap().ench, got.ench);
        // Enclume : deux pioches se reunissent, leurs enchantements aussi.
        srv.close_window(1);
        srv.open_window(1, Win::Anvil([0, 0, 0]));
        let pick = Stack::new(items::tool_id(items::PICK, 2), 1);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.craft[0] = Some(Stack { dur: 10, ench: e::Ench::NONE.with(e::EFFICIENCY, 2), ..pick });
            cl.craft[1] = Some(Stack { dur: 20, ench: e::Ench::NONE.with(e::EFFICIENCY, 2).with(e::UNBREAKING, 1), ..pick });
        }
        srv.on_msg(1, ClientMsg::Forge);
        let out = srv.clients[&1].craft[0].unwrap();
        assert_eq!(out.ench.list(), vec![(e::EFFICIENCY, 3), (e::UNBREAKING, 1)]);
        assert_eq!(out.dur, 30 + items::max_dur(pick.id) * 12 / 100);
        assert!(srv.clients[&1].craft[1].is_none());
        // Prix de Minecraft : reparation 2, Efficacite III (1 x 3), Solidite I (2 x 1).
        assert_eq!(e::level_of(srv.clients[&1].xp).0, 27 - 7);
        assert_eq!(out.ench.work(), 1, "un passage a l'enclume");
        // Un objet enchante survit a la sauvegarde ; un objet ordinaire s'ecrit comme avant.
        let bytes = bincode::serialize(&Some(out)).unwrap();
        assert_eq!(bincode::deserialize::<Slot>(&bytes).unwrap(), Some(out));
        assert_eq!(bincode::serialize(&pick).unwrap(), bincode::serialize(&(pick.id as u16, pick.n, pick.dur)).unwrap());
        // La mort emporte l'experience.
        srv.kill(1);
        assert_eq!(srv.clients[&1].xp, 0);
    }

    #[test]
    fn books_makimono_and_the_grindstone() {
        use shared::ench as e;
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::BOOK, 1));
        srv.give_xp(1, e::points_for(30));
        // Un livre a l'autel devient un makimono enchante.
        let altar = [c[0], c[1], c[2] + 1];
        srv.world.set(altar, ENCHANT_TABLE, 0);
        srv.open_window(1, Win::Enchant(altar));
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.craft[0] = cl.inv[0].take();
            cl.craft[1] = Some(Stack::new(items::GUNJO, 3));
        }
        // Les cases de l'autel (EnchantmentMenu) : un seul objet en haut, du gunjo seulement dessous.
        let click = |srv: &mut Server, slot: SlotRef, shift: bool| srv.on_msg(1, ClientMsg::Click { slot, right: false, shift });
        (srv.clients.get_mut(&1).unwrap().craft[0], srv.clients.get_mut(&1).unwrap().craft[1]) = (None, None);
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(items::BOOK, 5));
        click(&mut srv, SlotRef::Craft(0), false);
        assert_eq!((srv.clients[&1].craft[0].map(|st| st.n), srv.clients[&1].cursor.map(|st| st.n)), (Some(1), Some(4)), "un seul livre sur l'autel");
        click(&mut srv, SlotRef::Craft(1), false);
        assert!(srv.clients[&1].craft[1].is_none(), "un livre ne paie pas");
        srv.clients.get_mut(&1).unwrap().cursor = Some(Stack::new(CRYSTAL as shared::items::Id, 3));
        click(&mut srv, SlotRef::Craft(1), false);
        assert!(srv.clients[&1].craft[1].is_none(), "le cristal de roche non plus");
        srv.clients.get_mut(&1).unwrap().cursor = None;
        // Maj-clic depuis le sac : le gunjo va dans sa case, un autre objet reste ou il est (la case du haut est prise).
        srv.clients.get_mut(&1).unwrap().inv[10] = Some(Stack::new(items::GUNJO, 3));
        srv.clients.get_mut(&1).unwrap().inv[11] = Some(Stack::new(items::BOOK, 2));
        click(&mut srv, SlotRef::Inv(10), true);
        click(&mut srv, SlotRef::Inv(11), true);
        let cl = &srv.clients[&1];
        assert_eq!((cl.craft[1], cl.inv[10], cl.inv[11].map(|st| st.n)), (Some(Stack::new(items::GUNJO, 3)), None, Some(2)));
        srv.on_msg(1, ClientMsg::Enchant { index: 0 });
        let scroll = srv.clients[&1].craft[0].unwrap();
        assert_eq!(scroll.id, items::MAKIMONO);
        assert!(!scroll.ench.is_empty());
        // Le makimono se pose sur un katana a l'enclume (s'il lui convient).
        srv.close_window(1);
        let anvil_at = [c[0] + 2, c[1], c[2]];
        srv.world.set(anvil_at, ANVIL, 0);
        srv.open_window(1, Win::Anvil(anvil_at));
        let katana = Stack::new(items::tool_id(items::SWORD, 2), 1);
        let mut book = Stack::new(items::MAKIMONO, 1);
        book.ench = e::Ench::NONE.with(e::SMITE, 3);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.craft[0] = Some(katana);
            cl.craft[1] = Some(book);
        }
        srv.on_msg(1, ClientMsg::Forge);
        let forged = srv.clients[&1].craft[0].unwrap();
        assert_eq!(forged.ench.level(e::SMITE), 3);
        assert!(srv.clients[&1].craft[1].is_none(), "le makimono est consomme");
        // La meule ote tout (sauf les maledictions) et rend de l'experience en orbes.
        srv.close_window(1);
        let stone = [c[0] - 2, c[1], c[2]];
        srv.world.set(stone, TOISHI, 0);
        srv.on_msg(1, ClientMsg::Use { target: Some((stone, [stone[0], stone[1] + 1, stone[2]])), hit: [128; 3] });
        assert_eq!(srv.clients[&1].window, Win::Grindstone(stone));
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.craft[0] = Some(Stack { ench: forged.ench.with(e::VANISHING_CURSE, 1), ..forged });
        }
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::CraftOut, right: false, shift: false });
        let clean = srv.clients[&1].cursor.unwrap();
        assert_eq!(clean.ench.list(), vec![(e::VANISHING_CURSE, 1)]);
        assert!(srv.clients[&1].craft[0].is_none());
        let xp: u32 = srv.world.orbs.iter().map(|o| o.value * o.count).sum();
        let j = e::min_cost(e::SMITE, 3).div_ceil(2);
        assert!((j..2 * j).contains(&xp), "{xp} points rendus");
    }

    #[test]
    fn protections_curses_and_blade_enchantments() {
        use shared::ench as e;
        // Protection contre le feu : 2 points par niveau contre le feu, et 15 % de brulure en moins.
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, Stack::new(items::STICK, 1));
        let mut boots = Stack::new(items::armor_id(3, 0), 1);
        boots.ench = e::Ench::NONE.with(e::FIRE_PROTECTION, 4);
        srv.clients.get_mut(&1).unwrap().armor[3] = Some(boots);
        srv.hurt(1, 10.0, crate::blessure::Dmg::InFire, Vec3::ZERO, false, 0);
        let life = srv.clients[&1].hp;
        assert!((life - (20.0 - 10.0 * (1.0 - 0.04 * 8.0))).abs() < 0.3, "{life}");
        srv.clients.get_mut(&1).unwrap().set_fire(100);
        assert_eq!(srv.clients[&1].fire, 40, "60 % de brulure en moins au niveau IV");
        // Malediction du lien : le casque ne s'ote plus.
        let mut helm = Stack::new(items::armor_id(0, 2), 1);
        helm.ench = e::Ench::NONE.with(e::BINDING_CURSE, 1);
        srv.clients.get_mut(&1).unwrap().armor[0] = Some(helm);
        srv.open_window(1, Win::Inventory);
        srv.on_msg(1, ClientMsg::Click { slot: SlotRef::Armor(0), right: false, shift: false });
        assert!(srv.clients[&1].armor[0].is_some() && srv.clients[&1].cursor.is_none());
        srv.on_msg(1, ClientMsg::SlotKey { slot: SlotRef::Armor(0), key: 5 });
        assert!(srv.clients[&1].armor[0].is_some());
        srv.close_window(1);
        // Malediction de disparition : l'objet ne tombe pas a la mort.
        let mut cursed = Stack::new(items::tool_id(items::SWORD, 2), 1);
        cursed.ench = e::Ench::NONE.with(e::VANISHING_CURSE, 1);
        srv.clients.get_mut(&1).unwrap().inv[4] = Some(cursed);
        srv.kill(1);
        assert!(!srv.drops.iter().any(|d| d.stack.id == cursed.id), "il s'efface");
        assert!(srv.drops.iter().any(|d| d.stack.id == items::STICK));

        // Chatiment contre un oni : 2,5 points par niveau ; Aura de feu : la cible brule.
        let (mut srv, c) = lab();
        let mut katana = Stack::new(items::tool_id(items::SWORD, 2), 1);
        katana.ench = e::Ench::NONE.with(e::SMITE, 4).with(e::FIRE_ASPECT, 2);
        let _rx = player(&mut srv, c, katana);
        srv.time = 0.75;
        let oni = target(&mut srv, c, 0.0, 2.0, mk::SKELETON);
        rest(&mut srv, 2.0);
        srv.attack(1, oni);
        let plain = items::weapon(Some(katana.id)).dmg;
        assert!((100.0 - hp(&srv, oni) - (plain + 10.0)).abs() < 1e-6, "{}", 100.0 - hp(&srv, oni));
        assert_eq!(srv.mobs.iter().find(|m| m.id == oni).unwrap().fire, 160);
        let before = hp(&srv, oni);
        for _ in 0..41 {
            srv.tick_mobs();
        }
        assert!(hp(&srv, oni) <= before - 2.0, "il brule : {} -> {}", before, hp(&srv, oni));
        // Fleau des arthropodes : la tsuchigumo ralentit.
        let mut axe = Stack::new(items::tool_id(items::AXE, 2), 1);
        axe.ench = e::Ench::NONE.with(e::BANE_OF_ARTHROPODS, 3);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(axe);
        let spider = target(&mut srv, c, 1.5, 1.5, mk::SPIDER);
        rest(&mut srv, 2.0);
        srv.attack(1, spider);
        assert!(srv.mobs.iter().find(|m| m.id == spider).unwrap().fx.amp(shared::effects::SLOWNESS) == Some(3));
    }

    #[test]
    fn breach_pierces_armor() {
        use shared::ench as e;
        let hit_with = |ench: e::Ench| {
            let (mut srv, c) = lab();
            srv.pvp = true;
            let mut club = Stack::new(items::TETSUBO, 1);
            club.ench = ench;
            let _a = player(&mut srv, c, club);
            let _b = rival(&mut srv, c, 2, 0.0, 1.5, None);
            srv.clients.get_mut(&2).unwrap().armor = [0, 1, 2, 3].map(|s| Some(Stack::new(items::armor_id(s, 4), 1)));
            rest(&mut srv, 2.0);
            srv.on_msg(1, ClientMsg::Hit { id: 2, sprint: false });
            20.0 - srv.clients[&2].hp
        };
        let (plain, pierced) = (hit_with(e::Ench::NONE), hit_with(e::Ench::NONE.with(e::BREACH, 4)));
        assert!(pierced > plain * 1.5, "{plain} puis {pierced}");
    }

    #[test]
    fn bow_and_spear_enchantments() {
        use shared::ench as e;
        // Flamme : la fleche met le feu ; Frappe : elle repousse plus loin.
        let (mut srv, c) = lab();
        let mut bow = Stack::new(items::YUMI, 1);
        bow.ench = e::Ench::NONE.with(e::FLAME, 1).with(e::PUNCH, 2);
        let _rx = player(&mut srv, c, bow);
        srv.clients.get_mut(&1).unwrap().inv[1] = Some(Stack::new(items::ARROW, 4));
        srv.time = 0.75;
        let cow = target(&mut srv, c, 0.0, 6.0, mk::COW);
        rest(&mut srv, 2.0);
        srv.clients.get_mut(&1).unwrap().pitch = -0.02;
        srv.shoot(1, 1.0);
        for _ in 0..20 {
            srv.tick_projs();
        }
        let m = srv.mobs.iter().find(|m| m.id == cow).unwrap();
        assert_eq!(m.fire, 100, "la fleche enflammee met le feu");
        assert!(m.vel.z > 20.0, "Frappe II : {}", m.vel.z);
        // Loyaute : la lance revient dans la main de son lanceur.
        let (mut srv, c) = lab();
        let mut yari = Stack::new(items::YARI, 1);
        yari.ench = e::Ench::NONE.with(e::LOYALTY, 3);
        let _rx = player(&mut srv, c, yari);
        rest(&mut srv, 2.0);
        srv.clients.get_mut(&1).unwrap().pitch = 0.3;
        srv.shoot(1, 1.0);
        assert!(srv.clients[&1].inv.iter().all(|s| s.is_none_or(|s| s.id != items::YARI)), "elle est partie");
        for _ in 0..200 {
            srv.tick_projs();
        }
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == items::YARI), "elle est revenue");
        assert!(srv.drops.is_empty());
        // Impulsion : au sec, rien ; dans l'eau, le porteur s'envole et la lance reste en main.
        let (mut srv, c) = lab();
        let mut trident = Stack::new(items::YARI, 1);
        trident.ench = e::Ench::NONE.with(e::RIPTIDE, 3);
        let rx = player(&mut srv, c, trident);
        rest(&mut srv, 2.0);
        srv.shoot(1, 1.0);
        assert!(srv.projs.is_empty() && srv.clients[&1].inv[0].is_some());
        srv.world.set([c[0], c[1], c[2]], WATER, 0);
        srv.shoot(1, 1.0);
        let knock = rx.try_iter().find_map(|m| if let ServerMsg::Knock { vel } = m { Some(Vec3::from(vel)) } else { None }).expect("emporte");
        assert!((knock.length() - 60.0).abs() < 1e-6, "3 x (1 + 3) / 4 blocs par tick : {}", knock.length());
        assert!(srv.clients[&1].inv[0].is_some());
    }

    #[test]
    fn frost_walker_freezes_water_that_melts_back() {
        use shared::ench as e;
        let (mut srv, c) = lab();
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([c[0] + dx, c[1] - 1, c[2] + dz], WATER, 0);
            }
        }
        srv.world.set([c[0], c[1] - 1, c[2]], STONE, 0);
        srv.world.updates.clear();
        let _rx = player(&mut srv, c, Stack::new(items::STICK, 1));
        let mut boots = Stack::new(items::armor_id(3, 2), 1);
        boots.ench = e::Ench::NONE.with(e::FROST_WALKER, 2);
        srv.clients.get_mut(&1).unwrap().armor[3] = Some(boots);
        srv.frost_walk();
        let iced = |srv: &Server| (-4..=4).flat_map(|dz| (-4..=4).map(move |dx| (dx, dz))).filter(|(dx, dz)| srv.world.get([c[0] + dx, c[1] - 1, c[2] + dz]).map(|x| x.0) == Some(ICE)).count();
        // Rayon 4 (2 + niveau) : les cases du disque, sauf celle de pierre.
        let disk = (-4..=4i32).flat_map(|dz| (-4..=4i32).map(move |dx| (dx, dz))).filter(|(dx, dz)| dx * dx + dz * dz <= 16).count() - 1;
        assert_eq!(iced(&srv), disk);
        // Sans le joueur, la glace givree fond.
        srv.clients.get_mut(&1).unwrap().armor[3] = None;
        srv.run_updates(2400);
        assert_eq!(iced(&srv), 0, "toute la glace a fondu");
    }

    #[test]
    fn luck_of_the_sea_brings_more_treasure() {
        let treasures = |luck: i32| {
            let mut rng = shared::util::Rng::new(9);
            (0..20_000).filter(|_| {
                let st = crate::farm::fishing_loot(&mut rng, luck);
                matches!(st.id, items::GOLD_INGOT | items::PEARL | items::DIAMOND | items::MAKIMONO | items::SADDLE | items::NAFUDA) || !st.ench.is_empty()
            }).count() as f64 / 20_000.0
        };
        let (none, three) = (treasures(0), treasures(3));
        assert!((none - 0.05).abs() < 0.01 && (three - 11.0 / 97.0).abs() < 0.015, "{none} puis {three}");
        // Affinite aquatique : la tete sous l'eau ne ralentit plus.
        assert_eq!(items::dig_factor(1.0, true, false), 1.0);
        assert_eq!(items::dig_factor(1.0, true, true), 0.2);
    }

    #[test]
    fn enchanted_tools_mine_faster_and_richer() {
        use shared::ench as e;
        let pick = Some(items::tool_id(items::PICK, 2));
        let (slow, fast) = (items::break_time_with(STONE, pick, 0).unwrap(), items::break_time_with(STONE, pick, 5).unwrap());
        assert!(fast < slow / 4.0, "{fast} contre {slow}");
        assert_eq!(items::break_time_with(STONE, None, 5), items::break_time(STONE, None), "sans le bon outil, l'efficacite ne sert pas");
        let mut rng = shared::util::Rng::new(3);
        assert_eq!(items::drops_with(DIAMOND_ORE, 0, &mut rng, e::Ench::NONE.with(e::SILK_TOUCH, 1)), vec![Stack::new(DIAMOND_ORE as shared::items::Id, 1)]);
        let rich: u32 = (0..200).map(|_| items::drops_with(DIAMOND_ORE, 0, &mut rng, e::Ench::NONE.with(e::FORTUNE, 3)).iter().map(|s| s.n as u32).sum::<u32>()).sum();
        let poor: u32 = (0..200).map(|_| items::drops(DIAMOND_ORE, 0, &mut rng).iter().map(|s| s.n as u32).sum::<u32>()).sum();
        assert!(rich as f64 > poor as f64 * 1.7, "{rich} contre {poor}");
    }

    #[test]
    fn skins_reach_the_other_players() {
        let (mut srv, c) = lab();
        let rx1 = player(&mut srv, c, Stack::new(items::STICK, 1));
        let rx2 = rival(&mut srv, c, 2, 0.0, 2.0, None);
        let png = [b"\x89PNG\r\n\x1a\n".as_slice(), &[7u8; 200]].concat();
        srv.on_msg(1, ClientMsg::Skin { data: png.clone() });
        // L'autre joueur le recoit ; celui qui l'envoie, non.
        assert!(rx2.try_iter().any(|m| matches!(m, ServerMsg::PlayerSkin { id: 1, data } if data == png)));
        assert!(!rx1.try_iter().any(|m| matches!(m, ServerMsg::PlayerSkin { .. })));
        assert_eq!(srv.clients[&1].skin.as_deref(), Some(png.as_slice()));
        // Ce qui n'est pas une image, ou qui est trop gros, est ignore.
        srv.on_msg(2, ClientMsg::Skin { data: b"pas une image".to_vec() });
        srv.on_msg(2, ClientMsg::Skin { data: [b"\x89PNG".as_slice(), &vec![0u8; shared::proto::MAX_SKIN]].concat() });
        assert!(srv.clients[&2].skin.is_none());
        assert!(!rx1.try_iter().any(|m| matches!(m, ServerMsg::PlayerSkin { .. })));
    }

    #[test]
    fn mining_wear_and_repair() {
        let (mut srv, c) = lab();
        let katana = items::tool_id(items::SWORD, 2);
        let _rx = player(&mut srv, c, Stack::new(katana, 1));
        // Miner avec une arme l'abime deux fois plus qu'avec le bon outil.
        let block = [c[0], c[1] - 1, c[2] + 1];
        srv.clients.get_mut(&1).unwrap().last_dig = Instant::now() - Duration::from_secs(60);
        srv.dig(1, block);
        assert_eq!(srv.world.get(block).map(|x| x.0), Some(AIR));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(katana) - 2));
        let pick = items::tool_id(items::PICK, 2);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(pick, 1));
        let block = [c[0] + 1, c[1] - 1, c[2]];
        srv.clients.get_mut(&1).unwrap().last_dig = Instant::now() - Duration::from_secs(60);
        srv.dig(1, block);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.dur), Some(items::max_dur(pick) - 1));
    }
}

#[cfg(test)]
mod lancers_tests {
    use super::*;
    use shared::blocks::STONE;
    use shared::mobs as mk;
    use std::sync::mpsc;

    /// Une dalle de pierre en altitude ; le joueur au centre, regardant vers +Z, un peu vers le bas.
    fn lab(item: shared::items::Id, n: u8) -> (Server, mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(7, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -20..=20 {
            for dx in -20..=20 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=10 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.spawning = false;
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [8.5, 301.0, 8.5]);
        c.ready = true;
        c.pitch = -0.3;
        c.inv[0] = Some(Stack::new(item, n));
        srv.clients.insert(1, c);
        (srv, rx)
    }

    fn fly(srv: &mut Server, ticks: usize) {
        for _ in 0..ticks {
            srv.tick_projs();
        }
    }

    #[test]
    fn snowballs_eggs_and_xp_bottles() {
        let (mut srv, _rx) = lab(items::SNOWBALL, 16);
        srv.shoot(1, 0.0);
        assert_eq!(srv.projs.len(), 1);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(15));
        assert!((srv.projs[0].vel.length() - 30.0).abs() < 1.0, "1,5 bloc par tick");
        fly(&mut srv, 60);
        assert!(srv.projs.is_empty() && srv.drops.is_empty(), "la boule de neige s'ecrase sans rien laisser");
        // Une boule de neige blesse le wanyudo de 3 points.
        srv.spawn_mob(mk::BRAISIER, Vec3::new(8.5, 301.0, 12.5), 0.0, 20.0);
        srv.clients.get_mut(&1).unwrap().pitch = 0.0;
        srv.shoot(1, 0.0);
        fly(&mut srv, 20);
        assert_eq!(srv.mobs[0].hp, 17.0);
        // La fiole d'experience : 3 a 11 points.
        let (mut srv, _rx) = lab(items::XP_BOTTLE, 1);
        srv.shoot(1, 0.0);
        fly(&mut srv, 60);
        let xp: u32 = srv.world.orbs.iter().map(|o| o.value).sum();
        assert!((3..=11).contains(&xp), "{xp} points");
        // Des oeufs : de temps en temps, un petit.
        let (mut srv, _rx) = lab(items::EGG, 16);
        for _ in 0..16 {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::EGG, 16));
            srv.shoot(1, 0.0);
            fly(&mut srv, 60);
        }
        assert!(srv.mobs.iter().all(|m| m.kind == mk::CHICKEN && m.age < 0.0));
    }

    #[test]
    fn pearls_carry_their_thrower() {
        let (mut srv, _rx) = lab(items::PEARL, 2);
        srv.shoot(1, 0.0);
        srv.shoot(1, 0.0);
        assert_eq!(srv.projs.len(), 1, "une seconde entre deux perles");
        fly(&mut srv, 60);
        let p = Vec3::from(srv.clients[&1].pos);
        assert!(p.z > 11.0, "transporte au point de chute : {p:?}");
        assert_eq!(srv.clients[&1].hp, 15.0, "5 points de choc");
    }
}

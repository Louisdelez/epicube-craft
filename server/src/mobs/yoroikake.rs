//! Le yoroi-kake, le porte-armure (D16l ; les regles dans `shared::yoroikake`) : le poser, l'habiller, le
//! deshabiller, le briser ; il tombe et brule.
use super::*;
use shared::yoroikake as yk;

/// Le son (`sound::YOROI_KAKE`) : pose (0), tressaille (1), se brise (2), prend ou rend une piece (3).
pub const S_PLACE: u8 = 0;
pub const S_HIT: u8 = 1;
pub const S_BREAK: u8 = 2;
pub const S_EQUIP: u8 = 3;

/// G23 : son allure (bras, petit, socle, invisible, cases bloquees, pose), sa main gauche, et ce qu'en savent les
/// joueurs.
#[derive(Clone, Debug, Default)]
pub(crate) struct Stand {
    pub(crate) look: yk::Look,
    pub(crate) off: Option<Stack>,
    pub(crate) shown: Option<(u8, [[i16; 3]; 6], shared::items::Id)>,
}

/// Son allure, telle que la voient les joueurs.
fn shown(m: &Mob) -> (u8, [[i16; 3]; 6], shared::items::Id) {
    let s = m.stand.as_deref().cloned().unwrap_or_default();
    (s.look.flags, s.look.shown_pose(), s.off.map_or(0, |st| st.id))
}

/// Ce qu'un nouveau venu doit savoir de son allure, si elle n'est pas celle de depart.
pub(crate) fn stand_msg(m: &Mob) -> Option<ServerMsg> {
    let (flags, pose, off) = shown(m);
    (m.kind == mk::YOROI_KAKE && (flags != 0 || off != 0 || pose != yk::Look::default().shown_pose())).then_some(ServerMsg::Yoroi { id: m.id, flags, pose, off })
}

/// Ses drapeaux.
pub(crate) fn flags(m: &Mob) -> u8 {
    m.stand.as_ref().map_or(0, |s| s.look.flags)
}

/// La piece qu'il porte a cette case d'armure, ou ce que tient cette main.
fn piece(m: &mut Mob, slot: u8) -> &mut Option<Stack> {
    match slot {
        items::HEAD => &mut m.head,
        yk::MAIN => &mut m.hand,
        yk::OFF => &mut m.stand.get_or_insert_with(Default::default).off,
        s => &mut m.wear[(s as usize - 1).min(2)],
    }
}

/// Tout ce qu'il porte et tient.
fn all_gear(m: &mut Mob) -> Vec<Stack> {
    let off = m.stand.as_mut().and_then(|s| s.off.take());
    [m.head.take(), m.wear[0].take(), m.wear[1].take(), m.wear[2].take(), m.hand.take(), off].into_iter().flatten().collect()
}

impl Server {
    /// Le yoroi-kake tenu, pose sur la face visee (ArmorStandItem.useOn) : faux si ce n'est pas l'objet, si l'on vise
    /// le dessous d'un bloc, ou si la place n'est pas libre sur deux blocs de haut.
    pub(crate) fn place_yoroi(&mut self, id: u32, pos: [i32; 3], place: [i32; 3]) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let Some(st) = c.inv[c.sel].filter(|st| st.id == yk::YOROI_KAKE) else { return false };
        if place[1] < pos[1] {
            return false;
        }
        let at = Vec3::new(place[0] as f64 + 0.5, place[1] as f64, place[2] as f64 + 0.5);
        if overlaps(&self.world, at, yk::HALF, yk::HEIGHT) {
            return false;
        }
        let near = |p: Vec3, hw: f64, h: f64| (p.x - at.x).abs() < hw + yk::HALF && (p.z - at.z).abs() < hw + yk::HALF && p.y < at.y + yk::HEIGHT && p.y + h > at.y;
        if self.mobs.iter().any(|m| m.hp > 0.0 && !mk::spectral(m.kind) && { let (hw, h) = m.dims(); near(m.pos, hw, h) }) {
            return false;
        }
        if self.clients.values().any(|o| !o.dead && near(Vec3::from(o.pos), 0.3, 1.8)) {
            return false;
        }
        let (yaw, creative) = (yk::placed_yaw(c.yaw), c.mode == shared::rules::CREATIVE);
        if let Some(c) = self.clients.get_mut(&id) {
            if !creative {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
        }
        let mob = self.next_drop;
        self.spawn_mob(mk::YOROI_KAKE, at, 0.0, yk::HP);
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
            m.yaw = yaw;
            m.sent_yaw = yaw;
        }
        self.sound(place, shared::proto::sound::YOROI_KAKE, S_PLACE);
        true
    }

    /// Un clic droit sur le yoroi-kake (ArmorStand.interactAt) : la piece tenue s'y pose, ou la main vide reprend la
    /// piece visee. Faux si le geste ne le concerne pas (l'objet tenu ne se porte pas).
    pub(crate) fn yoroi_use(&mut self, id: u32, mob_id: u32) -> bool {
        let Some(m) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::YOROI_KAKE && m.hp > 0.0) else { return false };
        let Some(c) = self.clients.get(&id) else { return false };
        if c.mode == shared::rules::SPECTATOR || !shared::rules::builds(c.mode) {
            return false;
        }
        let held = c.inv[c.sel];
        let creative = c.mode == shared::rules::CREATIVE;
        let look = m.stand.as_ref().map(|s| s.look).unwrap_or_default();
        let worn = [m.head, m.wear[0], m.wear[1], m.wear[2], m.hand, m.stand.as_ref().and_then(|s| s.off)];
        // G23 : une case bloquee (DisabledSlots), ou une main sans bras, ne se touche pas (ArmorStand.isDisabled).
        let disabled = |s: u8| look.disabled & (1 << yk::filter_bit(s)) != 0 || (s >= yk::MAIN && look.flags & yk::ARMS == 0);
        // Ce que tient le joueur va a sa case : une piece d'armure, sinon la main droite (s'il a des bras).
        let own = held.map_or(yk::MAIN, |st| yk::slot_for(st.id).unwrap_or(yk::MAIN));
        let slot = match held {
            Some(_) => {
                if disabled(own) {
                    return false;
                }
                own
            }
            None => {
                let dir = Vec3::new(c.yaw.sin() * c.pitch.cos(), c.pitch.sin(), c.yaw.cos() * c.pitch.cos());
                let Some(y) = yk::hit_height_sized(m.pos.to_array(), c.eye().to_array(), dir.to_array(), m.dims()) else { return false };
                let clicked = yk::clicked(y, look.flags & yk::SMALL != 0, worn.map(|s| s.is_some()));
                let s = if disabled(clicked) { own } else { clicked };
                if worn[s as usize].is_none() {
                    return false;
                }
                s
            }
        };
        // On n'y reprend rien (+ 8), on n'y pose rien (+ 16).
        let inside = worn[slot as usize];
        if (inside.is_some() && look.disabled & (1 << (yk::filter_bit(slot) + 8)) != 0) || (inside.is_none() && look.disabled & (1 << (yk::filter_bit(slot) + 16)) != 0) {
            return true;
        }
        let at = cell(m.pos);
        // ArmorStand.swapItem : le creatif pose une copie dans une case vide ; une pile ne s'y pose qu'a un exemplaire,
        // dans une case vide ; sinon la main et la case s'echangent.
        let (stand, hand) = match held {
            Some(st) if creative && inside.is_none() => (Some(Stack { n: 1, ..st }), Some(st)),
            Some(st) if st.n > 1 => {
                if inside.is_some() {
                    return true;
                }
                (Some(Stack { n: 1, ..st }), Some(Stack { n: st.n - 1, ..st }))
            }
            _ => (held, inside),
        };
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
            *piece(m, slot) = stand;
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.inv[c.sel] = hand;
            c.inv_dirty = true;
        }
        self.sound(at, shared::proto::sound::YOROI_KAKE, S_EQUIP);
        true
    }

    /// Un coup de joueur (ArmorStand.hurtServer) : en creatif il se brise sans rien rendre que son armure ; sinon il
    /// tressaille, et se brise si le coup precedent date de moins de cinq ticks.
    pub(crate) fn yoroi_hit(&mut self, id: u32, mob_id: u32) {
        let Some(c) = self.clients.get(&id) else { return };
        if !shared::rules::builds(c.mode) {
            return;
        }
        let (eye, creative) = (c.eye(), c.mode == shared::rules::CREATIVE);
        let now = self.world.rt;
        // G23 : l'invisible ne se brise pas (ArmorStand.hurtServer).
        let Some((pos, last)) = self.mobs.iter().find(|m| m.id == mob_id && m.kind == mk::YOROI_KAKE && m.hp > 0.0 && flags(m) & yk::INVISIBLE == 0).map(|m| (m.pos, m.timer)) else { return };
        if eye.distance(pos + Vec3::Y) > 6.0 {
            return;
        }
        if let Some(c) = self.clients.get_mut(&id) {
            c.last_hit = Instant::now();
        }
        if creative {
            return self.yoroi_break(mob_id, false, false);
        }
        let last = last.max(0.0) as u64;
        if last > 0 && last <= now && now - last <= yk::DOUBLE_HIT {
            return self.yoroi_break(mob_id, true, true);
        }
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id) {
            m.timer = now as f64;
        }
        let at = cell(pos);
        self.broadcast(ServerMsg::MobHurt { id: mob_id }, None);
        self.sound(at, shared::proto::sound::YOROI_KAKE, S_HIT);
    }

    /// Il se brise : son armure tombe (ArmorStand.brokenByAnything) ; brise par un joueur ou une fleche, l'objet aussi
    /// (brokenByPlayer) ; en creatif, rien que l'armure.
    pub(crate) fn yoroi_break(&mut self, mob_id: u32, item: bool, armor: bool) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob_id && m.kind == mk::YOROI_KAKE && !m.dead) else { return };
        m.dead = true;
        m.hp = 0.0;
        let worn = all_gear(m);
        let at = cell(m.pos);
        let drops = self.game.on(shared::gamerules::BLOCK_DROPS);
        if item && drops {
            self.drop_at_block(at, Stack::new(yk::YOROI_KAKE, 1));
        }
        if armor || !item {
            for st in worn {
                self.drop_at_block([at[0], at[1] + 1, at[2]], st);
            }
        }
        self.sound(at, shared::proto::sound::YOROI_KAKE, S_BREAK);
    }

    /// EPICUBE_DEMO=yoroi-kake : une rangee de yoroi-kake, du nu au tout de tamahagane ; un coffre d'armures.
    pub(crate) fn demo_yoroi_kake(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for dx in -7..=7 {
            for dz in -2..=7 {
                self.world.ensure(((o[0] + dx) >> 4, (o[2] + dz) >> 4));
                self.world.set([o[0] + dx, o[1] - 1, o[2] + dz], blocks::PLANKS, 0);
                for y in 0..4 {
                    self.world.set([o[0] + dx, o[1] + y, o[2] + dz], AIR, 0);
                }
            }
        }
        // Tournes vers le joueur (au sud du spawn, ils regardent le nord).
        let face = yk::placed_yaw(0.0);
        let suits: [[Option<items::Id>; 4]; 5] = [
            [None; 4],
            [Some(items::armor_id(items::HEAD, 0)), Some(items::armor_id(items::BODY, 0)), None, None],
            [Some(items::armor_id(items::HEAD, 2)), Some(items::armor_id(items::BODY, 2)), Some(items::armor_id(items::LEGS, 2)), Some(items::armor_id(items::FEET, 2))],
            [Some(shared::blocks::CARVED_KABOCHA as items::Id), Some(items::armor_id(items::BODY, 4)), Some(items::armor_id(items::LEGS, 4)), None],
            [Some(items::armor_id(items::HEAD, 5)), Some(items::armor_id(items::BODY, 5)), Some(items::armor_id(items::LEGS, 5)), Some(items::armor_id(items::FEET, 5))],
        ];
        for (k, suit) in suits.iter().enumerate() {
            let at = Vec3::new(o[0] as f64 - 4.0 + 2.0 * k as f64 + 0.5, o[1] as f64, o[2] as f64 + 4.5);
            let mob = self.next_drop;
            self.spawn_mob(mk::YOROI_KAKE, at, 0.0, yk::HP);
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob) {
                m.yaw = face;
                m.sent_yaw = face;
                for (slot, id) in suit.iter().enumerate() {
                    *piece(m, slot as u8) = id.map(|id| Stack::new(id, 1));
                }
                // G23 : bras, poses, petite taille et socle ote, pour voir l'allure.
                let mut look = yk::Look::default();
                match k {
                    1 => {
                        look.flags = yk::ARMS;
                        look.pose[2] = [-110.0, 0.0, -10.0];
                        look.pose[0] = [-15.0, 20.0, 0.0];
                        *piece(m, yk::MAIN) = Some(Stack::new(items::tool_id(items::SWORD, 2), 1));
                    }
                    2 => look.flags = yk::SMALL | yk::ARMS,
                    3 => {
                        look.flags = yk::ARMS | yk::NO_PLATE;
                        look.pose[3] = [-90.0, 30.0, 0.0];
                        look.pose[4] = [-30.0, 0.0, 0.0];
                        look.pose[5] = [20.0, 0.0, 0.0];
                        look.pose[2] = [-60.0, 0.0, 0.0];
                        *piece(m, yk::OFF) = Some(Stack::new(shared::blocks::TORCH as items::Id, 1));
                    }
                    _ => {}
                }
                if let Some(st) = m.stand.as_mut() {
                    st.look = look;
                } else {
                    m.stand = Some(Box::new(Stand { look, off: None, shown: None }));
                }
            }
        }
        let chest = [o[0] + 6, o[1], o[2] + 4];
        self.world.set(chest, blocks::CHEST, 2);
        let mut slots: Vec<Slot> = vec![Some(Stack::new(yk::YOROI_KAKE, 16))];
        slots.extend((0..4u8).map(|s| Some(Stack::new(items::armor_id(s, 3), 1))));
        slots.resize(27, None);
        self.world.chests.insert(chest, slots);
        self.time = 6000.0 / 24000.0;
    }
}

impl crate::tour::Tour<'_> {
    /// Un tick du yoroi-kake : il tombe, glisse a peine, brule ; le vide l'emporte.
    pub(super) fn yoroi_step(&mut self, m: &mut Mob, acts: &mut Vec<Act>) {
        if m.pos.y < shared::terre::sous_tout(self.srv.dim, 64.0) {
            m.dead = true;
            return;
        }
        let c = cell(m.pos);
        let body = self.srv.world.get(c).map_or(AIR, |x| x.0);
        let wet = body == WATER;
        m.vel.x *= 0.5;
        m.vel.z *= 0.5;
        m.vel.y = if wet { (m.vel.y - 4.0 * DT).max(-2.0) } else { (m.vel.y - shared::physics::G * DT).max(-50.0) };
        let (hw, h) = m.dims();
        let r = move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        m.on_ground = r.on_ground;
        // Le feu et la lave l'allument, puis le blessent (ArmorStand.hurtServer : IGNITES, BURNS) ; l'eau et la pluie
        // l'eteignent.
        if matches!(body, FIRE | LAVA) {
            if m.fire > 0 {
                m.hp -= yk::IN_FIRE;
            }
            m.fire = m.fire.max(100);
        }
        if m.fire > 0 {
            m.fire -= 1;
            if wet || self.precip_at(c) == crate::meteo::Precip::Rain {
                m.fire = 0;
            } else if m.fire % 20 == 0 && m.hp > yk::DIES_BELOW {
                m.hp -= yk::BURN;
                acts.push(Act::Send(ServerMsg::MobHurt { id: m.id }));
            }
        }
        if m.hp <= yk::DIES_BELOW {
            // Il se consume : son armure tombe, pas l'objet.
            m.dead = true;
            for st in all_gear(m) {
                acts.push(Act::Drop(m.pos + Vec3::Y * 1.2, st));
            }
            acts.push(Act::Send(ServerMsg::Sound { pos: c, kind: shared::proto::sound::YOROI_KAKE, pitch: S_BREAK }));
            return;
        }
        // Ce qu'il porte, aux joueurs, quand cela change.
        let gear = (m.hand.map_or(0, |st| st.id), m.head.map_or(0, |st| st.id), m.wear.map(|w| w.map_or(0, |st| st.id)));
        if gear != m.shown_gear {
            m.shown_gear = gear;
            acts.push(Act::Send(ServerMsg::MobGear { id: m.id, hand: gear.0, head: gear.1, wear: gear.2 }));
        }
        // G23 : son allure, quand elle change.
        let look = shown(m);
        if m.stand.as_ref().map_or(look != (0, yk::Look::default().shown_pose(), 0), |s| s.shown != Some(look)) {
            m.stand.get_or_insert_with(Default::default).shown = Some(look);
            acts.push(Act::Send(ServerMsg::Yoroi { id: m.id, flags: look.0, pose: look.1, off: look.2 }));
        }
        super::trims_change(m, acts);
        super::tints_change(m, None, acts);
        if m.pos.distance_squared(m.sent) > 0.0009 || (m.yaw - m.sent_yaw).abs() > 0.02 {
            m.sent = m.pos;
            m.sent_yaw = m.yaw;
            acts.push(Act::Send(ServerMsg::MobPos { id: m.id, pos: m.pos.to_array(), yaw: m.yaw }));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16l : pose, il regarde qui le pose ; une piece d'armure s'y pose et la main vide la reprend ; un baton n'y
    /// va pas ; un coup le fait tressaillir, deux le brisent (l'objet et l'armure tombent) ; le creatif le brise d'un
    /// coup ; la fleche le brise ; le feu le consume ; il tombe.
    #[test]
    fn the_yoroi_kake_wears_and_breaks_like_an_armor_stand() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
                for dy in 0..4 {
                    srv.world.set([x, y + dy, z], AIR, 0);
                }
            }
        }
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 5.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.yaw = 0.0;
        c.pitch = 0.0;
        c.inv[0] = Some(Stack::new(yk::YOROI_KAKE, 4));
        let helm = items::armor_id(items::HEAD, 2);
        c.inv[1] = Some(Stack::new(helm, 1));
        c.inv[2] = Some(Stack::new(items::STICK, 5));
        srv.clients.insert(1, c);
        // Pose sur le sol, au milieu de la case ; il regarde le joueur.
        let mob = srv.next_drop;
        assert!(!srv.place_yoroi(1, [8, y, 7], [8, y - 1, 7]), "pas sous un bloc");
        assert!(srv.place_yoroi(1, [8, y - 1, 7], [8, y, 7]));
        let m = srv.mobs.iter().find(|m| m.id == mob).unwrap();
        assert_eq!((m.kind, m.pos), (mk::YOROI_KAKE, Vec3::new(8.5, y as f64, 7.5)));
        assert!((m.yaw - std::f64::consts::PI).abs() < 1e-9);
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(3));
        assert!(!srv.place_yoroi(1, [8, y - 1, 7], [8, y, 7]), "la place est prise");
        // Le kabuto s'y pose ; le baton non.
        srv.clients.get_mut(&1).unwrap().sel = 1;
        assert!(srv.yoroi_use(1, mob));
        assert_eq!(srv.mobs.iter().find(|m| m.id == mob).unwrap().head.map(|s| s.id), Some(helm));
        assert_eq!(srv.clients[&1].inv[1], None);
        srv.clients.get_mut(&1).unwrap().sel = 2;
        assert!(!srv.yoroi_use(1, mob));
        // La main vide, le regard a hauteur de tete : il le rend.
        srv.clients.get_mut(&1).unwrap().sel = 5;
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y as f64 + 0.3, 5.5];
        assert!(srv.yoroi_use(1, mob));
        assert_eq!(srv.clients[&1].inv[5].map(|s| s.id), Some(helm));
        assert_eq!(srv.mobs.iter().find(|m| m.id == mob).unwrap().head, None);
        // Il le reprend ; un coup le fait tressaillir ; un second, trois ticks plus tard, le brise.
        srv.clients.get_mut(&1).unwrap().pos = [8.5, y as f64, 5.5];
        assert!(srv.yoroi_use(1, mob));
        srv.world.rt = 1000;
        srv.yoroi_hit(1, mob);
        assert!(!srv.mobs.iter().find(|m| m.id == mob).unwrap().dead);
        srv.world.rt = 1010;
        srv.yoroi_hit(1, mob);
        assert!(!srv.mobs.iter().find(|m| m.id == mob).unwrap().dead, "dix ticks plus tard : un nouveau tressaillement");
        let before = srv.drops.len();
        srv.world.rt = 1013;
        srv.yoroi_hit(1, mob);
        assert!(srv.mobs.iter().find(|m| m.id == mob).unwrap().dead);
        let got: Vec<items::Id> = srv.drops[before..].iter().map(|d| d.stack.id).collect();
        assert!(got.contains(&yk::YOROI_KAKE) && got.contains(&helm));
        // Le creatif : un coup, et rien que l'armure.
        srv.mobs.retain(|m| !m.dead);
        srv.clients.get_mut(&1).unwrap().sel = 0;
        let mob = srv.next_drop;
        assert!(srv.place_yoroi(1, [8, y - 1, 7], [8, y, 7]));
        srv.mobs.iter_mut().find(|m| m.id == mob).unwrap().head = Some(Stack::new(helm, 1));
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::CREATIVE;
        let before = srv.drops.len();
        srv.yoroi_hit(1, mob);
        let got: Vec<items::Id> = srv.drops[before..].iter().map(|d| d.stack.id).collect();
        assert_eq!(got, vec![helm]);
        // Le feu le consume : son armure tombe, pas l'objet.
        srv.mobs.retain(|m| !m.dead);
        srv.clients.get_mut(&1).unwrap().mode = shared::rules::SURVIVAL;
        let mob = srv.next_drop;
        assert!(srv.place_yoroi(1, [10, y - 1, 7], [10, y, 7]));
        srv.mobs.iter_mut().find(|m| m.id == mob).unwrap().wear[2] = Some(Stack::new(items::armor_id(items::FEET, 0), 1));
        srv.world.set([10, y, 7], FIRE, 0);
        let mut acts = Vec::new();
        let mut m = srv.mobs.iter().position(|m| m.id == mob).map(|i| srv.mobs.remove(i)).unwrap();
        for _ in 0..200 {
            srv.en_tour(0, |t| t.yoroi_step(&mut m, &mut acts));
            if m.dead {
                break;
            }
        }
        assert!(m.dead);
        assert!(acts.iter().any(|a| matches!(a, Act::Drop(_, st) if st.id == items::armor_id(items::FEET, 0))));
        assert!(!acts.iter().any(|a| matches!(a, Act::Drop(_, st) if st.id == yk::YOROI_KAKE)));
        // Il tombe.
        srv.world.set([10, y, 7], AIR, 0);
        let mob = srv.next_drop;
        srv.spawn_mob(mk::YOROI_KAKE, Vec3::new(12.5, y as f64 + 3.0, 7.5), 0.0, yk::HP);
        let mut m = srv.mobs.iter().position(|m| m.id == mob).map(|i| srv.mobs.remove(i)).unwrap();
        for _ in 0..60 {
            srv.en_tour(0, |t| t.yoroi_step(&mut m, &mut acts));
        }
        assert!((m.pos.y - y as f64).abs() < 1e-6);
    }

    /// G23 : ses bras (ShowArms) prennent ce qu'on tient ; le petit est moitie moins grand ; les cases bloquees ne se
    /// touchent pas ; l'invisible ne se brise pas ; sa pose et ses mains se lisent, s'ecrivent, se gardent.
    #[test]
    fn the_yoroi_kake_has_arms_poses_and_a_small_size() {
        use crate::ordres::Ent;
        use serde_json::json;
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let y = 200;
        for x in 0..16 {
            for z in 0..16 {
                srv.world.set([x, y - 1, z], blocks::STONE, 0);
                for dy in 0..4 {
                    srv.world.set([x, y + dy, z], AIR, 0);
                }
            }
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, [8.5, y as f64, 5.5]);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        c.inv[0] = Some(Stack::new(items::STICK, 5));
        srv.clients.insert(1, c);
        let mob = srv.next_drop;
        srv.spawn_mob(mk::YOROI_KAKE, Vec3::new(8.5, y as f64, 7.5), 0.0, yk::HP);
        assert!(!srv.yoroi_use(1, mob), "sans bras, il ne tient rien");
        srv.ent_write_pub(Ent::Mob(mob), &json!({"ShowArms": true, "Small": true, "Pose": {"RightArm": [-90.0, 0.0, 0.0], "Head": [0.0, 30.0, 0.0]}})).unwrap();
        let m = srv.mobs.iter().find(|m| m.id == mob).unwrap();
        assert_eq!(m.dims(), (yk::HALF * 0.5, yk::HEIGHT * 0.5));
        let look = m.stand.as_ref().unwrap().look;
        assert_eq!((look.flags, look.pose[3], look.pose[0], look.pose[2]), (yk::ARMS | yk::SMALL, [-90.0, 0.0, 0.0], [0.0, 30.0, 0.0], yk::DEFAULT_POSE[2]));
        // Il prend le baton en main (un seul), et la main vide le reprend.
        assert!(srv.yoroi_use(1, mob));
        assert_eq!(srv.mobs.iter().find(|m| m.id == mob).unwrap().hand.map(|s| (s.id, s.n)), Some((items::STICK, 1)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4));
        srv.clients.get_mut(&1).unwrap().sel = 3;
        srv.clients.get_mut(&1).unwrap().pitch = -0.6;
        assert!(srv.yoroi_use(1, mob));
        assert_eq!(srv.clients[&1].inv[3].map(|s| s.id), Some(items::STICK));
        assert!(srv.mobs.iter().find(|m| m.id == mob).unwrap().hand.is_none());
        // La main droite bloquee (bit 0) : rien n'y va.
        srv.clients.get_mut(&1).unwrap().sel = 0;
        srv.ent_write_pub(Ent::Mob(mob), &json!({"DisabledSlots": 1})).unwrap();
        assert!(!srv.yoroi_use(1, mob));
        // Ses mains, ecrites par donnees ; lues de meme.
        let stick = shared::commands::item_word(items::STICK);
        srv.ent_write_pub(Ent::Mob(mob), &json!({"DisabledSlots": 0, "HandItems": [{"id": stick, "count": 1}, {"id": stick, "count": 2}]})).unwrap();
        let v = srv.ent_data(Ent::Mob(mob));
        assert_eq!((v["ShowArms"].clone(), v["Small"].clone()), (json!(true), json!(true)));
        assert_eq!(v["Pose"]["RightArm"], json!([-90.0, 0.0, 0.0]));
        // Les joueurs voient son allure ; elle se garde.
        srv.tick_mobs();
        assert!(rx.try_iter().any(|msg| matches!(msg, ServerMsg::Yoroi { id, flags, off, .. } if id == mob && flags == yk::ARMS | yk::SMALL && off == items::STICK)));
        let saved = srv.mob_saves().into_iter().find(|s| s.kind == mk::YOROI_KAKE).unwrap();
        srv.mobs.clear();
        srv.restore_mob(saved);
        let m = srv.mobs.iter().find(|m| m.kind == mk::YOROI_KAKE).unwrap();
        assert_eq!((m.hand.map(|s| s.id), m.stand.as_ref().and_then(|s| s.off).map(|s| s.n)), (Some(items::STICK), Some(2)));
        assert_eq!(m.stand.as_ref().unwrap().look.pose[0], [0.0, 30.0, 0.0]);
        // Invisible, il ne se brise pas.
        let id = m.id;
        srv.ent_write_pub(Ent::Mob(id), &json!({"Invisible": true})).unwrap();
        srv.yoroi_hit(1, id);
        srv.world.rt += 2;
        srv.yoroi_hit(1, id);
        assert!(!srv.mobs.iter().find(|m| m.id == id).unwrap().dead);
    }
}

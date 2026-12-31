//! Le lanceur karakuri (le distributeur de Minecraft, DispenseItemBehavior) : au front montant du signal,
//! il prend un objet dans une case tiree au hasard parmi les pleines et s'en sert vers sa face avant :
//! - fleches (enduites comprises) et kunai : tires (1,1 bloc par tick, un peu vers le haut, 6 degres de jeu) ;
//! - fioles eclatantes et de brume : lancees ;
//! - seau d'eau ou de lave : verse dans la case devant (le seau vide reste) ; seau vide : puise une source ;
//! - engrais : comme la poudre d'os sur le bloc devant (rien n'est perdu si rien ne pousse) ;
//! - cisailles : tondent un tanuki devant, ou recoltent une ruche pleine (sans facher les abeilles) ;
//! - tokkuri : puise l'eau devant (une fiole d'eau), ou le miel d'une ruche pleine ;
//! - briquet : allume le bloc devant, ou amorce un explosif ; explosif : pose et amorce ;
//! - armures : enfilees par le joueur qui se tient devant ;
//! - chariot : pose sur le rail devant ;
//! - oeufs : une fois sur huit, un petit ;
//! - le reste : lache devant, comme le distributeur.
//!
//! Le distributeur karakuri (le dropper) lache l'objet, ou le range dans le conteneur qui est devant lui.
//! La tremie a cinq cases ; elle avale d'un coup toute une pile tombee sur elle, remplit un composteur ou
//! un alambic, et vide un composteur plein (l'engrais).
use super::*;
use shared::blocks::*;
use shared::items::{self, add_to, Slot, Stack};
use shared::signal::{self as sg, add};

impl Server {
    /// Ramene un conteneur au nombre de cases de son bloc (les distributeurs et tremies d'avant en avaient 27) :
    /// ce qui ne tient plus se range dans les cases restantes, ou tombe.
    pub(crate) fn fit_container(&mut self, p: [i32; 3], b: B) {
        let n = container_slots(b);
        let Some(v) = self.world.chests.get_mut(&p) else {
            self.world.chests.insert(p, vec![None; n]);
            return;
        };
        if v.len() == n {
            return;
        }
        if v.len() < n {
            v.resize(n, None);
            return;
        }
        let extra: Vec<Stack> = v.drain(n..).flatten().collect();
        let mut spill = Vec::new();
        for st in extra {
            if let Some(left) = add_to(v, st) {
                spill.push(left);
            }
        }
        for st in spill {
            self.drop_at_block([p[0], p[1] + 1, p[2]], st);
        }
    }

    /// Une case pleine tiree au hasard, chacune avec la meme chance (Dispenser.getRandomSlot).
    pub(crate) fn random_slot(&mut self, p: [i32; 3]) -> Option<usize> {
        let slots = self.world.chests.get(&p)?;
        let mut pick = None;
        let mut seen = 1;
        for (i, s) in slots.iter().enumerate() {
            if s.is_some() {
                if self.rng.range(0, seen) == 0 {
                    pick = Some(i);
                }
                seen += 1;
            }
        }
        pick
    }

    /// Le lanceur se sert d'un objet.
    pub(crate) fn dispense(&mut self, pos: [i32; 3], m: u8) {
        self.fit_container(pos, DISPENSER);
        let Some(i) = self.random_slot(pos) else {
            // Rien a lancer : un declic.
            self.sound(pos, shared::proto::sound::BUTTON, 0);
            return;
        };
        let st = self.world.chests[&pos][i].expect("case pleine");
        let d = sg::facing6(m);
        let front = add(pos, d);
        let dv = Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64);
        let mouth = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5) + dv * 0.7;
        // Ce que devient la case : (objet consomme ?, objet qui le remplace dans la case).
        let (used, back): (bool, Option<Stack>) = match st.id {
            items::ARROW | items::TIPPED_ARROW | items::HOTARU_YA | items::KUNAI => {
                let jitter = Vec3::new(self.rng.d() - 0.5, self.rng.d() - 0.5, self.rng.d() - 0.5) * 0.2;
                let vel = (dv + Vec3::Y * 0.1 + jitter).normalize_or_zero() * 22.0;
                if st.id == items::KUNAI {
                    self.spawn_shot(mouth, vel, 3, 4.0, None, Some(Stack { n: 1, ..st }));
                } else {
                    self.spawn_shot(mouth, vel, 0, 2.0, None, Some(Stack { n: 1, ..st }));
                    if st.id == items::TIPPED_ARROW {
                        if let Some(potion) = shared::potion::of(&st) {
                            self.tip_last_proj(potion);
                        }
                    }
                    if st.id == items::HOTARU_YA {
                        self.tip_last_proj(crate::mobs::HOTARU_TIP);
                    }
                }
                (true, None)
            }
            // Le kazedama part droit devant, a 1 bloc par tick, un jeu de 6,7 (WindCharge, DispenseConfig).
            items::KAZEDAMA => {
                let jitter = Vec3::new(self.rng.d() - 0.5, self.rng.d() - 0.5, self.rng.d() - 0.5) * 0.1;
                let vel = (dv + jitter).normalize_or_zero() * 20.0;
                self.spawn_shot(mouth, vel, crate::mobs::kamaitachi::KAZEDAMA, 0.0, None, None);
                (true, None)
            }
            items::SPLASH_POTION | items::LINGERING_POTION => {
                let vel = (dv + Vec3::Y * 0.1).normalize_or_zero() * 10.0;
                self.spawn_shot(mouth, vel, 5, 0.0, None, Some(Stack { n: 1, ..st }));
                (true, None)
            }
            items::WATER_BUCKET | items::LAVA_BUCKET => {
                let ok = self.world.get(front).is_some_and(|(b, fm)| items::replaceable(b) && !is_kelp(b, fm));
                if ok {
                    if !(st.id == items::WATER_BUCKET && shared::terre::chaud(self.dim)) {
                        self.world.set(front, if st.id == items::WATER_BUCKET { WATER } else { LAVA }, 0);
                    }
                    (true, Some(Stack::new(items::BUCKET, 1)))
                } else {
                    self.drop_front(mouth, dv, st);
                    (true, None)
                }
            }
            items::BUCKET => match self.world.get(front) {
                Some((b @ (WATER | LAVA), 0)) if !self.fer_liquide(front) => {
                    self.world.set(front, AIR, 0);
                    (true, Some(Stack::new(if b == WATER { items::WATER_BUCKET } else { items::LAVA_BUCKET }, 1)))
                }
                _ => {
                    self.drop_front(mouth, dv, st);
                    (true, None)
                }
            },
            items::FERTILIZER => {
                let grew = match self.world.get(front) {
                    Some((b, fm)) => self.engraisser(front, b, fm),
                    None => false,
                };
                if grew {
                    self.fertilizer_puffs(front);
                }
                (grew, None)
            }
            items::SHEARS => {
                let sheared = self.shear_in_front(front);
                if sheared {
                    let mut worn = st;
                    worn.dur = worn.dur.saturating_sub(1);
                    (true, (worn.dur > 0).then_some(worn))
                } else {
                    (false, None)
                }
            }
            items::TOKKURI => match self.world.get(front) {
                Some((WATER, _)) => (true, Some(shared::potion::stack(items::POTION, shared::potion::WATER))),
                Some((b @ (BEE_NEST | BEEHIVE), hm)) if honey(hm) >= 5 => {
                    self.world.set(front, b, hive_meta(hm, 0));
                    (true, Some(Stack::new(items::HACHIMITSU, 1)))
                }
                _ => {
                    self.drop_front(mouth, dv, st);
                    (true, None)
                }
            },
            // La fusee part droit devant, en biais, a 0,5 bloc par tick (FireworkRocketEntity, shotAtAngle).
            items::HANABI => {
                let jitter = Vec3::new(self.rng.d() - 0.5, self.rng.d() - 0.5, self.rng.d() - 0.5) * 0.0172;
                let vel = (dv + jitter).normalize_or_zero() * 0.5;
                self.launch_rocket(mouth, vel, st.art, None, None, true);
                (true, None)
            }
            // Le hidama part en petite boule de feu (SmallFireball).
            items::HIDAMA => {
                let jitter = Vec3::new(self.rng.d() - 0.5, self.rng.d() - 0.5, self.rng.d() - 0.5) * 0.1;
                self.spawn_shot(mouth, (dv + jitter).normalize_or_zero() * 10.0, 1, 5.0, None, None);
                self.sound(front, shared::proto::sound::HANABI, 4);
                (true, None)
            }
            items::LIGHTER => {
                // Un feu devant lui, sinon la bougie eteinte qui s'y trouve, sinon l'explosif.
                let lit = if self.world.get(front) == Some((EXPLOSIVE, 0)) {
                    self.prime(front, 4.0);
                    true
                } else {
                    self.ignite(front) || self.light_candle(front)
                };
                let mut worn = st;
                worn.dur = worn.dur.saturating_sub(1);
                if lit {
                    (true, (worn.dur > 0).then_some(worn))
                } else {
                    (false, None)
                }
            }
            x if x == EXPLOSIVE as shared::items::Id => {
                if self.world.get(front).is_some_and(|(b, _)| items::replaceable(b)) {
                    self.world.set(front, EXPLOSIVE, 0);
                    self.prime(front, 4.0);
                } else {
                    self.drop_front(mouth, dv, st);
                }
                (true, None)
            }
            // Un chariot (MinecartDispenseItemBehavior) : sur le rail devant, ou sur celui juste en dessous ; sinon il
            // tombe comme un objet.
            items::CART | items::CHEST_CART | items::HOPPER_CART | items::TNT_CART | items::FURNACE_CART => {
                let rail = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| sg::is_rail(b));
                let below = add(front, [0, -1, 0]);
                let at = if rail(front) {
                    Some(front)
                } else if self.world.get(front).is_some_and(|(b, _)| b == AIR) && rail(below) {
                    Some(below)
                } else {
                    None
                };
                match (at, shared::mobs::vehicle_of_item(st.id)) {
                    (Some(r), Some(kind)) => {
                        let yaw = if d[1] == 0 { dv.x.atan2(dv.z) } else { 0.0 };
                        self.spawn_vehicle(kind, Vec3::new(r[0] as f64 + 0.5, r[1] as f64, r[2] as f64 + 0.5), yaw);
                    }
                    _ => self.drop_front(mouth, dv, st),
                }
                (true, None)
            }
            // La fune (BoatDispenseItemBehavior) : sur l'eau devant, ou au-dessus de l'eau d'en dessous ; sinon
            // elle tombe comme un objet.
            id if items::fune_of(id).is_some() => {
                let water = |q: [i32; 3]| self.world.get(q).is_some_and(|(b, _)| b == WATER);
                let lift = if water(front) {
                    Some(1.0)
                } else if self.world.get(front).is_some_and(|(b, _)| b == AIR) && water(add(front, [0, -1, 0])) {
                    Some(0.0)
                } else {
                    None
                };
                match lift {
                    Some(lift) => {
                        // A 1,25 bloc du centre (1,125 vers le haut ou le bas), un bloc plus haut au-dessus de l'eau.
                        let at = Vec3::new(pos[0] as f64 + 0.5 + dv.x * 1.25, pos[1] as f64 + 0.5 + dv.y * 1.125 + lift, pos[2] as f64 + 0.5 + dv.z * 1.25);
                        let (wood, chest) = items::fune_of(id).unwrap_or((0, false));
                        let kind = if chest { shared::mobs::CHEST_BOAT } else { shared::mobs::BOAT };
                        if let Some(v) = self.spawn_vehicle(kind, at, if d[1] == 0 { dv.x.atan2(dv.z) } else { 0.0 }) {
                            self.set_boat_wood(v, wood);
                        }
                    }
                    None => self.drop_front(mouth, dv, st),
                }
                (true, None)
            }
            // G35 : un jubako se pose devant le lanceur, tourne comme lui, ou vers le haut si le bloc sous la case n'est
            // pas de l'air (ShulkerBoxDispenseBehavior) ; la place prise, il reste dans le lanceur.
            id if shared::jubako::is_item(id) => {
                if self.world.get(front).is_some_and(|(b, _)| items::replaceable(b)) {
                    let below_air = self.world.get(add(front, [0, -1, 0])).is_some_and(|(b, _)| b == AIR);
                    let dir = if below_air { d } else { [0, 1, 0] };
                    let face = sg::DIRS6.iter().position(|x| *x == dir).unwrap_or(2) as u8;
                    self.world.set(front, id as B, shared::jubako::meta(face, false));
                    self.jubako_placed(front, st.art);
                    (true, None)
                } else {
                    (false, None)
                }
            }
            items::EGG | items::AO_TAMAGO | items::CHA_TAMAGO => {
                if self.rng.range(0, 8) == 0 {
                    let n = if self.rng.range(0, 32) == 0 { 4 } else { 1 };
                    let at = Vec3::new(front[0] as f64 + 0.5, front[1] as f64 + 0.1, front[2] as f64 + 0.5);
                    for _ in 0..n {
                        self.hatch(at, st.id);
                    }
                }
                (true, None)
            }
            // G36 : un crane de gashadokuro se pose devant s'il acheve le T d'Orochi, tourne comme le lanceur (vers le
            // haut ou le bas : de face) ; sinon il coiffe (DispenseItemBehavior, WITHER_SKELETON_SKULL).
            x if x == shared::dokuro::GASHA as shared::items::Id && self.world.get(front).is_some_and(|(b, _)| b == AIR) && self.gasha_wakes(front, d) => (true, None),
            _ if items::armor_slot_of(st.id).is_some() && self.dress_in_front(front, st) => (true, None),
            // Un ema d'invocation : sa creature parait devant le lanceur.
            _ if shared::ema::kind_of(st.id).is_some_and(|k| self.ema_dispense(front, k, d[1] > 0)) => (true, None),
            _ => {
                self.drop_front(mouth, dv, st);
                (true, None)
            }
        };
        if !used {
            self.sound(pos, shared::proto::sound::BUTTON, 0);
            return;
        }
        self.sound(pos, shared::proto::sound::DROPPER, 0);
        let slots = self.world.chests.get_mut(&pos).expect("conteneur");
        let left = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
        match (left, back) {
            (None, back) => slots[i] = back,
            (Some(rest), None) => slots[i] = Some(rest),
            (Some(rest), Some(back)) => {
                // Le seau rempli (ou la fiole) cherche une autre case ; sinon il tombe.
                slots[i] = Some(rest);
                if let Some(out) = add_to(slots, back) {
                    self.drop_front(mouth, dv, out);
                }
            }
        }
        self.cont_dirty.insert(pos);
        self.world.signal_dirty = true;
    }

    /// Lache un objet par la bouche, avec un peu d'elan.
    fn drop_front(&mut self, mouth: Vec3, dv: Vec3, st: Stack) {
        let vel = dv * 3.0 + Vec3::new(self.rng.d() - 0.5, 0.6, self.rng.d() - 0.5) * 0.4;
        self.spawn_drop(mouth - Vec3::Y * 0.2, vel, Stack { n: 1, ..st }, 0.3);
    }

    /// Cisailles du lanceur : un tanuki devant, ou une ruche pleine. Vrai si elles ont servi.
    pub(crate) fn shear_in_front(&mut self, front: [i32; 3]) -> bool {
        if let Some((b @ (BEE_NEST | BEEHIVE), hm)) = self.world.get(front) {
            if honey(hm) >= 5 {
                self.world.set(front, b, hive_meta(hm, 0));
                let at = Vec3::new(front[0] as f64 + 0.5, front[1] as f64 + 0.5, front[2] as f64 + 0.5);
                self.spawn_drop(at, Vec3::Y * 2.0, Stack::new(items::MITSURO, 3), 0.4);
                return true;
            }
        }
        let box_min = Vec3::new(front[0] as f64, front[1] as f64, front[2] as f64);
        let roll = self.rng.range(1, 4) as u8;
        let mut cut = None;
        for m in self.mobs.iter_mut() {
            let inside = m.pos.x >= box_min.x - 0.3 && m.pos.x <= box_min.x + 1.3 && m.pos.z >= box_min.z - 0.3 && m.pos.z <= box_min.z + 1.3 && (m.pos.y - box_min.y).abs() < 1.5;
            if let Some(wool) = m.shear_wool().filter(|_| inside) {
                cut = Some((m.pos, wool));
                break;
            }
        }
        if let Some((at, wool)) = cut {
            self.spawn_drop(at + Vec3::Y * 0.6, Vec3::Y * 2.5, Stack::new(wool as shared::items::Id, roll), 0.5);
            return true;
        }
        // G9 : le yuki-daruma y perd sa kabocha sculptee, le doro-bushi ses champignons (Shearable : SnowGolem,
        // Bogged).
        let inside = |m: &crate::mobs::Mob| m.pos.x >= box_min.x - 0.3 && m.pos.x <= box_min.x + 1.3 && m.pos.z >= box_min.z - 0.3 && m.pos.z <= box_min.z + 1.3 && (m.pos.y - box_min.y).abs() < 1.5;
        if let Some(m) = self.mobs.iter_mut().find(|m| m.kind == shared::mobs::YUKI_DARUMA && m.hp > 0.0 && !m.daruma.bare && inside(m)) {
            m.daruma.bare = true;
            m.pet.variant = 1;
            let at = m.pos + Vec3::Y * 1.7;
            self.spawn_drop(at, Vec3::Y * 2.0, Stack::new(blocks::CARVED_KABOCHA as shared::items::Id, 1), 0.5);
            self.sound(front, shared::proto::sound::YUKI_DARUMA, 1);
            return true;
        }
        if let Some(m) = self.mobs.iter_mut().filter(|m| m.kind == shared::mobs::DORO_BUSHI && m.hp > 0.0).find_map(|m| (inside(m) && m.shear_doro()).then_some(m)) {
            let at = m.pos + Vec3::Y * 1.7;
            for _ in 0..2 {
                let b = if self.rng.range(0, 2) == 0 { blocks::SHIITAKE } else { blocks::BENITENGU };
                self.spawn_drop(at, Vec3::Y * 2.5, Stack::new(b as shared::items::Id, 1), 0.5);
            }
            return true;
        }
        false
    }

    /// G36 : le crane pose en `front` eveille-t-il Orochi ? Sinon la case redevient de l'air.
    fn gasha_wakes(&mut self, front: [i32; 3], d: [i32; 3]) -> bool {
        let meta = if d[1] != 0 { 0 } else { shared::dokuro::floor_meta([d[0] as f64, 0.0, d[2] as f64]) };
        self.world.set(front, shared::dokuro::GASHA, meta);
        if self.orochi_summon(front) {
            return true;
        }
        self.world.set(front, AIR, 0);
        false
    }

    /// Une piece d'armure enfilee par le joueur qui se tient devant le lanceur, si sa place est libre.
    fn dress_in_front(&mut self, front: [i32; 3], st: Stack) -> bool {
        let Some(slot) = items::armor_slot_of(st.id) else { return false };
        let dim = self.dim;
        for c in self.clients.values_mut() {
            let p = c.pos;
            let here = [p[0].floor() as i32, p[1].floor() as i32, p[2].floor() as i32];
            let up = [here[0], here[1] + 1, here[2]];
            if c.ready && !c.dead && c.dim == dim && (here == front || up == front) && c.armor[slot as usize].is_none() {
                c.armor[slot as usize] = Some(Stack { n: 1, ..st });
                c.inv_dirty = true;
                return true;
            }
        }
        // G36 : sinon une creature dans la case : le yoroi-kake, ou celle qui ramasse ce qu'elle trouve, si la place
        // est libre ; elle le laissera toujours tomber et ne s'en ira plus (EquipmentDispenseItemBehavior,
        // Mob.canDispenserEquipIntoSlot, setGuaranteedDrop, setPersistenceRequired).
        let k = 1 + slot as usize;
        let cell_lo = Vec3::new(front[0] as f64, front[1] as f64, front[2] as f64);
        let cell_hi = cell_lo + Vec3::ONE;
        for m in self.mobs.iter_mut() {
            let (hw, h) = m.dims();
            let inside = m.pos.x + hw > cell_lo.x && m.pos.x - hw < cell_hi.x && m.pos.z + hw > cell_lo.z && m.pos.z - hw < cell_hi.z && m.pos.y + h > cell_lo.y && m.pos.y < cell_hi.y;
            let wears = m.kind == shared::mobs::YOROI_KAKE || m.loot.can_pick;
            if inside && m.hp > 0.0 && wears && m.gear(k).is_none() {
                m.set_gear(k, Some(Stack { n: 1, ..st }));
                if m.kind != shared::mobs::YOROI_KAKE {
                    m.loot.picked |= 1 << k;
                    m.pet.kept = true;
                }
                return true;
            }
        }
        false
    }

    /// Le distributeur karakuri lache un objet pris au hasard, ou le range dans le conteneur devant lui.
    pub(crate) fn eject(&mut self, pos: [i32; 3], m: u8) {
        self.fit_container(pos, DROPPER);
        let Some(i) = self.random_slot(pos) else {
            self.sound(pos, shared::proto::sound::BUTTON, 0);
            return;
        };
        let d = sg::facing6(m);
        let to = add(pos, d);
        let st = self.world.chests[&pos][i].expect("case pleine");
        let one = Stack { n: 1, ..st };
        let dv = Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64);
        let mouth = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5) + dv * 0.75;
        let into = self.world.get(to).map(|x| x.0);
        if into.is_some_and(blocks::is_store) {
            // Un tansu (double ou non) ou un taru : l'objet y entre directement ; s'il est plein, rien ne bouge.
            for q in crate::rangement::chest_parts(&self.world, to) {
                self.world.chests.entry(q).or_insert_with(|| vec![None; 27]);
            }
            if self.store_add(to, one).is_some() {
                return;
            }
        } else if into == Some(shared::haniwa::HANIWA) {
            // Face a une jarre haniwa, l'objet y entre si elle l'accepte ; sinon rien ne bouge.
            if !self.haniwa_insert(to, one) {
                return;
            }
        } else if into == Some(shared::chikuonki::CHIKUONKI) {
            // Face a un chikuonki, une rekōdo y entre s'il est vide ; sinon rien ne bouge.
            if !self.chikuonki_insert(to, one) {
                return;
            }
        } else if let Some(b) = into.filter(|b| matches!(*b, DROPPER | DISPENSER | HOPPER | ARTISAN)) {
            // Face a un conteneur, l'objet y entre directement ; s'il est plein, rien ne bouge.
            self.fit_container(to, b);
            let dst = self.world.chests.get_mut(&to).expect("conteneur");
            let placed = if b == ARTISAN { artisan_insert(dst, one) } else { add_to(dst, one).is_none() };
            if !placed {
                return;
            }
            self.cont_dirty.insert(to);
        } else {
            self.drop_front(mouth, dv, one);
        }
        if let Some(slots) = self.world.chests.get_mut(&pos) {
            slots[i] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
        }
        self.cont_dirty.insert(pos);
        self.sound(pos, shared::proto::sound::DROPPER, 0);
        self.world.signal_dirty = true;
    }
}

/// La case du milieu de l'artisan karakuri tient son modele : l'objet qu'il refait. Les autres tiennent la matiere.
pub(crate) const MODELE: usize = 4;
/// L'artisan karakuri accepte-t-il cet objet dans la case `k` ? Pas dans celle du modele, ni dans une case condamnee ou pleine ; une case
/// vide, toujours ; une case du meme objet, s'il n'y a pas plus loin une case libre ou moins remplie du meme objet.
pub(crate) fn artisan_accepts(slots: &[Slot], k: usize, st: &Stack) -> bool {
    if k == MODELE {
        return false;
    }
    match slots[k] {
        Some(x) if x.id == items::LOCKED_SLOT => false,
        None => true,
        Some(x) if !items::same(&x, st) || x.n >= items::max_stack(x.id) => false,
        Some(x) => !slots.iter().enumerate().skip(k + 1).any(|(j, o)| j != MODELE && match o {
            None => true,
            Some(y) => items::same(y, st) && y.n < x.n,
        }),
    }
}

/// Range un objet dans l'artisan comme le ferait une tremie. Vrai si c'est fait.
pub(crate) fn artisan_insert(slots: &mut [Slot], st: Stack) -> bool {
    for k in 0..slots.len() {
        if artisan_accepts(slots, k, &st) {
            match &mut slots[k] {
                None => slots[k] = Some(Stack { n: 1, ..st }),
                Some(x) => x.n += 1,
            }
            return true;
        }
    }
    false
}

impl Server {
    /// L'artisan karakuri refait l'objet de sa case du milieu, d'apres son schema, avec la matiere des autres cases ; il l'ejecte par
    /// l'avant (dans un conteneur, sinon au sol), et garde les chutes. Il sait ce que savent les mains, l'etabli, la meule et le metier ; il
    /// bat le fer si un four assez chaud est a cote.
    pub(crate) fn artisan_craft(&mut self, pos: [i32; 3], m: u8) {
        use shared::ateliers as at;
        self.fit_container(pos, ARTISAN);
        let modele = self.world.chests[&pos][MODELE].and_then(|s| shared::modeles::de(s.id));
        let sait = modele.is_some_and(|x| match at::MACHINES[x.machine as usize].bloc {
            shared::blocks::KAJIBA => self.feu_pres(pos) >= at::FORGEABLE,
            b => at::machine(b).is_none_or(|m| m.simple()) || b == shared::apport::ATELIER,
        });
        let mut sac: Vec<Slot> = self.world.chests[&pos].iter().enumerate().map(|(k, s)| s.filter(|x| k != MODELE && x.id != items::LOCKED_SLOT)).collect();
        let Some((x, rendus)) = modele.filter(|_| sait).and_then(|x| Some((x, shared::sortes::payer(&mut sac, x.cout.clone()).ok()?))) else {
            self.sound(pos, shared::proto::sound::BUTTON, 0);
            return;
        };
        let out = Stack::new(x.id, x.n);
        // Un artisan qui fait un artisan, sous les yeux des joueurs du cube de 17 blocs autour (CrafterBlock.dispenseFrom).
        if out.id == ARTISAN as shared::items::Id {
            let c = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5);
            let near: Vec<u32> = self.clients.iter().filter(|(_, p)| p.ready && p.dim == self.dim && (0..3).all(|a| (p.pos[a] - c[a]).abs() <= 8.5)).map(|(id, _)| *id).collect();
            for id in near {
                self.emaki_event(id, shared::emaki::ev::CRAFTER_CRAFTER);
            }
        }
        // Les chutes restent dans l'artisan, reunies ; ce qui n'y tient pas sort avec l'objet.
        let mut rests: Vec<Stack> = Vec::new();
        for mut st in rendus {
            for s in sac.iter_mut() {
                if let Some((reste, entiers)) = s.as_ref().and_then(|a| shared::sortes::reunir(a, &st)) {
                    *s = reste.or(entiers);
                    match reste.and(entiers) {
                        Some(e) => st = e,
                        None => st.n = 0,
                    }
                    break;
                }
            }
            if st.n > 0 {
                match (0..sac.len()).find(|k| artisan_accepts(&sac, *k, &st) && self.world.chests[&pos][*k].is_none_or(|x| x.id != items::LOCKED_SLOT)) {
                    Some(k) => sac[k] = Some(Stack { n: st.n + sac[k].map_or(0, |s| s.n), ..st }),
                    None => rests.push(st),
                }
            }
        }
        if let Some(slots) = self.world.chests.get_mut(&pos) {
            for (k, s) in slots.iter_mut().enumerate().filter(|(k, s)| *k != MODELE && s.is_none_or(|x| x.id != items::LOCKED_SLOT)) {
                *s = sac[k];
            }
        }
        let d = sg::facing6(m);
        let to = add(pos, d);
        let dv = Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64);
        let mouth = Vec3::new(pos[0] as f64 + 0.5, pos[1] as f64 + 0.5, pos[2] as f64 + 0.5) + dv * 0.75;
        for out in std::iter::once(out).chain(rests) {
            let mut left = Some(out);
            if self.world.get(to).is_some_and(|x| blocks::is_store(x.0)) {
                for q in crate::rangement::chest_parts(&self.world, to) {
                    self.world.chests.entry(q).or_insert_with(|| vec![None; 27]);
                }
                left = self.store_add(to, out);
            } else if let Some(b) = self.world.get(to).map(|x| x.0).filter(|b| matches!(*b, DROPPER | DISPENSER | HOPPER)) {
                self.fit_container(to, b);
                left = add_to(self.world.chests.get_mut(&to).expect("conteneur"), out);
                self.cont_dirty.insert(to);
            }
            if let Some(rest) = left {
                let vel = dv * 3.0 + Vec3::new(self.rng.d() - 0.5, 0.6, self.rng.d() - 0.5) * 0.4;
                self.spawn_drop(mouth - Vec3::Y * 0.2, vel, rest, 0.3);
            }
        }
        self.cont_dirty.insert(pos);
        self.world.signal_dirty = true;
        self.sound(pos, shared::proto::sound::DROPPER, 1);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une dalle de pierre en altitude ; le lanceur ou distributeur au centre, tourne vers +X (face 0).
    fn lab(b: B) -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        // (Le lanceur seme : ces essais suivent l'ancienne regle des stades.)
        srv.game.0[shared::gamerules::VRAI_VIVANT] = 0;
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=8 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let p = [8, 301, 8];
        srv.world.set(p, b, 0);
        srv.world.chests.insert(p, vec![None; 9]);
        srv.world.updates.clear();
        (srv, p)
    }

    fn fill(srv: &mut Server, p: [i32; 3], st: Stack) {
        srv.world.chests.get_mut(&p).unwrap()[4] = Some(st);
    }

    /// G35 : le lanceur pose un jubako, son contenu compris, vers le haut sur un sol ; tourne comme lui au-dessus du
    /// vide ; pas de place, il le garde.
    #[test]
    fn dispenser_places_jubako() {
        let (mut srv, p) = lab(DISPENSER);
        let front = [9, 301, 8];
        let mut slots = vec![None; 27];
        slots[0] = Some(Stack::new(items::DIAMOND, 3));
        srv.jubako.insert(77, slots);
        let b = shared::jubako::START;
        fill(&mut srv, p, Stack { art: 77, ..Stack::new(b as shared::items::Id, 1) });
        srv.dispense(p, 0);
        assert_eq!(srv.world.get(front), Some((b, shared::jubako::meta(2, false))), "vers le haut, sur la dalle");
        assert_eq!(srv.world.chests[&front][0].map(|s| (s.id, s.n)), Some((items::DIAMOND, 3)));
        assert!(srv.world.chests[&p][4].is_none());
        // La case prise : il reste dans le lanceur.
        fill(&mut srv, p, Stack::new(b as shared::items::Id, 1));
        srv.dispense(p, 0);
        assert!(srv.world.chests[&p][4].is_some());
        // Au-dessus du vide, tourne comme le lanceur (+X : face 0).
        srv.world.set(front, AIR, 0);
        srv.world.set([9, 300, 8], AIR, 0);
        srv.dispense(p, 0);
        assert_eq!(srv.world.get(front), Some((b, shared::jubako::meta(0, false))));
    }

    /// G36 : le lanceur acheve le T d'Orochi avec un crane de gashadokuro ; sans T, le crane reste ou tombe.
    #[test]
    fn dispenser_wakes_orochi() {
        let (mut srv, p) = lab(DISPENSER);
        srv.rules.difficulty = shared::rules::NORMAL;
        // Le T de sable des ames devant le lanceur, tourne vers +X : la barre en x = 10, le pied en x = 10, z = 8.
        let y = 302;
        srv.world.set([10, 301, 8], SOUL_SAND, 0);
        for z in 7..=9 {
            srv.world.set([10, y, z], SOUL_SAND, 0);
        }
        srv.world.set([10, y + 1, 7], shared::dokuro::GASHA, 0);
        srv.world.set([10, y + 1, 9], shared::dokuro::GASHA, 0);
        // Le lanceur vise la case du dernier crane, en haut du T.
        srv.world.set(p, AIR, 0);
        let q = [9, y + 1, 8];
        srv.world.set(q, DISPENSER, 0);
        srv.world.chests.insert(q, vec![None; 9]);
        let skull = Stack::new(shared::dokuro::GASHA as shared::items::Id, 1);
        srv.world.chests.get_mut(&q).unwrap()[4] = Some(skull);
        srv.dispense(q, 0);
        assert!(srv.mobs.iter().any(|m| m.kind == shared::mobs::OROCHI), "Orochi s'eveille");
        assert!(srv.world.chests[&q][4].is_none());
        // Sans T : le crane n'est pas pose.
        srv.world.chests.get_mut(&q).unwrap()[4] = Some(skull);
        srv.world.set([12, y + 1, 8], STONE, 0);
        srv.dispense(q, 0);
        assert_ne!(srv.world.get([10, y + 1, 8]).map(|x| x.0), Some(shared::dokuro::GASHA));
    }

    /// G36 : le lanceur coiffe et habille le yoroi-kake et la creature qui ramasse, pas les autres.
    #[test]
    fn dispenser_dresses_stands_and_pickers() {
        let (mut srv, p) = lab(DISPENSER);
        let front = Vec3::new(9.5, 301.0, 8.5);
        srv.spawn_mob(shared::mobs::YOROI_KAKE, front, 0.0, 20.0);
        let helmet = Stack::new(items::armor_id(items::HEAD, 2), 1);
        fill(&mut srv, p, helmet);
        srv.dispense(p, 0);
        assert_eq!(srv.mobs.last().unwrap().head.map(|s| s.id), Some(helmet.id));
        assert!(srv.world.chests[&p][4].is_none());
        // Un oni qui ne ramasse pas : rien.
        srv.mobs.clear();
        srv.spawn_mob(shared::mobs::ZOMBIE, front, 0.0, 20.0);
        let n = srv.mobs.len();
        srv.mobs[n - 1].head = None;
        srv.mobs[n - 1].loot.can_pick = false;
        fill(&mut srv, p, helmet);
        srv.dispense(p, 0);
        assert!(srv.mobs[n - 1].head.is_none());
        // Qui ramasse : coiffe, il le gardera et le laissera tomber.
        srv.world.chests.get_mut(&p).unwrap()[4] = Some(helmet);
        srv.mobs[n - 1].loot.can_pick = true;
        srv.dispense(p, 0);
        let m = &srv.mobs[n - 1];
        assert!(m.head.is_some() && m.pet.kept && m.loot.picked & 2 != 0);
    }

    /// Le lanceur charge d'un briquet allume la bougie eteinte devant lui, et le briquet s'use.
    #[test]
    fn dispenser_lights_candles() {
        let (mut srv, p) = lab(DISPENSER);
        let front = [9, 301, 8];
        srv.world.set(front, shared::blocks::ROSOKU, 1);
        let lighter = Stack::new(items::LIGHTER, 1);
        fill(&mut srv, p, lighter);
        srv.dispense(p, 0);
        assert_eq!(srv.world.get(front), Some((shared::blocks::ROSOKU, 1 | shared::blocks::CANDLE_LIT)));
        assert_eq!(srv.world.chests[&p][4].map(|s| s.dur), Some(lighter.dur - 1));
        // Deja allumee : rien a faire, le briquet ne s'use pas.
        srv.dispense(p, 0);
        assert_eq!(srv.world.chests[&p][4].map(|s| s.dur), Some(lighter.dur - 1));
    }

    #[test]
    fn dispenser_uses_items() {
        // Une fleche : tiree vers l'avant.
        let (mut srv, p) = lab(DISPENSER);
        fill(&mut srv, p, Stack::new(items::ARROW, 3));
        srv.dispense(p, 0);
        assert_eq!(srv.projs.len(), 1);
        assert!(srv.projs[0].vel.x > 15.0, "tiree vers +X : {:?}", srv.projs[0].vel);
        assert_eq!(srv.world.chests[&p][4].map(|s| s.n), Some(2));

        // Un seau d'eau : verse devant, le seau vide reste ; puis le seau vide reprend l'eau.
        let (mut srv, p) = lab(DISPENSER);
        fill(&mut srv, p, Stack::new(items::WATER_BUCKET, 1));
        srv.dispense(p, 0);
        assert_eq!(srv.world.get([9, 301, 8]), Some((WATER, 0)));
        assert_eq!(srv.world.chests[&p][4].map(|s| s.id), Some(items::BUCKET));
        srv.dispense(p, 0);
        assert_eq!(srv.world.get([9, 301, 8]).map(|x| x.0), Some(AIR));
        assert_eq!(srv.world.chests[&p][4].map(|s| s.id), Some(items::WATER_BUCKET));

        // L'engrais fait pousser la culture devant ; sans rien a faire pousser, il reste.
        let (mut srv, p) = lab(DISPENSER);
        fill(&mut srv, p, Stack::new(items::FERTILIZER, 2));
        srv.dispense(p, 0);
        assert_eq!(srv.world.chests[&p][4].map(|s| s.n), Some(2), "rien devant : rien n'est perdu");
        srv.world.set([9, 300, 8], FARMLAND, 7);
        srv.world.set([9, 301, 8], WHEAT, 0);
        srv.dispense(p, 0);
        assert!(crop_stage(srv.world.get([9, 301, 8]).unwrap().1) >= 2);
        assert_eq!(srv.world.chests[&p][4].map(|s| s.n), Some(1));

        // Les cisailles tondent le tanuki devant, et s'usent.
        let (mut srv, p) = lab(DISPENSER);
        fill(&mut srv, p, Stack { dur: items::max_dur(items::SHEARS), ..Stack::new(items::SHEARS, 1) });
        srv.spawn_mob(shared::mobs::SHEEP, Vec3::new(9.5, 301.0, 8.5), 0.0, 8.0);
        srv.dispense(p, 0);
        // La laine de la couleur du tanuki (le plus souvent blanche).
        assert!(srv.drops.iter().any(|d| (0..16).any(|c| d.stack.id == shared::dyes::wool(c) as shared::items::Id)));
        assert_eq!(srv.world.chests[&p][4].map(|s| s.dur), Some(items::max_dur(items::SHEARS) - 1));

        // Le reste tombe devant.
        let (mut srv, p) = lab(DISPENSER);
        fill(&mut srv, p, Stack::new(DIRT as shared::items::Id, 1));
        srv.dispense(p, 0);
        assert!(srv.drops.iter().any(|d| d.stack.id == DIRT as shared::items::Id));
        assert_eq!(srv.world.chests[&p][4], None);
    }

    #[test]
    fn dropper_only_drops_and_old_containers_fit() {
        // Le distributeur ne tire plus : la fleche tombe.
        let (mut srv, p) = lab(DROPPER);
        fill(&mut srv, p, Stack::new(items::ARROW, 1));
        srv.eject(p, 0);
        assert!(srv.projs.is_empty());
        assert!(srv.drops.iter().any(|d| d.stack.id == items::ARROW));
        // Un distributeur d'avant (27 cases) revient a 9 : ce qui depasse se range, sinon tombe.
        let (mut srv, p) = lab(DROPPER);
        let mut old = vec![None; 27];
        for k in 0..12 {
            old[k] = Some(Stack::new(if k < 9 { STONE as shared::items::Id } else { DIRT as shared::items::Id }, 64));
        }
        old[20] = Some(Stack::new(STONE as shared::items::Id, 10));
        srv.world.chests.insert(p, old);
        srv.fit_container(p, DROPPER);
        assert_eq!(srv.world.chests[&p].len(), 9);
        let fallen: u32 = srv.drops.iter().map(|d| d.stack.n as u32).sum();
        assert_eq!(fallen, 3 * 64 + 10, "les trois piles de terre et la pierre en trop tombent");
        // Le tirage au hasard est equitable entre les cases pleines.
        let (mut srv, p) = lab(DISPENSER);
        srv.world.chests.insert(p, vec![Some(Stack::new(DIRT as shared::items::Id, 1)), None, Some(Stack::new(DIRT as shared::items::Id, 1)), None, None, None, None, None, Some(Stack::new(DIRT as shared::items::Id, 1))]);
        let mut seen = [0; 9];
        for _ in 0..3000 {
            seen[srv.random_slot(p).unwrap()] += 1;
        }
        assert!([0, 2, 8].iter().all(|i| (850..1150).contains(&seen[*i])), "{seen:?}");
    }

    #[test]
    fn hopper_takes_whole_stacks_and_feeds_composters() {
        let (mut srv, _) = lab(STONE);
        let hopper = [8, 302, 8];
        // Une tremie tournee vers le bas (face 3), sur un composteur.
        srv.world.set([8, 301, 8], COMPOSTER, 0);
        srv.world.set(hopper, HOPPER, 3);
        srv.world.chests.insert(hopper, vec![None; 27]);
        srv.spawn_drop(Vec3::new(8.5, 303.1, 8.5), Vec3::ZERO, Stack::new(items::SEEDS, 20), 0.0);
        srv.drops[0].delay = 0.0;
        srv.tick_hoppers();
        assert_eq!(srv.world.chests[&hopper].len(), 5, "cinq cases");
        assert!(srv.drops.is_empty(), "la pile entiere est avalee");
        // Elle remplit le composteur, une graine par passage.
        for _ in 0..60 {
            srv.tick_hoppers();
        }
        assert_eq!(srv.world.get([8, 301, 8]), Some((COMPOSTER, 7)), "le composteur est plein");
        srv.run_updates(20);
        assert_eq!(srv.world.get([8, 301, 8]), Some((COMPOSTER, 8)), "puis mur");
        // Une tremie sous un composteur mur en tire l'engrais.
        let (mut srv, _) = lab(STONE);
        srv.world.set([8, 302, 8], COMPOSTER, 8);
        srv.world.set([8, 301, 8], HOPPER, 0);
        srv.world.chests.insert([8, 301, 8], vec![None; 5]);
        srv.tick_hoppers();
        assert_eq!(srv.world.get([8, 302, 8]), Some((COMPOSTER, 0)));
        assert!(srv.world.chests[&[8, 301, 8]].iter().flatten().any(|s| s.id == items::FERTILIZER));
    }
}

#[cfg(test)]
mod artisan_tests {
    use super::*;

    #[test]
    fn artisan_crafts_on_signal_with_locked_slots() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=4 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let p = [8, 301, 8];
        // Tourne vers +X, un coffre devant.
        srv.world.set(p, ARTISAN, 0);
        srv.world.set([9, 301, 8], CHEST, 0);
        let planks = Stack::new(PLANKS as shared::items::Id, 4);
        let lock = Stack::new(items::LOCKED_SLOT, 1);
        // Le modele au milieu, ses planches autour, le reste condamne.
        let modele = Stack::new(CRAFT as shared::items::Id, 1);
        srv.world.chests.insert(p, vec![Some(planks), Some(planks), Some(lock), Some(planks), Some(modele), Some(planks), Some(lock), Some(lock), Some(lock)]);
        srv.artisan_craft(p, 0);
        let chest = &srv.world.chests[&[9, 301, 8]];
        assert_eq!(chest.iter().flatten().find(|s| s.id == CRAFT as shared::items::Id).map(|s| s.n), Some(1), "un etabli dans le coffre");
        assert_eq!(srv.world.chests[&p][MODELE], Some(modele), "le modele reste");
        let reste: u32 = srv.world.chests[&p].iter().flatten().filter(|s| s.id == PLANKS as shared::items::Id).map(|s| s.n as u32).sum();
        assert!((4..16).contains(&reste), "{reste} planches");
        // Une tremie y range comme dans Minecraft : jamais dans un verrou, d'abord la case libre ou la moins
        // remplie du meme objet.
        let slots = srv.world.chests.get_mut(&p).unwrap();
        for (k, n) in [(0, 5), (1, 3), (3, 5), (5, 5)] {
            slots[k] = Some(Stack::new(PLANKS as shared::items::Id, n));
        }
        assert!(artisan_insert(slots, Stack::new(PLANKS as shared::items::Id, 1)));
        assert_eq!(slots[1].map(|s| s.n), Some(4), "la case de 3 passe avant celle de 5");
        let mut full: Vec<Slot> = vec![Some(lock); 9];
        assert!(!artisan_insert(&mut full, Stack::new(PLANKS as shared::items::Id, 1)), "tout est condamne");
        // La balance compte les cases pleines ou condamnees.
        let get = |srv: &Server| srv.world.chests[&p].iter().flatten().count();
        assert_eq!(get(&srv), 9);
        // Sans recette, rien ne sort.
        let (mut srv2, before) = (srv, 0);
        let _ = before;
        srv2.world.chests.insert(p, vec![Some(Stack::new(DIRT as shared::items::Id, 1)), None, None, None, None, None, None, None, None]);
        srv2.artisan_craft(p, 0);
        assert_eq!(srv2.world.chests[&p][0].map(|s| s.n), Some(1));
        let white = shared::dyes::banner(shared::dyes::WHITE) as shared::items::Id;
        let art = shared::nobori::pack(&[(shared::nobori::CIRCLE, shared::dyes::RED)]);
        srv2.world.chests.insert(p, vec![Some(Stack::new(white, 1)), None, None, None, None, None, None, None, None]);
        // Une tremie ne mele pas les bannieres a motifs aux bannieres nues.
        let slots = srv2.world.chests.get_mut(&p).unwrap();
        assert!(artisan_insert(slots, Stack { art, ..Stack::new(white, 1) }));
        assert_eq!(slots.iter().flatten().map(|s| (s.n, s.art)).collect::<Vec<_>>(), vec![(1, 0), (1, art)]);
    }
}

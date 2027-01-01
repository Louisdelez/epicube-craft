//! Les mitsubachi (les abeilles), leurs nids et leurs su-bako (ruches), comme dans Minecraft 26.3 (Bee,
//! BeehiveBlock, BeehiveBlockEntity) :
//! - une ruche loge trois abeilles ; une abeille y reste 600 ticks (2400 si elle rapporte du nectar), et n'en
//!   sort que le jour, sans pluie ; en sortant avec du nectar, elle depose un miel (deux une fois sur cent),
//!   cinq au plus ; elle reste ensuite dehors au moins 400 ticks ;
//! - dehors, elle cherche une fleur a 5 blocs, y reste 400 ticks, puis rentre avec son nectar ; en rentrant,
//!   elle fait pousser d'un stade les cultures qu'elle survole (une chance sur 30 par tick, dix au plus) ;
//!   la nuit, sous la pluie, ou chargee de nectar, elle rentre ; sans ruche, elle en cherche une a 20 blocs ;
//!   elle ne s'eloigne pas a plus de 22 blocs de la sienne ;
//! - frappee, elle s'en prend 20 a 39 s a son agresseur : une piqure de 2 points, avec le poison (10 s en
//!   normal, 18 s en difficile) ; apres avoir pique, elle meurt dans la minute ;
//! - une ruche pleine (5) se recolte : cisailles, trois mitsuro ; tokkuri, un hachimitsu. Sans un irori a
//!   5 blocs dessous pour enfumer, les abeilles sortent furieuses, comme celles qui volent a 8 blocs ; casser
//!   la ruche les libere aussi.
use super::*;
use serde::{Deserialize, Serialize};

/// Une abeille dans sa ruche.
#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq)]
pub struct Occupant {
    pub nectar: bool,
    pub ticks: u32,
    pub min: u32,
    pub hp: f64,
}

/// Ce que fait une abeille dehors.
#[derive(Clone, Copy, Default)]
pub struct Bee {
    pub hive: Option<[i32; 3]>,
    pub nectar: bool,
    pub flower: Option<[i32; 3]>,
    /// Secondes passees sur la fleur.
    pub pollen: f64,
    /// Secondes de colere restantes.
    pub anger: f64,
    pub stung: bool,
    pub since_sting: u32,
    /// Cultures aidees depuis le dernier nectar.
    pub crops: u8,
    /// Secondes avant de pouvoir rentrer.
    pub out: f64,
    /// Point de promenade.
    pub goal: Option<Vec3>,
    /// Secondes avant de chercher de nouveau une ruche ou une fleur.
    pub search: f64,
    /// Il fait trop froid pour voler : elle rentre.
    pub froid: bool,
}
crate::coutures::suit!(Bee: hive, flower, goal);

/// Trois abeilles par ruche.
pub const ROOM: usize = 3;

/// Une case d'entree devant la ruche.
pub fn front(p: [i32; 3], m: u8) -> [i32; 3] {
    let d = shared::signal::DIRS4[(m & 3) as usize];
    [p[0] + d[0], p[1], p[2] + d[2]]
}

impl Server {
    /// Une abeille frappee par `who` : 20 a 39 s de colere.
    pub(crate) fn provoke_bee(m: &mut Mob, who: u32, roll: f64) {
        m.bee.anger = 20.0 + (roll * 20.0).floor();
        m.target = Some(who);
    }

    /// Les ruches, a chaque tick : les abeilles qui ont assez attendu sortent, le jour et sans pluie.
    pub(crate) fn tick_hives(&mut self) {
        if self.world.hives.is_empty() {
            return;
        }
        let keys: Vec<[i32; 3]> = self.world.hives.keys().copied().collect();
        for p in keys {
            let day = self.jour_en(Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64));
            if !self.world.chunks.contains_key(&(p[0] >> 4, p[2] >> 4)) {
                continue;
            }
            let Some((b, m)) = self.world.get(p) else { continue };
            if !matches!(b, BEE_NEST | BEEHIVE) {
                self.world.hives.remove(&p);
                continue;
            }
            // (Le froid se relit toutes les deux secondes.)
            let froid = shared::terre::globe(self.dim) && (self.world.hives.get(&p).is_none_or(|occ| occ.iter().all(|o| o.ticks % 40 != 0)) || self.trop_froid_pour_voler(p));
            let open = day && !self.weather.rain && !froid;
            let mut out = Vec::new();
            if let Some(occ) = self.world.hives.get_mut(&p) {
                for o in occ.iter_mut() {
                    o.ticks += 1;
                }
                if open {
                    let mut i = 0;
                    while i < occ.len() {
                        if occ[i].ticks >= occ[i].min {
                            out.push(occ.remove(i));
                        } else {
                            i += 1;
                        }
                    }
                }
            }
            for o in out {
                if !self.release(p, m, o, None) {
                    // L'entree est bouchee : elle reste dedans.
                    self.world.hives.entry(p).or_default().push(o);
                }
            }
        }
    }

    /// Sous dix degres, une abeille ne vole pas.
    pub(crate) fn trop_froid_pour_voler(&self, p: [i32; 3]) -> bool {
        shared::terre::globe(self.dim) && self.temps_terre(p).degres < 10.0
    }

    /// Fait sortir une abeille devant la ruche ; avec du nectar, elle y laisse un miel (deux une fois sur 100).
    /// En colere contre `angry`, s'il est donne. Faux si l'entree est bouchee.
    fn release(&mut self, p: [i32; 3], m: u8, o: Occupant, angry: Option<u32>) -> bool {
        let door = front(p, m);
        if angry.is_none() && !self.world.get(door).is_some_and(|(b, _)| b == AIR) {
            return false;
        }
        if o.nectar {
            let (b, hm) = self.world.get(p).unwrap_or((AIR, 0));
            let level = blocks::honey(hm);
            // Un voyage ne rapporte qu'une goutte : c'est le temps passe depuis la derniere qui remplit le rayon.
            let pas = self.poste_vit(p);
            if matches!(b, BEE_NEST | BEEHIVE) && level < 5 && self.arrive_en(pas, shared::temps::RAYON_DE_MIEL) {
                self.world.set(p, b, blocks::hive_meta(hm, level + 1));
            }
        }
        let at = Vec3::new(door[0] as f64 + 0.5, door[1] as f64 + 0.2, door[2] as f64 + 0.5);
        self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_RUCHE_SORTIE);
        self.spawn_mob(mk::BEE, at, 0.0, o.hp);
        let roll = self.rng.d();
        if let Some(bee) = self.mobs.last_mut().filter(|b| b.kind == mk::BEE) {
            bee.bee.hive = Some(p);
            bee.bee.out = 20.0;
            if let Some(who) = angry {
                Self::provoke_bee(bee, who, roll);
            }
        }
        true
    }

    /// G23 : une ruche emportee au Toucher de soie garde ses abeilles et son miel dans son objet (BeehiveBlock.playerDestroy,
    /// composant `bees` et `honey_level`) : le miel sur 3 bits, le nombre d'abeilles sur 2, puis 16 bits par abeille
    /// (nectar, demi-PV sur 5 bits, secondes passees dedans sur 10) ; le bit de poids fort marque la ruche gardee.
    pub(crate) fn hive_pack(&mut self, p: [i32; 3], honey: u8) -> u64 {
        let bees = self.world.hives.remove(&p).unwrap_or_default();
        let mut art = 1u64 << 63 | (honey.min(5) as u64) | ((bees.len().min(3) as u64) << 3);
        for (i, o) in bees.iter().take(3).enumerate() {
            let hp = ((o.hp * 2.0).round().clamp(1.0, 31.0)) as u64;
            let secs = (o.ticks / 20).min(1023) as u64;
            art |= (o.nectar as u64 | hp << 1 | secs << 6) << (8 + 16 * i);
        }
        art
    }

    /// G23 : la ruche reposee rend son miel et ses abeilles (voir `hive_pack`).
    pub(crate) fn hive_unpack(&mut self, p: [i32; 3], art: u64) {
        if art >> 63 == 0 {
            return;
        }
        let (b, m) = self.world.get(p).unwrap_or((BEEHIVE, 0));
        self.world.set(p, b, blocks::hive_meta(m, (art & 7) as u8));
        let n = ((art >> 3) & 3) as usize;
        let bees: Vec<Occupant> = (0..n)
            .map(|i| {
                let w = (art >> (8 + 16 * i)) & 0xFFFF;
                let nectar = w & 1 == 1;
                Occupant { nectar, ticks: ((w >> 6) & 1023) as u32 * 20, min: if nectar { 2400 } else { 600 }, hp: ((w >> 1) & 31) as f64 / 2.0 }
            })
            .collect();
        if !bees.is_empty() {
            self.world.hives.insert(p, bees);
        }
    }

    /// Toutes les abeilles de la ruche sortent d'un coup (ruche cassee, recoltee sans fumee), furieuses contre
    /// `who`, comme celles qui volent a 8 blocs.
    pub(crate) fn rouse_hive(&mut self, p: [i32; 3], who: Option<u32>) {
        let m = self.world.get(p).map_or(0, |x| x.1);
        for o in self.world.hives.remove(&p).unwrap_or_default() {
            self.release(p, m, o, who);
        }
        if let Some(who) = who {
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            let rolls: Vec<f64> = (0..self.mobs.len()).map(|_| self.rng.d()).collect();
            for (bee, roll) in self.mobs.iter_mut().zip(rolls) {
                let near = (bee.pos.x - at.x).abs() <= 8.0 && (bee.pos.y - at.y).abs() <= 6.0 && (bee.pos.z - at.z).abs() <= 8.0;
                if bee.kind == mk::BEE && near && bee.target.is_none() {
                    Self::provoke_bee(bee, who, roll);
                }
            }
        }
    }

    /// Un irori a 5 blocs au plus sous la ruche l'enfume (CampfireBlock.isSmokeyPos).
    pub(crate) fn smoked(&self, p: [i32; 3]) -> bool {
        // Un foyer allume, ordinaire ou d'onibi ; un bloc plein arrete la fumee, sauf celle du foyer juste dessous.
        let lit = |q: Option<(blocks::B, u8)>| q.is_some_and(|(b, m)| shared::tamashii::is_irori(b) && m & 1 == 1);
        for d in 1..=5 {
            let q = self.world.get([p[0], p[1] - d, p[2]]);
            if lit(q) {
                return true;
            }
            if q.is_some_and(|(b, m)| blocks::solid(b, m)) {
                return lit(self.world.get([p[0], p[1] - d - 1, p[2]]));
            }
        }
        false
    }

    /// Clic droit sur un nid ou une su-bako plein de miel : cisailles ou tokkuri. Vrai s'il s'est passe quelque chose.
    pub(crate) fn hive_use(&mut self, id: u32, p: [i32; 3], m: u8) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        if blocks::honey(m) < 5 || !matches!(st.id, items::SHEARS | items::TOKKURI) {
            return false;
        }
        let b = self.world.get(p).map_or(BEEHIVE, |x| x.0);
        self.world.set(p, b, blocks::hive_meta(m, 0));
        if st.id == items::SHEARS {
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_RUCHE_RECOLTE);
            let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5);
            self.spawn_drop(at, Vec3::Y * 2.0, Stack::new(items::MITSURO, 3), 0.4);
            self.wear_held(id);
        } else if let Some(c) = self.clients.get_mut(&id) {
            if c.mode != shared::rules::CREATIVE {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            c.inv_dirty = true;
            self.give(id, Stack::new(items::HACHIMITSU, 1));
        }
        if !self.smoked(p) {
            self.rouse_hive(p, Some(id));
        } else {
            self.emaki_event(id, shared::emaki::ev::HONEY);
        }
        true
    }
}

impl crate::tour::Tour<'_> {
    /// Un pas de la vie d'une abeille dehors (dans la boucle des creatures, hors de `self.srv.mobs`).
    pub(super) fn bee_step(&mut self, m: &mut Mob, players: &[(u32, Vec3, Option<shared::items::Id>, bool)], lovers: &[(u32, shared::mobs::Espece, Vec3)], acts: &mut Vec<Act>) {
        let (hw, h) = m.dims();
        let day = self.jour_en(m.pos);
        let rain = self.srv.weather.rain;
        m.bee.out -= DT;
        m.bee.search -= DT;
        m.lock_cd = (m.lock_cd - DT).max(0.0);
        m.love -= DT;
        if m.age < 0.0 && !m.age_lock {
            m.age += std::mem::take(&mut m.vie.du);
            if m.age >= 0.0 {
                acts.push(Act::Send(Server::mob_msg(m)));
            }
        }
        // Apres la piqure : une chance sur (1200 - ticks) toutes les 5 ticks d'en mourir.
        if m.bee.stung {
            m.bee.since_sting += 1;
            if m.bee.since_sting % 5 == 0 && self.rng.range(0, (1200 - m.bee.since_sting as i32).max(1)) == 0 {
                m.hp = 0.0;
            }
        }
        if m.bee.anger > 0.0 {
            m.bee.anger -= DT;
            if m.bee.anger <= 0.0 {
                m.target = None;
            }
        }
        // La ruche existe-t-elle encore ? Sans ruche, en chercher une a 20 blocs qui ait de la place.
        if let Some(hv) = m.bee.hive {
            if !self.srv.world.get(hv).is_some_and(|(b, _)| matches!(b, BEE_NEST | BEEHIVE)) {
                m.bee.hive = None;
            }
        }
        if m.bee.hive.is_none() && m.bee.search <= 0.0 {
            m.bee.search = 10.0;
            m.bee.hive = self.srv.world.hives.iter().filter(|(p, occ)| occ.len() < ROOM && Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5).distance(m.pos) < 20.0).map(|(p, _)| *p).min_by_key(|p| (Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64).distance(m.pos) * 10.0) as i64);
        }
        let speed = mk::speed(m.kind);
        let mut want = Vec3::ZERO;
        let target = m.target.and_then(|t| players.iter().find(|p| p.0 == t && !p.3));
        if let (Some(&(pid, ppos, _, _)), true) = (target, m.bee.anger > 0.0 && !m.bee.stung) {
            // En colere : droit sur la tete du joueur, et piquer.
            let aim = ppos + Vec3::Y * 1.2;
            want = (aim - m.pos).normalize_or_zero() * speed * 1.4;
            if aim.distance(m.pos + Vec3::Y * 0.3) < 1.1 && m.atk_cd <= 0.0 {
                m.atk_cd = 1.0;
                acts.push(Act::Sting(pid, m.id));
                m.bee.stung = true;
                m.bee.anger = 0.0;
                m.target = None;
            }
        } else if let Some(hv) = m.bee.hive.filter(|_| m.bee.out <= 0.0 && !m.bee.stung && (m.bee.nectar || !day || rain || m.bee.froid)) {
            // Rentrer : jusqu'a l'entree, puis dedans s'il y a de la place.
            let hm = self.srv.world.get(hv).map_or(0, |x| x.1);
            let door = front(hv, hm);
            let at = Vec3::new(door[0] as f64 + 0.5, door[1] as f64 + 0.2, door[2] as f64 + 0.5);
            want = (at - m.pos).clamp_length_max(1.0) * speed;
            if at.distance(m.pos) < 1.2 {
                let inside = self.srv.world.hives.get(&hv).map_or(0, |o| o.len()) + self.part.ruches.get(&hv).copied().unwrap_or(0);
                if inside < ROOM {
                    let min = if m.bee.nectar { 2400 } else { 600 };
                    *self.part.ruches.entry(hv).or_insert(0) += 1;
                    let bee = Occupant { nectar: m.bee.nectar, ticks: 0, min, hp: m.hp };
                    self.plus(move |s| s.world.hives.entry(hv).or_default().push(bee));
                    self.sound(hv, shared::proto::sound::BLOC, shared::proto::sound::BLOC_RUCHE_ENTREE);
                    m.dead = true;
                    return;
                }
                m.bee.hive = None;
            }
        } else if let Some(other) = (m.love > 0.0 && m.age >= 0.0).then(|| lovers.iter().find(|(id, kind, pos)| *kind == mk::BEE && *id != m.id && pos.distance(m.pos) < mk::MATE_RANGE).map(|l| l.2)).flatten() {
            want = (other - m.pos).clamp_length_max(1.0) * speed;
        } else if let Some(&(_, ppos, _, _)) = players.iter().find(|p| p.1.distance(m.pos) < m.tempt_range() && p.2.is_some_and(|h| mk::food(m.kind, h))) {
            // Une fleur dans la main l'attire.
            let to = ppos + Vec3::Y * 1.2;
            if to.distance(m.pos) > 2.5 {
                want = (to - m.pos).normalize_or_zero() * speed;
            }
        } else if !m.bee.nectar && m.bee.flower.is_some() {
            // Butiner : au-dessus de la fleur, 400 ticks.
            let f = m.bee.flower.unwrap();
            if !self.srv.world.get(f).is_some_and(|(b, _)| shared::flowers::bee_food(b)) {
                m.bee.flower = None;
                m.bee.pollen = 0.0;
            } else {
                let at = Vec3::new(f[0] as f64 + 0.5, f[1] as f64 + 0.6, f[2] as f64 + 0.5);
                want = (at - m.pos).clamp_length_max(1.0) * speed;
                if at.distance(m.pos) < 0.6 {
                    m.bee.pollen += DT;
                    if m.bee.pollen >= 20.0 {
                        m.bee.nectar = true;
                        m.bee.crops = 0;
                        m.bee.flower = None;
                        m.bee.pollen = 0.0;
                    }
                }
            }
        } else {
            if !m.bee.nectar && m.bee.search <= 0.0 {
                m.bee.search = 3.0;
                m.bee.froid = self.srv.trop_froid_pour_voler(cell(m.pos));
                m.bee.flower = self.find_flower(m.pos);
            }
            // Chargee de nectar, elle aide les cultures qu'elle survole.
            if m.bee.nectar && m.bee.crops < 10 && self.rng.range(0, 30) == 0 {
                for dy in 1..=2 {
                    let q = cell(m.pos - Vec3::Y * dy as f64);
                    if let Some((b, cm)) = self.srv.world.get(q) {
                        if self.touche(q) {
                            break;
                        }
                        if matches!(b, WHEAT | CARROT | SOY | STEM | SUIKA_STEM) && crop_stage(cm) < CROP_RIPE || b == KABU && crop_stage(cm) < KABU_RIPE || b == KOKEMOMO && cm < 3 {
                            self.poser(q, b, if b == KOKEMOMO { cm + 1 } else { crop_meta(crop_stage(cm) + 1) });
                            m.bee.crops += 1;
                            break;
                        }
                        // Une culture d'Amerique, sauf le mais qui va changer de taille.
                        let st = crop_stage(cm);
                        if shared::apport::culture_de(b) && cm & DOOR_UPPER == 0 && st < CROP_RIPE && shared::usa::cultures::double_des(b).is_none() && self.srv.terre_refuse(q, b).is_none() {
                            self.poser(q, b, crop_meta(st + 1));
                            m.bee.crops += 1;
                            break;
                        }
                    }
                }
            }
            // Flaner : un point a 8 blocs, sans s'eloigner a plus de 22 blocs de la ruche.
            let reached = m.bee.goal.is_none_or(|g| g.distance(m.pos) < 1.0);
            if reached || self.rng.range(0, 200) == 0 {
                let a = self.rng.d() * std::f64::consts::TAU;
                let r = 2.0 + self.rng.d() * 6.0;
                let mut g = m.pos + Vec3::new(a.sin() * r, self.rng.d() * 4.0 - 2.0, a.cos() * r);
                if let Some(hv) = m.bee.hive {
                    let home = Vec3::new(hv[0] as f64 + 0.5, hv[1] as f64 + 0.5, hv[2] as f64 + 0.5);
                    if g.distance(home) > 22.0 {
                        g = m.pos + (home - m.pos).normalize_or_zero() * r;
                    }
                }
                // Pas trop haut au-dessus du sol : a deux ou trois blocs.
                let ground = (1..8).find(|dy| self.srv.world.get(cell(g - Vec3::Y * *dy as f64)).is_some_and(|(b, bm)| blocks::solid(b, bm) || b == WATER)).unwrap_or(4);
                if ground > 3 {
                    g.y -= (ground - 3) as f64;
                }
                m.bee.goal = Some(g);
            }
            if let Some(g) = m.bee.goal {
                want = (g - m.pos).clamp_length_max(1.0) * speed;
            }
        }
        m.atk_cd -= DT;
        // Le vol : pas de chute, un leger flottement.
        let bob = Vec3::Y * ((self.srv.tick as f64 * 0.2 + m.id as f64).sin() * 0.15);
        m.vel += (want + bob - m.vel) * (6.0 * DT).min(1.0);
        move_body(&self.srv.world, &mut m.pos, &mut m.vel, hw, h, 0.0, DT);
        if m.vel.x.abs() + m.vel.z.abs() > 0.05 {
            m.yaw = m.vel.x.atan2(m.vel.z);
        }
    }

    /// Une fleur ouverte a 5 blocs au plus, au hasard parmi les plus proches.
    fn find_flower(&mut self, pos: Vec3) -> Option<[i32; 3]> {
        let c = cell(pos);
        let arbres = self.srv.arbres_en(c);
        let mut found = Vec::new();
        for dy in -5..=5 {
            for dz in -5..=5 {
                for dx in -5..=5 {
                    let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if self.srv.world.get(q).is_some_and(|(b, m)| shared::flowers::bee_food(b) && arbres.is_none_or(|a| a.butine(b, m, q))) && Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5).distance(pos) <= 5.0 {
                        found.push(q);
                    }
                }
            }
        }
        if found.is_empty() {
            return None;
        }
        Some(found[self.rng.range(0, found.len() as i32) as usize])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// G23 : la ruche emportee au Toucher de soie garde son miel et ses abeilles, et les rend une fois reposee.
    #[test]
    fn the_silk_hive_keeps_its_bees() {
        let (mut srv, hive) = meadow();
        srv.world.set(hive, BEEHIVE, blocks::hive_meta(0, 4));
        srv.world.hives.insert(hive, vec![Occupant { nectar: true, ticks: 400, min: 2400, hp: 10.0 }, Occupant { nectar: false, ticks: 0, min: 600, hp: 3.5 }]);
        let art = srv.hive_pack(hive, 4);
        assert!(srv.world.hives.get(&hive).is_none() && art != 0);
        let other = [12, 302, 8];
        srv.world.set(other, BEEHIVE, blocks::hive_meta(0, 0));
        srv.hive_unpack(other, art);
        assert_eq!(blocks::honey(srv.world.get(other).unwrap().1), 4);
        let bees = &srv.world.hives[&other];
        assert_eq!(bees.len(), 2);
        assert!(bees[0].nectar && bees[0].ticks == 400 && bees[0].min == 2400 && bees[0].hp == 10.0);
        assert!(!bees[1].nectar && bees[1].hp == 3.5 && bees[1].min == 600);
        // Une ruche ordinaire (sans marque) ne rend rien.
        let third = [14, 302, 8];
        srv.world.set(third, BEEHIVE, blocks::hive_meta(0, 0));
        srv.hive_unpack(third, 0);
        assert!(srv.world.hives.get(&third).is_none());
    }

    /// Une prairie a l'air libre, une su-bako au centre (entree vers l'est), en plein jour.
    fn meadow() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for dz in -10..=10 {
            for dx in -10..=10 {
                srv.world.set([8 + dx, 300, 8 + dz], GRASS, 0);
                for dy in 1..=10 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        let hive = [8, 302, 8];
        srv.world.set([8, 301, 8], PLANKS, 0);
        srv.world.set(hive, BEEHIVE, blocks::hive_meta(0, 0));
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv.world.updates.clear();
        (srv, hive)
    }

    fn player(srv: &mut Server, at: [f64; 3], held: Option<Stack>) -> mpsc::Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, at);
        c.ready = true;
        c.inv[0] = held;
        srv.clients.insert(1, c);
        rx
    }

    #[test]
    fn bees_leave_by_day_drop_honey_and_come_back() {
        let (mut srv, hive) = meadow();
        srv.world.hives.insert(hive, vec![Occupant { nectar: true, ticks: 2398, min: 2400, hp: 10.0 }]);
        // La nuit, elle reste dedans.
        srv.time = 0.75;
        for _ in 0..5 {
            srv.tick_hives();
        }
        assert!(srv.mobs.is_empty());
        // Le jour, elle sort par l'entree et laisse un miel.
        srv.time = 0.25;
        srv.poste_vit(hive);
        srv.ecouler(20.0 * shared::temps::RAYON_DE_MIEL);
        srv.tick_hives();
        assert_eq!(srv.mobs.len(), 1);
        assert_eq!(blocks::honey(srv.world.get(hive).unwrap().1), 1);
        let bee = &srv.mobs[0];
        assert_eq!(bee.bee.hive, Some(hive));
        assert!(bee.pos.x > 9.0, "sortie a l'est : {:?}", bee.pos);
        // Chargee de nectar, une fois son attente finie, elle rentre.
        srv.mobs[0].bee.nectar = true;
        srv.mobs[0].bee.out = 0.0;
        for _ in 0..200 {
            srv.tick_mobs();
            if srv.mobs.is_empty() {
                break;
            }
        }
        assert!(srv.mobs.is_empty(), "rentree");
        assert_eq!(srv.world.hives[&hive], vec![Occupant { nectar: true, ticks: 0, min: 2400, hp: 10.0 }]);
    }

    #[test]
    fn bees_gather_nectar_on_flowers() {
        let (mut srv, hive) = meadow();
        srv.world.set([11, 301, 8], FLOWER, 0);
        srv.spawn_mob(mk::BEE, Vec3::new(9.5, 302.5, 8.5), 0.0, 10.0);
        srv.mobs[0].bee.hive = Some(hive);
        srv.mobs[0].bee.out = 1000.0;
        for _ in 0..40 * 20 {
            srv.tick_mobs();
            if srv.mobs[0].bee.nectar {
                break;
            }
        }
        assert!(srv.mobs[0].bee.nectar, "400 ticks sur la fleur : du nectar");
    }

    #[test]
    fn harvest_with_and_without_smoke_and_sting() {
        let (mut srv, hive) = meadow();
        srv.world.set(hive, BEEHIVE, blocks::hive_meta(0, 5));
        srv.world.hives.insert(hive, vec![Occupant { nectar: false, ticks: 0, min: 600, hp: 10.0 }; 2]);
        let _rx = player(&mut srv, [10.5, 301.0, 8.5], Some(Stack::new(items::SHEARS, 1)));
        let m = srv.world.get(hive).unwrap().1;
        assert!(srv.hive_use(1, hive, m));
        assert_eq!(blocks::honey(srv.world.get(hive).unwrap().1), 0);
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::MITSURO).map(|d| d.stack.n).sum::<u8>(), 3);
        // Sans fumee : les deux abeilles sortent, furieuses.
        assert_eq!(srv.mobs.len(), 2);
        assert!(srv.mobs.iter().all(|b| b.target == Some(1) && b.bee.anger >= 20.0));
        // L'une pique : 2 points et 10 s de poison en normal ; elle a perdu son dard.
        srv.rules.difficulty = shared::rules::NORMAL;
        for _ in 0..100 {
            srv.tick_mobs();
            if srv.clients[&1].hp < 20.0 {
                break;
            }
        }
        assert!((srv.clients[&1].hp - 18.0).abs() < 1e-9 || srv.clients[&1].hp < 18.5, "{}", srv.clients[&1].hp);
        assert!(srv.clients[&1].effects.list.iter().any(|e| e.kind == shared::effects::POISON));
        assert!(srv.mobs.iter().any(|b| b.bee.stung));

        // Avec un irori allume dessous, la recolte au tokkuri se fait en paix.
        let (mut srv, hive) = meadow();
        srv.world.set([8, 300, 8], IRORI, 1);
        srv.world.set(hive, BEEHIVE, blocks::hive_meta(0, 5));
        srv.world.hives.insert(hive, vec![Occupant { nectar: false, ticks: 0, min: 600, hp: 10.0 }]);
        let _rx = player(&mut srv, [10.5, 301.0, 8.5], Some(Stack::new(items::TOKKURI, 2)));
        let m = srv.world.get(hive).unwrap().1;
        assert!(srv.hive_use(1, hive, m));
        assert!(srv.mobs.is_empty(), "enfumees, elles restent");
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == items::HACHIMITSU));
        // Le miel se boit : il guerit le poison et rend le tokkuri.
        assert_eq!(items::meal(items::HACHIMITSU), Some((6.0, 1.2)));
        assert_eq!(items::leftover(items::HACHIMITSU), Some(items::TOKKURI));
    }

    #[test]
    fn generated_nests_hold_bees() {
        let mut srv = Server::new(7, None);
        let seed = srv.world.graine();
        // Les chunks des bois de sakura, de proche en proche autour de l'origine (la graine peut ouvrir sur un
        // desert) ; chez eux, les arbres que le generateur dote d'un nid (un sakura sur vingt) : le premier dont le
        // nid tient dans le chunk de son tronc.
        let rings = |far: i32| (0..far).flat_map(|r| (-r..=r).flat_map(move |i| [(i, -r), (i, r), (-r, i), (r, i)]));
        let grove = |x: i32, z: i32| {
            let (h, biome) = shared::gen::column(seed, x, z);
            h > seed.sea() + 1 && shared::gen::wood(seed, x, z, biome).is_some_and(|w| w.name == shared::gen::SAKURA_GROVE.name)
        };
        let nested = rings(400)
            .filter(|&(cx, cz)| grove(cx * 16 + 8, cz * 16 + 8))
            .flat_map(|(cx, cz)| (0..256).map(move |k| (cx * 16 + k % 16, cz * 16 + k / 16)))
            .filter(|&(x, z)| shared::gen::tree_at(seed, x, z).is_some_and(|t| t.2));
        let found = nested.take(60).map(|(x, z)| (x >> 4, z >> 4)).find(|&(cx, cz)| shared::gen::generate(0, seed, cx, cz).b.iter().any(|b| *b == BEE_NEST));
        let (cx, cz) = found.expect("un nid dans les cerisiers");
        srv.world.ensure((cx, cz));
        let nests: Vec<_> = srv.world.hives.iter().filter(|(p, _)| (p[0] >> 4, p[2] >> 4) == (cx, cz)).collect();
        assert!(!nests.is_empty());
        assert!(nests.iter().all(|(_, o)| (2..=3).contains(&o.len())), "deux ou trois abeilles par nid");
    }
}

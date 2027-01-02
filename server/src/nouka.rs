//! La maisonnee des villageois, comme dans Minecraft 26.3 (Villager.inventory, VillagerMakeLove, TradeWithVillager,
//! HarvestFarmland, UseBonemeal, WorkAtComposter) :
//! - chaque villageois porte huit cases ; il ramasse le pain, les carottes, le soja, les kabu, le ble et les graines
//!   (le paysan, aussi l'engrais), si la regle `mobGriefing` le permet ;
//! - la nourriture vaut 4 points pour le pain, 1 pour la carotte, le soja et le kabu ; avec 12 points, un adulte qui
//!   n'est pas au repos est pret ;
//! - deux villageois prets, libres a la meme heure, se rejoignent ; 275 a 325 ticks plus tard, s'il reste un futon
//!   libre a 48 blocs, un petit nait et le prend ; chacun mange 12 points et attend 5 minutes ; sans futon libre, ils
//!   se fachent ;
//! - en bavardant, celui qui a 24 points ou plus jette la moitie d'une pile de nourriture a celui qui en a moins de
//!   12, et chacun jette la moitie de son ble et de ses graines au paysan ;
//! - le paysan au travail soigne les cultures a un bloc de lui, une par seconde, dix secondes durant : il recolte ce
//!   qui est mur, replante la terre labouree vide, y met de l'engrais (toutes les 8 secondes) ; il va aux champs a
//!   16 blocs de son poste ; a son composteur, il fait du pain (trois au plus, sous 36), composte ses graines en trop
//!   (il en garde 10 de chaque, 20 au plus) et reprend l'engrais du composteur plein.
use super::*;
use shared::blocks::{crop_meta, crop_stage, CARROT, COMPOSTER, CROP_RIPE, FARMLAND, KABU, KABU_RIPE, SOY, WHEAT};
use shared::items::{BREAD, CARROT_ITEM, FERTILIZER, KABU_ITEM, KABU_SEEDS, SEEDS, SOY_BEANS, WHEAT_ITEM};
use shared::blocks::B;
use shared::mobs as mk;
use shared::trade;

/// Les cases d'un villageois.
const PACK: usize = 8;
/// La nourriture qu'il faut pour etre pret, et celle qui fait un villageois prodigue.
const WILLING: u32 = 12;
const EXCESS: u32 = 24;
/// La rencontre de deux villageois prets (VillagerMakeLove) : la naissance arrive entre 275 et 325 ticks, l'essai
/// s'arrete a 350.
const LOVE_MIN: u64 = 275;
const LOVE_SPAN: u64 = 50;
const LOVE_MAX: u64 = 350;
/// Ce que le paysan ne composte pas : 10 graines de chaque ; il en composte 20 au plus a la fois.
const KEEP_SEEDS: u32 = 10;
const COMPOST_MAX: u32 = 20;
/// Le pain que le paysan fait a son composteur, et la reserve qui l'arrete.
const BREAD_MAX: u32 = 3;
const BREAD_STOCK: u32 = 36;

/// La nourriture d'un objet pour un villageois (Villager.FOOD_POINTS).
pub(crate) fn food_points(id: items::Id) -> u32 {
    match id {
        BREAD | shared::apport::PAIN | shared::apport::PAIN_MAIS => 4,
        CARROT_ITEM | SOY_BEANS | KABU_ITEM | shared::apport::EPI_MAIS | shared::apport::HARICOTS | shared::apport::TOPINAMBOUR_TUBERCULE => 1,
        _ => 0,
    }
}

/// La graine qui se plante, et ce qu'elle donne.
fn crop_of(id: items::Id) -> Option<B> {
    match id {
        SEEDS => Some(WHEAT),
        CARROT_ITEM => Some(CARROT),
        SOY_BEANS => Some(SOY),
        KABU_SEEDS => Some(KABU),
        _ => shared::usa::cultures::plant(id),
    }
}

/// Une culture mure.
fn ripe(b: B, m: u8) -> bool {
    match b {
        WHEAT | CARROT | SOY => crop_stage(m) >= CROP_RIPE,
        KABU => crop_stage(m) >= KABU_RIPE,
        _ => shared::apport::culture_de(b) && m & shared::blocks::DOOR_UPPER == 0 && crop_stage(m) >= CROP_RIPE,
    }
}

/// Ce qu'il ramasse (Villager.WANTED_ITEMS ; le paysan, aussi l'engrais).
pub(crate) fn wants(prof: trade::Metier, id: items::Id) -> bool {
    matches!(id, BREAD | CARROT_ITEM | SOY_BEANS | KABU_ITEM | WHEAT_ITEM | SEEDS | KABU_SEEDS) || shared::usa::cultures::plant(id).is_some() || matches!(id, shared::apport::EPI_MAIS | shared::apport::GERBE_BLE | shared::apport::PAIN) || (prof == trade::FARMER && id == FERTILIZER)
}

impl crate::village::Folk {
    /// Combien il porte de cet objet.
    pub(crate) fn count(&self, id: items::Id) -> u32 {
        self.pack.iter().filter(|s| s.id == id).map(|s| s.n as u32).sum()
    }

    /// Range une pile ; rend ce qui ne tient pas.
    pub(crate) fn stow(&mut self, mut st: Stack) -> Option<Stack> {
        let max = items::max_stack(st.id);
        for s in self.pack.iter_mut().filter(|s| s.id == st.id && s.art == st.art) {
            let room = max.saturating_sub(s.n);
            let k = room.min(st.n);
            s.n += k;
            st.n -= k;
            if st.n == 0 {
                return None;
            }
        }
        while st.n > 0 && self.pack.len() < PACK {
            let k = st.n.min(max);
            self.pack.push(Stack { n: k, ..st });
            st.n -= k;
        }
        (st.n > 0).then_some(st)
    }

    /// Retire `n` de cet objet ; rend combien il en a retire.
    pub(crate) fn take(&mut self, id: items::Id, mut n: u32) -> u32 {
        let want = n;
        for s in self.pack.iter_mut().filter(|s| s.id == id) {
            let k = (s.n as u32).min(n);
            s.n -= k as u8;
            n -= k;
        }
        self.pack.retain(|s| s.n > 0);
        want - n
    }

    /// Sa nourriture : celle qu'il a mangee (son niveau) et celle qu'il porte.
    pub(crate) fn food(&self) -> u32 {
        self.fed() + self.pack.iter().map(|s| food_points(s.id) * s.n as u32).sum::<u32>()
    }

    /// Le niveau de nourriture deja mangee (Villager.foodLevel), garde dans `more`.
    fn fed(&self) -> u32 {
        self.more.iter().find(|x| x.0 == 1).map_or(0, |x| x.1.max(0) as u32)
    }

    fn set_fed(&mut self, v: u32) {
        self.more.retain(|x| x.0 != 1);
        if v > 0 {
            self.more.push((1, v as i64));
        }
    }

    /// Mange jusqu'a 12 points, puis les digere (eatAndDigestFood).
    fn eat_and_digest(&mut self) {
        let mut fed = self.fed();
        while fed < WILLING {
            let Some(s) = self.pack.iter().find(|s| food_points(s.id) > 0).copied() else { break };
            self.take(s.id, 1);
            fed += food_points(s.id);
        }
        self.set_fed(fed.saturating_sub(WILLING));
    }
}

impl Server {
    /// Un villageois pret a avoir un petit (Villager.canBreed).
    fn willing(m: &mobs::Mob) -> bool {
        m.kind == mk::VILLAGER && m.age >= 0.0 && m.breed_cd <= 0.0 && !m.dead && m.hp > 0.0 && !m.folk.asleep && m.folk.food() >= WILLING
    }

    /// Les villageois ramassent ce qu'ils veulent, a un bloc et demi (Villager.wantsToPickUp, la regle `mobGriefing`).
    pub(crate) fn folk_pickup(&mut self) {
        if !self.game.on(shared::gamerules::MOB_GRIEFING) {
            return;
        }
        let mut removed = Vec::new();
        for d in self.drops.iter_mut().filter(|d| d.age >= d.delay) {
            for v in self.mobs.iter_mut().filter(|v| v.kind == mk::VILLAGER && v.hp > 0.0 && !v.dead && !v.folk.asleep) {
                let near = Vec3::new(d.pos.x - v.pos.x, 0.0, d.pos.z - v.pos.z).length() < 1.3 && (d.pos.y - v.pos.y).abs() < 1.6;
                if !near || !wants(v.folk.prof, d.stack.id) {
                    continue;
                }
                match v.folk.stow(d.stack) {
                    None => {
                        removed.push(d.id);
                        break;
                    }
                    Some(left) => d.stack = left,
                }
            }
        }
        self.drops.retain(|d| !removed.contains(&d.id));
        for id in removed {
            self.broadcast(ServerMsg::DropRemove { id }, None);
        }
    }

    /// Jette une pile d'un villageois vers un autre point (BehaviorUtils.throwItem).
    fn folk_throw(&mut self, from: Vec3, to: Vec3, st: Stack) {
        let dir = Vec3::new(to.x - from.x, 0.0, to.z - from.z).normalize_or_zero();
        self.spawn_drop(from + Vec3::Y * 1.2, dir * 3.0 + Vec3::Y * 2.0, st, 0.5);
    }

    /// En bavardant : la nourriture en trop va a qui en manque, le ble et les graines vont au paysan
    /// (TradeWithVillager).
    pub(crate) fn folk_share(&mut self, i: usize, j: usize) {
        for (g, t) in [(i, j), (j, i)] {
            let (giver, taker) = (&self.mobs[g], &self.mobs[t]);
            let mut gifts = Vec::new();
            if giver.folk.food() >= EXCESS && taker.folk.food() < WILLING {
                if let Some(s) = giver.folk.pack.iter().filter(|s| food_points(s.id) > 0).max_by_key(|s| s.n) {
                    gifts.push(Stack { n: (s.n / 2).max(1), ..*s });
                }
            }
            if taker.folk.prof == trade::FARMER && giver.folk.prof != trade::FARMER {
                for id in [WHEAT_ITEM, SEEDS, KABU_SEEDS] {
                    let n = giver.folk.count(id) / 2;
                    if n > 0 {
                        gifts.push(Stack::new(id, n.min(64) as u8));
                    }
                }
            }
            let (from, to) = (giver.pos, taker.pos);
            for st in gifts {
                let got = self.mobs[g].folk.take(st.id, st.n as u32);
                if got > 0 {
                    self.folk_throw(from, to, Stack { n: got as u8, ..st });
                }
            }
        }
    }

    /// Les rencontres des villageois prets, et les naissances (VillagerMakeLove). Une fois par tick, hors du tick
    /// des creatures.
    pub(crate) fn folk_love(&mut self) {
        let now = self.tick;
        // Les couples : la naissance a son heure, l'abandon au-dela de 350 ticks ou si l'un n'est plus pret.
        let couples: Vec<(usize, usize, u64)> = (0..self.mobs.len())
            .filter_map(|i| {
                let (other, due) = self.mobs[i].folk.mate?;
                let j = self.mobs.iter().position(|o| o.id == other)?;
                (self.mobs[i].id < other).then_some((i, j, due))
            })
            .collect();
        let mut births = Vec::new();
        for (i, j, due) in couples {
            let (a, b) = (&self.mobs[i], &self.mobs[j]);
            let start = due.saturating_sub(LOVE_MIN);
            let broken = !Self::willing(a) || !Self::willing(b) || a.pos.distance(b.pos) > 16.0 || now > start + LOVE_MAX;
            if broken {
                self.mobs[i].folk.mate = None;
                self.mobs[j].folk.mate = None;
                continue;
            }
            if now >= due && a.pos.distance(b.pos) < 2.5 {
                births.push((i, j));
            }
        }
        for (i, j) in births {
            let at = (self.mobs[i].pos + self.mobs[j].pos) * 0.5;
            self.mobs[i].folk.mate = None;
            self.mobs[j].folk.mate = None;
            let beds = self.held().beds;
            match self.free_bed_near(at, &beds) {
                Some(bed) => {
                    for k in [i, j] {
                        self.mobs[k].folk.eat_and_digest();
                        self.mobs[k].breed_cd = shared::temps::JOUR;
                    }
                    let id = self.next_drop;
                    let corps = self.mobs[i].folk.corps();
                    self.spawn_mob(corps, at, -mk::BABY_TIME, mk::max_hp(mk::VILLAGER));
                    let seed = shared::util::hash(at.x as i32, at.z as i32, now as i32, self.world.seed) as u64;
                    // G9 : sa tenue, celle du pays ou il nait une fois sur deux, sinon celle de l'un de ses parents.
                    let here = shared::trade::villager_type(self.pays_here(at));
                    let parent = self.mobs[if self.rng.chance(0.5) { i } else { j }].folk.vtype();
                    let vtype = if self.rng.chance(0.5) { here } else { parent };
                    if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
                        m.folk = crate::village::Folk { seed, bed: Some(bed), ..Default::default() };
                        m.folk.set_vtype(vtype);
                        m.folk.set_corps(corps);
                    }
                    // Neuf mois a attendre.
                    self.porter(i, id);
                    self.sound(cell_of(at), shared::proto::sound::FOLK, 6);
                }
                None => {
                    // Pas de futon pour le petit : ils se fachent.
                    for k in [i, j] {
                        self.mobs[k].breed_cd = 10.0;
                        let p = cell_of(self.mobs[k].pos);
                        self.sound(p, shared::proto::sound::FOLK, 5);
                    }
                }
            }
        }
        // Les rencontres : un villageois pret et libre (ni au travail, ni au rassemblement, ni au repos) cherche, une
        // fois par seconde, le plus proche qui l'est aussi, a 8 blocs.
        if now % 20 != 0 {
            return;
        }
        let t = (self.time * 24000.0).rem_euclid(24000.0);
        if crate::village::activity(t, false) != crate::village::Activity::Idle {
            return;
        }
        let free: Vec<usize> = (0..self.mobs.len()).filter(|&i| Self::willing(&self.mobs[i]) && self.mobs[i].folk.mate.is_none()).collect();
        let mut taken: Vec<usize> = Vec::new();
        for &i in &free {
            if taken.contains(&i) {
                continue;
            }
            let best = free.iter().filter(|&&j| j != i && !taken.contains(&j)).map(|&j| (j, self.mobs[i].pos.distance(self.mobs[j].pos))).filter(|x| x.1 <= 8.0).min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((j, _)) = best {
                let due = now + LOVE_MIN + self.rng.range(0, LOVE_SPAN as i32 + 1) as u64;
                let (a, b) = (self.mobs[i].id, self.mobs[j].id);
                self.mobs[i].folk.mate = Some((b, due));
                self.mobs[j].folk.mate = Some((a, due));
                taken.extend([i, j]);
            }
        }
    }

    /// Un futon libre a 48 blocs pour le petit.
    fn free_bed_near(&self, at: Vec3, beds: &[(u32, [i32; 3])]) -> Option<[i32; 3]> {
        self.free_bed(at, beds)
    }

    /// Une case de culture qui demande les soins du paysan : mure, vide avec des graines a planter, ou en pousse
    /// avec de l'engrais en poche.
    fn needs_care(&self, p: [i32; 3], folk: &crate::village::Folk) -> bool {
        let below = self.world.get([p[0], p[1] - 1, p[2]]).map(|x| x.0);
        if below != Some(FARMLAND) {
            return false;
        }
        match self.world.get(p) {
            Some((AIR, _)) => folk.pack.iter().any(|s| crop_of(s.id).is_some()),
            Some((b, m)) if ripe(b, m) => true,
            // Une plante morte s'arrache, pour ressemer.
            Some(_) if self.champ_mort(p) => true,
            Some((b @ (WHEAT | CARROT | SOY), m)) => {
                let _ = b;
                folk.count(FERTILIZER) > 0 && crop_stage(m) < CROP_RIPE && self.tick >= folk.more.iter().find(|x| x.0 == 2).map_or(0, |x| x.1 as u64)
            }
            _ => false,
        }
    }

}

fn cell_of(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

impl crate::tour::Tour<'_> {
    /// Le villageois rejoint son partenaire (rend ou aller), s'il en a un.
    pub(crate) fn folk_mate_step(&mut self, m: &mut mobs::Mob, partner: Vec3, speed: f64, paths: &mut u32) -> (Vec3, Option<Vec3>) {
        let d = Vec3::new(partner.x - m.pos.x, 0.0, partner.z - m.pos.z).length();
        if d < 1.5 {
            return (Vec3::ZERO, Some(partner + Vec3::Y * 1.5));
        }
        (mobs::steer(&self.srv.world, m, partner, speed * 0.5, self.srv.rules.difficulty, &mut self.rng, paths), None)
    }

    /// Le travail du paysan aux champs : rend ou il va, s'il a a faire. Une action par seconde a un bloc de lui ;
    /// sinon, le champ le plus proche a 16 blocs de son poste qui demande ses soins.
    pub(crate) fn farmer_step(&mut self, m: &mut mobs::Mob, job: [i32; 3], speed: f64, paths: &mut u32) -> Option<(Vec3, Option<Vec3>)> {
        if !self.srv.game.on(shared::gamerules::MOB_GRIEFING) {
            return None;
        }
        let feet = cell_of(m.pos + Vec3::Y * 0.2);
        let now = self.srv.tick;
        // Ce qui demande ses soins a un bloc de lui.
        let mut here: Vec<[i32; 3]> = Vec::new();
        for dy in -1..=1 {
            for dz in -1..=1 {
                for dx in -1..=1 {
                    let p = [feet[0] + dx, feet[1] + dy, feet[2] + dz];
                    if self.needs_care(p, &m.folk) {
                        here.push(p);
                    }
                }
            }
        }
        if let Some(&p) = here.first() {
            if (now + m.id as u64) % 20 == 0 {
                self.tend(p, m);
            }
            m.folk.field = None;
            return Some((Vec3::ZERO, Some(Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5))));
        }
        // Chercher un champ : une fois par seconde, a 16 blocs de son poste.
        if m.folk.field.is_none_or(|f| !self.needs_care(f, &m.folk)) {
            m.folk.field = None;
            if (now + m.id as u64) % 20 == 0 {
                let mut best: Option<([i32; 3], f64)> = None;
                for dy in -2..=2 {
                    for dz in -16..=16 {
                        for dx in -16..=16 {
                            let p = [job[0] + dx, job[1] + dy, job[2] + dz];
                            if self.needs_care(p, &m.folk) {
                                let d = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5).distance(m.pos);
                                if best.is_none_or(|b| d < b.1) {
                                    best = Some((p, d));
                                }
                            }
                        }
                    }
                }
                m.folk.field = best.map(|b| b.0);
            }
        }
        let f = m.folk.field?;
        let goal = Vec3::new(f[0] as f64 + 0.5, f[1] as f64, f[2] as f64 + 0.5);
        Some((mobs::steer(&self.srv.world, m, goal, speed * 0.5, self.srv.rules.difficulty, &mut self.rng, paths), None))
    }

    /// Recolte, replante ou nourrit d'engrais.
    fn tend(&mut self, p: [i32; 3], m: &mut mobs::Mob) {
        let Some((b, meta)) = self.srv.world.get(p) else { return };
        if ripe(b, meta) || self.srv.champ_mort(p) {
            self.break_block(p, true);
        }
        if !self.touche(p) && self.srv.world.get(p).is_some_and(|x| x.0 == AIR) {
            // Il replante la premiere graine qu'il porte.
            let seed = m.folk.pack.iter().map(|s| s.id).find(|id| crop_of(*id).is_some());
            if let Some(id) = seed {
                m.folk.take(id, 1);
                self.poser(p, crop_of(id).unwrap_or(WHEAT), crop_meta(0));
                self.sound(p, shared::proto::sound::FOLK, 7);
            }
            return;
        }
        // UseBonemeal : une culture en pousse, toutes les 8 secondes.
        if let Some((b, meta)) = self.srv.world.get(p) {
            // L'engrais agit apres la boucle ; le fermier ne le paie que s'il a pris.
            if m.folk.count(FERTILIZER) > 0 {
                let (id, due) = (m.id, (self.srv.tick + 160) as i64);
                self.plus(move |s| {
                    if s.engraisser(p, b, meta) {
                        if let Some(m) = s.mobs.iter_mut().find(|m| m.id == id) {
                            m.folk.take(FERTILIZER, 1);
                            m.folk.more.retain(|x| x.0 != 2);
                            m.folk.more.push((2, due));
                        }
                    }
                });
            }
        }
    }

    /// Au composteur (WorkAtComposter) : le pain, le compost des graines en trop, l'engrais du composteur plein.
    pub(crate) fn farmer_compost(&mut self, m: &mut mobs::Mob, job: [i32; 3]) {
        // Le pain : trois au plus, tant qu'il n'en porte pas 36.
        let mut made = 0;
        while made < BREAD_MAX && m.folk.count(BREAD) < BREAD_STOCK && m.folk.count(WHEAT_ITEM) >= 3 {
            m.folk.take(WHEAT_ITEM, 3);
            if let Some(left) = m.folk.stow(Stack::new(BREAD, 1)) {
                m.folk.stow(Stack::new(WHEAT_ITEM, 3));
                let _ = left;
                break;
            }
            made += 1;
        }
        let Some((COMPOSTER, mut level)) = self.srv.world.get(job) else { return };
        // Le composteur plein rend son engrais.
        if level >= 8 {
            let n = self.srv.doses_du_compost(job);
            if self.srv.vrai_vivant() {
                // Il l'epand aussitot sur ses champs.
                level = 0;
                self.compost_vide(job, n);
                let kilos = n as f64 * shared::pesee::kilos(&Stack::new(shared::apport::COMPOST_MUR, 1));
                self.plus(move |s| {
                    s.fumer_autour(job, &shared::science::vivant::sol::COMPOST, kilos, 7.0);
                });
            } else if m.folk.stow(Stack::new(FERTILIZER, n)).is_none() {
                level = 0;
                self.compost_vide(job, n);
            } else {
                return;
            }
        }
        // Les graines en trop, 20 au plus.
        let mut budget = COMPOST_MAX;
        for id in [SEEDS, KABU_SEEDS] {
            while budget > 0 && level < 7 && m.folk.count(id) > KEEP_SEEDS {
                m.folk.take(id, 1);
                budget -= 1;
                let vrai = self.srv.vrai_vivant();
                level = crate::compost::cran(&mut self.rng, vrai, level, id);
            }
        }
        if self.srv.world.get(job).map(|x| x.1) != Some(level) {
            self.compost_to(job, level);
            self.sound(job, shared::proto::sound::FOLK, 7);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::*;

    const SEED: shared::gen::Seed = shared::gen::Seed::current(20251);

    fn meadow() -> (Server, i32) {
        let mut srv = Server::new(SEED.n, None);
        srv.spawning = false;
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -4..=20 {
            for x in -4..=20 {
                for dy in -2..=6 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.tick = 4000;
        (srv, y)
    }

    fn run(srv: &mut Server, n: u32) {
        for _ in 0..n {
            srv.tick += 1;
            srv.tick_mobs();
            srv.tick_drops();
        }
    }

    fn folk(srv: &Server, id: u32) -> &crate::village::Folk {
        &srv.mobs.iter().find(|m| m.id == id).unwrap().folk
    }

    /// Le sac : huit cases, les piles se completent ; la nourriture et la digestion.
    #[test]
    fn the_pack_and_the_food() {
        let mut f = crate::village::Folk::default();
        assert!(f.stow(Stack::new(BREAD, 3)).is_none());
        assert!(f.stow(Stack::new(CARROT_ITEM, 2)).is_none());
        assert_eq!(f.food(), 14);
        f.eat_and_digest();
        // 3 pains (12) mangés ; il reste 2 carottes.
        assert_eq!((f.count(BREAD), f.count(CARROT_ITEM), f.food()), (0, 2, 2));
        for _ in 0..8 {
            f.stow(Stack::new(SEEDS, 64));
        }
        assert_eq!(f.pack.len(), 8);
        assert!(f.stow(Stack::new(WHEAT_ITEM, 1)).is_some(), "plein");
    }

    /// Deux villageois nourris, un futon libre : un petit nait et le prend ; ils ont mange et attendent. Sans futon
    /// libre, rien.
    #[test]
    fn two_fed_villagers_have_a_child_if_a_bed_is_free() {
        let (mut srv, y) = meadow();
        // Trois futons d'une case : deux pour les parents, un pour le petit.
        for x in [2, 4, 6] {
            srv.world.set([x, y, 14], BED, 0);
        }
        srv.time = 1000.0 / 24000.0;
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(5.5, y as f64, 5.5), 0.0, 20.0);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(8.5, y as f64, 5.5), 0.0, 20.0);
        for id in [a, b] {
            srv.mobs.iter_mut().find(|m| m.id == id).unwrap().folk.stow(Stack::new(BREAD, 3));
        }
        run(&mut srv, 450);
        srv.mettre_bas();
        let babies: Vec<&mobs::Mob> = srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age < 0.0).collect();
        assert_eq!(babies.len(), 1, "un petit");
        let bed = babies[0].folk.bed.expect("son futon");
        assert!(folk(&srv, a).bed != Some(bed) && folk(&srv, b).bed != Some(bed));
        assert_eq!((folk(&srv, a).food(), folk(&srv, b).food()), (0, 0), "ils ont mange");
        assert!(srv.mobs.iter().find(|m| m.id == a).unwrap().breed_cd > 0.0);

        // Plus de futon libre : nourris de nouveau, ils n'ont pas d'autre petit.
        for id in [a, b] {
            let m = srv.mobs.iter_mut().find(|m| m.id == id).unwrap();
            m.breed_cd = 0.0;
            m.folk.stow(Stack::new(BREAD, 3));
        }
        run(&mut srv, 450);
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::VILLAGER && m.age < 0.0).count(), 1, "pas de futon, pas de petit");
    }

    /// Le paysan recolte le ble mur, ramasse sa recolte et replante ; a son composteur, il fait du pain et composte
    /// ses graines en trop. Un villageois ramasse le pain qu'on lui jette, pas sans la regle `mobGriefing`.
    #[test]
    fn the_farmer_harvests_replants_and_bakes() {
        let (mut srv, y) = meadow();
        let site = [6, y, 4];
        srv.world.set(site, COMPOSTER, 0);
        for z in 7..=9 {
            for x in 5..=7 {
                srv.world.set([x, y - 1, z], FARMLAND, 0);
                srv.world.set([x, y, z], WHEAT, crop_meta(CROP_RIPE));
            }
        }
        // Le sentier au milieu du champ, ou il marche.
        srv.world.set([6, y - 1, 8], STONE, 0);
        srv.world.set([6, y, 8], AIR, 0);
        srv.time = 3000.0 / 24000.0;
        let v = srv.next_drop;
        srv.spawn_mob(mk::VILLAGER, Vec3::new(6.5, y as f64, 5.5), 0.0, 20.0);
        if let Some(m) = srv.mobs.iter_mut().find(|m| m.id == v) {
            m.folk = crate::village::Folk::of(trade::FARMER, 1);
            m.folk.job = Some(site);
            m.folk.xp = 1;
        }
        run(&mut srv, 900);
        let ripe_left = (7..=9).flat_map(|z| (5..=7).map(move |x| [x, y, z])).filter(|p| srv.world.get(*p).is_some_and(|(b, m)| b == WHEAT && crop_stage(m) >= CROP_RIPE)).count();
        assert_eq!(ripe_left, 0, "tout est recolte");
        let replanted = (7..=9).flat_map(|z| (5..=7).map(move |x| [x, y, z])).filter(|p| srv.world.get(*p).is_some_and(|(b, m)| b == WHEAT && crop_stage(m) < CROP_RIPE)).count();
        assert!(replanted >= 6, "replante : {replanted}");
        let f = folk(&srv, v);
        assert!(f.count(WHEAT_ITEM) + 3 * f.count(BREAD) >= 6, "sa recolte : {:?}", f.pack);

        // Au composteur : 9 ble donnent 3 pains ; 25 graines en trop, il en composte 15 (il en garde 10).
        let m = srv.mobs.iter_mut().find(|m| m.id == v).unwrap();
        m.folk.pack.clear();
        m.folk.stow(Stack::new(WHEAT_ITEM, 10));
        m.folk.stow(Stack::new(SEEDS, 25));
        // (Le composteur vide : il a pu le remplir en travaillant.)
        let bin = srv.world.get(site).unwrap().0;
        srv.world.set(site, bin, 0);
        let mut m = srv.mobs.swap_remove(srv.mobs.iter().position(|m| m.id == v).unwrap());
        srv.en_tour(0, |t| t.farmer_compost(&mut m, site));
        assert_eq!((m.folk.count(BREAD), m.folk.count(WHEAT_ITEM)), (3, 1));
        let seeds = m.folk.count(SEEDS);
        // (Quinze graines ne pesent presque rien : le bac n'en est pas plus plein.)
        assert!(seeds == 10 && srv.world.get(site).unwrap().1 < 2, "{seeds}");
        // Mur, il l'epand sur les champs d'a cote.
        let azote = |s: &mut Server| (5..=7).flat_map(|x| (7..=9).map(move |z| [x, y - 1, z])).filter(|p| s.world.get(*p).is_some_and(|b| b.0 == FARMLAND)).collect::<Vec<_>>().into_iter().map(|p| s.champ_mut(p).sol.frais_n).sum::<f64>();
        let avant = azote(&mut srv);
        srv.world.set(site, COMPOSTER, 8);
        srv.en_tour(0, |t| t.farmer_compost(&mut m, site));
        assert!(azote(&mut srv) > avant + 100.0 && srv.world.get(site).unwrap().1 < 2, "{avant} {}", azote(&mut srv));
        srv.mobs.push(m);

        // Le pain jete a ses pieds : il le ramasse ; sans `mobGriefing`, non.
        let at = srv.mobs.iter().find(|m| m.id == v).unwrap().pos;
        srv.spawn_drop(at + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(BREAD, 2), 0.0);
        srv.folk_pickup();
        assert_eq!(folk(&srv, v).count(BREAD), 5);
        srv.game.set(shared::gamerules::MOB_GRIEFING, "false").unwrap();
        srv.spawn_drop(at + Vec3::Y * 0.3, Vec3::ZERO, Stack::new(BREAD, 2), 0.0);
        srv.folk_pickup();
        assert_eq!(folk(&srv, v).count(BREAD), 5, "la regle l'en empeche");
    }

    /// Le villageois prodigue jette la moitie de son pain a celui qui a faim.
    #[test]
    fn villagers_share_their_food() {
        let (mut srv, y) = meadow();
        srv.time = 1000.0 / 24000.0;
        let (a, b) = (srv.next_drop, srv.next_drop + 1);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(5.5, y as f64, 5.5), 0.0, 20.0);
        srv.spawn_mob(mk::VILLAGER, Vec3::new(7.0, y as f64, 5.5), 0.0, 20.0);
        let m = srv.mobs.iter_mut().find(|m| m.id == a).unwrap();
        m.folk.stow(Stack::new(BREAD, 8));
        m.breed_cd = 300.0;
        srv.mobs.iter_mut().find(|m| m.id == b).unwrap().breed_cd = 300.0;
        let (i, j) = (srv.mobs.iter().position(|m| m.id == a).unwrap(), srv.mobs.iter().position(|m| m.id == b).unwrap());
        srv.folk_share(i, j);
        assert_eq!(folk(&srv, a).count(BREAD), 4);
        for _ in 0..60 {
            srv.tick += 1;
            srv.tick_drops();
            srv.folk_pickup();
        }
        assert_eq!(folk(&srv, b).count(BREAD), 4, "il l'a ramasse");
    }
}

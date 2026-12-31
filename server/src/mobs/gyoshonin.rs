//! Le gyoshonin, le marchand ambulant, et ses deux kamoshika (WanderingTrader, WanderingTraderSpawner, TraderLlama
//! de Minecraft 26.3) :
//! - toutes les 24 000 ticks (compte par pas de 1 200), si la regle le permet, une chance de 25 %, puis 50 %, puis
//!   75 % ; un joueur au hasard, et encore une chance sur dix ; il apparait alors pres du bonsho le plus proche a
//!   48 blocs de ce joueur (ou du joueur), en dix essais a 48 blocs, sur un sol ferme ; deux kamoshika en laisse
//!   naissent a 4 blocs de lui ; la chance retombe a 25 % ;
//! - il s'en va apres 48 000 ticks (pas pendant qu'on commerce avec lui) ; ses kamoshika avec lui, tant qu'il les
//!   tient (sinon, laissees libres, elles comptent leur propre delai ; apprivoisees ou tenues, elles restent) ;
//! - neuf offres : deux rachats, deux articles rares, cinq ordinaires (`shared::trade::trader_offers`), sans
//!   reassort ;
//! - la nuit, il boit un remede d'invisibilite (3 minutes) ; le jour, invisible, il boit du lait ;
//! - il fuit les oni a 8 blocs, s'eloigne de qui le frappe, et ne s'ecarte pas a plus de 16 blocs de son but ;
//! - les oni le chassent comme les villageois ; ses kamoshika crachent sur qui le frappe.
use super::*;
use compagnons::Foe;
use shared::proto::Tether;

/// Les ticks avant de partir (WanderingTrader.despawnDelay).
const STAY: i64 = 48_000;
/// Le remede d'invisibilite qu'il boit : 3 minutes ; et le temps de boire (32 ticks).
const INVISIBLE: i32 = 3_600;
const DRINK: i32 = 32;
/// Il ne s'ecarte pas a plus de 16 blocs de son but (restrictTo).
const ROAM: f64 = 16.0;
/// Il fuit les oni a 8 blocs (AvoidEntityGoal).
const AVOID: f64 = 8.0;
/// L'etat montre : invisible.
pub(crate) const HIDDEN: i16 = 1;

/// Les cles de son etat gardees dans `folk.more`.
const K_LEFT: u8 = 5;
const K_HOME: u8 = 6;
const K_LLAMA: u8 = 9;
const K_INVISIBLE: u8 = 10;

/// Ce que fait un gyoshonin, ou une de ses kamoshika.
#[derive(Clone, Copy, Default)]
pub(crate) struct Peddler {
    /// Les ticks avant de partir ; 0 : il reste (ne d'une commande).
    pub(crate) left: i64,
    /// Son but : le bonsho ou le joueur pres duquel il est apparu.
    pub(crate) home: Option<Vec3>,
    /// Une kamoshika de marchand (TraderLlama).
    pub(crate) llama: bool,
    /// Les ticks d'invisibilite qui restent, et ceux de la gorgee en cours (le lait si `milk`).
    pub(crate) invisible: i32,
    drink: i32,
    milk: bool,
    /// La peur d'un coup (PanicGoal) : ses secondes, d'ou.
    scared: f64,
    from: Vec3,
    shown: i16,
}
crate::coutures::suit!(Peddler: home, from);

pub(crate) fn shown_state(m: &Mob) -> Option<i16> {
    (m.kind == mk::GYOSHONIN).then(|| if m.peddle.invisible > 0 { HIDDEN } else { 0 })
}

/// Ce qu'on garde d'un gyoshonin ou d'une de ses kamoshika : son delai, son but, son invisibilite.
pub(crate) fn keep(m: &Mob) -> Option<crate::village::Folk> {
    if m.kind != mk::GYOSHONIN && !m.peddle.llama {
        return None;
    }
    let mut f = m.folk.clone();
    let p = &m.peddle;
    f.more.retain(|x| ![K_LEFT, K_HOME, K_HOME + 1, K_HOME + 2, K_LLAMA, K_INVISIBLE].contains(&x.0));
    f.more.push((K_LEFT, p.left));
    f.more.push((K_INVISIBLE, p.invisible as i64));
    if p.llama {
        f.more.push((K_LLAMA, 1));
    }
    if let Some(h) = p.home {
        f.more.extend([(K_HOME, h.x.floor() as i64), (K_HOME + 1, h.y.floor() as i64), (K_HOME + 2, h.z.floor() as i64)]);
    }
    Some(f)
}

/// Relit ce qu'on en a garde.
pub(crate) fn restore(m: &mut Mob) {
    let get = |k: u8| m.folk.more.iter().find(|x| x.0 == k).map(|x| x.1);
    m.peddle.left = get(K_LEFT).unwrap_or(0);
    m.peddle.llama = get(K_LLAMA) == Some(1);
    m.peddle.invisible = get(K_INVISIBLE).unwrap_or(0) as i32;
    if let (Some(x), Some(y), Some(z)) = (get(K_HOME), get(K_HOME + 1), get(K_HOME + 2)) {
        m.peddle.home = Some(Vec3::new(x as f64 + 0.5, y as f64, z as f64 + 0.5));
    }
}

impl Server {
    fn extra(&self, k: u8, or: i64) -> i64 {
        self.world.extra.iter().find(|x| x.0 == k).map_or(or, |x| x.1)
    }

    fn set_extra(&mut self, k: u8, v: i64) {
        self.world.extra.retain(|x| x.0 != k);
        self.world.extra.push((k, v));
    }

    /// WanderingTraderSpawner : vingt fois par jour, le delai baisse de 1 200 ; a zero, il repart de 24 000 et l'on
    /// tente sa chance.
    pub(crate) fn trader_spawner(&mut self) {
        if self.dim != shared::terre::JAPON || !self.spawning {
            return;
        }
        // (Vingt fois par jour du monde.)
        let coups = self.battements(1200.0 * crate::temps::GRAIN) as i64;
        if coups == 0 {
            return;
        }
        let delay = self.extra(1, 24_000) - 1200 * coups;
        if delay > 0 {
            self.set_extra(1, delay);
            return;
        }
        self.set_extra(1, 24_000);
        if !self.game.on(shared::gamerules::SPAWN_WANDERING_TRADERS) {
            return;
        }
        let chance = self.extra(2, 25);
        self.set_extra(2, (chance + 25).clamp(25, 75));
        if self.rng.range(0, 100) > chance as i32 {
            return;
        }
        if self.spawn_trader() {
            self.set_extra(2, 25);
        }
    }

    /// Un joueur au hasard, une chance sur dix, le bonsho le plus proche a 48 blocs : dix essais pour le poser.
    /// Vrai s'il est venu, ou s'il n'y avait personne.
    fn spawn_trader(&mut self) -> bool {
        let players: Vec<Vec3> = self.clients.values().filter(|c| c.ready && !c.dead && c.dim == shared::terre::JAPON).map(|c| Vec3::from(c.pos)).collect();
        if players.is_empty() {
            return true;
        }
        let p = players[self.rng.range(0, players.len() as i32) as usize];
        if self.rng.range(0, 10) != 0 {
            return false;
        }
        let bell = self.nearest_bell(p, 48.0);
        let center = bell.map_or(p, |b| Vec3::new(b[0] as f64 + 0.5, b[1] as f64, b[2] as f64 + 0.5));
        let Some(at) = self.ground_near(center, 48, 10) else { return false };
        self.trader_arrives(at, center, true);
        true
    }

    /// Le gyoshonin et ses deux kamoshika, en `at` ; `stay` : il repartira.
    pub(crate) fn trader_arrives(&mut self, at: Vec3, home: Vec3, stay: bool) -> u32 {
        let id = self.next_drop;
        self.spawn_mob(mk::GYOSHONIN, at, 0.0, mk::max_hp(mk::GYOSHONIN));
        let seed = ((self.rng.next() as u64) << 32) | self.rng.next() as u64;
        if let Some(m) = self.mobs.iter_mut().find(|m| m.id == id) {
            m.folk.seed = seed;
            m.folk.offers = shared::trade::trader_offers(seed);
            m.peddle.home = Some(home);
            m.peddle.left = if stay { STAY } else { 0 };
        }
        for _ in 0..2 {
            let Some(p) = self.ground_near(at, 4, 10) else { continue };
            let l = self.next_drop;
            self.spawn_mob(mk::KAMOSHIKA, p, 0.0, mk::max_hp(mk::KAMOSHIKA));
            if let Some(m) = self.mobs.iter_mut().find(|m| m.id == l) {
                m.peddle.llama = true;
                m.peddle.left = if stay { STAY - 1 } else { 0 };
                m.leash.to = Some(Tether::Mob(id));
            }
        }
        id
    }

    /// Le bonsho le plus proche a `r` blocs.
    pub(super) fn nearest_bell(&self, p: Vec3, r: f64) -> Option<[i32; 3]> {
        let n = (r / 16.0).ceil() as i32;
        let (cx, cz) = ((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4);
        let mut best: Option<([i32; 3], f64)> = None;
        for kz in cz - n..=cz + n {
            for kx in cx - n..=cx + n {
                let Some(list) = self.world.pois.get(&(kx, kz)) else { continue };
                for q in list {
                    if self.world.get(*q).is_none_or(|(b, _)| !shared::bonsho::est(b)) {
                        continue;
                    }
                    let d = Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5).distance(p);
                    if d <= r && best.is_none_or(|b| d < b.1) {
                        best = Some((*q, d));
                    }
                }
            }
        }
        best.map(|b| b.0)
    }

    /// Une place a la surface a `r` blocs (de -r a r-1) : un sol ferme (pas de feuillage ni d'eau), deux cases libres.
    fn ground_near(&mut self, c: Vec3, r: i32, tries: u32) -> Option<Vec3> {
        for _ in 0..tries {
            let x = c.x.floor() as i32 + self.rng.range(-r, r);
            let z = c.z.floor() as i32 + self.rng.range(-r, r);
            if !self.world.chunks.contains_key(&(x >> 4, z >> 4)) {
                continue;
            }
            let Some(top) = self.top_solid_any(x, z) else { continue };
            let Some((b, meta)) = self.world.get([x, top, z]) else { continue };
            if !blocks::solid(b, meta) || blocks::foliage(b) {
                continue;
            }
            let free = (1..3).all(|k| self.world.get([x, top + k, z]).is_some_and(|(b, m)| !blocks::solid(b, m) && b != WATER && b != LAVA));
            if free {
                return Some(Vec3::new(x as f64 + 0.5, (top + 1) as f64, z as f64 + 0.5));
            }
        }
        None
    }

    /// Clic droit sur le gyoshonin : ses offres (tirees la premiere fois, s'il n'en a pas).
    pub(crate) fn trader_open(&mut self, id: u32, mob: u32) {
        let Some(m) = self.mobs.iter_mut().find(|m| m.id == mob && m.kind == mk::GYOSHONIN && m.hp > 0.0) else { return };
        if m.folk.offers.is_empty() {
            if m.folk.seed == 0 {
                m.folk.seed = 0x5EED ^ mob as u64;
            }
            m.folk.offers = shared::trade::trader_offers(m.folk.seed);
        }
        let at = cell(m.pos);
        if m.peddle.drink > 0 {
            self.sound(at, shared::proto::sound::GYOSHONIN, 3);
            return;
        }
        self.open_window(id, crate::Win::Trade(mob));
        self.send_trades(id, mob);
    }

    /// On frappe le gyoshonin : ses kamoshika crachent sur l'agresseur (TraderLlamaDefendWanderingTraderGoal).
    pub(crate) fn trader_struck(&mut self, mob: u32, foe: Foe) {
        if !self.mobs.iter().any(|m| m.id == mob && m.kind == mk::GYOSHONIN) {
            return;
        }
        let llamas: Vec<u32> = self.mobs.iter().filter(|m| m.peddle.llama && m.leash.to == Some(Tether::Mob(mob))).map(|m| m.id).collect();
        for l in llamas {
            self.steed_struck(l, foe);
        }
    }

    /// La demonstration « gyoshonin » : le marchand et ses deux kamoshika, en plein jour.
    pub(crate) fn demo_trader(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -3..=14 {
            for x in -12i32..=12 {
                let p = [o[0] + x, o[2] + z];
                self.world.ensure((p[0] >> 4, p[1] >> 4));
                for dy in -3..30 {
                    self.world.set([p[0], o[1] + dy, p[1]], if dy < 0 { GRASS } else { AIR }, 0);
                }
            }
        }
        self.time = 6000.0 / 24000.0;
        let at = Vec3::new(o[0] as f64 + 0.5, o[1] as f64, o[2] as f64 + 5.0);
        let id = self.trader_arrives(at, at, false);
        for (k, m) in self.mobs.iter_mut().filter(|m| m.id == id || m.leash.to == Some(Tether::Mob(id))).enumerate() {
            if m.id != id {
                m.pos = Vec3::new(o[0] as f64 + if k == 1 { 2.6 } else { -2.0 }, o[1] as f64, o[2] as f64 + 6.5);
            }
            m.yaw = std::f64::consts::PI;
            (m.wander, m.timer) = (Vec3::ZERO, 1000.0);
        }
        self.world.updates.clear();
    }
}

fn cell(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

impl crate::tour::Tour<'_> {
    /// Ce que fait le gyoshonin a ce tick : partir, boire, commercer, fuir, revenir a son but.
    #[allow(clippy::too_many_arguments)]
    pub(super) fn trader_step(&mut self, m: &mut Mob, scene: &compagnons::Scene, buyers: &HashMap<u32, Vec3>, speed: f64, paths: &mut u32, acts: &mut Vec<Act>) -> Option<(Vec3, Option<Vec3>)> {
        let s = shown_state(m).unwrap_or(0);
        if s != m.peddle.shown {
            m.peddle.shown = s;
            acts.push(Act::Send(ServerMsg::MobState { id: m.id, state: s, metier: 0 }));
        }
        let buyer = buyers.get(&m.id).copied();
        // Son depart : le delai ne court pas pendant qu'on commerce avec lui.
        if m.peddle.left > 0 && buyer.is_none() {
            m.peddle.left = (m.peddle.left - self.srv.battements(crate::temps::GRAIN) as i64).max(0);
            if m.peddle.left == 0 {
                m.dead = true;
                acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::BETE, pitch: shared::proto::sound::BETE_GYOSHONIN_PART }));
                return None;
            }
        }
        m.peddle.invisible = (m.peddle.invisible - 1).max(0);
        // La peur d'un coup : il s'eloigne (PanicGoal, a 0,5).
        if m.panic > 0.0 {
            (m.peddle.scared, m.peddle.from) = (m.panic, m.flee_from);
            m.panic = 0.0;
        }
        let t = (self.srv.moment_en(m.pos).1 * 24000.0).rem_euclid(24000.0);
        let night = (13_000.0..23_000.0).contains(&t);
        // La gorgee en cours : il ne bouge pas.
        if m.peddle.drink > 0 {
            m.peddle.drink -= 1;
            if m.peddle.drink == 0 {
                m.peddle.invisible = if m.peddle.milk { 0 } else { INVISIBLE };
                m.hand = None;
            }
            return Some((Vec3::ZERO, None));
        }
        // UseItemGoal : le remede la nuit s'il n'est pas invisible, le lait le jour s'il l'est.
        if buyer.is_none() && ((night && m.peddle.invisible == 0) || (!night && m.peddle.invisible > 0)) {
            m.peddle.milk = !night;
            m.peddle.drink = DRINK;
            m.hand = Some(if night { shared::potion::stack(items::POTION, shared::potion::INVISIBILITY) } else { Stack::new(items::MILK_BUCKET, 1) });
            acts.push(Act::Send(ServerMsg::Sound { pos: cell(m.pos), kind: shared::proto::sound::GYOSHONIN, pitch: if night { 0 } else { 1 } }));
            return Some((Vec3::ZERO, None));
        }
        // On commerce avec lui : il se tient face a l'acheteur.
        if let Some(p) = buyer {
            return Some((Vec3::ZERO, Some(Vec3::new(p.x - m.pos.x, 0.0, p.z - m.pos.z))));
        }
        let away = |from: Vec3| Vec3::new(m.pos.x - from.x, 0.0, m.pos.z - from.z).normalize_or_zero();
        if m.peddle.scared > 0.0 {
            m.peddle.scared -= DT;
            let dir = away(m.peddle.from);
            return Some((dir * speed * mk::pace(0.5), Some(dir)));
        }
        // AvoidEntityGoal : un oni a 8 blocs, un nobushi a 15, il s'en eloigne.
        let dread = |k: shared::mobs::Espece| match k {
            _ if mk::oni_kind(k) => AVOID,
            mk::NOBUSHI => 15.0,
            mk::ONMYOJI => 12.0,
            mk::SANZOKU | mk::SHIKIGAMI => 8.0,
            // G9 : le tatari-gami (le zoglin) a 10.
            mk::TATARIGAMI => 10.0,
            _ => 0.0,
        };
        let oni = scene.bodies.iter().filter(|b| b.pos.distance(m.pos) < dread(b.kind)).min_by(|a, b| a.pos.distance(m.pos).total_cmp(&b.pos.distance(m.pos)));
        if let Some(o) = oni {
            let dir = away(o.pos);
            return Some((dir * speed * mk::pace(0.5), Some(dir)));
        }
        // Trop loin de son but : il y revient.
        if let Some(h) = m.peddle.home.filter(|h| h.distance(m.pos) > ROAM) {
            return Some((steer(&self.srv.world, m, h, speed, self.srv.rules.difficulty, &mut self.rng, paths), None));
        }
        None
    }

    /// Une kamoshika de marchand : tenue par lui, elle part avec lui ; libre (ni apprivoisee, ni tenue, ni montee),
    /// elle compte son propre delai.
    pub(super) fn trader_llama_step(&mut self, m: &mut Mob, peddlers: &HashMap<u32, i64>) {
        if !m.peddle.llama {
            return;
        }
        if let Some(Tether::Mob(t)) = m.leash.to {
            if let Some(left) = peddlers.get(&t) {
                m.peddle.left = *left;
                return;
            }
        }
        if m.peddle.left > 0 && m.leash.to.is_none() && !montures::tamed(m) && m.ride.seats.is_empty() {
            m.peddle.left = (m.peddle.left - self.srv.battements(crate::temps::GRAIN) as i64).max(0);
            if m.peddle.left == 0 {
                m.dead = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn meadow() -> (Server, i32) {
        let mut srv = Server::new(20251, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        let y = shared::chunk::SEA + 4;
        for z in -24..=40 {
            for x in -24..=40 {
                for dy in -2..=40 {
                    srv.world.set([x, y + dy, z], if dy < 0 { STONE } else { AIR }, 0);
                }
            }
        }
        srv.world.updates.clear();
        srv.tick = 30000;
        srv.time = 0.25;
        (srv, y)
    }

    fn player(srv: &mut Server, at: [f64; 3]) {
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = crate::Client::new(tx, at);
        c.ready = true;
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
    }

    /// Le compteur : une tentative toutes les 24 000 ticks ; la chance monte de 25 en 25 jusqu'a 75, et retombe a
    /// 25 quand il vient.
    #[test]
    fn the_spawner_counts_and_raises_its_chance() {
        let (mut srv, y) = meadow();
        player(&mut srv, [8.5, y as f64, 8.5]);
        // Vingt visites par jour du monde.
        let part = 1200.0 * crate::temps::GRAIN;
        srv.temps.age = 0.5 * part;
        srv.ecouler(part);
        srv.trader_spawner();
        assert_eq!(srv.extra(1, 0), 22_800);
        let mut came = false;
        for k in 2..2000u64 {
            srv.tick = 1200 * k;
            srv.ecouler(part);
            srv.trader_spawner();
            if srv.mobs.iter().any(|m| m.kind == mk::GYOSHONIN) {
                came = true;
                break;
            }
            assert!((25..=75).contains(&srv.extra(2, 25)));
        }
        assert!(came, "il finit par venir");
        assert_eq!(srv.extra(2, 0), 25);
        let t = srv.mobs.iter().find(|m| m.kind == mk::GYOSHONIN).unwrap().id;
        assert_eq!(srv.mobs.iter().filter(|m| m.kind == mk::KAMOSHIKA && m.leash.to == Some(Tether::Mob(t))).count(), 2);
        // Sans la regle, plus rien.
        srv.game.set(shared::gamerules::SPAWN_WANDERING_TRADERS, "false").unwrap();
        srv.set_extra(1, 1200);
        srv.set_extra(2, 75);
        srv.ecouler(part);
        srv.trader_spawner();
        assert_eq!(srv.extra(2, 0), 75);
    }

    /// Neuf offres ; un rachat paie en koban ; il s'en va a son heure avec ses kamoshika ; la nuit, il boit son
    /// remede et devient invisible.
    #[test]
    fn the_trader_trades_drinks_and_leaves() {
        let (mut srv, y) = meadow();
        srv.spawning = false;
        player(&mut srv, [8.5, y as f64, 6.0]);
        let t = srv.trader_arrives(Vec3::new(8.5, y as f64, 8.5), Vec3::new(8.5, y as f64, 8.5), true);
        srv.trader_open(1, t);
        let offers = srv.mobs.iter().find(|m| m.id == t).unwrap().folk.offers.clone();
        assert_eq!(offers.len(), 9);
        // Le premier rachat : on lui donne ce qu'il veut, il paie.
        let o = offers[0];
        if let Some(c) = srv.clients.get_mut(&1) {
            c.inv[0] = Some(Stack::new(o.cost.id, o.cost.n));
        }
        srv.trade(1, 0);
        assert!(srv.clients[&1].inv.iter().flatten().any(|s| s.id == items::KOBAN && s.n == o.out.n));

        // La nuit : il boit son remede, puis il est invisible.
        if let Some(c) = srv.clients.get_mut(&1) {
            c.window = crate::Win::None;
        }
        srv.time = 15000.0 / 24000.0;
        for _ in 0..40 {
            srv.tick += 1;
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().find(|m| m.id == t).unwrap().peddle.invisible > 0);

        // Son depart : lui et ses kamoshika s'en vont ensemble.
        srv.mobs.iter_mut().find(|m| m.id == t).unwrap().peddle.left = 3;
        for _ in 0..4 {
            srv.tick += 1;
            srv.ecouler(crate::temps::GRAIN);
            srv.tick_mobs();
        }
        assert!(srv.mobs.iter().all(|m| m.kind != mk::GYOSHONIN && !m.peddle.llama), "partis");
        assert!(srv.drops.iter().all(|d| d.stack.id != items::TSUNA), "sans laisser de tsuna");
    }
}

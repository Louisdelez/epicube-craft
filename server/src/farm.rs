//! Ferme et cuisine : engrais, compost, cueillette du the, peche, oeufs, foyer irori et repas.
use super::*;
use shared::blocks::*;
use shared::signal::add;

/// Ligne a l'eau : ou elle est, quand ca mordra, et si le joueur a ete prevenu.
pub(crate) struct Fishing {
    pos: [i32; 3],
    bite: Instant,
    told: bool,
}

/// Secondes pour cuire un aliment sur le foyer irori.
const IRORI_TIME: f64 = 30.0;
/// Apres la touche, on a deux secondes pour ferrer.
const BITE_WINDOW: f64 = 2.0;

/// Ce qu'on remonte au bout de la ligne : surtout du poisson, parfois un rebut, rarement un tresor.
/// Un tirage de 0 a 1 tire d'une graine (l'usure des tresors peches).
fn rng_dur(seed: u64) -> f64 {
    (seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) >> 11) as f64 / (1u64 << 53) as f64
}

/// Ce que remonte la ligne, comme la table de peche de Minecraft : poissons (85), objets perdus (10),
/// tresors (5) ; chaque niveau de Chance de la mer (`luck`) retire 1 aux poissons et 2 aux objets perdus, et
/// ajoute 2 aux tresors.
pub(crate) fn fishing_loot(rng: &mut Rng, luck: u8) -> Stack {
    let l = luck as f64;
    let (fish, junk, treasure) = (85.0 - l, (10.0 - 2.0 * l).max(0.0), 5.0 + 2.0 * l);
    let (k, r) = (rng.d() * (fish + junk + treasure), rng.d());
    let kind = if k < fish { 0.0 } else if k < fish + junk { 0.9 } else { 1.0 };
    let id = if kind < 0.85 {
        if r < 0.87 {
            items::RAW_FISH
        } else {
            items::FUGU
        }
    } else if kind < 0.95 {
        match (r * 6.0) as u32 {
            0 | 1 => items::NORI,
            2 => items::BONE,
            3 => items::BOWL,
            4 => items::STRING,
            _ => items::STICK,
        }
    } else {
        // Un tresor (5 %), comme Minecraft : un arc ou une canne enchantes (niveau 30, tresors compris), un
        // makimono, ou de l'or, une perle, un diamant.
        let seed = (rng.d() * 9.0e18) as u64;
        // Comme Minecraft, l'arc et la canne peches sont tres uses : 0 a 25 % de leur solidite.
        let enchanted = |id: items::Id| Stack { ench: shared::ench::with_levels(id, 30, seed), dur: ((rng_dur(seed) * 0.25 * items::max_dur(id) as f64) as u16).max(1), ..Stack::new(id, 1) };
        return match (r * 6.0) as u32 {
            0 => enchanted(items::YUMI),
            1 => enchanted(items::FISHING_ROD),
            2 => Stack { ench: shared::ench::random_any(seed), ..Stack::new(items::MAKIMONO, 1) },
            3 => Stack::new(items::GOLD_INGOT, 1),
            4 => Stack::new(items::PEARL, 1),
            _ => Stack::new(items::DIAMOND, 1),
        };
    };
    Stack::new(id, 1)
}

impl Server {
    fn held_id(&self, id: u32) -> Option<u16> {
        self.clients.get(&id).and_then(|c| c.held())
    }

    /// Retire un objet de la pile tenue.
    fn consume_held(&mut self, id: u32) {
        if let Some(c) = self.clients.get_mut(&id) {
            if let Some(st) = c.inv[c.sel] {
                c.inv[c.sel] = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                c.inv_dirty = true;
            }
        }
    }

    /// Use d'un cran l'outil tenu.
    pub(crate) fn wear_held(&mut self, id: u32) {
        let roll = self.rng.d();
        if let Some(c) = self.clients.get_mut(&id) {
            c.wear(1, roll);
        }
    }

    /// Clic droit lie a la ferme ou a la cuisine. Renvoie vrai s'il a ete traite.
    pub(crate) fn farm_use(&mut self, id: u32, pos: [i32; 3], place: [i32; 3], b: B, m: u8) -> bool {
        let held = self.held_id(id);
        match b {
            // Cueillette : le theier garde ses branches et refera des pousses.
            TEA if m >= 3 => {
                let n = self.rng.range(2, 4) as u8;
                self.world.set(pos, TEA, 1);
                self.drop_at_block(pos, Stack::new(items::TEA_LEAF, n));
                return true;
            }
            COMPOSTER => {
                if m >= 8 {
                    self.world.set(pos, COMPOSTER, 0);
                    self.drop_at_block(add(pos, [0, 1, 0]), Stack::new(items::FERTILIZER, 1));
                    return true;
                }
                let chance = held.map(items::compost_chance).unwrap_or(0.0);
                if chance <= 0.0 {
                    return false;
                }
                self.consume_held(id);
                // Le premier dechet prend toujours ; a 7 crans, le compost est mur.
                if m == 0 || self.rng.d() < chance {
                    self.world.set(pos, COMPOSTER, if m + 1 >= 7 { 8 } else { m + 1 });
                }
                return true;
            }
            SMOKER => {
                self.world.furnaces.entry(pos).or_default();
                self.open_window(id, Win::Furnace(pos));
                return true;
            }
            IRORI => {
                let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]).filter(|s| craft::grills(s.id)) else { return false };
                let grid = self.world.irori.entry(pos).or_default();
                if grid.len() < 4 {
                    grid.push((Stack { n: 1, ..st }, 0.0));
                    self.consume_held(id);
                    self.world.set(pos, IRORI, 1);
                }
                return true;
            }
            _ => {}
        }
        match held {
            Some(items::FERTILIZER) => {
                if self.fertilize(pos, b, m) {
                    self.consume_held(id);
                    return true;
                }
                false
            }
            Some(items::FISHING_ROD) => {
                self.fish(id, pos, b);
                true
            }
            Some(items::EGG) => {
                // Un oeuf sur huit donne un petit, et une fois sur 32 de ceux-la, quatre.
                self.consume_held(id);
                if self.rng.range(0, 8) == 0 {
                    let n = if self.rng.range(0, 32) == 0 { 4 } else { 1 };
                    let at = Vec3::new(place[0] as f64 + 0.5, place[1] as f64 + 0.1, place[2] as f64 + 0.5);
                    for _ in 0..n {
                        self.spawn_mob(shared::mobs::CHICKEN, at, -shared::mobs::BABY_TIME, shared::mobs::max_hp(shared::mobs::CHICKEN));
                    }
                }
                true
            }
            _ => false,
        }
    }

    /// L'engrais fait pousser d'un coup ce qui prendrait des minutes.
    pub(crate) fn fertilize(&mut self, pos: [i32; 3], b: B, m: u8) -> bool {
        match b {
            // Comme la poudre d'os : 2 a 5 stades d'un coup.
            WHEAT | CARROT | SOY | STEM if crop_stage(m) < CROP_RIPE => {
                let gain = self.rng.range(2, 6) as u8;
                self.world.set(pos, b, crop_meta(crop_stage(m) + gain));
            }
            TEA if m < 3 => {
                self.world.set(pos, b, m + 1);
            }
            // Une chance sur 0,45 de faire avancer la pousse d'une etape (deux avant l'arbre).
            SAPLING => {
                if self.rng.d() < 0.45 {
                    self.advance_tree(pos, m);
                }
            }
            // Une ou deux tiges, tant que la colonne fait moins de 16 et que son sommet n'est pas arrete.
            BAMBOO => {
                let mut top = pos;
                while self.world.get(add(top, [0, 1, 0])).is_some_and(|x| x.0 == BAMBOO) {
                    top = add(top, [0, 1, 0]);
                }
                let mut tall = self.bamboo_below(top) + 1;
                let mut grown = false;
                for _ in 0..self.rng.range(1, 3) {
                    let stopped = self.world.get(top).is_some_and(|(_, tm)| tm & 8 != 0);
                    if tall >= 16 || stopped || !self.world.get(add(top, [0, 1, 0])).is_some_and(|x| x.0 == AIR) {
                        break;
                    }
                    self.grow_bamboo(top, tall);
                    top = add(top, [0, 1, 0]);
                    tall += 1;
                    grown = true;
                }
                return grown;
            }
            // Comme GrassBlock.performBonemeal : 128 marches au hasard depuis la case du dessus, d'autant plus
            // longues qu'on avance, sur l'herbe ; une fleur une fois sur 8, sinon des herbes.
            GRASS => {
                let start = add(pos, [0, 1, 0]);
                'walk: for i in 0..128 {
                    let mut q = start;
                    for _ in 0..i / 16 {
                        let dy = (self.rng.range(0, 3) - 1) * self.rng.range(0, 3) / 2;
                        q = add(q, [self.rng.range(0, 3) - 1, dy, self.rng.range(0, 3) - 1]);
                        let under = self.world.get(add(q, [0, -1, 0])).map_or(AIR, |x| x.0);
                        let here = self.world.get(q).map_or(STONE, |x| x.0);
                        if under != GRASS || blocks::solid(here, 0) {
                            continue 'walk;
                        }
                    }
                    if self.world.get(q).is_some_and(|x| x.0 == AIR) {
                        let plant = if self.rng.range(0, 8) == 0 { FLOWER } else { TALLGRASS };
                        self.world.set(q, plant, 0);
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// Canne a peche : un clic sur l'eau lance la ligne, un autre la remonte.
    fn fish(&mut self, id: u32, pos: [i32; 3], b: B) {
        let now = Instant::now();
        // L'Appat raccourcit l'attente de 5 secondes par niveau ; la Chance de la mer ameliore la prise.
        let rod = self.clients.get(&id).and_then(|c| c.inv[c.sel]).map_or(shared::ench::Ench::NONE, |st| st.ench);
        let lure = rod.level(shared::ench::LURE) as f64;
        let wait = Duration::from_secs_f64((5.0 + self.rng.d() * 25.0 - 5.0 * lure).max(1.0));
        let catch = fishing_loot(&mut self.rng, rod.level(shared::ench::LUCK_OF_THE_SEA));
        let Some(c) = self.clients.get_mut(&id) else { return };
        match c.fishing.take() {
            None if b == WATER => {
                c.fishing = Some(Fishing { pos, bite: now + wait, told: false });
                c.send(ServerMsg::Info { text: "Ligne lancee... attendez la touche".to_string() });
            }
            None => {}
            Some(f) => {
                if f.told && now.duration_since(f.bite).as_secs_f64() <= BITE_WINDOW {
                    c.send(ServerMsg::Info { text: format!("Prise : {}", items::name(catch.id)) });
                    let at = Vec3::from(c.pos) + Vec3::Y * 0.5;
                    self.give(id, catch);
                    self.wear_held(id);
                    // Comme Minecraft : une prise rapporte 1 a 6 points.
                    let xp = self.rng.range(1, 7) as u32;
                    self.spawn_xp(at, xp);
                } else {
                    c.send(ServerMsg::Info { text: "Ligne remontee : rien au bout".to_string() });
                }
            }
        }
    }

    /// Previent les pecheurs quand ca mord ; une touche manquee, et l'attente recommence.
    pub(crate) fn tick_fishing(&mut self) {
        let now = Instant::now();
        let again = Duration::from_secs_f64(5.0 + self.rng.d() * 25.0);
        for c in self.clients.values_mut() {
            let rod = c.held() == Some(items::FISHING_ROD) || c.offhand.is_some_and(|s| s.id == items::FISHING_ROD);
            let (dead, at) = (c.dead, Vec3::from(c.pos));
            let Some(f) = c.fishing.as_mut() else { continue };
            let far = at.distance(Vec3::new(f.pos[0] as f64, f.pos[1] as f64, f.pos[2] as f64)) > 16.0;
            if dead || far || !rod {
                c.fishing = None;
            } else if !f.told && now >= f.bite {
                f.told = true;
                let _ = c.tx.send(ServerMsg::Info { text: "Ca mord ! Remontez la ligne".to_string() });
            } else if f.told && now.duration_since(f.bite).as_secs_f64() > BITE_WINDOW {
                f.told = false;
                f.bite = now + again;
            }
        }
    }

    /// Foyers irori : ce qui est pose dessus cuit en trente secondes, sans combustible.
    pub(crate) fn tick_irori(&mut self) {
        if self.world.irori.is_empty() {
            return;
        }
        let mut done: Vec<([i32; 3], Stack)> = Vec::new();
        let mut cold: Vec<[i32; 3]> = Vec::new();
        for (pos, grid) in self.world.irori.iter_mut() {
            grid.retain_mut(|(st, t)| {
                *t += DT;
                if *t >= IRORI_TIME {
                    done.push((*pos, Stack::new(craft::smelt(st.id).unwrap_or(st.id), 1)));
                }
                *t < IRORI_TIME
            });
            if grid.is_empty() {
                cold.push(*pos);
            }
        }
        for (pos, st) in done {
            self.drop_at_block(add(pos, [0, 1, 0]), st);
        }
        for pos in cold {
            self.world.irori.remove(&pos);
            if self.world.get(pos).is_some_and(|x| x.0 == IRORI) {
                self.world.set(pos, IRORI, 0);
            }
        }
    }

    /// Mange ou boit ce qui est tenu. Renvoie faux si ce n'est pas un aliment.
    pub(crate) fn eat(&mut self, id: u32) -> bool {
        let now = Instant::now();
        let roll = self.rng.d();
        let Some(c) = self.clients.get_mut(&id) else { return false };
        let Some(st) = c.inv[c.sel] else { return false };
        let Some((points, sat)) = items::meal(st.id) else { return false };
        // Le the et la peche celeste se prennent meme le ventre plein (comme le fruit de chorus).
        let tea = st.id == items::GREEN_TEA;
        // En creatif, on mange quand on veut, et rien ne s'use (comme dans Minecraft).
        let creative = c.mode == shared::rules::CREATIVE;
        if (c.hunger >= 20.0 && !items::always_edible(st.id) && !creative) || now < c.next_eat {
            return true;
        }
        c.hunger = (c.hunger + points).min(20.0);
        c.saturation = (c.saturation + sat).min(c.hunger);
        let (effects, chance) = items::food_effects(st.id);
        // Un repas dure 1,6 s (32 ticks) : le client tient le clic droit, le serveur refuse plus rapide.
        c.next_eat = now + Duration::from_millis((items::eat_time(st.id) * 906.0) as u64);
        if !creative {
            c.inv[c.sel] = if st.n > 1 {
                Some(Stack { n: st.n - 1, ..st })
            } else {
                items::leftover(st.id).map(|id| Stack::new(id, 1))
            };
            // Le miel en pile laisse son tokkuri dans le sac.
            if st.n > 1 && st.id == items::HACHIMITSU {
                let _ = items::add_to(&mut c.inv, Stack::new(items::TOKKURI, 1));
            }
        }
        c.inv_dirty = true;
        c.stats_dirty = true;
        if st.id == items::PEACH {
            self.blink(id);
        }
        // Le miel guerit le poison.
        if st.id == items::HACHIMITSU {
            if let Some(c) = self.clients.get_mut(&id) {
                c.effects.list.retain(|e| e.kind != shared::effects::POISON);
                c.effects_dirty = true;
            }
        }
        if roll < chance {
            for e in effects {
                self.give_effect(id, e);
            }
        }
        if tea {
            // Le the vert chasse le poison, la faim et la nausee, puis requinque dix secondes
            // (regeneration I : un point toutes les 2,5 s).
            use shared::effects as fx;
            for k in [fx::POISON, fx::HUNGER, fx::NAUSEA] {
                self.clear_effects(id, Some(k));
            }
            self.give_effect(id, fx::Effect::new(fx::REGENERATION, 0, 200));
        }
        true
    }
}

impl Server {
    /// Aide au developpement : EPICUBE_DEMO=ferme construit une ferme de demonstration devant le joueur.
    pub(crate) fn demo_farm(&mut self) {
        let o = [self.spawn[0].floor() as i32 - 6, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let put = |srv: &mut Server, x: i32, dy: i32, z: i32, b: B, m: u8| {
            let p = [o[0] + x, o[1] + dy, o[2] + z];
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
            srv.world.set(p, b, m);
            p
        };
        for z in -1..=11 {
            for x in -1..=13 {
                put(self, x, -1, z, GRASS, 0);
                for dy in 0..9 {
                    put(self, x, dy, z, AIR, 0);
                }
            }
        }
        // Quatre rangs de cultures, du semis a la recolte, de part et d'autre d'une rigole.
        for (row, crop) in [WHEAT, CARROT, SOY, STEM].into_iter().enumerate() {
            for stage in 0..4 {
                let (x, z) = (stage, if row < 2 { row as i32 } else { row as i32 + 1 });
                put(self, x, -1, z, FARMLAND, 0);
                put(self, x, 0, z, crop, stage as u8);
            }
        }
        for x in 0..4 {
            put(self, x, -1, 2, WATER, 0);
        }
        put(self, 4, 0, 4, KABOCHA, 0);
        // Theiers aux quatre stades, bambous, compost, gril, foyer.
        for stage in 0..4 {
            put(self, 6 + stage, 0, 0, TEA, stage as u8);
        }
        for (x, h) in [(6, 3), (7, 6), (8, 4)] {
            for dy in 0..h {
                put(self, x, dy, 3, BAMBOO, 0);
            }
        }
        put(self, 10, 0, 3, COMPOSTER, 0);
        put(self, 11, 0, 3, COMPOSTER, 4);
        put(self, 12, 0, 3, COMPOSTER, 8);
        put(self, 6, 0, 6, FURNACE, 0);
        let grill = put(self, 8, 0, 6, SMOKER, 0);
        let f = self.world.furnaces.entry(grill).or_default();
        f.input = Some(Stack::new(items::RAW_FISH, 8));
        f.fuel = Some(Stack::new(items::COAL, 4));
        let hearth = put(self, 10, 0, 6, IRORI, 1);
        self.world.irori.insert(hearth, vec![(Stack::new(items::RAW_BIRD, 1), 0.0)]);
        // Satokibi au bord de la rigole, cactus fleuri sur le sable, kama plein d'eau.
        put(self, 4, 0, 2, SATOKIBI, 0);
        put(self, 4, 1, 2, SATOKIBI, 0);
        put(self, 12, -1, 0, SAND, 0);
        put(self, 12, 0, 0, CACTUS, 0);
        put(self, 12, 1, 0, CACTUS, 0);
        put(self, 12, 2, 0, CACTUS_FLOWER, 0);
        put(self, 5, 0, 6, KAMA, 3);
        // Une su-bako pleine de miel, des fleurs, deux mitsubachi qui butinent.
        let hive = put(self, 12, 0, 6, BEEHIVE, blocks::hive_meta(1, 5));
        for x in 11..=13 {
            put(self, x, 0, 8, FLOWER, 0);
        }
        self.world.updates.clear();
        for k in 0..2 {
            let at = Vec3::new(o[0] as f64 + 11.5 + k as f64, o[1] as f64 + 1.4, o[2] as f64 + 7.5);
            self.spawn_mob(shared::mobs::BEE, at, 0.0, shared::mobs::max_hp(shared::mobs::BEE));
            if let Some(b) = self.mobs.last_mut() {
                b.bee.hive = Some(hive);
                b.bee.out = 600.0;
            }
        }
        for (kind, x) in [(shared::mobs::SHEEP, 2.5), (shared::mobs::CHICKEN, 5.5), (shared::mobs::COW, 9.5)] {
            let at = Vec3::new(o[0] as f64 + x, o[1] as f64, o[2] as f64 + 9.5);
            self.spawn_mob(kind, at, 0.0, shared::mobs::max_hp(kind));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], DIRT, 0);
                for dy in 1..=14 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn player(srv: &mut Server, pos: [i32; 3], held: Option<Stack>) -> Receiver<ServerMsg> {
        let (tx, rx) = mpsc::channel();
        let mut c = Client::new(tx, [pos[0] as f64 + 0.5, pos[1] as f64, pos[2] as f64 + 0.5]);
        c.ready = true;
        c.inv[0] = held;
        srv.clients.insert(1, c);
        rx
    }

    fn meta(srv: &Server, p: [i32; 3]) -> u8 {
        srv.world.get(p).map(|x| x.1).unwrap_or(0)
    }

    /// Les regles de Minecraft 26.3 : marcher ne coute rien, courir 0,1 par bloc, sauter 0,05 (0,2 en
    /// courant) ; le soin rapide rend min(saturation, 6) / 6 point toutes les 0,5 s ; le souffle dure 15 s.
    #[test]
    fn hunger_heal_and_breath_follow_minecraft() {
        let (mut srv, c) = lab();
        let _rx = player(&mut srv, c, None);
        let step = |srv: &mut Server, dx: f64| {
            let v = srv.clients.get_mut(&1).unwrap();
            v.pos[0] += dx;
            v.on_ground = true;
            srv.tick_survival();
        };
        let set = |srv: &mut Server, f: &dyn Fn(&mut Client)| f(srv.clients.get_mut(&1).unwrap());
        set(&mut srv, &|v| (v.exhaustion, v.hp) = (0.0, 20.0));
        for _ in 0..10 {
            step(&mut srv, 0.2);
        }
        assert_eq!(srv.clients[&1].exhaustion, 0.0, "marcher ne coute rien");
        srv.on_msg(1, ClientMsg::Sprint(true));
        for _ in 0..10 {
            step(&mut srv, 0.25);
        }
        assert!((srv.clients[&1].exhaustion - 0.25).abs() < 1e-9, "courir : 0,1 par bloc");
        srv.on_msg(1, ClientMsg::Jump);
        assert!((srv.clients[&1].exhaustion - 0.45).abs() < 1e-9, "saut en courant : 0,2");
        srv.on_msg(1, ClientMsg::Sprint(false));
        srv.on_msg(1, ClientMsg::Jump);
        assert!((srv.clients[&1].exhaustion - 0.5).abs() < 1e-9, "saut : 0,05");
        // Ventre presque vide : on ne court pas.
        set(&mut srv, &|v| v.hunger = 6.0);
        srv.on_msg(1, ClientMsg::Sprint(true));
        assert!(!srv.clients[&1].sprinting);

        // Soin rapide : 3 de saturation, 10 ticks -> un demi-point, pour 3 de fatigue.
        set(&mut srv, &|v| (v.hp, v.hunger, v.saturation, v.exhaustion, v.regen_t) = (10.0, 20.0, 3.0, 0.0, 0.0));
        for _ in 0..10 {
            srv.tick_survival();
        }
        let v = &srv.clients[&1];
        assert!((v.hp - 10.5).abs() < 1e-9 && (v.exhaustion - 3.0).abs() < 1e-9, "{} {}", v.hp, v.exhaustion);

        // Souffle : la tete sous l'eau, il reste des bulles a 14 s, plus aucune a 15 s.
        let p = srv.clients[&1].pos;
        let head = [p[0].floor() as i32, (p[1] + 1.62).floor() as i32, p[2].floor() as i32];
        srv.world.set(head, shared::blocks::WATER, 0);
        set(&mut srv, &|v| (v.air, v.hp) = (10.0, 20.0));
        for _ in 0..(14 * 20) {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].air > 0.0 && srv.clients[&1].hp == 20.0);
        for _ in 0..(20 + 25) {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].hp < 20.0, "la noyade commence apres 15 s");
    }

    #[test]
    fn growth_depends_on_water_and_rows() {
        let (mut srv, c) = lab();
        let soil = [c[0], c[1] - 1, c[2]];
        // Terre labouree seche, isolee : le pire cas.
        srv.world.set(soil, FARMLAND, 0);
        srv.world.set(c, WHEAT, 0);
        let dry = srv.growth_chance(c, WHEAT);
        assert!((dry - 1.0 / 13.0).abs() < 1e-4, "seche et seule (2 points) : 1 chance sur 13, obtenu {dry}");
        // Champ entier, humide : le meilleur cas sans voisins de la meme culture. L'eau a 4 blocs humecte la
        // terre au premier tick aleatoire (humidite 7).
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.set([soil[0] + dx, soil[1], soil[2] + dz], FARMLAND, 0);
            }
        }
        srv.world.set([soil[0] + 3, soil[1], soil[2]], WATER, 0);
        assert!((srv.growth_chance(c, WHEAT) - 1.0 / 7.0).abs() < 1e-4, "champ encore sec (4 points) : 1 chance sur 7, l'eau ne compte qu'une fois la terre humide");
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.random_tick([soil[0] + dx, soil[1], soil[2] + dz]);
            }
        }
        assert_eq!(meta(&srv, soil), 7, "humidite 7 pres de l'eau");
        let best = srv.growth_chance(c, WHEAT);
        assert!((best - 1.0 / 3.0).abs() < 1e-4, "irrigue et entoure : 1 chance sur 3, obtenu {best}");
        // La meme culture en diagonale gene : la vitesse est divisee.
        srv.world.set([c[0] + 1, c[1], c[2] + 1], WHEAT, 0);
        let crowded = srv.growth_chance(c, WHEAT);
        assert!(crowded < best, "serre : {crowded}");
        // En rangs alternes avec une autre culture, pas de gene.
        srv.world.set([c[0] + 1, c[1], c[2] + 1], AIR, 0);
        srv.world.set([c[0] + 1, c[1], c[2]], SOY, 0);
        assert!((srv.growth_chance(c, WHEAT) - best).abs() < 1e-4);

        // A force de ticks, le riz murit ; il ne depasse jamais le dernier stade (7, comme Minecraft).
        for _ in 0..800 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE);
    }

    #[test]
    fn stem_bamboo_and_tea() {
        let (mut srv, c) = lab();
        // Tige de kabocha : mure, elle pose une courge a cote et s'arrete la.
        let soil = [c[0], c[1] - 1, c[2]];
        srv.world.set(soil, FARMLAND, 0);
        srv.world.set([soil[0] + 2, soil[1], soil[2]], WATER, 0);
        srv.world.set(c, STEM, 0);
        for _ in 0..3000 {
            srv.random_tick(c);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE);
        let fruits = |srv: &Server| shared::signal::DIRS4.iter().filter(|d| srv.world.get(add(c, **d)).is_some_and(|x| x.0 == KABOCHA)).count();
        assert_eq!(fruits(&srv), 1, "une seule courge par tige");

        // Bambou : il monte bloc par bloc ; des 11 de haut il peut s'arreter, a 16 il s'arrete.
        let b0 = [c[0] - 4, c[1], c[2] - 4];
        srv.world.set(b0, BAMBOO, 0);
        for _ in 0..900 {
            for dy in 0..18 {
                srv.random_tick([b0[0], b0[1] + dy, b0[2]]);
            }
        }
        let height = (0..18).take_while(|dy| srv.world.get([b0[0], b0[1] + dy, b0[2]]).is_some_and(|x| x.0 == BAMBOO)).count() as i32;
        assert!((12..=16).contains(&height), "{height} de haut");
        assert_eq!(meta(&srv, [b0[0], b0[1] + height - 1, b0[2]]) & 8, 8, "le sommet est arrete");

        // Theier : il se cueille au clic droit et repart du stade 1.
        let tea = [c[0] + 4, c[1], c[2] + 4];
        srv.world.set(tea, TEA, 0);
        for _ in 0..200 {
            srv.random_tick(tea);
        }
        assert_eq!(meta(&srv, tea), 3);
        let _rx = player(&mut srv, [tea[0] + 1, tea[1], tea[2]], None);
        assert!(srv.farm_use(1, tea, tea, TEA, 3));
        assert_eq!(meta(&srv, tea), 1);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::TEA_LEAF));
    }

    #[test]
    fn fertilizer_and_compost() {
        let (mut srv, c) = lab();
        srv.world.set([c[0], c[1] - 1, c[2]], FARMLAND, 0);
        srv.world.set(c, SOY, 0);
        let _rx = player(&mut srv, [c[0] + 1, c[1], c[2]], Some(Stack::new(items::FERTILIZER, 4)));
        // Comme la poudre d'os : 2 a 5 stades par dose ; quatre doses suffisent toujours.
        for _ in 0..4 {
            let m = meta(&srv, c);
            srv.farm_use(1, c, c, SOY, m);
        }
        assert_eq!(crop_stage(meta(&srv, c)), CROP_RIPE, "quatre doses suffisent toujours");
        let ripe = meta(&srv, c);
        let before = srv.clients[&1].inv[0].map(|s| s.n);
        assert!(!srv.farm_use(1, c, c, SOY, ripe), "une plante mure n'en veut plus");
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), before);
        let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(items::BENTO, 1)));

        // Compost : un bento (100 %) fait toujours monter d'un cran ; au septieme, l'engrais est pret.
        let bin = [c[0] - 2, c[1], c[2]];
        srv.world.set(bin, COMPOSTER, 0);
        for step in 1..=7u8 {
            let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(items::BENTO, 1)));
            let m = meta(&srv, bin);
            assert!(srv.farm_use(1, bin, bin, COMPOSTER, m));
            assert_eq!(meta(&srv, bin), if step == 7 { 8 } else { step });
        }
        let _ = srv.clients.get_mut(&1).map(|cl| cl.inv[0] = Some(Stack::new(STONE as u16, 1)));
        assert!(srv.farm_use(1, bin, bin, COMPOSTER, 8));
        assert_eq!(meta(&srv, bin), 0);
        assert!(srv.drops.iter().any(|d| d.stack.id == items::FERTILIZER));
        assert!(!srv.farm_use(1, bin, bin, COMPOSTER, 0), "la pierre ne se composte pas");
    }

    #[test]
    fn meals_saturation_and_effects() {
        let (mut srv, c) = lab();
        let rx = player(&mut srv, c, Some(Stack::new(items::COOKED_MEAT, 2)));
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.hunger = 6.0;
            cl.saturation = 0.0;
        }
        srv.eat(1);
        let cl = &srv.clients[&1];
        assert_eq!((cl.hunger, cl.saturation), (14.0, 12.8));
        assert_eq!(cl.inv[0].map(|s| s.n), Some(1));

        // La saturation part avant la faim, un point par tick au plus (comme dans Minecraft).
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.exhaustion = 8.5;
        }
        srv.tick_survival();
        assert!((srv.clients[&1].saturation - 11.8).abs() < 0.01);
        srv.tick_survival();
        let cl = &srv.clients[&1];
        assert_eq!(cl.hunger, 14.0);
        assert!((cl.saturation - 10.8).abs() < 0.01, "saturation {}", cl.saturation);

        // Le fugu empoisonne ; le the vert guerit et rend son bol.
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::FUGU, 1));
            cl.next_eat = Instant::now();
            cl.hunger = 10.0;
            cl.hp = 20.0;
        }
        srv.eat(1);
        assert_eq!(srv.clients[&1].effects.amp(shared::effects::POISON), Some(1), "poison II");
        for _ in 0..100 {
            srv.tick_survival();
        }
        assert!(srv.clients[&1].hp <= 17.0, "le poison ronge la vie : {}", srv.clients[&1].hp);
        {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.inv[0] = Some(Stack::new(items::GREEN_TEA, 1));
            cl.next_eat = Instant::now();
        }
        srv.eat(1);
        let cl = &srv.clients[&1];
        assert!(!cl.effects.has(shared::effects::POISON) && cl.effects.has(shared::effects::REGENERATION));
        assert_eq!(cl.inv[0].map(|s| s.id), Some(items::BOWL));
        drop(rx);
    }

    #[test]
    fn grill_is_fast_and_hearth_needs_no_fuel() {
        let (mut srv, c) = lab();
        // Fourneau et gril cote a cote, meme contenu : le gril finit deux fois plus vite.
        let (furnace, grill) = ([c[0], c[1], c[2]], [c[0] + 2, c[1], c[2]]);
        srv.world.set(furnace, FURNACE, 0);
        srv.world.set(grill, SMOKER, 0);
        for p in [furnace, grill] {
            let f = srv.world.furnaces.entry(p).or_default();
            f.input = Some(Stack::new(items::RAW_FISH, 1));
            f.fuel = Some(Stack::new(items::COAL, 1));
        }
        let half = (craft::COOK_TIME / 2.0 / DT) as usize + 4;
        for _ in 0..half {
            srv.tick_furnaces();
        }
        assert_eq!(srv.world.furnaces[&grill].output.map(|s| s.id), Some(items::COOKED_FISH));
        assert!(srv.world.furnaces[&furnace].output.is_none());
        assert_eq!(meta(&srv, grill) & 1, 1);
        // Le gril refuse ce qui n'est pas de la cuisine.
        srv.world.furnaces.get_mut(&grill).unwrap().input = Some(Stack::new(IRON_ORE as u16, 1));
        for _ in 0..400 {
            srv.tick_furnaces();
        }
        assert_eq!(srv.world.furnaces[&grill].input.map(|s| s.id), Some(IRON_ORE as u16));

        // Foyer irori : quatre aliments au plus, cuits en trente secondes, sans rien bruler.
        let hearth = [c[0] - 3, c[1], c[2]];
        srv.world.set(hearth, IRORI, 0);
        let _rx = player(&mut srv, [hearth[0] + 1, hearth[1], hearth[2]], Some(Stack::new(items::RAW_BIRD, 6)));
        for _ in 0..6 {
            assert!(srv.farm_use(1, hearth, hearth, IRORI, 0));
        }
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(2), "quatre places seulement");
        assert_eq!(meta(&srv, hearth), 1);
        for _ in 0..(IRORI_TIME / DT) as usize + 2 {
            srv.tick_irori();
        }
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == items::YAKITORI).count(), 4);
        assert_eq!(meta(&srv, hearth), 0);
    }

    #[test]
    fn fishing_loot_is_mostly_fish() {
        let mut rng = Rng::new(3);
        let mut fish = 0;
        for _ in 0..2000 {
            let st = fishing_loot(&mut rng, 0);
            fish += matches!(st.id, items::RAW_FISH | items::FUGU) as u32;
        }
        assert!((1600..1800).contains(&fish), "environ 85 % de poisson : {fish} sur 2000");
    }
}

//! L'autel des épreuves et le coffre scellé (les regles dans `shared::shiren`) : l'autel s'eveille quand un joueur le
//! voit, fait naitre ses creatures, rend ses lots a chaque joueur venu, puis dort trente minutes (TrialSpawner) ; un
//! joueur au mauvais présage le change en présage de l'épreuve, et l'autel devient maudit ; le coffre scellé s'ouvre a
//! la clé, une fois pour chaque joueur (VaultBlockEntity).
use super::*;
use shared::effects as fx;
use shared::mobs as mk;
use shared::shiren as sh;

/// L'eveil d'un autel (ce qui ne se garde pas : au redemarrage, l'autel reprend en attente).
#[derive(Default)]
pub(crate) struct Trial {
    /// Les joueurs venus (leurs noms).
    players: Vec<String>,
    /// Les creatures nees et encore en lice.
    mobs: Vec<u32>,
    spawned: u32,
    next: u64,
    /// Les lots restant a rendre, et quand rendre le prochain.
    rewards: Vec<Stack>,
    eject_at: Option<u64>,
    next_omen: u64,
}

/// Un coffre scellé qui s'ouvre : ce qu'il reste a rendre, et quand.
pub(crate) struct Run {
    items: Vec<Stack>,
    next: u64,
}

/// Un ofuda maudit, au-dessus d'un joueur ou d'une creature : ce qu'il lachera, et quand.
pub(crate) struct OmenDrop {
    pos: Vec3,
    item: Stack,
    at: u64,
}

/// Le compteur de ticks du monde, garde dans la sauvegarde (cle 3 de `extra`) : le sommeil des autels le suit.
const CLOCK: u8 = 3;

fn center(p: [i32; 3]) -> Vec3 {
    Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5)
}

/// La ligne de `from` a `to` ne traverse-t-elle aucun bloc plein (hors des cases de depart et d'arrivee) ?
fn sight(world: &World, from: Vec3, to: Vec3) -> bool {
    let (a, b) = (cell_of(from), cell_of(to));
    let d = to - from;
    let n = (d.length() / 0.25).ceil().max(1.0) as i32;
    (0..=n).map(|k| cell_of(from + d * (k as f64 / n as f64))).filter(|q| *q != a && *q != b).all(|q| world.get(q).is_none_or(|(blk, m)| !blocks::solid(blk, m)))
}

fn cell_of(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32]
}

impl Server {
    pub(crate) fn clock(&self) -> u64 {
        self.world.extra.iter().find(|x| x.0 == CLOCK).map_or(0, |x| x.1 as u64)
    }

    fn bump_clock(&mut self) -> u64 {
        match self.world.extra.iter_mut().find(|x| x.0 == CLOCK) {
            Some(x) => {
                x.1 += 1;
                x.1 as u64
            }
            None => {
                self.world.extra.push((CLOCK, 1));
                1
            }
        }
    }

    /// Les joueurs qu'un autel voit : en survie ou en aventure, vivants, a 14 blocs, la vue degagee.
    fn trial_watchers(&self, p: [i32; 3]) -> Vec<u32> {
        let at = center(p);
        self.clients
            .iter()
            .filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && matches!(c.mode, shared::rules::SURVIVAL | shared::rules::ADVENTURE))
            .filter(|(_, c)| {
                let eye = c.eye();
                eye.distance(at) <= sh::RANGE && sight(&self.world, at, eye)
            })
            .map(|(id, _)| *id)
            .collect()
    }

    /// Un tick des autels, des coffres scellés et des ofuda maudits.
    pub(crate) fn tick_dojo(&mut self) {
        let now = self.bump_clock();
        let found: Vec<([i32; 3], blocks::B, u8)> = self.world.signal.iter().filter_map(|p| self.world.get(*p).filter(|x| x.0 == sh::SHIREN || x.0 == sh::HOKO).map(|x| (*p, x.0, x.1))).collect();
        for (p, b, m) in found {
            if b == sh::SHIREN {
                self.tick_spawner(p, m, now);
            } else {
                self.tick_vault(p, m, now);
            }
        }
        self.tick_omen_drops(now);
    }

    fn tick_spawner(&mut self, p: [i32; 3], mut m: u8, now: u64) {
        // La regle `steles_actives` arrete aussi l'autel des epreuves (spawnerBlocksWork).
        if !self.game.on(shared::gamerules::SPAWNER_BLOCKS_WORK) {
            return;
        }
        let seen = self.trial_watchers(p);
        // Le mauvais présage devient présage de l'épreuve : 15 minutes par niveau, sans raccourcir un présage plus long.
        for id in &seen {
            let Some(c) = self.clients.get_mut(id) else { continue };
            if let Some(amp) = c.effects.amp(fx::BAD_OMEN) {
                c.effects.remove(fx::BAD_OMEN);
                let ticks = sh::OMEN_TICKS_PER_LEVEL * (amp as u32 + 1);
                let keep = c.effects.get(fx::TRIAL_OMEN).map_or(0, |e| e.ticks);
                c.effects.remove(fx::TRIAL_OMEN);
                c.effects.add(fx::Effect::new(fx::TRIAL_OMEN, amp, (ticks as i32).max(keep)));
                c.effects_dirty = true;
            }
        }
        let omened = seen.iter().any(|id| self.clients.get(id).is_some_and(|c| c.effects.has(fx::TRIAL_OMEN)));
        let asleep = self.world.art(p);
        // Un autel qui voit un joueur au présage de l'épreuve devient maudit : ses creatures s'en vont, son sommeil
        // s'efface, l'epreuve recommence.
        if omened && !sh::ominous(m) {
            if let Some(t) = self.world.trials.remove(&p) {
                let gone: Vec<u32> = t.mobs;
                self.mobs.retain(|x| !gone.contains(&x.id));
                for id in gone {
                    self.broadcast(ServerMsg::MobRemove { id }, None);
                }
            }
            m = sh::with_look(m | sh::OMINOUS, sh::WAITING);
            self.world.set_art(p, 0);
            self.world.set(p, sh::SHIREN, m);
            self.sound(p, shared::proto::sound::SHIREN, 2);
            return;
        }
        if asleep > now {
            if sh::look(m) != sh::COOLDOWN {
                self.world.set(p, sh::SHIREN, sh::with_look(m, sh::COOLDOWN));
            }
            return;
        }
        if asleep != 0 {
            // Reveille ; un autel maudit redevient ordinaire.
            self.world.set_art(p, 0);
            m = sh::with_look(m & !sh::OMINOUS, sh::WAITING);
            self.world.set(p, sh::SHIREN, m);
        }
        let cfg = sh::CONFIGS[sh::config(m)];
        let om = sh::ominous(m);
        let mut t = self.world.trials.remove(&p).unwrap_or_default();
        if t.players.is_empty() {
            if seen.is_empty() {
                if sh::look(m) != sh::WAITING {
                    self.world.set(p, sh::SHIREN, sh::with_look(m, sh::WAITING));
                }
                return;
            }
            t.next = now;
            t.next_omen = now + sh::OMEN_ITEMS_EVERY;
            self.world.set(p, sh::SHIREN, sh::with_look(m, sh::ACTIVE));
            self.sound(p, shared::proto::sound::SHIREN, 0);
        }
        for id in &seen {
            let name = self.clients[id].name.clone();
            if !t.players.contains(&name) {
                t.players.push(name);
            }
        }
        let n = t.players.len() as u32;
        let at = center(p);
        // Les creatures vaincues, parties trop loin ou disparues ne comptent plus.
        t.mobs.retain(|id| self.mobs.iter().any(|x| x.id == *id && x.hp > 0.0 && x.pos.distance(at) <= sh::LOST));
        if let Some(when) = t.eject_at {
            if now >= when {
                if let Some(st) = t.rewards.pop() {
                    let top = Vec3::new(at.x, p[1] as f64 + 1.2, at.z);
                    let v = Vec3::new((self.rng.d() - 0.5) * 2.0, 4.0, (self.rng.d() - 0.5) * 2.0);
                    self.spawn_drop(top, v, st, 0.5);
                    self.sound(p, shared::proto::sound::SHIREN, 1);
                    t.eject_at = Some(now + sh::EJECT_EVERY);
                } else {
                    // Tout est rendu : il dort trente minutes.
                    self.world.set_art(p, now + sh::COOLDOWN_TICKS);
                    self.world.set(p, sh::SHIREN, sh::with_look(m, sh::COOLDOWN));
                    self.sound(p, shared::proto::sound::SHIREN, 3);
                    return;
                }
            }
            self.world.trials.insert(p, t);
            return;
        }
        if t.spawned >= sh::total(&cfg, n, om) && t.mobs.is_empty() {
            // L'epreuve est gagnee : un lot pour chaque joueur venu.
            t.rewards = (0..n).map(|_| sh::reward(&mut self.rng, om)).collect();
            t.eject_at = Some(now + sh::EJECT_DELAY);
            self.world.set(p, sh::SHIREN, sh::with_look(m, sh::EJECTING));
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHIREN_OUVRE);
            self.world.trials.insert(p, t);
            return;
        }
        if t.spawned < sh::total(&cfg, n, om) && (t.mobs.len() as u32) < sh::simultaneous(&cfg, n, om) && now >= t.next {
            for _ in 0..10 {
                let r = sh::SPAWN_RANGE;
                let q = [p[0] + self.rng.range(-r, r + 1), p[1] + self.rng.range(-1, 2), p[2] + self.rng.range(-r, r + 1)];
                let pos = Vec3::new(q[0] as f64 + 0.5, q[1] as f64, q[2] as f64 + 0.5);
                let ground = self.world.get([q[0], q[1] - 1, q[2]]).is_some_and(|(b, bm)| blocks::solid(b, bm));
                if pos.distance(at) > r as f64 + 0.5 || !ground || !self.fits(cfg.kind, pos) || !sight(&self.world, at, pos + Vec3::Y * 0.5) {
                    continue;
                }
                let id = self.next_drop;
                let age = if cfg.baby { -mk::BABY_TIME - 1.0 } else { 0.0 };
                self.spawn_mob(cfg.kind, pos, age, mk::max_hp(cfg.kind));
                // G35 : maudit, l'autel arme ses oni et ses samourais (equipment/trial_chamber_melee et _ranged).
                let melee = matches!(cfg.kind, mk::ZOMBIE | mk::SUNA_ONI);
                if om && (melee || mk::bone_kind(cfg.kind)) {
                    let (head, body, hand) = ominous_gear(&mut self.rng, melee);
                    if let Some(x) = self.mobs.last_mut().filter(|x| x.id == id) {
                        x.head = head.or(x.head);
                        x.wear[0] = body.or(x.wear[0]);
                        x.hand = Some(hand);
                        x.trial_gear = true;
                    }
                }
                if self.mobs.last().is_some_and(|x| x.id == id) {
                    t.mobs.push(id);
                    t.spawned += 1;
                    self.sound(q, shared::proto::sound::SHIREN, 4);
                }
                break;
            }
            t.next = now + cfg.interval as u64;
        }
        // Maudit : toutes les huit secondes, un ofuda au-dessus de chaque joueur venu et de chaque creature.
        if om && now >= t.next_omen {
            t.next_omen = now + sh::OMEN_ITEMS_EVERY;
            // L'autel annonce les ofuda (about_to_spawn_item), qui apparaissent (spawn_item_begin).
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHIREN_PRESAGE);
            let mut over: Vec<Vec3> = self.clients.values().filter(|c| t.players.contains(&c.name) && !c.dead && c.dim == self.dim).map(|c| Vec3::from(c.pos)).collect();
            over.extend(self.mobs.iter().filter(|x| t.mobs.contains(&x.id) && x.pos.distance(at) <= sh::RANGE).map(|x| x.pos));
            for feet in over {
                let up = 2.0 + self.rng.d() * 3.0;
                let top = feet + Vec3::Y * up;
                let pos = if sight(&self.world, feet + Vec3::Y * 0.1, top) { top } else { feet + Vec3::Y * 1.5 };
                let item = sh::omen_item(&mut self.rng);
                let at_tick = now + self.rng.range(60, 121) as u64;
                // G23 : l'objet se montre, la ou il tombera, le temps de son attente.
                self.broadcast(ServerMsg::Omen { pos: pos.to_array(), item: item.id, ticks: (at_tick - now) as u16 }, None);
                self.sound(cell_of(pos), shared::proto::sound::BLOC, shared::proto::sound::BLOC_SHIREN_OFUDA_APPEL);
                self.world.omen_drops.push(OmenDrop { pos, item, at: at_tick });
            }
        }
        self.world.trials.insert(p, t);
    }

    /// Les ofuda maudits lachent ce qu'ils portent : les projectiles partent vers le bas, la fiole a brume se brise.
    fn tick_omen_drops(&mut self, now: u64) {
        let due: Vec<OmenDrop> = {
            let (due, keep): (Vec<_>, Vec<_>) = std::mem::take(&mut self.world.omen_drops).into_iter().partition(|d| now >= d.at);
            self.world.omen_drops = keep;
            due
        };
        for d in due {
            let jitter = Vec3::new(self.rng.d() - 0.5, 0.0, self.rng.d() - 0.5) * 0.3;
            let down = (Vec3::NEG_Y + jitter).normalize_or_zero();
            match d.item.id {
                items::ARROW | items::TIPPED_ARROW => {
                    self.spawn_shot(d.pos, down * 22.0, 0, 2.0, None, Some(Stack { n: 1, ..d.item }));
                    if let Some(potion) = shared::potion::of(&d.item) {
                        self.tip_last_proj(potion);
                    }
                }
                items::KAZEDAMA => self.spawn_shot(d.pos, down * 20.0, crate::mobs::kamaitachi::KAZEDAMA, 0.0, None, None),
                items::HIDAMA => self.spawn_shot(d.pos, down * 10.0, 1, 5.0, None, None),
                _ => self.spawn_shot(d.pos, down * 8.0, 5, 0.0, None, Some(d.item)),
            }
            self.sound(cell_of(d.pos), shared::proto::sound::SHIREN, 5);
        }
    }

    /// Le coffre scellé : il s'eveille quand un joueur qui n'y a pas encore pris approche (3 blocs), s'endort quand il
    /// n'y en a plus a 4 blocs ; ouvert, il rend un lot par seconde.
    fn tick_vault(&mut self, p: [i32; 3], m: u8, now: u64) {
        let state = sh::vault_state(m);
        if let Some(run) = self.world.vault_runs.get_mut(&p) {
            if now < run.next {
                return;
            }
            if let Some(st) = run.items.pop() {
                run.next = now + 20;
                if state != sh::V_EJECTING {
                    self.world.set(p, sh::HOKO, sh::vault_meta(m & 3, sh::vault_ominous(m), sh::V_EJECTING));
                }
                let d = shared::signal::DIRS4[(m & 3) as usize];
                let dv = Vec3::new(d[0] as f64, 0.0, d[2] as f64);
                let mouth = center(p) + dv * 0.7 + Vec3::Y * 0.2;
                self.spawn_drop(mouth, dv * 2.0 + Vec3::Y * 2.0, st, 0.5);
                self.sound(p, shared::proto::sound::SHIREN, 7);
                return;
            }
            self.world.vault_runs.remove(&p);
            self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_HOKO_FERME);
        }
        let text = self.world.text(p).unwrap_or("").to_string();
        let at = center(p);
        let near = |r: f64| self.clients.values().any(|c| c.ready && !c.dead && c.dim == self.dim && Vec3::from(c.pos).distance(at) <= r && !sh::rewarded(&text, &c.name));
        let want = if state == sh::V_INACTIVE { if near(3.0) { sh::V_ACTIVE } else { sh::V_INACTIVE } } else if near(4.0) { sh::V_ACTIVE } else { sh::V_INACTIVE };
        if want != state {
            self.world.set(p, sh::HOKO, sh::vault_meta(m & 3, sh::vault_ominous(m), want));
            let bruit = if want == sh::V_ACTIVE { shared::proto::sound::BLOC_HOKO_EVEIL } else { shared::proto::sound::BLOC_HOKO_SOMMEIL };
            self.sound(p, shared::proto::sound::BLOC, bruit);
        }
    }

    /// La clé tenue ouvre le coffre scellé, une fois pour ce joueur ; une mauvaise clé, ou un joueur deja servi : un
    /// refus.
    pub(crate) fn vault_use(&mut self, id: u32, pos: [i32; 3], m: u8) -> bool {
        let Some(c) = self.clients.get(&id) else { return false };
        let key = if sh::vault_ominous(m) { sh::KAGI_MAGA } else { sh::KAGI };
        let held = c.held();
        if held != Some(sh::KAGI) && held != Some(sh::KAGI_MAGA) {
            return false;
        }
        let text = self.world.text(pos).unwrap_or("").to_string();
        if held == Some(key) && sh::rewarded(&text, &c.name) {
            self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_HOKO_DEJA_PRIS);
            return true;
        }
        if held != Some(key) || self.world.vault_runs.contains_key(&pos) || sh::vault_state(m) == sh::V_INACTIVE {
            self.sound(pos, shared::proto::sound::SHIREN, 8);
            return true;
        }
        let name = c.name.clone();
        let c = self.clients.get_mut(&id).unwrap();
        if c.mode != shared::rules::CREATIVE {
            c.inv[c.sel] = c.inv[c.sel].filter(|s| s.n > 1).map(|s| Stack { n: s.n - 1, ..s });
            c.inv_dirty = true;
        }
        self.world.set_text(pos, &sh::remember(&text, &name));
        let mut items = sh::vault_loot(&mut self.rng, sh::vault_ominous(m));
        // Le premier rendu est le lot unique : on les depile depuis la fin.
        items.reverse();
        let now = self.clock();
        self.world.vault_runs.insert(pos, Run { items, next: now + 14 + 20 });
        self.world.set(pos, sh::HOKO, sh::vault_meta(m & 3, sh::vault_ominous(m), sh::V_UNLOCKING));
        self.sound(pos, shared::proto::sound::SHIREN, 6);
        self.sound(pos, shared::proto::sound::BLOC, shared::proto::sound::BLOC_HOKO_OUVRE);
        self.emaki_event(id, if sh::vault_ominous(m) { shared::emaki::ev::REVAULTING } else { shared::emaki::ev::UNDER_LOCK });
        true
    }
}

/// G35 : l'equipement d'une creature d'autel maudit (loot_table equipment/trial_chamber) : des mailles (4 sur 7), du fer
/// (2) ou du diamant (1), le casque une fois sur deux et le torse une fois sur deux, a Protection, Protection contre le
/// feu et Protection contre les projectiles IV, laques de cuivre (eclair sur les mailles, flots sinon) ; et l'arme : un
/// sabre de fer (4 sur 7), un sabre de fer a Tranchant I ou a Recul I, ou un sabre de diamant ; un arc (2 sur 4), a
/// Puissance I ou a Frappe I.
pub(crate) fn ominous_gear(rng: &mut Rng, melee: bool) -> (Option<Stack>, Option<Stack>, Stack) {
    use shared::ench as e;
    let roll = rng.range(0, 7);
    let (tier, pattern) = match roll {
        0..=3 => (items::KUSARI_TIER, shared::makie::BOLT),
        4 | 5 => (2, shared::makie::FLOW),
        _ => (4, shared::makie::FLOW),
    };
    let copper = shared::makie::MATERIALS.iter().position(|m| m.0 == items::COPPER_INGOT).unwrap_or(4);
    let ench = e::Ench::NONE.with(e::FIRE_PROTECTION, 4).with(e::PROJECTILE_PROTECTION, 4).with(e::PROTECTION, 4);
    let mut piece = |slot: u8| (rng.d() < 0.5).then(|| Stack { ench, art: shared::makie::pack(pattern, copper), ..Stack::new(items::armor_id(slot, tier), 1) });
    let head = piece(items::HEAD);
    let body = piece(items::BODY);
    let iron = items::TOOL_BASE + 4 * items::SWORD as shared::items::Id + 2;
    let hand = if melee {
        match rng.range(0, 7) {
            0..=3 => Stack::new(iron, 1),
            4 => Stack { ench: e::Ench::NONE.with(e::SHARPNESS, 1), ..Stack::new(iron, 1) },
            5 => Stack { ench: e::Ench::NONE.with(e::KNOCKBACK, 1), ..Stack::new(iron, 1) },
            _ => Stack::new(iron + 1, 1),
        }
    } else {
        match rng.range(0, 4) {
            0 | 1 => Stack::new(items::YUMI, 1),
            2 => Stack { ench: e::Ench::NONE.with(e::POWER, 1), ..Stack::new(items::YUMI, 1) },
            _ => Stack { ench: e::Ench::NONE.with(e::PUNCH, 1), ..Stack::new(items::YUMI, 1) },
        }
    };
    (head, body, hand)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// G35 : les creatures d'un autel maudit sont armees comme celles de Minecraft.
    #[test]
    fn ominous_mobs_are_armed() {
        let mut rng = Rng::new(7);
        let (mut heads, mut swords, mut bows, mut diamond) = (0, 0, 0, 0);
        for _ in 0..700 {
            let (head, body, hand) = ominous_gear(&mut rng, true);
            heads += head.is_some() as i32;
            for st in [head, body].into_iter().flatten() {
                let (_, tier) = items::armor(st.id).unwrap();
                assert!(matches!(tier, 2 | 4) || tier == items::KUSARI_TIER);
                diamond += (tier == 4) as i32;
                assert_eq!(st.ench.level(shared::ench::PROTECTION), 4);
                assert_eq!(st.ench.level(shared::ench::FIRE_PROTECTION), 4);
                assert!(shared::makie::unpack(st.art).is_some_and(|(_, m)| shared::makie::MATERIALS[m].0 == items::COPPER_INGOT));
            }
            swords += matches!(items::tool(hand.id), Some((items::SWORD, 2 | 3))) as i32;
            let (_, _, bow) = ominous_gear(&mut rng, false);
            bows += (bow.id == items::YUMI) as i32;
        }
        assert!((280..420).contains(&heads), "un casque une fois sur deux : {heads}");
        assert!((60..150).contains(&diamond), "le diamant, une fois sur sept par piece : {diamond}");
        assert_eq!((swords, bows), (700, 700));
    }
    use shared::shiren::*;

    fn setup() -> (Server, u32, std::sync::mpsc::Receiver<ServerMsg>) {
        let mut srv = Server::new(20251, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        // Une salle de pierre close, eclairee, en altitude.
        for x in -10..=10 {
            for z in -10..=10 {
                srv.world.set([x, 299, z], blocks::STONE, 0);
                for y in 300..306 {
                    srv.world.set([x, y, z], blocks::AIR, 0);
                }
            }
        }
        srv.rules.difficulty = shared::rules::NORMAL;
        let (tx, rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [6.5, 300.0, 0.5]);
        c.ready = true;
        c.name = "Test".into();
        c.mode = shared::rules::SURVIVAL;
        srv.clients.insert(1, c);
        (srv, 1, rx)
    }

    /// E7d : l'autel s'eveille a la vue d'un joueur, fait naitre six oni, trois a la fois ; vaincus, il rend un lot
    /// au joueur et s'endort trente minutes ; le mauvais présage devient présage de l'épreuve et l'autel, maudit.
    #[test]
    fn the_trial_spawner_runs_its_trial() {
        let (mut srv, id, _rx) = setup();
        let p = [0, 300, 0];
        srv.world.set(p, SHIREN, spawner_meta(MELEE[0], false));
        srv.world.signal.insert(p);
        let mut killed = 0;
        for _ in 0..2000 {
            srv.tick_dojo();
            let alive = srv.mobs.iter().filter(|m| m.kind == mk::ZOMBIE).count();
            assert!(alive <= 3, "{alive} a la fois");
            // Le joueur abat tout ce qui nait.
            if alive == 3 || (killed >= 3 && alive > 0) {
                killed += alive;
                srv.mobs.retain(|m| m.kind != mk::ZOMBIE);
            }
            if srv.world.art(p) != 0 {
                break;
            }
        }
        killed += srv.mobs.iter().filter(|m| m.kind == mk::ZOMBIE).count();
        assert_eq!(killed, 6, "six oni");
        assert!(srv.world.art(p) > srv.clock() + COOLDOWN_TICKS - 10, "il dort");
        assert_eq!(look(srv.world.get(p).unwrap().1), COOLDOWN);
        assert_eq!(srv.drops.len(), 1, "un lot pour le joueur");
        // Le mauvais présage, vu par l'autel endormi, devient présage de l'épreuve : l'autel maudit se reveille.
        srv.clients.get_mut(&id).unwrap().effects.add(fx::Effect::new(fx::BAD_OMEN, 1, 1000));
        srv.tick_dojo();
        let c = &srv.clients[&id];
        assert!(!c.effects.has(fx::BAD_OMEN));
        assert_eq!(c.effects.get(fx::TRIAL_OMEN).map(|e| e.ticks), Some(2 * OMEN_TICKS_PER_LEVEL as i32));
        let m = srv.world.get(p).unwrap().1;
        assert!(ominous(m) && srv.world.art(p) == 0, "maudit, eveille");
    }

    /// E7d : le coffre scellé s'eveille a l'approche, s'ouvre a la clé (consommee), rend deux a cinq lots, puis refuse
    /// le meme joueur ; le coffre maudit refuse la clé ordinaire.
    #[test]
    fn the_vault_opens_once_per_player() {
        let (mut srv, id, _rx) = setup();
        let p = [6, 300, 2];
        srv.world.set(p, HOKO, vault_meta(0, false, V_INACTIVE));
        srv.world.signal.insert(p);
        srv.tick_dojo();
        assert_eq!(vault_state(srv.world.get(p).unwrap().1), V_ACTIVE);
        let c = srv.clients.get_mut(&id).unwrap();
        c.inv[c.sel] = Some(Stack::new(KAGI, 2));
        assert!(srv.vault_use(id, p, srv.world.get(p).unwrap().1));
        assert_eq!(srv.clients[&id].inv[srv.clients[&id].sel].map(|s| s.n), Some(1));
        for _ in 0..200 {
            srv.tick_dojo();
        }
        assert!((2..=5).contains(&srv.drops.len()), "{} lots", srv.drops.len());
        assert_eq!(vault_state(srv.world.get(p).unwrap().1), V_INACTIVE, "il ne s'eveille plus pour ce joueur");
        let before = srv.drops.len();
        assert!(srv.vault_use(id, p, srv.world.get(p).unwrap().1));
        assert_eq!(srv.clients[&id].inv[srv.clients[&id].sel].map(|s| s.n), Some(1), "refus : la clé reste");
        for _ in 0..100 {
            srv.tick_dojo();
        }
        assert_eq!(srv.drops.len(), before);
        // Le coffre maudit veut la clé maudite.
        let q = [6, 300, -2];
        srv.world.set(q, HOKO, vault_meta(0, true, V_ACTIVE));
        assert!(srv.vault_use(id, q, srv.world.get(q).unwrap().1));
        assert_eq!(srv.clients[&id].inv[srv.clients[&id].sel].map(|s| s.n), Some(1));
    }
}

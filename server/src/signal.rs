//! Les mecanismes : ce que font une porte, un poussoir, un tambour quand on les pousse ou qu'ils recoivent du courant.
//!
//! Rien ici n'invente d'energie. Un mecanisme joue pour deux raisons : on le pousse (un levier, un bouton, une dalle le
//! touchent, ou touchent le bloc qui les separe), ou le vrai courant qui le traverse suffit (voir `science`). Le temps avance
//! par « battements » de deux ticks (0,1 s) ; a chacun, les dalles sentent ce qui marche dessus, les changements programmes
//! arrivent a echeance, puis chaque mecanisme touche relit ses entrees.
use super::*;
use crate::world::Pending;
use shared::blocks::*;
use shared::signal::{self as sg, add, neg, DIRS4, DIRS6};

pub(crate) const K_BUTTON_OFF: u8 = 6;
const K_PISTON: u8 = 7;
const K_EJECT: u8 = 8;
const K_TARGET_OFF: u8 = 9;
/// Le mimi-goke passe de l'eveil au repos force, puis au repos.
const K_SENSOR: u8 = 10;
/// Une tremie deplace un objet tous les 4 battements.
const HOPPER_BEATS: u64 = 4;

/// L'instrument du tambour selon le bloc qui le porte (NoteBlockInstrument de Minecraft) : 0 koto (par
/// defaut), 1 taiko (pierre), 2 kakko (sable, gravier), 3 hyoshigi (verre), 4 shamisen grave (bois),
/// 5 shakuhachi (bambou), 6 kane (cristal), 7 shamisen (laine), 8 furin (glace), 9 mokkin (ossements),
/// 10 tekkin (fer), 11 petite cloche (sable des ames), 12 horagai (kabocha), 13 puce (batterie),
/// 14 biwa (tatami), 15 tintement (mousse lumineuse), 16 a 19 rappa (akagane neuf, terni, patine, rokusho).
pub(crate) fn instrument(below: B) -> u8 {
    match below {
        STONE | COBBLE | BRICK | OBSIDIAN | SLATE | ABYSS_ROCK | BEDROCK | COAL_ORE | IRON_ORE | GOLD_ORE | DIAMOND_ORE | VOLT_ORE | FURNACE | DROPPER | HOPPER | OBSERVER | PISTON | STICKY_PISTON => 1,
        COPPER_ORE | GUNJO_ORE | shared::maizokin::MAIZOKIN | RAW_IRON_BLOCK | RAW_GOLD_BLOCK | RAW_COPPER_BLOCK | COAL_BLOCK | SUYAKI => 1,
        // Le raku, le carreau d'Arita et le shikkui (plein, en demi-bloc, en marches) sonnent comme la pierre.
        x if shared::dyes::terracotta_color(x).or(shared::dyes::glazed_color(x)).or(shared::dyes::concrete_any(x)).is_some() => 1,
        // La poudre de shikkui, comme le sable ; l'argile nendo, la flute (comme le bambou).
        x if shared::dyes::powder_color(x).is_some() => 2,
        NENDO => 5,
        // Le bloc d'or sonne la cloche.
        GOLD_BLOCK => 6,
        // L'akagane (bloc, taille, cisele, demi-bloc, marches ; cire ou non) sonne le rappa, la trompette, d'autant
        // plus voilee qu'il est patine ; les grilles, ampoules, barreaux, chaines, lanternes et hiraishin n'ont pas
        // cet instrument.
        x if shared::copper::of(x).is_some_and(|c| c.form <= shared::copper::STAIRS && c.form != shared::copper::GRATE) => 16 + shared::copper::of(x).unwrap().age,
        SAND | AKASUNA | GRAVEL => 2,
        // Les parois et les cloisons shoji, teintes ou non (le verre et les vitres : le hyoshigi).
        x if shared::dyes::is_glass(x) || shared::dyes::is_pane(x) => 3,
        CHEST | TRAPPED_CHEST | CRAFT | BOOKSHELF | NOTE | VERMILION | LOOM | SHODANA | YUMISHI | KENDAI | KAJIBA | shared::chikuonki::CHIKUONKI => 4,
        // Les troncs, les planches et la menuiserie de toutes les essences.
        x if shared::woods::form(x).is_some_and(|f| !matches!(f, shared::woods::LEAVES | shared::woods::SAPLING)) => 4,
        // Les bannieres nobori sonnent le bois, comme le metier hataori.
        x if shared::blocks::is_banner(x) => 4,
        BAMBOO | PALISADE => 5,
        CRYSTAL => 6,
        WOOL => 7,
        x if shared::dyes::wool_any(x).is_some() => 7,
        ICE | shared::kori::ASSHUKU | shared::kori::AOGORI => 8,
        BONE_BLOCK => 9,
        IRON_BLOCK => 10,
        SOUL_SAND => 11,
        KABOCHA => 12,
        VOLT_BLOCK => 13,
        TATAMI => 14,
        GLOW_MOSS => 15,
        _ => 0,
    }
}

/// Duree d'appui d'un sceau, en battements.
pub(crate) const BUTTON_BEATS: u64 = 10;
/// Le hiraishin frappe par la foudre donne son ki 8 ticks, soit 4 battements.
pub(crate) const ROD_BEATS: u64 = 4;
/// Une dalle se relache ce nombre de battements apres le dernier passage.
const PLATE_BEATS: u64 = 10;
/// Duree d'appui d'un sceau, en battements : 10 pour le hanko de pierre, 15 pour un sceau de bois.
fn button_beats(b: B) -> u64 {
    if shared::woods::is_button(b) {
        15
    } else {
        BUTTON_BEATS
    }
}

fn cell_of(p: Vec3) -> [i32; 3] {
    [p.x.floor() as i32, (p.y + 0.05).floor() as i32, p.z.floor() as i32]
}

impl Server {
    /// Un battement de circuit pour la dimension active.
    pub(crate) fn tick_signal(&mut self) {
        self.world.rt += 1;
        let rt = self.world.rt;
        self.press_plates(rt);
        if self.world.pending.iter().any(|e| e.due <= rt) {
            let mut due = Vec::new();
            self.world.pending.retain(|e| {
                if e.due <= rt {
                    due.push(*e);
                }
                e.due > rt
            });
            due.sort_by_key(|e| e.due);
            for e in due {
                self.apply(e, rt);
            }
        }
        if !self.world.songs.is_empty() || rt % 200 == 0 {
            self.chikuonki_tick(rt);
        }
        if !self.world.brushing.is_empty() {
            self.hakkutsu_tick(rt);
        }
        if rt % HOPPER_BEATS == 0 {
            self.tick_hoppers();
        }
        self.tick_science(rt);
        self.tick_radio(rt);
        self.signal_pass(rt);
    }

    /// G34 : un calcul s'il y a du nouveau. Tout le circuit charge si le drapeau general est leve (un chunk
    /// charge, un coffre, une regle), sinon le seul reseau qui touche les cases changees.
    pub(crate) fn signal_pass(&mut self, rt: u64) {
        if self.world.signal_dirty {
            self.world.signal_dirty = false;
            self.world.signal_spots.clear();
            self.evaluate(rt);
        } else if !self.world.signal_spots.is_empty() {
            let spots = std::mem::take(&mut self.world.signal_spots);
            self.evaluate_in(rt, Some(spots));
        }
    }

    /// Le reseau connexe autour de `spots` : les blocs de circuit a trois cases au plus d'une case changee, puis
    /// de proche en proche (une tringlerie, ou le bloc plein entre deux, ne lisent jamais plus loin).
    fn network(&self, spots: &[[i32; 3]]) -> HashSet<[i32; 3]> {
        const R: i32 = 3;
        let mut found: HashSet<[i32; 3]> = HashSet::new();
        let mut queue: Vec<[i32; 3]> = Vec::new();
        let mut seen: HashSet<[i32; 3]> = HashSet::new();
        for s in spots {
            if seen.insert(*s) {
                queue.push(*s);
            }
        }
        while let Some(p) = queue.pop() {
            for dy in -R..=R {
                for dz in -R..=R {
                    for dx in -R..=R {
                        let q = [p[0] + dx, p[1] + dy, p[2] + dz];
                        if self.world.signal.contains(&q) && found.insert(q) && seen.insert(q) {
                            queue.push(q);
                        }
                    }
                }
            }
        }
        found
    }

    /// Fait sonner un tambour taiko.
    pub(crate) fn drum(&mut self, pos: [i32; 3], m: u8) {
        // Comme le bloc musical : une tete posee dessus lui prete la voix de sa creature (sans hauteur) ; un autre bloc
        // le rend muet ; sinon l'instrument depend du bloc qui le porte.
        let above = self.world.get(add(pos, [0, 1, 0]));
        if let Some(kind) = above.and_then(|(b, _)| shared::dokuro::voice(b)) {
            self.sound(pos, shared::proto::sound::HEAD_VOICE, u8::try_from(kind).unwrap_or(u8::MAX));
            self.kesaran_hear(pos);
            return;
        }
        if above.is_some_and(|(b, _)| b != AIR) {
            return;
        }
        let below = self.world.get(add(pos, [0, -1, 0])).map_or(AIR, |x| x.0);
        let inst = instrument(below);
        let kind = if inst == 1 { shared::proto::sound::DRUM } else { shared::proto::sound::NOTE + inst };
        self.sound(pos, kind, m & 31);
        // Les kesaran qui l'entendent en font leur taiko prefere.
        self.kesaran_hear(pos);
    }

    /// Une fleche vient de se planter dans une cible : plus elle est pres du centre, plus le signal est fort.
    #[cfg(test)]
    pub(crate) fn hit_target(&mut self, cell: [i32; 3], at: Vec3) {
        self.hit_target_by(cell, at, true);
    }

    /// Un projectile touche le bloc `cell` en `at` : une fleche (ou une lance), ou un autre (boule de neige,
    /// oeuf, fiole...), qui n'enfonce pas les sceaux de bois et ne tient la cible que 8 ticks (TargetBlock).
    pub(crate) fn hit_target_by(&mut self, cell: [i32; 3], at: Vec3, arrow: bool) {
        // Une fleche fait basculer une feuille d'akita-buki d'un coup (BigDripleafBlock.onProjectileHit).
        if let Some((_, m)) = self.world.get(cell).filter(|(b, _)| *b == AKITABUKI) {
            self.world.set(cell, AKITABUKI, shared::fuki::with_tilt(m, shared::fuki::FULL));
            self.world.schedule(cell, AKITABUKI, shared::fuki::delay(shared::fuki::FULL), 0);
            return;
        }
        // Une fleche enfonce un sceau de bois.
        if let Some((_, m)) = self.world.get(cell).filter(|(b, _)| arrow && shared::woods::is_button(*b)) {
            self.press_button(cell, m);
            return;
        }
        if !self.world.get(cell).is_some_and(|(b, _)| b == TARGET) {
            return;
        }
        let o = at - Vec3::new(cell[0] as f64 + 0.5, cell[1] as f64 + 0.5, cell[2] as f64 + 0.5);
        // Comme TargetBlock : sur la face touchee, e = la plus grande des deux autres coordonnees (depuis le
        // centre), et la force vaut 15 x (0,5 - e) / 0,5 arrondi au-dessus, 1 au moins.
        let mut a = [o.x.abs(), o.y.abs(), o.z.abs()];
        a.sort_by(|x, y| x.total_cmp(y));
        let strength = ((15.0 * ((0.5 - a[1]) / 0.5).clamp(0.0, 1.0)).ceil() as u8).max(1);
        self.world.set(cell, TARGET, strength);
        self.world.pending.retain(|e| e.pos != cell);
        let due = self.world.rt + if arrow { 10 } else { 4 };
        self.schedule(due, cell, K_TARGET_OFF, 0);
    }

    /// Les tremies poussent un objet vers le conteneur vise, puis en tirent un de celui du dessus
    /// (ou ramassent ce qui est tombe sur elles). Alimentees, elles se bloquent.
    pub(crate) fn tick_hoppers(&mut self) {
        let list: Vec<([i32; 3], u8)> = self
            .world
            .signal
            .iter()
            .filter_map(|p| match self.world.get(*p) {
                Some((HOPPER, m)) if m & 8 == 0 => Some((*p, m)),
                _ => None,
            })
            .collect();
        for (p, m) in list {
            self.fit_container(p, HOPPER);
            let d = sg::facing6(m);
            let first = self.world.chests[&p].iter().flatten().next().copied();
            if let Some(st) = first {
                if self.insert_into(add(p, d), Stack { n: 1, ..st }, d) {
                    if let Some(src) = self.world.chests.get_mut(&p) {
                        items::remove(src, st.id, 1);
                    }
                    self.cont_dirty.insert(p);
                }
            }
            let above = add(p, [0, 1, 0]);
            let room = |slots: &[Slot], id: shared::items::Id| slots.iter().any(|s| s.is_none_or(|x| x.id == id && x.n < items::max_stack(id)));
            let peek = self.hopper_source(above);
            if let Some(Some(st)) = peek {
                if room(&self.world.chests[&p], st.id) {
                    self.hopper_take(above, st);
                    if let Some(dst) = self.world.chests.get_mut(&p) {
                        add_to(dst, Stack { n: 1, ..st });
                    }
                    self.cont_dirty.insert(p);
                }
            } else if peek.is_some() {
                // Un conteneur vide au-dessus : rien a tirer.
            } else if let Some(i) = self.drops.iter().position(|dr| dr.delay <= 0.0 && cell_of(dr.pos) == above) {
                // Une pile tombee sur la tremie y entre d'un coup, autant qu'il y a de place.
                let st = self.drops[i].stack;
                let left = self.world.chests.get_mut(&p).and_then(|dst| add_to(dst, st));
                if left.map_or(0, |l| l.n) < st.n {
                    self.cont_dirty.insert(p);
                    match left {
                        Some(l) => self.drops[i].stack = l,
                        None => {
                            let gone = self.drops.remove(i);
                            self.broadcast(ServerMsg::DropRemove { id: gone.id }, None);
                        }
                    }
                }
            }
        }
    }

    /// Ce qu'une tremie (ou un daihachi-entonnoir) peut tirer du conteneur en `src` : le premier objet d'un coffre,
    /// la sortie d'un four, l'engrais d'un composteur mur, le contenu d'un vehicule a coffre qui s'y trouve. None :
    /// pas de conteneur la ; Some(None) : un conteneur, mais rien a en tirer.
    pub(crate) fn hopper_source(&mut self, src: [i32; 3]) -> Option<Option<Stack>> {
        let top = self.world.get(src);
        match top.map(|x| x.0) {
            Some(b) if is_store(b) => {
                for q in crate::rangement::chest_parts(&self.world, src) {
                    self.world.chests.entry(q).or_insert_with(|| vec![None; 27]);
                }
                Some(crate::rangement::all_slots(&self.world, src).iter().flatten().next().copied())
            }
            Some(b) if matches!(b, DROPPER | DISPENSER | HOPPER | SHODANA) || shared::woods::is_shelf(b) => {
                self.fit_container(src, b);
                Some(self.world.chests.get(&src).and_then(|s| s.iter().flatten().next().copied()))
            }
            Some(b) if shared::ro::is_oven(b) => Some(self.world.furnaces.get(&src).and_then(|f| f.output)),
            Some(shared::apport::PIECE) => Some(self.cuit_dans(src)),
            Some(shared::chikuonki::CHIKUONKI) => Some(self.chikuonki_disc(src)),
            Some(shared::haniwa::HANIWA) => Some(self.haniwa_inside(src)),
            // Un composteur plein donne son engrais a la tremie dessous.
            Some(COMPOSTER) if top.is_some_and(|(_, cm)| cm >= 8) => Some(Some(Stack::new(items::FERTILIZER, 1))),
            _ => self.cargo_at(src).map(|v| self.world.cargo.get(&v).and_then(|s| s.iter().flatten().next().copied())),
        }
    }

    /// Retire de ce conteneur l'objet `st` que `hopper_source` y a trouve.
    pub(crate) fn hopper_take(&mut self, src: [i32; 3], st: Stack) {
        match self.world.get(src).map(|x| x.0) {
            Some(COMPOSTER) => {
                self.world.set(src, COMPOSTER, 0);
                self.sound(src, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_VIDE);
            }
            Some(shared::apport::PIECE) => self.prendre_un_cuit(src, st),
            Some(shared::chikuonki::CHIKUONKI) => self.chikuonki_take(src),
            Some(shared::haniwa::HANIWA) => self.haniwa_take(src),
            Some(b) if shared::ro::is_oven(b) => {
                if let Some(f) = self.world.furnaces.get_mut(&src) {
                    f.output = if st.n > 1 { Some(Stack { n: st.n - 1, ..st }) } else { None };
                }
            }
            Some(b) if is_store(b) => {
                for q in crate::rangement::chest_parts(&self.world, src) {
                    if self.world.chests.get(&q).is_some_and(|s| s.iter().flatten().any(|x| x.id == st.id)) {
                        if let Some(from) = self.world.chests.get_mut(&q) {
                            items::remove(from, st.id, 1);
                        }
                        self.cont_dirty.insert(q);
                        break;
                    }
                }
            }
            Some(b) if matches!(b, DROPPER | DISPENSER | HOPPER | SHODANA) || shared::woods::is_shelf(b) => {
                if let Some(from) = self.world.chests.get_mut(&src) {
                    items::remove(from, st.id, 1);
                }
            }
            _ => {
                if let Some(v) = self.cargo_at(src) {
                    if let Some(from) = self.world.cargo.get_mut(&v) {
                        items::remove(from, st.id, 1);
                    }
                    self.cont_dirty.insert(crate::wagons::cargo_key(v));
                }
            }
        }
        self.cont_dirty.insert(src);
    }

    /// Range un objet dans le conteneur en `to`, s'il y en a un et qu'il a de la place.
    /// `d` : sens d'arrivee ; par le haut, un fourneau recoit a cuire, par le cote, du combustible.
    pub(crate) fn insert_into(&mut self, to: [i32; 3], st: Stack, d: [i32; 3]) -> bool {
        let target = self.world.get(to);
        let done = match target.map(|x| x.0) {
            // On ne met pas un jūbako dans un jūbako.
            Some(b) if shared::jubako::is(b) && shared::jubako::is_item(st.id) => false,
            Some(b) if is_store(b) => {
                for q in crate::rangement::chest_parts(&self.world, to) {
                    self.world.chests.entry(q).or_insert_with(|| vec![None; 27]);
                }
                self.store_add(to, st).is_none()
            }
            // Le shodana : un livre dans la premiere case vide.
            Some(SHODANA) => self.shodana_insert(to, st),
            // Le chikuonki : une rekōdo, s'il est vide.
            Some(shared::chikuonki::CHIKUONKI) => self.chikuonki_insert(to, st),
            // La jarre haniwa : un objet pareil au sien, tant qu'elle n'est pas pleine.
            Some(shared::haniwa::HANIWA) => self.haniwa_insert(to, Stack { n: 1, ..st }),
            Some(b) if matches!(b, DROPPER | DISPENSER | HOPPER) || shared::woods::is_shelf(b) => {
                self.fit_container(to, b);
                add_to(self.world.chests.get_mut(&to).expect("conteneur"), st).is_none()
            }
            Some(ARTISAN) => {
                self.fit_container(to, ARTISAN);
                crate::lanceur::artisan_insert(self.world.chests.get_mut(&to).expect("artisan"), st)
            }
            // Le composteur prend ce qui se composte, tant qu'il n'est pas mur.
            Some(COMPOSTER) => {
                let level = target.map_or(0, |x| x.1);
                let chance = items::compost_chance(st.id);
                if chance <= 0.0 || level >= 7 {
                    false
                } else {
                    if level == 0 || self.rng.d() < chance {
                        self.compost_to(to, level + 1);
                    } else {
                        self.sound(to, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_RATE);
                    }
                    true
                }
            }
            // L'alambic : par le haut, l'ingredient ; par le cote, le cristal de braise ou une fiole.
            Some(YAKUEN) => {
                self.fit_container(to, YAKUEN);
                let slots = self.world.chests.get_mut(&to).expect("alambic");
                let into = |slots: &mut Vec<Slot>, k: usize| -> bool {
                    match &mut slots[k] {
                        None => {
                            slots[k] = Some(st);
                            true
                        }
                        Some(x) if items::same(x, &st) && x.n < items::max_stack(st.id) => {
                            x.n += 1;
                            true
                        }
                        _ => false,
                    }
                };
                if d[1] < 0 {
                    into(slots, 3)
                } else if st.id == items::EMBER_CRYSTAL {
                    into(slots, 4)
                } else if matches!(st.id, items::POTION | items::SPLASH_POTION | items::LINGERING_POTION) {
                    (0..3).any(|k| slots[k].is_none() && into(slots, k))
                } else {
                    false
                }
            }
            Some(b @ (FURNACE | SMOKER)) => {
                // Un four d'avant devient d'abord un vrai four.
                self.refaire_four(to, b, target.map_or(0, |x| x.1));
                false
            }
            Some(shared::apport::PIECE) => return self.verser_au_four(to, st, d[1] < 0),
            Some(b) if shared::ro::is_oven(b) => {
                let f = self.world.furnaces.entry(to).or_default();
                let slot = if d[1] < 0 { &mut f.input } else { &mut f.fuel };
                match slot {
                    None => {
                        *slot = Some(st);
                        true
                    }
                    Some(x) if items::same(x, &st) && x.n < items::max_stack(st.id) => {
                        x.n += 1;
                        true
                    }
                    _ => false,
                }
            }
            // Pas de bloc conteneur : un vehicule a coffre, s'il y en a un dans la case.
            _ => return self.cargo_insert(to, st),
        };
        if done {
            self.cont_dirty.insert(to);
        }
        done
    }

    fn schedule(&mut self, due: u64, pos: [i32; 3], kind: u8, val: u8) {
        self.world.pending.push(Pending { due, pos, kind, val });
    }

    /// Le mimi-goke en `p` changera de phase dans `beats` battements.
    pub(crate) fn sensor_arm(&mut self, p: [i32; 3], beats: u64) {
        self.world.pending.retain(|e| e.pos != p);
        let due = self.world.rt + beats;
        self.schedule(due, p, K_SENSOR, 0);
        self.world.signal_dirty = true;
    }

    /// Appui sur un sceau : le hanko de pierre reste enfonce 20 ticks, un sceau de bois 30 (comme les boutons
    /// de pierre et de bois de Minecraft).
    pub(crate) fn press_button(&mut self, pos: [i32; 3], m: u8) {
        let b = self.world.get(pos).map_or(BUTTON, |x| x.0);
        if m & 1 == 0 && is_button(b) {
            self.sound(pos, shared::proto::sound::BUTTON, 0);
            self.world.set(pos, b, m | 1);
            let due = self.world.rt + button_beats(b);
            self.schedule(due, pos, K_BUTTON_OFF, 0);
        }
    }

    /// Le kendai dont on tourne la page bat deux ticks (LecternBlock.signalPageChange).
    pub(crate) fn lectern_pulse(&mut self, pos: [i32; 3], m: u8) {
        self.world.set(pos, KENDAI, m | shared::kendai::POWERED);
        let due = self.world.rt + shared::kendai::PULSE;
        self.schedule(due, pos, K_BUTTON_OFF, 0);
    }

    /// Le kensa de depart bat au debut d'une epreuve (TestBlock.trigger).
    pub(crate) fn kensa_pulse(&mut self, pos: [i32; 3], m: u8) {
        self.world.set(pos, shared::kensa::KENSA, m | shared::kensa::EMIT);
        let due = self.world.rt + shared::kensa::PULSE;
        self.schedule(due, pos, K_BUTTON_OFF, 0);
    }

    /// Les deux piquets d'une corde que l'on coupe sans cisailles : ils sonnent un instant.
    pub(crate) fn trip_hooks(&mut self, string: [i32; 3]) {
        let rt = self.world.rt;
        for d in DIRS4 {
            let mut q = add(string, d);
            for _ in 0..40 {
                match self.world.get(q) {
                    Some((TRIPWIRE, _)) => q = add(q, d),
                    Some((HOOK, m)) => {
                        self.world.plates.insert(q, rt);
                        self.world.set(q, HOOK, m | 1);
                        break;
                    }
                    _ => break,
                }
            }
        }
    }

    /// La blende luit quand on la touche ou qu'on marche dessus.
    pub(crate) fn light_ore(&mut self, p: [i32; 3]) {
        if let Some((VOLT_ORE, m)) = self.world.get(p) {
            self.world.set(p, VOLT_ORE_LIT, m);
        }
    }

    /// Le tansu a clochette donne autant de ki que de joueurs (et de karakuri) qui l'ont ouvert (15 au plus).
    /// Le taru ouvre ou ferme son couvercle ; les deux moities d'un tansu double comptent ensemble.
    pub(crate) fn trapped_viewers(&mut self, p: [i32; 3]) {
        self.barrel_lid(p);
        self.jubako_lid(p);
        for q in crate::rangement::chest_parts(&self.world, p) {
            if let Some((TRAPPED_CHEST, m)) = self.world.get(q) {
                // Et les karakuri qui y puisent ou y rangent.
                let golems = self.mobs.iter().filter(|m| m.karakuri.opened == Some(q)).count();
                let n = (self.store_viewers(q) + golems).min(15) as u8;
                if m & 15 != n {
                    self.world.set(q, TRAPPED_CHEST, (m & !15) | n);
                }
            }
        }
    }

    /// Les dalles s'enfoncent sous les joueurs, les creatures et les objets ; les cordes shimenawa
    /// se tendent a leur passage ; les rails guetteurs ne sentent que les chariots.
    fn press_plates(&mut self, rt: u64) {
        let dim = self.dim;
        // (case, chariot ?, vivant ?, hauteur des pieds)
        let mut cells: Vec<([i32; 3], bool, bool, f64)> = self
            .clients
            .values()
            .filter(|c| c.ready && !c.dead && c.dim == dim && c.mode != shared::rules::SPECTATOR)
            .map(|c| (cell_of(Vec3::from(c.pos)), false, true, c.pos[1]))
            .collect();
        cells.extend(self.mobs.iter().map(|m| (cell_of(m.pos), shared::mobs::is_cart(m.kind), !shared::mobs::vehicle(m.kind), m.pos.y)));
        cells.extend(self.drops.iter().map(|d| (cell_of(d.pos), false, false, d.pos.y)));
        cells.extend(self.world.orbs.iter().map(|o| (cell_of(o.pos), false, false, o.pos.y)));
        let mut weighed: HashMap<[i32; 3], u32> = HashMap::new();
        for (c, cart, living, feet) in cells {
            // La blende luit sous les pas.
            if living {
                self.light_ore([c[0], c[1] - 1, c[2]]);
            }
            let Some((b, m)) = self.world.get(c) else { continue };
            // Ce qui se pose sur une feuille d'akita-buki droite la fait pencher, sauf si le ki la tient
            // (BigDripleafBlock.entityInside, canEntityTilt : au-dessus de 11 seiziemes).
            if b == AKITABUKI && shared::fuki::tilt(m) == shared::fuki::NONE && feet - c[1] as f64 > 0.6875 && !self.joue(c) {
                self.world.set(c, AKITABUKI, shared::fuki::with_tilt(m, shared::fuki::UNSTABLE));
                self.world.schedule(c, AKITABUKI, shared::fuki::delay(shared::fuki::UNSTABLE), 0);
                continue;
            }
            let bit = match b {
                TRIPWIRE => 1,
                // Le plancher rossignol, de n'importe quelle essence : tout ce qui le touche l'enfonce.
                _ if is_wood_plate(b) => 1,
                // La dalle de sanctuaire ne sent que les etres vivants.
                STONE_PLATE | shared::tsuika::SUMI_PLATE if living => 1,
                LIGHT_PLATE | HEAVY_PLATE => {
                    *weighed.entry(c).or_default() += 1;
                    continue;
                }
                DETECTOR_RAIL if cart => 8,
                _ => continue,
            };
            self.world.plates.insert(c, rt);
            if m & bit == 0 {
                self.world.set(c, b, m | bit);
                // Le plancher ou la dalle qui s'enfonce claque (la shimenawa sonne a ses crochets).
                if b != TRIPWIRE && b != DETECTOR_RAIL {
                    self.sound(c, shared::proto::sound::BUTTON, 0);
                }
            }
        }
        // Les plateaux : le plateau leger compte un cran par chose posee, le lourd un par dix (15 au plus).
        for (c, n) in weighed {
            let Some((b, m)) = self.world.get(c) else { continue };
            let s = if b == LIGHT_PLATE { n.min(15) } else { n.div_ceil(10).min(15) } as u8;
            self.world.plates.insert(c, rt);
            if m & 15 != s {
                self.world.set(c, b, (m & !15) | s);
                if m & 15 == 0 && s > 0 {
                    self.sound(c, shared::proto::sound::BUTTON, 0);
                }
            }
        }
        if self.world.plates.is_empty() {
            return;
        }
        // Les plateaux lestes se relachent deux fois plus vite (getPressedTime : 10 ticks au lieu de 20).
        let beats = |p: [i32; 3]| if self.world.get(p).is_some_and(|(b, _)| matches!(b, LIGHT_PLATE | HEAVY_PLATE)) { PLATE_BEATS / 2 } else { PLATE_BEATS };
        let old: Vec<[i32; 3]> = self.world.plates.iter().filter(|(p, t)| rt - **t >= beats(**p)).map(|(p, _)| *p).collect();
        for p in old {
            self.world.plates.remove(&p);
            // Le plancher, la dalle ou le plateau qui se relache.
            if self.world.get(p).is_some_and(|(b, m)| (is_wood_plate(b) || matches!(b, STONE_PLATE | shared::tsuika::SUMI_PLATE)) && m & 1 != 0 || matches!(b, LIGHT_PLATE | HEAVY_PLATE) && m & 15 != 0) {
                self.sound(p, shared::proto::sound::BUTTON, 1);
            }
            match self.world.get(p) {
                Some((b, m)) if is_wood_plate(b) => self.world.set(p, b, m & !1),
                Some((b @ (TRIPWIRE | STONE_PLATE | shared::tsuika::SUMI_PLATE | HOOK), m)) => self.world.set(p, b, m & !1),
                Some((b @ (LIGHT_PLATE | HEAVY_PLATE), m)) => self.world.set(p, b, m & !15),
                Some((DETECTOR_RAIL, m)) => self.world.set(p, DETECTOR_RAIL, m & !8),
                _ => false,
            };
        }
    }

    /// Un poussoir doit-il sortir ? Du courant dans son moteur, ou ce qui le pousse, sauf par sa face avant.
    fn piston_powered(&self, p: [i32; 3], m: u8) -> bool {
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        let f = sg::facing6(m);
        self.world.science.sous_tension.contains(&p) || DIRS6.iter().any(|e| *e != f && sg::input(&get, p, *e) > 0)
    }

    /// Ce mecanisme recoit-il de quoi jouer : assez de courant, ou une poussee ?
    pub(crate) fn joue(&self, p: [i32; 3]) -> bool {
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        self.world.science.sous_tension.contains(&p) || sg::powered(&get, p) > 0
    }

    /// La feuille de l'akita-buki a son tick : elle penche, bascule, puis se redresse (BigDripleafBlock.tick) ;
    /// une poussee la redresse aussitot.
    pub(crate) fn tilt_leaf(&mut self, p: [i32; 3], m: u8) {
        use shared::fuki::{tilt, with_tilt, FULL, NONE, PARTIAL, UNSTABLE};
        let next = match tilt(m) {
            _ if self.joue(p) => NONE,
            UNSTABLE => PARTIAL,
            PARTIAL => FULL,
            _ => NONE,
        };
        if next != tilt(m) {
            self.world.set(p, AKITABUKI, with_tilt(m, next));
            // La feuille bascule (BigDripleafBlock.setTilt : en penchant, et en se redressant).
            if next == PARTIAL {
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_AKITABUKI_BASCULE);
            } else if next == NONE {
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_AKITABUKI_REDRESSE);
            }
        }
        if next != NONE {
            self.world.schedule(p, AKITABUKI, shared::fuki::delay(next), 0);
        }
    }

    /// Fait lire leurs entrees a tous les mecanismes charges.
    pub(crate) fn evaluate(&mut self, rt: u64) {
        self.evaluate_in(rt, None);
    }

    /// La lecture, sur tout ce qui est charge (`None`) ou sur le seul reseau qui touche ces cases.
    pub(crate) fn evaluate_in(&mut self, rt: u64, spots: Option<Vec<[i32; 3]>>) {
        let nodes: Vec<([i32; 3], B, u8)> = match spots {
            None => self.world.signal.iter().filter_map(|p| self.world.get(*p).map(|(b, m)| (*p, b, m))).collect(),
            Some(s) => self.network(&s).into_iter().filter_map(|p| self.world.get(p).map(|(b, m)| (p, b, m))).collect(),
        };

        // 1. La vieille tringlerie des temples : tiree d'un bout, elle bouge toute.
        let mut sets: Vec<([i32; 3], B, u8)> = Vec::new();
        {
            use shared::apport::TRINGLERIE;
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            // Elle ne se pousse pas elle-meme.
            let autres = |q: [i32; 3]| match get(q) {
                (TRINGLERIE, _) => (TRINGLERIE, 0),
                x => x,
            };
            let mut vus: HashSet<[i32; 3]> = HashSet::new();
            for (p, _, _) in nodes.iter().filter(|n| n.1 == TRINGLERIE) {
                if !vus.insert(*p) {
                    continue;
                }
                let (mut l, mut k) = (vec![*p], 0);
                while k < l.len() {
                    for q in sg::wire_neighbors(&get, l[k]) {
                        if vus.insert(q) {
                            l.push(q);
                        }
                    }
                    k += 1;
                }
                let on = l.iter().any(|q| sg::powered(&autres, *q) > 0) as u8;
                sets.extend(l.into_iter().filter(|q| get(*q).1 & 1 != on).map(|q| (q, TRINGLERIE, on)));
            }
        }
        for (p, b, m) in sets.drain(..) {
            self.world.set(p, b, m);
        }

        // 2. Les mecanismes.
        let busy: HashSet<[i32; 3]> = self.world.pending.iter().map(|e| e.pos).collect();
        let mut plan: Vec<Pending> = Vec::new();
        let mut primes: Vec<[i32; 3]> = Vec::new();
        let mut held: Vec<[i32; 3]> = Vec::new();
        let mut drums: Vec<([i32; 3], u8)> = Vec::new();
        // Les crochets de shimenawa qui se tendent ou se relachent : ils claquent.
        let mut hooks: Vec<([i32; 3], bool)> = Vec::new();
        let mut bells: Vec<[i32; 3]> = Vec::new();
        let mut models: Vec<[i32; 3]> = Vec::new();
        let mut commands: Vec<([i32; 3], bool)> = Vec::new();
        let mut judged: Vec<[i32; 3]> = Vec::new();
        let mut bulbs: Vec<([i32; 3], u8)> = Vec::new();
        let mut shelves: Vec<([i32; 3], bool)> = Vec::new();
        let mut doors: Vec<([i32; 3], B, bool)> = Vec::new();
        let (mut fed, mut rails): (Vec<[i32; 3]>, Vec<([i32; 3], B, u8)>) = (Vec::new(), Vec::new());
        {
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            for (p, b, m) in &nodes {
                let (p, b, m) = (*p, *b, *m);
                let free = !busy.contains(&p);
                match b {
                    LAMP | SIGTORCH => {
                        // Une lampe n'a que le courant : la toucher ne l'allume pas.
                        let on = self.world.science.sous_tension.contains(&p);
                        if on != (m & 1 == 1) {
                            sets.push((p, b, m ^ 1));
                        }
                    }
                    // Portes, trappes et kido (bit 1 : memoire du dernier etat, pour laisser la main au joueur
                    // entre-temps) : le courant ou la poussee qui arrive les ouvre, qui part les ferme. Une porte le recoit par
                    // l'une ou l'autre de ses moities (DoorBlock.neighborChanged).
                    _ if matches!(blocks::shape(b), blocks::Shape::Door | blocks::Shape::Trapdoor | blocks::Shape::Gate) => {
                        let mut on = self.joue(p);
                        if blocks::shape(b) == blocks::Shape::Door {
                            let other = add(p, if m & DOOR_UPPER != 0 { [0, -1, 0] } else { [0, 1, 0] });
                            on |= get(other).0 == b && self.joue(other);
                        }
                        if on != (m & DOOR_POWERED != 0) {
                            let open = if on { DOOR_OPEN | DOOR_POWERED } else { 0 };
                            sets.push((p, b, (m & !(DOOR_OPEN | DOOR_POWERED)) | open));
                            if on != (m & DOOR_OPEN != 0) && m & DOOR_UPPER == 0 {
                                doors.push((p, b, on));
                            }
                        }
                    }
                    EXPLOSIVE if m == 0 && self.joue(p) => primes.push(p),
                    PISTON | STICKY_PISTON => {
                        let want = self.piston_powered(p, m);
                        if free && want != (m & 8 != 0) {
                            let long = if want { self.effort_du_poussoir(p, m) } else { 1 };
                            plan.push(Pending { due: rt + long, pos: p, kind: K_PISTON, val: want as u8 + (long > 1) as u8 });
                        }
                    }
                    DROPPER | DISPENSER | ARTISAN => {
                        // Declenche sur le front montant seulement.
                        let on = self.joue(p);
                        if on && m & 8 == 0 {
                            sets.push((p, b, m | 8));
                            if free {
                                plan.push(Pending { due: rt + 2, pos: p, kind: K_EJECT, val: 0 });
                            }
                        } else if !on && m & 8 != 0 {
                            sets.push((p, b, m & !8));
                        }
                    }
                    _ if shared::bonsho::est(b) => {
                        // Le bonsho sonne quand le signal arrive (bit 2 : deja sonne).
                        let on = self.joue(p);
                        if on != (m & 4 != 0) {
                            sets.push((p, b, m ^ 4));
                            if on {
                                bells.push(p);
                            }
                        }
                    }
                    shared::kensa::KENSA if shared::kensa::mode(m) != shared::kensa::START => {
                        // Le kensa juge quand le signal arrive (bit 2 : deja recu).
                        let on = self.joue(p);
                        if on != (m & shared::kensa::POWERED != 0) {
                            sets.push((p, b, m ^ shared::kensa::POWERED));
                            if on {
                                judged.push(p);
                            }
                        }
                    }
                    x if shared::meirei::is(x) => {
                        // G17 : le bloc de commande retient le courant (bit 4) ; quand il arrive, il agit au tick suivant.
                        let on = self.joue(p);
                        if on != (m & shared::meirei::POWERED != 0) {
                            sets.push((p, b, m ^ shared::meirei::POWERED));
                            commands.push((p, on));
                        }
                    }
                    shared::hinagata::HINAGATA => {
                        // Le hinagata agit quand le signal arrive (bit 2 : deja recu).
                        let on = self.joue(p);
                        if on != (m & shared::hinagata::POWERED != 0) {
                            sets.push((p, b, m ^ shared::hinagata::POWERED));
                            if on {
                                models.push(p);
                            }
                        }
                    }
                    NOTE => {
                        // Le tambour sonne quand le signal arrive (bit 5 : deja frappe).
                        let on = self.joue(p);
                        if on != (m & 32 != 0) {
                            sets.push((p, b, m ^ 32));
                            if on {
                                drums.push((p, m));
                            }
                        }
                    }
                    HOPPER => {
                        let on = self.joue(p);
                        if on != (m & 8 != 0) {
                            sets.push((p, b, m ^ 8));
                        }
                    }
                    // G44 : la tete retient le courant : celles de Ryūjin et d'inoshishi-bito
                    // s'animent tant qu'il dure.
                    x if shared::dokuro::is(x) => {
                        let on = self.joue(p);
                        if on != (m & shared::dokuro::POWERED != 0) {
                            sets.push((p, b, m ^ shared::dokuro::POWERED));
                        }
                    }
                    HOOK => {
                        // Actif si la corde tendue jusqu'au piquet d'en face est touchee quelque part.
                        let d = neg(sg::attach_of(m));
                        let (mut q, mut touched, mut closed) = (add(p, d), false, false);
                        for _ in 0..40 {
                            match get(q) {
                                (TRIPWIRE, qm) => touched |= qm & 1 == 1,
                                (HOOK, qm) => {
                                    closed = sg::attach_of(qm) == d;
                                    break;
                                }
                                _ => break,
                            }
                            q = add(q, d);
                        }
                        // Une corde coupee sans cisailles fait sonner les piquets un instant.
                        let on = (closed && touched) || self.world.plates.contains_key(&p);
                        if on != (m & 1 == 1) {
                            sets.push((p, b, m ^ 1));
                            hooks.push((p, on));
                        }
                    }
                    POWERED_RAIL | ACTIVATOR_RAIL => {
                        // Un levier ne pousse pas un chariot : le rail electrique veut du vrai courant.
                        if if b == POWERED_RAIL { self.world.science.sous_tension.contains(&p) } else { self.joue(p) } {
                            fed.push(p);
                        }
                        rails.push((p, b, m));
                    }
                    TARGET if m & 15 != 0 && free => plan.push(Pending { due: rt + 10, pos: p, kind: K_TARGET_OFF, val: 0 }),
                    x if shared::sasayaki::is_sensor(x) && shared::sasayaki::phase(m) != shared::sasayaki::IDLE && free => plan.push(Pending { due: rt + 1, pos: p, kind: K_SENSOR, val: 0 }),
                    // Etats restes actifs dans une sauvegarde : on leur redonne une echeance.
                    TRIPWIRE | STONE_PLATE | shared::tsuika::SUMI_PLATE if m & 1 == 1 => held.push(p),
                    _ if is_wood_plate(b) && m & 1 == 1 => held.push(p),
                    DETECTOR_RAIL if m & 8 != 0 => held.push(p),
                    _ if is_button(b) && m & 1 == 1 && free => plan.push(Pending { due: rt + button_beats(b), pos: p, kind: K_BUTTON_OFF, val: 0 }),
                    LIGHT_PLATE | HEAVY_PLATE if m & 15 != 0 => held.push(p),
                    KENDAI if m & shared::kendai::POWERED != 0 && free => plan.push(Pending { due: rt + shared::kendai::PULSE, pos: p, kind: K_BUTTON_OFF, val: 0 }),
                    _ if m & 1 == 1 && shared::copper::is_rod(b) && free => plan.push(Pending { due: rt + ROD_BEATS, pos: p, kind: K_BUTTON_OFF, val: 0 }),
                    // L'ampoule d'akagane bascule chaque fois que le courant arrive ; le bit 1 retient
                    // qu'elle est alimentee, le bit 0 qu'elle est allumee.
                    // Le tana se lie ou se delie quand le courant change ; un voisin parti defait son lien.
                    _ if shared::woods::is_shelf(b) => {
                        let on = self.joue(p);
                        if on != (m & shared::tana::POWERED != 0) {
                            shelves.push((p, on));
                        } else if let Some(fixed) = Server::shelf_stale(get, p, m) {
                            sets.push((p, b, fixed));
                        }
                    }
                    _ if shared::copper::is_bulb(b) => {
                        let on = self.joue(p);
                        if on != (m & 2 != 0) {
                            let lit = if on { (m & 1) ^ 1 } else { m & 1 };
                            sets.push((p, b, (m & !3) | lit | (on as u8) << 1));
                            if lit != m & 1 {
                                bulbs.push((p, lit));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        // Un rail electrique joue s'il recoit du courant ; un levier qui le touche entraine jusqu'a huit rails de chaque cote.
        if !rails.is_empty() {
            let kind: HashMap<[i32; 3], B> = rails.iter().map(|r| (r.0, r.1)).collect();
            let mut reach: HashMap<[i32; 3], u8> = fed.iter().map(|p| (*p, 8)).collect();
            let mut head = 0;
            while head < fed.len() {
                let p = fed[head];
                head += 1;
                let left = reach[&p];
                for d in DIRS4 {
                    for dy in -1..=1 {
                        let q = [p[0] + d[0], p[1] + dy, p[2] + d[2]];
                        if left > 0 && kind.get(&q) == kind.get(&p) && reach.get(&q).copied().unwrap_or(0) < left - 1 {
                            reach.insert(q, left - 1);
                            fed.push(q);
                        }
                    }
                }
            }
            for (p, b, m) in rails {
                let on = reach.contains_key(&p);
                if on != (m & 8 != 0) {
                    sets.push((p, b, m ^ 8));
                }
            }
        }
        for (p, b, m) in sets {
            self.world.set(p, b, m);
        }
        for (p, on) in hooks {
            self.sound(p, shared::proto::sound::BLOC, if on { shared::proto::sound::BLOC_SHIMENAWA_TENDUE } else { shared::proto::sound::BLOC_SHIMENAWA_RELACHEE });
        }
        for (p, m) in drums {
            self.drum(p, m);
        }
        for p in bells {
            self.ring_bell(p);
        }
        for p in models {
            self.hinagata_trigger(p);
        }
        for (p, on) in commands {
            self.meirei_powered(p, on);
        }
        for p in judged {
            self.kensa_trigger(p);
        }
        shelves.sort_by_key(|s| s.0);
        for (p, on) in shelves {
            self.shelf_power(p, on);
        }
        for (p, lit) in bulbs {
            self.sound(p, shared::proto::sound::BULB, lit);
        }
        for (p, b, open) in doors {
            self.door_sound(p, b, open);
        }
        for p in held {
            self.world.plates.entry(p).or_insert(rt);
        }
        self.world.pending.extend(plan);
        for p in primes {
            self.prime(p, 4.0);
        }
    }

    /// Applique un changement arrive a echeance, si le composant est toujours la.
    fn apply(&mut self, e: Pending, rt: u64) {
        let Some((b, m)) = self.world.get(e.pos) else { return };
        match (e.kind, b) {
            (K_BUTTON_OFF, _) if is_button(b) => {
                self.world.set(e.pos, b, m & !1);
                self.sound(e.pos, shared::proto::sound::BUTTON, 1);
            }
            (K_BUTTON_OFF, shared::kensa::KENSA) => {
                self.world.set(e.pos, b, m & !shared::kensa::EMIT);
            }
            (K_BUTTON_OFF, KENDAI) => {
                self.world.set(e.pos, b, m & !shared::kendai::POWERED);
            }
            (K_BUTTON_OFF, _) if shared::copper::is_rod(b) => {
                self.world.set(e.pos, b, m & !1);
            }
            (K_PISTON, PISTON | STICKY_PISTON) => {
                // Une longue poussee s'arrete avec le courant.
                if e.val < 2 || self.piston_powered(e.pos, m) {
                    self.move_piston(e.pos, b, m, e.val >= 1)
                }
            }
            (K_EJECT, DROPPER) => self.eject(e.pos, m),
            (K_EJECT, DISPENSER) => self.dispense(e.pos, m),
            (K_EJECT, ARTISAN) => self.artisan_craft(e.pos, m),
            (K_TARGET_OFF, TARGET) => {
                self.world.set(e.pos, b, 0);
            }
            // Eveille, il se repose de force dix battements, ses vrilles se replient ; puis il ecoute de nouveau.
            (K_SENSOR, x) if shared::sasayaki::is_sensor(x) => {
                use shared::sasayaki as sk;
                if sk::phase(m) == sk::ACTIVE {
                    self.world.set(e.pos, b, sk::meta(0, sk::COOLDOWN, sk::facing(m)));
                    self.sound(e.pos, shared::proto::sound::MIMI, 1);
                    self.schedule(rt + sk::COOLDOWN_TICKS, e.pos, K_SENSOR, 0);
                } else {
                    self.world.set(e.pos, b, sk::meta(0, sk::IDLE, sk::facing(m)));
                }
            }
            _ => {}
        }
        // Un composant deplace ou casse entre-temps : on relit simplement le circuit.
        self.world.signal_dirty = true;
    }

    /// Combien de battements il faut a ce poussoir pour avancer sa file d'un metre : son poids frotte (six dixiemes, pierre sur
    /// pierre) ou se souleve, et son moteur n'a que ses watts. Une tringle lache un contrepoids d'un kilowatt.
    fn effort_du_poussoir(&self, p: [i32; 3], m: u8) -> u64 {
        let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
        let d = sg::facing6(m);
        let Some(mv) = sg::resolve(&get, p, add(p, d), d, true) else { return 1 };
        let kg: f64 = mv.push.iter().map(|q| shared::pesee::du_bloc(get(*q).0)).sum();
        let joules = kg * 9.81 * match d[1] {
            1 => 1.0,
            -1 => 0.0,
            _ => 0.6,
        };
        let watts = (self.world.science.watts(p) * shared::usa::machines::MOTEUR).max(if self.world.science.sous_tension.contains(&p) { 1.0 } else { 1000.0 });
        ((joules / watts * 10.0).ceil() as u64).clamp(1, 36_000)
    }

    /// Sort ou rentre la tete d'un poussoir karakuri.
    fn move_piston(&mut self, pos: [i32; 3], b: B, m: u8, extend: bool) {
        // La sortie decidee a lieu (Minecraft la traite dans le tick ou le courant arrive) ; le retrait, seulement si
        // le courant est toujours coupe.
        if extend == (m & 8 != 0) || (!extend && self.piston_powered(pos, m)) {
            return;
        }
        let d = sg::facing6(m);
        let head = add(pos, d);
        if !extend {
            self.sound(pos, shared::proto::sound::PISTON, 1);
            if self.world.get(head).is_some_and(|(hb, _)| hb == PISTON_HEAD) {
                self.world.set(head, AIR, 0);
            }
            self.world.set(pos, b, m & !8);
            // Rentre un battement a peine apres etre sorti (une impulsion d'un battement), le poussoir gluant crache
            // son bloc : il le laisse ou il l'a pousse, encore en mouvement (PistonBaseBlock.triggerEvent).
            let spit = self.world.piston_out.remove(&pos).is_some_and(|t| t + 1 >= self.world.rt);
            if b == STICKY_PISTON && !spit {
                // La glu de riz ramene le bloc qui touchait la tete, et tout ce que les blocs collants entrainent.
                let moved = {
                    let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                    sg::resolve(&get, pos, add(head, d), neg(d), false)
                };
                if let Some(mv) = moved {
                    self.move_blocks(&mv, neg(d));
                }
            }
            return;
        }
        // Les blocs a pousser (PistonStructureResolver) : douze au plus, blocs collants compris.
        let moved = {
            let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
            sg::resolve(&get, pos, head, d, true)
        };
        let Some(mv) = moved else { return };
        let mut cells = self.move_blocks(&mv, d);
        cells.push(head);
        let tick = self.tick;
        self.world.moving.retain(|_, t| *t >= tick);
        self.world.moving.insert(head, tick + shared::kaseki::MOVING_TICKS);
        self.world.set(head, PISTON_HEAD, (m & 7) | if b == STICKY_PISTON { 8 } else { 0 });
        self.world.set(pos, b, m | 8);
        self.world.piston_out.insert(pos, self.world.rt);
        self.sound(pos, shared::proto::sound::PISTON, 0);
        self.shove(&cells, d);
    }

    /// Deplace d'une case dans le sens `d` les blocs resolus (ceux qui se detachent tombent d'abord en objets).
    /// Renvoie les cases d'arrivee.
    fn move_blocks(&mut self, mv: &sg::Moved, d: [i32; 3]) -> Vec<[i32; 3]> {
        for p in &mv.destroy {
            self.break_block(*p, true);
        }
        let blocks: Vec<([i32; 3], B, u8)> = mv.push.iter().filter_map(|p| self.world.get(*p).map(|(b, m)| (*p, b, m))).collect();
        // Un bloc pousse perd l'eau qu'il gardait, et sa case n'en garde pas (PistonMovingBlockEntity).
        for (p, _, _) in &blocks {
            self.world.set_wet(*p, false);
            self.world.set(*p, AIR, 0);
        }
        let mut cells = Vec::with_capacity(blocks.len());
        for (p, b, m) in blocks {
            let to = add(p, d);
            self.world.set(to, b, m);
            self.world.slides.push((to, d, b, m));
            self.world.moving.insert(to, self.tick + shared::kaseki::MOVING_TICKS);
            cells.push(to);
        }
        cells
    }

    /// Ecarte les joueurs et les creatures des cases ou un bloc vient d'arriver : la moitie d'un bloc tout de suite,
    /// l'autre au tick suivant, comme le bloc en mouvement de Minecraft les pousse en deux ticks
    /// (PistonMovingBlockEntity.moveCollidedEntities).
    fn shove(&mut self, cells: &[[i32; 3]], d: [i32; 3]) {
        let inside = |p: Vec3, half: f64, height: f64| {
            cells.iter().any(|c| {
                p.x + half > c[0] as f64
                    && p.x - half < c[0] as f64 + 1.0
                    && p.y + height > c[1] as f64
                    && p.y < c[1] as f64 + 1.0
                    && p.z + half > c[2] as f64
                    && p.z - half < c[2] as f64 + 1.0
            })
        };
        let dim = self.dim;
        let players: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == dim && inside(Vec3::from(c.pos), c.hw(), c.h())).map(|(id, _)| *id).collect();
        let mobs: Vec<u32> = self.mobs.iter().filter(|m| inside(m.pos, 0.3, 0.9)).map(|m| m.id).collect();
        if players.is_empty() && mobs.is_empty() {
            return;
        }
        self.push_bodies(&players, &mobs, d);
        self.world.shoves.push((self.tick + 1, players, mobs, d));
    }

    /// Pousse d'un demi-bloc dans le sens `d` ces joueurs et ces creatures (un peu plus vers le haut, pour retomber
    /// dessus et non dedans).
    fn push_bodies(&mut self, players: &[u32], mobs: &[u32], d: [i32; 3]) {
        let dv = Vec3::new(d[0] as f64, d[1] as f64, d[2] as f64) * if d[1] > 0 { 0.51 } else { 0.5 };
        for id in players {
            if let Some(c) = self.clients.get_mut(id) {
                c.pos = (Vec3::from(c.pos) + dv).to_array();
                c.prev = c.pos;
                c.fall_peak = c.pos[1];
                c.send(ServerMsg::Teleport { pos: c.pos });
            }
        }
        for mob in self.mobs.iter_mut().filter(|m| mobs.contains(&m.id)) {
            mob.pos += dv;
        }
    }

    /// La seconde moitie des poussees de poussoir arrivees a leur tick.
    pub(crate) fn tick_shoves(&mut self) {
        if self.world.shoves.is_empty() {
            return;
        }
        let now = self.tick;
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut self.world.shoves).into_iter().partition(|s| s.0 <= now);
        self.world.shoves = later;
        for (_, players, mobs, d) in due {
            self.push_bodies(&players, &mobs, d);
        }
    }

}

impl Server {
    /// Aide au developpement : EPICUBE_DEMO=circuits construit une vitrine de circuits devant le joueur.
    pub(crate) fn demo_circuits(&mut self) {
        let o = [self.spawn[0].floor() as i32 - 7, self.spawn[1].floor() as i32 - 2, self.spawn[2].floor() as i32 + 3];
        let put = |srv: &mut Server, x: i32, dy: i32, z: i32, b: B, m: u8| {
            let p = [o[0] + x, o[1] + dy, o[2] + z];
            srv.world.ensure((p[0] >> 4, p[2] >> 4));
            srv.world.set(p, b, m);
            p
        };
        for z in -1..=13 {
            for x in -1..=15 {
                put(self, x, -1, z, STONE, 0);
                for dy in 0..7 {
                    put(self, x, dy, z, AIR, 0);
                }
            }
        }
        // Une batterie, un levier, une lampe : le courant part du plus, traverse tout et revient au moins.
        let boucle = |srv: &mut Server, z: i32, charge: (B, u8)| {
            put(srv, 1, 0, z, VOLT_BLOCK, 0);
            for (x, dz) in [(2, 0), (6, 0), (6, 1), (6, 2), (5, 2), (4, 2), (3, 2), (2, 2), (1, 2), (0, 2), (0, 1), (0, 0)] {
                put(srv, x, 0, z + dz, WIRE, 0);
            }
            put(srv, 3, 0, z, LEVER, 1);
            put(srv, 4, 0, z, WIRE, 0);
            put(srv, 5, 0, z, charge.0, charge.1);
        };
        boucle(self, 0, (LAMP, 0));
        boucle(self, 4, (NOTE, 7));
        boucle(self, 8, (PISTON, 2));
        // Sans courant : une dalle et une porte, un sceau et un poussoir, qu'on touche.
        put(self, 8, 0, 11, PLATE, 0);
        put(self, 9, 0, 11, DOOR, 0);
        put(self, 9, 1, 11, DOOR, DOOR_UPPER);
        put(self, 12, 0, 12, LEVER, 1);
        put(self, 12, 0, 11, PISTON, 0);
        put(self, 13, 0, 11, COBBLE, 0);
        // Rails : boucle avec un rail electrique qu'un levier tient, et un rail guetteur, et un chariot dessus.
        for i in 0..5 {
            for (x, z) in [(10 + i, 0), (10 + i, 2), (10, i.min(2)), (14, i.min(2))] {
                let b = if (x, z) == (12, 0) { POWERED_RAIL } else if (x, z) == (12, 2) { DETECTOR_RAIL } else { RAIL };
                let p = put(self, x, 0, z, b, 0);
                self.fix_rails_around(p);
            }
        }
        put(self, 12, 0, -1, LEVER, 1);
        put(self, 12, 0, 3, NOTE, 0);
        let cart = Vec3::new(o[0] as f64 + 11.5, o[1] as f64, o[2] as f64 + 0.5);
        self.spawn_mob(shared::mobs::CART, cart, 0.0, 1.0);
        self.world.updates.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dalle de pierre de 13 x 13 en altitude ; renvoie le serveur et le centre, un bloc au-dessus du sol.
    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([8 + dx, 300, 8 + dz], STONE, 0);
                for dy in 1..=17 {
                    srv.world.set([8 + dx, 300 + dy, 8 + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, [8, 301, 8])
    }

    fn at(c: [i32; 3], x: i32, z: i32) -> [i32; 3] {
        [c[0] + x, c[1], c[2] + z]
    }

    fn beats(srv: &mut Server, n: usize) {
        for _ in 0..n {
            srv.tick_signal();
        }
    }

    fn meta(srv: &Server, p: [i32; 3]) -> u8 {
        srv.world.get(p).map(|x| x.1).unwrap_or(0)
    }

    /// D4c : l'ampoule d'akagane bascule a chaque poussee (et garde son etat quand elle cesse) ; sur l'akagane, le tambour
    /// sonne le rappa.
    #[test]
    fn copper_bulb_toggles_on_each_pulse() {
        let (mut srv, c) = lab();
        let (lever, bulb) = (at(c, -2, 0), at(c, -1, 0));
        srv.world.set(lever, LEVER, 0);
        srv.world.set(bulb, COPPER_BULB + 1, 0);
        beats(&mut srv, 4);
        assert_eq!(meta(&srv, bulb), 0);
        for (on, want) in [(1, 3), (0, 1), (1, 2), (0, 0), (1, 3)] {
            srv.world.set(lever, LEVER, on);
            beats(&mut srv, 4);
            assert_eq!(meta(&srv, bulb), want, "levier {on}");
        }
        assert_eq!(blocks::emit(COPPER_BULB + 1, meta(&srv, bulb)), 12, "terni : 12 de lumiere");
        assert!(!sg::conductor(COPPER_BULB) && sg::conductor(COPPER_BLOCK));
        assert_eq!((instrument(COPPER_BLOCK), instrument(CUT_COPPER_STAIRS + 7), instrument(CHISELED_COPPER + 2)), (16, 19, 18));
        assert_eq!((instrument(COPPER_GRATE), instrument(COPPER_BULB + 3)), (0, 0));
    }

    /// D4d : le hiraishin frappe secoue ce qui le touche, et ce que touche le bloc qui le porte, quatre battements.
    #[test]
    fn lightning_rod_shakes_when_struck() {
        let (mut srv, c) = lab();
        let (block, bas, haut) = (at(c, 0, 0), at(c, -1, 0), [c[0] + 1, c[1] + 1, c[2]]);
        let rod = [block[0], block[1] + 1, block[2]];
        srv.world.set(block, STONE, 0);
        srv.world.set(rod, LIGHTNING_ROD, 0);
        srv.world.set(bas, IRON_TRAPDOOR, 0);
        srv.world.set(haut, IRON_TRAPDOOR, 0);
        beats(&mut srv, 3);
        assert_eq!((meta(&srv, bas) & 1, meta(&srv, haut) & 1), (0, 0));
        srv.strike_rod(rod);
        beats(&mut srv, 2);
        assert_eq!((meta(&srv, bas) & 1, meta(&srv, haut) & 1), (1, 1), "a travers son bloc, et a cote");
        beats(&mut srv, ROD_BEATS as usize + 4);
        assert_eq!((meta(&srv, rod), meta(&srv, bas) & 1), (0, 0));
        assert_eq!(instrument(LIGHTNING_ROD), 0);
    }

    /// G44 : une tete posee recoit le ki et le perd (SkullBlock.POWERED).
    #[test]
    fn powered_heads() {
        let (mut srv, c) = lab();
        let head = at(c, 0, 0);
        srv.world.set(head, shared::dokuro::RYUJIN, 4);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, head), 4);
        srv.world.set(at(c, 1, 0), LEVER, 1);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, head), 4 | shared::dokuro::POWERED);
        srv.world.set(at(c, 1, 0), AIR, 0);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, head), 4);
    }

    /// G34 : un levier ne fait recalculer que son reseau ; un circuit loin de lui reste tel quel, meme faux.
    #[test]
    fn only_the_touched_network_is_recomputed() {
        let (mut srv, c) = lab();
        let (lever, porte) = (at(c, -1, 0), at(c, 0, 0));
        srv.world.set(lever, LEVER, 0);
        srv.world.set(porte, IRON_TRAPDOOR, 0);
        let far = at(c, 5, 4);
        srv.world.set(far, IRON_TRAPDOOR, 0);
        beats(&mut srv, 4);
        let net = srv.network(&[lever]);
        assert!(net.contains(&lever) && net.contains(&porte) && !net.contains(&far));
        // Une trappe loin d'ici, tenue ouverte sans rien : le levier ne la touche pas.
        srv.world.signal_spots.clear();
        srv.world.signal_dirty = false;
        srv.world.set(far, IRON_TRAPDOOR, DOOR_OPEN | DOOR_POWERED);
        srv.world.signal_spots.clear();
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, porte) & 1, 1, "sa trappe s'ouvre");
        assert_eq!(meta(&srv, far) & 1, 1, "l'autre n'est pas relue");
    }

    /// Laisse au poussoir le temps de sa peine : dix battements par seconde, et un kilowatt.
    fn pousse(srv: &mut Server, piston: [i32; 3]) -> usize {
        (1..=40_000).find(|_| {
            beats(srv, 1);
            meta(srv, piston) & 8 != 0
        }).unwrap_or(0)
    }

    /// La tringlerie des vieux temples : un levier la tire d'un bout, elle ouvre a l'autre ; un fil, lui, ne pousse rien.
    #[test]
    fn old_linkage_pulls_what_it_touches() {
        let (mut srv, c) = lab();
        for (z, lien) in [(0, shared::apport::TRINGLERIE), (3, WIRE)] {
            srv.world.set(at(c, -3, z), LEVER, 0);
            for x in -2..=1 {
                srv.world.set(at(c, x, z), lien, 0);
            }
            srv.world.set(at(c, 2, z), IRON_TRAPDOOR, 0);
            beats(&mut srv, 2);
            srv.world.set(at(c, -3, z), LEVER, 1);
            beats(&mut srv, 2);
            assert_eq!(meta(&srv, at(c, 2, z)) & 1, (z == 0) as u8);
            srv.world.set(at(c, -3, z), LEVER, 0);
            beats(&mut srv, 2);
            assert_eq!((meta(&srv, at(c, 2, z)) & 1, meta(&srv, at(c, 0, z))), (0, 0), "lachee, elle revient");
        }
    }

    #[test]
    fn pistons_push_pull_and_stop() {
        let (mut srv, c) = lab();
        let (piston, lever) = (at(c, 0, 0), at(c, 1, 0));
        let up = |n: i32| [c[0], c[1] + n, c[2]];
        // Poussoir tourne vers le haut, douze pierres au-dessus.
        srv.world.set(piston, PISTON, 2);
        for n in 1..=12 {
            srv.world.set(up(n), STONE, 0);
        }
        srv.world.set(lever, LEVER, 1);
        // Trente-deux tonnes d'un metre, a un kilowatt : cinq minutes.
        let n = pousse(&mut srv, piston);
        assert!((2400..4200).contains(&n), "{n} battements");
        assert_eq!(srv.world.get(up(1)), Some((PISTON_HEAD, 2)));
        assert_eq!(srv.world.get(up(13)), Some((STONE, 0)), "douze blocs pousses");
        assert_eq!(meta(&srv, piston) & 8, 8);
        srv.world.set(lever, LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(srv.world.get(up(1)), Some((AIR, 0)));
        assert_eq!(srv.world.get(up(2)), Some((STONE, 0)), "un poussoir simple ne ramene rien");

        // Treize blocs : trop lourd.
        srv.world.set(up(1), STONE, 0);
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, piston) & 8, 0);
        assert_eq!(srv.world.get(up(1)), Some((STONE, 0)));
        srv.world.set(lever, LEVER, 0);
        for n in 1..=14 {
            srv.world.set(up(n), AIR, 0);
        }
        beats(&mut srv, 3);

        // L'obsidienne ne bouge pas.
        srv.world.set(up(1), OBSIDIAN, 0);
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, piston) & 8, 0);
        srv.world.set(lever, LEVER, 0);
        srv.world.set(up(1), AIR, 0);
        beats(&mut srv, 3);

        // Le poussoir gluant ramene son bloc.
        srv.world.set(piston, STICKY_PISTON, 2);
        srv.world.set(up(1), PLANKS, 0);
        srv.world.set(lever, LEVER, 1);
        assert!((10..20).contains(&pousse(&mut srv, piston)), "cent cinquante kilos : une seconde et demie");
        assert_eq!(srv.world.get(up(1)), Some((PISTON_HEAD, 2 | 8)));
        assert_eq!(srv.world.get(up(2)), Some((PLANKS, 0)));
        srv.world.set(lever, LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(srv.world.get(up(1)), Some((PLANKS, 0)));
        assert_eq!(srv.world.get(up(2)), Some((AIR, 0)));

        // Casser la tete emporte le corps.
        srv.world.set(lever, LEVER, 1);
        pousse(&mut srv, piston);
        srv.break_block(up(1), true);
        assert_eq!(srv.world.get(piston), Some((AIR, 0)));
    }

    #[test]
    fn button_plate_and_door() {
        let (mut srv, c) = lab();
        let (button, lamp) = (at(c, 0, 0), at(c, 1, 0));
        srv.world.set(button, BUTTON, 0);
        srv.world.set(lamp, IRON_TRAPDOOR, 0);
        beats(&mut srv, 3);
        srv.press_button(button, 0);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, lamp) & 1, 1);
        beats(&mut srv, BUTTON_BEATS as usize - 3);
        assert_eq!(meta(&srv, button) & 1, 1);
        beats(&mut srv, 5);
        assert_eq!(meta(&srv, button) & 1, 0);
        assert_eq!(meta(&srv, lamp) & 1, 0);

        // Plancher rossignol : enfonce tant qu'un joueur est dessus.
        let (plate, door) = (at(c, 0, 3), at(c, 1, 3));
        srv.world.set(plate, PLATE, 0);
        srv.world.set(door, DOOR, 0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [plate[0] as f64 + 0.5, plate[1] as f64, plate[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, plate), 1);
        assert_eq!(meta(&srv, door) & 1, 1, "la porte s'ouvre");
        if let Some(cl) = srv.clients.get_mut(&1) {
            cl.pos = [c[0] as f64 - 4.5, c[1] as f64, c[2] as f64 - 4.5];
        }
        beats(&mut srv, 15);
        assert_eq!(meta(&srv, plate), 0);
        assert_eq!(meta(&srv, door) & 1, 0);

    }

    #[test]
    fn hopper_moves_items_and_locks() {
        let (mut srv, c) = lab();
        let (hopper, top, dest, lever) = (at(c, 0, 0), [c[0], c[1] + 1, c[2]], at(c, 1, 0), at(c, 0, 1));
        srv.world.set(hopper, HOPPER, 0);
        srv.world.set(top, CHEST, 0);
        srv.world.set(dest, CHEST, 0);
        let mut slots = vec![None; 27];
        slots[2] = Some(Stack::new(DIRT as shared::items::Id, 3));
        srv.world.chests.insert(top, slots);
        // Alimentee, la tremie est bloquee.
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 20);
        assert_eq!(meta(&srv, hopper) & 8, 8);
        assert_eq!(items::count(&srv.world.chests[&top], DIRT), 3);
        srv.world.set(lever, LEVER, 0);
        beats(&mut srv, 30);
        assert_eq!(items::count(&srv.world.chests[&top], DIRT), 0, "le coffre du dessus est vide");
        assert_eq!(srv.world.chests.get(&dest).map(|s| items::count(s, DIRT as shared::items::Id)), Some(3), "tout est arrive en face");
    }

    #[test]
    fn drum_target_rope_and_detector_rail() {
        let (mut srv, c) = lab();
        // Tambour : frappe quand le signal arrive.
        let (drum, lever) = (at(c, -4, -4), at(c, -3, -4));
        srv.world.set(drum, NOTE, 5);
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, drum), 5 | 32, "frappe, la note est conservee");

        // Cible : une fleche au centre donne 15, au bord beaucoup moins ; le signal retombe ensuite.
        let (target, lamp) = (at(c, 0, 0), at(c, 1, 0));
        srv.world.set(target, TARGET, 0);
        srv.world.set(lamp, IRON_TRAPDOOR, 0);
        let face = Vec3::new(target[0] as f64 + 0.5, target[1] as f64 + 0.5, target[2] as f64 + 0.02);
        srv.hit_target(target, face);
        assert_eq!(meta(&srv, target), 15);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, lamp) & 1, 1);
        srv.hit_target(target, face + Vec3::new(0.4, 0.0, 0.0));
        assert!(meta(&srv, target) <= 5, "pres du bord : {}", meta(&srv, target));
        beats(&mut srv, 14);
        assert_eq!(meta(&srv, target), 0);
        assert_eq!(meta(&srv, lamp) & 1, 0);

        // Corde shimenawa entre deux piquets : un joueur qui la traverse les declenche.
        let (left, right) = (at(c, -2, 3), at(c, 2, 3));
        srv.world.set(at(c, -3, 3), STONE, 0);
        srv.world.set(at(c, 3, 3), STONE, 0);
        srv.world.set(left, HOOK, 2 << 1);
        srv.world.set(right, HOOK, 1 << 1);
        for x in -1..=1 {
            srv.world.set(at(c, x, 3), TRIPWIRE, 0);
        }
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, left) & 1, 0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 3.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, left) & 1, 1);
        assert_eq!(meta(&srv, right) & 1, 1);
        srv.clients.clear();
        beats(&mut srv, 15);
        assert_eq!(meta(&srv, left) & 1, 0);
        // Corde coupee : plus rien ne se declenche.
        srv.world.set(at(c, 1, 3), AIR, 0);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 3.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        beats(&mut srv, 4);
        assert_eq!(meta(&srv, left) & 1, 0);

        // Rail guetteur : il ne sent que les chariots.
        let rail = at(c, 4, -4);
        srv.world.set(rail, DETECTOR_RAIL, 0);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, rail) & 8, 0);
        srv.spawn_mob(shared::mobs::CART, Vec3::new(rail[0] as f64 + 0.5, rail[1] as f64, rail[2] as f64 + 0.5), 0.0, 1.0);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, rail) & 8, 8);
    }

    #[test]
    fn dropper_feeds_a_chest() {
        let (mut srv, c) = lab();
        let (dropper, chest, lever) = (at(c, 0, 0), at(c, 1, 0), at(c, 0, 1));
        srv.world.set(dropper, DROPPER, 0);
        srv.world.set(chest, CHEST, 0);
        let mut slots = vec![None; 27];
        slots[4] = Some(Stack::new(DIRT as shared::items::Id, 3));
        srv.world.chests.insert(dropper, slots);
        srv.world.set(lever, LEVER, 0);
        beats(&mut srv, 3);
        for round in 1..=2u32 {
            srv.world.set(lever, LEVER, 1);
            beats(&mut srv, 5);
            srv.world.set(lever, LEVER, 0);
            beats(&mut srv, 3);
            let got = srv.world.chests.get(&chest).map(|s| items::count(s, DIRT as shared::items::Id)).unwrap_or(0);
            assert_eq!(got, round, "un objet par front montant");
        }
        assert_eq!(items::count(&srv.world.chests[&dropper], DIRT as shared::items::Id), 1);
    }

    /// D5f : le carreau d'Arita (la terre cuite emaillee) se pousse en gardant son sens, mais un poussoir collant ne
    /// le ramene pas, et un bloc de mochi ne l'entraine pas.
    #[test]
    fn glazed_tiles_are_pushed_not_pulled() {
        let tile = shared::dyes::glazed(shared::dyes::CYAN);
        let (mut srv, c) = lab();
        let piston = at(c, 0, 0);
        srv.world.set(piston, STICKY_PISTON, 0);
        srv.world.set(at(c, 1, 0), tile, 2);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        pousse(&mut srv, piston);
        assert_eq!(srv.world.get(at(c, 2, 0)), Some((tile, 2)), "pousse, le motif garde son sens");
        srv.world.set(at(c, -1, 0), LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, piston) & 8, 0, "le poussoir est rentre");
        assert_eq!((srv.world.get(at(c, 2, 0)), srv.world.get(at(c, 1, 0)).map(|x| x.0)), (Some((tile, 2)), Some(AIR)), "le carreau n'est pas ramene");
        // Une pierre, elle, revient.
        srv.world.set(at(c, 2, 0), AIR, 0);
        srv.world.set(at(c, 1, 0), STONE, 0);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        pousse(&mut srv, piston);
        srv.world.set(at(c, -1, 0), LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(srv.world.get(at(c, 1, 0)).map(|x| x.0), Some(STONE));
        // Un bloc de mochi pousse laisse sur place le carreau colle a son flanc.
        let (mut srv, c) = lab();
        srv.world.set(at(c, 0, 0), PISTON, 0);
        srv.world.set(at(c, 1, 0), MOCHI_BLOCK, 0);
        srv.world.set(at(c, 1, 1), tile, 0);
        srv.world.set(at(c, 1, -1), STONE, 0);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        pousse(&mut srv, at(c, 0, 0));
        assert_eq!(srv.world.get(at(c, 2, 0)).map(|x| x.0), Some(MOCHI_BLOCK));
        assert_eq!(srv.world.get(at(c, 2, -1)).map(|x| x.0), Some(STONE), "la pierre suit le mochi");
        assert_eq!((srv.world.get(at(c, 1, 1)).map(|x| x.0), srv.world.get(at(c, 2, 1)).map(|x| x.0)), (Some(tile), Some(AIR)), "le carreau reste");
    }

    #[test]
    fn pistons_need_a_touch_and_sticky_blocks_follow() {
        // Un levier qui ne touche pas le poussoir (a cote de la case du dessus) ne lui fait rien.
        let (mut srv, c) = lab();
        let piston = at(c, 0, 0);
        srv.world.set(piston, PISTON, 0);
        srv.world.set([c[0], c[1] + 1, c[2] + 1], LEVER, 1);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, piston) & 8, 0);

        // Un bloc de mochi entraine ses voisins de cote ; le mizuame ne colle pas au mochi.
        let (mut srv, c) = lab();
        let piston = at(c, 0, 0);
        srv.world.set(piston, PISTON, 0);
        srv.world.set(at(c, 1, 0), MOCHI_BLOCK, 0);
        srv.world.set(at(c, 1, 1), STONE, 0);
        srv.world.set([c[0] + 1, c[1] + 1, c[2]], PLANKS, 0);
        srv.world.set(at(c, 1, -1), MIZUAME_BLOCK, 0);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        pousse(&mut srv, piston);
        assert_eq!(srv.world.get(at(c, 2, 0)).map(|x| x.0), Some(MOCHI_BLOCK));
        assert_eq!(srv.world.get(at(c, 2, 1)).map(|x| x.0), Some(STONE), "le voisin colle suit");
        assert_eq!(srv.world.get([c[0] + 2, c[1] + 1, c[2]]).map(|x| x.0), Some(PLANKS));
        assert_eq!(srv.world.get(at(c, 1, -1)).map(|x| x.0), Some(MIZUAME_BLOCK), "le mizuame reste");
        // Un poussoir collant ramene toute la structure.
        let (mut srv, c) = lab();
        let piston = at(c, 0, 0);
        srv.world.set(piston, STICKY_PISTON, 0);
        srv.world.set(at(c, 1, 0), MOCHI_BLOCK, 0);
        srv.world.set(at(c, 1, 1), STONE, 0);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        pousse(&mut srv, piston);
        srv.world.set(at(c, -1, 0), LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(srv.world.get(at(c, 1, 0)).map(|x| x.0), Some(MOCHI_BLOCK));
        assert_eq!(srv.world.get(at(c, 1, 1)).map(|x| x.0), Some(STONE), "ramenee avec le mochi");
        assert_eq!(srv.world.get(at(c, 2, 1)).map(|x| x.0), Some(AIR));
    }

    #[test]
    fn targets_read_the_distance_to_their_centre() {
        // La cible : 15 au centre, 1 au bord.
        let (mut srv, c) = lab();
        let t = at(c, 0, 0);
        srv.world.set(t, TARGET, 0);
        srv.hit_target(t, Vec3::new(t[0] as f64 + 0.5, t[1] as f64 + 0.5, t[2] as f64 + 1.0));
        assert_eq!(meta(&srv, t), 15);
        srv.hit_target(t, Vec3::new(t[0] as f64 + 0.98, t[1] as f64 + 0.5, t[2] as f64 + 1.0));
        assert_eq!(meta(&srv, t), 1);
        srv.hit_target(t, Vec3::new(t[0] as f64 + 0.75, t[1] as f64 + 0.5, t[2] as f64 + 1.0));
        assert_eq!(meta(&srv, t), 8, "15 x 0,5 arrondi au-dessus");
    }

    /// Une impulsion d'un battement : le poussoir gluant sort et crache son bloc, qu'il laisse la ou il l'a pousse ;
    /// une boule de neige tient la cible 8 ticks, une fleche 20.
    #[test]
    fn sticky_spits_and_every_projectile_hits_the_target() {
        let (mut srv, c) = lab();
        let (piston, lever) = (at(c, 0, 0), at(c, 1, 0));
        let up = |n: i32| [c[0], c[1] + n, c[2]];
        srv.world.set(piston, STICKY_PISTON, 2);
        // Un ballot de laine : assez leger pour partir d'un coup.
        srv.world.set(up(1), WOOL, 0);
        srv.world.set(lever, LEVER, 1);
        beats(&mut srv, 1);
        srv.world.set(lever, LEVER, 0);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, piston) & 8, 0, "rentre");
        assert_eq!(srv.world.get(up(1)), Some((AIR, 0)));
        assert_eq!(srv.world.get(up(2)), Some((WOOL, 0)), "le bloc crache reste pousse");
        assert!(srv.world.slides.contains(&(up(2), [0, 1, 0], WOOL, 0)), "il a glisse");
        // G18 : sa case est « en mouvement » deux ticks (moving_piston).
        assert!(srv.world.moving.get(&up(2)).is_some_and(|t| *t >= srv.tick && *t <= srv.tick + shared::kaseki::MOVING_TICKS + 4));

        let t = at(c, 3, 3);
        srv.world.set(t, TARGET, 0);
        let face = Vec3::new(t[0] as f64 + 0.5, t[1] as f64 + 0.5, t[2] as f64 + 1.0);
        srv.hit_target_by(t, face, false);
        assert_eq!(meta(&srv, t), 15);
        beats(&mut srv, 3);
        assert_eq!(meta(&srv, t), 15);
        beats(&mut srv, 1);
        assert_eq!(meta(&srv, t), 0, "huit ticks pour une boule de neige");
        srv.hit_target_by(t, face, true);
        beats(&mut srv, 9);
        assert_eq!(meta(&srv, t), 15, "vingt pour une fleche");
        beats(&mut srv, 1);
        assert_eq!(meta(&srv, t), 0);
    }

    #[test]
    fn weighted_plates_buttons_trapped_chest_iron_door_ore_and_notes() {
        // Plateaux : le leger compte un cran par objet pose, le lourd un cran par dix.
        let (mut srv, c) = lab();
        let (light, heavy, stone) = (at(c, -2, 0), at(c, 2, 0), at(c, 0, 2));
        srv.world.set(light, LIGHT_PLATE, 0);
        srv.world.set(heavy, HEAVY_PLATE, 0);
        srv.world.set(stone, STONE_PLATE, 0);
        let mid = |p: [i32; 3]| Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.01, p[2] as f64 + 0.5);
        let still = Vec3::new(0.0, 0.0, 0.0);
        for _ in 0..3 {
            srv.spawn_drop(mid(light), still, Stack::new(DIRT as shared::items::Id, 1), 10.0);
        }
        for _ in 0..11 {
            srv.spawn_drop(mid(heavy), still, Stack::new(DIRT as shared::items::Id, 1), 10.0);
        }
        srv.spawn_drop(mid(stone), still, Stack::new(DIRT as shared::items::Id, 1), 10.0);
        beats(&mut srv, 1);
        assert_eq!(meta(&srv, light) & 15, 3, "trois objets : force 3");
        assert_eq!(meta(&srv, heavy) & 15, 2, "onze objets : force 2 sur le lourd");
        assert_eq!(meta(&srv, stone) & 1, 0, "la dalle de sanctuaire ignore les objets");
        srv.spawn_mob(shared::mobs::PIG, mid(stone), 0.0, 10.0);
        beats(&mut srv, 1);
        assert_eq!(meta(&srv, stone) & 1, 1, "mais pas les betes");
        srv.drops.clear();
        srv.mobs.clear();
        // Les plateaux lestes se relachent en 10 ticks, la dalle en 20 (getPressedTime).
        beats(&mut srv, PLATE_BEATS as usize / 2 + 1);
        assert_eq!(meta(&srv, light) & 15, 0);
        assert_eq!(meta(&srv, heavy) & 15, 0);
        assert_eq!(meta(&srv, stone) & 1, 1, "la dalle tient encore");
        beats(&mut srv, PLATE_BEATS as usize / 2 + 1);
        assert_eq!(meta(&srv, stone) & 1, 0);

        // Sceaux : le hanko de pierre tient 10 battements, le sceau de kiri 15 ; une fleche enfonce le kiri.
        let (mut srv, c) = lab();
        let (stone_b, wood_b) = (at(c, -1, 0), at(c, 1, 0));
        srv.world.set(stone_b, BUTTON, 0);
        srv.world.set(wood_b, WOOD_BUTTON, 0);
        srv.press_button(stone_b, 0);
        srv.press_button(wood_b, 0);
        beats(&mut srv, 11);
        assert_eq!(meta(&srv, stone_b) & 1, 0, "le hanko est remonte");
        assert_eq!(meta(&srv, wood_b) & 1, 1, "le kiri tient encore");
        beats(&mut srv, 5);
        assert_eq!(meta(&srv, wood_b) & 1, 0);
        srv.hit_target(wood_b, mid(wood_b));
        assert_eq!(meta(&srv, wood_b) & 1, 1, "la fleche l'enfonce");
        srv.hit_target(stone_b, mid(stone_b));
        assert_eq!(meta(&srv, stone_b) & 1, 0, "pas le hanko de pierre");

        // Le sceau et le plancher rossignol de chaque essence : 15 battements d'appui, la fleche qui enfonce le
        // sceau, et le plancher que tout enfonce, un simple objet compris ; ils ouvrent la trappe voisine.
        for e in 0..shared::woods::COUNT {
            let (mut srv, c) = lab();
            let (button, plate) = (shared::woods::button(e), shared::woods::plate(e));
            let (b_at, lamp_b, p_at, lamp_p) = (at(c, -3, 0), at(c, -2, 0), at(c, 2, 0), at(c, 3, 0));
            srv.world.set(b_at, button, 0);
            srv.world.set(lamp_b, IRON_TRAPDOOR, 0);
            srv.world.set(p_at, plate, 0);
            srv.world.set(lamp_p, IRON_TRAPDOOR, 0);
            srv.press_button(b_at, 0);
            beats(&mut srv, 2);
            assert_eq!((meta(&srv, b_at) & 1, meta(&srv, lamp_b) & 1), (1, 1), "{} ouvre la trappe", shared::items::name(button));
            beats(&mut srv, 9);
            assert_eq!(meta(&srv, b_at) & 1, 1, "{} tient plus de 10 battements", shared::items::name(button));
            beats(&mut srv, 6);
            assert_eq!(meta(&srv, b_at) & 1, 0, "{} remonte apres 15", shared::items::name(button));
            srv.hit_target(b_at, mid(b_at));
            assert_eq!(meta(&srv, b_at) & 1, 1, "la fleche l'enfonce");
            srv.spawn_drop(mid(p_at), Vec3::new(0.0, 0.0, 0.0), Stack::new(DIRT as shared::items::Id, 1), 10.0);
            beats(&mut srv, 2);
            assert_eq!((meta(&srv, p_at) & 1, meta(&srv, lamp_p) & 1), (1, 1), "{} sent un objet", shared::items::name(plate));
            srv.drops.clear();
            beats(&mut srv, PLATE_BEATS as usize + 2);
            assert_eq!(meta(&srv, p_at) & 1, 0, "{} remonte", shared::items::name(plate));
        }

        // Tansu a clochette : un cran par joueur qui l'a ouvert, et la trappe a cote s'ouvre.
        let (mut srv, c) = lab();
        let (chest, lamp) = (at(c, 0, 0), at(c, 1, 0));
        srv.world.set(chest, TRAPPED_CHEST, 0);
        srv.world.set(lamp, IRON_TRAPDOOR, 0);
        for id in 1..=2u32 {
            let (tx, _rx) = mpsc::channel();
            std::mem::forget(_rx);
            let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 - 2.5]);
            cl.ready = true;
            srv.clients.insert(id, cl);
            srv.open_window(id, Win::Chest(chest));
        }
        assert_eq!(meta(&srv, chest) & 15, 2, "deux joueurs l'ont ouvert");
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, lamp) & 1, 1);
        srv.close_window(1);
        srv.close_window(2);
        assert_eq!(meta(&srv, chest) & 15, 0);
        beats(&mut srv, 4);
        assert_eq!(meta(&srv, lamp) & 1, 0);

        // Porte de kura : la main ne l'ouvre pas.
        let (mut srv, c) = lab();
        let door = at(c, 0, 0);
        srv.world.set(door, IRON_DOOR, 0);
        srv.world.set(at(c, -1, 0), LEVER, 1);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, door) & 1, 1, "le levier l'ouvre");
        srv.world.set(at(c, -1, 0), LEVER, 0);
        beats(&mut srv, 2);
        assert_eq!(meta(&srv, door) & 1, 0);

        // La blende (elle luit quand on la frotte) : elle s'allume sous les pas et s'eteint au tick aleatoire suivant.
        let (mut srv, c) = lab();
        let ore = [c[0], c[1] - 1, c[2]];
        srv.world.set(ore, VOLT_ORE, 1);
        let (tx, _rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64, c[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        beats(&mut srv, 1);
        assert_eq!(srv.world.get(ore), Some((VOLT_ORE_LIT, 1)), "allume, dans l'ardoise");
        assert_eq!(blocks::emit(VOLT_ORE_LIT, 1), 9);
        srv.clients.clear();
        srv.random_tick(ore);
        assert_eq!(srv.world.get(ore), Some((VOLT_ORE, 1)));

        // Tambour : l'instrument depend du bloc qui le porte, et un bloc pose dessus l'etouffe.
        assert_eq!((instrument(STONE), instrument(GLASS), instrument(PLANKS), instrument(DIRT)), (1, 3, 4, 0));
        assert_eq!((instrument(IRON_BLOCK), instrument(ICE), instrument(BONE_BLOCK), instrument(GLOW_MOSS)), (10, 8, 9, 15));
        let (mut srv, c) = lab();
        let drum = at(c, 0, 0);
        srv.world.set([c[0], c[1] - 1, c[2]], GLASS, 0);
        srv.world.set(drum, NOTE, 7);
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 2.5, c[1] as f64, c[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let heard = |rx: &mpsc::Receiver<ServerMsg>| -> Vec<(u8, u8)> {
            rx.try_iter().filter_map(|m| if let ServerMsg::Sound { kind, pitch, .. } = m { Some((kind, pitch)) } else { None }).collect()
        };
        srv.drum(drum, 7);
        assert!(heard(&rx).contains(&(shared::proto::sound::NOTE + 3, 7)), "hyoshigi sur le verre");
        srv.world.set([c[0], c[1] + 1, c[2]], PLANKS, 0);
        srv.drum(drum, 7);
        assert!(heard(&rx).is_empty(), "un bloc dessus l'etouffe");

        // Corde coupee sans cisailles : les deux piquets sonnent un instant.
        let (mut srv, c) = lab();
        let (left, right) = (at(c, -2, 0), at(c, 2, 0));
        srv.world.set(at(c, -3, 0), STONE, 0);
        srv.world.set(at(c, 3, 0), STONE, 0);
        srv.world.set(left, HOOK, 2 << 1);
        srv.world.set(right, HOOK, 1 << 1);
        for x in -1..=1 {
            srv.world.set(at(c, x, 0), TRIPWIRE, 0);
        }
        beats(&mut srv, 3);
        srv.trip_hooks(at(c, 0, 0));
        srv.world.set(at(c, 0, 0), AIR, 0);
        beats(&mut srv, 1);
        assert_eq!((meta(&srv, left) & 1, meta(&srv, right) & 1), (1, 1));
        beats(&mut srv, PLATE_BEATS as usize + 2);
        assert_eq!((meta(&srv, left) & 1, meta(&srv, right) & 1), (0, 0));
    }
}

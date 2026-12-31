//! Simulation du monde : fluides, chute du sable, pousse des cultures et des arbres.
use super::*;
use shared::blocks::*;
use shared::temps as vrai;

pub(crate) const DIRS4: [[i32; 3]; 4] = [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1]];
/// Blocs changes dont les voisins sont prevenus en un tick, au plus (le reste attend le tick suivant).
const MAX_UPDATES: usize = 65536;
/// Ticks planifies traites en un tick, au plus (comme Minecraft).
const MAX_TICKS: usize = 65536;
/// L'ordre dans lequel un bloc previent ses voisins, celui de Minecraft : ouest, est, bas, haut, nord, sud.
const ORDER: [[i32; 3]; 6] = [[-1, 0, 0], [1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];

fn add(p: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}


/// Les blocs qui reagissent a un tick au hasard (`Server::random_tick`), quelle que soit leur metadonnee ; l'eau qui
/// porte du kombu a part. Une tranche qui n'en tient aucun est sautee (n° 120, comme Minecraft).
pub(crate) fn ticks_randomly(b: B) -> bool {
    static TABLE: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    shared::registre::rangee(&TABLE, b, |b| {
        matches!(
            b,
            LAVA | ABYSS_PORTAL
                | shared::apport::EMPREINTE
                | shared::apport::GLACE_GLACIER
                | blocks::UMIGAME_TAMAGO
                | blocks::GAMA_TAMAGO
                | blocks::BAKU_TAMAGO
                | shared::momen::HOSHI_MOMEN
                | shared::glycine::BUD
                | shared::yomi::SHIDARE
                | shared::yomi::NEJIRE
                | SNOW_LAYER
                | ICE
                | STALACTITE
                | shared::kanketsu::TOGE
                | shared::kanketsu::FUNKI
                | shared::suisho::BUDDING
                | blocks::KODAMA
                | blocks::HIRUGI_TSURI
                | blocks::VOLT_ORE_LIT
                | blocks::REISHI
                | shared::flowers::GEKKA
                | shared::flowers::GEKKA_TOJI
                | WHEAT
                | CARROT
                | SOY
                | KABU
                | STEM
                | SUIKA_STEM
                | TEA
                | KOKEMOMO
                | KAGARI_NAE
                | UTSUBO_NAE
                | BAMBOO
                | TAKENOKO
                | TSUTA
                | HOZUKI
                | GRASS
                | KINSHI
                | FARMLAND
                | CACTUS
                | SATOKIBI
                | SHIITAKE
                | BENITENGU
                | KAKAO
        ) || shared::yomi::is_nylium(b)
            || shared::copper::next(b).is_some()
            || shared::woods::is_leaves(b)
            || shared::woods::is_sapling(b)
            || shared::apport::culture_de(b)
            || shared::apport::agee(b)
            || matches!(b, shared::apport::SAGUARO | shared::apport::TETE_JOSUE | shared::apport::KUZU_RACINE | shared::apport::KUZU)
            || matches!(b, shared::apport::ANDAIN | shared::apport::FOIN_SEC)
    })
}

impl Server {
    pub(crate) fn is_day(&self) -> bool {
        shared::terre::jour(self.dim) && (self.time * std::f64::consts::TAU).sin() * 3.0 + 0.5 > 0.3
    }

    /// Amorce un explosif : il quitte sa place et devient une charge qui brille, saute un peu, tombe, se laisse
    /// pousser, puis eclate au bout de sa meche (TntBlock.prime, PrimedTnt : 80 ticks d'ordinaire).
    pub(crate) fn prime(&mut self, p: [i32; 3], delay: f64) {
        // La regle explosifs_actifs les rend inertes.
        if !self.game.on(shared::gamerules::TNT_EXPLODES) {
            return;
        }
        // (Une charge amorcee d'une ancienne partie, restee bloc, s'amorce encore.)
        if self.world.get(p).is_some_and(|(b, _)| b == EXPLOSIVE) {
            self.world.set(p, AIR, 0);
            self.vibrate_at(p, shared::sasayaki::OPEN, None);
            self.sound(p, shared::proto::sound::FUSE, 0);
            // Un petit bond : 0,2 bloc par tick vers le haut, 0,02 de cote au hasard.
            let a = self.rng.d() * std::f64::consts::TAU;
            let vel = Vec3::new(-a.sin() * 0.02, 0.2, -a.cos() * 0.02) * 20.0;
            self.start_primed(Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5), vel, delay);
        }
    }

    pub(crate) fn tick_primed(&mut self) {
        if self.world.primed.is_empty() {
            return;
        }
        let mut boom = Vec::new();
        self.world.primed.retain_mut(|(p, t)| {
            *t -= DT;
            if *t <= 0.0 {
                boom.push(*p);
            }
            *t > 0.0
        });
        for p in boom {
            if self.world.get(p) == Some((EXPLOSIVE, 1)) {
                self.world.set(p, AIR, 0);
                self.blast = 1;
                self.explode(Vec3::new(p[0] as f64 + 0.5, p[1] as f64 + 0.5, p[2] as f64 + 0.5), 4.0);
            }
        }
    }

    /// Fait reagir le monde, a chaque tick, comme Minecraft :
    /// 1. chaque bloc qui vient de changer previent ses six voisins, toujours dans le meme ordre (ouest, est,
    ///    bas, haut, nord, sud) ; ce qu'ils changent a leur tour previent les leurs, dans le meme tick ;
    /// 2. puis les ticks planifies arrives a echeance passent, dans l'ordre (echeance, priorite, arrivee) :
    ///    l'eau toutes les 5 ticks, la lave toutes les 30 (10 dans l'Abime), le sable apres 2.
    pub(crate) fn tick_updates(&mut self) {
        self.world.now = self.tick;
        let mut budget = MAX_UPDATES;
        self.drain_updates(&mut budget);
        let mut done = 0;
        while done < MAX_TICKS {
            let Some((&key, _)) = self.world.ticks.first_key_value() else { break };
            if key.0 > self.tick {
                break;
            }
            let Some((p, b)) = self.world.ticks.remove(&key) else { break };
            // Le chunk est decharge : le tick est mis de cote jusqu'a son retour (voir `World::ensure`), au lieu de se
            // perdre et de laisser l'eau ou la lave figees pour toujours, sans tenir le monde eveille en attendant.
            // La Terre : la case vit peut-etre maintenant dans une autre grille (voir `coutures`).
            let p = if self.world.vit(p) {
                p
            } else {
                self.world.ticked.remove(&(p, b));
                self.world.place_vivante(p).or_else(|| shared::planete::globe::bloc(p)).unwrap_or(p)
            };
            let ck = (p[0] >> 4, p[2] >> 4);
            if !self.world.chunks.contains_key(&ck) {
                self.world.parked.entry(ck).or_default().push((key.1, p, b));
                continue;
            }
            self.world.ticked.remove(&(p, b));
            done += 1;
            // Le bloc a pu changer depuis : le tick ne vaut que pour celui qui l'a demande (l'eau, aussi pour le
            // bloc qui la garde).
            if let Some((now, m)) = self.world.get(p).filter(|(now, _)| *now == b) {
                self.scheduled_tick(p, now, m);
                // Ce que le tick a change previent ses voisins tout de suite.
                self.drain_updates(&mut budget);
            } else if b == WATER && self.world.wet(p) {
                self.fluid_out(p, WATER, 0, 7);
                self.drain_updates(&mut budget);
            }
        }
    }

    /// Previent les voisins des blocs qui viennent de changer, en cascade, dans la limite de `budget`.
    pub(crate) fn drain_updates(&mut self, budget: &mut usize) {
        while let Some(p) = self.world.updates.pop_front() {
            if *budget == 0 {
                self.world.updates.push_front(p);
                break;
            }
            *budget -= 1;
            // Le bloc lui-meme (pose ou change), puis ses voisins.
            self.react(p);
            for d in ORDER {
                self.react(add(p, d));
            }
        }
    }

    /// Un bloc dont un voisin (ou lui-meme) vient de changer : ce qui tient par un support tombe tout de
    /// suite ; les fluides et le sable planifient leur prochain tick.
    pub(crate) fn react(&mut self, p: [i32; 3]) {
        let Some((b, m)) = self.world.get(p).filter(|_| self.world.vit(p)) else { return };
        // L'eau gardee dans un bloc coule comme une source (voir `shared::mizu`).
        if self.world.wet(p) {
            self.world.schedule(p, WATER, 5, 0);
        }
        match b {
            SAND | AKASUNA | GRAVEL | ANVIL => self.world.schedule(p, b, 2, 0),
            // La poudre de shikkui durcit des que l'eau la touche, dessus ou sur un cote (ConcretePowderBlock.updateShape) ;
            // sinon elle tombe comme le sable.
            _ if shared::dyes::powder_color(b).is_some() => {
                if self.powder_wet(p) {
                    self.world.set(p, shared::dyes::concrete(shared::dyes::powder_color(b).unwrap_or(0)), 0);
                } else {
                    self.world.schedule(p, b, 2, 0);
                }
            }
            WATER => {
                // Le kombu sans appui se detache (et l'eau reste) ; l'eau repasse dans 5 ticks.
                if blocks::is_kelp(b, m) && !self.kelp_ok(p) {
                    self.cut_kelp(p, true);
                }
                // L'amamo sans appui disparait sans rien laisser.
                if blocks::is_amamo(b, m) && !self.amamo_ok(p, m) {
                    self.cut_amamo(p, false);
                }
                // Le corail dans l'eau, sans appui, aussi.
                if shared::sango::is_wet(b, m) {
                    self.sango_react(p, b, m);
                }
                // Une source d'eau bouillonne, ou cesse, selon son pied (voir `awa`).
                self.awa_react(p, m);
                self.world.schedule(p, b, 5, 0);
            }
            // Un feu sans appui s'eteint ; sinon il repasse dans 30 a 39 ticks.
            FIRE => {
                if self.fire_holds(p) {
                    let delay = 30 + self.rng.range(0, 10) as u64;
                    self.world.schedule(p, b, delay, 0);
                } else {
                    self.world.set(p, AIR, 0);
                }
            }
            LAVA => {
                // Comme Minecraft, la lave fige des que l'eau la touche (dessus ou sur un cote) ; sur la terre des
                // ames, l'aogori qui la touche en fait du basalte.
                if !self.lava_sets(p, m) {
                    self.world.schedule(p, b, if shared::terre::chaud(self.dim) { 10 } else { 30 }, 0);
                }
            }
            // Voile de torii : il lui faut son cadre.
            ABYSS_PORTAL if m & 2 != 0 => {
                if !self.veil_holds(p, m) {
                    self.world.set(p, AIR, 0);
                }
            }
            // Voile d'un portail entre pays : de meme.
            _ if shared::portail::mene(b).is_some() => {
                if !self.voile_tient(p, b, m) {
                    self.world.set(p, AIR, 0);
                }
            }
            // Tete de poussoir sans son corps, ou corps deploye sans sa tete.
            PISTON_HEAD => {
                let body = add(p, shared::signal::neg(shared::signal::facing6(m)));
                let ok = self.world.get(body).is_none_or(|(bb, bm)| matches!(bb, PISTON | STICKY_PISTON) && bm & 8 != 0 && bm & 7 == m & 7);
                if !ok {
                    self.world.set(p, AIR, 0);
                }
            }
            PISTON | STICKY_PISTON if m & 8 != 0 => {
                let head = add(p, shared::signal::facing6(m));
                if self.world.get(head).is_some_and(|(hb, _)| hb != PISTON_HEAD) {
                    self.world.set(p, b, m & !8);
                }
            }
            // Le corail : son appui, l'eau qui le garde en vie (voir `sango`).
            _ if shared::sango::is(b) => self.sango_react(p, b, m),
            // Le kaimen boit l'eau qui le touche ; gorge d'eau, il seche a Yomi.
            shared::kaimen::KAIMEN | shared::kaimen::NURE => self.kaimen_react(p, b),
            // La concretion : son appui (elle tombe ou casse), son epaisseur (voir `shonyu`).
            STALACTITE | shared::kanketsu::TOGE => self.shonyu_react(p, m),
            // La funki-ishi : son eau, sa chaleur (voir `kanketsu`).
            shared::kanketsu::FUNKI => self.funki_wake(p),
            // L'ashiba reprend sa distance au tick suivant (voir `ashiba`).
            shared::ashiba::ASHIBA => self.world.schedule(p, shared::ashiba::ASHIBA, 1, 0),
            // La neige sans appui disparait, sans rien laisser.
            SNOW_LAYER => {
                if !self.snow_fits(p) {
                    self.world.set(p, AIR, 0);
                }
            }
            // Cactus, satokibi, champignons et cultures : leurs propres conditions (voir `croissance`).
            // La pousse d'utsubokazura : son haut part sans son bas, son bas casse (et rend sa cosse) sans son haut ou
            // sans terre labouree.
            UTSUBO_NAE => {
                if !self.utsubo_holds(p, m) {
                    if m & blocks::DOOR_UPPER != 0 {
                        self.world.set(p, AIR, 0);
                    } else {
                        self.break_block(p, true);
                    }
                }
            }
            _ if shared::apport::culture_de(b) => self.champ_reagit(p, b, m),
            shared::apport::SAGUARO => {
                if !self.saguaro_tient(p) {
                    self.break_block(p, true);
                }
            }
            shared::apport::KUZU => self.kuzu_reagit(p, m),
            CACTUS | SATOKIBI | SHIITAKE | BENITENGU | WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM | KOKEMOMO | KAGARI_NAE => {
                if self.plant_holds(p, b) == Some(false) {
                    self.break_block(p, true);
                } else if let Some(d) = blocks::stem_dir(m).filter(|_| blocks::is_stem(b)) {
                    // Son fruit parti, la tige accrochee se redresse, mure (AttachedStemBlock.updateShape).
                    if self.world.get(add(p, DIRS4[d])).is_some_and(|x| x.0 != blocks::stem_fruit(b)) {
                        self.world.set(p, b, crop_meta(CROP_RIPE));
                    }
                }
            }
            // Un meuble de deux blocs : ses moities se tiennent, et il pose sur quelque chose.
            _ if shared::usa::meubles::double(b) => {
                let haut = m & blocks::DOOR_UPPER != 0;
                let autre = self.world.get(add(p, [0, if haut { -1 } else { 1 }, 0])).is_none_or(|(u, um)| u == b && (um & blocks::DOOR_UPPER != 0) != haut);
                if !autre {
                    if haut { self.world.set(p, AIR, 0); } else { self.break_block(p, true); }
                }
            }
            // Une grande fleur : la moitie haute suit la basse ; la basse casse (et se ramasse) sans sa moitie haute ou
            // sans sol pour la porter (DoublePlantBlock.updateShape).
            _ if shared::kusa::double(b) => {
                if m & blocks::DOOR_UPPER != 0 {
                    if self.world.get(add(p, [0, -1, 0])).is_some_and(|(u, um)| u != b || um & blocks::DOOR_UPPER != 0) {
                        self.world.set(p, AIR, 0);
                    }
                } else {
                    let top = self.world.get(add(p, [0, 1, 0])).is_none_or(|(u, um)| u == b && um & blocks::DOOR_UPPER != 0);
                    let base = self.world.get(add(p, [0, -1, 0])).is_none_or(|(u, _)| items::support_ok(b, u) && u != b);
                    if !top || !base {
                        self.break_block(p, true);
                    }
                }
            }
            // L'akita-buki : sans son sol (ou sa tige), il casse ; une tige sans akita-buki au-dessus aussi ; une
            // feuille couverte d'un autre akita-buki devient tige ; le ki redresse une feuille qui penche
            // (BigDripleafBlock.updateShape et neighborChanged, BigDripleafStemBlock.canSurvive).
            AKITABUKI | AKITABUKI_E => {
                let above = self.world.get(add(p, [0, 1, 0])).map_or(AIR, |x| x.0);
                let below = self.world.get(add(p, [0, -1, 0])).map(|x| x.0);
                let holds = |u: B| if b == AKITABUKI { shared::fuki::head_holds(u) } else { shared::fuki::stem_holds(u, above) };
                if below.is_some_and(|u| !holds(u)) {
                    self.break_block(p, true);
                } else if b == AKITABUKI && shared::fuki::is_big(above) {
                    self.world.set(p, AKITABUKI_E, shared::fuki::dir(m));
                } else if b == AKITABUKI && shared::fuki::tilt(m) != shared::fuki::NONE && self.joue(p) {
                    self.world.set(p, b, shared::fuki::with_tilt(m, shared::fuki::NONE));
                }
            }
            // Une porte : la moitie haute suit la basse ; la basse casse (et se ramasse) sans sa moitie haute ou
            // sans un dessus plein pour la porter (DoorBlock.updateShape).
            _ if blocks::shape(b) == blocks::Shape::Door => {
                if m & blocks::DOOR_UPPER != 0 {
                    if self.world.get(add(p, [0, -1, 0])).is_some_and(|(u, um)| u != b || um & blocks::DOOR_UPPER != 0) {
                        self.world.set(p, AIR, 0);
                    }
                } else {
                    let top = self.world.get(add(p, [0, 1, 0])).is_none_or(|(u, um)| u == b && um & blocks::DOOR_UPPER != 0);
                    let base = self.world.get(add(p, [0, -1, 0])).is_none_or(|(u, um)| blocks::sturdy_up(u, um));
                    if !top || !base {
                        self.break_block(p, true);
                    }
                }
            }
            // Un futon (ou une natte goza) : une moitie restee sans l'autre se defait (AbstractBedBlock.updateShape) ;
            // le chevet rend alors le futon, le pied rien.
            _ if blocks::is_bed(b) && m & blocks::BED_PAIR != 0 => {
                let other = self.world.get(add(p, blocks::bed_other(m)));
                if other.is_some_and(|(ob, om)| ob != b || (om ^ m) & (blocks::BED_HEAD | blocks::BED_PAIR | 3) != blocks::BED_HEAD) {
                    self.break_block(p, true);
                }
            }
            // La liane perd les faces qui ne tiennent plus, et disparait sans elles (VineBlock.updateShape) ; pres
            // d'un chunk qui n'est pas charge, on ne sait pas : elle reste.
            TSUTA => {
                if (0..6).all(|k| self.world.get(add(p, shared::signal::DIRS6[k])).is_some()) {
                    let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                    let n = shared::tsuta::pruned(&get, p, m);
                    if n != m & shared::tsuta::ALL {
                        self.world.set(p, if n == 0 { AIR } else { TSUTA }, n);
                    }
                }
            }
            // Un bloc de champignon geant montre sa chair face a un bloc pareil (HugeMushroomBlock.updateShape).
            _ if shared::kinoko::is_block(b) => {
                let n = shared::kinoko::joined(|q| self.world.get(q).map_or(AIR, |x| x.0), p, b, m);
                if n != m {
                    self.world.set(p, b, n);
                }
            }
            // Le lichen perd les faces qui ne tiennent plus, et disparait sans elles (MultifaceBlock.updateShape).
            HOTARU | URUSHI_KAI | shared::goke::SUJI => {
                if (0..6).all(|k| self.world.get(add(p, shared::signal::DIRS6[k])).is_some()) {
                    let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                    let n = shared::hotaru::pruned(&get, p, m);
                    if n != m & shared::hotaru::ALL {
                        self.world.set(p, if n == 0 { AIR } else { b }, n);
                    }
                }
            }
            // La liane hozuki : sans appui au-dessus, elle casse ; son bout devient liane quand elle pousse dessous,
            // et la liane redevient bout, d'un age au hasard, quand plus rien ne pend sous elle (GrowingPlantBlock).
            HOZUKI | HOZUKI_PLANT => {
                if self.world.get(add(p, [0, 1, 0])).is_some_and(|(u, um)| !items::support_ok_at(b, u, um)) {
                    self.break_block(p, true);
                } else if let Some((d, _)) = self.world.get(add(p, [0, -1, 0])) {
                    let lit = m & blocks::HOZUKI_LIT;
                    if b == HOZUKI && blocks::is_hozuki(d) {
                        self.world.set(p, HOZUKI_PLANT, lit);
                    } else if b == HOZUKI_PLANT && !blocks::is_hozuki(d) {
                        let age = self.rng.range(0, blocks::HOZUKI_AGE_MAX as i32) as u8;
                        self.world.set(p, HOZUKI, lit | age);
                    }
                }
            }
            // Le tansu se joint a l'autre moitie ou redevient seul (ChestBlock.updateShape).
            _ if blocks::is_chest(b) => {
                let n = {
                    let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                    shared::kura::update(b, m, p, &get)
                };
                if n != m {
                    self.world.set(p, b, n);
                }
            }
            // Le muret suit le bloc du dessus : cotes hauts sous un dessous plein, poteau force (WallBlock.updateShape).
            _ if shared::ishi::is_wall(b) => {
                if let Some((a, am)) = self.world.get(add(p, [0, 1, 0])) {
                    let n = shared::ishi::wall_meta(a, am);
                    if n != m {
                        self.world.set(p, b, n);
                    }
                }
            }
            // Le tapis de haigoke perd les pans dont le mur s'en va ; celui du bas tombe sans rien dessous, celui du haut
            // sans tapis du bas ou sans pan (MossyCarpetBlock.updateShape).
            HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE if (0..4).all(|k| self.world.get(add(p, shared::signal::DIRS4[k])).is_some()) => {
                let below = self.world.get(add(p, [0, -1, 0])).map_or(AIR, |x| x.0);
                if !items::support_ok(b, below) {
                    self.break_block(p, true);
                    return;
                }
                let get = |q: [i32; 3]| self.world.get(q).unwrap_or((AIR, 0));
                let n = shared::haigoke::updated(&get, p, b, m, false);
                if b == HAIGOKE_SHIKI_UE && n == 0 {
                    self.world.set(p, AIR, 0);
                } else if n != m {
                    self.world.set(p, b, n);
                }
            }
            // La pendante tombe sans plafond ; son bout se pose ou s'efface selon ce qui pend dessous.
            // Le coeur de kodama : deracine sans ses deux buches de yanagi, endormi ou eveille sinon
            // (CreakingHeartBlock.updateShape).
            KODAMA => self.kodama_state(p, m),
            // La glycine celeste se relie a ses voisines ; si elle ne tient plus, elle se brise au tick suivant
            // (ChorusPlantBlock.updateShape, ChorusFlowerBlock.updateShape).
            WISTERIA | shared::glycine::BUD => self.glycine_update(p, b, m),
            HAIGOKE_TARE => {
                if self.world.get(add(p, [0, 1, 0])).is_some_and(|(u, _)| !shared::haigoke::hangs_under(u)) {
                    self.break_block(p, true);
                } else if let Some((d, _)) = self.world.get(add(p, [0, -1, 0])) {
                    let tip = (d != HAIGOKE_TARE) as u8;
                    if tip != m & 1 {
                        self.world.set(p, b, tip);
                    }
                }
            }
            // Le bonsho tient a son appui ; entre deux murs, a celui qui reste (voir `shared::bonsho::update`).
            _ if shared::bonsho::est(b) => {
                let sturdy = |d: [i32; 3]| self.world.get(add(p, d)).is_some_and(|(u, _)| blocks::opaque(u));
                match shared::bonsho::update(m, sturdy) {
                    None => self.break_block(p, true),
                    Some(n) if n != m => {
                        self.world.set(p, b, n);
                    }
                    _ => {}
                }
            }
            // Les lianes de Yomi : leur appui, leur bout et leur corps (voir `yomi`).
            _ if shared::yomi::is_vine(b) => self.yomi_vine_react(p, b),
            _ if items::needs_support(b) => {
                // Le support est dessous, ou sur le cote pour ce qui s'accroche aux murs.
                let support = self.world.get(add(p, items::support_dir(b, m)));
                if support.is_some_and(|(u, um)| !items::support_ok_at(b, u, um)) {
                    self.break_block(p, true);
                }
            }
            _ => {}
        }
    }

    /// Le tick planifie d'un bloc.
    fn scheduled_tick(&mut self, p: [i32; 3], b: B, m: u8) {
        match b {
            // Sans appui, le bloc part en chute libre (voir `chute`).
            _ if crate::chute::falls(b) => {
                if self.world.get(add(p, [0, -1, 0])).is_some_and(|(u, _)| crate::chute::free(u)) {
                    self.start_fall(p, b, m);
                }
            }
            WATER | LAVA => self.fluid(p, b, m),
            // Le compost du septieme cran est mur (ComposterBlock.tick).
            COMPOSTER if m == 7 => {
                self.world.set(p, COMPOSTER, 8);
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_COMPOST_PRET);
            }
            STALACTITE | shared::kanketsu::TOGE => self.shonyu_unsupported(p, m),
            shared::ashiba::ASHIBA => self.ashiba_tick(p, m),
            FIRE => self.fire_tick(p, m),
            ICE if m > 0 => self.frosted_tick(p, m),
            KAMA => self.kama_drip(p),
            shared::flowers::GEKKA | shared::flowers::GEKKA_TOJI => self.tick_blossom(p, b, false),
            AKITABUKI => self.tilt_leaf(p, m),
            KODAMA => self.kodama_state(p, m),
            WISTERIA | shared::glycine::BUD => {
                if !self.glycine_holds(p, b) {
                    self.break_block(p, true);
                }
            }
            blocks::GAMA_TAMAGO => self.hatch_frogspawn(p),
            blocks::BAKU_TAMAGO => self.crack_baku_egg(p),
            shared::momen::HOSHI_MOMEN => self.swell_roll(p),
            _ if shared::meirei::is(b) => self.meirei_tick(p, b, m),
            _ if shared::sango::is(b) => self.sango_tick(p, b, m),
            _ => {}
        }
    }

    /// Pour les essais : fait passer `ticks` ticks de reactions du monde.
    #[cfg(test)]
    pub(crate) fn run_updates(&mut self, ticks: u64) {
        for _ in 0..ticks {
            self.tick += 1;
            self.tick_updates();
            self.tick_falling();
        }
    }

    /// Metadonnee d'un fluide : 0 = source, 1..=7 = distance a la source, 8 = chute. Un tick de fluide, comme
    /// FlowingFluid de Minecraft :
    /// 1. la lave touchee par l'eau (dessus ou sur un cote) fige : obsidienne pour une source, pierre taillee
    ///    sinon ;
    /// 2. un fluide qui coule recalcule son niveau d'apres ses voisins (deux sources d'eau voisines au-dessus
    ///    d'un sol plein en font une nouvelle ; un fluide au-dessus le fait tomber) ;
    /// 3. il coule d'abord vers le bas (la lave qui tombe dans l'eau en fait de la pierre lisse) ; sinon, une
    ///    source, ou un fluide qui n'est pas au-dessus d'un trou, coule sur les cotes : seulement vers le trou
    ///    le plus proche (cherche a 4 blocs, 2 pour la lave hors de l'Abime), ou partout sur un sol plat.
    fn fluid(&mut self, p: [i32; 3], b: B, m: u8) {
        let abyss = shared::terre::chaud(self.dim);
        let max = if b == WATER || abyss { 7 } else { 3 };
        // Un bloc gorge d'eau compte pour une source d'eau, sauf du cote ou sa forme ferme la face.
        let get = |w: &World, q: [i32; 3]| w.liquid(q).unwrap_or((BEDROCK, 0));
        let from = |w: &World, p: [i32; 3], d: [i32; 3]| {
            let q = add(p, d);
            if w.wet(q) && w.get(q).is_some_and(|(nb, nm)| shared::mizu::closed(nb, nm, [-d[0], -d[1], -d[2]])) {
                w.get(q).unwrap_or((BEDROCK, 0))
            } else {
                get(w, q)
            }
        };

        if b == LAVA && self.lava_sets(p, m) {
            return;
        }

        // L'eau qui porte du kombu est une source.
        let mut d = if blocks::fluid_source(b, m) { 0 } else { m };
        if !blocks::fluid_source(b, m) {
            let ici = self.world.autour(p);
            let sides: Vec<u8> = ici.iter().flat_map(|a| DIRS4.iter().map(|q| from(&self.world, *a, *q))).filter(|(nb, _)| *nb == b).map(|(_, nm)| if nm >= 8 { 0 } else { nm }).collect();
            // Deux sources, vues d'une meme grille : la meme, lue deux fois, n'en fait pas deux.
            let sources = ici.iter().map(|a| DIRS4.iter().filter(|q| matches!(from(&self.world, *a, **q), (nb, nm) if nb == b && nm == 0)).count()).max().unwrap_or(0);
            let (under, under_m) = get(&self.world, add(p, [0, -1, 0]));
            // Les regles sources_d_eau (vraie) et sources_de_lave (fausse).
            let converts = if b == WATER { self.game.on(shared::gamerules::WATER_SOURCE_CONVERSION) } else { self.game.on(shared::gamerules::LAVA_SOURCE_CONVERSION) };
            let new = if converts && sources >= 2 && (blocks::solid(under, under_m) || (under == b && under_m == 0)) {
                0
            } else if ici.iter().any(|a| from(&self.world, *a, [0, 1, 0]).0 == b) {
                8
            } else {
                match sides.iter().min() {
                    Some(&best) if best < max => best + 1,
                    _ => {
                        self.world.set(p, AIR, 0);
                        return;
                    }
                }
            };
            if new != m {
                // La lave qui monte se fait attendre : trois fois sur quatre, quatre fois plus longtemps.
                if b == LAVA && new < m && m < 8 && new != 8 && self.rng.range(0, 4) != 0 {
                    let delay = if abyss { 10 } else { 30 };
                    self.world.schedule(p, LAVA, delay * 4, 0);
                }
                self.world.set(p, b, new);
                d = new;
            }
        }

        self.fluid_out(p, b, d, max);
    }

    /// Le fluide `b` de niveau `d` en `p` coule : vers le bas d'abord, sinon sur les cotes (voir `fluid`). L'eau
    /// gardee dans un bloc (voir `shared::mizu`) coule ainsi comme une source, sauf par les faces que sa forme ferme.
    pub(crate) fn fluid_out(&mut self, p: [i32; 3], b: B, d: u8, max: u8) {
        let get = |w: &World, q: [i32; 3]| w.liquid(q).unwrap_or((BEDROCK, 0));
        let below = add(p, [0, -1, 0]);
        if self.shut(p, [0, -1, 0]) {
            self.spread_sides(p, b, d, max);
            return;
        }
        let (under, under_m) = get(&self.world, below);
        if holds_fluid(under) && !(under == b && blocks::fluid_source(under, under_m)) {
            if b == LAVA && under == WATER {
                // La lave qui tombe sur de l'eau libre la fige ; sur l'eau gardee dans un bloc, elle grésille seulement.
                if !self.world.wet(below) {
                    self.world.set(below, STONE, 0);
                }
                self.sound(below, shared::proto::sound::BLOC, shared::proto::sound::BLOC_LAVE_ETEINTE);
                return;
            }
            if !(under == b && under_m == 8) && !(b == WATER && under == LAVA) {
                self.flow_into(below, b, 8);
            }
            let sources = DIRS4.iter().filter(|q| get(&self.world, add(p, **q)) == (b, 0)).count();
            if sources >= 3 {
                self.spread_sides(p, b, d, max);
            }
            return;
        }
        if d == 0 || !self.fluid_hole(below, b) {
            self.spread_sides(p, b, d, max);
        }
    }

    /// La lave en `p` touche l'eau (dessus ou un cote) : obsidienne pour une source, pierre taillee sinon ; posee sur
    /// la terre des ames, elle touche l'aogori : basalte (LiquidBlock.shouldSpreadLiquid, dans son ordre : dessus,
    /// nord, sud, ouest, est). Vrai si elle a fige.
    pub(crate) fn lava_sets(&mut self, p: [i32; 3], m: u8) -> bool {
        let soul = self.world.get(add(p, [0, -1, 0])).is_some_and(|(u, _)| u == shared::yomi::TAMA_TSUCHI);
        for d in [[0, 1, 0], [0, 0, -1], [0, 0, 1], [-1, 0, 0], [1, 0, 0]] {
            let q = add(p, d);
            if self.world.water(q) {
                self.world.set(p, if m == 0 { OBSIDIAN } else { COBBLE }, 0);
                self.sound(p, shared::proto::sound::BLOC, shared::proto::sound::BLOC_LAVE_ETEINTE);
                return true;
            }
            if soul && self.world.get(q).is_some_and(|(b, _)| b == shared::kori::AOGORI) {
                self.world.set(p, blocks::BASALT, 0);
                return true;
            }
        }
        false
    }

    /// Un trou pour le fluide `b` : une case ou il peut couler, ou deja de ce fluide (l'eau gardee dans un bloc
    /// compte).
    fn fluid_hole(&self, q: [i32; 3], b: B) -> bool {
        self.world.liquid(q).is_some_and(|(nb, _)| nb == b || holds_fluid(nb))
    }

    /// L'eau gardee dans le bloc en `p` ne passe pas par sa face `d`, que sa forme ferme (canPassThroughWall).
    fn shut(&self, p: [i32; 3], d: [i32; 3]) -> bool {
        self.world.wet(p) && self.world.get(p).is_some_and(|(b, m)| shared::mizu::closed(b, m, d))
    }

    /// Une case ou le fluide `b` peut passer : ou il peut couler, sauf une source du meme.
    fn fluid_passes(&self, q: [i32; 3], b: B) -> bool {
        self.world.get(q).is_some_and(|(nb, nm)| holds_fluid(nb) && !(nb == b && blocks::fluid_source(nb, nm)))
    }

    /// Distance au trou le plus proche en partant de `q` (1000 s'il n'y en a pas a portee).
    fn slope(&self, q: [i32; 3], pass: u32, from: [i32; 3], b: B, limit: u32) -> u32 {
        let mut lowest = 1000;
        for d in DIRS4 {
            if d == from {
                continue;
            }
            let t = add(q, d);
            if !self.fluid_passes(t, b) {
                continue;
            }
            if self.fluid_hole(add(t, [0, -1, 0]), b) {
                return pass;
            }
            if pass < limit {
                lowest = lowest.min(self.slope(t, pass + 1, [-d[0], 0, -d[2]], b, limit));
            }
        }
        lowest
    }

    /// Coule sur les cotes, vers le trou le plus proche (toutes les directions a egalite sur un sol plat).
    fn spread_sides(&mut self, p: [i32; 3], b: B, d: u8, max: u8) {
        let next = if d >= 8 { 1 } else { d + 1 };
        if next > max {
            return;
        }
        let limit = if b == WATER || shared::terre::chaud(self.dim) { 4 } else { 2 };
        let mut best = u32::MAX;
        let mut dirs = Vec::new();
        for q in DIRS4 {
            let t = add(p, q);
            if !self.fluid_passes(t, b) || self.shut(p, q) {
                continue;
            }
            let dist = if self.fluid_hole(add(t, [0, -1, 0]), b) { 0 } else { self.slope(t, 1, [-q[0], 0, -q[2]], b, limit) };
            if dist < best {
                best = dist;
                dirs.clear();
            }
            if dist == best {
                dirs.push(t);
            }
        }
        for t in dirs {
            let Some((tb, tm)) = self.world.get(t) else { continue };
            // Une case du meme fluide se regle d'elle-meme ; la lave ne coule pas dans l'eau sur le cote ; l'eau
            // ne remplace qu'une lave assez haute (elle la fige alors).
            if tb == b || (b == LAVA && tb == WATER) {
                continue;
            }
            if b == WATER && tb == LAVA {
                let height = if tm == 0 || tm >= 8 { 8 } else if shared::terre::chaud(self.dim) { 8 - tm } else { 8 - 2 * tm };
                if height < 4 {
                    continue;
                }
            }
            self.flow_into(t, b, next);
        }
    }

    /// Le fluide `b` prend la case `q` : l'eau emporte ce qui s'y trouve en laissant tomber ses objets, la lave
    /// le brule.
    fn flow_into(&mut self, q: [i32; 3], b: B, m: u8) {
        if let Some((old, _)) = self.world.get(q) {
            if old != AIR && old != WATER && old != LAVA && blocks::washed_away(old) {
                if b == WATER && old == blocks::FIRE {
                    self.sound(q, shared::proto::sound::BLOC, shared::proto::sound::BLOC_FEU_ETEINT);
                }
                if b == WATER {
                    self.break_block(q, true);
                } else {
                    self.world.set(q, AIR, 0);
                }
            }
        }
        self.world.set(q, b, m);
    }

    /// Quelques blocs tires au hasard dans chaque chunk proche d'un joueur.
    pub(crate) fn random_ticks(&mut self) {
        let mut keys: rustc_hash::FxHashSet<(i32, i32)> = Default::default();
        // Beaucoup de joueurs : un quart des colonnes par tick, quatre fois plus chacune. La vie va au meme rythme, et on ne
        // visite plus tout a chaque tick.
        let part = if self.clients.values().filter(|c| c.ready && c.dim == self.dim).count() > 16 { 4 } else { 1 };
        let phase = (self.tick % part as u64) as i32;
        let mon_tour = |(cx, cz): (i32, i32)| (cx + 2 * cz).rem_euclid(part) == phase;
        // G21 : autour de chaque joueur, sa distance de simulation (sans depasser ce qu'il voit charge).
        for c in self.clients.values().filter(|c| c.ready && c.dim == self.dim) {
            let (cx, cz) = c.chunk();
            let r = c.sim.min(c.view.max(5));
            for dz in -r..=r {
                for dx in -r..=r {
                    if mon_tour((cx + dx, cz + dz)) {
                        keys.insert((cx + dx, cz + dz));
                    }
                }
            }
        }
        // G12 : les chunks gardes charges vivent aussi (`/garder_charge`).
        let dim = self.dim;
        keys.extend(self.ordres.forced.iter().filter(|f| f.0 == dim).map(|f| (f.1, f.2)).filter(|k| mon_tour(*k)));
        let loaded: Vec<(i32, i32)> = keys.iter().copied().filter(|k| self.world.chunks.contains_key(k)).collect();
        for _ in 0..part {
            self.tick_sky(&loaded);
        }
        for key in &loaded {
            self.colonne_vit(*key);
        }
        self.rattraper_les_absences();
        // G24 : chaque chunk qui vit compte le temps qu'on y passe (ServerChunkCache.tickChunks, InhabitedTime).
        for key in &loaded {
            let t = self.world.inhabited.entry(*key).or_insert(0);
            *t = (*t + part as u32).min(crate::world::INHABITED_MAX);
        }
        let speed = self.game.get(shared::gamerules::RANDOM_TICK_SPEED) * part;
        let mut touches = Vec::new();
        for key in keys {
            let Some(sc) = self.world.chunks.get(&key) else { continue };
            // n° 120 et 123, comme Minecraft (LevelChunkSection.isRandomlyTicking) : les tranches sans aucun bloc qui
            // reagisse au hasard (`ticks_randomly`, ou de l'eau qui porte du kombu) sont sautees ; leur palette suffit.
            let lively = |s: usize| sc.c.b.may_hold(s, ticks_randomly) || (sc.c.b.may_hold(s, |b| b == WATER) && sc.c.m.may_hold(s, |m| (blocks::KELP..=blocks::KELP + 25).contains(&m)));
            // Les cubes de la colonne qui vivent (lot C3 : une colonne de monde cubique n'a que ceux qu'on a charges).
            let vivants = sc.c.cubes().filter(|&cy| lively((cy - sc.c.bas) as usize));
            let borne = !self.world.cubique;
            // Comme Minecraft : trois blocs tires au hasard par cube de 16 x 16 x 16 et par tick (24 cubes).
            // La regle vitesse_des_ticks_au_hasard (3) : tant de blocs au hasard par section et par tick.
            for cy in vivants {
                for _ in 0..speed {
                    let p = [key.0 * 16 + self.rng.range(0, 16), cy * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16)];
                    // Lu dans la colonne qu'on tient deja : la plupart des blocs tires ne reagissent pas.
                    let reagit = sc.c.at((p[0] & 15) as usize, p[1], (p[2] & 15) as usize).is_some_and(|(b, _)| ticks_randomly(b) || b == WATER);
                    if reagit && (!borne && self.world.vit(p) || borne && (1..H as i32 - 1).contains(&p[1])) {
                        touches.push(p);
                    }
                }
            }
            for p in touches.drain(..) {
                self.random_tick(p);
            }
        }
    }

    /// Chance de gagner un stade a chaque tick aleatoire. La terre sous le plant compte le plus
    /// (4 points irriguee, 2 seche), les huit voisines un peu (0,75 ou 0,25) ; la meme culture en
    /// diagonale, ou sur les deux axes a la fois, divise le tout par deux : planter en rangs alternes.
    pub(crate) fn growth_chance(&self, p: [i32; 3], crop: B) -> f64 {
        let soil = add(p, [0, -1, 0]);
        let mut points = 1.0f64;
        for dz in -1..=1 {
            for dx in -1..=1 {
                let q = add(soil, [dx, 0, dz]);
                if let Some((FARMLAND, fm)) = self.world.get(q) {
                    let wet = fm > 0;
                    points += match (dx == 0 && dz == 0, wet) {
                        (true, true) => 3.0,
                        (true, false) => 1.0,
                        (false, true) => 0.75,
                        (false, false) => 0.25,
                    };
                }
            }
        }
        let same = |dx: i32, dz: i32| self.world.get(add(p, [dx, 0, dz])).is_some_and(|x| x.0 == crop);
        let diagonal = same(1, 1) || same(1, -1) || same(-1, 1) || same(-1, -1);
        if diagonal || ((same(1, 0) || same(-1, 0)) && (same(0, 1) || same(0, -1))) {
            points /= 2.0;
        }
        self.vitesse(p, crop) * self.eau_des_vallees(p) / ((25.0 / points).floor() + 1.0)
    }

    pub(crate) fn random_tick(&mut self, p: [i32; 3]) {
        // n° 120 : un bloc qui ne reagit pas s'en va tout de suite, sans passer devant chaque cas.
        if self.world.get(p).is_some_and(|(b, _)| ticks_randomly(b) || b == WATER) {
            self.random_tick_cases(p);
        }
    }

    /// Le tick au hasard, cas par cas.
    fn random_tick_cases(&mut self, p: [i32; 3]) {
        let Some((b, m)) = self.world.get(p) else { return };
        // Tout bloc traite ici est dans `ticks_randomly` (l'eau, pour le kombu, a part) : sinon sa tranche peut etre
        // sautee (test `ticks_randomly_names_every_block_that_reacts`).
        if b == LAVA {
            return self.lava_ignites(p);
        }
        if b == shared::apport::EMPREINTE {
            return self.efface_empreinte(p);
        }
        // La glace bleue de glacier fond au chaud (voir `suisse_glace`).
        if b == shared::apport::GLACE_GLACIER {
            return self.fond_glace_glacier(p);
        }
        // Un gaki sort parfois du voile d'un torii (voir `mobs::gaki`).
        if b == ABYSS_PORTAL && m & 2 != 0 {
            return self.portal_tick(p);
        }
        // Les oeufs d'umigame se fendent et eclosent.
        if b == blocks::UMIGAME_TAMAGO {
            return self.tick_turtle_egg(p, m);
        }
        // Le frai de gama se planifie son eclosion.
        if b == blocks::GAMA_TAMAGO {
            return self.tick_frogspawn(p);
        }
        // L'oeuf de baku se planifie son prochain degre.
        if b == blocks::BAKU_TAMAGO {
            return self.tick_baku_egg(p);
        }
        // Le hoshi-momen aussi, s'il est gorge d'eau ou pas encore sec.
        if b == shared::momen::HOSHI_MOMEN {
            return self.tick_roll(p, m);
        }
        // Le bouton de glycine celeste monte, se ramifie ou fane.
        if b == shared::glycine::BUD {
            return self.glycine_grow(p, m);
        }
        // Les mousses de Yomi redeviennent roche sous un bloc qui cache la lumiere ; le bout des lianes de Yomi pousse.
        if shared::yomi::is_nylium(b) {
            return self.tick_nylium(p);
        }
        if matches!(b, shared::yomi::SHIDARE | shared::yomi::NEJIRE) {
            return self.tick_yomi_vine(p, b, m);
        }
        // Le kombu pousse dans l'eau.
        if blocks::is_kelp(b, m) {
            return self.tick_kelp(p, m);
        }
        // La neige et la glace fondent a la lumiere ; une stalactite fait goutter ce qui est sur son appui.
        if matches!(b, SNOW_LAYER | ICE) {
            return self.tick_melt(p, b, m);
        }
        if b == STALACTITE {
            return self.tick_stalactite(p, m);
        }
        // L'iō-toge pousse sous l'iō-ishi ; la funki-ishi s'eveille (voir `kanketsu`).
        if b == shared::kanketsu::TOGE {
            return self.toge_grow(p, m);
        }
        if b == shared::kanketsu::FUNKI {
            return self.funki_wake(p);
        }
        // La roche-mere de suishō fait pousser ses pousses (voir `suisho`).
        if b == shared::suisho::BUDDING {
            return self.suisho_tick(p);
        }
        // L'akagane non cire verdit peu a peu (voir shared::copper).
        if let Some(next) = shared::copper::next(b) {
            return self.tick_copper(p, b, m, next);
        }
        // Le coeur de kodama, s'il a manque l'heure (son tick planifie ne survit pas a un rechargement).
        if b == blocks::KODAMA {
            return self.kodama_state(p, m);
        }
        // La pousse pendue grandit d'un age a chaque tic jusqu'a etre mure en quatre saisons (MangrovePropaguleBlock.randomTick).
        if b == blocks::HIRUGI_TSURI {
            let n = self.crans(vrai::HIRUGI, 8) as u8;
            if m < shared::hirugi::RIPE && n > 0 {
                self.world.set(p, b, (m + n).min(shared::hirugi::RIPE));
            }
            return;
        }
        // La blende qui luit s'eteint d'elle-meme.
        if b == blocks::VOLT_ORE_LIT {
            self.world.set(p, blocks::VOLT_ORE, m);
            return;
        }
        // Le reishi grandit d'un age par mois, sans lumiere ni eau.
        if b == blocks::REISHI {
            let n = self.crans(vrai::REISHI, 3) as u8;
            if m < 3 && n > 0 {
                self.world.set(p, b, (m + n).min(3));
            }
            return;
        }
        // Le feuillage venu d'un arbre tombe loin de tout tronc ; la pousse grandit a la lumiere, en ses annees.
        if shared::woods::is_leaves(b) {
            self.fruit_noue(p, b);
            return self.tick_leaves(p, m);
        }
        let above = add(p, [0, 1, 0]);
        if shared::woods::is_sapling(b) {
            if self.bright_now(above, 9) {
                self.pousse_d_arbre(p, b, m);
            }
            return;
        }
        if matches!(b, shared::flowers::GEKKA | shared::flowers::GEKKA_TOJI) {
            return self.tick_blossom(p, b, true);
        }
        if shared::apport::culture_de(b) {
            return self.tick_champ(p, b, m);
        }
        if matches!(b, shared::apport::ANDAIN | shared::apport::FOIN_SEC) {
            return self.foin_tick(p, b, m);
        }
        if b >= shared::apport::BLOCS {
            return self.tick_plante(p, b, m);
        }
        // Les plantes qui ne passent pas par `growth_chance` suivent aussi leur contree.
        if matches!(b, TEA | KOKEMOMO | BAMBOO | TAKENOKO | SATOKIBI) {
            let v = self.vitesse(p, b);
            if v <= 0.0 {
                return;
            }
            return self.au_rythme(v, |s| s.tire_une_plante(p, b, m));
        }
        self.tire_une_plante(p, b, m)
    }

    /// La suite du tirage, au rythme de sa contree.
    fn tire_une_plante(&mut self, p: [i32; 3], b: B, m: u8) {
        let above = add(p, [0, 1, 0]);
        if !matches!(b, WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM | TEA | KOKEMOMO | KAGARI_NAE | UTSUBO_NAE | BAMBOO | TAKENOKO | TSUTA | HOZUKI | GRASS | KINSHI | FARMLAND | CACTUS | SATOKIBI | SHIITAKE | BENITENGU | KAKAO) {
            return;
        }
        // Les cultures que la vraie terre suit vivent leurs journees (voir `terroir`).
        if matches!(b, WHEAT | CARROT | SOY | KABU | STEM | SUIKA_STEM) && self.tick_vivant(p, b, m) {
            return;
        }
        match b {
            // Huit stades, avec au moins 9 de lumiere brute sur la culture ; quatre mois en bonne terre.
            WHEAT | CARROT | SOY if crop_stage(m) < CROP_RIPE => {
                let n = self.stades(p, b) as u8;
                if n > 0 && self.bright(p, 9) {
                    self.world.set(p, b, crop_meta((crop_stage(m) + n).min(CROP_RIPE)));
                }
            }
            KABU if crop_stage(m) < KABU_RIPE => {
                let n = self.stades(p, b) as u8;
                if n > 0 && self.bright(p, 9) {
                    self.world.set(p, b, crop_meta((crop_stage(m) + n).min(KABU_RIPE)));
                }
            }
            // Les pousses de kagaribibana et d'utsubokazura, avec 8 de lumiere (voir `grow_ancient`).
            KAGARI_NAE if self.bright(p, 9) => {
                for _ in 0..self.stades(p, b) {
                    self.grow_ancient(p);
                }
            }
            UTSUBO_NAE if m & blocks::DOOR_UPPER == 0 && m & 7 < blocks::UTSUBO_RIPE => {
                for _ in 0..self.stades(p, b) {
                    self.grow_ancient(p);
                }
            }
            // Accrochee a son fruit, la tige attend qu'on le cueille.
            STEM | SUIKA_STEM if m & blocks::STEM_ATTACHED != 0 => {}
            STEM | SUIKA_STEM => {
                let n = self.stades(p, b) as u8;
                if n == 0 || !self.bright(p, 9) {
                    return;
                }
                if crop_stage(m) < CROP_RIPE {
                    self.world.set(p, b, crop_meta((crop_stage(m) + n).min(CROP_RIPE)));
                    return;
                }
                // Tige mure (StemBlock.randomTick) : un fruit sur une case voisine tiree au hasard, libre, sur la terre ou
                // la terre labouree ; la tige s'y accroche.
                let d = self.rng.range(0, 4) as usize;
                let q = add(p, DIRS4[d]);
                let free = self.world.get(q).is_some_and(|x| x.0 == AIR);
                let ground = self.world.get(add(q, [0, -1, 0])).is_some_and(|x| blocks::is_dirt(x.0) || x.0 == FARMLAND);
                if free && ground {
                    self.world.set(q, blocks::stem_fruit(b), 0);
                    self.world.set(p, b, blocks::attached_meta(d));
                }
            }
            // Le theier refait des pousses tout seul, en trois semaines par age, avec 9 de lumiere au-dessus.
            // Le buisson de kokemomo prend un mois par age, avec 9 de lumiere au-dessus (SweetBerryBushBlock).
            TEA | KOKEMOMO if m < 3 => {
                let n = self.crans(if b == TEA { vrai::THE } else { vrai::AIRELLE }, 3) as u8;
                if n > 0 && self.bright(above, 9) {
                    self.world.set(p, b, (m + n).min(3));
                }
            }
            BAMBOO => self.tick_bamboo(p, m),
            TAKENOKO => self.tick_takenoko(p),
            TSUTA => self.tick_vine(p, m),
            HOZUKI => self.tick_hozuki(p, m),
            GRASS | KINSHI => self.tick_grass(p, b),
            FARMLAND => self.tick_farmland(p, m),
            CACTUS => self.tick_cactus(p, m),
            SATOKIBI => self.tick_cane(p, m),
            SHIITAKE | BENITENGU => self.tick_mushroom(p, b),
            // La cabosse murit en six mois.
            KAKAO if shared::kakao::age(m) < shared::kakao::AGE_MAX => {
                let n = self.crans(vrai::CABOSSE, 3) as u8;
                if n > 0 {
                    self.world.set(p, b, shared::kakao::meta(shared::kakao::dir(m), (shared::kakao::age(m) + n).min(shared::kakao::AGE_MAX)));
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod parked_tests {
    use super::*;

    /// n° 120 : le temps des ticks au hasard autour d'un joueur (15 x 15 chunks generes). A lancer pour mesurer :
    /// `CARGO_PROFILE_VERIF_OPT_LEVEL=3 cargo test --profile verif -p server chrono_ticks_au_hasard -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn chrono_ticks_au_hasard() {
        let mut srv = Server::new(7, None);
        let (tx, _rx) = std::sync::mpsc::channel();
        let mut c = Client::new(tx, [8.5, 120.0, 8.5]);
        c.ready = true;
        c.view = 7;
        c.sim = 7;
        srv.clients.insert(1, c);
        for x in -7..=7 {
            for z in -7..=7 {
                srv.world.ensure((x, z));
            }
        }
        srv.world.updates.clear();
        let t = std::time::Instant::now();
        for _ in 0..200 {
            srv.random_ticks();
            srv.world.updates.clear();
            srv.world.changes.clear();
        }
        println!("ticks au hasard : {:.3} ms par tick", t.elapsed().as_secs_f64() * 1000.0 / 200.0);
    }

    /// n° 120 : un bloc absent de `ticks_randomly` (l'eau a part) ne reagit jamais a un tick au hasard : sa tranche
    /// peut etre sautee sans rien changer.
    #[test]
    fn ticks_randomly_names_every_block_that_reacts() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let p = [8, 300, 8];
        let mobs = srv.mobs.len();
        for b in 1..4096 {
            if ticks_randomly(b) || b == WATER {
                continue;
            }
            for m in [0u8, 1, 2, 3, 7, 15, 48, 255] {
                srv.world.set(p, b, m);
                let before = srv.world.get(p);
                srv.world.changes.clear();
                srv.world.updates.clear();
                srv.world.ticks.clear();
                srv.world.ticked.clear();
                for _ in 0..8 {
                    srv.random_tick_cases(p);
                }
                assert_eq!(srv.world.get(p), before, "bloc {b}, meta {m}");
                assert!(srv.world.changes.is_empty() && srv.world.ticks.is_empty() && srv.mobs.len() == mobs, "bloc {b}, meta {m}");
            }
        }
        // Et une tranche sans eux est sautee : la pierre, les minerais, l'air.
        assert!(!ticks_randomly(STONE) && !ticks_randomly(AIR) && ticks_randomly(GRASS) && ticks_randomly(WHEAT));
    }

    /// N° 118 de l'audit : un tick qui arrive dans un chunk decharge est mis de cote, ne tient plus le monde eveille,
    /// et reprend quand le chunk revient.
    #[test]
    fn ticks_of_unloaded_chunks_wait_without_keeping_the_world_awake() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        srv.world.ticks.clear();
        srv.world.ticked.clear();
        srv.world.updates.clear();
        let p = [8, 300, 8];
        srv.world.set(p, WATER, 0);
        srv.world.updates.clear();
        srv.world.now = srv.tick;
        srv.world.schedule(p, WATER, 5, 0);
        srv.world.chunks.remove(&(0, 0));
        srv.run_updates(10);
        assert!(srv.world.ticks.is_empty(), "plus rien dans la file : le monde peut s'endormir");
        assert_eq!(srv.world.parked.get(&(0, 0)).map(Vec::len), Some(1));
        srv.world.ensure((0, 0));
        assert!(srv.world.parked.is_empty());
        assert_eq!(srv.world.ticks.len(), 1, "le tick reprend avec le chunk");
    }
}

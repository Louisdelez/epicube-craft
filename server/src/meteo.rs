//! La meteo et la lune, comme dans Minecraft 26.3 (ServerLevel.advanceWeatherCycle, tickPrecipitation,
//! foudre) :
//! - hors de la Terre (ou chaque lieu a le temps de son climat), la pluie dure de trois a douze heures du monde, puis
//!   revient apres douze heures a six jours ; l'orage suit son propre cycle (une a quatre heures), et ne se voit que sous
//!   la pluie ; tout cela suit l'echelle du temps (voir `temps`) ;
//! - il pleut a la surface seulement, ou rien ne couvre le ciel, sauf dans les dunes et les terres
//!   volcaniques ; il neige au pays de neige et en haut des Alpes ; Yomi et Takamagahara n'ont pas de meteo ;
//! - l'eau des contrees froides gele par les bords, qu'il pleuve ou non (une colonne tiree au hasard par
//!   chunk, une fois sur 16 ticks), au bout de quelques jours de gel ;
//! - pendant l'orage, la foudre tombe a son vrai rythme : 5 points de degats et 8
//!   secondes de feu a ce qui est pres, et un feu au sol ;
//! - la lune a huit phases, une par jour.
use super::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    pub rain: bool,
    pub thunder: bool,
    /// Grains (il y en a 24 000 par jour du monde, voir `temps`) avant que la pluie (ou l'orage) ne change ; 0 : a tirer.
    pub rain_t: i64,
    pub thunder_t: i64,
    /// Grains de ciel degage force (commande `/meteo clair`, sommeil).
    pub clear_t: i64,
}

/// Ce qui tombe du ciel en un point.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Precip {
    None,
    Rain,
    Snow,
}

/// La clarte de la lune selon sa phase (MoonPhase) : pleine le premier soir, nouvelle le cinquieme.
const MOON_BRIGHTNESS: [f64; 8] = [1.0, 0.75, 0.5, 0.25, 0.0, 0.25, 0.5, 0.75];

impl Weather {
    /// Ce que les joueurs en voient.
    pub(crate) fn msg(&self) -> ServerMsg {
        ServerMsg::Weather { rain: self.rain, thunder: self.thunder && self.rain }
    }

    /// Un tick du temps force par une commande, sur la Terre : quand il finit, chaque lieu retrouve le sien.
    fn forcer(&mut self, grains: i64) -> bool {
        let avant = self.rain;
        self.clear_t = (self.clear_t - grains).max(0);
        self.rain_t = (self.rain_t - grains).max(0);
        self.thunder_t = (self.thunder_t - grains).max(0);
        self.rain &= self.rain_t > 0;
        self.thunder &= self.thunder_t > 0;
        avant != self.rain
    }

    /// Tant de grains de temps. Vrai si le ciel a change.
    fn passer(&mut self, rng: &mut Rng, grains: i64) -> bool {
        let before = (self.rain, self.thunder);
        for _ in 0..grains {
            self.avancer(rng);
        }
        before != (self.rain, self.thunder)
    }

    /// Un grain. Vrai si le ciel a change.
    fn avancer(&mut self, rng: &mut Rng) -> bool {
        let before = (self.rain, self.thunder);
        let w = self;
        if w.clear_t > 0 {
            w.clear_t -= 1;
            w.thunder_t = if w.thunder { 0 } else { 1 };
            w.rain_t = if w.rain { 0 } else { 1 };
            w.thunder = false;
            w.rain = false;
        } else {
            if w.thunder_t > 0 {
                w.thunder_t -= 1;
                if w.thunder_t == 0 {
                    w.thunder = !w.thunder;
                }
            } else {
                w.thunder_t = if w.thunder { rng.range(1000, 4001) } else { rng.range(12000, 144001) } as i64;
            }
            if w.rain_t > 0 {
                w.rain_t -= 1;
                if w.rain_t == 0 {
                    w.rain = !w.rain;
                }
            } else {
                w.rain_t = if w.rain { rng.range(3000, 12001) } else { rng.range(12000, 144001) } as i64;
            }
        }
        before != (w.rain, w.thunder)
    }
}

impl Server {
    /// Le monde actif vient de changer : `time`, `day` et `weather` deviennent ceux de son ciel. L'horloge est une pour
    /// toute la partie ; chaque pays la lit avec son avance (`terre::decalage`), et a sa meteo a lui.
    pub(crate) fn changer_de_ciel(&mut self, avant: Terre) {
        (self.time, self.day) = self.heure_en(self.dim, avant);
        let (de, a) = (shared::terre::ciel(avant), shared::terre::ciel(self.dim));
        if de != a {
            let neuf = self.ciels.remove(&a).unwrap_or(self.world.weather);
            self.ciels.insert(de, std::mem::replace(&mut self.weather, neuf));
        }
    }

    /// L'heure et le jour de `dim`, quand `time` et `day` sont ceux de `ici`.
    pub(crate) fn heure_en(&self, dim: Terre, ici: Terre) -> (f64, u64) {
        let ecart = shared::terre::decalage(dim) - shared::terre::decalage(ici);
        if ecart == 0.0 {
            return (self.time, self.day);
        }
        let t = self.time + ecart;
        (t.rem_euclid(1.0), self.day.saturating_add_signed(t.floor() as i64))
    }

    /// L'heure telle qu'on l'annonce : avec l'allure du monde.
    pub(crate) fn heure_dite(&self, time: f64, day: u64) -> ServerMsg {
        ServerMsg::Time { time, day, echelle: self.echelle() as f32, court: self.game.on(shared::gamerules::ADVANCE_TIME) }
    }

    /// Dit a chaque joueur l'heure du monde ou il est.
    pub(crate) fn dire_l_heure(&self) {
        for c in self.clients.values().filter(|c| c.ready) {
            let (time, day) = self.heure_en(c.dim, self.dim);
            c.send(self.heure_dite(time, day));
        }
    }

    /// Le cycle de la meteo, a chaque tick, dans chaque pays.
    pub(crate) fn tick_weather(&mut self) {
        if !self.rules_weather_cycle() {
            return;
        }
        // (Une nuit dormie, une commande passent d'un coup : le ciel vit au plus un mois.)
        let grains = self.battements(crate::temps::GRAIN).min(720_000) as i64;
        if grains == 0 {
            return;
        }
        // Sur la Terre, le temps de chaque lieu se calcule (`planete::climat`) ; ne passe ici que celui qu'une commande force.
        let terre = shared::terre::ciel(self.dim) == shared::terre::GLOBE;
        if if terre { self.weather.forcer(grains) } else { self.weather.passer(&mut self.rng, grains) } {
            self.send_weather();
        }
        for (pays, w) in &mut self.ciels {
            if *pays == shared::terre::GLOBE {
                w.forcer(grains);
            } else if w.passer(&mut self.rng, grains) {
                for c in self.clients.values().filter(|c| c.ready && shared::terre::ciel(c.dim) == *pays) {
                    c.send(w.msg());
                }
            }
        }
    }

    /// La regle de jeu `cycle_meteo` (vraie par defaut).
    fn rules_weather_cycle(&self) -> bool {
        self.weather_cycle && self.game.on(shared::gamerules::ADVANCE_WEATHER)
    }

    /// Dit la meteo du monde actif a ceux qui sont sous son ciel.
    pub(crate) fn send_weather(&mut self) {
        let ciel = shared::terre::ciel(self.dim);
        for c in self.clients.values().filter(|c| c.ready && shared::terre::ciel(c.dim) == ciel) {
            c.send(self.weather.msg());
        }
    }

    /// Fixe la meteo pour `ticks` ticks (commande `/meteo`, sommeil) : 0 = clair, 1 = pluie, 2 = orage.
    pub(crate) fn set_weather(&mut self, kind: u8, ticks: i64) {
        let w = &mut self.weather;
        match kind {
            0 => {
                (w.clear_t, w.rain_t, w.thunder_t, w.rain, w.thunder) = (ticks, 0, 0, false, false);
            }
            1 => {
                (w.clear_t, w.rain_t, w.thunder_t, w.rain, w.thunder) = (0, ticks, ticks, true, false);
            }
            _ => {
                (w.clear_t, w.rain_t, w.thunder_t, w.rain, w.thunder) = (0, ticks, ticks, true, true);
            }
        }
        self.send_weather();
    }

    /// Le temps qu'il fait en ce lieu de la Terre (le monde actif) : celui de son climat, ou celui qu'une commande force.
    pub(crate) fn temps_terre(&self, p: [i32; 3]) -> shared::planete::climat::Temps {
        let mut t = shared::planete::climat::temps_ici(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5, &self.ciel_terre());
        let w = &self.weather;
        if w.rain {
            (t.pluie, t.orage, t.nuages) = (true, w.thunder, 1.0);
        } else if w.clear_t > 0 || !self.rules_weather_cycle() {
            (t.pluie, t.orage) = (false, false);
        }
        t
    }

    /// Dit a chaque joueur de la Terre le temps qu'il fait chez lui (une fois par seconde).
    pub(crate) fn dire_le_temps_de_la_terre(&mut self) {
        let la: Vec<(u32, [f64; 3])> = self.clients.iter().filter(|(_, c)| c.ready && shared::terre::globe(c.dim)).map(|(id, c)| (*id, c.pos)).collect();
        if la.is_empty() {
            return;
        }
        let ici = self.dim;
        self.enter(shared::terre::GLOBE);
        for (id, p) in la {
            let t = self.temps_terre(p.map(|v| v.floor() as i32));
            if let Some(c) = self.clients.get(&id) {
                c.send(ServerMsg::Weather { rain: t.pluie, thunder: t.orage && t.pluie });
            }
        }
        self.enter(ici);
    }

    /// Le climat d'un point de la surface : froid (neige) ou sec (rien ne tombe).
    pub(crate) fn sky_kind(&self, x: i32, y: i32, z: i32) -> Precip {
        if shared::terre::globe(self.dim) {
            return if self.temps_terre([x, y, z]).neige { Precip::Snow } else { Precip::Rain };
        }
        if !shared::terre::meteo(self.dim) {
            return Precip::None;
        }
        precip_of(shared::gen::precip_at(self.world.graine(), x, y, z))
    }

    /// Ce qui tombe sur le point `p` en ce moment : rien hors de la pluie, sous un toit ou dans un climat sec.
    pub(crate) fn precip_at(&self, p: [i32; 3]) -> Precip {
        if !shared::terre::meteo(self.dim) || !if shared::terre::globe(self.dim) { self.temps_terre(p).pluie } else { self.weather.rain } {
            return Precip::None;
        }
        let open = self.top_solid_any(p[0], p[2]).is_none_or(|top| top < p[1]);
        if !open {
            return Precip::None;
        }
        self.sky_kind(p[0], p[1], p[2])
    }

    /// Pleut-il sur `p` (ou un de ses voisins, comme `isNearRain`) ?
    pub(crate) fn rain_near(&self, p: [i32; 3]) -> bool {
        [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| self.precip_at([p[0] + d[0], p[1], p[2] + d[1]]) == Precip::Rain)
    }

    /// Le bloc le plus haut qui arrete la pluie (tout bloc sauf l'air).
    pub(crate) fn top_solid_any(&self, x: i32, z: i32) -> Option<i32> {
        self.world.column_find(x, z, |b, _| b != AIR)
    }

    /// Gel et foudre, sur les chunks proches des joueurs (avec les ticks au hasard).
    pub(crate) fn tick_sky(&mut self, keys: &[(i32, i32)]) {
        if !shared::terre::meteo(self.dim) {
            return;
        }
        let terre = shared::terre::globe(self.dim);
        let (vite, pas) = ((self.echelle() / crate::temps::FOUDRE).min(2.0), self.pas_du_ciel());
        for &key in keys {
            // La foudre, pendant l'orage : une fois sur 100 000 ticks par chunk.
            let tonne = if terre { self.rng.d() < vite / 12_500.0 && self.temps_terre([key.0 * 16, 0, key.1 * 16]).orage } else { self.weather.rain && self.weather.thunder && self.rng.d() < vite / 12_500.0 };
            if tonne && self.rng.range(0, 8) < self.foudroie(key.0 * 16 + 8, key.1 * 16 + 8) {
                let (x, z) = (key.0 * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16));
                if let Some(top) = self.top_solid_any(x, z) {
                    // Un hiraishin a 128 blocs l'attire ; sinon une creature sous le ciel, pres de la colonne.
                    let p = self.lightning_target([x, top + 1, z]);
                    if self.precip_at(p) == Precip::Rain {
                        // Une fois sur cent par point de difficulte locale, elle laisse un hone-uma piege et ne
                        // blesse rien ; jamais sur un hiraishin.
                        let on_rod = self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, _)| shared::copper::is_rod(b));
                        let trap = !on_rod && !self.sur_la_terre() && self.game.on(shared::gamerules::SPAWN_MOBS) && self.rng.d() < self.local_difficulty_at(Vec3::new(p[0] as f64, p[1] as f64, p[2] as f64)) * 0.01;
                        if trap {
                            self.trap_horse(Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5));
                        } else {
                            self.lightning(p);
                        }
                    }
                }
            }
            // Le gel, une fois sur 16 ticks par chunk, par les bords de l'eau.
            if self.rng.range(0, 16) != 0 {
                continue;
            }
            let (x, z) = (key.0 * 16 + self.rng.range(0, 16), key.1 * 16 + self.rng.range(0, 16));
            let (x, z) = if terre { self.ou_la_neige_change(x, z) } else { (x, z) };
            self.ciel_passe(x, z, pas);
        }
    }

    /// `pas` secondes de ciel sur une colonne : l'eau prend, la neige se pose ou fond, la pluie remplit les kamas.
    pub(crate) fn ciel_passe(&mut self, x: i32, z: i32, pas: f64) {
        if !shared::terre::meteo(self.dim) {
            return;
        }
        let terre = shared::terre::globe(self.dim);
        let Some(top) = self.top_solid_any(x, z) else { return };
        // Sous une couche de neige, c'est la case du dessous qui gele.
        let under = if self.world.get([x, top, z]).is_some_and(|(b, _)| b == blocks::SNOW_LAYER) { top - 1 } else { top };
        let p = [x, under, z];
        if terre {
            if let Some(sol) = self.world.pied_de_l_arbre(x, top, z) {
                self.degeler(sol, pas);
            }
            if self.degeler([x, top, z], pas) {
                return;
            }
        }
        // La mer ne gele que la ou la banquise prend ce mois-ci.
        if terre && under < 0 && shared::planete::climat::air_ici(p[0] as f64, 0.0, p[2] as f64, &self.ciel_terre()).glace < 50.0 {
            return;
        }
        if self.world.get(p).is_some_and(shared::liquide::pleine) && self.sky_kind(x, under, z) == Precip::Snow && !self.block_lit(p, 10) {
            let edge = [[1, 0], [-1, 0], [0, 1], [0, -1]].iter().any(|d| self.world.get([x + d[0], under, z + d[1]]).is_some_and(|(b, _)| b != WATER));
            // (Ailleurs que sur la Terre, l'hiver des contes est a cinq degres sous zero.)
            if edge {
                let froid = if terre { -self.temps_terre(p).degres as f64 } else { 5.0 };
                if self.arrive_en(pas, shared::temps::prise_de_glace(froid)) {
                    self.world.set(p, blocks::ICE, 0);
                }
            }
        }
        // La neige qui se pose, la pluie qui remplit les kamas. (D'une longue absence, on ne sait pas le temps qu'il a fait.)
        if pas <= 86_400.0 {
            self.precipitate(x, top, z, pas);
        }
    }

    /// Au-dessus d'un degre, la neige et la glace venues avec le froid fondent ; celles que le lieu a de lui-meme restent. Vrai
    /// si le bloc a fondu.
    fn degeler(&mut self, p: [i32; 3], pas: f64) -> bool {
        let Some((b, m)) = self.world.get(p).filter(|(b, _)| matches!(*b, blocks::SNOW_LAYER | blocks::ICE)) else { return false };
        let degres = self.temps_terre(p).degres as f64;
        if degres < 1.0 {
            return false;
        }
        // (Les couches de neige, la Terre n'en a pas d'elle-meme.)
        if b == blocks::ICE && self.world.cube_genere(p.map(|v| v >> 4)).get((p[0] & 15) as usize, (p[1] & 15) as usize, (p[2] & 15) as usize).0 == b {
            return false;
        }
        let duree = if b == blocks::ICE { shared::temps::prise_de_glace(degres) } else { shared::temps::fonte_de_neige(degres) };
        let avant = self.temps.hasard.replace(pas);
        let n = self.crans(duree, 8) as u8;
        self.temps.hasard = avant;
        match n {
            0 => {}
            _ if b == blocks::ICE => {
                let (e, em) = self.eau_de_fonte(p);
                self.world.set(p, e, em);
            }
            n if m & 7 >= n => {
                self.world.set(p, b, m - n);
            }
            _ => self.world.decouvrir(p, m),
        }
        true
    }

    /// La difficulte locale (DifficultyInstance) : la difficulte (1 a 3) fois 0,75, plus un quart a mesure que le
    /// monde vieillit (de sa troisieme heure de jeu a sa soixante-troisieme), plus la clarte de la lune x 0,25 (au plus
    /// la part du monde ; moitie moins en facile). Le temps passe dans le chunk n'est pas encore compte.
    pub(crate) fn moon_brightness(&self) -> f64 {
        // Sur la Terre, la vraie phase de la lune.
        if shared::terre::globe(self.dim) {
            return (1.0 - self.ciel_terre().age().cos()) / 2.0;
        }
        MOON_BRIGHTNESS[(self.day % 8) as usize]
    }

    pub(crate) fn local_difficulty_at(&self, p: Vec3) -> f64 {
        let base = self.rules.difficulty as f64;
        if base <= 0.0 {
            return 0.0;
        }
        let total = (self.day as f64 + self.time) * 24_000.0;
        let global = ((total - 72_000.0) / 1_440_000.0).clamp(0.0, 1.0) * 0.25;
        // G24 : la kegare du lieu, le temps passe dans son chunk (jusqu'a 50 heures), trois quarts hors difficile.
        let here = self.world.inhabited.get(&((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4)).copied().unwrap_or(0) as f64;
        let mut local = (here / 3_600_000.0).clamp(0.0, 1.0) * if self.rules.difficulty == shared::rules::HARD { 1.0 } else { 0.75 };
        local += (self.moon_brightness() * 0.25).clamp(0.0, global);
        if self.rules.difficulty == shared::rules::EASY {
            local *= 0.5;
        }
        base * (0.75 + global + local)
    }

    /// La foudre tombe en `p` : 5 points et 8 secondes de feu a ce qui est a 3 blocs, l'akagane du bloc frappe
    /// nettoye, un feu au sol (et quatre autres autour en difficulte normale ou difficile).
    pub(crate) fn lightning(&mut self, p: [i32; 3]) {
        let at = Vec3::new(p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5);
        self.broadcast(ServerMsg::Lightning { pos: at.to_array() }, None);
        self.vibrate(at, shared::sasayaki::TELEPORT, None);
        let near = |q: Vec3| (q.x - at.x).abs() <= 3.0 && (q.z - at.z).abs() <= 3.0 && q.y >= at.y - 3.0 && q.y <= at.y + 9.0;
        let struck: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && near(Vec3::from(c.pos))).map(|(id, _)| *id).collect();
        for id in struck {
            if let Some(c) = self.clients.get_mut(&id) {
                c.set_fire(160);
            }
            self.hurt(id, 5.0, blessure::Dmg::Lightning, Vec3::ZERO, false, shared::proto::blow::PLAIN);
        }
        let mut turned = Vec::new();
        let villagers: Vec<u32> = self.mobs.iter().filter(|m| near(m.pos) && m.kind == shared::mobs::VILLAGER && m.hp > 0.0 && !self.sur_la_terre()).map(|m| m.id).collect();
        // Le sanglier frappe devient gaki, sans etre blesse (Pig.thunderHit) ; en paisible, il est blesse comme un autre.
        let pigs: Vec<u32> = if self.sur_la_terre() || self.rules.difficulty == shared::rules::PEACEFUL {
            Vec::new()
        } else {
            self.mobs.iter().filter(|m| near(m.pos) && m.kind == shared::mobs::PIG && m.hp > 0.0).map(|m| m.id).collect()
        };
        let mut bowls = Vec::new();
        for m in self.mobs.iter_mut().filter(|m| near(m.pos) && !pigs.contains(&m.id)) {
            m.hp -= 5.0;
            // G9 : l'umigame frappe meurt sur le coup et laisse un bol (Turtle.thunderHit, sa table de butin).
            if m.kind == shared::mobs::UMIGAME && m.hp > -5.0 {
                m.hp = 0.0;
                bowls.push(m.pos);
            }
            // Le karakuri frappe perd une patine ; le koke-shika change de couleur.
            crate::mobs::karakuri::struck(m);
            // La lanterne hantee se charge.
            crate::mobs::chochin::struck(m);
            if crate::mobs::koke::struck(m) {
                turned.push(m.pos);
            }
        }
        self.pigs_struck(&pigs);
        if self.game.on(shared::gamerules::MOB_DROPS) {
            for at in bowls {
                self.spawn_drop(at + Vec3::Y * 0.3, Vec3::Y * 2.0, Stack::new(items::BOWL, 1), 0.4);
            }
        }
        for at in turned {
            self.sound([at.x.floor() as i32, at.y.floor() as i32, at.z.floor() as i32], shared::proto::sound::KOKE, crate::mobs::koke::S_CONVERT);
        }
        // Le villageois frappe devient yamauba (voir `mobs::yamauba`).
        self.villager_struck(&villagers);
        // Le bloc frappe, sous l'eclair : un hiraishin donne son ki ; l'akagane y redevient neuf, et autour de lui.
        let rod = self.world.get([p[0], p[1] - 1, p[2]]).is_some_and(|(b, _)| shared::copper::is_rod(b));
        self.strike_rod([p[0], p[1] - 1, p[2]]);
        self.lightning_cleans_copper([p[0], p[1] - 1, p[2]]);
        let mut fires = self.ignite(p) as u32;
        if self.rules.difficulty >= shared::rules::NORMAL {
            for _ in 0..4 {
                let q = [p[0] + self.rng.range(-1, 2), p[1] + self.rng.range(-1, 2), p[2] + self.rng.range(-1, 2)];
                fires += self.ignite(q) as u32;
            }
        }
        // Exploit : un hiraishin a pris la foudre sans rien enflammer, un villageois a 30 blocs, le joueur aussi
        // (LightningStrikeTrigger : blocks_set_on_fire 0, un villageois parmi les temoins).
        let witness = self.mobs.iter().any(|m| m.kind == shared::mobs::VILLAGER && m.hp > 0.0 && (m.pos - at).length() <= 30.0);
        if rod && fires == 0 && witness {
            let near: Vec<u32> = self.clients.iter().filter(|(_, c)| c.ready && !c.dead && c.dim == self.dim && (Vec3::from(c.pos) - at).length() <= 30.0).map(|(id, _)| *id).collect();
            for id in near {
                self.emaki_event(id, shared::emaki::ev::LIGHTNING_ROD);
            }
        }
    }
}

impl Server {
    /// Semelle givrante, comme FrostWalker : sous les pieds d'un joueur au sol, l'eau calme a l'air libre gele en
    /// glace givree dans un rayon de 2 + niveau blocs.
    pub(crate) fn frost_walk(&mut self) {
        let dim = self.dim;
        let walkers: Vec<(Vec3, i32)> = self
            .clients
            .values()
            .filter(|c| c.ready && !c.dead && c.dim == dim && c.on_ground && c.mode != shared::rules::SPECTATOR)
            .filter_map(|c| {
                let l = c.wearing(3, shared::ench::FROST_WALKER) as i32;
                (l > 0).then(|| (Vec3::from(c.pos), l))
            })
            .collect();
        for (p, l) in walkers {
            let (x0, y, z0) = (p.x.floor() as i32, p.y.floor() as i32 - 1, p.z.floor() as i32);
            // Les pieds dans l'eau : rien ne gele.
            if self.world.get([x0, y + 1, z0]).is_some_and(|(b, _)| b == WATER) {
                continue;
            }
            let r = (2 + l).min(16);
            for dz in -r..=r {
                for dx in -r..=r {
                    if dx * dx + dz * dz > r * r {
                        continue;
                    }
                    let q = [x0 + dx, y, z0 + dz];
                    if self.world.get(q).is_some_and(shared::liquide::pleine) && self.world.get([q[0], y + 1, q[2]]).is_some_and(|(b, _)| b == AIR) {
                        self.world.set(q, blocks::ICE, 1);
                        let delay = 60 + self.rng.range(0, 61) as u64;
                        self.world.schedule(q, blocks::ICE, delay, 0);
                    }
                }
            }
        }
    }

    /// La glace givree (meta 1 a 4 : age 0 a 3) fond peu a peu : une chance sur trois a chaque passage (ou a
    /// coup sur avec moins de quatre voisines givrees), toutes les 20 a 40 ticks ; a son dernier age, elle
    /// redevient de l'eau.
    pub(crate) fn frosted_tick(&mut self, p: [i32; 3], m: u8) {
        let near = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]]
            .iter()
            .filter(|d| self.world.get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]).is_some_and(|(b, mm)| b == blocks::ICE && mm > 0))
            .count();
        if self.rng.range(0, 3) == 0 || near < 4 {
            if m >= 4 {
                let (e, em) = self.eau_de_fonte(p);
                self.world.set(p, e, em);
                return;
            }
            self.world.set(p, blocks::ICE, m + 1);
        }
        let delay = 20 + self.rng.range(0, 21) as u64;
        self.world.schedule(p, blocks::ICE, delay, 0);
    }
}

/// Ce qui tombe du ciel dans ce biome, a cette hauteur.
pub fn precip_of(kind: u8) -> Precip {
    match kind {
        0 => Precip::None,
        2 => Precip::Snow,
        _ => Precip::Rain,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::STONE;
    use std::sync::mpsc;

    /// Une colonne de la surface ou il tombe `want` (1 pluie, 2 neige) a la hauteur `y`, et sur les 6 x 6 qui en partent.
    fn find(seed: shared::gen::Seed, want: u8, y: i32) -> (i32, i32) {
        for r in 0..400 {
            for (x, z) in [(r * 16, 0), (0, r * 16), (-r * 16, 0), (0, -r * 16), (r * 16, r * 16), (-r * 16, r * 16)] {
                // Le carre de 6 x 6 qui part de la colonne, tout entier.
                if [(0, 0), (2, 2), (5, 0), (0, 5), (5, 5)].iter().all(|(dx, dz)| shared::gen::precip_at(seed, x + dx, y, z + dz) == want) {
                    return (x, z);
                }
            }
        }
        panic!("pas de colonne ({want})");
    }

    #[test]
    fn rain_and_thunder_follow_their_cycles() {
        let mut srv = Server::new(7, None);
        srv.weather = Weather::default();
        srv.temps.age = 0.5 * crate::temps::GRAIN;
        let grain = |srv: &mut Server| {
            srv.ecouler(crate::temps::GRAIN);
            srv.tick_weather();
        };
        grain(&mut srv);
        assert!(!srv.weather.rain, "au premier tick, on tire seulement les delais");
        assert!((12_000..=180_000).contains(&srv.weather.rain_t), "{}", srv.weather.rain_t);
        assert!((12_000..=180_000).contains(&srv.weather.thunder_t));
        srv.weather.rain_t = 1;
        grain(&mut srv);
        assert!(srv.weather.rain, "la pluie arrive au bout du delai");
        grain(&mut srv);
        assert!((3_000..=12_000).contains(&srv.weather.rain_t), "elle dure de trois a douze heures : {}", srv.weather.rain_t);
        srv.weather.thunder = true;
        srv.weather.thunder_t = 0;
        grain(&mut srv);
        assert!((1_000..=4_000).contains(&srv.weather.thunder_t), "l'orage dure d'une a quatre heures");

        // `/meteo clair` : le ciel reste degage le temps demande, puis le cycle reprend.
        srv.set_weather(0, 200);
        for _ in 0..150 {
            grain(&mut srv);
        }
        assert!(!srv.weather.rain && !srv.weather.thunder && srv.weather.clear_t == 50);
        // Sans le cycle (la regle de jeu), la meteo ne bouge plus.
        srv.set_weather(2, 30);
        srv.weather_cycle = false;
        for _ in 0..100 {
            grain(&mut srv);
        }
        assert!(srv.weather.rain && srv.weather.thunder);
        srv.weather_cycle = true;
        for _ in 0..40 {
            grain(&mut srv);
        }
        assert!(!srv.weather.rain, "l'averse commandee s'arrete a son terme");
    }

    #[test]
    fn rain_falls_on_open_ground_only() {
        let mut srv = Server::new(7, None);
        let (x, z) = find(srv.world.graine(), 1, 150);
        srv.world.ensure((x >> 4, z >> 4));
        let top = srv.top_solid_any(x, z).unwrap();
        let p = [x, top + 1, z];
        assert_eq!(precip_of(shared::gen::precip_at(srv.world.graine(), x, p[1], z)), Precip::Rain);
        assert_eq!(srv.precip_at(p), Precip::None, "pas de pluie par beau temps");
        srv.set_weather(1, 1000);
        assert_eq!(srv.precip_at(p), Precip::Rain);
        assert!(srv.rain_near(p));
        srv.world.set([x, top + 6, z], blocks::PLANKS, 0);
        assert_eq!(srv.precip_at(p), Precip::None, "sous un toit, on est au sec");
        // Ni a Yomi ni a Takamagahara.
        srv.dim = 1;
        assert_eq!(srv.sky_kind(x, top, z), Precip::None);
    }

    #[test]
    fn cold_water_freezes_from_its_edges() {
        let mut srv = Server::new(7, None);
        let (x, z) = find(srv.world.graine(), 2, 340);
        let (x, z) = (x & !15, z & !15);
        srv.world.ensure((x >> 4, z >> 4));
        // Un bassin de 4 x 4 tout en haut du monde, sur un socle de pierre.
        let y = 340;
        for dx in 0..6 {
            for dz in 0..6 {
                srv.world.set([x + dx, y - 1, z + dz], STONE, 0);
                let rim = dx == 0 || dz == 0 || dx == 5 || dz == 5;
                srv.world.set([x + dx, y, z + dz], if rim { STONE } else { WATER }, 0);
            }
        }
        srv.world.updates.clear();
        assert_eq!(srv.sky_kind(x + 2, y, z + 2), Precip::Snow);
        srv.game.set(shared::gamerules::ECHELLE_DU_TEMPS, "1440").unwrap();
        let key = (x >> 4, z >> 4);
        // Le centre du bassin ne gele pas avant ses bords.
        let mut first_center = None;
        let mut first_edge = None;
        for k in 0..60_000 {
            srv.tick_sky(&[key]);
            let iced = |dx: i32, dz: i32| srv.world.get([x + dx, y, z + dz]).map(|c| c.0) == Some(blocks::ICE);
            if first_edge.is_none() && (1..5).any(|d| iced(1, d) || iced(4, d) || iced(d, 1) || iced(d, 4)) {
                first_edge = Some(k);
            }
            if first_center.is_none() && (iced(2, 2) || iced(2, 3) || iced(3, 2) || iced(3, 3)) {
                first_center = Some(k);
            }
        }
        assert!(first_edge.unwrap() < first_center.unwrap_or(usize::MAX), "par les bords d'abord");
        let ice = (1..5).flat_map(|dx| (1..5).map(move |dz| (dx, dz))).filter(|(dx, dz)| srv.world.get([x + dx, y, z + dz]).map(|c| c.0) == Some(blocks::ICE)).count();
        assert!(ice >= 8, "l'eau gele par les bords : {ice} cases");
    }

    #[test]
    fn lightning_strikes_burns_and_hurts() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -4..=4 {
            for dx in -4..=4 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
            }
        }
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 1.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let far = Client::new(mpsc::channel().0, [c[0] as f64 + 30.5, c[1] as f64 + 1.0, c[2] as f64 + 0.5]);
        srv.clients.insert(2, Client { ready: true, ..far });
        srv.lightning([c[0], c[1] + 1, c[2]]);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Lightning { .. })));
        let near = &srv.clients[&1];
        assert!((near.hp - 15.0).abs() < 1e-9, "5 points de degats : {}", near.hp);
        assert!(near.fire >= 160, "et 8 secondes de feu");
        assert_eq!(srv.clients[&2].hp, 20.0, "a 30 blocs, rien");
        assert_eq!(srv.world.get([c[0], c[1] + 1, c[2]]).map(|x| x.0), Some(blocks::FIRE), "un feu au point d'impact");
    }

    #[test]
    fn sleeping_through_the_night_counts_a_day_and_clears_the_sky() {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [8.5, 301.0, 8.5]);
        cl.ready = true;
        srv.clients.insert(1, cl);
        let day = srv.day;
        srv.set_weather(2, 5000);
        srv.time = 0.75;
        srv.world.set([8, 300, 8], blocks::BED, 0);
        srv.sleep(1, [8, 300, 8]);
        for _ in 0..crate::sommeil::SLEEP_TICKS + 1 {
            srv.tick_sleep();
        }
        assert_eq!(srv.day, day + 1, "on se reveille le lendemain (la lune change de phase)");
        assert!(!srv.weather.rain && !srv.weather.thunder, "et l'orage est passe");
        let msgs: Vec<ServerMsg> = rx.try_iter().collect();
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Time { day: d, .. } if *d == day + 1)));
        assert!(msgs.iter().any(|m| matches!(m, ServerMsg::Weather { rain: false, thunder: false })));
    }
}

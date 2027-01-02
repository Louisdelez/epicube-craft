//! Le feu. Sur la Terre, l'air, la saison et le vent en decident (voir `brulis`) ; ici, comment il ronge le bois, et ce qu'il fait au petrole.
//! - un feu tient sur un bloc plein, ou contre un bloc inflammable ; il a un age (0 a 15) et repasse
//!   toutes les 30 a 39 ticks ;
//! - a chaque passage il vieillit, consume ses voisins (chance de bruler de la fiche du bloc : le bloc part
//!   en fumee, ou prend feu a son tour, et l'explosif s'amorce), et embrase l'air pres des blocs
//!   inflammables, jusqu'a 4 blocs au-dessus de lui (chance d'embrasement de la fiche) ;
//! - il s'eteint faute de combustible ; dans les mondes inventes, il prend partout, et brule sans fin sur la roche de Yomi ;
//! - il ne se propage qu'a 128 blocs au plus d'un joueur (la regle `fire_spread_radius_around_player`) ;
//! - la lave allume ce qui brule autour d'elle ; le briquet et la boule de feu allument un feu ;
//! - il court sur le petrole, en mange trois millimetres a la minute, et ni la pluie ni un seau d'eau ne l'y eteignent : l'eau passe dessous ;
//!   il faut l'etouffer, ou attendre ;
//! - qui marche dans le feu perd 1 point (2 dans l'onibi, le feu des ames) et brule 8 secondes.
use super::*;
use shared::blocks::{B, AIR, FEU_AGE, FIRE};
use shared::liquide::{self as lq, BRUT};

/// Ce que le petrole perd de hauteur en brulant (m/s) : 3,3 millimetres a la minute, mesures sur des bacs de quinze metres (NIST).
const BRULE: f64 = 5.5e-5;

const FACES: [[i32; 3]; 6] = [[1, 0, 0], [-1, 0, 0], [0, -1, 0], [0, 1, 0], [0, 0, -1], [0, 0, 1]];

fn add(p: [i32; 3], d: [i32; 3]) -> [i32; 3] {
    [p[0] + d[0], p[1] + d[1], p[2] + d[2]]
}

/// (chance de prendre feu, chance de bruler) d'un bloc, d'apres sa fiche.
fn flame(b: B) -> (u8, u8) {
    shared::props::props(b).map_or((0, 0), |p| p.flame)
}

impl Server {
    fn burnable_near(&self, p: [i32; 3]) -> bool {
        FACES.iter().any(|d| self.world.get(add(p, *d)).is_some_and(|(b, _)| flame(b).0 > 0))
    }

    /// Un feu tient-il en `p` : sur un bloc plein, ou contre un bloc inflammable.
    pub(crate) fn fire_holds(&self, p: [i32; 3]) -> bool {
        let below = self.world.get(add(p, [0, -1, 0]));
        // Il faut un dessus plein : pas une palissade, une cloison, une chaine, une porte ou la pointe d'un hiraishin.
        below.is_some_and(|(b, m)| blocks::sturdy_up(b, m) || b == BRUT && lq::hauteur(b, m) > 0.0) || self.burnable_near(p)
    }

    /// Allume un feu en `p` s'il y a de l'air et qu'il peut y tenir (briquet, lave, boule de feu) ; le petrole, a sa surface.
    pub(crate) fn ignite(&mut self, mut p: [i32; 3]) -> bool {
        while self.world.get(p).is_some_and(|(b, _)| b == BRUT) {
            p[1] += 1;
        }
        if self.feu_vrai() {
            return self.allumer(p);
        }
        if self.world.get(p).is_some_and(|(b, _)| b == AIR) && self.fire_holds(p) {
            self.place_fire(p, 0);
            return true;
        }
        false
    }

    /// Pose un feu neuf en `p` ; dans un torii d'obsidienne, c'est le voile qui se leve (BaseFireBlock.onPlace :
    /// n'importe quel feu, du briquet, de la lave, d'une boule de feu ou qui s'etend).
    pub(crate) fn place_fire(&mut self, p: [i32; 3], age: u8) {
        if self.feu_vrai() {
            self.world.set(p, FIRE, age);
            self.feu_prend(p);
        } else if !self.fire_in_torii(p) {
            self.world.set(p, FIRE, age);
        }
    }

    /// Un feu qui nait dans un torii l'allume. On ne cherche le cadre que pres d'une obsidienne.
    pub(crate) fn fire_in_torii(&mut self, p: [i32; 3]) -> bool {
        let near = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]].iter().any(|d| self.world.get(add(p, *d)).is_some_and(|(b, _)| b == blocks::OBSIDIAN));
        near && self.light_torii(p)
    }

    /// Allume les bougies rosoku de la case, si elles sont eteintes (briquet, lanceur, tir enflamme). Vrai si elles
    /// se sont allumees.
    pub(crate) fn light_candle(&mut self, p: [i32; 3]) -> bool {
        match self.world.get(p) {
            Some((b, m)) if (blocks::is_candle(b) || b == shared::kagami::KAGAMI_ROSOKU) && m & blocks::CANDLE_LIT == 0 && !self.world.wet(p) => {
                self.world.set(p, b, m | blocks::CANDLE_LIT);
                self.sound(p, shared::proto::sound::CANDLE, 1);
                true
            }
            // Le foyer irori eteint se rallume de meme (CampfireBlock.canLight).
            _ => self.light_irori(p),
        }
    }

    /// Mouche les bougies de la case, si elles brulent.
    pub(crate) fn snuff_candle(&mut self, p: [i32; 3]) -> bool {
        match self.world.get(p) {
            Some((b, m)) if (blocks::is_candle(b) || b == shared::kagami::KAGAMI_ROSOKU) && m & blocks::CANDLE_LIT != 0 => {
                self.world.set(p, b, m & !blocks::CANDLE_LIT);
                self.sound(p, shared::proto::sound::CANDLE, 0);
                true
            }
            _ => false,
        }
    }

    /// Le passage d'un feu (son tick planifie).
    pub(crate) fn fire_tick(&mut self, p: [i32; 3], m: u8) {
        if !self.fire_holds(p) {
            self.world.set(p, AIR, 0);
            return;
        }
        // Il gagne le petrole d'a cote : quarante centimetres par seconde.
        for d in [[1, 0], [-1, 0], [0, 1], [0, -1]] {
            let cote = (-2..=1).rev().map(|dy| add(p, [d[0], dy, d[1]])).find(|q| self.world.get(*q).is_some_and(|(b, m)| b == BRUT && lq::hauteur(b, m) > 0.0));
            if let Some(q) = cote.filter(|_| self.rng.d() < 0.68) {
                self.ignite(q);
            }
        }
        let below = self.world.get(add(p, [0, -1, 0])).map_or(AIR, |x| x.0);
        let petrole = below == BRUT;
        let endless = below == blocks::ABYSS_ROCK || petrole;
        let vrai = self.feu_vrai().then(|| self.air_du_feu(p));
        let mut age = m & FEU_AGE;
        if let Some(ici) = vrai.as_ref().filter(|_| !petrole) {
            let Some(a) = self.feu_vit(p, m, ici) else { return };
            age = a;
        } else {
            // La pluie l'eteint : 20 % de chance, plus 3 % par age.
            if !endless && self.rain_near(p) && self.rng.d() < 0.2 + age as f64 * 0.03 {
                self.world.set(p, AIR, 0);
                return;
            }
            // Il vieillit : + 0 ou 1.
            age = if petrole { 0 } else { (age + (self.rng.range(0, 3) / 2) as u8).min(15) };
            // Le foehn, chaud et sec, le fait courir deux fois plus vite.
            let pas = if !petrole && self.temps_en(p[0], p[1], p[2]).foehn > 0.5 { 15 } else { 30 };
            self.world.schedule(p, FIRE, pas + self.rng.range(0, 10) as u64, 0);
            if age != m {
                self.world.set(p, FIRE, age);
            }
        }
        if petrole {
            // (Centimetre par centimetre : le monde ne montre rien de plus fin.)
            let cm = BRULE * 35.0 * DT * self.echelle() * 100.0;
            let cm = cm.trunc() + (self.rng.d() < cm.fract()) as i32 as f64;
            if cm > 0.0 {
                self.world.puiser(add(p, [0, -1, 0]), BRUT, cm / 100.0);
            }
        }
        if !endless && vrai.is_none() {
            if !self.burnable_near(p) {
                let sturdy = self.world.get(add(p, [0, -1, 0])).is_some_and(|(b, m)| blocks::solid(b, m));
                if !sturdy || age > 3 {
                    self.world.set(p, AIR, 0);
                }
                return;
            }
            if age == 15 && self.rng.range(0, 4) == 0 && flame(below).1 == 0 {
                self.world.set(p, AIR, 0);
                return;
            }
        }
        // Loin de tout joueur, le feu brule sans se propager.
        if !self.feu_suivi(p) {
            return;
        }
        // Comment prend et brule un bloc : sa fiche, et ce qu'en font l'air et la saison.
        let prise = |s: &Server, q: [i32; 3]| s.world.get(q).map_or((0, 0.0), |x| (flame(x.0).0 as i32, vrai.as_ref().map_or(1.0, |ici| s.ardeur(q, x, ici))));
        // Il consume ses voisins : 300 sur les cotes, 250 dessus et dessous ; 50 de moins dans les contrees humides
        // (jungles, marais, ile des shiitake, pentes et pics enneiges : INCREASED_FIRE_BURNOUT).
        let humid = vrai.is_none() && self.humid(p);
        for d in FACES {
            let chance = if d[1] != 0 { 250 } else { 300 } - if humid { 50 } else { 0 };
            let ardeur = prise(self, add(p, d)).1;
            self.burn_out(add(p, d), chance, age, ardeur);
        }
        // Il embrase l'air autour de lui, jusqu'a 4 blocs au-dessus.
        let difficulty = if vrai.is_some() { shared::rules::NORMAL } else { self.rules.difficulty } as i32;
        for dx in -1..=1 {
            for dz in -1..=1 {
                for dy in -1..=4 {
                    if dx == 0 && dy == 0 && dz == 0 {
                        continue;
                    }
                    let q = add(p, [dx, dy, dz]);
                    let chance = 100 + if dy > 1 { (dy - 1) * 100 } else { 0 };
                    if !self.world.get(q).is_some_and(|(b, _)| b == AIR) {
                        continue;
                    }
                    let (odds, ardeur) = FACES.iter().map(|f| prise(self, add(q, *f))).max_by(|a, b| (a.0 as f32 * a.1).total_cmp(&(b.0 as f32 * b.1))).unwrap_or((0, 0.0));
                    if odds <= 0 || ardeur <= 0.0 {
                        continue;
                    }
                    // Deux fois moins dans les contrees humides ; jamais la ou il pleut ; sous le vent plus que contre lui.
                    let adjusted = (odds + 40 + difficulty * 7) / (age as i32 + 30) / if humid { 2 } else { 1 };
                    let pousse = vrai.as_ref().map_or(1.0, |ici| Server::pousse(ici, [dx, dy, dz]));
                    let trempe = |s: &Server| vrai.as_ref().map_or_else(|| s.rain_near(q), |ici| s.mouille(q, ici));
                    if adjusted > 0 && self.rng.d() < (adjusted + 1) as f64 / chance as f64 * (ardeur * pousse) as f64 && !trempe(self) {
                        let new_age = (age as i32 + self.rng.range(0, 5) / 4).min(15) as u8;
                        self.place_fire(q, new_age);
                    }
                }
            }
        }
    }

    /// De l'eau jetee sur du petrole qui brule coule dessous et bout : il saute en flammes et prend tout autour.
    pub(crate) fn flambee(&mut self, p: [i32; 3]) {
        let haut = (p[1]..p[1] + 8).find(|y| self.world.get([p[0], *y, p[2]]).is_some_and(|x| x.0 == FIRE));
        let Some(y) = haut.filter(|y| self.world.get([p[0], *y - 1, p[2]]).is_some_and(|x| x.0 == BRUT)) else { return };
        let au = [p[0] as f64 + 0.5, y as f64 + 0.3, p[2] as f64 + 0.5];
        self.puffs("flamme", au, [0.8, 0.9, 0.8], 0.15, 40);
        self.puffs("nuage", au, [0.5, 0.5, 0.5], 0.1, 20);
        self.sound([p[0], y, p[2]], shared::proto::sound::BLOC, shared::proto::sound::BLOC_LAVE_ETEINTE);
        for (dx, dz) in (-2..=2).flat_map(|dx| (-2..=2).map(move |dz| (dx, dz))) {
            if let Some(y) = (y - 2..=y).rev().find(|y| self.world.get([p[0] + dx, *y, p[2] + dz]).is_some_and(|x| x.0 == BRUT)) {
                self.ignite([p[0] + dx, y, p[2] + dz]);
            }
        }
        // A moins de deux metres et demi, on prend feu.
        for c in self.clients.values_mut().filter(|c| c.ready && !c.dead && c.dim == self.dim && Vec3::from(c.pos).distance(Vec3::from(au)) < 2.5) {
            c.set_fire(80);
        }
    }

    /// Une contree ou le feu se consume plus vite (EnvironmentAttributes.INCREASED_FIRE_BURNOUT).
    pub(crate) fn humid(&self, p: [i32; 3]) -> bool {
        use shared::gen::Pays::*;
        shared::terre::jour(self.dim) && matches!(shared::gen::pays_at(self.world.graine(), p[0], p[2]), Jungle | BambooJungle | MushroomFields | Swamp | MangroveSwamp | SnowySlopes | FrozenPeaks | JaggedPeaks)
    }

    /// Le feu ronge le bloc `q` : il part en fumee, ou prend feu ; l'explosif s'amorce.
    fn burn_out(&mut self, q: [i32; 3], chance: i32, age: u8, ardeur: f32) {
        let Some((b, _)) = self.world.get(q) else { return };
        let odds = flame(b).1 as f64 * ardeur as f64;
        if odds <= 0.0 || self.rng.d() * chance as f64 >= odds {
            return;
        }
        // Une buche se consume bien plus lentement qu'une feuille : au temps reel, des minutes par bloc.
        if self.rng.d() >= self.echelle() / shared::temps::lenteur_du_feu(b) {
            return;
        }
        // Gagne par le feu, l'explosif s'amorce de sa meche entiere (FireBlock.checkBurnOut).
        if b == blocks::EXPLOSIVE {
            self.prime(q, 4.0);
            return;
        }
        if self.rng.range(0, age as i32 + 10) < 5 {
            let new_age = (age as i32 + self.rng.range(0, 5) / 4).min(15) as u8;
            self.place_fire(q, new_age);
        } else {
            self.world.set(q, AIR, 0);
        }
    }

    /// La lave allume ce qui brule autour d'elle (son tick au hasard), comme LavaFluid.randomTick.
    pub(crate) fn lava_ignites(&mut self, p: [i32; 3]) {
        if self.feu_vrai() {
            return self.lave_grille(p);
        }
        let tries = self.rng.range(0, 3);
        if tries > 0 {
            let mut q = p;
            for _ in 0..tries {
                q = add(q, [self.rng.range(-1, 2), 1, self.rng.range(-1, 2)]);
                match self.world.get(q) {
                    Some((AIR, _)) => {
                        if self.burnable_near(q) {
                            self.place_fire(q, 0);
                            return;
                        }
                    }
                    Some((b, m)) if blocks::solid(b, m) => return,
                    _ => {}
                }
            }
        } else {
            for _ in 0..3 {
                let q = add(p, [self.rng.range(-1, 2), 0, self.rng.range(-1, 2)]);
                let up = add(q, [0, 1, 0]);
                if self.world.get(up).is_some_and(|(b, _)| b == AIR) && self.world.get(q).is_some_and(|(b, _)| flame(b).0 > 0) {
                    self.place_fire(up, 0);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use shared::blocks::{CANDLE_LIT, ROSOKU, STONE};
    use std::sync::mpsc;

    fn lab() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        srv.world.ensure((0, 0));
        let c = [8, 300, 8];
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([c[0] + dx, c[1], c[2] + dz], STONE, 0);
                for dy in 1..=6 {
                    srv.world.set([c[0] + dx, c[1] + dy, c[2] + dz], AIR, 0);
                }
            }
        }
        srv.world.updates.clear();
        (srv, c)
    }

    /// Les bougies rosoku : une a quatre par case, que le briquet (ou un tir enflamme) allume et que la main vide
    /// mouche ; trois de lumiere par bougie ; cassees, elles se ramassent toutes ; il leur faut un appui.
    #[test]
    fn candles_stack_light_and_snuff() {
        let (mut srv, c) = lab();
        let (tx, rx) = mpsc::channel();
        let mut cl = Client::new(tx, [c[0] as f64 + 0.5, c[1] as f64 + 1.0, c[2] as f64 + 3.5]);
        cl.ready = true;
        cl.on_ground = true;
        srv.clients.insert(1, cl);
        let up = [c[0], c[1] + 1, c[2]];
        let above = [c[0], c[1] + 2, c[2]];
        let blue = shared::dyes::candle(shared::dyes::BLUE);
        let hold = |srv: &mut Server, st: Option<Stack>| {
            let cl = srv.clients.get_mut(&1).unwrap();
            cl.sel = 0;
            cl.inv[0] = st;
        };
        // Une bougie sur le sol, puis trois autres dans la meme case ; la cinquieme n'y entre pas, et ne tient pas
        // sur des bougies.
        hold(&mut srv, Some(Stack::new(blue as shared::items::Id, 8)));
        assert!(srv.place(1, c, up));
        assert_eq!(srv.world.get(up), Some((blue, 0)));
        for n in 1..4u8 {
            assert!(srv.place(1, up, above));
            assert_eq!(srv.world.get(up), Some((blue, n)));
        }
        assert!(!srv.place(1, up, above));
        assert_eq!(srv.world.get(above), Some((AIR, 0)));
        assert_eq!(srv.clients[&1].inv[0].map(|s| s.n), Some(4));
        // Une bougie d'une autre cire ne se mele pas aux bleues.
        hold(&mut srv, Some(Stack::new(ROSOKU as shared::items::Id, 2)));
        srv.world.set(up, blue, 0);
        assert!(!srv.place(1, up, above));
        assert_eq!(srv.world.get(up), Some((blue, 0)));
        srv.world.set(up, blue, 3);
        // Le briquet les allume (et s'use) : trois de lumiere par bougie.
        assert_eq!(blocks::emit(blue, 3), 0);
        hold(&mut srv, Some(Stack::new(items::LIGHTER, 1)));
        let dur = srv.clients[&1].inv[0].unwrap().dur;
        srv.use_item(1, Some((up, above)));
        assert_eq!(srv.world.get(up), Some((blue, 3 | CANDLE_LIT)));
        assert_eq!(blocks::emit(blue, 3 | CANDLE_LIT), 12);
        assert_eq!(srv.clients[&1].inv[0].unwrap().dur, dur - 1);
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::CANDLE, pitch: 1, .. })));
        // Une de plus sur des bougies allumees : elles le restent.
        srv.world.set(up, blue, 1 | CANDLE_LIT);
        hold(&mut srv, Some(Stack::new(blue as shared::items::Id, 1)));
        assert!(srv.place(1, up, above));
        assert_eq!(srv.world.get(up), Some((blue, 2 | CANDLE_LIT)));
        // La main vide les mouche ; eteintes, elle n'y fait rien.
        hold(&mut srv, None);
        srv.use_item(1, Some((up, above)));
        assert_eq!(srv.world.get(up), Some((blue, 2)));
        assert!(rx.try_iter().any(|m| matches!(m, ServerMsg::Sound { kind: shared::proto::sound::CANDLE, pitch: 0, .. })));
        srv.use_item(1, Some((up, above)));
        assert_eq!(srv.world.get(up), Some((blue, 2)));
        // Une fleche de Flamme les rallume.
        let mut bow = Stack::new(items::YUMI, 1);
        bow.ench = shared::ench::Ench::NONE.with(shared::ench::FLAME, 1);
        hold(&mut srv, Some(bow));
        let cl = srv.clients.get_mut(&1).unwrap();
        cl.inv[1] = Some(Stack::new(items::ARROW, 2));
        (cl.yaw, cl.pitch) = (std::f64::consts::PI, -0.36);
        cl.last_hit = std::time::Instant::now() - std::time::Duration::from_secs(2);
        srv.shoot(1, 1.0);
        for _ in 0..20 {
            srv.tick_projs();
        }
        assert_eq!(srv.world.get(up), Some((blue, 2 | CANDLE_LIT)));
        // Cassees, elles rendent autant de bougies.
        srv.drops.clear();
        srv.break_block(up, true);
        let got: u32 = srv.drops.iter().filter(|d| d.stack.id == blue as shared::items::Id).map(|d| d.stack.n as u32).sum();
        assert_eq!(got, 3);
        // Sans appui dessous, elles tombent ; on n'en pose pas en l'air.
        hold(&mut srv, Some(Stack::new(ROSOKU as shared::items::Id, 2)));
        assert!(srv.place(1, c, up));
        srv.drops.clear();
        srv.break_block(c, false);
        assert_eq!(srv.world.get(up), Some((AIR, 0)));
        assert_eq!(srv.drops.iter().filter(|d| d.stack.id == ROSOKU as shared::items::Id).count(), 1);
        let side = [c[0] + 1, c[1], c[2]];
        assert!(!srv.place(1, side, [c[0], c[1], c[2]]), "pas d'appui sous la case");
    }
}

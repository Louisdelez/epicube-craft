//! La neige qui tombe et fond, la glace qui fond, et le kama (le chaudron), comme dans Minecraft 26.3
//! (ServerLevel.tickPrecipitation, SnowLayerBlock, IceBlock, AbstractCauldronBlock, PointedDripstoneBlock) :
//! - pendant une averse, une colonne par chunk une fois sur 16 ticks : la ou il neige, a moins de 10 de
//!   lumiere des blocs, une couche de neige se pose (ou s'epaissit, jusqu'a la regle hauteur_max_neige, 1 par
//!   defaut) ; ce qui est dessous recoit la pluie ou la neige (un kama se remplit : 1 chance sur 20 sous la
//!   pluie, 1 sur 10 sous la neige) ;
//! - la neige en couches fond au tick aleatoire au-dessus de 11 de lumiere des blocs, la glace au-dessus de
//!   10 (elle redevient eau, ou rien a Yomi) ;
//! - la glace cassee sans Toucher de soie laisse de l'eau si quelque chose la portait ;
//! - le kama tient de l'eau (3 niveaux), de la lave (pleine) ou de la neige poudreuse (3 niveaux) : un seau
//!   le remplit ou le vide, un tokkuri y puise un niveau ou y verse sa fiole d'eau ; il eteint qui y entre en
//!   feu (un niveau perdu), la lave y brule ; une stalactite y fait goutter l'eau ou la lave posee au-dessus
//!   de son appui ; la balance lit son niveau.
use super::*;
use shared::blocks::*;
use shared::items::{self, Stack};
use shared::potion as pot;

/// Contenu d'un kama : bits 2 et 3 de la meta ; le niveau est dans les bits 0 et 1 (0 : vide).
pub(crate) const KAMA_WATER: u8 = 0;
pub(crate) const KAMA_LAVA: u8 = 1;
pub(crate) const KAMA_SNOW: u8 = 2;

pub(crate) fn kama_level(m: u8) -> u8 {
    m & 3
}

pub(crate) fn kama_kind(m: u8) -> u8 {
    (m >> 2) & 3
}

pub(crate) fn kama_meta(kind: u8, level: u8) -> u8 {
    if level == 0 {
        0
    } else {
        (kind << 2) | level.min(3)
    }
}

/// Hauteur du contenu dans le kama, en blocs (6 + 3 x niveau seiziemes).
pub(crate) fn kama_surface(m: u8) -> f64 {
    (6.0 + 3.0 * kama_level(m) as f64) / 16.0
}

impl Server {
    /// La neige peut-elle se poser en `p` (SnowLayerBlock.canSurvive) : sur le dessus plein d'un bloc qui arrete
    /// les entites (pas la glace), sur le sable des ames, ou sur une couche de neige pleine.
    pub(crate) fn snow_fits(&self, p: [i32; 3]) -> bool {
        let Some((b, m)) = self.world.get([p[0], p[1] - 1, p[2]]) else { return false };
        match b {
            ICE => false,
            SOUL_SAND => true,
            SNOW_LAYER => m & 7 == 7,
            _ => shape(b) == Shape::Cube && blocks::solid(b, m) || blocks::foliage(b),
        }
    }

    /// Biome.shouldSnow : il neige ici, peu de lumiere des blocs, la case est libre (ou deja de la neige).
    fn should_snow(&self, p: [i32; 3]) -> bool {
        if self.sky_kind(p[0], p[1], p[2]) != crate::meteo::Precip::Snow || self.block_lit(p, 10) {
            return false;
        }
        self.world.get(p).is_some_and(|(b, m)| matches!(b, AIR | SNOW_LAYER) || shared::terre::globe(self.dim) && crate::hiver::plante(b, m)) && self.snow_fits(p)
    }

    /// La pluie ou la neige sur une colonne (une par chunk, une fois sur 16 ticks) : `top` est le plus haut bloc
    /// non vide. Renvoie la case du dessous (celle qui gele, qui recoit la pluie).
    pub(crate) fn precipitate(&mut self, x: i32, top: i32, z: i32, pas: f64) {
        // Une couche de neige n'arrete pas la chute : la case libre est la sienne.
        let on_snow = self.world.get([x, top, z]).is_some_and(|(b, m)| b == SNOW_LAYER || shared::terre::globe(self.dim) && crate::hiver::plante(b, m));
        let (air, below) = if on_snow { ([x, top, z], [x, top - 1, z]) } else { ([x, top + 1, z], [x, top, z]) };
        let tombe = if shared::terre::globe(self.dim) { self.temps_terre(air).pluie } else { self.weather.rain };
        if !tombe {
            return;
        }
        // Sur la Terre, elle s'epaissit tant qu'il neige, jusqu'au metre d'une case.
        let regle = self.game.get(shared::gamerules::MAX_SNOW_HEIGHT).clamp(0, 8) as u8;
        let max = if regle > 0 && shared::terre::globe(self.dim) { 8 } else { regle };
        // Il en passe a travers les branches ; tout, si elles sont nues.
        let nu = shared::terre::globe(self.dim) && self.world.get([x, top, z]).is_some_and(|(b, _)| crate::hiver::nu(b));
        if !nu {
            self.une_couche(air, max, pas, 1.0);
        }
        if shared::terre::globe(self.dim) {
            if let Some(sol) = self.world.pied_de_l_arbre(x, top, z) {
                self.une_couche(sol, max, pas, if nu { 1.0 } else { 0.6 });
            }
        }
        let kind = self.sky_kind(below[0], below[1], below[2]);
        if kind != crate::meteo::Precip::None {
            if let Some((KAMA, m)) = self.world.get(below) {
                self.kama_precipitation(below, m, kind, pas);
            }
        }
    }

    /// La neige monte d'une couche dans cette case, s'il y en tombe ; `part` : ce qui en arrive jusque-la.
    fn une_couche(&mut self, air: [i32; 3], max: u8, pas: f64, part: f64) {
        if max == 0 || !self.should_snow(air) || !self.arrive_en(pas * part, shared::temps::COUCHE_DE_NEIGE) {
            return;
        }
        match self.world.get(air) {
            Some((SNOW_LAYER, m)) if (m & 7) + 1 < max => {
                self.world.set(air, SNOW_LAYER, m + 1);
            }
            Some((SNOW_LAYER, _)) | None => {}
            Some((AIR, _)) => {
                self.world.set(air, SNOW_LAYER, 0);
            }
            // Une petite plante du pays se couche dessous ; elle reparaitra.
            Some((b, m)) => {
                if self.world.plante_sauvage(air, b, m) {
                    self.world.set(air, SNOW_LAYER, crate::hiver::SAISON | crate::hiver::PLANTE);
                }
            }
        }
    }

    /// Un kama sous la pluie (1 chance sur 20) ou la neige (1 sur 10).
    fn kama_precipitation(&mut self, p: [i32; 3], m: u8, kind: crate::meteo::Precip, pas: f64) {
        use crate::meteo::Precip;
        let (want, duree) = match kind {
            Precip::Rain => (KAMA_WATER, shared::temps::MARMITE_SOUS_LA_PLUIE),
            Precip::Snow => (KAMA_SNOW, shared::temps::COUCHE_DE_NEIGE * 2.0),
            Precip::None => return,
        };
        if !self.arrive_en(pas, duree) {
            return;
        }
        let level = kama_level(m);
        if level == 0 {
            self.world.set(p, KAMA, kama_meta(want, 1));
        } else if kama_kind(m) == want && level < 3 {
            self.world.set(p, KAMA, kama_meta(want, level + 1));
        }
    }

    /// Fonte au tick aleatoire : la neige au-dessus de 11 de lumiere des blocs, la glace au-dessus de 10.
    pub(crate) fn tick_melt(&mut self, p: [i32; 3], b: B, m: u8) {
        match b {
            SNOW_LAYER if self.block_lit(p, 12) && self.arrive(shared::temps::FONTE_PRES_DU_FEU) => self.world.decouvrir(p, m),
            ICE if m == 0 && self.block_lit(p, 11) && self.arrive(shared::temps::FONTE_PRES_DU_FEU) => self.melt_ice(p),
            _ => {}
        }
    }

    /// La glace fond : de l'eau, sauf a Yomi ou elle s'evapore.
    pub(crate) fn melt_ice(&mut self, p: [i32; 3]) {
        if shared::terre::chaud(self.dim) {
            self.world.set(p, AIR, 0);
        } else {
            let (e, em) = self.eau_de_fonte(p);
            self.world.set(p, e, em);
        }
    }

    /// Glace cassee a la main (sans Toucher de soie) : de l'eau si un bloc qui arrete les entites ou un liquide
    /// la portait.
    pub(crate) fn ice_broken(&mut self, p: [i32; 3]) {
        if shared::terre::chaud(self.dim) {
            return;
        }
        let (b, m) = self.world.get([p[0], p[1] - 1, p[2]]).unwrap_or((AIR, 0));
        // Cassee sur l'eau d'un lac, elle la decouvre ; ailleurs, elle part en morceaux.
        let _ = (b, m);
        if let (WATER, 0) = self.eau_de_fonte(p) {
            self.world.set(p, WATER, 0);
        }
    }

    /// Clic droit sur un kama avec l'objet tenu. Renvoie vrai s'il s'est passe quelque chose.
    pub(crate) fn kama_use(&mut self, id: u32, p: [i32; 3], m: u8) -> bool {
        let Some(st) = self.clients.get(&id).and_then(|c| c.inv[c.sel]) else { return false };
        let (level, kind) = (kama_level(m), kama_kind(m));
        let water_bottle = st.id == items::POTION && pot::of(&st) == Some(pot::WATER);
        // Une banniere a motifs dans l'eau : le dernier motif s'en va, l'eau baisse d'un niveau
        // (CauldronInteractions.bannerInteraction). La banniere lavee revient dans la main si c'etait la seule.
        if shared::nobori::banner(st.id).is_some() && st.art != 0 && kind == KAMA_WATER && level > 0 {
            let clean = Stack { n: 1, art: shared::nobori::pop(st.art), ..st };
            self.world.set(p, KAMA, kama_meta(KAMA_WATER, level - 1));
            let Some(c) = self.clients.get_mut(&id) else { return true };
            c.inv_dirty = true;
            if c.mode != shared::rules::CREATIVE {
                c.inv[c.sel] = (st.n > 1).then_some(Stack { n: st.n - 1, ..st });
            }
            if c.inv[c.sel].is_none() {
                c.inv[c.sel] = Some(clean);
            } else {
                self.give(id, clean);
            }
            return true;
        }
        // (nouvelle meta, objet rendu a la place d'un de ceux tenus, son)
        let (meta, back, sound) = match st.id {
            items::WATER_BUCKET if level == 0 || kind == KAMA_WATER && level < 3 => (kama_meta(KAMA_WATER, level + 1), Stack::new(items::BUCKET, 1), shared::proto::sound::SPLASH),
            items::LAVA_BUCKET if level == 0 || kind == KAMA_LAVA && level < 3 => (kama_meta(KAMA_LAVA, level + 1), Stack::new(items::BUCKET, 1), shared::proto::sound::SPLASH),
            items::BUCKET if level > 0 && kind == KAMA_WATER => (kama_meta(KAMA_WATER, level - 1), Stack::new(items::WATER_BUCKET, 1), shared::proto::sound::SPLASH),
            items::BUCKET if level > 0 && kind == KAMA_LAVA => (kama_meta(KAMA_LAVA, level - 1), Stack::new(items::LAVA_BUCKET, 1), shared::proto::sound::SPLASH),
            // La neige poudreuse : un kama plein se vide dans un seau, un seau de konayuki remplit un kama vide.
            items::BUCKET if level == 3 && kind == KAMA_SNOW => (0, Stack::new(shared::kori::KONAYUKI_BUCKET, 1), shared::proto::sound::SPLASH),
            shared::kori::KONAYUKI_BUCKET if level == 0 => (kama_meta(KAMA_SNOW, 3), Stack::new(items::BUCKET, 1), shared::proto::sound::SPLASH),
            items::TOKKURI if level > 0 && kind == KAMA_WATER => (kama_meta(KAMA_WATER, level - 1), pot::stack(items::POTION, pot::WATER), shared::proto::sound::SPLASH),
            _ if water_bottle && (level == 0 || (kind == KAMA_WATER && level < 3)) => (kama_meta(KAMA_WATER, level + 1), Stack::new(items::TOKKURI, 1), shared::proto::sound::SPLASH),
            _ => return false,
        };
        self.world.set(p, KAMA, meta);
        self.sound(p, sound, 0);
        let Some(c) = self.clients.get_mut(&id) else { return true };
        c.inv_dirty = true;
        if c.mode == shared::rules::CREATIVE {
            // En creatif, l'objet tenu reste ; ce qu'on puise s'ajoute au sac s'il n'y est pas.
            if items::count(&c.inv, back.id) == 0 {
                let _ = items::add_to(&mut c.inv, back);
            }
            return true;
        }
        if st.n > 1 {
            c.inv[c.sel] = Some(Stack { n: st.n - 1, ..st });
            self.give(id, back);
        } else {
            let mut held = back;
            held.dur = if back.id == items::POTION { back.dur } else { items::max_dur(back.id) };
            c.inv[c.sel] = Some(held);
        }
        true
    }

    /// Une concretion qui pend, au tick aleatoire (PointedDripstoneBlock.randomTick), si c'est le haut de sa
    /// colonne : l'eau (ou la lave) source posee au-dessus de sa racine goutte dans le kama qui est sous sa pointe,
    /// a 11 blocs au plus (17,6 % des ticks pour l'eau, 5,9 % pour la lave), apres 50 ticks plus la hauteur de la
    /// chute ; la boue au-dessus de sa racine seche en argile. Puis elle pousse parfois (voir `shonyu`).
    pub(crate) fn tick_stalactite(&mut self, p: [i32; 3], m: u8) {
        use shared::{shonyu, temps as vrai};
        if !shonyu::down(m) || shonyu::pointed(self.world.get([p[0], p[1] + 1, p[2]]).unwrap_or((AIR, 0)), true) {
            return;
        }
        // La boue s'egoutte, l'eau ou la lave tombe dans la marmite : le plus souvent, rien encore.
        let (boue, eau, lave) = (self.arrive(vrai::BOUE), self.arrive(vrai::GOUTTE), self.arrive(vrai::GOUTTE_DE_LAVE));
        if !(boue || eau || lave) {
            return self.shonyu_grow(p);
        }
        let yomi = shared::terre::chaud(self.dim);
        let drip = shonyu::dripping(p, yomi, |q| self.world.get(q).unwrap_or((AIR, 0)));
        if let Some((src, fluid)) = drip {
            if self.world.get(src).is_some_and(|x| x.0 == blocks::DORO) {
                if boue {
                    self.world.set(src, blocks::NENDO, 0);
                }
            } else if !(if fluid == WATER { eau } else { lave }) {
            } else if let Some(t) = shonyu::tip(p, true, shonyu::MAX_DRIP, false, |q| self.world.get(q).unwrap_or((AIR, 0))) {
                for d in 1..=11 {
                    let q = [t[0], t[1] - d, t[2]];
                    match self.world.get(q) {
                        Some((AIR, _)) => continue,
                        Some((KAMA, km)) if self.kama_accepts(km, fluid) => {
                            self.world.schedule(q, KAMA, 50 + d as u64, 0);
                            break;
                        }
                        _ => break,
                    }
                }
            }
        }
        self.shonyu_grow(p);
    }

    fn kama_accepts(&self, m: u8, fluid: B) -> bool {
        let level = kama_level(m);
        match fluid {
            WATER => level == 0 || (kama_kind(m) == KAMA_WATER && level < 3),
            LAVA => level == 0 || (kama_kind(m) == KAMA_LAVA && level < 3),
            _ => false,
        }
    }

    /// La goutte arrive (tick planifie du kama) : si la stalactite goutte toujours, le kama gagne un niveau
    /// d'eau, ou se remplit de lave.
    pub(crate) fn kama_drip(&mut self, p: [i32; 3]) {
        let Some((KAMA, m)) = self.world.get(p) else { return };
        for d in 1..=11 {
            let q = [p[0], p[1] + d, p[2]];
            match self.world.get(q) {
                Some((AIR, _)) => continue,
                Some((STALACTITE, sm)) if shared::shonyu::down(sm) => {
                    let yomi = shared::terre::chaud(self.dim);
                    let Some((_, fluid)) = shared::shonyu::dripping(q, yomi, |r| self.world.get(r).unwrap_or((AIR, 0))) else { return };
                    if !self.kama_accepts(m, fluid) {
                        return;
                    }
                    let meta = if fluid == WATER { kama_meta(KAMA_WATER, kama_level(m) + 1) } else { kama_meta(KAMA_LAVA, kama_level(m) + 1) };
                    self.world.set(p, KAMA, meta);
                    let goutte = if fluid == WATER { shared::proto::sound::BLOC_GOUTTE_EAU_KAMA } else { shared::proto::sound::BLOC_GOUTTE_LAVE_KAMA };
                    self.sound(p, shared::proto::sound::BLOC, goutte);
                    return;
                }
                _ => return,
            }
        }
    }

    /// Les pieds dans le contenu d'un kama (`pos` aux pieds) : (eau ou neige, lave), et la case.
    pub(crate) fn in_kama(&self, pos: Vec3) -> Option<([i32; 3], u8)> {
        let c = [pos.x.floor() as i32, pos.y.floor() as i32, pos.z.floor() as i32];
        let (b, m) = self.world.get(c)?;
        if b != KAMA || kama_level(m) == 0 {
            return None;
        }
        let (fx, fz) = (pos.x - c[0] as f64, pos.z - c[2] as f64);
        let inside = (0.125..=0.875).contains(&fx) && (0.125..=0.875).contains(&fz);
        (inside && pos.y - (c[1] as f64) < kama_surface(m)).then_some((c, m))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    /// Une colonne ou il neige a la hauteur `y`.
    fn snowy(seed: shared::gen::Seed, y: i32) -> (i32, i32) {
        for r in 0..400 {
            for (x, z) in [(r * 16, 0), (0, r * 16), (-r * 16, 0), (0, -r * 16), (r * 16, r * 16), (-r * 16, r * 16)] {
                let (x, z) = (x + 8, z + 8);
                if shared::gen::precip_at(seed, x, y, z) == 2 {
                    return (x, z);
                }
            }
        }
        panic!("pas de neige");
    }

    /// Un sol de pierre a y = 300 autour de (x, z), l'air au-dessus ; il est midi, sans averse.
    fn lab_at(x: i32, z: i32) -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        let key = (x.div_euclid(16), z.div_euclid(16));
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((key.0 + dx, key.1 + dz));
            }
        }
        for dz in -6..=6 {
            for dx in -6..=6 {
                srv.world.set([x + dx, 300, z + dz], STONE, 0);
                for y in 301..330 {
                    srv.world.set([x + dx, y, z + dz], AIR, 0);
                }
            }
        }
        srv.time = 0.25;
        srv.weather = crate::meteo::Weather::default();
        srv.world.updates.clear();
        (srv, [x, 301, z])
    }

    fn get(srv: &Server, p: [i32; 3]) -> (B, u8) {
        srv.world.get(p).unwrap()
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
    fn snow_falls_piles_up_and_melts() {
        let (x, z) = snowy(Server::new(7, None).world.graine(), 301);
        let (mut srv, c) = lab_at(x, z);
        srv.temps.hasard = Some(1e9);
        assert_eq!(srv.sky_kind(x, 301, z), crate::meteo::Precip::Snow);
        // Sans averse, rien ne tombe.
        srv.precipitate(x, 300, z, 1e9);
        assert_eq!(get(&srv, c).0, AIR);
        srv.weather.rain = true;
        srv.precipitate(x, 300, z, 1e9);
        assert_eq!(get(&srv, c), (SNOW_LAYER, 0), "une couche se pose");
        srv.precipitate(x, 301, z, 1e9);
        assert_eq!(get(&srv, c), (SNOW_LAYER, 0), "la regle (1 par defaut) l'arrete la");
        srv.game.set(shared::gamerules::MAX_SNOW_HEIGHT, "3").unwrap();
        for _ in 0..5 {
            srv.precipitate(x, 301, z, 1e9);
        }
        assert_eq!(get(&srv, c), (SNOW_LAYER, 2), "trois couches au plus");
        // Une lanterne a cote (13 de lumiere des blocs) : la neige ne se pose pas, et celle qui est la fond.
        let (lamp, near, far) = ([x + 3, 301, z], [x + 2, 301, z], [x, 301, z + 3]);
        srv.world.set(lamp, TORCH, 0);
        srv.precipitate(near[0], 300, near[2], 1e9);
        assert_eq!(get(&srv, near).0, AIR);
        srv.world.set(near, SNOW_LAYER, 0);
        srv.tick_melt(near, SNOW_LAYER, 0);
        assert_eq!(get(&srv, near).0, AIR, "13 > 11 : elle fond");
        srv.world.set(far, SNOW_LAYER, 0);
        srv.tick_melt(far, SNOW_LAYER, 0);
        assert_eq!(get(&srv, far).0, SNOW_LAYER, "loin de la lanterne, elle reste");
        // Sur la glace, pas de neige ; sans appui, elle disparait.
        assert!(!srv.snow_fits([x - 3, 302, z]) || get(&srv, [x - 3, 301, z]).0 != ICE);
        srv.world.set([x - 3, 301, z], ICE, 0);
        assert!(!srv.snow_fits([x - 3, 302, z]));
        // Les volumes : une couche ne retient rien, trois retiennent deux huitiemes.
        assert!(blocks::boxes(SNOW_LAYER, 0, true, |_, _| AIR).is_empty());
        assert_eq!(blocks::boxes(SNOW_LAYER, 2, true, |_, _| AIR)[0][4], 0.25);
        assert_eq!(blocks::boxes(SNOW_LAYER, 2, false, |_, _| AIR)[0][4], 0.375);
    }

    #[test]
    fn ice_melts_in_the_light_and_leaves_water() {
        let (mut srv, c) = lab_at(8, 8);
        srv.temps.hasard = Some(1e9);
        let (lamp, near, far) = ([c[0] - 4, c[1], c[2]], [c[0] - 2, c[1], c[2]], [c[0], c[1], c[2]]);
        srv.world.set(lamp, TORCH, 0);
        srv.world.set(near, ICE, 0);
        srv.world.set(far, ICE, 0);
        srv.tick_melt(near, ICE, 0);
        let (b, m) = get(&srv, near);
        assert!(b == WATER && (shared::liquide::hauteur(b, m) - 0.92).abs() < 0.01, "la glace fond : neuf cent vingt litres");
        srv.tick_melt(far, ICE, 0);
        assert_eq!(get(&srv, far).0, ICE, "10 : elle tient");
        // Cassee au sec, elle part en morceaux, sans une goutte.
        srv.world.set(far, AIR, 0);
        srv.ice_broken(far);
        assert_eq!(get(&srv, far).0, AIR);
    }

    #[test]
    fn kama_buckets_bottles_and_comparator() {
        let (mut srv, c) = lab_at(8, 8);
        srv.world.set(c, KAMA, 0);
        let _rx = player(&mut srv, [c[0] as f64 + 1.5, c[1] as f64, c[2] as f64 + 0.5], Some(Stack::new(items::WATER_BUCKET, 1)));
        let held = |srv: &Server| srv.clients[&1].inv[0];
        // Le chaudron tient trois seaux.
        for k in 1..=3 {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
            assert!(srv.kama_use(1, c, get(&srv, c).1));
            assert_eq!(get(&srv, c).1, kama_meta(KAMA_WATER, k));
            assert_eq!(held(&srv).map(|s| s.id), Some(items::BUCKET));
        }
        assert_eq!(kama_level(get(&srv, c).1), 3);
        // Un tokkuri y puise un niveau : une fiole d'eau.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::TOKKURI, 2));
        assert!(srv.kama_use(1, c, get(&srv, c).1));
        assert_eq!(kama_level(get(&srv, c).1), 2);
        assert_eq!(held(&srv).map(|s| (s.id, s.n)), Some((items::TOKKURI, 1)));
        let bottle = srv.clients[&1].inv.iter().flatten().find(|s| s.id == items::POTION).copied().expect("une fiole d'eau");
        assert_eq!(pot::of(&bottle), Some(pot::WATER));
        // La fiole reversee : un niveau de plus, le tokkuri vide reste.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(bottle);
        assert!(srv.kama_use(1, c, get(&srv, c).1));
        assert_eq!(kama_level(get(&srv, c).1), 3);
        assert_eq!(held(&srv).map(|s| s.id), Some(items::TOKKURI));
        // Le seau vide reprend dix litres, trois fois.
        for k in [2, 1, 0] {
            srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::BUCKET, 1));
            assert!(srv.kama_use(1, c, get(&srv, c).1));
            assert_eq!(kama_level(get(&srv, c).1), k);
            assert_eq!(held(&srv).map(|s| s.id), Some(items::WATER_BUCKET));
        }
        assert_eq!(get(&srv, c), (KAMA, 0));
        // La lave : seulement dans un kama vide, et il eclaire.
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::LAVA_BUCKET, 1));
        assert!(srv.kama_use(1, c, 0));
        assert_eq!(get(&srv, c).1, kama_meta(KAMA_LAVA, 1));
        assert!(blocks::emit(KAMA, get(&srv, c).1) > 7);
        srv.clients.get_mut(&1).unwrap().inv[0] = Some(Stack::new(items::WATER_BUCKET, 1));
        assert!(!srv.kama_use(1, c, get(&srv, c).1), "l'eau ne prend pas la place de la lave");
    }

    #[test]
    fn rain_snow_and_stalactites_fill_the_kama() {
        use crate::meteo::Precip;
        // Un vingtieme de ce que met un cran.
        let pas = shared::temps::MARMITE_SOUS_LA_PLUIE / 20.0;
        let (mut srv, c) = lab_at(8, 8);
        srv.world.set(c, KAMA, 0);
        let mut ticks = 0;
        while kama_level(get(&srv, c).1) < 3 {
            srv.kama_precipitation(c, get(&srv, c).1, Precip::Rain, pas);
            ticks += 1;
        }
        assert_eq!(kama_kind(get(&srv, c).1), KAMA_WATER);
        assert!((20..200).contains(&ticks), "1 chance sur 20 par passage : {ticks}");
        srv.kama_precipitation(c, get(&srv, c).1, Precip::Snow, pas);
        assert_eq!(kama_kind(get(&srv, c).1), KAMA_WATER, "la neige ne se mele pas a l'eau");
        srv.world.set(c, KAMA, 0);
        while get(&srv, c).1 == 0 {
            srv.kama_precipitation(c, 0, Precip::Snow, pas);
        }
        assert_eq!(get(&srv, c).1, kama_meta(KAMA_SNOW, 1), "neige poudreuse");

        // Une stalactite sous une dalle portant de l'eau source fait goutter l'eau dans le kama.
        let (mut srv, c) = lab_at(8, 8);
        srv.world.set(c, KAMA, 0);
        srv.world.set([c[0], c[1] + 9, c[2]], STONE, 0);
        srv.world.set([c[0], c[1] + 8, c[2]], STALACTITE, 1);
        for d in shared::signal::DIRS4 {
            srv.world.set([c[0] + d[0], c[1] + 10, c[2] + d[2]], STONE, 0);
        }
        srv.world.set([c[0], c[1] + 10, c[2]], WATER, 0);
        srv.temps.hasard = Some(5.0 * shared::temps::JOUR);
        for _ in 0..200 {
            srv.tick_stalactite([c[0], c[1] + 8, c[2]], 1);
        }
        srv.run_updates(70);
        assert_eq!(get(&srv, c).1, kama_meta(KAMA_WATER, 1), "une goutte : un niveau");
        // La lave remplit d'un coup un kama vide.
        let (mut srv, c) = lab_at(8, 8);
        srv.world.set(c, KAMA, 0);
        srv.world.set([c[0], c[1] + 9, c[2]], STONE, 0);
        srv.world.set([c[0], c[1] + 8, c[2]], STALACTITE, 1);
        for d in shared::signal::DIRS4 {
            srv.world.set([c[0] + d[0], c[1] + 10, c[2] + d[2]], STONE, 0);
        }
        srv.world.set([c[0], c[1] + 10, c[2]], LAVA, 0);
        srv.temps.hasard = Some(5.0 * shared::temps::JOUR);
        for _ in 0..400 {
            srv.tick_stalactite([c[0], c[1] + 8, c[2]], 1);
        }
        srv.run_updates(70);
        let m = get(&srv, c).1;
        assert!(kama_kind(m) == KAMA_LAVA && kama_level(m) >= 1, "goutte a goutte : {m}");
    }

    #[test]
    fn kama_douses_and_burns() {
        let (mut srv, c) = lab_at(8, 8);
        srv.world.set(c, KAMA, kama_meta(KAMA_WATER, 3));
        let _rx = player(&mut srv, [c[0] as f64 + 0.5, c[1] as f64 + 0.25, c[2] as f64 + 0.5], None);
        srv.clients.get_mut(&1).unwrap().fire = 100;
        srv.tick_survival();
        assert_eq!(srv.clients[&1].fire, 0, "l'eau l'eteint");
        assert_eq!(kama_level(get(&srv, c).1), 2, "un niveau de moins");
        srv.world.set(c, KAMA, kama_meta(KAMA_LAVA, 3));
        srv.tick_survival();
        assert!(srv.clients[&1].hp < 20.0 && srv.clients[&1].fire > 0, "la lave brule");
    }
}

//! La lumiere, comme le moteur de Minecraft (LightEngine) : chaque case a une lumiere du ciel et une lumiere
//! des blocs, de 0 a 15.
//! - la lumiere des blocs part de ce qui brille (lanterne 14, lave 15...) et perd un cran par case, ou plus
//!   a travers ce qui l'attenue (`damp`) ; un bloc plein l'arrete ;
//! - la lumiere du ciel vaut 15 a ciel ouvert, descend sans faiblir a travers l'air et le verre, perd un cran
//!   par bloc d'eau, de glace ou de feuillage, puis s'etend sur les cotes comme celle des blocs ;
//! - Yomi et Takamagahara n'ont pas de ciel ;
//! - l'heure et la pluie assombrissent le ciel (`sky_darken`, de 0 a 11) pour ce qui en tient compte (les
//!   pousses, l'herbe qui s'etend), pas pour les cultures.
//!
//! Le serveur ne garde pas de carte de lumiere : il la calcule a la demande autour d'un point, sans chercher
//! plus loin que ce qui peut encore compter.
use super::*;
use shared::blocks::*;
use shared::chunk::H;
use shared::signal::DIRS6;

/// Ce qu'un bloc retire a la lumiere qui le traverse (getLightBlock) : tout pour un bloc plein, un cran pour
/// l'eau, la glace, les feuillages, la toile, les blocs collants et le cactus, rien sinon.
pub(crate) fn damp(b: B) -> u8 {
    match b {
        WATER | ICE | COBWEB | MOCHI_BLOCK | MIZUAME_BLOCK | CACTUS | shared::kori::KONAYUKI => 1,
        _ if blocks::foliage(b) => 1,
        _ if blocks::opacity(b) >= 15 => 15,
        _ => 0,
    }
}

/// La grille de `light_levels`, gardee par fil.
#[derive(Default)]
struct Grid {
    stamp: Vec<u32>,
    cost: Vec<u8>,
    buckets: Vec<Vec<[i32; 3]>>,
    gen: u32,
    /// Par colonne (31 x 31), ce qu'on sait deja du ciel pendant l'appel : de `clear` au haut du ciel, rien n'attenue
    /// (15) ; a `block` il y a un bloc opaque (0 en dessous).
    col_stamp: Vec<u32>,
    col: Vec<(i32, i32)>,
}

/// Les chunks lus par un calcul de lumiere : le dernier est garde sous la main.
struct Lecteur<'a> {
    world: &'a crate::world::World,
    last: Option<((i32, i32), Option<&'a crate::world::SChunk>)>,
}

impl<'a> Lecteur<'a> {
    fn chunk(&mut self, x: i32, z: i32) -> Option<&'a crate::world::SChunk> {
        let key = (x.div_euclid(16), z.div_euclid(16));
        match self.last {
            Some((k, c)) if k == key => c,
            _ => {
                let c = self.world.chunks.get(&key);
                self.last = Some((key, c));
                c
            }
        }
    }

    fn get(&mut self, p: [i32; 3]) -> Option<(B, u8)> {
        let c = self.chunk(p[0], p[2])?;
        let i = c.c.i((p[0] & 15) as usize, p[1], (p[2] & 15) as usize)?;
        Some((c.c.b[i], c.c.m[i]))
    }
}

/// Lot C3 du plan de la Terre : au-dessus de quelle couche la colonne (x, z) est en plein ciel. Un pays : le haut du
/// monde (384) ; un monde cubique : juste au-dessus de son toit (voir `cubes`), ou du haut de ses cubes charges.
fn haut_du_ciel(w: &crate::world::World, ch: &crate::world::SChunk, x: i32, z: i32) -> i32 {
    if !w.cubique {
        return H as i32;
    }
    match w.cubes.toits.get(&(x.div_euclid(16), z.div_euclid(16))) {
        Some(t) => t[((z & 15) * 16 + (x & 15)) as usize].saturating_add(1),
        None => ch.c.y1(),
    }
}

/// Le bloc qui retient la lumiere en (x, y, z) de la colonne : l'air si son cube n'est pas charge.
#[inline]
fn bloc_ici(ch: &crate::world::SChunk, x: usize, y: i32, z: usize) -> B {
    ch.c.at(x, y, z).map_or(AIR, |b| b.0)
}

/// La couche `y` commence-t-elle un cube tout d'air (a sauter d'un coup) ?
#[inline]
fn cube_d_air(ch: &crate::world::SChunk, y: i32) -> bool {
    y.rem_euclid(16) == 0 && (!ch.c.a_le_cube(y.div_euclid(16)) || ch.c.b.uniform((y.div_euclid(16) - ch.c.bas) as usize) == Some(AIR))
}

impl Server {
    /// Lumiere du ciel qui tombe tout droit sur `p` : 15 a ciel ouvert, un cran de moins par case d'eau, de
    /// glace ou de feuillage (celle de `p` comprise), rien sous un bloc plein.
    pub(crate) fn sky_straight(&self, p: [i32; 3]) -> u8 {
        if !shared::terre::jour(self.dim) || (p[1] < 0 && !self.world.cubique) {
            return 0;
        }
        let Some(ch) = self.world.chunks.get(&(p[0].div_euclid(16), p[2].div_euclid(16))) else { return 0 };
        let haut = haut_du_ciel(&self.world, ch, p[0], p[2]);
        if p[1] >= haut {
            return 15;
        }
        let (x, z) = ((p[0] & 15) as usize, (p[2] & 15) as usize);
        let mut v = 15u8;
        let mut y = p[1];
        while y < haut {
            // n° 120 : une tranche toute d'air ne retient rien : sautee d'un coup.
            if cube_d_air(ch, y) {
                y += 16;
                continue;
            }
            let d = damp(bloc_ici(ch, x, y, z));
            y += 1;
            if d >= 15 {
                return 0;
            }
            v = v.saturating_sub(d);
            if v == 0 {
                return 0;
            }
        }
        v
    }

    /// (ciel, blocs) en `p`. On ne cherche pas plus loin que ce qui pourrait encore atteindre `need`, et l'on
    /// s'arrete des qu'on l'atteint (`need` = 0 : la valeur exacte). Sans `sky`, le ciel n'est pas calcule.
    pub(crate) fn light_levels(&self, p: [i32; 3], sky: bool, need: u8) -> (u8, u8) {
        // n° 120 : la grille de 31 x 31 x 31 et les files sont reprises d'un appel a l'autre (l'herbe, au tick au
        // hasard, en demande deux par bloc) : une case ne vaut que si elle porte le numero de l'appel en cours.
        thread_local! {
            static GRID: std::cell::RefCell<Grid> = std::cell::RefCell::new(Grid::default());
        }
        GRID.with(|g| match g.try_borrow_mut() {
            Ok(mut g) => self.light_levels_in(&mut g, p, sky, need),
            Err(_) => self.light_levels_in(&mut Grid::default(), p, sky, need),
        })
    }

    fn light_levels_in(&self, g: &mut Grid, p: [i32; 3], sky: bool, need: u8) -> (u8, u8) {
        let mut rd = Lecteur { world: &self.world, last: None };
        let sky_dim = shared::terre::jour(self.dim);
        let mut best_blk = rd.get(p).map_or(0, |(b, m)| blocks::emit(b, m));
        let reach = 15 - need.min(15) as usize;
        // File par cout (0 a 15) : chaque case n'y est gardee qu'a son meilleur cout, dans une grille locale de
        // 31 x 31 x 31 autour de `p` (rien ne compte plus loin que 15 pas).
        const SIDE: usize = 31;
        let slot = |c: [i32; 3]| -> usize { ((c[0] - p[0] + 15) as usize * SIDE + (c[1] - p[1] + 15) as usize) * SIDE + (c[2] - p[2] + 15) as usize };
        if g.stamp.is_empty() {
            g.stamp = vec![0; SIDE * SIDE * SIDE];
            g.cost = vec![u8::MAX; SIDE * SIDE * SIDE];
            g.buckets = vec![Vec::new(); 16];
        }
        g.gen = g.gen.wrapping_add(1);
        if g.gen == 0 {
            g.stamp.fill(0);
            g.gen = 1;
        }
        for b in &mut g.buckets {
            b.clear();
        }
        if g.col_stamp.is_empty() {
            g.col_stamp = vec![0; SIDE * SIDE];
            g.col = vec![(0, 0); SIDE * SIDE];
        }
        let Grid { stamp, cost, buckets, gen, col_stamp, col } = g;
        let gen = *gen;
        // La lumiere du ciel tombee tout droit en `c` (comme `sky_straight`), en s'aidant de ce qu'on sait deja de sa
        // colonne.
        let cubique = self.world.cubique;
        let mut straight = |rd: &mut Lecteur, c: [i32; 3]| -> u8 {
            if !sky_dim || (c[1] < 0 && !cubique) {
                return 0;
            }
            let Some(ch) = rd.chunk(c[0], c[2]) else { return 0 };
            let haut = haut_du_ciel(rd.world, ch, c[0], c[2]);
            if c[1] >= haut {
                return 15;
            }
            let k = (c[0] - p[0] + 15) as usize * SIDE + (c[2] - p[2] + 15) as usize;
            if col_stamp[k] != gen {
                col_stamp[k] = gen;
                col[k] = (haut, i32::MIN);
            }
            let (clear, block) = col[k];
            let y0 = c[1];
            if y0 >= clear {
                return 15;
            }
            if y0 <= block {
                return 0;
            }
            let (x, z) = ((c[0] & 15) as usize, (c[2] & 15) as usize);
            let mut v = 15u8;
            let mut dimmed = false;
            let mut y = c[1];
            while y < clear {
                if cube_d_air(ch, y) {
                    y += 16;
                    continue;
                }
                let d = damp(bloc_ici(ch, x, y, z));
                if d >= 15 {
                    col[k].1 = col[k].1.max(y);
                    return 0;
                }
                if d > 0 {
                    dimmed = true;
                }
                v = v.saturating_sub(d);
                if v == 0 {
                    return 0;
                }
                y += 1;
            }
            if !dimmed {
                col[k].0 = y0;
            }
            v
        };
        let mut best_sky = if sky { straight(&mut rd, p) } else { 0 };
        let cost_of = |stamp: &[u32], cost: &[u8], k: usize| if stamp[k] == gen { cost[k] } else { u8::MAX };
        let k0 = slot(p);
        stamp[k0] = gen;
        cost[k0] = 0;
        buckets[0].push(p);
        for d in 0..=reach.min(15) {
            let cap = 15 - d as u8;
            if (!sky || best_sky >= cap) && best_blk >= cap {
                break;
            }
            if need > 0 && best_sky.max(best_blk) >= need {
                break;
            }
            let list = std::mem::take(&mut buckets[d]);
            for &c in &list {
                if cost_of(stamp, cost, slot(c)) != d as u8 {
                    continue;
                }
                let Some((b, m)) = rd.get(c) else { continue };
                let dc = damp(b);
                if d > 0 {
                    best_blk = best_blk.max(blocks::emit(b, m).saturating_sub(d as u8));
                    if sky && dc < 15 && best_sky < cap {
                        best_sky = best_sky.max(straight(&mut rd, c).saturating_sub(d as u8));
                    }
                    if dc >= 15 {
                        continue;
                    }
                }
                // Sortir d'une case coute ce qu'elle attenue (un cran au moins) ; la case de depart compte pour
                // de l'air, sa propre attenuation est deja dans ce qu'on lui demande.
                let nd = d + if d == 0 { 1 } else { dc.max(1) as usize };
                if nd > reach {
                    continue;
                }
                for dir in DIRS6 {
                    let n = [c[0] + dir[0], c[1] + dir[1], c[2] + dir[2]];
                    if !cubique && (n[1] < 0 || n[1] >= H as i32) {
                        continue;
                    }
                    let k = slot(n);
                    if cost_of(stamp, cost, k) as usize <= nd {
                        continue;
                    }
                    stamp[k] = gen;
                    cost[k] = nd as u8;
                    buckets[nd].push(n);
                }
            }
            buckets[d] = list;
        }
        (best_sky, best_blk)
    }

    /// La lumiere brute (getRawBrightness, sans l'heure) atteint-elle `need` en `p` ?
    pub(crate) fn bright(&self, p: [i32; 3], need: u8) -> bool {
        let (s, b) = self.light_levels(p, true, need);
        s.max(b) >= need
    }

    /// La lumiere des blocs seule atteint-elle `need` en `p` ?
    pub(crate) fn block_lit(&self, p: [i32; 3], need: u8) -> bool {
        self.light_levels(p, false, need).1 >= need
    }

    /// La lumiere de l'instant (getMaxLocalRawBrightness : le ciel assombri par l'heure et la pluie) atteint-elle
    /// `need` en `p` ?
    pub(crate) fn bright_now(&self, p: [i32; 3], need: u8) -> bool {
        let want = need + self.sky_darken_en(p);
        // n° 120 : a ciel ouvert (l'herbe au soleil, le cas courant), le ciel tombe tout droit suffit : la lumiere
        // des blocs n'est pas cherchee (meme reponse, dans l'autre ordre).
        if want <= 15 && self.sky_straight(p) >= want {
            return true;
        }
        if self.block_lit(p, need) {
            return true;
        }
        want <= 15 && self.light_levels(p, true, want).0 >= want
    }

    /// Assombrissement du ciel (Level.updateSkyBrightness) : 0 en plein jour, 11 au coeur de la nuit, un peu
    /// plus sous la pluie et l'orage.
    /// L'angle du soleil, en radians (Level.getSunAngle) : 0 a midi... comme le tick 0 de Minecraft au lever.
    pub(crate) fn sun_angle(&self) -> f64 {
        use std::f64::consts::{PI, TAU};
        // Notre jour commence au lever du soleil, comme le tick 0 de Minecraft.
        let d0 = (self.time.rem_euclid(1.0) - 0.25).rem_euclid(1.0);
        let d1 = 0.5 - (d0 * PI).cos() / 2.0;
        (d0 * 2.0 + d1) / 3.0 * TAU
    }

    /// Le soleil et la lune de la Terre, en ce moment (le monde actif est la Terre).
    pub(crate) fn ciel_terre(&self) -> shared::planete::astres::Ciel {
        shared::planete::astres::maintenant(self.day, self.time)
    }

    /// La hauteur du soleil sur l'horizon de ce lieu (son sinus) : sur la Terre, chaque lieu a la sienne.
    pub(crate) fn soleil_en(&self, p: [i32; 3]) -> f64 {
        if shared::terre::globe(self.dim) {
            self.ciel_terre().hauteur(shared::planete::globe::direction(p[0] as f64 + 0.5, p[2] as f64 + 0.5))
        } else {
            self.sun_angle().cos()
        }
    }

    /// L'assombrissement du ciel en ce lieu : `sky_darken`, avec le soleil et le temps d'ici sur la Terre.
    pub(crate) fn sky_darken_en(&self, p: [i32; 3]) -> u8 {
        if !shared::terre::globe(self.dim) {
            return self.sky_darken();
        }
        let t = self.temps_terre(p);
        let d2 = 0.5 + 2.0 * self.soleil_en(p).clamp(-0.25, 0.25);
        let voile = (1.0 - t.pluie as u8 as f64 * 5.0 / 16.0) * (1.0 - (t.pluie && t.orage) as u8 as f64 * 5.0 / 16.0);
        ((1.0 - d2 * voile) * 11.0) as u8
    }

    pub(crate) fn sky_darken(&self) -> u8 {
        if !shared::terre::jour(self.dim) {
            return 0;
        }
        use std::f64::consts::TAU;
        let angle = self.sun_angle() / TAU;
        let rain = if self.weather.rain { 1.0 } else { 0.0 };
        let thunder = if self.weather.rain && self.weather.thunder { 1.0 } else { 0.0 };
        let d2 = 0.5 + 2.0 * (angle * TAU).cos().clamp(-0.25, 0.25);
        ((1.0 - d2 * (1.0 - rain * 5.0 / 16.0) * (1.0 - thunder * 5.0 / 16.0)) * 11.0) as u8
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Server {
        /// La lumiere calculee comme avant le n° 120 (sans grille gardee ni memoire des colonnes).
        fn light_levels_ancien(&self, p: [i32; 3], sky: bool, need: u8) -> (u8, u8) {
            let mut best_sky = if sky { self.sky_straight(p) } else { 0 };
            let mut best_blk = self.world.get(p).map_or(0, |(b, m)| blocks::emit(b, m));
            let reach = 15 - need.min(15) as usize;
            // File par cout (0 a 15) : chaque case n'y est gardee qu'a son meilleur cout, dans une grille locale de
            // 31 x 31 x 31 autour de `p` (rien ne compte plus loin que 15 pas).
            const SIDE: usize = 31;
            let slot = |c: [i32; 3]| -> usize { ((c[0] - p[0] + 15) as usize * SIDE + (c[1] - p[1] + 15) as usize) * SIDE + (c[2] - p[2] + 15) as usize };
            let mut cost = vec![u8::MAX; SIDE * SIDE * SIDE];
            let mut buckets: Vec<Vec<[i32; 3]>> = vec![Vec::new(); 16];
            cost[slot(p)] = 0;
            buckets[0].push(p);
            for d in 0..=reach.min(15) {
                let cap = 15 - d as u8;
                if (!sky || best_sky >= cap) && best_blk >= cap {
                    break;
                }
                if need > 0 && best_sky.max(best_blk) >= need {
                    break;
                }
                for c in std::mem::take(&mut buckets[d]) {
                    if cost[slot(c)] != d as u8 {
                        continue;
                    }
                    let Some((b, m)) = self.world.get(c) else { continue };
                    let dc = damp(b);
                    if d > 0 {
                        best_blk = best_blk.max(blocks::emit(b, m).saturating_sub(d as u8));
                        if sky && dc < 15 && best_sky < cap {
                            best_sky = best_sky.max(self.sky_straight(c).saturating_sub(d as u8));
                        }
                        if dc >= 15 {
                            continue;
                        }
                    }
                    // Sortir d'une case coute ce qu'elle attenue (un cran au moins) ; la case de depart compte pour
                    // de l'air, sa propre attenuation est deja dans ce qu'on lui demande.
                    let nd = d + if d == 0 { 1 } else { dc.max(1) as usize };
                    if nd > reach {
                        continue;
                    }
                    for dir in DIRS6 {
                        let n = [c[0] + dir[0], c[1] + dir[1], c[2] + dir[2]];
                        if n[1] < 0 || n[1] >= H as i32 {
                            continue;
                        }
                        let k = slot(n);
                        if cost[k] as usize <= nd {
                            continue;
                        }
                        cost[k] = nd as u8;
                        buckets[nd].push(n);
                    }
                }
            }
            (best_sky, best_blk)
        }
    }

    /// n° 120 : la lumiere du ciel ne vaut 15 que tombee tout droit (l'abri du kitsune).
    #[test]
    fn le_ciel_plein_ne_tombe_que_tout_droit() {
        // La lumiere du ciel ne vaut 15 que tombee tout droit : venue d'une voisine, elle a perdu un cran au moins.
        // Le kitsune s'en sert pour savoir s'il est a l'abri (Level.canSeeSky) sans calculer la lumiere autour de lui.
        let mut srv = Server::new(11, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        for i in 0..40 {
            let (x, z) = ((i * 7) % 40 - 20, (i * 13) % 40 - 20);
            let top = srv.world.column_find(x, z, |b, _| b != AIR).unwrap_or(64);
            let b = [WATER, LEAVES, STONE, GLASS][i as usize % 4];
            srv.world.set([x, top + 2 + i % 3, z], b, 0);
        }
        let mut rng = shared::util::Rng::new(9);
        for _ in 0..4000 {
            let (x, z) = (rng.range(-24, 24), rng.range(-24, 24));
            let top = srv.world.column_find(x, z, |b, _| b != AIR).unwrap_or(64);
            let p = [x, top + rng.range(-6, 6), z];
            assert_eq!(srv.light_levels(p, true, 0).0 == 15, srv.sky_straight(p) == 15, "{p:?}");
        }
    }

    /// n° 120 : la grille reprise et la memoire des colonnes donnent la meme lumiere, ciel et blocs, partout.
    #[test]
    fn lumiere_identique_a_l_ancienne() {
        let mut srv = Server::new(11, None);
        for dz in -2..=2 {
            for dx in -2..=2 {
                srv.world.ensure((dx, dz));
            }
        }
        // De quoi eclairer et attenuer : des lanternes, de l'eau, des feuilles, une voute.
        for i in 0..40 {
            let (x, z) = ((i * 7) % 40 - 20, (i * 13) % 40 - 20);
            let top = srv.world.column_find(x, z, |b, _| b != AIR).unwrap_or(64);
            let (b, dy) = match i % 4 {
                0 => (LANTERN, 1),
                1 => (WATER, 1),
                2 => (LEAVES, 3),
                _ => (STONE, 4),
            };
            srv.world.set([x, top + dy, z], b, 0);
        }
        let mut rng = shared::util::Rng::new(5);
        for t in 0..4000 {
            let x = rng.range(-24, 24);
            let z = rng.range(-24, 24);
            let top = srv.world.column_find(x, z, |b, _| b != AIR).unwrap_or(64);
            let y = top + rng.range(-40, 6);
            let p = [x, y, z];
            for (sky, need) in [(true, 0), (false, 9), (true, 9), (true, 3 + (t % 12) as u8)] {
                assert_eq!(srv.light_levels(p, sky, need), srv.light_levels_ancien(p, sky, need), "{p:?} ciel {sky} besoin {need}");
            }
        }
    }

    /// Une salle de pierre fermee, vide, au-dessus du sol : renvoie le serveur et le centre.
    fn room() -> (Server, [i32; 3]) {
        let mut srv = Server::new(7, None);
        for dz in -1..=1 {
            for dx in -1..=1 {
                srv.world.ensure((dx, dz));
            }
        }
        for y in 290..=320 {
            for z in -2..=18 {
                for x in -2..=18 {
                    let wall = y == 290 || y == 320 || x == -2 || x == 18 || z == -2 || z == 18;
                    srv.world.set([x, y, z], if wall { STONE } else { AIR }, 0);
                }
            }
        }
        (srv, [8, 300, 8])
    }

    #[test]
    fn block_light_fades_one_step_per_block() {
        let (mut srv, c) = room();
        srv.world.set(c, TORCH, 0);
        assert_eq!(srv.light_levels(c, true, 0), (0, 14), "la lanterne donne 14 sur sa case, a l'abri du ciel");
        assert_eq!(srv.light_levels([c[0] + 1, c[1], c[2]], false, 0).1, 13);
        assert_eq!(srv.light_levels([c[0] + 3, c[1] + 2, c[2]], false, 0).1, 9, "cinq pas : 14 - 5");
        // Un mur plein oblige a faire le tour.
        for y in 291..320 {
            for z in -1..18 {
                srv.world.set([c[0] + 2, y, z], STONE, 0);
            }
        }
        assert_eq!(srv.light_levels([c[0] + 3, c[1], c[2]], false, 0).1, 0, "rien ne passe le mur");
        // L'eau n'attenue que d'un cran par case, comme l'air.
        srv.world.set([c[0] - 1, c[1], c[2]], WATER, 0);
        srv.world.set([c[0] - 2, c[1], c[2]], WATER, 0);
        assert_eq!(srv.light_levels([c[0] - 2, c[1], c[2]], false, 0).1, 12);
        assert!(srv.block_lit([c[0] - 2, c[1], c[2]], 12) && !srv.block_lit([c[0] - 2, c[1], c[2]], 13));
    }

    #[test]
    fn sky_light_falls_straight_and_spreads() {
        let (mut srv, c) = room();
        // Une trappe ouverte dans le plafond : 15 dessous, jusqu'au sol, puis un cran de moins par pas de cote.
        srv.world.set([c[0], 320, c[2]], AIR, 0);
        let floor = [c[0], 291, c[2]];
        assert_eq!(srv.sky_straight(floor), 15);
        assert_eq!(srv.light_levels(floor, true, 0).0, 15);
        assert_eq!(srv.light_levels([c[0] + 4, 291, c[2]], true, 0).0, 11);
        // Sous trois blocs d'eau, le ciel perd trois crans ; sous des feuilles, un.
        srv.world.set([c[0], 319, c[2]], LEAVES, 0);
        assert_eq!(srv.sky_straight(floor), 14);
        for y in 316..=318 {
            srv.world.set([c[0], y, c[2]], WATER, 0);
        }
        assert_eq!(srv.sky_straight(floor), 11);
        // Ailleurs que dans le monde d'en haut, pas de ciel.
        srv.dim = 1;
        assert_eq!(srv.sky_straight(floor), 0);
    }

    #[test]
    fn sky_darkens_at_night_and_under_rain() {
        let mut srv = Server::new(7, None);
        srv.time = 0.25;
        assert_eq!(srv.sky_darken(), 0, "midi");
        srv.time = 0.75;
        assert_eq!(srv.sky_darken(), 11, "minuit");
        srv.time = 0.25;
        srv.weather.rain = true;
        assert_eq!(srv.sky_darken(), 3, "midi sous la pluie : (1 - 11/16) x 11");
        srv.weather.thunder = true;
        assert_eq!(srv.sky_darken(), 5, "et sous l'orage");
    }
}

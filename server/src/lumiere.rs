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
use shared::chunk::{idx, H};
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

impl Server {
    /// Lumiere du ciel qui tombe tout droit sur `p` : 15 a ciel ouvert, un cran de moins par case d'eau, de
    /// glace ou de feuillage (celle de `p` comprise), rien sous un bloc plein.
    pub(crate) fn sky_straight(&self, p: [i32; 3]) -> u8 {
        if self.dim != 0 || p[1] < 0 {
            return 0;
        }
        if p[1] >= H as i32 {
            return 15;
        }
        let Some(ch) = self.world.chunks.get(&(p[0].div_euclid(16), p[2].div_euclid(16))) else { return 0 };
        let (x, z) = ((p[0] & 15) as usize, (p[2] & 15) as usize);
        let mut v = 15u8;
        for y in p[1] as usize..H {
            let d = damp(ch.c.b[idx(x, y, z)]);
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
        if self.block_lit(p, need) {
            return true;
        }
        let want = need + self.sky_darken();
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

    pub(crate) fn sky_darken(&self) -> u8 {
        if self.dim != 0 {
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

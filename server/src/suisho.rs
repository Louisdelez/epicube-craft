//! Le suishō cote serveur (D15g ; les regles dans `shared::suisho`) : la roche-mere bourgeonnante fait pousser ses
//! pousses au tic aleatoire (BuddingAmethystBlock.randomTick).
use super::*;
use shared::signal::add;
use shared::suisho::{self, BUDDING, SUISHO_BLOCK};

impl Server {
    /// Une roche-mere au tic aleatoire : une fois sur cinq, sur une face prise au hasard, une pousse nait dans
    /// l'air ou grandit d'un stade.
    pub(crate) fn suisho_tick(&mut self, p: [i32; 3]) {
        // (Six faces, tirees au hasard.)
        for _ in 0..self.crans(shared::temps::CRISTAL / 6.0, 30) {
            self.cristal_pousse(p);
        }
    }

    pub(crate) fn cristal_pousse(&mut self, p: [i32; 3]) {
        let face = self.rng.range(0, 6) as u8;
        let q = add(p, suisho::dir(face));
        let Some(target) = self.world.get(q) else { return };
        if let Some((b, m)) = suisho::grow(target, face) {
            self.world.set(q, b, m);
            if b == blocks::CRYSTAL {
                self.sound(q, shared::proto::sound::SUISHO, 1);
            }
        }
    }

    /// EPICUBE_DEMO=suisho : une geode ouverte devant soi (basalte, hōkai-seki, suishō et roches-meres), des
    /// pousses de chaque stade et des cristaux dans tous les sens ; a cote, un kage-shōji contre une paroi shōji.
    pub(crate) fn demo_suisho(&mut self) {
        let o = [self.spawn[0].floor() as i32, self.spawn[1].floor() as i32, self.spawn[2].floor() as i32];
        for z in -4..=16 {
            for x in -10..=10 {
                let p = [o[0] + x, o[1] - 1, o[2] + z];
                self.world.ensure((p[0] >> 4, p[2] >> 4));
                self.world.set(p, blocks::STONE, 0);
                for dy in 0..12 {
                    self.world.set([p[0], o[1] + dy, p[2]], AIR, 0);
                }
            }
        }
        // La geode : une boule de rayon 5, coupee en son milieu pour voir dedans.
        let c = [o[0], o[1] + 4, o[2] + 10];
        let r = 6;
        let mut budding = Vec::new();
        for dx in -r..=r {
            for dy in -r..=r {
                for dz in -r..=r {
                    let d = (((dx * dx + dy * dy + dz * dz) as f32).sqrt() + 0.5) as i32;
                    let q = [c[0] + dx, c[1] + dy, c[2] + dz];
                    if q[2] < c[2] - 1 || d > r || q[1] < o[1] - 1 {
                        continue;
                    }
                    let b = match r - d {
                        0 => blocks::BASALT,
                        1 => shared::ishi::block(shared::ishi::HOKAI),
                        2 if (dx + dy * 3 + dz * 5).rem_euclid(5) == 0 => BUDDING,
                        2 => SUISHO_BLOCK,
                        _ => AIR,
                    };
                    if b == BUDDING {
                        budding.push(q);
                    }
                    self.world.set(q, b, 0);
                }
            }
        }
        // Sur les roches-meres, vers le creux : chaque stade a son tour.
        let mut k = 0u8;
        for q in budding {
            for face in 0..6u8 {
                let t = add(q, suisho::dir(face));
                if self.world.get(t) == Some((AIR, 0)) && t[2] >= c[2] - 1 && ((t[0] - c[0]).pow(2) + (t[1] - c[1]).pow(2) + (t[2] - c[2]).pow(2)) < 16 {
                    self.world.set(t, suisho::of_stage(k % 4), face);
                    k += 1;
                }
            }
        }
        // Le kage-shōji, a cote d'une paroi shōji : l'un laisse passer la lumiere, l'autre non.
        for dy in 0..3 {
            self.world.set([o[0] - 7, o[1] + dy, o[2] + 4], blocks::GLASS, 0);
            self.world.set([o[0] - 6, o[1] + dy, o[2] + 4], suisho::KAGE_SHOJI, 0);
        }
        self.time = 6000.0 / 24000.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D15g : la roche-mere fait pousser une pousse, qui grandit jusqu'au cristal ; un cristal sans appui casse et
    /// rend deux eclats ; la roche-mere ne rend rien ; le kage-shōji arrete la lumiere.
    #[test]
    fn the_budding_suisho_grows_crystals() {
        let mut srv = Server::new(7, None);
        srv.temps.hasard = Some(shared::temps::CRISTAL / 5.0);
        srv.world.ensure((0, 0));
        for x in 0..16 {
            for z in 0..16 {
                for y in 199..=210 {
                    srv.world.set([x, y, z], if y == 199 { blocks::STONE } else { AIR }, 0);
                }
            }
        }
        let p = [8, 201, 8];
        srv.world.set(p, BUDDING, 0);
        for _ in 0..4000 {
            srv.suisho_tick(p);
        }
        let crystals = (0..6u8).filter(|f| srv.world.get(add(p, suisho::dir(*f))) == Some((blocks::CRYSTAL, *f))).count();
        assert!(crystals >= 4, "des cristaux tout autour : {crystals}");
        // Sous la roche-mere, la pierre : rien n'y pousse.
        assert_eq!(srv.world.get([8, 199, 8]).map(|x| x.0), Some(blocks::STONE));
        // La roche-mere partie, les cristaux qu'elle portait cassent et rendent deux eclats chacun (sans pioche).
        srv.break_block(p, true);
        srv.run_updates(3);
        assert!((0..6u8).all(|f| srv.world.get(add(p, suisho::dir(f))).is_none_or(|x| x.0 != blocks::CRYSTAL)));
        let shards: u32 = srv.drops.iter().filter(|d| d.stack.id == items::SUISHO).map(|d| d.stack.n as u32).sum();
        assert!(shards >= 8, "eclats : {shards}");
        assert!(!srv.drops.iter().any(|d| d.stack.id == BUDDING as items::Id), "la roche-mere ne se recolte pas");
        // Le kage-shōji arrete la lumiere du ciel.
        assert_eq!(blocks::opacity(suisho::KAGE_SHOJI), 15);
    }
}

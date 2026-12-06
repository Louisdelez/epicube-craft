//! G55 : les pics de glace de Minecraft 26.3 (IceSpikeFeature, `ice_spike`) et ses plaques (`ice_patch`), dans la
//! generation 4 de la foret de juhyō.
//!
//! `ice_spike` : trois essais par chunk sur le sol (il faut un bloc de neige) ; le pic part de zero a trois blocs
//! au-dessus, haut de 7 a 10, large de `haut / 4` (plus un, une fois sur deux) ; une fois sur soixante, s'il est
//! large, il part de 10 a 39 blocs plus haut (la grande fleche). Chaque etage est un disque qui s'amincit vers le
//! haut, ses bords effrites un quart du temps, et se reflete vers le bas quand il est large ; une racine de glace
//! tassee (3 × 3 pour les larges) descend jusqu'a la roche ou jusqu'a la cote 114 (MC 50), par troncons.
//!
//! `ice_patch` : deux essais par chunk, sur un bloc de neige : un disque de glace tassee de rayon 2 ou 3, sur trois
//! blocs d'epaisseur, la ou il y a de la terre, de l'herbe, de la neige ou de la glace.
//!
//! Le pic se calcule en entier a partir des colonnes (hauteur, pays, epaisseur du sol) et chaque chunk ne pose que
//! ses propres blocs.
use crate::blocks::{AIR, B, DIRT, GRASS, ICE, SNOW, STONE, WATER};
use crate::chunk::{idx, Chunk, H};
use crate::gen::{column_pays, Seed};
use crate::kori::ASSHUKU;
use crate::pays::Pays;
use crate::util::{hash, Rng};
use std::collections::HashMap;

/// La cote sous laquelle la racine ne descend plus (MC 50).
const ROOT_FLOOR: i32 = 114;

/// Le monde vu par un pic : les colonnes de la graine et ce qu'il a deja pose.
struct Spike {
    seed: Seed,
    cols: HashMap<(i32, i32), (i32, Pays, i32)>,
    placed: HashMap<[i32; 3], B>,
}

impl Spike {
    fn col(&mut self, x: i32, z: i32) -> (i32, Pays, i32) {
        let seed = self.seed;
        *self.cols.entry((x, z)).or_insert_with(|| {
            let (h, p) = column_pays(seed, x, z);
            (h, p, fill(seed, x, z))
        })
    }
    fn get(&mut self, p: [i32; 3]) -> B {
        if let Some(&b) = self.placed.get(&p) {
            return b;
        }
        let (h, pays, fill) = self.col(p[0], p[2]);
        if p[1] > h {
            if p[1] <= self.seed.sea() {
                WATER
            } else {
                AIR
            }
        } else if p[1] == h && pays == Pays::IceSpikes {
            SNOW
        } else if p[1] > h - fill {
            DIRT
        } else {
            STONE
        }
    }
    /// L'air, la terre, la neige ou la glace : ce que le pic remplace.
    fn soft(&mut self, p: [i32; 3]) -> bool {
        soft(self.get(p))
    }
    fn set(&mut self, p: [i32; 3]) {
        if self.soft(p) {
            self.placed.insert(p, ASSHUKU);
        }
    }

    /// IceSpikeFeature.place, depuis le haut du sol en (x, z).
    fn grow(&mut self, rng: &mut Rng, x: i32, z: i32) {
        let (h, _, _) = self.col(x, z);
        let mut o = [x, h + 1, z];
        while o[1] > 2 && self.get(o) == AIR {
            o[1] -= 1;
        }
        if self.get(o) != SNOW {
            return;
        }
        o[1] += rng.range(0, 4);
        let tall = rng.range(7, 11);
        let wide = tall / 4 + rng.range(0, 2);
        if wide > 1 && rng.range(0, 60) == 0 {
            o[1] += 10 + rng.range(0, 30);
        }
        for k in 0..tall {
            let f = (1.0 - k as f32 / tall as f32) * wide as f32;
            let l = f.ceil() as i32;
            for i in -l..=l {
                let fi = i.abs() as f32 - 0.25;
                for j in -l..=l {
                    let fj = j.abs() as f32 - 0.25;
                    let inside = (i == 0 && j == 0) || fi * fi + fj * fj <= f * f;
                    let rim = i == -l || i == l || j == -l || j == l;
                    if inside && (!rim || rng.f() <= 0.75) {
                        self.set([o[0] + i, o[1] + k, o[2] + j]);
                        if k != 0 && l > 1 {
                            self.set([o[0] + i, o[1] - k, o[2] + j]);
                        }
                    }
                }
            }
        }
        let r = (wide - 1).clamp(0, 1);
        for a in -r..=r {
            for b in -r..=r {
                let mut p = [o[0] + a, o[1] - 1, o[2] + b];
                let mut run = if a.abs() == 1 && b.abs() == 1 { rng.range(0, 5) } else { 50 };
                while p[1] > ROOT_FLOOR {
                    let here = self.get(p);
                    if !soft(here) && here != ASSHUKU {
                        break;
                    }
                    self.placed.insert(p, ASSHUKU);
                    p[1] -= 1;
                    run -= 1;
                    if run <= 0 {
                        p[1] -= rng.range(0, 5) + 1;
                        run = rng.range(0, 5);
                    }
                }
            }
        }
    }
}

fn soft(b: B) -> bool {
    matches!(b, AIR | DIRT | GRASS | SNOW | ICE) || matches!(b, crate::blocks::FUYODO | crate::blocks::ARETSUCHI | crate::blocks::KINSHI)
}

/// L'epaisseur du sol d'une colonne (celle des regles de surface de la generation 3).
fn fill(seed: Seed, x: i32, z: i32) -> i32 {
    1 + seed.noises().surface_depth(x, z, (hash(x, 0, z, seed.n.wrapping_add(62)) % 1000) as f64 / 1000.0)
}

/// Le sol de la foret de juhyō en (x, z) est-il un bloc de neige au sec ?
fn snowy(seed: Seed, x: i32, z: i32) -> Option<i32> {
    let (h, p) = column_pays(seed, x, z);
    (p == Pays::IceSpikes && h > seed.sea()).then_some(h)
}

/// Peint dans le chunk (`cx`, `cz`) les pics de glace et les plaques qui le touchent.
pub fn paint(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 0x1ce5, ncz, seed.n.wrapping_add(0x1ce5)) as u64 | 1);
            for _ in 0..3 {
                let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                let mut one = Rng::new(rng.next() as u64 | 1);
                // Les pics s'etendent de trois blocs au plus ; leur racine est droite.
                if x < x0 - 4 || x > x0 + 19 || z < z0 - 4 || z > z0 + 19 || snowy(seed, x, z).is_none() {
                    continue;
                }
                let mut s = Spike { seed, cols: HashMap::new(), placed: HashMap::new() };
                s.grow(&mut one, x, z);
                for (p, b) in s.placed {
                    let (lx, lz) = (p[0] - x0, p[2] - z0);
                    if (0..16).contains(&lx) && (0..16).contains(&lz) && (1..H as i32 - 1).contains(&p[1]) {
                        let i = idx(lx as usize, p[1] as usize, lz as usize);
                        if soft(c.b[i]) || c.b[i] == ASSHUKU {
                            c.b[i] = b;
                            c.m[i] = 0;
                        }
                    }
                }
            }
        }
    }
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 0x1ce6, ncz, seed.n.wrapping_add(0x1ce6)) as u64 | 1);
            for _ in 0..2 {
                let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                let r = rng.range(2, 4);
                let Some(h) = snowy(seed, x, z) else { continue };
                for dz in -r..=r {
                    for dx in -r..=r {
                        let (lx, lz) = (x + dx - x0, z + dz - z0);
                        if dx * dx + dz * dz > r * r || !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                            continue;
                        }
                        for y in (h - 1..=h + 1).rev() {
                            let i = idx(lx as usize, y as usize, lz as usize);
                            if matches!(c.b[i], DIRT | GRASS | SNOW | ICE) || matches!(c.b[i], crate::blocks::FUYODO | crate::blocks::ARETSUCHI | crate::blocks::KINSHI) {
                                c.b[i] = ASSHUKU;
                                c.m[i] = 0;
                            }
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les pics de Minecraft : sept a dix etages qui s'amincissent, une racine sous le sol, et des plaques de glace
    /// tassee ; le meme pic d'un chunk a l'autre.
    #[test]
    fn ice_spikes_follow_minecraft() {
        let seed = Seed::new(20251, 4);
        let mut s = Spike { seed, cols: HashMap::new(), placed: HashMap::new() };
        // Un sol plat de neige, tout autour.
        for x in -8..=8 {
            for z in -8..=8 {
                s.cols.insert((x, z), (150, Pays::IceSpikes, 3));
            }
        }
        let mut rng = Rng::new(5);
        s.grow(&mut rng, 0, 0);
        let top = s.placed.keys().map(|p| p[1]).max().unwrap();
        let bottom = s.placed.keys().map(|p| p[1]).min().unwrap();
        assert!(top >= 157 && top <= 150 + 4 + 10 + 40, "haut {top}");
        assert!(bottom < 150, "une racine : {bottom}");
        assert!(s.placed.keys().all(|p| p[0].abs() <= 3 && p[2].abs() <= 3), "large de trois au plus");
        // Plus etroit en haut qu'en bas.
        let width = |y: i32| s.placed.keys().filter(|p| p[1] == y).count();
        assert!(width(152) >= width(top));
        let found = (-600..600).step_by(4).flat_map(|cx| (-600..600).step_by(4).map(move |cz| (cx, cz))).find(|&(cx, cz)| snowy(seed, cx * 16 + 8, cz * 16 + 8).is_some());
        let (cx, cz) = found.expect("une foret de juhyō");
        let c = crate::gen::generate(crate::gen::SURFACE, seed, cx, cz);
        assert!(c.b.iter().filter(|&&b| b == ASSHUKU).count() > 10);
    }
}

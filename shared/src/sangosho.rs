//! G53 : les recifs de la mer chaude de Minecraft 26.3, dans la generation 4.
//!
//! `warm_ocean_vegetation` : dans chaque chunk de la mer chaude, autant d'essais que le bruit lent des fleurs (sur 400
//! blocs, fois 20, arrondi au-dessus) ; a chaque essai, sur le fond, un arbre, une pince ou un champignon de corail
//! (un sur trois) d'une couleur tiree. Un bloc de corail ne se pose que dans l'eau libre (ou sur un corail ou un
//! eventail) avec de l'eau au-dessus ; il porte, un quart du temps, un corail ou un eventail de n'importe quelle
//! couleur (sinon, une fois sur vingt, une a quatre umi-hotaru) et, sur chacun de ses flancs, un eventail au mur une
//! fois sur cinq.
//!
//! `sea_pickle` : un chunk de mer chaude sur seize, vingt essais a sept blocs au plus de l'origine, sur le fond.
//!
//! Comme la geode, le recif se calcule en entier a partir des hauteurs des colonnes (qui ne dependent que de la
//! graine) et chaque chunk ne pose que ses propres blocs.
use crate::blocks::{AIR, B, WATER};
use crate::chunk::{idx, Chunk, H};
use crate::gen::{column_pays, Seed};
use crate::pays::Pays;
use crate::sango::{self, Coral, Form};
use crate::signal::DIRS4;
use crate::util::{hash, noise2, Rng};
use std::collections::HashMap;

/// Le bloc plein (le fond) de la simulation.
const FLOOR: (B, u8) = (crate::blocks::STONE, 0);

/// Le monde vu par un recif : les fonds de la graine et ce qu'il a deja pose.
struct Reef {
    seed: Seed,
    floors: HashMap<(i32, i32), i32>,
    placed: HashMap<[i32; 3], (B, u8)>,
}

impl Reef {
    fn floor(&mut self, x: i32, z: i32) -> i32 {
        let seed = self.seed;
        *self.floors.entry((x, z)).or_insert_with(|| column_pays(seed, x, z).0)
    }
    fn get(&mut self, p: [i32; 3]) -> (B, u8) {
        if let Some(&s) = self.placed.get(&p) {
            return s;
        }
        if p[1] <= self.floor(p[0], p[2]) {
            FLOOR
        } else if p[1] <= self.seed.sea() {
            (WATER, 0)
        } else {
            (AIR, 0)
        }
    }
    fn water(&mut self, p: [i32; 3]) -> bool {
        self.get(p) == (WATER, 0)
    }
    /// CoralFeature.placeCoralBlock.
    fn block(&mut self, rng: &mut Rng, p: [i32; 3], color: u8) -> bool {
        let here = self.get(p);
        let coral = sango::of(here.0, here.1).is_some_and(|k| k.form != Form::Block);
        let up = [p[0], p[1] + 1, p[2]];
        if !(here == (WATER, 0) || coral) || !self.water(up) {
            return false;
        }
        self.placed.insert(p, (sango::block(Form::Block, color, false), 0));
        if rng.f() < 0.25 {
            // Un corail ou un eventail, de n'importe quelle couleur (le tag `corals`).
            let k = rng.range(0, 10) as u8;
            let form = if k < 5 { Form::Plant } else { Form::Fan };
            self.placed.insert(up, sango::place(Coral { form, color: k % 5, dead: false, wall: None, wet: true }));
        } else if rng.f() < 0.05 {
            self.placed.insert(up, crate::umihotaru::place(1 + rng.range(0, 4) as u8, true));
        }
        for (k, d) in DIRS4.iter().enumerate() {
            if rng.f() < 0.2 {
                let q = [p[0] + d[0], p[1], p[2] + d[2]];
                if self.water(q) {
                    let color = rng.range(0, 5) as u8;
                    self.placed.insert(q, sango::place(Coral { form: Form::Fan, color, dead: false, wall: Some(k as u8), wet: true }));
                }
            }
        }
        true
    }

    /// CoralTreeFeature : un tronc d'un a trois blocs, puis deux a quatre branches qui montent en s'ecartant.
    fn tree(&mut self, rng: &mut Rng, o: [i32; 3], color: u8) {
        let mut m = o;
        for _ in 0..rng.range(1, 4) {
            if !self.block(rng, m, color) {
                return;
            }
            m[1] += 1;
        }
        let top = m;
        let branches = rng.range(2, 5) as usize;
        for d in shuffled(rng).into_iter().take(branches) {
            let mut m = [top[0] + d[0], top[1], top[2] + d[2]];
            let length = rng.range(2, 7);
            let mut run = 0;
            for j in 0..length {
                if !self.block(rng, m, color) {
                    break;
                }
                run += 1;
                m[1] += 1;
                if j == 0 || (run >= 2 && rng.f() < 0.25) {
                    m = [m[0] + d[0], m[1], m[2] + d[2]];
                    run = 0;
                }
            }
        }
    }

    /// CoralClawFeature : un bloc, puis deux ou trois doigts (devant, a droite, a gauche) qui se recourbent.
    fn claw(&mut self, rng: &mut Rng, o: [i32; 3], color: u8) {
        if !self.block(rng, o, color) {
            return;
        }
        let dir = DIRS4[rng.range(0, 4) as usize];
        let fingers = rng.range(2, 4) as usize;
        let mut sides = [dir, [-dir[2], 0, dir[0]], [dir[2], 0, -dir[0]]];
        for i in (1..3).rev() {
            sides.swap(i, rng.range(0, i as i32 + 1) as usize);
        }
        for d in sides.into_iter().take(fingers) {
            let mut m = [o[0] + d[0], o[1], o[2] + d[2]];
            let out = rng.range(1, 3);
            let (step, rise) = if d == dir {
                (dir, rng.range(2, 5))
            } else {
                m[1] += 1;
                (if rng.range(0, 2) == 0 { d } else { [0, 1, 0] }, rng.range(3, 6))
            };
            for _ in 0..out {
                if !self.block(rng, m, color) {
                    break;
                }
                m = [m[0] + step[0], m[1] + step[1], m[2] + step[2]];
            }
            m = [m[0] - step[0], m[1] - step[1] + 1, m[2] - step[2]];
            for _ in 0..rise {
                m = [m[0] + dir[0], m[1], m[2] + dir[2]];
                if !self.block(rng, m, color) {
                    break;
                }
                if rng.f() < 0.25 {
                    m[1] += 1;
                }
            }
        }
    }

    /// CoralMushroomFeature : une boite creuse de trois a cinq de cote, enfoncee d'un a trois blocs, sans ses aretes.
    fn mushroom(&mut self, rng: &mut Rng, o: [i32; 3], color: u8) {
        let (sy, sx, sz) = (rng.range(3, 6), rng.range(3, 6), rng.range(3, 6));
        let sink = rng.range(1, 4);
        for i in 0..=sx {
            for j in 0..=sy {
                for k in 0..=sz {
                    let ex = i == 0 || i == sx;
                    let ey = j == 0 || j == sy;
                    let ez = k == 0 || k == sz;
                    // Sur une face, pas sur une arete.
                    if (ex as u8 + ey as u8 + ez as u8) == 1 && rng.f() >= 0.1 {
                        self.block(rng, [o[0] + i, o[1] + j - sink, o[2] + k], color);
                    }
                }
            }
        }
    }
}

/// Les quatre directions dans un ordre tire.
fn shuffled(rng: &mut Rng) -> [[i32; 3]; 4] {
    let mut d = DIRS4;
    for i in (1..4).rev() {
        d.swap(i, rng.range(0, i as i32 + 1) as usize);
    }
    d
}

/// Le nombre d'essais de recif d'un chunk (NoiseBasedCountPlacement 20 / 400).
pub fn tries(cx: i32, cz: i32) -> i32 {
    (noise2(cx as f64 * 16.0 / 400.0, cz as f64 * 16.0 / 400.0, 2345) as f64 * 20.0).ceil().max(0.0) as i32
}

/// Peint dans le chunk (`cx`, `cz`) les recifs de la mer chaude qui le touchent.
pub fn paint(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            for t in 0..tries(ncx, ncz) {
                let mut rng = Rng::new(hash(ncx, 0x5a60 + t, ncz, seed.n.wrapping_add(0x5a60)) as u64 | 1);
                let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
                // Assez pres de ce chunk pour le toucher (huit blocs au plus).
                if x < x0 - 8 || x > x0 + 23 || z < z0 - 8 || z > z0 + 23 {
                    continue;
                }
                let (h, pays) = column_pays(seed, x, z);
                if pays != Pays::WarmOcean || h >= seed.sea() {
                    continue;
                }
                let mut reef = Reef { seed, floors: HashMap::new(), placed: HashMap::new() };
                reef.floors.insert((x, z), h);
                let o = [x, h + 1, z];
                let color = rng.range(0, 5) as u8;
                match rng.range(0, 3) {
                    0 => reef.tree(&mut rng, o, color),
                    1 => reef.claw(&mut rng, o, color),
                    _ => reef.mushroom(&mut rng, o, color),
                }
                for (p, (b, m)) in reef.placed {
                    let (lx, lz) = (p[0] - x0, p[2] - z0);
                    if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32).contains(&p[1]) {
                        continue;
                    }
                    let i = idx(lx as usize, p[1] as usize, lz as usize);
                    // Rien qu'en eau libre (ou sur un autre recif).
                    if (c.b[i] == WATER && c.m[i] == 0) || sango::of(c.b[i], c.m[i]).is_some() {
                        c.b[i] = b;
                        c.m[i] = m;
                    }
                }
            }
        }
    }
}

/// Les umi-hotaru de la mer chaude (sea_pickle), apres les herbiers : un chunk sur seize, vingt essais.
pub fn pickles(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 0x91c1, ncz, seed.n.wrapping_add(0x91c1)) as u64 | 1);
            if rng.range(0, 16) != 0 {
                continue;
            }
            let o = [ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16)];
            if column_pays(seed, o[0], o[1]).1 != Pays::WarmOcean {
                continue;
            }
            for _ in 0..20 {
                let dx = rng.range(0, 8) - rng.range(0, 8);
                let dz = rng.range(0, 8) - rng.range(0, 8);
                let n = 1 + rng.range(0, 4) as u8;
                let (lx, lz) = (o[0] + dx - x0, o[1] + dz - z0);
                if !(0..16).contains(&lx) || !(0..16).contains(&lz) {
                    continue;
                }
                let (lx, lz) = (lx as usize, lz as usize);
                // Sur le fond de la mer (OCEAN_FLOOR : le premier bloc qui arrete le pas, recif compris).
                let mut y = seed.sea() as usize;
                while y > 1 && !stops(c.b[idx(lx, y - 1, lz)]) {
                    y -= 1;
                }
                let i = idx(lx, y, lz);
                if y > 1 && y < H && c.b[i] == WATER && c.m[i] == 0 && crate::blocks::solid(c.b[idx(lx, y - 1, lz)], 0) {
                    let (b, m) = crate::umihotaru::place(n, true);
                    c.b[i] = b;
                    c.m[i] = m;
                }
            }
        }
    }
}

/// Ce bloc arrete-t-il le pas (le fond de la mer) ?
fn stops(b: B) -> bool {
    b != WATER && b != AIR && (crate::blocks::solid(b, 0) || sango::is(b))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les recifs de la mer chaude : des blocs de corail poses sur le fond ou les uns sur les autres, des coraux et
    /// des eventails dans l'eau, et des umi-hotaru ; la meme chose quel que soit le chunk qui les peint.
    #[test]
    fn warm_seas_grow_minecraft_reefs() {
        let seed = Seed::new(20251, 4);
        let warm: Vec<(i32, i32)> = (-200..200)
            .step_by(3)
            .flat_map(|cx| (-200..200).step_by(3).map(move |cz| (cx, cz)))
            .filter(|&(cx, cz)| tries(cx, cz) > 4 && (0..4).all(|k| column_pays(seed, cx * 16 + 4 + (k & 1) * 8, cz * 16 + 4 + (k >> 1) * 8).1 == Pays::WarmOcean))
            .take(6)
            .collect();
        assert!(warm.len() >= 3, "{}", warm.len());
        let (mut blocks, mut small, mut fans) = (0, 0, 0);
        for &(cx, cz) in &warm {
            let c = crate::gen::generate(crate::gen::SURFACE, seed, cx, cz);
            for y in 1..H - 1 {
                for z in 0..16 {
                    for x in 0..16 {
                        let (b, m) = (c.b[idx(x, y, z)], c.m[idx(x, y, z)]);
                        match sango::of(b, m) {
                            Some(k) if k.form == Form::Block => {
                                blocks += 1;
                                // Un bloc a toujours de l'eau (ou ce qu'il porte) au-dessus.
                                let up = c.b[idx(x, y + 1, z)];
                                assert!(up == WATER || sango::is(up), "au-dessus d'un bloc de corail : {up}");
                            }
                            Some(k) if k.wall.is_some() => fans += 1,
                            Some(_) => small += 1,
                            None => {}
                        }
                    }
                }
            }
        }
        assert!(blocks > 40, "{blocks} blocs de corail");
        assert!(small > 0 && fans > 0, "{small} coraux, {fans} eventails au mur");
    }

    /// Le meme recif d'un chunk a l'autre : les blocs de bord sont ceux qu'aurait poses le chunk voisin.
    #[test]
    fn reefs_cross_chunk_borders() {
        let seed = Seed::new(20251, 4);
        let mut r1 = Reef { seed, floors: HashMap::new(), placed: HashMap::new() };
        let mut r2 = Reef { seed, floors: HashMap::new(), placed: HashMap::new() };
        let mut a = Rng::new(7);
        let mut b = Rng::new(7);
        r1.tree(&mut a, [100, 40, 100], 2);
        r2.tree(&mut b, [100, 40, 100], 2);
        assert_eq!(r1.placed, r2.placed);
    }
}

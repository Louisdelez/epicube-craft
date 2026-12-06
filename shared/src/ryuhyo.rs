//! G63 : les icebergs « ryūhyō » des mers gelees de Minecraft 26.3, en generation 4.
//!
//! - `iceberg_packed` (un chunk sur 16) et `iceberg_blue` (un sur 200), IcebergFeature : depuis la mer, un bloc de
//!   glace tassee (ou de glace bleue) ; une fois sur trois et des poussieres, un grand iceberg en ellipse (haut de 6 a
//!   11 au-dessus de l'eau), sinon un iceberg rond (3 a 17, parfois jusqu'a 43) ; une fois sur trois, sa forme est une
//!   ellipse tournee, couronnee de neige ; sous l'eau, il descend jusqu'a 18 cases en s'evasant moins ; ses bords
//!   s'effritent ; on l'arrondit (les cases sur le vide ou seules tombent) puis on y taille une entaille en ellipse
//!   (le plus souvent dans les grands), a l'air au-dessus de l'eau et a l'eau dessous.
//! - `blue_ice` (BlueIceFeature) : 0 a 19 essais par chunk entre les cotes 94 et 125 (MC 30 a 61) ; dans l'eau, contre
//!   la glace tassee, une case de glace bleue, puis 200 essais autour qui gagnent l'eau et la glace voisines de la
//!   glace bleue.
//!
//! Chaque iceberg se calcule seul sur la mer nue (le fond lu dans les colonnes) et chaque chunk ne pose que ses
//! cases ; un iceberg deborde ainsi d'un chunk a l'autre, comme dans Minecraft.
use crate::blocks::{AIR, B, ICE, SNOW, SNOW_LAYER, STONE, WATER};
use crate::chunk::{Chunk, H};
use crate::gen::{column_pays, Seed};
use crate::kori::{AOGORI, ASSHUKU};
use crate::pays::Pays;
use crate::util::{hash, Rng};
use std::collections::HashMap;
use std::f64::consts::PI;

/// La mer nue et ce qu'un iceberg y a pose.
struct Sea<'a> {
    seed: Seed,
    floor: &'a mut HashMap<(i32, i32), i32>,
    /// Les icebergs deja la (pour la glace bleue).
    base: &'a HashMap<[i32; 3], B>,
    placed: HashMap<[i32; 3], B>,
}

impl Sea<'_> {
    fn get(&mut self, p: [i32; 3]) -> B {
        if let Some(&b) = self.placed.get(&p).or_else(|| self.base.get(&p)) {
            return b;
        }
        let seed = self.seed;
        let h = *self.floor.entry((p[0], p[2])).or_insert_with(|| column_pays(seed, p[0], p[2]).0);
        if p[1] <= h {
            STONE
        } else if p[1] <= seed.sea() {
            WATER
        } else {
            AIR
        }
    }
    fn set(&mut self, p: [i32; 3], b: B) {
        self.placed.insert(p, b);
    }
}

fn berg(b: B) -> bool {
    matches!(b, ASSHUKU | SNOW | AOGORI)
}

fn frozen(p: Pays) -> bool {
    matches!(p, Pays::FrozenOcean | Pays::DeepFrozenOcean)
}

fn radius_round(rng: &mut Rng, y: i32, h: i32, width: i32) -> i32 {
    let k = 3.5 - rng.f();
    let mut scale = (1.0 - (y * y) as f32 / (h as f32 * k)) * width as f32;
    if h > 15 + rng.range(0, 5) {
        let t = if y < 3 + rng.range(0, 6) { y / 2 } else { y };
        scale = (1.0 - t as f32 / (h as f32 * k * 0.4)) * width as f32;
    }
    (scale / 2.0).ceil() as i32
}

fn radius_ellipse(y: i32, h: i32, width: i32) -> i32 {
    let scale = (1.0 - (y * y) as f32 / h as f32) * width as f32;
    (scale / 2.0).ceil() as i32
}

fn radius_steep(rng: &mut Rng, y: i32, h: i32, width: i32) -> i32 {
    let k = 1.0 + rng.f() / 2.0;
    let scale = (1.0 - y as f32 / (h as f32 * k)) * width as f32;
    (scale / 2.0).ceil() as i32
}

fn dist_ellipse(x: i32, z: i32, o: [i32; 2], a: i32, c: i32, angle: f64) -> f64 {
    let (dx, dz) = ((x - o[0]) as f64, (z - o[1]) as f64);
    ((dx * angle.cos() - dz * angle.sin()) / a as f64).powi(2) + ((dx * angle.sin() + dz * angle.cos()) / c as f64).powi(2) - 1.0
}

fn dist_circle(x: i32, z: i32, radius: i32, rng: &mut Rng) -> f64 {
    let off = 10.0 * rng.f().clamp(0.2, 0.8) / radius as f32;
    off as f64 + (x * x + z * z) as f64 - (radius * radius) as f64
}

/// La forme d'un iceberg : ses tirages, une fois pour toutes.
struct Shape {
    ellipse: bool,
    angle: f64,
    ea: i32,
    ec: i32,
    big: bool,
    main: B,
}

impl Shape {
    fn ellipse_c(&self, y: i32, height: i32) -> i32 {
        if y > 0 && height - y <= 3 {
            self.ec - (4 - (height - y))
        } else {
            self.ec
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn block(&self, w: &mut Sea, rng: &mut Rng, o: [i32; 3], height: i32, x: i32, y: i32, z: i32, radius: i32, a: i32) {
        let dist = if self.ellipse { dist_ellipse(x, z, [0, 0], a, self.ellipse_c(y, height), self.angle) } else { dist_circle(x, z, radius, rng) };
        if dist >= 0.0 {
            return;
        }
        let p = [o[0] + x, o[1] + y, o[2] + z];
        let cmp = if self.big { -0.5 } else { (-6 - rng.range(0, 3)) as f64 };
        if dist > cmp && rng.d() > 0.9 {
            return;
        }
        let here = w.get(p);
        if !matches!(here, AIR | SNOW | ICE | WATER) {
            return;
        }
        let randomness = !self.big || rng.d() > 0.05;
        let div = if self.big { 3 } else { 2 };
        let snow = self.ellipse && here != WATER && ((height - y) as f64) <= rng.range(0, (height / div).max(1)) as f64 + height as f64 * 0.6 && randomness;
        w.set(p, if snow { SNOW } else { self.main });
    }

    fn smooth(&self, w: &mut Sea, o: [i32; 3], width: i32, height: i32) {
        let a = if self.big { self.ea } else { width / 2 };
        for x in -a..=a {
            for z in -a..=a {
                for y in 0..=height {
                    let p = [o[0] + x, o[1] + y, o[2] + z];
                    let b = w.get(p);
                    if !berg(b) && b != SNOW_LAYER {
                        continue;
                    }
                    if w.get([p[0], p[1] - 1, p[2]]) == AIR {
                        w.set(p, AIR);
                        w.set([p[0], p[1] + 1, p[2]], AIR);
                    } else if berg(b) {
                        let open = [[-1, 0], [1, 0], [0, -1], [0, 1]].iter().filter(|d| !berg(w.get([p[0] + d[0], p[1], p[2] + d[1]]))).count();
                        if open >= 3 {
                            w.set(p, AIR);
                        }
                    }
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn carve(&self, w: &mut Sea, radius: i32, y: i32, o: [i32; 3], under: bool, angle: f64, lo: [i32; 2]) {
        let a = radius + 1 + self.ea / 3;
        let c = (radius - 3).min(3) + self.ec / 2 - 1;
        for x in -a..a {
            for z in -a..a {
                if dist_ellipse(x, z, lo, a, c, angle) >= 0.0 {
                    continue;
                }
                let p = [o[0] + x, o[1] + y, o[2] + z];
                if !berg(w.get(p)) {
                    continue;
                }
                if under {
                    w.set(p, WATER);
                } else {
                    w.set(p, AIR);
                    let up = [p[0], p[1] + 1, p[2]];
                    if w.get(up) == SNOW_LAYER {
                        w.set(up, AIR);
                    }
                }
            }
        }
    }

    fn cut_out(&self, w: &mut Sea, rng: &mut Rng, width: i32, height: i32, o: [i32; 3]) {
        let sx = if rng.range(0, 2) == 0 { -1 } else { 1 };
        let sz = if rng.range(0, 2) == 0 { -1 } else { 1 };
        let off = |rng: &mut Rng| {
            let mut v = rng.range(0, (width / 2 - 2).max(1));
            if rng.range(0, 2) == 0 {
                v = width / 2 + 1 - rng.range(0, (width - width / 2 - 1).max(1));
            }
            v
        };
        let (mut xoff, mut zoff) = (off(rng), off(rng));
        if self.big {
            xoff = rng.range(0, (self.ea - 5).max(1));
            zoff = xoff;
        }
        let lo = [sx * xoff, sz * zoff];
        let angle = if self.big { self.angle + PI / 2.0 } else { rng.d() * 2.0 * PI };
        for y in 0..height - 3 {
            let r = radius_round(rng, y, height, width);
            self.carve(w, r, y, o, false, angle, lo);
        }
        let mut y = -1;
        while y > -height + rng.range(0, 5) {
            let r = radius_steep(rng, -y, height, width);
            self.carve(w, r, y, o, true, angle, lo);
            y -= 1;
        }
    }
}

/// IcebergFeature.place depuis `o` (a la cote de la mer).
fn iceberg(w: &mut Sea, rng: &mut Rng, o: [i32; 3], main: B) {
    let ellipse = rng.d() > 0.7;
    let angle = rng.d() * 2.0 * PI;
    let ea = 11 - rng.range(0, 5);
    let ec = 3 + rng.range(0, 3);
    let big = rng.d() > 0.7;
    let s = Shape { ellipse, angle, ea, ec, big, main };
    let mut over = if big { rng.range(0, 6) + 6 } else { rng.range(0, 15) + 3 };
    if !big && rng.d() > 0.9 {
        over += rng.range(0, 19) + 7;
    }
    let under = (over + rng.range(0, 11)).min(18);
    let width = (over + rng.range(0, 7) - rng.range(0, 5)).min(11);
    let a = if big { ea } else { 11 };
    for x in -a..a {
        for z in -a..a {
            for y in 0..over {
                let radius = if big { radius_ellipse(y, over, width) } else { radius_round(rng, y, over, width) };
                if big || x < radius {
                    s.block(w, rng, o, over, x, y, z, radius, a);
                }
            }
        }
    }
    s.smooth(w, o, width, over);
    for x in -a..a {
        for z in -a..a {
            for y in (-under + 1..=-1).rev() {
                let na = if big { (a as f32 * (1.0 - (y * y) as f32 / (under as f32 * 8.0))).ceil() as i32 } else { a };
                let radius = radius_steep(rng, -y, under, width);
                if x < radius {
                    s.block(w, rng, o, under, x, y, z, radius, na);
                }
            }
        }
    }
    let cut = if big { rng.d() > 0.1 } else { rng.d() > 0.7 };
    if cut {
        s.cut_out(w, rng, width, over, o);
    }
}

/// Les icebergs nes dans le chunk (`ncx`, `ncz`) : chacun calcule seul, ses cases et leur bloc.
fn bergs_of(seed: Seed, ncx: i32, ncz: i32, floor: &mut HashMap<(i32, i32), i32>) -> Vec<HashMap<[i32; 3], B>> {
    let mut rng = Rng::new(hash(ncx, 0x1ceb, ncz, seed.n.wrapping_add(0x1ceb)) as u64 | 1);
    let mut out = vec![];
    for (odds, main) in [(16, ASSHUKU), (200, AOGORI)] {
        let hit = rng.range(0, odds) == 0;
        let (x, z) = (ncx * 16 + rng.range(0, 16), ncz * 16 + rng.range(0, 16));
        let sub = rng.next();
        if !hit || !frozen(column_pays(seed, x, z).1) {
            continue;
        }
        let none = HashMap::new();
        let mut w = Sea { seed, floor: &mut *floor, base: &none, placed: HashMap::new() };
        iceberg(&mut w, &mut Rng::new(sub as u64 | 1), [x, seed.sea(), z], main);
        out.push(w.placed);
    }
    out
}

/// Peint dans le chunk (`cx`, `cz`) les icebergs et la glace bleue qui le touchent.
pub fn paint(c: &mut Chunk, seed: Seed, cx: i32, cz: i32) {
    let (x0, z0) = (cx * 16, cz * 16);
    let mut floor = HashMap::new();
    // Les icebergs a deux chunks : la glace bleue des voisins s'appuie sur eux.
    let mut world: HashMap<[i32; 3], B> = HashMap::new();
    for ncz in cz - 2..=cz + 2 {
        for ncx in cx - 2..=cx + 2 {
            for placed in bergs_of(seed, ncx, ncz, &mut floor) {
                for (p, b) in placed {
                    let keep = world.get(&p).copied();
                    // La glace l'emporte sur l'air ou l'eau d'un autre iceberg ; la glace bleue sur la tassee.
                    let rank = |b: Option<B>| match b {
                        Some(AOGORI) => 3,
                        Some(ASSHUKU) => 2,
                        Some(SNOW) => 1,
                        _ => 0,
                    };
                    if keep.is_none() || rank(Some(b)) > rank(keep) {
                        world.insert(p, b);
                    }
                }
            }
        }
    }
    // BlueIceFeature des chunks voisins, chacune sur les icebergs seuls.
    let mut blue: Vec<[i32; 3]> = vec![];
    for ncz in cz - 1..=cz + 1 {
        for ncx in cx - 1..=cx + 1 {
            let mut rng = Rng::new(hash(ncx, 0xb1ce, ncz, seed.n.wrapping_add(0xb1ce)) as u64 | 1);
            for _ in 0..rng.range(0, 20) {
                let o = [ncx * 16 + rng.range(0, 16), rng.range(94, 126), ncz * 16 + rng.range(0, 16)];
                let sub = rng.next();
                if o[1] > seed.sea() - 1 || !frozen(column_pays(seed, o[0], o[2]).1) {
                    continue;
                }
                let mut w = Sea { seed, floor: &mut floor, base: &world, placed: HashMap::new() };
                if w.get(o) != WATER && w.get([o[0], o[1] - 1, o[2]]) != WATER {
                    continue;
                }
                let sides = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, 0, 1], [0, 0, -1]];
                if !sides.iter().any(|d| w.get([o[0] + d[0], o[1] + d[1], o[2] + d[2]]) == ASSHUKU) {
                    continue;
                }
                let mut own = vec![o];
                w.set(o, AOGORI);
                let mut rng = Rng::new(sub as u64 | 1);
                for _ in 0..200 {
                    let dy = rng.range(0, 5) - rng.range(0, 6);
                    let m = if dy < 2 { 3 + dy / 2 } else { 3 };
                    if m < 1 {
                        continue;
                    }
                    let p = [o[0] + rng.range(0, m) - rng.range(0, m), o[1] + dy, o[2] + rng.range(0, m) - rng.range(0, m)];
                    if !matches!(w.get(p), AIR | WATER | ASSHUKU | ICE) {
                        continue;
                    }
                    let all = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]];
                    if all.iter().any(|d| w.get([p[0] + d[0], p[1] + d[1], p[2] + d[2]]) == AOGORI) {
                        w.set(p, AOGORI);
                        own.push(p);
                    }
                }
                blue.extend(own);
            }
        }
    }
    for p in blue {
        world.insert(p, AOGORI);
    }
    for (p, b) in world {
        let (lx, lz) = (p[0] - x0, p[2] - z0);
        if !(0..16).contains(&lx) || !(0..16).contains(&lz) || !(1..H as i32 - 1).contains(&p[1]) {
            continue;
        }
        let (lx, y, lz) = (lx as usize, p[1] as usize, lz as usize);
        let here = c.get(lx, y, lz);
        if matches!(here, AIR | WATER | ICE | SNOW | SNOW_LAYER | ASSHUKU | AOGORI) {
            c.set(lx, y, lz, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Les icebergs de Minecraft : au-dessus et au-dessous de la mer, de glace tassee couronnee parfois de neige ;
    /// les memes cases d'un chunk a l'autre ; de la glace bleue contre eux.
    #[test]
    fn icebergs_follow_minecraft() {
        let seed = Seed::new(20251, 4);
        let sea = seed.sea();
        // Un iceberg sur une mer profonde et plate.
        let mut floor: HashMap<(i32, i32), i32> = (-40..40).flat_map(|x| (-40..40).map(move |z| ((x, z), 80))).collect();
        let none = HashMap::new();
        let (mut above, mut below, mut tall) = (0, 0, 0);
        for n in 0..40u64 {
            let mut w = Sea { seed, floor: &mut floor, base: &none, placed: HashMap::new() };
            iceberg(&mut w, &mut Rng::new(n * 7 + 1), [0, sea, 0], ASSHUKU);
            for (p, b) in &w.placed {
                assert!(p[0].abs() <= 11 && p[2].abs() <= 11, "onze cases au plus : {p:?}");
                assert!(p[1] > sea - 18 && p[1] <= sea + 44, "{p:?}");
                if berg(*b) {
                    above += (p[1] >= sea) as usize;
                    below += (p[1] < sea) as usize;
                    tall = tall.max(p[1] - sea);
                }
            }
        }
        assert!(above > 1000 && below > 1000 && tall >= 10, "{above} {below} {tall}");
        // Dans le monde : un chunk d'iceberg et ses voisins portent la glace tassee au-dessus de la mer.
        let mut fl = HashMap::new();
        // Les mers gelees sont rares : une sur la grande grille, puis un iceberg autour.
        let (mx, mz) = (-400..400).flat_map(|i| (-400..400).map(move |j| (i * 64, j * 64))).find(|&(x, z)| frozen(column_pays(seed, x, z).1)).expect("une mer gelee");
        let (mcx, mcz) = (mx.div_euclid(16), mz.div_euclid(16));
        let found = (mcx - 60..mcx + 60).flat_map(|cx| (mcz - 60..mcz + 60).map(move |cz| (cx, cz))).find(|&(cx, cz)| !bergs_of(seed, cx, cz, &mut fl).is_empty());
        let (cx, cz) = found.expect("un iceberg");
        let mut ice = 0;
        for (dx, dz) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
            let c = crate::gen::generate(crate::gen::SURFACE, seed, cx + dx, cz + dz);
            ice += (sea as usize..H).map(|y| (0..16).flat_map(|z| (0..16).map(move |x| (x, z))).filter(|&(x, z)| matches!(c.get(x, y, z), ASSHUKU | AOGORI)).count()).sum::<usize>();
        }
        assert!(ice > 20, "{ice}");
    }
}

//! Les anagura, les galeries creusees apres le relief (E3 : les carvers `cave`, `cave_extra_underground` et `canyon`
//! de Minecraft 26.3, en nos propres mots), en generation 2 seulement :
//! - chaque chunk, a huit chunks a la ronde, tire ses departs : des vers (une chance sur 0,15, de 8 a 244 de haut),
//!   des vers profonds (0,07, de 8 a 111) et un ravin (0,01, de 74 a 131) ; le chunk ne creuse que ce qui tombe chez
//!   lui ;
//! - un depart de vers : jusqu'a quatorze tunnels (un tirage en cascade : rarement beaucoup), une fois sur quatre une
//!   salle ronde d'abord ; un tunnel serpente sur 84 a 112 pas, plus large au milieu, et se fend une fois en deux
//!   branches ; une galerie a son plancher (l'ellipsoide coupe plus ou moins bas) ;
//! - un ravin : une longue entaille trois fois plus haute que large, qui tourne a peine, aux parois en gradins ;
//! - on creuse la pierre, la terre, le sable, le gravier, la neige et les roches des pays (jamais l'eau, la glace ni
//!   le bois) ; la case creusee prend l'air, l'eau ou la lave de la nappe locale ; sous une herbe creusee, la terre
//!   devient herbe.
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::util::{hash, Rng};
use std::f32::consts::PI;

/// Les chunks a la ronde dont les galeries peuvent passer ici.
const RANGE: i32 = 8;
/// La longueur d'un tunnel ou d'un ravin, en pas ((4 x 2 - 1) x 16).
const REACH: i32 = 112;
/// Sous cette hauteur, la galerie se remplit de lave (−56 dans Minecraft).
const LAVA_BELOW: i32 = 8;

/// Les trois sortes de galeries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Worm,
    DeepWorm,
    Canyon,
}

impl Kind {
    fn chance(self) -> f32 {
        match self {
            Kind::Worm => 0.15,
            Kind::DeepWorm => 0.07,
            Kind::Canyon => 0.01,
        }
    }
}

/// Le chantier : le chunk et sa graine.
struct Site<'a> {
    c: &'a mut Chunk,
    seed: u32,
    /// G66 : la graine du monde, pour la nappe de Minecraft de la generation 4.
    world: crate::gen::Seed,
    x0: i32,
    z0: i32,
    hs: &'a [[i32; 16]; 16],
    /// Les cases deja creusees (une galerie n'en recreuse pas une).
    done: Vec<bool>,
}

fn between(rng: &mut Rng, a: f32, b: f32) -> f32 {
    a + rng.f() * (b - a)
}

/// Ce qu'une galerie peut creuser.
pub fn carvable(b: B) -> bool {
    matches!(b, STONE | SLATE | DIRT | GRASS | ARETSUCHI | SAND | GRAVEL | SNOW | BASALT | SUYAKI | NENDO | DORO | crate::kori::KONAYUKI)
        || crate::ishi::natural(b)
        || b == crate::ishi::block(crate::ishi::SAGAN)
        || b == crate::ishi::block(crate::ishi::HOKAI)
}

/// Creuse dans le chunk (`cx`, `cz`) les galeries qui y passent ; `hs` : la hauteur du sol de chaque colonne.
pub fn carve(c: &mut Chunk, world: crate::gen::Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16]) {
    let seed = world.n;
    let mut site = Site { c, seed, world, x0: cx * 16, z0: cz * 16, hs, done: vec![false; 16 * 16 * H] };
    for ncz in cz - RANGE..=cz + RANGE {
        for ncx in cx - RANGE..=cx + RANGE {
            for (k, kind) in [Kind::Worm, Kind::DeepWorm, Kind::Canyon].into_iter().enumerate() {
                let k = k as i32;
                let mut rng = Rng::new((hash(ncx, 300 + k, ncz, seed) as u64) << 32 | hash(ncz, 310 + k, ncx, seed) as u64);
                if rng.f() >= kind.chance() {
                    continue;
                }
                match kind {
                    Kind::Canyon => canyon(&mut site, &mut rng, ncx, ncz),
                    _ => worms(&mut site, &mut rng, ncx, ncz, kind == Kind::DeepWorm),
                }
            }
        }
    }
}

/// Le plancher d'une galerie de vers : l'ellipsoide n'est creuse qu'au-dessus de `floor` (de −1 a −0,4).
#[derive(Clone, Copy)]
enum Skip {
    Floor(f32),
    /// Les gradins d'un ravin : la largeur de chaque hauteur.
    Canyon,
}

fn worms(s: &mut Site, rng: &mut Rng, ncx: i32, ncz: i32, deep: bool) {
    let n = {
        let a = rng.range(0, 15) + 1;
        let b = rng.range(0, a) + 1;
        rng.range(0, b)
    };
    for _ in 0..n {
        let x = (ncx * 16 + rng.range(0, 16)) as f64;
        let y = rng.range(LAVA_BELOW, if deep { 112 } else { 245 }) as f64;
        let z = (ncz * 16 + rng.range(0, 16)) as f64;
        let hm = between(rng, 0.7, 1.4) as f64;
        let vm = between(rng, 0.8, 1.3) as f64;
        let floor = between(rng, -1.0, -0.4);
        let mut tunnels = 1;
        if rng.range(0, 4) == 0 {
            // La salle : un ellipsoide plus large que haut.
            let squash = between(rng, 0.1, 0.9) as f64;
            let r = 1.5 + (1.0 + rng.f() * 6.0) as f64;
            ellipsoid(s, x + 1.0, y, z, r, r * squash, Skip::Floor(floor), &[]);
            tunnels += rng.range(0, 4);
        }
        for _ in 0..tunnels {
            let yaw = rng.f() * PI * 2.0;
            let pitch = (rng.f() - 0.5) / 4.0;
            let mut thick = rng.f() * 2.0 + rng.f();
            if rng.range(0, 10) == 0 {
                thick *= rng.f() * rng.f() * 3.0 + 1.0;
            }
            let count = REACH - rng.range(0, REACH / 4);
            let sub = (rng.next() as u64) << 32 | rng.next() as u64;
            tunnel(s, sub, [x, y, z], [hm, vm], thick, yaw, pitch, 0, count, 1.0, floor);
        }
    }
}

/// Un tunnel de vers depuis `p`, du pas `from` au pas `count`.
#[allow(clippy::too_many_arguments)]
fn tunnel(s: &mut Site, seed: u64, p: [f64; 3], mult: [f64; 2], thick: f32, mut yaw: f32, mut pitch: f32, from: i32, count: i32, yscale: f64, floor: f32) {
    let mut rng = Rng::new(seed);
    let fork = rng.range(0, (count / 2).max(1)) + count / 4;
    let steep = rng.range(0, 6) == 0;
    let (mut turn, mut tilt) = (0.0f32, 0.0f32);
    let [mut x, mut y, mut z] = p;
    for j in from..count {
        let r = 1.5 + ((PI * j as f32 / count as f32).sin() * thick) as f64;
        let ry = r * yscale;
        let h = pitch.cos();
        x += (yaw.cos() * h) as f64;
        y += pitch.sin() as f64;
        z += (yaw.sin() * h) as f64;
        pitch *= if steep { 0.92 } else { 0.7 };
        pitch += tilt * 0.1;
        yaw += turn * 0.1;
        tilt *= 0.9;
        turn *= 0.75;
        tilt += (rng.f() - rng.f()) * rng.f() * 2.0;
        turn += (rng.f() - rng.f()) * rng.f() * 4.0;
        if j == fork && thick > 1.0 {
            for side in [-1.0f32, 1.0] {
                let sub = (rng.next() as u64) << 32 | rng.next() as u64;
                let t = rng.f() * 0.5 + 0.5;
                tunnel(s, sub, [x, y, z], mult, t, yaw + side * PI / 2.0, pitch / 3.0, j, count, 1.0, floor);
            }
            return;
        }
        if rng.range(0, 4) != 0 {
            if !reaches(s, x, z, j, count, thick) {
                return;
            }
            ellipsoid(s, x, y, z, r * mult[0], ry * mult[1], Skip::Floor(floor), &[]);
        }
    }
}

fn canyon(s: &mut Site, rng: &mut Rng, ncx: i32, ncz: i32) {
    let x = (ncx * 16 + rng.range(0, 16)) as f64;
    let y = rng.range(74, 132) as f64;
    let z = (ncz * 16 + rng.range(0, 16)) as f64;
    let mut yaw = rng.f() * PI * 2.0;
    let mut pitch = between(rng, -0.125, 0.125);
    // L'epaisseur en trapeze de 0 a 6 (plateau de 2).
    let thick = rng.f() * 4.0 + rng.f() * 2.0;
    let count = (REACH as f32 * between(rng, 0.75, 1.0)) as i32;
    let mut rng = Rng::new((rng.next() as u64) << 32 | rng.next() as u64);
    // Les gradins : la largeur change une hauteur sur trois.
    let mut widths = vec![1.0f32; H];
    let mut w = 1.0;
    for (i, slot) in widths.iter_mut().enumerate() {
        if i == 0 || rng.range(0, 3) == 0 {
            w = 1.0 + rng.f() * rng.f();
        }
        *slot = w * w;
    }
    let (mut turn, mut tilt) = (0.0f32, 0.0f32);
    let (mut x, mut y, mut z) = (x, y, z);
    for j in 0..count {
        let r = 1.5 + ((j as f32 * PI / count as f32).sin() * thick) as f64;
        let ry = r * 3.0;
        let r = r * between(&mut rng, 0.75, 1.0) as f64;
        let ry = ry * between(&mut rng, 0.75, 1.0) as f64;
        let h = pitch.cos();
        x += (yaw.cos() * h) as f64;
        y += pitch.sin() as f64;
        z += (yaw.sin() * h) as f64;
        pitch *= 0.7;
        pitch += tilt * 0.05;
        yaw += turn * 0.05;
        tilt *= 0.8;
        turn *= 0.5;
        tilt += (rng.f() - rng.f()) * rng.f() * 2.0;
        turn += (rng.f() - rng.f()) * rng.f() * 4.0;
        if rng.range(0, 4) != 0 {
            if !reaches(s, x, z, j, count, thick) {
                return;
            }
            ellipsoid(s, x, y, z, r, ry, Skip::Canyon, &widths);
        }
    }
}

/// La galerie peut-elle encore atteindre ce chunk avec les pas qui lui restent ?
fn reaches(s: &Site, x: f64, z: f64, j: i32, count: i32, thick: f32) -> bool {
    let (dx, dz) = (x - (s.x0 + 8) as f64, z - (s.z0 + 8) as f64);
    let left = (count - j) as f64;
    let reach = thick as f64 + 2.0 + 16.0;
    dx * dx + dz * dz - left * left <= reach * reach
}

#[allow(clippy::too_many_arguments)]
fn ellipsoid(s: &mut Site, x: f64, y: f64, z: f64, hr: f64, vr: f64, skip: Skip, widths: &[f32]) {
    let span = 16.0 + hr * 2.0;
    if (x - (s.x0 + 8) as f64).abs() > span || (z - (s.z0 + 8) as f64).abs() > span {
        return;
    }
    let lx0 = ((x - hr).floor() as i32 - s.x0 - 1).max(0);
    let lx1 = ((x + hr).floor() as i32 - s.x0).min(15);
    let lz0 = ((z - hr).floor() as i32 - s.z0 - 1).max(0);
    let lz1 = ((z + hr).floor() as i32 - s.z0).min(15);
    let y0 = ((y - vr).floor() as i32 - 1).max(1);
    let y1 = ((y + vr).floor() as i32 + 1).min(H as i32 - 8);
    for lx in lx0..=lx1 {
        let rx = ((s.x0 + lx) as f64 + 0.5 - x) / hr;
        for lz in lz0..=lz1 {
            let rz = ((s.z0 + lz) as f64 + 0.5 - z) / hr;
            if rx * rx + rz * rz >= 1.0 {
                continue;
            }
            for wy in (y0 + 1..=y1).rev() {
                let ry = (wy as f64 - 0.5 - y) / vr;
                let out = match skip {
                    Skip::Floor(f) => ry <= f as f64 || rx * rx + ry * ry + rz * rz >= 1.0,
                    Skip::Canyon => (rx * rx + rz * rz) * widths[(wy - 1).max(0) as usize] as f64 + ry * ry / 6.0 >= 1.0,
                };
                if !out {
                    dig(s, lx as usize, wy as usize, lz as usize);
                }
            }
        }
    }
}

/// Creuse une case : l'air, l'eau ou la lave de la nappe ; l'herbe creusee passe a la terre de dessous.
fn dig(s: &mut Site, lx: usize, y: usize, lz: usize) {
    let i = crate::chunk::idx(lx, y, lz);
    if s.done[i] {
        return;
    }
    let b = s.c.get(lx, y, lz);
    if !carvable(b) || s.c.get(lx, y + 1, lz) == WATER {
        return;
    }
    let (x, z) = (s.x0 + lx as i32, s.z0 + lz as i32);
    let fill = if (y as i32) < LAVA_BELOW {
        LAVA
    } else if s.world.gen() >= 4 {
        // G66 : la nappe de Minecraft, a densite nulle ; une barriere laisse la roche.
        match crate::chikei::aquifer_mc(s.world, x, y as i32, z, 0.0) {
            0 => AIR,
            1 => WATER,
            2 => LAVA,
            _ => return,
        }
    } else {
        match crate::chikei::aquifer(s.seed, x, y as i32, z, s.hs[lz][lx]) {
            0 => AIR,
            1 => WATER,
            _ => LAVA,
        }
    };
    s.done[i] = true;
    s.c.set(lx, y, lz, fill);
    s.c.m[i] = 0;
    if b == GRASS && y > 0 && s.c.get(lx, y - 1, lz) == DIRT {
        s.c.set(lx, y - 1, lz, GRASS);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// E3 : des galeries creusees, ni dans l'eau ni dans la roche-mere, et toujours les memes.
    #[test]
    fn worms_and_canyons_dig_the_rock() {
        let full = || {
            let mut c = Chunk::new();
            for y in 1..200 {
                for z in 0..16 {
                    for x in 0..16 {
                        c.set(x, y, z, if y > 190 { WATER } else { STONE });
                    }
                }
            }
            c.set(0, 0, 0, BEDROCK);
            c
        };
        let hs = [[190i32; 16]; 16];
        let mut dug = 0;
        let mut seen = 0;
        for k in 0..12 {
            let mut c = full();
            carve(&mut c, crate::gen::Seed::new(77, 2), k * 3, -k, &hs);
            let mut again = full();
            carve(&mut again, crate::gen::Seed::new(77, 2), k * 3, -k, &hs);
            assert!(c.b == again.b, "toujours les memes galeries");
            let base = full();
            let n = (0..16 * 16 * H).filter(|&i| c.b[i] != base.b[i]).count();
            dug += n;
            seen += (n > 0) as usize;
            assert_eq!(c.get(0, 0, 0), BEDROCK);
            for y in 191..200 {
                assert_eq!(c.get(5, y, 5), WATER, "l'eau ne se creuse pas");
            }
        }
        assert!(seen >= 6 && dug > 1000, "des galeries dans la plupart des chunks : {seen} chunks, {dug} cases");
        assert!(carvable(STONE) && carvable(GRASS) && !carvable(WATER) && !carvable(ICE) && !carvable(BEDROCK) && !carvable(LOG));
    }
}

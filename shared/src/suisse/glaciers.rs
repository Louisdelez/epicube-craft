//! Les glaciers de la Suisse (lot A7) : sous la neige et le neve, un corps de glace bleue (`GLACE_GLACIER`), qui fond
//! au chaud ; des crevasses en travers, dont certaines se cachent sous un pont de neige qui cede sous le pied (le
//! serveur s'en charge, `suisse_glace`) ; des seracs sur les pentes raides ; des moraines de gravier sur les bords et au
//! front ; et au front, la ou sort le torrent, une grotte de glace qui remonte sous la langue.
//!
//! Au Coeur du Grand Glacier (`merveilles`), la glace descend plus bas et les crevasses se serrent.
use super::contrees::GRAND_GLACIER;
use super::eaux::Torrent;
use crate::apport::{GLACE_GLACIER, PONT_NEIGE};
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::{Pays, Seed};
use crate::util::{hash, noise2};

/// Jusqu'ou porte une moraine, depuis le bord de la glace.
const MORAINE: i32 = 6;
/// L'epaisseur du corps de glace bleue sous le neve, et au Coeur du Grand Glacier.
const EPAIS: i32 = 9;
const EPAIS_COEUR: i32 = 16;

/// La crevasse de cette colonne de glacier : sa profondeur, et si un pont de neige la couvre. None : pas de crevasse.
pub fn crevasse(seed: Seed, x: i32, z: i32, coeur: bool) -> Option<(i32, bool)> {
    let (fx, fz) = (x as f64, z as f64);
    let n = |k: f64, g: u32| noise2(fx / k, fz / k, seed.wrapping_add(g)) as f64;
    // Elles courent en travers de la pente : un sens qui tourne lentement, des rangees paralleles.
    let sens = n(260.0, 0x5E50) * std::f64::consts::PI;
    let pas = if coeur { 9.0 } else { 14.0 };
    let s = fx * sens.cos() + fz * sens.sin();
    let rang = (s / pas + 0.35 * n(40.0, 0x5E51)).rem_euclid(1.0);
    let large = if coeur { 1.9 } else { 1.45 } / pas;
    // Des morceaux de rangee : on passe toujours au bout.
    if rang >= large || n(23.0, 0x5E52) < if coeur { -0.15 } else { 0.08 } {
        return None;
    }
    let profond = 6 + (hash(x, 0x5E53, z, seed.n) % 4) as i32 + if coeur { 5 } else { 0 };
    Some((profond, n(7.0, 0x5E54) > 0.2))
}

/// Pose la glace, les crevasses, les seracs, les moraines et les grottes de glace de ce chunk.
pub(super) fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], pays: &[[Pays; 16]; 16], a: &super::Autour) {
    let (x0, z0, mer) = (cx * 16, cz * 16, seed.sea());
    let haut = (0..16).flat_map(|z| (0..16).map(move |x| (z, x))).any(|(z, x)| pays[z][x] == GRAND_GLACIER || hs[z][x] - mer > 110);
    if !haut {
        return;
    }
    // Le glacier autour du chunk, pour les moraines et les bords.
    const L: i32 = 16 + 2 * MORAINE + 2;
    let m = MORAINE + 1;
    let mut glace = [[false; L as usize]; L as usize];
    for (dz, ligne) in glace.iter_mut().enumerate() {
        for (dx, g) in ligne.iter_mut().enumerate() {
            let (x, z) = (x0 - m + dx as i32, z0 - m + dz as i32);
            let (lx, lz) = (x - x0, z - z0);
            *g = if (0..16).contains(&lx) && (0..16).contains(&lz) { pays[lz as usize][lx as usize] == GRAND_GLACIER } else { a.colonne(x, z).1 == GRAND_GLACIER };
        }
    }
    let est_glace = |x: i32, z: i32| glace[(z - z0 + m) as usize][(x - x0 + m) as usize];
    let coeurs: Vec<_> = super::merveilles::autour(seed, x0, z0, x0 + 15, z0 + 15).into_iter().filter(|w| w.sorte == super::merveilles::Sorte::Glacier).collect();
    let raide = |lx: usize, lz: usize| {
        let h = |x: usize, z: usize| hs[z.min(15)][x.min(15)];
        h(lx, lz + 1) - h(lx, lz.saturating_sub(1)) >= 4 || h(lx.saturating_sub(1), lz) - h(lx + 1, lz) >= 4 || h(lx, lz.saturating_sub(1)) - h(lx, lz + 1) >= 5 || h(lx + 1, lz) - h(lx.saturating_sub(1), lz) >= 5
    };
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
        if h + 8 >= H as i32 || h < 20 {
            continue;
        }
        if pays[lz][lx] == GRAND_GLACIER {
            let coeur = coeurs.iter().any(|w| w.glacier(x, z));
            // Le corps de glace bleue, sous trois blocs de neige et de neve.
            let epais = if coeur { EPAIS_COEUR } else { EPAIS };
            for y in (h - 2 - epais).max(2)..=h - 3 {
                let cur = ch.get(lx, y as usize, lz);
                if opaque(cur) && cur != BEDROCK {
                    ch.set(lx, y as usize, lz, GLACE_GLACIER);
                }
            }
            if raide(lx, lz) {
                // Un serac : un bloc de glace dresse sur la pente.
                let r = hash(x, 0x5E55, z, seed.n);
                if r % if coeur { 4 } else { 7 } == 0 {
                    for k in 1..=1 + (r >> 8) as i32 % 4 {
                        if ch.get(lx, (h + k) as usize, lz) == AIR {
                            ch.set(lx, (h + k) as usize, lz, GLACE_GLACIER);
                        }
                    }
                }
                continue;
            }
            // Une crevasse, loin des bords de la glace.
            let dedans = [(2, 0), (-2, 0), (0, 2), (0, -2)].iter().all(|(dx, dz)| est_glace(x + dx, z + dz));
            if let Some((profond, pont)) = crevasse(seed, x, z, coeur).filter(|_| dedans) {
                let profond = profond.min(epais + 2);
                for y in h - profond + 1..=h {
                    ch.set(lx, y as usize, lz, AIR);
                }
                ch.set(lx, (h - profond) as usize, lz, GLACE_GLACIER);
                if pont {
                    ch.set(lx, h as usize, lz, PONT_NEIGE);
                }
            }
            continue;
        }
        // Une moraine : une levee de gravier et de blocs au bord de la glace.
        let mut d = i32::MAX;
        for dz in -MORAINE..=MORAINE {
            for dx in -MORAINE..=MORAINE {
                if est_glace(x + dx, z + dz) {
                    d = d.min(dx.abs().max(dz.abs()));
                }
            }
        }
        if d > MORAINE || h - mer < 90 || !opaque(ch.get(lx, h as usize, lz)) || ch.get(lx, h as usize + 1, lz) != AIR {
            continue;
        }
        let r = hash(x, 0x5E56, z, seed.n);
        let bloc = |k: u32| if k % 5 == 0 { COBBLE } else { GRAVEL };
        for y in h - 2..=h {
            ch.set(lx, y as usize, lz, bloc(r >> (y - h + 2) as u32));
        }
        let levee = [0, 1, 2, 2, 2, 1, 0][d.clamp(0, 6) as usize] + (r >> 12 & 1) as i32 * (d > 1 && d < 5) as i32;
        for k in 1..=levee {
            ch.set(lx, (h + k) as usize, lz, bloc(r >> (8 + k) as u32));
        }
    }
    // Les grottes de glace, au front des glaciers d'ou sort un torrent.
    for t in super::eaux::autour(seed, x0 - 48, z0 - 48, x0 + 63, z0 + 63).iter().filter(|t| t.glacier) {
        grotte_de_glace(ch, seed, (x0, z0), t);
    }
}

/// Le trace d'une grotte de glace : du front, il remonte la langue du glacier ; le plancher reste au niveau de l'eau du
/// torrent, qui sort par un filet au milieu.
pub fn trace_de_la_grotte(seed: Seed, t: &Torrent) -> (Vec<[f64; 2]>, i32) {
    let f = t.lit[0];
    let sol = f[1] as i32;
    let mut v = vec![[f[0], f[2]]];
    let mut long = 0.0;
    for p in t.langue.iter().rev() {
        let q = v[v.len() - 1];
        long += ((p[0] - q[0]).powi(2) + (p[2] - q[1]).powi(2)).sqrt();
        let dessus = super::eaux::colonne(seed, p[0] as i32, p[2] as i32).h;
        if long > 44.0 || dessus - sol > 13 {
            break;
        }
        v.push([p[0], p[2]]);
    }
    (v, sol)
}

fn grotte_de_glace(ch: &mut Chunk, seed: Seed, (x0, z0): (i32, i32), t: &Torrent) {
    let (v, sol) = trace_de_la_grotte(seed, t);
    if v.len() < 2 {
        return;
    }
    for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
        let (fx, fz) = ((x0 + lx as i32) as f64 + 0.5, (z0 + lz as i32) as f64 + 0.5);
        let d = v.windows(2).map(|w| {
            let (ux, uz) = (w[1][0] - w[0][0], w[1][1] - w[0][1]);
            let l2 = (ux * ux + uz * uz).max(1e-6);
            let s = (((fx - w[0][0]) * ux + (fz - w[0][1]) * uz) / l2).clamp(0.0, 1.0);
            ((fx - w[0][0] - ux * s).powi(2) + (fz - w[0][1] - uz * s).powi(2)).sqrt()
        });
        let d = d.fold(f64::MAX, f64::min);
        if d > 4.2 {
            continue;
        }
        let voute = if d < 1.6 { 3 } else { 2 };
        for y in sol - 1..=sol + 5 {
            if y < 2 || y >= H as i32 - 1 {
                continue;
            }
            let cur = ch.get(lx, y as usize, lz);
            if d < 2.6 && (sol..=sol + voute).contains(&y) {
                ch.set(lx, y as usize, lz, AIR);
            } else if d < 2.6 && y == sol - 1 {
                // Le torrent sort de la grotte par un filet d'eau au milieu du plancher.
                ch.set(lx, y as usize, lz, if d < 0.9 { WATER } else { GRAVEL });
            } else if opaque(cur) && cur != BEDROCK && cur != GRAVEL {
                ch.set(lx, y as usize, lz, GLACE_GLACIER);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, SUISSE};

    /// A7 : on traverse un glacier a pied, d'un bord a l'autre en passant par son coeur, sans jamais marcher sur un
    /// pont de neige ; pour chaque graine, dans au moins un sens sur quatre. Les bords sont pris sur la glace, a cinq
    /// blocs de la rive : au-dela, ce sont souvent des falaises.
    #[test]
    fn on_traverse_un_glacier_a_pied() {
        let mut faits = Vec::new();
        for g in [7u32, 2026] {
            let seed = graine(Seed::current(g), SUISSE);
            let p = super::super::merveilles::chercher(seed, super::super::merveilles::Sorte::Glacier, 0, 3000).expect("un glacier");
            for s in [[1, 0], [0, 1], [1, 1], [1, -1]] {
                let rive = |k: i32| (4..260).find(|d| crate::suisse::colonne(seed, p[0] + k * s[0] * d, p[2] + k * s[1] * d).1 != GRAND_GLACIER);
                let (Some(da), Some(db)) = (rive(-1), rive(1)) else { continue };
                if da + db < 50 {
                    continue;
                }
                let bord = |k: i32, d: i32| {
                    let q = [p[0] + k * s[0] * (d - 5), p[2] + k * s[1] * (d - 5)];
                    [q[0], crate::suisse::colonne(seed, q[0], q[1]).0 + 1, q[1]]
                };
                faits.push((g, seed, bord(-1, da), bord(1, db)));
            }
        }
        let bons = crate::util::en_parallele(&faits, |(_, seed, a, b)| super::super::grottes::tests::a_pied(*seed, *a, *b, 220));
        for ((g, _, a, b), ok) in faits.iter().zip(&bons) {
            println!("graine {g} : de {a:?} a {b:?} : {}", if *ok { "on traverse" } else { "on bute" });
        }
        for g in [7u32, 2026] {
            assert!(faits.iter().zip(&bons).any(|(f, ok)| f.0 == g && *ok), "graine {g} : on ne traverse le glacier dans aucun sens");
        }
    }

    /// Le Coeur du Grand Glacier a ses crevasses, ses ponts de neige et sa glace bleue.
    #[test]
    fn le_glacier_a_ses_crevasses_et_ses_ponts() {
        let seed = graine(Seed::current(7), SUISSE);
        let p = super::super::merveilles::chercher(seed, super::super::merveilles::Sorte::Glacier, 0, 3000).unwrap();
        let (mut ponts, mut bleue, mut trous) = (0, 0, 0);
        for k in 0..25 {
            let c = crate::gen::generate(SUISSE, seed, p[0].div_euclid(16) + k % 5 - 2, p[2].div_euclid(16) + k / 5 - 2);
            ponts += c.b.iter().filter(|b| **b == PONT_NEIGE).count();
            bleue += c.b.iter().filter(|b| **b == GLACE_GLACIER).count();
        }
        for dz in -60..60 {
            for dx in -60..60 {
                trous += crevasse(seed, p[0] + dx, p[2] + dz, true).is_some() as i32;
            }
        }
        assert!(ponts > 20 && bleue > 5000 && trous > 300, "{ponts} ponts, {bleue} glaces bleues, {trous} colonnes de crevasse");
    }

    /// Au front d'un glacier, la grotte de glace remonte sous la langue : de l'air sous une voute de glace bleue.
    #[test]
    fn une_grotte_de_glace_s_ouvre_au_front() {
        let mut voutes = 0;
        for g in [7u32, 2026, 99_173] {
            let seed = graine(Seed::current(g), SUISSE);
            for t in super::super::eaux::tests::torrents(seed).iter().filter(|t| t.glacier).take(6) {
                let (v, sol) = trace_de_la_grotte(seed, t);
                let mut couvert = 0;
                for p in &v {
                    let (x, z) = (p[0].floor() as i32, p[1].floor() as i32);
                    let c = crate::gen::generate(SUISSE, seed, x.div_euclid(16), z.div_euclid(16));
                    let b = |y: i32| c.get(x.rem_euclid(16) as usize, y as usize, z.rem_euclid(16) as usize);
                    if b(sol + 1) == AIR && (sol + 3..sol + 8).any(|y| b(y) == GLACE_GLACIER) {
                        couvert += 1;
                    }
                }
                voutes += (couvert >= 3) as i32;
            }
        }
        assert!(voutes >= 3, "{voutes} grottes de glace");
    }
}

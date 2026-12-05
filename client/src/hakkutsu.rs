//! Les motifs des tessons de haniwa (D16i ; les regles dans `shared::hakkutsu`) : vingt-trois pictogrammes a
//! nous, traces en formes simples (cercles, traits, triangles), comme on graverait l'argile. `motif(k, u, v)` dit si
//! le point (u, v) de la face (de 0 a 1, v vers le bas) est grave.
use std::f32::consts::TAU;

/// Le point est-il a moins de `w` du segment (a, b) ?
fn seg(u: f32, v: f32, a: (f32, f32), b: (f32, f32), w: f32) -> bool {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let t = (((u - a.0) * dx + (v - a.1) * dy) / (dx * dx + dy * dy).max(1e-6)).clamp(0.0, 1.0);
    (u - a.0 - t * dx).hypot(v - a.1 - t * dy) < w
}

fn disc(u: f32, v: f32, c: (f32, f32), r: f32) -> bool {
    (u - c.0).hypot(v - c.1) < r
}

fn ring(u: f32, v: f32, c: (f32, f32), r: f32, w: f32) -> bool {
    ((u - c.0).hypot(v - c.1) - r).abs() < w
}

fn rect(u: f32, v: f32, x0: f32, y0: f32, x1: f32, y1: f32) -> bool {
    (x0..x1).contains(&u) && (y0..y1).contains(&v)
}

fn tri(u: f32, v: f32, a: (f32, f32), b: (f32, f32), c: (f32, f32)) -> bool {
    let side = |p: (f32, f32), q: (f32, f32)| (q.0 - p.0) * (v - p.1) - (q.1 - p.1) * (u - p.0);
    let (s1, s2, s3) = (side(a, b), side(b, c), side(c, a));
    (s1 >= 0.0 && s2 >= 0.0 && s3 >= 0.0) || (s1 <= 0.0 && s2 <= 0.0 && s3 <= 0.0)
}

/// Un coeur plein, centre en (0.5, 0.48).
fn heart(u: f32, v: f32) -> bool {
    let (x, y) = ((u - 0.5) * 2.7, (0.44 - v) * 2.7);
    let a = x * x + y * y - 1.0;
    a * a * a - x * x * y * y * y < 0.0
}

/// Le trait des contours.
const W: f32 = 0.055;

/// Le motif `k` est-il grave en (u, v) ?
pub fn motif(k: usize, u: f32, v: f32) -> bool {
    match k {
        // Tsuribito : la canne, la ligne, l'hamecon, un poisson qui monte.
        0 => {
            seg(u, v, (0.12, 0.88), (0.62, 0.14), W)
                || seg(u, v, (0.62, 0.14), (0.66, 0.58), 0.025)
                || (ring(u, v, (0.6, 0.6), 0.07, 0.025) && v > 0.6)
                || (disc(u, v, (0.72, 0.84), 0.1) && !disc(u, v, (0.72, 0.84), 0.04))
        }
        // Yumitori : l'arc tendu, sa corde, la fleche et sa pointe.
        1 => {
            (ring(u, v, (0.72, 0.5), 0.42, W) && u < 0.46)
                || seg(u, v, (0.4, 0.14), (0.4, 0.86), 0.022)
                || seg(u, v, (0.12, 0.5), (0.82, 0.5), 0.03)
                || tri(u, v, (0.92, 0.5), (0.78, 0.4), (0.78, 0.6))
        }
        // Banzai : un homme les bras leves.
        2 => {
            disc(u, v, (0.5, 0.2), 0.1)
                || seg(u, v, (0.5, 0.3), (0.5, 0.64), W)
                || seg(u, v, (0.5, 0.42), (0.24, 0.14), W)
                || seg(u, v, (0.5, 0.42), (0.76, 0.14), W)
                || seg(u, v, (0.5, 0.64), (0.32, 0.9), W)
                || seg(u, v, (0.5, 0.64), (0.68, 0.9), W)
        }
        // Tsurugi : la lame, la garde, la poignee.
        3 => {
            seg(u, v, (0.3, 0.72), (0.84, 0.16), 0.065)
                || seg(u, v, (0.18, 0.6), (0.42, 0.84), W)
                || seg(u, v, (0.3, 0.72), (0.12, 0.9), W)
        }
        // Kusushi : le tokkuri du remede, son goulot, sa levre.
        4 => disc(u, v, (0.5, 0.66), 0.24) || rect(u, v, 0.42, 0.22, 0.58, 0.48) || rect(u, v, 0.36, 0.14, 0.64, 0.22),
        // Honō : une flamme, son coeur vide.
        5 => (disc(u, v, (0.5, 0.66), 0.22) || tri(u, v, (0.29, 0.62), (0.71, 0.62), (0.5, 0.1))) && !disc(u, v, (0.5, 0.7), 0.09),
        // Chōchin : la lanterne hantee, ses yeux, sa bouche, ses cercles.
        6 => {
            let (x, y) = ((u - 0.5) / 0.32, (v - 0.5) / 0.36);
            let r = x.hypot(y);
            ((0.82..1.0).contains(&r))
                || disc(u, v, (0.4, 0.44), 0.06)
                || disc(u, v, (0.6, 0.44), 0.06)
                || seg(u, v, (0.38, 0.64), (0.62, 0.64), 0.035)
                || rect(u, v, 0.38, 0.06, 0.62, 0.15)
                || rect(u, v, 0.38, 0.85, 0.62, 0.94)
        }
        // Tabibito : la montagne enneigee et le soleil, au bout du chemin.
        7 => {
            (tri(u, v, (0.1, 0.84), (0.86, 0.84), (0.48, 0.22)) && !(v < 0.4 && v > 0.3))
                || disc(u, v, (0.82, 0.2), 0.08)
                || seg(u, v, (0.48, 0.86), (0.62, 0.96), 0.03)
        }
        // Uzu : un tourbillon.
        8 => {
            let (dx, dy) = (u - 0.5, v - 0.5);
            let r = dx.hypot(dy);
            let a = dy.atan2(dx).rem_euclid(TAU);
            r < 0.42 && (0..4).any(|n| (r - (a / TAU + n as f32) * 0.11).abs() < 0.03)
        }
        // Tomo : deux amis, la main dans la main.
        9 => {
            disc(u, v, (0.3, 0.28), 0.09)
                || disc(u, v, (0.7, 0.28), 0.09)
                || seg(u, v, (0.3, 0.37), (0.3, 0.88), W)
                || seg(u, v, (0.7, 0.37), (0.7, 0.88), W)
                || seg(u, v, (0.3, 0.5), (0.7, 0.5), 0.04)
        }
        // Kamaitachi : les coups de vent qui s'enroulent.
        10 => {
            seg(u, v, (0.1, 0.28), (0.6, 0.28), W)
                || (ring(u, v, (0.6, 0.4), 0.12, W) && (u > 0.6 || v < 0.4))
                || seg(u, v, (0.2, 0.55), (0.86, 0.55), W)
                || seg(u, v, (0.1, 0.8), (0.5, 0.8), W)
                || (ring(u, v, (0.5, 0.7), 0.1, W) && (u > 0.5 || v > 0.7))
        }
        // Kokoro : un coeur.
        11 => heart(u, v),
        // Shitsuren : le coeur fendu.
        12 => {
            // Les deux moities s'ecartent de part et d'autre d'une fente en zigzag.
            let zig = 0.5 + 0.06 * (v * 22.0).sin();
            (u < zig - 0.04 && heart(u + 0.08, v - 0.04)) || (u > zig + 0.04 && heart(u - 0.08, v + 0.04))
        }
        // Tōboe : le chien-loup qui hurle a la lune.
        13 => {
            disc(u, v, (0.8, 0.18), 0.1)
                || tri(u, v, (0.18, 0.92), (0.58, 0.92), (0.64, 0.26))
                || tri(u, v, (0.28, 0.62), (0.34, 0.4), (0.44, 0.62))
        }
        // Kōfu : la pioche.
        14 => {
            seg(u, v, (0.22, 0.88), (0.62, 0.3), W)
                || (ring(u, v, (0.62, 0.62), 0.42, 0.06) && v < 0.34 && u > 0.26)
        }
        // Nageki : le visage qui pleure.
        15 => {
            ring(u, v, (0.5, 0.5), 0.34, 0.04)
                || seg(u, v, (0.32, 0.38), (0.44, 0.44), 0.03)
                || seg(u, v, (0.68, 0.38), (0.56, 0.44), 0.03)
                || disc(u, v, (0.37, 0.56), 0.045)
                || (ring(u, v, (0.5, 0.8), 0.15, 0.03) && v < 0.74)
        }
        // Hōjō : le coffre plein, son couvercle et sa serrure.
        16 => {
            let edge = rect(u, v, 0.16, 0.34, 0.84, 0.82) && !rect(u, v, 0.22, 0.4, 0.78, 0.76);
            edge || seg(u, v, (0.16, 0.5), (0.84, 0.5), 0.03) || disc(u, v, (0.5, 0.52), 0.07) || (ring(u, v, (0.5, 0.34), 0.34, 0.03) && v < 0.34 && (0.16..0.84).contains(&u))
        }
        // Takara : la pierre precieuse et ses facettes.
        17 => {
            let gem = (u - 0.5).abs() / 0.34 + (v - 0.52).abs() / 0.4 < 1.0;
            gem && !seg(u, v, (0.18, 0.42), (0.82, 0.42), 0.025) && !seg(u, v, (0.5, 0.42), (0.5, 0.92), 0.02)
        }
        // Kezuri : la hache.
        18 => seg(u, v, (0.28, 0.9), (0.56, 0.14), W) || tri(u, v, (0.5, 0.18), (0.86, 0.08), (0.8, 0.5)) || tri(u, v, (0.5, 0.18), (0.8, 0.5), (0.46, 0.36)),
        // Inaho : la gerbe de riz liee.
        19 => {
            let ear = |c: (f32, f32)| disc(u, v, c, 0.05);
            seg(u, v, (0.5, 0.9), (0.28, 0.24), 0.03)
                || seg(u, v, (0.5, 0.9), (0.5, 0.18), 0.03)
                || seg(u, v, (0.5, 0.9), (0.72, 0.24), 0.03)
                || [(0.26, 0.2), (0.3, 0.3), (0.5, 0.12), (0.46, 0.24), (0.74, 0.2), (0.7, 0.3)].into_iter().any(ear)
                || rect(u, v, 0.38, 0.58, 0.62, 0.65)
        }
        // Yadori : le pin qui abrite.
        20 => {
            tri(u, v, (0.18, 0.66), (0.82, 0.66), (0.5, 0.32)) || tri(u, v, (0.26, 0.44), (0.74, 0.44), (0.5, 0.1)) || rect(u, v, 0.44, 0.66, 0.56, 0.9)
        }
        // Dokuro : la tete de mort.
        21 => {
            let head = disc(u, v, (0.5, 0.42), 0.3) || rect(u, v, 0.34, 0.6, 0.66, 0.82);
            head && !disc(u, v, (0.39, 0.42), 0.08) && !disc(u, v, (0.61, 0.42), 0.08) && !tri(u, v, (0.5, 0.52), (0.45, 0.62), (0.55, 0.62)) && !(v > 0.7 && ((u - 0.34) / 0.08).fract() < 0.3)
        }
        // Hanaiki : le baku qui souffle par sa trompe.
        22 => {
            let head = disc(u, v, (0.38, 0.44), 0.24) && !disc(u, v, (0.32, 0.38), 0.045);
            head || seg(u, v, (0.56, 0.5), (0.78, 0.76), 0.07) || disc(u, v, (0.88, 0.86), 0.045) || disc(u, v, (0.92, 0.72), 0.035) || tri(u, v, (0.24, 0.24), (0.3, 0.1), (0.38, 0.22))
        }
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D16i : chaque motif grave une part raisonnable de sa face, et deux motifs ne se ressemblent pas.
    #[test]
    fn every_motif_is_its_own() {
        let grid = |k: usize| (0..32 * 32).map(|i| motif(k, ((i % 32) as f32 + 0.5) / 32.0, ((i / 32) as f32 + 0.5) / 32.0)).collect::<Vec<bool>>();
        let all: Vec<Vec<bool>> = (0..shared::hakkutsu::MOTIFS.len()).map(grid).collect();
        for (k, g) in all.iter().enumerate() {
            let n = g.iter().filter(|b| **b).count();
            assert!((60..700).contains(&n), "motif {k} : {n} points");
        }
        for a in 0..all.len() {
            for b in a + 1..all.len() {
                let same = all[a].iter().zip(&all[b]).filter(|(x, y)| x == y).count();
                assert!(same < 32 * 32 - 60, "les motifs {a} et {b} se ressemblent trop");
            }
        }
    }
}

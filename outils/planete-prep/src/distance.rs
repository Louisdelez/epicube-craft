// La distance de chaque point d'une grille au point « plein » le plus proche, exacte (Felzenszwalb et Huttenlocher),
// avec des pas differents dans les deux sens : un degre de longitude retrecit vers les poles.

/// Pour chaque point : sa distance (infinie au-dela de `max`) et le rang du point plein le plus proche.
pub fn proches(plein: impl Fn(usize) -> bool, l: usize, h: usize, dx: f32, dy: f32, max: f32) -> (Vec<f32>, Vec<u32>) {
    const LOIN: u16 = u16::MAX;
    // Dans chaque colonne : a combien de rangees est le plein le plus proche, et de quel cote.
    let mut gap = vec![LOIN; l * h];
    let mut dessous = vec![false; l * h];
    let borne = (max / dy).ceil() as u16;
    for y in 0..h {
        for x in 0..l {
            let k = y * l + x;
            if plein(k) {
                gap[k] = 0;
            } else if y > 0 && gap[k - l] < borne {
                gap[k] = gap[k - l] + 1;
            }
        }
    }
    for y in (0..h.saturating_sub(1)).rev() {
        for x in 0..l {
            let k = y * l + x;
            let b = gap[k + l];
            if b < borne && b + 1 < gap[k] {
                gap[k] = b + 1;
                dessous[k] = true;
            }
        }
    }
    let mut d = vec![f32::INFINITY; l * h];
    let mut qui = vec![u32::MAX; l * h];
    // Puis dans chaque rangee : l'enveloppe basse des paraboles.
    let (mut som, mut lim) = (vec![0usize; l], vec![0f32; l + 1]);
    for y in 0..h {
        let g = &gap[y * l..y * l + l];
        let f = |x: usize| (g[x] as f32 * dy).powi(2);
        let mut n = 0usize;
        for q in (0..l).filter(|&q| g[q] != LOIN) {
            let xq = q as f32 * dx;
            loop {
                if n == 0 {
                    (som[0], lim[0]) = (q, f32::NEG_INFINITY);
                    n = 1;
                    break;
                }
                let p = som[n - 1];
                let xp = p as f32 * dx;
                let s = ((f(q) - f(p)) / (xq - xp) + xq + xp) / 2.0;
                if s <= lim[n - 1] {
                    n -= 1;
                } else {
                    (som[n], lim[n]) = (q, s);
                    n += 1;
                    break;
                }
            }
        }
        if n == 0 {
            continue;
        }
        let mut s = 0;
        for x in 0..l {
            let xx = x as f32 * dx;
            while s + 1 < n && lim[s + 1] < xx {
                s += 1;
            }
            let p = som[s];
            let e = ((xx - p as f32 * dx).powi(2) + f(p)).sqrt();
            if e <= max {
                let k = y * l + x;
                d[k] = e;
                let kp = y * l + p;
                let g = gap[kp] as usize;
                qui[k] = if dessous[kp] { kp + g * l } else { kp - g * l } as u32;
            }
        }
    }
    (d, qui)
}

#[cfg(test)]
mod essais {
    #[test]
    fn la_distance_est_celle_qu_on_mesure_a_la_main() {
        let (l, h, dx, dy) = (40usize, 30usize, 1.3f32, 2.1f32);
        let pleins: Vec<usize> = vec![3 * l + 5, 3 * l + 30, 17 * l + 12, 29 * l + 39, 20 * l + 12];
        let (d, qui) = super::proches(|k| pleins.contains(&k), l, h, dx, dy, 25.0);
        for k in 0..l * h {
            let a = |p: usize| (((k % l) as f32 - (p % l) as f32) * dx).hypot(((k / l) as f32 - (p / l) as f32) * dy);
            let vrai = pleins.iter().map(|&p| a(p)).fold(f32::INFINITY, f32::min);
            if vrai <= 24.9 {
                assert!((d[k] - vrai).abs() < 1e-3, "{k} : {} au lieu de {vrai}", d[k]);
                assert!((a(qui[k] as usize) - vrai).abs() < 1e-3);
            } else if vrai > 25.1 {
                assert!(d[k].is_infinite());
            }
        }
    }
}

//! La carte du monde que montre le jeu pour choisir ou naitre (lot J4) : la recette vue de loin, 2 048 x 1 024 points, un
//! tous les vingt kilometres a l'equateur. `carte-du-monde <recette> <image.ppm>`, puis `magick image.ppm -colors 96 png`.
use planete_recette::Recette;
use std::io::Write;

const W: usize = 2048;
const H: usize = 1024;

fn melange(a: [f64; 3], b: [f64; 3], k: f64) -> [f64; 3] {
    let k = k.clamp(0.0, 1.0);
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * k)
}

/// La couleur d'un climat de Koppen-Geiger, de 1 a 30.
fn sol(climat: u8) -> [f64; 3] {
    let c: u32 = match climat {
        1 | 2 => 0x2F7A2E,
        3 => 0x7FA03C,
        4 | 5 => 0xDCC07E,
        6 | 7 => 0xBFAE62,
        8..=10 => 0x86A04A,
        11..=16 => 0x5E9A40,
        17..=24 => 0x5B8C46,
        25..=28 => 0x3F6E44,
        29 => 0x93997A,
        _ => 0xF0F6FA,
    };
    [c >> 16 & 255, c >> 8 & 255, c & 255].map(f64::from)
}

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let r = Recette::ouvrir(std::path::Path::new(&a[1]));
    let place = |i: i64, j: i64| (90.0 - (j.clamp(0, H as i64 - 1) as f64 + 0.5) * 180.0 / H as f64, (i.rem_euclid(W as i64) as f64 + 0.5) * 360.0 / W as f64 - 180.0);
    let rangees: Vec<Vec<(f64, bool, u8)>> = {
        let suite = std::sync::atomic::AtomicUsize::new(0);
        let faites = std::sync::Mutex::new(vec![Vec::new(); H]);
        std::thread::scope(|s| {
            for _ in 0..8 {
                s.spawn(|| loop {
                    let j = suite.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                    if j >= H {
                        break;
                    }
                    let l = (0..W).map(|i| { let (la, lo) = place(i as i64, j as i64); (r.relief(la, lo).unwrap_or(0.0), r.eau(la, lo).unwrap_or(1) != 0, r.climat(la, lo).unwrap_or(0)) }).collect();
                    faites.lock().unwrap()[j] = l;
                });
            }
        });
        faites.into_inner().unwrap()
    };
    let au = |i: i64, j: i64| rangees[j.clamp(0, H as i64 - 1) as usize][i.rem_euclid(W as i64) as usize];
    let mut out = format!("P6\n{W} {H}\n255\n").into_bytes();
    for j in 0..H as i64 {
        for i in 0..W as i64 {
            let (h, eau, climat) = au(i, j);
            let c = if eau {
                // Quatre paliers, de la cote aux abysses.
                let k = [0.0, 200.0, 2000.0, 4000.0].iter().filter(|p| -h > **p).count() as f64 / 4.0;
                melange([86.0, 160.0, 205.0], [22.0, 58.0, 112.0], k)
            } else {
                let (la, _) = place(i, j);
                let glace = climat == 30 || la < -62.0;
                let c = if glace { sol(30) } else { sol(if climat == 0 { 12 } else { climat }) };
                let c = if glace { c } else { melange(c, [150.0, 128.0, 100.0], (h - 900.0) / 3500.0) };
                // Le soleil au nord-ouest.
                let pente = (au(i - 1, j).0.max(0.0) + au(i, j - 1).0.max(0.0) - au(i + 1, j).0.max(0.0) - au(i, j + 1).0.max(0.0)) / 2000.0;
                let ombre = 1.0 - (pente * 4.0).round().clamp(-3.0, 3.0) * 0.07;
                c.map(|v| v * ombre)
            };
            out.extend(c.map(|v| v.round().clamp(0.0, 255.0) as u8));
        }
    }
    std::fs::File::create(&a[2]).and_then(|mut f| f.write_all(&out)).expect("l'image");
}

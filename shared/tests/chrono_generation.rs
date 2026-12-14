//! n° 112-114 : le temps de la generation actuelle, sur des chunks toujours les memes (12 × 8, repris
//! `EPICUBE_CHRONO_TOURS` fois plus loin). A lancer pour mesurer :
//! `CARGO_PROFILE_VERIF_OPT_LEVEL=3 cargo test --profile verif -p shared --test chrono_generation -- --ignored --nocapture`.
use shared::gen::{generate, Seed};

#[test]
#[ignore]
fn chrono_generation() {
    let tours: i32 = std::env::var("EPICUBE_CHRONO_TOURS").ok().and_then(|v| v.parse().ok()).unwrap_or(3);
    let seed = Seed::current(424242);
    let began = std::time::Instant::now();
    let mut n = 0u32;
    for t in 0..tours {
        for cx in 0..12 {
            for cz in 0..8 {
                std::hint::black_box(generate(0, seed, cx + t * 40, cz));
                n += 1;
            }
        }
    }
    println!("generation actuelle : {:.2} ms par chunk ({n} chunks)", began.elapsed().as_secs_f64() * 1000.0 / n as f64);
}

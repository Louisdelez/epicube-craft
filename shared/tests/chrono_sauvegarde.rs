//! n° 138 : ce que coute la sauvegarde d'un chunk entier (encodage, puis compression dans le fil d'ecriture). A lancer
//! pour mesurer : `CARGO_PROFILE_VERIF_OPT_LEVEL=3 cargo test --profile verif -p shared --test chrono_sauvegarde -- --ignored --nocapture`.
use shared::gen::{generate, Seed};

#[test]
#[ignore]
fn chrono_sauvegarde() {
    let seed = Seed::current(424242);
    let chunks: Vec<_> = (0..64).map(|i| generate(0, seed, i % 8, i / 8)).collect();
    let t = std::time::Instant::now();
    let enc: Vec<Vec<u8>> = (0..10).flat_map(|_| chunks.iter().map(|c| c.encode())).collect();
    let e = t.elapsed().as_secs_f64() * 1000.0 / enc.len() as f64;
    let t = std::time::Instant::now();
    let z: Vec<Vec<u8>> = enc.iter().map(|d| shared::chunk::wire(d)).collect();
    let w = t.elapsed().as_secs_f64() * 1000.0 / z.len() as f64;
    let raw = enc.iter().map(Vec::len).sum::<usize>() / enc.len();
    let packed = z.iter().map(Vec::len).sum::<usize>() / z.len();
    println!("encodage {e:.3} ms, compression {w:.3} ms par chunk ; {raw} octets encodes, {packed} compresses");
}

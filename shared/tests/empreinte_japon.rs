//! Les chunks du Japon ne bougent pas d'un bloc quand on ajoute un pays : leur empreinte, prise avant l'etape 3 du plan
//! des USA (« Premiere Amerique »), se compare a celle d'aujourd'hui.
use shared::gen::{generate, Seed, SURFACE};

/// Mille chunks, huit graines, en carres eparpilles de cinq sur cinq (les voisins debordent les uns sur les autres).
fn empreintes() -> Vec<u64> {
    let mut lieux = Vec::new();
    for g in 0..8i32 {
        for k in 0..5i32 {
            let (ox, oz) = ((k * 977 + g * 131) % 4000 - 2000, (k * 1709 + g * 389) % 4000 - 2000);
            lieux.push((g, ox, oz));
        }
    }
    let coeurs = std::thread::available_parallelism().map_or(4, |n| n.get());
    let sortie = std::sync::Mutex::new(vec![0u64; lieux.len()]);
    let suite = std::sync::atomic::AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..coeurs {
            s.spawn(|| loop {
                let i = suite.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                let Some(&(g, ox, oz)) = lieux.get(i) else { return };
                let seed = Seed::new64((g as i64 * 7_919_373_111) ^ 0x5EED, shared::gen::GEN);
                let mut h = 0xcbf2_9ce4_8422_2325u64;
                for dz in 0..5 {
                    for dx in 0..5 {
                        let c = generate(SURFACE, seed, ox + dx, oz + dz);
                        for i in 0..shared::chunk::VOL {
                            h = (h ^ (c.b[i] as u64) << 8 ^ c.m[i] as u64).wrapping_mul(0x100_0000_01b3);
                        }
                        for (k, v) in &c.art {
                            h = (h ^ *k as u64 ^ *v).wrapping_mul(0x100_0000_01b3);
                        }
                    }
                }
                sortie.lock().unwrap()[i] = h;
            });
        }
    });
    sortie.into_inner().unwrap()
}

const FICHIER: &str = include_str!("empreinte_japon.txt");

#[test]
fn le_japon_n_a_pas_bouge() {
    let voulu: Vec<u64> = FICHIER.lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect();
    let ici = empreintes();
    let ecarts: Vec<usize> = (0..ici.len()).filter(|i| voulu.get(*i) != Some(&ici[*i])).collect();
    assert!(ecarts.is_empty() && voulu.len() == ici.len(), "des carres de chunks du Japon ont change : {ecarts:?}");
}

/// A ne relancer que si le Japon doit vraiment changer : `cargo test -p shared --test empreinte_japon -- --ignored`.
#[test]
#[ignore]
fn ecrire_l_empreinte() {
    let t: String = empreintes().iter().map(|h| format!("{h:016x}\n")).collect();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/empreinte_japon.txt"), t).unwrap();
}

//! Lot C1 du plan de la Terre : les chunks de la Suisse ne bougent pas d'un bloc quand le moteur change. Leur empreinte
//! se compare a celle d'aujourd'hui (comme `empreinte_japon` pour le Japon et `usa::empreinte` pour les USA). Relevee le
//! 21 decembre 2026 avant les chunks cubiques, puis refaite quand le plan de la Suisse a fini de la batir (etapes 3 a 5,
//! du 23 au 25 decembre) : depuis, rien n'y a bouge.
use shared::gen::{generate, Seed};
use shared::terre::{graine, SUISSE};

/// La graine de la Suisse dans une partie de graine `g`.
fn seed(g: i32) -> Seed {
    graine(Seed::new64((g as i64 * 7_919_373_111) ^ 0x5EED, shared::gen::GEN), SUISSE)
}

/// L'empreinte d'un chunk : ses blocs, ses metadonnees, ses parures et ses ecrits.
fn hache(c: &shared::chunk::Chunk) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for i in 0..shared::chunk::VOL {
        h = (h ^ (c.b[i] as u64) << 8 ^ c.m[i] as u64).wrapping_mul(0x100_0000_01b3);
    }
    for (k, v) in &c.art {
        h = (h ^ *k as u64 ^ *v).wrapping_mul(0x100_0000_01b3);
    }
    for (k, t) in &c.text {
        h = (h ^ *k as u64).wrapping_mul(0x100_0000_01b3);
        for b in t.bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    }
    h
}

/// Huit graines, cinq carres de cinq sur cinq chacune, eparpilles sur 8 000 blocs : mille chunks.
fn empreintes() -> Vec<u64> {
    let mut lieux = Vec::new();
    for g in 0..8i32 {
        for k in 0..5i32 {
            let (ox, oz) = ((k * 977 + g * 131) % 500 - 250, (k * 1709 + g * 389) % 500 - 250);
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
                let mut h = 0xcbf2_9ce4_8422_2325u64;
                for dz in 0..5 {
                    for dx in 0..5 {
                        h = (h ^ hache(&generate(SUISSE, seed(g), ox + dx, oz + dz))).wrapping_mul(0x100_0000_01b3);
                    }
                }
                sortie.lock().unwrap()[i] = h;
            });
        }
    });
    sortie.into_inner().unwrap()
}

const FICHIER: &str = include_str!("empreinte_suisse.txt");

#[test]
fn la_suisse_n_a_pas_bouge() {
    let voulu: Vec<u64> = FICHIER.lines().map(|l| u64::from_str_radix(l, 16).unwrap()).collect();
    let ici = empreintes();
    let ecarts: Vec<usize> = (0..ici.len()).filter(|i| voulu.get(*i) != Some(&ici[*i])).collect();
    assert!(ecarts.is_empty() && voulu.len() == ici.len(), "des carres de chunks de la Suisse ont change : {ecarts:?}");
}

/// Un seul bloc change se voit dans l'empreinte.
#[test]
fn un_seul_bloc_change_l_empreinte_suisse() {
    let mut c = generate(SUISSE, seed(0), 3, -4);
    let avant = hache(&c);
    let b = c.get(7, 100, 9);
    c.set(7, 100, 9, if b == shared::blocks::STONE { shared::blocks::DIRT } else { shared::blocks::STONE });
    assert_ne!(avant, hache(&c));
}

/// A ne relancer que si la Suisse doit vraiment changer : `cargo test -p shared --test empreinte_suisse -- --ignored`.
#[test]
#[ignore]
fn ecrire_l_empreinte() {
    let t: String = empreintes().iter().map(|h| format!("{h:016x}\n")).collect();
    std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/empreinte_suisse.txt"), t).unwrap();
}

//! n° 112-114 : la generation accelere sans changer le monde. L'empreinte de chunks generes (blocs, metadonnees et
//! leurs donnees attachees) est comparee a celle relevee avant les accelerations ; une difference veut dire qu'un
//! monde deja commence aurait des coutures.
use shared::gen::{generate, Seed};

fn empreinte() -> u64 {
    let mut h: u64 = 0xCBF2_9CE4_8422_2325;
    let mut mix = |v: u64| {
        h ^= v;
        h = h.wrapping_mul(0x0000_0100_0000_01B3);
    };
    for (dim, seed, cx, cz) in [(0u32, Seed::current(424242), 0, 0), (0, Seed::current(424242), 3, -2), (0, Seed::current(7), -5, 9), (0, Seed::current(12345), 40, 41), (1, Seed::current(7), 2, 2), (2, Seed::current(7), -1, 3)] {
        let c = generate(dim, seed, cx, cz);
        let bytes = c.encode();
        mix(bytes.len() as u64);
        for b in bytes {
            mix(b as u64);
        }
    }
    h
}

#[test]
fn la_generation_ne_change_pas() {
    let e = empreinte();
    println!("empreinte de la generation : {e:#018x}");
    if let Ok(want) = std::env::var("EPICUBE_EMPREINTE") {
        assert_eq!(format!("{e:#018x}"), want);
    } else {
        assert_eq!(e, EMPREINTE, "la generation a change : un monde commence aurait des coutures");
    }
}

/// Relevee le 14/12/2026, avant les accelerations de la generation.
const EMPREINTE: u64 = 0x7c4c_90c9_99ec_1350;

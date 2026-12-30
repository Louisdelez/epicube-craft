//! Des dessins de puces tout faits : un ordinateur entier, que rien ne distingue de ce qu'un joueur ecrirait.
pub const PROCESSEUR: &str = include_str!("textes/processeur.puce");
pub const VIVE: &str = include_str!("textes/vive.puce");
pub const MORTE: &str = include_str!("textes/morte.puce");
pub const DURABLE: &str = include_str!("textes/durable.puce");
pub const HORLOGE: &str = include_str!("textes/horloge.puce");
pub const ECRAN: &str = include_str!("textes/ecran.puce");
pub const CLAVIER: &str = include_str!("textes/clavier.puce");
pub const PORTS: &str = include_str!("textes/ports.puce");

/// Les instructions du processeur.
pub const JEU: &str = include_str!("textes/processeur.jeu");
pub fn jeu() -> &'static super::assembleur::Jeu {
    static J: std::sync::OnceLock<super::assembleur::Jeu> = std::sync::OnceLock::new();
    J.get_or_init(|| super::assembleur::Jeu::lire(JEU).expect("le jeu d'instructions"))
}
/// Le systeme de l'ordinateur, en Plume : l'ecran, le clavier et un BASIC.
pub const SYSTEME: &str = include_str!("textes/systeme.plume");

pub const CLIGNOTANT: &str = include_str!("textes/clignotant.puce");
pub const COMPTEUR: &str = include_str!("textes/compteur.puce");

/// Les textes que l'atelier propose pour commencer : leur nom, et ce qui s'ecrit. Des circuits, puis des programmes.
pub const CIRCUITS: [(&str, &str); 13] = [
    ("Clignotant", CLIGNOTANT),
    ("Portes NON-ET", include_str!("textes/portes.puce")),
    ("Additionneur", include_str!("textes/additionneur.puce")),
    ("Compteur", COMPTEUR),
    ("Guirlande", include_str!("textes/guirlande.puce")),
    ("Horloge", HORLOGE),
    ("Processeur", PROCESSEUR),
    ("Mémoire morte", MORTE),
    ("Mémoire vive", VIVE),
    ("Cartouche", DURABLE),
    ("Écran", ECRAN),
    ("Clavier", CLAVIER),
    ("Portes du dehors", PORTS),
];
pub const PROGRAMMES: [(&str, &str); 4] = [
    ("Guirlande", include_str!("textes/guirlande.asm")),
    ("Clignotant en Plume", include_str!("textes/clignotant.plume")),
    ("Clignotant en assembleur", include_str!("textes/clignotant.asm")),
    ("CUBE BASIC", SYSTEME),
];

/// Ce qu'on lit sur son ecran, rang par rang : chaque case de huit points retrouvee dans la police de son systeme.
pub fn lire(ecran: &[u64]) -> Vec<String> {
    static P: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    let police = P.get_or_init(|| {
        let o = super::programme(SYSTEME).expect("le systeme");
        o.mots[o.noms["t_police"] as usize..].to_vec()
    });
    (0..ecran.len() / 128).map(|y| {
        let l: String = (0..32).map(|x| {
            let bits: Vec<u64> = (0..8).map(|r| ecran[(y * 8 + r) * 16 + x / 2] >> if x % 2 == 0 { 8 } else { 0 } & 0xFF).collect();
            let vu: Vec<u64> = (0..4).map(|k| bits[2 * k] << 8 | bits[2 * k + 1]).collect();
            police.chunks(4).position(|g| g == vu).map_or('¿', |k| match k + 32 {
                k @ 32..=126 => k as u8 as char,
                k => super::assembleur::LETTRES.chars().nth(k - 128).unwrap_or('¿'),
            })
        }).collect();
        l.trim_end().to_string()
    }).collect()
}

//! Les airs des fetes suisses. Ils sont ecrits pour le jeu, dans l'esprit des musiques d'ici : aucun n'est la
//! transcription d'un air connu. Le cor des Alpes a sa quarte trop haute, comme le vrai.
pub use crate::fetes::{Air, TU};

pub static RANZ: &Air = &AIRS[0];
pub static FIFRES: &Air = &AIRS[1];
pub static VALSE: &Air = &AIRS[2];
pub static GUILDES: &Air = &AIRS[3];
pub static HIVER: &Air = &AIRS[4];
pub static ROND: &Air = &AIRS[5];
pub static NUIT: &Air = &AIRS[6];

pub static AIRS: [Air; 7] = [
    Air { nom: "Le ranz de l'alpe", pas: 7, notes: &[(8, 3), (13, 3), (17, 2), (20, 5), (TU, 1), (19, 2), (20, 2), (17, 2), (13, 5), (TU, 2), (8, 2), (13, 2), (17, 2), (19, 1), (20, 3), (22, 2), (20, 4), (TU, 1), (17, 2), (15, 2), (13, 7)] },
    Air { nom: "Quatre heures du matin", pas: 3, notes: &[(20, 1), (22, 1), (24, 2), (20, 2), (22, 1), (20, 1), (17, 2), (20, 2), (18, 1), (17, 1), (15, 2), (17, 1), (18, 1), (20, 4), (20, 1), (22, 1), (24, 2), (20, 2), (22, 1), (20, 1), (17, 2), (13, 2), (15, 1), (17, 1), (18, 1), (15, 1), (13, 4), (TU, 2)] },
    Air { nom: "La valse du lac", pas: 4, notes: &[(13, 2), (17, 1), (20, 2), (17, 1), (22, 2), (20, 1), (17, 3), (15, 2), (18, 1), (22, 2), (18, 1), (20, 3), (17, 3), (13, 2), (17, 1), (20, 2), (17, 1), (24, 2), (22, 1), (20, 3), (18, 2), (15, 1), (12, 2), (15, 1), (13, 6)] },
    Air { nom: "Le pas des guildes", pas: 6, notes: &[(13, 2), (13, 1), (15, 1), (17, 2), (13, 2), (18, 2), (17, 1), (15, 1), (17, 4), (20, 2), (20, 1), (18, 1), (17, 2), (15, 2), (13, 1), (15, 1), (12, 2), (13, 4)] },
    Air { nom: "Les cloches chassent l'hiver", pas: 4, notes: &[(13, 1), (17, 1), (20, 1), (17, 1), (15, 1), (18, 1), (22, 2), (20, 1), (17, 1), (18, 1), (15, 1), (13, 2), (20, 2), (13, 1), (17, 1), (20, 1), (24, 1), (22, 2), (18, 2), (17, 1), (15, 1), (13, 4)] },
    Air { nom: "Le rond de sciure", pas: 5, notes: &[(8, 1), (13, 2), (13, 1), (17, 2), (17, 1), (20, 2), (18, 1), (15, 3), (8, 1), (15, 2), (15, 1), (18, 2), (18, 1), (22, 2), (20, 1), (17, 3), (20, 1), (24, 2), (22, 1), (20, 2), (17, 1), (18, 2), (15, 1), (13, 5)] },
    Air { nom: "Trois coups a la porte", pas: 9, notes: &[(13, 4), (12, 2), (13, 2), (17, 4), (15, 4), (13, 2), (10, 2), (8, 6), (TU, 2), (8, 2), (10, 2), (12, 2), (13, 6)] },
];

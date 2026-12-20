//! Les airs que l'on joue au banjo, dans les fetes et sur la piste du cirque : des chansons d'Amerique tombees dans le
//! domaine public. Une note : sa hauteur (0 a 24 demi-tons, comme un tambour de la maison), sa duree en croches.

pub struct Air {
    pub nom: &'static str,
    /// Le nombre de ticks d'une croche.
    pub pas: u64,
    pub notes: &'static [(u8, u8)],
}

/// Un silence.
pub const TU: u8 = 99;

pub const SAINTS: usize = 0;
pub const YANKEE: usize = 1;
pub const GRACE: usize = 2;
pub const CLOCHES: usize = 3;
pub const MATCH: usize = 4;
pub const CLEMENTINE: usize = 5;
pub const SIMPLE: usize = 6;

pub static AIRS: [Air; 7] = [
    Air { nom: "When the Saints Go Marching In", pas: 5, notes: &[(13, 1), (17, 1), (18, 1), (20, 5), (13, 1), (17, 1), (18, 1), (20, 5), (13, 1), (17, 1), (18, 1), (20, 2), (17, 2), (13, 2), (17, 2), (15, 6), (17, 1), (15, 1), (13, 3), (13, 1), (17, 2), (20, 2), (20, 1), (18, 5), (17, 1), (18, 1), (20, 2), (17, 2), (13, 2), (15, 2), (13, 6)] },
    Air { nom: "Yankee Doodle", pas: 4, notes: &[(13, 1), (13, 1), (15, 1), (17, 1), (13, 1), (17, 1), (15, 2), (13, 1), (13, 1), (15, 1), (17, 1), (13, 2), (12, 2), (13, 1), (13, 1), (15, 1), (17, 1), (18, 1), (17, 1), (15, 1), (13, 1), (12, 1), (8, 1), (10, 1), (12, 1), (13, 2), (13, 2)] },
    Air { nom: "Amazing Grace", pas: 6, notes: &[(8, 2), (13, 4), (17, 1), (13, 1), (17, 4), (15, 2), (13, 4), (10, 2), (8, 4), (8, 2), (13, 4), (17, 1), (13, 1), (17, 4), (15, 2), (20, 8), (17, 2), (20, 4), (17, 1), (13, 1), (17, 4), (15, 2), (13, 4), (10, 2), (8, 4), (8, 2), (13, 4), (17, 1), (13, 1), (17, 4), (15, 2), (13, 8)] },
    Air { nom: "Jingle Bells", pas: 4, notes: &[(17, 1), (17, 1), (17, 2), (17, 1), (17, 1), (17, 2), (17, 1), (20, 1), (13, 1), (15, 1), (17, 4), (18, 1), (18, 1), (18, 1), (18, 1), (18, 1), (17, 1), (17, 1), (17, 1), (17, 1), (15, 1), (15, 1), (17, 1), (15, 2), (20, 2), (17, 1), (17, 1), (17, 2), (17, 1), (17, 1), (17, 2), (17, 1), (20, 1), (13, 1), (15, 1), (17, 4), (18, 1), (18, 1), (18, 1), (18, 1), (18, 1), (17, 1), (17, 1), (17, 1), (20, 1), (20, 1), (18, 1), (15, 1), (13, 4)] },
    Air { nom: "Take Me Out to the Ball Game", pas: 5, notes: &[(1, 2), (13, 1), (10, 1), (8, 1), (5, 1), (8, 3), (3, 3), (1, 2), (13, 1), (10, 1), (8, 1), (5, 1), (8, 6), (10, 1), (9, 1), (10, 1), (5, 1), (6, 1), (8, 1), (10, 2), (6, 1), (3, 3)] },
    Air { nom: "Oh My Darling, Clementine", pas: 5, notes: &[(13, 1), (13, 1), (13, 2), (8, 2), (17, 1), (17, 1), (17, 2), (13, 2), (13, 1), (17, 1), (20, 3), (20, 1), (18, 1), (17, 1), (15, 4), (15, 1), (17, 1), (18, 2), (18, 2), (17, 1), (15, 1), (17, 2), (13, 2), (13, 1), (17, 1), (15, 3), (8, 1), (12, 1), (15, 1), (13, 4)] },
    Air { nom: "Simple Gifts", pas: 4, notes: &[(8, 2), (8, 2), (13, 3), (15, 1), (17, 1), (13, 1), (17, 1), (18, 1), (20, 2), (20, 1), (18, 1), (17, 2), (15, 1), (13, 1), (15, 2), (15, 2), (15, 2), (13, 2), (15, 1), (17, 1), (15, 1), (12, 1), (8, 4)] },
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_airs_tiennent_sur_deux_octaves() {
        for a in &AIRS {
            assert!(a.notes.iter().all(|n| (n.0 <= 24 || n.0 == TU) && n.1 > 0), "{}", a.nom);
            let ticks: u64 = a.notes.iter().map(|n| n.1 as u64 * a.pas).sum();
            assert!((100..900).contains(&ticks), "{} : {ticks}", a.nom);
        }
    }
}

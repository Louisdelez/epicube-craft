//! La traversee des Alpes (lot A1 du plan Suisse) : du nord au sud, sept regions dans l'ordre reel, du Jura au Tessin ;
//! puis le pays repart en miroir, du Tessin au Jura, et ainsi de suite. Chaque region garde ses vraies voisines, sans
//! mer inventee ni couture. D'ouest en est, les langues : francais, allemand, romanche, puis retour en miroir ; au
//! Tessin, partout, l'italien. Le nord est vers les z negatifs, comme aux USA.
use crate::gen::Seed;
use crate::util::fbm2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord, Hash)]
pub enum Region {
    Jura,
    Plateau,
    Prealpes,
    HautesAlpes,
    GrandesVallees,
    AlpesDuSud,
    Tessin,
}

/// Les regions, du nord au sud, et leur largeur en blocs.
pub const BANDES: [(Region, i32); 7] = [
    (Region::Jura, 768),
    (Region::Plateau, 1792),
    (Region::Prealpes, 896),
    (Region::HautesAlpes, 1408),
    (Region::GrandesVallees, 640),
    (Region::AlpesDuSud, 896),
    (Region::Tessin, 768),
];

/// Une traversee, du bord nord du Jura au bord sud du Tessin.
pub const TRAVERSEE: i32 = 7168;
/// Le point de depart tombe dans le Plateau, a cette distance du bord nord du Jura.
pub const DEPART: f64 = 1260.0;
/// Sur quelle largeur deux regions voisines se fondent.
const FONDU: f64 = 170.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub enum Langue {
    Francais,
    Allemand,
    Romanche,
    Italien,
}

/// Les langues, d'ouest en est, et leur largeur.
pub const LANGUES: [(Langue, i32); 3] = [(Langue::Francais, 2048), (Langue::Allemand, 2560), (Langue::Romanche, 1536)];
pub const LARGEUR_DES_LANGUES: i32 = 6144;

/// Ou se trouve une colonne dans la traversee.
#[derive(Clone, Copy, Debug)]
pub struct Lieu {
    pub region: Region,
    /// Sa place dans la region : 0 a son bord nord, 1 a son bord sud.
    pub part: f64,
    /// La region voisine la plus proche et son poids dans le relief (0 loin du bord, 0,5 dessus), et la place de la
    /// colonne vue de cette voisine (0 ou 1 : son bord).
    pub voisine: (Region, f64, f64),
    /// La distance au bord nord du Jura, repliee : 0 a TRAVERSEE, toujours du nord au sud de la traversee.
    pub u: f64,
    /// Vrai dans une traversee en miroir : on y va du Tessin vers le Jura en allant au sud.
    pub miroir: bool,
    pub langue: Langue,
    /// La distance d'ouest en est dans l'aire des langues, repliee (0 a LARGEUR_DES_LANGUES).
    pub v: f64,
}

/// Replie `u` sur un aller et retour de longueur `l`.
fn replie(u: f64, l: f64) -> (f64, bool) {
    let u = u.rem_euclid(2.0 * l);
    if u < l { (u, false) } else { (2.0 * l - u, true) }
}

/// La region qui contient `u` (0..TRAVERSEE) : son rang et son debut.
fn bande(u: f64) -> (usize, f64) {
    let mut debut = 0.0;
    for (k, (_, l)) in BANDES.iter().enumerate() {
        if u < debut + *l as f64 {
            return (k, debut);
        }
        debut += *l as f64;
    }
    (BANDES.len() - 1, debut - BANDES[BANDES.len() - 1].1 as f64)
}

pub fn lieu(seed: Seed, x: i32, z: i32) -> Lieu {
    let (fx, fz) = (x as f64, z as f64);
    // Les bords ondulent : de grandes boucles, et un feston.
    let tordu = fbm2(fx * 0.0017, fz * 0.0017, seed.wrapping_add(0x5A01), 2) as f64 * 150.0 + fbm2(fx * 0.012, fz * 0.012, seed.wrapping_add(0x5A02), 3) as f64 * 30.0;
    let (u, miroir) = replie(DEPART + fz + tordu, TRAVERSEE as f64);
    let (k, debut) = bande(u);
    let large = BANDES[k].1 as f64;
    let (nord, sud) = (u - debut, debut + large - u);
    // Aux deux bouts, la voisine est la meme region, vue dans l'autre sens.
    let (voisin, bord) = if nord < sud { (k.saturating_sub(1), nord) } else { ((k + 1).min(BANDES.len() - 1), sud) };
    let poids = if bord >= FONDU || voisin == k { 0.0 } else { let t = bord / FONDU; 0.5 * (1.0 - t * t * (3.0 - 2.0 * t)) };
    let large_l = fbm2(fx * 0.0021, fz * 0.0021, seed.wrapping_add(0x5A03), 2) as f64 * 220.0;
    let (v, _) = replie(LANGUES[0].1 as f64 + fx + large_l, LARGEUR_DES_LANGUES as f64);
    let region = BANDES[k].0;
    let langue = if region == Region::Tessin {
        Langue::Italien
    } else if v < LANGUES[0].1 as f64 {
        Langue::Francais
    } else if v < (LANGUES[0].1 + LANGUES[1].1) as f64 {
        Langue::Allemand
    } else {
        Langue::Romanche
    };
    Lieu { region, part: nord / large, voisine: (BANDES[voisin].0, poids, if nord < sud { 1.0 } else { 0.0 }), u, miroir, langue, v }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A1 : du nord au sud, sur trois traversees, les regions se suivent dans l'ordre reel, puis en miroir, pour cent
    /// graines ; et l'on nait sur le Plateau, entre le francais et l'allemand.
    #[test]
    fn les_regions_se_suivent_aller_et_retour() {
        assert_eq!(BANDES.iter().map(|b| b.1).sum::<i32>(), TRAVERSEE);
        assert_eq!(LANGUES.iter().map(|b| b.1).sum::<i32>(), LARGEUR_DES_LANGUES);
        for g in 0..100 {
            let seed = crate::terre::graine(Seed::current(g * 7919 + 3), crate::terre::SUISSE);
            let ici = lieu(seed, 0, 0);
            assert_eq!(ici.region, Region::Plateau, "graine {g}");
            assert!((ici.v - 2048.0).abs() < 400.0, "graine {g} : la limite des langues passe pres du depart");
            let mut suite: Vec<(Region, i32)> = Vec::new();
            for k in 0..3 * TRAVERSEE / 16 {
                let r = lieu(seed, g as i32 * 41, -1400 + k * 16).region;
                match suite.last_mut() {
                    Some((d, n)) if *d == r => *n += 16,
                    _ => suite.push((r, 16)),
                }
            }
            // Un feston du bord peut repasser une fois dans la region voisine.
            suite.retain(|s| s.1 > 140);
            suite.dedup_by_key(|s| s.0);
            for w in suite.windows(2) {
                assert_eq!((w[0].0 as i32 - w[1].0 as i32).abs(), 1, "graine {g} : {suite:?}");
            }
            // Aller, retour, aller : le Tessin et le Jura sont des demi-tours.
            let ordre: Vec<Region> = suite.iter().map(|s| s.0).collect();
            let tessins = ordre.iter().filter(|r| **r == Region::Tessin).count();
            assert!(tessins >= 1 && ordre.iter().filter(|r| **r == Region::Jura).count() >= 1, "graine {g} : {ordre:?}");
        }
    }

    #[test]
    fn les_langues_vont_d_ouest_en_est_puis_reviennent() {
        let seed = crate::terre::graine(Seed::current(7), crate::terre::SUISSE);
        let mut suite: Vec<Langue> = Vec::new();
        for k in 0..2 * LARGEUR_DES_LANGUES / 16 {
            let l = lieu(seed, -2600 + k * 16, 0).langue;
            if suite.last() != Some(&l) {
                suite.push(l);
            }
        }
        assert!(suite.starts_with(&[Langue::Francais, Langue::Allemand, Langue::Romanche, Langue::Allemand, Langue::Francais]), "{suite:?}");
        // Au Tessin, l'italien partout.
        let z = (0..400).map(|k| k * 16).find(|z| lieu(seed, 0, *z).region == Region::Tessin && lieu(seed, 0, *z).part > 0.3).unwrap();
        assert!((-20..20).all(|k| lieu(seed, k * 300, z).region != Region::Tessin || lieu(seed, k * 300, z).langue == Langue::Italien));
    }
}

//! Les vrais lieux du Japon, des Etats-Unis et de la Suisse (lot N1 de `docs/plan-terre/09-pays-et-astral.md`) : villes,
//! villages, phares, chateaux, cols, sanctuaires, avec leur nom et leur place. Le fichier vient de GeoNames, fait par
//! `planete-prep lieux` ; ce qui s'y batit est ailleurs (`bourgs`).
use super::globe;
use glam::DVec3;
use std::sync::OnceLock;

macro_rules! sortes {
    ($($nom:ident $n:literal),* $(,)?) => {
        /// Ce qu'est un lieu. Le numero est celui du fichier.
        #[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
        #[repr(u8)]
        pub enum Genre { $($nom = $n),* }
        impl Genre {
            pub const TOUS: &'static [Genre] = &[$(Genre::$nom),*];
            pub fn du_numero(n: u8) -> Option<Genre> {
                match n { $($n => Some(Genre::$nom),)* _ => None }
            }
        }
    };
}
sortes! {
    Village 0, Quartier 1, VilleMorte 2,
    Phare 10, Chateau 11, Ruine 12, Col 13, Moulin 14, Fort 15, Observatoire 16, PontCouvert 17, MineDOr 18,
    Geyser 19, Sanctuaire 20, Temple 21, Gare 22, Refuge 23, Ranch 24, Ferme 25, Monastere 26, Kofun 27,
    Arche 28, Epave 29, Alpe 30, PontDuDiable 31, Vestige 32,
    // Celles des vrais chemins de fer (`rails`) : elles ne sont pas dans le fichier des lieux.
    Station 33,
}

impl Genre {
    /// Un lieu habite, qui se batit en village.
    pub fn habite(self) -> bool {
        matches!(self, Genre::Village | Genre::Quartier)
    }
}

pub struct Lieu {
    pub lat: f64,
    pub lon: f64,
    pub d: DVec3,
    pub genre: Genre,
    /// « JP », « US » ou « CH ».
    pub pays: [u8; 2],
    /// Le canton ou l'Etat (« VS », « TX ») ; au Japon, le numero de GeoNames pour la prefecture (« 40 » : Tokyo).
    pub region: [u8; 2],
    /// Combien d'habitants, a peu pres ; 0 : on ne sait pas.
    pub gens: u32,
    pub nom: &'static str,
    /// D'une station : son rang dans `rails::Reseau::gares`.
    pub gare: Option<u32>,
}

/// Les cases de la recherche : un quart de degre.
const PAR_DEGRE: f64 = 4.0;
const LARGE: usize = 1440;

pub(crate) fn case(lat: f64, lon: f64) -> u32 {
    let l = (((90.0 - lat) * PAR_DEGRE).floor() as i64).clamp(0, 719);
    let c = ((lon + 180.0) * PAR_DEGRE).floor() as i64;
    (l * LARGE as i64 + c.rem_euclid(LARGE as i64)) as u32
}

pub struct Table {
    /// Ranges par case.
    pub lieux: Vec<Lieu>,
    cases: Vec<u32>,
}

/// Une place dans le fichier : trois octets, a deux metres pres.
pub const FIN: f64 = 46_603.0;

/// Lit le contenu du fichier, deplie : pour chaque lieu sa place (2 x 3 octets), son genre, son pays, sa region, le
/// logarithme de ses habitants (en huitiemes), et son nom. Les `stations` s'y melent.
pub fn lire(brut: &'static [u8], stations: Vec<Lieu>) -> Table {
    let trois = |i: usize| u32::from_le_bytes([brut[i], brut[i + 1], brut[i + 2], 0]) as f64 / FIN;
    let (mut lieux, mut i) = (stations, 0);
    while i + 13 <= brut.len() {
        let n = brut[i + 12] as usize;
        let (lat, lon) = (trois(i) - 90.0, trois(i + 3) - 180.0);
        let nom = std::str::from_utf8(brut.get(i + 13..i + 13 + n).unwrap_or_default()).unwrap_or_default();
        if let Some(genre) = Genre::du_numero(brut[i + 6]) {
            let gens = if brut[i + 11] == 0 { 0 } else { libm::exp2(brut[i + 11] as f64 / 8.0) as u32 };
            lieux.push(Lieu { lat, lon, d: globe::direction_latlon(lat, lon), genre, pays: [brut[i + 7], brut[i + 8]], region: [brut[i + 9], brut[i + 10]], gens, nom, gare: None });
        }
        i += 13 + n;
    }
    lieux.sort_by_key(|l| case(l.lat, l.lon));
    let mut cases = vec![0u32; LARGE * 720 + 1];
    for l in &lieux {
        cases[case(l.lat, l.lon) as usize + 1] += 1;
    }
    for k in 1..cases.len() {
        cases[k] += cases[k - 1];
    }
    Table { lieux, cases }
}

impl Table {
    /// Les numeros des lieux a moins de `rayon` metres, avec leur distance.
    pub fn autour(&self, lat: f64, lon: f64, rayon: f64) -> Vec<(f64, usize)> {
        let d = globe::direction_latlon(lat, lon);
        let dl = rayon / 110_000.0;
        let mut v = Vec::new();
        let ligne = |l: f64| (((90.0 - l) * PAR_DEGRE).floor() as i64).clamp(0, 719);
        let dc = dl / libm::cos((lat.abs() + dl).min(89.5).to_radians()).max(0.01);
        let colonne = |l: f64| ((l + 180.0) * PAR_DEGRE).floor() as i64;
        let (a, z) = (colonne(lon - dc), colonne(lon + dc));
        for l in ligne(lat + dl)..=ligne(lat - dl) {
            for c in a..=z.min(a + LARGE as i64 - 1) {
                let k = l as usize * LARGE + c.rem_euclid(LARGE as i64) as usize;
                for i in self.cases[k] as usize..self.cases[k + 1] as usize {
                    let r = (self.lieux[i].d - d).length() * globe::RAYON;
                    if r <= rayon {
                        v.push((r, i));
                    }
                }
            }
        }
        v
    }
}

/// Les gares des vrais chemins de fer, chacune au milieu de son quai.
fn stations() -> Vec<Lieu> {
    let r = super::rails::reseau();
    r.gares.iter().enumerate().map(|(i, g)| {
        let d = r.quai(i as u32).0;
        let (lat, lon) = globe::latlon(d);
        Lieu { lat, lon, d, genre: Genre::Station, pays: g.pays, region: g.region, gens: 0, nom: &g.nom, gare: Some(i as u32) }
    }).collect()
}

/// Tous les lieux, lus une fois.
pub fn table() -> &'static Table {
    static T: OnceLock<Table> = OnceLock::new();
    T.get_or_init(|| {
        const F: &[u8] = include_bytes!("../../donnees/lieux.bin");
        lire(Box::leak(miniz_oxide::inflate::decompress_to_vec(F).unwrap_or_default().into_boxed_slice()), stations())
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_vrais_lieux_se_retrouvent() {
        let t = table();
        assert!(t.lieux.len() > 200_000, "{}", t.lieux.len());
        for (nom, lat, lon, pays) in [("Zermatt", 46.02, 7.75, b"CH"), ("Gruyères", 46.58, 7.08, b"CH"), ("Dodge City", 37.75, -100.02, b"US"), ("Kawagoe", 35.91, 139.48, b"JP")] {
            let v = t.autour(lat, lon, 6_000.0);
            assert!(v.iter().any(|(_, i)| t.lieux[*i].nom == nom && t.lieux[*i].pays == *pays && t.lieux[*i].genre.habite()), "{nom} : {:?}", v.iter().map(|(_, i)| t.lieux[*i].nom).collect::<Vec<_>>());
        }
        // Personne au milieu de la France ni du Pacifique.
        assert!(t.autour(47.0, 2.5, 50_000.0).is_empty() && t.autour(0.0, -140.0, 50_000.0).is_empty());
    }
}

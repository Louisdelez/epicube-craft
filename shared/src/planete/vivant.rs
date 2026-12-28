//! L'atlas du vivant (docs/plan-terre/11-tout-sur-terre.md) : les especes que l'on a vraiment vues dans chaque ecoregion
//! et dans chaque carre de mer de dix degres (GBIF), les plus vues d'abord, avec leur nom savant, leur famille et leurs
//! noms francais, anglais et japonais quand ils en ont un.
//!
//! `donnees/vivant.bin`, fait par `atelier-epicube/tout/vivant.py`, est compresse ; il ne s'ouvre qu'a la premiere question.
use super::ecoregions;
use std::sync::OnceLock;

pub const GROUPES: [&str; 20] = ["Mammifères", "Oiseaux", "Reptiles", "Amphibiens", "Poissons", "Requins et raies", "Insectes", "Araignées et scorpions", "Crustacés", "Mollusques", "Méduses et coraux", "Étoiles de mer et oursins", "Éponges", "Plantes", "Mousses", "Champignons", "Algues", "Vers", "Mille-pattes", "Ascidies et bryozoaires"];
pub const MAMMIFERES: usize = 0;
pub const OISEAUX: usize = 1;
pub const POISSONS: usize = 4;
pub const PLANTES: usize = 13;

/// Un endroit de l'atlas : une ecoregion (1 a 848), ou un carre de mer (negatif).
pub type Lieu = i16;

/// Une espece : son rang parmi toutes.
pub type Espece = u32;

/// Dans un lieu, les especes de chaque groupe, les plus vues d'abord.
type Liste = Vec<(u8, Vec<Espece>)>;

pub struct Atlas {
    texte: String,
    /// La cle de chaque espece dans GBIF, et les rangs dans l'ordre des cles.
    cles: Vec<u32>,
    ranges: Vec<u32>,
    /// Ou commence la ligne de chaque espece.
    lignes: Vec<u32>,
    familles: Vec<std::ops::Range<u32>>,
    /// Le premier rang de chaque groupe, et la fin.
    groupes: [u32; GROUPES.len() + 1],
    lieux: Vec<(Lieu, Liste)>,
}

/// Une espece a lire.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Fiche<'a> {
    pub savant: &'a str,
    /// En francais, en anglais, en japonais ; vide : aucun nom connu.
    pub noms: [&'a str; 3],
    pub famille: &'a str,
}

impl Fiche<'_> {
    /// Son nom dans la langue `l` (0 francais, 1 anglais, 2 japonais), ou le savant.
    pub fn nom(&self, l: usize) -> &str {
        Some(self.noms[l.min(2)]).filter(|n| !n.is_empty()).unwrap_or(self.savant)
    }
}

pub fn atlas() -> &'static Atlas {
    static A: OnceLock<Atlas> = OnceLock::new();
    A.get_or_init(|| lire(include_bytes!("../../donnees/vivant.bin")).expect("vivant.bin"))
}

fn lire(paquet: &[u8]) -> Option<Atlas> {
    let b = miniz_oxide::inflate::decompress_to_vec_zlib(paquet).ok()?;
    let mut o = &b[..];
    fn prendre<'a>(o: &mut &'a [u8], n: usize) -> Option<&'a [u8]> {
        let (a, r) = o.split_at_checked(n)?;
        *o = r;
        Some(a)
    }
    let n = u32::from_le_bytes(prendre(&mut o, 4)?.try_into().ok()?) as usize;
    let texte = String::from_utf8(prendre(&mut o, n)?.to_vec()).ok()?;
    if prendre(&mut o, 1)?[0] as usize != GROUPES.len() {
        return None;
    }
    let mut groupes = [0u32; GROUPES.len() + 1];
    for k in 0..GROUPES.len() {
        groupes[k + 1] = groupes[k] + u32::from_le_bytes(prendre(&mut o, 4)?.try_into().ok()?);
    }
    let cles: Vec<u32> = prendre(&mut o, 4 * groupes[GROUPES.len()] as usize)?.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect();
    let mut ranges: Vec<u32> = (0..cles.len() as u32).collect();
    ranges.sort_unstable_by_key(|k| cles[*k as usize]);
    let mut lignes: Vec<u32> = texte.match_indices('\n').map(|(i, _)| i as u32 + 1).collect();
    let mut familles = Vec::new();
    let mut a = 0u32;
    for f in texte[..lignes.first().map_or(0, |l| *l as usize - 1)].split('\t') {
        familles.push(a..a + f.len() as u32);
        a += f.len() as u32 + 1;
    }
    lignes.push(texte.len() as u32 + 1);
    if lignes.len() != groupes[GROUPES.len()] as usize + 1 {
        return None;
    }
    let n = u16::from_le_bytes(prendre(&mut o, 2)?.try_into().ok()?);
    let mut lieux = Vec::with_capacity(n as usize);
    for _ in 0..n {
        let e = i16::from_le_bytes(prendre(&mut o, 2)?.try_into().ok()?);
        let mut l = Liste::new();
        for _ in 0..prendre(&mut o, 1)?[0] {
            let g = prendre(&mut o, 1)?[0];
            let n = u16::from_le_bytes(prendre(&mut o, 2)?.try_into().ok()?);
            let mut v = Vec::with_capacity(n as usize);
            for _ in 0..n {
                let (mut k, mut s) = (0u32, 0);
                loop {
                    let c = prendre(&mut o, 1)?[0];
                    k |= (c as u32 & 127) << s;
                    s += 7;
                    if c < 128 {
                        break;
                    }
                }
                v.push(groupes[g as usize] + k);
            }
            l.push((g, v));
        }
        lieux.push((e, l));
    }
    Some(Atlas { texte, cles, ranges, lignes, familles, groupes, lieux })
}

/// Le carre de mer d'un endroit.
pub fn carre(lat: f64, lon: f64) -> Lieu {
    let c = |v: f64, n: i32| ((v / 10.0).floor() as i32).clamp(0, n - 1);
    -1 - (c(lat + 90.0, 18) * 36 + c(lon + 180.0, 36)) as Lieu
}

/// L'endroit de l'atlas a (lat, lon) : l'ecoregion, ou la mer.
pub fn lieu(lat: f64, lon: f64) -> Lieu {
    match ecoregions::en(lat, lon) {
        0 => carre(lat, lon),
        e => e as Lieu,
    }
}

/// Le lieu de chaque demi-degre, du nord au sud et d'ouest en est (`GRILLE`).
pub const GRILLE: (usize, usize) = (720, 360);

pub fn grille() -> &'static [Lieu] {
    static G: OnceLock<Vec<Lieu>> = OnceLock::new();
    G.get_or_init(|| {
        let v = |k: usize| k as f64 * 0.5 + 0.25;
        (0..GRILLE.0 * GRILLE.1)
            .map(|k| {
                let (lat, lon) = (90.0 - v(k / GRILLE.0), v(k % GRILLE.0) - 180.0);
                match ecoregions::point(lat, lon) {
                    0 => carre(lat, lon),
                    e => e as Lieu,
                }
            })
            .collect()
    })
}

impl Atlas {
    pub fn combien(&self) -> usize {
        self.lignes.len() - 1
    }

    /// Les rangs des especes d'un groupe.
    pub fn du_groupe(&self, g: usize) -> std::ops::Range<Espece> {
        self.groupes[g]..self.groupes[g + 1]
    }

    pub fn groupe(&self, e: Espece) -> usize {
        self.groupes.partition_point(|d| *d <= e).saturating_sub(1).min(GROUPES.len() - 1)
    }

    pub fn fiche(&self, e: Espece) -> Fiche<'_> {
        let l = &self.texte[self.lignes[e as usize] as usize..self.lignes[e as usize + 1] as usize - 1];
        let mut c = l.split(';');
        let mut mot = || c.next().unwrap_or("");
        let (savant, noms) = (mot(), [mot(), mot(), mot()]);
        let f = &self.familles[mot().parse::<usize>().unwrap_or(0)];
        Fiche { savant, noms, famille: &self.texte[f.start as usize..f.end as usize] }
    }

    /// La cle d'une espece dans GBIF, et l'espece d'une cle.
    pub fn cle(&self, e: Espece) -> u32 {
        self.cles[e as usize]
    }

    pub fn de_cle(&self, cle: u32) -> Option<Espece> {
        self.ranges.binary_search_by_key(&cle, |k| self.cles[*k as usize]).ok().map(|k| self.ranges[k])
    }

    /// Ce qui vit a (lat, lon), groupe par groupe.
    pub fn ici(&self, lat: f64, lon: f64) -> &[(u8, Vec<Espece>)] {
        self.du_lieu(lieu(lat, lon))
    }

    pub fn du_lieu(&self, l: Lieu) -> &[(u8, Vec<Espece>)] {
        self.lieux.binary_search_by_key(&l, |x| x.0).map_or(&[], |k| &self.lieux[k].1)
    }

    /// Les especes d'un groupe a (lat, lon), les plus vues d'abord.
    pub fn especes(&self, lat: f64, lon: f64, g: usize) -> &[Espece] {
        self.ici(lat, lon).iter().find(|x| x.0 as usize == g).map_or(&[], |x| &x.1)
    }

    /// Les lieux ou cette espece a ete vue.
    pub fn ou(&self, e: Espece) -> Vec<Lieu> {
        let g = self.groupe(e) as u8;
        self.lieux.iter().filter(|(_, l)| l.iter().any(|x| x.0 == g && x.1.contains(&e))).map(|x| x.0).collect()
    }

    /// Les especes dont un nom contient ces mots (deja replies par `creatif::fold`), `max` au plus.
    pub fn cherche(&self, mots: &[String], g: Option<usize>, max: usize) -> Vec<Espece> {
        let r = g.map_or(0..self.combien() as u32, |g| self.du_groupe(g));
        r.filter(|e| {
            let l = &self.texte[self.lignes[*e as usize] as usize..self.lignes[*e as usize + 1] as usize - 1];
            let l = crate::creatif::fold(l.rsplit_once(';').map_or(l, |x| x.0));
            mots.iter().all(|m| l.contains(m.as_str()))
        })
        .take(max)
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn l_atlas_se_lit() {
        let a = atlas();
        assert!(a.combien() > 200_000, "{}", a.combien());
        for e in (0..a.combien() as u32).step_by(997) {
            let f = a.fiche(e);
            assert!(!f.savant.is_empty() && !f.famille.is_empty(), "{f:?}");
            assert!(!a.ou(e).is_empty(), "{f:?} ne vit nulle part");
        }
        for g in 0..GROUPES.len() {
            assert!(a.du_groupe(g).len() > 50, "{}", GROUPES[g]);
            assert!(a.du_groupe(g).is_empty() || a.groupe(a.du_groupe(g).start) == g && a.groupe(a.du_groupe(g).end - 1) == g);
        }
    }

    /// Le lion en Tanzanie, le bouquetin dans les Alpes, le kangourou en Australie ; jamais l'un chez l'autre.
    #[test]
    fn chacun_vit_chez_lui() {
        let a = atlas();
        let la = |lat: f64, lon: f64, savant: &str| a.ici(lat, lon).iter().flat_map(|x| &x.1).any(|e| a.fiche(*e).savant == savant);
        for (lat, lon, oui, non) in [(-2.5, 34.8, "Panthera leo", "Macropus rufus"), (46.0, 7.7, "Capra ibex", "Panthera leo"), (-24.0, 134.0, "Macropus rufus", "Capra ibex"), (44.6, -110.5, "Bison bison", "Panthera leo")] {
            assert!(la(lat, lon, oui), "{oui}");
            assert!(!la(lat, lon, non), "{non}");
        }
        // Ni zoo ni musee : pas de lion dans le Colorado ni a Londres, pas d'elephant au Texas ; mais un tigre en Siberie.
        for (lat, lon, non) in [(38.5, -109.0, "Panthera leo"), (51.5, -0.1, "Panthera leo"), (38.5, -109.0, "Gorilla gorilla"), (31.5, -97.0, "Elephas maximus")] {
            assert!(!la(lat, lon, non), "{non} en {lat}, {lon}");
        }
        assert!(la(44.0, 130.5, "Panthera tigris") && la(48.8, 2.1, "Passer domesticus") && la(40.9, -77.5, "Sturnus vulgaris"));
        // Un carre de mer n'a pas les betes de la cote voisine.
        let mer = |lat, lon, savant: &str| a.du_lieu(carre(lat, lon)).iter().flat_map(|x| &x.1).any(|e| a.fiche(*e).savant == savant);
        assert!(!mer(-5.0, 45.0, "Panthera leo") && !mer(55.0, 5.0, "Passer domesticus") && mer(-5.0, 45.0, "Chelonia mydas"));
        let lion = a.cherche(&["lion".into()], Some(MAMMIFERES), 20);
        assert!(lion.iter().any(|e| a.fiche(*e).noms[0] == "Lion"), "{:?}", lion.iter().map(|e| a.fiche(*e)).collect::<Vec<_>>());
        // En pleine mer, des poissons et pas de lion.
        assert!(!a.especes(-20.0, -100.0, POISSONS).is_empty() && a.especes(-20.0, -100.0, PLANTES).is_empty());
    }
}

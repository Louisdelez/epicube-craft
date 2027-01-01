//! Les tuiles de l'horizon (lots D11 et S6 du plan Terre) : la surface de la Terre vue de loin, une grille de hauteurs et
//! de matieres par morceau de face. Au niveau 0, une tuile couvre toute une face ; chaque niveau la coupe en quatre. Les
//! niveaux grossiers sont calcules d'avance (`planete-prep horizon`), les fins par le serveur, a la demande.
use super::globe;
use std::io::{self, Read, Seek, SeekFrom};

/// Les cases d'un cote de tuile.
pub const N: usize = 64;
/// Les points d'un cote : ceux des cases, et un de plus tout autour, pour la pente des bords.
pub const L: usize = N + 3;
/// Le dernier niveau calcule d'avance : 563 m d'un point a l'autre.
pub const AVANCE: u8 = 8;
/// Le niveau le plus fin : 1,1 m d'un point a l'autre.
pub const FIN: u8 = 17;

/// Une tuile : sa face, son niveau, et sa place a ce niveau.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, serde::Serialize, serde::Deserialize)]
pub struct Tuile {
    pub face: u8,
    pub niveau: u8,
    pub x: u32,
    pub z: u32,
}

impl Tuile {
    pub fn existe(self) -> bool {
        self.face < 6 && self.niveau <= FIN && self.x < 1 << self.niveau && self.z < 1 << self.niveau
    }
    /// Le cote d'une case, en blocs.
    pub fn pas(self) -> f64 {
        globe::COTE as f64 / (N as f64 * (1u64 << self.niveau) as f64)
    }
    /// Le point (i, j) de la tuile dans le monde plat (de -1 a N + 1).
    pub fn point(self, i: i32, j: i32) -> (f64, f64) {
        let (x, z) = ((self.x as i64 * N as i64 + i as i64) as f64, (self.z as i64 * N as i64 + j as i64) as f64);
        (self.face as f64 * globe::PAS as f64 + x * self.pas(), z * self.pas())
    }
    pub fn enfants(self) -> [Tuile; 4] {
        std::array::from_fn(|k| Tuile { niveau: self.niveau + 1, x: self.x * 2 + (k & 1) as u32, z: self.z * 2 + (k >> 1) as u32, ..self })
    }
    pub fn parent(self) -> Option<Tuile> {
        (self.niveau > 0).then(|| Tuile { niveau: self.niveau - 1, x: self.x / 2, z: self.z / 2, ..self })
    }
    /// Son rang parmi les tuiles de son niveau.
    pub fn rang(self) -> usize {
        let n = 1usize << self.niveau;
        (self.face as usize * n + self.z as usize) * n + self.x as usize
    }
}

/// Le rang du point (i, j) dans une tuile, de -1 a N + 1.
#[inline]
pub fn pi(i: i32, j: i32) -> usize {
    (j + 1) as usize * L + (i + 1) as usize
}

/// Ce que dit une tuile en chaque point : la hauteur (metres), et de quoi il est fait : deux aspects
/// (`milieu::Aspect` : une matiere, ou l'herbe ou la foret d'un milieu) et la part du premier (sur 255). Une eau seule dit sa
/// profondeur a la place du second : deux, plus deux par metre (moins de deux : on ne la sait pas).
#[derive(Clone, Debug, PartialEq)]
pub struct Donnees {
    pub h: Vec<i16>,
    pub m: Vec<[u8; 3]>,
}

impl Donnees {
    pub fn emballer(&self) -> Vec<u8> {
        let mut o = Vec::with_capacity(L * L * 5);
        let mut haut = Vec::with_capacity(L * L);
        for k in 0..L * L {
            // L'ecart avec ce que disent les voisines de gauche et du dessus.
            let (x, y) = (k % L, k / L);
            let v = |k: usize| self.h[k];
            let p = match (x > 0, y > 0) {
                (false, false) => 0,
                (true, false) => v(k - 1),
                (false, true) => v(k - L),
                _ => v(k - 1).wrapping_add(v(k - L)).wrapping_sub(v(k - L - 1)),
            };
            let e = self.h[k].wrapping_sub(p);
            let z = ((e << 1) ^ (e >> 15)) as u16;
            o.push(z as u8);
            haut.push((z >> 8) as u8);
        }
        o.extend(haut);
        o.extend(self.m.iter().map(|m| m[0]));
        o.extend(self.m.iter().map(|m| m[1]));
        o.extend(self.m.iter().map(|m| m[2]));
        miniz_oxide::deflate::compress_to_vec(&o, 6)
    }

    pub fn deballer(b: &[u8]) -> Option<Donnees> {
        let n = L * L;
        let o = miniz_oxide::inflate::decompress_to_vec_with_limit(b, n * 5).ok()?;
        if o.len() != n * 5 {
            return None;
        }
        let mut h = vec![0i16; n];
        for k in 0..n {
            let z = o[k] as u16 | (o[n + k] as u16) << 8;
            let e = (z >> 1) as i16 ^ -((z & 1) as i16);
            let (x, y) = (k % L, k / L);
            let p = match (x > 0, y > 0) {
                (false, false) => 0,
                (true, false) => h[k - 1],
                (false, true) => h[k - L],
                _ => h[k - 1].wrapping_add(h[k - L]).wrapping_sub(h[k - L - 1]),
            };
            h[k] = p.wrapping_add(e);
        }
        Some(Donnees { h, m: (0..n).map(|k| [o[2 * n + k], o[3 * n + k], o[4 * n + k]]).collect() })
    }
}

/// Le fichier d'un niveau calcule d'avance : `"EPH2"`, le niveau (`u32`), puis pour chaque tuile, dans l'ordre de `rang`,
/// sa place et sa longueur (`u64` : 40 bits et 24 bits), puis les tuiles emballees, dans n'importe quel ordre.
pub const MAGIE: &[u8; 4] = b"EPH2";

pub fn nom(niveau: u8) -> String {
    format!("niveau-{niveau}.eph")
}

/// Les niveaux calcules d'avance, ouverts.
pub struct Avance {
    niveaux: Vec<(std::sync::Mutex<std::fs::File>, Vec<u64>)>,
}

impl Avance {
    pub fn ouvrir(dossier: &std::path::Path) -> io::Result<Avance> {
        let mut niveaux = Vec::new();
        for l in 0..=AVANCE {
            let mut f = std::fs::File::open(dossier.join(nom(l)))?;
            let mut t = [0u8; 8];
            f.read_exact(&mut t)?;
            if &t[..4] != MAGIE || t[4] != l {
                return Err(io::Error::new(io::ErrorKind::InvalidData, "pas un niveau d'horizon"));
            }
            let mut b = vec![0u8; 6 * (1usize << (2 * l)) * 8];
            f.read_exact(&mut b)?;
            niveaux.push((std::sync::Mutex::new(f), b.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect()));
        }
        Ok(Avance { niveaux })
    }

    /// Les octets d'une tuile (`Donnees::deballer`).
    pub fn lire(&self, t: Tuile) -> Option<Vec<u8>> {
        let (f, places) = self.niveaux.get(t.niveau as usize)?;
        // Pas encore ecrite (longueur nulle) : comme absente.
        let p = *places.get(t.rang()).filter(|p| **p >> 40 > 0)?;
        let mut b = vec![0u8; (p >> 40) as usize];
        let mut f = f.lock().unwrap_or_else(|e| e.into_inner());
        f.seek(SeekFrom::Start(p & ((1 << 40) - 1))).ok()?;
        f.read_exact(&mut b).ok()?;
        Some(b)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn une_tuile_relue_est_la_meme() {
        let d = Donnees { h: (0..L * L).map(|k| ((k * k) % 9000) as i16 - 430).collect(), m: (0..L * L).map(|k| [(k % 119) as u8, (k % 7) as u8, (k % 256) as u8]).collect() };
        assert_eq!(Donnees::deballer(&d.emballer()).unwrap(), d);
        assert!(Donnees::deballer(&d.emballer()[..40]).is_none());
    }

    /// Les points d'une tuile sont ceux de ses enfants, un sur deux ; deux voisines partagent leur bord.
    #[test]
    fn les_tuiles_s_emboitent() {
        let t = Tuile { face: 3, niveau: 9, x: 300, z: 17 };
        assert!(t.existe());
        let e = t.enfants();
        assert!(e.iter().all(|e| e.parent() == Some(t)));
        assert_eq!(t.point(10, 20), e[0].point(20, 40));
        assert_eq!(t.point(40, 50), e[3].point(16, 36));
        assert_eq!(t.point(N as i32, 5), Tuile { x: 301, ..t }.point(0, 5));
        assert!(!Tuile { x: 512, ..t }.existe());
    }
}

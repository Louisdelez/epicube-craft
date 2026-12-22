// Les shapefiles d'HydroSHEDS, lus par dessus une projection du fichier en memoire : polygones, lignes et leur table.

use memmap2::Mmap;
use std::fs::File;
use std::path::Path;

pub fn projeter(c: &Path) -> Result<Mmap, String> {
    let f = File::open(c).map_err(|e| format!("{} : {e}", c.display()))?;
    // Lecture seule de fichiers decompactes par nous dans travail/, que rien d'autre ne modifie.
    unsafe { Mmap::map(&f) }.map_err(|e| format!("{} : {e}", c.display()))
}

fn f64_a(b: &[u8], k: usize) -> f64 {
    f64::from_le_bytes(b[k..k + 8].try_into().unwrap())
}
fn i32_a(b: &[u8], k: usize) -> i32 {
    i32::from_le_bytes(b[k..k + 4].try_into().unwrap())
}

/// Les formes d'un `.shp` (polygones ou lignes).
pub struct Formes {
    shp: Mmap,
    /// Ou commence chaque forme (apres les 8 octets de son en-tete).
    places: Vec<usize>,
}

impl Formes {
    pub fn ouvrir(base: &Path) -> Result<Formes, String> {
        let shp = projeter(&base.with_extension("shp"))?;
        let shx = projeter(&base.with_extension("shx"))?;
        let places = shx[100..].chunks_exact(8).map(|c| i32::from_be_bytes(c[..4].try_into().unwrap()) as usize * 2 + 8).collect();
        Ok(Formes { shp, places })
    }
    pub fn nombre(&self) -> usize {
        self.places.len()
    }
    /// Ouest, sud, est, nord.
    pub fn cadre(&self, k: usize) -> [f64; 4] {
        let p = self.places[k];
        if i32_a(&self.shp, p) == 0 {
            return [1.0, 1.0, 0.0, 0.0];
        }
        [0, 1, 2, 3].map(|i| f64_a(&self.shp, p + 4 + i * 8))
    }
    /// Appelle `f` avec chaque anneau ou chaque trait : un acces a ses points (longitude, latitude).
    pub fn parties(&self, k: usize, mut f: impl FnMut(&mut dyn Iterator<Item = (f64, f64)>)) {
        let p = self.places[k];
        let b = &self.shp;
        if i32_a(b, p) == 0 {
            return;
        }
        let (np, n) = (i32_a(b, p + 36) as usize, i32_a(b, p + 40) as usize);
        let points = p + 44 + np * 4;
        for q in 0..np {
            let de = i32_a(b, p + 44 + q * 4) as usize;
            let a = if q + 1 < np { i32_a(b, p + 44 + q * 4 + 4) as usize } else { n };
            f(&mut b[points + de * 16..points + a * 16].chunks_exact(16).map(|c| (f64_a(c, 0), f64_a(c, 8))));
        }
    }
}

/// La table d'un `.dbf`.
pub struct Table {
    b: Mmap,
    debut: usize,
    pas: usize,
    pub nombre: usize,
    champs: Vec<(String, usize, usize)>,
}

impl Table {
    pub fn ouvrir(base: &Path) -> Result<Table, String> {
        let b = projeter(&base.with_extension("dbf"))?;
        let nombre = i32_a(&b, 4) as usize;
        let debut = u16::from_le_bytes([b[8], b[9]]) as usize;
        let pas = u16::from_le_bytes([b[10], b[11]]) as usize;
        let (mut champs, mut place, mut k) = (Vec::new(), 1, 32);
        while b[k] != 13 {
            let nom = String::from_utf8_lossy(&b[k..k + 11]).trim_end_matches('\0').to_string();
            let n = b[k + 16] as usize;
            champs.push((nom, place, n));
            place += n;
            k += 32;
        }
        Ok(Table { b, debut, pas, nombre, champs })
    }
    pub fn champ(&self, nom: &str) -> Result<(usize, usize), String> {
        self.champs.iter().find(|c| c.0 == nom).map(|c| (c.1, c.2)).ok_or_else(|| format!("champ {nom} absent"))
    }
    pub fn texte(&self, ligne: usize, c: (usize, usize)) -> &str {
        let d = self.debut + ligne * self.pas + c.0;
        std::str::from_utf8(&self.b[d..d + c.1]).unwrap_or("").trim()
    }
    pub fn nombre(&self, ligne: usize, c: (usize, usize)) -> f64 {
        self.texte(ligne, c).parse().unwrap_or(0.0)
    }
}

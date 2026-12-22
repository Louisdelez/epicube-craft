// Un lecteur de GeoTIFF a nous, juste ce qu'il faut pour les sources de la recette : classique ou BigTIFF,
// petit-boutiste, une seule bande, en tuiles ou en bandes, non compresse, Deflate ou LZW, predicteurs 1, 2 et 3.

use std::fs::File;
use std::os::unix::fs::FileExt;
use std::path::Path;

/// Une image du fichier : la pleine resolution, ou un de ses apercus.
#[derive(Clone, Debug, Default)]
pub struct Image {
    pub largeur: usize,
    pub hauteur: usize,
    /// La taille d'une tuile (ou d'une bande : toute la largeur, `RowsPerStrip` lignes).
    pub tl: usize,
    pub th: usize,
    pub bits: usize,
    /// 1 entier positif, 2 entier signe, 3 virgule flottante.
    pub sorte: u16,
    compression: u16,
    predicteur: u16,
    en_bandes: bool,
    decalages: Vec<u64>,
    tailles: Vec<u64>,
    /// Le point du monde du coin (ou du centre, si `point`) du pixel (0, 0), puis la taille d'un pixel.
    pub origine: (f64, f64),
    pub pas: (f64, f64),
    /// Vrai si l'origine est le centre du premier pixel (`PixelIsPoint`).
    pub point: bool,
}

pub struct Tiff {
    f: File,
    pub images: Vec<Image>,
}

fn u(b: &[u8], n: usize) -> u64 {
    b[..n].iter().rev().fold(0, |a, &x| a << 8 | x as u64)
}

impl Tiff {
    pub fn ouvrir(chemin: &Path) -> Result<Tiff, String> {
        let f = File::open(chemin).map_err(|e| format!("{} : {e}", chemin.display()))?;
        let faute = |quoi: &str| format!("{} : {quoi}", chemin.display());
        let lire = |pos: u64, n: usize| -> Result<Vec<u8>, String> {
            let mut b = vec![0; n];
            f.read_exact_at(&mut b, pos).map_err(|e| faute(&e.to_string()))?;
            Ok(b)
        };
        let tete = lire(0, 16)?;
        if &tete[..2] != b"II" {
            return Err(faute("pas un TIFF petit-boutiste"));
        }
        let grand = u(&tete[2..], 2) == 43;
        let (mot, entree, compte) = if grand { (8, 20, 8) } else { (4, 12, 2) };
        let mut suivant = if grand { u(&tete[8..], 8) } else { u(&tete[4..], 4) };
        let mut images: Vec<Image> = Vec::new();
        while suivant != 0 {
            let n = u(&lire(suivant, compte)?, compte) as usize;
            let table = lire(suivant + compte as u64, n * entree + mot)?;
            suivant = u(&table[n * entree..], mot);
            let mut im = Image { bits: 1, sorte: 1, compression: 1, predicteur: 1, ..Default::default() };
            for e in table[..n * entree].chunks(entree) {
                let (etiquette, genre) = (u(e, 2), u(&e[2..], 2));
                let nb = u(&e[4..], mot) as usize;
                let t = match genre {
                    1 | 2 | 6 | 7 => 1,
                    3 | 8 => 2,
                    4 | 9 | 11 => 4,
                    _ => 8,
                };
                if !matches!(etiquette, 256..=259 | 273 | 278 | 279 | 317 | 322..=325 | 339 | 33550 | 33922 | 34735) {
                    continue;
                }
                let corps = &e[4 + mot..];
                let donnees = if nb * t <= mot { corps[..nb * t].to_vec() } else { lire(u(corps, mot), nb * t)? };
                let entiers = || donnees.chunks(t).map(|c| u(c, t)).collect::<Vec<u64>>();
                let reels = || donnees.chunks(8).map(|c| f64::from_bits(u(c, 8))).collect::<Vec<f64>>();
                let un = || u(&donnees, t.min(donnees.len())) as usize;
                match etiquette {
                    256 => im.largeur = un(),
                    257 => im.hauteur = un(),
                    258 => im.bits = un(),
                    259 => im.compression = un() as u16,
                    317 => im.predicteur = un() as u16,
                    322 => im.tl = un(),
                    323 => im.th = un(),
                    273 | 324 => {
                        im.en_bandes = etiquette == 273;
                        im.decalages = entiers();
                    }
                    279 | 325 => im.tailles = entiers(),
                    278 => im.th = un(),
                    339 => im.sorte = un() as u16,
                    33550 => {
                        let r = reels();
                        im.pas = (r[0], r[1]);
                    }
                    33922 => {
                        let r = reels();
                        im.origine = (r[3], r[4]);
                    }
                    34735 => {
                        im.point = entiers().chunks(4).any(|c| c[0] == 1025 && c[3] == 2);
                    }
                    _ => {}
                }
            }
            if im.en_bandes {
                im.tl = im.largeur;
                im.th = im.th.min(im.hauteur);
            }
            if !matches!(im.compression, 1 | 5 | 8 | 32946) {
                return Err(faute(&format!("compression {} inconnue", im.compression)));
            }
            images.push(im);
        }
        if images.is_empty() {
            return Err(faute("aucune image"));
        }
        Ok(Tiff { f, images })
    }

    /// Les octets compresses d'une tuile, sans les decoder (pour separer la lecture du disque du calcul).
    pub fn brute(&self, niveau: usize, tx: usize, ty: usize) -> Result<Vec<u8>, String> {
        let im = &self.images[niveau];
        let k = ty * im.colonnes() + tx;
        let mut b = vec![0; im.tailles[k] as usize];
        self.f.read_exact_at(&mut b, im.decalages[k]).map_err(|e| format!("tuile {tx},{ty} : {e}"))?;
        Ok(b)
    }

    pub fn tuile(&self, niveau: usize, tx: usize, ty: usize) -> Result<Vec<u8>, String> {
        self.images[niveau].decoder(&self.brute(niveau, tx, ty)?, ty)
    }
}

impl Image {
    pub fn colonnes(&self) -> usize {
        self.largeur.div_ceil(self.tl)
    }
    pub fn rangees(&self) -> usize {
        self.hauteur.div_ceil(self.th)
    }
    /// Ou commence une tuile dans le fichier, et sa taille : pour lire le disque dans l'ordre.
    pub fn place(&self, tx: usize, ty: usize) -> (u64, u64) {
        let k = ty * self.colonnes() + tx;
        (self.decalages[k], self.tailles[k])
    }

    /// Une tuile decodee : `tl * th` valeurs, petit-boutistes (la derniere bande d'un fichier peut etre plus courte).
    pub fn decoder(&self, brut: &[u8], ty: usize) -> Result<Vec<u8>, String> {
        let o = self.bits / 8;
        let lignes = if self.en_bandes { self.th.min(self.hauteur - ty * self.th) } else { self.th };
        let mut b = vec![0u8; self.tl * lignes * o];
        if brut.is_empty() {
            return Ok(b); // une tuile creuse : rien d'ecrit
        }
        if self.compression == 1 {
            let n = b.len().min(brut.len());
            b[..n].copy_from_slice(&brut[..n]);
        } else if self.compression == 5 {
            let mut d = weezl::decode::Decoder::with_tiff_size_switch(weezl::BitOrder::Msb, 8);
            let v = d.decode(brut).map_err(|e| e.to_string())?;
            let n = b.len().min(v.len());
            b[..n].copy_from_slice(&v[..n]);
        } else {
            let n = libdeflater::Decompressor::new().zlib_decompress(brut, &mut b).map_err(|e| e.to_string())?;
            if n != b.len() {
                return Err(format!("{n} octets decodes au lieu de {}", b.len()));
            }
        }
        let pas = self.tl * o;
        match (self.predicteur, o) {
            (1, _) => {}
            (2, 1) => b.chunks_mut(pas).for_each(|l| (1..l.len()).for_each(|i| l[i] = l[i].wrapping_add(l[i - 1]))),
            (2, 2) | (2, 4) => {
                for l in b.chunks_mut(pas) {
                    let mut a = 0u32;
                    for c in l.chunks_exact_mut(o) {
                        a = a.wrapping_add(u(c, o) as u32);
                        c.copy_from_slice(&a.to_le_bytes()[..o]);
                    }
                }
            }
            // Le predicteur des nombres a virgule : octets ranges par poids, du plus fort au plus faible, puis en differences.
            (3, _) => {
                let mut t = vec![0u8; pas];
                for l in b.chunks_mut(pas) {
                    (1..pas).for_each(|i| l[i] = l[i].wrapping_add(l[i - 1]));
                    for i in 0..self.tl {
                        for k in 0..o {
                            t[i * o + o - 1 - k] = l[k * self.tl + i];
                        }
                    }
                    l.copy_from_slice(&t);
                }
            }
            (p, _) => return Err(format!("predicteur {p} inconnu")),
        }
        Ok(b)
    }
}

/// Les valeurs d'une tuile decodee, en nombres a virgule.
pub fn reels(b: &[u8]) -> Vec<f32> {
    b.chunks_exact(4).map(|c| f32::from_le_bytes(c.try_into().unwrap())).collect()
}

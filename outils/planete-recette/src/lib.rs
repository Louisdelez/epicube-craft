//! La recette de la Terre : ses tuiles, et leur lecture.
//!
//! Une tuile est une grille de points, coupee en blocs carres compresses un par un : on lit un bloc sans decoder le
//! reste. Le point (0, 0) est le coin nord-ouest ; les points vont vers l'est puis vers le sud. La derniere rangee et la
//! derniere colonne n'y sont pas : elles appartiennent aux tuiles voisines.
//!
//! `"EPT1"`, sorte (1 octet), 3 octets nuls, largeur, hauteur, cote d'un bloc (`u32`), puis la place de chaque bloc
//! (`u64`, un de plus que de blocs), puis les blocs. Tout est petit-boutiste. Le premier octet d'un bloc dit son codage.

pub mod cours;
mod lecture;
pub mod lits;
/// Les milieux de la Terre : le meme fichier que celui du jeu.
#[path = "../../../shared/src/planete/milieu.rs"]
pub mod milieu;
pub mod rivieres;
pub mod terrain;
pub use lecture::{nom, Glace, Lac, Point, Recette, LAC};

use std::fs::File;
use std::io;
use std::path::Path;

const MAGIE: &[u8; 4] = b"EPT1";
const TETE: usize = 20;

/// Une valeur rangee dans une tuile.
pub trait Valeur: Copy + PartialEq + Default + Send + Sync + 'static {
    const SORTE: u8;
    const TAILLE: usize;
    fn ecrire(self, o: &mut Vec<u8>);
    fn lire(b: &[u8]) -> Self;
    /// Les hauteurs se predisent par leurs voisines ; les numeros et les classes, non.
    fn en_i16(self) -> Option<i16> {
        None
    }
    fn de_i16(_: i16) -> Self {
        Self::default()
    }
    /// `n` valeurs rangees par poids d'octet : tous les octets faibles, puis les suivants.
    fn de_plans(d: Vec<u8>, n: usize) -> Vec<Self> {
        let mut c = [0u8; 8];
        (0..n)
            .map(|i| {
                (0..Self::TAILLE).for_each(|k| c[k] = d[k * n + i]);
                Self::lire(&c)
            })
            .collect()
    }
}

macro_rules! valeur {
    ($t:ty, $s:expr $(, $plans:item)?) => {
        impl Valeur for $t {
            const SORTE: u8 = $s;
            const TAILLE: usize = std::mem::size_of::<$t>();
            fn ecrire(self, o: &mut Vec<u8>) {
                o.extend_from_slice(&self.to_le_bytes());
            }
            fn lire(b: &[u8]) -> Self {
                Self::from_le_bytes(b[..Self::TAILLE].try_into().unwrap())
            }
            $($plans)?
        }
    };
}
valeur!(u8, 1, fn de_plans(d: Vec<u8>, _: usize) -> Vec<u8> { d });
valeur!(u16, 2);
valeur!(u32, 4, fn de_plans(d: Vec<u8>, n: usize) -> Vec<u32> {
    let (a, r) = d.split_at(n);
    let (b, r) = r.split_at(n);
    let (c, e) = r.split_at(n);
    a.iter().zip(b).zip(c).zip(e).map(|(((a, b), c), e)| u32::from_le_bytes([*a, *b, *c, *e])).collect()
});
impl Valeur for i16 {
    const SORTE: u8 = 3;
    const TAILLE: usize = 2;
    fn ecrire(self, o: &mut Vec<u8>) {
        o.extend_from_slice(&self.to_le_bytes());
    }
    fn lire(b: &[u8]) -> Self {
        i16::from_le_bytes([b[0], b[1]])
    }
    fn en_i16(self) -> Option<i16> {
        Some(self)
    }
    fn de_i16(v: i16) -> i16 {
        v
    }
}

/// Les codages d'un bloc.
const UNI: u8 = 0;
const PLAN: u8 = 1;
const MEDIAN: u8 = 2;
const OCTETS: u8 = 3;

/// Ce que valent les voisines d'un point : gauche, haut, et le coin entre les deux.
fn predire(b: &[i16], l: usize, i: usize, codage: u8) -> i16 {
    let (x, y) = (i % l, i / l);
    match (x > 0, y > 0) {
        (false, false) => 0,
        (true, false) => b[i - 1],
        (false, true) => b[i - l],
        (true, true) => {
            let (g, h, d) = (b[i - 1], b[i - l], b[i - l - 1]);
            if codage == PLAN {
                g.wrapping_add(h).wrapping_sub(d)
            } else if d >= g.max(h) {
                g.min(h)
            } else if d <= g.min(h) {
                g.max(h)
            } else {
                g.wrapping_add(h).wrapping_sub(d)
            }
        }
    }
}

fn coder<V: Valeur>(v: &[V], l: usize, niveau: i32) -> Vec<u8> {
    let mut o = Vec::new();
    if v.iter().all(|x| *x == v[0]) {
        o.push(UNI);
        v[0].ecrire(&mut o);
        return o;
    }
    let serrer = |codage: u8, b: &[u8]| {
        let mut o = vec![codage];
        o.extend(zstd::bulk::compress(b, niveau).expect("zstd en memoire"));
        o
    };
    if v[0].en_i16().is_some() {
        let b: Vec<i16> = v.iter().map(|x| x.en_i16().unwrap()).collect();
        let essai = |codage: u8| {
            let (mut bas, mut grands) = (Vec::with_capacity(b.len()), Vec::new());
            for i in 0..b.len() {
                let e = b[i].wrapping_sub(predire(&b, l, i, codage));
                let z = ((e << 1) ^ (e >> 15)) as u16;
                bas.push(z.min(255) as u8);
                if z >= 255 {
                    grands.extend_from_slice(&z.to_le_bytes());
                }
            }
            bas.extend(grands);
            serrer(codage, &bas)
        };
        let (p, m) = (essai(PLAN), essai(MEDIAN));
        return if p.len() < m.len() { p } else { m };
    }
    // Par poids : tous les octets faibles, puis les suivants.
    let mut brut = Vec::with_capacity(v.len() * V::TAILLE);
    v.iter().for_each(|x| x.ecrire(&mut brut));
    let range: Vec<u8> = (0..V::TAILLE).flat_map(|k| brut.iter().skip(k).step_by(V::TAILLE).copied()).collect();
    serrer(OCTETS, &range)
}

fn casse(quoi: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, quoi.to_string())
}

fn decoder<V: Valeur>(b: &[u8], l: usize, n: usize) -> io::Result<Vec<V>> {
    let (&codage, corps) = b.split_first().ok_or_else(|| casse("bloc vide"))?;
    if codage == UNI {
        return if corps.len() == V::TAILLE { Ok(vec![V::lire(corps); n]) } else { Err(casse("bloc uni mal forme")) };
    }
    // Chaque fil garde son decodeur : en refaire un par bloc coute autant que de decoder.
    thread_local!(static DECODEUR: std::cell::RefCell<Option<zstd::bulk::Decompressor<'static>>> = const { std::cell::RefCell::new(None) });
    let d = DECODEUR.with_borrow_mut(|z| -> io::Result<Vec<u8>> {
        if z.is_none() {
            *z = Some(zstd::bulk::Decompressor::new()?);
        }
        z.as_mut().unwrap().decompress(corps, n * V::TAILLE.max(3))
    })?;
    match codage {
        PLAN | MEDIAN if V::SORTE == i16::SORTE && d.len() >= n => {
            let mut grands = d[n..].chunks_exact(2);
            // Les ecarts d'abord, puis chaque rangee depuis celle du dessus.
            let mut r = vec![0i16; n];
            for (r, z) in r.iter_mut().zip(&d) {
                let z = match z {
                    255 => grands.next().map(|c| u16::from_le_bytes([c[0], c[1]])).ok_or_else(|| casse("bloc coupe"))?,
                    z => *z as u16,
                };
                *r = (z >> 1) as i16 ^ -((z & 1) as i16);
            }
            for i in 1..l.min(n) {
                r[i] = r[i].wrapping_add(r[i - 1]);
            }
            for y in 1..n / l {
                let (avant, reste) = r.split_at_mut(y * l);
                let (haut, ligne) = (&avant[(y - 1) * l..], &mut reste[..l]);
                ligne[0] = ligne[0].wrapping_add(haut[0]);
                let (mut g, mut coin) = (ligne[0], haut[0]);
                for (v, &h) in ligne[1..].iter_mut().zip(&haut[1..]) {
                    let plan = g.wrapping_add(h).wrapping_sub(coin);
                    let p = if codage == PLAN {
                        plan
                    } else if coin >= g.max(h) {
                        g.min(h)
                    } else if coin <= g.min(h) {
                        g.max(h)
                    } else {
                        plan
                    };
                    *v = v.wrapping_add(p);
                    (g, coin) = (*v, h);
                }
            }
            Ok(r.into_iter().map(V::de_i16).collect())
        }
        OCTETS if d.len() == n * V::TAILLE => Ok(V::de_plans(d, n)),
        _ => Err(casse("codage de bloc inconnu")),
    }
}

/// Les octets d'une tuile. `niveau` : l'effort de zstd (3 pour le relief, plus pour les classes).
pub fn ecrire<V: Valeur>(v: &[V], largeur: usize, hauteur: usize, bloc: usize, niveau: i32) -> Vec<u8> {
    assert_eq!(v.len(), largeur * hauteur);
    let mut blocs = Vec::new();
    let mut tampon = Vec::new();
    for by in (0..hauteur).step_by(bloc) {
        for bx in (0..largeur).step_by(bloc) {
            let l = bloc.min(largeur - bx);
            tampon.clear();
            for y in by..(by + bloc).min(hauteur) {
                tampon.extend_from_slice(&v[y * largeur + bx..y * largeur + bx + l]);
            }
            blocs.push(coder(&tampon, l, niveau));
        }
    }
    assembler::<V>(&blocs, largeur, hauteur, bloc)
}

/// Une tuile dont tous les points ont la meme valeur.
pub fn ecrire_unie<V: Valeur>(v: V, largeur: usize, hauteur: usize) -> Vec<u8> {
    let mut o = vec![UNI];
    v.ecrire(&mut o);
    assembler::<V>(&[o], largeur, hauteur, largeur.max(hauteur))
}

fn assembler<V: Valeur>(blocs: &[Vec<u8>], largeur: usize, hauteur: usize, bloc: usize) -> Vec<u8> {
    let mut o = Vec::with_capacity(TETE + blocs.len() * 9 + blocs.iter().map(Vec::len).sum::<usize>());
    o.extend_from_slice(MAGIE);
    o.extend_from_slice(&[V::SORTE, 0, 0, 0]);
    for n in [largeur, hauteur, bloc] {
        o.extend_from_slice(&(n as u32).to_le_bytes());
    }
    let mut place = (TETE + (blocs.len() + 1) * 8) as u64;
    o.extend_from_slice(&place.to_le_bytes());
    for b in blocs {
        place += b.len() as u64;
        o.extend_from_slice(&place.to_le_bytes());
    }
    blocs.iter().for_each(|b| o.extend_from_slice(b));
    o
}

/// Lit a une place du fichier, sans deplacer celle des autres fils.
fn lire_a(f: &File, b: &mut [u8], place: u64) -> io::Result<()> {
    #[cfg(unix)]
    return std::os::unix::fs::FileExt::read_exact_at(f, b, place);
    #[cfg(windows)]
    {
        let mut n = 0;
        while n < b.len() {
            match std::os::windows::fs::FileExt::seek_read(f, &mut b[n..], place + n as u64)? {
                0 => return Err(io::ErrorKind::UnexpectedEof.into()),
                k => n += k,
            }
        }
        Ok(())
    }
}

/// Une tuile ouverte : son en-tete en memoire, ses blocs lus a la demande.
#[derive(Debug)]
pub struct Tuile {
    f: File,
    pub sorte: u8,
    pub largeur: usize,
    pub hauteur: usize,
    pub bloc: usize,
    places: Vec<u64>,
}

impl Tuile {
    pub fn ouvrir(chemin: &Path) -> io::Result<Tuile> {
        let f = File::open(chemin)?;
        let mut t = [0u8; TETE];
        lire_a(&f, &mut t, 0)?;
        let n = |k: usize| u32::from_le_bytes(t[k..k + 4].try_into().unwrap()) as usize;
        let (largeur, hauteur, bloc) = (n(8), n(12), n(16));
        if &t[..4] != MAGIE || largeur == 0 || hauteur == 0 || bloc == 0 || largeur > 1 << 20 || hauteur > 1 << 20 {
            return Err(casse("pas une tuile de la recette"));
        }
        let mut p = vec![0u8; (largeur.div_ceil(bloc) * hauteur.div_ceil(bloc) + 1) * 8];
        lire_a(&f, &mut p, TETE as u64)?;
        let places: Vec<u64> = p.chunks_exact(8).map(|c| u64::from_le_bytes(c.try_into().unwrap())).collect();
        if places.windows(2).any(|w| w[0] > w[1]) || places.last() != Some(&f.metadata()?.len()) {
            return Err(casse("tuile coupee"));
        }
        Ok(Tuile { f, sorte: t[4], largeur, hauteur, bloc, places })
    }

    pub fn colonnes(&self) -> usize {
        self.largeur.div_ceil(self.bloc)
    }

    /// La taille du bloc (bx, by) : ceux des bords est et sud peuvent etre plus petits.
    pub fn taille(&self, bx: usize, by: usize) -> (usize, usize) {
        (self.bloc.min(self.largeur - bx * self.bloc), self.bloc.min(self.hauteur - by * self.bloc))
    }

    pub fn bloc<V: Valeur>(&self, bx: usize, by: usize) -> io::Result<Vec<V>> {
        if V::SORTE != self.sorte {
            return Err(casse("tuile d'une autre sorte"));
        }
        let k = by * self.colonnes() + bx;
        let mut b = vec![0u8; (self.places[k + 1] - self.places[k]) as usize];
        lire_a(&self.f, &mut b, self.places[k])?;
        let (l, h) = self.taille(bx, by);
        decoder(&b, l, l * h)
    }

    /// Toute la tuile.
    pub fn tout<V: Valeur>(&self) -> io::Result<Vec<V>> {
        let mut r = vec![V::default(); self.largeur * self.hauteur];
        for by in 0..self.hauteur.div_ceil(self.bloc) {
            for bx in 0..self.colonnes() {
                let b = self.bloc::<V>(bx, by)?;
                let (l, _) = self.taille(bx, by);
                for (y, ligne) in b.chunks(l).enumerate() {
                    let d = (by * self.bloc + y) * self.largeur + bx * self.bloc;
                    r[d..d + l].copy_from_slice(ligne);
                }
            }
        }
        Ok(r)
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn aller_retour<V: Valeur + std::fmt::Debug>(nom: &str, v: Vec<V>, l: usize, h: usize, bloc: usize) {
        // A cote du programme d'essai, donc dans target/, jamais dans le dossier temporaire du systeme.
        let c = std::env::current_exe().unwrap().with_file_name(format!("essai-{nom}.ept"));
        std::fs::write(&c, ecrire(&v, l, h, bloc, 3)).unwrap();
        let t = Tuile::ouvrir(&c).unwrap();
        assert_eq!(t.tout::<V>().unwrap(), v, "{nom}");
        std::fs::remove_file(&c).unwrap();
    }

    #[test]
    fn une_tuile_relue_est_la_meme() {
        let (l, h) = (100, 70);
        let relief: Vec<i16> = (0..l * h).map(|i| ((i % l) as f32 * 0.3).sin().mul_add(900.0, (i / l) as f32 * 40.0) as i16).collect();
        aller_retour("relief", relief, l, h, 48);
        // Les pires sauts : du plus bas au plus haut, d'un point a l'autre.
        aller_retour("sauts", (0..l * h).map(|i| if i * 7 % 3 == 0 { i16::MIN } else { i16::MAX }).collect(), l, h, 33);
        aller_retour("eau", (0..l * h).map(|i| if i % 9 < 4 { 1_427_688u32 } else { i as u32 / 500 }).collect(), l, h, 48);
        aller_retour("classes", (0..l * h).map(|i| (i / 37 % 11 * 10) as u8).collect::<Vec<u8>>(), l, h, 30);
        aller_retour("unie", vec![7u16; l * h], l, h, 240);
    }

    #[test]
    fn une_tuile_coupee_est_refusee() {
        let c = std::env::current_exe().unwrap().with_file_name("essai-coupee.ept");
        let o = ecrire(&(0..900).map(|i| i as i16).collect::<Vec<_>>(), 30, 30, 10, 3);
        std::fs::write(&c, &o[..o.len() - 1]).unwrap();
        assert!(Tuile::ouvrir(&c).is_err());
        std::fs::remove_file(&c).unwrap();
    }
}

//! Lot C2 du plan de la Terre : le cube, 16 x 16 x 16 cases, l'unite des mondes sans plafond ni plancher.
//!
//! Une colonne (`Chunk`) reste la piece que le monde range par (cx, cz) : celle d'un pays tient ses 24 cubes de y = 0
//! a 384, generes ensemble ; celle d'un monde cubique (la planete) ne tient que ses cubes charges, de n'importe quelle
//! hauteur (`bas`, `presents`). La cle d'un cube est donc (monde, cx, cy, cz) ; la face de la planete est dans cx,
//! comme pour la mini-planete (`planete::mini`). Un cube sort de sa colonne et y rentre sans copie : c'est une de ses
//! tranches (voir `tranches`).
//!
//! Le cube voyage seul (reseau, sauvegarde) : `Cube`, uniforme en quelques octets, sinon ses tranches, ses parures et
//! ses ecrits.
use crate::blocks::{AIR, B};
use crate::chunk::{Chunk, H};
use crate::tranches::{Sections, SECTION};
use std::collections::BTreeMap;

/// L'indice d'une case dans son cube : le meme ordre que dans la colonne (`chunk::idx`).
#[inline]
pub fn ci(x: usize, y: usize, z: usize) -> usize {
    (y * 16 + z) * 16 + x
}

/// Le cube d'une hauteur y (en blocs).
#[inline]
pub fn cy_of(y: i32) -> i32 {
    y.div_euclid(16)
}

/// Un cube hors de sa colonne.
#[derive(Clone, Debug, PartialEq)]
pub enum Cube {
    /// Toutes les cases pareilles, sans parure ni ecrit : l'air, la roche profonde, l'eau du large.
    Uniforme { b: B, m: u8 },
    /// Le reste : ses deux tranches, ses parures et ses ecrits par indice de case (`ci`).
    Plein(Box<Contenu>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Contenu {
    pub b: Sections<B>,
    pub m: Sections<u8>,
    pub art: BTreeMap<u16, u64>,
    pub text: BTreeMap<u16, String>,
}

impl Cube {
    pub const AIR: Cube = Cube::Uniforme { b: AIR, m: 0 };

    pub fn get(&self, x: usize, y: usize, z: usize) -> (B, u8) {
        match self {
            Cube::Uniforme { b, m } => (*b, *m),
            Cube::Plein(c) => {
                let i = ci(x, y, z);
                (c.b[i], c.m[i])
            }
        }
    }

    /// Le bloc et la metadonnee de tout le cube, s'il est uniforme.
    pub fn uniforme(&self) -> Option<(B, u8)> {
        match self {
            Cube::Uniforme { b, m } => Some((*b, *m)),
            Cube::Plein(_) => None,
        }
    }

    /// Replie un cube plein devenu uniforme.
    fn replie(c: Contenu) -> Cube {
        match (c.b.uniform(0), c.m.uniform(0)) {
            (Some(b), Some(m)) if c.art.is_empty() && c.text.is_empty() => Cube::Uniforme { b, m },
            _ => Cube::Plein(Box::new(c)),
        }
    }

    /// Les octets du cube : 0, puis bloc (u32) et metadonnee pour un cube uniforme (6 octets) ; 1, puis les plages
    /// des blocs (u32, longueur u16) et des metadonnees (u8, longueur u16), les parures et les ecrits.
    pub fn encode(&self) -> Vec<u8> {
        match self {
            Cube::Uniforme { b, m } => {
                let mut out = vec![0u8];
                out.extend_from_slice(&b.to_le_bytes());
                out.push(*m);
                out
            }
            Cube::Plein(c) => {
                let mut out = vec![1u8];
                plages(&c.b, &mut out, |v, o| o.extend_from_slice(&v.to_le_bytes()));
                plages(&c.m, &mut out, |v, o| o.push(v));
                out.extend_from_slice(&(c.art.len() as u16).to_le_bytes());
                for (i, a) in &c.art {
                    out.extend_from_slice(&i.to_le_bytes());
                    out.extend_from_slice(&a.to_le_bytes());
                }
                out.extend_from_slice(&(c.text.len() as u16).to_le_bytes());
                for (i, t) in &c.text {
                    let t = &t.as_bytes()[..t.len().min(u16::MAX as usize)];
                    out.extend_from_slice(&i.to_le_bytes());
                    out.extend_from_slice(&(t.len() as u16).to_le_bytes());
                    out.extend_from_slice(t);
                }
                out
            }
        }
    }

    pub fn decode(data: &[u8]) -> Option<Cube> {
        let lire = |pos: usize, n: usize| data.get(pos..pos + n);
        match *data.first()? {
            0 if data.len() == 6 => Some(Cube::Uniforme { b: B::from_le_bytes(lire(1, 4)?.try_into().ok()?), m: data[5] }),
            1 => {
                let mut pos = 1;
                let mut b = vec![AIR; SECTION];
                let mut k = 0;
                while k < SECTION {
                    let v = B::from_le_bytes(lire(pos, 4)?.try_into().ok()?);
                    let n = u16::from_le_bytes(lire(pos + 4, 2)?.try_into().ok()?) as usize;
                    pos += 6;
                    if n == 0 {
                        return None;
                    }
                    b.get_mut(k..k + n)?.fill(v);
                    k += n;
                }
                let mut m = vec![0u8; SECTION];
                k = 0;
                while k < SECTION {
                    let v = *data.get(pos)?;
                    let n = u16::from_le_bytes(lire(pos + 1, 2)?.try_into().ok()?) as usize;
                    pos += 3;
                    if n == 0 {
                        return None;
                    }
                    m.get_mut(k..k + n)?.fill(v);
                    k += n;
                }
                let mut art = BTreeMap::new();
                let n = u16::from_le_bytes(lire(pos, 2)?.try_into().ok()?);
                pos += 2;
                for _ in 0..n {
                    let i = u16::from_le_bytes(lire(pos, 2)?.try_into().ok()?);
                    let a = u64::from_le_bytes(lire(pos + 2, 8)?.try_into().ok()?);
                    pos += 10;
                    if (i as usize) < SECTION && a != 0 {
                        art.insert(i, a);
                    }
                }
                let mut text = BTreeMap::new();
                let n = u16::from_le_bytes(lire(pos, 2)?.try_into().ok()?);
                pos += 2;
                for _ in 0..n {
                    let i = u16::from_le_bytes(lire(pos, 2)?.try_into().ok()?);
                    let len = u16::from_le_bytes(lire(pos + 2, 2)?.try_into().ok()?) as usize;
                    let t = std::str::from_utf8(lire(pos + 4, len)?).ok()?;
                    pos += 4 + len;
                    if (i as usize) < SECTION && !t.is_empty() {
                        text.insert(i, t.to_string());
                    }
                }
                (pos == data.len()).then(|| Cube::replie(Contenu { b: Sections::from_vec(b), m: Sections::from_vec(m), art, text }))
            }
            _ => None,
        }
    }
}

/// Les plages de valeurs egales d'une tranche (valeur, longueur u16 ; une tranche tient en 4 096 cases).
fn plages<T: Copy + PartialEq>(s: &Sections<T>, out: &mut Vec<u8>, put: impl Fn(T, &mut Vec<u8>)) {
    let mut run: Option<(T, usize)> = None;
    s.runs(|v, len| match &mut run {
        Some((w, n)) if *w == v => *n += len,
        _ => {
            if let Some((w, n)) = run.take() {
                put(w, out);
                out.extend_from_slice(&(n as u16).to_le_bytes());
            }
            run = Some((v, len));
        }
    });
    if let Some((w, n)) = run {
        put(w, out);
        out.extend_from_slice(&(n as u16).to_le_bytes());
    }
}

impl Chunk {
    /// Une colonne sans aucun cube : celle d'un monde cubique, avant qu'on y pose les siens.
    pub fn vide() -> Chunk {
        Chunk { b: Sections::filled(0, AIR), m: Sections::filled(0, 0), art: BTreeMap::new(), text: BTreeMap::new(), bas: 0, presents: Vec::new(), toit: None }
    }

    /// La plus basse couche de la colonne (en blocs).
    pub fn y0(&self) -> i32 {
        self.bas * 16
    }

    /// La couche juste au-dessus de la plus haute.
    pub fn y1(&self) -> i32 {
        (self.bas + self.presents.len() as i32) * 16
    }

    /// Le cube `cy` est-il charge ?
    pub fn a_le_cube(&self, cy: i32) -> bool {
        usize::try_from(cy - self.bas).ok().and_then(|s| self.presents.get(s)).copied().unwrap_or(false)
    }

    /// Les cubes charges, de bas en haut.
    pub fn cubes(&self) -> impl Iterator<Item = i32> + '_ {
        self.presents.iter().enumerate().filter(|(_, p)| **p).map(|(s, _)| self.bas + s as i32)
    }

    /// L'indice de la case (x, y, z) de la colonne, y en blocs du monde, si son cube est charge.
    #[inline]
    pub fn i(&self, x: usize, y: i32, z: usize) -> Option<usize> {
        let s = usize::try_from(y.div_euclid(16) - self.bas).ok()?;
        if !*self.presents.get(s)? {
            return None;
        }
        Some((s * 16 + y.rem_euclid(16) as usize) * 256 + z * 16 + x)
    }

    /// (bloc, metadonnee) de la case (x, y, z), y en blocs du monde, si son cube est charge.
    #[inline]
    pub fn at(&self, x: usize, y: i32, z: usize) -> Option<(B, u8)> {
        self.i(x, y, z).map(|i| (self.b[i], self.m[i]))
    }

    /// Le cube `cy`, sorti sans copie, s'il est charge.
    pub fn cube(&self, cy: i32) -> Option<Cube> {
        if !self.a_le_cube(cy) {
            return None;
        }
        let s = (cy - self.bas) as usize;
        let lo = (s * SECTION) as u32..((s + 1) * SECTION) as u32;
        let c = Contenu {
            b: self.b.tranche(s),
            m: self.m.tranche(s),
            art: self.art.range(lo.clone()).map(|(i, a)| ((*i - lo.start) as u16, *a)).collect(),
            text: self.text.range(lo.clone()).map(|(i, t)| ((*i - lo.start) as u16, t.clone())).collect(),
        };
        Some(Cube::replie(c))
    }

    /// Pose le cube `cy` dans la colonne (la remplace s'il y etait), en l'agrandissant vers le bas ou le haut au besoin.
    pub fn poser_cube(&mut self, cy: i32, c: &Cube) {
        if self.presents.is_empty() {
            self.bas = cy;
        }
        if cy < self.bas {
            let n = (self.bas - cy) as usize;
            self.b.ajouter_devant(n, AIR);
            self.m.ajouter_devant(n, 0);
            self.presents.splice(0..0, std::iter::repeat_n(false, n));
            let d = (n * SECTION) as u32;
            self.art = std::mem::take(&mut self.art).into_iter().map(|(i, a)| (i + d, a)).collect();
            self.text = std::mem::take(&mut self.text).into_iter().map(|(i, t)| (i + d, t)).collect();
            self.bas = cy;
        }
        let s = (cy - self.bas) as usize;
        if s >= self.presents.len() {
            let n = s + 1 - self.presents.len();
            self.b.ajouter_derriere(n, AIR);
            self.m.ajouter_derriere(n, 0);
            self.presents.extend(std::iter::repeat_n(false, n));
        }
        let lo = (s * SECTION) as u32;
        let hi = lo + SECTION as u32;
        self.art.retain(|i, _| !(lo..hi).contains(i));
        self.text.retain(|i, _| !(lo..hi).contains(i));
        match c {
            Cube::Uniforme { b, m } => {
                self.b.fill(s * SECTION..(s + 1) * SECTION, *b);
                self.m.fill(s * SECTION..(s + 1) * SECTION, *m);
            }
            Cube::Plein(c) => {
                self.b.poser_tranche(s, &c.b);
                self.m.poser_tranche(s, &c.m);
                self.art.extend(c.art.iter().map(|(i, a)| (lo + *i as u32, *a)));
                self.text.extend(c.text.iter().map(|(i, t)| (lo + *i as u32, t.clone())));
            }
        }
        self.presents[s] = true;
    }

    /// Retire le cube `cy` de la colonne et le rend ; la colonne se resserre sur ses cubes restants.
    pub fn retirer_cube(&mut self, cy: i32) -> Option<Cube> {
        let c = self.cube(cy)?;
        let s = (cy - self.bas) as usize;
        let lo = (s * SECTION) as u32;
        let hi = lo + SECTION as u32;
        self.art.retain(|i, _| !(lo..hi).contains(i));
        self.text.retain(|i, _| !(lo..hi).contains(i));
        self.b.fill(s * SECTION..(s + 1) * SECTION, AIR);
        self.m.fill(s * SECTION..(s + 1) * SECTION, 0);
        self.presents[s] = false;
        // Les rangs vides du haut, puis du bas, s'en vont.
        let haut = self.presents.iter().rev().take_while(|p| !**p).count();
        if haut > 0 {
            self.b.retirer_derriere(haut);
            self.m.retirer_derriere(haut);
            self.presents.truncate(self.presents.len() - haut);
        }
        let bas = self.presents.iter().take_while(|p| !**p).count();
        if bas > 0 {
            self.b.retirer_devant(bas);
            self.m.retirer_devant(bas);
            self.presents.drain(..bas);
            let d = (bas * SECTION) as u32;
            self.art = std::mem::take(&mut self.art).into_iter().map(|(i, a)| (i - d, a)).collect();
            self.text = std::mem::take(&mut self.text).into_iter().map(|(i, t)| (i - d, t)).collect();
            self.bas += bas as i32;
        }
        if self.presents.is_empty() {
            self.bas = 0;
        }
        Some(c)
    }
}

/// Un cube emballe pour le voyage : ses octets (`encode`), comprimes s'ils sont plus longs qu'un cube uniforme.
pub fn emballer(c: &Cube) -> Vec<u8> {
    let brut = c.encode();
    if brut.len() <= 64 {
        return brut;
    }
    let mut out = vec![2u8];
    out.extend(miniz_oxide::deflate::compress_to_vec(&brut, 1));
    out
}

/// Et le deballe.
pub fn deballer(data: &[u8]) -> Option<Cube> {
    match data.first()? {
        2 => Cube::decode(&miniz_oxide::inflate::decompress_to_vec_with_limit(&data[1..], 1 << 20).ok()?),
        _ => Cube::decode(data),
    }
}

thread_local! {
    /// Les dernieres colonnes generees par ce fil, pour en tirer plusieurs cubes sans les refaire.
    static COLONNES: std::cell::RefCell<Vec<((crate::terre::Terre, crate::gen::Seed, i32, i32), std::sync::Arc<Chunk>)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// La colonne generee (x, z) d'un monde, gardee un moment par le fil qui la demande.
pub fn colonne_generee(dim: crate::terre::Terre, seed: crate::gen::Seed, cx: i32, cz: i32) -> std::sync::Arc<Chunk> {
    let cle = (dim, seed, cx, cz);
    COLONNES.with(|l| {
        let mut l = l.borrow_mut();
        if let Some(k) = l.iter().position(|(c, _)| *c == cle) {
            let e = l.remove(k);
            let c = e.1.clone();
            l.push(e);
            return c;
        }
        let c = std::sync::Arc::new(crate::gen::generate(dim, seed, cx, cz));
        if l.len() >= 48 {
            l.remove(0);
        }
        l.push((cle, c.clone()));
        c
    })
}

/// Lot C3 : le cube (cx, cy, cz) tel que la generation le donne. Un monde fait de colonnes de 384 blocs (les pays,
/// la mini-planete) le coupe dans sa colonne ; au-dessus et au-dessous, l'air.
pub fn generer(dim: crate::terre::Terre, seed: crate::gen::Seed, cx: i32, cy: i32, cz: i32) -> Cube {
    if !(0..CUBES_PAYS).contains(&cy) {
        return Cube::AIR;
    }
    colonne_generee(dim, seed, cx, cz).cube(cy).unwrap_or(Cube::AIR)
}

/// Le toit genere de la colonne (x, z) : pour chaque case (indice z * 16 + x), la plus haute qui n'est pas de l'air
/// (au-dessus, le plein ciel) ; `i32::MIN` si toute la colonne est vide.
pub fn toit_genere(dim: crate::terre::Terre, seed: crate::gen::Seed, cx: i32, cz: i32) -> [i32; 256] {
    let c = colonne_generee(dim, seed, cx, cz);
    let mut t = [i32::MIN; 256];
    for (k, h) in t.iter_mut().enumerate() {
        let (x, z) = (k % 16, k / 16);
        if let Some(y) = c.top(x, z) {
            *h = y as i32;
        }
    }
    t
}

/// Lot C5 : le bas de la fenetre d'un joueur dans un monde sans bornes (`sans_bornes`) : 384 blocs (24 cubes) autour
/// de lui, a partir d'un multiple de 16. Le client y garde toute sa mecanique de colonnes de 384 blocs (maillage,
/// lumiere, physique) en coordonnees locales ; il la recentre quand le joueur s'en eloigne (comme l'origine en X et Z).
/// Les pays et la mini-planete tiennent dans la fenetre de 0 a 384.
pub fn fenetre(sans_bornes: bool, y: f64) -> i32 {
    if !sans_bornes {
        return 0;
    }
    ((y.floor() as i32) - (H as i32) / 2).div_euclid(16) * 16
}

impl Chunk {
    /// Vide le cube `cy` sans resserrer la colonne (celle du client garde ses 24 cubes de 0 a 384) : de l'air, absent.
    pub fn vider_cube(&mut self, cy: i32) -> bool {
        let Some(s) = usize::try_from(cy - self.bas).ok().filter(|s| *s < self.presents.len()) else { return false };
        let lo = (s * SECTION) as u32;
        let hi = lo + SECTION as u32;
        self.art.retain(|i, _| !(lo..hi).contains(i));
        self.text.retain(|i, _| !(lo..hi).contains(i));
        self.b.fill(s * SECTION..(s + 1) * SECTION, AIR);
        self.m.fill(s * SECTION..(s + 1) * SECTION, 0);
        std::mem::replace(&mut self.presents[s], false)
    }

    /// Une colonne de client pour un monde cubique : ses 24 cubes de 0 a 384, tous absents (de l'air).
    pub fn fenetre_vide() -> Chunk {
        let mut c = Chunk::new();
        c.presents.fill(false);
        c
    }
}

/// L'adaptateur des pays : une colonne de 384 blocs (generee comme toujours) en ses 24 cubes, de cy = 0 a 23.
pub fn decouper(c: &Chunk) -> Vec<(i32, Cube)> {
    c.cubes().filter_map(|cy| Some((cy, c.cube(cy)?))).collect()
}

/// Et l'inverse : des cubes, une colonne.
pub fn recoller(cubes: &[(i32, Cube)]) -> Chunk {
    let mut c = Chunk::vide();
    for (cy, k) in cubes {
        c.poser_cube(*cy, k);
    }
    c
}

/// La colonne de pays : 24 cubes de y = 0 a 384.
pub const CUBES_PAYS: i32 = (H / 16) as i32;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gen::{generate, Seed};
    use crate::terre::{graine, JAPON, SUISSE, USA};

    fn pays() -> Vec<Chunk> {
        let base = Seed::current(7);
        vec![generate(JAPON, base, 3, -2), generate(USA, graine(base, USA), -300, 4), generate(SUISSE, graine(base, SUISSE), 3, -4)]
    }

    /// Une colonne de chaque pays, coupee en 24 cubes puis recollee : les memes octets.
    #[test]
    fn les_pays_se_coupent_en_cubes_sans_rien_perdre() {
        for c in pays() {
            let cubes = decouper(&c);
            assert_eq!(cubes.len(), CUBES_PAYS as usize);
            assert!(cubes.iter().any(|(_, k)| k.uniforme().is_some()), "l'air du haut tient en un cube uniforme");
            let r = recoller(&cubes);
            assert_eq!((r.bas, r.presents.len()), (0, 24));
            assert_eq!(r.encode(), c.encode());
            // Et chaque cube passe par ses octets sans rien perdre.
            for (cy, k) in &cubes {
                assert_eq!(&Cube::decode(&k.encode()).expect("se relit"), k, "cube {cy}");
            }
        }
    }

    /// Un cube emballe se deballe tel quel ; un cube genere sort de la colonne generee.
    #[test]
    fn un_cube_voyage_et_se_genere() {
        let base = Seed::current(7);
        let col = generate(JAPON, base, 3, -2);
        for cy in [-3, 0, 5, 7, 23, 24, 400] {
            let k = generer(JAPON, base, 3, cy, -2);
            assert_eq!(k, col.cube(cy).unwrap_or(Cube::AIR), "cube {cy}");
            let e = emballer(&k);
            assert_eq!(deballer(&e), Some(k.clone()));
            assert!(e.len() < 4096, "{} octets", e.len());
        }
        let t = toit_genere(JAPON, base, 3, -2);
        assert_eq!(t[9 * 16 + 4], col.top(4, 9).unwrap() as i32);
    }

    /// Un cube uniforme tient en 16 octets en memoire, et en 6 sur le disque.
    #[test]
    fn un_cube_uniforme_est_tout_petit() {
        assert!(std::mem::size_of::<Cube>() <= 16, "{} octets", std::mem::size_of::<Cube>());
        assert_eq!(Cube::AIR.encode().len(), 6);
        assert_eq!(Cube::Uniforme { b: crate::blocks::STONE, m: 0 }.encode().len(), 6);
    }

    /// Une colonne de monde cubique va ou elle veut : tres bas, tres haut, avec des trous, et les parures et les ecrits
    /// suivent leurs cases quand elle s'agrandit par le bas ou se resserre.
    #[test]
    fn une_colonne_sans_plafond_ni_plancher() {
        let pierre = Cube::Uniforme { b: crate::blocks::STONE, m: 0 };
        let mut c = Chunk::vide();
        c.poser_cube(400_000, &pierre);
        assert_eq!((c.y0(), c.y1()), (6_400_000, 6_400_016));
        assert_eq!(c.at(3, 6_400_005, 4), Some((crate::blocks::STONE, 0)));
        assert_eq!(c.at(3, 6_399_999, 4), None);
        // Un cube plein, avec une parure et un ecrit, au-dessus d'un trou.
        let mut k = recoller(&[(0, pierre.clone())]);
        k.set(1, 2, 3, crate::blocks::DIRT);
        k.art.insert(crate::chunk::idx(1, 2, 3) as u32, 99);
        k.text.insert(crate::chunk::idx(5, 6, 7) as u32, "kanban".into());
        let plein = k.cube(0).unwrap();
        assert!(plein.uniforme().is_none());
        c.poser_cube(400_003, &plein);
        assert_eq!(c.cubes().collect::<Vec<_>>(), vec![400_000, 400_003]);
        assert_eq!(c.at(1, 6_400_048 + 2, 3), Some((crate::blocks::DIRT, 0)));
        // Par le bas : tout avance, les parures avec.
        c.poser_cube(-5, &Cube::AIR);
        assert_eq!(c.bas, -5);
        let i = c.i(1, 6_400_050, 3).unwrap();
        assert_eq!(c.art.get(&(i as u32)), Some(&99));
        assert_eq!(c.cube(400_003), Some(plein.clone()));
        // Puis on retire : la colonne se resserre.
        assert!(c.retirer_cube(-5).is_some());
        assert!(c.retirer_cube(400_000).is_some());
        assert_eq!((c.bas, c.presents.len()), (400_003, 1));
        assert_eq!(c.cube(400_003), Some(plein));
        assert!(c.retirer_cube(400_003).is_some());
        assert!(c.presents.is_empty() && c.art.is_empty() && c.text.is_empty());
        assert_eq!(c.at(0, -70, 0), None);
    }
}

//! Les tranches d'une colonne de chunk : ses cases rangees par tranches de 16 couches (16 x 16 x 16 = 4096
//! cases, contigues dans l'ordre `idx` du chunk). Une tranche uniforme (l'air au-dessus du sol, la pierre
//! profonde, les metadonnees presque toujours nulles) ne garde qu'une valeur : un chunk charge prend 4 a 10 fois
//! moins de memoire, et le maillage saute d'un coup les tranches vides.
//!
//! Les indices restent ceux d'un tableau plat (`c.b[i]`) : lire ne change rien ; ecrire dans une tranche
//! uniforme la deplie (`compact` la replie quand elle redevient uniforme).
//!
//! n° 79 de l'audit Horizon : une tranche de peu de sortes de valeurs se garde en palette (comme Minecraft et
//! Horizon) : la liste de ses valeurs, et pour chaque case le rang de la sienne sur 1, 2, 4 ou 8 bits, quand c'est
//! plus petit que la tranche pleine. `compact` les fait ; ecrire dans l'une la deplie.
use std::ops::{Index, IndexMut, Range};
use std::sync::Arc;

/// Cases d'une tranche.
pub const SECTION: usize = 4096;

#[derive(Clone, Debug)]
enum Part<T> {
    /// Toute la tranche a la meme valeur (repetee seize fois, pour qu'une rangee se lise comme une tranche pleine).
    Uniform([T; 16]),
    /// n° 80 : les tranches sont partagees entre les copies d'un chunk (le jeu et les fils de maillage) ; ecrire
    /// dans l'une ne recopie qu'elle (voir `unfold`).
    Full(Arc<[T]>),
    /// n° 79 : les valeurs de la tranche (`pal`), et le rang de celle de chaque case sur `bits` bits.
    Packed { pal: Arc<[T]>, bits: u8, data: Arc<[u64]> },
}

/// La valeur de la case `o` d'une tranche.
#[inline]
fn get_in<T>(p: &Part<T>, o: usize) -> &T {
    match p {
        Part::Uniform(a) => &a[0],
        Part::Full(b) => &b[o],
        Part::Packed { pal, bits, data } => &pal[rank(data, *bits, o)],
    }
}

#[inline]
fn rank(data: &[u64], bits: u8, o: usize) -> usize {
    let bit = o * bits as usize;
    ((data[bit / 64] >> (bit % 64)) & ((1u64 << bits) - 1)) as usize
}

/// La tranche pleine `b` en palette, si c'est plus petit.
fn pack<T: Copy + PartialEq>(b: &[T]) -> Option<Part<T>> {
    let mut pal: Vec<T> = Vec::new();
    let mut ranks = vec![0u8; SECTION];
    let mut last = 0usize;
    for (o, v) in b.iter().enumerate() {
        if pal.get(last) != Some(v) {
            last = match pal.iter().position(|x| x == v) {
                Some(k) => k,
                None if pal.len() < 256 => {
                    pal.push(*v);
                    pal.len() - 1
                }
                None => return None,
            };
        }
        ranks[o] = last as u8;
    }
    let bits: u8 = match pal.len() {
        0..=2 => 1,
        3..=4 => 2,
        5..=16 => 4,
        _ => 8,
    };
    let size = std::mem::size_of::<T>();
    if SECTION * bits as usize / 8 + pal.len() * size >= SECTION * size {
        return None;
    }
    let mut data = vec![0u64; SECTION * bits as usize / 64];
    for (o, &k) in ranks.iter().enumerate() {
        let bit = o * bits as usize;
        data[bit / 64] |= (k as u64) << (bit % 64);
    }
    Some(Part::Packed { pal: pal.into(), bits, data: data.into() })
}

/// Un tableau de cases range par tranches (voir le module).
#[derive(Clone, Debug)]
pub struct Sections<T> {
    parts: Vec<Part<T>>,
}

impl<T: Copy + PartialEq> Sections<T> {
    /// Une valeur de la palette repond-elle a `f` ? Une palette peut garder une valeur qui n'est plus dans aucune case :
    /// « non » est sur, « oui » reste a verifier case par case.
    pub fn palette(&self, mut f: impl FnMut(T) -> bool) -> bool {
        self.parts.iter().any(|p| match p {
            Part::Uniform(v) => f(v[0]),
            Part::Packed { pal, .. } => pal.iter().any(|v| f(*v)),
            Part::Full(v) => v.iter().any(|v| f(*v)),
        })
    }

    /// `len` cases (un multiple de `SECTION`), toutes a `v`.
    /// n° 84 : les deux partagent-ils la memoire de chacune de leurs tranches (une copie que personne n'a encore
    /// ecrite) ?
    pub fn shares_memory(&self, other: &Self) -> bool {
        self.parts.len() == other.parts.len()
            && self.parts.iter().zip(&other.parts).all(|(a, b)| match (a, b) {
                (Part::Uniform(x), Part::Uniform(y)) => x == y,
                (Part::Full(x), Part::Full(y)) => Arc::ptr_eq(x, y),
                (Part::Packed { data: x, .. }, Part::Packed { data: y, .. }) => Arc::ptr_eq(x, y),
                _ => false,
            })
    }

    /// n° 109 : la memoire qu'il occupe (ses tranches pleines, et la liste des tranches).
    pub fn heap_bytes(&self) -> usize {
        let size = std::mem::size_of::<T>();
        let held: usize = self
            .parts
            .iter()
            .map(|p| match p {
                Part::Uniform(_) => 0,
                Part::Full(b) => b.len() * size,
                Part::Packed { pal, data, .. } => pal.len() * size + data.len() * 8,
            })
            .sum();
        held + self.parts.capacity() * std::mem::size_of::<Part<T>>()
    }

    pub fn filled(len: usize, v: T) -> Self {
        assert!(len % SECTION == 0, "{len} cases : pas un nombre entier de tranches");
        Sections { parts: vec![Part::Uniform([v; 16]); len / SECTION] }
    }

    /// Depuis un tableau plat (un multiple de `SECTION` cases), replie.
    pub fn from_vec(v: Vec<T>) -> Self {
        assert!(v.len() % SECTION == 0, "{} cases : pas un nombre entier de tranches", v.len());
        let mut s = Sections { parts: v.chunks_exact(SECTION).map(|c| Part::Full(c.into())).collect() };
        s.compact();
        s
    }

    pub fn len(&self) -> usize {
        self.parts.len() * SECTION
    }

    pub fn is_empty(&self) -> bool {
        self.parts.is_empty()
    }

    /// Nombre de tranches.
    pub fn sections(&self) -> usize {
        self.parts.len()
    }

    /// Lot C2 du plan de la Terre : la tranche `s` seule, telle qu'elle est rangee (partagee, sans copie) : un cube
    /// sorti de sa colonne.
    pub fn tranche(&self, s: usize) -> Sections<T> {
        Sections { parts: vec![self.parts[s].clone()] }
    }

    /// Remplace la tranche `s` par l'unique tranche de `t` (partagee, sans copie).
    pub fn poser_tranche(&mut self, s: usize, t: &Sections<T>) {
        assert_eq!(t.parts.len(), 1, "une seule tranche");
        self.parts[s] = t.parts[0].clone();
    }

    /// `n` tranches uniformes a `v`, ajoutees devant (sous la colonne) : les indices des cases existantes avancent
    /// de `n * SECTION`.
    pub fn ajouter_devant(&mut self, n: usize, v: T) {
        self.parts.splice(0..0, std::iter::repeat_n(Part::Uniform([v; 16]), n));
    }

    /// `n` tranches uniformes a `v`, ajoutees derriere (au-dessus de la colonne).
    pub fn ajouter_derriere(&mut self, n: usize, v: T) {
        self.parts.extend(std::iter::repeat_n(Part::Uniform([v; 16]), n));
    }

    /// Retire les `n` premieres tranches (le bas de la colonne).
    pub fn retirer_devant(&mut self, n: usize) {
        self.parts.drain(..n);
    }

    /// Retire les `n` dernieres tranches (le haut de la colonne).
    pub fn retirer_derriere(&mut self, n: usize) {
        self.parts.truncate(self.parts.len() - n);
    }

    /// Les plages de valeurs egales, dans l'ordre des cases : `f(valeur, longueur)`. Une tranche uniforme est une
    /// seule plage (deux plages voisines peuvent avoir la meme valeur : a l'appelant de les joindre).
    pub fn runs(&self, mut f: impl FnMut(T, usize)) {
        for p in &self.parts {
            match p {
                Part::Uniform(a) => f(a[0], SECTION),
                _ => {
                    let mut i = 0;
                    while i < SECTION {
                        let v = *get_in(p, i);
                        let mut j = i + 1;
                        while j < SECTION && *get_in(p, j) == v {
                            j += 1;
                        }
                        f(v, j - i);
                        i = j;
                    }
                }
            }
        }
    }

    /// La valeur de la tranche `s` si elle est uniforme (repliee).
    pub fn uniform(&self, s: usize) -> Option<T> {
        match &self.parts[s] {
            Part::Uniform(a) => Some(a[0]),
            _ => None,
        }
    }

    /// Replie les tranches redevenues uniformes, et met en palette celles qui y tiennent (n° 79). Renvoie le
    /// nombre de tranches repliees en une seule valeur.
    pub fn compact(&mut self) -> usize {
        let mut n = 0;
        for p in &mut self.parts {
            if let Part::Full(b) = p {
                let v = b[0];
                if b.iter().all(|x| *x == v) {
                    *p = Part::Uniform([v; 16]);
                    n += 1;
                } else if let Some(packed) = pack(b) {
                    *p = packed;
                }
            }
        }
        n
    }

    /// Recopie les cases a partir de `start` dans `out`, sans sortir de leur tranche (une rangee de 16...).
    #[inline]
    pub fn copy_to(&self, start: usize, out: &mut [T]) {
        let (s, o) = (start / SECTION, start % SECTION);
        assert!(o + out.len() <= SECTION, "{start} + {} : hors d'une tranche", out.len());
        match &self.parts[s] {
            Part::Uniform(a) => out.fill(a[0]),
            Part::Full(b) => out.copy_from_slice(&b[o..o + out.len()]),
            Part::Packed { pal, bits, data } => {
                for (k, x) in out.iter_mut().enumerate() {
                    *x = pal[rank(data, *bits, o + k)];
                }
            }
        }
    }

    /// Les cases, dans l'ordre.
    pub fn iter(&self) -> Iter<'_, T> {
        Iter { parts: self.parts.iter(), cur: Cur::Same(None, 0), left: self.len() }
    }

    /// Les cases, modifiables (toutes les tranches sont depliees).
    pub fn iter_mut(&mut self) -> impl Iterator<Item = &mut T> {
        self.parts.iter_mut().flat_map(|p| unfold(p).iter_mut())
    }

    /// Le tableau plat.
    pub fn to_vec(&self) -> Vec<T> {
        let mut out = Vec::with_capacity(self.len());
        for p in &self.parts {
            match p {
                Part::Uniform(a) => out.extend(std::iter::repeat_n(a[0], SECTION)),
                Part::Full(b) => out.extend_from_slice(b),
                Part::Packed { .. } => out.extend((0..SECTION).map(|o| *get_in(p, o))),
            }
        }
        out
    }

    /// Met `v` dans les cases `r` (sans deplier une tranche entiere deja a `v`, et en repliant celles
    /// qu'elle couvre en entier).
    pub fn fill(&mut self, r: Range<usize>, v: T) {
        let mut i = r.start;
        while i < r.end {
            let (s, o) = (i / SECTION, i % SECTION);
            let n = (SECTION - o).min(r.end - i);
            let p = &mut self.parts[s];
            if n == SECTION {
                *p = Part::Uniform([v; 16]);
            } else if !matches!(p, Part::Uniform(a) if a[0] == v) {
                unfold(p)[o..o + n].fill(v);
            }
            i += n;
        }
    }

    /// La tranche `s` peut-elle tenir une valeur pour laquelle `f` est vrai ? Sans rien parcourir : sa palette
    /// suffit (elle peut garder une valeur qui n'y est plus), et une tranche depliee (`Full`, qui vient de changer)
    /// est supposee le pouvoir. Vrai parfois a tort, jamais faux a tort.
    pub fn may_hold(&self, s: usize, mut f: impl FnMut(T) -> bool) -> bool {
        match &self.parts[s] {
            Part::Uniform(a) => f(a[0]),
            Part::Full(_) => true,
            Part::Packed { pal, .. } => pal.iter().any(|x| f(*x)),
        }
    }

    /// Une case de `r` a-t-elle une valeur pour laquelle `f` est vrai ? (Une tranche uniforme ne se lit qu'une
    /// fois.)
    pub fn any_in(&self, r: Range<usize>, mut f: impl FnMut(T) -> bool) -> bool {
        let mut i = r.start;
        while i < r.end {
            let (s, o) = (i / SECTION, i % SECTION);
            let n = (SECTION - o).min(r.end - i);
            let hit = match &self.parts[s] {
                Part::Uniform(a) => f(a[0]),
                Part::Full(b) => b[o..o + n].iter().any(|x| f(*x)),
                // Aucune valeur de la palette ne convient : rien a lire.
                p @ Part::Packed { pal, .. } => pal.iter().any(|x| f(*x)) && (o..o + n).any(|k| f(*get_in(p, k))),
            };
            if hit {
                return true;
            }
            i += n;
        }
        false
    }
}

/// Deplie une tranche et renvoie ses cases.
fn unfold<T: Copy>(p: &mut Part<T>) -> &mut [T] {
    match p {
        Part::Uniform(a) => *p = Part::Full(vec![a[0]; SECTION].into()),
        Part::Packed { .. } => *p = Part::Full((0..SECTION).map(|o| *get_in(p, o)).collect()),
        // Partagee avec une autre copie du chunk : on prend la sienne (n° 80).
        Part::Full(b) if Arc::strong_count(b) + Arc::weak_count(b) > 1 => *p = Part::Full(b.to_vec().into()),
        Part::Full(_) => {}
    }
    match p {
        Part::Full(b) => Arc::get_mut(b).expect("a soi"),
        _ => unreachable!(),
    }
}

impl<T: Copy + PartialEq> PartialEq for Sections<T> {
    fn eq(&self, other: &Self) -> bool {
        self.parts.len() == other.parts.len()
            && self.parts.iter().zip(&other.parts).all(|(a, b)| match (a, b) {
                (Part::Uniform(x), Part::Uniform(y)) => x[0] == y[0],
                (Part::Full(x), Part::Full(y)) => x == y,
                _ => (0..SECTION).all(|o| get_in(a, o) == get_in(b, o)),
            })
    }
}

impl<T: Copy + Eq> Eq for Sections<T> {}

impl<T: Copy> Index<usize> for Sections<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: usize) -> &T {
        get_in(&self.parts[i / SECTION], i % SECTION)
    }
}

impl<T: Copy> IndexMut<usize> for Sections<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut unfold(&mut self.parts[i / SECTION])[i % SECTION]
    }
}

enum Cur<'a, T> {
    Slice(std::slice::Iter<'a, T>),
    Same(Option<&'a T>, usize),
    Packed(&'a Part<T>, usize),
}

/// Les cases d'un `Sections`, dans l'ordre.
pub struct Iter<'a, T> {
    parts: std::slice::Iter<'a, Part<T>>,
    cur: Cur<'a, T>,
    left: usize,
}

impl<'a, T> Iterator for Iter<'a, T> {
    type Item = &'a T;
    #[inline]
    fn next(&mut self) -> Option<&'a T> {
        loop {
            match &mut self.cur {
                Cur::Slice(it) => {
                    if let Some(x) = it.next() {
                        self.left -= 1;
                        return Some(x);
                    }
                }
                Cur::Same(v, n) => {
                    if *n > 0 {
                        *n -= 1;
                        self.left -= 1;
                        return *v;
                    }
                }
                Cur::Packed(p, o) => {
                    if *o < SECTION {
                        let x = get_in(*p, *o);
                        *o += 1;
                        self.left -= 1;
                        return Some(x);
                    }
                }
            }
            self.cur = match self.parts.next()? {
                Part::Uniform(a) => Cur::Same(Some(&a[0]), SECTION),
                Part::Full(b) => Cur::Slice(b.iter()),
                p @ Part::Packed { .. } => Cur::Packed(p, 0),
            };
        }
    }

    fn size_hint(&self) -> (usize, Option<usize>) {
        (self.left, Some(self.left))
    }
}

impl<T> ExactSizeIterator for Iter<'_, T> {}

impl<T: Copy + PartialEq> IntoIterator for Sections<T> {
    type Item = T;
    type IntoIter = std::vec::IntoIter<T>;
    fn into_iter(self) -> Self::IntoIter {
        self.to_vec().into_iter()
    }
}

impl<'a, T: Copy + PartialEq> IntoIterator for &'a Sections<T> {
    type Item = &'a T;
    type IntoIter = Iter<'a, T>;
    fn into_iter(self) -> Iter<'a, T> {
        self.iter()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Lire, ecrire, deplier, replier : les memes valeurs qu'un tableau plat.
    #[test]
    fn comme_un_tableau_plat() {
        let mut s = Sections::filled(3 * SECTION, 0u16);
        let mut v = vec![0u16; 3 * SECTION];
        for (k, i) in [0usize, 5, 4095, 4096, 9000, 12287].into_iter().enumerate() {
            s[i] = k as u16 + 1;
            v[i] = k as u16 + 1;
        }
        s.fill(100..200, 7);
        v[100..200].fill(7);
        s.fill(8192..12288, 3);
        v[8192..12288].fill(3);
        assert_eq!(s.to_vec(), v);
        assert!(s.iter().copied().eq(v.iter().copied()));
        assert_eq!(s.iter().len(), v.len());
        let mut row = [0u16; 16];
        s.copy_to(16, &mut row);
        assert_eq!(&row[..], &v[16..32]);
        assert_eq!(s.uniform(2), Some(3));
        // Une tranche remise a une seule valeur se replie.
        s[4096] = 0;
        s[9000] = 0;
        assert_eq!(s.compact(), 1);
        assert_eq!(s.uniform(1), Some(0));
        v[4096] = 0;
        v[9000] = 0;
        assert_eq!(s, Sections::from_vec(v.clone()));
        assert!(s.any_in(0..4096, |x| x == 7));
        assert!(!s.any_in(4096..8192, |x| x != 0));
        // Une rangee lue dans une tranche uniforme.
        s.copy_to(8192, &mut row);
        assert_eq!(row, [3u16; 16]);
    }

    /// n° 80 : une copie partage les tranches ; ecrire dans l'une ne recopie qu'elle, et ne touche pas l'autre.
    #[test]
    fn copie_sur_ecriture() {
        let v: Vec<u16> = (0..3 * SECTION).map(|i| (i % 1000) as u16).collect();
        let a = Sections::from_vec(v.clone());
        let mut b = a.clone();
        b[SECTION + 5] = 4242;
        assert_eq!(a.to_vec(), v);
        assert_eq!(b[SECTION + 5], 4242);
        let same = |s: usize| match (&a.parts[s], &b.parts[s]) {
            (Part::Full(x), Part::Full(y)) => Arc::ptr_eq(x, y),
            _ => false,
        };
        assert!(same(0) && !same(1) && same(2));
    }

    /// n° 79 : une tranche de peu de valeurs se met en palette, se lit comme avant, se deplie a l'ecriture.
    #[test]
    fn en_palette() {
        for kinds in [2usize, 3, 5, 17, 200, 300] {
            let v: Vec<u16> = (0..2 * SECTION).map(|i| ((i * 7919 + i / 3) % kinds) as u16 * 11).collect();
            let mut s = Sections::from_vec(v.clone());
            let packed = s.heap_bytes() < 2 * SECTION * 2;
            assert_eq!(packed, kinds <= 256, "{kinds} sortes");
            assert_eq!(s.to_vec(), v);
            assert!(s.iter().copied().eq(v.iter().copied()));
            assert!((0..v.len()).all(|i| s[i] == v[i]));
            let mut runs = Vec::new();
            s.runs(|x, n| runs.extend(std::iter::repeat_n(x, n)));
            assert_eq!(runs, v);
            let mut row = [0u16; 16];
            s.copy_to(4096 + 32, &mut row);
            assert_eq!(&row[..], &v[4128..4144]);
            assert!(s.any_in(0..4096, |x| x == 11) && !s.any_in(0..4096, |x| x == 1));
            assert_eq!(s, Sections::from_vec(v.clone()));
            s[5000] = 9999;
            let mut w = v.clone();
            w[5000] = 9999;
            assert_eq!(s.to_vec(), w);
        }
        // Les metadonnees d'un octet : 4 bits au plus valent la peine.
        let m: Vec<u8> = (0..SECTION).map(|i| (i % 3) as u8).collect();
        assert!(Sections::from_vec(m.clone()).heap_bytes() < SECTION);
        let m: Vec<u8> = (0..SECTION).map(|i| (i % 40) as u8).collect();
        assert!(Sections::from_vec(m).heap_bytes() >= SECTION);
    }
}

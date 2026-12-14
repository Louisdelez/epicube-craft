//! Les tranches d'une colonne de chunk : ses cases rangees par tranches de 16 couches (16 x 16 x 16 = 4096
//! cases, contigues dans l'ordre `idx` du chunk). Une tranche uniforme (l'air au-dessus du sol, la pierre
//! profonde, les metadonnees presque toujours nulles) ne garde qu'une valeur : un chunk charge prend 4 a 10 fois
//! moins de memoire, et le maillage saute d'un coup les tranches vides.
//!
//! Les indices restent ceux d'un tableau plat (`c.b[i]`) : lire ne change rien ; ecrire dans une tranche
//! uniforme la deplie (`compact` la replie quand elle redevient uniforme).
use std::ops::{Index, IndexMut, Range};

/// Cases d'une tranche.
pub const SECTION: usize = 4096;

#[derive(Clone, Debug)]
enum Part<T> {
    /// Toute la tranche a la meme valeur (repetee seize fois, pour qu'une rangee se lise comme une tranche pleine).
    Uniform([T; 16]),
    Full(Box<[T]>),
}

/// Un tableau de cases range par tranches (voir le module).
#[derive(Clone, Debug)]
pub struct Sections<T> {
    parts: Vec<Part<T>>,
}

impl<T: Copy + PartialEq> Sections<T> {
    /// `len` cases (un multiple de `SECTION`), toutes a `v`.
    /// n° 109 : la memoire qu'il occupe (ses tranches pleines, et la liste des tranches).
    pub fn heap_bytes(&self) -> usize {
        let full: usize = self.parts.iter().map(|p| if let Part::Full(b) = p { b.len() } else { 0 }).sum();
        full * std::mem::size_of::<T>() + self.parts.capacity() * std::mem::size_of::<Part<T>>()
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

    /// Les plages de valeurs egales, dans l'ordre des cases : `f(valeur, longueur)`. Une tranche uniforme est une
    /// seule plage (deux plages voisines peuvent avoir la meme valeur : a l'appelant de les joindre).
    pub fn runs(&self, mut f: impl FnMut(T, usize)) {
        for p in &self.parts {
            match p {
                Part::Uniform(a) => f(a[0], SECTION),
                Part::Full(b) => {
                    let mut i = 0;
                    while i < b.len() {
                        let v = b[i];
                        let mut j = i + 1;
                        while j < b.len() && b[j] == v {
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
            Part::Full(_) => None,
        }
    }

    /// Replie les tranches redevenues uniformes. Renvoie le nombre de tranches repliees.
    pub fn compact(&mut self) -> usize {
        let mut n = 0;
        for p in &mut self.parts {
            if let Part::Full(b) = p {
                let v = b[0];
                if b.iter().all(|x| *x == v) {
                    *p = Part::Uniform([v; 16]);
                    n += 1;
                }
            }
        }
        n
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
    if let Part::Uniform(a) = p {
        *p = Part::Full(vec![a[0]; SECTION].into_boxed_slice());
    }
    match p {
        Part::Full(b) => b,
        Part::Uniform(_) => unreachable!(),
    }
}

impl<T: Copy + PartialEq> PartialEq for Sections<T> {
    fn eq(&self, other: &Self) -> bool {
        self.parts.len() == other.parts.len()
            && self.parts.iter().zip(&other.parts).all(|(a, b)| match (a, b) {
                (Part::Uniform(x), Part::Uniform(y)) => x[0] == y[0],
                (Part::Full(x), Part::Full(y)) => x == y,
                (Part::Uniform(x), Part::Full(y)) | (Part::Full(y), Part::Uniform(x)) => y.iter().all(|v| *v == x[0]),
            })
    }
}

impl<T: Copy + Eq> Eq for Sections<T> {}

impl<T: Copy> Index<usize> for Sections<T> {
    type Output = T;
    #[inline]
    fn index(&self, i: usize) -> &T {
        match &self.parts[i / SECTION] {
            Part::Uniform(a) => &a[0],
            Part::Full(b) => &b[i % SECTION],
        }
    }
}

impl<T: Copy> IndexMut<usize> for Sections<T> {
    #[inline]
    fn index_mut(&mut self, i: usize) -> &mut T {
        &mut unfold(&mut self.parts[i / SECTION])[i % SECTION]
    }
}

/// Une suite de cases dans une seule tranche (une rangee de 16, une couche de 256...). Dans une tranche
/// uniforme, seize cases au plus.
impl<T: Copy> Index<Range<usize>> for Sections<T> {
    type Output = [T];
    fn index(&self, r: Range<usize>) -> &[T] {
        let (s, o) = (r.start / SECTION, r.start % SECTION);
        assert!(r.end <= (s + 1) * SECTION && r.start <= r.end, "{r:?} : hors d'une tranche");
        match &self.parts[s] {
            Part::Uniform(a) => &a[..r.len()],
            Part::Full(b) => &b[o..o + r.len()],
        }
    }
}

impl<T: Copy> IndexMut<Range<usize>> for Sections<T> {
    fn index_mut(&mut self, r: Range<usize>) -> &mut [T] {
        let (s, o) = (r.start / SECTION, r.start % SECTION);
        assert!(r.end <= (s + 1) * SECTION && r.start <= r.end, "{r:?} : hors d'une tranche");
        &mut unfold(&mut self.parts[s])[o..o + r.len()]
    }
}

enum Cur<'a, T> {
    Slice(std::slice::Iter<'a, T>),
    Same(Option<&'a T>, usize),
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
            }
            self.cur = match self.parts.next()? {
                Part::Uniform(a) => Cur::Same(Some(&a[0]), SECTION),
                Part::Full(b) => Cur::Slice(b.iter()),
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
        assert_eq!(&s[16..32], &v[16..32]);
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
        assert_eq!(&s[8192..8208], &[3u16; 16]);
    }
}

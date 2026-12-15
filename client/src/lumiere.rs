//! n° 82 de l'audit Horizon : la lumiere gardee d'un chunk, tranche par tranche, dans la forme la plus petite : un
//! octet pour une tranche uniforme (l'air en plein jour, la roche dans le noir), 4 Ko sinon. Un octet par case :
//! le ciel dans les 4 bits hauts, les blocs dans les 4 bas ; les cases se comptent comme `shared::chunk::idx`.
use shared::chunk::H;

/// Cases d'une tranche de 16 × 16 × 16.
pub const CELLS: usize = 4096;
const SECTIONS: usize = H / 16;

#[derive(Clone)]
enum Section {
    Same(u8),
    Full(Box<[u8; CELLS]>),
}

#[derive(Clone, Default)]
pub struct Light {
    s: Vec<Section>,
}

impl Light {
    /// Depuis la lumiere de toutes les cases (`16 × 16 × H` octets) ; vide si `flat` l'est.
    pub fn from_flat(flat: &[u8]) -> Light {
        if flat.len() < CELLS * SECTIONS {
            return Light::default();
        }
        Light { s: flat.chunks_exact(CELLS).take(SECTIONS).map(Self::pack).collect() }
    }

    fn pack(cells: &[u8]) -> Section {
        let first = cells[0];
        if cells.iter().all(|&v| v == first) {
            Section::Same(first)
        } else {
            Section::Full(Box::new(cells.try_into().expect("une tranche")))
        }
    }

    pub fn is_empty(&self) -> bool {
        self.s.is_empty()
    }

    /// La lumiere de la case `i` (`idx(x, y, z)`).
    #[inline]
    pub fn get(&self, i: usize) -> u8 {
        match &self.s[i / CELLS] {
            Section::Same(v) => *v,
            Section::Full(c) => c[i % CELLS],
        }
    }

    /// Change la case `i` ; une tranche uniforme se deplie (voir `compact`).
    pub fn set(&mut self, i: usize, v: u8) {
        let s = &mut self.s[i / CELLS];
        if let Section::Same(old) = *s {
            if old == v {
                return;
            }
            *s = Section::Full(Box::new([old; CELLS]));
        }
        if let Section::Full(c) = s {
            c[i % CELLS] = v;
        }
    }

    /// Les 16 cases d'une rangee en x, a partir de la case `i` (`idx(0, y, z)`).
    #[inline]
    pub fn row(&self, i: usize) -> [u8; 16] {
        match &self.s[i / CELLS] {
            Section::Same(v) => [*v; 16],
            Section::Full(c) => c[i % CELLS..i % CELLS + 16].try_into().expect("une rangee"),
        }
    }

    /// Les tranches redevenues uniformes se replient.
    pub fn compact(&mut self) {
        for s in &mut self.s {
            if let Section::Full(c) = s {
                if let Section::Same(v) = Self::pack(&c[..]) {
                    *s = Section::Same(v);
                }
            }
        }
    }

    /// La place qu'elle occupe, en octets.
    pub fn bytes(&self) -> usize {
        self.s.iter().map(|s| if let Section::Full(_) = s { CELLS + 16 } else { 16 }).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn la_lumiere_se_replie_par_tranche() {
        let mut flat = vec![0xF0u8; CELLS * SECTIONS];
        flat[..CELLS * 4].fill(0);
        flat[CELLS * 5 + 77] = 0x3A;
        let mut l = Light::from_flat(&flat);
        assert!((0..flat.len()).all(|i| l.get(i) == flat[i]));
        assert_eq!(l.bytes(), (SECTIONS - 1) * 16 + CELLS + 16);
        assert_eq!(l.row(CELLS * 5 + 64)[13], 0x3A);
        l.set(CELLS * 5 + 77, 0xF0);
        l.set(3, 0x01);
        assert_eq!((l.get(3), l.get(4)), (0x01, 0));
        l.set(3, 0);
        l.compact();
        assert_eq!(l.bytes(), SECTIONS * 16);
    }
}

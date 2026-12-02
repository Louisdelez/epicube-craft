//! Un chunk : colonne de 16 x 384 x 16 blocs, avec une metadonnee par bloc.
//! Comme dans Minecraft, le monde fait 384 blocs de haut : 120 sous le niveau de la mer, 264 au-dessus.
use crate::blocks::B;

pub const H: usize = 384;
/// Hauteur des chunks des premieres versions, encore lus dans les anciennes sauvegardes.
pub const LEGACY_H: usize = 128;
/// De combien la surface a ete remontee quand le monde est passe a 384 blocs.
pub const LEGACY_SHIFT: usize = 64;
pub const VOL: usize = 16 * 16 * H;
pub const SEA: i32 = 120;

#[inline]
pub fn idx(x: usize, y: usize, z: usize) -> usize {
    (y * 16 + z) * 16 + x
}

#[derive(Clone)]
pub struct Chunk {
    pub b: Vec<B>,
    pub m: Vec<u8>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}

impl Chunk {
    pub fn new() -> Self {
        Chunk { b: vec![0; VOL], m: vec![0; VOL] }
    }

    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> B {
        self.b[idx(x, y, z)]
    }

    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, b: B) {
        self.b[idx(x, y, z)] = b;
    }

    /// Bloc non vide le plus haut de la colonne, ou None.
    pub fn top(&self, x: usize, z: usize) -> Option<usize> {
        (0..H).rev().find(|&y| self.get(x, y, z) != 0)
    }

    /// Remet au format a deux moities les portes d'une ancienne sauvegarde, faites de blocs sans moitie haute :
    /// deux blocs de porte l'un sur l'autre deviennent le bas et le haut d'une meme porte, tournee le long de son
    /// mur ; une porte seule prend sa moitie haute si la case du dessus est vide. Vrai si quelque chose a change.
    pub fn mend_doors(&mut self) -> bool {
        use crate::blocks::{opaque, AIR, DOOR, DOOR_FACING, DOOR_UPPER, IRON_DOOR};
        let mut changed = false;
        for y in 0..H - 1 {
            for z in 0..16 {
                for x in 0..16 {
                    let i = idx(x, y, z);
                    let (b, m) = (self.b[i], self.m[i]);
                    // Seules la fusuma et la porte de kura existaient avant les deux moities.
                    if !matches!(b, DOOR | IRON_DOOR) || m & DOOR_UPPER != 0 {
                        continue;
                    }
                    let up = idx(x, y + 1, z);
                    let (ab, am) = (self.b[up], self.m[up]);
                    if ab == b && am & DOOR_UPPER != 0 {
                        continue;
                    }
                    if ab != b && ab != AIR {
                        continue;
                    }
                    // Des blocs pleins au nord et au sud : le mur va du nord au sud, la porte regarde vers l'est.
                    let wall = |dx: i32, dz: i32| {
                        let (nx, nz) = (x as i32 + dx, z as i32 + dz);
                        (0..16).contains(&nx) && (0..16).contains(&nz) && opaque(self.b[idx(nx as usize, y, nz as usize)])
                    };
                    let facing = if wall(0, 1) && wall(0, -1) && !(wall(1, 0) && wall(-1, 0)) { 0 } else { 2 };
                    let low = (m & 3) | facing << DOOR_FACING;
                    self.m[i] = low;
                    self.b[up] = b;
                    self.m[up] = low | DOOR_UPPER;
                    changed = true;
                }
            }
        }
        changed
    }

    /// En-tete, puis compression par plages des blocs (valeur u16, longueur u16) et des metadonnees
    /// (valeur u8, longueur u16).
    pub fn encode(&self) -> Vec<u8> {
        let mut out = Vec::with_capacity(4096);
        out.extend_from_slice(MAGIC16);
        rle16(&self.b, &mut out);
        rle(&self.m, &mut out);
        out
    }

    /// Lit un chunk de 128 blocs de haut et le replace dans un chunk actuel, remonte de `shift` blocs.
    pub fn decode_legacy(data: &[u8], shift: usize) -> Option<Chunk> {
        let n = 16 * 16 * LEGACY_H;
        let (mut b, mut m) = (vec![0u8; n], vec![0u8; n]);
        let mut pos = unrle(data, 0, &mut b)?;
        pos = unrle(data, pos, &mut m)?;
        if pos != data.len() || (shift + LEGACY_H) > H {
            return None;
        }
        let mut c = Chunk::new();
        let at = shift * 256;
        for (d, s) in c.b[at..at + n].iter_mut().zip(&b) {
            *d = *s as B;
        }
        c.m[at..at + n].copy_from_slice(&m);
        if shift > 0 {
            // L'ancien plancher de roche-mere devient de la pierre : le nouveau est tout en bas.
            for i in at..at + 256 {
                if c.b[i] == crate::blocks::BEDROCK {
                    c.b[i] = crate::blocks::STONE;
                }
            }
            for y in 1..shift {
                c.b[y * 256..(y + 1) * 256].fill(crate::blocks::SLATE);
            }
            c.b[..256].fill(crate::blocks::BEDROCK);
        }
        Some(c)
    }

    /// Lit un chunk : le format actuel (blocs sur 16 bits), ou celui d'avant, ou les blocs tenaient sur
    /// un octet.
    pub fn decode(data: &[u8]) -> Option<Chunk> {
        let mut c = Chunk::new();
        let mut pos;
        if let Some(body) = data.strip_prefix(MAGIC16) {
            pos = unrle16(body, 0, &mut c.b)?;
            pos = unrle(body, pos, &mut c.m)?;
            return (pos == body.len()).then_some(c);
        }
        let mut b = vec![0u8; VOL];
        pos = unrle(data, 0, &mut b)?;
        pos = unrle(data, pos, &mut c.m)?;
        if pos != data.len() {
            return None;
        }
        for (d, s) in c.b.iter_mut().zip(&b) {
            *d = *s as B;
        }
        Some(c)
    }
}

/// En-tete du format a blocs sur 16 bits. L'ancien format commence par la roche-mere (le bas du chunk) :
/// jamais par l'octet 0xFF.
const MAGIC16: &[u8; 4] = b"\xFFB16";

fn rle16(src: &[B], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < src.len() {
        let v = src[i];
        let mut n = 1usize;
        while i + n < src.len() && src[i + n] == v && n < 65535 {
            n += 1;
        }
        out.extend_from_slice(&v.to_le_bytes());
        out.extend_from_slice(&(n as u16).to_le_bytes());
        i += n;
    }
}

fn unrle16(data: &[u8], mut pos: usize, dst: &mut [B]) -> Option<usize> {
    let mut filled = 0;
    while filled < dst.len() {
        if pos + 4 > data.len() {
            return None;
        }
        let v = u16::from_le_bytes([data[pos], data[pos + 1]]);
        let n = u16::from_le_bytes([data[pos + 2], data[pos + 3]]) as usize;
        pos += 4;
        if n == 0 || filled + n > dst.len() {
            return None;
        }
        dst[filled..filled + n].fill(v);
        filled += n;
    }
    Some(pos)
}

fn rle(src: &[u8], out: &mut Vec<u8>) {
    let mut i = 0;
    while i < src.len() {
        let v = src[i];
        let mut n = 1usize;
        while i + n < src.len() && src[i + n] == v && n < 65535 {
            n += 1;
        }
        out.push(v);
        out.extend_from_slice(&(n as u16).to_le_bytes());
        i += n;
    }
}

fn unrle(data: &[u8], mut pos: usize, dst: &mut [u8]) -> Option<usize> {
    let mut filled = 0;
    while filled < dst.len() {
        if pos + 3 > data.len() {
            return None;
        }
        let v = data[pos];
        let n = u16::from_le_bytes([data[pos + 1], data[pos + 2]]) as usize;
        pos += 3;
        if n == 0 || filled + n > dst.len() {
            return None;
        }
        dst[filled..filled + n].fill(v);
        filled += n;
    }
    Some(pos)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let c = crate::gen::generate(0, 42, 3, -2);
        let d = Chunk::decode(&c.encode()).expect("decode");
        assert_eq!(c.b, d.b);
        assert_eq!(c.m, d.m);
    }

    #[test]
    fn old_saves_are_lifted() {
        // Un chunk de l'ancien format : de la terre au niveau 60, un coffre pose dessus.
        let n = 16 * 16 * LEGACY_H;
        let (mut b, m) = (vec![0u8; n], vec![0u8; n]);
        b[..256].fill(crate::blocks::BEDROCK as u8);
        b[60 * 256 + 5 * 16 + 3] = crate::blocks::DIRT as u8;
        b[61 * 256 + 5 * 16 + 3] = crate::blocks::CHEST as u8;
        let mut data = Vec::new();
        rle(&b, &mut data);
        rle(&m, &mut data);
        assert!(Chunk::decode(&data).is_none(), "ce n'est pas le format actuel");
        let c = Chunk::decode_legacy(&data, LEGACY_SHIFT).expect("ancien format");
        assert_eq!(c.get(3, 124, 5), crate::blocks::DIRT);
        assert_eq!(c.get(3, 125, 5), crate::blocks::CHEST);
        assert_eq!(c.get(0, 0, 0), crate::blocks::BEDROCK);
        assert_eq!(c.get(0, 30, 0), crate::blocks::SLATE, "le sous-sol ajoute est plein");
        // Les autres mondes ne sont pas remontes.
        let same = Chunk::decode_legacy(&data, 0).unwrap();
        assert_eq!(same.get(3, 60, 5), crate::blocks::DIRT);
    }

    /// Les blocs au-dela de 255 passent ; un chunk ecrit avant, a un octet par bloc, se relit tel quel.
    #[test]
    fn sixteen_bit_blocks_and_one_byte_chunks() {
        let mut c = crate::gen::generate(0, 42, 3, -2);
        c.set(4, 200, 9, 3000);
        c.set(5, 200, 9, 65535);
        let d = Chunk::decode(&c.encode()).expect("format actuel");
        assert_eq!((d.get(4, 200, 9), d.get(5, 200, 9)), (3000, 65535));
        assert_eq!(c.b, d.b);
        // Le format d'avant : la meme chose, un octet par bloc (sans les blocs venus depuis, comme les fleurs).
        let mut c = crate::gen::generate(0, 42, 3, -2);
        for i in 0..c.b.len() {
            if c.b[i] > 255 {
                (c.b[i], c.m[i]) = (0, 0);
            }
        }
        let narrow: Vec<u8> = c.b.iter().map(|&b| b as u8).collect();
        let mut old = Vec::new();
        rle(&narrow, &mut old);
        rle(&c.m, &mut old);
        let d = Chunk::decode(&old).expect("format a un octet");
        assert_eq!(c.b, d.b);
        assert_eq!(c.m, d.m);
    }

    #[test]
    fn rejects_garbage() {
        assert!(Chunk::decode(&[1, 2, 3, 4]).is_none());
    }
}

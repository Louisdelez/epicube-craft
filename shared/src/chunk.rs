//! Un chunk : colonne de 16 x 384 x 16 blocs, avec une metadonnee par bloc.
//! Comme dans Minecraft, le monde fait 384 blocs de haut : 120 sous le niveau de la mer, 264 au-dessus.
use crate::blocks::B;
use crate::mizu::WET;
use crate::tranches::Sections;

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
    /// Les blocs, par tranches de 16 couches (voir `tranches`) : un indice `idx` comme dans un tableau plat.
    pub b: Sections<B>,
    pub m: Sections<u8>,
    /// La parure des blocs qui en portent une (les motifs d'une banniere nobori, voir `nobori`), rangee par
    /// l'indice du bloc. Vide presque partout.
    pub art: std::collections::BTreeMap<u32, u64>,
    /// L'ecrit des blocs qui en portent un (le texte d'un panneau kanban, voir `kanban`), range de meme.
    pub text: std::collections::BTreeMap<u32, String>,
    /// Lot C2 du plan de la Terre : le rang du premier cube de la colonne (la case y = 16 * bas est la couche 0 des
    /// indices). 0 pour une colonne de pays, generee entiere ; une colonne de monde cubique (voir `cube`) commence
    /// ou elle veut, et ne garde que les cubes charges.
    pub bas: i32,
    /// Les cubes charges, par rang depuis `bas` (un par tranche) : tous pour une colonne de pays.
    pub presents: Vec<bool>,
    /// Lot C5 : le toit de la colonne d'un monde cubique (voir `cube`), dans les coordonnees de qui la garde : pour
    /// chaque case (z * 16 + x), la plus haute qui n'est pas de l'air ; au-dessus, le plein ciel. None : la colonne est
    /// entiere (un pays), son ciel se lit en la parcourant.
    pub toit: Option<std::sync::Arc<[i32; 256]>>,
}

impl Default for Chunk {
    fn default() -> Self {
        Self::new()
    }
}

impl Chunk {
    pub fn new() -> Self {
        Chunk { b: Sections::filled(VOL, 0), m: Sections::filled(VOL, 0), art: Default::default(), text: Default::default(), bas: 0, presents: vec![true; H / 16], toit: None }
    }

    /// n° 109 : la memoire qu'il occupe, a peu pres.
    pub fn heap_bytes(&self) -> usize {
        self.b.heap_bytes() + self.m.heap_bytes() + self.art.len() * 40 + self.text.values().map(|t| t.len() + 48).sum::<usize>()
    }

    /// Replie les tranches devenues uniformes (apres la generation, une serie de changements, avant d'ecrire).
    pub fn compact(&mut self) {
        self.b.compact();
        self.m.compact();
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

    /// Remet en deux moities les futons d'une ancienne sauvegarde, qui tenaient en une case : le futon devient le
    /// pied, et prend son chevet dans une case vide voisine du meme morceau, sur un sol. Sans place, il reste tel
    /// quel : un futon d'une seule case sert encore. Vrai si quelque chose a change.
    pub fn mend_beds(&mut self) -> bool {
        use crate::blocks::{bed_meta, AIR, BED, BED_PAIR};
        let mut changed = false;
        for y in 0..H {
            for z in 0..16 {
                for x in 0..16 {
                    let i = idx(x, y, z);
                    if self.b[i] != BED || self.m[i] & BED_PAIR != 0 {
                        continue;
                    }
                    for (k, d) in crate::signal::DIRS4.iter().enumerate() {
                        let (nx, nz) = (x as i32 + d[0], z as i32 + d[2]);
                        if !(0..16).contains(&nx) || !(0..16).contains(&nz) {
                            continue;
                        }
                        let j = idx(nx as usize, y, nz as usize);
                        if self.b[j] != AIR || (y > 0 && self.b[idx(nx as usize, y - 1, nz as usize)] == AIR) {
                            continue;
                        }
                        self.m[i] = bed_meta(k as u8, false);
                        self.b[j] = BED;
                        self.m[j] = bed_meta(k as u8, true);
                        changed = true;
                        break;
                    }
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
        // Un bloc au-dela de 65 535 : tout le chunk s'ecrit sur 32 bits (`MAGIC32`). Sinon, les octets de toujours.
        let large = std::cell::Cell::new(false);
        // Plage par plage, tranche par tranche (une tranche uniforme d'un coup) : les memes octets qu'une case
        // apres l'autre, cinq fois plus vite.
        runs(&self.b, &mut out, |v, out| {
            large.set(large.get() || v > u16::MAX as B);
            out.extend_from_slice(&(v as u16).to_le_bytes());
        });
        if large.get() {
            out.clear();
            out.extend_from_slice(MAGIC32);
            runs(&self.b, &mut out, |v, out| out.extend_from_slice(&v.to_le_bytes()));
        }
        runs(&self.m, &mut out, |v, out| out.push(v));
        // Les parures, s'il y en a : leur nombre, puis l'indice et la parure de chacune.
        if !self.art.is_empty() || !self.text.is_empty() {
            out.extend_from_slice(&(self.art.len() as u32).to_le_bytes());
            for (i, a) in &self.art {
                out.extend_from_slice(&i.to_le_bytes());
                out.extend_from_slice(&a.to_le_bytes());
            }
        }
        // Les ecrits, s'il y en a, apres les parures : leur nombre, puis l'indice, la longueur et les octets de
        // chacun.
        if !self.text.is_empty() {
            out.extend_from_slice(&(self.text.len() as u32).to_le_bytes());
            for (i, t) in &self.text {
                let bytes = &t.as_bytes()[..t.len().min(u16::MAX as usize)];
                out.extend_from_slice(&i.to_le_bytes());
                out.extend_from_slice(&(bytes.len() as u16).to_le_bytes());
                out.extend_from_slice(bytes);
            }
        }
        out
    }

    /// L'ecrit du bloc de cette case, s'il en porte un.
    pub fn text_at(&self, x: usize, y: usize, z: usize) -> Option<&str> {
        self.text.get(&(idx(x, y, z) as u32)).map(String::as_str)
    }

    /// Donne son ecrit au bloc de cette case, ou le lui retire (vide). Vrai si quelque chose a change.
    pub fn set_text(&mut self, x: usize, y: usize, z: usize, text: &str) -> bool {
        let i = idx(x, y, z) as u32;
        if text.is_empty() {
            self.text.remove(&i).is_some()
        } else if self.text.get(&i).is_some_and(|t| t == text) {
            false
        } else {
            self.text.insert(i, text.to_string());
            true
        }
    }

    /// La parure du bloc de cette case (0 : aucune), sans le bit de l'eau.
    pub fn art_at(&self, x: usize, y: usize, z: usize) -> u64 {
        self.raw_art(idx(x, y, z)) & !WET
    }

    /// Donne sa parure au bloc de cette case, ou la lui retire (0) ; l'eau qu'il garde reste. Vrai si quelque chose a
    /// change.
    pub fn set_art(&mut self, x: usize, y: usize, z: usize, art: u64) -> bool {
        let i = idx(x, y, z);
        self.put_raw(i, (art & !WET) | (self.raw_art(i) & WET))
    }

    /// La parure de la case d'indice `i` telle qu'elle est rangee, avec le bit de l'eau : ce que porte le message de
    /// parure.
    pub fn raw_art(&self, i: usize) -> u64 {
        self.art.get(&(i as u32)).copied().unwrap_or(0)
    }

    /// Range la parure de la case d'indice `i` telle quelle (le bit de l'eau compris). Vrai si elle a change.
    pub fn put_raw(&mut self, i: usize, raw: u64) -> bool {
        let i = i as u32;
        if raw == 0 {
            self.art.remove(&i).is_some()
        } else {
            self.art.insert(i, raw) != Some(raw)
        }
    }

    /// La case garde de l'eau dans son bloc (voir `mizu`).
    pub fn wet_at(&self, x: usize, y: usize, z: usize) -> bool {
        self.wet_i(idx(x, y, z))
    }

    pub fn wet_i(&self, i: usize) -> bool {
        self.raw_art(i) & WET != 0
    }

    /// Gorge d'eau le bloc de la case d'indice `i`, ou l'en vide. Vrai si quelque chose a change.
    pub fn set_wet_i(&mut self, i: usize, wet: bool) -> bool {
        let raw = self.raw_art(i);
        self.put_raw(i, if wet { raw | WET } else { raw & !WET })
    }

    /// Un autre bloc prend la case d'indice `i` : sa parure s'en va, l'eau reste. Vrai si quelque chose a change.
    pub fn clear_art(&mut self, i: usize) -> bool {
        let raw = self.raw_art(i);
        self.put_raw(i, raw & WET)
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
        let (mut cb, mut cm) = (vec![0 as B; VOL], vec![0u8; VOL]);
        for (d, s) in cb[at..at + n].iter_mut().zip(&b) {
            *d = *s as B;
        }
        cm[at..at + n].copy_from_slice(&m);
        if shift > 0 {
            // L'ancien plancher de roche-mere devient de la pierre : le nouveau est tout en bas.
            for d in &mut cb[at..at + 256] {
                if *d == crate::blocks::BEDROCK {
                    *d = crate::blocks::STONE;
                }
            }
            for y in 1..shift {
                cb[y * 256..(y + 1) * 256].fill(crate::blocks::SLATE);
            }
            cb[..256].fill(crate::blocks::BEDROCK);
        }
        (c.b, c.m) = (Sections::from_vec(cb), Sections::from_vec(cm));
        Some(c)
    }

    /// Lit un chunk : le format actuel (blocs sur 16 bits), ou celui d'avant, ou les blocs tenaient sur
    /// un octet.
    pub fn decode(data: &[u8]) -> Option<Chunk> {
        // Un chunk compresse pour le voyage (`wire`) : on le decompresse d'abord (une taille bornee).
        if let Some(packed) = data.strip_prefix(MAGIC_Z) {
            let raw = miniz_oxide::inflate::decompress_to_vec_with_limit(packed, crate::proto::MAX_FRAME).ok()?;
            return if raw.starts_with(MAGIC_Z) { None } else { Chunk::decode(&raw) };
        }
        let mut c = Chunk::new();
        let mut pos;
        let large = data.starts_with(MAGIC32);
        if let Some(body) = data.strip_prefix(MAGIC16).or_else(|| data.strip_prefix(MAGIC32)) {
            let (mut b, mut m) = (vec![0; VOL], vec![0u8; VOL]);
            pos = unrle_blocs(body, 0, &mut b, if large { 4 } else { 2 })?;
            pos = unrle(body, pos, &mut m)?;
            (c.b, c.m) = (Sections::from_vec(b), Sections::from_vec(m));
            // Les parures suivent, dans les chunks qui en portent (ceux d'avant s'arretent ici).
            if pos < body.len() {
                let n = u32::from_le_bytes(body.get(pos..pos + 4)?.try_into().ok()?);
                pos += 4;
                for _ in 0..n {
                    let i = u32::from_le_bytes(body.get(pos..pos + 4)?.try_into().ok()?);
                    let a = u64::from_le_bytes(body.get(pos + 4..pos + 12)?.try_into().ok()?);
                    pos += 12;
                    if (i as usize) < VOL && a != 0 {
                        c.art.insert(i, a);
                    }
                }
            }
            // Puis les ecrits, dans les chunks qui en portent.
            if pos < body.len() {
                let n = u32::from_le_bytes(body.get(pos..pos + 4)?.try_into().ok()?);
                pos += 4;
                for _ in 0..n {
                    let i = u32::from_le_bytes(body.get(pos..pos + 4)?.try_into().ok()?);
                    let len = u16::from_le_bytes(body.get(pos + 4..pos + 6)?.try_into().ok()?) as usize;
                    let t = std::str::from_utf8(body.get(pos + 6..pos + 6 + len)?).ok()?;
                    pos += 6 + len;
                    if (i as usize) < VOL && !t.is_empty() {
                        c.text.insert(i, t.to_string());
                    }
                }
            }
            return (pos == body.len()).then_some(c);
        }
        let (mut b, mut m) = (vec![0u8; VOL], vec![0u8; VOL]);
        pos = unrle(data, 0, &mut b)?;
        pos = unrle(data, pos, &mut m)?;
        if pos != data.len() {
            return None;
        }
        c.b = Sections::from_vec(b.into_iter().map(B::from).collect());
        c.m = Sections::from_vec(m);
        Some(c)
    }
}

/// En-tete du format a blocs sur 16 bits. L'ancien format commence par la roche-mere (le bas du chunk) :
/// jamais par l'octet 0xFF.
const MAGIC16: &[u8; 4] = b"\xFFB16";
/// Le meme, blocs sur 32 bits : seulement pour un chunk ou un numero depasse 65 535.
const MAGIC32: &[u8; 4] = b"\xFFB32";
/// Un chunk encode puis compresse pour le reseau (voir `wire`).
const MAGIC_Z: &[u8; 4] = b"\xFFZ16";

/// Deja compresse par `wire` (tel que le serveur le garde sur le disque) ?
pub fn is_wire(data: &[u8]) -> bool {
    data.starts_with(MAGIC_Z)
}

/// Compresse un chunk encode (`Chunk::encode`) pour l'envoyer : `Chunk::decode` lit les deux formes.
pub fn wire(encoded: &[u8]) -> Vec<u8> {
    use miniz_oxide::deflate::core::{compress, create_comp_flags_from_zip_params, CompressorOxide, TDEFLFlush, TDEFLStatus};
    // n° 130 : le compresseur (pres de 300 Ko de tables) est garde par fil, remis a zero a chaque chunk, plutot que
    // cree pour chacun.
    thread_local! {
        static Z: std::cell::RefCell<Box<CompressorOxide>> = std::cell::RefCell::new(Box::new(CompressorOxide::new(create_comp_flags_from_zip_params(1, 0, 0))));
    }
    let mut out = vec![0u8; MAGIC_Z.len() + (encoded.len() / 2).max(64)];
    out[..MAGIC_Z.len()].copy_from_slice(MAGIC_Z);
    let mut at = MAGIC_Z.len();
    Z.with(|z| {
        let mut z = z.borrow_mut();
        z.reset();
        let mut input = encoded;
        loop {
            let (status, used, made) = compress(&mut z, input, &mut out[at..], TDEFLFlush::Finish);
            at += made;
            input = &input[used..];
            match status {
                TDEFLStatus::Done => break,
                TDEFLStatus::Okay => {
                    if out.len() - at < 64 {
                        let n = out.len() * 2;
                        out.resize(n, 0);
                    }
                }
                _ => {
                    // Ne devrait pas arriver : on compresse alors a l'ancienne.
                    at = MAGIC_Z.len();
                    let z = miniz_oxide::deflate::compress_to_vec(encoded, 1);
                    out.truncate(at);
                    out.extend_from_slice(&z);
                    at = out.len();
                    break;
                }
            }
        }
    });
    out.truncate(at);
    out
}

/// Les plages de `s` (valeur, longueur u16), comme `rle16` et `rle` : une plage de plus de 65 535 cases est coupee.
fn runs<T: Copy + PartialEq>(s: &crate::tranches::Sections<T>, out: &mut Vec<u8>, put: impl Fn(T, &mut Vec<u8>)) {
    let mut run: Option<(T, usize)> = None;
    let emit = |w: T, n: usize, out: &mut Vec<u8>| {
        put(w, out);
        out.extend_from_slice(&(n as u16).to_le_bytes());
    };
    s.runs(|v, len| match &mut run {
        Some((w, n)) if *w == v => *n += len,
        _ => {
            if let Some((w, n)) = run.take() {
                let mut n = n;
                while n > 65535 {
                    emit(w, 65535, out);
                    n -= 65535;
                }
                emit(w, n, out);
            }
            run = Some((v, len));
        }
    });
    if let Some((w, mut n)) = run {
        while n > 65535 {
            emit(w, 65535, out);
            n -= 65535;
        }
        emit(w, n, out);
    }
}

#[allow(dead_code)]
fn rle16(src: impl Iterator<Item = B>, out: &mut Vec<u8>) {
    let mut run: Option<(B, usize)> = None;
    for v in src {
        match &mut run {
            Some((w, n)) if *w == v && *n < 65535 => *n += 1,
            _ => {
                if let Some((w, n)) = run {
                    out.extend_from_slice(&(w as u16).to_le_bytes());
                    out.extend_from_slice(&(n as u16).to_le_bytes());
                }
                run = Some((v, 1));
            }
        }
    }
    if let Some((w, n)) = run {
        out.extend_from_slice(&(w as u16).to_le_bytes());
        out.extend_from_slice(&(n as u16).to_le_bytes());
    }
}

/// Relit les plages de blocs : `taille` octets par numero (2 ou 4), puis la longueur.
fn unrle_blocs(data: &[u8], mut pos: usize, dst: &mut [B], taille: usize) -> Option<usize> {
    let mut filled = 0;
    while filled < dst.len() {
        let case = data.get(pos..pos + taille + 2)?;
        let v = case[..taille].iter().rev().fold(0, |v, o| v << 8 | *o as B);
        let n = u16::from_le_bytes([case[taille], case[taille + 1]]) as usize;
        pos += taille + 2;
        if n == 0 || filled + n > dst.len() {
            return None;
        }
        dst[filled..filled + n].fill(v);
        filled += n;
    }
    Some(pos)
}

#[allow(dead_code)]
fn rle(src: impl Iterator<Item = u8>, out: &mut Vec<u8>) {
    let mut run: Option<(u8, usize)> = None;
    for v in src {
        match &mut run {
            Some((w, n)) if *w == v && *n < 65535 => *n += 1,
            _ => {
                if let Some((w, n)) = run {
                    out.push(w);
                    out.extend_from_slice(&(n as u16).to_le_bytes());
                }
                run = Some((v, 1));
            }
        }
    }
    if let Some((w, n)) = run {
        out.push(w);
        out.extend_from_slice(&(n as u16).to_le_bytes());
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

    /// L'encodage par plages de tranches donne les memes octets que l'ancien, case par case : chunks generes, chunk
    /// vide, plages de plus de 65 535 cases, tranche depliee mais uniforme.
    #[test]
    fn encodage_par_plages_identique() {
        let old = |c: &Chunk| {
            let mut out = Vec::new();
            out.extend_from_slice(MAGIC16);
            rle16(c.b.iter().copied(), &mut out);
            rle(c.m.iter().copied(), &mut out);
            out
        };
        let mut cases = vec![Chunk::new()];
        for (k, (x, z)) in [(0, 0), (5, -3), (40, 17)].into_iter().enumerate() {
            cases.push(crate::gen::generate(0, crate::gen::Seed::current(7 + k as u32), x, z));
        }
        let mut odd = Chunk::new();
        odd.b[5] = 3;
        odd.b[5] = 0;
        odd.m[70000] = 2;
        cases.push(odd);
        for c in &cases {
            assert_eq!(c.encode(), old(c));
        }
    }

    /// Un bloc numero 1 000 000 se pose, se sauve et se relit ; un chunk sans lui garde les octets de toujours.
    #[test]
    fn les_grands_numeros_se_relisent() {
        let mut c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        assert!(c.encode().starts_with(MAGIC16));
        c.set(3, 100, 4, 1_000_000);
        c.set(4, 100, 4, 65_535);
        c.set(5, 100, 4, B::MAX);
        c.set_art(3, 100, 4, 77);
        let raw = c.encode();
        assert!(raw.starts_with(MAGIC32));
        for lu in [Chunk::decode(&raw).unwrap(), Chunk::decode(&wire(&raw)).unwrap()] {
            assert_eq!([3, 4, 5].map(|x| lu.get(x, 100, 4)), [1_000_000, 65_535, B::MAX]);
            assert_eq!(lu.art_at(3, 100, 4), 77);
            assert!(lu.b.iter().eq(c.b.iter()) && lu.m.iter().eq(c.m.iter()));
        }
        // Coupe n'importe ou : refuse, sans paniquer.
        for n in [4, 5, 9, 10, raw.len() / 2] {
            assert!(Chunk::decode(&raw[..n]).is_none());
        }
        c.set(3, 100, 4, 1);
        c.set(5, 100, 4, 1);
        assert!(c.encode().starts_with(MAGIC16));
    }

    /// Un chunk compresse pour le voyage se relit tel quel, et prend bien moins de place.
    #[test]
    fn wire_roundtrip() {
        let c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        let raw = c.encode();
        let packed = wire(&raw);
        assert!(packed.len() * 2 < raw.len(), "{} -> {}", raw.len(), packed.len());
        assert_eq!(Chunk::decode(&packed).expect("relu").encode(), raw);
        // Une bombe (compresse dans compresse) est refusee.
        assert!(Chunk::decode(&wire(&packed)).is_none());
    }

    #[test]
    fn roundtrip() {
        let c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        let d = Chunk::decode(&c.encode()).expect("decode");
        assert_eq!(c.b, d.b);
        assert_eq!(c.m, d.m);
    }

    /// Un futon d'avant, d'une seule case, devient le pied d'un futon de deux cases : son chevet se pose dans la
    /// premiere case libre autour de lui (+x, -x, +z, -z) ; cerne de murs, il reste tel quel.
    #[test]
    fn old_futons_get_their_head() {
        use crate::blocks::{bed_meta, BED, PLANKS};
        let mut ch = Chunk::new();
        for z in 0..16 {
            for x in 0..16 {
                ch.set(x, 0, z, PLANKS);
            }
        }
        ch.set(5, 1, 5, BED);
        ch.set(6, 1, 5, PLANKS);
        ch.set(10, 1, 10, BED);
        for (dx, dz) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1)] {
            ch.set((10 + dx) as usize, 1, (10 + dz) as usize, PLANKS);
        }
        assert!(ch.mend_beds());
        let at = |x, y, z| (ch.get(x, y, z), ch.m[idx(x, y, z)]);
        assert_eq!(at(5, 1, 5), (BED, bed_meta(1, false)));
        assert_eq!(at(4, 1, 5), (BED, bed_meta(1, true)));
        assert_eq!(at(10, 1, 10), (BED, 0));
        assert!(!ch.mend_beds(), "deja au bon format : rien ne change");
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
        rle(b.iter().copied(), &mut data);
        rle(m.iter().copied(), &mut data);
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
        let mut c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        c.set(4, 200, 9, 3000);
        c.set(5, 200, 9, 65535);
        let d = Chunk::decode(&c.encode()).expect("format actuel");
        assert_eq!((d.get(4, 200, 9), d.get(5, 200, 9)), (3000, 65535));
        assert_eq!(c.b, d.b);
        // Le format d'avant : la meme chose, un octet par bloc (sans les blocs venus depuis, comme les fleurs).
        let mut c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        for i in 0..c.b.len() {
            if c.b[i] > 255 {
                (c.b[i], c.m[i]) = (0, 0);
            }
        }
        let narrow: Vec<u8> = c.b.iter().map(|&b| b as u8).collect();
        let mut old = Vec::new();
        rle(narrow.iter().copied(), &mut old);
        rle(c.m.iter().copied(), &mut old);
        let d = Chunk::decode(&old).expect("format a un octet");
        assert_eq!(c.b, d.b);
        assert_eq!(c.m, d.m);
    }

    /// Les parures (les motifs des bannieres) suivent le chunk ; un chunk qui n'en a pas s'ecrit comme avant.
    #[test]
    fn text_travels_with_the_chunk() {
        let mut c = Chunk::new();
        c.set(4, 200, 9, 7);
        assert!(c.set_text(4, 200, 9, "p0p00\nBonjour\n\n\n\n\n\n\n") && !c.set_text(4, 200, 9, "p0p00\nBonjour\n\n\n\n\n\n\n"));
        assert!(c.set_text(0, 1, 0, "été à Kyōto"));
        // Avec ou sans parure a cote : les deux listes se relisent.
        for art in [0, 99] {
            c.set_art(1, 2, 3, art);
            let d = Chunk::decode(&c.encode()).expect("relu");
            assert_eq!((d.text_at(4, 200, 9), d.text_at(0, 1, 0), d.text_at(5, 5, 5)), (Some("p0p00\nBonjour\n\n\n\n\n\n\n"), Some("été à Kyōto"), None));
            assert_eq!((&c.b, &c.art, &c.text), (&d.b, &d.art, &d.text));
        }
        // Un ecrit retire ne laisse rien ; un chunk sans ecrit garde le format d'avant.
        assert!(c.set_text(4, 200, 9, "") && c.set_text(0, 1, 0, "") && !c.set_text(0, 1, 0, ""));
        let d = Chunk::decode(&c.encode()).expect("relu");
        assert!(d.text.is_empty() && d.art_at(1, 2, 3) == 99);
        // Un ecrit coupe en route : le chunk est refuse, pas lu de travers.
        c.set_text(0, 1, 0, "abc");
        let mut cut = c.encode();
        cut.pop();
        assert!(Chunk::decode(&cut).is_none());
    }

    #[test]
    fn art_travels_with_the_chunk() {
        let mut c = crate::gen::generate(0, crate::gen::Seed::v1(42), 3, -2);
        let plain = c.encode();
        assert!(c.set_art(4, 200, 9, 123_456_789_012));
        assert!(c.set_art(15, 383, 15, u64::MAX >> 7));
        assert!(!c.set_art(4, 200, 9, 123_456_789_012), "deja la");
        let data = c.encode();
        assert_eq!(data.len(), plain.len() + 4 + 2 * 12);
        let d = Chunk::decode(&data).expect("avec parures");
        assert_eq!((d.art_at(4, 200, 9), d.art_at(15, 383, 15), d.art_at(0, 0, 0)), (123_456_789_012, u64::MAX >> 7, 0));
        assert_eq!((&c.b, &c.m, &c.art), (&d.b, &d.m, &d.art));
        // Une parure retiree, et le chunk s'ecrit de nouveau comme avant.
        assert!(c.set_art(4, 200, 9, 0) && c.set_art(15, 383, 15, 0) && !c.set_art(1, 1, 1, 0));
        // L'eau gardee dans un bloc se range avec la parure, s'en distingue, et la survit.
        {
        let mut c = c.clone();
        let i = idx(2, 130, 3);
        assert!(c.set_wet_i(i, true) && !c.set_wet_i(i, true) && c.wet_at(2, 130, 3) && c.art_at(2, 130, 3) == 0);
        assert!(c.set_art(2, 130, 3, 7) && c.wet_at(2, 130, 3) && c.art_at(2, 130, 3) == 7);
        let d = Chunk::decode(&c.encode()).unwrap();
        assert!(d.wet_at(2, 130, 3) && d.art_at(2, 130, 3) == 7 && !d.wet_at(2, 131, 3));
        let mut d = d;
        assert!(d.clear_art(i) && d.wet_at(2, 130, 3) && d.art_at(2, 130, 3) == 0);
        assert!(d.set_wet_i(i, false) && d.art.is_empty());
        }
        assert_eq!(c.encode(), plain);
        assert!(Chunk::decode(&plain).is_some_and(|d| d.art.is_empty()));
        // Une suite tronquee est refusee.
        assert!(Chunk::decode(&data[..data.len() - 3]).is_none());
    }

    #[test]
    fn rejects_garbage() {
        assert!(Chunk::decode(&[1, 2, 3, 4]).is_none());
    }
}

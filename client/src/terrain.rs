//! Le terrain dans un seul grand tampon (comme Horizon et Sodium) : les sommets de tous les chunks dans l'un, leurs
//! indices dans l'autre. Chaque chunk y loue sa place ; la carte graphique n'a plus a changer de tampon d'un chunk
//! a l'autre, et tout le terrain d'une sorte se dessine en un seul appel (`multi_draw_indexed_indirect`).
use std::collections::BTreeMap;

/// Une place louee dans une `Arena` : son debut et sa longueur, en elements.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Lease {
    pub start: u64,
    pub len: u64,
}

/// Un grand tampon decoupe a la demande. Les places liberees se recollent a leurs voisines ; quand il n'y a plus
/// de place assez grande, le tampon grandit de moitie (l'ancien contenu est recopie par la carte graphique), sans
/// depasser ce que la carte permet (n° 4 de l'audit Horizon ; avant, il doublait et depassait les 256 Mo permis des
/// 24 chunks de vue : tout le terrain disparaissait).
pub struct Arena {
    pub buf: wgpu::Buffer,
    label: &'static str,
    usage: wgpu::BufferUsages,
    /// Taille d'un element (octets).
    stride: u64,
    /// Capacite (elements).
    cap: u64,
    /// La plus grande capacite que la carte permet (elements).
    max: u64,
    /// Deja dit qu'il n'y avait plus de place.
    full_told: bool,
    /// Les places libres : debut -> longueur.
    free: BTreeMap<u64, u64>,
}

impl Arena {
    pub fn new(device: &wgpu::Device, label: &'static str, stride: u64, cap: u64, usage: wgpu::BufferUsages) -> Arena {
        let usage = usage | wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC;
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(label), size: cap * stride, usage, mapped_at_creation: false });
        let max = device.limits().max_buffer_size / stride;
        Arena { buf, label, usage, stride, cap, max, full_told: false, free: BTreeMap::from([(0, cap)]) }
    }

    /// Ne grandit pas au-dela de `bytes` (la memoire de la carte n'est pas a lui seul : grandes distances de vue).
    pub fn budget(&mut self, bytes: u64) {
        self.max = self.max.min(bytes / self.stride).max(self.cap);
    }

    /// Ce qui est loue (elements).
    pub fn used(&self) -> u64 {
        self.cap - self.free.values().sum::<u64>()
    }

    pub fn capacity(&self) -> u64 {
        self.cap
    }

    /// Taille d'un element (octets).
    pub fn stride(&self) -> u64 {
        self.stride
    }

    /// n° 4 : les places libres entre des places louees (elements), sans la place libre de la fin.
    pub fn holes(&self) -> u64 {
        self.free.iter().filter(|(s, l)| *s + *l < self.cap).map(|(_, l)| *l).sum()
    }

    /// n° 4 : le debut de la place louee qui suit le premier trou.
    pub fn after_first_hole(&self) -> Option<u64> {
        let (&s, &l) = self.free.iter().next()?;
        (s + l < self.cap).then_some(s + l)
    }

    /// n° 4 : la place louee `l`, qui suit un trou, glisse au debut de ce trou ; sa nouvelle place (le contenu est a
    /// recopier par l'appelant).
    pub fn slide_down(&mut self, l: Lease) -> Lease {
        slide(&mut self.free, l)
    }

    /// Loue `n` elements : la premiere place libre assez grande, sinon le tampon grandit. None : la carte ne permet
    /// pas un tampon plus grand (le chunk n'est alors pas dessine, plutot que tout le terrain).
    pub fn lease(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, n: u64) -> Option<Lease> {
        if let Some(l) = take(&mut self.free, n) {
            return Some(l);
        }
        // Moitie plus, ou assez pour `n` au bout de ce qui est libre a la fin ; jamais plus que la carte ne permet.
        let tail = self.free.iter().next_back().filter(|(s, l)| *s + *l == self.cap).map_or(0, |(_, l)| *l);
        let cap = (self.cap + self.cap / 2).max(self.cap + n - tail).next_multiple_of(1024).min(self.max / 1024 * 1024);
        if cap < self.cap + n - tail {
            if !self.full_told {
                self.full_told = true;
                eprintln!("{} : plus de place dans la carte graphique ({} Mo) ; des chunks ne sont pas dessines", self.label, self.cap * self.stride >> 20);
            }
            return None;
        }
        // La carte peut manquer de memoire avant la limite d'un tampon : on le sait tout de suite, et on s'arrete la
        // (les chunks en trop ne sont pas dessines ; le terrain lointain les remplace).
        #[cfg(not(target_arch = "wasm32"))]
        {
            device.push_error_scope(wgpu::ErrorFilter::OutOfMemory);
            device.push_error_scope(wgpu::ErrorFilter::Validation);
        }
        let buf = device.create_buffer(&wgpu::BufferDescriptor { label: Some(self.label), size: cap * self.stride, usage: self.usage, mapped_at_creation: false });
        #[cfg(not(target_arch = "wasm32"))]
        let bad = pollster::block_on(device.pop_error_scope()).is_some() | pollster::block_on(device.pop_error_scope()).is_some();
        #[cfg(target_arch = "wasm32")]
        let bad = false;
        if bad {
            self.max = self.cap;
            if !self.full_told {
                self.full_told = true;
                eprintln!("{} : la carte graphique n'a plus de memoire ({} Mo) ; des chunks ne sont pas dessines", self.label, self.cap * self.stride >> 20);
            }
            return None;
        }
        let mut enc = device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: Some("terrain : le tampon grandit") });
        enc.copy_buffer_to_buffer(&self.buf, 0, &buf, 0, self.cap * self.stride);
        queue.submit(Some(enc.finish()));
        let old = std::mem::replace(&mut self.buf, buf);
        // Comme Horizon : l'ancien tampon (des centaines de Mo) est libere par un autre fil ; la carte le garde tant
        // que la copie n'est pas faite.
        #[cfg(not(target_arch = "wasm32"))]
        shared::fils::jeter(old);
        #[cfg(target_arch = "wasm32")]
        drop(old);
        give(&mut self.free, Lease { start: self.cap, len: cap - self.cap });
        self.cap = cap;
        take(&mut self.free, n)
    }

    /// Rend une place louee.
    pub fn release(&mut self, l: Lease) {
        if l.len > 0 {
            give(&mut self.free, l);
        }
    }

    /// Ecrit `data` au debut de la place `l`.
    pub fn write<T: bytemuck::Pod>(&self, queue: &wgpu::Queue, l: Lease, data: &[T]) {
        debug_assert!(data.len() as u64 <= l.len && std::mem::size_of::<T>() as u64 == self.stride);
        if !data.is_empty() {
            queue.write_buffer(&self.buf, l.start * self.stride, bytemuck::cast_slice(data));
        }
    }

    /// Ecrit `data` a l'element `at`.
    pub fn write_at<T: bytemuck::Pod>(&self, queue: &wgpu::Queue, at: u64, data: &[T]) {
        debug_assert!(std::mem::size_of::<T>() as u64 == self.stride);
        if !data.is_empty() {
            queue.write_buffer(&self.buf, at * self.stride, bytemuck::cast_slice(data));
        }
    }

    /// Tout est rendu (on quitte la partie) ; le tampon garde sa taille.
    pub fn clear(&mut self) {
        self.free = BTreeMap::from([(0, self.cap)]);
    }
}

/// La premiere place libre d'au moins `n` elements (le reste reste libre).
fn take(free: &mut BTreeMap<u64, u64>, n: u64) -> Option<Lease> {
    if n == 0 {
        return Some(Lease { start: 0, len: 0 });
    }
    let (&start, &len) = free.iter().find(|(_, &len)| len >= n)?;
    free.remove(&start);
    if len > n {
        free.insert(start + n, len - n);
    }
    Some(Lease { start, len: n })
}

/// Rend la place `l` et la reprend au debut de la place libre ou elle tombe (voir `Arena::slide_down`).
fn slide(free: &mut BTreeMap<u64, u64>, l: Lease) -> Lease {
    give(free, l);
    let (&s, &len) = free.range(..=l.start).next_back().expect("la place rendue est libre");
    debug_assert!(s + len >= l.start + l.len);
    free.remove(&s);
    if len > l.len {
        free.insert(s + l.len, len - l.len);
    }
    Lease { start: s, len: l.len }
}

/// Rend une place, recollee a ses voisines libres.
fn give(free: &mut BTreeMap<u64, u64>, l: Lease) {
    let (mut start, mut len) = (l.start, l.len);
    if let Some((&ps, &pl)) = free.range(..start).next_back() {
        debug_assert!(ps + pl <= start, "place rendue deux fois");
        if ps + pl == start {
            free.remove(&ps);
            start = ps;
            len += pl;
        }
    }
    if let Some(&nl) = free.get(&(start + len)) {
        free.remove(&(start + len));
        len += nl;
    }
    free.insert(start, len);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_places_se_louent_et_se_recollent() {
        let mut free = BTreeMap::from([(0u64, 100u64)]);
        let a = take(&mut free, 30).unwrap();
        let b = take(&mut free, 30).unwrap();
        let c = take(&mut free, 30).unwrap();
        assert_eq!((a.start, b.start, c.start), (0, 30, 60));
        assert!(take(&mut free, 20).is_none());
        give(&mut free, b);
        // Une place trop petite pour 40, assez pour 30.
        assert!(take(&mut free, 40).is_none());
        give(&mut free, a);
        // a et b se recollent : 60 elements d'un seul tenant.
        assert_eq!(free.get(&0), Some(&60));
        give(&mut free, c);
        assert_eq!(free, BTreeMap::from([(0, 100)]));
    }

    /// n° 4 : une place qui suit un trou glisse au debut du trou ; le trou passe derriere elle.
    #[test]
    fn une_place_glisse_dans_le_trou() {
        let mut free = BTreeMap::from([(0u64, 100u64)]);
        let a = take(&mut free, 20).unwrap();
        let b = take(&mut free, 30).unwrap();
        let c = take(&mut free, 10).unwrap();
        give(&mut free, a);
        let b2 = slide(&mut free, b);
        assert_eq!(b2, Lease { start: 0, len: 30 });
        assert_eq!(free, BTreeMap::from([(30, 20), (60, 40)]));
        // Le trou est maintenant avant c : c glisse a son tour, contre b.
        let c2 = slide(&mut free, c);
        assert_eq!(c2, Lease { start: 30, len: 10 });
        assert_eq!(free, BTreeMap::from([(40, 60)]));
    }
}

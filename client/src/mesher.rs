//! Maillage des chunks hors du fil principal.
//!
//! Construire le maillage d'un chunk (lumiere comprise) prend une dizaine de millisecondes : fait dans
//! la boucle d'affichage, cela coutait plusieurs images a chaque chunk charge ou bloc casse. Des fils de
//! travail s'en chargent ; le fil principal leur confie le chunk et ses voisins (partages), puis
//! recupere le resultat pret a envoyer a la carte graphique.
use crate::gfx::MeshData;
use crate::mesh;
use shared::chunk::Chunk;
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Condvar, Mutex};

type Key = (i32, i32);

struct Job {
    key: Key,
    epoch: u32,
    /// Le chunk et ceux de ses huit voisins qui sont charges.
    chunks: HashMap<Key, Arc<Chunk>>,
    /// A la surface : la graine et le chunk dans le monde, pour les teintes des pays.
    tint: Option<(shared::gen::Seed, Key)>,
}

/// Le maillage d'un travail, avec les teintes de ses pays.
fn build(job: &Job) -> Option<MeshData> {
    let tints = job.tint.map(|(seed, w)| mesh::Tints::new(seed, w.0, w.1));
    mesh::mesh_chunk(&job.chunks, job.key.0, job.key.1, tints.as_ref())
}

pub struct Done {
    pub key: Key,
    pub epoch: u32,
    pub mesh: Option<MeshData>,
}

type Queue = Arc<(Mutex<VecDeque<Job>>, Condvar)>;

pub struct Mesher {
    queue: Queue,
    rx: Receiver<Done>,
    flying: HashSet<Key>,
    threads: usize,
    /// Dans un navigateur : les fils de maillage (Web Workers), s'ils ont pu demarrer.
    #[cfg(target_arch = "wasm32")]
    web: Option<web::Pool>,
    /// Les travaux confies aux Web Workers, gardes (les chunks sont partages) pour les reprendre si un fil tombe.
    #[cfg(target_arch = "wasm32")]
    sent: HashMap<Key, Job>,
}

impl Mesher {
    pub fn new() -> Mesher {
        // On laisse deux coeurs au jeu et au serveur local.
        let threads = std::thread::available_parallelism().map_or(2, |n| n.get().saturating_sub(2)).clamp(1, 6);
        let queue: Queue = Arc::new((Mutex::new(VecDeque::new()), Condvar::new()));
        let (tx, rx): (Sender<Done>, Receiver<Done>) = mpsc::channel();
        // Dans un navigateur, des Web Workers (`web`) ; sans eux, `poll` maille un chunk par image.
        #[cfg(target_arch = "wasm32")]
        let web = web::Pool::start();
        #[cfg(target_arch = "wasm32")]
        let (threads, _) = (web.as_ref().map_or(1, |p| p.size()), &tx);
        #[cfg(not(target_arch = "wasm32"))]
        for k in 0..threads {
            let (queue, tx) = (queue.clone(), tx.clone());
            let _ = std::thread::Builder::new().name(format!("maillage-{k}")).spawn(move || loop {
                let job = {
                    let (lock, wake) = &*queue;
                    let Ok(mut q) = lock.lock() else { return };
                    loop {
                        if let Some(j) = q.pop_front() {
                            break j;
                        }
                        q = match wake.wait(q) {
                            Ok(q) => q,
                            Err(_) => return,
                        };
                    }
                };
                let mesh = build(&job);
                // Le jeu est ferme : plus personne n'attend le resultat.
                if tx.send(Done { key: job.key, epoch: job.epoch, mesh }).is_err() {
                    return;
                }
            });
        }
        Mesher {
            queue,
            rx,
            flying: HashSet::new(),
            threads,
            #[cfg(target_arch = "wasm32")]
            web,
            #[cfg(target_arch = "wasm32")]
            sent: HashMap::new(),
        }
    }

    /// Ce chunk est-il deja en cours de maillage ?
    pub fn busy(&self, key: Key) -> bool {
        self.flying.contains(&key)
    }

    /// Reste-t-il de la place dans la file ? (deux travaux par fil : au-dela, mieux vaut attendre de savoir
    /// quels chunks seront les plus proches du joueur.)
    pub fn has_room(&self) -> bool {
        self.flying.len() < self.threads * 2
    }

    /// Confie un chunk aux fils de travail. `urgent` : il passe devant les autres (un bloc vient de changer).
    pub fn submit(&mut self, key: Key, epoch: u32, world: &HashMap<Key, Arc<Chunk>>, urgent: bool, tint: Option<(shared::gen::Seed, Key)>) {
        let mut chunks = HashMap::with_capacity(9);
        for dz in -1..=1 {
            for dx in -1..=1 {
                let k = (key.0 + dx, key.1 + dz);
                if let Some(c) = world.get(&k) {
                    // Partage, pas une copie (2,6 Mo de moins par chunk sur le fil principal).
                    chunks.insert(k, Arc::clone(c));
                }
            }
        }
        let job = Job { key, epoch, chunks, tint };
        // Dans un navigateur, aux Web Workers (sauf avec des blocs de mods, qu'ils ne connaissent pas).
        #[cfg(target_arch = "wasm32")]
        if let Some(pool) = self.web.as_mut().filter(|_| shared::mods::content().blocks.is_empty()) {
            pool.send(&job_bytes(&job), urgent);
            self.flying.insert(key);
            self.sent.insert(key, job);
            return;
        }
        let (lock, wake) = &*self.queue;
        if let Ok(mut q) = lock.lock() {
            if urgent {
                q.push_front(job);
            } else {
                q.push_back(job);
            }
            self.flying.insert(key);
            wake.notify_one();
        }
    }

    /// Un maillage termine, s'il y en a un.
    pub fn poll(&mut self) -> Option<Done> {
        #[cfg(target_arch = "wasm32")]
        if self.web.as_ref().is_some_and(|p| p.broken(!self.sent.is_empty())) {
            // Un fil est tombe (module refuse, plus de memoire...) : la page reprend le maillage elle-meme.
            self.web = None;
            if let Ok(mut q) = self.queue.0.lock() {
                q.extend(self.sent.drain().map(|(_, j)| j));
            }
        }
        #[cfg(target_arch = "wasm32")]
        if let Some(done) = self.web.as_mut().and_then(|p| p.take()).and_then(|b| mesh_from(&b)) {
            self.sent.remove(&done.key);
            self.flying.remove(&done.key);
            return Some(done);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let job = self.queue.0.lock().ok()?.pop_front()?;
            self.flying.remove(&job.key);
            return Some(Done { key: job.key, epoch: job.epoch, mesh: build(&job) });
        }
        #[cfg(not(target_arch = "wasm32"))]
        let done = self.rx.try_recv().ok()?;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.flying.remove(&done.key);
            Some(done)
        }
    }
}

// ---------------------------------------------------------------------------------------------
// Les travaux et les maillages en octets : la version web les fait passer a ses Web Workers.

fn put(out: &mut Vec<u8>, b: &[u8]) {
    out.extend_from_slice(&(b.len() as u32).to_le_bytes());
    out.extend_from_slice(b);
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (a, b) = (self.0.get(..n)?, self.0.get(n..)?);
        self.0 = b;
        Some(a)
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn i32(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }
    fn u64(&mut self) -> Option<u64> {
        Some(u64::from_le_bytes(self.take(8)?.try_into().ok()?))
    }
    fn part(&mut self) -> Option<&'a [u8]> {
        let n = self.u32()? as usize;
        self.take(n)
    }
}

/// Un travail de maillage en octets.
fn job_bytes(job: &Job) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [job.key.0, job.key.1] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&job.epoch.to_le_bytes());
    match job.tint {
        Some((seed, w)) => {
            out.push(1);
            out.extend_from_slice(&seed.n.to_le_bytes());
            out.push(seed.v);
            out.extend_from_slice(&seed.full.to_le_bytes());
            out.push(seed.pays);
            out.extend_from_slice(&w.0.to_le_bytes());
            out.extend_from_slice(&w.1.to_le_bytes());
        }
        None => out.push(0),
    }
    out.extend_from_slice(&(job.chunks.len() as u32).to_le_bytes());
    for (k, c) in &job.chunks {
        out.extend_from_slice(&k.0.to_le_bytes());
        out.extend_from_slice(&k.1.to_le_bytes());
        put(&mut out, &c.encode());
    }
    out
}

fn job_from(data: &[u8]) -> Option<Job> {
    let mut r = Reader(data);
    let key = (r.i32()?, r.i32()?);
    let epoch = r.u32()?;
    let tint = match r.take(1)?[0] {
        1 => {
            let n = r.u32()?;
            let v = r.take(1)?[0];
            let full = r.u64()?;
            let pays = r.take(1)?[0];
            Some((shared::gen::Seed { n, v, full, pays }, (r.i32()?, r.i32()?)))
        }
        _ => None,
    };
    let mut chunks = HashMap::new();
    for _ in 0..r.u32()?.min(9) {
        let k = (r.i32()?, r.i32()?);
        chunks.insert(k, Arc::new(Chunk::decode(r.part()?)?));
    }
    Some(Job { key, epoch, chunks, tint })
}

/// Un maillage fini en octets.
fn mesh_bytes(key: Key, epoch: u32, mesh: &Option<MeshData>) -> Vec<u8> {
    let mut out = Vec::new();
    for v in [key.0, key.1] {
        out.extend_from_slice(&v.to_le_bytes());
    }
    out.extend_from_slice(&epoch.to_le_bytes());
    let Some(m) = mesh else {
        out.push(0);
        return out;
    };
    out.push(1);
    put(&mut out, bytemuck::cast_slice(&m.ov));
    put(&mut out, bytemuck::cast_slice(&m.oi));
    put(&mut out, bytemuck::cast_slice(&m.oc));
    put(&mut out, bytemuck::cast_slice(&m.oi2));
    put(&mut out, bytemuck::cast_slice(&m.tv));
    put(&mut out, bytemuck::cast_slice(&m.ti));
    put(&mut out, &m.light);
    put(&mut out, bytemuck::cast_slice(&m.marks));
    put(&mut out, bytemuck::cast_slice(&m.links));
    out
}

/// Des valeurs recopiees depuis des octets (sans exiger qu'ils soient alignes).
fn pods<T: bytemuck::Pod>(b: &[u8]) -> Option<Vec<T>> {
    let size = std::mem::size_of::<T>();
    if b.len() % size != 0 {
        return None;
    }
    let mut v = vec![T::zeroed(); b.len() / size];
    bytemuck::cast_slice_mut::<T, u8>(&mut v).copy_from_slice(b);
    Some(v)
}

fn mesh_from(data: &[u8]) -> Option<Done> {
    let mut r = Reader(data);
    let key = (r.i32()?, r.i32()?);
    let epoch = r.u32()?;
    if r.take(1)?[0] == 0 {
        return Some(Done { key, epoch, mesh: None });
    }
    // Les octets recus ne sont pas forcement alignes : `pods` recopie.
    let ov = pods(r.part()?)?;
    let oi = pods(r.part()?)?;
    let oc = pods(r.part()?)?;
    let oi2 = pods(r.part()?)?;
    let tv = pods(r.part()?)?;
    let ti = pods(r.part()?)?;
    let light = r.part()?.to_vec();
    let marks: Vec<[u32; 4]> = pods(r.part()?)?;
    let links: Vec<u64> = pods(r.part()?)?;
    let mesh = MeshData { ov, oi, oc, oi2, tv, ti, light, marks: marks.try_into().ok()?, links: links.try_into().ok()? };
    Some(Done { key, epoch, mesh: Some(mesh) })
}

/// Le travail d'un Web Worker de maillage : un travail en octets, son maillage en octets.
pub fn mesh_job(data: &[u8]) -> Vec<u8> {
    match job_from(data) {
        Some(job) => mesh_bytes(job.key, job.epoch, &build(&job)),
        None => Vec::new(),
    }
}

/// Les Web Workers de maillage de la version web : chacun charge le meme module et ne fait que mailler
/// (`maillage.js`, `mesh_job`).
#[cfg(target_arch = "wasm32")]
mod web {
    use std::cell::RefCell;
    use std::collections::VecDeque;
    use std::rc::Rc;
    use wasm_bindgen::prelude::*;
    use wasm_bindgen::JsCast;

    pub struct Pool {
        workers: Vec<(web_sys::Worker, usize)>,
        done: Rc<RefCell<VecDeque<Vec<u8>>>>,
        /// Un fil a signale une panne (erreur, ou message qui n'est pas un maillage).
        failed: Rc<std::cell::Cell<bool>>,
        /// Le dernier signe de vie des fils (ms), pour ne pas attendre pour toujours un fil fige.
        heard: Rc<std::cell::Cell<f64>>,
        _hear: Closure<dyn FnMut(web_sys::MessageEvent)>,
        _fail: Closure<dyn FnMut(web_sys::Event)>,
    }

    impl Pool {
        pub fn start() -> Option<Pool> {
            let n = web_sys::window()?.navigator().hardware_concurrency() as usize;
            let n = n.saturating_sub(1).clamp(1, 3);
            let done: Rc<RefCell<VecDeque<Vec<u8>>>> = Rc::default();
            let failed: Rc<std::cell::Cell<bool>> = Rc::default();
            let heard = Rc::new(std::cell::Cell::new(js_sys::Date::now()));
            let (into, bad, seen) = (done.clone(), failed.clone(), heard.clone());
            let hear = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
                seen.set(js_sys::Date::now());
                match e.data().dyn_into::<js_sys::ArrayBuffer>() {
                    Ok(buf) => into.borrow_mut().push_back(js_sys::Uint8Array::new(&buf).to_vec()),
                    Err(_) => bad.set(true),
                }
            });
            let bad = failed.clone();
            let fail = Closure::<dyn FnMut(web_sys::Event)>::new(move |_e: web_sys::Event| bad.set(true));
            let opts = web_sys::WorkerOptions::new();
            opts.set_type(web_sys::WorkerType::Module);
            let mut workers = Vec::new();
            for _ in 0..n {
                let w = web_sys::Worker::new_with_options("maillage.js", &opts).ok()?;
                w.set_onmessage(Some(hear.as_ref().unchecked_ref()));
                w.set_onerror(Some(fail.as_ref().unchecked_ref()));
                workers.push((w, 0));
            }
            Some(Pool { workers, done, failed, heard, _hear: hear, _fail: fail })
        }

        /// Les fils sont-ils en panne ? (une erreur signalee, ou 15 s sans rien rendre alors qu'on attend.)
        pub fn broken(&self, waiting: bool) -> bool {
            let quiet = waiting && self.done.borrow().is_empty() && js_sys::Date::now() - self.heard.get() > 15_000.0;
            if self.failed.get() || quiet {
                for (w, _) in &self.workers {
                    w.terminate();
                }
                return true;
            }
            false
        }

        pub fn size(&self) -> usize {
            self.workers.len()
        }

        /// Au fil le moins charge. (Un travail urgent n'y passe pas devant : les fils sont courts.)
        pub fn send(&mut self, job: &[u8], _urgent: bool) {
            let arr = js_sys::Uint8Array::from(job);
            if self.workers.iter().all(|w| w.1 == 0) {
                // Les fils dormaient : le silence d'avant ne compte pas.
                self.heard.set(js_sys::Date::now());
            }
            let Some((w, load)) = self.workers.iter_mut().min_by_key(|w| w.1) else { return };
            let _ = w.post_message_with_transfer(&arr.buffer(), &js_sys::Array::of1(&arr.buffer()));
            *load += 1;
        }

        pub fn take(&mut self) -> Option<Vec<u8>> {
            let got = self.done.borrow_mut().pop_front()?;
            // Le resultat ne dit pas de quel fil il vient : on decompte le plus charge.
            if let Some(w) = self.workers.iter_mut().max_by_key(|w| w.1) {
                w.1 = w.1.saturating_sub(1);
            }
            Some(got)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Un travail passe en octets et revient maille a l'identique (le chemin des Web Workers).
    #[test]
    fn travail_et_maillage_en_octets() {
        let mut chunks = HashMap::new();
        for dz in -1..=1 {
            for dx in -1..=1 {
                chunks.insert((dx, dz), Arc::new(shared::gen::generate(0, shared::gen::Seed::current(5), dx, dz)));
            }
        }
        let job = Job { key: (0, 0), epoch: 7, chunks, tint: Some((shared::gen::Seed::current(5), (0, 0))) };
        let direct = build(&job).expect("maillage");
        let done = mesh_from(&mesh_job(&job_bytes(&job))).expect("relu");
        assert_eq!((done.key, done.epoch), ((0, 0), 7));
        let m = done.mesh.expect("maillage relu");
        assert_eq!((m.oi, m.oc, m.oi2, m.ti, m.light, m.marks, m.links), (direct.oi.clone(), direct.oc.clone(), direct.oi2.clone(), direct.ti.clone(), direct.light.clone(), direct.marks, direct.links));
        assert_eq!(bytemuck::cast_slice::<_, u8>(&m.ov), bytemuck::cast_slice::<_, u8>(&direct.ov));
    }
}

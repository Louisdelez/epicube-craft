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
use std::sync::{Arc, Mutex};

type Key = (i32, i32);

struct Job {
    key: Key,
    epoch: u32,
    /// Le chunk et ceux de ses huit voisins qui sont charges.
    chunks: HashMap<Key, Arc<Chunk>>,
    /// A la surface : la graine et le chunk dans le monde, pour les teintes des pays.
    tint: Option<(shared::gen::Seed, Key)>,
    /// La lumiere gardee des neuf chunks (n° 85) : elle n'est alors pas recalculee.
    lights: Option<[Arc<crate::lumiere::Light>; 9]>,
}

/// Le maillage d'un travail, avec les teintes de ses pays.
fn build(job: &Job) -> Option<MeshData> {
    let tints = job.tint.map(|(seed, w)| mesh::Tints::new(seed, w.0, w.1));
    let lights: Option<[&crate::lumiere::Light; 9]> = job.lights.as_ref().map(|l| std::array::from_fn(|k| &*l[k]));
    let mut m = mesh::mesh_sections(&job.chunks, job.key.0, job.key.1, tints.as_ref(), lights, mesh::ALL_SECTIONS)?;
    // Pret pour la carte (sommets compacts) ici, plutot que sur le fil de l'image.
    m.packed = Some(crate::gfx::pack(&m, job.key.0 as f32 * 16.0, job.key.1 as f32 * 16.0));
    Some(m)
}

pub struct Done {
    pub key: Key,
    pub epoch: u32,
    pub mesh: Option<MeshData>,
}

type Queue = Arc<Mutex<VecDeque<Job>>>;

pub struct Mesher {
    queue: Queue,
    tx: Sender<Done>,
    rx: Receiver<Done>,
    flying: HashSet<Key>,
    threads: usize,
}

impl Mesher {
    pub fn new() -> Mesher {
        // n° 100 : les fils de la reserve commune (`shared::fils`), en tete des urgences ; la file reste ici (pour
        // retirer un chunk decharge, faire passer un bloc change devant) : chaque travail confie prend le premier
        // de la file.
        let (tx, rx): (Sender<Done>, Receiver<Done>) = mpsc::channel();
        Mesher {
            queue: Arc::new(Mutex::new(VecDeque::new())),
            tx,
            rx,
            flying: HashSet::new(),
            threads: shared::fils::reserve_fils().clamp(1, 8),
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
    pub fn submit(&mut self, key: Key, epoch: u32, world: &HashMap<Key, Arc<Chunk>>, urgent: bool, tint: Option<(shared::gen::Seed, Key)>, lights: Option<[Arc<crate::lumiere::Light>; 9]>) {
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
        let job = Job { key, epoch, chunks, tint, lights };
        if let Ok(mut q) = self.queue.lock() {
            if urgent {
                q.push_front(job);
            } else {
                q.push_back(job);
            }
            self.flying.insert(key);
        }
        let (queue, tx) = (self.queue.clone(), self.tx.clone());
        let ticket = move || {
            // Le premier de la file : un chunk retire entre-temps (`cancel`) laisse la file plus courte.
            let job = queue.lock().ok().and_then(|mut q| q.pop_front());
            if let Some(job) = job {
                let mesh = build(&job);
                let _ = tx.send(Done { key: job.key, epoch: job.epoch, mesh });
            }
        };
        let u = shared::fils::Urgence::Urgent;
        let given = if urgent { shared::fils::confier_devant(u, ticket.clone()) } else { shared::fils::confier(u, ticket.clone()) };
        // Sans fils (le web) : maille tout de suite.
        if !given {
            ticket();
        }
    }

    /// n° 96 : un chunk decharge (ou un monde quitte) n'est plus a mailler : ses travaux encore en file sont retires
    /// avant qu'un fil ne s'en charge. Ceux deja pris finissent et sont jetes a leur arrivee.
    pub fn cancel(&mut self, keep: impl Fn(Key) -> bool) {
        if let Ok(mut q) = self.queue.lock() {
            let flying = &mut self.flying;
            q.retain(|j| {
                let k = keep(j.key);
                if !k {
                    flying.remove(&j.key);
                }
                k
            });
        }
    }

    /// Un maillage termine, s'il y en a un. Le canal ne fait jamais attendre (n° 98) : il est sans verrou depuis
    /// Rust 1.67, et `try_recv` rend la main tout de suite.
    pub fn poll(&mut self) -> Option<Done> {
        let done = self.rx.try_recv().ok()?;
        self.flying.remove(&done.key);
        Some(done)
    }
}

//! n° 120 de l'audit Horizon : le reglage « Tick partage » (non, auto, oui) et les fils qui aident le tick.
//!
//! Comme chez Horizon (`parallel.rs`) : une seule reserve de fils, creee la premiere fois qu'un tick partage son
//! travail, et non des fils lances a chaque tick ; le partage se decide entre deux ticks, jamais pendant. Le resultat
//! d'un tick ne depend pas du partage : chaque part donne la meme chose sur un fil ou sur plusieurs (voir `tour`).
//!
//! En auto, le tick se partage quand il est lourd (25 ms de mediane sur 100 ticks, deux fenetres de suite) et ne le
//! reste que si cela l'accelere (5 % au moins) ; il revient a un fil quand il retombe sous 10 ms. Un essai qui n'a
//! pas aide se retente apres 5 minutes, puis toutes les 20 minutes. Moins de 4 fils sur la machine : jamais.
//! `EPICUBE_TICK_PARTAGE` (0, 1) passe avant le reglage.
use std::sync::atomic::{AtomicU8, Ordering};
use std::sync::{Arc, Condvar, Mutex, OnceLock, PoisonError};

pub const NON: u8 = 0;
pub const AUTO: u8 = 1;
pub const OUI: u8 = 2;

/// Le reglage, tel que le jeu l'a donne ; non tant qu'il ne l'a pas fait (un serveur seul ne le fait jamais).
static REGLAGE: AtomicU8 = AtomicU8::new(NON);
/// Si le prochain tick partage son travail.
static PARTAGE: AtomicU8 = AtomicU8::new(0);
static ETAT: Mutex<Auto> = Mutex::new(Auto::new());

fn force() -> Option<bool> {
    static F: OnceLock<Option<bool>> = OnceLock::new();
    *F.get_or_init(|| match std::env::var("EPICUBE_TICK_PARTAGE").as_deref() {
        Ok("0" | "non" | "off") => Some(false),
        Ok("1" | "oui" | "on") => Some(true),
        _ => None,
    })
}

/// Le reglage du jeu : oui et non valent des le tick suivant, auto recommence a observer.
pub fn regler(r: u8) {
    if REGLAGE.swap(r, Ordering::Relaxed) != r {
        *ETAT.lock().unwrap_or_else(PoisonError::into_inner) = Auto::new();
        PARTAGE.store(u8::from(r == OUI), Ordering::Relaxed);
    }
}

/// Ce tick partage-t-il son travail ?
pub fn partage() -> bool {
    force().unwrap_or_else(|| PARTAGE.load(Ordering::Relaxed) != 0)
}

/// Les fils de la machine (8 au plus) : le tick n'en prend pas plus.
pub fn fils() -> usize {
    std::thread::available_parallelism().map_or(1, usize::from).clamp(1, 8)
}

/// Apres un tick de `ms` millisecondes : decide si le suivant se partage (seul auto a quelque chose a decider).
pub fn apres_tick(ms: f32) {
    if force().is_some() || REGLAGE.load(Ordering::Relaxed) != AUTO {
        return;
    }
    let mut a = ETAT.lock().unwrap_or_else(PoisonError::into_inner);
    let was = a.shared;
    let now = a.after_tick(ms, fils());
    if now != was {
        let m = a.last_median;
        if now {
            eprintln!("le tick prend {m:.1} ms : il se partage entre plusieurs fils");
        } else {
            eprintln!("le tick prend {m:.1} ms : il revient a un seul fil");
        }
        PARTAGE.store(u8::from(now), Ordering::Relaxed);
    }
}

const WINDOW: usize = 100;
const HEAVY_MS: f32 = 25.0;
const LIGHT_MS: f32 = 10.0;
const KEEP_BELOW: f32 = 0.95;
const STREAK: u8 = 2;
const SETTLE: u8 = 1;
const RETRY_AFTER: [u64; 2] = [5 * 60 * 20, 20 * 60 * 20];
const MIN_THREADS: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    Watching,
    Trial,
    Kept,
}

struct Auto {
    window: Vec<f32>,
    shared: bool,
    state: State,
    streak: u8,
    before: f32,
    settling: u8,
    ticks: u64,
    retry_at: u64,
    rejected: usize,
    last_median: f32,
}

impl Auto {
    const fn new() -> Self {
        Auto { window: Vec::new(), shared: false, state: State::Watching, streak: 0, before: 0.0, settling: 0, ticks: 0, retry_at: 0, rejected: 0, last_median: 0.0 }
    }

    /// Un tick de plus ; au bout d'une fenetre, le verdict. Renvoie si le tick suivant se partage.
    fn after_tick(&mut self, ms: f32, threads: usize) -> bool {
        self.ticks += 1;
        self.window.push(ms);
        if self.window.len() < WINDOW {
            return self.shared;
        }
        let mut w = std::mem::take(&mut self.window);
        w.sort_by(f32::total_cmp);
        let median = w[w.len() / 2];
        self.last_median = median;
        if self.settling > 0 {
            self.settling -= 1;
            return self.shared;
        }
        match self.state {
            State::Watching => {
                self.streak = if median >= HEAVY_MS { self.streak + 1 } else { 0 };
                if self.streak >= STREAK && threads >= MIN_THREADS && self.ticks >= self.retry_at {
                    self.state = State::Trial;
                    self.before = median;
                    self.shared = true;
                    self.settling = SETTLE;
                    self.streak = 0;
                }
            }
            State::Trial => {
                if median < self.before * KEEP_BELOW {
                    self.state = State::Kept;
                } else {
                    self.state = State::Watching;
                    self.shared = false;
                    self.settling = SETTLE;
                    self.retry_at = self.ticks + RETRY_AFTER[self.rejected.min(1)];
                    self.rejected += 1;
                }
            }
            State::Kept => {
                self.streak = if median < LIGHT_MS { self.streak + 1 } else { 0 };
                if self.streak >= STREAK {
                    self.state = State::Watching;
                    self.shared = false;
                    self.settling = SETTLE;
                    self.streak = 0;
                }
            }
        }
        self.shared
    }
}

type Job = Box<dyn FnOnce() + Send + 'static>;

/// La reserve de fils : chacun attend sa tache.
struct Reserve {
    envoi: Vec<std::sync::mpsc::Sender<Job>>,
}

fn reserve() -> &'static Mutex<Reserve> {
    static R: OnceLock<Mutex<Reserve>> = OnceLock::new();
    R.get_or_init(|| {
        let envoi = (1..fils())
            .map(|k| {
                let (tx, rx) = std::sync::mpsc::channel::<Job>();
                std::thread::Builder::new()
                    .name(format!("tick-{k}"))
                    .spawn(move || {
                        while let Ok(job) = rx.recv() {
                            job();
                        }
                    })
                    .expect("un fil du tick");
                tx
            })
            .collect();
        Mutex::new(Reserve { envoi })
    })
}

/// Fait les taches, la premiere sur ce fil, les autres sur les fils de la reserve, et attend qu'elles soient toutes
/// finies ; la panique d'une tache reprend ici.
pub fn faire<'a>(taches: Vec<Box<dyn FnOnce() + Send + 'a>>) {
    let mut taches = taches.into_iter();
    let Some(mienne) = taches.next() else { return };
    let reste: Vec<_> = taches.collect();
    if reste.is_empty() {
        mienne();
        return;
    }
    let r = reserve().lock().unwrap_or_else(PoisonError::into_inner);
    let fin = Arc::new((Mutex::new((reste.len(), None::<Box<dyn std::any::Any + Send>>)), Condvar::new()));
    for (k, t) in reste.into_iter().enumerate() {
        let fin = fin.clone();
        let job: Box<dyn FnOnce() + Send + 'a> = Box::new(move || {
            let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(t));
            let (m, c) = &*fin;
            let mut g = m.lock().unwrap_or_else(PoisonError::into_inner);
            g.0 -= 1;
            if let Err(e) = r {
                g.1.get_or_insert(e);
            }
            c.notify_all();
        });
        // SAFETY : `faire` ne rend la main qu'une fois chaque tache finie (le compte a zero, attendu plus bas, meme si
        // une tache ou celle de ce fil panique) : ce que la tache emprunte pour 'a vit jusque-la.
        let job: Job = unsafe { std::mem::transmute::<Box<dyn FnOnce() + Send + 'a>, Job>(job) };
        let tx = &r.envoi[k % r.envoi.len()];
        if let Err(e) = tx.send(job) {
            // Le fil n'est plus la : la tache se fait ici.
            (e.0)();
        }
    }
    let moi = std::panic::catch_unwind(std::panic::AssertUnwindSafe(mienne));
    let (m, c) = &*fin;
    let mut g = m.lock().unwrap_or_else(PoisonError::into_inner);
    while g.0 > 0 {
        g = c.wait(g).unwrap_or_else(PoisonError::into_inner);
    }
    let err = g.1.take();
    drop(g);
    drop(r);
    if let Err(e) = moi {
        std::panic::resume_unwind(e);
    }
    if let Some(e) = err {
        std::panic::resume_unwind(e);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_partage_le_tick_lourd_et_le_garde_s_il_aide() {
        let mut a = Auto::new();
        for _ in 0..2 * WINDOW - 1 {
            assert!(!a.after_tick(30.0, 8));
        }
        assert!(a.after_tick(30.0, 8), "deux fenetres lourdes : l'essai");
        for _ in 0..2 * WINDOW {
            a.after_tick(20.0, 8);
        }
        assert_eq!(a.state, State::Kept, "plus rapide : garde");
        for _ in 0..2 * WINDOW {
            a.after_tick(5.0, 8);
        }
        assert!(!a.shared, "redevenu leger : un seul fil");
        let mut b = Auto::new();
        for _ in 0..4 * WINDOW {
            b.after_tick(30.0, 8);
        }
        assert!(!b.shared && b.retry_at > b.ticks, "l'essai n'a pas aide : on attend avant le suivant");
        let mut c = Auto::new();
        for _ in 0..4 * WINDOW {
            c.after_tick(30.0, 2);
        }
        assert!(!c.shared, "trop peu de fils");
    }

    #[test]
    fn faire_attend_chaque_tache() {
        let mut v = vec![0u32; 6];
        let taches: Vec<Box<dyn FnOnce() + Send + '_>> = v.iter_mut().enumerate().map(|(i, x)| Box::new(move || *x = i as u32 * 2) as Box<dyn FnOnce() + Send + '_>).collect();
        faire(taches);
        assert_eq!(v, vec![0, 2, 4, 6, 8, 10]);
    }
}

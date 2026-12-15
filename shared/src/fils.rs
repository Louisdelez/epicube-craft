//! Les fils et les coeurs, comme Horizon (n° 100 a 103 de l'audit du 13/12) :
//! - les fils de travail ne vont que sur les coeurs rapides : sur un processeur hybride (Apple M, Intel 12e
//!   generation et suivantes, puces ARM big.LITTLE), un maillage confie a un coeur lent retardait l'image
//!   (pire image 20 -> 7 ms sur un M4 chez Horizon) ;
//! - le fil de l'image et celui du serveur passent devant (macOS : QoS interactive ; Windows : au-dessus de la
//!   normale) : une image qui perdait son coeur attendait 10 a 200 ms ;
//! - les fils d'aide (generation, maillage, ecriture) passent derriere.

/// Le nombre de coeurs logiques rapides : tous ceux de la machine si le processeur n'est pas hybride.
pub fn rapides() -> usize {
    let all = std::thread::available_parallelism().map_or(2, |n| n.get());
    os::fast().filter(|&n| n > 0 && n <= all).unwrap_or(all)
}

/// Combien de fils d'aide pour une tache de fond : les coeurs rapides moins `garde` (laisses au jeu), entre 1 et
/// `max`.
pub fn aides(garde: usize, max: usize) -> usize {
    rapides().saturating_sub(garde).clamp(1, max.max(1))
}

/// n° 83 de l'audit : ce qui est lourd a liberer (des centaines de chunks quittes d'un coup, a la teleportation)
/// est libere par un fil a part, pas par celui de l'image (15 a 20 ms d'a-coup chez Horizon).
pub fn jeter<T: Send + 'static>(x: T) {
    use std::sync::mpsc::{channel, Sender};
    use std::sync::{Mutex, OnceLock};
    type Trash = Box<dyn Send>;
    static FIL: OnceLock<Option<Mutex<Sender<Trash>>>> = OnceLock::new();
    let fil = FIL.get_or_init(|| {
        let (tx, rx) = channel::<Trash>();
        std::thread::Builder::new()
            .name("liberation".into())
            .spawn(move || {
                priorite_basse();
                while let Ok(x) = rx.recv() {
                    drop(x);
                }
            })
            .ok()
            .map(|_| Mutex::new(tx))
    });
    // Sans fil (sur le web), ou s'il est arrete, c'est libere ici.
    if let Some(Ok(tx)) = fil.as_ref().map(|m| m.lock()) {
        let _ = tx.send(Box::new(x));
    }
}

/// L'urgence d'un travail confie a la reserve (`confier`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Urgence {
    /// Ce que le joueur attend tout de suite : le maillage d'un chunk (un bloc change passe meme devant).
    Urgent = 0,
    /// Ce qui arrive bientot : la generation des chunks demandes.
    Proche = 1,
    /// Ce qui peut attendre : le terrain lointain, l'ecriture des sauvegardes. Il ne prend jamais tous les fils.
    Lointain = 2,
}

type Travail = Box<dyn FnOnce() + Send>;

struct Reserve {
    /// Les trois files, de la plus urgente a la moins urgente ; et combien de fils font un travail lointain.
    files: std::sync::Mutex<([std::collections::VecDeque<Travail>; 3], usize)>,
    reveil: std::sync::Condvar,
    fils: std::sync::atomic::AtomicUsize,
}

/// n° 100 et 104 de l'audit Horizon : une seule reserve de fils pour tout le programme (generation, maillage,
/// terrain lointain, ecriture), sur les coeurs rapides, en priorite basse ; avant, chacun avait ses fils (17 sur un
/// processeur de 16), qui se disputaient les coeurs. En solo, le serveur et la fenetre la partagent : les fils que
/// la generation n'occupe pas maillent, et inversement.
fn reserve() -> &'static Reserve {
    use std::sync::{Arc, OnceLock};
    static RESERVE: OnceLock<Arc<Reserve>> = OnceLock::new();
    RESERVE.get_or_init(|| {
        let n = aides(2, 16);
        let r = Arc::new(Reserve { files: std::sync::Mutex::new((Default::default(), 0)), reveil: std::sync::Condvar::new(), fils: std::sync::atomic::AtomicUsize::new(0) });
        let mut ok = 0;
        for i in 0..n {
            let r = r.clone();
            let lance = std::thread::Builder::new().name(format!("reserve-{i}")).spawn(move || {
                priorite_basse();
                // n° 107 : le fil a travaille depuis qu'il a rendu sa memoire libre.
                let mut sale = false;
                loop {
                    let (travail, loin) = {
                        let mut f = r.files.lock().unwrap_or_else(|e| e.into_inner());
                        loop {
                            // n° 77 : en mode batterie, la moitie des fils seulement travaille.
                            if i >= ACTIFS.load(std::sync::atomic::Ordering::Relaxed) {
                                f = r.reveil.wait(f).unwrap_or_else(|e| e.into_inner());
                                continue;
                            }
                            if let Some(t) = f.0[0].pop_front().or_else(|| f.0[1].pop_front()) {
                                break (t, false);
                            }
                            // Le lointain laisse toujours un fil libre pour ce qui presse (sauf s'il n'y en a qu'un).
                            if f.1 + 1 < r.fils.load(std::sync::atomic::Ordering::Relaxed).max(2) {
                                if let Some(t) = f.0[2].pop_front() {
                                    f.1 += 1;
                                    break (t, true);
                                }
                            }
                            // n° 107 de l'audit Horizon : au repos depuis 5 s, le fil rend la memoire libre qu'il garde.
                            if sale {
                                let (g, fin) = r.reveil.wait_timeout(f, std::time::Duration::from_secs(5)).unwrap_or_else(|e| e.into_inner());
                                f = g;
                                if fin.timed_out() {
                                    drop(f);
                                    crate::memoire::rendre_fil();
                                    sale = false;
                                    f = r.files.lock().unwrap_or_else(|e| e.into_inner());
                                }
                            } else {
                                f = r.reveil.wait(f).unwrap_or_else(|e| e.into_inner());
                            }
                        }
                    };
                    sale = true;
                    // Un travail qui panique ne tue pas le fil.
                    let _ = std::panic::catch_unwind(std::panic::AssertUnwindSafe(travail));
                    if loin {
                        let mut f = r.files.lock().unwrap_or_else(|e| e.into_inner());
                        f.1 -= 1;
                        if !f.0[2].is_empty() {
                            reveiller(&r.reveil);
                        }
                    }
                }
            });
            ok += lance.is_ok() as usize;
        }
        // Le nombre de fils lances (zero sur le web).
        r.fils.store(ok, std::sync::atomic::Ordering::Relaxed);
        r
    })
}

/// Reveille un fil pour un travail ; en mode batterie, tous (celui qui serait reveille pourrait etre au repos).
fn reveiller(c: &std::sync::Condvar) {
    if ACTIFS.load(std::sync::atomic::Ordering::Relaxed) == usize::MAX {
        c.notify_one();
    } else {
        c.notify_all();
    }
}

/// n° 77 : les fils de la reserve qui travaillent (les autres attendent) : tous, ou la moitie en mode batterie.
static ACTIFS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(usize::MAX);

/// n° 77 de l'audit Horizon : le mode batterie : la moitie des fils de la reserve (au moins un) ; sinon tous.
pub fn batterie(on: bool) {
    let r = reserve();
    let n = r.fils.load(std::sync::atomic::Ordering::Relaxed);
    ACTIFS.store(if on { (n / 2).max(1) } else { usize::MAX }, std::sync::atomic::Ordering::Relaxed);
    // Sous le verrou : un fil qui allait attendre voit la nouvelle limite, ou est reveille.
    drop(r.files.lock().unwrap_or_else(|e| e.into_inner()));
    r.reveil.notify_all();
}

/// Combien de fils a la reserve (zero : pas de fils, sur le web).
pub fn reserve_fils() -> usize {
    reserve().fils.load(std::sync::atomic::Ordering::Relaxed)
}

/// Confie un travail a la reserve. Faux s'il n'y a pas de fils (le web) : a l'appelant de le faire lui-meme.
pub fn confier(u: Urgence, travail: impl FnOnce() + Send + 'static) -> bool {
    confier_box(u, Box::new(travail), false)
}

/// Comme `confier`, en tete de sa file (un bloc vient de changer).
pub fn confier_devant(u: Urgence, travail: impl FnOnce() + Send + 'static) -> bool {
    confier_box(u, Box::new(travail), true)
}

fn confier_box(u: Urgence, travail: Travail, devant: bool) -> bool {
    let r = reserve();
    if r.fils.load(std::sync::atomic::Ordering::Relaxed) == 0 {
        return false;
    }
    let mut f = r.files.lock().unwrap_or_else(|e| e.into_inner());
    if devant {
        f.0[u as usize].push_front(travail);
    } else {
        f.0[u as usize].push_back(travail);
    }
    drop(f);
    reveiller(&r.reveil);
    true
}

/// Le fil courant passe devant les autres : celui de l'image, celui du serveur.
pub fn priorite_haute() {
    os::set(Priorite::Haute);
}

/// Le fil courant passe derriere : generation, maillage, ecriture, compression.
pub fn priorite_basse() {
    os::set(Priorite::Basse);
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Priorite {
    Haute,
    Basse,
}

#[cfg(target_os = "macos")]
mod os {
    use super::Priorite;

    extern "C" {
        fn pthread_set_qos_class_self_np(qos: u32, relative: i32) -> i32;
        fn sysctlbyname(name: *const std::ffi::c_char, old: *mut std::ffi::c_void, oldlen: *mut usize, new: *mut std::ffi::c_void, newlen: usize) -> i32;
    }

    fn sysctl(name: &std::ffi::CStr) -> Option<i32> {
        let mut v: i32 = 0;
        let mut len = std::mem::size_of::<i32>();
        // SAFETY : `name` est une chaine C valide, `v` est un entier de la taille annoncee.
        let r = unsafe { sysctlbyname(name.as_ptr(), &mut v as *mut i32 as *mut _, &mut len, std::ptr::null_mut(), 0) };
        (r == 0).then_some(v)
    }

    /// Les coeurs « performance » (niveau 0) des puces Apple ; rien sur un processeur d'un seul niveau.
    pub(super) fn fast() -> Option<usize> {
        if sysctl(c"hw.nperflevels")? < 2 {
            return None;
        }
        sysctl(c"hw.perflevel0.logicalcpu").map(|n| n as usize)
    }

    pub(super) fn set(p: Priorite) {
        // QOS_CLASS_USER_INTERACTIVE = 0x21 ; QOS_CLASS_USER_INITIATED = 0x19 (et non UTILITY, que macOS envoie sur
        // les coeurs lents).
        let qos = match p {
            Priorite::Haute => 0x21,
            Priorite::Basse => 0x19,
        };
        // SAFETY : appel systeme sans pointeur, sur le fil courant.
        unsafe {
            pthread_set_qos_class_self_np(qos, 0);
        }
    }
}

#[cfg(windows)]
mod os {
    use super::Priorite;

    #[link(name = "kernel32")]
    extern "system" {
        fn GetCurrentThread() -> isize;
        fn SetThreadPriority(thread: isize, priority: i32) -> i32;
    }

    /// Windows ne dit pas simplement quels coeurs sont rapides : le planificateur de Windows 11 range deja les
    /// fils de basse priorite sur les coeurs lents d'un Intel hybride, ce qui suffit ici.
    pub(super) fn fast() -> Option<usize> {
        None
    }

    pub(super) fn set(p: Priorite) {
        // THREAD_PRIORITY_ABOVE_NORMAL = 1 ; THREAD_PRIORITY_BELOW_NORMAL = -1.
        let level = match p {
            Priorite::Haute => 1,
            Priorite::Basse => -1,
        };
        // SAFETY : GetCurrentThread rend un pseudo-handle du fil courant, toujours valide.
        unsafe {
            SetThreadPriority(GetCurrentThread(), level);
        }
    }
}

#[cfg(target_os = "linux")]
mod os {
    use super::Priorite;

    /// Intel hybride : le noyau liste les coeurs rapides dans /sys/devices/cpu_core/cpus. ARM big.LITTLE : les
    /// coeurs dont la frequence maximale est la plus haute.
    pub(super) fn fast() -> Option<usize> {
        if let Ok(list) = std::fs::read_to_string("/sys/devices/cpu_core/cpus") {
            return count_list(list.trim());
        }
        let mut freqs = Vec::new();
        for i in 0..1024 {
            let Ok(f) = std::fs::read_to_string(format!("/sys/devices/system/cpu/cpu{i}/cpufreq/cpuinfo_max_freq")) else { break };
            freqs.push(f.trim().parse::<u64>().ok()?);
        }
        let max = *freqs.iter().max()?;
        let n = freqs.iter().filter(|&&f| f == max).count();
        (n < freqs.len()).then_some(n)
    }

    /// « 0-7,16-19 » -> 12.
    pub(super) fn count_list(s: &str) -> Option<usize> {
        let mut n = 0;
        for part in s.split(',').filter(|p| !p.is_empty()) {
            n += match part.split_once('-') {
                Some((a, b)) => b.parse::<usize>().ok()?.checked_sub(a.parse::<usize>().ok()?)? + 1,
                None => {
                    part.parse::<usize>().ok()?;
                    1
                }
            };
        }
        Some(n)
    }

    extern "C" {
        fn setpriority(which: i32, who: u32, prio: i32) -> i32;
        fn syscall(n: i64, ...) -> i64;
    }

    pub(super) fn set(p: Priorite) {
        // Monter au-dessus de la normale demande des droits que le jeu n'a pas : seul le fil d'aide descend (nice 5,
        // pour ce fil seul : sous Linux, `setpriority` sur un identifiant de fil ne touche que lui).
        if p == Priorite::Basse {
            // SAFETY : gettid (186 sur x86_64, 178 sur aarch64) sans argument ; setpriority sur ce fil.
            unsafe {
                let tid = syscall(if cfg!(target_arch = "aarch64") { 178 } else { 186 });
                if tid > 0 {
                    setpriority(0, tid as u32, 5);
                }
            }
        }
    }
}

#[cfg(not(any(target_os = "macos", windows, target_os = "linux")))]
mod os {
    use super::Priorite;
    pub(super) fn fast() -> Option<usize> {
        None
    }
    pub(super) fn set(_: Priorite) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn helpers_stay_in_bounds() {
        let r = rapides();
        assert!(r >= 1 && r <= std::thread::available_parallelism().map_or(2, |n| n.get()));
        assert!((1..=6).contains(&aides(2, 6)));
        assert_eq!(aides(10_000, 6), 1);
        // Sans effet visible, mais ne doit pas planter.
        priorite_basse();
        priorite_haute();
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn cpu_lists() {
        assert_eq!(os::count_list("0-7,16-19"), Some(12));
        assert_eq!(os::count_list("3"), Some(1));
    }
}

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

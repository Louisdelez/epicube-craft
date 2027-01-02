//! Le script d'un mod, d'un plugin ou d'une extension : un module WebAssembly, ecrit en Go (le kit `kit-go`) ou,
//! pour un mod, en Rust (le kit `modkit`). Il tourne dans un bac a sable et parle au jeu par des fonctions
//! numerotees (voir `epicube_mod::op`), avec les memes valeurs quel que soit son langage.
//!
//! Un module Go demande en plus quelques fonctions du systeme (WASI) : l'heure, le hasard, l'ecriture sur la
//! sortie. Le jeu les fournit lui-meme, fermees : pas de fichiers, pas de reseau, pas de variables d'environnement.
//! Ce que le module ecrit sur sa sortie (fmt.Println) va dans le journal du jeu.
pub use epicube_mod::wire::{decode, encode, Val};
pub use epicube_mod::{kind, op};
use std::rc::Rc;
use std::sync::OnceLock;
use std::time::{Duration, Instant};
use wasmtime::{Caller, Config, Engine, Extern, ExternType, Instance, Linker, Memory, Module, Store, StoreLimits, StoreLimitsBuilder, TypedFunc, UpdateDeadline, Val as WVal, ValType};

/// Les fonctions du jeu, vues d'un script : numero de la fonction, valeurs donnees, valeurs rendues.
pub type Api = Rc<dyn Fn(u32, &[Val]) -> Result<Vec<Val>, String>>;

/// Ou tourne un script : il le demande par `op::SIDE` (un mod Go porte ses deux cotes dans un seul fichier).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Le cote serveur d'un mod.
    Server,
    /// Un plugin : sur le serveur seulement.
    Plugin,
    /// Le cote ecran d'un mod, chez le joueur.
    Client,
    /// Une extension : chez le joueur seulement.
    Extension,
}

impl Side {
    pub fn word(self) -> &'static str {
        match self {
            Side::Server => "serveur",
            Side::Plugin => "plugin",
            Side::Client => "client",
            Side::Extension => "extension",
        }
    }

    fn log_op(self) -> u32 {
        match self {
            Side::Server | Side::Plugin => op::LOG,
            Side::Client | Side::Extension => op::C_LOG,
        }
    }
}

/// Memoire qu'un script peut occuper.
const WASM_MEMORY: usize = 512 << 20;
/// Pas de l'horloge qui interrompt un script trop lent, en millisecondes.
const EPOCH_MS: u64 = 5;
/// Ce qu'un appel peut prendre en plus de son temps, en multiple de ce temps, sur ce que le script a mis de cote.
const BURST: u32 = 4;
/// La part du temps qu'un appel n'a pas pris qui est mise de cote.
const REFILL: u32 = 8;
/// Un appel est coupe a ce multiple de son temps a l'horloge murale, quoi que dise le temps de calcul du fil.
const WALL_FACTOR: u32 = 10;
/// Temps accorde au demarrage d'un script (le moteur de Go, puis la fonction de demarrage du mod).
const INIT_MS: u64 = 3000;
/// Ce que la sortie d'un script garde en attente d'une fin de ligne.
const OUT_MAX: usize = 16 << 10;

struct Ctx {
    api: Api,
    side: Side,
    limits: StoreLimits,
    /// Derniere erreur rendue par une fonction du jeu : c'est elle qui explique l'arret du script.
    last_error: Option<String>,
    /// Le temps de calcul accorde a l'appel en cours, ou il commence (temps du fil, et horloge murale), et le
    /// temps passe a repondre au script (les fonctions du jeu), qui ne lui est pas compte.
    budget: Duration,
    cpu0: Option<Duration>,
    wall0: Instant,
    host: Duration,
    /// Ce que le script a ecrit sur sa sortie, en attente d'une fin de ligne.
    out: Vec<u8>,
    /// Hasard du script (WASI `random_get`).
    rng: u64,
    /// L'erreur que le script a signalee lui-meme (`op::FAIL`) : l'appel en cours a echoue.
    failed: Option<String>,
}

impl Ctx {
    /// Ecrit les lignes completes de la sortie dans le journal (toutes, avec `all`).
    fn flush(&mut self, all: bool) {
        while let Some(i) = self.out.iter().position(|b| *b == b'\n').or((all && !self.out.is_empty()).then_some(self.out.len())) {
            let line: Vec<u8> = self.out.drain(..i).collect();
            if self.out.first() == Some(&b'\n') {
                self.out.remove(0);
            }
            let text = String::from_utf8_lossy(&line).trim_end().to_string();
            if !text.is_empty() {
                let _ = (self.api)(self.side.log_op(), &[Val::Str(text)]);
            }
        }
    }
}

/// Un script : son programme, et l'instance qui tourne.
///
/// Un appel coupe en route (trop long, ou arrete par le moteur) laisse l'instance dans un etat quelconque : un
/// module Go peut avoir ete coupe au milieu de son ramasse-miettes ou d'une ecriture dans une table, avec ses verrous
/// pris. La reutiliser, c'est le voir mourir plus loin (« bad sweepgen », « unlock of unlocked lock », « concurrent
/// map writes »). Elle est donc jetee, et le script repart de zero (une nouvelle instance, son demarrage refait) a
/// l'appel suivant ; apres `RESTART_MAX` reprises sans un appel reussi, il se repose (`rest`) : 15 s, puis le double a
/// chaque fois, jusqu'a 10 min. Un ordinateur un moment trop charge ne coupe donc pas pour toute la partie une
/// extension comme la mini-carte, et un script qui boucle sans fin ne coute presque plus rien.
pub struct Script {
    live: Option<Live>,
    module: Module,
    linker: Linker<Ctx>,
    api: Api,
    side: Side,
    /// Reprises depuis le dernier appel reussi.
    restarts: u32,
    /// Arrete jusque-la (apres `RESTART_MAX` reprises), et combien de fois il s'est deja repose.
    rest_until: Option<Instant>,
    rests: u32,
    /// Pourquoi l'instance a ete jetee.
    broken: String,
    /// Le temps que le script a mis de cote en restant sous son temps, ou il puise pour un appel plus long (au plus
    /// `BURST` fois son temps) : un ramasse-miettes ou une carte a relire de temps en temps ne le coupent pas, un
    /// script toujours trop lent epuise vite sa reserve.
    credit: Duration,
}

/// Une instance du script, prete a recevoir des appels.
struct Live {
    store: Store<Ctx>,
    memory: Memory,
    alloc: TypedFunc<u32, u32>,
    handle: TypedFunc<(u32, u32, u32), u64>,
}

/// Reprises d'un script coupe en route, sans un appel reussi entre elles, avant qu'il se repose.
pub const RESTART_MAX: u32 = 3;

/// Le repos d'un script apres sa `n`-ieme serie de reprises ratees : 15 s, 30 s, 1 min... jusqu'a 10 min.
fn rest(n: u32) -> Duration {
    Duration::from_secs((15u64 << n.min(6)).min(600))
}

/// Le moteur WebAssembly, partage par tous les scripts, et son horloge.
fn engine() -> &'static Engine {
    static ENGINE: OnceLock<Engine> = OnceLock::new();
    ENGINE.get_or_init(|| {
        let mut config = Config::new();
        config.epoch_interruption(true);
        let engine = Engine::new(&config).expect("moteur WebAssembly");
        let clock = engine.clone();
        // Elle suit l'heure : reveillee en retard (une machine chargee), elle rattrape les graduations manquees. Sans cela, un
        // script sans fin gardait la main bien plus longtemps que son temps.
        let _ = std::thread::Builder::new().name("horloge des scripts".into()).spawn(move || {
            let (depart, mut faites) = (Instant::now(), 0);
            loop {
                std::thread::sleep(Duration::from_millis(EPOCH_MS));
                let passees = depart.elapsed().as_millis() as u64 / EPOCH_MS;
                (faites..passees).for_each(|_| clock.increment_epoch());
                faites = passees;
            }
        });
        engine
    })
}

/// L'instant de reference de l'horloge monotone donnee aux scripts.
fn origin() -> Instant {
    static ORIGIN: OnceLock<Instant> = OnceLock::new();
    *ORIGIN.get_or_init(Instant::now)
}

/// Lit des octets dans la memoire du script.
fn read(memory: &Memory, store: impl wasmtime::AsContext, ptr: u32, len: u32) -> Option<Vec<u8>> {
    let data = memory.data(&store);
    data.get(ptr as usize..(ptr as usize).checked_add(len as usize)?).map(|s| s.to_vec())
}

fn memory_of(caller: &mut Caller<'_, Ctx>) -> wasmtime::Result<Memory> {
    caller.get_export("memory").and_then(|e| e.into_memory()).ok_or_else(|| wasmtime::Error::msg("mémoire du script absente"))
}

/// Le temps de calcul du fil qui tourne : ce qu'il a vraiment calcule, sans les moments ou le systeme l'a mis de
/// cote (une image lente, un autre programme). `None` si le systeme ne le dit pas : l'horloge murale le remplace.
#[cfg(any(target_os = "macos", target_os = "ios", target_os = "linux", target_os = "android"))]
fn thread_cpu() -> Option<Duration> {
    #[repr(C)]
    struct Timespec {
        sec: i64,
        nsec: i64,
    }
    unsafe extern "C" {
        fn clock_gettime(clock: i32, out: *mut Timespec) -> i32;
    }
    // CLOCK_THREAD_CPUTIME_ID
    const CLOCK: i32 = if cfg!(any(target_os = "macos", target_os = "ios")) { 16 } else { 3 };
    let mut t = Timespec { sec: 0, nsec: 0 };
    (unsafe { clock_gettime(CLOCK, &mut t) } == 0).then(|| Duration::new(t.sec as u64, t.nsec as u32))
}

/// Windows ne compte le temps des fils qu'a la graduation du systeme (15,6 ms) : on compte ses cycles, convertis
/// d'apres une mesure faite une fois : dix fois une milliseconde, et la plus courte. Un fil mis de cote pendant qu'on le
/// mesure donnerait des cycles trop longs, et tous les scripts de la partie paraitraient trop lents.
#[cfg(windows)]
fn thread_cpu() -> Option<Duration> {
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetCurrentThread() -> isize;
        fn QueryThreadCycleTime(thread: isize, cycles: *mut u64) -> i32;
    }
    fn cycles() -> Option<u64> {
        let mut n = 0u64;
        (unsafe { QueryThreadCycleTime(GetCurrentThread(), &mut n) } != 0).then_some(n)
    }
    static NS_PER_CYCLE: OnceLock<Option<f64>> = OnceLock::new();
    let mesure = || {
        let (c0, t0) = (cycles()?, Instant::now());
        while t0.elapsed() < Duration::from_millis(1) {
            std::hint::spin_loop();
        }
        let n = cycles()?.checked_sub(c0).filter(|n| *n > 0)?;
        Some(t0.elapsed().as_nanos() as f64 / n as f64)
    };
    let k = (*NS_PER_CYCLE.get_or_init(|| (0..10).filter_map(|_| mesure()).reduce(f64::min)))?;
    Some(Duration::from_nanos((cycles()? as f64 * k) as u64))
}

#[cfg(not(any(target_os = "macos", target_os = "ios", target_os = "linux", target_os = "android", windows)))]
fn thread_cpu() -> Option<Duration> {
    None
}

/// Le temps de calcul que l'appel en cours a pris au script, hors travail du jeu.
fn spent(cx: &Ctx) -> Duration {
    let ran = match (cx.cpu0, thread_cpu()) {
        (Some(a), Some(b)) => b.saturating_sub(a),
        _ => cx.wall0.elapsed(),
    };
    ran.saturating_sub(cx.host.min(crate::mods::HOST_MAX))
}

/// Au-dela de ce temps a l'horloge murale (hors travail du jeu), l'appel est coupe meme si son fil a peu calcule :
/// au cas ou le systeme compterait mal.
fn wall_cap(budget: Duration) -> Duration {
    (budget * WALL_FACTOR).max(Duration::from_millis(100))
}

/// L'horloge atteint la limite de l'appel : il continue tant que le script n'a pas calcule tout son temps.
fn deadline(cx: &Ctx) -> wasmtime::Result<UpdateDeadline> {
    let used = spent(cx);
    let wall = cx.wall0.elapsed().saturating_sub(cx.host.min(crate::mods::HOST_MAX));
    if used >= cx.budget || wall >= wall_cap(cx.budget) {
        return Ok(UpdateDeadline::Interrupt);
    }
    Ok(UpdateDeadline::Continue(ticks(cx.budget - used)))
}

/// Les graduations de l'horloge a attendre avant de regarder a nouveau : le temps de calcul ne passe pas plus vite
/// que l'horloge murale.
fn ticks(left: Duration) -> u64 {
    left.as_millis() as u64 / EPOCH_MS + 1
}

/// Met en route l'horloge d'un appel.
fn arm(store: &mut Store<Ctx>, budget: Duration) {
    let cx = store.data_mut();
    (cx.budget, cx.cpu0, cx.wall0, cx.host) = (budget, thread_cpu(), Instant::now(), Duration::ZERO);
    store.set_epoch_deadline(ticks(budget));
}

/// Codes d'erreur WASI.
mod errno {
    pub const OK: i32 = 0;
    pub const BADF: i32 = 8;
    pub const INVAL: i32 = 28;
    pub const NOSYS: i32 = 52;
    pub const NOTCAPABLE: i32 = 76;
}

/// Les fonctions du systeme que le jeu fournit.
const KNOWN: [&str; 10] = ["args_sizes_get", "environ_sizes_get", "args_get", "environ_get", "sched_yield", "proc_exit", "clock_time_get", "random_get", "fd_write", "poll_oneoff"];

/// Les fonctions du systeme (WASI) qu'un module Go demande, fermees. Celles qu'on ne connait pas repondent
/// « pas de telle fonction ».
fn wasi(linker: &mut Linker<Ctx>, module: &Module) -> wasmtime::Result<()> {
    const W: &str = "wasi_snapshot_preview1";
    let put32 = |caller: &mut Caller<'_, Ctx>, at: i32, v: u32| -> wasmtime::Result<()> {
        let m = memory_of(caller)?;
        m.write(caller, at as u32 as usize, &v.to_le_bytes())?;
        Ok(())
    };
    linker.func_wrap(W, "args_sizes_get", move |mut c: Caller<'_, Ctx>, n: i32, size: i32| -> wasmtime::Result<i32> {
        put32(&mut c, n, 0)?;
        put32(&mut c, size, 0)?;
        Ok(errno::OK)
    })?;
    linker.func_wrap(W, "environ_sizes_get", move |mut c: Caller<'_, Ctx>, n: i32, size: i32| -> wasmtime::Result<i32> {
        put32(&mut c, n, 0)?;
        put32(&mut c, size, 0)?;
        Ok(errno::OK)
    })?;
    linker.func_wrap(W, "args_get", |_: Caller<'_, Ctx>, _: i32, _: i32| -> i32 { errno::OK })?;
    linker.func_wrap(W, "environ_get", |_: Caller<'_, Ctx>, _: i32, _: i32| -> i32 { errno::OK })?;
    linker.func_wrap(W, "sched_yield", |_: Caller<'_, Ctx>| -> i32 { errno::OK })?;
    linker.func_wrap(W, "proc_exit", |_: Caller<'_, Ctx>, code: i32| -> wasmtime::Result<()> { Err(wasmtime::Error::msg(format!("le script s'est arrêté (code {code})"))) })?;
    linker.func_wrap(W, "clock_time_get", |mut c: Caller<'_, Ctx>, id: i32, _precision: i64, at: i32| -> wasmtime::Result<i32> {
        let ns: u64 = match id {
            0 => std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos() as u64),
            1..=3 => origin().elapsed().as_nanos() as u64,
            _ => return Ok(errno::INVAL),
        };
        let m = memory_of(&mut c)?;
        m.write(&mut c, at as u32 as usize, &ns.to_le_bytes())?;
        Ok(errno::OK)
    })?;
    linker.func_wrap(W, "random_get", |mut c: Caller<'_, Ctx>, at: i32, len: i32| -> wasmtime::Result<i32> {
        let mut bytes = vec![0u8; len.max(0) as usize];
        let mut x = c.data().rng;
        for b in bytes.iter_mut() {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            *b = (x >> 24) as u8;
        }
        c.data_mut().rng = x;
        let m = memory_of(&mut c)?;
        m.write(&mut c, at as u32 as usize, &bytes)?;
        Ok(errno::OK)
    })?;
    linker.func_wrap(W, "fd_write", |mut c: Caller<'_, Ctx>, fd: i32, iovs: i32, n: i32, written: i32| -> wasmtime::Result<i32> {
        if fd != 1 && fd != 2 {
            return Ok(errno::BADF);
        }
        let m = memory_of(&mut c)?;
        let mut total = 0u32;
        let mut got = Vec::new();
        for i in 0..n.max(0) as u32 {
            let Some(iov) = read(&m, &c, iovs as u32 + i * 8, 8) else { return Ok(errno::INVAL) };
            let (ptr, len) = (u32::from_le_bytes(iov[0..4].try_into().unwrap_or_default()), u32::from_le_bytes(iov[4..8].try_into().unwrap_or_default()));
            let Some(data) = read(&m, &c, ptr, len) else { return Ok(errno::INVAL) };
            total += len;
            got.extend(data);
        }
        let cx = c.data_mut();
        let room = OUT_MAX.saturating_sub(cx.out.len());
        cx.out.extend(got.into_iter().take(room));
        cx.flush(false);
        m.write(&mut c, written as u32 as usize, &total.to_le_bytes())?;
        Ok(errno::OK)
    })?;
    // Attendre (time.Sleep) : le script attend vraiment, par pas de 10 ms au plus ; l'horloge des scripts l'arrete
    // s'il attend plus que son temps.
    linker.func_wrap(W, "poll_oneoff", |mut c: Caller<'_, Ctx>, subs: i32, events: i32, n: i32, count: i32| -> wasmtime::Result<i32> {
        let m = memory_of(&mut c)?;
        let mut wait = Duration::from_millis(10);
        let mut out = Vec::new();
        for i in 0..n.max(0) as u32 {
            let Some(sub) = read(&m, &c, subs as u32 + i * 48, 48) else { return Ok(errno::INVAL) };
            if sub[8] == 0 {
                wait = wait.min(Duration::from_nanos(u64::from_le_bytes(sub[24..32].try_into().unwrap_or_default())));
            }
            let mut ev = [0u8; 32];
            ev[0..8].copy_from_slice(&sub[0..8]);
            ev[10] = sub[8];
            out.extend(ev);
        }
        std::thread::sleep(wait);
        m.write(&mut c, events as u32 as usize, &out)?;
        m.write(&mut c, count as u32 as usize, &n.to_le_bytes())?;
        Ok(errno::OK)
    })?;
    // Le reste (fichiers, reseau...) : refuse.
    for import in module.imports().filter(|i| i.module() == W) {
        let ExternType::Func(ty) = import.ty() else { continue };
        if KNOWN.contains(&import.name()) {
            continue;
        }
        let results: Vec<ValType> = ty.results().collect();
        let ok = matches!(results.as_slice(), [ValType::I32]);
        let name = import.name().to_string();
        // Aucun fichier ouvert (Go cherche au demarrage les dossiers prets a l'emploi : il n'y en a pas), aucun chemin
        // ni reseau permis ; le reste n'existe pas.
        let code = if name.starts_with("fd_") {
            errno::BADF
        } else if name.starts_with("path_") || name.starts_with("sock_") {
            errno::NOTCAPABLE
        } else {
            errno::NOSYS
        };
        linker.func_new(W, import.name(), ty, move |_, _, out| {
            if ok {
                out[0] = WVal::I32(code);
                Ok(())
            } else {
                Err(wasmtime::Error::msg(format!("fonction du système refusée : {name}")))
            }
        })?;
    }
    Ok(())
}

/// Le dossier ou garder les programmes compiles, propre a l'utilisateur.
fn cache_dir() -> Option<std::path::PathBuf> {
    let var = |k: &str| std::env::var_os(k).filter(|v| !v.is_empty()).map(std::path::PathBuf::from);
    let base = if cfg!(windows) {
        var("LOCALAPPDATA")?
    } else if cfg!(target_os = "macos") {
        var("HOME")?.join("Library/Caches")
    } else {
        var("XDG_CACHE_HOME").or_else(|| var("HOME").map(|h| h.join(".cache")))?
    };
    Some(base.join("epicube-craft").join("wasm"))
}

/// Compile un programme, ou le reprend tout compile : en memoire (le meme mod d'une partie a l'autre), sinon sur le
/// disque (le lancement suivant). Compiler un programme Go prend une a deux secondes ; le relire, quelques
/// millisecondes.
/// n° 140 : compile (ou relit du disque) un programme a l'avance, pendant les menus, sans le lancer : son
/// chargement ne fera plus que le trouver en memoire.
pub fn preparer(bytes: &[u8]) {
    let _ = compiled(engine(), bytes);
}

fn compiled(engine: &Engine, bytes: &[u8]) -> Result<Module, String> {
    use sha2::{Digest, Sha256};
    use std::hash::{Hash, Hasher};
    static MEMO: std::sync::Mutex<Vec<([u8; 32], Module)>> = std::sync::Mutex::new(Vec::new());
    let mut h = std::collections::hash_map::DefaultHasher::new();
    engine.precompile_compatibility_hash().hash(&mut h);
    let mut sha = Sha256::new();
    sha.update(h.finish().to_le_bytes());
    sha.update(bytes);
    let key: [u8; 32] = sha.finalize().into();
    if let Some((_, m)) = MEMO.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|(k, _)| *k == key) {
        return Ok(m.clone());
    }
    let file = cache_dir().map(|d| d.join(format!("{}.cwasm", key.iter().map(|b| format!("{b:02x}")).collect::<String>())));
    // SAFETY : le fichier a ete ecrit par ce programme (le meme moteur, `serialize`), dans un dossier propre a
    // l'utilisateur ; wasmtime verifie en plus qu'il vient d'un moteur compatible.
    let kept = file.as_ref().filter(|f| f.exists()).and_then(|f| unsafe { Module::deserialize_file(engine, f) }.ok());
    let module = match kept {
        Some(m) => m,
        None => {
            let m = Module::new(engine, bytes).map_err(|e| format!("WebAssembly illisible : {e}"))?;
            if let (Some(file), Ok(data)) = (&file, m.serialize()) {
                if let Some(dir) = file.parent() {
                    // Trop de programmes gardes (des versions passees) : on repart de rien.
                    if std::fs::read_dir(dir).map(|d| d.count() > 200).unwrap_or(false) {
                        let _ = std::fs::remove_dir_all(dir);
                    }
                    let _ = std::fs::create_dir_all(dir);
                    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
                    if std::fs::write(&tmp, &data).is_ok() && std::fs::rename(&tmp, file).is_err() {
                        let _ = std::fs::remove_file(&tmp);
                    }
                }
            }
            m
        }
    };
    let mut memo = MEMO.lock().unwrap_or_else(|e| e.into_inner());
    if memo.len() >= 64 {
        memo.remove(0);
    }
    memo.push((key, module.clone()));
    Ok(module)
}

impl Script {
    /// Charge un script WebAssembly (Go ou Rust), et appelle sa fonction de demarrage. `side` : ou il tourne.
    pub fn wasm(bytes: &[u8], api: Api, side: Side) -> Result<Script, String> {
        let engine = engine();
        let module = compiled(engine, bytes)?;
        let mut linker: Linker<Ctx> = Linker::new(engine);
        linker
            .func_wrap("epicube", "call", |mut caller: Caller<'_, Ctx>, op: u32, ptr: u32, len: u32| -> wasmtime::Result<u64> {
                let memory = memory_of(&mut caller)?;
                let args = read(&memory, &caller, ptr, len).and_then(|d| decode(&d)).ok_or_else(|| wasmtime::Error::msg("valeurs illisibles"))?;
                // Ou tourne-t-il ? Le jeu le sait seul.
                let answer = if op == op::SIDE {
                    Ok(vec![Val::Str(caller.data().side.word().to_string())])
                } else if op == op::FAIL {
                    let msg = match args.first() {
                        Some(Val::Str(s)) => s.clone(),
                        _ => "erreur".to_string(),
                    };
                    caller.data_mut().failed = Some(msg);
                    return Ok(0);
                } else {
                    let api = caller.data().api.clone();
                    let began = Instant::now();
                    let out = api(op, &args);
                    caller.data_mut().host += began.elapsed();
                    out
                };
                // La reponse commence par 0 (valeurs) ou 1 (message d'erreur).
                let reply = match answer {
                    Ok(vals) if vals.is_empty() => return Ok(0),
                    Ok(vals) => [vec![0u8], encode(&vals)].concat(),
                    Err(e) => {
                        caller.data_mut().last_error = Some(e.clone());
                        [vec![1u8], e.into_bytes()].concat()
                    }
                };
                let alloc = caller.get_export("ec_alloc").and_then(|e| e.into_func()).ok_or_else(|| wasmtime::Error::msg("ec_alloc absent"))?.typed::<u32, u32>(&caller)?;
                let at = alloc.call(&mut caller, reply.len() as u32)?;
                memory.write(&mut caller, at as usize, &reply)?;
                Ok(((at as u64) << 32) | reply.len() as u64)
            })
            .map_err(|e| e.to_string())?;
        wasi(&mut linker, &module).map_err(|e| e.to_string())?;
        let live = start(&module, &linker, api.clone(), side)?;
        Ok(Script { live: Some(live), module, linker, api, side, restarts: 0, rest_until: None, rests: 0, broken: String::new(), credit: Duration::MAX })
    }

    /// Donne au script un evenement ou une commande (`kind`), avec `ms` millisecondes pour repondre.
    pub fn handle(&mut self, kind: u32, args: &[Val], ms: u64) -> Result<Vec<Val>, String> {
        if self.live.is_none() {
            if self.restarts >= RESTART_MAX {
                // Au repos ; le repos fini, une nouvelle serie de reprises.
                if self.rest_until.is_some_and(|t| Instant::now() < t) {
                    return Err(format!("le script est arrêté ({})", self.broken));
                }
                self.restarts = 0;
                self.rest_until = None;
            }
            // Une nouvelle instance : le jeu sait que ses declarations (commandes, blocs...) sont celles du
            // chargement, deja faites (`crate::mods::restarting`).
            self.restarts += 1;
            let again = crate::mods::restarting_during(|| start(&self.module, &self.linker, self.api.clone(), self.side));
            match again {
                Ok(live) => self.live = Some(live),
                Err(e) => {
                    self.restarts = RESTART_MAX;
                    self.broken = format!("il n'a pas pu repartir : {e}");
                    let pause = self.rest_now();
                    return Err(format!("le script est arrêté ({}) ; il réessaiera dans {} s", self.broken, pause.as_secs()));
                }
            }
        }
        let Some(Live { store, memory, alloc, handle }) = self.live.as_mut() else { unreachable!() };
        let data = encode(args);
        // Le temps de l'appel, plus ce que le script a mis de cote (`credit`).
        let budget = Duration::from_millis(ms);
        let allowed = budget + self.credit.min(budget * BURST);
        {
            let cx = store.data_mut();
            cx.last_error = None;
            cx.failed = None;
        }
        crate::mods::host_reset();
        arm(store, allowed);
        // Une erreur du moteur (`Err` ici) coupe l'instance en route ; une reponse illisible la laisse entiere.
        let run = (|| -> wasmtime::Result<Option<Vec<u8>>> {
            let at = alloc.call(&mut *store, data.len() as u32)?;
            memory.write(&mut *store, at as usize, &data)?;
            let packed = handle.call(&mut *store, (kind, at, data.len() as u32))?;
            let (ptr, len) = ((packed >> 32) as u32, packed as u32);
            if len == 0 {
                return Ok(Some(Vec::new()));
            }
            Ok(read(memory, &*store, ptr, len))
        })();
        store.data_mut().flush(true);
        let failed = store.data_mut().failed.take();
        let out = match run {
            Ok(reply) => {
                // Moins que son temps : il en met de cote ; plus : il le prend sur ce qu'il avait mis de cote.
                let used = spent(store.data());
                let had = self.credit.min(budget * BURST);
                self.credit = if used > budget { had.saturating_sub(used - budget) } else { (had + (budget - used) / REFILL).min(budget * BURST) };
                self.restarts = 0;
                self.rests = 0;
                if let Some(e) = failed {
                    return Err(e);
                }
                return match reply {
                    Some(d) if d.is_empty() => Ok(Vec::new()),
                    Some(d) => decode(&d).ok_or_else(|| "réponse illisible".to_string()),
                    None => Err("réponse illisible".to_string()),
                };
            }
            Err(e) => failed.or_else(|| store.data_mut().last_error.take()).unwrap_or_else(|| explain(&e)),
        };
        // L'instance est jetee : elle ne sert plus, quoi qu'elle ait en memoire. La nouvelle aura de nouveau tout son
        // temps de cote (son premier appel refait ce que l'ancienne gardait d'une image a l'autre).
        self.live = None;
        self.credit = Duration::MAX;
        self.broken = out.clone();
        Err(if self.restarts >= RESTART_MAX {
            let pause = self.rest_now();
            format!("{out} ; le script est arrêté après {RESTART_MAX} reprises, il réessaiera dans {} s", pause.as_secs())
        } else {
            format!("{out} ; le script repart de zéro")
        })
    }

    /// Le script se repose (apres `RESTART_MAX` reprises ratees) : combien de temps.
    fn rest_now(&mut self) -> Duration {
        let pause = rest(self.rests);
        self.rests += 1;
        self.rest_until = Some(Instant::now() + pause);
        pause
    }

    /// Le script tourne-t-il encore (ou repartira-t-il au prochain appel) ?
    pub fn alive(&self) -> bool {
        self.live.is_some() || self.restarts < RESTART_MAX
    }
}

/// Lance une instance du script : son moteur (Go), puis sa fonction de demarrage.
fn start(module: &Module, linker: &Linker<Ctx>, api: Api, side: Side) -> Result<Live, String> {
    let engine = engine();
    let limits = StoreLimitsBuilder::new().memory_size(WASM_MEMORY).instances(1).memories(1).tables(4).build();
    let seed = {
        use std::hash::{BuildHasher, Hasher};
        let mut h = std::collections::hash_map::RandomState::new().build_hasher();
        h.write_u64(origin().elapsed().as_nanos() as u64);
        h.finish() | 1
    };
    let ctx = Ctx { api, side, limits, last_error: None, budget: Duration::ZERO, cpu0: None, wall0: Instant::now(), host: Duration::ZERO, out: Vec::new(), rng: seed, failed: None };
    let mut store = Store::new(engine, ctx);
    store.limiter(|c| &mut c.limits);
    store.epoch_deadline_callback(|s| deadline(s.data()));
    arm(&mut store, Duration::from_millis(INIT_MS));
    let fail = |store: &mut Store<Ctx>, e: wasmtime::Error| {
        store.data_mut().flush(true);
        store.data_mut().last_error.take().unwrap_or_else(|| explain(&e))
    };
    let instance: Instance = match linker.instantiate(&mut store, module) {
        Ok(i) => i,
        Err(e) => return Err(format!("le script demande une fonction que le jeu n'a pas : {}", fail(&mut store, e))),
    };
    let memory = instance.get_memory(&mut store, "memory").ok_or("mémoire du script absente")?;
    let missing = |what: &str| format!("{what} absent : le script doit utiliser le kit d'Epicube Craft (Go ou Rust)");
    let alloc = instance.get_typed_func::<u32, u32>(&mut store, "ec_alloc").map_err(|_| missing("ec_alloc"))?;
    let handle = instance.get_typed_func::<(u32, u32, u32), u64>(&mut store, "ec_handle").map_err(|_| missing("ec_handle"))?;
    let init = instance.get_typed_func::<(), ()>(&mut store, "ec_init").map_err(|_| missing("ec_init"))?;
    // Un module Go se met d'abord en route (son moteur, ses `init`).
    if let Some(Extern::Func(start)) = instance.get_export(&mut store, "_initialize") {
        if let Err(e) = start.typed::<(), ()>(&store).and_then(|f| f.call(&mut store, ())) {
            return Err(fail(&mut store, e));
        }
    }
    if let Err(e) = init.call(&mut store, ()) {
        return Err(fail(&mut store, e));
    }
    store.data_mut().flush(true);
    if let Some(e) = store.data_mut().failed.take() {
        return Err(e);
    }
    Ok(Live { store, memory, alloc, handle })
}

/// Une erreur du moteur, sur une ligne.
fn explain(e: &wasmtime::Error) -> String {
    let text = format!("{e:#}");
    if text.contains("interrupt") {
        "le script a mis trop de temps : interrompu".to_string()
    } else if text.contains("unreachable") {
        // Un module Go qui panique s'arrete sur une instruction « unreachable », apres avoir ecrit sa panique.
        "le script s'est arrêté sur une erreur (panic) : voir les lignes au-dessus".to_string()
    } else {
        text.lines().next().unwrap_or("erreur").to_string()
    }
}


#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    /// Une extension Go (images-ping) coupee au hasard de ses appels (y compris en plein ramasse-miettes ou dans
    /// une ecriture de table) : chaque coupure jette l'instance, et l'appel suivant trouve un script sain. Avant,
    /// l'instance coupee resservait et le moteur de Go finissait par mourir (« concurrent map writes », « bad
    /// sweepgen », « unlock of unlocked lock »), tous les appels suivants echouant.
    #[test]
    fn a_go_script_cut_short_starts_again_from_scratch() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../extensions-du-jeu/images-ping/extension.wasm")).unwrap();
        let journal = Rc::new(RefCell::new(Vec::<String>::new()));
        let starts = Rc::new(std::cell::Cell::new(0));
        let (j, n) = (journal.clone(), starts.clone());
        let api: Api = Rc::new(move |code, a: &[Val]| {
            if code == op::C_LOG {
                if let Some(Val::Str(s)) = a.first() {
                    j.borrow_mut().push(s.clone());
                }
                return Ok(Vec::new());
            }
            if code == op::LISTEN {
                n.set(n.get() + 1);
            }
            Ok(vec![Val::Num(42.0)])
        });
        let mut script = Script::wasm(&bytes, api, Side::Extension).unwrap();
        assert_eq!(starts.get(), 1);
        let hud = [Val::Str("hud".into()), Val::Nil, Val::Nil];
        let (mut cuts, mut i) = (0, 0);
        while cuts < 40 && i < 20_000 {
            i += 1;
            // Un appel sans temps : coupe a la prochaine graduation de l'horloge, la ou il en est.
            if let Err(e) = script.handle(kind::EVENT, &hud, 0) {
                assert!(e.contains("interrompu") && e.contains("repart"), "{e}");
                cuts += 1;
            }
            // Le suivant, avec tout son temps, reussit toujours.
            script.handle(kind::EVENT, &hud, 2000).unwrap_or_else(|e| panic!("après {cuts} coupures : {e} ; {:?}", journal.borrow()));
        }
        assert!(cuts > 0, "aucune coupure en {i} appels");
        assert_eq!(starts.get(), 1 + cuts, "une reprise par coupure");
        assert!(journal.borrow().is_empty(), "{:?}", journal.borrow());
        assert!(script.alive());
    }

    /// Un script coupe a chaque appel (une boucle sans fin) reprend `RESTART_MAX` fois, puis se repose : il ne coute
    /// plus rien au jeu ; le repos fini, il reessaie, et se repose ensuite deux fois plus longtemps.
    #[test]
    fn a_script_cut_every_time_stops() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../essais-go/essai/mod.wasm")).unwrap();
        let starts = Rc::new(std::cell::Cell::new(0));
        let n = starts.clone();
        let api: Api = Rc::new(move |code, a: &[Val]| match code {
            // Le role « boucle » : un tick qui ne rend jamais la main.
            op::CONFIG => Ok(vec![Val::Str("boucle".into())]),
            op::COMMAND => {
                n.set(n.get() + 1);
                Ok(a[..1].to_vec())
            }
            _ => Ok(Vec::new()),
        });
        let mut script = Script::wasm(&bytes, api, Side::Server).unwrap();
        let tick = [Val::Str("tick".into()), Val::Nil, Val::Nil];
        for i in 0..RESTART_MAX {
            let e = script.handle(kind::EVENT, &tick, 10).unwrap_err();
            assert!(e.contains("interrompu") && e.contains("repart"), "{i} : {e}");
            assert!(script.alive());
        }
        let e = script.handle(kind::EVENT, &tick, 10).unwrap_err();
        assert!(e.contains("arrêté après"), "{e}");
        assert!(!script.alive());
        assert_eq!(starts.get(), 1 + RESTART_MAX);
        // Arrete, il ne tourne plus du tout.
        let began = Instant::now();
        let e = script.handle(kind::EVENT, &tick, 1000).unwrap_err();
        assert!(e.contains("le script est arrêté") && began.elapsed() < Duration::from_millis(500), "{e}");
        assert_eq!(starts.get(), 1 + RESTART_MAX);
        // Le repos fini : une nouvelle serie de reprises, puis un repos deux fois plus long.
        script.rest_until = Some(Instant::now());
        for _ in 1..RESTART_MAX {
            assert!(script.handle(kind::EVENT, &tick, 10).unwrap_err().contains("repart"));
        }
        let e = script.handle(kind::EVENT, &tick, 10).unwrap_err();
        assert!(e.contains("réessaiera dans 30 s"), "{e}");
        assert_eq!(starts.get(), 1 + 2 * RESTART_MAX);
        assert_eq!((rest(0).as_secs(), rest(1).as_secs(), rest(10).as_secs()), (15, 30, 600));
    }

    /// Le temps compte est celui que le fil a calcule : un fil endormi (ou mis de cote par le systeme) ne le depense
    /// pas, un fil qui calcule si.
    #[test]
    fn the_budget_counts_what_the_thread_computed() {
        let Some(a) = thread_cpu() else { return };
        std::thread::sleep(Duration::from_millis(30));
        let b = thread_cpu().unwrap();
        assert!(b - a < Duration::from_millis(5), "endormi : {:?}", b - a);
        // (Une machine chargee le met de cote : il lui faut alors plus de dix millisecondes pour en calculer dix.)
        let t = Instant::now();
        while thread_cpu().unwrap() - b < Duration::from_millis(10) {
            assert!(t.elapsed() < Duration::from_secs(10), "en calcul : {:?}", thread_cpu().unwrap() - b);
            std::hint::spin_loop();
        }
    }

    /// Ce que le jeu met a faire ce qu'un script lui demande ne compte pas dans son temps : trois secondes de travail du jeu ne le
    /// coupent pas, meme s'il n'a que dix millisecondes a lui.
    #[test]
    fn a_long_work_of_the_game_does_not_cut_the_script() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../essais-go/essai/mod.wasm")).unwrap();
        let told = Rc::new(std::cell::Cell::new(0));
        let n = told.clone();
        let api: Api = Rc::new(move |code, a: &[Val]| match code {
            // Le role « evenements » salue chaque joueur qui arrive.
            op::CONFIG => Ok(vec![Val::Str("evenements".into())]),
            op::COMMAND => Ok(a[..1].to_vec()),
            op::TELL => {
                std::thread::sleep(Duration::from_secs(3));
                n.set(n.get() + 1);
                Ok(Vec::new())
            }
            _ => Ok(vec![Val::Str("essai:rubis".into())]),
        });
        let mut script = Script::wasm(&bytes, api, Side::Server).unwrap();
        script.handle(kind::EVENT, &[Val::Str("join".into()), Val::Num(1.0), Val::Str("Aki".into())], 10).unwrap();
        assert_eq!((told.get(), script.restarts), (1, 0));
    }

    /// Un script qui depasse son temps de loin en loin (un ramasse-miettes, une carte a relire) puise dans ce qu'il a
    /// mis de cote ; toujours trop lent, il epuise sa reserve et il est coupe.
    #[test]
    fn a_script_slow_now_and_then_is_not_cut() {
        let bytes = std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/../essais-go/essai/mod.wasm")).unwrap();
        let api: Api = Rc::new(|code, _: &[Val]| match code {
            op::CONFIG => Ok(vec![Val::Str("calcul:20000".into())]),
            _ => Ok(Vec::new()),
        });
        let mut script = Script::wasm(&bytes, api, Side::Server).unwrap();
        let tick = [Val::Str("tick".into()), Val::Nil, Val::Nil];
        // Le calcul d'un tick, en temps du fil : le temps accorde en sera les deux tiers. Le plus court de cinq : un premier tick
        // ralenti par le reste de la machine donnerait trop de temps a tous les autres.
        if thread_cpu().is_none() {
            return;
        }
        let work = (0..5).map(|_| {
            let c0 = thread_cpu().unwrap();
            script.handle(kind::EVENT, &tick, 5000).unwrap();
            thread_cpu().unwrap() - c0
        }).min().unwrap();
        let ms = (work.as_millis() as u64 * 2 / 3).max(1);
        // Une fois et demie son temps : la reserve (quatre fois son temps au plus) paie la difference.
        script.handle(kind::EVENT, &tick, ms).unwrap();
        script.handle(kind::EVENT, &tick, ms).unwrap();
        // Toujours trop long : la reserve s'epuise, et l'appel est coupe.
        let cut = (0..40).find_map(|_| script.handle(kind::EVENT, &tick, ms).err()).unwrap_or_else(|| panic!("jamais coupe ({work:?} pour {ms} ms)"));
        assert!(cut.contains("interrompu"), "{cut}");
        // La nouvelle instance a de nouveau sa reserve.
        script.handle(kind::EVENT, &tick, ms).unwrap();
    }
}


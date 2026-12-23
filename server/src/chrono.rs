//! Le chrono du tick, etape par etape : avec `EPICUBE_CHRONO_SERVEUR=1`, le serveur ecrit toutes les 200 ticks le
//! temps moyen de chacune pendant ces 200-la (comme les etapes de l'image du client en mode mesure). Sans lui, chaque marque ne coute
//! que la lecture d'un drapeau.
use std::cell::RefCell;
use std::time::Instant;

struct Chrono {
    last: Instant,
    steps: Vec<(&'static str, f64)>,
    ticks: u64,
}

thread_local! {
    static CHRONO: RefCell<Chrono> = RefCell::new(Chrono { last: Instant::now(), steps: Vec::new(), ticks: 0 });
}

pub fn on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("EPICUBE_CHRONO_SERVEUR").is_some())
}

/// Le debut d'un tick.
pub fn debut() {
    if on() {
        CHRONO.with(|c| c.borrow_mut().last = Instant::now());
    }
}

/// La fin de l'etape `name` : le temps depuis la marque precedente lui revient.
pub fn mark(name: &'static str) {
    if !on() {
        return;
    }
    CHRONO.with(|c| {
        let mut c = c.borrow_mut();
        let now = Instant::now();
        let dt = (now - c.last).as_secs_f64();
        c.last = now;
        match c.steps.iter_mut().find(|s| s.0 == name) {
            Some(s) => s.1 += dt,
            None => c.steps.push((name, dt)),
        }
    });
}

/// La fin d'un tick : toutes les 200, les etapes les plus cheres.
pub fn fin() {
    if !on() {
        return;
    }
    CHRONO.with(|c| {
        let mut c = c.borrow_mut();
        c.ticks += 1;
        if c.ticks % 200 == 0 {
            let n = c.ticks as f64;
            let total: f64 = c.steps.iter().map(|s| s.1).sum();
            let mut v = c.steps.clone();
            v.sort_by(|a, b| b.1.total_cmp(&a.1));
            eprintln!("chrono du serveur : {:.2} ms par tick", total * 1000.0 / n);
            for (name, t) in v.iter().take(30) {
                eprintln!("  {name:<28} {:.3} ms", t * 1000.0 / n);
            }
            c.steps.clear();
            c.ticks = 0;
        }
    });
}

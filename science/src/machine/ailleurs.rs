//! Un circuit qui bat des millions de fois par seconde met longtemps a trouver son rythme : ce calcul se fait sur un autre fil,
//! pendant que le monde continue. Il rend de temps en temps ou il en est.

use crate::electronique::circuit::Circuit;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};
use std::sync::{mpsc, Arc};
use std::time::{Duration, Instant};

/// Les calculs en cours, tous circuits confondus, et combien on en permet.
static EN_COURS: AtomicUsize = AtomicUsize::new(0);
const PERMIS: usize = 3;
/// Ce qu'un calcul dure au plus, et tous les combien il rend compte.
const LONG: Duration = Duration::from_secs(40);
const COMPTE: Duration = Duration::from_millis(400);

pub struct Ailleurs {
    recoit: mpsc::Receiver<Box<Circuit>>,
    fin: Arc<AtomicBool>,
    /// Les changements brusques que le circuit avait connus au depart.
    pub brusques: usize,
}

struct Place;
impl Drop for Place {
    fn drop(&mut self) {
        EN_COURS.fetch_sub(1, Relaxed);
    }
}

impl Ailleurs {
    /// Lance le calcul, s'il reste une place.
    pub fn partir(c: &Circuit) -> Option<Ailleurs> {
        EN_COURS.fetch_update(Relaxed, Relaxed, |n| (n < PERMIS).then_some(n + 1)).ok()?;
        let place = Place;
        let (envoie, recoit) = mpsc::channel();
        let fin = Arc::new(AtomicBool::new(false));
        let stop = fin.clone();
        let mut c = Box::new(c.clone());
        let brusques = c.brusques;
        std::thread::Builder::new().name("circuit".into()).spawn(move || {
            let _place = place;
            let depart = Instant::now();
            let mut compte = depart;
            while !stop.load(Relaxed) && c.regime.is_none() && depart.elapsed() < LONG {
                c.avancer(0.05, 2000);
                if compte.elapsed() > COMPTE && c.regime.is_none() {
                    compte = Instant::now();
                    if envoie.send(c.clone()).is_err() {
                        return;
                    }
                }
            }
            let _ = envoie.send(c);
        }).ok()?;
        Some(Ailleurs { recoit, fin, brusques })
    }
    /// Ou il en est, s'il vient de le dire ; et s'il a fini.
    pub fn rendu(&self) -> (Option<Box<Circuit>>, bool) {
        let mut c = None;
        loop {
            match self.recoit.try_recv() {
                Ok(x) => c = Some(x),
                Err(e) => return (c, e == mpsc::TryRecvError::Disconnected),
            }
        }
    }
}
impl Drop for Ailleurs {
    fn drop(&mut self) {
        self.fin.store(true, Relaxed);
    }
}

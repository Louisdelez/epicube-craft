//! Une liste calculee sur un fil a part, et gardee tant que sa question ne change pas : chercher parmi cent mille objets
//! (ou dix fois plus) ne retient jamais l'image.
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, TryRecvError};
use std::time::Duration;

/// Ce que l'image attend la reponse au plus : une petite liste s'affiche dans l'image meme ou on la demande. Les essais
/// n'ont pas d'image a tenir.
const PATIENCE: Duration = Duration::from_millis(if cfg!(test) { 60_000 } else { 4 });

pub struct Fond<K, V> {
    /// La question de `valeur`.
    cle: Option<K>,
    valeur: V,
    /// La question en cours de calcul (une a la fois).
    attente: Option<(K, Receiver<V>)>,
}

impl<K, V: Default> Default for Fond<K, V> {
    fn default() -> Self {
        Fond { cle: None, valeur: V::default(), attente: None }
    }
}

impl<K: PartialEq + Clone, V: Default + Send + 'static> Fond<K, V> {
    /// La reponse a `cle`, et si elle est a jour. Tant que `f` la calcule, c'est la reponse d'avant.
    pub fn demande(&mut self, cle: &K, f: impl FnOnce() -> V + Send + 'static) -> (&V, bool) {
        self.demande_en(PATIENCE, cle, f)
    }

    /// La reponse a cette question, si on l'a deja ; Err(vrai) : elle se calcule.
    pub fn deja(&mut self, cle: &K) -> Result<&V, bool> {
        self.recevoir(Duration::ZERO);
        if self.cle.as_ref() == Some(cle) { Ok(&self.valeur) } else { Err(self.attente.is_some()) }
    }

    fn demande_en(&mut self, patience: Duration, cle: &K, f: impl FnOnce() -> V + Send + 'static) -> (&V, bool) {
        self.recevoir(Duration::ZERO);
        if self.cle.as_ref() != Some(cle) && self.attente.is_none() {
            let (tx, rx) = channel();
            let lance = std::thread::Builder::new().name("recherche".into()).spawn(move || {
                let _ = tx.send(f());
            });
            if lance.is_ok() {
                self.attente = Some((cle.clone(), rx));
                self.recevoir(patience);
            }
        }
        (&self.valeur, self.cle.as_ref() == Some(cle))
    }

    fn recevoir(&mut self, patience: Duration) {
        let Some((cle, rx)) = self.attente.take() else { return };
        let recu = if patience.is_zero() { rx.try_recv().map_err(|e| e == TryRecvError::Empty) } else { rx.recv_timeout(patience).map_err(|e| e == RecvTimeoutError::Timeout) };
        match recu {
            Ok(v) => (self.cle, self.valeur) = (Some(cle), v),
            Err(true) => self.attente = Some((cle, rx)),
            // Le calcul a echoue : une liste vide, sans le relancer a chaque image.
            Err(false) => (self.cle, self.valeur) = (Some(cle), V::default()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tant que la reponse se calcule, celle d'avant reste et l'appel rend la main ; puis la nouvelle arrive.
    #[test]
    fn une_longue_recherche_ne_retient_pas_l_image() {
        let mut f: Fond<u32, Vec<u32>> = Fond::default();
        assert_eq!(f.demande(&1, || vec![1]), (&vec![1], true));
        // Le calcul ne finit que lorsqu'on le lui dit : si l'appel l'attendait, l'essai ne rendrait pas la main.
        let (fini, attend) = channel::<()>();
        let court = Duration::from_millis(1);
        assert_eq!(f.demande_en(court, &2, move || { attend.recv().unwrap(); vec![2] }), (&vec![1], false));
        // Une autre question pendant ce temps attend son tour.
        assert_eq!(f.demande_en(court, &3, || vec![3]), (&vec![1], false));
        fini.send(()).unwrap();
        f.recevoir(PATIENCE);
        assert_eq!(f.demande(&3, || vec![3]), (&vec![3], true));
        assert_eq!(f.demande(&3, || unreachable!("deja calculee")), (&vec![3], true));
    }

    #[test]
    fn un_calcul_qui_echoue_ne_bloque_rien() {
        let mut f: Fond<u32, Vec<u32>> = Fond::default();
        assert_eq!(f.demande(&1, || std::panic::resume_unwind(Box::new(()))), (&vec![], true));
        assert_eq!(f.demande(&2, || vec![2]), (&vec![2], true));
    }
}

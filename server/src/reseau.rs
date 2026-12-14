//! n° 131 de l'audit Horizon : une reserve fixe de fils reseau (un pour deux coeurs), au lieu de deux fils systeme
//! par joueur (un qui lit, un qui ecrit). Chaque fil surveille ses connexions (epoll, kqueue ou IOCP, par la
//! bibliotheque `polling`) : il lit les messages des joueurs des qu'ils arrivent, et envoie ce que le jeu leur a
//! confie quand on le reveille (`Sortie::reveiller`, a chaque message mis en file).
//!
//! Sur le web, ou sans reserve, rien n'est pris en charge ici : l'appelant garde ses fils (`lire`, `ecrire`
//! rendent alors ce qu'on leur a confie).
use shared::proto::{ClientMsg, ServerMsg};
use std::net::TcpStream;
use std::sync::atomic::AtomicUsize;
use std::sync::mpsc::Receiver;
use std::sync::Arc;

/// Ce que le jeu garde pour reveiller le fil qui ecrit a un joueur.
#[derive(Clone)]
pub(crate) struct Sortie {
    #[cfg(not(target_arch = "wasm32"))]
    voie: Arc<pool::Voie>,
}

impl Sortie {
    /// Des messages attendent : le fil de la connexion les enverra (un seul reveil tant qu'il n'est pas passe).
    pub(crate) fn reveiller(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        self.voie.reveiller();
    }
}

/// Confie la lecture d'une connexion a la reserve : chaque message lu part dans `msgs` (`Msg`), la fin dans
/// `fin`. Rend la connexion si la reserve ne peut pas la prendre.
pub(crate) fn lire(id: u32, stream: TcpStream, on_msg: impl Fn(u32, Option<ClientMsg>) -> bool + Send + 'static) -> Result<(), TcpStream> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(p) = pool::global() else { return Err(stream) };
        p.ajouter(pool::Conn::lecture(id, stream, Box::new(on_msg))).map(|_| ()).map_err(|c| c.stream)
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = (id, on_msg);
        Err(stream)
    }
}

/// Confie l'ecriture d'une connexion a la reserve : les messages de `rx`, `queued` diminuant de leur poids a leur
/// depart. Rend ce qu'on lui a confie si la reserve ne peut pas la prendre.
#[allow(clippy::type_complexity)]
pub(crate) fn ecrire(id: u32, stream: TcpStream, rx: Receiver<ServerMsg>, queued: Arc<AtomicUsize>) -> Result<Sortie, (TcpStream, Receiver<ServerMsg>, Arc<AtomicUsize>)> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        let Some(p) = pool::global() else { return Err((stream, rx, queued)) };
        p.ajouter(pool::Conn::ecriture(id, stream, rx, queued)).map(|voie| Sortie { voie }).map_err(|c| c.rendre())
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = id;
        Err((stream, rx, queued))
    }
}

#[cfg(not(target_arch = "wasm32"))]
mod pool {
    use super::*;
    use polling::{Event, Events, Poller};
    use std::collections::HashMap;
    use std::io::{ErrorKind, Read, Write};
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Mutex, OnceLock};

    /// Au-dela, on ne prend plus de messages dans la file du joueur tant que la connexion n'a pas avale ce qui
    /// attend : la file garde son poids (`queued`), et le jeu deconnecte qui ne lit plus.
    const PLEIN: usize = 1 << 20;

    type OnMsg = Box<dyn Fn(u32, Option<ClientMsg>) -> bool + Send>;

    pub(super) enum Sens {
        Lecture { buf: Vec<u8>, lu: usize, on_msg: OnMsg },
        Ecriture { rx: Receiver<ServerMsg>, queued: Arc<AtomicUsize>, buf: Vec<u8>, fait: usize },
    }

    pub(super) struct Conn {
        id: u32,
        pub(super) stream: TcpStream,
        sens: Sens,
    }

    impl Conn {
        pub(super) fn lecture(id: u32, stream: TcpStream, on_msg: OnMsg) -> Conn {
            Conn { id, stream, sens: Sens::Lecture { buf: Vec::new(), lu: 0, on_msg } }
        }
        pub(super) fn ecriture(id: u32, stream: TcpStream, rx: Receiver<ServerMsg>, queued: Arc<AtomicUsize>) -> Conn {
            Conn { id, stream, sens: Sens::Ecriture { rx, queued, buf: Vec::new(), fait: 0 } }
        }
        /// Une ecriture refusee rend ce qu'on lui avait confie.
        #[allow(clippy::type_complexity)]
        pub(super) fn rendre(self) -> (TcpStream, Receiver<ServerMsg>, Arc<AtomicUsize>) {
            match self.sens {
                Sens::Ecriture { rx, queued, .. } => (self.stream, rx, queued),
                Sens::Lecture { .. } => (self.stream, std::sync::mpsc::channel().1, Arc::new(AtomicUsize::new(0))),
            }
        }
    }

    pub(super) struct Voie {
        poller: Poller,
        nouvelles: Mutex<Vec<Conn>>,
        envois: AtomicBool,
    }

    impl Voie {
        pub(super) fn reveiller(&self) {
            if !self.envois.swap(true, Ordering::AcqRel) {
                let _ = self.poller.notify();
            }
        }
    }

    pub(super) struct Reserve {
        voies: Vec<Arc<Voie>>,
        suivante: AtomicUsize,
    }

    /// La reserve, lancee a la premiere connexion : un fil pour deux coeurs, au moins un.
    pub(super) fn global() -> Option<&'static Reserve> {
        static R: OnceLock<Option<Reserve>> = OnceLock::new();
        R.get_or_init(|| {
            let n = (std::thread::available_parallelism().map_or(2, |n| n.get()) / 2).max(1);
            let mut voies = Vec::new();
            for i in 0..n {
                let Ok(poller) = Poller::new() else { break };
                let voie = Arc::new(Voie { poller, nouvelles: Mutex::new(Vec::new()), envois: AtomicBool::new(false) });
                let v = voie.clone();
                if std::thread::Builder::new().name(format!("reseau-{i}")).spawn(move || tourner(&v)).is_ok() {
                    voies.push(voie);
                }
            }
            (!voies.is_empty()).then(|| Reserve { voies, suivante: AtomicUsize::new(0) })
        })
        .as_ref()
    }

    impl Reserve {
        /// La connexion va a la voie suivante (chacune son tour) ; rendue si elle ne peut pas ne plus bloquer.
        pub(super) fn ajouter(&self, c: Conn) -> Result<Arc<Voie>, Conn> {
            if c.stream.set_nonblocking(true).is_err() {
                return Err(c);
            }
            let voie = self.voies[self.suivante.fetch_add(1, Ordering::Relaxed) % self.voies.len()].clone();
            voie.nouvelles.lock().unwrap_or_else(|e| e.into_inner()).push(c);
            let _ = voie.poller.notify();
            Ok(voie)
        }
    }

    /// Ce qu'il advient d'une connexion apres son tour.
    enum Suite {
        /// Attendre qu'elle puisse lire, ou ecrire (`true`) ; ou rien (une ecriture sans rien a envoyer).
        Attendre(bool, bool),
        Finie,
    }

    fn tourner(voie: &Voie) {
        let mut conns: HashMap<usize, Conn> = HashMap::new();
        let mut cle = 0usize;
        let mut events = Events::new();
        loop {
            events.clear();
            if voie.poller.wait(&mut events, None).is_err() {
                std::thread::sleep(std::time::Duration::from_millis(5));
            }
            let mut a_faire: Vec<usize> = events.iter().map(|e| e.key).collect();
            // Les connexions confiees depuis le dernier tour.
            let nouvelles = std::mem::take(&mut *voie.nouvelles.lock().unwrap_or_else(|e| e.into_inner()));
            for c in nouvelles {
                cle += 1;
                // SAFETY : la connexion est retiree du `poller` (`delete`) avant d'etre fermee (voir `fermer`).
                if unsafe { voie.poller.add(&c.stream, Event::none(cle)) }.is_ok() {
                    conns.insert(cle, c);
                    a_faire.push(cle);
                } else if let Sens::Lecture { on_msg, .. } = &c.sens {
                    on_msg(c.id, None);
                }
            }
            // Le jeu a mis des messages en file : toutes les ecritures de la voie regardent la leur.
            if voie.envois.swap(false, Ordering::AcqRel) {
                a_faire.extend(conns.iter().filter(|(_, c)| matches!(c.sens, Sens::Ecriture { .. })).map(|(k, _)| *k));
            }
            a_faire.sort_unstable();
            a_faire.dedup();
            for k in a_faire {
                let Some(c) = conns.get_mut(&k) else { continue };
                match servir(c) {
                    Suite::Attendre(r, w) => {
                        let _ = voie.poller.modify(&c.stream, Event::new(k, r, w));
                    }
                    Suite::Finie => {
                        if let Some(c) = conns.remove(&k) {
                            let _ = voie.poller.delete(&c.stream);
                        }
                    }
                }
            }
        }
    }

    fn servir(c: &mut Conn) -> Suite {
        let id = c.id;
        match &mut c.sens {
            Sens::Lecture { buf, lu, on_msg } => {
                let mut tmp = [0u8; 16 << 10];
                loop {
                    match c.stream.read(&mut tmp) {
                        Ok(0) => {
                            on_msg(id, None);
                            return Suite::Finie;
                        }
                        Ok(n) => buf.extend_from_slice(&tmp[..n]),
                        Err(e) if e.kind() == ErrorKind::WouldBlock => break,
                        Err(e) if e.kind() == ErrorKind::Interrupted => continue,
                        Err(_) => {
                            on_msg(id, None);
                            return Suite::Finie;
                        }
                    }
                    // Les messages complets partent au jeu tout de suite (comme `read_msg`, un par un).
                    loop {
                        let rest = &buf[*lu..];
                        if rest.len() < 4 {
                            break;
                        }
                        let len = u32::from_le_bytes([rest[0], rest[1], rest[2], rest[3]]) as usize;
                        if len > shared::proto::MAX_FRAME {
                            on_msg(id, None);
                            return Suite::Finie;
                        }
                        if rest.len() < 4 + len {
                            break;
                        }
                        let Ok(msg) = bincode::deserialize::<ClientMsg>(&rest[4..4 + len]) else {
                            on_msg(id, None);
                            return Suite::Finie;
                        };
                        *lu += 4 + len;
                        if !on_msg(id, Some(msg)) {
                            return Suite::Finie;
                        }
                    }
                    if *lu > 0 && (*lu == buf.len() || *lu > 64 << 10) {
                        buf.drain(..*lu);
                        *lu = 0;
                    }
                }
                Suite::Attendre(true, false)
            }
            Sens::Ecriture { rx, queued, buf, fait } => loop {
                // Ce qui attend dans la file du joueur, tant que la connexion suit.
                let (mut fermee, mut plein) = (false, false);
                loop {
                    if buf.len() - *fait >= PLEIN {
                        plein = true;
                        break;
                    }
                    match rx.try_recv() {
                        Ok(msg) => {
                            // Jamais sous zero : la file passerait pour immense et le joueur serait deconnecte.
                            let size = crate::weight(&msg);
                            let _ = queued.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |q| Some(q.saturating_sub(size)));
                            // Les chunks se compressent ici, dans le fil reseau, pas dans celui du jeu.
                            let msg = match msg {
                                ServerMsg::Chunk { cx, cz, data } => ServerMsg::Chunk { cx, cz, data: crate::wire_shared(&data) },
                                other => other,
                            };
                            let _ = match &msg {
                                ServerMsg::Encoded(f) => buf.write_all(f),
                                _ => shared::proto::queue_msg(buf, &msg),
                            };
                        }
                        Err(std::sync::mpsc::TryRecvError::Empty) => break,
                        Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                            fermee = true;
                            break;
                        }
                    }
                }
                while *fait < buf.len() {
                    match c.stream.write(&buf[*fait..]) {
                        Ok(0) => return Suite::Finie,
                        Ok(n) => *fait += n,
                        Err(e) if e.kind() == ErrorKind::WouldBlock => return Suite::Attendre(false, true),
                        Err(e) if e.kind() == ErrorKind::Interrupted => {}
                        Err(e) => {
                            eprintln!("Envoi au joueur {id} arrete : {e}");
                            return Suite::Finie;
                        }
                    }
                }
                buf.clear();
                *fait = 0;
                if fermee {
                    return Suite::Finie;
                }
                // Tout est parti ; s'il restait des messages (le tampon etait plein), on recommence.
                if !plein {
                    return Suite::Attendre(false, false);
                }
            },
        }
    }
}

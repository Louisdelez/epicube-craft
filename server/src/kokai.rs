//! G97 : ouvrir une partie solo au reseau local, comme `/publish` et `/unpublish` de Minecraft 26.3
//! (PublishCommand, UnpublishCommand, IntegratedServer.publishServer et LanServerPinger). Kōkai : « rendre public ».
//!
//! La partie ecoute alors sur un port de la machine, en plus de celui du joueur qui l'heberge, et s'annonce toutes
//! les 1,5 secondes au groupe multicast 224.0.2.60:4445 par `[MOTD]nom[/MOTD][AD]port[/AD]`, ce que les autres jeux
//! du reseau lisent pour la montrer dans leur liste. `/depublier` ferme ce port et renvoie tous les autres joueurs
//! (« Serveur fermé »).
use super::*;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Le groupe et le port ou les parties locales s'annoncent (LanServerPinger.MULTICAST_GROUP, PING_PORT).
pub const GROUP: std::net::Ipv4Addr = std::net::Ipv4Addr::new(224, 0, 2, 60);
pub const PING_PORT: u16 = 4445;
/// L'annonce se repete toutes les 1500 ms (LanServerPinger.PING_INTERVAL).
pub const PING_MS: u64 = 1500;

/// L'annonce d'une partie locale.
pub fn ad(motd: &str, port: u16) -> String {
    format!("[MOTD]{motd}[/MOTD][AD]{port}[/AD]")
}

/// Ce qu'une annonce dit : le nom de la partie et son port (LanServerPinger.parseMotd, parseAddress).
pub fn parse_ad(s: &str) -> Option<(String, u16)> {
    let between = |a: &str, b: &str| -> Option<String> {
        let i = s.find(a)? + a.len();
        let j = s[i..].find(b)? + i;
        Some(s[i..j].to_string())
    };
    let motd = between("[MOTD]", "[/MOTD]").unwrap_or_else(|| "missing no".into());
    let port = between("[AD]", "[/AD]")?.trim().parse().ok()?;
    Some((motd, port))
}

/// Une partie ouverte au reseau local : son port, et de quoi arreter son ecoute et son annonce.
pub struct Lan {
    pub port: u16,
    pub motd: Arc<Mutex<String>>,
    stop: Arc<AtomicBool>,
}

impl std::ops::Drop for Lan {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

impl Lan {
    /// Ouvre la partie sur `port` (0 : un port libre, comme HttpUtil.getAvailablePort).
    pub fn open(door: Door, port: u16, motd: String) -> std::io::Result<Lan> {
        let listener = TcpListener::bind(("0.0.0.0", port))?;
        Ok(Lan::with(door, listener, motd))
    }

    /// Ouvre la partie sur une ecoute deja prise.
    pub fn with(door: Door, listener: TcpListener, motd: String) -> Lan {
        let port = listener.local_addr().map(|a| a.port()).unwrap_or(0);
        let stop = Arc::new(AtomicBool::new(false));
        let motd = Arc::new(Mutex::new(motd));
        let halt = stop.clone();
        let _ = listener.set_nonblocking(true);
        let _ = thread::Builder::new().name("reseau-local".into()).spawn(move || {
            while !halt.load(Ordering::Relaxed) {
                match listener.accept() {
                    Ok((s, _)) => {
                        let _ = s.set_nonblocking(false);
                        if !door.admit(s) {
                            return;
                        }
                    }
                    Err(_) => thread::sleep(std::time::Duration::from_millis(50)),
                }
            }
        });
        let (halt, said) = (stop.clone(), motd.clone());
        let _ = thread::Builder::new().name("annonce-locale".into()).spawn(move || {
            let Ok(sock) = std::net::UdpSocket::bind(("0.0.0.0", 0)) else { return };
            while !halt.load(Ordering::Relaxed) {
                let text = ad(&said.lock().map(|m| m.clone()).unwrap_or_default(), port);
                let _ = sock.send_to(text.as_bytes(), (GROUP, PING_PORT));
                for _ in 0..PING_MS / 50 {
                    if halt.load(Ordering::Relaxed) {
                        return;
                    }
                    thread::sleep(std::time::Duration::from_millis(50));
                }
            }
        });
        Lan { port, motd, stop }
    }
}

/// Le nom d'un monde : son dossier.
pub(crate) fn world_name(dir: &Option<PathBuf>) -> String {
    dir.as_ref().and_then(|d| d.file_name()).map(|n| n.to_string_lossy().into_owned()).unwrap_or_else(|| "Nouveau monde".into())
}

impl Server {
    /// Ce que la partie annonce : « hote - monde » (IntegratedServer : nom du joueur, nom du monde).
    pub(crate) fn lan_motd(&self) -> String {
        let world = world_name(&self.save_dir);
        match self.clients.values().find(|c| self.host_account == Some(c.account)) {
            Some(c) => format!("{} - {world}", c.name),
            None => world,
        }
    }

    /// /publier [commandes] [port]
    pub(crate) fn cmd_publish(&mut self, args: &[&str]) -> Result<String, String> {
        let commands = match args.first().copied() {
            None => false,
            Some("true" | "vrai" | "oui") => true,
            Some("false" | "faux" | "non") => false,
            Some(o) => return Err(format!("Booléen attendu : « {o} » n'est ni vrai ni faux")),
        };
        let port = match args.get(1) {
            None => 0,
            Some(p) => p.parse::<u16>().map_err(|_| format!("Port attendu entre 0 et 65535 : « {p} »"))?,
        };
        if let Some(l) = &self.lan {
            return Err(format!("La partie locale est déjà ouverte sur le port {}", l.port));
        }
        let door = self.door.clone().ok_or("Impossible d'ouvrir la partie locale")?;
        let lan = Lan::open(door, port, self.lan_motd()).map_err(|_| "Impossible d'ouvrir la partie locale".to_string())?;
        let port = lan.port;
        self.lan = Some(lan);
        self.guest_commands = commands;
        Ok(format!("Partie locale ouverte sur le port {}", crate::outils::copy_link(&port.to_string())))
    }

    /// /depublier : ferme la partie au reseau ; tous les autres que l'hote s'en vont.
    pub(crate) fn cmd_unpublish(&mut self, id: u32) -> Result<String, String> {
        if self.lan.take().is_none() {
            return Err("Aucune partie multijoueur n'est ouverte".into());
        }
        self.guest_commands = false;
        let host = self.clients.get(&id).map(|c| c.account).or(self.host_account);
        let out: Vec<u32> = self.clients.iter().filter(|(_, c)| Some(c.account) != host && Some(c.account) != self.host_account).map(|(i, _)| *i).collect();
        for i in out {
            self.kick(i, "Serveur fermé");
        }
        Ok("La partie multijoueur est fermée".into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wait<T>(mut f: impl FnMut() -> Option<T>) -> Option<T> {
        for _ in 0..100 {
            if let Some(t) = f() {
                return Some(t);
            }
            thread::sleep(std::time::Duration::from_millis(20));
        }
        None
    }

    /// G97 : /publier ouvre un port ou les autres entrent, /depublier le ferme et les renvoie.
    #[test]
    fn publish_like_minecraft() {
        assert_eq!(ad("Kuro - Monde", 51234), "[MOTD]Kuro - Monde[/MOTD][AD]51234[/AD]");
        assert_eq!(parse_ad("[MOTD]Kuro - Monde[/MOTD][AD]51234[/AD]"), Some(("Kuro - Monde".into(), 51234)));
        assert_eq!(parse_ad("[AD]7[/AD]"), Some(("missing no".into(), 7)));
        assert_eq!(parse_ad("[MOTD]x[/MOTD]"), None);
        let mut srv = Server::new(7, None);
        let (tx, rx) = mpsc::channel::<Event>();
        srv.door = Some(Door { tx, next_id: Arc::new(std::sync::atomic::AtomicU32::new(10)) });
        let (ctx, _crx) = mpsc::channel();
        let mut c = crate::Client::new(ctx, [8.5, 100.0, 8.5]);
        (c.ready, c.name, c.account) = (true, "Kuro".into(), shared::account::offline_id("Kuro"));
        srv.clients.insert(1, c);
        srv.host_account = Some(shared::account::offline_id("Kuro"));
        assert!(srv.command(1, "Kuro", "depublier").unwrap_err().contains("Aucune partie"));
        assert!(srv.command(1, "Kuro", "publier peut-etre").is_err());
        let said = srv.command(1, "Kuro", "publier vrai").unwrap();
        let port = srv.lan.as_ref().unwrap().port;
        assert_ne!(port, 0);
        assert_eq!(shared::texte::strip(&said), format!("Partie locale ouverte sur le port [{port}]"));
        assert!(shared::texte::events(&said).iter().any(|e| e.2 == shared::texte::EV_COPY && e.3 == port.to_string()));
        assert_eq!(srv.lan.as_ref().unwrap().motd.lock().unwrap().as_str(), "Kuro - Nouveau monde");
        assert!(srv.command(1, "Kuro", "publier").unwrap_err().contains(&format!("déjà ouverte sur le port {port}")));
        // Un invite entre par ce port.
        let _guest = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let joined = wait(|| match rx.try_recv() {
            Ok(Event::Join(i, _)) => Some(i),
            _ => None,
        });
        assert_eq!(joined, Some(10));
        // Avec les commandes, l'invite triche, mais n'administre pas.
        let (gtx, grx) = mpsc::channel();
        let mut g = crate::Client::new(gtx, [8.5, 100.0, 8.5]);
        (g.ready, g.name, g.account) = (true, "Ren".into(), shared::account::offline_id("Ren"));
        srv.clients.insert(10, g);
        srv.rules.cheats = false;
        assert!(srv.may_run(10, "tuer") && !srv.may_run(10, "depublier") && !srv.may_run(10, "bannir"));
        assert!(srv.may_run(1, "depublier"));
        assert_eq!(srv.command(1, "Kuro", "depublier").unwrap(), "La partie multijoueur est fermée");
        assert!(srv.clients.contains_key(&1) && !srv.clients.contains_key(&10));
        assert!(grx.try_iter().any(|m| matches!(m, ServerMsg::Refused { reason } if reason == "Serveur fermé")));
        assert!(!srv.may_run(10, "tuer"));
        // Le port se referme.
        assert!(wait(|| std::net::TcpStream::connect(("127.0.0.1", port)).is_err().then_some(())).is_some());
    }
}

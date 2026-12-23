//! Les essais de charge du plan Terre (lot J7) : des joueurs simules, pour mesurer avant de mettre en service.
//! - `epicube-craft-charge --service http://127.0.0.1:25680 --joueurs 100 [--lieux 100] [--secondes 40]` : chacun prend
//!   l'horizon en HTTP comme le jeu, la ou il nait, puis en marchant. `--lieux` : a combien d'endroits ils se tiennent.
//! - `epicube-craft-charge --partie 127.0.0.1:25600 --joueurs 100 [--vue 6] [--secondes 40]` : chacun entre pour de vrai
//!   dans une partie (en creatif) et vole a cinq metres par seconde.
//!
//! A ne lancer que contre ses propres machines.
use shared::planete::globe;
use shared::planete::horizon::{Tuile, N};
use shared::proto::{write_msg, ClientMsg, ServerMsg, PROTOCOL_VERSION};
use std::collections::HashSet;
use std::io::Read;
use std::net::TcpStream;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let arg = |n: &str| args.iter().position(|a| a == n).and_then(|i| args.get(i + 1)).cloned();
    let nombre = |n: &str, d: usize| arg(n).and_then(|v| v.parse().ok()).unwrap_or(d);
    let (joueurs, secondes) = (nombre("--joueurs", 100), nombre("--secondes", 40) as u64);
    if let Some(url) = arg("--service") {
        horizon(&url, joueurs, nombre("--lieux", joueurs).clamp(1, joueurs), secondes);
    } else if let Some(a) = arg("--partie") {
        partie(&a, joueurs, nombre("--vue", 6) as u8, secondes);
    } else {
        eprintln!("--service <adresse> ou --partie <adresse>");
        std::process::exit(1);
    }
}

fn part(v: &mut [f64], p: f64) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(((v.len() as f64 * p) as usize).min(v.len().saturating_sub(1))).copied().unwrap_or(0.0)
}

/// Les tuiles que le jeu montrerait depuis ce point, les plus grosses d'abord (voir `client::horizon`).
fn tuiles(lat: f64, lon: f64) -> Vec<Tuile> {
    let oeil = globe::direction_latlon(lat, lon) * globe::RAYON;
    let mut pile: Vec<Tuile> = (0..6).map(|face| Tuile { face, niveau: 0, x: 0, z: 0 }).collect();
    let mut toutes = pile.clone();
    while let Some(t) = pile.pop() {
        let cote = t.pas() * N as f64;
        let (x, z) = t.point(N as i32 / 2, N as i32 / 2);
        let d = ((globe::direction(x, z) * globe::RAYON - oeil).length() - cote * 0.75).max(0.0);
        if d < 1.6 * cote && t.niveau < 16 {
            pile.extend(t.enfants());
            toutes.extend(t.enfants());
        }
    }
    toutes.sort_by_key(|t| t.niveau);
    toutes
}

fn horizon(url: &str, joueurs: usize, lieux: usize, secondes: u64) {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(60)).max_idle_connections(512).max_idle_connections_per_host(512).build();
    let version: serde_json::Value = agent.get(&format!("{url}/versions")).call().expect("le service").into_json().unwrap();
    let v = format!("{}.{}", version["derniere"]["recette"], version["derniere"]["regles"]);
    let cle = std::env::var("EPICUBE_TERRE_CLE").unwrap_or_default();
    let places: Vec<(f64, f64)> = (0..lieux)
        .map(|k| {
            let t = agent.get(&format!("{url}/{v}/naissance/{}", k * 7919 + 1)).set("X-Epicube-Cle", &cle).call().expect("une naissance").into_string().unwrap();
            let (a, b) = t.split_once(' ').unwrap();
            (a.parse().unwrap(), b.parse().unwrap())
        })
        .collect();
    /// Un joueur : ou il est, ce qu'il a, ce qu'il attend.
    struct Joueur {
        lieu: (f64, f64),
        cap: f64,
        a: HashSet<Tuile>,
        attend: Vec<Tuile>,
        ne: Instant,
        arrive: Option<f64>,
        vu: Instant,
    }
    let debut = Instant::now();
    let tous: Vec<Mutex<Joueur>> = (0..joueurs)
        .map(|k| {
            let lieu = places[k % lieux];
            let mut attend = tuiles(lieu.0, lieu.1);
            attend.reverse();
            Mutex::new(Joueur { lieu, cap: k as f64 * 2.4, a: HashSet::new(), attend, ne: debut, arrive: None, vu: debut })
        })
        .collect();
    let premier = tous[0].lock().unwrap().attend.len();
    println!("{joueurs} joueurs a {lieux} endroits ; {premier} tuiles pour un horizon entier");
    let (octets, demandes, rates) = (AtomicU64::new(0), AtomicU64::new(0), AtomicU64::new(0));
    let temps: Mutex<Vec<f64>> = Default::default();
    let en_marche: Mutex<(u64, u64)> = Default::default();
    let fin = debut + Duration::from_secs(secondes);
    std::thread::scope(|s| {
        // Six demandes a la fois par joueur, comme le jeu ; deux cents en tout, ce qu'un service recoit d'un coup.
        for fil in 0..(joueurs * 6).min(200) {
            let (tous, agent, v, octets, demandes, rates, temps, en_marche) = (&tous, &agent, &v, &octets, &demandes, &rates, &temps, &en_marche);
            std::thread::Builder::new().stack_size(512 << 10).spawn_scoped(s, move || {
                let mut k = fil;
                let mut rien = 0;
                while Instant::now() < fin {
                    k = (k + 1) % tous.len();
                    let t = {
                        let mut j = tous[k].lock().unwrap();
                        if j.attend.is_empty() && j.vu.elapsed() > Duration::from_secs(2) {
                            // Il marche a cinq metres par seconde : ce qui lui manque maintenant.
                            if j.arrive.is_none() {
                                j.arrive = Some(j.ne.elapsed().as_secs_f64());
                            }
                            let pas = 5.0 * j.vu.elapsed().as_secs_f64() / 111_200.0;
                            j.lieu.0 += pas * j.cap.cos();
                            j.lieu.1 += pas * j.cap.sin() / j.lieu.0.to_radians().cos().max(0.1);
                            j.vu = Instant::now();
                            let veut = tuiles(j.lieu.0, j.lieu.1);
                            j.attend = veut.into_iter().filter(|t| !j.a.contains(t)).collect();
                        }
                        let t = j.attend.pop();
                        if let Some(t) = t {
                            j.a.insert(t);
                        }
                        t.map(|t| (t, j.arrive.is_some()))
                    };
                    let Some((t, marche)) = t else {
                        rien += 1;
                        if rien > tous.len() {
                            std::thread::sleep(Duration::from_millis(20));
                            rien = 0;
                        }
                        continue;
                    };
                    rien = 0;
                    let t0 = Instant::now();
                    let mut b = Vec::new();
                    let ok = agent.get(&format!("{url}/{v}/horizon/{}/{}/{}/{}", t.niveau, t.face, t.x, t.z)).call().ok().and_then(|r| r.into_reader().read_to_end(&mut b).ok()).is_some();
                    if !ok {
                        rates.fetch_add(1, Relaxed);
                    }
                    octets.fetch_add(b.len() as u64, Relaxed);
                    demandes.fetch_add(1, Relaxed);
                    temps.lock().unwrap().push(t0.elapsed().as_secs_f64() * 1000.0);
                    if marche {
                        let mut m = en_marche.lock().unwrap();
                        *m = (m.0 + 1, m.1 + b.len() as u64);
                    }
                }
            }).unwrap();
        }
    });
    let s = debut.elapsed().as_secs_f64();
    let mut t = temps.into_inner().unwrap();
    let mut arrives: Vec<f64> = tous.iter().filter_map(|j| j.lock().unwrap().arrive).collect();
    let (n, o) = (demandes.load(Relaxed), octets.load(Relaxed));
    println!("{n} tuiles en {s:.0} s : {:.0} par seconde, {:.2} Mo/s, {:.1} Ko l'une ; {} ratees", n as f64 / s, o as f64 / s / 1e6, o as f64 / n.max(1) as f64 / 1e3, rates.load(Relaxed));
    println!("attente d'une tuile : {:.0} ms au milieu, {:.0} ms pour 95 sur 100", part(&mut t, 0.5), part(&mut t, 0.95));
    println!("horizon entier : {} joueurs sur {joueurs} ; le milieu en {:.0} s, 95 sur 100 en {:.0} s", arrives.len(), part(&mut arrives, 0.5), part(&mut arrives, 0.95));
    let m = en_marche.into_inner().unwrap();
    println!("en marchant : {} tuiles, {:.0} Ko", m.0, m.1 as f64 / 1e3);
}

/// Un joueur dans une vraie partie : ce qu'il a recu, et le temps de l'ordre qu'il attend.
#[derive(Default)]
struct Recu {
    octets: AtomicU64,
    cubes: AtomicU64,
    heures: AtomicU64,
    renvois: AtomicU64,
    premier: Mutex<Option<f64>>,
    entre: AtomicBool,
}

fn partie(adresse: &str, joueurs: usize, vue: u8, secondes: u64) {
    let tous: Vec<Arc<Recu>> = (0..joueurs).map(|_| Default::default()).collect();
    let debut = Instant::now();
    // Dix entrees par seconde et par centaine : une ouverture, pas une attaque.
    let ecart = Duration::from_secs_f64((secondes as f64 / 4.0 / joueurs as f64).min(0.1));
    let entree = ecart * joueurs as u32;
    let fin = debut + entree + Duration::from_secs(secondes);
    let mut fils = Vec::new();
    for (k, r) in tous.iter().enumerate() {
        let (r, a) = (r.clone(), adresse.to_string());
        fils.push(std::thread::Builder::new().stack_size(512 << 10).spawn(move || {
            if let Err(e) = jouer(&a, k, vue, fin, &r) {
                if Instant::now() < fin {
                    eprintln!("joueur {k} : {e}");
                }
            }
        }).unwrap());
        std::thread::sleep(ecart);
    }
    let somme = |f: fn(&Recu) -> &AtomicU64| tous.iter().map(|r| f(r).load(Relaxed)).sum::<u64>();
    println!("{} joueurs entres sur {joueurs} apres {:.0} s", tous.iter().filter(|r| r.entre.load(Relaxed)).count(), debut.elapsed().as_secs_f64());
    // On mesure sur la seconde moitie : tout le monde est la et vole.
    std::thread::sleep((fin - Instant::now()) / 2);
    let (o, c, h, t) = (somme(|r| &r.octets), somme(|r| &r.cubes), somme(|r| &r.heures), Instant::now());
    for f in fils {
        let _ = f.join();
    }
    println!("{} pas refuses par la garde", somme(|r| &r.renvois));
    let s = t.elapsed().as_secs_f64();
    let (o, c, h) = (somme(|r| &r.octets) - o, somme(|r| &r.cubes) - c, somme(|r| &r.heures) - h);
    let mut p: Vec<f64> = tous.iter().filter_map(|r| *r.premier.lock().unwrap()).collect();
    println!("ensuite, pendant {s:.0} s : {:.2} Mo/s, {:.0} Ko/s par joueur ; {:.0} cubes par seconde ; {:.2} nouvelles de l'heure par joueur et par seconde", o as f64 / s / 1e6, o as f64 / s / 1e3 / joueurs as f64, c as f64 / s, h as f64 / s / joueurs as f64);
    println!("{} joueurs ont vu leur premier cube ; le milieu en {:.1} s, 95 sur 100 en {:.1} s", p.len(), part(&mut p, 0.5), part(&mut p, 0.95));
}

fn jouer(adresse: &str, k: usize, vue: u8, fin: Instant, r: &Recu) -> std::io::Result<()> {
    let s = TcpStream::connect(adresse)?;
    s.set_read_timeout(Some(Duration::from_secs(60)))?;
    s.set_nodelay(true)?;
    let mut sortie = s.try_clone()?;
    let mut entree = std::io::BufReader::with_capacity(32 << 10, s);
    let ne = Instant::now();
    write_msg(&mut sortie, &ClientMsg::Hello { version: PROTOCOL_VERSION, name: format!("Essai{k}"), view: vue, account: None, platform: 0 })?;
    let (mut pos, mut dernier, cap, mut monte) = (None::<[f64; 3]>, Instant::now(), k as f64 * 2.4, 0.0f64);
    while Instant::now() < fin {
        let mut n = [0u8; 4];
        entree.read_exact(&mut n)?;
        let n = u32::from_le_bytes(n) as usize;
        let mut b = vec![0u8; n];
        entree.read_exact(&mut b)?;
        r.octets.fetch_add(n as u64 + 4, Relaxed);
        match bincode::deserialize::<ServerMsg>(&b) {
            Ok(ServerMsg::Welcome { spawn, .. }) => {
                r.entre.store(true, Relaxed);
                pos = Some(spawn);
                write_msg(&mut sortie, &ClientMsg::SetFly(true))?;
            }
            // Sa vraie place : son lieu de naissance, ou la ou la garde le renvoie.
            Ok(ServerMsg::Teleport { pos: la }) => {
                r.renvois.fetch_add(pos.is_some_and(|p| (p[0] - la[0]).hypot(p[2] - la[2]) < 50.0) as u64, Relaxed);
                pos = Some(la);
                monte = monte.max(1.0);
            }
            Ok(ServerMsg::Refused { reason }) => return Err(std::io::Error::other(reason)),
            Ok(ServerMsg::Cube { .. } | ServerMsg::Chunk { .. }) => {
                r.cubes.fetch_add(1, Relaxed);
                r.premier.lock().unwrap().get_or_insert_with(|| ne.elapsed().as_secs_f64());
            }
            Ok(ServerMsg::ChunkBatch { .. }) => write_msg(&mut sortie, &ClientMsg::ChunkAck { per_tick: 16 })?,
            Ok(ServerMsg::Time { .. }) => {
                r.heures.fetch_add(1, Relaxed);
            }
            _ => {}
        }
        if let Some(p) = pos.as_mut().filter(|_| dernier.elapsed() > Duration::from_millis(100)) {
            let d = 5.0 * dernier.elapsed().as_secs_f64().min(0.5);
            // Il s'eleve d'abord de quarante blocs, au-dessus des arbres.
            if monte < 40.0 {
                p[1] += d;
                monte += d;
            } else {
                (p[0], p[2]) = (p[0] + d * cap.cos(), p[2] + d * cap.sin());
            }
            dernier = Instant::now();
            write_msg(&mut sortie, &ClientMsg::Pos { pos: *p, yaw: cap, pitch: 0.0, on_ground: false })?;
        }
    }
    Ok(())
}

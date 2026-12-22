//! Connexion au serveur : un fil de lecture, un fil d'ecriture.
use shared::proto::{read_msg, write_msg, ClientMsg, ServerMsg};
use std::sync::mpsc::{self, Receiver, Sender};
use std::sync::{Arc, Mutex};
use web_time::Instant;

pub struct Net {
    pub tx: Sender<ClientMsg>,
    pub rx: Receiver<ServerMsg>,
    /// Instant d'arrivee du dernier Pong, note par le fil de lecture : le jeu ne lit ses messages
    /// qu'une fois par image, ce qui fausserait la mesure du ping de plusieurs millisecondes.
    pub pong_at: Arc<Mutex<Option<Instant>>>,
    /// Les chunks decodes par le fil de lecture, dans l'ordre de leurs messages `Chunk` (dont les octets sont alors
    /// vides). Absent dans le navigateur : le jeu les decode lui-meme.
    pub decoded: Option<Receiver<Option<crate::Decoded>>>,
    /// Pourquoi le fil de lecture s'est arrete (fin de connexion, message illisible) : dit a l'ecran de la coupure.
    pub why: Arc<Mutex<Option<String>>>,
    /// Vague 6 : l'enregistrement de la partie (la relecture), s'il y en a un : le fil de lecture y copie ce qui
    /// arrive.
    pub rec: crate::relecture::Branche,
    /// Les octets recus du serveur depuis la connexion (l'ecran F3 en tire le debit).
    pub recus: Arc<std::sync::atomic::AtomicU64>,
}

/// Le flux du serveur, qui compte ce qui en sort.
struct Compte<R>(R, Arc<std::sync::atomic::AtomicU64>);

impl<R: std::io::Read> std::io::Read for Compte<R> {
    fn read(&mut self, buf: &mut [u8]) -> std::io::Result<usize> {
        let n = self.0.read(buf)?;
        self.1.fetch_add(n as u64, std::sync::atomic::Ordering::Relaxed);
        Ok(n)
    }
}

impl Net {
    pub fn connect(addr: &str) -> std::io::Result<Net> {
        use std::io::{BufReader, BufWriter};
        use std::net::TcpStream;
        use std::thread;
        // « adresse#salle » : une partie relayee par Epicube Hub. On demande la salle, puis tout se passe
        // comme avec un serveur ordinaire.
        let (host, room) = addr.split_once('#').map_or((addr, None), |(h, r)| (h, Some(r)));
        let mut stream = TcpStream::connect(host)?;
        stream.set_nodelay(true)?;
        if let Some(room) = room {
            use std::io::{Read, Write};
            stream.write_all(format!("JOIN {room}\n").as_bytes())?;
            stream.set_read_timeout(Some(std::time::Duration::from_secs(15)))?;
            let mut reply = [0u8; 3];
            if stream.read_exact(&mut reply).is_err() || &reply != b"OK\n" {
                return Err(std::io::Error::new(std::io::ErrorKind::ConnectionRefused, "cette partie n'est plus en ligne"));
            }
            stream.set_read_timeout(None)?;
        }
        let read_half = stream.try_clone()?;

        let (in_tx, in_rx) = mpsc::channel::<ServerMsg>();
        let (dec_tx, dec_rx) = mpsc::channel();
        let pong_at = Arc::new(Mutex::new(None));
        let stamp = pong_at.clone();
        let why = Arc::new(Mutex::new(None));
        let note = why.clone();
        let rec: crate::relecture::Branche = Default::default();
        let branche = rec.clone();
        let recus: Arc<std::sync::atomic::AtomicU64> = Default::default();
        let compte = recus.clone();
        thread::spawn(move || {
            let mut r = BufReader::new(Compte(read_half, compte));
            loop {
                let mut msg = match read_msg::<_, ServerMsg>(&mut r) {
                    Ok(msg) => msg,
                    Err(e) => {
                        let text = match e.kind() {
                            std::io::ErrorKind::UnexpectedEof | std::io::ErrorKind::ConnectionReset => "le serveur a fermé la connexion".to_string(),
                            _ => e.to_string(),
                        };
                        eprintln!("Connexion au serveur perdue : {e} ({:?})", e.kind());
                        if let Ok(mut w) = note.lock() {
                            *w = Some(text);
                        }
                        break;
                    }
                };
                if matches!(msg, ServerMsg::Pong { .. }) {
                    if let Ok(mut at) = stamp.lock() {
                        *at = Some(Instant::now());
                    }
                }
                // Vague 6 : la partie s'enregistre : le message y part tel qu'il est arrive (un chunk passe par la
                // memoire, ci-dessous, comme s'il avait voyage).
                let prise = branche.lock().ok().and_then(|b| b.clone());
                if let Some(p) = prise.as_ref().filter(|_| !matches!(msg, ServerMsg::ChunkShared { .. })) {
                    p.serveur(&msg);
                }
                // n° 84 : un chunk passe par la memoire (le solo) : repris tel quel, il part comme un chunk lu.
                if let ServerMsg::ChunkShared { cx, cz, ticket } = msg {
                    let chunk = shared::solo::prendre(ticket);
                    if let (Some(p), Some(c)) = (&prise, &chunk) {
                        p.chunk(cx, cz, c.clone());
                    }
                    let got = chunk.map(crate::found_marks);
                    if dec_tx.send(got).is_err() {
                        break;
                    }
                    msg = ServerMsg::Chunk { cx, cz, data: Vec::new() };
                } else
                // Le chunk se decode ici, avant que son message parte : le jeu le trouve pret, a son tour.
                if let ServerMsg::Chunk { data, .. } = &mut msg {
                    if dec_tx.send(crate::decode_chunk(&std::mem::take(data))).is_err() {
                        break;
                    }
                }
                if in_tx.send(msg).is_err() {
                    break;
                }
            }
        });

        let (out_tx, out_rx) = mpsc::channel::<ClientMsg>();
        thread::spawn(move || {
            let mut w = BufWriter::new(stream);
            while let Ok(msg) = out_rx.recv() {
                if write_msg(&mut w, &msg).is_err() {
                    break;
                }
            }
        });

        Ok(Net { tx: out_tx, rx: in_rx, pong_at, decoded: Some(dec_rx), why, rec, recus })
    }

    pub fn send(&self, msg: ClientMsg) {
        let _ = self.tx.send(msg);
    }
}

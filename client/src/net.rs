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
}

impl Net {
    #[cfg(not(target_arch = "wasm32"))]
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
        thread::spawn(move || {
            let mut r = BufReader::new(read_half);
            while let Ok(mut msg) = read_msg::<_, ServerMsg>(&mut r) {
                if matches!(msg, ServerMsg::Pong { .. }) {
                    if let Ok(mut at) = stamp.lock() {
                        *at = Some(Instant::now());
                    }
                }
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

        Ok(Net { tx: out_tx, rx: in_rx, pong_at, decoded: Some(dec_rx) })
    }

    /// Dans un navigateur, pas de connexion directe : un WebSocket vers Epicube Hub, qui fait suivre les
    /// octets a la partie. La connexion s'etablit en fond ; si elle echoue, le jeu la voit se fermer.
    #[cfg(target_arch = "wasm32")]
    pub fn connect(addr: &str) -> std::io::Result<Net> {
        use std::cell::RefCell;
        use std::rc::Rc;
        use wasm_bindgen::prelude::*;
        use wasm_bindgen::JsCast;
        let refused = |text: &str| std::io::Error::new(std::io::ErrorKind::ConnectionRefused, text.to_string());
        let url = format!("{}/api/relay/ws?to={}", crate::plat::annuaire().replacen("http", "ws", 1), crate::plat::escape(addr));
        let ws = web_sys::WebSocket::new(&url).map_err(|_| refused("connexion refusée par le navigateur"))?;
        ws.set_binary_type(web_sys::BinaryType::Arraybuffer);

        let (in_tx, in_rx) = mpsc::channel::<ServerMsg>();
        let pong_at = Arc::new(Mutex::new(None));
        let stamp = pong_at.clone();
        // Les octets arrivent par paquets qui ne respectent pas les messages : on les recolle.
        let pending: Rc<RefCell<Vec<u8>>> = Rc::default();
        let in_tx = Rc::new(RefCell::new(Some(in_tx)));
        let (feed, hang) = (in_tx.clone(), in_tx.clone());
        let on_message = Closure::<dyn FnMut(web_sys::MessageEvent)>::new(move |e: web_sys::MessageEvent| {
            let Ok(buf) = e.data().dyn_into::<js_sys::ArrayBuffer>() else { return };
            let mut data = pending.borrow_mut();
            data.extend_from_slice(&js_sys::Uint8Array::new(&buf).to_vec());
            let mut at = 0;
            while data.len() >= at + 4 {
                let len = u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
                // Un message plus long que permis : ce n'est pas un serveur du jeu, on raccroche avant de tout garder.
                if len > shared::proto::MAX_FRAME {
                    feed.borrow_mut().take();
                    data.clear();
                    return;
                }
                if data.len() < at + 4 + len {
                    break;
                }
                match read_msg::<_, ServerMsg>(&mut &data[at..at + 4 + len]) {
                    Ok(msg) => {
                        if matches!(msg, ServerMsg::Pong { .. }) {
                            if let Ok(mut t) = stamp.lock() {
                                *t = Some(Instant::now());
                            }
                        }
                        if let Some(tx) = feed.borrow().as_ref() {
                            let _ = tx.send(msg);
                        }
                    }
                    // Un message illisible : la partie n'est pas de notre version, on raccroche.
                    Err(_) => {
                        feed.borrow_mut().take();
                        return;
                    }
                }
                at += 4 + len;
            }
            data.drain(..at);
        });
        ws.set_onmessage(Some(on_message.as_ref().unchecked_ref()));
        on_message.forget();
        // Fermee ou en erreur : le jeu voit la connexion se rompre.
        let on_close = Closure::<dyn FnMut(web_sys::Event)>::new(move |_| {
            hang.borrow_mut().take();
        });
        ws.set_onclose(Some(on_close.as_ref().unchecked_ref()));
        ws.set_onerror(Some(on_close.as_ref().unchecked_ref()));
        on_close.forget();

        // Ce que le jeu envoie attend que la connexion soit ouverte, puis part a chaque image.
        let (out_tx, out_rx) = mpsc::channel::<ClientMsg>();
        let sock = ws.clone();
        let pump = Rc::new(RefCell::new(None::<Closure<dyn FnMut()>>));
        let again = pump.clone();
        *pump.borrow_mut() = Some(Closure::<dyn FnMut()>::new(move || {
            let alive = in_tx.borrow().is_some();
            if sock.ready_state() == web_sys::WebSocket::OPEN {
                loop {
                    match out_rx.try_recv() {
                        Ok(msg) => {
                            let mut frame = Vec::new();
                            if write_msg(&mut frame, &msg).is_ok() {
                                let _ = sock.send_with_u8_array(&frame);
                            }
                        }
                        Err(mpsc::TryRecvError::Empty) => break,
                        // Le jeu a quitte la partie : on ferme.
                        Err(mpsc::TryRecvError::Disconnected) => {
                            let _ = sock.close();
                            again.borrow_mut().take();
                            return;
                        }
                    }
                }
            }
            if !alive && sock.ready_state() >= web_sys::WebSocket::CLOSING {
                again.borrow_mut().take();
                return;
            }
            if let (Some(w), Some(f)) = (web_sys::window(), again.borrow().as_ref()) {
                let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), 8);
            }
        }));
        if let (Some(w), Some(f)) = (web_sys::window(), pump.borrow().as_ref()) {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(f.as_ref().unchecked_ref(), 8);
        }
        Ok(Net { tx: out_tx, rx: in_rx, pong_at, decoded: None })
    }

    pub fn send(&self, msg: ClientMsg) {
        let _ = self.tx.send(msg);
    }
}

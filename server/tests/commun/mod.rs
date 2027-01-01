//! La connexion d'un joueur d'essai.
use shared::proto::{read_msg, write_msg, ClientMsg, ServerMsg};
use std::io::Read;
use std::net::TcpStream;
use std::time::Duration;

pub struct Ligne {
    stream: TcpStream,
    /// Ce qui est arrivé et ne fait pas encore un message entier.
    recu: Vec<u8>,
}

impl Ligne {
    pub fn ouvrir(port: u16) -> Ligne {
        let stream = TcpStream::connect(("127.0.0.1", port)).unwrap();
        stream.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
        Ligne { stream, recu: Vec::new() }
    }

    pub fn dire(&mut self, msg: &ClientMsg) {
        write_msg(&mut self.stream, msg).unwrap();
    }

    /// Le message suivant, ou rien s'il tarde. Le délai tombe parfois au milieu d'un message (le serveur compresse le
    /// terrain d'un autre joueur avant d'envoyer la suite) : le début attend la fin. Perdu, il décalerait tout ce qui
    /// vient après, et le joueur n'entendrait plus rien.
    pub fn lire(&mut self) -> Option<ServerMsg> {
        let mut morceau = [0u8; 16 << 10];
        loop {
            if let Some(n) = self.recu.first_chunk().map(|n| u32::from_le_bytes(*n) as usize + 4).filter(|n| *n <= self.recu.len()) {
                let msg = read_msg(&mut &self.recu[..n]).ok();
                self.recu.drain(..n);
                return msg;
            }
            match self.stream.read(&mut morceau) {
                Ok(n) if n > 0 => self.recu.extend_from_slice(&morceau[..n]),
                _ => return None,
            }
        }
    }
}

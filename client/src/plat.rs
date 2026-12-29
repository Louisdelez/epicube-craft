//! Ce qui touche au systeme : parler a Epicube Hub, lancer un travail de fond, garder les reglages,
//! ouvrir une adresse ou un dossier, le presse-papiers.
use std::future::Future;

/// Adresse d'Epicube Hub.
pub fn hub() -> String {
    server::party::hub()
}

/// Adresse de l'annuaire d'Epicube Craft : les parties, les invitations, le relais, les skins.
pub fn annuaire() -> String {
    server::party::annuaire()
}

/// Une demande a Epicube Hub.
pub struct Req {
    method: &'static str,
    url: String,
    headers: Vec<(String, String)>,
    body: Option<Vec<u8>>,
    secs: u64,
}

pub struct Resp {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Le Hub a refuse (avec sa reponse), ou n'a pas pu etre joint.
pub enum Fail {
    Status(Resp),
    Transport,
}

pub type Reply = Result<Resp, Fail>;

/// Garde les lettres, chiffres et quelques signes : de quoi ecrire un mot dans une adresse.
pub fn escape(text: &str) -> String {
    text.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-_.".contains(&b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect()
}

impl Req {
    fn new(method: &'static str, url: &str) -> Req {
        Req { method, url: url.to_string(), headers: Vec::new(), body: None, secs: 15 }
    }
    pub fn get(url: &str) -> Req {
        Req::new("GET", url)
    }
    pub fn post(url: &str) -> Req {
        Req::new("POST", url)
    }
    pub fn delete(url: &str) -> Req {
        Req::new("DELETE", url)
    }
    pub fn set(mut self, name: &str, value: &str) -> Req {
        self.headers.push((name.to_string(), value.to_string()));
        self
    }
    /// Presente le compte du joueur, s'il en a un.
    pub fn signed(self, token: &Option<String>) -> Req {
        match token {
            Some(t) => self.set("Authorization", &format!("Bearer {t}")),
            None => self,
        }
    }
    pub fn query(mut self, name: &str, value: &str) -> Req {
        self.url += &format!("{}{name}={}", if self.url.contains('?') { '&' } else { '?' }, escape(value));
        self
    }
    pub fn json(mut self, value: serde_json::Value) -> Req {
        self.body = Some(value.to_string().into_bytes());
        self.set("Content-Type", "application/json")
    }
    pub fn bytes(mut self, kind: &str, data: Vec<u8>) -> Req {
        self.body = Some(data);
        self.set("Content-Type", kind)
    }
    pub fn timeout(mut self, secs: u64) -> Req {
        self.secs = secs;
        self
    }

    /// Envoie la demande et attend la reponse.
    pub async fn call(self) -> Reply {
        use std::io::Read;
        use std::time::Duration;
        let agent = ureq::AgentBuilder::new().timeout_connect(Duration::from_secs(8)).timeout(Duration::from_secs(self.secs)).build();
        let mut r = agent.request(self.method, &self.url);
        for (k, v) in &self.headers {
            r = r.set(k, v);
        }
        let sent = match &self.body {
            Some(b) => r.send_bytes(b),
            None => r.call(),
        };
        let read = |res: ureq::Response| {
            let status = res.status();
            let mut body = Vec::new();
            let _ = res.into_reader().take(64 << 20).read_to_end(&mut body);
            Resp { status, body }
        };
        match sent {
            Ok(res) => Ok(read(res)),
            Err(ureq::Error::Status(_, res)) => Err(Fail::Status(read(res))),
            Err(ureq::Error::Transport(_)) => Err(Fail::Transport),
        }
    }

}

impl Resp {
    pub fn json(&self) -> Option<serde_json::Value> {
        serde_json::from_slice(&self.body).ok()
    }
}

impl Fail {
    /// Le message que le Hub a ecrit pour le joueur, ou a defaut l'un de ces deux-la.
    pub fn said(&self, refused: &str, unreachable: &str) -> String {
        match self {
            Fail::Status(r) => r.json().and_then(|v| v["error"].as_str().map(str::to_string)).unwrap_or_else(|| refused.to_string()),
            Fail::Transport => unreachable.to_string(),
        }
    }
}

/// Lance un travail de fond : il peut attendre le Hub sans figer le jeu.
pub fn spawn(job: impl Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(job));
}

/// Attend, dans un travail de fond.
pub async fn sleep(secs: u32) {
    std::thread::sleep(std::time::Duration::from_secs(secs as u64));
}

/// G21 : ouvre un lien du chat dans le navigateur du systeme (seulement http et https ; le lien passe en argument,
/// jamais dans une ligne de commande interpretee).
pub fn open_url(url: &str) -> bool {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return false;
    }
    {
        let (cmd, args): (&str, &[&str]) = if cfg!(target_os = "macos") {
            ("open", &[])
        } else if cfg!(target_os = "windows") {
            ("rundll32", &["url.dll,FileProtocolHandler"])
        } else {
            ("xdg-open", &[])
        };
        std::process::Command::new(cmd).args(args).arg(url).spawn().is_ok()
    }
}

/// G108 : ouvre un dossier ou un fichier du jeu dans le gestionnaire de fichiers (le clic sur « Profilage enregistre »
/// ou sur une capture, OPEN_FILE de Minecraft). Seulement un chemin relatif du dossier du jeu, sans `..`, qui existe ;
/// il passe en argument, jamais dans une ligne de commande interpretee.
pub fn open_path(path: &str) -> bool {
    if !path_allowed(path) {
        return false;
    }
    {
        let Ok(full) = std::fs::canonicalize(path) else { return false };
        let cmd = if cfg!(target_os = "macos") {
            "open"
        } else if cfg!(target_os = "windows") {
            "explorer"
        } else {
            "xdg-open"
        };
        std::process::Command::new(cmd).arg(full).spawn().is_ok()
    }
}

/// G108 : un chemin que le chat peut faire ouvrir : relatif, sous `debug/` ou `captures/`, sans remonter.
pub fn path_allowed(path: &str) -> bool {
    let p = std::path::Path::new(path);
    !p.is_absolute()
        && !path.contains(':')
        && p.components().all(|c| matches!(c, std::path::Component::Normal(_)))
        && (path.starts_with("debug/") || path == "debug" || path.starts_with("captures/") || path == "captures")
}

/// G16 : met un texte dans le presse-papiers du systeme (F3 + C, F3 + I). Faux quand il n'y en a pas.
pub fn copy(text: &str) -> bool {
    {
        use std::io::Write;
        let tries: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
            &[("pbcopy", &[])]
        } else if cfg!(target_os = "windows") {
            &[("clip", &[])]
        } else {
            &[("wl-copy", &[]), ("xclip", &["-selection", "clipboard"]), ("xsel", &["--clipboard", "--input"])]
        };
        for (cmd, args) in tries {
            // Les accents : sans cela, le Mac et Windows les lisent dans un alphabet d'avant.
            if let Ok(mut child) = std::process::Command::new(cmd).args(*args).env("LC_CTYPE", "UTF-8").stdin(std::process::Stdio::piped()).spawn() {
                if let Some(mut pipe) = child.stdin.take() {
                    let _ = if cfg!(target_os = "windows") {
                        pipe.write_all(&std::iter::once(0xFEFFu16).chain(text.encode_utf16()).flat_map(|c| c.to_le_bytes()).collect::<Vec<u8>>())
                    } else {
                        pipe.write_all(text.as_bytes())
                    };
                }
                return child.wait().is_ok_and(|s| s.success());
            }
        }
        false
    }
}

/// Le texte du presse-papiers. Rien, s'il n'y en a pas.
pub fn paste() -> Option<String> {
    let tries: &[(&str, &[&str])] = if cfg!(target_os = "macos") {
        &[("pbpaste", &[])]
    } else if cfg!(target_os = "windows") {
        &[("powershell", &["-NoProfile", "-Command", "[Console]::OutputEncoding=[Text.Encoding]::UTF8;Get-Clipboard -Raw"])]
    } else {
        &[("wl-paste", &["--no-newline"]), ("xclip", &["-selection", "clipboard", "-o"]), ("xsel", &["--clipboard", "--output"])]
    };
    tries.iter().find_map(|(cmd, args)| {
        let o = std::process::Command::new(cmd).args(*args).env("LC_CTYPE", "UTF-8").output().ok().filter(|o| o.status.success())?;
        String::from_utf8(o.stdout).ok()
    })
}

/// Lit un fichier du joueur (reglages, skin). Dans un navigateur : la memoire du site.
pub fn load(path: &str) -> Option<Vec<u8>> {
    {
        std::fs::read(path).ok()
    }
}

/// Ecrit un fichier du joueur, en creant son dossier.
pub fn store(path: &str, data: &[u8]) -> Result<(), String> {
    {
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::write(path, data).map_err(|e| e.to_string())
    }
}

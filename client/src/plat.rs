//! Ce qui change d'un appareil a l'autre : parler a Epicube Hub, lancer un travail de fond, garder les
//! reglages. Sur un ordinateur ou un telephone, ce sont des fils d'execution, des connexions et des
//! fichiers ; dans un navigateur, des promesses, `fetch` et la memoire du site.
use std::future::Future;

/// Vrai dans un navigateur : on y rejoint des parties, on n'en heberge pas.
pub const WEB: bool = cfg!(target_arch = "wasm32");

/// Adresse d'Epicube Hub.
#[cfg(not(target_arch = "wasm32"))]
pub fn hub() -> String {
    server::party::hub()
}

/// Dans un navigateur, le jeu est servi par le Hub lui-meme.
#[cfg(target_arch = "wasm32")]
pub fn hub() -> String {
    web_sys::window().and_then(|w| w.location().origin().ok()).unwrap_or_default()
}

/// Adresse de l'annuaire d'Epicube Craft : les parties, les invitations, le relais, les skins.
#[cfg(not(target_arch = "wasm32"))]
pub fn annuaire() -> String {
    server::party::annuaire()
}

/// Dans un navigateur, l'annuaire est servi a la meme adresse que la page.
#[cfg(target_arch = "wasm32")]
pub fn annuaire() -> String {
    web_sys::window().and_then(|w| w.location().origin().ok()).unwrap_or_default()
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
    #[cfg(not(target_arch = "wasm32"))]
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

    #[cfg(target_arch = "wasm32")]
    pub async fn call(self) -> Reply {
        use wasm_bindgen::JsCast;
        use wasm_bindgen_futures::JsFuture;
        let sent = async {
            let init = web_sys::RequestInit::new();
            init.set_method(self.method);
            let headers = web_sys::Headers::new()?;
            for (k, v) in &self.headers {
                headers.set(k, v)?;
            }
            init.set_headers(&headers);
            if let Some(b) = &self.body {
                init.set_body(&js_sys::Uint8Array::from(b.as_slice()));
            }
            let window = web_sys::window().ok_or(wasm_bindgen::JsValue::NULL)?;
            let res: web_sys::Response = JsFuture::from(window.fetch_with_str_and_init(&self.url, &init)).await?.dyn_into()?;
            let body = js_sys::Uint8Array::new(&JsFuture::from(res.array_buffer()?).await?).to_vec();
            Ok::<_, wasm_bindgen::JsValue>((res.status(), body))
        };
        match sent.await {
            Ok((status, body)) if (200..300).contains(&status) => Ok(Resp { status, body }),
            Ok((status, body)) => Err(Fail::Status(Resp { status, body })),
            Err(_) => Err(Fail::Transport),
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
#[cfg(not(target_arch = "wasm32"))]
pub fn spawn(job: impl Future<Output = ()> + Send + 'static) {
    std::thread::spawn(move || pollster::block_on(job));
}

#[cfg(target_arch = "wasm32")]
pub fn spawn(job: impl Future<Output = ()> + 'static) {
    wasm_bindgen_futures::spawn_local(job);
}

/// Attend, dans un travail de fond.
#[cfg(not(target_arch = "wasm32"))]
pub async fn sleep(secs: u32) {
    std::thread::sleep(std::time::Duration::from_secs(secs as u64));
}

#[cfg(target_arch = "wasm32")]
pub async fn sleep(secs: u32) {
    let wait = js_sys::Promise::new(&mut |done, _| {
        if let Some(w) = web_sys::window() {
            let _ = w.set_timeout_with_callback_and_timeout_and_arguments_0(&done, secs as i32 * 1000);
        }
    });
    let _ = wasm_bindgen_futures::JsFuture::from(wait).await;
}

/// G21 : ouvre un lien du chat dans le navigateur du systeme (seulement http et https ; le lien passe en argument,
/// jamais dans une ligne de commande interpretee).
pub fn open_url(url: &str) -> bool {
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return false;
    }
    #[cfg(target_arch = "wasm32")]
    {
        web_sys::window().is_some_and(|w| w.open_with_url_and_target(url, "_blank").is_ok())
    }
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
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
    #[cfg(not(any(target_arch = "wasm32", target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        false
    }
}

/// G108 : ouvre un dossier ou un fichier du jeu dans le gestionnaire de fichiers (le clic sur « Profilage enregistre »
/// ou sur une capture, OPEN_FILE de Minecraft). Seulement un chemin relatif du dossier du jeu, sans `..`, qui existe ;
/// il passe en argument, jamais dans une ligne de commande interpretee.
pub fn open_path(path: &str) -> bool {
    if !path_allowed(path) {
        return false;
    }
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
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
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        false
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
    #[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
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
            if let Ok(mut child) = std::process::Command::new(cmd).args(*args).stdin(std::process::Stdio::piped()).spawn() {
                if let Some(mut pipe) = child.stdin.take() {
                    let _ = pipe.write_all(text.as_bytes());
                }
                return child.wait().is_ok_and(|s| s.success());
            }
        }
        false
    }
    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
    {
        let _ = text;
        false
    }
}

/// Lit un fichier du joueur (reglages, skin). Dans un navigateur : la memoire du site.
pub fn load(path: &str) -> Option<Vec<u8>> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        std::fs::read(path).ok()
    }
    #[cfg(target_arch = "wasm32")]
    {
        use base64::Engine;
        let text = web_sys::window()?.local_storage().ok()??.get_item(&format!("epicube-craft/{path}")).ok()??;
        base64::engine::general_purpose::STANDARD.decode(text).ok()
    }
}

/// Ecrit un fichier du joueur, en creant son dossier.
pub fn store(path: &str, data: &[u8]) -> Result<(), String> {
    #[cfg(not(target_arch = "wasm32"))]
    {
        if let Some(dir) = std::path::Path::new(path).parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        std::fs::write(path, data).map_err(|e| e.to_string())
    }
    #[cfg(target_arch = "wasm32")]
    {
        use base64::Engine;
        let text = base64::engine::general_purpose::STANDARD.encode(data);
        let store = web_sys::window().and_then(|w| w.local_storage().ok().flatten()).ok_or("le navigateur refuse de garder les réglages")?;
        store.set_item(&format!("epicube-craft/{path}"), &text).map_err(|_| "le navigateur refuse de garder les réglages".to_string())
    }
}

//! Kit de création de mods Rust pour Epicube Craft.
//!
//! Un programme Rust se compile en WebAssembly (`cargo build --release --target wasm32-unknown-unknown`).
//! Le fichier obtenu se range :
//! - pour un mod, sous le nom `serveur.wasm` (ce que le mod fait dans le monde, module `server`) ou
//!   `client.wasm` (ce qu'il fait à l'écran du joueur, module `client`) ;
//! - pour un plugin, sous le nom `plugin.wasm` (module `server`, sans contenu ni `Player::send`) ;
//! - pour une extension, sous le nom `extension.wasm` (module `client`, avec `client::extension`).
//!
//! ```ignore
//! use epicube_mod::server::*;
//!
//! epicube_mod::start!(init);
//!
//! fn init() {
//!     on_join(|p| p.tell(&format!("Bienvenue {} !", p.name)));
//!     command("soin", "Rend toute sa vie", |p, _args| {
//!         p.set_health(20.0);
//!         Some("Te voilà guéri.".into())
//!     });
//! }
//! ```
//!
//! Le mod tourne dans un bac à sable : il n'a ni fichiers, ni réseau, ni système. Il n'agit sur le jeu
//! que par les fonctions de ce kit.

pub mod wire;

/// Numéros des fonctions du jeu. Le jeu et le kit doivent s'accorder sur cette liste.
pub mod op {
    // Côté serveur.
    pub const LOG: u32 = 1;
    pub const LISTEN: u32 = 2;
    pub const COMMAND: u32 = 3;
    pub const BLOCK: u32 = 4;
    pub const STORE_GET: u32 = 5;
    pub const STORE_SET: u32 = 6;
    pub const SAY: u32 = 7;
    pub const TELL: u32 = 8;
    pub const PLAYERS: u32 = 9;
    pub const ONLINE: u32 = 10;
    pub const POS: u32 = 11;
    pub const TELEPORT: u32 = 12;
    pub const GIVE: u32 = 13;
    pub const HEALTH: u32 = 14;
    pub const SET_HEALTH: u32 = 15;
    pub const MODE: u32 = 16;
    pub const KICK: u32 = 17;
    pub const SEND: u32 = 18;
    pub const GET_BLOCK: u32 = 19;
    pub const SET_BLOCK: u32 = 20;
    pub const TIME: u32 = 21;
    pub const SET_TIME: u32 = 22;
    pub const ITEM: u32 = 23;
    pub const RECIPE: u32 = 24;
    pub const SMELT: u32 = 25;
    pub const ORE: u32 = 26;
    pub const COUNT: u32 = 27;
    pub const TAKE: u32 = 28;
    pub const HELD: u32 = 29;
    pub const SET_MODE: u32 = 30;
    pub const HUNGER: u32 = 31;
    pub const SET_HUNGER: u32 = 32;
    pub const SPAWN: u32 = 33;
    pub const DROP: u32 = 34;
    pub const EXPLODE: u32 = 35;
    pub const DIMENSION: u32 = 36;
    pub const MOB: u32 = 37;
    pub const SOUND: u32 = 38;
    pub const RULE: u32 = 39;
    pub const DAMAGE: u32 = 40;
    pub const SET_HOME: u32 = 41;
    pub const CLEAR: u32 = 42;
    pub const TOP: u32 = 43;
    pub const FILL: u32 = 44;
    pub const INFO: u32 = 45;
    /// Range des objets dans un coffre (pose s'il n'y en a pas) : x, y, z, objet, nombre.
    pub const CHEST: u32 = 46;
    /// Enchante l'objet que tient le joueur : joueur, enchantement, niveau.
    pub const ENCHANT: u32 = 47;
    /// Prend la pile que tient le joueur : rend son nom, son nombre, et un jeton qui la decrit entiere
    /// (usure et enchantements compris), a rendre tel quel a `GIVE_STACK`.
    pub const TAKE_HELD: u32 = 48;
    /// Donne au joueur la pile que decrit un jeton rendu par `TAKE_HELD`.
    pub const GIVE_STACK: u32 = 49;
    /// Lance un événement à tous les mods et plugins qui l'écoutent : nom (avec « : »), texte.
    pub const EMIT: u32 = 50;
    /// Le joueur est-il opérateur du serveur (ou l'hôte de la partie) ?
    pub const IS_OP: u32 = 51;
    /// Un réglage du fichier de configuration du mod ou du plugin : clé.
    pub const CONFIG: u32 = 52;
    /// Les mods et plugins chargés : rend, pour chacun, son identifiant et sa version ; ou, pour un identifiant
    /// donné, sa version (rien s'il n'est pas là).
    pub const LOADED: u32 = 53;
    /// Déclare un monde : id, nom, jour, météo, lits, chaud, plafond, échelle, puis ses couches de bas en haut (bloc,
    /// épaisseur) ; sans couches, le relief du jeu sur une autre graine. Rend son nom complet.
    pub const WORLD: u32 = 54;
    /// Envoie un joueur dans un monde : joueur, mot du monde, puis x, y, z s'il y a un endroit précis.
    pub const TRAVEL: u32 = 55;
    /// Où tourne le script : « serveur », « plugin », « client » ou « extension » (un mod Go porte ses deux côtés
    /// dans un seul fichier, `mod.wasm`).
    pub const SIDE: u32 = 90;
    /// Le script signale l'erreur qui arrête l'appel en cours (une panique Go rattrapée) : son message.
    pub const FAIL: u32 = 91;
    // Côté client.
    pub const C_LOG: u32 = 100;
    pub const C_SEND: u32 = 102;
    pub const C_CHAT: u32 = 103;
    pub const C_POS: u32 = 104;
    pub const C_TEXT: u32 = 105;
    pub const C_RECT: u32 = 106;
    pub const C_SCREEN: u32 = 107;
    pub const C_TEXT_WIDTH: u32 = 108;
    pub const C_OPEN: u32 = 109;
    pub const C_CLOSE: u32 = 110;
    pub const C_MOUSE: u32 = 111;
    pub const C_IMAGE: u32 = 112;
    pub const C_ICON: u32 = 113;
    pub const C_SOUND: u32 = 114;
    /// Un quadrilatère : quatre coins (x, y), puis une couleur (r, v, b, a) par coin.
    pub const C_QUAD: u32 = 115;
    /// Une grille de cases colorées : x, y, largeur d'une case, hauteur d'une case, colonnes, puis les couleurs
    /// en texte hexadécimal « rrggbbaa » à la suite, rangée après rangée.
    pub const C_GRID: u32 = 116;
    // Extensions seulement : ce que voit le joueur.
    pub const E_FPS: u32 = 500;
    pub const E_PING: u32 = 501;
    pub const E_TIME: u32 = 502;
    pub const E_DIMENSION: u32 = 503;
    pub const E_HEALTH: u32 = 504;
    pub const E_FOOD: u32 = 505;
    pub const E_LOOK: u32 = 506;
    pub const E_HELD: u32 = 507;
    pub const E_ARMOR: u32 = 508;
    pub const E_MODE: u32 = 509;
    /// Un réglage de l'extension (la roue à côté de son interrupteur) : clé.
    pub const E_SETTING: u32 = 510;
    /// Les colonnes du monde vues du ciel : x, z (le coin), largeur, profondeur, plafond (grotte) ou rien. Rend un
    /// texte hexadécimal « rrggbbhhhh » par colonne (hhhh : la hauteur plus 64), « ---------- » pour une
    /// colonne pas encore chargée.
    pub const E_MAP: u32 = 511;
    /// Les joueurs et les créatures autour : portée. Rend, pour chacun, sa sorte (« joueur », « hostile »,
    /// « creature »), x et z.
    pub const E_NEARBY: u32 = 512;
    /// Le plafond au-dessus du joueur, s'il est sous terre (ou dans un monde à plafond) ; rien sinon.
    pub const E_CAVE: u32 = 513;
    /// Vision nocturne pour cette image : la lumière, de 0 à 1.
    pub const E_NIGHT: u32 = 514;
    /// La place prise par l'extension, pour que le jeu range le reste autour : zone (« haut », « droite »,
    /// « notifications », « bas-droite »), puis une ou deux mesures.
    pub const E_RESERVE: u32 = 515;
    /// L'écran d'informations (F3) est-il ouvert ?
    pub const E_DEBUG: u32 = 516;
    /// Combien le joueur porte de cet objet : numéro.
    pub const E_COUNT: u32 = 517;
    /// L'objet de la main gauche, comme E_HELD.
    pub const E_OFFHAND: u32 = 518;
    /// Position exacte du joueur (x, y, z) et du monde chargé.
    pub const E_PLAYER_POS: u32 = 519;
    pub const E_XP: u32 = 520;
    pub const E_AIR: u32 = 521;
    pub const E_ARMOR_POINTS: u32 = 522;
    pub const E_ABSORPTION: u32 = 523;
    pub const E_EFFECTS: u32 = 524;
    pub const E_COOLDOWN: u32 = 525;
    pub const E_USING: u32 = 526;
    pub const E_SLOT: u32 = 527;
    pub const E_SELECTED: u32 = 528;
    pub const E_MOTION: u32 = 529;
    pub const E_STATE: u32 = 530;
    pub const E_MOUNT: u32 = 531;
    pub const E_BIOME: u32 = 532;
    pub const E_LIGHT: u32 = 533;
    pub const E_PLAYERS: u32 = 534;
    pub const E_TARGET: u32 = 535;
    pub const E_ENTITIES: u32 = 536;
    pub const E_BLOCK: u32 = 537;
    pub const E_HIDE: u32 = 538;
    pub const E_LAYOUT: u32 = 539;
    // Vague 2 : la fiche d'un objet, les ecrans du jeu et leurs info-bulles, le contenu du jeu.
    pub const E_ITEM: u32 = 540;
    pub const E_DIG: u32 = 541;
    pub const E_HOVER: u32 = 542;
    pub const E_WINDOW: u32 = 543;
    pub const E_TIP: u32 = 544;
    pub const E_RECIPES: u32 = 545;
    pub const E_ITEMS: u32 = 546;
    pub const E_TRADES: u32 = 547;
    pub const E_EXPLOITS: u32 = 548;
    pub const E_MISSING: u32 = 549;
    pub const E_STATS: u32 = 550;
    pub const E_ASK: u32 = 551;
    pub const E_SATIETY: u32 = 552;
    pub const E_BUTTONS: u32 = 553;
    pub const E_TABS: u32 = 554;
    pub const E_SLOTS: u32 = 555;
    pub const E_ABOVE: u32 = 556;
    // Vague 3 : la mémoire et les fichiers, les touches, le dessin dans le monde.
    pub const E_LOAD: u32 = 557;
    pub const E_STORE: u32 = 558;
    pub const E_KEYS: u32 = 559;
    pub const E_FILES: u32 = 560;
    pub const E_READ_FILE: u32 = 561;
    pub const E_WRITE_FILE: u32 = 562;
    pub const E_OPEN_FILES: u32 = 563;
    pub const E_PLACE: u32 = 564;
    pub const E_KEY_DOWN: u32 = 565;
    pub const E_MODIFIERS: u32 = 566;
    pub const E_PRESSED: u32 = 567;
    pub const E_HOLD_WHEEL: u32 = 568;
    pub const E_PROJECT: u32 = 569;
    pub const E_VISIBLE: u32 = 570;
    pub const E_W_BOX: u32 = 571;
    pub const E_W_LINE: u32 = 572;
    pub const E_W_FACE: u32 = 573;
    pub const E_W_GHOST: u32 = 574;
    // Vague 4 : la caméra.
    pub const E_ZOOM: u32 = 575;
    pub const E_ORBIT: u32 = 576;
    pub const E_FREE_CAM: u32 = 577;
    pub const E_ROLL: u32 = 578;
    pub const E_FREEZE: u32 = 579;
    pub const E_LOCK_LOOK: u32 = 580;
    pub const E_MOUSE_LOOK: u32 = 581;
    // Vague 5 : agir comme le joueur (C15), le chat (C16), les effets montrés chez soi (C17).
    pub const E_PRESS: u32 = 600;
    pub const E_HOLD: u32 = 601;
    pub const E_CLICK_SLOT: u32 = 602;
    pub const E_SWAP_SLOT: u32 = 603;
    pub const E_SELECT: u32 = 604;
    pub const E_LOOK_AT: u32 = 605;
    pub const E_PUT: u32 = 606;
    pub const E_ATTACK: u32 = 607;
    pub const E_SAY: u32 = 608;
    pub const E_TRADE: u32 = 609;
    pub const E_LOCK: u32 = 610;
    pub const E_WALK: u32 = 611;
    pub const E_THROUGH_PLANTS: u32 = 612;
    pub const E_CAN_ACT: u32 = 613;
    pub const E_PENDING: u32 = 614;
    pub const E_CHAT_REWRITE: u32 = 615;
    pub const E_CHAT_HIDE: u32 = 616;
    pub const E_CHAT_INPUT: u32 = 617;
    pub const E_SET_CHAT_INPUT: u32 = 618;
    pub const E_CHAT_HEADS: u32 = 619;
    pub const E_HIDE_ENTITY: u32 = 620;
    pub const E_LOCAL_HIT: u32 = 621;
    pub const E_CRAFT: u32 = 622;
    pub const E_KEY_NAME: u32 = 623;
    pub const E_LOAD_OF: u32 = 624;
    pub const E_FILES_OF: u32 = 625;
    pub const E_READ_FILE_OF: u32 = 626;
    pub const E_IN_GAME: u32 = 627;
    pub const E_MY_NAME: u32 = 628;
}

/// Ce que le jeu demande au mod : traiter un événement, ou exécuter une commande.
pub mod kind {
    pub const EVENT: u32 = 0;
    pub const COMMAND: u32 = 1;
}

pub use wire::Val;

mod guest;
pub use guest::{call, on};

#[doc(hidden)]
pub use guest::__handle;

/// Déclare la fonction de démarrage du mod, appelée une fois à son chargement.
#[macro_export]
macro_rules! start {
    ($init:path) => {
        #[no_mangle]
        pub extern "C" fn ec_init() {
            $init();
        }
        #[no_mangle]
        pub extern "C" fn ec_alloc(len: u32) -> u32 {
            $crate::wire::alloc(len)
        }
        #[no_mangle]
        pub extern "C" fn ec_handle(kind: u32, ptr: u32, len: u32) -> u64 {
            $crate::__handle(kind, ptr, len)
        }
    };
}

/// Un joueur connecté.
#[derive(Clone, Debug, PartialEq)]
pub struct Player {
    pub id: u32,
    pub name: String,
}

fn text(v: Vec<Val>) -> Option<String> {
    match v.into_iter().next() {
        Some(Val::Str(s)) => Some(s),
        _ => None,
    }
}

fn yes(v: Vec<Val>) -> bool {
    matches!(v.first(), Some(Val::Bool(true)))
}

/// Fonctions d'un mod côté serveur (`serveur.wasm`).
pub mod server {
    use super::*;
    pub use super::{Player, Val};

    impl Player {
        fn id(&self) -> Val {
            Val::Num(self.id as f64)
        }
        /// Position du joueur, ou None s'il est parti.
        pub fn pos(&self) -> Option<[f64; 3]> {
            match call(op::POS, &[self.id()])[..] {
                [Val::Num(x), Val::Num(y), Val::Num(z)] => Some([x, y, z]),
                _ => None,
            }
        }
        pub fn teleport(&self, x: f64, y: f64, z: f64) -> bool {
            yes(call(op::TELEPORT, &[self.id(), x.into(), y.into(), z.into()]))
        }
        /// Donne `n` exemplaires d'un objet : son mot dans `/donner`, ou « mod:bloc ».
        pub fn give(&self, item: &str, n: u32) -> bool {
            yes(call(op::GIVE, &[self.id(), item.into(), (n as f64).into()]))
        }
        /// Écrit une ligne dans le chat de ce joueur.
        pub fn tell(&self, text: &str) {
            call(op::TELL, &[self.id(), text.into()]);
        }
        pub fn health(&self) -> Option<f64> {
            match call(op::HEALTH, &[self.id()])[..] {
                [Val::Num(v)] => Some(v),
                _ => None,
            }
        }
        /// Vie de 0 à 20.
        pub fn set_health(&self, v: f64) {
            call(op::SET_HEALTH, &[self.id(), v.into()]);
        }
        /// Mode de jeu : « survie », « creatif », « aventure » ou « spectateur ».
        pub fn mode(&self) -> Option<String> {
            text(call(op::MODE, &[self.id()]))
        }
        pub fn kick(&self, reason: &str) {
            call(op::KICK, &[self.id(), reason.into()]);
        }
        /// Envoie un message au script client de ce mod, chez ce joueur.
        pub fn send(&self, name: &str, data: &str) {
            call(op::SEND, &[self.id(), name.into(), data.into()]);
        }
        pub fn online(&self) -> bool {
            yes(call(op::ONLINE, &[self.id()]))
        }
        /// Nombre d'exemplaires de cet objet dans son inventaire.
        pub fn count(&self, item: &str) -> u32 {
            match call(op::COUNT, &[self.id(), item.into()])[..] {
                [Val::Num(n)] => n as u32,
                _ => 0,
            }
        }
        /// Lui prend `n` exemplaires d'un objet ; `false`, et rien n'est pris, s'il n'en a pas assez.
        pub fn take(&self, item: &str, n: u32) -> bool {
            yes(call(op::TAKE, &[self.id(), item.into(), (n as f64).into()]))
        }
        /// Objet tenu en main.
        pub fn held(&self) -> Option<String> {
            text(call(op::HELD, &[self.id()]))
        }
        /// Change son mode de jeu : « survie », « creatif », « aventure » ou « spectateur ».
        pub fn set_mode(&self, mode: &str) {
            call(op::SET_MODE, &[self.id(), mode.into()]);
        }
        pub fn hunger(&self) -> Option<f64> {
            match call(op::HUNGER, &[self.id()])[..] {
                [Val::Num(v)] => Some(v),
                _ => None,
            }
        }
        /// Faim de 0 à 20.
        pub fn set_hunger(&self, v: f64) {
            call(op::SET_HUNGER, &[self.id(), v.into()]);
        }
        /// Monde où il se trouve : 0 le monde ordinaire, 1 Yomi, 2 Takamagahara.
        pub fn dimension(&self) -> u8 {
            match call(op::DIMENSION, &[self.id()])[..] {
                [Val::Num(d)] => d as u8,
                _ => 0,
            }
        }
        /// Lui retire de la vie, sans que son armure n'y change rien (une zone interdite, un piège).
        pub fn damage(&self, amount: f64) {
            call(op::DAMAGE, &[self.id(), amount.into()]);
        }
        /// Fixe l'endroit où il revient après sa mort.
        pub fn set_home(&self, x: f64, y: f64, z: f64) {
            call(op::SET_HOME, &[self.id(), x.into(), y.into(), z.into()]);
        }
        /// Vide son inventaire et retire son armure.
        pub fn clear(&self) {
            call(op::CLEAR, &[self.id()]);
        }
        /// Affiche un message au centre de son écran.
        pub fn info(&self, text: &str) {
            call(op::INFO, &[self.id(), text.into()]);
        }
        /// Lui fait entendre un bruitage : un son du jeu, ou « mod:fichier ».
        pub fn sound(&self, name: &str, volume: f64) {
            call(op::SOUND, &[self.id(), name.into(), volume.into()]);
        }
        /// Opérateur du serveur (ou hôte de la partie) : de quoi réserver une commande aux administrateurs.
        pub fn is_op(&self) -> bool {
            yes(call(op::IS_OP, &[self.id()]))
        }
    }

    /// Lance un événement aux autres mods et plugins (et à soi-même) : `name` a la forme « auteur:evenement ».
    /// Il est livré une fois l'appel en cours fini, à ceux qui l'écoutent par [`on_event`].
    pub fn emit(name: &str, data: &str) {
        call(op::EMIT, &[name.into(), data.into()]);
    }

    /// Écoute un événement lancé par un mod ou un plugin ([`emit`]) : la fonction reçoit son texte et
    /// l'identifiant de qui l'a lancé.
    pub fn on_event(name: &str, f: impl Fn(&str, &str) + 'static) {
        on(name, move |a| {
            f(word(a.first()), word(a.get(1)));
            true
        });
    }

    /// La version d'un mod ou d'un plugin chargé sur ce serveur, ou None s'il n'y est pas.
    pub fn loaded(id: &str) -> Option<String> {
        text(call(op::LOADED, &[id.into()]))
    }

    /// Tous les mods et plugins chargés : (identifiant, version).
    pub fn loaded_all() -> Vec<(String, String)> {
        call(op::LOADED, &[])
            .chunks(2)
            .filter_map(|c| match c {
                [Val::Str(id), Val::Str(v)] => Some((id.clone(), v.clone())),
                _ => None,
            })
            .collect()
    }

    /// La configuration : le `config.json` du mod ou du plugin, recouvert par celui de l'administrateur
    /// (`plugins/config/<id>.json` ou `mods/config/<id>.json`, créé au premier lancement).
    pub mod config {
        use super::*;
        /// La valeur brute d'une clé (un tableau ou un objet arrive en texte JSON).
        pub fn get(key: &str) -> Option<Val> {
            call(op::CONFIG, &[key.into()]).into_iter().next().filter(|v| *v != Val::Nil)
        }
        pub fn text(key: &str, default: &str) -> String {
            match get(key) {
                Some(Val::Str(s)) => s,
                Some(Val::Num(n)) => n.to_string(),
                Some(Val::Bool(b)) => b.to_string(),
                _ => default.to_string(),
            }
        }
        pub fn num(key: &str, default: f64) -> f64 {
            match get(key) {
                Some(Val::Num(n)) => n,
                Some(Val::Str(s)) => s.trim().parse().unwrap_or(default),
                _ => default,
            }
        }
        pub fn bool(key: &str, default: bool) -> bool {
            match get(key) {
                Some(Val::Bool(b)) => b,
                Some(Val::Str(s)) => matches!(s.as_str(), "oui" | "true" | "1"),
                Some(Val::Num(n)) => n != 0.0,
                _ => default,
            }
        }
        /// Une liste (`["a", "b"]` ou `[1, 2]`), ses éléments en texte ; vide si la clé manque ou n'est pas une
        /// liste.
        pub fn list(key: &str) -> Vec<String> {
            match get(key) {
                Some(Val::Str(s)) => json_list(&s),
                _ => Vec::new(),
            }
        }
        /// La valeur telle qu'elle est écrite dans le fichier (un objet, une liste), à lire soi-même (serde_json...).
        pub fn json(key: &str) -> String {
            match get(key) {
                Some(Val::Str(s)) if s.starts_with('[') || s.starts_with('{') => s,
                Some(Val::Str(s)) => format!("{s:?}"),
                Some(Val::Num(n)) => n.to_string(),
                Some(Val::Bool(b)) => b.to_string(),
                _ => "null".into(),
            }
        }
        /// Lit une liste JSON de textes, nombres ou booléens (sans listes ni objets dedans).
        pub(crate) fn json_list(s: &str) -> Vec<String> {
            let s = s.trim();
            let Some(inner) = s.strip_prefix('[').and_then(|r| r.strip_suffix(']')) else { return Vec::new() };
            let mut out = Vec::new();
            let mut chars = inner.trim().chars().peekable();
            loop {
                while chars.peek().is_some_and(|c| c.is_whitespace() || *c == ',') {
                    chars.next();
                }
                let Some(&c) = chars.peek() else { break };
                if c == '"' {
                    chars.next();
                    let mut item = String::new();
                    loop {
                        match chars.next() {
                            None => return out,
                            Some('"') => break,
                            Some('\\') => match chars.next() {
                                Some('n') => item.push('\n'),
                                Some('t') => item.push('\t'),
                                Some(o) => item.push(o),
                                None => return out,
                            },
                            Some(o) => item.push(o),
                        }
                    }
                    out.push(item);
                } else {
                    let mut item = String::new();
                    while let Some(&o) = chars.peek() {
                        if o == ',' {
                            break;
                        }
                        item.push(o);
                        chars.next();
                    }
                    out.push(item.trim().to_string());
                }
            }
            out
        }
        /// Les clés du fichier.
        pub fn keys() -> Vec<String> {
            call(op::CONFIG, &[]).into_iter().filter_map(|v| if let Val::Str(s) = v { Some(s) } else { None }).collect()
        }
    }

    /// Écrit dans le journal du serveur.
    pub fn log(text: &str) {
        call(op::LOG, &[text.into()]);
    }

    /// Affiche un message au centre de l'écran de tous les joueurs.
    pub fn announce(text: &str) {
        call(op::INFO, &[Val::Nil, text.into()]);
    }

    /// Règles de la partie, qu'un mode de jeu peut changer.
    pub mod rules {
        use super::*;
        /// Combat entre joueurs.
        pub fn pvp(on: bool) {
            call(op::RULE, &["pvp".into(), Val::Bool(on)]);
        }
        /// La vie remonte toute seule quand on a bien mangé.
        pub fn regen(on: bool) {
            call(op::RULE, &["regen".into(), Val::Bool(on)]);
        }
        /// Les créatures naissent d'elles-mêmes dans le monde.
        pub fn mobs(on: bool) {
            call(op::RULE, &["mobs".into(), Val::Bool(on)]);
        }
    }

    /// Écrit une ligne dans le chat de tous les joueurs.
    pub fn say(text: &str) {
        call(op::SAY, &[text.into()]);
    }

    pub fn players() -> Vec<Player> {
        call(op::PLAYERS, &[])
            .chunks(2)
            .filter_map(|c| match c {
                [Val::Num(id), Val::Str(name)] => Some(Player { id: *id as u32, name: name.clone() }),
                _ => None,
            })
            .collect()
    }

    fn player_of(vals: &[Val]) -> Option<Player> {
        match vals {
            [Val::Num(id), Val::Str(name), ..] => Some(Player { id: *id as u32, name: name.clone() }),
            _ => None,
        }
    }

    fn word(v: Option<&Val>) -> &str {
        match v {
            Some(Val::Str(s)) => s,
            _ => "",
        }
    }

    fn cell(a: &[Val]) -> [i32; 3] {
        let n = |i: usize| match a.get(i) {
            Some(Val::Num(v)) => *v as i32,
            _ => 0,
        };
        [n(0), n(1), n(2)]
    }

    pub fn on_join(f: impl Fn(&Player) + 'static) {
        on("join", move |a| {
            if let Some(p) = player_of(a) {
                f(&p);
            }
            true
        });
    }

    pub fn on_leave(f: impl Fn(&Player) + 'static) {
        on("leave", move |a| {
            if let Some(p) = player_of(a) {
                f(&p);
            }
            true
        });
    }

    /// Un joueur écrit dans le chat. Renvoyer `false` : le message n'est pas diffusé.
    pub fn on_chat(f: impl Fn(&Player, &str) -> bool + 'static) {
        on("chat", move |a| player_of(a).is_none_or(|p| f(&p, word(a.get(2)))));
    }

    /// Un joueur casse un bloc. Renvoyer `false` : le bloc reste en place.
    pub fn on_break(f: impl Fn(&Player, [i32; 3], &str) -> bool + 'static) {
        on("break", move |a| player_of(a).is_none_or(|p| f(&p, cell(&a[2..]), word(a.get(5)))));
    }

    /// Un joueur pose un bloc. Renvoyer `false` : le bloc n'est pas posé.
    pub fn on_place(f: impl Fn(&Player, [i32; 3], &str) -> bool + 'static) {
        on("place", move |a| player_of(a).is_none_or(|p| f(&p, cell(&a[2..]), word(a.get(5)))));
    }

    /// Vingt fois par seconde.
    pub fn on_tick(f: impl Fn() + 'static) {
        on("tick", move |_| {
            f();
            true
        });
    }

    /// Un joueur fait un clic droit en tenant un objet. Renvoyer `false` : le jeu n'en fait rien.
    pub fn on_use(f: impl Fn(&Player, &str) -> bool + 'static) {
        on("use", move |a| player_of(a).is_none_or(|p| f(&p, word(a.get(2)))));
    }

    /// Un joueur fait un clic droit sur un bloc. Renvoyer `false` : le jeu n'en fait rien.
    pub fn on_interact(f: impl Fn(&Player, [i32; 3], &str) -> bool + 'static) {
        on("interact", move |a| player_of(a).is_none_or(|p| f(&p, cell(&a[2..]), word(a.get(5)))));
    }

    /// Un joueur meurt ; `killer` : le pseudo du joueur qui l'a tué, ou vide.
    pub fn on_death(f: impl Fn(&Player, &str) + 'static) {
        on("death", move |a| {
            if let Some(p) = player_of(a) {
                f(&p, word(a.get(2)));
            }
            true
        });
    }

    pub fn on_respawn(f: impl Fn(&Player) + 'static) {
        on("respawn", move |a| {
            if let Some(p) = player_of(a) {
                f(&p);
            }
            true
        });
    }

    /// Une créature meurt : son nom (« cerf », « oni », « mod:golem »...) et l'endroit.
    pub fn on_mob_death(f: impl Fn(&str, [f64; 3]) + 'static) {
        on("mob_death", move |a| {
            let n = |i: usize| match a.get(i) {
                Some(Val::Num(v)) => *v,
                _ => 0.0,
            };
            f(word(a.first()), [n(1), n(2), n(3)]);
            true
        });
    }

    /// Message envoyé par le script client de ce mod.
    pub fn on_message(f: impl Fn(&Player, &str, &str) + 'static) {
        on("message", move |a| {
            if let Some(p) = player_of(a) {
                f(&p, word(a.get(2)), word(a.get(3)));
            }
            true
        });
    }

    /// Déclare la commande `/name`. La fonction reçoit le joueur et le reste de la ligne ;
    /// ce qu'elle renvoie lui est affiché.
    pub fn command(name: &str, help: &str, f: impl Fn(&Player, &str) -> Option<String> + 'static) {
        let name = text(call(op::COMMAND, &[name.into(), help.into()])).unwrap_or_else(|| name.to_string());
        guest::add_command(name, Box::new(move |a| player_of(a).and_then(|p| f(&p, word(a.get(2))))));
    }

    /// Outil qui accélère le minage d'un bloc.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum Tool {
        None,
        Pick,
        Axe,
        Shovel,
    }

    /// Ce que laisse un bloc cassé.
    #[derive(Clone, Debug, PartialEq)]
    pub enum Drop {
        /// Le bloc lui-même.
        Itself,
        Nothing,
        /// Un autre objet : son mot dans `/donner`, ou « mod:bloc ».
        Item(String),
    }

    /// Un bloc ajouté par le mod.
    #[derive(Clone, Debug)]
    pub struct Block {
        id: String,
        name: String,
        top: String,
        side: String,
        bottom: String,
        hardness: f64,
        light: u8,
        tool: Tool,
        transparent: bool,
        drop: Drop,
        plant: bool,
    }

    impl Block {
        /// `id` : minuscules, chiffres et tirets. La texture par défaut est `textures/<id>.png`.
        pub fn new(id: &str) -> Block {
            let file = format!("{id}.png");
            Block { id: id.into(), name: id.into(), top: file.clone(), side: file.clone(), bottom: file, hardness: 1.0, light: 0, tool: Tool::None, transparent: false, drop: Drop::Itself, plant: false }
        }
        pub fn name(mut self, name: &str) -> Block {
            self.name = name.into();
            self
        }
        /// Une image pour toutes les faces, prise dans le dossier `textures` du mod.
        pub fn texture(mut self, file: &str) -> Block {
            (self.top, self.side, self.bottom) = (file.into(), file.into(), file.into());
            self
        }
        /// Une image pour le dessus, une pour les côtés, une pour le dessous.
        pub fn textures(mut self, top: &str, side: &str, bottom: &str) -> Block {
            (self.top, self.side, self.bottom) = (top.into(), side.into(), bottom.into());
            self
        }
        /// Dureté : 1 = terre battue, 2 = bois, 3 = minerai ; négative = incassable.
        pub fn hardness(mut self, h: f64) -> Block {
            self.hardness = h;
            self
        }
        /// Lumière émise, de 0 à 15.
        pub fn light(mut self, l: u8) -> Block {
            self.light = l;
            self
        }
        pub fn tool(mut self, t: Tool) -> Block {
            self.tool = t;
            self
        }
        /// Laisse passer la lumière, comme le verre.
        pub fn transparent(mut self, yes: bool) -> Block {
            self.transparent = yes;
            self
        }
        pub fn drop(mut self, d: Drop) -> Block {
            self.drop = d;
            self
        }
        /// Une plante : deux plans croisés, que l'on traverse, au lieu d'un cube.
        pub fn plant(mut self, yes: bool) -> Block {
            self.plant = yes;
            self
        }
    }

    pub mod blocks {
        use super::*;
        /// Ajoute un bloc au jeu, au chargement du mod. Renvoie son nom complet, « mod:bloc ».
        pub fn register(b: Block) -> String {
            let tool = match b.tool {
                Tool::None => "",
                Tool::Pick => "pick",
                Tool::Axe => "axe",
                Tool::Shovel => "shovel",
            };
            let drop = match &b.drop {
                Drop::Itself => Val::Nil,
                Drop::Nothing => Val::Bool(false),
                Drop::Item(word) => Val::Str(word.clone()),
            };
            let args = [
                b.id.as_str().into(),
                b.name.as_str().into(),
                b.top.as_str().into(),
                b.side.as_str().into(),
                b.bottom.as_str().into(),
                b.hardness.into(),
                (b.light as f64).into(),
                tool.into(),
                Val::Bool(b.transparent),
                drop,
                if b.plant { "plante".into() } else { Val::Nil },
            ];
            text(call(op::BLOCK, &args)).unwrap_or_default()
        }
    }

    /// Genre d'outil d'un objet.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub enum ToolKind {
        Pick,
        Axe,
        Shovel,
        Sword,
        Hoe,
    }

    /// Un objet ajouté par le mod.
    #[derive(Clone, Debug)]
    pub struct Item {
        id: String,
        name: String,
        texture: String,
        stack: u8,
        food: f64,
        saturation: f64,
        fuel: f64,
        durability: u32,
        tool: Option<(ToolKind, u8)>,
        damage: f64,
    }

    impl Item {
        /// `id` : minuscules, chiffres et tirets. L'icône par défaut est `textures/<id>.png`.
        pub fn new(id: &str) -> Item {
            Item { id: id.into(), name: id.into(), texture: format!("{id}.png"), stack: 64, food: 0.0, saturation: 0.0, fuel: 0.0, durability: 0, tool: None, damage: 0.0 }
        }
        pub fn name(mut self, name: &str) -> Item {
            self.name = name.into();
            self
        }
        pub fn texture(mut self, file: &str) -> Item {
            self.texture = file.into();
            self
        }
        /// Taille d'une pile, de 1 à 64.
        pub fn stack(mut self, n: u8) -> Item {
            self.stack = n;
            self
        }
        /// Un aliment : la faim qu'il rend, et la réserve qui retarde la faim suivante.
        pub fn food(mut self, hunger: f64, saturation: f64) -> Item {
            (self.food, self.saturation) = (hunger, saturation);
            self
        }
        /// Un combustible : secondes de feu dans un four.
        pub fn fuel(mut self, seconds: f64) -> Item {
            self.fuel = seconds;
            self
        }
        /// Un outil : son genre, son niveau (0 bois, 1 pierre, 2 fer, 3 diamant, 4 tamahagane) et son nombre d'usages.
        pub fn tool(mut self, kind: ToolKind, tier: u8, durability: u32) -> Item {
            (self.tool, self.durability) = (Some((kind, tier)), durability);
            self
        }
        /// Une arme : ses dégâts et son nombre d'usages.
        pub fn weapon(mut self, damage: f64, durability: u32) -> Item {
            (self.damage, self.durability) = (damage, durability);
            self
        }
    }

    pub mod items {
        use super::*;
        /// Ajoute un objet au jeu, au chargement du mod. Renvoie son nom complet, « mod:objet ».
        pub fn register(i: Item) -> String {
            let (tool, tier) = match i.tool {
                Some((k, tier)) => {
                    let word = match k {
                        ToolKind::Pick => "pick",
                        ToolKind::Axe => "axe",
                        ToolKind::Shovel => "shovel",
                        ToolKind::Sword => "sword",
                        ToolKind::Hoe => "hoe",
                    };
                    (Val::from(word), tier)
                }
                None => (Val::Nil, 0),
            };
            let args = [
                i.id.as_str().into(),
                i.name.as_str().into(),
                i.texture.as_str().into(),
                (i.stack as f64).into(),
                i.food.into(),
                i.saturation.into(),
                i.fuel.into(),
                (i.durability as f64).into(),
                tool,
                (tier as f64).into(),
                i.damage.into(),
            ];
            text(call(op::ITEM, &args)).unwrap_or_default()
        }
    }

    pub mod recipes {
        use super::*;
        /// Recette d'artisanat : un dessin de 1 à 3 lignes, et l'objet que désigne chaque lettre.
        ///
        /// ```ignore
        /// recipes::shaped("pioche", 1, &["RRR", " B ", " B "], &[('R', "rubis"), ('B', "baton")]);
        /// ```
        pub fn shaped(output: &str, count: u8, pattern: &[&str], key: &[(char, &str)]) {
            let w = pattern.first().map_or(0, |l| l.chars().count());
            let mut args: Vec<Val> = vec![output.into(), (count as f64).into(), (w as f64).into(), (pattern.len() as f64).into()];
            for line in pattern {
                for c in line.chars() {
                    args.push(key.iter().find(|(k, _)| *k == c).map_or("", |(_, word)| word).into());
                }
            }
            call(op::RECIPE, &args);
        }
        /// Cuisson au four : ce qu'on y met, ce qu'on en tire.
        pub fn smelt(input: &str, output: &str) {
            call(op::SMELT, &[input.into(), output.into()]);
        }
    }

    /// Un filon que la génération du monde sème dans la roche.
    #[derive(Clone, Debug)]
    pub struct Ore {
        block: String,
        replace: Option<String>,
        veins: u8,
        size: u8,
        min_y: u16,
        max_y: u16,
        dimension: u8,
    }

    impl Ore {
        pub fn new(block: &str) -> Ore {
            Ore { block: block.into(), replace: None, veins: 4, size: 6, min_y: 1, max_y: 64, dimension: 0 }
        }
        /// Bloc que le filon remplace ; par défaut, la roche du lieu.
        pub fn replace(mut self, block: &str) -> Ore {
            self.replace = Some(block.into());
            self
        }
        /// Nombre d'amas par chunk, et de blocs par amas.
        pub fn veins(mut self, veins: u8, size: u8) -> Ore {
            (self.veins, self.size) = (veins, size);
            self
        }
        pub fn height(mut self, min_y: u16, max_y: u16) -> Ore {
            (self.min_y, self.max_y) = (min_y, max_y);
            self
        }
        /// 0 le monde ordinaire, 1 Yomi, 2 Takamagahara.
        pub fn dimension(mut self, d: u8) -> Ore {
            self.dimension = d;
            self
        }
    }

    pub mod worldgen {
        use super::*;
        pub fn ore(o: Ore) {
            let replace = o.replace.as_deref().map_or(Val::Nil, Val::from);
            let n = |v: f64| Val::Num(v);
            call(op::ORE, &[o.block.as_str().into(), replace, n(o.veins as f64), n(o.size as f64), n(o.min_y as f64), n(o.max_y as f64), n(o.dimension as f64)]);
        }
    }

    /// Une créature ajoutée par le mod : le comportement et la silhouette d'une créature du jeu,
    /// avec ses propres caractéristiques.
    #[derive(Clone, Debug)]
    pub struct Mob {
        id: String,
        name: String,
        base: String,
        health: Option<f64>,
        damage: f64,
        scale: f64,
        color: [f64; 3],
        rarity: f64,
        model: String,
        loot: Vec<(String, u8, u8)>,
    }

    impl Mob {
        /// `base` : « cerf », « sanglier », « tanuki », « grue », « oni », « squelette », « araignee »,
        /// « lanterne », « yurei » ou « wanyudo ».
        pub fn new(id: &str, base: &str) -> Mob {
            Mob { id: id.into(), name: id.into(), base: base.into(), health: None, damage: 0.0, scale: 1.0, color: [1.0; 3], rarity: 0.0, model: String::new(), loot: Vec::new() }
        }
        pub fn name(mut self, name: &str) -> Mob {
            self.name = name.into();
            self
        }
        pub fn health(mut self, hp: f64) -> Mob {
            self.health = Some(hp);
            self
        }
        /// Dégâts au contact.
        pub fn damage(mut self, d: f64) -> Mob {
            self.damage = d;
            self
        }
        pub fn scale(mut self, k: f64) -> Mob {
            self.scale = k;
            self
        }
        /// Teinte : rouge, vert, bleu, de 0 à 1.
        pub fn color(mut self, r: f64, g: f64, b: f64) -> Mob {
            self.color = [r, g, b];
            self
        }
        /// Part des créatures de base qui naissent sous cette forme, de 0 à 1.
        pub fn rarity(mut self, p: f64) -> Mob {
            self.rarity = p;
            self
        }
        /// Lui donne son propre modèle : un fichier Blockbench du dossier `modeles` du mod.
        pub fn model(mut self, file: &str) -> Mob {
            self.model = file.into();
            self
        }
        /// Ajoute un objet à son butin.
        pub fn loot(mut self, item: &str, min: u8, max: u8) -> Mob {
            self.loot.push((item.into(), min, max));
            self
        }
    }

    pub mod mobs {
        use super::*;
        /// Ajoute une créature au jeu, au chargement du mod. Renvoie son nom complet, « mod:creature ».
        pub fn register(m: Mob) -> String {
            let mut args: Vec<Val> = vec![
                m.id.as_str().into(),
                m.name.as_str().into(),
                m.base.as_str().into(),
                m.health.map_or(Val::Nil, Val::Num),
                m.damage.into(),
                m.scale.into(),
                m.color[0].into(),
                m.color[1].into(),
                m.color[2].into(),
                m.rarity.into(),
                m.model.as_str().into(),
            ];
            for (item, lo, hi) in &m.loot {
                args.extend([item.as_str().into(), Val::Num(*lo as f64), Val::Num(*hi as f64)]);
            }
            text(call(op::MOB, &args)).unwrap_or_default()
        }
    }

    /// Le monde où se trouve le joueur de l'événement en cours (le monde ordinaire, dans `on_tick`).
    pub mod world {
        use super::*;
        /// Nom du bloc à cet endroit, ou None si cette partie du monde n'est pas chargée.
        pub fn get(x: i32, y: i32, z: i32) -> Option<String> {
            text(call(op::GET_BLOCK, &[(x as f64).into(), (y as f64).into(), (z as f64).into()]))
        }
        pub fn set(x: i32, y: i32, z: i32, block: &str) -> bool {
            yes(call(op::SET_BLOCK, &[(x as f64).into(), (y as f64).into(), (z as f64).into(), block.into()]))
        }
        /// Heure du jour, de 0 à 24.
        pub fn time() -> f64 {
            match call(op::TIME, &[])[..] {
                [Val::Num(h)] => h,
                _ => 0.0,
            }
        }
        pub fn set_time(hour: f64) {
            call(op::SET_TIME, &[hour.into()]);
        }
        /// Fait naître une créature : « cerf », « oni »... ou « mod:creature ».
        pub fn spawn(mob: &str, x: f64, y: f64, z: f64) -> bool {
            yes(call(op::SPAWN, &[mob.into(), x.into(), y.into(), z.into()]))
        }
        /// Laisse tomber des objets à cet endroit.
        pub fn drop(item: &str, n: u32, x: f64, y: f64, z: f64) {
            call(op::DROP, &[item.into(), (n as f64).into(), x.into(), y.into(), z.into()]);
        }
        /// Explosion, d'une puissance de 0,5 à 8.
        pub fn explode(x: f64, y: f64, z: f64, power: f64) {
            call(op::EXPLODE, &[x.into(), y.into(), z.into(), power.into()]);
        }
        /// Hauteur du bloc plein le plus haut de cette colonne (le monde s'y charge au besoin).
        pub fn top(x: i32, z: i32) -> Option<i32> {
            match call(op::TOP, &[(x as f64).into(), (z as f64).into()])[..] {
                [Val::Num(y)] => Some(y as i32),
                _ => None,
            }
        }
        /// Remplit un pavé du même bloc (200 000 blocs au plus) ; renvoie le nombre de blocs posés.
        pub fn fill(from: [i32; 3], to: [i32; 3], block: &str) -> u32 {
            let n = |v: i32| Val::Num(v as f64);
            match call(op::FILL, &[n(from[0]), n(from[1]), n(from[2]), n(to[0]), n(to[1]), n(to[2]), block.into()])[..] {
                [Val::Num(count)] => count as u32,
                _ => 0,
            }
        }
        /// Bruitage entendu autour de cet endroit : un son du jeu, ou « mod:fichier ».
        pub fn sound(name: &str, x: f64, y: f64, z: f64, volume: f64) {
            call(op::SOUND, &[Val::Nil, name.into(), volume.into(), x.into(), y.into(), z.into()]);
        }
    }

    /// Mémoire du mod, enregistrée avec le monde.
    pub mod store {
        use super::*;
        pub fn get(key: &str) -> Option<String> {
            text(call(op::STORE_GET, &[key.into()]))
        }
        pub fn set(key: &str, value: &str) {
            call(op::STORE_SET, &[key.into(), value.into()]);
        }
        pub fn remove(key: &str) {
            call(op::STORE_SET, &[key.into(), Val::Nil]);
        }

        /// Un réglage choisi par l'hôte (les « reglages » du mod.json) : son texte (« oui », « 20 », « normal »), ou
        /// None s'il a gardé la valeur par défaut.
        pub fn reglage(key: &str) -> Option<String> {
            get(&format!("reglage.{key}"))
        }

        /// Un réglage oui/non, sinon `default`.
        pub fn reglage_bool(key: &str, default: bool) -> bool {
            reglage(key).map_or(default, |v| matches!(v.as_str(), "oui" | "1" | "true"))
        }

        /// Un réglage nombre, sinon `default`.
        pub fn reglage_num(key: &str, default: f64) -> f64 {
            reglage(key).and_then(|v| v.parse().ok()).unwrap_or(default)
        }
    }
}

/// Fonctions d'un mod côté client (`client.wasm`).
pub mod client {
    use super::*;
    pub use super::Val;

    pub fn log(text: &str) {
        call(op::C_LOG, &[text.into()]);
    }

    /// Envoie un message au script serveur de ce mod.
    pub fn send(name: &str, data: &str) {
        call(op::C_SEND, &[name.into(), data.into()]);
    }

    /// Écrit une ligne dans le chat du joueur, sans l'envoyer.
    pub fn chat(text: &str) {
        call(op::C_CHAT, &[text.into()]);
    }

    /// Position du joueur.
    pub fn pos() -> [f64; 3] {
        match call(op::C_POS, &[])[..] {
            [Val::Num(x), Val::Num(y), Val::Num(z)] => [x, y, z],
            _ => [0.0; 3],
        }
    }

    fn word(v: Option<&Val>) -> &str {
        match v {
            Some(Val::Str(s)) => s,
            _ => "",
        }
    }

    /// Message envoyé par le script serveur de ce mod.
    pub fn on_message(f: impl Fn(&str, &str) + 'static) {
        on("message", move |a| {
            f(word(a.first()), word(a.get(1)));
            true
        });
    }

    /// À chaque image, pour dessiner par-dessus le jeu avec le module `draw`.
    pub fn on_hud(f: impl Fn() + 'static) {
        on("hud", move |_| {
            f();
            true
        });
    }

    /// Un clic dans la fenêtre du mod : position en points d'interface, bouton (0 gauche, 1 droit).
    pub fn on_click(f: impl Fn(f64, f64, u8) + 'static) {
        on("click", move |a| {
            if let [Val::Num(x), Val::Num(y), Val::Num(b), ..] = a {
                f(*x, *y, *b as u8);
            }
            true
        });
    }

    /// Texte tapé pendant que la fenêtre du mod est ouverte.
    pub fn on_text(f: impl Fn(&str) + 'static) {
        on("text", move |a| {
            f(word(a.first()));
            true
        });
    }

    /// La fenêtre du mod vient d'être fermée par la touche Échap.
    pub fn on_close(f: impl Fn() + 'static) {
        on("close", move |_| {
            f();
            true
        });
    }

    /// Joue un bruitage : un son du jeu, ou « mod:fichier ».
    pub fn sound(name: &str, volume: f64) {
        call(op::C_SOUND, &[name.into(), volume.into()]);
    }

    /// Une fenêtre de mod : la souris est libérée, les clics arrivent par `on_click`.
    pub mod screen {
        use super::*;
        pub fn open() {
            call(op::C_OPEN, &[]);
        }
        pub fn close() {
            call(op::C_CLOSE, &[]);
        }
        /// Position de la souris, en points d'interface.
        pub fn mouse() -> (f64, f64) {
            match call(op::C_MOUSE, &[])[..] {
                [Val::Num(x), Val::Num(y)] => (x, y),
                _ => (0.0, 0.0),
            }
        }
    }

    /// Une touche vient d'être enfoncée (« KeyG », « F6 »...).
    pub fn on_key(f: impl Fn(&str) + 'static) {
        on("key", move |a| {
            f(word(a.first()));
            true
        });
    }

    /// Dessin à l'écran, à utiliser dans `on_hud`. Les mesures sont en points d'interface.
    pub mod draw {
        use super::*;
        /// Largeur et hauteur de l'écran.
        pub fn screen() -> (f64, f64) {
            match call(op::C_SCREEN, &[])[..] {
                [Val::Num(w), Val::Num(h)] => (w, h),
                _ => (0.0, 0.0),
            }
        }
        /// Couleur : rouge, vert, bleu, opacité, de 0 à 1.
        pub fn text(x: f64, y: f64, text: &str, color: [f64; 4]) {
            call(op::C_TEXT, &[x.into(), y.into(), text.into(), color[0].into(), color[1].into(), color[2].into(), color[3].into()]);
        }
        /// Un texte plus grand (ou plus petit) : `size` 1 pour la taille ordinaire, de 0,5 à 4. Sa largeur est
        /// `text_width(text) * size`.
        pub fn text_size(x: f64, y: f64, size: f64, text: &str, color: [f64; 4]) {
            call(op::C_TEXT, &[x.into(), y.into(), text.into(), color[0].into(), color[1].into(), color[2].into(), color[3].into(), size.into()]);
        }
        pub fn text_width(text: &str) -> f64 {
            match call(op::C_TEXT_WIDTH, &[text.into()])[..] {
                [Val::Num(w)] => w,
                _ => 0.0,
            }
        }
        /// Image du dossier `textures` du mod, étirée dans un rectangle.
        pub fn image(x: f64, y: f64, w: f64, h: f64, file: &str, color: [f64; 4]) {
            call(op::C_IMAGE, &[x.into(), y.into(), w.into(), h.into(), file.into(), color[0].into(), color[1].into(), color[2].into(), color[3].into()]);
        }
        /// Icône d'un objet ou d'un bloc, comme dans l'inventaire.
        pub fn icon(x: f64, y: f64, size: f64, item: &str) {
            call(op::C_ICON, &[x.into(), y.into(), size.into(), item.into()]);
        }
        pub fn rect(x: f64, y: f64, w: f64, h: f64, color: [f64; 4]) {
            call(op::C_RECT, &[x.into(), y.into(), w.into(), h.into(), color[0].into(), color[1].into(), color[2].into(), color[3].into()]);
        }
        /// Icône d'un objet par son numéro (celui que rendent `extension::held` et `extension::armor`).
        pub fn icon_id(x: f64, y: f64, size: f64, id: u32) {
            call(op::C_ICON, &[x.into(), y.into(), size.into(), (id as f64).into()]);
        }
        /// Un quadrilatère : quatre coins dans l'ordre, une couleur par coin (une flèche, une aiguille).
        pub fn quad(points: [[f64; 2]; 4], colors: [[f64; 4]; 4]) {
            let mut args: Vec<Val> = Vec::with_capacity(24);
            args.extend(points.iter().flat_map(|p| [Val::Num(p[0]), Val::Num(p[1])]));
            args.extend(colors.iter().flat_map(|c| c.map(Val::Num)));
            call(op::C_QUAD, &args);
        }
        /// Une grille de cases en un seul dessin : le coin, la taille d'une case, le nombre de colonnes, et les
        /// couleurs rangée après rangée. Les cases voisines de la même couleur sont fondues : c'est ainsi qu'on
        /// dessine une carte ou une image calculée.
        pub fn grid(x: f64, y: f64, cell_w: f64, cell_h: f64, cols: u32, colors: &[[f64; 4]]) {
            const HEX: &[u8; 16] = b"0123456789abcdef";
            let mut buf = String::with_capacity(colors.len() * 8);
            for c in colors {
                for v in c {
                    let b = (v.clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
                    buf.push(HEX[(b >> 4) as usize] as char);
                    buf.push(HEX[(b & 15) as usize] as char);
                }
            }
            call(op::C_GRID, &[x.into(), y.into(), cell_w.into(), cell_h.into(), (cols as f64).into(), buf.into()]);
        }
    }

    /// Ce que voit le joueur : ces fonctions ne répondent que dans une extension (`extension.wasm`).
    pub mod extension {
        use super::*;

        fn num(v: Vec<Val>) -> f64 {
            match v.first() {
                Some(Val::Num(n)) => *n,
                _ => 0.0,
            }
        }
        fn two(v: Vec<Val>) -> (f64, f64) {
            match v[..] {
                [Val::Num(a), Val::Num(b), ..] => (a, b),
                _ => (0.0, 0.0),
            }
        }

        /// Images par seconde.
        pub fn fps() -> f64 {
            num(call(op::E_FPS, &[]))
        }
        /// Latence avec le serveur, en ms.
        pub fn ping() -> f64 {
            num(call(op::E_PING, &[]))
        }
        /// L'heure du jeu, de 0 à 24.
        pub fn game_time() -> f64 {
            num(call(op::E_TIME, &[]))
        }
        /// Le monde : 0 la surface, 1 Yomi, 2 Takamagahara.
        pub fn dimension() -> u8 {
            num(call(op::E_DIMENSION, &[])) as u8
        }
        /// Le mode de jeu : 0 survie, 1 créatif, 2 aventure, 3 spectateur.
        pub fn game_mode() -> u8 {
            num(call(op::E_MODE, &[])) as u8
        }
        /// L'écran d'informations (F3) est-il ouvert ?
        pub fn debug() -> bool {
            yes(call(op::E_DEBUG, &[]))
        }
        /// La vie et la vie maximale.
        pub fn health() -> (f64, f64) {
            two(call(op::E_HEALTH, &[]))
        }
        /// La faim, de 0 à 20.
        pub fn food() -> f64 {
            num(call(op::E_FOOD, &[]))
        }
        /// Le cap en degrés (0 nord, 90 est) et l'inclinaison.
        pub fn look() -> (f64, f64) {
            two(call(op::E_LOOK, &[]))
        }
        /// La position exacte du joueur.
        pub fn player_pos() -> [f64; 3] {
            match call(op::E_PLAYER_POS, &[])[..] {
                [Val::Num(x), Val::Num(y), Val::Num(z), ..] => [x, y, z],
                _ => [0.0; 3],
            }
        }

        /// Un objet que porte le joueur.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Item {
            pub name: String,
            pub count: u32,
            /// Usure qui reste.
            pub wear: u32,
            /// Usure neuve ; 0 s'il ne s'use pas.
            pub max_wear: u32,
            /// Son numéro (pour `draw::icon_id`).
            pub id: u32,
        }

        fn item(v: Vec<Val>) -> Option<Item> {
            match &v[..] {
                [Val::Str(name), Val::Num(count), Val::Num(wear), Val::Num(max), Val::Num(id), ..] => {
                    Some(Item { name: name.clone(), count: *count as u32, wear: *wear as u32, max_wear: *max as u32, id: *id as u32 })
                }
                _ => None,
            }
        }
        /// L'objet tenu ; None main vide.
        pub fn held() -> Option<Item> {
            item(call(op::E_HELD, &[]))
        }
        /// L'objet de la main gauche.
        pub fn offhand() -> Option<Item> {
            item(call(op::E_OFFHAND, &[]))
        }
        /// La pièce d'armure `i` : 1 tête, 2 torse, 3 jambes, 4 pieds.
        pub fn armor(i: u8) -> Option<Item> {
            item(call(op::E_ARMOR, &[(i as f64).into()]))
        }
        /// Combien le joueur porte de l'objet de ce numéro.
        pub fn count_of(id: u32) -> u32 {
            num(call(op::E_COUNT, &[(id as f64).into()])) as u32
        }

        /// Un réglage de l'extension (la roue à côté de son interrupteur, déclarée dans extension.json) : sa
        /// valeur, 1 ou 0 pour un interrupteur.
        pub fn setting(key: &str) -> f64 {
            num(call(op::E_SETTING, &[key.into()]))
        }
        /// Un réglage interrupteur de l'extension.
        pub fn flag(key: &str) -> bool {
            setting(key) != 0.0
        }

        /// Une colonne du monde vue du ciel.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Column {
            pub rgb: [u8; 3],
            pub height: i32,
            pub loaded: bool,
        }

        /// Les colonnes du monde vues du ciel comme le jeu les donne : « rrggbbhhhh » chacune (hhhh, la hauteur
        /// plus 64, en hexadécimal), « ---------- » pour une colonne pas encore chargée. `w` × `d` blocs à partir
        /// du coin (`x`, `z`), rangée après rangée (z croissant), 256 × 256 au plus. `cave` : sous terre, la
        /// hauteur du plafond (`cave()`), None pour la surface.
        pub fn map_raw(x: i32, z: i32, w: u32, d: u32, cave: Option<i32>) -> String {
            let c = cave.map_or(Val::Nil, |c| Val::Num(c as f64));
            text(call(op::E_MAP, &[(x as f64).into(), (z as f64).into(), (w as f64).into(), (d as f64).into(), c])).unwrap_or_default()
        }
        /// Lit ce que rend `map_raw`.
        pub fn parse_map(s: &str, out: &mut Vec<Column>) {
            out.clear();
            let hex = |t: &str| u32::from_str_radix(t, 16).unwrap_or(0);
            for chunk in s.as_bytes().chunks_exact(10) {
                let Ok(t) = std::str::from_utf8(chunk) else { continue };
                if t.starts_with('-') {
                    out.push(Column::default());
                    continue;
                }
                out.push(Column { rgb: [hex(&t[0..2]) as u8, hex(&t[2..4]) as u8, hex(&t[4..6]) as u8], height: hex(&t[6..10]) as i32 - 64, loaded: true });
            }
        }
        /// Les colonnes du monde vues du ciel (voir `map_raw`).
        pub fn map(x: i32, z: i32, w: u32, d: u32, cave: Option<i32>) -> Vec<Column> {
            let mut out = Vec::new();
            parse_map(&map_raw(x, z, w, d, cave), &mut out);
            out
        }
        /// La hauteur du plafond si le joueur est sous terre (ou dans un monde à plafond) ; None à l'air libre.
        pub fn cave() -> Option<i32> {
            match call(op::E_CAVE, &[]).first() {
                Some(Val::Num(n)) => Some(*n as i32),
                _ => None,
            }
        }

        /// Un joueur ou une créature autour du joueur.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Thing {
            /// « joueur », « hostile » ou « creature ».
            pub kind: String,
            pub x: f64,
            pub z: f64,
        }
        /// Les joueurs et les créatures à moins de `r` blocs.
        pub fn nearby(r: f64) -> Vec<Thing> {
            call(op::E_NEARBY, &[r.into()])
                .chunks(3)
                .filter_map(|c| match c {
                    [Val::Str(k), Val::Num(x), Val::Num(z)] => Some(Thing { kind: k.clone(), x: *x, z: *z }),
                    _ => None,
                })
                .collect()
        }

        /// Éclaire le monde pour cette image : la lumière, de 0 à 1. La touche de vision nocturne l'éteint et la
        /// rallume.
        pub fn night_vision(level: f64) {
            call(op::E_NIGHT, &[level.into()]);
        }
        /// Dit au jeu la place que prend l'extension, pour qu'il range le reste autour, en points : « haut »,
        /// « haut-gauche », « droite », « notifications », « bas-droite ».
        pub fn reserve(zone: &str, a: f64, b: f64) {
            call(op::E_RESERVE, &[zone.into(), a.into(), b.into()]);
        }

        // La vague 1 du plan des extensions : l'état du joueur, la visée, les entités, les blocs, le HUD du jeu
        // et les événements.

        fn n(v: &[Val], i: usize) -> f64 {
            match v.get(i) {
                Some(Val::Num(n)) => *n,
                _ => 0.0,
            }
        }
        fn s(v: &[Val], i: usize) -> String {
            match v.get(i) {
                Some(Val::Str(t)) => t.clone(),
                _ => String::new(),
            }
        }
        fn b(v: &[Val], i: usize) -> bool {
            matches!(v.get(i), Some(Val::Bool(true)))
        }

        /// Le niveau d'expérience et l'avancée vers le suivant (0 à 1).
        pub fn xp() -> (u32, f64) {
            let (l, p) = two(call(op::E_XP, &[]));
            (l as u32, p)
        }
        /// L'air qui reste sous l'eau, en bulles, et le plein (10).
        pub fn air() -> (f64, f64) {
            two(call(op::E_AIR, &[]))
        }
        /// Les points d'armure et la robustesse.
        pub fn armor_points() -> (f64, f64) {
            two(call(op::E_ARMOR_POINTS, &[]))
        }
        /// La vie dorée (absorption), en points.
        pub fn absorption() -> f64 {
            num(call(op::E_ABSORPTION, &[]))
        }

        /// Un effet sur le joueur.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Effect {
            pub name: String,
            /// 1 pour un effet de niveau I.
            pub level: u32,
            /// Ce qui reste, en secondes ; -1 : sans fin.
            pub seconds: f64,
            /// 0xRRGGBB.
            pub color: u32,
            /// Faux pour un effet néfaste.
            pub good: bool,
        }
        /// Les effets du joueur.
        pub fn effects() -> Vec<Effect> {
            call(op::E_EFFECTS, &[])
                .chunks_exact(5)
                .map(|c| Effect { name: s(c, 0), level: n(c, 1) as u32, seconds: n(c, 2), color: n(c, 3) as u32, good: b(c, 4) })
                .collect()
        }
        /// Le retour en garde de l'arme tenue : 0 juste après un coup, 1 prête.
        pub fn cooldown() -> f64 {
            num(call(op::E_COOLDOWN, &[]))
        }
        /// Ce que le joueur utilise (« arc », « manger », « hoko », « bouclier », « bouclier-abattu »,
        /// « longue-vue ») et où il en est, de 0 à 1.
        pub fn using() -> Option<(String, f64)> {
            match &call(op::E_USING, &[])[..] {
                [Val::Str(w), Val::Num(k), ..] => Some((w.clone(), *k)),
                _ => None,
            }
        }
        /// La case `i` de l'inventaire : 0 à 8 la barre rapide, 9 à 35 le sac.
        pub fn slot(i: u8) -> Option<Item> {
            item(call(op::E_SLOT, &[(i as f64).into()]))
        }
        /// La case tenue de la barre rapide (0 à 8).
        pub fn selected() -> u8 {
            num(call(op::E_SELECTED, &[])) as u8
        }
        /// La vitesse du joueur, en blocs par seconde.
        pub fn motion() -> [f64; 3] {
            let v = call(op::E_MOTION, &[]);
            [n(&v, 0), n(&v, 1), n(&v, 2)]
        }

        /// Ce que fait le joueur.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct PlayerState {
            pub on_ground: bool,
            pub sneaking: bool,
            pub sprinting: bool,
            pub gliding: bool,
            pub underwater: bool,
            pub burning: bool,
            pub sleeping: bool,
            pub flying: bool,
            pub riding: bool,
        }
        /// Ce que fait le joueur.
        pub fn state() -> PlayerState {
            let v = call(op::E_STATE, &[]);
            PlayerState { on_ground: b(&v, 0), sneaking: b(&v, 1), sprinting: b(&v, 2), gliding: b(&v, 3), underwater: b(&v, 4), burning: b(&v, 5), sleeping: b(&v, 6), flying: b(&v, 7), riding: b(&v, 8) }
        }

        /// La monture ou le véhicule du joueur.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Steed {
            pub word: String,
            pub name: String,
            /// -1 : un véhicule sans vie.
            pub hp: f64,
            pub max_hp: f64,
            /// La barre de saut, 0 à 1 ; -1 : elle ne saute pas.
            pub jump: f64,
        }
        /// La monture du joueur ; None s'il ne monte rien.
        pub fn mount() -> Option<Steed> {
            let v = call(op::E_MOUNT, &[]);
            matches!(v.first(), Some(Val::Str(_))).then(|| Steed { word: s(&v, 0), name: s(&v, 1), hp: n(&v, 2), max_hp: n(&v, 3), jump: n(&v, 4) })
        }
        /// Le nom de la contrée où est le joueur.
        pub fn biome() -> String {
            text(call(op::E_BIOME, &[])).unwrap_or_default()
        }
        /// Le nom de la contrée en `x`, `z`.
        pub fn biome_at(x: f64, z: f64) -> String {
            text(call(op::E_BIOME, &[x.into(), z.into()])).unwrap_or_default()
        }
        /// La lumière des blocs et celle du ciel (0 à 15) là où est le joueur ; None hors du monde chargé.
        pub fn light() -> Option<(u8, u8)> {
            light_of(call(op::E_LIGHT, &[]))
        }
        /// La lumière en `x`, `y`, `z`.
        pub fn light_at(x: f64, y: f64, z: f64) -> Option<(u8, u8)> {
            light_of(call(op::E_LIGHT, &[x.into(), y.into(), z.into()]))
        }
        fn light_of(v: Vec<Val>) -> Option<(u8, u8)> {
            match v[..] {
                [Val::Num(a), Val::Num(b), ..] => Some((a as u8, b as u8)),
                _ => None,
            }
        }

        /// Un joueur de la partie, comme dans la liste des joueurs.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Player {
            pub name: String,
            /// En ms.
            pub ping: i32,
            /// 0 survie, 1 créatif, 2 aventure, 3 spectateur.
            pub mode: u8,
            pub platform: u8,
        }
        /// Les joueurs de la partie.
        pub fn players() -> Vec<Player> {
            call(op::E_PLAYERS, &[]).chunks_exact(4).map(|c| Player { name: s(c, 0), ping: n(c, 1) as i32, mode: n(c, 2) as u8, platform: n(c, 3) as u8 }).collect()
        }

        /// Ce que vise le joueur : un bloc, une créature ou un joueur.
        #[derive(Clone, Debug, Default, PartialEq)]
        pub struct Aim {
            /// « bloc », « hostile », « creature » ou « joueur ».
            pub kind: String,
            pub id: u32,
            pub word: String,
            pub name: String,
            pub pos: [f64; 3],
            /// La vie d'une créature ; -1 pour un joueur ou un bloc.
            pub hp: f64,
            pub max_hp: f64,
            /// Pour un bloc : la face visée (« haut », « bas », « nord », « sud », « est », « ouest »).
            pub face: String,
            /// Pour un bloc : le minage en cours, 0 à 1.
            pub progress: f64,
            /// Pour un bloc : l'outil qui le mine vite (« pioche », « hache », « pelle », « houe », « katana » ou vide).
            pub tool: String,
            /// Pour un bloc : l'objet tenu le récolte.
            pub harvest: bool,
            pub meta: u8,
        }
        fn aim(v: &[Val]) -> Option<Aim> {
            let Some(Val::Str(kind)) = v.first() else { return None };
            if kind == "bloc" && v.len() >= 11 {
                return Some(Aim { kind: kind.clone(), word: s(v, 1), name: s(v, 2), pos: [n(v, 3), n(v, 4), n(v, 5)], hp: -1.0, max_hp: -1.0, face: s(v, 6), progress: n(v, 7), tool: s(v, 8), harvest: b(v, 9), meta: n(v, 10) as u8, ..Default::default() });
            }
            (v.len() >= 9).then(|| Aim { kind: kind.clone(), id: n(v, 1) as u32, word: s(v, 2), name: s(v, 3), pos: [n(v, 4), n(v, 5), n(v, 6)], hp: n(v, 7), max_hp: n(v, 8), ..Default::default() })
        }
        /// Ce que vise le joueur ; None s'il ne vise rien.
        pub fn target() -> Option<Aim> {
            aim(&call(op::E_TARGET, &[]))
        }

        /// Un joueur, une créature ou un objet au sol.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Entity {
            /// « joueur », « hostile », « creature » ou « objet ».
            pub kind: String,
            pub id: u32,
            pub word: String,
            pub name: String,
            pub pos: [f64; 3],
            /// -1 : sans vie connue (joueurs, objets).
            pub hp: f64,
            pub max_hp: f64,
            /// L'âge d'un objet au sol, en secondes (il disparaît à 300) ; -1 sinon.
            pub age: f64,
        }
        /// Les joueurs, les créatures et les objets au sol à moins de `r` blocs (128 au plus).
        pub fn entities(r: f64) -> Vec<Entity> {
            call(op::E_ENTITIES, &[r.into()])
                .chunks_exact(10)
                .map(|c| Entity { kind: s(c, 0), id: n(c, 1) as u32, word: s(c, 2), name: s(c, 3), pos: [n(c, 4), n(c, 5), n(c, 6)], hp: n(c, 7), max_hp: n(c, 8), age: n(c, 9) })
                .collect()
        }

        /// Un bloc du monde.
        #[derive(Clone, Debug, PartialEq)]
        pub struct BlockInfo {
            pub word: String,
            pub name: String,
            pub meta: u8,
        }
        /// Le bloc en `x`, `y`, `z` ; None si cette partie du monde n'est pas chargée.
        pub fn block(x: f64, y: f64, z: f64) -> Option<BlockInfo> {
            let v = call(op::E_BLOCK, &[x.into(), y.into(), z.into()]);
            matches!(v.first(), Some(Val::Str(_))).then(|| BlockInfo { word: s(&v, 0), name: s(&v, 1), meta: n(&v, 2) as u8 })
        }
        /// Masque pour cette image un élément du HUD du jeu, que l'extension dessine à sa façon : « viseur », « vie »,
        /// « faim », « armure », « air », « effets », « monture », « experience », « f3 », « joueurs »,
        /// « indicateur », « nom-objet ». À appeler dans `on_hud`, à chaque image.
        pub fn hide(element: &str) {
            call(op::E_HIDE, &[element.into()]);
        }

        /// La place que prennent déjà les extensions passées avant celle-ci à cette image (`reserve`), en points.
        #[derive(Clone, Copy, Debug, Default, PartialEq)]
        pub struct Taken {
            /// La hauteur prise en haut au milieu.
            pub top: f64,
            /// La hauteur prise en haut à gauche.
            pub top_left: f64,
            /// La largeur prise à droite.
            pub right: f64,
            /// Où commencent les notifications en haut à droite ; -1 : à leur place.
            pub toasts: f64,
            /// La hauteur et la largeur prises en bas à droite.
            pub corner: (f64, f64),
        }
        /// La place que prennent déjà les autres extensions (celles du jeu passent les premières).
        pub fn taken() -> Taken {
            let v = call(op::E_LAYOUT, &[]);
            Taken { top: n(&v, 0), top_left: n(&v, 1), right: n(&v, 2), toasts: n(&v, 3), corner: (n(&v, 4), n(&v, 5)) }
        }

        /// Vingt fois par seconde, comme le jeu.
        pub fn on_tick(f: impl Fn() + 'static) {
            on("tick", move |_| {
                f();
                true
            });
        }
        /// Un objet que le joueur vient de ramasser.
        #[derive(Clone, Debug, PartialEq)]
        pub struct Pickup {
            pub word: String,
            pub name: String,
            pub count: u32,
            pub id: u32,
        }
        /// Le joueur ramasse un objet.
        pub fn on_pickup(f: impl Fn(Pickup) + 'static) {
            on("pickup", move |a| {
                f(Pickup { word: s(a, 0), name: s(a, 1), count: n(a, 2) as u32, id: n(a, 3) as u32 });
                true
            });
        }
        /// Le joueur perd de la vie : ce qu'il perd, et ce qui reste.
        pub fn on_hurt(f: impl Fn(f64, f64) + 'static) {
            on("hurt", move |a| {
                f(n(a, 0), n(a, 1));
                true
            });
        }
        /// Le joueur frappe une créature ou un joueur.
        pub fn on_hit(f: impl Fn(Aim) + 'static) {
            on("hit", move |a| {
                if let Some(t) = aim(a) {
                    f(t);
                }
                true
            });
        }
        /// Le joueur meurt ; le message dit comment.
        pub fn on_death(f: impl Fn(&str) + 'static) {
            on("death", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// Le joueur réussit un exploit : sa clé, son titre.
        pub fn on_exploit(f: impl Fn(&str, &str) + 'static) {
            on("exploit", move |a| {
                f(&s(a, 0), &s(a, 1));
                true
            });
        }
        /// Le joueur entre dans une autre contrée ou un autre monde (0 la surface, 1 Yomi, 2 Takamagahara).
        pub fn on_biome(f: impl Fn(&str, u8) + 'static) {
            on("biome", move |a| {
                f(&s(a, 0), n(a, 1) as u8);
                true
            });
        }
        /// Une fenêtre du jeu s'ouvre (« chest », « crafting », « chat »...) ou se ferme (texte vide).
        pub fn on_screen(f: impl Fn(&str) + 'static) {
            on("screen", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// Un omamori d'immortalité sauve le joueur.
        pub fn on_totem(f: impl Fn() + 'static) {
            on("totem", move |_| {
                f();
                true
            });
        }
        /// Un poisson mord à la ligne du joueur.
        pub fn on_bite(f: impl Fn() + 'static) {
            on("bite", move |_| {
                f();
                true
            });
        }

        // ---------------------------------------------------------------------------------------------- vague 2

        /// Un enchantement d'un objet.
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Enchant {
            pub name: String,
            pub level: u32,
            pub max_level: u32,
            /// Ce qu'il fait, en une ligne.
            pub desc: String,
            pub curse: bool,
        }
        /// Un effet que donne une nourriture.
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct FoodEffect {
            pub name: String,
            pub level: u32,
            pub seconds: f64,
            /// De 0 à 1.
            pub chance: f64,
        }
        /// Un objet rangé dans une bourse ou un jūbako.
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Content {
            pub word: String,
            pub name: String,
            pub count: u32,
            pub id: u32,
        }
        /// La fiche d'un objet (voir `Sheet` dans le kit Go, champ pour champ).
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Sheet {
            pub word: String,
            pub name: String,
            pub count: u32,
            pub max_stack: u32,
            pub durability: u32,
            pub max_durability: u32,
            pub rarity: u32,
            pub id: u32,
            /// Le remède d'une fiole ; -1 : aucun.
            pub potion: i32,
            /// La faim rendue ; -1 : ne se mange pas.
            pub food: f64,
            pub saturation: f64,
            /// « pioche », « hache », « pelle », « katana », « houe » ; vide : pas un outil.
            pub tool: String,
            pub tier: i32,
            pub harvest_level: u32,
            pub damage: f64,
            pub attack_speed: f64,
            /// 1 tête, 2 torse, 3 jambes, 4 pieds ; 0 : pas une armure.
            pub armor_piece: u32,
            pub armor: f64,
            pub toughness: f64,
            pub knockback_resistance: f64,
            pub enchants: Vec<Enchant>,
            pub food_effects: Vec<FoodEffect>,
            pub contents: Vec<Content>,
        }
        fn sheet(v: Vec<Val>) -> Option<Sheet> {
            if v.len() < 21 || !matches!(v[0], Val::Str(_)) {
                return None;
            }
            let mut it = Sheet {
                word: s(&v, 0),
                name: s(&v, 1),
                count: n(&v, 2) as u32,
                max_stack: n(&v, 3) as u32,
                durability: n(&v, 4) as u32,
                max_durability: n(&v, 5) as u32,
                rarity: n(&v, 6) as u32,
                id: n(&v, 7) as u32,
                potion: n(&v, 8) as i32,
                food: n(&v, 9),
                saturation: n(&v, 10),
                tool: s(&v, 11),
                tier: n(&v, 12) as i32,
                harvest_level: n(&v, 13) as u32,
                damage: n(&v, 14),
                attack_speed: n(&v, 15),
                armor_piece: n(&v, 16) as u32,
                armor: n(&v, 17),
                toughness: n(&v, 18),
                knockback_resistance: n(&v, 19),
                ..Default::default()
            };
            let mut i = 20;
            for _ in 0..n(&v, i) as usize {
                it.enchants.push(Enchant { name: s(&v, i + 1), level: n(&v, i + 2) as u32, max_level: n(&v, i + 3) as u32, desc: s(&v, i + 4), curse: b(&v, i + 5) });
                i += 5;
            }
            i += 1;
            for _ in 0..n(&v, i) as usize {
                it.food_effects.push(FoodEffect { name: s(&v, i + 1), level: n(&v, i + 2) as u32, seconds: n(&v, i + 3), chance: n(&v, i + 4) });
                i += 4;
            }
            i += 1;
            for _ in 0..n(&v, i) as usize {
                it.contents.push(Content { word: s(&v, i + 1), name: s(&v, i + 2), count: n(&v, i + 3) as u32, id: n(&v, i + 4) as u32 });
                i += 4;
            }
            Some(it)
        }
        /// La fiche de l'objet d'une case : « main », « main-gauche », « curseur », « survol », « slot:0 » à
        /// « slot:35 », « armure:1 » à « armure:4 », « cont:i », « grille:i », « resultat ».
        pub fn sheet_at(slot: &str) -> Option<Sheet> {
            sheet(call(op::E_ITEM, &[slot.into()]))
        }
        /// La fiche d'un genre d'objet (variant : le remède d'une fiole, sinon 0).
        pub fn sheet_of(id: u32, variant: u32) -> Option<Sheet> {
            sheet(call(op::E_ITEM, &[(id as f64).into(), (variant as f64).into()]))
        }
        /// Le temps pour casser un bloc (-1 : incassable) avec l'objet d'une case, si c'est le bon outil, et si le
        /// bloc tombe.
        pub fn dig(slot: &str, block: &str) -> Option<(f64, bool, bool)> {
            match &call(op::E_DIG, &[slot.into(), block.into()])[..] {
                [Val::Num(t), Val::Bool(r), Val::Bool(h), ..] => Some((*t, *r, *h)),
                _ => None,
            }
        }
        /// La saturation et l'épuisement (de 0 à 4).
        pub fn satiety() -> (f64, f64) {
            two(call(op::E_SATIETY, &[]))
        }
        /// La case sous la souris dans l'écran du jeu ouvert : son nom, sa position et sa taille.
        pub fn hover() -> Option<(String, f64, f64, f64)> {
            match &call(op::E_HOVER, &[])[..] {
                [Val::Str(w), Val::Num(x), Val::Num(y), Val::Num(k), ..] => Some((w.clone(), *x, *y, *k)),
                _ => None,
            }
        }
        /// Toutes les cases de l'écran du jeu ouvert : nom, position, taille.
        pub fn slots() -> Vec<(String, f64, f64, f64)> {
            call(op::E_SLOTS, &[]).chunks_exact(4).map(|c| (s(c, 0), n(c, 1), n(c, 2), n(c, 3))).collect()
        }
        /// L'écran du jeu ouvert (« inventory », « chest »... vide : aucun) et le nombre de cases de son contenu.
        pub fn window() -> (String, u32) {
            let v = call(op::E_WINDOW, &[]);
            (s(&v, 0), n(&v, 1) as u32)
        }
        /// Dans `on_hud` : ce qui se dessine ensuite, à cette image, passe par-dessus le HUD du jeu (la barre rapide,
        /// la vie, la faim), sous le chat.
        pub fn above() {
            call(op::E_ABOVE, &[]);
        }
        /// Le jeu écrit l'info-bulle d'une case ; `tip` y ajoute des lignes.
        pub fn on_tooltip(f: impl Fn(&str) + 'static) {
            on("tooltip", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// Ajoute une ligne à l'info-bulle en cours (seulement dans `on_tooltip`).
        pub fn tip(line: &str) {
            call(op::E_TIP, &[line.into()]);
        }
        /// Un écran du jeu est ouvert et vient d'être dessiné : ce qu'on dessine ici paraît par-dessus.
        pub fn on_window_draw(f: impl Fn() + 'static) {
            on("over", move |_| {
                f();
                true
            });
        }
        /// Un bouton de la souris relâché dans la fenêtre de l'extension.
        pub fn on_release(f: impl Fn(f64, f64, u8) + 'static) {
            on("release", move |a| {
                f(n(a, 0), n(a, 1), n(a, 2) as u8);
                true
            });
        }
        /// La molette dans la fenêtre de l'extension (positif : vers le haut).
        pub fn on_wheel(f: impl Fn(f64) + 'static) {
            on("wheel", move |a| {
                f(n(a, 0));
                true
            });
        }
        /// Les boutons gauche et droit de la souris sont-ils enfoncés ?
        pub fn buttons() -> (bool, bool) {
            let v = call(op::E_BUTTONS, &[]);
            (b(&v, 0), b(&v, 1))
        }
        /// Un objet, sa variante (le remède d'une fiole) et son nombre.
        #[derive(Clone, Copy, Debug, PartialEq, Default)]
        pub struct Stack {
            pub id: u32,
            pub variant: u32,
            pub count: u32,
        }
        /// Une recette : « artisanat », « cuisson », « alambic », « tailleur » ou « forge ».
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Recipe {
            pub kind: String,
            pub w: u32,
            pub h: u32,
            pub out: Stack,
            pub known: bool,
            /// w × h cases, rangée après rangée ; id 0 : vide.
            pub cells: Vec<Stack>,
        }
        fn recipes(v: Vec<Val>) -> Vec<Recipe> {
            let mut out = Vec::new();
            let mut i = 0;
            while i < v.len() {
                let size = n(&v, i) as usize;
                let r = &v[i + 1..(i + 1 + size).min(v.len())];
                i += 1 + size;
                if r.len() < 7 {
                    break;
                }
                let cells = r[7..].chunks_exact(2).map(|c| Stack { id: n(c, 0) as u32, variant: n(c, 1) as u32, count: 1 }).collect();
                out.push(Recipe { kind: s(r, 0), w: n(r, 1) as u32, h: n(r, 2) as u32, out: Stack { id: n(r, 3) as u32, variant: n(r, 4) as u32, count: n(r, 5) as u32 }, known: b(r, 6), cells });
            }
            out
        }
        /// Les recettes qui donnent l'objet d'une case (`uses` faux), ou qui s'en servent.
        pub fn recipes_at(slot: &str, uses: bool) -> Vec<Recipe> {
            recipes(call(op::E_RECIPES, &[if uses { "usages" } else { "pour" }.into(), slot.into()]))
        }
        /// La même chose pour un genre d'objet.
        pub fn recipes_of(id: u32, variant: u32, uses: bool) -> Vec<Recipe> {
            recipes(call(op::E_RECIPES, &[if uses { "usages" } else { "pour" }.into(), (id as f64).into(), (variant as f64).into()]))
        }
        /// Les objets du jeu (numéro, mot, nom) d'un onglet de l'inventaire créatif, ou tous (`None`).
        pub fn items(tab: Option<u32>) -> Vec<(u32, String, String)> {
            call(op::E_ITEMS, &[tab.map_or(-1.0, |t| t as f64).into()]).chunks_exact(3).map(|c| (n(c, 0) as u32, s(c, 1), s(c, 2))).collect()
        }
        /// Les noms des onglets de l'inventaire créatif.
        pub fn tabs() -> Vec<String> {
            call(op::E_TABS, &[]).iter().map(|v| if let Val::Str(t) = v { t.clone() } else { String::new() }).collect()
        }
        /// Une offre d'un marchand : prix, second prix (id 0 : aucun), objet, épuisée.
        #[derive(Clone, Copy, Debug, PartialEq, Default)]
        pub struct Offer {
            pub cost: Stack,
            pub cost2: Stack,
            pub out: Stack,
            pub sold_out: bool,
        }
        /// Le marchand ouvert : titre, niveau, offres.
        pub fn trades() -> Option<(String, u32, Vec<Offer>)> {
            let v = call(op::E_TRADES, &[]);
            if !matches!(v.first(), Some(Val::Str(_))) {
                return None;
            }
            let st = |c: &[Val], i: usize| Stack { id: n(c, i) as u32, variant: 0, count: n(c, i + 1) as u32 };
            let offers = v[2..].chunks_exact(7).map(|c| Offer { cost: st(c, 0), cost2: st(c, 2), out: st(c, 4), sold_out: b(c, 6) }).collect();
            Some((s(&v, 0), n(&v, 1) as u32, offers))
        }
        /// Un exploit de l'emaki.
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Exploit {
            pub key: String,
            /// 0 Histoire, 1 Aventure, 2 Yomi, 3 Takamagahara, 4 Élevage.
            pub tab: u32,
            pub parent: String,
            pub icon: u32,
            pub title: String,
            pub desc: String,
            /// 0 ouvrage, 1 but, 2 épreuve.
            pub frame: u32,
            pub hidden: bool,
            pub done: bool,
            pub have: u32,
            pub need: u32,
        }
        /// Tous les exploits ; `None` tant que l'emaki n'est pas venu du serveur (`ask("exploits")`).
        pub fn exploits() -> Option<Vec<Exploit>> {
            let v = call(op::E_EXPLOITS, &[]);
            if v.len() < 11 {
                return None;
            }
            Some(
                v.chunks_exact(11)
                    .map(|c| Exploit { key: s(c, 0), tab: n(c, 1) as u32, parent: s(c, 2), icon: n(c, 3) as u32, title: s(c, 4), desc: s(c, 5), frame: n(c, 6) as u32, hidden: b(c, 7), done: b(c, 8), have: n(c, 9) as u32, need: n(c, 10) as u32 })
                    .collect(),
            )
        }
        /// Ce qui manque encore à un exploit qui se coche un à un.
        pub fn missing(key: &str) -> Vec<String> {
            call(op::E_MISSING, &[key.into()]).iter().map(|v| if let Val::Str(t) = v { t.clone() } else { String::new() }).collect()
        }
        /// Demande au serveur l'emaki (« exploits ») ou le carnet (« statistiques »).
        pub fn ask(what: &str) {
            call(op::E_ASK, &[what.into()]);
        }
        /// Le carnet : (nom, valeur écrite, valeur) ; (numéro, nom, [minés, fabriqués, utilisés, usés, ramassés,
        /// jetés]) ; (nom, tuées, qui ont tué le joueur).
        #[derive(Clone, Debug, PartialEq, Default)]
        pub struct Stats {
            pub general: Vec<(String, String, f64)>,
            pub items: Vec<(u32, String, [u32; 6])>,
            pub mobs: Vec<(String, u32, u32)>,
        }
        /// Le carnet ; `None` tant qu'il n'est pas venu du serveur (`ask("statistiques")`).
        pub fn stats() -> Option<Stats> {
            let v = call(op::E_STATS, &[]);
            if !matches!(v.first(), Some(Val::Num(_))) {
                return None;
            }
            let mut st = Stats::default();
            let mut i = 0;
            for _ in 0..n(&v, i) as usize {
                st.general.push((s(&v, i + 1), s(&v, i + 2), n(&v, i + 3)));
                i += 3;
            }
            i += 1;
            for _ in 0..n(&v, i) as usize {
                let cols = [3, 4, 5, 6, 7, 8].map(|k| n(&v, i + k) as u32);
                st.items.push((n(&v, i + 1) as u32, s(&v, i + 2), cols));
                i += 8;
            }
            i += 1;
            for _ in 0..n(&v, i) as usize {
                st.mobs.push((s(&v, i + 1), n(&v, i + 2) as u32, n(&v, i + 3) as u32));
                i += 3;
            }
            Some(st)
        }

        // ---------------------------------------------------------------- vague 3 : mémoire, touches, monde

        fn texts(v: Vec<Val>) -> Vec<String> {
            v.iter().enumerate().map(|(i, _)| s(&v, i)).collect()
        }
        /// Ce que l'extension a gardé sous cette clé dans le monde où l'on joue.
        pub fn load(key: &str) -> Option<String> {
            match call(op::E_LOAD, &[key.into()]).first() {
                Some(Val::Str(t)) => Some(t.clone()),
                _ => None,
            }
        }
        /// Garde une valeur sous une clé, dans le monde où l'on joue (2 Mo par monde au plus).
        pub fn store(key: &str, value: &str) {
            call(op::E_STORE, &[key.into(), value.into()]);
        }
        /// Efface une clé.
        pub fn forget(key: &str) {
            call(op::E_STORE, &[key.into()]);
        }
        /// Les clés gardées qui commencent par `prefix`.
        pub fn keys(prefix: &str) -> Vec<String> {
            texts(call(op::E_KEYS, &[prefix.into()]))
        }
        /// Le monde où l'on joue : « solo-<monde> », « partie-<monde> » ou « serveur-<adresse> ».
        pub fn place() -> String {
            s(&call(op::E_PLACE, &[]), 0)
        }
        /// Les fichiers du dossier de l'extension (`extensions-donnees/<extension>/fichiers`).
        pub fn files() -> Vec<String> {
            texts(call(op::E_FILES, &[]))
        }
        /// Lit un fichier de ce dossier (8 Mo au plus).
        pub fn read_file(name: &str) -> Option<String> {
            match call(op::E_READ_FILE, &[name.into()]).first() {
                Some(Val::Str(t)) => Some(t.clone()),
                _ => None,
            }
        }
        /// Écrit un fichier dans ce dossier.
        pub fn write_file(name: &str, text: &str) {
            call(op::E_WRITE_FILE, &[name.into(), text.into()]);
        }
        /// Ouvre ce dossier chez le joueur.
        pub fn open_files() {
            call(op::E_OPEN_FILES, &[]);
        }
        /// La touche d'un réglage « touche » vient d'être enfoncée en jeu (la clé du réglage).
        pub fn on_action(f: impl Fn(&str) + 'static) {
            on("action", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// La touche d'un réglage « touche » vient d'être lâchée.
        pub fn on_action_up(f: impl Fn(&str) + 'static) {
            on("action-up", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// La touche de ce réglage « touche » est-elle tenue ?
        pub fn pressed(key: &str) -> bool {
            b(&call(op::E_PRESSED, &[key.into()]), 0)
        }
        /// Une touche est-elle tenue en jeu (`KeyC`, `Space`, `ShiftLeft`...) ?
        pub fn key_down(name: &str) -> bool {
            b(&call(op::E_KEY_DOWN, &[name.into()]), 0)
        }
        /// Maj, Ctrl, Alt.
        pub fn modifiers() -> (bool, bool, bool) {
            let v = call(op::E_MODIFIERS, &[]);
            (b(&v, 0), b(&v, 1), b(&v, 2))
        }
        /// La molette en jeu, hors des fenêtres.
        pub fn on_scroll(f: impl Fn(f64) + 'static) {
            on("scroll", move |a| {
                f(n(a, 0));
                true
            });
        }
        /// Garde la molette : elle ne change plus la case de la barre rapide.
        pub fn hold_wheel(on: bool) {
            call(op::E_HOLD_WHEEL, &[on.into()]);
        }
        /// Un message du serveur au-dessus de la barre rapide.
        pub fn on_info(f: impl Fn(&str) + 'static) {
            on("info", move |a| {
                f(&s(a, 0));
                true
            });
        }
        /// Un point du monde à l'écran (en points) et sa distance à l'œil ; `None` derrière la caméra.
        pub fn project(x: f64, y: f64, z: f64) -> Option<(f64, f64, f64)> {
            match &call(op::E_PROJECT, &[x.into(), y.into(), z.into()])[..] {
                [Val::Num(a), Val::Num(b), Val::Num(d), ..] => Some((*a, *b, *d)),
                _ => None,
            }
        }
        /// Rien de plein ne cache-t-il ce point ?
        pub fn visible(x: f64, y: f64, z: f64) -> bool {
            b(&call(op::E_VISIBLE, &[x.into(), y.into(), z.into()]), 0)
        }
        fn world(code: u32, a: [f64; 6], c: [f64; 4], through: bool) {
            call(code, &[a[0].into(), a[1].into(), a[2].into(), a[3].into(), a[4].into(), a[5].into(), c[0].into(), c[1].into(), c[2].into(), c[3].into(), through.into()]);
        }
        /// Les arêtes d'une boîte dans le monde (à refaire à chaque image, dans `on_hud`).
        pub fn world_box(a: [f64; 6], color: [f64; 4], through: bool) {
            world(op::E_W_BOX, a, color, through);
        }
        /// Un trait dans le monde.
        pub fn world_line(a: [f64; 6], color: [f64; 4], through: bool) {
            world(op::E_W_LINE, a, color, through);
        }
        /// Une face colorée : « haut », « bas », « nord », « sud », « est », « ouest ».
        pub fn world_face(x: f64, y: f64, z: f64, face: &str, c: [f64; 4], through: bool) {
            call(op::E_W_FACE, &[x.into(), y.into(), z.into(), face.into(), c[0].into(), c[1].into(), c[2].into(), c[3].into(), through.into()]);
        }
        /// Un bloc fantôme, par son mot, d'opacité `alpha`.
        pub fn ghost(x: f64, y: f64, z: f64, block: &str, alpha: f64) {
            call(op::E_W_GHOST, &[x.into(), y.into(), z.into(), block.into(), alpha.into()]);
        }

        // ---------------------------------------------------------------- vague 4 : la caméra (pour une image)

        /// Le champ de vision multiplié (un zoom : moins de 1) ; la souris ralentit d'autant.
        pub fn zoom(factor: f64) {
            call(op::E_ZOOM, &[factor.into()]);
        }
        /// La caméra autour du joueur : recul, cap et inclinaison ajoutés (degrés), décalage de côté.
        pub fn orbit(dist: f64, yaw: f64, pitch: f64, side: f64) {
            call(op::E_ORBIT, &[dist.into(), yaw.into(), pitch.into(), side.into()]);
        }
        /// La caméra détachée du joueur : position, cap (degrés, comme `look`) et inclinaison.
        pub fn free_cam(x: f64, y: f64, z: f64, heading: f64, pitch: f64) {
            call(op::E_FREE_CAM, &[x.into(), y.into(), z.into(), heading.into(), pitch.into()]);
        }
        /// Le roulis de l'image, en degrés.
        pub fn roll(deg: f64) {
            call(op::E_ROLL, &[deg.into()]);
        }
        /// Le joueur ne bouge plus à cette image (touches et souris restent lisibles).
        pub fn freeze() {
            call(op::E_FREEZE, &[true.into()]);
        }
        /// La souris ne tourne plus le regard du joueur à cette image.
        pub fn lock_look() {
            call(op::E_LOCK_LOOK, &[true.into()]);
        }
        /// Ce que la souris a tourné à cette image, en degrés (cap, inclinaison).
        pub fn mouse_look() -> (f64, f64) {
            two(call(op::E_MOUSE_LOOK, &[]))
        }

        // Vague 5 : agir comme le joueur. Il faut `"actions": true` dans extension.json ; un serveur peut le refuser
        // (`can_act`). Vingt actions par seconde au plus, toutes extensions comprises.

        /// L'extension peut-elle agir ici ?
        pub fn can_act() -> bool {
            b(&call(op::E_CAN_ACT, &[]), 0)
        }
        /// Le jeu a-t-il la souris (aucun menu, aucun écran, pas le chat) ?
        pub fn in_game() -> bool {
            b(&call(op::E_IN_GAME, &[]), 0)
        }
        /// Le nom du joueur.
        pub fn my_name() -> String {
            s(&call(op::E_MY_NAME, &[]), 0)
        }
        /// Les actions encore en file.
        pub fn pending() -> usize {
            match call(op::E_PENDING, &[]).first() {
                Some(Val::Num(v)) => *v as usize,
                _ => 0,
            }
        }
        /// Un geste d'une image : « avancer », « reculer », « gauche », « droite », « sauter », « courir »,
        /// « accroupir », « attaquer », « utiliser », « jeter », « mains ».
        pub fn press(gesture: &str) {
            call(op::E_PRESS, &[gesture.into()]);
        }
        /// Un geste tenu pendant cette image.
        pub fn hold(gesture: &str) {
            call(op::E_HOLD, &[gesture.into(), true.into()]);
        }
        /// Clique une case de l'écran ouvert (« slot:4 », « cont:12 »...).
        pub fn click_slot(slot: &str, right: bool, shift: bool) {
            call(op::E_CLICK_SLOT, &[slot.into(), right.into(), shift.into()]);
        }
        /// Échange une case avec la case 0 à 8 de la barre rapide.
        pub fn swap_slot(slot: &str, hotbar: u8) {
            call(op::E_SWAP_SLOT, &[slot.into(), (hotbar as f64).into()]);
        }
        /// Échange une case avec la main gauche.
        pub fn swap_offhand(slot: &str) {
            call(op::E_SWAP_SLOT, &[slot.into(), "main-gauche".into()]);
        }
        /// Choisit la case 0 à 8 de la barre rapide.
        pub fn select(i: u8) {
            call(op::E_SELECT, &[(i as f64).into()]);
        }
        /// Tourne le regard pour cette image (cap et inclinaison en degrés, comme `look`).
        pub fn look_at(heading: f64, pitch: f64) {
            call(op::E_LOOK_AT, &[heading.into(), pitch.into()]);
        }
        /// Un clic droit sur une face (« est », « ouest », « haut », « bas », « sud », « nord ») du bloc en x, y, z.
        pub fn put(x: f64, y: f64, z: f64, face: &str) {
            call(op::E_PUT, &[x.into(), y.into(), z.into(), face.into()]);
        }
        /// Frappe une créature ou un joueur par son numéro.
        pub fn attack(id: u32) {
            call(op::E_ATTACK, &[(id as f64).into()]);
        }
        /// Envoie une ligne dans le chat (deux par seconde au plus).
        pub fn say(text: &str) {
            call(op::E_SAY, &[text.into()]);
        }
        /// Accepte l'offre numéro `i` du marchand.
        pub fn trade(i: u8) {
            call(op::E_TRADE, &[(i as f64).into()]);
        }
        /// Fabrique une recette depuis l'inventaire ; `fill` : la met dans la grille ouverte (`all` : autant que possible).
        pub fn craft(recipe: u16, fill: bool, all: bool) {
            call(op::E_CRAFT, &[(recipe as f64).into(), fill.into(), all.into()]);
        }
        /// Verrouille une case pour cette image.
        pub fn lock(slot: &str) {
            call(op::E_LOCK, &[slot.into()]);
        }
        /// Laisse marcher, un écran du jeu ouvert, pendant cette image.
        pub fn walk_in_screens() {
            call(op::E_WALK, &[]);
        }
        /// L'herbe et les fleurs n'arrêtent plus les coups pendant cette image.
        pub fn through_plants() {
            call(op::E_THROUGH_PLANTS, &[]);
        }
        /// Une ligne arrive dans le chat (le texte, sa nature) ; `chat_rewrite` et `chat_hide` y agissent.
        pub fn on_chat(f: impl Fn(&str, u8) + 'static) {
            on("chat", move |a| {
                f(&s(a, 0), if let Some(Val::Num(k)) = a.get(1) { *k as u8 } else { 0 });
                true
            });
        }
        pub fn chat_rewrite(text: &str) {
            call(op::E_CHAT_REWRITE, &[text.into()]);
        }
        pub fn chat_hide() {
            call(op::E_CHAT_HIDE, &[]);
        }
        /// Ce que le joueur tape ; `None`, le chat fermé.
        pub fn chat_input() -> Option<String> {
            match call(op::E_CHAT_INPUT, &[]).first() {
                Some(Val::Str(t)) => Some(t.clone()),
                _ => None,
            }
        }
        pub fn set_chat_input(text: &str) {
            call(op::E_SET_CHAT_INPUT, &[text.into()]);
        }
        /// Le visage de qui parle devant ses lignes, pour cette image.
        pub fn chat_heads() {
            call(op::E_CHAT_HEADS, &[]);
        }
        /// Cache une créature chez soi (5 s au plus).
        pub fn hide_entity(id: u32, secs: f64) {
            call(op::E_HIDE_ENTITY, &[(id as f64).into(), secs.into()]);
        }
        /// Fait rougir une créature tout de suite.
        pub fn local_hit(id: u32) {
            call(op::E_LOCAL_HIT, &[(id as f64).into()]);
        }
        /// Le nom de la touche d'un réglage « touche », et celui qu'attend `key_down`.
        pub fn key_name(setting: &str) -> (String, String) {
            let v = call(op::E_KEY_NAME, &[setting.into()]);
            (s(&v, 0), s(&v, 1))
        }
        /// La mémoire (dans ce monde) d'une autre extension, nommée dans `"lit"` de son extension.json.
        pub fn load_of(ext: &str, key: &str) -> Option<String> {
            match call(op::E_LOAD_OF, &[ext.into(), key.into()]).first() {
                Some(Val::Str(t)) => Some(t.clone()),
                _ => None,
            }
        }
        /// Les fichiers d'une autre extension nommée dans `"lit"`.
        pub fn files_of(ext: &str) -> Vec<String> {
            texts(call(op::E_FILES_OF, &[ext.into()]))
        }
        /// Lit un fichier d'une autre extension nommée dans `"lit"`.
        pub fn read_file_of(ext: &str, name: &str) -> Option<String> {
            match call(op::E_READ_FILE_OF, &[ext.into(), name.into()]).first() {
                Some(Val::Str(t)) => Some(t.clone()),
                _ => None,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn listes_de_configuration() {
        let l = super::server::config::json_list(r#"["triche","h\"a,ck", 3 , true]"#);
        assert_eq!(l, ["triche", "h\"a,ck", "3", "true"]);
        assert!(super::server::config::json_list("pas une liste").is_empty());
        let mut cols = Vec::new();
        super::client::extension::parse_map("ff000000c8----------", &mut cols);
        assert_eq!(cols, [super::client::extension::Column { rgb: [255, 0, 0], height: 136, loaded: true }, Default::default()]);
    }
}

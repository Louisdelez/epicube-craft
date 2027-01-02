//! Client Epicube Craft.
//! Usage : epicube-craft [--solo] [--connect hote:port] [--name Pseudo] [--seed 1337] [--world monde] [--lan]
//!         epicube-craft --export-assets     ecrit textures et modeles dans le dossier assets
//! Sans option, le jeu s'ouvre sur l'ecran-titre.
// Windows : pas de fenetre de terminal a cote du jeu (la version de mise au point la garde, pour ses messages).

// Les plages de blocs et d'objets des pays s'enchainent : le compilateur en remonte la chaine (comme dans `shared`).
#![recursion_limit = "512"]

mod account;
mod invitations;
mod assets;
mod relight;
mod horizon;
mod horizon_http;
mod lointain;
mod lointain_disque;
mod lumiere;
mod atlas;
mod betes_pays;
mod betes_suisse;
mod betes_suisse_legendes;
mod betes_suisse_nuits;
mod betes_suisse_faune;
mod betes_legende;
mod betes_monde;
mod betes_sauvages;
mod betes_terre;
mod betes_vivant;
mod vehicules_suisse;
mod vehicules_bras;
mod vehicules_usa;
mod pages;
mod pixel_pays;
mod pixel_suisse_ferme;
mod pixel_suisse_gens;
mod pixel_suisse_legendes;
mod pixel_cristaux;
mod pixel_terre;
mod pixel_usa;
mod pixel_usa_gens;
mod pixel_usa_legende;
mod pixel_usa_terre;
mod pixel_suisse_terre;
mod pixel_suisse_objets;
mod pixel_suisse_alpage;
mod pixel_suisse_eaux;
mod tempete;
mod au_sol;
mod audio;
mod browser;
mod demarrage;
mod carte;
mod atelier;
mod batir;
mod bibli;
mod objets;
mod lettres;
mod theme;
mod accueil;
mod jouer;
mod parametres;
mod liquides;
mod nuages;
mod lisse;
mod peau;
mod bureau;
mod code;
mod fenetres;
mod scene;
mod ecrans;
mod editeur;
mod pieces;
mod coques;
mod engins;
mod tas;
mod toile;
mod pixel_science;
mod postes;
mod carte_ciel;
mod encyclopedie;
mod vue_globe;
mod vues;
mod frontieres;
mod chatbox;
mod langue;
mod narrateur;
mod ezu;
mod controls;
mod fond;
mod font;
mod friends;
mod sounds;
mod faces;
mod foule;
mod gfx;
mod hud;
mod itemdefs;
mod ema;
mod items3d;
mod kakejiku;
mod chikuonki;
mod hakkutsu;
mod kanban;
mod livre;
mod hinagata;
mod meirei;
mod kumiki;
mod kyoku;
mod namae;
mod neige;
mod kensa;
mod kinchaku;
mod library;
mod extensions;
mod ext_contenu;
mod ext_actions;
mod ext_monde;
mod packs;
mod texres;
mod menu;
mod minimap;
mod mondiale;
mod mesh;
mod mesher;
mod terrain;
mod mic;
mod models;
mod modes;
mod reglages;
mod mods;
mod net;
mod nobori;
mod osk;
mod pad;
mod plat;
mod pixels;
mod prof;
mod saves;
mod settings;
mod shashin;
mod touch;
mod skin;
mod skinlib;
mod tsubu;
mod ui;
mod relecture;

use gfx::{Gfx, Post, Uniforms, Vtx};
use glam::{EulerRot, IVec3, Mat3, Mat4, Quat, Vec3};
use menu::Action;
use models::Model;
use net::Net;
use settings::Settings;
use shared::blocks::{self, shape, t, Shape, AIR, B, LAVA, WATER};
use shared::chunk::{idx, Chunk, H};
use shared::items::{self, Slot};
use shared::liquide::BRUT;
use shared::mobs as mk;
use shared::physics::{move_body, step_drop, BlockSource};
use shared::proto::{ClientMsg, ServerMsg, WindowKind, PROTOCOL_VERSION};
use shared::util::{fbm2, hash};
use shared::TPS;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::TryRecvError;
use std::sync::Arc;
use web_time::{Duration, Instant};
use ui::Ui;
use winit::dpi::LogicalSize;
use winit::event::{DeviceEvent, ElementState, Event, MouseButton, MouseScrollDelta, TouchPhase, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::window::{CursorGrabMode, Fullscreen, Icon, Window, WindowBuilder};

/// G34 : les definitions de l'ecran de la fenetre (largeur, hauteur, frequence en milliHertz), de la plus petite a la
/// plus grande, pour le plein ecran exclusif (Minecraft : « Fullscreen Resolution »).
static VIDEO_MODES: std::sync::Mutex<Vec<[u32; 3]>> = std::sync::Mutex::new(Vec::new());

pub(crate) fn video_modes() -> Vec<[u32; 3]> {
    VIDEO_MODES.lock().map(|v| v.clone()).unwrap_or_default()
}

fn read_video_modes(window: &Window) {
    let Some(mon) = window.current_monitor() else { return };
    let mut v: Vec<[u32; 3]> = mon.video_modes().map(|m| [m.size().width, m.size().height, m.refresh_rate_millihertz()]).collect();
    v.sort();
    v.dedup();
    if let Ok(mut g) = VIDEO_MODES.lock() {
        *g = v;
    }
}

/// Le plein ecran voulu : l'actuel (sans changer de mode), ou le mode exclusif choisi s'il existe encore.
fn fullscreen_for(window: &Window, st: &settings::Settings) -> Option<Fullscreen> {
    if !st.fullscreen {
        return None;
    }
    let want = usize::try_from(st.fs_mode).ok().and_then(|i| video_modes().get(i).copied());
    let exclusive = want.and_then(|w| {
        window.current_monitor()?.video_modes().filter(|m| m.size().width == w[0] && m.size().height == w[1] && m.refresh_rate_millihertz() == w[2]).max_by_key(|m| m.bit_depth())
    });
    Some(exclusive.map_or(Fullscreen::Borderless(None), Fullscreen::Exclusive))
}

const HALF_W: f32 = 0.3;
const HEIGHT: f32 = 1.8;
const EYE: f32 = 1.62;
/// Duree d'un coup de bras, en secondes.
const SWING: f32 = 0.3;
fn regard() -> (f32, f32) {
    let v: Vec<f32> = std::env::var("EPICUBE_REGARD").unwrap_or_default().split(',').filter_map(|t| t.trim().parse().ok()).collect();
    (v.first().copied().unwrap_or(0.0).to_radians(), v.get(1).copied().unwrap_or(0.0).to_radians())
}

/// Aide au developpement : EPICUBE_COUP=0.4 fige tous les coups de bras a cet avancement (0 a 1).
fn frozen_swing() -> Option<f32> {
    static AT: std::sync::OnceLock<Option<f32>> = std::sync::OnceLock::new();
    *AT.get_or_init(|| std::env::var("EPICUBE_COUP").ok().and_then(|v| v.parse().ok()))
}

/// De combien l'oeil descend quand on s'accroupit.
const SNEAK_DROP: f32 = 0.3;
/// La version du jeu, telle qu'on la montre.
pub const VERSION: &str = "0.22.1";
const REACH: f32 = 5.0;
/// Altitude et taille des cases de nuages.
const CLOUD_Y: f32 = 250.0;
const CLOUD_CELL: f32 = 12.0;
/// Le plus de particules a la fois (n° 63 de l'audit, comme Horizon).
const MAX_PARTICLES: usize = 16_384;

/// G16 : le fichier des barres sauvegardees du creatif (hotbar.nbt).
const BARS_FILE: &str = "barres.json";

/// Une touche par son nom (`KeyE`, `Digit3`, `Escape`...), pour le script de demonstration.
fn demo_key(name: &str) -> Option<KeyCode> {
    use KeyCode::*;
    [
        KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM, KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ, Digit0, Digit1, Digit2, Digit3, Digit4,
        Digit5, Digit6, Digit7, Digit8, Digit9, Escape, Backspace, Enter, Tab, Space, ArrowLeft, ArrowRight, ArrowUp, ArrowDown, PageUp, PageDown, F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, ShiftLeft, ControlLeft, AltLeft,
    ]
    .into_iter()
    .find(|k| format!("{k:?}") == name)
}

/// Une ligne de la liste des joueurs : nom, plateforme, latence (ms), mode, monde.
type TabLigne = (String, u8, i32, u8, shared::terre::Terre);

/// L'ecran d'arrivee dans un monde : ferme tant que ses abords ne sont pas la, il s'ouvre en un fondu, et le nom du
/// monde reste encore un peu.
struct Arrivee {
    terre: shared::terre::Terre,
    /// Depuis l'arrivee, puis depuis que l'ecran s'ouvre.
    t: f32,
    ouvert: Option<f32>,
}

impl Arrivee {
    /// Au plus longtemps que l'ecran reste ferme : un reseau lent montre le monde qui se charge plutot que rien.
    const PATIENCE: f32 = 8.0;
    const FONDU: f32 = 0.7;
    const NOM: f32 = 3.5;

    /// `ferme` : venu d'un autre monde. Sinon (on rejoint la partie), l'ecran de chargement a deja fait l'attente.
    fn new(terre: shared::terre::Terre, ferme: bool) -> Arrivee {
        Arrivee { terre, t: 0.0, ouvert: (!ferme).then_some(Self::FONDU) }
    }

    fn avancer(&mut self, dt: f32, la: bool) {
        self.t += dt;
        match &mut self.ouvert {
            Some(o) => *o += dt,
            None if (la && self.t > 0.3) || self.t > Self::PATIENCE => self.ouvert = Some(0.0),
            None => {}
        }
    }

    /// L'opacite de l'ecran.
    fn voile(&self) -> f32 {
        self.ouvert.map_or(1.0, |o| (1.0 - o / Self::FONDU).clamp(0.0, 1.0))
    }

    /// L'opacite du nom.
    fn nom(&self) -> f32 {
        (self.t / 0.5).min(1.0) * self.ouvert.map_or(1.0, |o| ((Self::NOM - o) / 0.8).clamp(0.0, 1.0))
    }

    fn finie(&self) -> bool {
        self.ouvert.is_some_and(|o| o >= Self::NOM)
    }
}

/// Les durees d'un titre par defaut (10, 70 et 20 ticks).
const TITLE_TIMES: [f32; 3] = [0.5, 3.5, 1.0];

#[derive(Default, Clone)]
pub struct Input {
    keys: HashSet<KeyCode>,
    pressed: Vec<KeyCode>,
    dx: f32,
    dy: f32,
    pub lmb: bool,
    rmb: bool,
    pub lmb_click: bool,
    rmb_click: bool,
    /// G21 : le clic gauche en cours est un Ctrl + clic, donc un clic droit.
    ctrl_right: bool,
    /// Bouton du milieu (la molette qu'on enfonce).
    mmb: bool,
    mmb_click: bool,
    scroll: f32,
    /// Manche tactile ou de manette : (droite, avant), de -1 a 1. None : on se deplace au clavier.
    stick: Option<(f32, f32)>,
    /// Position du curseur en pixels.
    pub mouse: (f32, f32),
    /// Texte tape depuis la derniere image, et nombre de retours arriere.
    pub text: String,
    pub backspace: u32,
    /// Lettres que viennent de produire des touches : (touche, lettre). Sert a nommer les touches
    /// d'apres le clavier du joueur.
    pub typed: Vec<(KeyCode, String)>,
}

/// Ce que lit le multimetre : la case mesuree, ses lignes, la tension et le courant des trente dernieres secondes.
pub struct Mesure {
    pub pos: [i32; 3],
    pub lignes: Vec<String>,
    pub courbe: std::collections::VecDeque<[f32; 2]>,
    pub quand: f32,
}

/// Ce que voit l'oscilloscope : la piece visee, ses lignes, la duree d'un tour et sa trace (s, V) ; pour ce qui ne se repete pas, la
/// tension des trente dernieres secondes.
pub struct Oscillo {
    pub pos: [i32; 3],
    pub lignes: Vec<String>,
    pub periode: f32,
    pub points: Vec<[f32; 2]>,
    pub histoire: std::collections::VecDeque<f32>,
    pub quand: f32,
}

/// Une phrase du serveur, redite dans la langue du joueur quand les gens d'Amerique la disent (`usa::dits`).
fn redire(texte: String) -> String {
    let l = langue::get();
    shared::usa::dits::traduire(&texte, l, &|m| namae::name(m, l)).unwrap_or(texte)
}

impl Input {
    fn down(&self, k: KeyCode) -> bool {
        self.keys.contains(&k)
    }
    fn axis(&self, pos: KeyCode, neg: KeyCode) -> f32 {
        self.down(pos) as i32 as f32 - self.down(neg) as i32 as f32
    }
    pub fn shift(&self) -> bool {
        self.down(KeyCode::ShiftLeft) || self.down(KeyCode::ShiftRight)
    }
    pub fn ctrl(&self) -> bool {
        self.down(KeyCode::ControlLeft) || self.down(KeyCode::ControlRight) || self.down(KeyCode::SuperLeft)
    }
}

/// Le serveur qui tourne dans le jeu, pour une partie solo ou hebergee.
type Local = server::ServerHandle;

struct World {
    /// Partages avec les fils de maillage (`Arc`) : un chunk n'est copie que s'il change pendant son maillage.
    chunks: HashMap<(i32, i32), Arc<Chunk>>,
    /// Sur la mini-planete (ou l'origine d'affichage reste au centre) : au-dela d'une arete, on lit la face voisine.
    planete: bool,
}

impl World {
    /// La case qu'on lit vraiment ici : elle-meme, ou, sur la planete, celle de la face voisine au-dela d'une arete.
    fn vraie(&self, x: i32, y: i32, z: i32) -> Option<(i32, i32, i32)> {
        if !self.planete || shared::planete::mini::sur_face(x, z) {
            return Some((x, y, z));
        }
        shared::planete::mini::bloc([x, y, z]).map(|[x, y, z]| (x, y, z))
    }

    fn block(&self, x: i32, y: i32, z: i32) -> (B, u8) {
        if y < 0 || y >= H as i32 {
            return (AIR, 0);
        }
        let Some((x, y, z)) = self.vraie(x, y, z) else { return (AIR, 0) };
        match self.chunks.get(&(x >> 4, z >> 4)) {
            Some(c) => {
                let i = idx((x & 15) as usize, y as usize, (z & 15) as usize);
                (c.b[i], c.m[i])
            }
            None => (AIR, 0),
        }
    }
    fn block_at(&self, p: Vec3) -> B {
        self.block(p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32).0
    }

    /// De l'eau en ce point, a sa vraie hauteur : libre, ou gardee dans un bloc (voir `shared::mizu`).
    fn water_at(&self, p: Vec3) -> bool {
        self.liquide_en(p) == Some(WATER)
    }
    /// Ce qu'il y a d'eau au-dessus d'un point qui y trempe (m).
    fn eau_sur(&self, p: Vec3) -> f32 {
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        let haut = (0..200).map_while(|k| self.haut_liquide(x, y + k, z).filter(|h| h.0 == WATER).map(|h| (k, h.1))).last();
        haut.map_or(0.0, |(k, h)| (y + k) as f32 + h - p.y)
    }
    /// Le liquide ou trempe ce point : il compte a sa vraie hauteur.
    fn liquide_en(&self, p: Vec3) -> Option<B> {
        let y = p.y.floor();
        if self.brut_en(p.x.floor() as i32, y as i32, p.z.floor() as i32).is_some_and(|(bas, haut)| (bas..haut).contains(&p.y)) {
            return Some(BRUT);
        }
        self.haut_liquide(p.x.floor() as i32, y as i32, p.z.floor() as i32).filter(|x| x.0 != BRUT && p.y - y < x.1).map(|x| x.0)
    }
    /// Le petrole qui passe par cette case, a sa vraie place : son fond et sa surface.
    fn brut_en(&self, x: i32, y: i32, z: i32) -> Option<(f32, f32)> {
        shared::liquide::brut_en(self, x, y, z).map(|k| (k.0 as f32, k.1 as f32))
    }
    /// Le liquide de cette case et la hauteur qu'il y prend (0 a 1).
    fn haut_liquide(&self, x: i32, y: i32, z: i32) -> Option<(B, f32)> {
        if y < 0 || y >= H as i32 {
            return None;
        }
        let (rx, ry, rz) = self.vraie(x, y, z)?;
        let c = self.chunks.get(&(rx >> 4, rz >> 4))?;
        let i = idx((rx & 15) as usize, ry as usize, (rz & 15) as usize);
        if c.wet_i(i) {
            return Some((WATER, 1.0));
        }
        shared::liquide::haut_en(self, x, y, z).map(|(b, h)| (b, h as f32)).filter(|x| x.1 > 0.0)
    }
    /// Le liquide ou l'on a les pieds, et de combien sa surface est au-dessus d'eux (m, jusqu'a `max`), le petrole qui flotte dessus compris.
    fn bain(&self, p: Vec3, max: f32) -> Option<(B, f32)> {
        let (x, z) = (p.x.floor() as i32, p.z.floor() as i32);
        let mut y = p.y.floor() as i32;
        if let Some((_, haut)) = self.brut_en(x, y, z).filter(|k| k.0 < p.y + 1e-3 && k.1 > p.y) {
            return Some((BRUT, (haut - p.y).min(max)));
        }
        let (b, mut h) = self.haut_liquide(x, y, z).filter(|k| k.0 != BRUT)?;
        let mut haut = y as f32 + h;
        while h >= 1.0 && haut < p.y + max {
            y += 1;
            match self.haut_liquide(x, y, z).filter(|k| k.0 == b) {
                Some((_, k)) => (h, haut) = (k, y as f32 + k),
                None => break,
            }
        }
        if let Some((_, sur)) = self.brut_en(x, haut.floor() as i32, z).filter(|k| k.0 < haut + 0.01) {
            haut = haut.max(sur);
        }
        (haut > p.y).then(|| (b, (haut - p.y).min(max)))
    }

    /// Le plus haut bloc d'une colonne (ce qui arrete la pluie), -1 s'il n'y en a pas ou pas encore.
    fn column_top(&self, x: i32, z: i32) -> i32 {
        let Some(c) = self.chunks.get(&(x >> 4, z >> 4)) else { return -1 };
        let (lx, lz) = ((x & 15) as usize, (z & 15) as usize);
        (0..H).rev().find(|&y| c.b[idx(lx, y, lz)] != AIR).map_or(-1, |y| y as i32)
    }

    /// Premier bloc touche par le rayon : (bloc, case juste avant).
    /// `fluids` : 0 traverse les fluides, 1 vise leur surface, 2 vise toute eau ou lave, 3 le petrole seul ; plus 4, on vise aussi les
    /// akari (on en tient un).
    fn raycast(&self, o: Vec3, d: Vec3, max: f32, fluids: u8) -> Option<(IVec3, IVec3)> {
        let mut p = o.floor().as_ivec3();
        let step = IVec3::new(d.x.signum() as i32, d.y.signum() as i32, d.z.signum() as i32);
        let delta = |v: f32| if v != 0.0 { 1.0 / v.abs() } else { f32::INFINITY };
        let td = Vec3::new(delta(d.x), delta(d.y), delta(d.z));
        let first = |o: f32, p: i32, v: f32, td: f32| {
            if v > 0.0 {
                (p as f32 + 1.0 - o) * td
            } else if v < 0.0 {
                (o - p as f32) * td
            } else {
                f32::INFINITY
            }
        };
        let mut tm = Vec3::new(first(o.x, p.x, d.x, td.x), first(o.y, p.y, d.y, td.y), first(o.z, p.z, d.z, td.z));
        let mut prev = p;
        let mut t0 = 0.0f32;
        loop {
            let (b, m) = self.block(p.x, p.y, p.z);
            // Une flaque ne se vise qu'a sa vraie hauteur.
            let t1 = tm.min_element().min(max);
            let bas = (o.y + d.y * if d.y < 0.0 { t1 } else { t0 }) - p.y as f32;
            let surface = || self.haut_liquide(p.x, p.y, p.z).is_some_and(|k| bas < k.1);
            // Avec un seau vide, on vise aussi les sources de fluide ; le kombu se vise dans son eau.
            let (fl, akari) = (fluids & 3, fluids & 4 != 0);
            // Le petrole se vise a sa vraie surface, souvent plus bas que sa case : depuis elle, on regarde jusqu'ou le rayon quitte la colonne.
            let noir = matches!(fl, 1 | 3) && self.brut_en(p.x, p.y, p.z).is_some_and(|(sous, sur)| {
                let sort = if b == BRUT { tm.x.min(tm.z).min(max) } else { t1 };
                let (de, vers) = (o.y + d.y * t0, o.y + d.y * sort);
                de.min(vers) < sur && de.max(vers) > sous
            });
            if noir {
                return Some((if b == BRUT { p } else { p + IVec3::Y }, prev));
            }
            if b != AIR && shared::kekkai::aimed(b, akari) && (shape(b) != Shape::Fluid || fl == 1 && b != BRUT && surface() || fl == 2 || blocks::sea_plant(b, m)) {
                return Some((p, prev));
            }
            prev = p;
            if tm.min_element() > max {
                return None;
            }
            t0 = t1;
            if tm.x <= tm.y && tm.x <= tm.z {
                p.x += step.x;
                tm.x += td.x;
            } else if tm.y <= tm.z {
                p.y += step.y;
                tm.y += td.y;
            } else {
                p.z += step.z;
                tm.z += td.z;
            }
        }
    }
}

#[cfg(test)]
mod essais_du_petrole {
    use super::*;

    /// Un lac d'un metre, de l'eau jusqu'aux sept huitiemes de sa case, et dessus douze centimetres de petrole ; a cote, il est par terre.
    fn lac() -> World {
        let mut c = Chunk::new();
        for (x, z) in (0..16).flat_map(|x| (0..16).map(move |z| (x, z))) {
            c.set(x, 60, z, blocks::STONE);
            let (bas, haut) = if x < 8 { ((WATER, 0), (BRUT, shared::liquide::eau(12))) } else { ((BRUT, shared::liquide::eau(12)), (AIR, 0)) };
            for (y, (b, m)) in [(61, bas), (62, haut)] {
                c.set(x, y, z, b);
                c.m[idx(x, y, z)] = m;
            }
        }
        World { chunks: HashMap::from([((0, 0), Arc::new(c))]), planete: false }
    }

    /// On le vise, on y trempe et on y marche la ou il est vraiment : pose sur l'eau.
    #[test]
    fn le_petrole_est_la_ou_on_le_voit() {
        let w = lac();
        let la = |x: f32, y: f32| w.liquide_en(Vec3::new(x, y, 8.5));
        assert_eq!([61.1, 61.86, 61.9, 61.98, 62.01].map(|y| la(4.5, y)), [Some(WATER), Some(WATER), Some(BRUT), Some(BRUT), None]);
        assert_eq!([61.01, 61.11, 61.2].map(|y| la(12.5, y)), [Some(BRUT), Some(BRUT), None]);
        let (b, h) = w.bain(Vec3::new(4.5, 61.0, 8.5), 1.8).unwrap();
        assert!(b == WATER && (h - 0.995).abs() < 1e-3, "{b} {h}");
        let (b, h) = w.bain(Vec3::new(12.5, 61.0, 8.5), 1.8).unwrap();
        assert!(b == BRUT && (h - 0.12).abs() < 1e-3, "{b} {h}");
        // De haut, avec un seau : sa case, et celle d'au-dessus ; avec un briquet, de meme ; les mains vides, on passe au travers.
        let vise = |x: f32, fl: u8| w.raycast(Vec3::new(x, 64.0, 8.5), Vec3::new(0.1, -1.0, 0.0).normalize(), 5.0, fl).map(|(p, q)| (p.to_array(), q.to_array()));
        for fl in [1, 3] {
            assert_eq!(vise(4.5, fl), Some(([4, 62, 8], [4, 63, 8])));
            assert_eq!(vise(12.5, fl), Some(([12, 61, 8], [12, 62, 8])));
        }
        assert_eq!(vise(4.5, 0), Some(([4, 60, 8], [4, 61, 8])));
        // De biais, par le cote, sous le bord de sa case mais dans son epaisseur.
        let rase = w.raycast(Vec3::new(8.5, 61.99, 8.5), Vec3::new(-1.0, -0.05, 0.0).normalize(), 5.0, 1);
        assert_eq!(rase.map(|k| k.0.to_array()), Some([7, 62, 8]));
    }
}

/// Le point ou le rayon parti de `o` dans la direction `d` entre dans le bloc `p`, en fractions du bloc (0 a
/// 255 sur chaque axe).
fn entry_point(o: Vec3, d: Vec3, p: IVec3) -> [u8; 3] {
    let lo = p.as_vec3();
    let mut t_in = 0.0f32;
    for a in 0..3 {
        if d[a].abs() > 1e-6 {
            let (t1, t2) = ((lo[a] - o[a]) / d[a], (lo[a] + 1.0 - o[a]) / d[a]);
            t_in = t_in.max(t1.min(t2));
        }
    }
    let q = o + d * t_in - lo;
    [0, 1, 2].map(|a| (q[a].clamp(0.0, 1.0) * 255.0).round() as u8)
}

impl BlockSource for World {
    fn cell(&self, x: i32, y: i32, z: i32) -> Option<(B, u8)> {
        if y < 0 || y >= H as i32 {
            return Some((AIR, 0));
        }
        let Some((x, y, z)) = self.vraie(x, y, z) else { return Some((AIR, 0)) };
        // Zone pas encore recue : None, un mur invisible.
        self.chunks.get(&(x >> 4, z >> 4)).map(|c| {
            let i = idx((x & 15) as usize, y as usize, (z & 15) as usize);
            (c.b[i], c.m[i])
        })
    }
}

struct Remote {
    name: String,
    /// D'ou il joue : un petit logo le dit a cote de son pseudo.
    platform: u8,
    target: Vec3,
    shown: Vec3,
    yaw: f32,
    /// Avancement du pas, pour animer les jambes.
    walk: f32,
    /// Pieces d'armure portees (tete, torse, jambes, pieds), 0 = rien.
    gear: [shared::items::Id; 4],
    /// Leurs garnitures maki-e (`makie::code`).
    trims: [u16; 4],
    /// Les couleurs de son cuir teint (`somekawa::code`).
    tints: [u32; 4],
    /// Secondes pendant lesquelles on le considere encore en train de parler.
    talk: f32,
    /// Temps restant du flash rouge apres un coup.
    hurt: f32,
    /// Case de l'atlas ou se trouve son skin.
    slot: usize,
    /// Orientation de son buste : elle suit son regard avec un temps de retard.
    body_yaw: f32,
    /// Son trajet entre deux positions recues, et le regard vers lequel il tourne.
    glide: Glide,
    yaw_goal: f32,
    pitch_goal: f32,
    /// Objet tenu (0 = rien), et gestes en cours : coup de bras, bouclier leve, arc tendu, accroupi.
    held: shared::items::Id,
    /// Ce que tient sa main gauche.
    off: shared::items::Id,
    /// Les motifs de ce que tiennent sa main droite puis sa gauche (une banniere), 0 sans.
    art: [u64; 2],
    /// G49 : le profil de la tete de joueur qu'il porte, 0 sans.
    head: u64,
    swing: f32,
    guard: bool,
    aim: bool,
    /// Hoko abaisse pour charger.
    charge: bool,
    sneak: bool,
    /// Couche dans un futon.
    sleeping: bool,
    /// Assis dans un vehicule : (vehicule, place, passagers).
    seat: Option<(u32, u8, u8)>,
    /// Invisible (on ne voit que son armure et ce qu'il tient), et lumineux (vu a travers les murs).
    veiled: bool,
    glow: bool,
    /// G26 : il mange ce qu'il tient, depuis tant de ticks.
    eating: bool,
    eat_t: u32,
    /// Postures lissees : accroupi (0 a 1), en l'air (0 a 1).
    sneak_k: f32,
    air_k: f32,
    /// Vitesse au sol lissee, en blocs par seconde, et inclinaison du regard.
    speed: f32,
    pitch: f32,
}

#[derive(Clone)]
struct MobView {
    /// Le demi-pas ou en etait sa marche a l'image d'avant (voir `sounds::pas_bete`) ; `i32::MIN` : pas encore vu.
    step_n: i32,
    kind: shared::mobs::Espece,
    /// Creature de mod dont elle a la taille et la teinte (0 : aucune).
    skin: u32,
    target: Vec3,
    shown: Vec3,
    yaw: f32,
    baby: bool,
    /// Temps restant du flash rouge apres un coup.
    hurt: f32,
    walk: f32,
    /// Son trajet entre deux positions recues, et l'orientation vers laquelle elle tourne.
    glide: Glide,
    yaw_goal: f32,
    /// Secondes avant son prochain cri.
    voice: f32,
    /// Positions passees de la tete : le corps du Wyrm les suit.
    trail: Vec<Vec3>,
    /// Etat d'un chariot : kikansha allume (1) ou non ; ticks de meche du chariot a poudre (-1 : eteinte). Celui
    /// d'un compagnon : assis, apprivoise, en colere, couche, son collier et sa robe (voir `shared::mobs::pet`).
    state: f32,
    /// Le metier d'un villageois d'un autre pays (`trade::Metier`), 0 sinon.
    metier: u32,
    /// Ce qu'elle tient en main et porte sur la tete (0 : rien).
    gear: (shared::items::Id, shared::items::Id, [shared::items::Id; 3]),
    /// Les garnitures maki-e de ce qu'elle porte (`makie::code`).
    trims: [u16; 4],
    /// Les couleurs de son cuir teint (`somekawa::code`).
    tints: [u32; 4],
    /// Secondes pendant lesquelles elle luit a travers les murs (le bonsho qui resonne).
    glow: f32,
    /// Elle brule : des flammes l'entourent.
    fire: bool,
    /// L'ouverture de la sazae-oni, de 0 a 1, qui suit son etat de 0,05 par tick (Shulker.clientPeekAmount).
    peek: f32,
    /// G41 : le balancement d'une barque au-dessus d'une colonne de bulles, de 0 a 1 (AbstractBoat.bubbleMultiplier).
    rock: f32,
    /// Ce qui distingue ses gestes de ceux de sa voisine : elles ne battent pas des ailes ensemble.
    phase: f32,
    /// G23 : l'allure d'un yoroi-kake (drapeaux, pose en degres, main gauche), si elle n'est pas celle de depart.
    stand: Option<Box<(u8, [[i16; 3]; 6], shared::items::Id)>>,
    /// Sa vie et sa vie maximale (`ServerMsg::MobHealth`), pour les extensions ; rien tant que le serveur ne l'a
    /// pas dite.
    health: Option<[f32; 2]>,
}

impl MobView {
    /// L'espece qui fait sa taille et son nom : la sienne si c'est une bete d'un pays, sinon celle du jeu.
    pub(crate) fn espece(&self) -> shared::mobs::Espece {
        shared::betes::espece(self.kind, self.skin)
    }
}

struct ProjView {
    pos: Vec3,
    vel: Vec3,
    /// 0 = fleche, 1 = boule de feu, 2 = lance, 3 = kunai, 4 = lance qui revient, 5 = fiole.
    kind: shared::mobs::Espece,
    /// Plantee dans un bloc : elle ne bouge plus.
    stuck: bool,
}

/// Une brume de remede : ou, son rayon (il fond de 0,1 bloc par seconde), sa couleur.
struct CloudView {
    pos: Vec3,
    radius: f32,
    color: u32,
    age: f32,
}

struct DropView {
    pos: Vec3,
    vel: Vec3,
    item: shared::items::Id,
    /// Ses motifs (une banniere), 0 sans.
    art: u64,
    /// Combien ils sont, et ce qu'un seul est pour l'air et l'eau.
    n: u8,
    corps: shared::physics::Corps,
    age: f32,
}

/// Une orbe d'experience, que le client fait voler entre deux nouvelles du serveur (pas de 1/20 s).
struct OrbView {
    pos: glam::DVec3,
    prev: glam::DVec3,
    vel: glam::DVec3,
    value: u32,
    /// Temps accumule vers le prochain pas, et age (pour l'image qui palpite).
    acc: f32,
    age: f32,
}

/// Eclat projete quand un bloc casse.
/// La tuile d'une gouttelette de geyser (pas une vraie tuile : une perle blanche, qui vit hors de l'eau).
const SPRAY: shared::items::Id = shared::items::Id::MAX - 1;

struct Particle {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    tile: shared::items::Id,
    /// Pesanteur (en blocs par seconde au carre) ; negative, la particule monte comme une fumee.
    grav: f32,
    /// G25 : ce que /particule lui donne en plus (sa couleur, sa taille, son attente).
    tint: Option<Tint>,
    /// Un nombre au hasard tire a sa naissance : le quart de texture que montre un eclat de bloc, la taille d'une
    /// flamme.
    var: u8,
    /// Sa duree de vie a sa naissance (une flamme retrecit en vivant).
    start: f32,
}

/// La couleur d'une tsubu de /particule, de `from` vers `to` au fil de sa vie (`start` : sa duree au depart), sa
/// taille (1 : la taille ordinaire) et l'attente avant qu'elle paraisse (le cri).
#[derive(Clone, Copy)]
struct Tint {
    from: [u8; 4],
    to: [u8; 4],
    size: f32,
    start: f32,
    wait: f32,
}

impl Tint {
    fn color(&self, life: f32) -> [u8; 4] {
        let k = (1.0 - life / self.start.max(1e-3)).clamp(0.0, 1.0);
        std::array::from_fn(|i| (self.from[i] as f32 + (self.to[i] as f32 - self.from[i] as f32) * k).round() as u8)
    }
}

/// Un eclat de hanabi (FireworkParticles.SparkParticle) : sa couleur, celle de son fondu, s'il scintille, s'il laisse
/// une traine.
struct Spark {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
    color: [u8; 3],
    fade: Option<[u8; 3]>,
    twinkle: bool,
    trail: bool,
}

/// Une luciole d'un hotarubukuro (FireflyParticle) : voir `shared::kusa::FIREFLY_LIFE`.
struct Firefly {
    pos: Vec3,
    vel: Vec3,
    age: f32,
    life: f32,
}

/// Distance a laquelle le rayon entre dans la boite, s'il la touche.
fn ray_box(o: Vec3, d: Vec3, min: Vec3, max: Vec3) -> Option<f32> {
    let inv = Vec3::ONE / d;
    let (t0, t1) = ((min - o) * inv, (max - o) * inv);
    let near = t0.min(t1).max_element();
    let far = t0.max(t1).min_element();
    (far >= near.max(0.0)).then_some(near.max(0.0))
}

/// Vecteur recu du serveur (vitesse, recul) : la simple precision lui suffit.
fn v3(v: [f64; 3]) -> Vec3 {
    Vec3::new(v[0] as f32, v[1] as f32, v[2] as f32)
}

fn chunk_of(p: Vec3) -> (i32, i32) {
    ((p.x.floor() as i32) >> 4, (p.z.floor() as i32) >> 4)
}

fn mix3(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k]
}

fn rgb8(c: [f32; 3], a: u8) -> [u8; 4] {
    [(c[0] * 255.0) as u8, (c[1] * 255.0) as u8, (c[2] * 255.0) as u8, a]
}

/// Texture d'une boite.
#[derive(Clone, Copy)]
enum Tex<'a> {
    /// Couleur unie.
    Flat,
    /// La meme tuile sur les six faces.
    Tile(shared::items::Id),
    /// Un rectangle de l'atlas par face.
    Faces(&'a [[f32; 4]; 6]),
}

/// Repere (x, haut, avant) d'un objet tourne de `yaw` autour de la verticale.
/// Il est direct, comme celui de Blockbench : un modele s'affiche tel qu'on l'y voit, sans effet miroir.
/// Ce qui se dessine a chaque image : ce que portent les tanas, la cloche des bonsho, les tessons des jarres haniwa
/// (G105 : les kakejiku et les tokonoma sont des entites, voir `push_hanging`).
fn shows_items(b: B) -> bool {
    shared::woods::is_shelf(b) || shared::bonsho::est(b) || b == shared::haniwa::HANIWA || b == shared::apport::PIECE || shared::ro::bati(b)
}

/// G105 : une entite accrochee (voir `shared::kakeru`) : la peinture du kakejiku, sa part dans chaque case, contre
/// son mur ; la tokonoma (sauf invisible), son fond et ses baguettes, et l'objet expose, tourne par huitiemes (l'ezu
/// dessine montre sa carte, tournee par quarts, de tout le cadre) ; l'objet de la hotaru-tokonoma luit.
fn push_hanging(ents: &mut impl Out, kind: shared::mobs::Espece, d: &shared::kazari::Data, shapes: &items3d::Shapes, light: impl Fn(Vec3) -> [u8; 4]) {
    let rect = |tile: shared::items::Id, q: Option<u8>| {
        let (u, v) = atlas::tile_uv(tile);
        match q {
            Some(q) => {
                let (u, v) = (u + (q % 2) as f32 * 0.5 / 32.0, v + (q / 2) as f32 * 0.5 / 32.0);
                [u + 0.01 / 32.0, v + 0.01 / 32.0, u + 0.49 / 32.0, v + 0.49 / 32.0]
            }
            None => [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0],
        }
    };
    let f = shared::kakeru::face(kind, d);
    let fwd = Vec3::new(f[0] as f32, f[1] as f32, f[2] as f32);
    if kind == shared::kakeru::KAKEJIKU {
        let k = shared::kakeru::variant(d);
        let r = shared::kakejiku::right(d.meta);
        let right = Vec3::new(r[0] as f32, 0.0, r[2] as f32);
        for (q, col, row) in shared::kakeru::cells(kind, d) {
            let corner = Vec3::new(q[0] as f32, q[1] as f32, q[2] as f32);
            let (tile, quarter) = shared::kakejiku::cell(k, col, row);
            let faces: [[f32; 4]; 6] = std::array::from_fn(|f| if f == 4 { rect(tile, Some(quarter)) } else { rect(t::KAKEJIKU, None) });
            let at = corner + Vec3::splat(0.5) - fwd * (0.5 - 1.0 / 32.0);
            push_box(ents, at, [right, Vec3::Y, fwd], Vec3::ZERO, Vec3::new(0.5, 0.5, 1.0 / 32.0), [255; 4], Tex::Faces(&faces), light(corner + Vec3::splat(0.5)));
        }
        return;
    }
    let c = d.cell;
    let corner = Vec3::new(c[0] as f32, c[1] as f32, c[2] as f32);
    let l = light(corner + Vec3::splat(0.5));
    let block = if kind == shared::kakeru::HOTARU { shared::tokonoma::HOTARU } else { shared::tokonoma::TOKONOMA };
    if !d.invisible {
        for (bx, tiles, _) in shared::tokonoma::parts(block, d.meta) {
            let faces: [[f32; 4]; 6] = std::array::from_fn(|f| rect(tiles[f], None));
            let center = corner + Vec3::new((bx[0] + bx[3]) / 2.0, (bx[1] + bx[4]) / 2.0, (bx[2] + bx[5]) / 2.0);
            let half = Vec3::new(bx[3] - bx[0], bx[4] - bx[1], bx[5] - bx[2]) / 2.0;
            push_box(ents, center, [Vec3::X, Vec3::Y, Vec3::Z], Vec3::ZERO, half, [255; 4], Tex::Faces(&faces), l);
        }
    }
    let id = d.item;
    if id == 0 {
        return;
    }
    let up0 = if f[1] != 0 { Vec3::new(0.0, 0.0, -(f[1] as f32)) } else { Vec3::Y };
    let right0 = up0.cross(fwd);
    let turn = shared::tokonoma::turn(d.meta);
    let a = turn as f32 * std::f32::consts::FRAC_PI_4;
    let (sa, ca) = a.sin_cos();
    let (right, up) = (right0 * ca - up0 * sa, up0 * ca + right0 * sa);
    // L'objet d'une tokonoma invisible se tient contre le mur (ItemFrameRenderer : un demi-seizieme plus loin).
    let at = corner + Vec3::from(shared::tokonoma::item_center(d.meta)) - if d.invisible { fwd * (1.0 / 32.0) } else { Vec3::ZERO };
    let l = if kind == shared::kakeru::HOTARU { [l[0], 255, l[2], l[3]] } else { l };
    // G24 : l'ezu dessine expose montre sa carte, de tout le cadre, tournee par quarts (ItemFrameRenderer).
    if id == items::EZU {
        let q = (turn % 4) as f32 * std::f32::consts::FRAC_PI_2;
        let (sq, cq) = q.sin_cos();
        let (right, up) = (right0 * cq - up0 * sq, up0 * cq + right0 * sq);
        if let Some(rect) = ezu::rect(d.art as u32) {
            let at = at + fwd * 0.003;
            let faces = [rect; 6];
            push_box(ents, at, [right, fwd, up], Vec3::ZERO, Vec3::new(0.5, 0.001, 0.5), [255; 4], Tex::Faces(&faces), l);
            push_map_marks(ents, d.art as u32, at + fwd * 0.001, right, fwd, up, 0.5, l, true);
            return;
        }
    }
    let solid = blocks::is_block_item(id) && matches!(blocks::shape(id), Shape::Cube | Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Gate | Shape::Shelf);
    // Ce qu'elle expose a sa vraie taille ; un bloc, son echantillon.
    let (at, size) = if solid { (at + fwd * 0.13, 0.3) } else { (at + fwd * 0.02, au_sol::echelle(shapes, id, d.art).unwrap_or(0.3).min(1.6)) };
    match items3d::forme_de(shapes, id, d.art) {
        Some(_) => au_sol::montrer_a(ents, shapes, (id, d.art), at, [right, up, fwd], size, l),
        None => push_box(ents, at, [right, up, fwd], Vec3::ZERO, Vec3::new(0.2, 0.2, 0.01), [255; 4], Tex::Tile(items::icon(id)), l),
    }
}

/// La face ou s'accroche la sazae-oni (bit 7 et bits 13 a 14 de son etat : 0 au sol, 1 au plafond, puis nord, sud,
/// ouest, est).
fn sazae_face(state: f32) -> u8 {
    let s = state.max(0.0) as i16;
    (((s >> 7) & 1) | (((s >> 13) & 3) << 1)) as u8
}

/// Le quart de tour qui porte le bas de la sazae-oni vers sa face d'accroche.
fn sazae_turn(face: u8) -> Quat {
    use std::f32::consts::{FRAC_PI_2, PI};
    match face {
        1 => Quat::from_rotation_x(PI),
        2 => Quat::from_rotation_x(FRAC_PI_2),
        3 => Quat::from_rotation_x(-FRAC_PI_2),
        4 => Quat::from_rotation_z(-FRAC_PI_2),
        5 => Quat::from_rotation_z(FRAC_PI_2),
        _ => Quat::IDENTITY,
    }
}

fn yaw_basis(yaw: f32) -> [Vec3; 3] {
    [Vec3::new(yaw.cos(), 0.0, -yaw.sin()), Vec3::Y, Vec3::new(yaw.sin(), 0.0, yaw.cos())]
}

/// Boite orientee, en triangles non indexes.
#[allow(clippy::too_many_arguments)]
/// G21 : une ombre ronde, posee a plat : un disque sombre, plus clair au bord.
fn push_shadow(out: &mut Vec<Vtx>, center: Vec3, radius: f32, alpha: f32) {
    let (wu, wv) = atlas::tile_uv(t::WHITE);
    let uv = [wu + 0.5 / 32.0, wv + 0.5 / 32.0];
    let a = (alpha * 255.0) as u8;
    let mid = Vtx { pos: center.into(), uv, color: [0, 0, 0, a], light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT };
    const N: usize = 16;
    for k in 0..N {
        let (a0, a1) = (k as f32 / N as f32 * std::f32::consts::TAU, (k + 1) as f32 / N as f32 * std::f32::consts::TAU);
        let rim = |t: f32| Vtx { pos: (center + Vec3::new(t.cos() * radius, 0.0, t.sin() * radius)).into(), uv, color: [0, 0, 0, 0], light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT };
        out.extend_from_slice(&[mid, rim(a1), rim(a0)]);
    }
}

/// Ou vont les formes d'une creature, d'un objet... : une liste de sommets, ou la liste des entites de l'image, qui
/// garde ses boites entieres (n° 58 : la carte graphique les deploie, `gfx::BoxInst`).
trait Out {
    fn verts(&mut self) -> &mut Vec<Vtx>;
    /// La liste des boites, si elle en garde.
    fn boxes(&mut self) -> Option<&mut Vec<gfx::BoxInst>> {
        None
    }
    /// n° 67 : la liste des particules, si elle en garde.
    fn quads(&mut self) -> Option<&mut Vec<gfx::QuadInst>> {
        None
    }
    /// Ou en sont les listes (sommets, boites), pour retoucher ensuite ce qui a ete ajoute (`affine_since`).
    fn mark(&mut self) -> (usize, usize) {
        let v = self.verts().len();
        (v, self.boxes().map_or(0, |b| b.len()))
    }
    /// Deplace ce qui a ete ajoute depuis `mark` : p -> pivot + m (p - pivot) + add (rotation, echelle).
    fn affine_since(&mut self, mark: (usize, usize), pivot: Vec3, m: Mat3, add: Vec3) {
        for v in &mut self.verts()[mark.0..] {
            v.pos = (pivot + m * (Vec3::from(v.pos) - pivot) + add).to_array();
        }
        if let Some(b) = self.boxes() {
            for b in &mut b[mark.1..] {
                b.o = (pivot + m * (Vec3::from(b.o) - pivot) + add).to_array();
                b.ax = (m * Vec3::from(b.ax)).to_array();
                b.ay = (m * Vec3::from(b.ay)).to_array();
                b.az = (m * Vec3::from(b.az)).to_array();
            }
        }
    }
}

impl Out for Vec<Vtx> {
    fn verts(&mut self) -> &mut Vec<Vtx> {
        self
    }
}

/// La liste des entites opaques de l'image : des sommets, et des boites entieres.
#[derive(Default)]
pub struct Ents {
    v: Vec<Vtx>,
    boxes: Vec<gfx::BoxInst>,
    quads: Vec<gfx::QuadInst>,
}

impl Out for Ents {
    fn verts(&mut self) -> &mut Vec<Vtx> {
        &mut self.v
    }
    fn boxes(&mut self) -> Option<&mut Vec<gfx::BoxInst>> {
        Some(&mut self.boxes)
    }
    fn quads(&mut self) -> Option<&mut Vec<gfx::QuadInst>> {
        Some(&mut self.quads)
    }
}

impl std::ops::Deref for Ents {
    type Target = Vec<Vtx>;
    fn deref(&self) -> &Vec<Vtx> {
        &self.v
    }
}

impl std::ops::DerefMut for Ents {
    fn deref_mut(&mut self) -> &mut Vec<Vtx> {
        &mut self.v
    }
}

fn push_box(out: &mut (impl Out + ?Sized), origin: Vec3, basis: [Vec3; 3], center: Vec3, half: Vec3, color: [u8; 4], tex: Tex, light: [u8; 4]) {
    let (wu, wv) = atlas::tile_uv(t::WHITE);
    if let Some(list) = out.boxes() {
        let rect = |f: usize| match tex {
            Tex::Flat => [wu + 0.5 / 32.0, wv + 0.5 / 32.0, wu + 0.5 / 32.0, wv + 0.5 / 32.0],
            Tex::Tile(tile) => {
                let (u, v) = atlas::tile_uv(tile);
                [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
            }
            Tex::Faces(r) => r[f],
        };
        list.push(gfx::BoxInst {
            o: (origin + basis[0] * center.x + basis[1] * center.y + basis[2] * center.z).to_array(),
            ax: (basis[0] * half.x).to_array(),
            ay: (basis[1] * half.y).to_array(),
            az: (basis[2] * half.z).to_array(),
            uv: [rect(0), rect(1), rect(2), rect(3), rect(4), rect(5)],
            color,
            light,
        });
        return;
    }
    let out = out.verts();
    for (f, (_, corners)) in mesh::FACES.iter().enumerate() {
        let s = mesh::SHADE[f] as u32;
        let col = [
            (color[0] as u32 * s / 255) as u8,
            (color[1] as u32 * s / 255) as u8,
            (color[2] as u32 * s / 255) as u8,
            color[3],
        ];
        let vert = |k: usize| {
            let l = center + (Vec3::from(corners[k]) * 2.0 - Vec3::ONE) * half;
            let [a, b] = mesh::UVS[k];
            let uv = match tex {
                Tex::Flat => [wu + 0.5 / 32.0, wv + 0.5 / 32.0],
                Tex::Tile(tile) => {
                    let (u, v) = atlas::tile_uv(tile);
                    [u + (0.02 + a * 0.96) / 32.0, v + (0.02 + b * 0.96) / 32.0]
                }
                Tex::Faces(r) => [r[f][0] + a * (r[f][2] - r[f][0]), r[f][1] + b * (r[f][3] - r[f][1])],
            };
            Vtx { pos: (origin + basis[0] * l.x + basis[1] * l.y + basis[2] * l.z).to_array(), uv, color: col, light, tint: crate::gfx::NO_TINT }
        };
        for k in [0, 1, 2, 0, 2, 3] {
            out.push(vert(k));
        }
    }
}

/// Une particule : un carre de cote `2 * half` tourne vers la camera (`right`, `up`), incline de `roll`, qui montre le
/// rectangle `rect` de l'atlas (u0, v0, u1, v1).
fn push_sprite(out: &mut (impl Out + ?Sized), at: Vec3, right: Vec3, up: Vec3, half: f32, roll: f32, color: [u8; 4], rect: [f32; 4], light: [u8; 4]) {
    let (s, c) = roll.sin_cos();
    let (r, u) = ((right * c + up * s) * half, (up * c - right * s) * half);
    // n° 67 : une instance, que le shader deploie.
    if let Some(list) = out.quads() {
        list.push(gfx::QuadInst { o: at.to_array(), r: r.to_array(), u: u.to_array(), uv: rect, color, light });
        return;
    }
    let out = out.verts();
    let corner = |k: usize| {
        let (a, b) = [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)][k];
        let pos = at + r * (a * 2.0 - 1.0) + u * (1.0 - b * 2.0);
        let uv = [rect[0] + (rect[2] - rect[0]) * a, rect[1] + (rect[3] - rect[1]) * b];
        Vtx { pos: pos.to_array(), uv, color, light, tint: crate::gfx::NO_TINT }
    };
    for k in [0, 1, 2, 0, 2, 3] {
        out.push(corner(k));
    }
}

/// Les flammes d'une entite en feu (`hw` : sa demi-largeur, `h` : sa hauteur) : des carres de feu anime empiles de ses
/// pieds a sa tete, face a la camera (`eye`), chacun un peu plus pres de la camera que le precedent, une fois sur deux
/// retourne.
fn push_flames(out: &mut Vec<Vtx>, feet: Vec3, hw: f32, h: f32, eye: Vec3) {
    let to_eye = Vec3::new(eye.x - feet.x, 0.0, eye.z - feet.z).normalize_or(Vec3::Z);
    let side = Vec3::new(to_eye.z, 0.0, -to_eye.x);
    let w = (hw * 2.0 * 1.7).max(0.7);
    let (u, v) = atlas::tile_uv(t::FIRE);
    let e = 1.0 / 32.0;
    let layers = ((h + 0.2) / (w * 0.9)).ceil().max(1.0) as usize;
    let step = (h + 0.2) / layers as f32;
    for k in 0..layers {
        let base = feet + Vec3::Y * (k as f32 * step) + to_eye * (hw * 1.2 + 0.1 + k as f32 * 0.03);
        let flip = k % 2 == 1;
        let corner = |a: f32, b: f32| {
            let pos = base + side * (a - 0.5) * w + Vec3::Y * (1.0 - b) * step * 1.25;
            let uu = if flip { 1.0 - a } else { a };
            Vtx { pos: pos.to_array(), uv: [u + (0.01 + uu * 0.98) * e, v + (0.01 + b * 0.98) * e], color: [255; 4], light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT }
        };
        let q = [corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)];
        for i in [0, 1, 2, 0, 2, 3] {
            out.push(q[i]);
        }
    }
}

/// Le bloc que porte un chariot ou une barque derives (`models::cargo_boxes`) : coffre, entonnoir, poudre ou
/// four. Le four montre sa gueule rougeoyante quand le kikansha a du charbon ; la poudre clignote de blanc tous
/// les 5 ticks une fois la meche allumee, et enfle dans ses 10 derniers ticks.
fn push_cargo(out: &mut impl Out, m: &MobView, b: B, col: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(m.yaw);
    let lit = m.kind == mk::FURNACE_CART && m.state > 0.0;
    let meta = if lit { 1 } else { 0 };
    let at = |center: Vec3| m.shown + basis[0] * center.x + basis[1] * center.y + basis[2] * center.z;
    if m.kind == mk::TNT_CART && m.state >= 0.0 {
        let faces = faces_de(b, meta);
        let fuse = m.state;
        let mut half = 0.36;
        if fuse < 10.0 {
            let f = (1.0 - fuse / 10.0).clamp(0.0, 1.0).powi(4);
            half *= 1.0 + f * 0.3;
        }
        let center = at(Vec3::new(0.0, 0.34 + half, 0.0));
        if (fuse as i32 / 5) % 2 == 0 {
            push_box(out, center, basis, Vec3::ZERO, Vec3::splat(half), [255; 4], Tex::Flat, [0, 255, 0, 0]);
        } else {
            push_box(out, center, basis, Vec3::ZERO, Vec3::splat(half), col, Tex::Faces(&faces), light);
        }
        return;
    }
    push_charge(out, (m.kind, b, meta), (m.shown, m.yaw), col, light);
}
/// Les six faces de ce bloc dans l'atlas.
fn faces_de(b: B, meta: u8) -> [[f32; 4]; 6] {
    std::array::from_fn(|f| {
        let (u, v) = atlas::tile_uv(blocks::tile(b, meta, f));
        [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
    })
}
/// Le meme bloc, sur un vehicule range par terre.
fn push_charge(out: &mut impl Out, (k, b, meta): (mk::Espece, B, u8), (ou, yaw): (Vec3, f32), col: [u8; 4], light: [u8; 4]) {
    let (basis, faces) = (yaw_basis(yaw), faces_de(b, meta));
    for (c, h) in models::cargo_boxes(k) {
        push_box(out, ou + basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2], basis, Vec3::ZERO, Vec3::from(*h), col, Tex::Faces(&faces), light);
    }
}

/// Dessine un objet en volume : `size` est sa largeur en blocs, `origin` son centre.
fn push_item(out: &mut impl Out, m: &Model, origin: Vec3, basis: [Vec3; 3], size: f32, light: [u8; 4]) {
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    for p in &m.parts {
        let q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        let center = p.pivot + q * (p.c - p.pivot);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(center * size), axes, Vec3::ZERO, p.h * size, [255; 4], Tex::Faces(&p.uv), light);
    }
}

/// G23 : le yoroi-kake est-il petit (Small) ?
fn yoroi_small(m: &MobView) -> bool {
    m.kind == mk::YOROI_KAKE && m.stand.as_ref().is_some_and(|s| s.0 & shared::yoroikake::SMALL != 0)
}

/// G23 : la rotation d'un membre pose (ArmorStand.Pose, en degres) dans le repere des modeles : x tel quel, y et z
/// inverses (Minecraft pose ses modeles tete en bas, face vers -z).
fn pose_quat(p: [i16; 3]) -> Quat {
    let r = |a: i16| (a as f32).to_radians();
    Quat::from_rotation_z(-r(p[2])) * Quat::from_rotation_y(-r(p[1])) * Quat::from_rotation_x(r(p[0]))
}

/// G23 : le membre d'un yoroi-kake auquel tient un point (tete 0, corps 1, bras gauche 2, bras droit 3, jambe
/// gauche 4, jambe droite 5), et son attache.
fn yoroi_limb(c: Vec3, arms: bool) -> (usize, Vec3) {
    if c.y > 1.55 {
        (0, Vec3::new(0.0, 1.5, 0.0))
    } else if arms && c.x.abs() > 0.3 && c.y > 0.78 && c.y < 1.48 {
        if c.x > 0.0 { (2, Vec3::new(0.3125, 1.375, 0.0)) } else { (3, Vec3::new(-0.3125, 1.375, 0.0)) }
    } else if c.y < 0.76 {
        if c.x > 0.0 { (4, Vec3::new(0.12, 0.75, 0.0)) } else { (5, Vec3::new(-0.12, 0.75, 0.0)) }
    } else {
        (1, Vec3::new(0.0, 1.5, 0.0))
    }
}

/// G23 : le yoroi-kake a sa pose (ArmorStandModel) : son socle (sauf NoBasePlate), ses jambes, son corps, sa tete,
/// ses bras (ShowArms) et ce qu'ils tiennent, son armure qui suit chaque membre ; invisible, seuls l'armure et ses
/// objets se voient ; petit, moitie moins grand.
#[allow(clippy::too_many_arguments)]
fn push_yoroi(out: &mut impl Out, model: &Model, shapes: &items3d::Shapes, m: &MobView, origin: Vec3, k: f32, col: [u8; 4], light: [u8; 4]) {
    use shared::yoroikake as yk;
    let (flags, pose, off) = m.stand.as_deref().copied().unwrap_or((0, [[0, 0, 0], [0, 0, 0], [350, 0, 350], [345, 0, 10], [359, 0, 359], [1, 0, 1]], 0));
    let k = k * if flags & yk::SMALL != 0 { 0.5 } else { 1.0 };
    let arms = flags & yk::ARMS != 0;
    let quats = pose.map(pose_quat);
    let basis = yaw_basis(m.yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    let put = |out: &mut dyn Out, c: Vec3, q: Quat, h: Vec3, color: [u8; 4], tex: Tex| {
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(c * k), axes, Vec3::ZERO, h * k, color, tex, light);
    };
    if flags & yk::INVISIBLE == 0 {
        for p in &model.parts {
            // Le socle ne tourne pas avec les membres.
            if p.c.y < 0.07 {
                if flags & yk::NO_PLATE == 0 {
                    put(out, p.c, Quat::IDENTITY, p.h, col, Tex::Faces(&p.uv));
                }
                continue;
            }
            let (limb, pivot) = yoroi_limb(p.c, false);
            let q = quats[limb];
            put(out, pivot + q * (p.c - pivot), q, p.h, col, Tex::Faces(&p.uv));
        }
        // Les bras : deux baguettes laquees pendues aux epaules.
        if arms {
            for (side, limb) in [(1.0f32, 2usize), (-1.0, 3)] {
                let pivot = Vec3::new(0.3125 * side, 1.375, 0.0);
                let c = Vec3::new(0.375 * side, 1.12, 0.0);
                let q = quats[limb];
                put(out, pivot + q * (c - pivot), q, Vec3::new(0.05, 0.36, 0.05), [150, 100, 58, 255], Tex::Flat);
            }
        }
    }
    // Ce que tiennent ses mains, au bout de ses bras.
    if arms {
        let pi = std::f32::consts::PI;
        for (side, limb, id) in [(-1.0f32, 3usize, m.gear.0), (1.0, 2, off)] {
            if id == 0 {
                continue;
            }
            let pivot = Vec3::new(0.3125 * side, 1.375, 0.0);
            let q = quats[limb];
            let grip = q * Quat::from_rotation_x(0.9) * Quat::from_rotation_y(pi / 2.0);
            let hand = pivot + q * (Vec3::new(0.375 * side, 0.82, 0.12) - pivot);
            let taille = au_sol::echelle(shapes, id, 0).unwrap_or(0.3);
            let center = (hand + grip * Vec3::Y * taille * 0.3) * k;
            au_sol::montrer_a(out, shapes, (id, 0), origin + world(center), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], taille * k, light);
        }
    }
    // Son armure, plaque a plaque, sur le membre qui la porte.
    let pieces = [m.gear.1, m.gear.2[0], m.gear.2[1], m.gear.2[2]];
    if pieces != [0; 4] {
        gear_boxes(0.0, false, pieces, m.trims, m.tints, &mut |c, q0, h, rgb| {
            let (limb, pivot) = yoroi_limb(c, true);
            let q = quats[limb];
            let axes = [world(q * q0 * Vec3::X), world(q * q0 * Vec3::Y), world(q * q0 * Vec3::Z)];
            push_box(out, origin + world((pivot + q * (c - pivot)) * k), axes, Vec3::ZERO, h * k, [rgb[0], rgb[1], rgb[2], 255], Tex::Flat, light);
        });
    }
}

/// Les marques d'une carte posee en `at` (axes `right`, `mn` sa normale, `md` vers le bas de la carte), de
/// demi-cote `half` : tenue en main, ou exposee dans une tokonoma (`framed`).
#[allow(clippy::too_many_arguments)]
fn push_map_marks(ents: &mut impl Out, mid: u32, at: Vec3, right: Vec3, mn: Vec3, md: Vec3, half: f32, l: [u8; 4], framed: bool) {
    let basis = [right, mn, md];
    let s = half / 64.0;
    for [kind, x, z, rot] in ezu::marks(mid) {
        // Dans la tokonoma, ni les porteurs ni les cadres ne se montrent (MapDecorationType.showOnItemFrame).
        if framed && (kind <= shared::ezu::PLAYER_OFF_LIMITS || kind == shared::ezu::FRAME) {
            continue;
        }
        let c = at + right * (x as i8 as f32 / 128.0 * half) + md * (z as i8 as f32 / 128.0 * half) + mn * 0.003;
        let th = rot as f32 * std::f32::consts::TAU / 16.0;
        let (along, across) = (right * th.sin() + md * th.cos(), right * th.cos() - md * th.sin());
        let b = [across, mn, along];
        if kind == shared::ezu::FRAME {
            // G24 : le cadre ou la carte est exposee : une pointe verte, cernee de sombre.
            for (k, w) in [(-1.0f32, 2.2f32), (0.0, 1.5), (1.0, 0.8)] {
                let q = c + along * (k * 1.6 * s);
                push_box(ents, q - mn * 0.001, b, Vec3::ZERO, Vec3::new((w + 0.7) * s, 0.001, 1.5 * s), [24, 60, 24, 255], Tex::Flat, l);
                push_box(ents, q, b, Vec3::ZERO, Vec3::new(w * s, 0.001, 0.8 * s), [60, 200, 60, 255], Tex::Flat, l);
            }
        } else if kind == shared::ezu::PLAYER {
            // Une pointe de trois marches qui s'etrecissent, cernee de sombre.
            for (k, w) in [(-1.0f32, 2.2f32), (0.0, 1.5), (1.0, 0.8)] {
                let q = c + along * (k * 1.6 * s);
                push_box(ents, q - mn * 0.001, b, Vec3::ZERO, Vec3::new((w + 0.7) * s, 0.001, 1.5 * s), [44, 32, 30, 255], Tex::Flat, l);
                push_box(ents, q, b, Vec3::ZERO, Vec3::new(w * s, 0.001, 0.8 * s), [250, 248, 240, 255], Tex::Flat, l);
            }
        } else if kind == shared::ezu::TARGET_X {
            // La croix rouge de la carte au tresor : deux traits croises, cernes de sombre.
            let (d1, d2) = ((right + md) * std::f32::consts::FRAC_1_SQRT_2, (right - md) * std::f32::consts::FRAC_1_SQRT_2);
            for b in [[d1, mn, d2], [d2, mn, -d1]] {
                push_box(ents, c - mn * 0.001, b, Vec3::ZERO, Vec3::new(3.0 * s, 0.001, 1.1 * s), [44, 32, 30, 255], Tex::Flat, l);
                push_box(ents, c, b, Vec3::ZERO, Vec3::new(2.5 * s, 0.001, 0.6 * s), [196, 40, 32, 255], Tex::Flat, l);
            }
        } else if (shared::ezu::STRUCTURE..shared::ezu::STRUCTURE + shared::ezu::KINDS).contains(&kind) {
            // G7 : l'embleme de l'ouvrage que cherche une carte d'explorateur : un toit sur un mur,
            // de la couleur de son genre, cerne de sombre.
            const COLORS: [u32; 16] = [0xC43A30, 0xC8A060, 0xE0C080, 0xB07040, 0xE8F0F8, 0x7A5A3A, 0x4A8A3A, 0x5A6A3A, 0x3A8AB8, 0xC87A3A, 0x5A3A2A, 0x9A7A5A, 0x2A4A5A, 0x9A9A9A, 0xD8B868, 0x40C0B0];
            let rgb = COLORS[(kind - shared::ezu::STRUCTURE) as usize];
            let col = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
            push_box(ents, c - mn * 0.001, basis, Vec3::ZERO, Vec3::new(2.6 * s, 0.001, 2.8 * s), [44, 32, 30, 255], Tex::Flat, l);
            push_box(ents, c + md * (1.0 * s), basis, Vec3::ZERO, Vec3::new(1.6 * s, 0.001, 1.4 * s), col, Tex::Flat, l);
            push_box(ents, c - md * (0.8 * s), basis, Vec3::ZERO, Vec3::new(2.0 * s, 0.001, 0.6 * s), col, Tex::Flat, l);
            push_box(ents, c - md * (1.8 * s), basis, Vec3::ZERO, Vec3::new(1.0 * s, 0.001, 0.5 * s), col, Tex::Flat, l);
        } else if kind >= shared::ezu::BANNER {
            // Une banniere marquee : sa hampe et son etoffe, de sa couleur.
            let rgb = shared::dyes::WOOL_RGB[(kind - shared::ezu::BANNER) as usize & 15];
            let col = [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255];
            push_box(ents, c - mn * 0.001, basis, Vec3::ZERO, Vec3::new(2.0 * s, 0.001, 3.0 * s), [44, 32, 30, 255], Tex::Flat, l);
            push_box(ents, c + md * (0.4 * s), basis, Vec3::ZERO, Vec3::new(1.4 * s, 0.001, 2.0 * s), col, Tex::Flat, l);
            push_box(ents, c - md * (2.2 * s), basis, Vec3::ZERO, Vec3::new(1.8 * s, 0.001, 0.4 * s), [120, 84, 50, 255], Tex::Flat, l);
        } else {
            let r = if kind == shared::ezu::PLAYER_OFF_MAP { 1.6 * s } else { 1.0 * s };
            push_box(ents, c - mn * 0.001, basis, Vec3::ZERO, Vec3::new(r + 0.6 * s, 0.001, r + 0.6 * s), [44, 32, 30, 255], Tex::Flat, l);
            push_box(ents, c, basis, Vec3::ZERO, Vec3::new(r, 0.001, r), [250, 248, 240, 255], Tex::Flat, l);
        }
    }
}

/// G23 : comment se tourne un kazari (Display.BillboardConstraints) : comme l'entite (`fixed`), face a la camera
/// autour de l'axe vertical (`vertical`), autour de son axe de cote (`horizontal`), ou tout a fait (`center`).
fn kazari_turn(billboard: u8, yaw: f32, look: Vec3) -> [Vec3; 3] {
    use shared::kazari::{CENTER, HORIZONTAL, VERTICAL};
    let back = -look;
    match billboard {
        VERTICAL => yaw_basis(back.x.atan2(back.z)),
        HORIZONTAL => {
            let [x, _, z0] = yaw_basis(yaw);
            let z = (back - x * back.dot(x)).normalize_or(z0);
            [x, z.cross(x), z]
        }
        CENTER => {
            let z = back.normalize_or(Vec3::Z);
            let x = Vec3::Y.cross(z).normalize_or(yaw_basis(yaw)[0]);
            [x, z.cross(x), z]
        }
        _ => yaw_basis(yaw),
    }
}

/// G23 : le texte d'un kazari, comme le dessine Minecraft (TextDisplayRenderer) : 1/40 de bloc par point de police,
/// des lignes de 10 points posees au-dessus de l'entite et centrees sur elle, alignees a gauche, a droite ou au
/// milieu ; derriere, le fond (ARGB) qui deborde d'un point ; l'ombre, d'un point en bas a droite, au quart de la
/// couleur. `basis` porte deja la rotation et l'echelle de sa transformation.
fn push_kazari_text(out: &mut Vec<Vtx>, back: &mut Vec<Vtx>, d: &shared::kazari::Data, origin: Vec3, basis: [Vec3; 3], light: [u8; 4]) {
    const K: f32 = 0.025;
    let lines = d.lines(kanban::width);
    let w = lines.iter().map(|t| kanban::width(t)).fold(0.0, f32::max);
    let h = lines.len() as f32 * 10.0 - 1.0;
    let normal = basis[0].cross(basis[1]).normalize_or(Vec3::Z);
    // Un point du texte (x vers la droite, y vers le bas, depuis son coin haut-gauche), dans le monde.
    let at = |x: f32, y: f32, lift: f32| (origin + basis[0] * ((x + 1.0 - w / 2.0) * K) + basis[1] * ((h - y) * K) + normal * lift).to_array();
    let quad = |out: &mut Vec<Vtx>, x0: f32, y0: f32, x1: f32, y1: f32, uv: [f32; 4], color: [u8; 4], lift: f32| {
        let c = [(at(x0, y1, lift), [uv[0], uv[3]]), (at(x1, y1, lift), [uv[2], uv[3]]), (at(x1, y0, lift), [uv[2], uv[1]]), (at(x0, y0, lift), [uv[0], uv[1]])];
        for i in [0, 1, 2, 0, 2, 3] {
            out.push(Vtx { pos: c[i].0, uv: c[i].1, color, light, tint: crate::gfx::NO_TINT });
        }
    };
    let bg = d.background;
    if bg >> 24 != 0 {
        let (u, v) = atlas::tile_uv(t::WHITE);
        let white = [u + 0.5 / 32.0, v + 0.5 / 32.0, u + 0.5 / 32.0, v + 0.5 / 32.0];
        quad(back, -1.0, -1.0, w, h, white, [(bg >> 16) as u8, (bg >> 8) as u8, bg as u8, (bg >> 24) as u8], 0.0);
    }
    for (k, line) in lines.iter().enumerate() {
        let lw = kanban::width(line);
        let mut pen = match d.align {
            1 => 0.0,
            2 => w - lw,
            _ => (w - lw) / 2.0,
        };
        for ch in line.chars() {
            let g = atlas::glyph(ch);
            if g.w > 0.5 && ch != ' ' {
                let (x0, y0) = (pen + g.ox, k as f32 * 10.0 + g.oy);
                if d.shadow {
                    quad(out, x0 + 1.0, y0 + 1.0, x0 + 1.0 + g.w, y0 + 1.0 + g.h, g.uv, [63, 63, 63, 255], 0.003);
                }
                quad(out, x0, y0, x0 + g.w, y0 + g.h, g.uv, [255; 4], 0.006);
            }
            pen += g.adv;
        }
    }
}

/// Comme `push_model`, pour une partie des pieces d'un modele.
#[allow(clippy::too_many_arguments)]
/// Un vehicule d'Amerique : ses roues tournent du chemin qu'il a fait (`walk`, trois fois la distance).
fn push_vehicule(out: &mut impl Out, parts: &[models::Part], origin: Vec3, yaw: f32, (pente, essieu): (f32, Vec3), walk: f32, color: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    // Dans une pente, le nez se leve.
    let nez = Quat::from_rotation_x(-pente.to_radians());
    let world = |v: Vec3| { let v = nez * v; basis[0] * v.x + basis[1] * v.y + basis[2] * v.z };
    let origin = origin + basis[1] * essieu.y + basis[2] * essieu.z;
    for p in parts {
        let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        if let Some(r) = vehicules_usa::rayon(p.leg) {
            q = Quat::from_rotation_x(walk / 3.0 / r) * q;
        } else if p.leg.abs() == 1 {
            // Les jambes d'un attelage.
            q = Quat::from_rotation_x(walk.sin() * 0.55 * p.leg as f32) * q;
        }
        let center = p.pivot + q * (p.c - p.pivot);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(center - essieu), axes, Vec3::ZERO, p.h, color, Tex::Faces(&p.uv), light);
    }
}

fn push_parts(out: &mut impl Out, parts: &[models::Part], origin: Vec3, yaw: f32, k: f32, walk: f32, color: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    for p in parts.iter().filter(|p| p.plain()) {
        // Meme ordre de rotation que Blockbench : z, puis y, puis x.
        let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        if p.leg != 0 {
            q = Quat::from_rotation_x(walk.sin() * 0.6 * p.leg as f32) * q;
        }
        let center = p.pivot + q * (p.c - p.pivot);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(center * k), axes, Vec3::ZERO, p.h * k, color, Tex::Faces(&p.uv), light);
    }
}

/// Ce que fait un habitant d'Amerique, dans son etat : il salue de la main, il est assis.
const SALUE: i16 = 1 << 11;
const ASSIS: i16 = 1 << 12;

/// Un habitant d'Amerique qui salue ou qui est assis.
#[allow(clippy::too_many_arguments)]
fn push_gens(out: &mut impl Out, parts: &[models::Part], origin: Vec3, yaw: f32, k: f32, etat: i16, walk: f32, clock: f32, color: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    for p in parts.iter().filter(|p| p.plain()) {
        let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        let (bras, droite) = (p.c.y > 0.85, p.c.x < 0.0);
        if p.leg != 0 {
            let geste = if bras && droite && etat & SALUE != 0 {
                // Le bras leve, la main qui va et vient.
                Quat::from_rotation_z(-2.5 + (clock * 9.0).sin() * 0.28)
            } else if etat & ASSIS != 0 {
                // Les jambes devant soi, les mains sur les genoux.
                Quat::from_rotation_x(if bras { -0.75 } else { -1.35 })
            } else {
                Quat::from_rotation_x(walk.sin() * 0.6 * p.leg as f32)
            };
            q = geste * q;
        }
        let center = p.pivot + q * (p.c - p.pivot);
        push_box(out, origin + world(center * k), [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)], Vec3::ZERO, p.h * k, color, Tex::Faces(&p.uv), light);
    }
}

/// Une bete sauvage d'un pays, dans sa posture.
#[allow(clippy::too_many_arguments)]
fn push_bete(out: &mut impl Out, parts: &[models::Part], origin: Vec3, yaw: f32, k: f32, pose: &betes_terre::Pose, color: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    for p in parts {
        let (c, q) = pose.place(p);
        push_box(out, origin + world(c * k), [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)], Vec3::ZERO, p.h * k, color, Tex::Faces(&p.uv), light);
    }
}

/// Posture d'un joueur vu de l'exterieur.
struct Stance {
    /// Angle des jambes (les bras font l'inverse), en radians.
    swing: f32,
    /// Accroupi, de 0 a 1 : le buste se penche.
    bend: f32,
    /// Inclinaison du regard : la tete la suit. `head_yaw` : de combien elle est tournee par rapport au buste.
    pitch: f32,
    head_yaw: f32,
    /// Phase de la respiration : les bras au repos s'ecartent a peine, en rythme.
    breath: f32,
    /// Bras qui ne balancent pas : ils portent un geste (frapper, parer, viser).
    arm_r: Option<Quat>,
    arm_l: Option<Quat>,
    /// Assis dans un vehicule : jambes tendues devant soi, un peu ecartees, bras avances.
    sit: bool,
    /// En l'air, de 0 a 1 : les genoux se replient.
    air: f32,
    /// La main droite tient quelque chose : l'avant-bras se leve, pret.
    holding: bool,
    /// L'expression du visage (`skin::BLINK`, `skin::TALK`...), 0 pour le visage tel quel.
    face: u8,
}

/// Les epaules (attache des bras), le coude et la main d'un bras droit au repos, dans le repere du modele (`skin::model`).
const SHOULDER: Vec3 = Vec3::new(-0.375, 1.47, 0.0);
const ELBOW: Vec3 = Vec3::new(-0.375, 1.13, -skin::LIMB);
const HAND: Vec3 = Vec3::new(-0.375, 0.79, 0.03);

impl Stance {
    /// Applique a une piece ce qui touche tout le haut du corps : le regard pour la tete, le buste penche. Le buste
    /// est ce qui est au-dessus des hanches.
    fn upper(&self, c: Vec3, q: Quat, head: bool) -> (Vec3, Quat) {
        self.upper_at(c, q, head, c.y > 0.8)
    }

    /// Comme `upper`, quand la piece dit elle-meme si elle est du buste (un bras, ce que tient la main) : le buste
    /// tourne un peu a contre-pas en marchant et respire ; la tete garde son regard.
    fn upper_at(&self, c: Vec3, q: Quat, head: bool, torso: bool) -> (Vec3, Quat) {
        let (mut c, mut q) = (c, q);
        if head {
            let (neck, look) = (Vec3::new(0.0, 1.5, 0.0), Quat::from_rotation_y(self.head_yaw) * Quat::from_rotation_x(-self.pitch.clamp(-1.1, 1.1) - 0.3 * self.bend));
            (c, q) = (neck + look * (c - neck), look * q);
        }
        if torso || head {
            // L'epaule recule avec le bras qui recule ; les gestes et la selle gardent le buste droit.
            if !head && !self.sit && self.arm_r.is_none() && self.arm_l.is_none() {
                let twist = Quat::from_rotation_y(-0.24 * self.swing * (1.0 - self.air));
                (c, q) = (twist * c, twist * q);
            }
            c.y += 0.005 * (self.breath * 1.8).sin();
        }
        if self.bend > 0.001 && (torso || head) {
            let (hip, lean) = (Vec3::new(0.0, 0.78, 0.0), Quat::from_rotation_x(0.38 * self.bend));
            (c, q) = (hip + lean * (c - hip), lean * q);
        }
        (c, q)
    }

    /// Rotation d'un membre : `leg` est son sens de balancement, `pivot` son attache.
    fn limb(&self, leg: i8, pivot: Vec3) -> Quat {
        let arm = pivot.y > 1.2;
        let over = if arm { if pivot.x < 0.0 { self.arm_r } else { self.arm_l } } else { None };
        // Un bras au repos pend un peu ecarte du corps, et respire.
        let sway = if arm { pivot.x.signum() * (0.05 + 0.03 * (self.breath * 1.8).sin()) } else { 0.0 };
        if self.sit {
            return over.unwrap_or(if arm { Quat::from_rotation_z(sway) * Quat::from_rotation_x(-0.63) } else { sit_leg(pivot.x) });
        }
        // Accroupi, les cuisses avancent (les genoux plient, voir `bend`).
        let crouch = if arm { 0.0 } else { -0.55 * self.bend };
        over.unwrap_or(Quat::from_rotation_z(sway) * Quat::from_rotation_x(self.swing * leg as f32 + crouch))
    }

    /// De combien plie le bas d'un membre (rotation autour de x, en radians) : le coude avance l'avant-bras (angle
    /// negatif), le genou recule le tibia (positif). Le membre qui passe derriere plie le plus, comme dans un pas.
    fn bend(&self, leg: i8, pivot: Vec3) -> f32 {
        let a = self.swing * leg as f32;
        if pivot.y > 1.2 {
            let over = if pivot.x < 0.0 { self.arm_r } else { self.arm_l };
            if over.is_some() {
                return -0.12;
            }
            if self.sit {
                return -0.55;
            }
            let ready = if self.holding && pivot.x < 0.0 { 0.35 } else { 0.0 };
            -(0.14 + 0.03 * (self.breath * 1.8 + 1.0).sin() + 0.85 * (-a).max(0.0) + ready)
        } else if self.sit {
            1.3
        } else {
            0.06 + 1.4 * a.max(0.0) + 0.2 * (-a).max(0.0) + 1.1 * self.bend + 0.55 * self.air
        }
    }

    /// Un bras entier : la rotation du haut, celle du bas, et ou va un point du bas (`at`, au repos).
    fn arm_point(&self, side: f32, at: Vec3) -> (Vec3, Quat) {
        let flip = Vec3::new(side, 1.0, 1.0);
        let (shoulder, elbow, at) = (SHOULDER * flip, ELBOW * flip, at * flip);
        let leg = if side > 0.0 { 1 } else { -1 };
        let up = self.limb(leg, shoulder);
        let q = up * Quat::from_rotation_x(self.bend(leg, shoulder));
        (shoulder + up * (elbow - shoulder) + q * (at - elbow), q)
    }

    /// La main droite, dans le repere du modele : sa place et l'orientation de l'avant-bras.
    fn hand(&self) -> (Vec3, Quat) {
        let (c, q) = self.arm_point(1.0, HAND);
        self.upper_at(c, q, false, true)
    }

    /// La main gauche, de meme.
    fn hand_left(&self) -> (Vec3, Quat) {
        let (c, q) = self.arm_point(-1.0, HAND);
        self.upper_at(c, q, false, true)
    }
}

/// L'expression d'un visage a cet instant (`skin::BLINK`...) : la douleur d'abord, les yeux clos du dormeur, l'effort
/// d'un coup ou d'un tir, la bouche qui bat quand il parle ou mange ; sinon un clignement de temps en temps, chacun
/// a son rythme (`seed`).
fn face_of(seed: u32, t: f32, hurt: bool, asleep: bool, effort: bool, talk: bool) -> u8 {
    let s = (seed % 97) as f32;
    if hurt {
        skin::HURT
    } else if asleep {
        skin::BLINK
    } else if effort {
        skin::EFFORT
    } else if talk && ((t * 9.0 + s) as i64) % 2 == 0 {
        skin::TALK
    } else if (t + s * 0.37).rem_euclid(3.4 + (seed % 7) as f32 * 0.4) < 0.13 {
        skin::BLINK
    } else {
        0
    }
}

/// Une jambe d'un joueur assis (comme le modele de Minecraft) : tendue en avant a 81 degres, ecartee de 18.
fn sit_leg(side: f32) -> Quat {
    Quat::from_rotation_y(0.314 * side.signum()) * Quat::from_rotation_x(-1.414)
}

/// Un joueur tel qu'on le voit de l'exterieur : ou il est, comment il se tient, ce qu'il fait.
struct Person {
    feet: Vec3,
    /// Direction du regard, et orientation du buste (elle suit le regard avec retard).
    yaw: f32,
    body_yaw: f32,
    pitch: f32,
    /// Pas de marche (phase), vitesse au sol, et de 0 a 1 : en l'air, accroupi, avancement du coup de bras.
    walk: f32,
    speed: f32,
    air: f32,
    sneak: f32,
    hit: f32,
    guard: bool,
    aim: bool,
    charge: bool,
    /// Couche (dans un futon).
    lying: bool,
    /// Assis dans un vehicule.
    sit: bool,
    held: shared::items::Id,
    off: shared::items::Id,
    /// Les motifs de ce que tiennent la main droite puis la gauche (une banniere), 0 sans.
    art: [u64; 2],
    gear: [shared::items::Id; 4],
    /// Les garnitures maki-e de sa tenue (`makie::code`).
    trims: [u16; 4],
    /// Les couleurs de son cuir teint (`somekawa::code`).
    tints: [u32; 4],
    hurt: bool,
    breath: f32,
    /// Invisible : seuls son armure et ce qu'il tient se dessinent.
    veiled: bool,
    /// G27 : sa taille (attribut `scale`), autour des pieds.
    scale: f32,
    /// G49 : la case de la peau que montre la tete de joueur a profil qu'il porte.
    head_skin: Option<usize>,
    /// L'expression de son visage (`face_of`).
    face: u8,
}

/// Le mouvement d'une entite dont le serveur donne la position vingt fois par seconde, a intervalles
/// pas tout a fait reguliers. Plutot que de courir apres chaque position recue (ce qui donne des a-coups),
/// on estime sa vitesse, on prolonge sa course entre deux nouvelles, et l'image la suit en douceur.
#[derive(Clone, Copy)]
struct Glide {
    /// Derniere position recue, vitesse estimee, temps ecoule depuis.
    last: Vec3,
    vel: Vec3,
    since: f32,
    known: bool,
}

impl Glide {
    fn new() -> Glide {
        Glide { last: Vec3::ZERO, vel: Vec3::ZERO, since: 0.0, known: false }
    }

    /// Une nouvelle position arrive. `jump` : l'entite vient d'etre deplacee d'un coup (teleportation).
    fn aim(&mut self, p: Vec3, jump: bool) {
        if !self.known || jump {
            self.vel = Vec3::ZERO;
        } else {
            let seen = (p - self.last) / self.since.clamp(0.03, 0.3);
            self.vel = self.vel * 0.75 + seen * 0.25;
        }
        (self.last, self.since, self.known) = (p, 0.0, true);
    }

    /// Avance d'une image : rend la nouvelle place a montrer, a partir de celle qui l'etait.
    fn step(&mut self, dt: f32, shown: Vec3) -> Vec3 {
        self.since += dt;
        // Sans nouvelles depuis un moment, l'entite s'est arretee : on ne prolonge plus sa course.
        let trust = if self.since < 0.16 { 1.0 } else { (1.0 - (self.since - 0.16) / 0.1).max(0.0) };
        if trust == 0.0 {
            self.vel = Vec3::ZERO;
        }
        let ahead = self.last + self.vel * trust * self.since.min(0.2);
        shown + (ahead - shown) * (1.0 - (-dt * 5.0).exp())
    }
}

/// Ramene un angle entre -pi et pi.
fn wrap(a: f32) -> f32 {
    let pi = std::f32::consts::PI;
    (a + pi).rem_euclid(2.0 * pi) - pi
}

/// Le buste suit le regard : aussitot quand on marche, et seulement passe 50 degres d'ecart quand on est a l'arret.
fn turn_body(body_yaw: &mut f32, yaw: f32, speed: f32, dt: f32) {
    let diff = wrap(yaw - *body_yaw);
    if speed > 0.4 {
        *body_yaw += diff * (dt * 10.0).min(1.0);
    } else if diff.abs() > 0.87 {
        *body_yaw += diff - 0.87 * diff.signum();
    }
}

/// L'angle d'un dormeur : celui du futon (ou de la natte) sous ses pieds, du pied vers le chevet. Rien sur un futon
/// d'une seule case, qui n'a pas de sens.
fn bed_yaw(world: &World, feet: Vec3) -> Option<f32> {
    let (b, m) = world.block(feet.x.floor() as i32, (feet.y - 0.1).floor() as i32, feet.z.floor() as i32);
    (shared::blocks::is_bed(b) && m & shared::blocks::BED_PAIR != 0).then(|| {
        let d = shared::signal::DIRS4[(m & 3) as usize];
        (d[0] as f32).atan2(d[2] as f32)
    })
}

/// G44 : les pieces mobiles d'une tete animee, dans son repere (en pixels, le centre de sa boite a l'origine, le
/// visage vers +z) : leur charniere, leur rotation, leur centre depuis la charniere et leurs demi-tailles. Le museau
/// et la machoire de la tete de Ryūjin, les oreilles de celle d'inoshishi-bito, au temps `t` de leur animation.
fn head_parts(b: shared::blocks::B, t: f32) -> Vec<(Vec3, Quat, Vec3, Vec3)> {
    if b == shared::dokuro::RYUJIN {
        vec![
            (Vec3::new(0.0, -1.0, 4.0), Quat::IDENTITY, Vec3::new(0.0, 0.0, 2.0), Vec3::new(3.0, 1.5, 2.0)),
            (Vec3::new(0.0, -2.5, 4.0), Quat::from_rotation_x(shared::dokuro::jaw(t)), Vec3::new(0.0, -0.75, 2.0), Vec3::new(2.5, 0.75, 2.0)),
        ]
    } else {
        let (left, right) = shared::dokuro::ears(t);
        vec![
            (Vec3::new(4.0, 3.0, 0.0), Quat::from_rotation_z(left), Vec3::new(0.5, -2.5, 0.0), Vec3::new(0.5, 2.5, 2.0)),
            (Vec3::new(-4.0, 3.0, 0.0), Quat::from_rotation_z(-right), Vec3::new(-0.5, -2.5, 0.0), Vec3::new(0.5, 2.5, 2.0)),
        ]
    }
}

/// G44 : les pieces mobiles d'une tete animee posee, autour du centre de sa boite (`at`), tournee de `turn`, `px`
/// etant la taille d'un de ses pixels.
fn push_head_parts(out: &mut impl Out, at: Vec3, turn: Quat, px: f32, b: shared::blocks::B, t: f32, tile: shared::items::Id, light: [u8; 4]) {
    for (hinge, rot, c, h) in head_parts(b, t) {
        let q = turn * rot;
        let pos = at + turn * (hinge * px) + q * (c * px);
        push_box(out, pos, [q * Vec3::X, q * Vec3::Y, q * Vec3::Z], Vec3::ZERO, h * px, [255; 4], Tex::Tile(tile), light);
    }
}

/// Dessine un joueur entier : son corps dans sa posture, son armure, l'objet qu'il tient.
fn push_person(out: &mut impl Out, model: &Model, fonds: au_sol::Fonds, p: &Person, light: [u8; 4]) {
    let start = out.mark();
    push_person_standing(out, model, fonds, p, light);
    // Couche dans un futon : tout le corps bascule sur le dos, la tete vers le chevet (`body_yaw` est alors l'angle du
    // futon, voir `bed_yaw`).
    if p.lying {
        let right = Vec3::new(p.body_yaw.cos(), 0.0, -p.body_yaw.sin());
        let q = Quat::from_axis_angle(right, std::f32::consts::FRAC_PI_2);
        out.affine_since(start, p.feet, Mat3::from_quat(q), Vec3::Y * 0.22);
    }
    if p.scale != 1.0 {
        out.affine_since(start, p.feet, Mat3::from_diagonal(Vec3::splat(p.scale)), Vec3::ZERO);
    }
}

/// Comment une main tient cela : sa rotation, son echelle, ou est son milieu. Un outil se prend par le manche, une lance par son tiers ; le
/// reste est devant la paume, et ce qui est haut ne traine pas par terre.
fn prise(shapes: &items3d::Shapes, (id, art): (shared::items::Id, u64), hand: Vec3, q: Quat) -> (Quat, f32, Vec3) {
    let st = shared::items::Stack { art, ..shared::items::Stack::new(id, 1) };
    let boite = shared::taille::boite(&st).map(|x| x as f32);
    let e = au_sol::mesure(shapes, id, art).filter(|m| m.port != au_sol::Port::Echantillon).map(|m| m.k);
    if !blocks::is_block_item(id) && (matches!(itemdefs::pose(id), items3d::Pose::Tool) || postes::chose::longue(&st)) {
        // Le modele d'un outil est dresse, manche en bas : on le couche vers l'avant. (Un simple dessin est en biais dans son carre.)
        let grip = q * Quat::from_rotation_x(1.25) * Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
        let biais = if postes::chose::dresse(id, art) { Quat::IDENTITY } else { Quat::from_rotation_z(std::f32::consts::FRAC_PI_4) };
        let au = boite[0] * if boite[0] > 1.5 { 0.2 } else { 0.4 };
        return (grip * biais, e.unwrap_or(0.6), hand + grip * Vec3::Y * if e.is_some() { au } else { 0.25 });
    }
    let Some(s) = e else { return (q, 0.26, hand + q * Vec3::new(0.0, -0.06, 0.1)) };
    let mut c = hand + q * Vec3::new(0.0, -0.05, 0.05 + boite[2].min(0.3) * 0.5);
    c.y = c.y.max(boite[0] * 0.5 + 0.05);
    (q, s, c)
}
/// Un outil des pays devant les yeux : son image est en biais dans son carre, ou bien il est tel qu'on l'a bati.
fn outil_de_dessin(id: shared::items::Id) -> (glam::Mat3, f32, f32) {
    let hand = items3d::Pose::Tool.hand();
    if postes::chose::dresse(id, 0) { (hand, 0.38, 0.11) } else { (hand * glam::Mat3::from_rotation_z(std::f32::consts::FRAC_PI_4), 0.3, 0.11) }
}
/// Ce que porte tout le corps : une brouette, a deux bras devant soi ; un cor des Alpes, sur l'epaule, le pavillon derriere ; un canoe,
/// retourne sur la tete. Vrai : c'est ainsi que va cet objet ; sinon il se tient dans une main.
fn push_a_bras_le_corps(out: &mut impl Out, fonds: au_sol::Fonds, (id, art): (shared::items::Id, u64), pieds: Vec3, yaw: f32, l: [u8; 4]) -> bool {
    use au_sol::Port;
    let Some((m, tel_quel)) = au_sol::porte_tel_quel(fonds, id, art, l) else { return false };
    let (b, d) = (yaw_basis(yaw), m.cotes());
    let (axes, au) = match m.port {
        // Sa longueur d'une main a l'autre ; ce qui est haut descend, pour laisser voir.
        Port::Bras => {
            let axes = if d.z > d.x { [-b[2], b[1], b[0]] } else { b };
            (axes, b[1] * (1.08 - (d.y - 0.45).clamp(0.0, 0.5) + d.y * 0.5) + b[2] * (0.2 + d.x.min(d.z) * 0.5))
        }
        // Sous le bras droit, debout sur son long cote, dans le sens de la marche.
        Port::Flanc => {
            let mut r = [0, 1, 2];
            r.sort_by(|i, j| d[*j].total_cmp(&d[*i]));
            let mut axes = [Vec3::ZERO; 3];
            (axes[r[0]], axes[r[1]], axes[r[2]]) = (b[2], b[1], b[0]);
            if axes[0].cross(axes[1]).dot(axes[2]) < 0.0 {
                axes[r[2]] = -b[0];
            }
            (axes, b[0] * (-0.51 - d[r[2]] * 0.5) + b[1] * (0.7 + d[r[1]] * 0.5) + b[2] * 0.15)
        }
        // Un peu penche : la main tient l'avant, plus bas que l'arriere.
        Port::Epaule => {
            let (avant, dessus) = (b[2] * 0.98 - b[1] * 0.2, b[1] * 0.98 + b[2] * 0.2);
            let (axes, mince) = if d.x >= d.y.max(d.z) {
                ([-avant, dessus, b[0]], d.y)
            } else if d.y >= d.z {
                ([b[0], avant, -dessus], d.z)
            } else {
                ([-b[0], dessus, -avant], d.y)
            };
            (axes, b[0] * -0.3 + b[1] * 1.5 + dessus * (mince * 0.5) + b[2] * 0.1)
        }
        Port::Tete => (if d.x > d.z { [b[2], -b[1], b[0]] } else { [-b[0], -b[1], b[2]] }, b[1] * (1.84 + d.y * 0.5) + b[2] * 0.1),
        Port::Main | Port::Echantillon => return false,
    };
    let ou = m.depuis_le_milieu(pieds + au, axes);
    if tel_quel.is_empty() {
        au_sol::montrer_a(out, fonds.shapes, (id, art), ou, axes, m.k, l);
    } else {
        out.verts().extend(tel_quel.into_iter().map(|q| Vtx { pos: (ou + axes[0] * q.pos[0] + axes[1] * q.pos[1] + axes[2] * q.pos[2]).into(), ..q }));
    }
    true
}

fn push_person_standing(out: &mut impl Out, model: &Model, fonds: au_sol::Fonds, p: &Person, light: [u8; 4]) {
    let shapes = fonds.shapes;
    let pi = std::f32::consts::PI;
    // Les membres balancent selon l'allure, s'ecartent en l'air ; le bras droit porte les gestes.
    let stride = p.walk.sin() * 0.6 * (p.speed / 4.3).clamp(0.0, 1.35);
    let head_yaw = wrap(p.yaw - p.body_yaw).clamp(-1.3, 1.3);
    // Viser et parer se font dans l'axe du regard.
    let facing = Quat::from_rotation_y(head_yaw);
    let level = -(1.5 + p.pitch.clamp(-1.2, 1.2));
    let arm_r = if p.aim || p.charge {
        Some(facing * Quat::from_rotation_x(level))
    } else if p.guard {
        Some(facing * Quat::from_rotation_y(-0.5) * Quat::from_rotation_x(-1.15))
    } else if p.hit > 0.0 {
        Some(Quat::from_rotation_z(0.2 * p.hit) * Quat::from_rotation_x(-(0.3 + 1.5 * p.hit)))
    } else {
        None
    };
    let arm_l = p.aim.then(|| facing * Quat::from_rotation_y(-0.45) * Quat::from_rotation_x(level));
    // Les bras de qui porte : dessous, a l'epaule, ou leves jusqu'aux bords du canoe.
    let lever = |a: f32| Some(Quat::from_rotation_x(-a));
    let (arm_r, arm_l) = match au_sol::porte(shapes, p.held, p.art[0]).map(|m| m.port) {
        Some(au_sol::Port::Bras) => (lever(0.85), lever(0.85)),
        Some(au_sol::Port::Flanc) => (lever(0.05), arm_l),
        Some(au_sol::Port::Epaule) => (lever(1.5), arm_l),
        Some(au_sol::Port::Tete) => (lever(2.3), lever(2.3)),
        _ => (arm_r, arm_l),
    };
    let st = Stance { swing: stride + (0.5 - stride) * p.air, bend: p.sneak, pitch: p.pitch, head_yaw, breath: p.breath, arm_r, arm_l, sit: p.sit, air: p.air, holding: p.held != 0, face: p.face };
    // Le corps descend un peu quand les jambes s'ecartent, a chaque pas.
    let bob = 0.028 * p.walk.sin().abs() * (p.speed / 4.3).clamp(0.0, 1.0) * (1.0 - p.air) * (!p.sit) as u8 as f32;
    let feet = p.feet - Vec3::Y * (0.12 * p.sneak + bob);
    if !p.veiled {
        push_player(out, model, feet, p.body_yaw, &st, if p.hurt { [255, 110, 110, 255] } else { [255; 4] }, light);
    }
    push_gear(out, feet, p.body_yaw, &st, p.gear, p.trims, p.tints, p.head_skin, light);
    // Ce que tient la main droite : un outil se tient par le manche, pointe en avant ; tout y a sa vraie longueur.
    let basis = yaw_basis(p.body_yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    let vraie = |id, art, sinon: f32| au_sol::echelle(shapes, id, art).unwrap_or(sinon);
    if p.held != 0 && !push_a_bras_le_corps(out, fonds, (p.held, p.art[0]), feet, p.body_yaw, light) {
        let (hand, q) = st.hand();
        let (grip, size, center) = if p.held == items::SHIELD {
            // Le bouclier : dresse devant soi quand on pare, pendu au bras sinon.
            let grip = if p.guard { facing } else { q * Quat::from_rotation_y(pi / 2.0) };
            (grip, vraie(p.held, p.art[0], 0.7), hand + if p.guard { facing * Vec3::new(0.12, 0.05, 0.14) } else { Vec3::new(-0.08, 0.1, 0.0) })
        } else if p.held == items::YUMI {
            // L'arc : dresse dans l'axe du tir quand on vise. Un yumi se tient sous son milieu : il ne traine pas par terre.
            let grip = if p.aim { facing * Quat::from_rotation_x(-p.pitch.clamp(-1.2, 1.2)) * Quat::from_rotation_y(pi / 2.0) } else { Quat::from_rotation_y(pi / 2.0) };
            let s = vraie(p.held, p.art[0], 0.75);
            (grip, s, hand + grip * Vec3::Y * 0.17 * s + if p.aim { facing * Vec3::new(0.0, 0.0, 0.1) } else { Vec3::ZERO })
        } else if p.charge && items::hoko(p.held).is_some() {
            // En charge, le hoko pointe dans l'axe du regard, tenu au tiers arriere.
            let grip = facing * Quat::from_rotation_x(pi / 2.0 - p.pitch.clamp(-1.2, 1.2)) * Quat::from_rotation_y(pi / 2.0);
            let s = vraie(p.held, p.art[0], 0.95);
            (grip, s, hand + grip * Vec3::Y * 0.2 * s)
        } else {
            prise(shapes, (p.held, p.art[0]), hand, q)
        };
        au_sol::montrer_a(out, shapes, (p.held, p.art[0]), feet + world(center), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], size, light);
    }
    // Ce que tient la main gauche : le bouclier se leve quand on pare et que la droite n'en a pas.
    if p.off != 0 {
        let (hand, q) = st.hand_left();
        let (grip, size, center) = if p.off == items::SHIELD {
            let up = p.guard && p.held != items::SHIELD;
            let grip = if up { facing } else { q * Quat::from_rotation_y(-pi / 2.0) };
            (grip, vraie(p.off, p.art[1], 0.7), hand + if up { facing * Vec3::new(-0.12, 0.05, 0.14) } else { Vec3::new(0.08, 0.1, 0.0) })
        } else {
            prise(shapes, (p.off, p.art[1]), hand, q)
        };
        au_sol::montrer_a(out, shapes, (p.off, p.art[1]), feet + world(center), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], size, light);
    }
}

/// Dessine un joueur dans sa posture.
fn push_player(out: &mut impl Out, m: &Model, origin: Vec3, yaw: f32, st: &Stance, color: [u8; 4], light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    for p in &m.parts {
        // Une expression ne se montre que quand le visage la prend.
        if let models::Role::Face(k) = p.role {
            if st.face != k + 1 {
                continue;
            }
        }
        let mut q = Quat::from_euler(EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        let c = match (p.leg, p.role) {
            (0, _) => p.pivot + q * (p.c - p.pivot),
            // Le bas d'un membre : il suit le haut, puis plie au coude ou au genou.
            (leg, models::Role::Lower(joint)) => {
                let up = st.limb(leg, p.pivot);
                let low = up * Quat::from_rotation_x(st.bend(leg, p.pivot));
                q = low * q;
                p.pivot + up * (joint - p.pivot) + low * (p.c - joint)
            }
            (leg, _) => {
                q = st.limb(leg, p.pivot) * q;
                p.pivot + q * (p.c - p.pivot)
            }
        };
        // Les bras sont du buste, les jambes non.
        let torso = p.leg == 0 || p.pivot.y > 1.2;
        let (center, q) = st.upper_at(c, q, p.leg == 0 && p.c.y > 1.5, torso);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(center), axes, Vec3::ZERO, p.h, color, Tex::Faces(&p.uv), light);
    }
}

/// Armure portee par un joueur : des plaques posees sur son modele, qui suivent sa posture.
fn push_gear(out: &mut impl Out, origin: Vec3, yaw: f32, st: &Stance, mut gear: [shared::items::Id; 4], trims: [u16; 4], tints: [u32; 4], head_skin: Option<usize>, light: [u8; 4]) {
    let basis = yaw_basis(yaw);
    let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
    // G49 : la tete de joueur a profil portee : la tete de ce joueur, sa peau et son chapeau, a la place de la sienne.
    if let Some(slot) = head_skin.filter(|_| gear[0] == shared::dokuro::HITO as shared::items::Id) {
        gear[0] = 0;
        let (center, q) = st.upper(Vec3::new(0.0, 1.74, 0.0), Quat::IDENTITY, true);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        for (over, half) in [(false, 0.29), (true, 0.31)] {
            let rects = skin::head_rects(slot, over);
            push_box(out, origin + world(center), axes, Vec3::ZERO, Vec3::splat(half), [255; 4], Tex::Faces(&rects), light);
        }
    }
    // Les jambieres suivent les cuisses et les tibias du joueur ; `walk` ne sert qu'aux tetes portees qui bougent.
    let walk = (st.swing / 0.6).clamp(-1.0, 1.0).asin();
    let pose = |leg: i8, x: f32| {
        let hip = Vec3::new(x, 0.76, 0.0);
        (st.limb(leg, hip), st.bend(leg, hip))
    };
    gear_boxes_posed(walk, &pose, gear, trims, tints, &mut |center, q, h, col| {
        let (center, q) = st.upper(center, q, center.y > 1.5);
        let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
        push_box(out, origin + world(center), axes, Vec3::ZERO, h, [col[0], col[1], col[2], 255], Tex::Flat, light);
    });
}

/// Les plaques d'une tenue, dans le repere du modele du joueur : centre, orientation, demi-tailles, couleur. Les jambes
/// balancent de 0,6 x sin(walk), raides (ou tendues devant soi, assis).
pub(crate) fn gear_boxes(walk: f32, sit: bool, gear: [shared::items::Id; 4], trims: [u16; 4], tints: [u32; 4], emit: &mut dyn FnMut(Vec3, Quat, Vec3, [u8; 3])) {
    let pose = |leg: i8, x: f32| (if sit { sit_leg(x) } else { Quat::from_rotation_x(walk.sin() * 0.6 * leg as f32) }, 0.0);
    gear_boxes_posed(walk, &pose, gear, trims, tints, emit)
}

/// Comme `gear_boxes`, chaque jambe posee par `pose` (sens du balancement, x de la hanche) : la rotation de la cuisse
/// et le pli du genou ; ce qui est sous le genou (jambieres, sandales) suit le tibia.
fn gear_boxes_posed(walk: f32, pose: &dyn Fn(i8, f32) -> (Quat, f32), gear: [shared::items::Id; 4], trims: [u16; 4], tints: [u32; 4], emit: &mut dyn FnMut(Vec3, Quat, Vec3, [u8; 3])) {
    // (plaques, lacage, garniture) de chaque matiere.
    const LOOK: [[[u8; 3]; 3]; 9] = [
        [[160, 106, 62], [228, 216, 180], [110, 70, 48]],
        [[184, 190, 106], [58, 42, 34], [111, 122, 52]],
        [[84, 90, 106], [192, 54, 44], [210, 217, 226]],
        [[232, 185, 58], [142, 42, 38], [255, 227, 138]],
        [[95, 221, 216], [43, 110, 154], [200, 250, 244]],
        [[58, 72, 120], [232, 185, 58], [232, 185, 58]],
        [[216, 120, 74], [44, 42, 54], [95, 184, 152]],
        // (la carapace de kappa n'en a pas : elle est dessinee a part)
        [[62, 132, 70], [196, 206, 150], [40, 96, 52]],
        // Les mailles kusari : un gris d'acier sombre, laces bleu nuit, garniture claire.
        [[132, 138, 148], [40, 48, 82], [196, 200, 208]],
    ];
    // Boite fixe (leg = 0) ou attachee a une jambe qui se balance autour de la hanche.
    let mut bx = |c: [f32; 3], h: [f32; 3], col: [u8; 3], leg: i8| {
        let (c, h) = (Vec3::from(c), Vec3::from(h));
        if leg == 0 {
            return emit(c, Quat::IDENTITY, h, col);
        }
        let (thigh, knee) = pose(leg, c.x);
        let hip = Vec3::new(c.x, 0.76, 0.0);
        if c.y < 0.38 && knee != 0.0 {
            // Sous le genou : le tibia plie autour du genou, pris sur le devant de la jambe (voir `skin::model`).
            let joint = Vec3::new(c.x, 0.38, skin::LIMB);
            let q = thigh * Quat::from_rotation_x(knee);
            emit(hip + thigh * (joint - hip) + q * (c - joint), q, h, col);
        } else {
            emit(hip + thigh * (c - hip), thigh, h, col);
        }
    };
    let look = |id: shared::items::Id| items::armor(id).filter(|a| a.1 != items::KAPPA_TIER).map(|(_, tier)| LOOK[tier as usize]);
    // Le cuir teint : ses plaques a sa couleur, sa garniture un peu plus sombre (`somekawa`).
    let look_at = |slot: usize| {
        look(gear[slot]).map(|mut l| {
            if let Some(rgb) = shared::somekawa::rgb_of(tints[slot]).filter(|_| items::armor(gear[slot]).is_some_and(|a| a.1 == 0)) {
                l[0] = rgb;
                l[2] = rgb.map(|v| (v as u16 * 7 / 10) as u8);
            }
            l
        })
    };
    if gear[0] == items::KAPPA_SHELL {
        // La carapace de kappa : un dome vert d'ecailles, son rebord clair, et le bec du kappa sur le front.
        let (shell, rim, scute) = ([62, 132, 70], [196, 206, 150], [40, 96, 52]);
        bx([0.0, 1.96, -0.01], [0.28, 0.12, 0.28], shell, 0);
        bx([0.0, 2.09, -0.01], [0.2, 0.04, 0.2], scute, 0);
        bx([0.0, 1.85, -0.01], [0.3, 0.02, 0.3], rim, 0);
        bx([0.0, 1.9, 0.29], [0.08, 0.03, 0.03], [226, 186, 72], 0);
    }
    if gear[0] == shared::blocks::CARVED_KABOCHA as shared::items::Id {
        // La kabocha sculptee coiffee : la courge orangee, sa queue, ses yeux et sa bouche creuses.
        let (rind, hole) = ([226, 132, 40], [58, 30, 12]);
        bx([0.0, 1.74, 0.0], [0.29, 0.29, 0.29], rind, 0);
        bx([0.0, 2.06, 0.0], [0.04, 0.04, 0.04], [92, 120, 48], 0);
        for x in [-0.11, 0.11] {
            bx([x, 1.8, 0.292], [0.055, 0.045, 0.006], hole, 0);
        }
        bx([0.0, 1.63, 0.292], [0.14, 0.03, 0.006], hole, 0);
    }
    if shared::dokuro::is(gear[0] as shared::blocks::B) {
        // Le crane ou la tete coiffee : sa teinte, ses orbites ou ses yeux, son nez, ses dents (voir `dokuro`).
        let (bone, hole) = match shared::dokuro::rank(gear[0] as shared::blocks::B) {
            1 => ([226, 218, 198], [26, 22, 20]),
            2 => ([220, 62, 56], [255, 216, 72]),
            3 => ([232, 180, 138], [58, 42, 96]),
            4 => ([255, 238, 194], [255, 196, 60]),
            5 => ([64, 176, 126], [244, 204, 92]),
            6 => ([150, 92, 62], [236, 160, 156]),
            _ => ([60, 56, 54], [12, 10, 9]),
        };
        bx([0.0, 1.74, 0.0], [0.29, 0.29, 0.29], bone, 0);
        for x in [-0.11, 0.11] {
            bx([x, 1.81, 0.292], [0.07, 0.055, 0.006], hole, 0);
        }
        bx([0.0, 1.69, 0.292], [0.035, 0.02, 0.006], hole, 0);
        bx([0.0, 1.6, 0.292], [0.17, 0.02, 0.006], [106, 100, 96], 0);
    }
    vetements(gear, &mut bx);
    if let Some([plate, lace, trim]) = look_at(0) {
        if items::armor(gear[0]).is_some_and(|a| a.1 == 0) {
            // Chapeau kasa : un large cone de paille.
            let straw = [222, 196, 130];
            bx([0.0, 2.0, 0.0], [0.44, 0.025, 0.44], straw, 0);
            bx([0.0, 2.07, 0.0], [0.27, 0.05, 0.27], straw, 0);
            bx([0.0, 2.15, 0.0], [0.11, 0.04, 0.11], plate, 0);
        } else {
            // Kabuto : bol, visiere, couvre-nuque lace et cornes du cimier.
            bx([0.0, 1.95, -0.01], [0.27, 0.12, 0.27], plate, 0);
            bx([0.0, 2.08, -0.01], [0.19, 0.04, 0.19], plate, 0);
            bx([0.0, 1.88, 0.3], [0.2, 0.02, 0.05], plate, 0);
            bx([0.0, 1.74, -0.29], [0.3, 0.1, 0.04], lace, 0);
            bx([0.0, 1.66, -0.31], [0.32, 0.03, 0.04], plate, 0);
            for sx in [-1.0, 1.0] {
                bx([sx * 0.29, 1.74, -0.08], [0.04, 0.1, 0.2], lace, 0);
                bx([sx * 0.12, 2.12, 0.27], [0.03, 0.12, 0.015], trim, 0);
                bx([sx * 0.19, 2.24, 0.27], [0.03, 0.05, 0.015], trim, 0);
            }
            bx([0.0, 2.02, 0.28], [0.06, 0.05, 0.015], trim, 0);
        }
    }
    if gear[1] == items::HAGOROMO {
        // Robe de plumes : une longue robe claire bordee de duvet.
        bx([0.0, 1.07, 0.0], [0.28, 0.435, 0.17], [246, 238, 248], 0);
        bx([0.0, 0.84, 0.0], [0.29, 0.05, 0.18], [208, 112, 160], 0);
        bx([0.0, 0.64, 0.0], [0.3, 0.04, 0.19], [200, 226, 255], 0);
    } else if let Some([plate, lace, trim]) = look_at(1) {
        // Cuirasse do : plastron lace, epaulieres et jupe de plaques.
        bx([0.0, 1.13, 0.0], [0.275, 0.36, 0.165], plate, 0);
        for y in [0.96, 1.13, 1.3] {
            bx([0.0, y, 0.0], [0.28, 0.018, 0.17], lace, 0);
        }
        bx([0.0, 0.76, 0.0], [0.29, 0.06, 0.18], trim, 0);
        // Les epaulieres coiffent le haut des bras.
        for sx in [-1.0, 1.0] {
            bx([sx * 0.38, 1.43, 0.0], [0.145, 0.09, 0.145], plate, 0);
            bx([sx * 0.38, 1.37, 0.0], [0.15, 0.018, 0.15], lace, 0);
        }
    }
    if let Some([plate, lace, _]) = look_at(2) {
        // Cuissards haidate.
        for (sx, leg) in [(1.0, 1i8), (-1.0, -1)] {
            bx([sx * 0.12, 0.5, 0.0], [0.125, 0.22, 0.135], plate, leg);
            bx([sx * 0.12, 0.5, 0.0], [0.13, 0.018, 0.14], lace, leg);
        }
    }
    if let Some([plate, lace, trim]) = look_at(3) {
        // Jambieres suneate et sandales.
        for (sx, leg) in [(1.0, 1i8), (-1.0, -1)] {
            bx([sx * 0.12, 0.17, 0.0], [0.13, 0.12, 0.14], plate, leg);
            bx([sx * 0.12, 0.27, 0.0], [0.135, 0.02, 0.145], lace, leg);
            bx([sx * 0.12, 0.03, 0.03], [0.13, 0.03, 0.18], trim, leg);
        }
    }
    // Les garnitures maki-e : le motif laque sur l'avant (et le dos du torse), dans la couleur de sa matiere.
    let kasa = items::armor(gear[0]).is_some_and(|a| a.1 == 0);
    let faces: [&[([f32; 3], [f32; 2], f32, i8)]; 4] = [
        if gear[0] == items::KAPPA_SHELL {
            &[([0.0, 1.96, 0.27], [0.28, 0.12], 1.0, 0)]
        } else if kasa {
            &[([0.0, 2.07, 0.27], [0.27, 0.05], 1.0, 0)]
        } else {
            &[([0.0, 1.95, 0.26], [0.27, 0.12], 1.0, 0), ([0.0, 1.95, -0.28], [0.27, 0.12], -1.0, 0)]
        },
        &[([0.0, 1.13, 0.165], [0.275, 0.36], 1.0, 0), ([0.0, 1.13, -0.165], [0.275, 0.36], -1.0, 0)],
        &[([0.12, 0.5, 0.135], [0.125, 0.22], 1.0, 1), ([-0.12, 0.5, 0.135], [0.125, 0.22], 1.0, -1)],
        &[([0.12, 0.17, 0.14], [0.13, 0.12], 1.0, 1), ([-0.12, 0.17, 0.14], [0.13, 0.12], 1.0, -1)],
    ];
    for slot in 0..4 {
        let Some((p, m)) = shared::makie::unpack(trims[slot] as u64).filter(|_| shared::makie::trimmable(gear[slot])) else { continue };
        let col = shared::makie::color(m, gear[slot]);
        for &(c, [hu, hv], side, leg) in faces[slot] {
            for r in shared::makie::MOTIFS[p] {
                // Vu de dos, le motif se lit a l'endroit.
                let u = r[0] * side;
                bx([c[0] + u * hu, c[1] + r[1] * hv, c[2] + side * 0.012], [r[2] * hu, r[3] * hv, 0.006], col, leg);
            }
        }
    }
    // G44 : portee, la tete de Ryūjin claque des machoires et celle d'inoshishi-bito agite les oreilles au pas de qui
    // la porte (l'animation des tetes portees suit la marche).
    let head = gear[0] as shared::blocks::B;
    if shared::dokuro::animated(head) {
        let (px, at, t) = (0.29 / 4.0, Vec3::new(0.0, 1.74, 0.0), walk / 0.6662);
        let col = if head == shared::dokuro::RYUJIN { [64, 176, 126] } else { [150, 92, 62] };
        for (hinge, rot, c, h) in head_parts(head, t) {
            emit(at + hinge * px + rot * (c * px), rot, h * px, col);
        }
    }
}

/// Les vetements d'Amerique (lot O4), portes : dans les memes couleurs que leurs dessins.
fn vetements(gear: [shared::items::Id; 4], bx: &mut dyn FnMut([f32; 3], [f32; 3], [u8; 3], i8)) {
    use shared::apport as ap;
    let deux = [(1.0f32, 1i8), (-1.0, -1)];
    habits_des_alpes(gear, bx);
    if gear[0] == ap::CHAPEAU {
        // Un large bord releve sur les cotes, la calotte pincee, un ruban sombre.
        let (feutre, ombre, ruban) = ([158, 122, 82], [132, 100, 66], [72, 44, 30]);
        bx([0.0, 1.95, 0.0], [0.36, 0.018, 0.44], feutre, 0);
        for s in [-1.0, 1.0] {
            bx([s * 0.4, 1.985, 0.0], [0.045, 0.035, 0.36], ombre, 0);
            bx([s * 0.15, 2.23, 0.0], [0.09, 0.035, 0.22], feutre, 0);
        }
        bx([0.0, 2.08, 0.0], [0.265, 0.12, 0.265], feutre, 0);
        bx([0.0, 1.995, 0.0], [0.272, 0.03, 0.272], ruban, 0);
        bx([0.0, 1.995, 0.275], [0.04, 0.03, 0.006], [226, 182, 76], 0);
    }
    if gear[1] == ap::MANTEAU_BISON {
        // Le poil brun, un col epais, ouvert sur la doublure claire.
        let (poil, sombre, doux) = ([104, 70, 44], [72, 46, 30], [196, 160, 116]);
        bx([0.0, 1.07, 0.0], [0.285, 0.43, 0.175], poil, 0);
        bx([0.0, 1.06, 0.178], [0.05, 0.42, 0.006], doux, 0);
        bx([0.0, 1.46, 0.0], [0.24, 0.06, 0.2], sombre, 0);
        bx([0.0, 0.67, 0.0], [0.295, 0.04, 0.185], sombre, 0);
        for s in [-1.0, 1.0] {
            bx([s * 0.38, 1.36, 0.0], [0.14, 0.17, 0.14], poil, 0);
            bx([s * 0.38, 1.18, 0.0], [0.145, 0.03, 0.145], sombre, 0);
        }
    }
    if gear[1] == ap::MANTEAU_PLUIE {
        // La paille de riz en pelerine sur la toile ciree bleue.
        let (toile, pli, paille, ombre) = ([60, 100, 144], [40, 72, 104], [208, 176, 96], [160, 128, 56]);
        bx([0.0, 1.0, 0.0], [0.28, 0.4, 0.17], toile, 0);
        bx([0.0, 0.62, 0.0], [0.29, 0.03, 0.18], pli, 0);
        for (y, w) in [(1.44, 0.26), (1.31, 0.31), (1.18, 0.35)] {
            bx([0.0, y, 0.0], [w, 0.07, w * 0.66], paille, 0);
            bx([0.0, y - 0.07, 0.0], [w + 0.01, 0.014, w * 0.66 + 0.01], ombre, 0);
        }
        bx([0.0, 1.46, 0.18], [0.03, 0.04, 0.02], [184, 52, 44], 0);
        for s in [-1.0, 1.0] {
            bx([s * 0.38, 1.36, 0.0], [0.14, 0.17, 0.14], paille, 0);
            bx([s * 0.38, 1.18, 0.0], [0.145, 0.03, 0.145], ombre, 0);
        }
    }
    if gear[1] == ap::IMPERMEABLE {
        // Le cire jaune des marins : long, ses boutons, son capuchon dans le dos.
        let (cire, pli, bouton) = ([238, 190, 52], [206, 154, 34], [84, 62, 36]);
        bx([0.0, 1.05, 0.0], [0.28, 0.45, 0.17], cire, 0);
        bx([0.0, 0.62, 0.0], [0.29, 0.03, 0.18], pli, 0);
        bx([0.0, 1.05, 0.172], [0.03, 0.44, 0.006], pli, 0);
        bx([0.0, 1.42, -0.2], [0.2, 0.1, 0.05], pli, 0);
        for y in [0.85, 1.07, 1.29] {
            bx([0.06, y, 0.176], [0.02, 0.02, 0.006], bouton, 0);
        }
        for s in [-1.0, 1.0] {
            bx([s * 0.38, 1.36, 0.0], [0.135, 0.17, 0.135], cire, 0);
            bx([s * 0.38, 1.18, 0.0], [0.14, 0.025, 0.14], pli, 0);
        }
    }
    if gear[2] == ap::SALOPETTE {
        // La toile bleue, la bavette et ses bretelles, les boutons de laiton, le bas roule.
        let (jean, couture, laiton) = ([62, 88, 138], [44, 64, 104], [226, 182, 76]);
        bx([0.0, 0.8, 0.0], [0.268, 0.07, 0.158], jean, 0);
        if gear[1] == 0 {
            bx([0.0, 1.06, 0.152], [0.17, 0.2, 0.012], jean, 0);
            bx([0.0, 1.06, 0.166], [0.08, 0.07, 0.004], couture, 0);
            for s in [-1.0, 1.0] {
                bx([s * 0.14, 1.32, 0.153], [0.03, 0.16, 0.01], jean, 0);
                bx([s * 0.14, 1.12, -0.153], [0.03, 0.36, 0.01], jean, 0);
                bx([s * 0.14, 1.24, 0.168], [0.022, 0.022, 0.006], laiton, 0);
            }
        }
        for (s, leg) in deux {
            bx([s * 0.12, 0.55, 0.0], [0.126, 0.18, 0.136], jean, leg);
            bx([s * 0.12, 0.25, 0.0], [0.126, 0.12, 0.136], jean, leg);
            bx([s * 0.12, 0.15, 0.0], [0.131, 0.025, 0.141], [128, 156, 196], leg);
        }
    }
    if gear[3] == ap::SANTIAGS {
        // La tige haute et sa couture claire, le talon, le bout pointu.
        let (cuir, couture, semelle) = ([128, 70, 38], [224, 180, 120], [66, 36, 22]);
        for (s, leg) in deux {
            bx([s * 0.12, 0.2, 0.0], [0.134, 0.15, 0.144], cuir, leg);
            bx([s * 0.12, 0.24, 0.146], [0.05, 0.08, 0.004], couture, leg);
            bx([s * 0.12, 0.06, 0.05], [0.12, 0.04, 0.2], cuir, leg);
            bx([s * 0.12, 0.05, 0.27], [0.06, 0.03, 0.03], cuir, leg);
            bx([s * 0.12, 0.015, 0.05], [0.125, 0.015, 0.2], semelle, leg);
            bx([s * 0.12, 0.02, -0.12], [0.1, 0.03, 0.05], semelle, leg);
        }
    }
}

/// Les vetements de Suisse (lot M12) et ce qu'on y chausse pour la neige (M9), portes.
fn habits_des_alpes(gear: [shared::items::Id; 4], bx: &mut dyn FnMut([f32; 3], [f32; 3], [u8; 3], i8)) {
    use shared::apport as ap;
    let deux = [(1.0f32, 1i8), (-1.0, -1)];
    if gear[0] == ap::BONNET_NEZ_NOIR {
        // La laine blanche du mouton, son revers sombre, un pompon noir.
        let (laine, creux, noir) = ([236, 230, 214], [204, 196, 178], [46, 40, 40]);
        bx([0.0, 2.05, 0.0], [0.275, 0.09, 0.275], laine, 0);
        bx([0.0, 2.17, 0.0], [0.2, 0.04, 0.2], creux, 0);
        bx([0.0, 1.95, 0.0], [0.29, 0.045, 0.29], noir, 0);
        bx([0.0, 2.27, 0.0], [0.075, 0.07, 0.075], noir, 0);
        for s in [-1.0, 1.0] {
            bx([s * 0.282, 1.8, 0.0], [0.018, 0.12, 0.1], laine, 0);
        }
    }
    if gear[1] == ap::PELERINE_LODEN {
        // Le loden vert, large du bas, ouvert devant, son capuchon dans le dos et sa boucle de laiton.
        let (loden, pli, laiton) = ([82, 122, 90], [52, 86, 62], [214, 174, 92]);
        for (y, w) in [(1.38, 0.3), (1.2, 0.37), (1.02, 0.41), (0.84, 0.44)] {
            bx([0.0, y, 0.0], [w, 0.095, 0.17 + (w - 0.3) * 0.5], loden, 0);
        }
        bx([0.0, 0.75, 0.0], [0.45, 0.018, 0.25], pli, 0);
        for s in [-1.0, 1.0] {
            bx([s * 0.38, 1.3, 0.0], [0.15, 0.22, 0.16], loden, 0);
            bx([s * 0.38, 1.08, 0.0], [0.155, 0.018, 0.165], pli, 0);
        }
        bx([0.0, 1.1, 0.215], [0.014, 0.35, 0.03], pli, 0);
        bx([0.0, 1.48, 0.0], [0.2, 0.035, 0.19], pli, 0);
        bx([0.0, 1.36, -0.21], [0.17, 0.13, 0.05], pli, 0);
        bx([0.0, 1.4, 0.18], [0.035, 0.03, 0.012], laiton, 0);
    }
    if gear[1] == ap::BREDZON {
        // La veste courte du vacher : bleue, bordee de rouge, les manches bouffantes.
        let (bleu, bord, edelweiss) = ([74, 104, 160], [196, 48, 44], [244, 240, 216]);
        for s in [-1.0, 1.0] {
            bx([s * 0.17, 1.15, 0.0], [0.115, 0.34, 0.168], bleu, 0);
            bx([s * 0.05, 1.15, 0.162], [0.012, 0.34, 0.012], bord, 0);
            bx([s * 0.17, 1.33, 0.172], [0.035, 0.035, 0.006], edelweiss, 0);
            bx([s * 0.38, 1.37, 0.0], [0.155, 0.14, 0.155], bleu, 0);
            bx([s * 0.38, 1.22, 0.0], [0.145, 0.02, 0.145], bord, 0);
        }
        bx([0.0, 1.15, -0.08], [0.1, 0.34, 0.092], bleu, 0);
        bx([0.0, 0.8, -0.005], [0.288, 0.02, 0.174], bord, 0);
    }
    for (s, leg) in deux {
        let x = s * 0.12;
        if gear[3] == ap::SOULIERS_CLOUTES {
            // Le cuir gras, la languette, les clous qui depassent de la semelle.
            let (cuir, lacet, fer) = ([92, 58, 36], [206, 180, 132], [168, 172, 178]);
            bx([x, 0.13, 0.0], [0.134, 0.1, 0.144], cuir, leg);
            bx([x, 0.07, 0.06], [0.13, 0.05, 0.19], cuir, leg);
            for y in [0.12, 0.18] {
                bx([x, y, 0.147], [0.07, 0.012, 0.005], lacet, leg);
            }
            bx([x, 0.015, 0.06], [0.136, 0.015, 0.2], [48, 34, 26], leg);
            for z in [-0.08, 0.06, 0.2] {
                bx([x + s * 0.13, 0.02, z], [0.016, 0.02, 0.018], fer, leg);
            }
        }
        if matches!(gear[3], ap::SKIS | ap::SKIS_LAQUES) {
            // Une longue planche de frene, la spatule relevee, la laniere au milieu. Elle reste a plat : si elle suivait
            // la jambe (dernier argument), sa pointe passerait sous la neige.
            let (frene, bout, cuir) = if gear[3] == ap::SKIS { ([204, 168, 112], [168, 130, 80], [92, 58, 36]) } else { ([168, 32, 36], [224, 178, 84], [40, 30, 34]) };
            bx([x, 0.03, 0.1], [0.075, 0.016, 0.8], frene, 0);
            bx([x, 0.055, 0.95], [0.07, 0.016, 0.07], bout, 0);
            bx([x, 0.1, 1.02], [0.06, 0.04, 0.016], bout, 0);
            bx([x, 0.08, 0.04], [0.136, 0.05, 0.05], cuir, leg);
        }
        if gear[3] == ap::RAQUETTES {
            // Le cadre de bois, le treillis de ficelle.
            let (bois, ficelle) = ([150, 106, 62], [222, 204, 164]);
            for c in [-1.0, 1.0] {
                bx([x + c * 0.115, 0.02, 0.0], [0.014, 0.018, 0.32], bois, leg);
                bx([x, 0.02, c * 0.32], [0.115, 0.018, 0.016], bois, leg);
            }
            for z in [-0.2, -0.07, 0.07, 0.2] {
                bx([x, 0.02, z], [0.1, 0.007, 0.012], ficelle, leg);
            }
            bx([x, 0.02, 0.0], [0.012, 0.007, 0.3], ficelle, leg);
            bx([x, 0.07, 0.04], [0.136, 0.04, 0.04], [92, 58, 36], leg);
        }
    }
}

/// Secondes laissees au monde pour se charger avant de mesurer.
const BENCH_WARMUP: f32 = 14.0;

/// Aretes d'un cube : contour du bloc vise.
/// Le contour du bloc vise : un fil d'encre fin, ou (contraste eleve) un trait epais, noir cerne de blanc.
fn push_outline(out: &mut Vec<Vtx>, p: IVec3, strong: bool) {
    let c = p.as_vec3() + Vec3::splat(0.5);
    if strong {
        push_edges(out, c, 0.504, 0.016, [245, 245, 245, 255]);
    }
    push_edges(out, c, 0.502, if strong { 0.01 } else { 0.006 }, [12, 12, 12, 255]);
}

/// G16 : les douze aretes d'une boite de demi-tailles `half`, d'epaisseur `th` (F3 + B).
fn push_frame(out: &mut Vec<Vtx>, c: Vec3, half: Vec3, th: f32, col: [u8; 4]) {
    for axis in 0..3 {
        for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let mut off = [0.0f32; 3];
            let mut hs = [th; 3];
            hs[axis] = half[axis].max(th);
            off[(axis + 1) % 3] = a * half[(axis + 1) % 3];
            off[(axis + 2) % 3] = b * half[(axis + 2) % 3];
            push_box(out, c, yaw_basis(0.0), Vec3::from(off), Vec3::from(hs), col, Tex::Flat, [0, 0, 255, 0]);
        }
    }
}

fn push_edges(out: &mut Vec<Vtx>, c: Vec3, h: f32, th: f32, col: [u8; 4]) {
    for axis in 0..3 {
        for (a, b) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
            let mut off = [0.0f32; 3];
            let mut half = [th; 3];
            half[axis] = h;
            off[(axis + 1) % 3] = a * h;
            off[(axis + 2) % 3] = b * h;
            push_box(out, c, yaw_basis(0.0), Vec3::from(off), Vec3::from(half), col, Tex::Flat, [0, 0, 255, 0]);
        }
    }
}

/// Carre face a la camera dans le ciel (soleil, lune, etoile), sans eclairage ni brouillard.
fn push_sky_quad(out: &mut Vec<Vtx>, cam: Vec3, dir: Vec3, dist: f32, size: f32, color: [u8; 4], tile: shared::items::Id) {
    let r = dir.cross(Vec3::Z).normalize_or_zero() * size;
    let up = r.cross(dir).normalize_or_zero() * size;
    let c = cam + dir * dist;
    let (u, v) = atlas::tile_uv(tile);
    let e = 1.0 / 32.0;
    let (uvs, p) = if tile == t::WHITE {
        ([[u + e / 2.0, v + e / 2.0]; 4], [c - r - up, c + r - up, c + r + up, c - r + up])
    } else {
        let m = 0.6 / atlas::AT as f32;
        ([[u + m, v + e - m], [u + e - m, v + e - m], [u + e - m, v + m], [u + m, v + m]], [c - r - up, c + r - up, c + r + up, c - r + up])
    };
    for k in [0, 1, 2, 0, 2, 3] {
        out.push(Vtx { pos: p[k].to_array(), uv: uvs[k], color, light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT });
    }
}

/// Un astre brillant dans le ciel : un point rond, et son eclat qui s'efface tout autour.
fn push_eclat(out: &mut Vec<Vtx>, dir: Vec3, dist: f32, size: f32, [r, g, b, a]: [u8; 4]) {
    const PARTS: usize = 12;
    let droite = dir.cross(Vec3::Z).normalize_or_zero() * size;
    let haut = droite.cross(dir).normalize_or_zero() * size;
    let (u, v) = atlas::tile_uv(t::WHITE);
    let rond = |k: usize, rayon: f32| {
        let (s, c) = (k as f32 * std::f32::consts::TAU / PARTS as f32).sin_cos();
        dir * dist + (droite * c + haut * s) * rayon
    };
    for k in 0..PARTS {
        let (p, q, loin, apres) = (rond(k, 0.55), rond(k + 1, 0.55), rond(k, 1.5), rond(k + 1, 1.5));
        for (p, a) in [(dir * dist, a), (p, a), (q, a), (p, a), (loin, 0), (apres, 0), (p, a), (apres, 0), (q, a)] {
            out.push(Vtx { pos: p.to_array(), uv: [u + 1.0 / 64.0, v + 1.0 / 64.0], color: [r, g, b, a], light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT });
        }
    }
}

/// Les huit phases de la lune, de la pleine a la nouvelle puis a rebours : leurs tuiles, eclairees a droite.
const PHASES: [shared::blocks::Tile; 8] = [t::MOON, t::MOON_GIBBOUS, t::MOON_QUARTER, t::MOON_CRESCENT, t::MOON_CRESCENT, t::MOON_CRESCENT, t::MOON_QUARTER, t::MOON_GIBBOUS];

/// Comme `push_sky_quad`, l'image retournee de gauche a droite si `mirror`.
fn push_sky_quad_m(out: &mut Vec<Vtx>, cam: Vec3, dir: Vec3, dist: f32, size: f32, color: [u8; 4], tile: shared::items::Id, mirror: bool) {
    let start = out.len();
    push_sky_quad(out, cam, dir, dist, size, color, tile);
    if mirror {
        let (u, _) = atlas::tile_uv(tile);
        let e = 1.0 / 32.0;
        for v in &mut out[start..] {
            v.uv[0] = u + e - (v.uv[0] - u);
        }
    }
}

/// Une empreinte de ce dont depend une geometrie gardee.
fn key_of<T: std::hash::Hash>(v: &T) -> u64 {
    use std::hash::Hasher;
    let mut h = std::collections::hash_map::DefaultHasher::new();
    v.hash(&mut h);
    h.finish()
}

/// Les sommets d'une entite de bloc immobile en `p` : ceux de la derniere fois si `key` n'a pas change, sinon
/// refaits par `build` (n° 60 et 61 de l'audit).
fn cached(cache: &mut HashMap<[i32; 3], (u64, u32, Vec<Vtx>)>, frame: u32, p: [i32; 3], key: u64, out: &mut Vec<Vtx>, build: impl FnOnce(&mut Vec<Vtx>)) {
    let e = cache.entry(p).or_insert_with(|| (key.wrapping_add(1), frame, Vec::new()));
    if e.0 != key {
        e.0 = key;
        e.2.clear();
        build(&mut e.2);
    }
    e.1 = frame;
    out.extend_from_slice(&e.2);
}

/// Voute du ciel : horizon clair, zenith plus fonce.
fn push_sky_dome(out: &mut Vec<Vtx>, cam: Vec3, zenith: [f32; 3], horizon: [f32; 3]) {
    let (u, v) = atlas::tile_uv(t::WHITE);
    let uv = [u + 0.5 / 32.0, v + 0.5 / 32.0];
    let (zc, hc) = (rgb8(zenith, 255), rgb8(horizon, 255));
    let r = 100.0;
    let top = r * 0.55;
    let mut quad = |p: [Vec3; 4], c: [[u8; 4]; 4]| {
        for k in [0, 1, 2, 0, 2, 3] {
            out.push(Vtx { pos: (cam + p[k]).to_array(), uv, color: c[k], light: [0, 0, 255, 0], tint: crate::gfx::NO_TINT });
        }
    };
    for (a, b) in [((1.0, 1.0), (1.0, -1.0)), ((1.0, -1.0), (-1.0, -1.0)), ((-1.0, -1.0), (-1.0, 1.0)), ((-1.0, 1.0), (1.0, 1.0))] {
        let (p0, p1) = (Vec3::new(a.0 * r, 0.0, a.1 * r), Vec3::new(b.0 * r, 0.0, b.1 * r));
        // Sous l'horizon : couleur unie ; au-dessus : degrade jusqu'au zenith.
        quad([p0 - Vec3::Y * r, p1 - Vec3::Y * r, p1, p0], [hc; 4]);
        quad([p0, p1, p1 + Vec3::Y * top, p0 + Vec3::Y * top], [hc, hc, zc, zc]);
    }
    let y = Vec3::Y * top;
    quad([Vec3::new(-r, 0.0, -r) + y, Vec3::new(r, 0.0, -r) + y, Vec3::new(r, 0.0, r) + y, Vec3::new(-r, 0.0, r) + y], [zc; 4]);
}

/// Ce qu'une image de jeu demande au moteur de rendu.
pub struct FrameOut {
    u: Uniforms,
    /// Les effets de la passe finale.
    fx: gfx::PostFx,
    clear: [f32; 3],
    eye: Vec3,
    dir: Vec3,
    ents: Ents,
    overlay: Vec<Vtx>,
    /// Combien des derniers sommets d'`overlay` sont des bouffees de fumee : elles passent apres l'eau et les vitres.
    fumees: u32,
    /// Ce qui cache l'eau dans les coques.
    masques: Vec<Vtx>,
    /// Silhouettes lumineuses (effet de lueur), vues a travers les murs.
    glow: Vec<Vtx>,
    /// G23 : ce qui se voit a travers les murs, en couleurs.
    through: Vec<Vtx>,
    ui: Ui,
    /// Tangente du demi-champ de vision, pour la passe de contours.
    tan_half: f32,
    /// Le joueur a appuye sur Echap : ouvrir le menu de pause.
    pause: bool,
}

/// Une partie en cours : l'etat recu du serveur et le joueur local.
pub struct App {
    net: Net,
    /// Vague 6 : l'enregistrement de cette partie (la relecture), s'il est en cours.
    rec: Option<relecture::Enregistrement>,
    /// Vague 6 : cette partie est une relecture : ce qui arrive vient d'un fichier, on regarde d'une camera libre.
    relecture: Option<relecture::Vue>,
    /// Compte du joueur : la cle de session, et l'adresse composee, que l'on signe au defi du serveur.
    session: Option<[u8; 32]>,
    address: String,
    /// Le monde ou l'on joue, pour la memoire des extensions : « solo-<monde> » ou « serveur-<adresse> ».
    pub(crate) place: String,
    world: World,
    dirty: HashSet<(i32, i32)>,
    /// Sur la planete, les chunks de la bande d'air au bord des faces a remplir de nouveau du reflet de la face voisine
    /// (`shared::planete::mini::reflet`) : le bord d'une face se dessine et s'eclaire alors sans couture.
    miroirs: HashSet<(i32, i32)>,
    /// Chunks a reconstruire tout de suite (un bloc y a change).
    urgent: HashSet<(i32, i32)>,
    /// Fils de travail du maillage, et numero du monde en cours (les resultats d'un autre monde sont ignores).
    mesher: mesher::Mesher,
    /// Le chat : lignes recues et saisie en cours.
    chat: chatbox::Chat,
    /// Notre micro transmet en ce moment (pour l'indicateur a l'ecran).
    pub mic_live: bool,
    /// Mode de jeu du joueur et regles du monde, annonces par le serveur.
    pub mode: u8,
    /// Le carnet du pelerin, tel que le serveur l'a envoye a la derniere ouverture de l'ecran (voir `kiroku`).
    pub kiroku: Option<shared::kiroku::Stats>,
    /// L'emaki des exploits, tel que le serveur l'a envoye (voir `shared::emaki`).
    pub emaki: Option<shared::emaki::Progress>,
    /// Les exploits tombes qui glissent a l'ecran, et depuis quand (en secondes de partie).
    pub exploit_toasts: Vec<(&'static shared::emaki::Exploit, f32)>,
    pub rules: shared::rules::Rules,
    /// Secondes depuis le dernier appui sur Espace (deux appuis rapproches : on s'envole, en creatif).
    space_t: f32,
    /// Temps depuis le dernier appui sur « avancer », course lancee par deux appuis, delai avant de ressauter.
    tap_t: f32,
    sprint_latch: bool,
    /// L'accroupi et la course enclenches d'un appui (reglages a bascule).
    sneak_on: bool,
    sprint_on: bool,
    /// Les particules deja eclaircies (reglage des particules).
    part_mark: usize,
    /// Reglages qu'on lit en dessinant l'interface : l'indicateur d'attaque, l'opacite du fond des textes.
    pub attack_indicator: u8,
    pub text_bg: f32,
    /// G21 : les reglages du joueur au dernier tour (options du chat, narrateur, rendu) ; les joueurs masques
    /// (interactions sociales) ; les lignes du chat retenues par son delai, et l'heure de la derniere sortie ; les
    /// liens du chat ouvert (rectangle, adresse) ; la boite locale ouverte.
    pub opts: Settings,
    hidden: HashSet<String>,
    /// G21 : la distance de simulation annoncee au serveur.
    sim: i32,
    held: std::collections::VecDeque<(String, u8, u8)>,
    /// G111 : le chat signe : de quoi signer (cle privee de session, compte), le rang du prochain message, et les
    /// sessions des autres joueurs (cle publique, compte), lues dans leurs jetons verifies.
    signer: Option<([u8; 32], shared::account::Id)>,
    chat_index: u32,
    chat_keys: HashMap<String, ([u8; 32], shared::account::Id)>,
    held_t: f32,
    links: std::cell::RefCell<Vec<([f32; 4], String)>>,
    boite: Option<chatbox::Boite>,
    /// L'annonce du morceau (0 jamais, 1 au menu de pause, 2 aussi en jeu).
    pub music_toast: u8,
    /// L'humeur des grottes (de 0 a 1) : pleine, un bruit inquietant sonne ; et le pas de son tick (1/20 s).
    cave_mood: f32,
    cave_tick: f32,
    /// Le pas des tsubu des blocs (1/20 s).
    anim_t: f32,
    /// Dans une mer ou une riviere (pour la musique sous l'eau).
    sea: bool,
    jump_cd: f32,
    /// Vitesse qu'aura le corps a la fin de l'image en cours (il se deplace a sa vitesse moyenne).
    vel_end: Vec3,
    leap: Option<Vec3>,
    pace: Vec<f32>,
    leap_top: f32,
    /// Vue : 0 a la premiere personne, 1 de dos, 2 de face.
    cam: u8,
    /// Orientation du buste, qui suit le regard avec un temps de retard, et pas de marche, pour se voir soi-meme.
    body_yaw: f32,
    walk: f32,
    /// G13 : l'onglet du creatif, la recherche, et la liste qu'ils donnent (gardee d'une image a l'autre).
    pub creative_tab: u8,
    pub creative_search: String,
    pub(crate) creative_cache: hud::CreativeCache,
    /// Ce que l'on peut faire de son sac, garde tant qu'il ne change pas.
    pub(crate) fabrique_cache: hud::FabriqueCache,
    /// Messages du serveur recus mais pas encore traites.
    inbox: std::collections::VecDeque<ServerMsg>,
    /// n° 109 : la memoire du terrain et du terrain lointain dans la carte graphique (pour F3).
    pub gpu_mem: [u64; 2],
    epoch: u32,
    joined: bool,
    /// Mods de la partie : annonces par le serveur, telecharges au besoin, puis charges.
    pub mods: Option<mods::Mods>,
    /// Les modeles des creatures de pays que l'on a vues.
    betes: betes_pays::Betes,
    /// Les scripts des extensions installees (voir `extensions`) ; la vision nocturne eteinte par sa touche.
    pub(crate) ext: std::cell::RefCell<extensions::Runtime>,
    /// La case sous la souris dans l'ecran du jeu ouvert, a la derniere image : la case, sa position et sa taille
    /// en pixels (pour les extensions).
    pub(crate) ext_hover: std::cell::Cell<Option<(shared::proto::SlotRef, f32, f32, f32)>>,
    /// Toutes les cases de l'ecran du jeu ouvert, a la derniere image (vide : aucun ecran).
    pub(crate) ext_slots: std::cell::RefCell<Vec<(shared::proto::SlotRef, f32, f32, f32)>>,
    pub(crate) night_off: bool,
    /// Touches du joueur, recopiees des parametres a chaque image.
    keys: controls::Controls,
    lost: Option<String>,
    pos: Vec3,
    vel: Vec3,
    yaw: f32,
    pitch: f32,
    on_ground: bool,
    /// Le joueur a bute contre un bloc a la derniere image.
    hit_wall: bool,
    fly: bool,
    time: f32,
    others: HashMap<u32, Remote>,
    /// G49 : notre nom, pour reconnaitre notre peau sur une tete de joueur.
    my_name: String,
    drops: HashMap<u32, DropView>,
    orbs: HashMap<u32, OrbView>,
    /// Blocs en chute libre : position, vitesse, bloc et metadonnee.
    falling: HashMap<u32, (Vec3, Vec3, B, u8)>,
    /// Les blocs qu'un poussoir deplace : leur case d'arrivee, cachee le temps qu'ils y glissent (sens, bloc, meta,
    /// debut).
    slides: HashMap<[i32; 3], (Vec3, B, u8, f32)>,
    /// n° 93 de l'audit Horizon : les blocs qu'on vient de casser, et les cubes simples qu'on vient de poser, montres
    /// sans attendre le serveur : ce que la case etait, ce qu'on y a mis, et jusqu'a quand on attend sa reponse (il
    /// renvoie toujours l'etat de la case, voir `Server::on_msg`).
    predicted: HashMap<[i32; 3], (B, u8, B, u8, f32)>,
    predict_now: Option<([i32; 3], B, u8)>,
    /// Les cases dont le serveur va renvoyer l'etat (casse, clic droit), et jusqu'a quand : un etat deja montre n'y
    /// est pas remaille (le renvoi, puis le changement annonce a tous, arrivent l'un apres l'autre).
    echoes: HashMap<[i32; 3], f32>,
    mobs: HashMap<u32, MobView>,
    /// Vehicule (chariot, barque) dans lequel on est assis, notre place et le nombre de passagers.
    riding: Option<u32>,
    seat: (u8, u8),
    /// Cap de la barque a l'image precedente : on tourne avec elle.
    ride_yaw: Option<f32>,
    /// Le temps (en secondes) laisse au vehicule pour revenir du serveur, quand il passe d'une face de la Terre a l'autre.
    ride_passe: f32,
    /// Le serveur ouvre la carte du monde, ici : l'ecran `Screen::Carte` la prend (lot J4).
    carte_du_monde: Option<[f64; 2]>,
    /// La mini-carte et la carte, et la place que prend la premiere (largeur, bas).
    pub(crate) carto: std::cell::RefCell<minimap::Carto>,
    pub(crate) mini_place: std::cell::Cell<(f32, f32)>,
    /// Le globe de cette carte : la camera qui tourne autour de la Terre prend la place de l'oeil du joueur.
    globe: Option<vue_globe::Camera>,
    /// On vient d'arriver quelque part : la carte du monde, qui l'attendait, se ferme.
    arrive: bool,
    /// Ou prendre l'horizon sans passer par le serveur, s'il l'a dit.
    horizon_http: Option<horizon_http::Adresse>,
    /// Touches de conduite deja envoyees.
    steer_sent: u8,
    /// Monture qui saute (equide apprivoise et selle) : la barre de saut remplace l'experience ; le saut se prepare
    /// tant que la touche est tenue (secondes).
    pub(crate) steed_jumper: bool,
    /// G11 : la creature dans laquelle le spectateur est entre (il voit par ses yeux ; Maj pour en sortir).
    possess: Option<u32>,
    /// G12 : `/posseder` sur un joueur : on voit par ses yeux.
    possess_player: Option<u32>,
    /// G12 : la boite de `/dialogue` ouverte (titre, lignes, boutons) et l'effet d'ecran de `/filtre`.
    dialog: Option<(String, Vec<String>, Vec<String>)>,
    pub filter: u8,
    /// G10 : l'ittan-momen adulte sur lequel on se tient, et ou il etait : on se deplace avec lui.
    deck: Option<(u32, Vec3)>,
    pub(crate) ride_charge: Option<f32>,
    /// La vie de la monture vivante que l'on mene (vie, maximum) : ses coeurs remplacent la faim.
    pub(crate) steed_hp: Option<[f32; 2]>,
    /// Graine du monde, telle qu'elle a ete choisie (partie solo) ou recue du serveur.
    pub seed_label: Option<String>,
    /// G11 : la regle `informations_reduites` : l'ecran F3 cache le lieu, la graine et ce que l'on vise.
    pub(crate) reduced_debug: bool,
    /// Origine d'affichage, en blocs (X, Z), multiple de 1024. Le monde fait 60 millions de blocs de large,
    /// bien plus que ce qu'un flottant simple sait placer au bloc pres : le client travaille donc en
    /// coordonnees locales, proches de zero, et ne convertit qu'en parlant au serveur.
    pub origin: [i32; 2],
    /// Lot C5 : l'origine en hauteur, le bas de la fenetre de 384 blocs ou se range un monde sans bornes
    /// (`shared::cube::fenetre`) ; 0 dans les pays et sur la mini-planete.
    pub fenetre: i32,
    /// Le pas de l'annee que montrent ses arbres (voir `saison`).
    saison_vue: Option<usize>,
    /// Les toits des colonnes d'un monde cubique (voir `shared::cube`), en coordonnees locales, recus avant leurs cubes.
    toits: HashMap<(i32, i32), Arc<[i32; 256]>>,
    /// L'horizon de la Terre : tuiles gardees, dessinees, attendues (l'ecran de mise au point).
    compte_horizon: (usize, usize, usize),
    /// (l'heure, les octets recus) des dernieres dix secondes, un point par seconde.
    recus: std::collections::VecDeque<(f32, u64)>,
    /// Lot C5 : l'heure (`clock`) du dernier cube arrive dans chaque colonne. Ses 24 cubes arrivent l'un apres l'autre :
    /// elle n'est maillee qu'une fois le calme revenu, pas a chaque cube.
    calme: HashMap<(i32, i32), f32>,
    /// Une nouvelle origine a ete demandee au serveur ; on attend qu'il renvoie tout.
    rebasing: bool,
    /// Son : dernier pas compte, etat dans l'eau, cadences des coups de pioche et de l'ecoute des alentours.
    step_n: i32,
    wet: bool,
    dig_snd: f32,
    scan_t: f32,
    near: [f32; 3],
    /// Ce qu'il tombe d'eau a portee d'oreille : une vraie chute s'entend de loin.
    gronde: f32,
    /// Ou s'abattent les grandes chutes, chunk par chunk.
    pieds: HashMap<(i32, i32), Vec<gfx::Pied>>,
    projs: HashMap<u32, ProjView>,
    /// Les eclats des hanabi ; les robes poussees par une fusee (secondes restantes) ; le tirage des eclats.
    sparks: Vec<Spark>,
    /// G23 : les objets des dōjō maudits qui attendent de tomber : ou, quoi, secondes restantes.
    omens: Vec<(Vec3, shared::items::Id, f32)>,
    /// Le point d'apparition du monde et le lieu de la derniere mort, pour les aiguilles (`ServerMsg::Bearings`).
    bearings: (([i32; 3], shared::terre::Terre), Option<[i32; 4]>),
    /// Le portail entre pays le plus proche (boussole des deux rives), la page ou s'ouvre l'atlas tenu, et les cordes
    /// des harpons en vol : le projectile, qui le tient.
    rive: Option<[i32; 3]>,
    page_atlas: Option<u32>,
    cordes: HashMap<u32, u32>,
    /// Les cables tendus d'un pylone a l'autre (voir `shared::cables`).
    cables: Vec<shared::cables::Portee>,
    /// Le regard dans la tōmegane : de 0 (a l'oeil nu) a 1 (grossi dix fois).
    scope: f32,
    boosts: HashMap<u32, f32>,
    spark_seed: u32,
    clouds: HashMap<u32, CloudView>,
    /// Les flotteurs des pecheurs : (position, touche), par joueur ; et notre propre numero.
    hooks: HashMap<u32, (Vec3, bool)>,
    /// Les laisses : qui tient chaque creature ou barque en laisse.
    leashes: HashMap<u32, shared::proto::Tether>,
    /// Les rayons des shachihoko : sur qui, et depuis combien de secondes il se charge.
    beams: HashMap<u32, (shared::proto::Tether, f32)>,
    /// G23 : le cristal reiseki qui soigne chaque Ryujin (le plus proche a 32 blocs, garde tant qu'il est la).
    ryu_links: HashMap<u32, u32>,
    me: u32,
    particles: Vec<Particle>,
    /// Les listes de sommets de la derniere image (ciel, entites, lueurs, a travers, premier plan), rendues par
    /// `recycle` apres le dessin pour resservir.
    spare: [Vec<Vtx>; 4],
    spare_boxes: Vec<gfx::BoxInst>,
    spare_quads: Vec<gfx::QuadInst>,
    /// n° 140 : le nombre de chunks dans la carte deja note (mesure du demarrage).
    noted: usize,
    /// Le ciel, les nuages et la pluie gardes sur la carte (voir `gfx::Kept`) : ce dont ils dependent, la derniere
    /// fois qu'ils ont ete faits.
    kept_sky: u64,
    /// Les nuages de la Terre, et la part du soleil qui passe entre eux.
    nuages: nuages::Nuages,
    clairiere: f32,
    /// Et de ses seuls rayons droits.
    rayons: f32,
    kept_clouds: Option<(i32, i32, u32, bool)>,
    kept_clouds_ver: u64,
    kept_weather: Option<(i32, i32, i32, u64)>,
    kept_weather_ver: u64,
    /// Augmente chaque fois que la memoire des colonnes a ciel ouvert est videe : la pluie est alors refaite.
    sky_cols_gen: u64,
    /// Les entites de bloc immobiles deja construites (panneaux et leur texte, objets des etageres), par case :
    /// (ce dont elles dependent, l'image ou elles ont servi, leurs sommets). Refaites seulement quand cela change
    /// (n° 60 et 61 de l'audit).
    ent_cache: HashMap<[i32; 3], (u64, u32, Vec<Vtx>)>,
    /// La meme chose pour l'eau que tiennent les pieces.
    eau_cache: HashMap<[i32; 3], (u64, u32, Vec<Vtx>)>,
    ent_frame: u32,
    /// L'ambiance de la contree ou l'on est (teinte, saturation, contraste), qui glisse vers celle de la suivante.
    grade: [f32; 5],
    /// G26 : les autres savent que l'on mange.
    eat_sent: bool,
    /// G26 : les couleurs des effets des autres joueurs et des creatures (voir `ServerMsg::Swirls`).
    swirls: HashMap<(bool, u32), Vec<u32>>,
    /// Les reperes des kekkai et des akari vus en en tenant un : la case, son bloc et sa meta, les secondes qui
    /// restent ; le tirage des cases et le temps a rattraper.
    markers: HashMap<IVec3, (B, u8, f32)>,
    marker_rng: u64,
    marker_due: f32,
    /// La lumiere de chaque chunk, calculee une fois par le fil de maillage puis tenue a jour bloc par bloc
    /// (`relight`) : elle eclaire les entites et sert aux maillages suivants, qui ne la recalculent plus (n° 82, 85).
    /// n° 82 : la lumiere gardee de chaque chunk, par tranche dans la forme la plus petite.
    light: HashMap<(i32, i32), Arc<lumiere::Light>>,
    /// Les tranches a remailler ici, dans la meme image, apres un bloc change (n° 93, 94), par chunk.
    sections: HashMap<(i32, i32), u32>,
    /// Les tranches remaillees ici pendant qu'un fil maillait le chunk entier : a refaire quand son resultat arrive.
    since: HashMap<(i32, i32), u32>,
    air: f32,
    hit_cd: f32,
    /// Secondes ecoulees depuis le dernier coup : l'arme revient en garde.
    since_hit: f32,
    /// On courait a la derniere image : un coup porte en courant repousse plus loin.
    sprinting: bool,
    /// Accroupi, et la posture lissee (0 a 1) qui abaisse l'oeil.
    sneaking: bool,
    sneak_k: f32,
    /// L'objet montre en main et sa hauteur (0 : range, 1 : en main) : il s'abaisse quand on en change
    /// et pendant que l'arme revient en garde.
    shown_held: Option<shared::items::Id>,
    equip: f32,
    /// Le regard, avec un temps de retard : la main suit la tete en trainant un peu.
    lag_yaw: f32,
    lag_pitch: f32,
    /// Bouclier leve, lisse (0 a 1).
    guard_k: f32,
    /// Un geste a deja ete annonce au serveur pendant cette image.
    swing_told: bool,
    /// On tend l'arc : annonce aux autres joueurs.
    aiming: bool,
    /// Les modeles des joueurs, un par case de skin, et les skins a ecrire dans l'atlas : (case, pixels).
    skin_models: Vec<Model>,
    skin_out: Vec<(usize, Vec<u8>)>,
    /// Secondes pendant lesquelles le bouclier, abattu par une hache, ne se leve plus.
    shield_off: f32,
    /// Secondes de tension de l'arc.
    draw_t: f32,
    blocking: bool,
    /// Le hoko tenu charge (clic droit maintenu).
    charging: bool,
    /// Le geste du clic droit vient de la main gauche (bouclier leve a gauche, arc tenu a gauche...).
    use_off: bool,
    /// Robe de plumes deployee : on plane.
    gliding: bool,
    jump_prev: bool,
    /// 0 surface, 1 Abime, 2 Zenith.
    dim: shared::terre::Terre,
    /// Vie du boss (0 a 1) quand il y en a un.
    boss: Option<(f32, shared::mobs::Espece)>,
    /// La barre du raid ou l'on se tient : avancement (0 a 1), titre.
    raid: Option<(f32, String)>,
    /// G12 : le nom montre et la ligne sous le nom de chaque joueur (`ServerMsg::Decor`), et les barres de `/barre`.
    decor: std::collections::HashMap<String, (String, String, String)>,
    bars: Vec<(String, f32, u8, u8)>,
    /// Pseudos a afficher : (x, y a l'ecran, texte).
    labels: Vec<(f32, f32, String, u8)>,
    debug: bool,
    /// F1 : l'interface et la main sont masquees.
    hide_hud: bool,
    fps: f32,
    /// Durees des dernieres images, en millisecondes (les plus recentes a la fin).
    pub frames: Vec<f32>,
    /// G31 : les graphiques de F3 (F3 + 1 profil, F3 + 2 images et ticks, F3 + 3 reseau), caches par defaut ; les
    /// dernieres durees de tick du serveur et les derniers pings ; le dernier releve du profil (etape, part).
    graphs: [bool; 3],
    tick_hist: Vec<f32>,
    ping_hist: Vec<f32>,
    prof_shares: Vec<(&'static str, f32)>,
    prof_t: f32,
    /// Delai aller-retour avec le serveur, en millisecondes, et cadence qu'il annonce.
    pub ping_ms: f32,
    ping_acc: f32,
    pub server_tps: f32,
    pub server_mspt: f32,
    born: Instant,
    /// Graine reduite a 32 bits : elle permet de retrouver le biome et la structure du lieu.
    pub world_seed: shared::gen::Seed,
    /// Lignes des frontieres de chunks (F6).
    chunk_borders: bool,
    /// G16 : F3 tenue (Some), et si une combinaison a servi pendant qu'on la tenait (alors F3 n'ouvre pas l'ecran).
    f3: Option<bool>,
    /// G16 : les boites de collision (F3 + B), les infobulles avancees (F3 + H), la pause a la perte du focus (F3 + P),
    /// reprises des reglages au debut de la partie ; les infos reduites choisies dans les reglages.
    hitboxes: bool,
    pub(crate) adv_tips: bool,
    pause_focus: bool,
    opts_loaded: bool,
    /// G32 : l'etape du tutoriel (voir `Settings::tutorial`), et le temps passe a marcher et a regarder autour.
    pub tutorial: u8,
    tut_move: f32,
    tut_look: f32,
    pub(crate) reduced_local: bool,
    /// G16 : facteur de duree des notifications (et du nom de l'objet choisi).
    pub(crate) toast_time: f32,
    /// G16 : F3 + T demande de recharger les ressources (c'est la coquille qui les tient).
    reload_asked: bool,
    /// G21 : la touche des contours tenue (spectateur : les joueurs luisent) ; la barre du spectateur (0 : son
    /// menu, 1 : les joueurs) ; le voile du torii (portalEffectIntensity) ; le generique de fin (secondes) ; la
    /// capture panoramique (vue, dossier, interface masquee avant) et l'image a prendre ; le profilage de F3 + L ;
    /// ce que montre chaque ligne de F3 (F3 + F6).
    outlines: bool,
    /// G34 : pages 2 (les equipes) et 3 + k (les membres de la k-ieme) ; la case choisie a la molette ; les equipes
    /// en ligne (voir `ServerMsg::Teams`) ; la vitesse de vol du spectateur (flyingSpeed, 0,05 sans ecart).
    spec_menu: Option<u8>,
    spec_sel: usize,
    teams: Vec<(String, String, Vec<String>, u8)>,
    spec_speed: f32,
    portal_k: f32,
    /// La texture du dernier voile traverse.
    portal_tile: shared::blocks::Tile,
    credits: Option<f32>,
    panorama: Option<(usize, String, bool)>,
    pano_shot: Option<std::path::PathBuf>,
    /// G21, G108 : F3 + L : (secondes, chaque image, chaque releve du serveur : ticks par seconde, ms par tick).
    profiling: Option<(f32, Vec<f32>, Vec<(f32, f32)>)>,
    debug_rules: Vec<u8>,
    /// G16 : le mode d'avant le spectateur (F3 + N y revient).
    prev_mode: u8,
    /// G30 : le selecteur de mode ouvert par F3 + F4 (GameModeSwitcherScreen) : le mode choisi, pris en lachant F3 ;
    /// et les effets de spectateur (vue d'une creature), qu'une touche coupe.
    mode_pick: Option<u8>,
    spec_fx: bool,
    /// G16 : la camera cinematique (le regard glisse) et le mouvement de souris qu'il lui reste a faire.
    cinematic: bool,
    cine: (f32, f32),
    /// G16 : attaquer et utiliser a bascule : enclenches d'un clic, defaits du suivant.
    attack_on: bool,
    use_on: bool,
    /// G16 : les neuf barres sauvegardees du creatif (C + chiffre), lues au premier usage.
    hotbars: Option<Vec<[Slot; 9]>>,
    /// G16 : coeurs qui clignotent (secondes restantes) et la vie d'avant la blessure ; plus de saturation ; l'indicateur
    /// de sauvegarde (secondes restantes).
    pub(crate) hp_blink: f32,
    pub(crate) hp_lost: f32,
    pub(crate) sat_empty: bool,
    /// L'eau du vrai corps, de 0 a 20 ; negatif : le monde n'en a pas (voir `ServerMsg::Corps`).
    pub(crate) eau_du_corps: f32,
    /// La saturation et l'epuisement (`ServerMsg::Satiety`), que lisent les extensions.
    pub(crate) satiety: [f32; 2],
    pub(crate) saving_t: f32,
    /// La bordure reglable du monde (`/bordure`), a l'echelle de la dimension ; son mur avance de lui-meme.
    pub border: shared::kyokai::Border,
    send_acc: f32,
    /// Secondes ecoulees depuis le debut de la partie (animations).
    clock: f32,
    /// Aide au developpement : les commandes de la demo a envoyer plus tard (heure de `clock`, commande).
    demo_later: Vec<(f32, String)>,
    /// Les gestes du script de demonstration (`#touche KeyE`, `#souris 640,360`...), joues a l'image suivante.
    demo_acts: Vec<String>,
    /// La souris que le script a posee (en pixels), gardee jusqu'au geste suivant.
    demo_mouse: Option<(f32, f32)>,
    /// La touche que le script tient enfoncee (`#tenir KeyW`, puis `#lacher`).
    demo_tenue: Option<KeyCode>,
    /// De meme, le bouton gauche et le droit de la souris.
    demo_boutons: [bool; 2],
    /// Une capture demandee par le script (`#photo fichier.png`).
    demo_shot: Option<String>,
    /// C18 : une capture F2 demandee par le script (`#capture`), a la taille des reglages.
    demo_capture: bool,
    /// G41 : dans une colonne de bulles au dernier pas (pour le bruit d'entree).
    in_awa: bool,
    /// Intensite de la nausee a l'ecran (0 a 1) : elle monte en 7,5 s sous l'effet et retombe en 1 s.
    spin: f32,
    // Etat recu du serveur.
    inv: Vec<Slot>,
    /// Equipement porte : tete, torse, jambes, pieds.
    armor: Vec<Slot>,
    /// La main gauche.
    offhand: Slot,
    /// Couche dans un futon : ou, et depuis combien de temps (le fondu au noir).
    sleep_at: Option<Vec3>,
    sleep_t: f32,
    /// Le titre en grand (/titre) et depuis quand il est la ; le tableau des scores affiche.
    title: Option<(String, f32)>,
    /// Le sous-titre en attente ou montre avec le titre, les durees du titre (apparition, maintien, depart, en
    /// secondes) et le message au-dessus de la barre rapide (/titre ... barre) avec son temps.
    subtitle: Option<String>,
    title_times: [f32; 3],
    actionbar: Option<(String, f32)>,
    /// La liste des joueurs (`Tab`) : nom, plateforme, latence (ms), mode, monde.
    tab: Vec<TabLigne>,
    /// L'arrivee dans un autre monde, tant que son ecran se voit.
    arrivee: Option<Arrivee>,
    /// L'ecran de mort : la cause et le score, le temps depuis la mort, « Ecran titre » a confirmer.
    died: Option<(String, u32)>,
    death_t: f32,
    death_confirm: bool,
    /// Quitter vers l'ecran titre (le bouton de l'ecran de mort).
    pub to_title: bool,
    /// G12 : `/transferer` : l'adresse du serveur ou aller jouer.
    pub transfer: Option<String>,
    /// La liste des joueurs montree sans tenir Tab (vitrine `EPICUBE_DEMO=ecran`).
    show_tab: bool,
    sidebar: Option<(String, Vec<(String, i32)>)>,
    cursor: Slot,
    craft: Vec<Slot>,
    craft_out: Slot,
    window: WindowKind,
    /// Offres du villageois avec qui l'on commerce : (prix, marchandise).
    trades: Vec<shared::trade::Shown>,
    trade_title: String,
    /// Le niveau du villageois, et son experience (points, seuil du niveau, seuil du suivant).
    trade_level: u8,
    trade_xp: [u32; 3],
    /// Experience : niveau, et part du suivant deja acquise.
    xp_level: u32,
    xp_progress: f32,
    /// Le motif choisi au metier hataori ouvert, tel que le serveur le tient.
    loom_sel: Option<u8>,
    /// Les bannieres nobori de chaque chunk charge (leur case, en coordonnees locales) : elles se dessinent a
    /// chaque image, hors du maillage.
    banners: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Les panneaux kanban et les ema de chaque chunk charge, de meme.
    signs: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Les tanas de chaque chunk : ce qu'ils portent se dessine a chaque image.
    tanas: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Les kusudama de chaque chunk : ils laissent tomber leurs spores.
    spores: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Les hotarubukuro de chaque chunk, et leurs lucioles.
    bushes: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// Les cases des colonnes de bulles proches (et leur sens), relues chaque seconde.
    awa: Vec<(IVec3, bool)>,
    /// Les funki-ishi proches, relues avec les colonnes de bulles (voir `shared::kanketsu`).
    funki: Vec<IVec3>,
    awa_scan: f32,
    fireflies: Vec<Firefly>,
    /// Les phares tōrō de chaque chunk : ceux qui sont allumes lancent leur faisceau.
    toros: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// G42 : les jūbako de chaque chunk, et l'ouverture de leur couvercle (0 a 1).
    jubakos: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// G43 : les cranes et tetes de chaque chunk (ceux poses au sol sont dessines a part, en seize directions).
    heads: HashMap<(i32, i32), Vec<[i32; 3]>>,
    /// G44 : le temps d'animation (en ticks) des tetes de Ryūjin et d'inoshishi-bito posees, qui n'avance que sous le
    /// ki (SkullBlockEntity.animationTickCount).
    head_anim: HashMap<[i32; 3], f32>,
    lids: HashMap<[i32; 3], f32>,
    /// Les bonsho frappes : quand (`clock`), et la face frappee (rien : le signal).
    bells: HashMap<[i32; 3], (f32, Option<[i32; 3]>)>,
    /// Les chikuonki qui jouent (par case absolue) : l'air, quand il a commence, la prochaine croche.
    songs: HashMap<[i32; 3], (chikuonki::Tune, f32, u32)>,
    /// Le phare ouvert : le niveau de sa pyramide et sa meta (`ServerMsg::ToroState`) ; et les pouvoirs choisis
    /// dans sa fenetre, pas encore payes.
    toro: (u8, u8),
    /// Le panneau que l'on est en train d'ecrire, quand le serveur nous en a ouvert une face.
    sign_edit: Option<kanban::Editor>,
    /// Le livre ouvert (voir `livre`), et les titres et auteurs des soshi que le serveur nous a nommes.
    book: Option<livre::BookScreen>,
    /// L'ecran d'un hinagata ouvert.
    hinagata: Option<hinagata::Screen>,
    /// G17 : l'ecran d'un bloc de commande ou d'un meirei-guruma.
    meirei: Option<meirei::Screen>,
    /// L'ecran d'un kumiki ouvert.
    kumiki: Option<kumiki::Screen>,
    /// Le bureau de l'atelier : ses fenetres, tant qu'on y est (docs/plan-ateliers.md).
    bureau: Box<bureau::Bureau>,
    /// Ce que font les pieces des alentours (sa case sur le serveur), et quand on l'a su.
    pieces: HashMap<[i32; 3], (shared::proto::PieceVue, f32)>,
    /// Les engins des alentours (voir `engins`), celui que l'on vise, celui sur lequel on se tient ; les courroies du monde.
    engins: HashMap<u32, engins::Engin>,
    engin_vise: Option<engins::Vise>,
    /// Les tas autour de soi, par case du monde ; celui que l'on vise ; ce que l'on vient d'y prendre (voir `tas`).
    tas: HashMap<[i32; 3], (shared::items::Stack, f32)>,
    tas_vise: Option<tas::Vise>,
    tas_pris: Option<(shared::items::Stack, f32)>,
    /// Ce que l'on porte (kg).
    charge: f64,
    /// La regle `vrai_sac` est eteinte ici : on porte ce que l'on veut.
    sac_libre: bool,
    /// La regle `vrais_gestes` : un tronc veut une hache, la roche une pioche.
    vrais_gestes: bool,
    outil_dit: f32,
    /// Ce que l'on tient par les brancards, quand cela a change ; ce que portent les brouettes et les charrettes ; celle que l'on vise.
    brancards: Option<u32>,
    brancards_dit: f32,
    chargements: HashMap<u32, (Option<shared::items::Stack>, f32)>,
    a_bras_visee: Option<u32>,
    sur_engin: Option<u32>,
    courroies: Vec<([i32; 3], [i32; 3], bool)>,
    ecrans: HashMap<[i32; 3], ecrans::Ecran>,
    /// Les mains du joueur sur le clavier d'une piece.
    mains: Option<ecrans::Mains>,
    /// Ce que lit le multimetre : sa case, ses lignes, sa courbe, et quand on l'a su ; puis l'heure de la prochaine question.
    mesure: Option<Mesure>,
    oscillo: Option<Oscillo>,
    /// Les membranes qui chantent : leurs notes (Hz, dB), et quand on l'a su ; les voix qu'elles rendent : ou, de combien plus fort.
    chants: HashMap<[i32; 3], ([f64; 3], Vec<[f32; 2]>, f32)>,
    voix_relais: HashMap<u32, ([f64; 3], f32, f32)>,
    mesure_dans: f32,
    /// L'ecran d'un kensa ou d'un shiken ouvert.
    kensa: Option<kensa::KensaScreen>,
    shiken: Option<kensa::ShikenScreen>,
    book_titles: HashMap<u64, (String, String)>,
    /// G7 : les noms donnes aux creatures (la nafuda).
    mob_names: HashMap<u32, String>,
    /// G17 : ce que montrent les kazari et la boite des sawari (voir `shared::kazari`).
    kazari: HashMap<u32, shared::kazari::Data>,
    /// G20 : les attributs qui s'ecartent de l'espece ((creature ?, numero) → (attribut, valeur)), les points de
    /// passage de la barre de reperage, et l'heure du dernier gain d'experience (la barre d'experience revient 5 s).
    attrs: HashMap<(bool, u32), Vec<(u8, f64)>>,
    waypoints: Vec<shared::repere::Waypoint>,
    xp_seen: f32,
    unbag_t: f32,
    /// La creature sous le viseur (son nom s'y lit).
    aimed_mob: Option<u32>,
    /// Sur la vraie Terre : l'espece ou le mineral que l'on regarde (`encyclopedie`).
    vise_vrai: Option<encyclopedie::Vise>,
    /// Le joueur vise, s'il passe devant le bloc ou la creature (lu par les extensions).
    aimed_player: Option<u32>,
    cont: Vec<Slot>,
    /// La place et la charge de ce que l'on a ouvert (`shared::rangement`).
    creux: Option<shared::rangement::Dedans>,
    hp: f32,
    hunger: f32,
    /// Effets en cours : (genre, niveau, ticks restants, negatif sans fin), decomptes ici entre deux envois.
    effects: Vec<(u8, u8, f32)>,
    /// Coeurs dores de l'absorption.
    absorb: f32,
    /// Jours ecoules (phase de la lune) ; meteo voulue et niveaux de pluie et d'orage (0 a 1, en fondu de
    /// 5 secondes comme dans Minecraft) ; eclair qui vient de tomber.
    day: u64,
    /// Les tempetes d'Amerique (voir `tempete`).
    tempete: tempete::Tempete,
    rain_on: bool,
    thunder_on: bool,
    rain: f32,
    /// Une averse est tout pres : elle tombe ici, ou vient de partir (l'arc-en-ciel).
    averse: f32,
    thunder: f32,
    flash: f32,
    /// Les tonnerres en chemin : dans combien de secondes, leur force, leur hauteur.
    tonnerres: Vec<(f32, f32, f32)>,
    /// Haut de chaque colonne autour du joueur (la pluie s'arrete aux toits), et ce qui y tombe (0 rien,
    /// 1 pluie, 2 neige), recalcules de temps en temps.
    sky_cols: HashMap<(i32, i32), (f32, u8)>,
    /// G60 : le ciel de jour de la contree, et la case de quatre blocs ou on l'a lu.
    sky_day: ((i32, i32), [f32; 3]),
    /// G83 : l'oeil est-il dans les grottes d'iō ? (la colonne lue, et ses cotes d'iō)
    io_eye: ((i32, i32), Option<(i32, i32)>),
    sky_cols_t: f32,
    /// Le joueur brule.
    burning: bool,
    /// Ticks de froid (la neige poudreuse), que dit le serveur.
    frozen: u16,
    // Interaction.
    sel: usize,
    target: Option<(IVec3, IVec3)>,
    /// Le point vise dans le bloc vise (0 a 255 sur chaque axe).
    hit: [u8; 3],
    dig: Option<(IVec3, f32)>,
    dig_frac: Option<f32>,
    dig_cd: f32,
    use_cd: f32,
    /// Secondes de clic droit tenu sur un aliment : a 1,6 s, on a mange.
    eat_t: f32,
    info: Option<(String, f32)>,
    name_t: f32,
    // Habillage.
    hurt_t: f32,
    /// De combien la tete penche encore apres etre entre dans le coeur de la Terre, en radians.
    penche: f32,
    underwater: bool,
    /// La couleur de l'eau ou l'on est, sur celle d'un lac.
    eau_ici: [f32; 3],
    /// La tete dans la neige poudreuse.
    underpowder: bool,
    /// La tete dans la lave, ou dans le petrole : on n'y voit presque rien.
    underlava: bool,
    /// C'est du petrole.
    brut: bool,
    /// Avancement du pas (balancement de la camera et de la main).
    bob: f32,
    /// Temps restant du mouvement de la main.
    swing: f32,
    fov: f32,
    view: i32,
    stars: Vec<Vec3>,
    /// L'horloge du jeu : les secondes ecoulees depuis que le serveur a donne l'heure, cette heure, et les jours par seconde.
    horloge: (f64, (u64, f64), f64),
    /// Combien de secondes du monde passent en une vraie seconde.
    pub(crate) echelle: f64,
    /// Celle que montre le curseur du menu tant qu'on le tient, en centiemes.
    pub(crate) echelle_voulue: Option<i32>,
    /// Aides au developpement (variable EPICUBE_DEMO).
    demo: Option<String>,
    auto_walk: f32,
}

impl App {
    fn new(net: Net, st: &Settings) -> App {
        // Les cartes ezu d'une autre partie ne valent plus rien.
        ezu::reset();
        // Etoiles : directions fixes tirees une fois pour toutes.
        let stars = (0..260)
            .map(|i| {
                let f = |k: i32| (hash(i, k, 0, 77) & 0xFFFF) as f32 / 32767.5 - 1.0;
                Vec3::new(f(0), f(1), f(2)).normalize_or(Vec3::Y)
            })
            .collect();
        App {
            net,
            rec: None,
            relecture: None,
            session: None,
            address: String::new(),
            place: String::new(),
            world: World { chunks: HashMap::new(), planete: false },
            dirty: HashSet::new(),
            miroirs: HashSet::new(),
            urgent: HashSet::new(),
            sections: HashMap::new(),
            since: HashMap::new(),
            mesher: mesher::Mesher::new(),
            chat: chatbox::Chat::default(),
            mic_live: false,
            mode: 0,
            kiroku: None,
            emaki: None,
            exploit_toasts: Vec::new(),
            rules: shared::rules::Rules::default(),
            space_t: 1.0,
            tap_t: 1.0,
            sprint_latch: false,
            sneak_on: false,
            sprint_on: false,
            part_mark: 0,
            attack_indicator: 0,
            text_bg: 0.5,
            opts: Settings::default(),
            hidden: HashSet::new(),
            sim: 0,
            held: Default::default(),
            signer: None,
            chat_index: 0,
            chat_keys: HashMap::new(),
            held_t: 0.0,
            links: Default::default(),
            boite: None,
            music_toast: 2,
            cave_mood: 0.0,
            cave_tick: 0.0,
            anim_t: 0.0,
            sea: false,
            jump_cd: 0.0,
            vel_end: Vec3::ZERO,
            leap: None,
            pace: Vec::new(),
            leap_top: 0.0,
            cam: 0,
            body_yaw: 0.0,
            walk: 0.0,
            creative_tab: shared::creatif::SEARCH,
            creative_search: String::new(),
            creative_cache: Default::default(),
            fabrique_cache: Default::default(),
            inbox: std::collections::VecDeque::new(),
            epoch: 0,
            joined: false,
            gpu_mem: [0; 2],
            mods: None,
            betes: Default::default(),
            ext: Default::default(),
            ext_hover: std::cell::Cell::new(None),
            ext_slots: Default::default(),
            night_off: false,
            keys: st.controls.clone(),
            lost: None,
            pos: Vec3::ZERO,
            vel: Vec3::ZERO,
            // Aide au developpement : EPICUBE_REGARD=lacet,tangage (en degres) oriente le regard au depart.
            yaw: regard().0,
            pitch: regard().1,
            on_ground: false,
            hit_wall: false,
            fly: false,
            time: 0.0,
            others: HashMap::new(),
            my_name: String::new(),
            drops: HashMap::new(),
            orbs: HashMap::new(),
            falling: HashMap::new(),
            slides: HashMap::new(),
            predicted: HashMap::new(),
            predict_now: None,
            echoes: HashMap::new(),
            mobs: HashMap::new(),
            riding: None,
            seat: (0, 1),
            ride_yaw: None,
            ride_passe: 0.0,
            carte_du_monde: None,
            carto: Default::default(),
            mini_place: Default::default(),
            globe: None,
            arrive: false,
            horizon_http: None,
            steer_sent: 0,
            steed_jumper: false,
            possess: None,
            possess_player: None,
            dialog: None,
            filter: 0,
            deck: None,
            ride_charge: None,
            steed_hp: None,
            seed_label: None,
            reduced_debug: false,
            origin: [0, 0],
            fenetre: 0,
            saison_vue: None,
            toits: HashMap::new(),
            compte_horizon: (0, 0, 0),
            recus: Default::default(),
            calme: HashMap::new(),
            rebasing: false,
            step_n: 0,
            wet: false,
            dig_snd: 0.0,
            scan_t: 0.0,
            near: [0.0; 3],
            gronde: 0.0,
            pieds: HashMap::new(),
            projs: HashMap::new(),
            sparks: Vec::new(),
            omens: Vec::new(),
            bearings: (([0, 64, 0], shared::terre::JAPON), None),
            rive: None,
            page_atlas: None,
            cordes: HashMap::new(),
            cables: Vec::new(),
            scope: 0.0,
            boosts: HashMap::new(),
            spark_seed: 0x9E37_79B9,
            clouds: HashMap::new(),
            hooks: HashMap::new(),
            leashes: HashMap::new(),
            beams: HashMap::new(),
            ryu_links: HashMap::new(),
            me: 0,
            particles: Vec::new(),
            spare: Default::default(),
            spare_boxes: Vec::new(),
            spare_quads: Vec::new(),
            noted: 0,
            kept_sky: 0,
            nuages: Default::default(),
            clairiere: 1.0,
            rayons: 1.0,
            kept_clouds: None,
            kept_clouds_ver: 0,
            kept_weather: None,
            kept_weather_ver: 0,
            sky_cols_gen: 0,
            ent_cache: HashMap::new(),
            eau_cache: HashMap::new(),
            ent_frame: 0,
            grade: [1.0; 5],
            eat_sent: false,
            swirls: HashMap::new(),
            markers: HashMap::new(),
            marker_rng: 0x9E37_79B9_7F4A_7C15,
            marker_due: 0.0,
            light: HashMap::new(),
            air: 10.0,
            hit_cd: 0.0,
            since_hit: 10.0,
            sprinting: false,
            sneaking: false,
            sneak_k: 0.0,
            shown_held: None,
            equip: 1.0,
            lag_yaw: 0.0,
            lag_pitch: 0.0,
            guard_k: 0.0,
            use_off: false,
            swing_told: false,
            aiming: false,
            skin_models: (0..skin::SLOTS).map(skin::model).collect(),
            skin_out: Vec::new(),
            shield_off: 0.0,
            draw_t: 0.0,
            blocking: false,
            charging: false,
            gliding: false,
            jump_prev: false,
            dim: 0,
            boss: None,
            raid: None,
            decor: Default::default(),
            bars: Vec::new(),
            labels: Vec::new(),
            // EPICUBE_F3 : l'ecran de debogage ouvert des le depart (mesures, photos).
            debug: std::env::var("EPICUBE_F3").is_ok(),
            hide_hud: false,
            fps: 60.0,
            frames: Vec::with_capacity(121),
            graphs: [false; 3],
            tick_hist: Vec::new(),
            ping_hist: Vec::new(),
            prof_shares: Vec::new(),
            prof_t: 0.0,
            ping_ms: 0.0,
            ping_acc: 0.0,
            server_tps: TPS as f32,
            server_mspt: 0.0,
            born: Instant::now(),
            world_seed: shared::gen::Seed::default(),
            chunk_borders: false,
            f3: None,
            hitboxes: false,
            adv_tips: false,
            pause_focus: true,
            opts_loaded: false,
            tutorial: 5,
            tut_move: 0.0,
            tut_look: 0.0,
            reduced_local: false,
            toast_time: 1.0,
            reload_asked: false,
            outlines: false,
            spec_menu: None,
            spec_sel: 0,
            teams: Vec::new(),
            spec_speed: 0.05,
            portal_k: 0.0,
            portal_tile: shared::blocks::t::ABYSS_PORTAL,
            arrivee: None,
            credits: None,
            panorama: None,
            pano_shot: None,
            profiling: None,
            debug_rules: hud::load_debug_rules(),
            prev_mode: shared::rules::CREATIVE,
            mode_pick: None,
            spec_fx: true,
            cinematic: false,
            cine: (0.0, 0.0),
            attack_on: false,
            use_on: false,
            hotbars: None,
            hp_blink: 0.0,
            hp_lost: 0.0,
            sat_empty: false,
            eau_du_corps: -1.0,
            satiety: [0.0; 2],
            saving_t: 0.0,
            border: Default::default(),
            send_acc: 0.0,
            clock: 0.0,
            demo_later: Vec::new(),
            demo_acts: Vec::new(),
            demo_mouse: None,
            demo_tenue: None,
            demo_boutons: [false; 2],
            demo_capture: false,
            demo_shot: None,
            in_awa: true,
            spin: 0.0,
            inv: vec![None; 36],
            armor: vec![None; 4],
            offhand: None,
            sleep_at: None,
            sleep_t: 0.0,
            title: None,
            subtitle: None,
            title_times: TITLE_TIMES,
            actionbar: None,
            tab: Vec::new(),
            died: None,
            death_t: 0.0,
            death_confirm: false,
            to_title: false,
            transfer: None,
            show_tab: false,
            sidebar: None,
            cursor: None,
            craft: vec![None; 9],
            craft_out: None,
            window: WindowKind::None,
            trades: Vec::new(),
            trade_title: String::new(),
            trade_level: 1,
            trade_xp: [0; 3],
            xp_level: 0,
            xp_progress: 0.0,
            loom_sel: None,
            banners: HashMap::new(),
            signs: HashMap::new(),
            tanas: HashMap::new(),
            spores: HashMap::new(),
            bushes: HashMap::new(),
            awa: Vec::new(),
            funki: Vec::new(),
            awa_scan: 0.0,
            fireflies: Vec::new(),
            toros: HashMap::new(),
            jubakos: HashMap::new(),
            heads: HashMap::new(),
            head_anim: HashMap::new(),
            lids: HashMap::new(),
            bells: HashMap::new(),
            songs: HashMap::new(),
            toro: (0, 0),
            sign_edit: None,
            book: None,
            hinagata: None,
            meirei: None,
            kumiki: None,
            bureau: Default::default(),
            pieces: HashMap::new(),
            engins: HashMap::new(),
            engin_vise: None,
            tas: HashMap::new(),
            tas_vise: None,
            tas_pris: None,
            charge: 0.0,
            sac_libre: false,
            vrais_gestes: false,
            outil_dit: -100.0,
            brancards: None,
            brancards_dit: 0.0,
            chargements: HashMap::new(),
            a_bras_visee: None,
            sur_engin: None,
            courroies: Vec::new(),
            ecrans: HashMap::new(),
            mains: None,
            mesure: None,
            oscillo: None,
            chants: HashMap::new(),
            voix_relais: HashMap::new(),
            mesure_dans: 0.0,
            kensa: None,
            shiken: None,
            book_titles: HashMap::new(),
            mob_names: HashMap::new(),
            kazari: HashMap::new(),
            attrs: HashMap::new(),
            waypoints: Vec::new(),
            xp_seen: -100.0,
            unbag_t: 0.0,
            aimed_mob: None,
            vise_vrai: None,
            aimed_player: None,
            cont: Vec::new(),
            creux: None,
            hp: 20.0,
            hunger: 20.0,
            effects: Vec::new(),
            absorb: 0.0,
            day: 0,
            tempete: Default::default(),
            rain_on: false,
            thunder_on: false,
            rain: 0.0,
            averse: 0.0,
            thunder: 0.0,
            flash: 0.0,
            tonnerres: Vec::new(),
            sky_cols: HashMap::new(),
            sky_day: ((i32::MIN, 0), [0.0; 3]),
            io_eye: ((i32::MIN, 0), None),
            sky_cols_t: 0.0,
            burning: false,
            frozen: 0,
            sel: 0,
            target: None,
            hit: [128; 3],
            dig: None,
            dig_frac: None,
            dig_cd: 0.0,
            use_cd: 0.0,
            eat_t: 0.0,
            info: None,
            name_t: 0.0,
            hurt_t: 0.0,
            penche: 0.0,
            underwater: false,
            eau_ici: [1.0; 3],
            underpowder: false,
            underlava: false,
            brut: false,
            bob: 0.0,
            swing: 0.0,
            fov: st.fov,
            view: st.view,
            stars,
            horloge: (0.0, (0, 0.0), 0.0),
            echelle: 1.0,
            echelle_voulue: None,
            demo: std::env::var("EPICUBE_DEMO").ok(),
            auto_walk: 0.0,
        }
    }

    fn dead(&self) -> bool {
        self.joined && self.hp <= 0.0
    }

    /// La souris doit-elle etre capturee (mode jeu) ?
    fn want_grab(&self) -> bool {
        self.joined && self.lost.is_none() && !self.relecture.as_ref().is_some_and(|v| v.souris_libre) && self.window == WindowKind::None && !self.dead() && !self.typing() && !self.mods.as_ref().is_some_and(|m| m.screen_open()) && !self.ext_screen_open() && self.dialog.is_none() && self.boite.is_none() || self.joined && self.lost.is_none() && self.bureau.tient_la_souris()
    }

    /// Le clavier sert a ecrire (le tchat, un panneau) : ses touches ne sont plus des commandes de jeu.
    fn typing(&self) -> bool {
        self.chat.open || self.sign_edit.is_some() || self.book.is_some() || self.hinagata.is_some() || self.meirei.is_some() || self.kumiki.is_some() || self.kensa.is_some() || self.shiken.is_some() || self.bureau.ouvert || self.mains.is_some()
    }

    /// Ce que demande l'ecran du livre : le fermer, envoyer les pages ou la signature.
    fn book_outcome(&mut self, out: livre::Outcome) {
        match out {
            livre::Outcome::Stay => {}
            livre::Outcome::Close => self.book = None,
            livre::Outcome::Save { pages, title } => {
                self.book = None;
                self.net.send(ClientMsg::BookEdit { pages, title });
            }
            livre::Outcome::Turn(page) => self.net.send(ClientMsg::LecternPage { page }),
            livre::Outcome::Take => {
                self.book = None;
                self.net.send(ClientMsg::LecternTake);
            }
        }
    }

    /// Ce que demande l'ecran du hinagata : le fermer, ou envoyer son mode et ses champs (et ce qu'on lui demande).
    fn hinagata_outcome(&mut self, out: hinagata::Outcome) {
        match out {
            hinagata::Outcome::Stay => {}
            hinagata::Outcome::Close => self.hinagata = None,
            hinagata::Outcome::Send(action) => {
                if let Some(sc) = self.hinagata.take() {
                    self.net.send(ClientMsg::Hinagata { pos: self.abs_cell(sc.pos), mode: sc.mode, data: sc.collect().encode(), action });
                }
            }
        }
    }

    /// G17 : ce que demande l'ecran d'un bloc de commande : le fermer, ou envoyer ses champs.
    fn meirei_outcome(&mut self, out: meirei::Outcome) {
        match out {
            meirei::Outcome::Stay => {}
            meirei::Outcome::Close => self.meirei = None,
            meirei::Outcome::Send => {
                if let Some(sc) = self.meirei.take() {
                    let pos = sc.pos.map(|p| self.abs_cell(p));
                    let d = sc.data;
                    self.net.send(ClientMsg::Meirei { pos, cart: sc.cart, mode: sc.mode, cond: sc.cond, auto: d.auto, track: d.track, command: d.command });
                }
            }
        }
    }

    /// Le clavier de l'ordinateur que l'on regarde : celui de la piece touchee, ou, si c'est un ecran, le plus proche.
    fn prendre_le_clavier(&mut self) -> bool {
        let Some((p, _)) = self.target else { return false };
        let piece = |q: IVec3| {
            let c = self.world.chunks.get(&(q.x >> 4, q.z >> 4)).filter(|_| (0..H as i32).contains(&q.y))?;
            let (x, y, z) = ((q.x & 15) as usize, q.y as usize, (q.z & 15) as usize);
            (c.b[idx(x, y, z)] == shared::apport::PIECE).then(|| pieces::vue(c.art_at(x, y, z))).flatten()
        };
        let Some(v) = piece(p) else { return false };
        let mut mains = ecrans::Mains::sur(self.abs_cell(p.to_array()), &v);
        if mains.is_none() && v.analyse().is_some_and(|a| a.puces.iter().any(|x| x.dessin.puce.ecran().is_some())) {
            let mut l: Vec<IVec3> = (0..343).map(|k| p + IVec3::new(k % 7, k / 7 % 7, k / 49) - IVec3::splat(3)).collect();
            l.sort_by_key(|q| (*q - p).length_squared());
            mains = l.into_iter().find_map(|q| ecrans::Mains::sur(self.abs_cell(q.to_array()), &*piece(q)?));
        }
        self.mains = mains;
        self.mains.is_some()
    }
    fn lacher_le_clavier(&mut self) {
        if let Some(m) = self.mains.take() {
            self.net.send(ClientMsg::Touches { pos: m.pos, bits: 0, fini: true });
        }
    }

    /// Ce que demande l'ecran du kumiki : le fermer, ou envoyer ses champs (et generer).
    fn kumiki_outcome(&mut self, out: kumiki::Outcome) {
        match out {
            kumiki::Outcome::Stay => {}
            kumiki::Outcome::Close => self.kumiki = None,
            kumiki::Outcome::Send(generate) => {
                if let Some(sc) = self.kumiki.take() {
                    self.net.send(ClientMsg::Kumiki { pos: self.abs_cell(sc.pos), data: sc.collect().encode(), generate });
                }
            }
        }
    }

    /// Ce que demandent les ecrans du kensa et du shiken.
    fn kensa_outcome(&mut self, out: kensa::Outcome) {
        match out {
            kensa::Outcome::Stay => {}
            kensa::Outcome::Close => {
                self.kensa = None;
                self.shiken = None;
            }
            kensa::Outcome::Send(action) => {
                if let Some(sc) = self.kensa.take() {
                    self.net.send(ClientMsg::Kensa { pos: self.abs_cell(sc.pos), mode: sc.mode, message: sc.message() });
                }
                if let Some(sc) = self.shiken.take() {
                    self.net.send(ClientMsg::Shiken { pos: self.abs_cell(sc.pos), data: sc.collect().encode(), action });
                }
            }
        }
    }

    /// Le joueur a fini d'ecrire son panneau : ses quatre lignes partent au serveur, qui decide de les garder.
    fn sign_done(&mut self) {
        if let Some(ed) = self.sign_edit.take() {
            self.net.send(ClientMsg::SignText { pos: self.abs_cell(ed.pos), back: ed.back, lines: ed.lines });
        }
    }

    fn poll_net(&mut self, gfx: &mut Gfx) {
        loop {
            // Une relecture qui saute en avant envoie tout d'un coup : on prend au rythme ou l'on range.
            if self.relecture.is_some() && self.inbox.len() >= 1024 {
                break;
            }
            match self.net.rx.try_recv() {
                Ok(m) => self.inbox.push_back(m),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    if self.lost.is_none() {
                        let why = self.net.why.lock().ok().and_then(|w| w.clone());
                        self.lost = Some(why.map_or("Connexion au serveur perdue".into(), |w| format!("Connexion au serveur perdue : {w}")));
                    }
                    break;
                }
            }
        }
        // Decoder un chunk coute un tiers de milliseconde et le serveur en envoie douze d'un coup : on en
        // prend quelques-uns par image. Les messages qui suivent attendent leur tour, pour garder l'ordre.
        // Decodes d'avance par le fil reseau, ils ne coutent plus que leur rangement : davantage par image.
        let most = if self.relecture.is_some() { 24 } else if self.net.decoded.is_some() { 8 } else { 3 };
        let mut decoded = 0;
        while let Some(msg) = self.inbox.pop_front() {
            if matches!(msg, ServerMsg::Chunk { .. } | ServerMsg::Cube { .. }) {
                if decoded >= most * 4 && matches!(msg, ServerMsg::Cube { .. }) || decoded >= most && matches!(msg, ServerMsg::Chunk { .. }) {
                    self.inbox.push_front(msg);
                    break;
                }
                decoded += 1;
            }
            match msg {
                ServerMsg::Kiroku { stats } => self.kiroku = Some(stats),
                ServerMsg::Emaki { progress } => self.emaki = Some(progress),
                ServerMsg::Exploit { key } => {
                    if let Some(e) = shared::emaki::find(&key) {
                        self.ext_event("exploit", vec![shared::script::Val::Str(key.clone()), shared::script::Val::Str(e.title.into())]);
                        if let Some(p) = self.emaki.as_mut() {
                            p.done.insert(key.clone(), true);
                        }
                        // Les racines ouvrent un rouleau sans bruit ; les epreuves sonnent plus fort.
                        if e.parent.is_some() {
                            let now = self.now();
                            self.exploit_toasts.retain(|t| now - t.1 < 120.0);
                            self.exploit_toasts.push((e, now));
                            crate::audio::play(if e.frame == shared::emaki::Frame::Challenge { "epreuve" } else { "exploit" }, 0.8);
                        }
                    }
                }
                ServerMsg::Hook { id, pos, bite } => match pos {
                    Some(p) => {
                        let at = self.loc(p);
                        // Le flotteur plonge : ca mord.
                        if bite && !self.hooks.get(&id).is_some_and(|h| h.1) {
                            audio::play_at("plouf", at, 0.7);
                            if id == self.me {
                                // Ca mord : deux coups secs dans la main.
                                pad::rumble(0.6, 220);
                                self.ext_event("bite", Vec::new());
                            }
                        }
                        self.hooks.insert(id, (at, bite));
                    }
                    None => {
                        self.hooks.remove(&id);
                    }
                },
                ServerMsg::Welcome { id: me, spawn, time, dim, seed, gen } => {
                    self.me = me;
                    self.sac_libre = false;
                    self.vrais_gestes = false;
                    if self.seed_label.is_none() {
                        self.seed_label = Some(seed.to_string());
                    }
                    self.world_seed = shared::gen::Seed::new(seed, gen);
                    gfx.far.forget_edits();
                    self.dim = dim;
                    self.world.planete = shared::terre::planete(dim);
                    self.set_origin(spawn);
                    self.pos = self.loc(spawn);
                    self.time = time as f32;
                    self.joined = true;
                    if shared::portail::relie(dim) {
                        self.arrivee = Some(Arrivee::new(dim, false));
                    }
                    demarrage::note("accueilli par le serveur");
                    // Les autres joueurs recoivent notre skin.
                    self.net.send(ClientMsg::Skin { data: skin::encode(&skin::load()) });
                }
                ServerMsg::Refused { reason } => self.lost = Some(format!("Connexion refusée : {reason}")),
                ServerMsg::Challenge { nonce } => {
                    if let Some(secret) = self.session {
                        let sig = shared::account::prove(&secret, &nonce, &self.address);
                        self.net.send(ClientMsg::Proof { address: self.address.clone(), sig });
                    }
                }
                // Change en chunk lu par le fil reseau (`net`) : n'arrive jamais ici.
                ServerMsg::ChunkShared { .. } => {}
                // n° 135 de l'audit Horizon : un lot de chunks est range (les messages arrivent dans l'ordre) ; on dit au
                // serveur combien en prendre par tick, selon ce qui attend encore d'etre maille.
                ServerMsg::ChunkBatch { .. } => {
                    // Ce qui attend : les chunks a mailler qui ont tous leurs voisins (ceux du bord de la vue attendent les
                    // leurs, ce n'est pas du travail en retard), et ceux encore a ranger.
                    let chunks = &self.world.chunks;
                    let has_all = |&(cx, cz): &(i32, i32)| (-1..=1).all(|dz| (-1..=1).all(|dx| chunks.contains_key(&(cx + dx, cz + dz))));
                    let waiting = self.dirty.iter().filter(|k| has_all(k)).count()
                        + self.inbox.iter().filter(|m| matches!(m, ServerMsg::Chunk { .. })).count()
                        + self.inbox.iter().filter(|m| matches!(m, ServerMsg::Cube { .. })).count() / 8;
                    let per_tick = match waiting {
                        0..=24 => 36,
                        25..=64 => 12,
                        65..=160 => 4,
                        _ => 1,
                    };
                    self.net.send(ClientMsg::ChunkAck { per_tick });
                }
                ServerMsg::Chunk { cx, cz, data } => {
                    let (cx, cz) = self.loc_chunk(cx, cz);
                    // Decode et parcouru dans le fil reseau (voir `net`) ; dans le navigateur, ici.
                    let got = match self.net.decoded.as_ref() {
                        Some(rx) => rx.try_recv().ok().flatten(),
                        None => decode_chunk(&data),
                    };
                    if let Some(Decoded { chunk: c, marks }) = got {
                        self.ranger_marques((cx, cz), &marks);
                        self.world.chunks.insert((cx, cz), Arc::new(c));
                        self.a_refleter(cx, cz);
                        // La lumiere deborde sur les voisins : on les reconstruit aussi, leur lumiere recalculee.
                        for dz in -1..=1 {
                            for dx in -1..=1 {
                                self.dirty.insert((cx + dx, cz + dz));
                                self.light.remove(&(cx + dx, cz + dz));
                            }
                        }
                    }
                }
                ServerMsg::Unload { cx, cz } => {
                    let key = self.loc_chunk(cx, cz);
                    self.unload_chunks(gfx, &[key]);
                }
                // Lot C5 : un monde cubique. Le toit d'une colonne vient avant son premier cube (et a chaque changement).
                ServerMsg::Toit { cx, cz, toit, milieux } => {
                    let key = self.loc_chunk(cx, cz);
                    if let Ok(m) = milieux.try_into() {
                        shared::planete::source::noter_milieux(cx, cz, m);
                    }
                    let Some(mut t) = shared::cube::toit_deballer(&toit) else { continue };
                    for d in t.iter_mut() {
                        *d = d.saturating_sub(self.fenetre);
                    }
                    let t = Arc::new(t);
                    self.toits.insert(key, t.clone());
                    if let Some(c) = self.world.chunks.get_mut(&key) {
                        Arc::make_mut(c).toit = Some(t);
                        self.cube_change(key);
                    }
                }
                ServerMsg::Cube { cx, cy, cz, data } => {
                    let key = self.loc_chunk(cx, cz);
                    let cy = cy - self.fenetre.div_euclid(16);
                    if let (Some(cube), true) = (shared::cube::deballer(&data), (0..(H / 16) as i32).contains(&cy)) {
                        let toit = self.toits.get(&key).cloned();
                        let col = self.world.chunks.entry(key).or_insert_with(|| {
                            let mut c = Chunk::fenetre_vide();
                            c.toit = toit;
                            Arc::new(c)
                        });
                        let col = Arc::make_mut(col);
                        col.vider_cube(cy);
                        col.poser_cube(cy, &cube);
                        self.relever(key);
                        self.cube_change(key);
                    }
                }
                ServerMsg::CarteDuMonde { ici } => self.carte_du_monde = Some(ici),
                ServerMsg::AdresseHorizon { url } => self.horizon_http = horizon_http::Adresse::ouvrir(&url),
                ServerMsg::Horizon { list } => {
                    if let Some(h) = gfx.horizon.as_mut() {
                        h.recevoir(list);
                    }
                }
                ServerMsg::CubesOublies { list } => {
                    let mut vides = Vec::new();
                    for (cx, cy, cz) in list {
                        let key = self.loc_chunk(cx, cz);
                        let cy = cy - self.fenetre.div_euclid(16);
                        let Some(c) = self.world.chunks.get_mut(&key) else { continue };
                        let c = Arc::make_mut(c);
                        c.vider_cube(cy);
                        if c.presents.iter().all(|p| !p) {
                            vides.push(key);
                        } else {
                            self.relever(key);
                            self.cube_change(key);
                        }
                    }
                    for k in &vides {
                        self.toits.remove(k);
                    }
                    self.unload_chunks(gfx, &vides);
                }
                // n° 32 de l'audit Horizon : tous les chunks oublies d'un tick (une teleportation en oublie des
                // centaines), retires en une passe.
                ServerMsg::UnloadMany { list } => {
                    let keys: Vec<(i32, i32)> = list.iter().map(|&(cx, cz)| self.loc_chunk(cx, cz)).collect();
                    self.unload_chunks(gfx, &keys);
                }
                // n° 46 : un chunk change par le monde, au-dela de la vue, pour le terrain lointain seulement.
                ServerMsg::FarChunk { cx, cz, data } => gfx.far.edited(cx, cz, data),
                ServerMsg::BlockChange { pos, b, m } => {
                    let p = self.loc_cell(pos);
                    // La reponse a un bloc casse ou pose d'avance, ou a un clic : deja a jour, rien a refaire.
                    let guessed = self.predicted.remove(&p).is_some();
                    let same = (guessed || self.echoes.contains_key(&p)) && self.world.block(p[0], p[1], p[2]) == (b, m);
                    if !same {
                        self.block_change(p, b, m);
                    }
                }
                // Les motifs d'une banniere posee (ou leur retrait).
                ServerMsg::Art { pos, art } => {
                    let p = self.loc_cell(pos);
                    if (0..H as i32).contains(&p[1]) {
                        if let Some(c) = self.world.chunks.get_mut(&(p[0] >> 4, p[2] >> 4)) {
                            let c = Arc::make_mut(c);
                            // Telle quelle : avec le bit de l'eau gardee dans le bloc (voir `shared::mizu`), qui se
                            // dessine avec le chunk, et ses voisins qui bordent la case.
                            let i = idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                            let was = c.wet_i(i);
                            c.put_raw(i, art);
                            if was != c.wet_i(i) {
                                for d in [[0, 0], [1, 0], [-1, 0], [0, 1], [0, -1]] {
                                    self.urgent.insert(((p[0] + d[0]) >> 4, (p[2] + d[1]) >> 4));
                                }
                            }
                        }
                    }
                }
                ServerMsg::Text { pos, text } => {
                    let p = self.loc_cell(pos);
                    if (0..H as i32).contains(&p[1]) {
                        if let Some(c) = self.world.chunks.get_mut(&(p[0] >> 4, p[2] >> 4)) {
                            let c = Arc::make_mut(c);
                            c.set_text((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize, &text);
                        }
                    }
                }
                ServerMsg::EditSign { pos, back } => {
                    // Le serveur nous ouvre une face d'un panneau (celui qu'on vient de poser, ou sur lequel on a
                    // clique) : l'ecran d'ecriture part de ce qu'elle porte deja.
                    let p = self.loc_cell(pos);
                    let (b, _) = self.world.block(p[0], p[1], p[2]);
                    if shared::woods::is_sign(b) && self.window == WindowKind::None && !self.dead() {
                        let text = self.world.chunks.get(&(p[0] >> 4, p[2] >> 4)).and_then(|c| c.text_at((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize));
                        self.sign_edit = Some(kanban::Editor::open(p, back, b, &shared::kanban::Sign::decode(text.unwrap_or(""))));
                        self.chat.open = false;
                    }
                }
                ServerMsg::EditMeirei { pos, cart, data, mode, cond } => {
                    // G17 : le serveur nous ouvre l'ecran d'un bloc de commande ou d'un meirei-guruma.
                    if self.window == WindowKind::None && !self.dead() {
                        let pos = pos.map(|p| self.loc_cell(p));
                        self.meirei = Some(meirei::Screen::open(pos, cart, shared::meirei::Data::decode(&data), mode, cond));
                        self.chat.open = false;
                    }
                }
                ServerMsg::EditHinagata { pos } => {
                    // Le serveur nous ouvre l'ecran d'un hinagata : ses champs sont l'ecrit de sa case.
                    let p = self.loc_cell(pos);
                    let (b, m) = self.world.block(p[0], p[1], p[2]);
                    if b == shared::hinagata::HINAGATA && self.window == WindowKind::None && !self.dead() {
                        let text = self.world.chunks.get(&(p[0] >> 4, p[2] >> 4)).and_then(|c| c.text_at((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize));
                        self.hinagata = Some(hinagata::Screen::open(p, shared::hinagata::mode(m), shared::hinagata::Data::decode(text.unwrap_or(""))));
                        self.chat.open = false;
                    }
                }
                ServerMsg::EditKumiki { pos } => {
                    let p = self.loc_cell(pos);
                    let (b, m) = self.world.block(p[0], p[1], p[2]);
                    if b == shared::kumiki::KUMIKI && self.window == WindowKind::None && !self.dead() {
                        let text = self.world.chunks.get(&(p[0] >> 4, p[2] >> 4)).and_then(|c| c.text_at((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize));
                        self.kumiki = Some(kumiki::Screen::open(p, m, shared::kumiki::Joint::decode(text.unwrap_or(""))));
                        self.chat.open = false;
                    }
                }
                ServerMsg::EditKensa { pos } | ServerMsg::EditShiken { pos } => {
                    let p = self.loc_cell(pos);
                    let (b, m) = self.world.block(p[0], p[1], p[2]);
                    if shared::kensa::is(b) && self.window == WindowKind::None && !self.dead() {
                        let text = self.world.chunks.get(&(p[0] >> 4, p[2] >> 4)).and_then(|c| c.text_at((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize)).unwrap_or("");
                        if b == shared::kensa::KENSA {
                            self.kensa = Some(kensa::KensaScreen::open(p, m, text));
                        } else {
                            self.shiken = Some(kensa::ShikenScreen::open(p, m, shared::kensa::Trial::decode(text)));
                        }
                        self.chat.open = false;
                    }
                }
                ServerMsg::LoomPick { pattern } => self.loom_sel = pattern,
                ServerMsg::Hanabi { pos, stars } => {
                    let at = self.loc(pos);
                    for code in stars {
                        self.burst(at, shared::hanabi::Star::from_code(code));
                    }
                }
                ServerMsg::HanabiBoost { who, ticks } => {
                    self.boosts.insert(who, ticks as f32 / 20.0);
                }
                ServerMsg::Ezu { id, scale, locked, lieu, x0, w, data } => ezu::receive(id, scale, locked, lieu, x0, w, &data),
                ServerMsg::EzuMarks { id, marks } => ezu::receive_marks(id, marks),
                ServerMsg::Plans { list } => pieces::recevoir(&list),
                ServerMsg::Lots { list } => shared::lots::recevoir(list),
                ServerMsg::Pieces { list } => {
                    for v in list {
                        if let Some(e) = shared::science::engin_de(v.pos).and_then(|(id, _)| self.engins.get_mut(&id)) {
                            // Sa rotation ne le change pas : elle vient avec sa pose.
                            if self.pieces.get(&v.pos).is_none_or(|w| (&w.0.chaud, &w.0.glisses, &w.0.eaux, &w.0.tas) != (&v.chaud, &v.glisses, &v.eaux, &v.tas)) {
                                e.changer();
                            }
                        }
                        self.pieces.insert(v.pos, (v, self.clock));
                    }
                }
                ServerMsg::Engin(vu) => {
                    let vieux = self.engins.remove(&vu.id);
                    self.engins.insert(vu.id, engins::Engin::neuf(*vu, self.clock, vieux));
                }
                ServerMsg::EnginPos { id, pose } => {
                    if let Some(e) = self.engins.get_mut(&id) {
                        e.pose(pose, self.clock);
                    }
                }
                ServerMsg::EnginParti { id } => {
                    self.engins.remove(&id);
                    self.pieces.retain(|p, _| shared::science::engin_de(*p).is_none_or(|e| e.0 != id));
                }
                ServerMsg::Courroies { list } => self.courroies = list,
                ServerMsg::Atelier { pos } => {
                    if self.window == WindowKind::None && !self.dead() {
                        // Une piece ou un ouvrage a la main : l'atelier reprend son dessin.
                        let tenu = self.inv.get(self.sel).copied().flatten().and_then(|s| match s.id {
                            shared::apport::OUVRAGE => shared::ateliers::connu(s.art).map(|o| (*o).clone()),
                            id if id == shared::apport::PIECE as shared::items::Id => pieces::vue(s.art).map(|v| shared::science::ouvrage::Ouvrage::de_plan(&v.plan)),
                            _ => None,
                        });
                        let p = self.loc_cell(pos);
                        self.bureau.ouvrir(p, tenu);
                        self.chat.open = false;
                    }
                }
                m @ ServerMsg::Machine(_) => self.bureau.recevoir(m),
                ServerMsg::Poste(Some(p)) => {
                    if self.bureau.ouvert && self.bureau.commun.poste.is_some() {
                        self.bureau.commun.poste = Some(p);
                    } else if self.window == WindowKind::None && !self.dead() && !self.bureau.ouvert {
                        self.bureau.ouvrir_poste(self.loc_cell(p.pos()), p);
                        self.chat.open = false;
                    }
                }
                ServerMsg::Poste(None) => {
                    if self.bureau.commun.poste.is_some() {
                        self.bureau.fermer();
                    }
                }
                ServerMsg::Ouvrages { list } => list.iter().filter_map(|o| shared::science::ouvrage::Ouvrage::lire(o)).for_each(|o| {
                    pieces::apprendre_ouvrage(o);
                }),
                ServerMsg::Ecran { pos, mots } => self.ecrans.entry(pos).or_default().recevoir(mots),
                ServerMsg::Mesures { pos, lignes, trace } => {
                    let mut m = self.mesure.take().filter(|m| m.pos == pos).unwrap_or(Mesure { pos, lignes: Vec::new(), courbe: Default::default(), quand: 0.0 });
                    m.lignes = lignes;
                    m.quand = self.clock;
                    m.courbe.push_back(trace);
                    while m.courbe.len() > 120 {
                        m.courbe.pop_front();
                    }
                    self.mesure = Some(m);
                }
                ServerMsg::Courbe { pos, lignes, periode, points } => {
                    let mut histoire = self.oscillo.take().filter(|m| m.pos == pos).map_or(Default::default(), |m| m.histoire);
                    if let Some(p) = points.first().filter(|_| periode <= 0.0) {
                        histoire.push_back(p[1]);
                    }
                    while histoire.len() > 120 {
                        histoire.pop_front();
                    }
                    self.oscillo = Some(Oscillo { pos, lignes, periode, points, histoire, quand: self.clock });
                }
                ServerMsg::Sons { pos, list } => {
                    let k = pos.map(|v| v.floor() as i32);
                    // Un coup sec ne se joue qu'une fois.
                    for s in list.iter().filter(|s| s[0] < 0.0) {
                        let d = self.oreille(pos);
                        audio::coup(self.loc(pos), audio::niveau(s[1], d));
                    }
                    let l: Vec<[f32; 2]> = list.into_iter().filter(|s| s[0] >= 0.0).collect();
                    if l.is_empty() { self.chants.remove(&k); } else { self.chants.insert(k, (pos, l, self.clock)); }
                }
                ServerMsg::VoixRelais { id, pos, gain, data } => {
                    let hidden = self.others.get(&id).is_some_and(|r| self.hidden.contains(&r.name));
                    if data.len() <= shared::voice::MAX_PACKET && !hidden {
                        let p = pos.map(|v| v.floor() as i32);
                        // Une voix par joueur et par membrane, loin des numeros des joueurs.
                        let k = 0x8000_0000 | (id.wrapping_mul(0x9E37_79B9) ^ (p[0] as u32).wrapping_mul(73_856_093) ^ (p[1] as u32).wrapping_mul(19_349_663) ^ (p[2] as u32).wrapping_mul(83_492_791)) >> 1;
                        audio::voice_feed(k, &shared::voice::decode(&data));
                        self.voix_relais.insert(k, (pos, gain, self.clock));
                    }
                }
                ServerMsg::HanabiDesigns { list } => {
                    for (k, v) in list {
                        shared::hanabi::insert(k, v);
                    }
                }
                ServerMsg::ToroState { levels, meta } => {
                    self.toro = (levels, meta);
                }
                ServerMsg::OpenBook { book, written, lectern, page, .. } => {
                    if self.window == WindowKind::None && !self.dead() {
                        let at = lectern.map(|p| self.loc_cell(p));
                        self.book = Some(livre::BookScreen::open(book, written, at, page));
                        self.sign_edit = None;
                        self.chat.open = false;
                    }
                }
                // Le carnet de route (H17) : les lignes que le serveur y a vues, dans la langue du joueur.
                ServerMsg::Carnet { pays, lignes } => {
                    if self.window == WindowKind::None && !self.dead() {
                        self.book = Some(livre::BookScreen::open(livre::carnet(pays, &lignes, langue::get()), true, None, 0));
                        self.sign_edit = None;
                        self.chat.open = false;
                    }
                }
                ServerMsg::BookTitle { key, title, author } => {
                    self.book_titles.insert(key, (title, author));
                }
                ServerMsg::ItemName { key, name } => kinchaku::set_name(key, name),
                ServerMsg::Bag { key, items } => kinchaku::set_bag(key, items),
                ServerMsg::Yoroi { id, flags, pose, off } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.stand = Some(Box::new((flags, pose, off)));
                    }
                }
                ServerMsg::Kazari { id, data } => {
                    self.kazari.insert(id, shared::kazari::Data::decode(&data));
                }
                ServerMsg::Attributes { id, mob, list } => {
                    if list.is_empty() {
                        self.attrs.remove(&(mob, id));
                    } else {
                        self.attrs.insert((mob, id), list);
                    }
                }
                ServerMsg::Waypoints { list } => self.waypoints = list,
                ServerMsg::Credits => self.credits = Some(0.0),
                ServerMsg::MobName { id, name } => match name {
                    Some(n) => {
                        self.mob_names.insert(id, n);
                    }
                    None => {
                        self.mob_names.remove(&id);
                    }
                },
                ServerMsg::PlayerJoin { id, name, platform, .. } => {
                    self.info = Some((format!("{name} est dans la partie"), 4.0));
                    // Une case de skin libre pour lui ; a defaut, il porte le skin de depart.
                    let taken: Vec<usize> = self.others.values().map(|r| r.slot).collect();
                    let slot = (skin::FIRST_REMOTE..skin::FIRST_SHELF).find(|k| !taken.contains(k)).unwrap_or(skin::DEFAULT);
                    if slot != skin::DEFAULT {
                        self.skin_out.push((slot, skin::default_skin()));
                    }
                    self.others.insert(id, Remote { name, platform, target: Vec3::ZERO, shown: Vec3::ZERO, yaw: 0.0, walk: 0.0, gear: [0; 4], trims: [0; 4], tints: [0; 4], talk: 0.0, hurt: 0.0, slot, body_yaw: 0.0, glide: Glide::new(), yaw_goal: 0.0, pitch_goal: 0.0, held: 0, off: 0, art: [0; 2], head: 0, swing: 0.0, guard: false, aim: false, charge: false, sneak: false, sleeping: false, seat: None, veiled: false, glow: false, sneak_k: 0.0, air_k: 0.0, speed: 0.0, pitch: 0.0, eating: false, eat_t: 0 });
                }
                ServerMsg::PlayerPos { id, pos, yaw, pitch } => {
                    let p = self.loc(pos);
                    if let Some(r) = self.others.get_mut(&id) {
                        // Premiere position, ou un grand saut (teleportation) : il y est aussitot.
                        let jump = r.shown == Vec3::ZERO || r.shown.distance(p) > 8.0;
                        if jump {
                            (r.shown, r.yaw, r.pitch) = (p, yaw as f32, pitch as f32);
                        }
                        r.glide.aim(p, jump);
                        (r.target, r.yaw_goal, r.pitch_goal) = (p, yaw as f32, pitch as f32);
                    }
                }
                ServerMsg::Voice { id, data } => {
                    // La voix d'un joueur proche : on la joue la ou il se trouve (sauf s'il est masque, G21).
                    let hidden = self.others.get(&id).is_some_and(|r| self.hidden.contains(&r.name));
                    if data.len() <= shared::voice::MAX_PACKET && !hidden {
                        audio::voice_feed(id, &shared::voice::decode(&data));
                        if let Some(r) = self.others.get_mut(&id) {
                            r.talk = 0.4;
                        }
                    }
                }
                ServerMsg::PlayerLeave { id } => {
                    audio::voice_drop(id);
                    if let Some(r) = self.others.remove(&id) {
                        self.info = Some((format!("{} a quitte la partie", r.name), 4.0));
                    }
                }
                ServerMsg::PlayerHide { id } => {
                    if let Some(r) = self.others.get_mut(&id) {
                        r.target = Vec3::ZERO;
                        r.shown = Vec3::ZERO;
                    }
                }
                ServerMsg::Time { time, day, echelle, court } => {
                    self.echelle = (echelle as f64).clamp(1.0, 1440.0);
                    self.horloge = (0.0, (day, time), if court { self.echelle / shared::temps::JOUR } else { 0.0 });
                    self.time = time as f32;
                    self.day = day;
                }
                ServerMsg::Bearings { spawn, terre, death, rive } => {
                    self.bearings = ((spawn, terre), death);
                    self.rive = rive;
                }
                ServerMsg::Page { carte } => self.page_atlas = carte,
                ServerMsg::Cables { portees } => self.cables = portees,
                ServerMsg::TornadeDomptee { grain } => self.tempete.domptees.push(grain),
                ServerMsg::Corde { id, joueur } => {
                    self.cordes.insert(id, joueur);
                }
                ServerMsg::Border { b } => self.border = b,
                ServerMsg::Weather { rain, thunder } => {
                    (self.rain_on, self.thunder_on) = (rain, thunder);
                }
                ServerMsg::Lightning { pos } => {
                    let d = self.loc(pos).distance(self.pos);
                    self.eclair(d);
                }
                ServerMsg::Rules { mode, rules } => {
                    if self.joined && (mode != self.mode || rules.difficulty != self.rules.difficulty) {
                        let text = if mode != self.mode {
                            format!("Mode de jeu : {}", shared::rules::mode_name(mode))
                        } else {
                            format!("Difficulté : {}", shared::rules::difficulty_name(rules.difficulty))
                        };
                        self.info = Some((text, 3.0));
                    }
                    self.mode = mode;
                    self.rules = rules;
                    // Un spectateur vole toujours ; hors creatif et spectateur, on retombe, sauf si la partie laisse voler.
                    let fly = mode == shared::rules::SPECTATOR || (self.fly && rules.may_fly(mode));
                    if fly != self.fly {
                        self.fly = fly;
                        self.net.send(ClientMsg::SetFly(fly));
                    }
                }
                ServerMsg::Chat { text, kind } => {
                    let text = redire(text);
                    // G111 : la ligne d'un autre joueur qui ne porte pas de signature n'est pas sure (la sienne l'est toujours).
                    let own = chatbox::sender(&text, kind).is_some_and(|n| shared::texte::strip(n) == self.my_name);
                    let tag = if kind == shared::proto::chat::SAY && !own { shared::shuin::NOT_SECURE } else { shared::shuin::SECURE };
                    self.receive_chat(text, kind, tag)
                }
                // G111 : la session de chat d'un joueur : on ne garde sa cle que si le service de comptes a signe le
                // jeton, a son nom, et qu'il n'a pas expire.
                ServerMsg::ChatSession { name, token } => {
                    if let Some(claims) = shared::account::service_key().and_then(|k| shared::account::verify(&token, &k, Some(shared::account::now())).ok()).filter(|c| c.name == name) {
                        self.chat_keys.insert(name, (claims.key, claims.id));
                    }
                }
                ServerMsg::PlayerChat { line, name, text, time, salt, index, sig } => {
                    use shared::shuin;
                    // ChatListener : le message du joueur lui-meme est sur ; celui d'un autre, selon sa signature.
                    let tag = if name == self.my_name {
                        shuin::SECURE
                    } else {
                        let valid = self.chat_keys.get(&name).is_some_and(|(key, id)| shuin::check(key, &shuin::body(id, key, index, time, salt, &text), &sig));
                        shuin::trust(valid, time, shuin::now_ms(), &text, &line)
                    };
                    self.receive_chat(line, shared::proto::chat::SAY, tag)
                }
                ServerMsg::Roster { name, here } => {
                    self.chat.roster.retain(|n| *n != name);
                    if here {
                        self.chat.roster.push(name);
                    }
                }
                ServerMsg::Gear { id, armor, held, off, art, head } => {
                    if let Some(r) = self.others.get_mut(&id) {
                        r.head = head;
                        r.gear = armor;
                        r.held = held;
                        r.off = off;
                        r.art = art;
                    }
                }
                ServerMsg::PlayerAct { id, act } => {
                    use shared::proto::act as a;
                    if let Some(r) = self.others.get_mut(&id) {
                        match act {
                            a::SWING => r.swing = SWING,
                            a::GUARD_UP => r.guard = true,
                            a::GUARD_DOWN => r.guard = false,
                            a::AIM => r.aim = true,
                            a::RELEASE => r.aim = false,
                            a::CHARGE => r.charge = true,
                            a::UNCHARGE => r.charge = false,
                            a::EAT => r.eating = true,
                            a::UNEAT => r.eating = false,
                            a::SNEAK => r.sneak = true,
                            a::STAND => r.sneak = false,
                            a::SLEEP => r.sleeping = true,
                            a::WAKE => r.sleeping = false,
                            a::VEIL => r.veiled = true,
                            a::UNVEIL => r.veiled = false,
                            a::GLOW => r.glow = true,
                            a::UNGLOW => r.glow = false,
                            _ => {}
                        }
                    }
                }
                ServerMsg::Inventory { inv, mut armor, cursor, craft, craft_out, offhand } => {
                    self.offhand = offhand;
                    armor.resize(4, None);
                    // Une piece de plus sur le dos : bruit d'etoffe ou de metal.
                    if self.joined && armor.iter().zip(&self.armor).any(|(new, old)| new.is_some() && new.map(|s| s.id) != old.map(|s| s.id)) {
                        let heavy = armor.iter().flatten().any(|s| items::armor(s.id).is_some_and(|a| (2..items::KAPPA_TIER).contains(&a.1)));
                        audio::play(if heavy { "coup_metal" } else { "coup_tissu" }, 0.7);
                    }
                    self.armor = armor;
                    self.inv = inv;
                    self.inv.resize(36, None);
                    self.cursor = cursor;
                    self.craft = craft;
                    self.craft_out = craft_out;
                    self.charge = if self.mode == shared::rules::CREATIVE || self.sac_libre { 0.0 } else { shared::portage::kilos(&self.inv) + shared::portage::kilos(&[self.offhand]) };
                    self.tenir_la_charge();
                }
                ServerMsg::Tas { list } => self.recevoir_les_tas(list),
                ServerMsg::Facons { list } => shared::portage::recevoir(list),
                ServerMsg::Autour { list } => self.bureau.commun.autour = list,
                ServerMsg::SacLibre { on } => self.sac_libre = on,
                ServerMsg::VraisGestes { on } => self.vrais_gestes = on,
                ServerMsg::Brancards { id } => (self.brancards, self.brancards_dit) = (id, self.clock),
                ServerMsg::Chargement { id, de, kg } => {
                    self.chargements.insert(id, (de, kg));
                    if self.brancards == Some(id) {
                        self.brancards_dit = self.clock;
                    }
                }
                ServerMsg::Window { kind, bloc, mob } => {
                    if kind != self.window {
                        audio::play(if kind == WindowKind::None { "ferme" } else { "ouvre" }, 0.6);
                    }
                    self.window = kind;
                    self.loom_sel = None;
                    self.cont.clear();
                    if kind == WindowKind::None {
                        self.bureau.oublier_les_cases();
                    } else {
                        self.trades.clear();
                        self.bureau.ouvrir_cases(kind, bloc, mob);
                        if let Some(c) = &mut self.bureau.commun.cases {
                            (c.onglet, c.recherche) = (self.creative_tab, self.creative_search.clone());
                        }
                        self.chat.open = false;
                    }
                }
                ServerMsg::Container { slots, creux } => {
                    (self.cont, self.creux) = (slots, creux);
                }
                ServerMsg::Stats { hp, hunger, air, absorb, fire, frozen } => {
                    let (hp, hunger, air) = (hp as f32, hunger as f32, air as f32);
                    (self.absorb, self.burning, self.frozen) = (absorb as f32, fire, frozen);
                    if hp < self.hp - 0.01 && self.joined {
                        self.hurt_t = 0.4;
                        audio::play("blessure", 0.9);
                        // La manette vibre, d'autant plus fort que le coup fait mal.
                        pad::rumble(pad::hurt_force(self.hp - hp), 260);
                        self.ext_event("hurt", vec![shared::script::Val::Num((self.hp - hp) as f64), shared::script::Val::Num(hp as f64)]);
                    }
                    if hunger > self.hunger + 0.4 && self.joined {
                        audio::play("mange", 0.8);
                    }
                    // G16 : les coeurs clignotent une seconde a la blessure (la vie perdue reste dessinee), une demi-seconde
                    // a la guerison (Gui.renderHearts : healthBlinkTime + 20 ou + 10).
                    if self.joined && (hp - self.hp).abs() > 0.01 {
                        if hp < self.hp {
                            self.hp_lost = if self.hp_blink > 0.0 { self.hp_lost.max(self.hp) } else { self.hp };
                            self.hp_blink = 1.0;
                        } else {
                            self.hp_lost = hp;
                            self.hp_blink = 0.5;
                        }
                    }
                    self.hp = hp;
                    self.hunger = hunger;
                    self.air = air;
                }
                ServerMsg::Effects { list } => {
                    self.effects = list.into_iter().map(|(k, a, t)| (k, a, t as f32)).collect();
                }
                ServerMsg::Teleport { pos } => {
                    self.pos = self.loc(pos);
                    self.vel = Vec3::ZERO;
                    self.rebase_if_far();
                }
                ServerMsg::Omen { pos, item, ticks } => {
                    self.omens.push((self.loc(pos), item, ticks as f32 / 20.0));
                }
                ServerMsg::DropSpawn { id, pos, vel, item, art, n } => {
                    let corps = shared::physics::Corps::de(&items::Stack { art, ..items::Stack::new(item, 1) });
                    let age = self.drops.get(&id).map_or(0.0, |d| d.age);
                    self.drops.insert(id, DropView { pos: self.loc(pos), vel: v3(vel), item, art, n, corps, age });
                }
                ServerMsg::FallingSpawn { id, pos, b, m } => {
                    self.falling.insert(id, (self.loc(pos), Vec3::ZERO, b, m));
                }
                // Un bloc pousse : sa case d'arrivee se vide le temps qu'il y glisse (deux ticks).
                ServerMsg::Slide { pos, d, b, m } => {
                    let p = self.loc_cell(pos);
                    if (0..H as i32).contains(&p[1]) {
                        let key = (p[0] >> 4, p[2] >> 4);
                        if let Some(c) = self.world.chunks.get_mut(&key) {
                            let c = Arc::make_mut(c);
                            let i = idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                            if (c.b[i], c.m[i]) == (b, m) {
                                (c.b[i], c.m[i]) = (AIR, 0);
                                self.urgent.insert(key);
                                self.slides.insert(p, (Vec3::new(d[0] as f32, d[1] as f32, d[2] as f32), b, m, self.clock));
                            }
                        }
                    }
                }
                ServerMsg::FallingRemove { id } => {
                    self.falling.remove(&id);
                }
                ServerMsg::OrbSpawn { id, pos, vel, value } => {
                    let p = self.loc(pos).as_dvec3();
                    self.orbs.insert(id, OrbView { pos: p, prev: p, vel: glam::DVec3::from(vel), value, acc: 0.0, age: 0.0 });
                }
                ServerMsg::OrbMove { id, pos, vel } => {
                    let p = self.loc(pos).as_dvec3();
                    if let Some(o) = self.orbs.get_mut(&id) {
                        (o.prev, o.pos, o.vel, o.acc) = (o.pos, p, glam::DVec3::from(vel), 0.0);
                    }
                }
                ServerMsg::OrbRemove { id } => {
                    self.orbs.remove(&id);
                }
                ServerMsg::CloudSpawn { id, pos, radius, color } => {
                    self.clouds.insert(id, CloudView { pos: self.loc(pos), radius: radius as f32, color, age: 0.0 });
                }
                ServerMsg::CloudSize { id, radius } => {
                    if let Some(c) = self.clouds.get_mut(&id) {
                        c.radius = radius as f32;
                    }
                }
                ServerMsg::CloudRemove { id } => {
                    self.clouds.remove(&id);
                }
                ServerMsg::Title { text } => self.title = Some((text, 0.0)),
                ServerMsg::Titles { kind, text, times } => {
                    use shared::proto::titles as t;
                    match kind {
                        t::TITLE => self.title = Some((text, 0.0)),
                        t::SUBTITLE => self.subtitle = Some(text),
                        t::ACTIONBAR => self.actionbar = Some((text, 0.0)),
                        t::CLEAR => self.title = None,
                        t::RESET => {
                            (self.title, self.subtitle) = (None, None);
                            self.title_times = TITLE_TIMES;
                        }
                        _ => self.title_times = times.map(|k| k as f32 / 20.0),
                    }
                }
                ServerMsg::Ping { n } => self.net.send(ClientMsg::Pong { n }),
                ServerMsg::Tab { players } => self.tab = players,
                ServerMsg::Died { message, score } => {
                    self.ext_event("death", vec![shared::script::Val::Str(message.clone())]);
                    self.died = Some((message, score));
                    (self.death_t, self.death_confirm) = (0.0, false);
                }
                ServerMsg::Sidebar { title, lines } => self.sidebar = (!title.is_empty()).then_some((title, lines)),
                ServerMsg::Sleep { bed } => {
                    self.sleep_at = bed.map(|b| self.loc(b));
                    self.sleep_t = 0.0;
                    if let Some(b) = self.sleep_at {
                        self.pos = b;
                        self.vel = Vec3::ZERO;
                    }
                }
                ServerMsg::DropRemove { id } => {
                    // Disparu tout pres de nous : on vient de le ramasser.
                    if let Some(d) = self.drops.remove(&id).filter(|d| d.pos.distance(self.pos + Vec3::Y * 0.8) < 2.2) {
                        audio::play("ramasse", 0.6);
                        self.ext_dropped(d.item);
                    }
                }
                ServerMsg::Info { text } => {
                    let text = redire(text);
                    self.ext_event("info", vec![shared::script::Val::Str(text.clone())]);
                    self.info = Some((text, 4.0));
                }
                ServerMsg::MobSpawn { id, kind, skin, pos, yaw, baby } => {
                    let (p, yaw) = (self.loc(pos), yaw as f32);
                    // Renvoye aussi quand un petit devient adulte : on garde alors ce qui est affiche.
                    let old = self.mobs.remove(&id);
                    let shown = old.as_ref().map(|m| m.shown).unwrap_or(p);
                    let trail = old.as_ref().map(|m| m.trail.clone()).unwrap_or_default();
                    let voice = 3.0 + (id % 13) as f32;
                    let state = old.as_ref().map_or(-1.0, |m| m.state);
                    let gear = old.as_ref().map_or((0, 0, [0; 3]), |m| m.gear);
                    let trims = old.as_ref().map_or([0; 4], |m| m.trims);
                    let tints = old.as_ref().map_or([0; 4], |m| m.tints);
                    let stand = old.as_ref().and_then(|m| m.stand.clone());
                    // Le lissage part de sa place : une creature immobile (un cristal reiseki) ne recevra jamais
                    // d'autre position, et ne doit pas glisser vers l'origine du monde.
                    let mut glide = Glide::new();
                    glide.aim(p, true);
                    self.mobs.insert(id, MobView { metier: 0, step_n: i32::MIN, kind, skin, target: p, shown, yaw, baby, hurt: 0.0, walk: 0.0, glide, yaw_goal: yaw, trail, voice, state, gear, trims, tints, glow: 0.0, fire: false, peek: 0.0, rock: 0.0, phase: (id % 97) as f32 * 1.37, stand, health: None });
                }
                ServerMsg::MobPos { id, pos, yaw } => {
                    let p = self.loc(pos);
                    if let Some(m) = self.mobs.get_mut(&id) {
                        let jump = m.shown.distance(p) > 6.0;
                        if jump {
                            (m.shown, m.yaw) = (p, yaw as f32);
                        }
                        m.glide.aim(p, jump);
                        (m.target, m.yaw_goal) = (p, yaw as f32);
                    }
                }
                ServerMsg::MobState { id, state, metier } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        let neuf = m.state != state as f32;
                        m.state = state as f32;
                        m.metier = metier;
                        let (e, at, yaw) = (m.skin, m.shown, m.yaw);
                        if neuf {
                            self.tsubu_faune(e, state, at, yaw);
                        }
                    }
                }
                ServerMsg::MobGear { id, hand, head, wear } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.gear = (hand, head, wear);
                    }
                }
                ServerMsg::Trims { id, mob, trims } => {
                    if mob {
                        if let Some(m) = self.mobs.get_mut(&id) {
                            m.trims = trims;
                        }
                    } else if let Some(r) = self.others.get_mut(&id) {
                        r.trims = trims;
                    }
                }
                ServerMsg::DebugInfo { reduced } => self.reduced_debug = reduced,
                ServerMsg::ExtPolicy { actions } => self.ext.borrow().io.blocked.set(!actions),
                ServerMsg::Starving { empty } => self.sat_empty = empty,
                ServerMsg::Corps { eau, .. } => self.eau_du_corps = eau as f32,
                ServerMsg::Satiety { saturation, exhaustion } => self.satiety = [saturation, exhaustion],
                ServerMsg::Saving => self.saving_t = 1.5,
                ServerMsg::Look { yaw, pitch } => (self.yaw, self.pitch) = (yaw as f32, pitch as f32),
                ServerMsg::Decor { names } => self.decor = names.into_iter().map(|(n, tab, head, below)| (n, (tab, head, below))).collect(),
                ServerMsg::BossBars { bars } => self.bars = bars,
                ServerMsg::Biomes { cells, reset } => {
                    let seed = self.graine();
                    if reset {
                        shared::gen::clear_pays(seed);
                    }
                    let mut keys = std::collections::HashSet::new();
                    for (x, z, k) in cells {
                        shared::gen::set_pays(seed, (x, z), shared::pays::Pays::du_numero(k));
                        keys.insert(((x * 4).div_euclid(16) - self.origin[0] / 16, (z * 4).div_euclid(16) - self.origin[1] / 16));
                    }
                    if reset {
                        keys.extend(self.world.chunks.keys().copied());
                    }
                    for k in keys.into_iter().filter(|k| self.world.chunks.contains_key(k)) {
                        self.dirty.insert(k);
                    }
                }
                ServerMsg::Spectate { target } => {
                    (self.possess, self.possess_player) = match target {
                        Some((true, id)) => (Some(id), None),
                        Some((false, id)) => (None, Some(id)),
                        None => (None, None),
                    };
                }
                ServerMsg::Dialog { title, lines, buttons } => self.dialog = (!title.is_empty()).then_some((title, lines, buttons)),
                ServerMsg::PostEffect { kind } => self.filter = kind,
                ServerMsg::Transfer { host, port } => self.transfer = Some(format!("{host}:{port}")),
                ServerMsg::WorldPays { pays } => self.world_seed = self.world_seed.with_pays(pays),
                ServerMsg::WorldFlat { text } => {
                    let _ = shared::sekai::set_custom(self.world_seed, &text);
                }
                ServerMsg::Seed64 { full } => {
                    // La graine entiere : celle des bruits, et celle que l'on affiche.
                    if shared::seed::fold(full as i64) == self.world_seed.n {
                        if self.seed_label.as_deref() == Some(&self.world_seed.n.to_string()) {
                            self.seed_label = Some((full as i64).to_string());
                        }
                        self.world_seed = shared::gen::Seed::new64(full as i64, self.world_seed.v).with_pays(self.world_seed.pays);
                    }
                }
                ServerMsg::PlaySound { name, pos, volume, pitch, cat, range } => {
                    let at = self.loc(pos);
                    audio::play_as(&name, at, volume, pitch, range, sound_cat(cat), String::new());
                }
                ServerMsg::StopSound { cat, name } => audio::stop((cat != 0 && cat != 255).then(|| sound_cat(cat)), (!name.is_empty()).then_some(name.as_str())),
                ServerMsg::Tints { id, mob, tints } => {
                    if mob {
                        if let Some(m) = self.mobs.get_mut(&id) {
                            m.tints = tints;
                        }
                    } else if let Some(r) = self.others.get_mut(&id) {
                        r.tints = tints;
                    }
                }
                ServerMsg::MobHurt { id } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.hurt = 0.3;
                        let at = m.shown + Vec3::Y * 0.6;
                        audio::play_at("frappe", at, 0.9);
                        sounds::speak_in(m.espece(), m.baby, m.shown, 1, self.world.water_at(m.shown + Vec3::Y * 0.5));
                        // Les coeurs sombres des degats, quand c'est nous qui frappons (a portee de bras).
                        if at.distance(self.pos) < 6.0 {
                            self.tsubu_with(|r, out| tsubu::damage(at, 4.0, r, out));
                        }
                    }
                }
                ServerMsg::Leash { id, to } => match to {
                    Some(t) => {
                        self.leashes.insert(id, t);
                    }
                    None => {
                        self.leashes.remove(&id);
                    }
                },
                ServerMsg::Beam { id, to } => match to {
                    Some(t) => {
                        self.beams.insert(id, (t, 0.0));
                    }
                    None => {
                        self.beams.remove(&id);
                    }
                },
                ServerMsg::MobRemove { id } => {
                    self.leashes.remove(&id);
                    self.mob_names.remove(&id);
                    self.kazari.remove(&id);
                    self.beams.remove(&id);
                    // Disparue juste apres un coup : c'etait son dernier cri.
                    if let Some(m) = self.mobs.remove(&id).filter(|m| m.hurt > 0.0) {
                        sounds::speak_in(m.espece(), m.baby, m.shown, 2, self.world.water_at(m.shown + Vec3::Y * 0.5));
                    }
                }
                ServerMsg::ProjSpawn { id, pos, vel, kind } if kind & 0x80 != 0 => {
                    // Une fleche ou une lance qui se plante : elle se fige, la pointe dans le bloc.
                    let (at, kind) = (self.loc(pos), kind & !shared::proto::PLANTED);
                    audio::play_at(if kind == 0 { "fleche" } else { "casse_terre" }, at, 0.8);
                    self.projs.insert(id, ProjView { pos: at, vel: v3(vel), kind, stuck: true });
                }
                ServerMsg::ProjSpawn { id, pos, vel, kind } => {
                    let at = self.loc(pos);
                    // La lance qui revient (Loyaute) : sa course est seulement mise a jour.
                    // L'Œil de Ryūjin aussi : le serveur renvoie sa course tous les deux ticks.
                    if kind == 4 || kind == 15 || kind == 16 || kind == 17 || kind == 18 || kind == 19 || kind == 20 {
                        if !self.projs.contains_key(&id) && kind == 4 {
                            audio::play_tuned("lame", Some(at), 0.6, 0.7, audio::RANGE);
                        }
                    } else if kind == 0 {
                        audio::play_at("tir", at, 0.8);
                    } else if (5..=9).contains(&kind) {
                        audio::play_tuned("tir", Some(at), 0.4, 1.4, audio::RANGE);
                    } else if kind == 10 {
                        audio::play_tuned("tir", Some(at), 0.5, 1.9, audio::RANGE);
                    } else if kind == 11 || kind == 12 {
                        // Le kazedama, la rafale du kamaitachi : un souffle.
                        audio::play_tuned("lame", Some(at), 0.6, if kind == 11 { 1.6 } else { 1.1 }, audio::RANGE);
                    } else {
                        audio::play_tuned("wanyudo", Some(at), 0.8, 1.3, 32.0);
                    }
                    self.projs.insert(id, ProjView { pos: at, vel: v3(vel), kind, stuck: false });
                }
                ServerMsg::ProjRemove { id } => {
                    self.cordes.remove(&id);
                    if let Some(p) = self.projs.remove(&id) {
                        let sound = match p.kind {
                            // Plantee, elle s'en va ramassee (ou trop vieille).
                            _ if p.stuck => if p.pos.distance(self.pos + Vec3::Y * 0.8) < 2.6 { "ramasse" } else { "" },
                            0 => "fleche",
                            5 | 9 => "casse_verre",
                            // Le crachat s'eclate sans bruit ; la rafale et la balle de la sazae-oni ont leur propre bruit.
                            10 | 11 | 12 | 15 | 16 | 17 | 18 | 19 | 20 => "",
                            _ => "casse_terre",
                        };
                        if !sound.is_empty() {
                            audio::play_at(sound, p.pos, 0.8);
                        }
                    }
                }
                ServerMsg::PlayerHurt { id, kind } => {
                    use shared::proto::blow;
                    if let Some(r) = self.others.get_mut(&id) {
                        r.hurt = 0.3;
                        let at = r.shown + Vec3::Y * 1.0;
                        audio::play_at("frappe", at, 0.9);
                        if kind == blow::CRIT {
                            // Coup critique : une gerbe d'etincelles, et un coup qui claque.
                            audio::play_tuned("frappe", Some(at), 1.0, 1.5, audio::RANGE);
                            let seed = (self.clock * 1000.0) as u32;
                            let rnd = |k: i32, n: i32| (hash(k, n, id as i32, seed) & 0xFFFF) as f32 / 65535.0;
                            for k in 0..14 {
                                let off = Vec3::new(rnd(k, 0) - 0.5, rnd(k, 1) - 0.5, rnd(k, 2) - 0.5);
                                self.particles.push(Particle { pos: at + off * 0.6, vel: off * 4.0 + Vec3::Y * (2.0 + rnd(k, 3) * 2.0), life: 0.35 + rnd(k, 4) * 0.4, tile: blocks::t::SUN, grav: 18.0, tint: None, var: 0, start: 0.0 });
                            }
                        } else if kind == blow::SWEEP {
                            audio::play_tuned("lame", Some(at), 0.8, 0.8, audio::RANGE);
                            self.tsubu_with(|_, out| tsubu::sweep(at, out));
                        }
                    }
                }
                ServerMsg::ShieldDown { secs } => {
                    self.shield_off = secs;
                }
                ServerMsg::Knock { vel } => {
                    self.vel = v3(vel);
                    self.on_ground = false;
                }
                ServerMsg::Dimension { dim, pos } => {
                    self.arrive = true;
                    // Nouveau monde, ou nouvelle origine d'affichage : on oublie tout ce qui etait charge.
                    let arrived = dim != self.dim;
                    // La Terre : le serveur nous passe d'une face a la voisine ; le regard et l'elan tournent avec la grille.
                    let mut elan = Vec3::ZERO;
                    if !arrived && shared::terre::globe(dim) {
                        elan = self.vel;
                        let avant = glam::DVec3::from(self.abs(self.pos));
                        if shared::planete::globe::piece(avant) != shared::planete::globe::piece(pos.into()) {
                            if let Some(t) = shared::planete::globe::traverser(avant, 0.0) {
                                elan = (t.m * elan.as_dvec3()).as_vec3();
                                let (y, p, penche) = t.regard(self.yaw as f64, self.pitch as f64);
                                (self.yaw, self.pitch) = (y as f32, (p as f32).clamp(-1.55, 1.55));
                                // Au bord du coeur, le haut change : la tete se redresse doucement.
                                self.penche = if penche.abs() > 0.02 { penche as f32 } else { 0.0 };
                                // Sa barque passe avec lui.
                                (self.ride_yaw, self.ride_passe) = (None, 3.0);
                            }
                        }
                    }
                    self.dim = dim;
                    self.world.planete = shared::terre::planete(dim);
                    self.set_origin(pos);
                    self.rebasing = false;
                    self.pos = self.loc(pos);
                    self.vel = elan;
                    shared::fils::jeter((std::mem::take(&mut self.world.chunks), std::mem::take(&mut self.light)));
                    self.banners.clear();
                    self.signs.clear();
                    self.tanas.clear();
                    self.spores.clear();
                    self.bushes.clear();
                    self.toros.clear();
                    self.jubakos.clear();
                    self.heads.clear();
                    self.head_anim.clear();
                    self.lids.clear();
                    self.bells.clear();
                    self.songs.clear();
                    self.fireflies.clear();
                    self.sign_edit = None;
                    self.book = None;
                    self.hinagata = None;
                    self.kumiki = None;
                    self.bureau.ferme_net();
                    self.pieces.clear();
                    // Celui qui l'emmene reste la jusqu'a la prochaine nouvelle.
                    self.engins.retain(|id, _| self.riding == Some(*id));
                    self.courroies.clear();
                    self.ecrans.clear();
                    self.mains = None;
                    self.mesure = None;
                    self.kensa = None;
                    self.shiken = None;
                    gfx.clear_meshes();
                    pages::nouveau_monde();
                    self.dirty.clear();
                    self.urgent.clear();
                    self.mesher.cancel(|_| false);
                    self.sections.clear();
                    self.since.clear();
                    self.epoch += 1;
                    self.light.clear();
                    self.mobs.clear();
                    self.drops.clear();
                    self.orbs.clear();
                    self.clouds.clear();
                    self.falling.clear();
                    self.projs.clear();
                    self.particles.clear();
                    self.boss = None;
                    self.raid = None;
                    for r in self.others.values_mut() {
                        r.target = Vec3::ZERO;
                        r.shown = Vec3::ZERO;
                    }
                    // Un monde plat pose ses couches avant que l'on demande ses contrees.
                    shared::terre::preparer(self.world_seed, dim);
                    if arrived {
                        audio::play("gong", 0.9);
                        audio::arrivee();
                        self.arrivee = Some(Arrivee::new(dim, true));
                        if !shared::portail::relie(dim) {
                            self.info = Some((format!("Vous entrez dans {}", shared::terre::nom_long(dim)), 4.0));
                        }
                    }
                }
                ServerMsg::Boss { hp, kind } => self.boss = hp.map(|h| (h as f32, kind)),
                ServerMsg::RaidBar { bar } => self.raid = bar,
                ServerMsg::MobHealth { id, hp, max } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.health = Some([hp, max]);
                    }
                }
                ServerMsg::MobFire { id, on } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.fire = on;
                    }
                }
                ServerMsg::MobGlow { id, ticks } => {
                    if let Some(m) = self.mobs.get_mut(&id) {
                        m.glow = ticks as f32 / 20.0;
                    }
                }
                ServerMsg::Steed { hp } => self.steed_hp = hp,
                ServerMsg::Ride { id } => {
                    // Descendu d'une barque : on se retrouve debout dessus.
                    if id.is_none() {
                        if let Some(m) = self.riding.and_then(|v| self.mobs.get(&v)).filter(|m| mk::is_boat(m.kind)) {
                            self.pos = m.shown + Vec3::Y * 0.6;
                            self.vel = Vec3::ZERO;
                        }
                    }
                    self.riding = id;
                    self.ride_yaw = None;
                    self.steer_sent = 0;
                    self.ride_charge = None;
                    self.steed_jumper = false;
                }
                ServerMsg::Seat { id, vehicle, seat, of } => {
                    if id == self.me {
                        self.seat = (seat, of);
                    } else if let Some(r) = self.others.get_mut(&id) {
                        r.seat = vehicle.map(|v| (v, seat, of));
                    }
                }
                ServerMsg::Pong { t, tps, mspt } => {
                    // Aller-retour mesure sur notre propre horloge ; lisse pour ne pas sautiller.
                    // On prend l'instant ou la reponse est arrivee sur le reseau, pas celui ou on la lit.
                    let arrived = self.net.pong_at.lock().ok().and_then(|a| *a).unwrap_or_else(Instant::now);
                    let now = arrived.saturating_duration_since(self.born).as_micros() as u64;
                    let ms = now.saturating_sub(t) as f32 / 1000.0;
                    self.ping_ms = if self.ping_ms == 0.0 { ms } else { self.ping_ms + (ms - self.ping_ms) * 0.3 };
                    self.server_tps = tps as f32;
                    self.server_mspt = mspt as f32;
                    if let Some(p) = self.profiling.as_mut() {
                        p.2.push((tps as f32, mspt as f32));
                    }
                    for (hist, v) in [(&mut self.tick_hist, mspt as f32), (&mut self.ping_hist, ms)] {
                        hist.push(v);
                        if hist.len() > 120 {
                            hist.remove(0);
                        }
                    }
                }
                ServerMsg::PlayerSkin { id, data } => {
                    if let Some(r) = self.others.get(&id).filter(|r| r.slot != skin::DEFAULT) {
                        if let Ok(px) = skin::decode(&data) {
                            self.skin_out.push((r.slot, px));
                        }
                    }
                }
                ServerMsg::Xp { level, progress } => {
                    if (level, progress) != (self.xp_level, self.xp_progress) {
                        self.xp_seen = self.clock;
                    }
                    (self.xp_level, self.xp_progress) = (level, progress);
                }
                ServerMsg::Trades { title, level, xp, offers } => {
                    self.trade_title = title;
                    self.trades = offers;
                    (self.trade_level, self.trade_xp) = (level, xp);
                }
                ServerMsg::Sound { pos, kind, pitch } => {
                    let at = IVec3::from(self.loc_cell(pos)).as_vec3() + Vec3::splat(0.5);
                    let c = IVec3::from(self.loc_cell(pos));
                    let (b, m) = self.world.block(c.x, c.y, c.z);
                    sounds::lieu(b, m);
                    sounds::server(kind, pitch, at);
                    if kind == shared::proto::sound::OMAMORI && at.distance(self.pos) < 3.0 {
                        self.ext_event("totem", Vec::new());
                        // L'omamori sauve : une longue secousse.
                        pad::rumble(1.0, 900);
                    }
                    if kind == shared::proto::sound::EXPLOSION {
                        self.tsubu_with(|r, out| tsubu::explosion(at, r, out));
                        pad::rumble(pad::blast_force(at.distance(self.pos)), 450);
                    }
                    // Le bonsho frappe se balance (voir `shared::bonsho::swing`).
                    if kind == shared::proto::sound::BONSHO {
                        let n = (1..=4).contains(&pitch).then(|| shared::signal::DIRS4[pitch as usize - 1]);
                        self.bells.retain(|_, b| self.clock - b.0 < 3.0);
                        self.bells.insert(self.loc_cell(pos), (self.clock, n));
                    }
                    // Un chikuonki commence une rekōdo (on voit son titre a 64 blocs), ou se tait.
                    if kind == shared::proto::sound::CHIKUONKI {
                        if pitch == 0 {
                            self.songs.remove(&pos);
                        } else if let Some(d) = shared::chikuonki::DISCS.get(pitch as usize - 1) {
                            self.songs.insert(pos, (chikuonki::tune(pitch as usize - 1), self.clock, 0));
                            if self.pos.distance(at) <= shared::chikuonki::RANGE as f32 {
                                self.info = Some((format!("En écoute : Rekōdo « {} »", d.title), 4.0));
                            }
                        }
                    }
                    // Le hake brosse : un peu de poussiere de sable ou de gravier saute ; l'objet sorti, davantage.
                    if kind == shared::proto::sound::HAKE && pitch < 4 {
                        let seed = (self.clock * 1000.0) as u32;
                        let tile = if pitch % 2 == 0 { blocks::t::SAND } else { blocks::t::GRAVEL };
                        for k in 0..if pitch < 2 { 4 } else { 10 } {
                            let rnd = |n: i32| (hash(k, n, pos[0] ^ pos[2], seed) & 0xFFFF) as f32 / 65535.0;
                            let off = Vec3::new(rnd(0) - 0.5, rnd(1) - 0.5, rnd(2) - 0.5) * 1.1;
                            self.particles.push(Particle { pos: at + off, vel: Vec3::new(off.x, 0.8, off.z), life: 0.5 + rnd(3) * 0.3, tile, grav: 1.0, tint: None, var: 0, start: 0.0 });
                        }
                    }
                    // Un yoroi-kake se brise : des eclats de bois.
                    if kind == shared::proto::sound::YOROI_KAKE && pitch == 2 {
                        for k in 0..12 {
                            let rnd = |n: i32| (hash(k, n, pos[0] ^ pos[2], pos[1] as u32) & 0xFFFF) as f32 / 65535.0;
                            let off = Vec3::new(rnd(0) * 0.6 - 0.3, rnd(1) * 1.8, rnd(2) * 0.6 - 0.3);
                            self.particles.push(Particle { pos: at + off - Vec3::Y * 0.5, vel: Vec3::new(off.x * 2.0, 1.2, off.z * 2.0), life: 0.6 + rnd(3) * 0.3, tile: blocks::t::PLANKS, grav: 1.2, tint: None, var: 0, start: 0.0 });
                        }
                    }
                    // Une jarre haniwa eclate : des eclats de terre cuite.
                    if kind == shared::proto::sound::HANIWA && pitch == 65 {
                        for k in 0..10 {
                            let rnd = |n: i32| (hash(k, n, pos[0] ^ pos[2], pos[1] as u32) & 0xFFFF) as f32 / 65535.0;
                            let off = Vec3::new(rnd(0) - 0.5, rnd(1) * 0.8 - 0.3, rnd(2) - 0.5);
                            self.particles.push(Particle { pos: at + off, vel: Vec3::new(off.x * 2.0, 1.4, off.z * 2.0), life: 0.7 + rnd(3) * 0.3, tile: blocks::t::HANIWA, grav: 1.2, tint: None, var: 0, start: 0.0 });
                        }
                    }
                    // Un kesaran se dedouble : des coeurs.
                    if kind == shared::proto::sound::KESARAN && pitch == 5 {
                        for k in 0..7 {
                            let rnd = |n: i32| (hash(k, n, pos[0] ^ pos[2], pos[1] as u32) & 0xFFFF) as f32 / 65535.0;
                            let off = Vec3::new(rnd(0) - 0.5, rnd(1) * 0.6, rnd(2) - 0.5);
                            self.particles.push(Particle { pos: at + off, vel: Vec3::new(off.x, 0.6, off.z), life: 1.0, tile: blocks::t::HEART, grav: -0.6, tint: None, var: 0, start: 0.0 });
                        }
                    }
                    // Un villageois content (niveau, echange) : des eclats verts ; fache : des nuages rouges.
                    if kind == shared::proto::sound::FOLK && matches!(pitch, 1 | 4 | 5 | 6) {
                        let seed = (self.clock * 1000.0) as u32;
                        let rnd = |k: i32, n: i32| (hash(k, n, pos[0] ^ pos[2], seed) & 0xFFFF) as f32 / 65535.0;
                        // Un petit est ne : des coeurs.
                        let (tile, n, grav) = match pitch {
                            5 => (blocks::t::EMBER, 4, -1.0),
                            6 => (blocks::t::HEART, 7, -0.6),
                            _ => (blocks::t::TALLGRASS, 7, -0.5),
                        };
                        for k in 0..n {
                            let off = Vec3::new(rnd(k, 0) - 0.5, rnd(k, 1) * 0.8, rnd(k, 2) - 0.5);
                            self.particles.push(Particle { pos: at + Vec3::Y * 1.2 + off * 0.9, vel: Vec3::new(off.x, 0.6, off.z), life: 0.8 + rnd(k, 3) * 0.5, tile, grav, tint: None, var: 0, start: 0.0 });
                        }
                    }
                }
                // Des tsubu de /particule : tirees dans l'ecart autour du lieu ; sans nombre, une seule, lancee selon l'ecart.
                ServerMsg::Particles { kind, pos, delta, speed, count } => {
                    let (tile, at, d) = (tsubu::BASE + kind as shared::items::Id, self.loc(pos), Vec3::from(delta));
                    let (life, grav) = tsubu::defaults(tile);
                    self.tsubu_with(|r, out| {
                        let mut gauss = || (r() + r() + r() - 1.5) * 1.15;
                        if count == 0 {
                            out.push(tsubu::Puff { pos: at, vel: d * speed * 20.0, life, tile, grav });
                        }
                        for _ in 0..count {
                            let off = Vec3::new(gauss() * d.x, gauss() * d.y, gauss() * d.z);
                            let vel = Vec3::new(gauss(), gauss(), gauss()) * speed * 20.0;
                            out.push(tsubu::Puff { pos: at + off, vel, life, tile, grav });
                        }
                    });
                }
                ServerMsg::ParticlesWith { kind, pos, delta, speed, count, arg } => {
                    use shared::proto::particle::{self as pt, Arg};
                    let (at, d) = (self.loc(pos), Vec3::from(delta));
                    let mut tile = tsubu::BASE + kind as shared::items::Id;
                    let (mut life, mut grav) = tsubu::defaults(tile);
                    let mut tint = Tint { from: [255; 4], to: [255; 4], size: 1.0, start: life, wait: 0.0 };
                    let mut aim = None;
                    match arg {
                        Arg::Color(c, s) => (tint.from, tint.to, tint.size) = (c, c, s),
                        Arg::Fade(a, b, s) => (tint.from, tint.to, tint.size) = (a, b, s),
                        // L'image du bloc ; la marque, grande et immobile (BlockMarker).
                        Arg::Block(b, m) => {
                            tile = blocks::tile(b, m, 2);
                            if pt::MC[kind as usize] == "block_marker" {
                                tint.size = 0.25 / 0.045;
                            }
                        }
                        Arg::Item(i) => tile = items::icon(i),
                        Arg::Toward(to, secs, c) => {
                            let secs = secs.max(0.05);
                            aim = Some((self.loc(to), secs));
                            (life, grav, tint.from, tint.to) = (secs, 0.0, c, c);
                        }
                        Arg::Delay(w) => tint.wait = w.max(0.0),
                    }
                    tint.start = life;
                    let from = self.particles.len();
                    self.tsubu_with(|r, out| {
                        let mut gauss = || (r() + r() + r() - 1.5) * 1.15;
                        if count == 0 {
                            out.push(tsubu::Puff { pos: at, vel: d * speed * 20.0, life, tile, grav });
                        }
                        for _ in 0..count {
                            let off = Vec3::new(gauss() * d.x, gauss() * d.y, gauss() * d.z);
                            let vel = Vec3::new(gauss(), gauss(), gauss()) * speed * 20.0;
                            out.push(tsubu::Puff { pos: at + off, vel, life, tile, grav });
                        }
                    });
                    for p in &mut self.particles[from..] {
                        p.tint = Some(tint);
                        // La vibration et la trainee filent droit vers leur but et s'y eteignent.
                        if let Some((to, secs)) = aim {
                            p.vel = (to - p.pos) / secs;
                        }
                    }
                }
                ServerMsg::Teams { list } => self.teams = list,
                ServerMsg::Swirls { id, mob, colors } => {
                    if colors.is_empty() {
                        self.swirls.remove(&(mob, id));
                    } else {
                        self.swirls.insert((mob, id), colors);
                    }
                }
                ServerMsg::Play { name, pos, volume } => match pos {
                    Some(p) => audio::play_at(&name, self.loc(p), volume.clamp(0.0, 2.0)),
                    None => audio::play(&name, volume.clamp(0.0, 2.0)),
                },
                m @ (ServerMsg::Mods { .. } | ServerMsg::ModPart { .. } | ServerMsg::ModMsg { .. }) => match mods::on_msg(&mut self.mods, m) {
                    Ok(replies) => {
                        for r in replies {
                            self.net.send(r);
                        }
                    }
                    Err(why) => self.lost = Some(why),
                },
                // Ne vient jamais du reseau (voir `proto`).
                ServerMsg::Encoded(_) => {}
            }
        }
    }

    /// Trop loin de l'origine d'affichage (plus de 4096 blocs) : on en demande une nouvelle.
    /// Le serveur repond en renvoyant tout ce qui nous entoure.
    fn rebase_if_far(&mut self) {
        let haut = shared::terre::cubique(self.dim) && (self.pos.y < 64.0 || self.pos.y > shared::chunk::H as f32 - 64.0);
        if !self.rebasing && self.joined && !shared::terre::planete(self.dim) && (self.pos.x.abs() > 4096.0 || self.pos.z.abs() > 4096.0 || haut) {
            self.rebasing = true;
            self.net.send(ClientMsg::Rebase);
        }
    }

    /// Place l'origine d'affichage pres de cette position du monde.
    fn set_origin(&mut self, p: [f64; 3]) {
        self.origin = [(p[0] / 1024.0).floor() as i32 * 1024, (p[2] / 1024.0).floor() as i32 * 1024];
        // Le serveur fait le meme calcul (`Client.fenetre`) : il n'envoie que les cubes de cette fenetre.
        self.fenetre = shared::cube::fenetre(shared::terre::cubique(self.dim) && !shared::terre::planete(self.dim), p[1]);
        self.toits.clear();
        // La mini-planete tient en 2 880 blocs : l'origine reste au centre, ou le shader la courbe.
        if shared::terre::planete(self.dim) {
            self.origin = [0, 0];
        }
    }

    /// La graine du monde ou se tient le joueur (celle du Japon donne celle de chaque monde : `terre::graine`).
    pub(crate) fn graine(&self) -> shared::gen::Seed {
        shared::terre::graine(self.world_seed, self.dim)
    }

    /// Position du monde -> position locale.
    fn loc(&self, p: [f64; 3]) -> Vec3 {
        Vec3::new((p[0] - self.origin[0] as f64) as f32, (p[1] - self.fenetre as f64) as f32, (p[2] - self.origin[1] as f64) as f32)
    }

    /// Lot S6 : tous les cubes que traverse la surface de cette colonne sont charges ; l'horizon peut s'y effacer.
    fn surface_la(&self, k: (i32, i32)) -> bool {
        let (Some(t), Some(c)) = (self.toits.get(&k), self.world.chunks.get(&k)) else { return false };
        let (bas, haut) = t.iter().fold((i32::MAX, i32::MIN), |(a, b), h| (a.min(*h), b.max(*h)));
        bas >= 0 && haut < H as i32 && (bas / 16..=haut / 16).all(|y| c.presents.get(y as usize) == Some(&true))
    }

    /// Ce que montre chaque aspect du sol de la Terre, vu de loin : la couleur moyenne de son bloc (celle des cartes), sous
    /// la teinte de son milieu, et sa tuile. L'eau prend la teinte d'ici, comme celle des vrais blocs tout pres.
    fn aspects_de_la_terre(&self, eau: u8, oeil: Vec3) -> Box<horizon::Aspects> {
        use shared::blocks::WATER;
        use shared::gen::Pays;
        use shared::planete::{contrees, milieu, source};
        let mut a = Box::new(horizon::Aspects { vus: [[0.0; 4]; 256], tuiles: [[0.0; 4]; 256] });
        let couleur = |b: B| ezu::color(b).map(|v| v as f32 / 255.0);
        let teinter = |c: [f32; 3], t: [u8; 3], r: [u8; 3]| std::array::from_fn::<f32, 3, _>(|k| (c[k] * (t[k] as f32 / r[k].max(1) as f32).min(2.0)).min(1.0));
        let mut caducs = [0.0f32; 256];
        let mut mettre = |k: u8, vu: [f32; 3], tuile: [f32; 3], t: blocks::Tile| {
            // Sa case dans l'atlas : les textures des pays ne s'y chargent qu'a la demande.
            a.vus[k as usize] = [vu[0], vu[1], vu[2], pages::place(t) as f32];
            a.tuiles[k as usize] = [tuile[0], tuile[1], tuile[2], 0.0];
        };
        for (k, m) in milieu::MATIERES.iter().enumerate() {
            let b = contrees::bloc(*m);
            let c = couleur(b);
            let vu = if b == WATER {
                // L'eau, telle qu'on la voit de loin au-dessus d'un fond profond : sa propre couleur (`eau_vue`), ou translucide sur
                // du sombre (`fs_trans`). Les derniers facteurs : l'ecart mesure a l'ecran avec les vrais blocs.
                let o = ezu::opacite_de_l_eau();
                let fond = [(0.3, 1.24), (0.5, 1.09), (0.62, 1.03)].map(|(f, k): (f32, f32)| (o + (1.0 - o) * f) * k);
                let p = if shared::terre::globe(self.dim) { self.abs(oeil) } else { [0.0; 3] };
                let mut t = [0.0f32; 3];
                for q in 0..9 {
                    let e = contrees::pays(source::milieu_de(p[0].floor() as i32 + (q % 3 - 1) * 24, p[2].floor() as i32 + (q / 3 - 1) * 24)).water_color();
                    t = std::array::from_fn(|k| t[k] + e[k] as f32 / 9.0);
                }
                let t = t.map(|v| v as u8);
                if eau > 1 {
                    teinter(gfx::EAU, t, Pays::Plains.water_color())
                } else {
                    let c = teinter(c, t, Pays::Plains.water_color());
                    [c[0] * fond[0], c[1] * fond[1], c[2] * fond[2]]
                }
            } else {
                c
            };
            mettre(k as u8, vu, c, blocks::tile(b, 0, 2));
        }
        // Les toits des villages.
        for (k, a) in shared::planete::bourgs::TOITS.into_iter().enumerate() {
            let b = shared::planete::bourgs::bloc_du_toit(k);
            mettre(a, couleur(b), couleur(b), blocks::tile(b, 0, 2));
        }
        for m in 0..milieu::MILIEUX as u8 {
            let p = contrees::pays(m);
            let c = couleur(blocks::GRASS);
            mettre(milieu::herbe(m), teinter(c, p.grass_color(), Pays::Plains.grass_color()), c, blocks::tile(blocks::GRASS, 0, 2));
            // La foret : le melange des feuillages de ses arbres, sous la tuile du plus repandu.
            let arbres = contrees::flore(m).foret.1;
            let (mut vu, mut total, mut nus) = ([0.0f32; 3], 0.0f32, 0.0f32);
            for (f, n) in arbres {
                let b = shared::trees::leaf(*f);
                if shared::planete::feuillage::caduc_de(b).is_some() {
                    nus += *n as f32;
                }
                let c = couleur(b);
                let c = if mesh::tint_kind(b).is_some() { teinter(c, p.foliage_color(), Pays::Plains.foliage_color()) } else { c };
                let c = shared::planete::feuillage::caduc_de(b).and_then(|c| c.ete).map_or(c, |v| [16, 8, 0].map(|d| (v >> d & 255) as f32 / 255.0));
                vu = std::array::from_fn(|k| vu[k] + c[k] * *n as f32);
                total += *n as f32;
            }
            let Some((f, _)) = arbres.iter().max_by_key(|f| f.1) else { continue };
            let b = shared::trees::leaf(*f);
            // Entre les feuilles, l'ombre des houppiers.
            mettre(milieu::foret(m), vu.map(|v| v / total * 0.86), couleur(b), blocks::tile(b, 0, 2));
            caducs[milieu::foret(m) as usize] = nus / total;
        }
        for (t, part) in a.tuiles.iter_mut().zip(caducs) {
            t[3] = part;
        }
        a
    }

    /// Le debit recu du serveur, en kbit/s, moyenne sur dix secondes.
    fn debit(&self) -> f32 {
        match (self.recus.front(), self.recus.back()) {
            (Some(a), Some(b)) if b.0 > a.0 => (b.1 - a.1) as f32 * 8.0 / 1000.0 / (b.0 - a.0),
            _ => 0.0,
        }
    }

    /// Le cap du vrai nord dans la grille, en degres : 0 dans les pays, ou le nord est vers -Z.
    fn vrai_nord(&self) -> f32 {
        if !shared::terre::globe(self.dim) {
            return 0.0;
        }
        let p = self.abs(self.pos);
        extensions::bearing(shared::planete::globe::nord(p[0], p[2]) as f32)
    }

    /// Le pas de l'annee (`planete::neige`), la ou il y a des saisons : sur la Terre, pas dans l'Astral.
    fn saison(&self) -> Option<usize> {
        (self.dim == shared::terre::GLOBE).then(|| shared::planete::neige::pas(self.ciel_terre().jd))
    }

    /// D'un pas de l'annee a l'autre, les arbres d'ici ont-ils change d'allure ?
    fn les_arbres_changent(&self, avant: Option<usize>, apres: Option<usize>) -> bool {
        use shared::planete::{feuillage::{Arbres, Chute}, globe};
        let (Some(a), Some(b)) = (avant, apres) else { return true };
        let p = self.abs(self.pos);
        let (lat, lon) = globe::latlon_de(p[0], p[2]);
        let (a, b) = (Arbres::en(lat, lon, a), Arbres::en(lat, lon, b));
        let vus = |t: Arbres| -> Vec<f32> {
            let feuilles = |y: f32| [Chute::Froid(-1.0), Chute::Froid(0.5), Chute::Froid(2.5), Chute::Soif].into_iter().flat_map(move |c| [t.feuilles(y, c).0, t.feuilles(y, c).1, t.fleurs(y, c)]).chain(t.herbe(y)).chain(t.floraisons(y).collect::<Vec<_>>());
            [0.0, 800.0, 1600.0, 2400.0].into_iter().flat_map(feuilles).collect()
        };
        a.fruits() != b.fruits() || vus(a).iter().zip(vus(b)).any(|(x, y)| (x - y).abs() > 0.01)
    }

    /// Le soleil et la lune de la Terre, en ce moment.
    fn ciel_terre(&self) -> shared::planete::astres::Ciel {
        shared::planete::astres::maintenant(self.day, self.time as f64)
    }

    /// La force de la gravite en ce point de l'affichage : 1 partout, sauf haut au-dessus de la Terre et dans ses profondeurs.
    /// Devant soi, un rebord a portee : un mur dont le dessus est au plus a `haut` metres des pieds, et la place de s'y tenir.
    fn rebord(&self, vers: Vec3, haut: f64) -> bool {
        let v = Vec3::new(vers.x, 0.0, vers.z).normalize_or_zero();
        if v == Vec3::ZERO {
            return false;
        }
        let libre = |p: Vec3| !shared::physics::overlaps(&self.world, p, 0.28, 1.5);
        let la = self.pos + v * 0.45;
        // (Et rien au-dessus de la tete.)
        !shared::physics::overlaps(&self.world, self.pos + Vec3::Y * 0.1, 0.28, 1.8) && (1..=12).map(|k| k as f32 * haut as f32 / 12.0).any(|y| libre(la + Vec3::Y * (y + 0.02)))
    }
    fn pesanteur(&self, p: glam::DVec3) -> f64 {
        shared::planete::profondeur::pesanteur(self.dim, self.abs(p.as_vec3()).into())
    }

    /// Le temps qu'il fait la ou l'on est, sur la Terre.
    fn temps_ici(&self) -> shared::planete::climat::Temps {
        let p = self.abs(self.pos);
        shared::planete::climat::temps_ici(p[0], p[1], p[2], &self.ciel_terre())
    }

    /// L'heure du jour ici : sur la Terre, celle du soleil a cette longitude.
    fn heure_ici(&self) -> f64 {
        if shared::terre::globe(self.dim) {
            horizon::Lieu::new(self.abs(self.pos).into()).heure_ici(&self.ciel_terre())
        } else {
            self.time as f64
        }
    }

    /// Position locale -> position du monde.
    /// Ce que lisent les aiguilles des hōi-ban et du wadokei.
    fn dials(&self) -> ui::Dials {
        ui::Dials { pos: self.abs(self.pos), yaw: self.yaw as f64, dim: self.dim, spawn: self.bearings.0, death: self.bearings.1, rive: self.rive, time: self.heure_ici(), t: self.clock as f64 }
    }

    pub fn abs(&self, p: Vec3) -> [f64; 3] {
        [p.x as f64 + self.origin[0] as f64, p.y as f64 + self.fenetre as f64, p.z as f64 + self.origin[1] as f64]
    }

    /// Les chikuonki qui jouent : les croches venues sonnent ; chaque seconde, une note s'echappe du chikuonki
    /// (JukeboxSongPlayer.tick) ; l'air fini, il se tait.
    fn play_songs(&mut self) {
        if self.songs.is_empty() {
            return;
        }
        let clock = self.clock;
        let mut done = Vec::new();
        let mut puffs = Vec::new();
        let (origin, fenetre) = (self.origin, self.fenetre);
        for (cell, (tune, t0, next)) in self.songs.iter_mut() {
            let at = IVec3::from([cell[0] - origin[0], cell[1] - fenetre, cell[2] - origin[1]]).as_vec3() + Vec3::splat(0.5);
            let t = clock - *t0;
            // Revenu d'une longue pause, on reprend la ou l'on en est, sans tout rejouer d'un coup.
            if (t / tune.step) as u32 > *next + 8 {
                *next = (t / tune.step) as u32;
            }
            while *next as f32 * tune.step <= t {
                for (ins, pitch, vol) in tune.notes(*next) {
                    audio::song_note(ins, pitch, at, vol, shared::chikuonki::RANGE as f32);
                }
                if *next > 0 && (*next as f32 * tune.step) as u32 != ((*next - 1) as f32 * tune.step) as u32 {
                    puffs.push((at, *next));
                }
                *next += 1;
            }
            if *next >= tune.steps() {
                done.push(*cell);
            }
        }
        for cell in done {
            self.songs.remove(&cell);
        }
        for (at, k) in puffs {
            let r = |n: u32| (hash(k as i32, n as i32, at.x as i32, at.z as u32) & 0xFFFF) as f32 / 65535.0;
            let off = Vec3::new(r(0) - 0.5, 0.0, r(1) - 0.5) * 0.4;
            self.particles.push(Particle { pos: at + Vec3::Y * 0.7 + off, vel: Vec3::new(off.x, 0.9, off.z), life: 1.4, tile: blocks::t::ONPU, grav: -0.2, tint: None, var: 0, start: 0.0 });
        }
    }

    fn loc_cell(&self, p: [i32; 3]) -> [i32; 3] {
        [p[0] - self.origin[0], p[1] - self.fenetre, p[2] - self.origin[1]]
    }

    fn abs_cell(&self, p: [i32; 3]) -> [i32; 3] {
        [p[0] + self.origin[0], p[1] + self.fenetre, p[2] + self.origin[1]]
    }

    /// Chunk du monde -> chunk local.
    fn loc_chunk(&self, cx: i32, cz: i32) -> (i32, i32) {
        (cx - self.origin[0] / 16, cz - self.origin[1] / 16)
    }

    /// Niveau (0 = I) de l'effet `kind` que porte le joueur.
    fn fx(&self, kind: u8) -> Option<u8> {
        self.effects.iter().find(|e| e.0 == kind).map(|e| e.1)
    }

    /// La cadence d'attaque sous Celerite et Fatigue de minage (voir `Effects::attack_speed`).
    fn attack_speed(&self, speed: f64) -> f64 {
        let lvl = |k| self.fx(k).map_or(0.0, |a| a as f64 + 1.0);
        // G22 : l'attribut de vitesse d'attaque s'ajoute a celle de l'arme.
        let speed = speed + self.my_attr_delta(shared::zokusei::ATTACK_SPEED) as f64;
        (speed * (1.0 + 0.1 * lvl(shared::effects::HASTE) - 0.1 * lvl(shared::effects::MINING_FATIGUE))).max(0.0)
    }

    /// Les effets comme le serveur les compte (pour les facteurs de vitesse et de minage).
    /// Est-on dans le jet d'une funki-ishi qui jaillit (sa colonne, de la pierre au sommet du jet) ?
    fn in_geyser(&self) -> bool {
        let (x, z) = (self.pos.x.floor() as i32, self.pos.z.floor() as i32);
        let feet = (self.pos.y + 0.1).floor() as i32;
        let reach = shared::kanketsu::MAX_DEPTH * 6 + 1;
        (1..=reach).any(|k| {
            let y = feet - k;
            let (b, m) = self.world.block(x, y, z);
            b == shared::kanketsu::FUNKI
                && m & shared::kanketsu::ERUPTING != 0
                && shared::kanketsu::depth([x, y, z], |p| self.world.block(p[0], p[1], p[2])).is_some_and(|h| feet < shared::kanketsu::jet_top([x, y, z], h))
        })
    }

    fn fx_all(&self) -> shared::effects::Effects {
        shared::effects::Effects { list: self.effects.iter().map(|e| shared::effects::Effect::new(e.0, e.1, e.2 as i32)).collect() }
    }

    /// Oublie ces chunks : leurs blocs, leur lumiere, leurs listes, leur maillage, leurs travaux en attente.
    /// Les bannieres, les panneaux... d'un chunk : des listes a part, pour les dessiner sans fouiller le chunk a
    /// chaque image.
    fn ranger_marques(&mut self, key: (i32, i32), marks: &[Vec<u32>; 8]) {
        let (cx, cz) = key;
        let cell = |i: &u32| {
            let i = *i as usize;
            [cx * 16 + (i % 16) as i32, (i / 256) as i32, cz * 16 + (i / 16 % 16) as i32]
        };
        let lists: [&mut HashMap<(i32, i32), Vec<[i32; 3]>>; 8] = [&mut self.banners, &mut self.signs, &mut self.tanas, &mut self.spores, &mut self.bushes, &mut self.toros, &mut self.jubakos, &mut self.heads];
        for (list, found) in lists.into_iter().zip(marks.iter()) {
            if found.is_empty() {
                list.remove(&key);
            } else {
                list.insert(key, found.iter().map(cell).collect());
            }
        }
    }

    /// Lot C5 : les marques d'une colonne de monde cubique, relevees de nouveau apres l'arrivee ou l'oubli d'un cube.
    fn relever(&mut self, key: (i32, i32)) {
        let Some(c) = self.world.chunks.get(&key) else { return };
        let marks = marques(c);
        self.ranger_marques(key, &marks);
    }

    /// Lot C5 : un cube de la colonne `key` est arrive, parti, ou son toit a change : elle et ses voisines sont a
    /// remailler, leur lumiere recalculee (elle deborde).
    fn cube_change(&mut self, (cx, cz): (i32, i32)) {
        self.a_refleter(cx, cz);
        self.calme.insert((cx, cz), self.clock);
        for dz in -1..=1 {
            for dx in -1..=1 {
                self.dirty.insert((cx + dx, cz + dz));
                self.light.remove(&(cx + dx, cz + dz));
            }
        }
    }

    fn unload_chunks(&mut self, gfx: &mut Gfx, keys: &[(i32, i32)]) {
        // n° 83 : les chunks et leur lumiere sont liberes par un fil a part, tous ensemble.
        let mut trash = Vec::with_capacity(keys.len());
        for key in keys {
            trash.push((self.world.chunks.remove(key), self.light.remove(key)));
            self.banners.remove(key);
            self.signs.remove(key);
            self.tanas.remove(key);
            self.spores.remove(key);
            self.bushes.remove(key);
            self.toros.remove(key);
            self.jubakos.remove(key);
            self.heads.remove(key);
            gfx.remove_mesh(*key);
            self.dirty.remove(key);
            self.urgent.remove(key);
            self.sections.remove(key);
            self.since.remove(key);
        }
        shared::fils::jeter(trash);
        // Une seule passe dans la file du maillage.
        if keys.len() == 1 {
            let k0 = keys[0];
            self.mesher.cancel(|k| k != k0);
        } else {
            let gone: HashSet<(i32, i32)> = keys.iter().copied().collect();
            self.mesher.cancel(|k| !gone.contains(&k));
        }
    }

    /// Sur la planete, le chunk (cx, cz) vient d'arriver ou de changer : les reflets qui en dependent sont a refaire.
    fn a_refleter(&mut self, cx: i32, cz: i32) {
        use shared::planete::mini;
        if !self.world.planete {
            return;
        }
        if mini::chunk_sur_face(cx, cz) {
            if let Some(v) = mini::refletes_par().get(&(cx, cz)) {
                self.miroirs.extend(v.iter().copied());
            }
        } else {
            self.miroirs.insert((cx, cz));
        }
    }

    /// Remplit les chunks de la bande d'air au bord des faces de ce qu'ils refletent de la face voisine (4 ms au plus
    /// par image), puis fait refaire les chunks d'a cote, leur lumiere comprise.
    fn refleter(&mut self) {
        use shared::planete::mini;
        if !self.world.planete || self.miroirs.is_empty() {
            return;
        }
        let t = Instant::now();
        let keys: Vec<(i32, i32)> = self.miroirs.iter().copied().collect();
        for key in keys {
            if t.elapsed() > Duration::from_millis(4) {
                break;
            }
            self.miroirs.remove(&key);
            let mut c = Chunk::new();
            for (k, src) in mini::reflet(key.0, key.1).into_iter().enumerate() {
                let Some((sx, sz)) = src else { continue };
                let Some(s) = self.world.chunks.get(&(sx >> 4, sz >> 4)) else { continue };
                let (lx, lz) = (k % 16, k / 16);
                let (fx, fz) = ((sx & 15) as usize, (sz & 15) as usize);
                for y in 0..H {
                    let (si, di) = (idx(fx, y, fz), idx(lx, y, lz));
                    let b = s.b[si];
                    if b != AIR {
                        c.b[di] = b;
                        c.m[di] = s.m[si];
                    }
                }
            }
            self.world.chunks.insert(key, Arc::new(c));
            for dz in -1..=1 {
                for dx in -1..=1 {
                    self.dirty.insert((key.0 + dx, key.1 + dz));
                    self.light.remove(&(key.0 + dx, key.1 + dz));
                }
            }
        }
    }

    fn block_change(&mut self, pos: [i32; 3], b: B, m: u8) {
        if b != shared::apport::PIECE {
            // (Son ecran reste : le serveur le dit quand il change, et ce bloc-ci peut arriver apres lui.)
            self.pieces.remove(&self.abs_cell(pos));
        }
        // Ce qui arrive dans la case d'un bloc qui y glissait le remplace.
        self.slides.remove(&pos);
        let key = (pos[0] >> 4, pos[2] >> 4);
        self.a_refleter(key.0, key.1);
        let Some(c) = self.world.chunks.get_mut(&key) else { return };
        let c = Arc::make_mut(c);
        if !(0..H as i32).contains(&pos[1]) {
            return;
        }
        let (lx, lz) = (pos[0] & 15, pos[2] & 15);
        let i = idx(lx as usize, pos[1] as usize, lz as usize);
        let (old, old_m) = (c.b[i], c.m[i]);
        c.b[i] = b;
        c.m[i] = m;
        // Un autre bloc a cette place : les motifs de l'ancien s'en vont avec lui, comme sur le serveur.
        if old != b {
            c.clear_art(i);
            c.text.remove(&(i as u32));
        }
        if blocks::is_banner(old) != blocks::is_banner(b) {
            let list = self.banners.entry(key).or_default();
            list.retain(|p| *p != pos);
            if blocks::is_banner(b) {
                list.push(pos);
            }
        }
        if shared::woods::is_sign(old) != shared::woods::is_sign(b) {
            let list = self.signs.entry(key).or_default();
            list.retain(|p| *p != pos);
            if shared::woods::is_sign(b) {
                list.push(pos);
            }
        }
        if shows_items(old) != shows_items(b) {
            let list = self.tanas.entry(key).or_default();
            list.retain(|p| *p != pos);
            if shows_items(b) {
                list.push(pos);
            }
        }
        if (old == blocks::HOTARUBUKURO) != (b == blocks::HOTARUBUKURO) {
            let list = self.bushes.entry(key).or_default();
            list.retain(|p| *p != pos);
            if b == blocks::HOTARUBUKURO {
                list.push(pos);
            }
        }
        if shared::dokuro::is(old) || shared::dokuro::is(b) {
            let list = self.heads.entry(key).or_default();
            list.retain(|p| *p != pos);
            if shared::dokuro::is(b) {
                list.push(pos);
            }
        }
        if shared::jubako::is(old) != shared::jubako::is(b) {
            let list = self.jubakos.entry(key).or_default();
            list.retain(|p| *p != pos);
            self.lids.remove(&pos);
            if shared::jubako::is(b) {
                list.push(pos);
            }
        }
        if (old == shared::toro::TORO) != (b == shared::toro::TORO) {
            let list = self.toros.entry(key).or_default();
            list.retain(|p| *p != pos);
            if b == shared::toro::TORO {
                list.push(pos);
            }
        }
        if (old == shared::flowers::KUSUDAMA) != (b == shared::flowers::KUSUDAMA) {
            let list = self.spores.entry(key).or_default();
            list.retain(|p| *p != pos);
            if b == shared::flowers::KUSUDAMA {
                list.push(pos);
            }
        }
        sounds::block_changed(old, b, IVec3::from(pos).as_vec3() + Vec3::splat(0.5));
        // Le chunk touche et ceux qui bordent le bloc tout de suite ; le reste suit, mais seulement si la lumiere peut
        // changer (le bloc arrete ou donne la lumiere autrement) : une pousse de ble, un fil qui s'allume sans
        // briller, un niveau d'eau ne remaillent plus les neuf chunks d'alentour.
        let light = mesh::opacite(old) != mesh::opacite(b) || blocks::emit(old, old_m) != blocks::emit(b, m);
        let done_here = self.relight_here(key, (lx, pos[1], lz), (old, old_m), light);
        for dz in -1..=1 {
            for dx in -1..=1 {
                if done_here {
                    break;
                }
                // La lumiere n'a pas pu etre tenue a jour : elle sera recalculee avec les maillages.
                if light {
                    self.light.remove(&(key.0 + dx, key.1 + dz));
                }
                let near = (dx == 0 || (dx < 0 && lx == 0) || (dx > 0 && lx == 15))
                    && (dz == 0 || (dz < 0 && lz == 0) || (dz > 0 && lz == 15));
                let k = (key.0 + dx, key.1 + dz);
                if near {
                    self.urgent.insert(k);
                } else if light {
                    self.dirty.insert(k);
                }
            }
        }
        // Un bloc qui disparait projette des eclats de sa texture.
        let center = Vec3::new(pos[0] as f32 + 0.5, pos[1] as f32 + 0.5, pos[2] as f32 + 0.5);
        if b == AIR && old != AIR && shape(old) != Shape::Fluid && center.distance(self.pos) < 32.0 {
            let seed = (self.clock * 1000.0) as u32;
            let rnd = |k: i32, n: i32| (hash(k, n, pos[0] ^ pos[2], seed) & 0xFFFF) as f32 / 65535.0;
            for k in 0..12 {
                let off = Vec3::new(rnd(k, 0) - 0.5, rnd(k, 1) - 0.5, rnd(k, 2) - 0.5);
                self.particles.push(Particle {
                    pos: center + off * 0.8,
                    vel: off * 3.0 + Vec3::Y * (1.5 + rnd(k, 3) * 2.5),
                    life: 0.4 + rnd(k, 4) * 0.5,
                    tile: blocks::tile(old, 0, 4),
                    grav: 18.0,
                    tint: None,
                    var: 0,
                    start: 0.0,
                });
            }
        }
    }

    /// Eclairage a appliquer a une entite situee en `p`.
    /// Ce qui tombe sur la colonne (x, z) : (hauteur ou ca s'arrete, 0 rien / 1 pluie / 2 neige).
    fn sky_col(&mut self, x: i32, z: i32) -> (f32, u8) {
        if let Some(&c) = self.sky_cols.get(&(x, z)) {
            return c;
        }
        // Un monde cubique dit le toit de chaque colonne, meme bien plus haut que ce qu'on a recu.
        let top = match self.toits.get(&(x >> 4, z >> 4)) {
            Some(t) => t[((z & 15) * 16 + (x & 15)) as usize].max(-1),
            None => self.world.column_top(x, z),
        };
        // Le climat se lit en coordonnees du monde (le client dessine autour de son origine).
        let [ax, _, az] = self.abs_cell([x, 0, z]);
        let kind = if shared::terre::globe(self.dim) {
            // Sur la Terre, la temperature de l'instant fait la pluie ou la neige.
            1 + shared::planete::climat::temps_ici(ax as f64, top as f64 + self.fenetre as f64, az as f64, &self.ciel_terre()).neige as u8
        } else if top < 0 {
            0
        } else {
            shared::gen::precip_at(self.graine(), ax, top + 1, az)
        };
        let c = ((top + 1) as f32, kind);
        self.sky_cols.insert((x, z), c);
        c
    }

    /// La pluie et la neige autour du joueur, comme dans Minecraft : dans un rayon de dix blocs, sur chaque
    /// colonne a ciel ouvert, des gouttes qui filent (ou des flocons qui flottent) jusqu'au premier toit.
    /// Le mur du kyokai : un voile de shimenawa, bleu au repos, rouge s'il se resserre, vert s'il s'elargit, qui ne
    /// se voit qu'a portee de vue ; des cordes claires tous les quatre blocs, qui glissent vers le haut.
    fn push_border(&self, out: &mut Vec<Vtx>, fog_end: f32) {
        let me = self.abs(self.pos);
        let b = self.border.bounds();
        let reach = (fog_end as f64).min(64.0);
        let col = match self.border.moving() {
            -1 => [255, 90, 70],
            1 => [90, 255, 120],
            _ => [80, 170, 255],
        };
        let light = [0, 0, 255, 0];
        let drift = (self.clock * 0.6).fract() * 4.0;
        // Les quatre murs : (x fixe ?, coordonnee du mur).
        for (along_x, at) in [(false, b[0]), (false, b[2]), (true, b[1]), (true, b[3])] {
            let d = if along_x { (me[2] - at).abs() } else { (me[0] - at).abs() };
            if d > reach {
                continue;
            }
            let fade = (1.0 - d / reach) as f32;
            let a = (fade * 110.0) as u8;
            // Le long du mur, a portee : de part et d'autre du joueur, sans depasser les coins.
            let (lo, hi) = if along_x { (b[0], b[2]) } else { (b[1], b[3]) };
            let m = if along_x { me[0] } else { me[2] };
            let (s0, s1) = ((m - reach).max(lo), (m + reach).min(hi));
            if s1 <= s0 {
                continue;
            }
            let mid = (s0 + s1) / 2.0;
            let half = ((s1 - s0) / 2.0) as f32;
            let y = self.pos.y;
            let at_local = |u: f64, y: f32| if along_x { self.loc([u, y as f64, at]) } else { self.loc([at, y as f64, u]) };
            let thin = 0.02;
            let size = if along_x { Vec3::new(half, 48.0, thin) } else { Vec3::new(thin, 48.0, half) };
            push_box(out, at_local(mid, y), yaw_basis(0.0), Vec3::ZERO, size, [col[0], col[1], col[2], a / 2], Tex::Flat, light);
            // Les cordes : horizontales, tous les quatre blocs, qui montent doucement.
            for k in -12..=12 {
                let ry = (y / 4.0).floor() * 4.0 + k as f32 * 4.0 + drift;
                let size = if along_x { Vec3::new(half, 0.06, thin * 2.0) } else { Vec3::new(thin * 2.0, 0.06, half) };
                push_box(out, at_local(mid, ry), yaw_basis(0.0), Vec3::ZERO, size, [255, 245, 220, a], Tex::Flat, light);
            }
        }
    }

    /// La pluie et la neige gardees sur la carte (n° 44) : des gouttes et des flocons a leur vraie taille, plus serres pres de l'oeil (au-dela
    /// de dix metres, on n'en voit plus que le voile), sur chaque colonne a ciel ouvert. Refaits seulement quand la camera change de bloc ou
    /// que les toits changent ; leur chute, le vent qui les couche, ce qu'ils font en touchant le sol et la force de l'averse sont calcules par
    /// le shader (`precipitation`).
    fn keep_weather(&mut self, gfx: &mut Gfx, eye: Vec3) {
        let (cx, cy, cz) = (eye.x.floor() as i32, eye.y.floor() as i32, eye.z.floor() as i32);
        let key = (cx, cy, cz, self.sky_cols_gen);
        if self.kept_weather == Some(key) {
            return;
        }
        self.kept_weather = Some(key);
        let r = 10;
        // Quatre hasards, d'un octet chacun.
        let hash = |x: i32, z: i32, k: i32| {
            let mut h = (x as u32).wrapping_mul(0x9E37_79B1) ^ (z as u32).wrapping_mul(0x85EB_CA77) ^ (k as u32).wrapping_mul(0xC2B2_AE3D);
            h ^= h >> 15;
            h = h.wrapping_mul(0x2C1B_3C6D);
            h ^= h >> 12;
            h = h.wrapping_mul(0x297A_2D39);
            (h ^ (h >> 15)).to_le_bytes()
        };
        let mut out = Vec::new();
        for dx in -r..=r {
            for dz in -r..=r {
                let d2 = dx * dx + dz * dz;
                if d2 > r * r {
                    continue;
                }
                let (x, z) = (cx + dx, cz + dz);
                let (floor, kind) = self.sky_col(x, z);
                if kind == 0 || floor >= eye.y + 10.0 {
                    continue;
                }
                // Une goutte touche l'eau a sa vraie hauteur.
                let (b, m) = self.world.block(x, floor as i32 - 1, z);
                let eau = b == shared::blocks::WATER;
                let creux = shared::liquide::creux(&self.world, x, floor as i32 - 1, z);
                let sol = if eau || b == BRUT { floor - 1.0 + (shared::liquide::hauteur(b, m) - creux) as f32 } else { floor };
                let l = self.light_at(Vec3::new(x as f32 + 0.5, floor.max(eye.y), z as f32 + 0.5));
                let code = if kind == 1 { gfx::RAIN } else { gfx::SNOW };
                for k in 0..if d2 <= 9 { 16 } else if d2 <= 25 { 9 } else { 5 } {
                    let [a, b, c, _] = hash(x, z, 2 * k);
                    let [u, v, ..] = hash(x, z, 2 * k + 1);
                    let coin = |p: f32, q: f32| Vtx {
                        pos: [x as f32 + u as f32 / 256.0, sol, z as f32 + v as f32 / 256.0],
                        uv: [p, q],
                        color: [255; 4],
                        light: [l[0], l[1], if eau { 255 } else { 0 }, code],
                        // Ou elle en est de sa chute, sa grosseur, et de quelle force d'averse elle est.
                        tint: [a, b, c, 255],
                    };
                    let c = [coin(0.0, 0.0), coin(1.0, 0.0), coin(1.0, 1.0), coin(0.0, 1.0)];
                    out.extend([c[0], c[1], c[2], c[0], c[2], c[3]]);
                }
            }
        }
        self.kept_weather_ver += 1;
        gfx.keep(gfx::Kept::Weather, self.kept_weather_ver, &out, &[], 0.0);
    }

    /// Un tirage de 0 a 1 pour les eclats (xorshift).
    fn spark_rand(&mut self) -> f64 {
        let mut x = self.spark_seed;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.spark_seed = x;
        (x >> 8) as f64 / (1u32 << 24) as f64
    }

    /// Une etoile eclate : ses eclats partent selon sa forme, chacun d'une de ses couleurs.
    fn burst(&mut self, at: Vec3, star: shared::hanabi::Star) {
        let rgb = |c: u32| [(c >> 16) as u8, (c >> 8) as u8, c as u8];
        let mut colors: Vec<[u8; 3]> = star.color_list().into_iter().map(rgb).collect();
        if colors.is_empty() {
            colors.push([255, 255, 255]);
        }
        let fades: Vec<[u8; 3]> = star.fade_list().into_iter().map(rgb).collect();
        let mut seed = self.spark_seed;
        let dirs = shared::hanabi::eclats(&star, || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f64 / (1u32 << 24) as f64
        });
        self.spark_seed = seed | 1;
        for d in dirs {
            if self.sparks.len() >= 6000 {
                break;
            }
            let pick = (self.spark_rand() * colors.len() as f64) as usize;
            let fade = (!fades.is_empty()).then(|| fades[((self.spark_rand() * fades.len() as f64) as usize).min(fades.len() - 1)]);
            let life = (48.0 + self.spark_rand() as f32 * 12.0) / 20.0;
            self.sparks.push(Spark { pos: at, vel: Vec3::new(d[0] as f32, d[1] as f32, d[2] as f32) * 20.0, age: 0.0, life, color: colors[pick.min(colors.len() - 1)], fade, twinkle: star.twinkle, trail: star.trail });
        }
    }

    /// Les eclats volent, freines (0,91 par tick), tombent un peu ; les traines laissent des points derriere elles ;
    /// les fusees et les robes poussees crepitent.
    fn tick_sparks(&mut self, dt: f32) {
        let k = dt * 20.0;
        let mut trail = Vec::new();
        for sp in self.sparks.iter_mut() {
            sp.vel *= 0.91f32.powf(k);
            sp.vel.y -= 0.004 * 400.0 * dt;
            sp.pos += sp.vel * dt;
            sp.age += dt;
            if sp.trail && sp.age < sp.life * 0.7 && ((sp.age * 20.0) as i32) % 2 == 0 {
                trail.push(Spark { pos: sp.pos, vel: Vec3::ZERO, age: 0.0, life: 0.4, color: sp.color, fade: sp.fade, twinkle: false, trail: false });
            }
        }
        self.sparks.retain(|s| s.age < s.life);
        for o in self.omens.iter_mut() {
            o.2 -= dt;
        }
        self.omens.retain(|o| o.2 > 0.0);
        if self.sparks.len() < 6000 {
            self.sparks.extend(trail);
        }
        // La meche des fusees en vol, et celle des fusees attachees aux robes.
        let mut fuses: Vec<Vec3> = self.projs.values().filter(|p| p.kind == 18 || p.kind == 19).map(|p| p.pos - p.vel.normalize_or_zero() * 0.3).collect();
        let me = self.me;
        let mut done = Vec::new();
        for (who, t) in self.boosts.iter_mut() {
            *t -= dt;
            if *t <= 0.0 {
                done.push(*who);
                continue;
            }
            let at = if *who == me { Some(self.pos) } else { self.others.get(who).map(|r| r.shown) };
            fuses.extend(at.map(|p| p + Vec3::Y * 0.4));
        }
        for w in done {
            self.boosts.remove(&w);
        }
        for f in fuses {
            let j = Vec3::new(self.spark_rand() as f32 - 0.5, self.spark_rand() as f32 - 0.5, self.spark_rand() as f32 - 0.5);
            self.sparks.push(Spark { pos: f, vel: j * 1.5, age: 0.0, life: 0.35, color: [255, 236, 190], fade: None, twinkle: false, trail: false });
        }
    }

    /// Fait naitre des tsubu : `f` recoit un tirage de 0 a 1 et la liste a remplir.
    fn tsubu_with(&mut self, f: impl FnOnce(&mut dyn FnMut() -> f32, &mut Vec<tsubu::Puff>)) {
        let mut seed = (self.spark_rand() * 4_294_967_000.0) as u32 | 1;
        let mut r = move || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed >> 8) as f32 / (1u32 << 24) as f32
        };
        let mut out = Vec::new();
        f(&mut r, &mut out);
        self.particles.extend(out.into_iter().map(|p| Particle { pos: p.pos, vel: p.vel, life: p.life, tile: p.tile, grav: p.grav, tint: None, var: 0, start: 0.0 }));
    }

    /// Les embruns des grandes chutes : l'air qu'elles poussent devant elles leve un nuage de gouttes, qui se voit de loin.
    fn embruns(&mut self) {
        let chunks = &self.world.chunks;
        self.pieds.retain(|k, _| chunks.contains_key(k));
        let me = self.pos;
        let l: Vec<gfx::Pied> = self.pieds.values().flatten().filter(|p| Vec3::from(p.0).distance_squared(me) < 240.0 * 240.0).copied().collect();
        // Une bouffee toutes les quatre secondes par metre de rideau, seize par seconde au plus.
        if l.is_empty() || self.spark_rand() as f32 > (l.len() as f32 / 4.0).min(16.0) * 0.05 {
            return;
        }
        let (pied, haut, large) = l[(self.spark_rand() * l.len() as f64) as usize % l.len()];
        let r: [f32; 6] = std::array::from_fn(|_| self.spark_rand() as f32);
        let force = (haut / 60.0).min(1.0).sqrt();
        let devant = Vec3::new(large[0], 0.0, large[1]).normalize_or_zero();
        let life = 3.0 + 9.0 * force * (0.3 + 0.7 * r[0]);
        let blanc = |a: f32| [246, 249, 252, a as u8];
        self.particles.push(Particle {
            pos: Vec3::from(pied) + devant * (0.5 + 7.0 * force * r[1]) + Vec3::Y * (0.3 + 3.0 * force * r[2]),
            vel: devant * (1.0 + 7.0 * force * r[3]) + Vec3::new(r[4] - 0.5, 1.5 * force, r[5] - 0.5) * 3.0,
            life,
            tile: tsubu::CLOUD,
            // (L'air chasse du bassin remonte devant la chute, et les porte parfois plus haut qu'elle.)
            grav: -2.2 * force * (0.15 + 0.85 * r[2] * r[2]),
            tint: Some(Tint { from: blanc(235.0), to: blanc(0.0), size: 3.0 + 30.0 * force * (0.3 + 0.7 * r[5]), start: life, wait: 0.0 }),
            var: 0,
            start: life,
        });
    }

    /// Les tsubu des blocs (ClientLevel.animateTick) : vingt fois par seconde, 667 cases au hasard a 16 blocs et 667
    /// a 32 ; la pluie qui eclabousse le sol autour de soi ; les tourbillons de nos effets.
    fn animate_blocks(&mut self, dt: f32) {
        if !self.joined {
            return;
        }
        self.anim_t += dt.min(0.25);
        while self.anim_t >= 0.05 {
            self.anim_t -= 0.05;
            let me = self.pos.floor().as_ivec3();
            let raining = shared::terre::jour(self.dim) && self.rain > 0.2;
            // Les colonnes de pluie : sous la pluie, la case au-dessus du plus haut bloc.
            let mut splash = Vec::new();
            if raining {
                let n = (self.rain * self.rain * 10.0) as i32;
                for _ in 0..n {
                    let (x, z) = (me.x + (self.spark_rand() * 21.0) as i32 - 10, me.z + (self.spark_rand() * 21.0) as i32 - 10);
                    let (top, kind) = self.sky_col(x, z);
                    if kind == 1 && (top - self.pos.y).abs() < 16.0 {
                        splash.push(Vec3::new(x as f32 + self.spark_rand() as f32, top + 0.05, z as f32 + self.spark_rand() as f32));
                    }
                }
            }
            self.tsubu_tempete();
            self.embruns();
            for at in splash {
                self.particles.push(Particle { pos: at, vel: Vec3::new(0.0, 1.2, 0.0), life: 0.25, tile: tsubu::SPLASH, grav: 9.0, tint: None, var: 0, start: 0.0 });
            }
            let mut seed = (self.spark_rand() * 4_294_967_000.0) as u32 | 1;
            let mut r = move || {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                (seed >> 8) as f32 / (1u32 << 24) as f32
            };
            let world = &self.world;
            let get = |x: i32, y: i32, z: i32| world.block(x, y, z);
            let rain_at = |x: i32, y: i32, z: i32| raining && y > world.column_top(x, z);
            let seed = self.graine();
            let yomi = |x: i32, z: i32| shared::gen::yomi_biome(seed, x, z) as u8;
            let (o, bas) = (self.origin, self.fenetre);
            let arbres = self.saison().map(|q| {
                let p = self.abs(self.pos);
                let (lat, lon) = shared::planete::globe::latlon_de(p[0], p[2]);
                shared::planete::feuillage::Arbres::en(lat, lon, q)
            });
            let saison = |p: IVec3, b: B| {
                use shared::planete::feuillage::{caduc, Montre};
                let (e, t) = (shared::woods::leaves_of(b)?, arbres.as_ref()?);
                let c = caduc(e);
                Some(match c.map(|c| t.montre(c, [p.x + o[0], p.y + bas, p.z + o[1]])) {
                    Some(Montre::Ramure) => (tsubu::LEAF, 0.0),
                    Some(Montre::Fleurs) => (tsubu::PETAL, 0.1),
                    Some(Montre::Feuilles(k)) if k > 0.5 => {
                        let jaune = c.is_some_and(|c| c.automne >> 8 & 255 > 0x90);
                        (if e == shared::woods::KAEDE { tsubu::MAPLE } else if jaune { tsubu::FEUILLE_JAUNE } else { tsubu::FEUILLE_ORANGE }, 0.05)
                    }
                    _ => (tsubu::LEAF, 0.002),
                })
            };
            let around = tsubu::Around { get: &get, rain_at: &rain_at, dim: self.dim, yomi: &yomi, saison: &saison };
            let mut out = Vec::new();
            let mut murmurs = Vec::new();
            let mut bubbling = Vec::new();
            let mut tombe = 0;
            for reach in [16, 32] {
                for _ in 0..667 {
                    // ClientLevel.doAnimateTick : nextInt(r) - nextInt(r) sur chaque axe, si bien que les cases proches sont
                    // tirees bien plus souvent que les lointaines.
                    let mut pick = || (r() * reach as f32) as i32 - (r() * reach as f32) as i32;
                    let d = IVec3::new(pick(), pick(), pick());
                    let p = me + d;
                    tsubu::animate(p, &around, &mut r, &mut out);
                    // G40 : le gekka bijin eclos sur la haigoke murmure, une fois sur 700 (EyeblossomBlock.animateTick).
                    if get(p.x, p.y, p.z).0 == shared::flowers::GEKKA && get(p.x, p.y - 1, p.z).0 == blocks::HAIGOKE && r() < 1.0 / 700.0 {
                        murmurs.push(p.as_vec3() + Vec3::splat(0.5));
                    }
                    // G41 : la colonne de bulles bouillonne ou tourbillonne, une fois sur 200 (BubbleColumnBlock.animateTick).
                    let (b, bm) = get(p.x, p.y, p.z);
                    tombe += (b == WATER && shared::liquide::filet(b, bm).is_some()) as i32;
                    if let Some(up) = shared::awa::column(b, bm).filter(|_| r() < 1.0 / 200.0) {
                        bubbling.push((p.as_vec3() + Vec3::splat(0.5), up));
                    }
                }
            }
            self.gronde += (tombe as f32 - self.gronde) * 0.05;
            for at in murmurs {
                crate::sounds::server(shared::proto::sound::GEKKA, 4, at);
            }
            for (at, up) in bubbling {
                crate::sounds::server(shared::proto::sound::AWA, if up { 2 } else { 3 }, at);
            }
            // Nos effets tournent autour de nous (une fois sur quinze par tick), de la couleur de l'un d'eux tire au
            // hasard (LivingEntity.tickEffects, une tsubu entity_effect par effet).
            let mut swirl = None;
            if !self.effects.is_empty() && r() < 1.0 / 15.0 {
                let k = ((r() * self.effects.len() as f32) as usize).min(self.effects.len() - 1);
                let c = shared::effects::DEFS.get(self.effects[k].0 as usize).map_or(0xFFFFFF, |d| d.color);
                swirl = Some([(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]);
                tsubu::swirl(self.pos, &mut r, &mut out);
            }
            // Les autres qui mangent : des eclats de leur aliment devant la bouche toutes les 4 ticks, passe le debut
            // (LivingEntity.triggerItemUseEffects), et le bruit.
            let mut munch = Vec::new();
            for o in self.others.values_mut() {
                if !o.eating {
                    o.eat_t = 0;
                    continue;
                }
                o.eat_t += 1;
                if o.eat_t > 6 && o.eat_t % 4 == 0 {
                    let look = Vec3::new(o.yaw.sin() * o.pitch.cos(), o.pitch.sin(), o.yaw.cos() * o.pitch.cos());
                    let mouth = o.shown + Vec3::Y * 1.45;
                    tsubu::crumbs(mouth, look, items::icon(o.held), &mut r, &mut out);
                    munch.push(mouth);
                }
            }
            for at in munch {
                audio::play_at("mange", at, 0.45);
            }
            // Ceux des autres et des creatures : une chance sur quatre par tick, quinze s'ils sont invisibles.
            let mut tinted: Vec<(usize, [u8; 4])> = swirl.map(|c| vec![(out.len() - 1, c)]).unwrap_or_default();
            let others: Vec<(Vec3, bool, Vec<u32>)> = self
                .swirls
                .iter()
                .filter_map(|((mob, id), cols)| {
                    let (at, veiled) = if *mob { (self.mobs.get(id)?.shown, false) } else { self.others.get(id).map(|o| (o.shown, o.veiled))? };
                    (at.distance(self.pos) < 48.0).then(|| (at, veiled, cols.clone()))
                })
                .collect();
            for (at, veiled, cols) in others {
                if r() * if veiled { 15.0 } else { 4.0 } < 1.0 && !cols.is_empty() {
                    let c = cols[((r() * cols.len() as f32) as usize).min(cols.len() - 1)];
                    tsubu::swirl(at, &mut r, &mut out);
                    tinted.push((out.len() - 1, [(c >> 16) as u8, (c >> 8) as u8, c as u8, 255]));
                }
            }
            let n = out.len();
            let _ = n;
            self.particles.extend(out.into_iter().enumerate().map(|(i, p)| {
                let tint = tinted.iter().find(|t| t.0 == i).map(|t| Tint { from: t.1, to: t.1, size: 1.0, start: p.life, wait: 0.0 });
                Particle { pos: p.pos, vel: p.vel, life: p.life, tile: p.tile, grav: p.grav, tint, var: 0, start: 0.0 }
            }));
        }
    }

    /// L'ambiance de la contree autour de `eye` (Parametres > Textures) : une teinte, la saturation et le contraste.
    /// Chaude et vive au desert, fraiche et douce dans la neige, verte et dense dans la jungle, terne dans les marais ;
    /// doree au crepuscule, bleutee la nuit ; sous terre, plus neutre.
    /// Les lampes-tempete que portent les joueurs, la notre d'abord, puis les plus proches : quatre au plus a l'ecran.
    /// Ni la pluie, ni le vent, ni l'eau ne les eteignent.
    fn lampes_portees(&self, oeil: Vec3) -> [[f32; 4]; 4] {
        let lampe = shared::apport::LAMPE_TEMPETE as shared::items::Id;
        let mut v: Vec<Vec3> = Vec::new();
        let tenue = |s: &Slot| s.is_some_and(|s| s.id == lampe);
        if self.inv.get(self.sel).is_some_and(tenue) || tenue(&self.offhand) {
            v.push(self.pos + Vec3::Y * 1.2);
        }
        v.extend(self.others.values().filter(|r| r.held == lampe || r.off == lampe).map(|r| r.shown + Vec3::Y * 1.2));
        v.sort_by(|a, b| a.distance(oeil).total_cmp(&b.distance(oeil)));
        std::array::from_fn(|k| v.get(k).map_or([0.0; 4], |p| [p.x, p.y, p.z, 1.0]))
    }

    /// Combien il y a de l'oreille a cette piece (m) ; accroupi devant elle, on y colle l'oreille.
    fn oreille(&self, pos: [f64; 3]) -> f32 {
        let d = (self.loc(pos) - self.pos - Vec3::Y * self.eye_h()).length();
        let visee = self.target.is_some_and(|(p, _)| self.abs_cell(p.to_array()) == pos.map(|v| v.floor() as i32));
        if self.sneaking && visee && d < 3.0 { 0.05 } else { d.max(0.3) }
    }

    /// Les haut-parleurs et les ecouteurs du monde : leurs notes et les voix qu'ils rendent.
    fn membranes(&mut self) {
        let t = self.clock;
        self.chants.retain(|_, c| t - c.2 < 1.5);
        let mut notes = Vec::new();
        for (k, (pos, l, _)) in &self.chants {
            let (d, ou) = (self.oreille(*pos), self.loc(*pos));
            for (n, s) in l.iter().enumerate() {
                notes.push(((*k, if s[0] == 0.0 { 255 } else { n as u8 }), s[0], ou, audio::niveau(s[1], d)));
            }
        }
        audio::chanter(&notes);
        for (k, (pos, gain, quand)) in &self.voix_relais {
            if t - quand > 3.0 {
                audio::voice_drop(*k);
            } else {
                // Une voix ordinaire, a un metre, fait 68 decibels.
                audio::voice_gain(*k, self.loc(*pos), audio::niveau(68.0 + gain, self.oreille(*pos)) / audio::niveau(68.0, 1.0));
            }
        }
        self.voix_relais.retain(|_, v| t - v.2 <= 3.0);
    }

    fn grade_target(&self, eye: Vec3, day: f32, dusk: f32) -> [f32; 5] {
        let mut tint = [1.0f32; 3];
        let (mut sat, mut con) = (1.0f32, 1.0f32);
        // L'Astral : les couleurs de la Terre, passees, sous une lumiere mauve.
        if shared::terre::fige(self.dim) {
            return [1.0, 0.86, 1.28, 0.5, 1.04];
        }
        if shared::terre::jour(self.dim) {
            let p = shared::gen::pays_at(self.graine(), eye.x.floor() as i32, eye.z.floor() as i32);
            let warm = (p.temperature() - 0.7).clamp(-0.9, 1.3);
            let wet = (p.downfall() - 0.4).clamp(-0.4, 0.6);
            tint = [1.0 + 0.045 * warm, 1.0 + 0.012 * wet, 1.0 - 0.06 * warm];
            sat = 1.0 + 0.07 * wet + 0.05 * warm.max(0.0) - 0.06 * (-warm).max(0.0);
            con = 1.0 + 0.04 * warm.max(0.0);
            if p.is_ocean() {
                tint = [tint[0] * 0.98, tint[1], tint[2] * 1.03];
            }
            // Marais (chaud et tres humide) : plus ternes et verdatres.
            if p.downfall() > 0.85 && p.temperature() < 0.95 {
                tint[1] *= 1.02;
                sat -= 0.1;
            }
            // Le crepuscule dore, la nuit bleutee.
            tint = [tint[0] * (1.0 + 0.06 * dusk), tint[1] * (1.0 + 0.01 * dusk), tint[2] * (1.0 - 0.05 * dusk)];
            let night = 1.0 - day;
            tint = [tint[0] * (1.0 - 0.05 * night), tint[1], tint[2] * (1.0 + 0.06 * night)];
            sat -= 0.12 * night;
            // Sous terre : le ciel ne se voit plus, l'ambiance s'efface.
            let sky = self.light_at(eye)[0] as f32 / 255.0;
            let under = 1.0 - sky;
            for c in tint.iter_mut() {
                *c = 1.0 + (*c - 1.0) * (1.0 - under);
            }
            sat = 1.0 + (sat - 1.0) * (1.0 - under) - 0.05 * under;
            con += 0.03 * under;
        } else if self.dim == shared::terre::YOMI {
            tint = [1.06, 0.97, 0.94];
            (sat, con) = (1.08, 1.06);
        } else if self.dim == shared::terre::TAKAMA {
            tint = [1.0, 0.97, 1.06];
            sat = 1.05;
        }
        [tint[0], tint[1], tint[2], sat, con]
    }

    fn light_at(&self, p: Vec3) -> [u8; 4] {
        let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
        if y < 0 || y >= H as i32 {
            return [255, 0, 0, 0];
        }
        match self.light.get(&(x >> 4, z >> 4)) {
            Some(l) => {
                let jour = |y: i32| l.get(idx((x & 15) as usize, y as usize, (z & 15) as usize));
                // (Ce qui flotte sur un petrole voit le jour d'au-dessus, et non la nuit du dedans.)
                let v = match jour(y) {
                    0 if y + 1 < H as i32 && self.world.block(x, y, z).0 == shared::liquide::BRUT => jour(y + 1),
                    v => v,
                };
                [(v >> 4) * 17, (v & 15) * 17, 0, 0]
            }
            None => [255, 0, 0, 0],
        }
    }

    /// Les bruits des grottes (l'humeur de Minecraft) : vingt fois par seconde, un bloc d'air au hasard a 8 blocs
    /// au plus ; s'il voit le ciel, l'humeur baisse un peu ; sinon elle monte d'autant plus qu'il est sombre (cinq
    /// minutes dans le noir complet). Pleine, un bruit inquietant sonne au-dela de ce bloc, et tout recommence.
    fn cave_sounds(&mut self, dt: f32, eye: Vec3) {
        if self.dim == shared::terre::TAKAMA || self.dead() {
            return;
        }
        self.cave_tick += dt.min(0.25);
        while self.cave_tick >= 0.05 {
            self.cave_tick -= 0.05;
            let mut r = || (self.spark_rand() * 17.0).floor() as i32 - 8;
            let d = IVec3::new(r(), r(), r());
            let p = eye.floor().as_ivec3() + d;
            if self.world.block(p.x, p.y, p.z).0 != AIR {
                continue;
            }
            let l = self.light_at(p.as_vec3() + Vec3::splat(0.5));
            let (sky, block) = (l[0] as f32 / 17.0, l[1] as f32 / 17.0);
            if sky > 0.0 {
                self.cave_mood -= sky / 15.0 * 0.001;
            } else {
                self.cave_mood -= (block - 1.0) / 6000.0;
            }
            if self.cave_mood >= 1.0 {
                let to = p.as_vec3() + Vec3::splat(0.5) - eye;
                let at = eye + to.normalize_or_zero() * (to.length() + 2.0);
                audio::play_tuned(sounds::mc("ambient.cave").unwrap_or("grotte_echo"), Some(at), 0.9, 0.8 + self.spark_rand() as f32 * 0.4, audio::RANGE);
                self.cave_mood = 0.0;
            }
            self.cave_mood = self.cave_mood.clamp(0.0, 1.0);
        }
    }

    /// Le son d'une image : l'oreille, les pas, les eclaboussures, la voix des creatures, l'ambiance et la musique.
    fn sound_frame(&mut self, dt: f32, eye: Vec3, right: Vec3) {
        audio::listener(eye, right);
        if !self.joined {
            return;
        }
        // Pas : un par demi-balancement, sur la matiere que l'on foule.
        let n = (self.bob / std::f32::consts::PI).floor() as i32;
        if n != self.step_n {
            self.step_n = n;
            let feet = self.world.block_at(self.pos + Vec3::Y * 0.1);
            let under = self.world.block_at(self.pos - Vec3::Y * 0.2);
            let name = if self.mouille(0.1) { "eau" } else { sounds::material(if feet == shared::blocks::SNOW { feet } else { under }).0 };
            audio::play(&format!("pas_{name}"), 0.45);
        }
        // Entree dans l'eau.
        let wet = self.mouille(0.4);
        if wet && !self.wet && self.vel.y < -1.5 {
            audio::play("plouf", (0.35 - self.vel.y * 0.06).min(1.0));
        }
        self.wet = wet;
        // Voix des autres joueurs : chacune sort de la bouche de celui qui parle.
        for (id, r) in self.others.iter_mut() {
            r.talk = (r.talk - dt).max(0.0);
            audio::voice_place(*id, Some(r.shown + Vec3::Y * 1.6));
        }
        self.membranes();
        // Creatures : chacune pousse son cri de temps en temps.
        for (id, m) in self.mobs.iter_mut().filter(|(_, m)| !shared::kazari::is(m.kind)) {
            // L'eau ne compte qu'a portee d'oreille (pas a 16 blocs, cris a 20) : le monde n'est pas lu pour les
            // milliers de creatures plus loin.
            let near = m.shown.distance_squared(eye) < 20.0 * 20.0;
            let wet = near && self.world.water_at(m.shown + Vec3::Y * 0.5);
            let n = (m.walk / std::f32::consts::PI).floor() as i32;
            let stepped = m.step_n != i32::MIN && m.step_n != n;
            m.step_n = n;
            if stepped {
                sounds::pas_bete(m.espece(), m.baby, m.shown, eye, wet);
            }
            m.voice -= dt;
            if m.voice <= 0.0 {
                m.voice = 7.0 + ((*id as f32 * 7.31 + self.clock * 3.7).sin().abs()) * 16.0;
                if m.shown.distance_squared(eye) < 20.0 * 20.0 {
                    sounds::speak_in(m.espece(), m.baby, m.shown + Vec3::Y * 0.5, 0, wet);
                }
            }
        }
        // Alentours : feu, eau et lave les plus proches, ecoutes deux fois par seconde.
        self.scan_t -= dt;
        if self.scan_t <= 0.0 {
            self.scan_t = 0.5;
            let c = eye.floor().as_ivec3();
            let mut best = [f32::MAX; 3];
            for dy in -4..=4 {
                for dz in -7..=7 {
                    for dx in -7..=7 {
                        let p = c + IVec3::new(dx, dy, dz);
                        let (b, m) = self.world.block(p.x, p.y, p.z);
                        // Les bruits des blocs, de temps en temps (le kamado qui crepite, la lave, les gouttes...).
                        sounds::anime(b, m, p.as_vec3() + Vec3::splat(0.5), &|dy| self.world.block(p.x, p.y + dy, p.z));
                        let Some(k) = sounds::emitter(b, m) else { continue };
                        best[k] = best[k].min((p.as_vec3() + Vec3::splat(0.5)).distance(eye));
                    }
                }
            }
            self.near = [(1.0 - best[0] / 6.0).max(0.0) * 0.8, (1.0 - best[1] / 8.0).max(0.0) * 0.5, (1.0 - best[2] / 8.0).max(0.0) * 0.8];
            // La contree, pour sa musique ; sous l'eau, est-on dans une mer ou une riviere ?
            let (bx, bz) = (eye.x.floor() as i32, eye.z.floor() as i32);
            let (region, sea) = match self.dim {
                d if d != shared::terre::YOMI && !shared::terre::vide(d) => {
                    let p = shared::gen::pays_at(self.graine(), bx, bz);
                    // Sous terre, dans un paysage souterrain, sa musique a lui (les biomes de grottes de Minecraft).
                    let by = eye.y.floor() as i32;
                    let (ground, _) = shared::gen::column_pays(self.graine(), bx, bz);
                    let grotte = (by < ground - 4).then(|| match shared::gen::cavern_at(self.graine(), bx, by, bz, ground) {
                        shared::gen::Cavern::Mossy => Some("grotte_luxuriante"),
                        shared::gen::Cavern::Dripstone => Some("grotte"),
                        shared::gen::Cavern::Io => Some("grotte_soufre"),
                        shared::gen::Cavern::Kurayami => Some("abime"),
                        shared::gen::Cavern::Plain => None,
                    }).flatten();
                    (Some(grotte.map_or_else(|| shared::usa::contrees::musique(p).map_or_else(|| if let Some(m) = shared::suisse::contrees::musique(p) { format!("{}/{m}", shared::suisse::contrees::theme(self.graine(), bx, bz)) } else {
                        // Les milieux de la Terre : la musique de leur famille.
                        let p = if shared::terre::globe(self.dim) { shared::gen::Pays::of_family(p.family()) } else { p };
                        format!("{p:?}").to_lowercase()
                    }, |m| format!("{}/{m}", shared::usa::contrees::theme(self.graine(), p, bx, bz))), str::to_string)), p.is_ocean() || format!("{p:?}").contains("River"))
                }
                shared::terre::YOMI => (Some(format!("{:?}", shared::gen::yomi_biome(self.graine(), bx, bz)).to_lowercase()), false),
                _ => (None, false),
            };
            audio::music_region(region);
            self.sea = sea;
        }
        let dead = self.dead();
        let under = self.underwater;
        // A ciel ouvert ou sous terre ? On regarde la lumiere du ciel qui arrive jusqu'a nous.
        let sky = self.light_at(eye)[0] as f32 / 255.0;
        let night = !(0.0..0.5).contains(&self.time);
        let surface = shared::terre::jour(self.dim) && !under;
        let high = ((eye.y - 170.0) / 60.0).clamp(0.0, 1.0);
        audio::ambience("jour", if surface && !night { sky * 0.7 } else { 0.0 });
        audio::ambience("nuit", if surface && night { sky * 0.6 } else { 0.0 });
        audio::ambience("grotte", if shared::terre::jour(self.dim) && !under { (1.0 - sky * 1.6).max(0.0) * 0.7 } else { 0.0 });
        audio::ambience("vent", if self.dim == shared::terre::TAKAMA { 0.7 } else if let Some(a) = self.tempete.air.filter(|_| !under) { ((a.force() - 4.0) / 16.0).clamp(0.0, 1.0) * sky } else if surface { high * sky * 0.8 } else { 0.0 });
        audio::ambience("yomi", if self.dim == shared::terre::YOMI { 0.8 } else { 0.0 });
        audio::ambience("sous_eau", if under { 0.8 } else { 0.0 });
        audio::ambience("feu", if under { 0.0 } else { self.near[0] });
        audio::ambience("eau", if under { 0.0 } else { self.near[1].max((self.gronde / 5.0).min(1.0) * 0.95) });
        audio::ambience("lave", self.near[2]);
        // La pluie s'entend dehors, et moins sous un toit.
        let rain = if shared::terre::jour(self.dim) && !under { self.rain * (0.35 + sky * 0.65) } else { 0.0 };
        audio::ambience("pluie", rain * 0.8);
        self.cave_sounds(dt, eye);
        audio::music(if dead {
            audio::Mood::Death
        } else if self.credits.is_some() {
            audio::Mood::Credits
        } else if self.boss.is_some() {
            audio::Mood::Boss
        } else {
            match self.dim {
                shared::terre::YOMI => audio::Mood::Yomi,
                d if shared::terre::vide(d) => audio::Mood::Sky,
                _ if under && self.sea => audio::Mood::Water,
                _ if self.mode == shared::rules::CREATIVE => audio::Mood::Creative,
                _ => audio::Mood::Day,
            }
        });
    }

    /// L'effet d'ecran : celui de `/filtre`, sinon (G30) celui de la creature par les yeux de laquelle voit le
    /// spectateur (GameRenderer.checkEntityPostEffect) : le bombyx en vert, l'araignee et la jorogumo aux yeux
    /// multiples, l'ombre aux couleurs inversees ; la touche des effets de spectateur les coupe.
    fn screen_filter(&self) -> u8 {
        if self.filter != 0 || !self.spec_fx {
            return self.filter;
        }
        match self.possess.and_then(|id| self.mobs.get(&id)).map(|m| m.kind) {
            Some(mk::BOMBYX) => 2,
            Some(mk::SPIDER | mk::JOROGUMO) => 3,
            Some(mk::SHADE) => 1,
            _ => 0,
        }
    }

    /// Passe au mode de jeu suivant, si le monde le permet.
    pub fn cycle_mode(&mut self) {
        if self.rules.hardcore {
            self.info = Some(("Mode extrême : on ne change pas de mode de jeu".to_string(), 3.0));
        } else if !self.rules.cheats {
            self.info = Some(("Ce monde n'autorise pas à changer de mode de jeu".to_string(), 3.0));
        } else {
            self.net.send(ClientMsg::SetMode((self.mode + 1) % 4));
        }
    }

    /// Passe a la difficulte suivante (verrouillee en mode extreme).
    /// Demande le carnet au serveur (l'ecran des statistiques s'ouvre).
    pub fn ask_stats(&mut self) {
        self.net.send(ClientMsg::AskStats);
    }

    /// Demande l'emaki au serveur (l'ecran des exploits s'ouvre).
    pub fn ask_emaki(&mut self) {
        self.net.send(ClientMsg::AskEmaki);
    }

    /// Le moment present, en secondes depuis l'ouverture de la partie.
    pub fn now(&self) -> f32 {
        self.born.elapsed().as_secs_f32()
    }

    /// La souris est-elle libre pour un ecran du programme (pas de fenetre de jeu, pas de tchat) ?
    pub fn free_for_screen(&self) -> bool {
        self.joined && self.window == WindowKind::None && !self.dead() && !self.typing()
    }

    /// Le curseur du menu : l'allure du temps, cran par cran ; on la demande au serveur quand on lache le curseur.
    pub fn choisir_l_echelle(&mut self, tenu: bool) {
        if let Some(c) = self.echelle_voulue.take_if(|_| !tenu) {
            self.net.send(ClientMsg::SetEchelle(c));
            // (Le curseur reste ou on l'a lache ; si le serveur refuse, sa prochaine heure le remet en place.)
            self.echelle = c as f64 / 100.0;
        }
    }

    pub fn cycle_difficulty(&mut self) {
        if !self.rules.hardcore {
            self.net.send(ClientMsg::SetDifficulty((self.rules.difficulty + 1) % 4));
        }
    }

    fn close_window(&mut self) {
        if self.window != WindowKind::None {
            audio::play("ferme", 0.6);
        }
        self.window = WindowKind::None;
        self.bureau.oublier_les_cases();
        self.net.send(ClientMsg::CloseWindow);
    }

    /// Pipette : l'objet du bloc vise passe dans la main. Deja dans la barre rapide : on choisit sa case. Dans le
    /// sac (ou en creatif) : on choisit la case qui le recevra, et le serveur l'y met.
    fn pick_block(&mut self, b: B) {
        let Some(item) = items::pick(b) else { return };
        match items::find_slot(&self.inv, item) {
            Some(k) if k < 9 => self.select(k),
            found if found.is_some() || self.mode == shared::rules::CREATIVE => {
                let slot = items::pick_slot(&self.inv, self.sel);
                self.select(slot);
                self.net.send(ClientMsg::PickItem { id: item });
            }
            _ => {}
        }
    }

    /// G16 : les infos de debogage sont-elles reduites (par la regle du monde ou par le reglage) ?
    pub(crate) fn reduced(&self) -> bool {
        self.reduced_debug || self.reduced_local
    }

    /// G21 : une ligne du chat recue : celles d'un joueur masque (ou qui le nomment, avec « noms masques ») sont
    /// jetees ; celles des joueurs attendent le delai du chat ; le narrateur les lit.
    fn receive_chat(&mut self, text: String, kind: u8, tag: u8) {
        // C16 : les extensions qui lisent le chat peuvent reecrire la ligne, ou la cacher.
        let Some(text) = self.ext_chat(text, kind) else { return };
        // G111 : « Seulement le chat signe » : les messages de joueurs non surs ne s'affichent pas.
        if self.opts.secure_only && tag == shared::shuin::NOT_SECURE {
            return;
        }
        let from = chatbox::sender(&text, kind).map(str::to_string);
        if from.as_ref().is_some_and(|n| self.hidden.contains(n)) {
            return;
        }
        if self.opts.hide_matched && self.hidden.iter().any(|n| text.contains(&format!("<{n}>"))) {
            return;
        }
        if from.is_some() && self.opts.chat_delay > 0.0 {
            self.held.push_back((text, kind, tag));
            return;
        }
        self.show_chat(text, kind, tag);
    }

    /// G111 : envoie une ligne du chat ; un message (pas une commande) part signe quand on a un compte.
    fn send_chat(&mut self, line: String) {
        let Some((secret, id)) = self.signer.filter(|_| !line.starts_with('/')) else {
            return self.net.send(ClientMsg::Chat { text: line });
        };
        let text = shared::shuin::clean(&line);
        let (time, index) = (shared::shuin::now_ms(), self.chat_index);
        let salt = u64::from_le_bytes(shared::account::random32()[..8].try_into().unwrap_or_default());
        let key = shared::account::public_of(&secret);
        let sig = shared::shuin::sign(&secret, &shared::shuin::body(&id, &key, index, time, salt, &text));
        self.chat_index = self.chat_index.wrapping_add(1);
        self.net.send(ClientMsg::SignedChat { text, time, salt, index, sig });
    }

    fn show_chat(&mut self, text: String, kind: u8, tag: u8) {
        use shared::proto::chat;
        let player = matches!(kind, chat::SAY | chat::WHISPER);
        if player {
            audio::play("clic", 0.4);
        }
        if self.opts.chat_shown == 0 || (self.opts.chat_shown == 1 && !player) {
            narrateur::chat(&text);
        }
        self.chat.push_tagged(text, kind, tag);
    }

    /// G21 : les lignes retenues sortent une a une, au rythme du delai du chat.
    fn release_chat(&mut self) {
        if self.held.is_empty() || self.clock - self.held_t < self.opts.chat_delay {
            return;
        }
        if let Some((text, kind, tag)) = self.held.pop_front() {
            self.held_t = self.clock;
            self.show_chat(text, kind, tag);
        }
    }

    /// G21 : les joueurs que montrent les interactions sociales (au plus huit, par ordre alphabetique).
    fn social_names(&self) -> Vec<String> {
        let mut names: Vec<String> = self.others.values().map(|r| r.name.clone()).filter(|n| !n.is_empty()).collect();
        names.sort();
        names.dedup();
        names.truncate(8);
        names
    }

    /// G21 : le titre, les lignes et les boutons de la boite locale.
    pub(crate) fn boite_view(&self) -> Option<(String, Vec<String>, Vec<String>)> {
        Some(match self.boite.as_ref()? {
            chatbox::Boite::Lien(url) => ("Ouvrir ce lien ?".into(), vec![url.clone(), "N'ouvrez jamais un lien d'une personne en qui vous n'avez pas confiance.".into()], self.boite_labels()),
            chatbox::Boite::Debug(page) => {
                let pages = hud::DEBUG_ENTRIES.len().div_ceil(hud::DEBUG_PAGE);
                let line = format!("Page {} sur {pages}. « Toujours » : même sans F3 ; « avec F3 » ; « jamais ».", page + 1);
                ("Options de débogage".into(), vec![line], self.boite_labels())
            }
            chatbox::Boite::Social => {
                let lines = if self.social_names().is_empty() { vec!["Personne d'autre ici.".to_string()] } else { vec!["Un joueur masqué : ni son chat ni sa voix.".to_string()] };
                ("Interactions sociales".into(), lines, self.boite_labels())
            }
            chatbox::Boite::Joueur(n) => {
                let state = if self.hidden.contains(n) { "Masqué : ni son chat ni sa voix." } else { "Visible." };
                (n.clone(), vec![state.to_string(), "Un signalement part aux gardiens du serveur, avec ses derniers messages.".to_string()], self.boite_labels())
            }
            chatbox::Boite::Signal(n) => (format!("Signaler {n}"), vec!["Pourquoi le signalez-vous ?".to_string()], self.boite_labels()),
        })
    }

    fn boite_labels(&self) -> Vec<String> {
        match &self.boite {
            Some(chatbox::Boite::Lien(_)) => vec!["Ouvrir".into(), "Copier dans le presse-papiers".into(), "Annuler".into()],
            Some(chatbox::Boite::Debug(page)) => {
                let from = *page as usize * hud::DEBUG_PAGE;
                let mut v: Vec<String> = hud::DEBUG_ENTRIES.iter().enumerate().skip(from).take(hud::DEBUG_PAGE).map(|(k, (label, _))| format!("{label} : {}", hud::DEBUG_STATES[self.debug_rules.get(k).copied().unwrap_or(0).min(2) as usize])).collect();
                v.push("Page suivante".into());
                v.push("Fermer".into());
                v
            }
            Some(chatbox::Boite::Social) => {
                let mut v: Vec<String> = self.social_names().into_iter().map(|n| if self.hidden.contains(&n) { format!("{n} (masqué)") } else { n }).collect();
                v.push("Fermer".into());
                v
            }
            Some(chatbox::Boite::Joueur(n)) => vec![if self.hidden.contains(n) { "Montrer".into() } else { "Masquer".into() }, "Signaler".into(), "Retour".into()],
            Some(chatbox::Boite::Signal(_)) => {
                let mut v: Vec<String> = shared::signalement::REASONS.iter().map(|r| r.to_string()).collect();
                v.push("Annuler".into());
                v
            }
            None => Vec::new(),
        }
    }

    fn boite_choice(&mut self, k: usize) {
        match self.boite.clone() {
            Some(chatbox::Boite::Lien(url)) => {
                match k {
                    0 => {
                        plat::open_url(&url);
                    }
                    1 => {
                        plat::copy(&url);
                    }
                    _ => {}
                }
                self.boite = None;
            }
            Some(chatbox::Boite::Debug(page)) => {
                let from = page as usize * hud::DEBUG_PAGE;
                let n = hud::DEBUG_ENTRIES.len().saturating_sub(from).min(hud::DEBUG_PAGE);
                if k < n {
                    self.debug_rules.resize(hud::DEBUG_ENTRIES.len(), 0);
                    self.debug_rules[from + k] = (self.debug_rules[from + k] + 1) % 3;
                    hud::save_debug_rules(&self.debug_rules);
                } else if k == n {
                    let pages = hud::DEBUG_ENTRIES.len().div_ceil(hud::DEBUG_PAGE) as u8;
                    self.boite = Some(chatbox::Boite::Debug((page + 1) % pages));
                } else {
                    self.boite = None;
                }
            }
            Some(chatbox::Boite::Social) => match self.social_names().get(k) {
                Some(n) => self.boite = Some(chatbox::Boite::Joueur(n.clone())),
                None => self.boite = None,
            },
            Some(chatbox::Boite::Joueur(n)) => match k {
                0 => {
                    if !self.hidden.remove(&n) {
                        self.hidden.insert(n);
                    }
                }
                1 => self.boite = Some(chatbox::Boite::Signal(n)),
                _ => self.boite = Some(chatbox::Boite::Social),
            },
            Some(chatbox::Boite::Signal(n)) => {
                if k < shared::signalement::REASONS.len() {
                    self.net.send(ClientMsg::Report { name: n, reason: k as u8 });
                    self.boite = None;
                } else {
                    self.boite = Some(chatbox::Boite::Joueur(n));
                }
            }
            None => {}
        }
    }

    /// G108 : le nom de la partie dans celui d'une archive de profilage (levelName de Minecraft) : « solo » sur ce
    /// poste, sinon l'hote du serveur, en lettres, chiffres, points et tirets.
    fn party_label(&self) -> String {
        let host = self.address.rsplit_once(':').map_or(self.address.as_str(), |h| h.0).trim_matches(['[', ']']);
        if host.is_empty() || host == "127.0.0.1" || host == "localhost" || host == "::1" {
            return "solo".into();
        }
        host.chars().map(|c| if c.is_ascii_alphanumeric() || c == '.' || c == '-' { c } else { '_' }).collect()
    }

    /// G16 : une ligne « [Débogage] » dans le chat.
    fn debug_say(&mut self, text: &str) {
        self.chat.push(format!("[Débogage] : {text}"), shared::proto::chat::INFO);
    }

    /// G16 : une combinaison F3 + touche. Vrai si la touche en fait une.
    fn f3_combo(&mut self, k: KeyCode) -> bool {
        let onoff = |b: bool| if b { "oui" } else { "non" };
        match k {
            // Remaille tous les chunks charges (LevelRenderer.allChanged).
            KeyCode::KeyA => {
                let all: Vec<(i32, i32)> = self.world.chunks.keys().copied().collect();
                self.dirty.extend(all);
                self.debug_say("rechargement de tous les chunks");
            }
            KeyCode::KeyB | KeyCode::KeyG | KeyCode::KeyC if self.reduced() => return false,
            KeyCode::KeyB => {
                self.hitboxes = !self.hitboxes;
                self.debug_say(&format!("boîtes de collision : {}", onoff(self.hitboxes)));
            }
            KeyCode::KeyG => {
                self.chunk_borders = !self.chunk_borders;
                self.debug_say(&format!("bordures des chunks : {}", onoff(self.chunk_borders)));
            }
            KeyCode::KeyC => {
                // La position et le regard, sous forme de commande (F3 + C).
                let (x, z) = (self.pos.x as f64 + self.origin[0] as f64, self.pos.z as f64 + self.origin[1] as f64);
                let line = format!("/tp {x:.2} {:.2} {z:.2} {:.1} {:.1}", self.pos.y, (-self.yaw).to_degrees(), (-self.pitch).to_degrees());
                let said = if plat::copy(&line) { "position copiée dans le presse-papiers".to_string() } else { format!("position : {line}") };
                self.debug_say(&said);
            }
            KeyCode::KeyI => {
                // Le bloc vise, sous forme de commande /poser (F3 + I).
                let Some((t, _)) = self.target.filter(|_| !self.reduced()) else { return false };
                let (b, _) = self.world.block(t.x, t.y, t.z);
                let name = shared::props::key(b).map(str::to_string).unwrap_or_else(|| b.to_string());
                let line = format!("/poser {} {} {} {name}", t.x + self.origin[0], t.y + self.fenetre, t.z + self.origin[1]);
                let said = if plat::copy(&line) { "données du bloc copiées dans le presse-papiers".to_string() } else { format!("bloc : {line}") };
                self.debug_say(&said);
            }
            KeyCode::KeyD => self.chat.log.clear(),
            KeyCode::KeyH => {
                self.adv_tips = !self.adv_tips;
                self.debug_say(&format!("infobulles avancées : {}", onoff(self.adv_tips)));
            }
            KeyCode::KeyN => {
                // Spectateur, ou retour au mode d'avant (GameModeSwitcher).
                if !self.rules.cheats || self.rules.hardcore {
                    self.debug_say("impossible de changer de mode de jeu : pas la permission");
                } else if self.mode == shared::rules::SPECTATOR {
                    self.net.send(ClientMsg::SetMode(self.prev_mode));
                } else {
                    self.prev_mode = self.mode;
                    self.net.send(ClientMsg::SetMode(shared::rules::SPECTATOR));
                }
            }
            KeyCode::KeyP => {
                self.pause_focus = !self.pause_focus;
                self.debug_say(&format!("pause quand la fenêtre perd le focus : {}", onoff(self.pause_focus)));
            }
            KeyCode::KeyQ => {
                self.debug_say("combinaisons de touches :");
                for line in [
                    "F3 + 1 / 2 / 3 = graphiques : profil, images et ticks, réseau",
                    "F3 + A = recharger les chunks",
                    "F3 + B = boîtes de collision",
                    "F3 + C = copier la position (commande /tp)",
                    "F3 + D = effacer le chat",
                    "F3 + F2 = capture panoramique",
                    "F3 + F4 = sélecteur de mode de jeu",
                    "F3 + F6 = options de l'écran F3",
                    "F3 + G = bordures des chunks",
                    "F3 + H = infobulles avancées",
                    "F3 + I = copier le bloc visé (commande /poser)",
                    "F3 + L = profilage de 10 secondes",
                    "F3 + N = spectateur, ou retour au mode d'avant",
                    "F3 + P = pause quand la fenêtre perd le focus",
                    "F3 + Q = cette aide",
                    "F3 + T = recharger les ressources",
                ] {
                    self.chat.push(line.to_string(), shared::proto::chat::INFO);
                }
            }
            KeyCode::KeyT => {
                self.reload_asked = true;
                self.debug_say("ressources rechargées");
            }
            // G30 : le selecteur de mode : F4 passe au suivant (creatif, survie, aventure, spectateur), F3 lachee le prend.
            KeyCode::F4 => {
                use shared::rules as r;
                if !self.rules.cheats || self.rules.hardcore {
                    self.debug_say("impossible de changer de mode de jeu : pas la permission");
                } else {
                    const ORDER: [u8; 4] = [r::CREATIVE, r::SURVIVAL, r::ADVENTURE, r::SPECTATOR];
                    self.mode_pick = Some(match self.mode_pick {
                        None if self.prev_mode != self.mode => self.prev_mode,
                        None => if self.mode == r::CREATIVE { r::SURVIVAL } else { r::CREATIVE },
                        Some(p) => ORDER[(ORDER.iter().position(|m| *m == p).unwrap_or(0) + 1) % 4],
                    });
                }
            }
            // G21 : les options de l'ecran F3 (DebugOptionsScreen).
            KeyCode::F6 => self.boite = Some(chatbox::Boite::Debug(0)),
            // G31 : les graphiques de l'ecran F3 (profil, images et ticks, reseau), qui l'ouvrent s'il est ferme.
            KeyCode::Digit1 | KeyCode::Digit2 | KeyCode::Digit3 => {
                let i = match k {
                    KeyCode::Digit1 => 0,
                    KeyCode::Digit2 => 1,
                    _ => 2,
                };
                self.graphs[i] = !self.graphs[i];
                self.debug = true;
                if i == 0 {
                    prof::live(self.graphs[0]);
                    self.prof_shares.clear();
                }
            }
            // G21 : dix secondes de profilage, puis le compte rendu dans un fichier (F3 + L).
            KeyCode::KeyL => {
                if self.profiling.is_none() {
                    prof::restart();
                    self.profiling = Some((0.0, Vec::with_capacity(1200), Vec::new()));
                    self.debug_say("profilage lancé pour 10 secondes");
                }
            }
            // G21 : la capture panoramique : six vues a 90 degres, interface masquee (grabPanoramixScreenshot).
            KeyCode::F2 => {
                if self.panorama.is_none() {
                    let secs = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
                    self.panorama = Some((0, format!("captures/panorama-{secs}"), self.hide_hud));
                    self.hide_hud = true;
                }
            }
            _ => return false,
        }
        true
    }

    /// G21 : un chiffre en spectateur : le premier ouvre la barre, les suivants choisissent (SpectatorGui).
    /// G34 : la page 0 propose aussi les equipes (2), la page 2 les equipes, la page 3 + k les membres de l'une.
    fn spectator_slot(&mut self, i: usize) {
        self.spec_sel = i;
        let Some(page) = self.spec_menu else {
            self.spec_menu = Some(0);
            return;
        };
        if i == 8 {
            self.spec_menu = None;
            return;
        }
        let pick = match page {
            0 => {
                match i {
                    0 => self.spec_menu = Some(1),
                    1 if !self.spec_teams().is_empty() => self.spec_menu = Some(2),
                    _ => {}
                }
                None
            }
            1 => self.spec_players().get(i).map(|p| p.0),
            2 => {
                if i < self.spec_teams().len() {
                    self.spec_menu = Some(3 + i as u8);
                }
                None
            }
            k => self.spec_teams().get(k as usize - 3).and_then(|t| t.2.get(i).map(|p| p.0)),
        };
        if let Some(id) = pick {
            self.net.send(ClientMsg::SpectatorTp(id));
            self.spec_menu = None;
        }
    }

    /// G34 : les equipes qui ont des joueurs que l'on voit (nom, nom affiche, ces joueurs par ordre alphabetique), huit
    /// au plus (TeleportToTeamMenu).
    pub(crate) fn spec_teams(&self) -> Vec<(String, String, Vec<(u32, String)>)> {
        let players = self.spec_players();
        let mut v: Vec<(String, String, Vec<(u32, String)>)> = self
            .teams
            .iter()
            .map(|(n, shown, members, _)| (n.clone(), shown.clone(), players.iter().filter(|p| members.contains(&p.1)).cloned().collect::<Vec<_>>()))
            .filter(|t| !t.2.is_empty())
            .collect();
        v.truncate(8);
        v
    }

    /// G21 : les joueurs que la barre du spectateur propose, par ordre alphabetique (huit au plus).
    pub(crate) fn spec_players(&self) -> Vec<(u32, String)> {
        let mut v: Vec<(u32, String)> = self.others.iter().filter(|(_, r)| !r.name.is_empty()).map(|(id, r)| (*id, r.name.clone())).collect();
        v.sort_by(|a, b| a.1.to_lowercase().cmp(&b.1.to_lowercase()));
        v.truncate(8);
        v
    }

    /// G16 : les barres sauvegardees du creatif (`barres.json`).
    fn bars(&mut self) -> &mut Vec<[Slot; 9]> {
        self.hotbars.get_or_insert_with(|| {
            plat::load(BARS_FILE)
                .and_then(|b| serde_json::from_slice::<Vec<[Slot; 9]>>(&b).ok())
                .filter(|v| v.len() == 9)
                .unwrap_or_else(|| vec![[None; 9]; 9])
        })
    }

    /// G24 : les barres gardees, sans les retenir en memoire si elles n'y sont pas encore.
    fn saved_bars(&self) -> Vec<[Slot; 9]> {
        self.hotbars.clone().unwrap_or_else(|| {
            plat::load(BARS_FILE)
                .and_then(|b| serde_json::from_slice::<Vec<[Slot; 9]>>(&b).ok())
                .filter(|v| v.len() == 9)
                .unwrap_or_else(|| vec![[None; 9]; 9])
        })
    }

    /// G16 : C + chiffre : la barre rapide est gardee dans la barre sauvegardee n.
    fn save_bar(&mut self, n: usize) {
        let now: [Slot; 9] = std::array::from_fn(|k| self.inv.get(k).copied().flatten());
        self.bars()[n] = now;
        if let Ok(text) = serde_json::to_vec(self.bars()) {
            let _ = plat::store(BARS_FILE, &text);
        }
        let load = self.keys.shown_for(controls::Act::LoadBar);
        self.info = Some((format!("Barre gardée (la reprendre : {load} + {})", n + 1), 3.0));
    }

    /// G16 : X + chiffre : la barre sauvegardee n remplace la barre rapide.
    fn load_bar(&mut self, n: usize) {
        let bar = self.bars()[n];
        for (k, stack) in bar.into_iter().enumerate() {
            self.net.send(ClientMsg::CreativeSlot { slot: k as u8, stack });
        }
    }

    fn select(&mut self, sel: usize) {
        if sel != self.sel {
            self.sel = sel;
            // Changer d'arme la remet en garde.
            self.since_hit = 0.0;
            // G16 : 40 ticks (fois la duree des notifications), fondu sur les 10 derniers.
            self.name_t = 2.0 * self.toast_time;
            self.net.send(ClientMsg::Select(sel as u8));
        }
    }

    /// Renvoie vrai si le joueur demande le menu de pause.
    fn handle_keys(&mut self, inp: &Input, grabbed: bool) -> bool {
        // G21 : le generique de fin : Echap le passe.
        if self.credits.is_some() {
            if inp.pressed.contains(&KeyCode::Escape) {
                self.credits = None;
            }
            return false;
        }
        self.outlines = inp.down(self.keys.key(controls::Act::Outlines));
        if self.mode != shared::rules::SPECTATOR {
            self.spec_menu = None;
        }
        // G21 : une boite locale (lien a confirmer, interactions sociales) : Echap la ferme.
        if self.boite.is_some() {
            if inp.pressed.contains(&KeyCode::Escape) {
                self.boite = None;
            }
            return false;
        }
        // Saisie du chat ouverte : le clavier lui appartient tout entier.
        if self.chat.open {
            self.chat_keys(inp);
            return false;
        }
        // Un panneau en cours d'ecriture : de meme, jusqu'a ce que le joueur ait fini.
        if let Some(ed) = self.sign_edit.as_mut() {
            if ed.keys(inp) {
                self.sign_done();
            }
            return false;
        }
        // G17 : l'ecran d'un bloc de commande.
        if let Some(sc) = self.meirei.as_mut() {
            let out = sc.keys(inp);
            self.meirei_outcome(out);
            return false;
        }
        // L'ecran d'un hinagata : le clavier va a ses champs.
        if let Some(sc) = self.hinagata.as_mut() {
            let out = sc.keys(inp);
            self.hinagata_outcome(out);
            return false;
        }
        // Le bureau de l'atelier : tout est a ses fenetres.
        if self.bureau.ouvert {
            // La touche du sac referme ce que l'on a ouvert, sauf quand on ecrit.
            let c = &self.bureau.commun;
            if (c.cases.is_some() || c.poste.is_some()) && self.bureau.fen.mem.focus == 0 && inp.pressed.contains(&self.keys.key(controls::Act::Inventory)) {
                audio::play("ferme", 0.6);
                self.bureau.fermer();
            }
            return false;
        }
        if let Some(m) = self.mains.as_mut() {
            let (pos, envois) = (m.pos, m.clavier(inp));
            match envois {
                Some(l) => l.into_iter().for_each(|bits| self.net.send(ClientMsg::Touches { pos, bits, fini: false })),
                None => self.lacher_le_clavier(),
            }
            return false;
        }
        if let Some(sc) = self.kumiki.as_mut() {
            let out = sc.keys(inp);
            self.kumiki_outcome(out);
            return false;
        }
        if let Some(sc) = self.kensa.as_mut() {
            let out = sc.keys(inp);
            self.kensa_outcome(out);
            return false;
        }
        if let Some(sc) = self.shiken.as_mut() {
            let out = sc.keys(inp);
            self.kensa_outcome(out);
            return false;
        }
        // Un livre ouvert : le clavier y ecrit, ou tourne ses pages.
        if let Some(b) = self.book.as_mut() {
            let before = b.page;
            let out = b.keys(inp);
            if b.page != before {
                livre::page_sound();
            }
            self.book_outcome(out);
            return false;
        }
        // T ouvre le chat ; « / » l'ouvre sur une commande (quelle que soit la disposition du clavier).
        if grabbed && self.window == WindowKind::None {
            if inp.text.contains('/') {
                self.chat.show("/");
                return false;
            }
            if inp.pressed.contains(&self.keys.key(controls::Act::Chat)) {
                self.chat.show("");
                return false;
            }
        }
        let mut pause = false;
        use controls::Act;
        let keys = self.keys.clone();
        // G16 : F3 tenue, une autre touche fait une combinaison (KeyboardHandler.handleDebugKeys) ; F3 relachee sans
        // combinaison ouvre ou ferme l'ecran d'informations.
        let f3 = keys.key(Act::Info);
        let mut eaten = Vec::new();
        if self.f3.is_some() {
            for k in inp.pressed.iter().filter(|k| **k != f3) {
                if self.f3_combo(*k) {
                    eaten.push(*k);
                    self.f3 = Some(true);
                }
            }
        }
        for k in inp.pressed.iter().filter(|k| !eaten.contains(k)) {
            match k {
                k if *k == f3 => self.f3 = Some(false),
                k if *k == keys.key(Act::Cinematic) => self.cinematic = !self.cinematic,
                k if *k == keys.key(Act::Social) && !self.others.is_empty() => self.boite = Some(chatbox::Boite::Social),
                k if *k == keys.key(Act::QuickActions) && grabbed => self.net.send(ClientMsg::QuickActions),
                k if *k == keys.key(Act::HideHud) => self.hide_hud = !self.hide_hud,
                k if *k == keys.key(Act::NightVision) && extensions::on(&self.opts, extensions::NIGHT) => {
                    self.night_off = !self.night_off;
                    let said = if self.night_off { "Vision nocturne : éteinte" } else { "Vision nocturne : allumée" };
                    self.actionbar = Some((said.to_string(), 0.0));
                }
                k if *k == keys.key(Act::Borders) => self.chunk_borders = !self.chunk_borders,
                k if *k == keys.key(Act::Camera) => self.cam = (self.cam + 1) % 3,
                k if *k == keys.key(Act::SpectatorFx) => self.spec_fx = !self.spec_fx,
                // Couche : Echap fait se relever plutot qu'ouvrir le menu.
                KeyCode::Escape if self.sleep_at.is_some() => self.net.send(ClientMsg::LeaveBed),
                KeyCode::Escape => {
                    if self.ext_screen_open() {
                        // La fenetre d'une extension aussi.
                        self.close_ext_screens();
                    } else if self.mods.as_ref().is_some_and(|m| m.screen_open()) {
                        // La fenetre d'un mod se ferme comme celles du jeu.
                        if let Some(m) = self.mods.as_mut() {
                            m.close_screens();
                        }
                    } else if self.window != WindowKind::None {
                        self.close_window();
                    } else {
                        pause = true;
                    }
                }
                k if *k == keys.key(Act::Inventory) => {
                    if self.window != WindowKind::None {
                        self.close_window();
                    } else if grabbed {
                        self.net.send(ClientMsg::OpenInventory);
                    }
                }
                k if *k == keys.key(Act::Drop) && grabbed && !self.ext_locked(shared::proto::SlotRef::Inv(self.sel as u8)) => self.net.send(ClientMsg::DropItem { all: inp.down(KeyCode::ControlLeft) }),
                // F : les deux mains echangent ce qu'elles tiennent.
                k if *k == keys.key(Act::SwapHands) && grabbed && self.mode != shared::rules::SPECTATOR && !self.ext_locked(shared::proto::SlotRef::Inv(self.sel as u8)) && !self.ext_locked(shared::proto::SlotRef::Offhand) => self.net.send(ClientMsg::SwapHands),
                KeyCode::Enter | KeyCode::NumpadEnter if self.dead() => self.net.send(ClientMsg::Respawn),
                k if grabbed => {
                    if let Some(i) = keys.slot_of(*k).filter(|_| self.mode == shared::rules::SPECTATOR) {
                        self.spectator_slot(i);
                    } else if let Some(i) = keys.slot_of(*k) {
                        // G16 : en creatif, C + chiffre garde la barre rapide, X + chiffre la recharge (HotbarManager).
                        let creative = self.mode == shared::rules::CREATIVE;
                        if creative && inp.down(keys.key(Act::SaveBar)) {
                            self.save_bar(i);
                        } else if creative && inp.down(keys.key(Act::LoadBar)) {
                            self.load_bar(i);
                        } else {
                            self.select(i);
                        }
                    }
                }
                _ => {}
            }
        }
        // F3 relachee : l'ecran d'informations s'ouvre ou se ferme, sauf si elle a servi a une combinaison.
        if let Some(used) = self.f3 {
            if !inp.down(f3) {
                if !used {
                    self.debug = !self.debug;
                }
                self.f3 = None;
                // G30 : le mode choisi dans le selecteur s'applique quand F3 est lachee.
                if let Some(m) = self.mode_pick.take() {
                    if m != self.mode {
                        self.prev_mode = self.mode;
                        self.net.send(ClientMsg::SetMode(m));
                    }
                }
            }
        }
        pause
    }

    /// Les reperes du kekkai et de l'akari : en creatif, l'un d'eux en main, a chaque tick 667 cases tirees a 16
    /// blocs et 667 a 32 ; chaque kekkai ou akari trouve se montre 80 ticks.
    fn marker_tick(&mut self, dt: f32, held: Option<shared::items::Id>, eye: Vec3) {
        use shared::kekkai as kk;
        for m in self.markers.values_mut() {
            m.2 -= dt;
        }
        self.markers.retain(|_, m| m.2 > 0.0);
        let Some(_) = held.and_then(kk::marker_of).filter(|_| self.mode == shared::rules::CREATIVE) else {
            self.marker_due = 0.0;
            return;
        };
        self.marker_due += dt * 20.0;
        let center = eye.floor().as_ivec3();
        while self.marker_due >= 1.0 {
            self.marker_due -= 1.0;
            for _ in 0..kk::SAMPLES {
                for radius in [kk::NEAR, kk::FAR] {
                    let r: [i32; 6] = std::array::from_fn(|_| {
                        self.marker_rng = self.marker_rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
                        ((self.marker_rng >> 33) % radius as u64) as i32
                    });
                    let p = center + IVec3::from(kk::offset(r));
                    let (b, m) = self.world.block(p.x, p.y, p.z);
                    if kk::is(b) {
                        self.markers.insert(p, (b, m, kk::MARKER_TICKS as f32 / 20.0));
                    }
                }
            }
        }
    }

    /// G20 : la valeur d'un attribut, la sienne (`mob` faux, `id` = soi) ou celle d'une creature, `base` sans ecart.
    fn attr(&self, mob: bool, id: u32, a: usize, base: f64) -> f64 {
        self.attrs.get(&(mob, id)).and_then(|l| l.iter().find(|(k, _)| *k as usize == a)).map_or(base, |(_, v)| *v)
    }

    /// Ce que son attribut change a une valeur du jeu : le rapport a la valeur de base de Minecraft.
    fn my_attr_k(&self, a: usize) -> f32 {
        let base = shared::zokusei::player_base(a);
        if base == 0.0 {
            return 1.0;
        }
        (self.attr(false, self.me, a, base) / base) as f32
    }

    /// G27 : la taille d'un joueur (attribut `scale`) : son corps, ses yeux, sa boite et son ombre grandissent avec.
    /// G49 : la case de la peau d'une tete de joueur a profil (`art`) : la notre, celle d'un joueur present de ce
    /// nom, sinon celle par defaut ; None sans profil.
    fn head_slot(&self, art: u64) -> Option<usize> {
        use shared::dokuro::profile_key;
        (art != 0).then(|| if profile_key(&self.my_name) == art { skin::OWN } else { self.others.values().find(|r| profile_key(&r.name) == art).map_or(skin::DEFAULT, |r| r.slot) })
    }

    fn scale_of(&self, id: u32) -> f32 {
        (self.attr(false, id, shared::zokusei::SCALE, 1.0) as f32).clamp(0.0625, 16.0)
    }

    /// Ce que son attribut ajoute a la valeur de base de Minecraft.
    fn my_attr_delta(&self, a: usize) -> f32 {
        let base = shared::zokusei::player_base(a);
        (self.attr(false, self.me, a, base) - base) as f32
    }

    /// Viser, casser, frapper, poser et utiliser.
    fn interact(&mut self, dt: f32, inp: &Input, eye: Vec3, dir: Vec3) {
        // G20 : ses portees d'interaction (blocs, entites) suivent ses attributs.
        let block_reach = (REACH + self.my_attr_delta(shared::zokusei::BLOCK_INTERACTION_RANGE)).max(0.0);
        let mob_reach = (REACH + self.my_attr_delta(shared::zokusei::ENTITY_INTERACTION_RANGE)).max(0.0);
        // Un spectateur ne touche a rien : il regarde dans un rangement d'un clic droit, et entre dans une creature d'un
        // clic gauche pour voir par ses yeux (G11, Minecraft : useItemOn et setCamera du spectateur).
        if !shared::rules::touches(self.mode) {
            (self.target, self.dig, self.dig_frac) = (None, None, None);
            // G34 : la molette choisit une case de la barre ouverte, et le clic la prend ; sans barre, elle regle la
            // vitesse de vol, de 0,005 par cran, de 0 a 0,2 (Gui.onMouseScrolled, SpectatorGui.onMouseScrolled).
            if self.mode == shared::rules::SPECTATOR && inp.scroll != 0.0 {
                let step = inp.scroll.signum();
                if self.spec_menu.is_some() {
                    self.spec_sel = (self.spec_sel as i32 - step as i32).rem_euclid(9) as usize;
                } else {
                    self.spec_speed = (self.spec_speed + step * 0.005).clamp(0.0, 0.2);
                }
            }
            if self.spec_menu.is_some() && inp.lmb_click {
                let i = self.spec_sel;
                self.spectator_slot(i);
                return;
            }
            if self.possess.is_none() && inp.lmb_click {
                let pick = self
                    .mobs
                    .iter()
                    .filter_map(|(id, m)| {
                        let (hw, h) = mk::size(m.espece());
                        let k = if m.baby { mk::baby_k(m.kind) } else { 1.0 };
                        ray_box(eye, dir, m.shown - Vec3::new(hw as f32, 0.0, hw as f32) * k, m.shown + Vec3::new(hw as f32, h as f32, hw as f32) * k).filter(|t| *t < mob_reach).map(|t| (t, *id))
                    })
                    .min_by(|a, b| a.0.total_cmp(&b.0));
                if let Some((_, id)) = pick {
                    self.possess = Some(id);
                }
            }
            if inp.rmb_click && self.possess.is_none() {
                if let Some((p, prev)) = self.world.raycast(eye, dir, block_reach, 0) {
                    let hit = entry_point(eye, dir, p);
                    let target = Some((self.abs_cell(p.to_array()), self.abs_cell(prev.to_array())));
                    self.net.send(ClientMsg::Use { target, hit });
                }
            }
            return;
        }
        // C12 : une extension qui garde la molette (un zoom) : la barre rapide ne bouge pas.
        if inp.scroll != 0.0 && self.ext.borrow().io.wheel.borrow().is_empty() {
            let step = if inp.scroll > 0.0 { 8 } else { 1 };
            self.select((self.sel + step) % 9);
        }
        let held = self.inv.get(self.sel).copied().flatten().map(|s| s.id);
        let fluids = match held {
            Some(items::BUCKET | items::FISHING_ROD | items::TOKKURI | shared::apport::PETROLE) => 1,
            // Le petrole s'allume a sa surface.
            Some(items::LIGHTER | items::HIDAMA) => 3,
            // La fune se pose sur toute eau.
            Some(id) if items::fune_of(id).is_some() => 2,
            _ => 0,
        } | if held == Some(shared::kekkai::AKARI as shared::items::Id) { 4 } else { 0 };
        self.target = self.world.raycast(eye, dir, block_reach, fluids);
        // Un kekkai ou un akari en main, en creatif : leurs reperes (ClientLevel.animateTick et BLOCK_MARKER).
        self.marker_tick(dt, held, eye);
        self.hit = self.target.map_or([128; 3], |(p, _)| entry_point(eye, dir, p));
        self.engin_vise = self.viser_engin(eye, dir, block_reach);
        self.tas_vise = self.viser_un_tas(eye, dir, block_reach).filter(|_| self.engin_vise.is_none());
        if self.tas_vise.is_some() {
            self.target = None;
        }
        self.dig_cd -= dt;
        // n° 93 : un bloc casse d'avance sans reponse du serveur revient (une connexion perdue en route).
        if self.predicted.values().any(|e| e.4 < self.clock) {
            let late: Vec<_> = self.predicted.iter().filter(|e| e.1 .4 < self.clock).map(|(p, e)| (*p, *e)).collect();
            for (p, (b, m, nb, nm, _)) in late {
                self.predicted.remove(&p);
                if self.world.block(p[0], p[1], p[2]) == (nb, nm) {
                    self.block_change(p, b, m);
                }
            }
        }
        if self.echoes.values().any(|t| *t < self.clock) {
            let now = self.clock;
            self.echoes.retain(|_, t| *t >= now);
        }
        self.use_cd -= dt;
        self.hit_cd -= dt;
        self.since_hit += dt;
        self.shield_off = (self.shield_off - dt).max(0.0);
        self.dig_frac = None;
        // Le clic droit sert la main droite ; si elle n'a rien a faire, la main gauche (comme dans Minecraft :
        // un bouclier a gauche se leve quand on tient un sabre, un aliment a gauche se mange).
        let creative = self.mode == shared::rules::CREATIVE;
        // Un remede se boit toujours, le ventre plein ou non.
        let (faim, soif) = (self.hunger, self.eau_du_corps);
        let edible = move |id: shared::items::Id| id == items::POTION || (items::meal(id).is_some() && (faim < 20.0 || soif >= 0.0 || items::always_edible(id) || creative));
        let special = |id: shared::items::Id| matches!(id, items::YUMI | items::DOKYU | items::SHIELD | items::TOMEGANE) || items::jet(id) || items::throwable(id) || edible(id);
        let main_acts = held.is_some_and(|id| special(id) || items::hoko(id).is_some() || items::wear_slot(id).is_some() || (self.target.is_some() && blocks::is_block_item(id)));
        let off = self.offhand.map(|st| st.id);
        self.use_off = !main_acts && off.is_some_and(special);
        let use_id = if self.use_off { off } else { held };
        // Arc, armes de jet et bouclier : le clic droit leur appartient.
        let mut weapon = items::weapon(held);
        weapon.speed = self.attack_speed(weapon.speed);
        let ranged = matches!(use_id, Some(items::YUMI | items::DOKYU | items::SHIELD | items::TOMEGANE)) || use_id.is_some_and(|id| items::jet(id) || items::throwable(id));
        // La tōmegane : tant que le clic droit est tenu, on regarde dedans (grossi dix fois).
        let scope = if use_id == Some(items::TOMEGANE) && inp.rmb && self.cam == 0 { 1.0 } else { 0.0 };
        if scope != self.scope {
            audio::play_tuned(if scope > 0.0 { "ouvre" } else { "ferme" }, None, 0.4, 1.5, audio::RANGE);
            self.scope = scope;
            self.net.send(ClientMsg::Scope(scope > 0.0));
        }
        match use_id {
            Some(items::YUMI) => {
                // On tend la corde en maintenant le clic, on tire en relachant.
                if inp.rmb {
                    // L'arc bande a fond : la manette le fait sentir.
                    if self.draw_t < 1.0 && self.draw_t + dt >= 1.0 {
                        pad::rumble(0.35, 90);
                    }
                    self.draw_t += dt;
                } else if self.draw_t > 0.0 {
                    self.net.send(ClientMsg::Shoot { charge: self.draw_t.min(1.0) as f64 });
                    self.draw_t = 0.0;
                    self.swing = SWING;
                }
            }
            // Le dokyu : on le bande en maintenant le clic, il garde son trait au relacher (s'il est assez bande) ; bande,
            // un clic le tire.
            Some(items::DOKYU) => {
                let st = if self.use_off { self.offhand } else { self.inv[self.sel] };
                if st.is_some_and(|s| s.art != 0) {
                    self.draw_t = 0.0;
                    if inp.rmb_click && self.use_cd <= 0.0 {
                        self.use_cd = 0.3;
                        self.swing = SWING;
                        self.net.send(ClientMsg::Shoot { charge: 0.0 });
                    }
                } else if inp.rmb {
                    if self.draw_t == 0.0 {
                        audio::play("levier", 0.4);
                    }
                    let need = items::dokyu_charge(st.map_or(0, |s| s.ench.level(shared::ench::QUICK_CHARGE))) as f32;
                    if self.draw_t < need && self.draw_t + dt >= need {
                        pad::rumble(0.35, 90);
                    }
                    self.draw_t += dt;
                } else if self.draw_t > 0.0 {
                    let need = items::dokyu_charge(st.map_or(0, |s| s.ench.level(shared::ench::QUICK_CHARGE)));
                    if self.draw_t as f64 >= need {
                        self.net.send(ClientMsg::Shoot { charge: self.draw_t as f64 });
                    }
                    self.draw_t = 0.0;
                }
            }
            Some(id) if (items::jet(id) || items::throwable(id)) && inp.rmb_click && self.use_cd <= 0.0 => {
                self.use_cd = 0.35;
                self.swing = SWING;
                self.net.send(ClientMsg::Shoot { charge: 1.0 });
            }
            _ => self.draw_t = if matches!(use_id, Some(items::YUMI | items::DOKYU)) { self.draw_t } else { 0.0 },
        }
        let aiming = self.draw_t > 0.0;
        if aiming != self.aiming {
            self.aiming = aiming;
            self.net.send(ClientMsg::Aim(aiming));
        }
        let block = use_id == Some(items::SHIELD) && inp.rmb && self.shield_off <= 0.0;
        if block != self.blocking {
            self.blocking = block;
            self.net.send(ClientMsg::Block(block));
        }
        // Le hoko : il ne mine pas ; le clic gauche porte l'estoc (l'arme revenue en garde), le clic droit tenu
        // charge, sans ralentir.
        let lance = held.and_then(items::hoko).is_some();
        let charging = lance && inp.rmb && self.mode != shared::rules::SPECTATOR;
        if charging != self.charging {
            self.charging = charging;
            self.net.send(ClientMsg::Charge(charging));
            if charging {
                audio::play("lame", 0.35);
            }
        }
        if lance {
            self.dig = None;
            if inp.lmb_click && !self.blocking && !self.charging && self.since_hit >= 1.0 / weapon.speed as f32 && self.mode != shared::rules::SPECTATOR {
                self.since_hit = 0.0;
                self.swing = SWING;
                self.swing_told = true;
                self.net.send(ClientMsg::Stab);
            }
        }
        if inp.lmb_click {
            self.swing = SWING;
            // Une lame siffle quand on la brandit.
            if items::weapon(held).dmg > 2.5 {
                audio::play("lame", 0.5);
            }
        }

        let gone_ids = self.ext_hidden();
        // Une creature devant le bloc vise ? Elle prend le clic a sa place. C15 : « Frapper a travers » : une plante
        // sans boite (herbe, fleur) ne l'arrete pas.
        let plants = self.ext.borrow().layout.through_plants;
        let block_t = self
            .target
            .filter(|(p, _)| {
                let (b, m) = self.world.block(p.x, p.y, p.z);
                !plants || shared::blocks::solid(b, m)
            })
            .and_then(|(p, _)| ray_box(eye, dir, p.as_vec3(), p.as_vec3() + Vec3::ONE))
            .unwrap_or(mob_reach);
        // Le mejiro pose sur une epaule ne se vise pas.
        let mob = self
            .mobs
            .iter()
            .filter(|(_, m)| !(m.kind == mk::MEJIRO && m.state.max(0.0) as i16 & mk::mejiro::PERCHED != 0))
            // C17 : une creature qu'une extension cache chez soi ne se vise plus (un cristal deja frappe).
            .filter(|(id, _)| !gone_ids.contains(*id))
            // La brouette que l'on mene est toujours sous le viseur : on vise ce qu'il y a derriere.
            .filter(|(id, _)| self.brancards != Some(**id))
            .filter_map(|(id, m)| {
                // G105 : l'entite accrochee se vise a sa boite, un seizieme contre son mur.
                if shared::kakeru::is(m.kind) {
                    let b = shared::kakeru::bounds(m.kind, self.kazari.get(id)?);
                    let (min, max) = (Vec3::new(b[0] as f32, b[1] as f32, b[2] as f32), Vec3::new(b[3] as f32, b[4] as f32, b[5] as f32));
                    return ray_box(eye, dir, min, max).filter(|t| *t < block_t.min(4.0 + weapon.reach as f32)).map(|t| (t, *id));
                }
                // G17 : des entites techniques, seul le sawari se vise, a la taille de sa boite.
                let (hw, h) = if shared::kazari::is(m.kind) {
                    let (a, b) = self.kazari.get(id).and_then(|d| d.hitbox(m.kind))?;
                    (a as f64, b as f64)
                } else {
                    mk::size(m.espece())
                };
                let (hw, h) = (hw as f32, h as f32);
                let k = if m.baby { mk::baby_k(m.kind) } else { 1.0 } * if mk::nuppe_kind(m.kind) { mk::nuppe::size(m.state.max(0.0) as i16) as f32 } else { 1.0 } * if yoroi_small(m) { 0.5 } else { 1.0 };
                let (min, max) = (m.shown - Vec3::new(hw, 0.0, hw) * k, m.shown + Vec3::new(hw, h, hw) * k);
                // La tete du Ryujin, a 3,5 blocs devant son corps, se vise a part (elle prend les coups pleins).
                let head = (m.kind == mk::WYRM).then(|| {
                    let c = m.shown + Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos()) * 3.5 + Vec3::Y;
                    ray_box(eye, dir, c - Vec3::splat(1.0), c + Vec3::splat(1.0))
                }).flatten();
                let body = ray_box(eye, dir, min, max);
                head.into_iter().chain(body).min_by(f32::total_cmp).filter(|t| *t < block_t.min(4.0 + weapon.reach as f32)).map(|t| (t, *id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0));
        self.aimed_mob = mob.map(|(_, id)| id);
        // Un autre joueur devant le bloc ou la creature ? Le coup est pour lui (si la partie le permet).
        let rival = self
            .others
            .iter()
            .filter_map(|(id, r)| {
                let k = self.scale_of(*id);
                let (min, max) = (r.shown - Vec3::new(0.3 * k, 0.0, 0.3 * k), r.shown + Vec3::new(0.3 * k, 1.8 * k, 0.3 * k));
                ray_box(eye, dir, min, max).filter(|t| *t < block_t.min(4.0 + weapon.reach as f32)).map(|t| (t, *id))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .filter(|(t, _)| mob.is_none_or(|(mt, _)| *t < mt));
        self.aimed_player = rival.map(|(_, id)| id);
        self.a_bras_visee = mob.map(|(_, id)| id).filter(|v| self.mobs.get(v).is_some_and(|m| mk::a_bras(m.kind)));
        self.vise_vrai = None;
        if shared::terre::globe(self.dim) {
            // A la longue-vue, on reconnait de loin.
            let loin = if held == Some(items::TOMEGANE) { 96.0 } else { 0.0 };
            let (bloc, mur) = if loin > 0.0 {
                let t = self.world.raycast(eye, dir, loin, 0);
                (t, t.and_then(|(p, _)| ray_box(eye, dir, p.as_vec3(), p.as_vec3() + Vec3::ONE)).unwrap_or(loin))
            } else {
                (self.target, 0.0)
            };
            let bete = mob.map(|(_, id)| id).or_else(|| {
                let vues = self.mobs.iter().filter(|_| loin > 0.0).filter_map(|(id, m)| {
                    let (hw, h) = mk::size(m.espece());
                    // Un peu plus large que lui : un insecte se vise mal de loin.
                    let c = Vec3::new(hw as f32 + 0.1, 0.0, hw as f32 + 0.1);
                    ray_box(eye, dir, m.shown - c, m.shown + c + Vec3::Y * (h as f32 + 0.1)).filter(|t| *t < mur).map(|t| (t, *id))
                });
                vues.min_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
            });
            let p = self.abs(self.pos);
            let (lat, lon) = shared::planete::globe::latlon_de(p[0], p[2]);
            self.vise_vrai = match bete.and_then(|id| self.mobs.get(&id)) {
                Some(m) => encyclopedie::Vise::bete(m.espece(), lat, lon),
                None => bloc.and_then(|(p, _)| encyclopedie::Vise::bloc(self.world.block(p.x, p.y, p.z), self.abs_cell(p.to_array()), lat, lon)),
            };
        }
        if let Some((_, id)) = rival {
            self.target = None;
            self.dig = None;
            let ready = self.since_hit >= 1.0 / weapon.speed as f32;
            if !lance && !self.blocking && ((inp.lmb_click && self.since_hit > 0.12) || (inp.lmb && ready)) {
                // Le coup en course, arme en garde, emporte la cible et coute l'elan : 0,6 de la vitesse, la course
                // coupee (Player.attack).
                let sprint = self.sprinting;
                if sprint && self.since_hit * weapon.speed as f32 > 0.9 {
                    self.vel.x *= 0.6;
                    self.vel.z *= 0.6;
                    self.sprinting = false;
                }
                self.since_hit = 0.0;
                self.swing = SWING;
                self.swing_told = true;
                self.net.send(ClientMsg::Hit { id, sprint });
                self.ext_hit(id);
            }
            return;
        }
        if let Some((_, id)) = mob {
            self.target = None;
            self.dig = None;
            // Clic : on frappe tout de suite, meme faiblement. Clic maintenu : on attend que l'arme soit revenue en garde.
            let ready = self.since_hit >= 1.0 / weapon.speed as f32;
            if !lance && !self.blocking && ((inp.lmb_click && self.since_hit > 0.12) || (inp.lmb && ready)) {
                // Le coup en course, arme en garde, emporte la cible et coute l'elan : 0,6 de la vitesse, la course
                // coupee (Player.attack).
                let sprint = self.sprinting;
                if sprint && self.since_hit * weapon.speed as f32 > 0.9 {
                    self.vel.x *= 0.6;
                    self.vel.z *= 0.6;
                    self.sprinting = false;
                }
                self.since_hit = 0.0;
                self.swing = SWING;
                self.swing_told = true;
                self.net.send(ClientMsg::Attack { id, sprint });
                self.ext_hit(id);
            }
            // G105 : l'arc, le kunai se posent aussi dans une tokonoma.
            if inp.rmb_click && (!ranged || self.mobs.get(&id).is_some_and(|m| shared::kakeru::frame(m.kind))) {
                self.net.send(ClientMsg::Interact { id });
            }
            return;
        }
        if self.engin_vise.is_some() {
            self.toucher_un_engin(inp);
            return;
        }
        if self.toucher_un_tas(inp) {
            return;
        }
        // Un coup dans le vide : l'arme doit quand meme revenir en garde.
        if inp.lmb_click && !lance && !self.blocking && self.target.is_none() {
            self.since_hit = 0.0;
            self.swing_told = true;
            self.net.send(ClientMsg::Swing { miss: true });
        }

        match (inp.lmb && !lance, self.target) {
            (true, Some((p, _))) => {
                let (b, meta) = self.world.block(p.x, p.y, p.z);
                let b = if blocks::is_kelp(b, meta) {
                    blocks::KOMBU
                } else if blocks::is_amamo(b, meta) {
                    blocks::AMAMO
                } else if let Some(c) = shared::sango::of(b, meta).filter(|c| c.wet) {
                    shared::sango::block(c.form, c.color, c.dead)
                } else if shared::umihotaru::of(b, meta).is_some() {
                    shared::umihotaru::UMIHOTARU
                } else {
                    b
                };
                // Creatif : tout casse d'un coup. Aventure : rien ne se casse, sauf ce que l'objet tenu permet de casser
                // (can_break, G11).
                let allowed = self.inv.get(self.sel).copied().flatten().as_ref().and_then(kinchaku::rights).is_some_and(|r| r.breaks(b));
                let time = match self.mode {
                    // Rien ne se casse dans l'Astral, et un liquide ne se casse pas.
                    _ if shared::terre::fige(self.dim) || shape(b) == Shape::Fluid => None,
                    shared::rules::CREATIVE => Some(0.0),
                    shared::rules::ADVENTURE if allowed => {
                        let efficiency = self.inv.get(self.sel).copied().flatten().map_or(0, |st| st.ench.level(shared::ench::EFFICIENCY));
                        let aqua = self.armor.first().copied().flatten().is_some_and(|st| st.ench.level(shared::ench::AQUA_AFFINITY) > 0);
                        let zk = |a: usize, base: f64| self.attr(false, self.me, a, base);
                        let factor = items::dig_factor_attr(self.fx_all().dig_factor(), self.on_ground, self.underwater, aqua, zk(shared::zokusei::SUBMERGED_MINING_SPEED, 0.2), zk(shared::zokusei::BLOCK_BREAK_SPEED, 1.0));
                        items::break_time_attr(b, meta, held, efficiency, zk(shared::zokusei::MINING_EFFICIENCY, 0.0)).map(|t| (t / factor.max(1e-6)) as f32)
                    }
                    m if !shared::rules::builds(m) => None,
                    _ if self.vrais_gestes && !items::vient_a_bout(b, meta, held) => {
                        // La main frappe, et rien ne vient : on dit une fois quel outil il faut.
                        if self.dig.is_none_or(|d| d.0 != p) && self.clock - self.outil_dit > 20.0 {
                            self.outil_dit = self.clock;
                            let dit = shared::usa::dits::dit;
                            let quoi = if shared::woods::is_log(b) { dit("Un tronc ne cède pas à mains nues : il faut une hache.", &[]) } else { dit("La roche ne cède pas ainsi : il faut une pioche assez dure.", &[]) };
                            self.info = Some((quoi, 4.0));
                        }
                        None
                    }
                    // La tama du Ryujin saute des qu'on la frappe.
                    _ if b == blocks::RYU_TAMA => Some(0.0),
                    _ => {
                        let efficiency = self.inv.get(self.sel).copied().flatten().map_or(0, |st| st.ench.level(shared::ench::EFFICIENCY));
                        // Hate, fatigue, et cinq fois plus lent en l'air ou la tete sous l'eau.
                        // Affinite aquatique : la tete sous l'eau ne ralentit plus.
                        let aqua = self.armor.first().copied().flatten().is_some_and(|st| st.ench.level(shared::ench::AQUA_AFFINITY) > 0);
                        let zk = |a: usize, base: f64| self.attr(false, self.me, a, base);
                        let factor = items::dig_factor_attr(self.fx_all().dig_factor(), self.on_ground, self.underwater, aqua, zk(shared::zokusei::SUBMERGED_MINING_SPEED, 0.2), zk(shared::zokusei::BLOCK_BREAK_SPEED, 1.0));
                        items::break_time_attr(b, meta, held, efficiency, zk(shared::zokusei::MINING_EFFICIENCY, 0.0)).map(|t| (t / factor.max(1e-6)) as f32)
                    }
                };
                match time {
                    Some(time) => {
                        let prog = match self.dig {
                            Some((dp, pr)) if dp == p => pr + dt,
                            _ => 0.0,
                        };
                        // La main frappe en rythme tant qu'on mine ; la face frappee perd des eclats (un par tick).
                        if self.swing <= 0.0 {
                            self.swing = SWING;
                        }
                        let mut seed = hash(p.x, p.y, p.z, (self.clock * 1000.0) as u32) | 1;
                        let mut r = move || {
                            seed ^= seed << 13;
                            seed ^= seed >> 17;
                            seed ^= seed << 5;
                            (seed >> 8) as f32 / (1u32 << 24) as f32
                        };
                        if time > 0.0 && r() < dt * 20.0 {
                            let face = self.target.map_or(IVec3::Y, |t| t.1);
                            let fi = [IVec3::X, IVec3::NEG_X, IVec3::Y, IVec3::NEG_Y, IVec3::Z, IVec3::NEG_Z].iter().position(|f| *f == face).unwrap_or(2);
                            let mut out = Vec::new();
                            tsubu::crack(p, face, blocks::tile(b, meta, fi), &mut r, &mut out);
                            self.particles.extend(out.into_iter().map(|q| Particle { pos: q.pos, vel: q.vel, life: q.life, tile: q.tile, grav: q.grav, tint: None, var: 0, start: 0.0 }));
                        }
                        self.dig_snd -= dt;
                        if self.dig_snd <= 0.0 {
                            self.dig_snd = 0.26;
                            audio::play_at(&format!("coup_{}", sounds::material(b).1), p.as_vec3() + Vec3::splat(0.5), 0.7);
                        }
                        if prog >= time && self.dig_cd <= 0.0 {
                            self.net.send(ClientMsg::Dig { pos: self.abs_cell(p.to_array()) });
                            // Le bloc cede : une impulsion breve et legere.
                            pad::rumble(0.25, 60);
                            self.echoes.insert(p.to_array(), self.clock + 1.0);
                            // n° 93 : comme Horizon (et Minecraft), le bloc disparait dans l'image meme ; le serveur
                            // confirme ou rend le bloc. L'eau gardee dans le bloc reste a sa place : il suit.
                            let wet = self.world.chunks.get(&(p.x >> 4, p.z >> 4)).map_or(true, |c| c.wet_at((p.x & 15) as usize, p.y.clamp(0, H as i32 - 1) as usize, (p.z & 15) as usize));
                            if !wet && !shared::sango::is_wet(b, meta) {
                                self.predicted.insert(p.to_array(), (b, meta, blocks::AIR, 0, self.clock + 3.0));
                                self.predict_now = Some((p.to_array(), blocks::AIR, 0));
                            }
                            self.dig = None;
                            self.dig_cd = 0.22;
                        } else {
                            self.dig = Some((p, prog));
                            if time > 0.0 {
                                self.dig_frac = Some((prog / time).min(1.0));
                            }
                        }
                    }
                    None => self.dig = None,
                }
            }
            _ => self.dig = None,
        }
        // Manger, comme dans Minecraft : clic droit tenu 1,6 s avec un aliment en main (le ventre pas plein,
        // sauf the et peche celeste) ; on avance au ralenti pendant ce temps, et l'aliment compte a la fin.
        let food = use_id.filter(|id| edible(*id));
        if food.is_some() && inp.rmb && !ranged && self.mode != shared::rules::SPECTATOR {
            let before = self.eat_t;
            self.eat_t += dt;
            if (before / 0.2).floor() != (self.eat_t / 0.2).floor() && self.eat_t > 0.3 {
                audio::play("mange", 0.45);
                let (eye, look) = (self.pos + Vec3::Y * 1.45, Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos()));
                // G26 : des eclats de l'aliment lui-meme (ItemParticleOption de l'objet mange).
                let tile = food.map_or(tsubu::CRUMB, items::icon);
                self.tsubu_with(|r, out| tsubu::crumbs(eye, look, tile, r, out));
            }
            if self.eat_t >= food.map_or(items::EAT_TIME, items::eat_time) as f32 {
                self.eat_t = 0.0;
                self.net.send(ClientMsg::Use { target: None, hit: [128; 3] });
            }
        } else {
            self.eat_t = 0.0;
        }
        // G26 : les autres le savent, pour voir les eclats de l'aliment.
        if (self.eat_t > 0.0) != self.eat_sent {
            self.eat_sent = self.eat_t > 0.0;
            self.net.send(ClientMsg::Eating(self.eat_sent));
        }
        // G7 : un kinchaku en main, clic droit tenu dans le vide : il se vide devant soi (le serveur en regle le pas).
        if use_id.is_some_and(shared::kinchaku::is) && inp.rmb && self.target.is_none() && self.mode != shared::rules::SPECTATOR {
            self.unbag_t -= dt;
            if self.unbag_t <= 0.0 {
                self.unbag_t = 0.05;
                self.net.send(ClientMsg::Unbag);
            }
            return;
        }
        self.unbag_t = 0.0;
        // Avec un hoko, le clic droit ne sert un bloc qu'au premier appui (ouvrir, actionner) : tenu, il charge.
        if (inp.rmb_click || inp.rmb) && self.use_cd <= 0.0 && !ranged && !(lance && (!inp.rmb_click || self.target.is_none())) {
            self.use_cd = 0.25;
            // Un aliment en main sans bloc a utiliser : le geste de manger s'en charge.
            if food.is_some() && self.target.is_none() {
                return;
            }
            self.swing = SWING;
            // Debout devant un ordinateur : ses mains vont au clavier.
            if inp.rmb_click && !self.sneaking && self.prendre_le_clavier() {
                return;
            }
            // La main vide sur l'eau, avec soif : on boit a meme (le clic gauche, lui, traverse l'eau).
            if held.is_none() && (0.0..19.5).contains(&self.eau_du_corps) {
                let vise = self.world.raycast(eye, dir, block_reach, 1).filter(|(p, _)| self.world.block(p.x, p.y, p.z).0 == shared::blocks::WATER);
                if let Some((p, prev)) = vise {
                    let target = Some((self.abs_cell(p.to_array()), self.abs_cell(prev.to_array())));
                    self.net.send(ClientMsg::Use { target, hit: [128; 3] });
                    return;
                }
            }
            // Le serveur parle en coordonnees du monde.
            let target = self.target.map(|(p, prev)| (self.abs_cell(p.to_array()), self.abs_cell(prev.to_array())));
            self.net.send(ClientMsg::Use { target, hit: self.hit });
            if let Some((p, prev)) = self.target {
                self.echoes.insert(prev.to_array(), self.clock + 1.0);
                self.predict_place(p, prev, held);
            }
        }
    }

    /// n° 93 : comme Minecraft, un cube simple (`blocks::plain_cube`) pose contre un autre apparait dans l'image meme ;
    /// le serveur renvoie l'etat de la case, qui le retire s'il refuse (protection, mod, un autre joueur dans la case).
    fn predict_place(&mut self, p: IVec3, prev: IVec3, held: Option<shared::items::Id>) {
        let Some(nb) = held.and_then(items::place_block) else { return };
        if self.use_off || shared::terre::fige(self.dim) || !shared::rules::builds(self.mode) || !blocks::plain_cube(nb) || !blocks::plain_cube(self.world.block(p.x, p.y, p.z).0) {
            return;
        }
        if (prev - p).abs().element_sum() != 1 || !(0..H as i32).contains(&prev.y) || self.world.block(prev.x, prev.y, prev.z) != (blocks::AIR, 0) || self.predicted.contains_key(&prev.to_array()) {
            return;
        }
        // Pas dans notre corps (le serveur refuse un bloc dans un joueur).
        let (lo, hi) = (prev.as_vec3(), prev.as_vec3() + Vec3::ONE);
        let (a, z) = (self.pos - Vec3::new(0.3, 0.0, 0.3), self.pos + Vec3::new(0.3, 1.8, 0.3));
        if a.x < hi.x && z.x > lo.x && a.y < hi.y && z.y > lo.y && a.z < hi.z && z.z > lo.z {
            return;
        }
        self.predicted.insert(prev.to_array(), (blocks::AIR, 0, nb, 0, self.clock + 3.0));
        self.predict_now = Some((prev.to_array(), nb, 0));
    }

    /// Renvoie vrai si le joueur court.
    /// Hauteur de l'oeil : elle descend quand on s'accroupit.
    fn eye_h(&self) -> f32 {
        // Couche, l'oeil est au ras du futon.
        if self.sleep_at.is_some() {
            return 0.3;
        }
        (EYE - SNEAK_DROP * self.sneak_k) * self.scale_of(self.me)
    }

    /// Y a-t-il du sol sous des pieds poses en `p` (a moins d'une demi-marche) ?
    fn stands(&self, p: Vec3) -> bool {
        let solid = |v: Vec3| {
            let (b, m) = self.world.block(v.x.floor() as i32, v.y.floor() as i32, v.z.floor() as i32);
            shared::blocks::solid(b, m)
        };
        let w = HALF_W * self.scale_of(self.me);
        [-w, w].into_iter().any(|dx| [-w, w].into_iter().any(|dz| [0.1, 0.6].into_iter().any(|dy| solid(p + Vec3::new(dx, -dy, dz)))))
    }

    fn update_player(&mut self, dt: f32, inp: &Input, grabbed: bool, st: &Settings) -> bool {
        // Sans sol, on attend ; mais un passager suit son vehicule et dit ou il est, sinon le terrain n'arriverait jamais.
        let porte = self.riding.is_some_and(|v| self.mobs.contains_key(&v) || self.engins.contains_key(&v));
        if !self.joined || self.dead() || !porte && !self.world.chunks.contains_key(&chunk_of(self.pos)) {
            return false;
        }
        // G27 : la boite du corps suit la taille du joueur (attribut `scale`, comme Minecraft).
        let (half_w, height) = {
            let k = self.scale_of(self.me);
            (HALF_W * k, HEIGHT * k)
        };
        if grabbed {
            // Dans la tōmegane, le regard se deplace huit fois moins vite (comme Minecraft).
            let sens = st.sens * if self.scope > 0.0 { 0.125 } else { 1.0 } * self.ext.borrow().layout.cam.fov.unwrap_or(1.0).min(1.0);
            // G16 : la souris inversee de gauche a droite (invertMouseX).
            let mut dx = if st.invert_x { -inp.dx } else { inp.dx };
            let mut dy = if st.invert_y { -inp.dy } else { inp.dy };
            // G16 : la camera cinematique : le regard rattrape la souris en douceur (SmoothDouble).
            if self.cinematic {
                self.cine.0 += dx;
                self.cine.1 += dy;
                let k = (dt * 5.0).min(1.0);
                (dx, dy) = (self.cine.0 * k, self.cine.1 * k);
                self.cine.0 -= dx;
                self.cine.1 -= dy;
            }
            self.yaw -= dx * 0.0025 * sens;
            self.pitch = (self.pitch - dy * 0.0025 * sens).clamp(-1.55, 1.55);
        }
        // Le spectateur dans une creature : a ses yeux, de son regard, jusqu'a Maj (ou qu'elle disparaisse, ou qu'il
        // quitte le mode spectateur).
        // G12 : `/posseder` un joueur : a ses yeux et de son regard.
        if let Some(id) = self.possess_player {
            let leave = self.mode != shared::rules::SPECTATOR || inp.pressed.contains(&self.keys.key(controls::Act::Down));
            match self.others.get(&id).filter(|_| !leave) {
                Some(r) => {
                    self.pos = r.shown;
                    self.yaw = r.yaw;
                    self.vel = Vec3::ZERO;
                    self.send_acc += dt;
                    if self.send_acc >= 1.0 / TPS as f32 {
                        self.send_acc = 0.0;
                        self.net.send(ClientMsg::Pos { pos: self.abs(self.pos), yaw: self.yaw as f64, pitch: self.pitch as f64, on_ground: false });
                    }
                    return false;
                }
                None => self.possess_player = None,
            }
        }
        if let Some(id) = self.possess {
            let leave = self.mode != shared::rules::SPECTATOR || inp.pressed.contains(&self.keys.key(controls::Act::Down));
            match self.mobs.get(&id).filter(|_| !leave) {
                Some(m) => {
                    let (_, h) = mk::size(m.espece());
                    let k = if m.baby { mk::baby_k(m.kind) } else { 1.0 };
                    self.pos = m.shown + Vec3::Y * (h as f32 * k * 0.85 - 1.62);
                    self.yaw = m.yaw;
                    self.vel = Vec3::ZERO;
                    self.send_acc += dt;
                    if self.send_acc >= 1.0 / TPS as f32 {
                        self.send_acc = 0.0;
                        self.net.send(ClientMsg::Pos { pos: self.abs(self.pos), yaw: self.yaw as f64, pitch: self.pitch as f64, on_ground: false });
                    }
                    return false;
                }
                None => self.possess = None,
            }
        }
        // Couche dans le futon : on ne bouge plus, on regarde seulement ; Maj fait se relever.
        if let Some(bed) = self.sleep_at {
            self.pos = bed;
            self.vel = Vec3::ZERO;
            self.sleep_t += dt;
            if inp.pressed.contains(&self.keys.key(controls::Act::Down)) {
                self.net.send(ClientMsg::LeaveBed);
            }
            return false;
        }
        // Assis dans un vehicule : on suit sa place, on regarde ou l'on veut, Maj pour descendre ; dans la barque,
        // on tourne avec elle (sans se retourner a plus de 105 degres de son axe) et les touches la conduisent.
        if let Some(id) = self.riding.filter(|v| *v >= shared::science::ENGIN) {
            return self.conduire(id, dt, inp, grabbed);
        }
        if let Some(id) = self.riding {
            match self.mobs.get(&id) {
                Some(m) => {
                    let (kind, at, heading, state) = (m.kind, m.shown, m.yaw, m.state.max(0.0) as i16);
                    if mk::is_boat(kind) {
                        if let Some(last) = self.ride_yaw {
                            self.yaw += wrap(heading - last);
                        }
                        self.ride_yaw = Some(heading);
                        self.yaw = heading + wrap(self.yaw - heading).clamp(-1.8326, 1.8326);
                    } else if self.opts.rotate_cart && mk::is_cart(kind) {
                        // G21 : « Tourner avec le wagonnet » : le regard suit les virages du wagonnet.
                        if let Some(last) = self.ride_yaw {
                            self.yaw += wrap(heading - last);
                        }
                        self.ride_yaw = Some(heading);
                    } else {
                        self.ride_yaw = None;
                    }
                    let off = shared::mobs::seat_offset(kind, heading as f64, self.seat.0 as usize, self.seat.1 as usize, true, false);
                    let off = shared::mobs::siege_en_pente(kind, state, off, heading as f64);
                    let drop = shared::mobs::seat_drop(kind, state) as f32;
                    self.pos = at + Vec3::new(off[0] as f32, off[1] as f32 - drop, off[2] as f32);
                    self.vel = Vec3::ZERO;
                    self.on_ground = true;
                    self.use_cd -= dt;
                    if grabbed && inp.pressed.contains(&self.keys.key(controls::Act::Down)) && self.use_cd <= 0.0 {
                        self.use_cd = 0.5;
                        self.net.send(ClientMsg::Interact { id });
                    }
                    let mut keys = 0u8;
                    if grabbed {
                        use shared::proto::steer::*;
                        let k = &self.keys;
                        let (mut fwd, mut side) = (inp.axis(k.key(controls::Act::Forward), k.key(controls::Act::Back)), inp.axis(k.key(controls::Act::Right), k.key(controls::Act::Left)));
                        if let Some((sx, sy)) = inp.stick {
                            (fwd, side) = (sy, sx);
                        }
                        let run = inp.down(k.key(controls::Act::Sprint)) || self.sprint_latch;
                        for (on, bit) in [(fwd > 0.3, FORWARD), (fwd < -0.3, BACK), (side < -0.3, LEFT), (side > 0.3, RIGHT), (run && fwd > 0.3, SPRINT), (matches!(kind, mk::ITTAN_MOMEN | mk::MONTGOLFIERE) && inp.down(k.key(controls::Act::Jump)), UP)] {
                            if on {
                                keys |= bit;
                            }
                        }
                    }
                    if keys != self.steer_sent {
                        self.steer_sent = keys;
                        self.net.send(ClientMsg::Steer { keys });
                    }
                    // Sur un equide apprivoise et selle, le saut se prepare en tenant la touche et part quand on la
                    // lache (pleine force a une demi-seconde, puis un peu moins).
                    let tack = mk::steed::TAME | mk::steed::SADDLE;
                    self.steed_jumper = (mk::equine(kind) || mk::omugai_kind(kind)) && state & tack == tack;
                    if self.steed_jumper && grabbed && inp.down(self.keys.key(controls::Act::Jump)) {
                        self.ride_charge = Some(self.ride_charge.unwrap_or(0.0) + dt);
                    } else if let Some(t) = self.ride_charge.take() {
                        let power = (shared::proto::ride_jump((t * TPS as f32).ceil() as u32) * 100.0).floor().clamp(0.0, 100.0) as u8;
                        if self.steed_jumper {
                            self.net.send(ClientMsg::RideJump { power });
                        }
                    }
                    self.send_acc += dt;
                    if self.send_acc >= 1.0 / TPS as f32 {
                        self.send_acc = 0.0;
                        self.net.send(ClientMsg::Pos { pos: self.abs(self.pos), yaw: self.yaw as f64, pitch: self.pitch as f64, on_ground: true });
                    }
                    return false;
                }
                None if self.ride_passe > 0.0 => {
                    self.ride_passe -= dt;
                    self.vel = Vec3::ZERO;
                    return false;
                }
                None => self.riding = None,
            }
        }
        let fwd = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
        let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
        let mut wish = Vec3::ZERO;
        let mut jump = false;
        let mut sprint = false;
        let mut down = false;
        if grabbed {
            use controls::Act;
            let k = &st.controls;
            wish = fwd * inp.axis(k.key(Act::Forward), k.key(Act::Back)) + right * inp.axis(k.key(Act::Right), k.key(Act::Left));
            wish = wish.normalize_or_zero();
            // Au manche (tactile, manette), on va dans sa direction, plus ou moins vite selon qu'on le pousse.
            if let Some((sx, sy)) = inp.stick {
                wish = fwd * sy + right * sx;
            }
            jump = inp.down(k.key(Act::Jump));
            // Accroupi et course a bascule : un appui les enclenche, un autre les defait.
            if st.toggle_sneak && inp.pressed.contains(&k.key(Act::Down)) {
                self.sneak_on = !self.sneak_on;
            }
            if st.toggle_sprint && inp.pressed.contains(&k.key(Act::Sprint)) {
                self.sprint_on = !self.sprint_on;
            }
            // Courir : la touche tenue, ou deux appuis rapproches sur « avancer » (la course dure tant qu'on avance).
            let forward = k.key(Act::Forward);
            self.tap_t += dt;
            if inp.pressed.contains(&forward) {
                // G16 : la fenetre du double appui, reglable de 0 a 10 ticks (sprintWindow, 7 par defaut).
                if self.tap_t < st.sprint_window as f32 / 20.0 {
                    self.sprint_latch = true;
                }
                self.tap_t = 0.0;
            }
            if !inp.down(forward) || self.hit_wall || self.hunger <= 6.0 {
                self.sprint_latch = false;
            }
            let ahead = inp.down(forward) || inp.stick.is_some_and(|st| st.1 > 0.5);
            if !ahead {
                self.sprint_on = false;
            }
            let held = if st.toggle_sprint { self.sprint_on } else { inp.down(k.key(Act::Sprint)) };
            sprint = (held || self.sprint_latch) && self.hunger > 6.0 && ahead;
            down = if st.toggle_sneak { self.sneak_on } else { inp.down(k.key(Act::Down)) };
            // Le saut automatique : au sol, en avancant contre une marche d'un bloc qu'on peut gravir.
            if st.auto_jump && self.on_ground && !self.fly && wish.length_squared() > 0.01 {
                let ahead_p = self.pos + wish.normalize() * (half_w + 0.35);
                let step = |dy: f32| shared::blocks::solid(self.world.block_at(ahead_p + Vec3::Y * dy), 0);
                if step(0.5) && !step(1.5) && !step(2.5) && !shared::blocks::solid(self.world.block_at(self.pos + Vec3::Y * 2.5), 0) {
                    jump = true;
                }
            }
        }
        if self.auto_walk > 0.0 {
            self.auto_walk -= dt;
            wish = fwd;
        }

        // Les pieds comptent aussi : on reste "dans l'eau" tant qu'on n'en est pas vraiment sorti.
        // (Sous la taille, on marche dedans ; au-dessus, on nage.)
        let bain = self.world.bain(self.pos, height).filter(|_| !self.au_sec(self.pos + Vec3::Y * 0.1));
        let trempe = bain.map_or(0.0, |b| b.1);
        // (Dans le petrole, plus leger qu'un corps, on coule des qu'on cesse de nager.)
        let in_water = bain.is_some_and(|b| b.0 != LAVA && b.1 > if self.on_ground { 1.1 } else { 0.9 });
        // La lave est epaisse, et deux fois et demie plus dense qu'un corps : on n'y coule pas, on y brule.
        let in_lava = bain.is_some_and(|b| b.0 == LAVA && b.1 > 0.3);
        let in_fluid = in_water || in_lava;

        // Accroupi : a petits pas, sans jamais tomber d'un bord.
        let sneak = down && !self.fly && !self.gliding && !in_fluid && self.mode != shared::rules::SPECTATOR;
        if sneak != self.sneaking {
            self.sneaking = sneak;
            self.net.send(ClientMsg::Sneak(sneak));
        }
        sprint &= !sneak;

        // Robe de plumes : portee sur le torse et encore bonne, une pression sur Espace en l'air la deploie
        // (sans monture ni levitation, comme l'elytre).
        let robed = items::can_glide(self.armor.get(items::BODY as usize).copied().flatten()) && !self.fx_all().has(shared::effects::LEVITATION);
        let fresh_jump = jump && !self.jump_prev;
        // Creatif (ou toute partie qui laisse voler) : deux appuis rapproches sur Espace pour s'envoler ou se poser.
        self.space_t += dt;
        if fresh_jump {
            if self.space_t < 0.3 && self.mode != shared::rules::SPECTATOR && self.rules.may_fly(self.mode) {
                self.fly = !self.fly;
                self.net.send(ClientMsg::SetFly(self.fly));
            }
            self.space_t = 0.0;
        }
        self.jump_prev = jump;
        if !self.gliding && robed && fresh_jump && !self.on_ground && !in_fluid && !self.fly {
            self.gliding = true;
            self.net.send(ClientMsg::Glide(true));
        } else if self.gliding && (!robed || self.on_ground || in_fluid || self.fly) {
            self.gliding = false;
            self.net.send(ClientMsg::Glide(false));
        }
        if self.fly {
            let mut speed = if sprint { 28.0 } else { 12.0 };
            // G34 : la vitesse de vol du spectateur, que regle la molette (0,05 sans ecart).
            if self.mode == shared::rules::SPECTATOR {
                speed *= self.spec_speed / 0.05;
            }
            self.vel = wish * speed + Vec3::Y * (jump as i32 - down as i32) as f32 * 10.0;
        } else if self.gliding {
            // On file la ou l'on regarde : piquer fait prendre de la vitesse, cabrer la rend en hauteur,
            // et trop lent on decroche. A plat, on perd a peu pres un bloc pour huit parcourus.
            let look = Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos());
            let speed = (self.vel.length() + (-look.y * 22.0 - 0.6 - self.vel.length() * 0.03) * dt).clamp(4.0, 45.0);
            let sink = 1.6 + (9.0 - speed).max(0.0) * 0.9;
            let want = look * speed - Vec3::Y * sink;
            self.vel += (want - self.vel) * (3.0 * dt).min(1.0);
            // Une fusee hanabi attachee pousse ou l'on regarde : la vitesse tend vers 1,7 fois le regard par tick,
            // de moitie a chaque tick (FireworkRocketEntity.tick).
            if self.boosts.get(&self.me).is_some_and(|t| *t > 0.0) {
                let target = look * 1.7 * 20.0;
                self.vel = target + (self.vel - target) * 0.5f32.powf(dt * 20.0);
            }
        } else {
            // A plat, le pas tend vers son allure, d'autant plus vite que le pied accroche (un frottement par vingtieme de seconde, ecrit en
            // continu pour que le mouvement soit le meme quelle que soit la cadence d'affichage). De haut en bas, les vraies lois : voir
            // `shared::physics`.
            let ticks = dt * 20.0;
            // Vitesse et lenteur : +20 % et -15 % par niveau, comme dans Minecraft.
            let mut speed = if sprint { 5.612 } else { 4.317 } * self.fx_all().speed_factor() as f32;
            // G20 : l'attribut de vitesse (0,1 sans ecart).
            speed *= self.my_attr_k(shared::zokusei::MOVEMENT_SPEED);
            // Ce que l'on porte pese sur les jambes.
            speed *= shared::portage::allure(self.charge) as f32 * self.allure_attelee();
            // Dans l'eau jusqu'aux genoux ou a la taille, on n'avance guere.
            if !in_fluid && trempe > 0.03 {
                speed *= shared::physics::patauge(trempe as f64) as f32;
            }
            // Le buisson de kokemomo retient (makeStuckInBlock 0,8 et 0,75) : sans elan d'un tick a l'autre, chaque
            // pas n'avance que de 0,8 de la poussee, soit un gros tiers de la marche ; on y tombe a 1,2 bloc par seconde.
            let bush = [0.1, 1.2].into_iter().any(|dy| self.world.block_at(self.pos + Vec3::Y * dy) == shared::blocks::KOKEMOMO);
            if bush {
                speed *= 0.8 * (1.0 - 0.546);
            }
            // La toile retient davantage (CobwebBlock.entityInside, makeStuckInBlock 0,25 et 0,05 ; sous Tissage, 0,5 et
            // 0,25) : le quart du pas, et l'on n'y tombe presque plus.
            let web = [0.1, 1.2].into_iter().any(|dy| self.world.block_at(self.pos + Vec3::Y * dy) == shared::blocks::COBWEB);
            let web_k: (f32, f32) = if self.fx(shared::effects::WEAVING).is_some() { (0.5, 0.25) } else { (0.25, 0.05) };
            if web {
                speed *= web_k.0 * (1.0 - 0.546);
            }
            // Le froid de la neige poudreuse ralentit, jusqu'a moitie (voir `shared::kori`).
            speed *= shared::kori::chill_speed(self.frozen) as f32;
            // Le sable des ames retient les pas ; l'Agilite des ames y fait au contraire filer : 40,5 % plus vite,
            // et 10,5 % de plus par niveau.
            let boots = self.armor.get(3).copied().flatten().map_or(shared::ench::Ench::NONE, |st| st.ench);
            let under = self.world.block_at(self.pos - Vec3::Y * 0.1);
            // G22 : l'aisance de marche (attribut, 0 sans ecart) rapproche de 1 ce que le sol retient (getBlockSpeedFactor).
            let ease_k = self.attr(false, self.me, shared::zokusei::MOVEMENT_EFFICIENCY, 0.0).clamp(0.0, 1.0) as f32;
            let held = |f: f32| f + (1.0 - f) * ease_k;
            // Le mizuame retient comme le sable des ames ; le mochi, plus encore (sauf accroupi, comme le slime).
            if under == shared::blocks::MIZUAME_BLOCK {
                speed *= held(0.58);
            }
            if under == shared::blocks::MOCHI_BLOCK && !self.sneaking && self.on_ground {
                speed *= held(0.4);
            }
            // La neige des montagnes (A11, M9) : la neige profonde retient le pas, les raquettes portent, les skis
            // filent. Le Japon et les USA gardent leur neige.
            if self.on_ground && shared::ciel::avalanches(self.dim) {
                let (sous, m) = self.world.block(self.pos.x.floor() as i32, (self.pos.y - 0.1).floor() as i32, self.pos.z.floor() as i32);
                let k = shared::suisse::ski::pas(&self.armor, sous, m);
                speed *= if k < 1.0 { held(k) } else { k };
            }
            if under == shared::blocks::SOUL_SAND {
                match boots.level(shared::ench::SOUL_SPEED) {
                    0 => speed *= held(0.58),
                    // +0,0405 d'attribut, +0,0105 par niveau au-dela du premier, sur 0,1 ; la lenteur du sable tombe.
                    l => speed *= 1.3 + 0.105 * l as f32,
                }
            }
            // Arc tendu ou bouclier leve : on avance a petits pas ; en mangeant, a 20 % (comme Minecraft).
            if self.blocking || self.draw_t > 0.0 {
                speed *= 0.35;
            }
            // En mangeant ou l'oeil a la tōmegane, a 20 % (comme Minecraft).
            // Le pop-corn au soja se mange en marchant.
            let mange = if self.use_off { self.offhand } else { self.inv.get(self.sel).copied().flatten() };
            let gene = self.eat_t > 0.0 && !mange.is_some_and(|st| matches!(st.id, shared::apport::POP_CORN | shared::apport::TABLETTE_PACANES));
            if gene || self.scope > 0.0 {
                speed *= 0.2;
            }
            // Accroupi : 30 % de la vitesse, 15 % de plus par niveau de Furtivite.
            if self.sneaking {
                let swift = self.armor.get(2).copied().flatten().map_or(0, |st| st.ench.level(shared::ench::SWIFT_SNEAK));
                let sneak = self.attr(false, self.me, shared::zokusei::SNEAKING_SPEED, 0.3) as f32;
                speed *= (sneak + 0.15 * swift as f32).min(1.0);
            }
            // Frottement par tick, et vitesse limite : au sol on s'arrete net, en l'air on garde son elan,
            // sur la glace on glisse, dans l'eau tout est freine, et dans la lave encore bien plus : comme
            // dans Minecraft, la vitesse y est divisee par deux a chaque tick (moins d'un bloc par seconde).
            let eased = |f: f32, k: f32| (1.0 - (1.0 - f) * k).clamp(0.0, 1.0);
            let fric_k = self.attr(false, self.me, shared::zokusei::FRICTION_MODIFIER, 1.0) as f32;
            let drag_k = self.attr(false, self.me, shared::zokusei::AIR_DRAG_MODIFIER, 1.0) as f32;
            let air_k = eased(0.91, drag_k);
            let fall_keep = eased(0.98, drag_k).max(1e-4);
            let (friction, limit) = if in_lava {
                (0.5f32, speed * 0.19)
            } else if in_water {
                // Agilite aquatique : le frottement de l'eau et la poussee se rapprochent de ceux du sol, d'un
                // tiers par niveau (de moitie moins hors du fond).
                // G22 : l'aisance dans l'eau (attribut) s'ajoute a l'Agilite aquatique (un tiers par niveau), jusqu'a 1.
                let wet = self.attr(false, self.me, shared::zokusei::WATER_MOVEMENT_EFFICIENCY, 0.0) as f32;
                let strider = (boots.level(shared::ench::DEPTH_STRIDER).min(3) as f32 / 3.0 + wet).clamp(0.0, 1.0) * if self.on_ground { 1.0 } else { 0.5 };
                if self.fx(shared::effects::DOLPHINS_GRACE).is_some() {
                    // La grace de l'iruka : l'eau ne freine presque plus (0,96 au lieu de 0,8), la vitesse
                    // limite en est quintuplee.
                    (0.96f32, speed * 0.3 * 5.0)
                } else {
                    // Un bon nageur fait un metre trente par seconde, et moins vite encore s'il est charge.
                    (0.8f32 + (0.546 - 0.8) * strider, speed * (0.3 + (1.0 - 0.3) * strider))
                }
            } else if self.on_ground {
                (
                    // La glissance du sol, freinee par l'air (x 0,91) : 0,546 d'ordinaire, 0,8918 sur la glace.
                    // G22 : le frottement et le frein de l'air (attributs, 1 sans ecart) la modulent (computeModifiedFriction).
                    eased(shared::suisse::ski::friction(under, &self.armor), fric_k) * air_k,
                    speed,
                )
            } else {
                (air_k, speed * 1.03)
            };
            let keep = friction.max(1e-4).powf(ticks);
            // La vitesse en fin d'image, et la vitesse moyenne pendant l'image : c'est elle qui deplace le
            // corps, pour que le chemin parcouru ne depende pas de la cadence d'affichage.
            let ease = |v: f32, to: f32, keep: f32| -> (f32, f32) {
                let rate = keep.ln();
                (to + (v - to) * keep, if rate.abs() < 1e-6 { v } else { to + (v - to) * (keep - 1.0) / rate })
            };
            // Le courant, comme dans Minecraft : 0,014 bloc par tick a chaque tick dans l'eau (0,0023 dans la
            // lave, 0,007 dans l'Abime). Avec le frottement du fluide, il decale la vitesse visee de a / (1 - f).
            let drift = if in_fluid || trempe > 0.15 {
                let cells = [0.1f32, 1.2].map(|dy| shared::physics::fluid_flow(&self.world, self.pos.x.floor() as i32, (self.pos.y + dy).floor() as i32, self.pos.z.floor() as i32));
                let n = cells.iter().filter(|f| f.length_squared() > 0.0).count().max(1) as f64;
                let flow = (cells[0] + cells[1]) / n;
                let push = if in_lava { if self.dim == shared::terre::YOMI { 0.007 } else { 0.0023333 } } else { 0.014 };
                // (Debout, le courant ne pousse que les jambes.)
                let push = if in_fluid { push } else { push * (trempe as f64 * 0.6).min(0.5) };
                let mut derive = (flow * push / (1.0 - friction as f64).max(0.2) * 20.0).as_vec3();
                // La mer emporte le nageur a la vitesse de son vrai courant.
                if self.dim == shared::terre::GLOBE && !in_lava && !self.on_ground {
                    let p = self.abs(self.pos);
                    if p[1] <= 1.0 {
                        let c = shared::planete::courants::poussee(p[0], p[1], p[2], &self.ciel_terre());
                        derive += Vec3::new(c[0] as f32, 0.0, c[1] as f32);
                    }
                }
                derive
            } else {
                Vec3::ZERO
            };
            let (end_x, mid_x) = ease(self.vel.x, wish.x * limit + drift.x, keep);
            let (end_z, mid_z) = ease(self.vel.z, wish.z * limit + drift.z, keep);
            (self.vel.x, self.vel.z) = (mid_x, mid_z);
            self.vel_end = Vec3::new(end_x, 0.0, end_z);
            // G41 : entrer dans une colonne de bulles fait son bruit, montant ou aspirant (BubbleColumnAmbientSoundHandler,
            // la boite du joueur amincie de 0,4 en haut et en bas).
            let awa_now = [0.4f32, 1.4].iter().find_map(|dy| {
                let (b, m) = self.world.block(self.pos.x.floor() as i32, (self.pos.y + dy).floor() as i32, self.pos.z.floor() as i32);
                shared::awa::column(b, m)
            });
            if let Some(up) = awa_now.filter(|_| !self.in_awa && self.mode != shared::rules::SPECTATOR) {
                crate::sounds::server(shared::proto::sound::AWA, if up { 0 } else { 1 }, self.pos);
            }
            self.in_awa = awa_now.is_some();
            if in_fluid {
                // Archimede : on flotte a peine, plus mal si l'on est charge ; « sauter » nage vers le haut, se baisser, vers le fond.
                // Dans une colonne de bulles, elles portent (ou tirent au fond), quoi qu'on fasse ; au sommet d'une
                // colonne montante, sous l'air, elles jettent hors de l'eau (BubbleColumnBlock.entityInside).
                let column = [1.2f32, 0.1].iter().find_map(|dy| {
                    let (x, y, z) = (self.pos.x.floor() as i32, (self.pos.y + dy).floor() as i32, self.pos.z.floor() as i32);
                    let (b, m) = self.world.block(x, y, z);
                    shared::awa::column(b, m).map(|up| (up, self.world.block(x, y + 1, z).0 == shared::blocks::AIR))
                });
                let rise = match column {
                    // Dans le jet d'une funki-ishi, on est porte vers le haut.
                    _ if !in_lava && self.in_geyser() => shared::kanketsu::LIFT,
                    Some((up, top)) if !in_lava => shared::awa::push(up, top),
                    _ => {
                        let part = trempe as f64 / height as f64;
                        let lest = if self.mode == shared::rules::CREATIVE { 0.0 } else { self.charge };
                        let rho = match bain {
                            Some((LAVA, _)) => 2.6,
                            Some((BRUT, _)) => 0.87,
                            _ => 1.0,
                        };
                        shared::physics::flotte(part, rho, lest, jump as i32 as f64 - down as i32 as f64) as f32
                    }
                };
                let (end_y, mid_y) = ease(self.vel.y, rise + drift.y, keep);
                (self.vel.y, self.vel_end.y) = (mid_y, end_y);
                // Contre une berge, un coup de rein permet de se hisser sur le bloc.
                if jump && self.hit_wall && self.rebord(wish, trempe as f64 + 0.3) {
                    (self.vel.y, self.vel_end.y) = (shared::physics::HISSE as f32, shared::physics::HISSE as f32);
                }
            } else {
                // La pesanteur, et l'air qui freine (voir `physics::tombe`). Un saut monte d'un demi-metre ; un metre, on s'y hisse.
                // Espace tenu, on ressaute une demi-seconde apres le saut precedent.
                self.jump_cd -= dt;
                if !jump {
                    self.jump_cd = 0.0;
                }
                if jump && self.on_ground && self.jump_cd <= 0.0 {
                    // Saut du lievre : 0,1 bloc par tick d'elan en plus par niveau (le saut de base vaut 0,42).
                    let jump = self.attr(false, self.me, shared::zokusei::JUMP_STRENGTH, 0.42) as f32;
                    self.vel.y = shared::physics::SAUT as f32 * (jump + self.fx_all().jump_bonus() as f32) / 0.42 * (shared::portage::allure(self.charge) as f32).sqrt();
                    // Le mizuame colle aux pieds : on saute moitie moins haut.
                    if self.world.block_at(self.pos - Vec3::Y * 0.1) == shared::blocks::MIZUAME_BLOCK {
                        self.vel.y *= 0.5;
                    }
                    self.jump_cd = 0.5;
                    self.net.send(ClientMsg::Jump);
                    if sprint {
                        self.vel.x += fwd.x * 0.6;
                        self.vel.z += fwd.z * 0.6;
                        self.vel_end += Vec3::new(fwd.x, 0.0, fwd.z) * 0.6;
                    }
                }
                // Chute de plume : en descendant, la pesanteur tombe a 0,01 au lieu de 0,08 (on ne depasse
                // pas 10 blocs par seconde). Levitation : on monte d'un bloc par seconde et par niveau.
                let (end_y, mid_y) = if let Some(a) = self.fx(shared::effects::LEVITATION) {
                    ease(self.vel.y, (a as f32 + 1.0) * 1.0, 0.8f32.powf(ticks))
                } else if self.fx(shared::effects::SLOW_FALLING).is_some() && self.vel.y <= 0.0 {
                    ease(self.vel.y, -9.8, fall_keep.powf(ticks))
                } else {
                    let g = shared::physics::G * self.my_attr_k(shared::zokusei::GRAVITY) as f64 * self.pesanteur(self.pos.as_dvec3());
                    let (fin, mi) = shared::physics::tombe(self.vel.y as f64, g, shared::physics::LIMITE, dt as f64);
                    (fin as f32, mi as f32)
                };
                (self.vel.y, self.vel_end.y) = (mid_y, end_y);
                // Contre un rebord a hauteur de taille, on se hisse : d'autant plus lentement qu'on est charge.
                if jump && self.hit_wall && self.rebord(wish, shared::physics::REBORD) {
                    let v = shared::physics::HISSE as f32 * shared::portage::allure(self.charge) as f32;
                    (self.vel.y, self.vel_end.y) = (v, v);
                }
                // Le jet d'une funki-ishi porte jusqu'a son sommet, cinq fois la hauteur de l'eau.
                if self.in_geyser() {
                    let lift = shared::kanketsu::LIFT;
                    (self.vel.y, self.vel_end.y) = (self.vel.y.max(lift), self.vel_end.y.max(lift));
                }
                self.vent_sur_moi(dt);
                // Pose au sol, on appuie assez pour le toucher a chaque image. Sans cela, quand les images
                // se suivent de pres, la gravite d'une seule ne suffit pas : le corps decolle une image sur
                // deux, et tremble.
                if self.on_ground && self.vel.y <= 0.0 {
                    self.vel.y = self.vel.y.min(-0.005 / dt.max(1e-4));
                }
            }
            // Echelle de corde : on monte en sautant ou en avancant contre le mur, on reste accroche
            // accroupi, et sinon on descend doucement, sans prendre de vitesse.
            let ladder = [0.1, 1.2].into_iter().any(|dy| shared::blocks::climbable(self.world.block_at(self.pos + Vec3::Y * dy)));
            // Le piolet en main tient a une paroi de glace ou de neige dure, comme a une echelle (jamais au plafond).
            let piolet = self.inv.get(self.sel).copied().flatten().map(|s| s.id);
            let ladder = ladder || shared::suisse::montagne::accroche(piolet, [self.pos.x as f64, self.pos.y as f64, self.pos.z as f64], |q| self.world.block(q[0], q[1], q[2]).0);
            // Dans l'ashiba, on monte de meme, mais accroupi on descend (sans prendre de vitesse).
            let scaffold = [0.1, 1.2].into_iter().any(|dy| self.world.block_at(self.pos + Vec3::Y * dy) == shared::ashiba::ASHIBA);
            if ladder && !in_fluid {
                let climb = jump || (self.hit_wall && wish.length() > 0.1);
                let vy = if climb { 3.0 } else if self.sneaking && !scaffold { 0.0 } else { self.vel.y.max(-3.0) };
                (self.vel.y, self.vel_end.y) = (vy, vy);
            }
            if bush && !in_fluid {
                (self.vel.y, self.vel_end.y) = (self.vel.y.max(-1.2), self.vel_end.y.max(-1.2));
            }
            // Dans la toile : on tombe a 1,57 x le facteur bloc par seconde, on ne saute qu'a son facteur.
            if web {
                let (lo, hi) = (-1.57 * web_k.1, 9.25 * web_k.1);
                (self.vel.y, self.vel_end.y) = (self.vel.y.clamp(lo, hi), self.vel_end.y.clamp(lo, hi));
            }
            // Dans la neige poudreuse (PowderSnowBlock.entityInside, makeStuckInBlock 0,9 et 1,5) : aucun elan d'un tick a
            // l'autre ; chaque pas ne vaut que 0,9 de la poussee (1,8 bloc par seconde au fond, 0,36 en s'enfoncant) ; on
            // coule a 2,35 blocs par seconde ; avec des bottes de cuir, sauter fait remonter, comme a une echelle.
            let powder = shared::kori::in_powder(|q| self.world.block(q[0], q[1], q[2]).0, [self.pos.x as f64, self.pos.y as f64, self.pos.z as f64], half_w as f64, height as f64);
            if powder && !in_fluid && !self.fly {
                let pace = speed / 4.317 * if self.on_ground { 1.8 } else { 0.36 };
                let flat = Vec3::new(wish.x, 0.0, wish.z) * pace;
                let boots = shared::kori::boots_walk(self.armor.get(3).copied().flatten()) || shared::usa::habits::pied_leger(&self.armor);
                let vy = if boots && jump { 6.0 } else { -2.35 };
                self.vel = Vec3::new(flat.x, vy, flat.z);
                self.vel_end = self.vel;
            }
        }
        if self.mode == shared::rules::SPECTATOR {
            // Un spectateur traverse les murs.
            self.pos += self.vel * dt;
            (self.on_ground, self.hit_wall) = (false, false);
        } else {
            if self.sneaking && self.on_ground && self.vel.y <= 0.0 {
                // Le pas qui ferait quitter le sol est retenu, un axe apres l'autre.
                if !self.stands(self.pos + Vec3::X * self.vel.x * dt) {
                    self.vel.x = 0.0;
                }
                if !self.stands(self.pos + Vec3::new(self.vel.x, 0.0, self.vel.z) * dt) {
                    self.vel.z = 0.0;
                }
            }
            let walking = !self.fly && !self.gliding;
            let before = self.pos;
            let falling = self.vel.y;
            let pushed = self.vel;
            let step = if walking { self.attr(false, self.me, shared::zokusei::STEP_HEIGHT, shared::physics::STEP) as f32 } else { 0.0 };
            // Debout sur un ittan-momen, on suit ses deplacements.
            if let Some((id, last)) = self.deck.take() {
                if let Some(m) = self.mobs.get(&id) {
                    self.pos += m.shown - last;
                }
            }
            // Accroupi, l'ashiba ne porte pas : on descend au travers ; debout, des bottes de cuir tiennent sur la neige
            // poudreuse.
            let (avant, tombe) = (self.pos.y, self.vel.y < 0.0);
            let r = if self.sneaking {
                move_body(&shared::physics::Descending(&self.world), &mut self.pos, &mut self.vel, half_w, height, step, dt)
            } else if shared::kori::boots_walk(self.armor.get(3).copied().flatten()) || shared::usa::habits::pied_leger(&self.armor) {
                move_body(&shared::physics::PowderWalker(&self.world), &mut self.pos, &mut self.vel, half_w, height, step, dt)
            } else {
                move_body(&self.world, &mut self.pos, &mut self.vel, half_w, height, step, dt)
            };
            // Pose en pleine roche (une commande vers les profondeurs de la Terre), le corps y reste : la collision le
            // ferait remonter bloc apres bloc.
            if tombe && self.pos.y > avant + 0.01 && shared::terre::globe(self.dim) && shared::physics::d::overlaps(&self.world, self.pos.as_dvec3(), half_w as f64, height as f64) {
                self.pos.y = avant;
            }
            // Une chute qui fait mal (plus de trois blocs) : le bruit du bloc ou l'on retombe.
            let sol = self.world.block_at(self.pos - Vec3::Y * 0.2);
            let doux = sol == shared::blocks::MOCHI_BLOCK || sol == shared::blocks::SARU || sol == shared::blocks::MIZUAME_BLOCK || shared::dyes::futon_color(sol).is_some();
            if r.on_ground && !self.on_ground && walking && falling < -7.0 && !doux && !self.world.water_at(self.pos + Vec3::Y * 0.1) {
                sounds::atterrit(sol, falling);
            }
            self.on_ground = r.on_ground;
            self.hit_wall = r.hit_wall;
            self.marcher_sur_les_engins(half_w, height);
            self.se_serrer(half_w, height, dt);
            // Le dos d'un ittan-momen adulte porte comme un bloc (sa boite de 4 x 4 x 4) : on s'y pose en tombant.
            if walking && self.vel.y <= 0.0 {
                let reach = 2.0 + half_w;
                let deck = self.mobs.iter().filter(|(_, m)| m.kind == mk::ITTAN_MOMEN && !m.baby).find(|(_, m)| {
                    let top = m.shown.y + 4.0;
                    (self.pos.x - m.shown.x).abs() < reach && (self.pos.z - m.shown.z).abs() < reach && self.pos.y <= top + 0.02 && before.y.max(self.pos.y) >= top - 0.6
                });
                if let Some((&id, m)) = deck {
                    self.pos.y = m.shown.y + 4.0;
                    self.vel.y = 0.0;
                    self.on_ground = true;
                    self.deck = Some((id, m.shown));
                }
            }
            // La bordure reglable : qui etait dedans n'en sort pas (le mur arrete comme un bloc).
            if !self.border.untouched() {
                let (a, b) = (self.abs(before), self.abs(self.pos));
                if self.border.distance(a[0], a[2]) >= 0.0 && self.border.distance(b[0], b[2]) < half_w as f64 {
                    let (x, z) = self.border.clamp(b[0], b[2], half_w as f64);
                    let back = self.loc([x, b[1], z]);
                    if (back.x - self.pos.x).abs() > 1e-4 {
                        self.vel.x = 0.0;
                    }
                    if (back.z - self.pos.z).abs() > 1e-4 {
                        self.vel.z = 0.0;
                    }
                    (self.pos.x, self.pos.z) = (back.x, back.z);
                    self.hit_wall = true;
                }
            }
            // G22 : le rebond (attribut, 0 sans ecart) renvoie ce qui heurte un mur ou le sol, a sa part (sauf accroupi),
            // comme restituteMovementAfterCollisions.
            let spring = self.attr(false, self.me, shared::zokusei::BOUNCINESS, 0.0) as f32;
            if spring > 0.0 && !self.sneaking {
                if r.hit_wall && pushed.x.abs() > 0.05 && self.vel.x.abs() < 1e-4 {
                    self.vel.x = -pushed.x * spring;
                    self.vel_end.x = self.vel.x;
                }
                if r.hit_wall && pushed.z.abs() > 0.05 && self.vel.z.abs() < 1e-4 {
                    self.vel.z = -pushed.z * spring;
                    self.vel_end.z = self.vel.z;
                }
                if r.on_ground && falling < -1.6 {
                    self.vel.y = -falling * (1.0 - (1.0 - 0.98) * self.attr(false, self.me, shared::zokusei::AIR_DRAG_MODIFIER, 1.0) as f32).clamp(0.0, 1.0) * spring;
                    self.vel_end.y = self.vel.y;
                    self.on_ground = false;
                }
            }
            // Sur le mochi, on rebondit d'autant qu'on tombait (sauf accroupi), comme sur le slime de Minecraft.
            if r.on_ground && falling < -2.0 && !self.sneaking && self.world.block_at(self.pos - Vec3::Y * 0.1) == shared::blocks::MOCHI_BLOCK {
                self.vel.y = -falling;
                self.vel_end.y = -falling;
                self.on_ground = false;
            }
            // Sur un futon, on rebondit des trois quarts de sa vitesse, si l'on tombait plus vite que la pesanteur ne tire
            // en un tick (sauf accroupi) ; la natte goza, elle, ne rend rien ; le saru-no-koshikake, comme le futon.
            let springy = |b: shared::items::Id| shared::dyes::futon_color(b).is_some() || b == shared::blocks::SARU;
            if r.on_ground && falling < -1.6 && !self.sneaking && springy(self.world.block_at(self.pos - Vec3::Y * 0.1)) {
                if self.world.block_at(self.pos - Vec3::Y * 0.1) == shared::blocks::SARU {
                    sounds::evenement("block.shelf_mushroom.bounce", 0.7);
                }
                self.vel.y = -falling * 0.75;
                self.vel_end.y = -falling * 0.75;
                self.on_ground = false;
            }
            // Contre un bloc de mizuame, on glisse lentement (un vingtieme de bloc par tick au plus).
            if r.hit_wall && !r.on_ground && self.vel.y < -1.0 {
                let side = [Vec3::X, -Vec3::X, Vec3::Z, -Vec3::Z].iter().any(|d| self.world.block_at(self.pos + *d * (half_w + 0.05) + Vec3::Y * 0.5) == shared::blocks::MIZUAME_BLOCK);
                if side {
                    sounds::glisse();
                    self.vel.y = -1.0;
                    self.vel_end.y = -1.0;
                }
            }
            // Aide au developpement : EPICUBE_MESURE=1 ecrit la hauteur et la longueur de chaque saut.
            if std::env::var_os("EPICUBE_MESURE").is_some() {
                if !self.on_ground {
                    let from = *self.leap.get_or_insert(before);
                    self.leap_top = self.leap_top.max(self.pos.y - from.y);
                } else if let Some(from) = self.leap.take() {
                    if self.leap_top < 0.01 {
                        println!("decollage sans saut : le corps a quitte le sol une image");
                    } else {
                        println!("saut : {:.3} bloc de haut, {:.2} de long", self.leap_top, Vec3::new(self.pos.x - from.x, 0.0, self.pos.z - from.z).length());
                    }
                    self.leap_top = 0.0;
                }
            }
            if walking {
                // Le corps a avance a sa vitesse moyenne ; il repart a sa vitesse de fin d'image, sauf sur
                // les axes ou un bloc l'a arrete.
                for k in 0..3 {
                    if self.vel[k] != 0.0 {
                        self.vel[k] = self.vel_end[k];
                    }
                }
            }
        }
        if self.on_ground && !self.fly {
            self.bob += Vec3::new(self.vel.x, 0.0, self.vel.z).length() * dt * 1.9;
        }

        // La planete (lot P2 du plan Terre) : sorti de sa face, le joueur passe sur la voisine ; dans l'espace, il n'a
        // pas bouge, et sa vitesse comme son regard gardent leur direction.
        if self.world.planete {
            if let Some(t) = shared::planete::mini::traverser(self.pos.as_dvec3()) {
                self.pos = t.pos.as_vec3();
                self.vel = (t.m * self.vel.as_dvec3()).as_vec3();
                self.yaw = t.lacet(self.yaw as f64) as f32;
            }
        }
        self.rebase_if_far();
        self.send_acc += dt;
        if self.send_acc >= 1.0 / TPS as f32 {
            self.send_acc = 0.0;
            self.net.send(ClientMsg::Pos {
                pos: self.abs(self.pos),
                yaw: self.yaw as f64,
                pitch: self.pitch as f64,
                on_ground: self.on_ground && !self.fly,
            });
        }
        sprint && wish != Vec3::ZERO
    }

    /// Les neuf chunks autour de `key`, dans l'ordre de `relight::Area` et de `mesh::mesh_sections`.
    fn around(key: (i32, i32)) -> [(i32, i32); 9] {
        std::array::from_fn(|k| (key.0 + k as i32 % 3 - 1, key.1 + k as i32 / 3 - 1))
    }

    /// La lumiere gardee des neuf chunks autour de `key`, si elle est toute la.
    fn lights_around(&self, key: (i32, i32)) -> Option<[Arc<lumiere::Light>; 9]> {
        let around = Self::around(key);
        if around.iter().any(|k| !self.light.contains_key(k)) {
            return None;
        }
        Some(std::array::from_fn(|k| Arc::clone(&self.light[&around[k]])))
    }

    /// Un bloc vient de changer en (`lx`, `y`, `lz`) du chunk `key` (n° 85, 86, 93) : sa lumiere est tenue a jour sur
    /// place, et les tranches qu'il touche (lui, ses voisins et les cases dont la lumiere change) seront remaillees
    /// dans cette image (`remesh`). Faux si la lumiere des neuf chunks n'est pas toute la : ils sont alors refaits en
    /// entier par les fils de maillage.
    fn relight_here(&mut self, key: (i32, i32), (lx, y, lz): (i32, i32, i32), old: (B, u8), light: bool) -> bool {
        // Aide au developpement : EPICUBE_TRANCHES=non garde l'ancien chemin (tout refait par les fils), pour comparer.
        static OFF: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
        if *OFF.get_or_init(|| std::env::var("EPICUBE_TRANCHES").is_ok_and(|v| v == "non")) {
            return false;
        }
        let around = Self::around(key);
        if around.iter().any(|k| !self.light.contains_key(k) || !self.world.chunks.contains_key(k)) {
            return false;
        }
        let mut touched = Vec::new();
        if light {
            let mut taken: Vec<Arc<lumiere::Light>> = around.iter().filter_map(|k| self.light.remove(k)).collect();
            {
                let mut it = taken.iter_mut().map(Arc::make_mut);
                let lights: [&mut lumiere::Light; 9] = std::array::from_fn(|_| it.next().expect("neuf lumieres"));
                let chunks: [&Chunk; 9] = std::array::from_fn(|k| &*self.world.chunks[&around[k]]);
                touched = relight::relight(&mut relight::Area { chunks, light: lights }, (lx, y, lz), old);
            }
            for (k, l) in around.iter().zip(taken) {
                self.light.insert(*k, l);
            }
        }
        // Une case touche sa tranche, et celles d'a cote quand elle en borde une (le maillage lit un bloc autour).
        let sections = &mut self.sections;
        let mut mark = |x: i32, y: i32, z: i32| {
            let side = |v: i32, m: i32| -> [Option<i32>; 3] { [Some(0), (v.rem_euclid(m) == 0).then_some(-1), (v.rem_euclid(m) == m - 1).then_some(1)] };
            for dx in side(x, 16).into_iter().flatten() {
                for dy in side(y, 16).into_iter().flatten() {
                    for dz in side(z, 16).into_iter().flatten() {
                        let (ax, ay, az) = (x + dx, y + dy, z + dz);
                        if !(0..H as i32).contains(&ay) {
                            continue;
                        }
                        let k = (key.0 + ax.div_euclid(16), key.1 + az.div_euclid(16));
                        *sections.entry(k).or_default() |= 1 << (ay / 16);
                    }
                }
            }
        };
        mark(lx, y, lz);
        for (x, y, z) in touched {
            mark(x, y, z);
        }
        true
    }

    /// Maillages : on recupere ceux que les fils de travail ont termines, on remaille ici les tranches touchees par
    /// un bloc, puis on confie aux fils les chunks a refaire, les blocs modifies d'abord, les plus proches du joueur
    /// ensuite.
    fn remesh(&mut self, gfx: &mut Gfx, dt: f32) {
        // n° 140 : quand les premiers chunks sont dans la carte (mesure du demarrage).
        for (n, what) in [(1usize, "premier chunk dans la carte"), (100, "cent chunks dans la carte")] {
            if self.noted < n && gfx.meshes.len() >= n {
                self.noted = n;
                demarrage::note(what);
            }
        }

        self.refleter();
        let start = Instant::now();
        // n° 30 : l'envoi a la carte prend au plus un quart de l'image (entre 0,25 et 2 ms) ; 6 ms quand beaucoup de
        // chunks attendent (arrivee dans le monde, teleportation).
        let budget = if self.dirty.len() > 64 { Duration::from_millis(6) } else { Duration::from_secs_f32((dt / 4.0).clamp(0.000_25, 0.002)) };
        while let Some(done) = self.mesher.poll() {
            // Resultat d'un autre monde, ou d'un chunk decharge entre-temps : il ne sert plus.
            if done.epoch == self.epoch && self.world.chunks.contains_key(&done.key) {
                if let Some(m) = done.mesh {
                    // Sur la planete, la bande d'air au bord des faces ne se dessine pas : elle ne fait que refleter.
                    if !self.world.planete || shared::planete::mini::chunk_sur_face(done.key.0, done.key.1) {
                        gfx.upload(done.key, &m);
                    }
                    match m.pieds.as_ref().filter(|l| !l.is_empty()) {
                        Some(l) => self.pieds.insert(done.key, l.clone()),
                        None => self.pieds.remove(&done.key),
                    };
                    // Des tranches ont change ici pendant ce maillage : on les refait, avec la lumiere d'ici.
                    let redo = self.since.remove(&done.key).unwrap_or(0);
                    if !m.light.is_empty() && (redo == 0 || !self.light.contains_key(&done.key)) {
                        self.light.insert(done.key, Arc::new(m.light));
                    }
                    if redo != 0 {
                        *self.sections.entry(done.key).or_default() |= redo;
                    }
                }
            }
            // L'envoi a la carte graphique a un cout : on n'y passe pas plus d'une fraction d'image.
            if start.elapsed() > budget {
                break;
            }
        }
        // A la surface, les teintes des pays se lisent dans le chunk du monde (le client dessine autour de son origine).
        let (seed, origin, surface, bas, quand) = (self.graine(), self.origin, shared::terre::jour(self.dim), self.fenetre, self.saison());
        let tint = |k: (i32, i32)| surface.then_some(mesh::Lieu { seed, chunk: (k.0 + origin[0] / 16, k.1 + origin[1] / 16), bas, quand });
        // Tous les cinq jours, les arbres changent : ils se redessinent.
        let avant = std::mem::replace(&mut self.saison_vue, quand);
        if avant != quand && self.les_arbres_changent(avant, quand) {
            let all: Vec<(i32, i32)> = self.world.chunks.keys().copied().collect();
            self.dirty.extend(all);
        }
        // n° 93 et 94 : les tranches touchees par un bloc, maillees ici dans la meme image, les plus proches d'abord,
        // 2 ms au plus ; plus loin que trois chunks, ou sans la lumiere des voisins, le chunk entier part aux fils.
        if !self.sections.is_empty() {
            let (pcx, pcz) = chunk_of(self.pos);
            let mut todo: Vec<(i32, (i32, i32), u32)> = self.sections.drain().map(|(k, m)| ((k.0 - pcx).pow(2) + (k.1 - pcz).pow(2), k, m)).collect();
            todo.sort_unstable();
            let t = Instant::now();
            for (d, key, mask) in todo {
                if t.elapsed() > Duration::from_millis(2) {
                    *self.sections.entry(key).or_default() |= mask;
                    continue;
                }
                if !self.world.chunks.contains_key(&key) {
                    continue;
                }
                let around = Self::around(key);
                let ready = d <= 9 && gfx.meshes.contains_key(&key) && around.iter().all(|k| self.world.chunks.contains_key(k) && self.light.contains_key(k));
                if !ready {
                    self.urgent.insert(key);
                    continue;
                }
                let chunks: HashMap<(i32, i32), &Chunk> = around.iter().map(|k| (*k, &*self.world.chunks[k])).collect();
                let lights: [&lumiere::Light; 9] = std::array::from_fn(|k| &*self.light[&around[k]]);
                let tints = tint(key).map(mesh::Tints::de);
                if let Some(mut m) = mesh::mesh_sections(&chunks, key.0, key.1, tints.as_ref(), Some(lights), mask) {
                    m.packed = Some(gfx::pack(&m, key.0 as f32 * 16.0, key.1 as f32 * 16.0));
                    if let Some(l) = m.pieds.take() {
                        self.pieds.insert(key, l);
                    }
                    // n° 2 : refait plusieurs fois par tranches, le chunk repart en entier (ses sommets en trop s'en vont).
                    let dessine = !self.world.planete || shared::planete::mini::chunk_sur_face(key.0, key.1);
                    if dessine && gfx.upload_sections(key, &m, mask) {
                        self.urgent.insert(key);
                    }
                    if self.mesher.busy(key) {
                        *self.since.entry(key).or_default() |= mask;
                    }
                }
            }
        }
        let chunks = &self.world.chunks;
        // Un chunk deja en cours de maillage attend son resultat avant de repartir, pour ne pas se doubler.
        let urgent: Vec<(i32, i32)> = self.urgent.iter().copied().filter(|k| !self.mesher.busy(*k)).collect();
        for key in urgent {
            self.urgent.remove(&key);
            self.dirty.remove(&key);
            if chunks.contains_key(&key) {
                let lights = self.lights_around(key);
                self.mesher.submit(key, self.epoch, &self.world.chunks, true, tint(key), lights);
            }
        }
        let has_all = |&(cx, cz): &(i32, i32)| (-1..=1).all(|dz| (-1..=1).all(|dx| chunks.contains_key(&(cx + dx, cz + dz))));
        // n° 52 (mesure du demarrage) : la vue entiere recue, et plus aucun chunk qui pourrait etre maille n'attend
        // (ceux du bord attendent un voisin).
        if self.noted == 100 && demarrage::on() && chunks.len() >= 3 * (self.view as usize).pow(2) && !self.dirty.iter().any(has_all) {
            self.noted = 101;
            demarrage::note(&format!("{} chunks recus, tous maillés", chunks.len()));
        }
        if self.dirty.is_empty() || !self.mesher.has_room() {
            return;
        }
        let (pcx, pcz) = chunk_of(self.pos);
        self.dirty.retain(|k| chunks.contains_key(k));
        // Lot C5 : une colonne (ou sa voisine) qui recoit encore des cubes attend un peu.
        let clock = self.clock;
        self.calme.retain(|_, t| clock - *t < 0.12);
        let calme = &self.calme;
        let agite = |&(cx, cz): &(i32, i32)| !calme.is_empty() && (-1..=1).any(|dz| (-1..=1).any(|dx| calme.contains_key(&(cx + dx, cz + dz))));
        // n° 97 : un chunk a refaire hors de la vue attend le retour du joueur (il reste a refaire).
        let reach = (self.view as i32 + 1).pow(2);
        let mut ready: Vec<(i32, (i32, i32))> = self
            .dirty
            .iter()
            .filter(|k| has_all(k) && !self.mesher.busy(**k) && !agite(k))
            .map(|&(cx, cz)| ((cx - pcx).pow(2) + (cz - pcz).pow(2), (cx, cz)))
            .filter(|&(d, _)| d <= reach)
            .collect();
        ready.sort_unstable();
        for (_, key) in ready {
            if !self.mesher.has_room() {
                break;
            }
            let lights = self.lights_around(key);
            self.mesher.submit(key, self.epoch, &self.world.chunks, false, tint(key), lights);
            self.dirty.remove(&key);
        }
    }

    /// Nuages d'anime : grappes de boules blanches face a la camera, qui derivent lentement.
    /// Les nuages gardes sur la carte (n° 42 et 43) : refaits seulement quand la camera s'est deplacee de plus de
    /// trois cellules (ou que leur portee change), pas a chaque image ; le shader les fait deriver et tourner vers
    /// la camera. Ils sont ranges en seize secteurs autour de la camera, et seuls ceux dans le champ sont dessines.
    fn keep_clouds(&mut self, gfx: &mut Gfx, eye: Vec3, range: f32, fast: bool) {
        let drift = self.clock * 0.9;
        let (ci, cj) = (((eye.x + drift) / CLOUD_CELL).floor() as i32, (eye.z / CLOUD_CELL).floor() as i32);
        let reach = range.ceil() as u32;
        let fresh = match self.kept_clouds {
            Some((i, j, r, f)) => (i - ci).abs() > 3 || (j - cj).abs() > 3 || r != reach || f != fast,
            None => true,
        };
        if !fresh {
            gfx.keep(gfx::Kept::Clouds, self.kept_clouds_ver, &[], &[], -drift);
            return;
        }
        self.kept_clouds = Some((ci, cj, reach, fast));
        // Trois cellules de plus de chaque cote : la camera peut s'en eloigner d'autant avant qu'on les refasse.
        let n = (range / CLOUD_CELL).ceil() as i32 + 4;
        let (u, v) = atlas::tile_uv(t::PUFF);
        let (e, m) = (1.0 / 32.0, 0.6 / atlas::AT as f32);
        let uvs = [[u + m, v + e - m], [u + e - m, v + e - m], [u + e - m, v + m], [u + m, v + m]];
        let corners = [[0u8, 0u8], [255, 0], [255, 255], [0, 255]];
        let center = Vec3::new((ci as f32 + 0.5) * CLOUD_CELL, CLOUD_Y, (cj as f32 + 0.5) * CLOUD_CELL);
        let mut sectors: Vec<Vec<Vtx>> = vec![Vec::new(); 16];
        for j in cj - n..=cj + n {
            for i in ci - n..=ci + n {
                if fbm2(i as f32 * 0.11, j as f32 * 0.11, 4242, 3) < 0.16 {
                    continue;
                }
                let h = hash(i, 0, j, 99);
                let rnd = |k: u32| ((h >> (k * 6)) & 63) as f32 / 63.0;
                let c = Vec3::new((i as f32 + rnd(0)) * CLOUD_CELL, if fast { CLOUD_Y } else { CLOUD_Y + rnd(1) * 8.0 }, (j as f32 + rnd(2)) * CLOUD_CELL);
                let r = 7.0 + rnd(3) * 7.0;
                let a = (c.z - center.z).atan2(c.x - center.x);
                let k = (((a / std::f32::consts::TAU + 0.5) * 16.0) as usize).min(15);
                for q in [0, 1, 2, 0, 2, 3] {
                    sectors[k].push(Vtx { pos: c.to_array(), uv: uvs[q], color: [255, 255, 255, 240], light: [255, 0, 0, gfx::CLOUD], tint: [(r * 8.0) as u8, corners[q][0], corners[q][1], if fast { 255 } else { 0 }] });
                }
            }
        }
        let mut out = Vec::new();
        let mut parts = Vec::new();
        for sec in sectors {
            if sec.is_empty() {
                continue;
            }
            let (mut lo, mut hi) = (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN));
            for v in &sec {
                lo = lo.min(Vec3::from(v.pos));
                hi = hi.max(Vec3::from(v.pos));
            }
            // Un nuage deborde de son centre de son rayon (14 au plus).
            let start = out.len() as u32;
            out.extend_from_slice(&sec);
            parts.push(gfx::Part { range: start..out.len() as u32, lo: lo - Vec3::splat(14.0), hi: hi + Vec3::splat(14.0) });
        }
        self.kept_clouds_ver += 1;
        gfx.keep(gfx::Kept::Clouds, self.kept_clouds_ver, &out, &parts, -drift);
    }

    /// Le ciel garde sur la carte (n° 41) : la voute, les etoiles, le soleil et la lune, autour de la camera et a
    /// l'angle zero ; le shader (`vs_sky`) les tourne, colore la voute et fait scintiller les etoiles.
    fn build_sky(&self, celestial: bool) -> Vec<Vtx> {
        let mut out = Vec::new();
        push_sky_dome(&mut out, Vec3::ZERO, [0.0; 3], [1.0; 3]);
        // La voute : le blanc prend la couleur de l'horizon, le noir celle du zenith.
        for v in &mut out {
            v.light[3] = if v.color[0] > 127 { gfx::DOME_LOW } else { gfx::DOME_HIGH };
        }
        if celestial {
            let terre = shared::terre::globe(self.dim);
            // Les etoiles de la Terre : chacune sa place, son eclat et sa couleur.
            let vraies = if terre { shared::planete::etoiles::toutes() } else { Vec::new() };
            // Et les planetes qu'on voit a l'oeil nu, ou elles sont ce jour-la : elles ne scintillent pas.
            let planetes = if terre { shared::planete::astres::planetes(self.ciel_terre().jd).to_vec() } else { Vec::new() };
            let point = |dir: glam::DVec3, magnitude: f64, [r, g, b]: [u8; 3], fixe: u8| {
                let k = 10f64.powf(-0.12 * magnitude);
                (dir.as_vec3(), (0.07 + 0.13 * k) as f32, [r, g, b, (430.0 * k).clamp(55.0, 255.0) as u8], fixe)
            };
            let vraies = vraies.iter().map(|e| point(e.dir, e.magnitude, e.couleur, 0)).chain(planetes.iter().map(|p| point(p.dir, p.magnitude, p.couleur, 255)));
            let autres = self.stars.iter().enumerate().take(if terre { 0 } else { usize::MAX }).map(|(i, d)| (*d, 0.18 + (i % 3) as f32 * 0.08, [255; 4], 0));
            for (i, (d, taille, teinte, fixe)) in autres.chain(vraies).enumerate() {
                let start = out.len();
                // (Un carre de deux pixels est un point ; plus gros, on en verrait les coins.)
                if terre && taille > 0.16 {
                    push_eclat(&mut out, d, 95.0, taille, teinte);
                } else {
                    push_sky_quad(&mut out, Vec3::ZERO, d, 95.0, taille, teinte, t::WHITE);
                }
                for v in &mut out[start..] {
                    v.light[3] = gfx::STAR;
                    v.tint = [(i % 256) as u8, (i / 256) as u8, fixe, 255];
                }
            }
            // Le soleil et la lune de la Terre : `ciel.wgsl` les dessine, a leur vraie taille.
            if !terre && shared::terre::jour(self.dim) {
                let start = out.len();
                let sun = Vec3::new(1.0, 0.0, 0.25).normalize();
                push_sky_quad(&mut out, Vec3::ZERO, sun, 90.0, 11.0, [255, 255, 255, 255], t::SUN);
                // La lune et ses huit phases (pleine, gibbeuse, quartier, croissant, nouvelle, puis a rebours,
                // retournees). La pluie la voile.
                let phase = (self.day % 8) as usize;
                let tile = PHASES[phase];
                let a = if phase == 4 { 255 / 8 } else { 255 };
                push_sky_quad_m(&mut out, Vec3::ZERO, -sun, 90.0, 7.0, [255, 255, 255, a], tile, (1..=3).contains(&phase));
                for v in &mut out[start..] {
                    v.light[3] = gfx::ORB;
                }
            }
        }
        out
    }

    #[allow(clippy::too_many_arguments)]
    /// Aide au developpement : les gestes du script de demonstration (`EPICUBE_DEMO='commandes:@8;#touche KeyE'`) :
    /// `#tenir <touche>` et `#lacher`, `#touche <touche>` (`KeyE`, `Digit1`, `Escape`, `Backspace`, `F2` pour une capture...), `#souris <x>,<y>` (en
    /// pixels, gardee ensuite), `#clic`, `#clic-droit`, `#molette <crans>`, `#texte <lettres>`, `#photo <fichier.png>` (une capture de l'image),
    /// `#capture` (F2, a la taille des reglages, dans le dossier des captures).
    fn demo_input(&mut self, inp: &Input) -> Input {
        let mut t = inp.clone();
        for act in std::mem::take(&mut self.demo_acts) {
            let (verb, arg) = act.split_once(' ').unwrap_or((act.as_str(), ""));
            match verb {
                "touche" => match demo_key(arg) {
                    Some(k) => t.pressed.push(k),
                    None => eprintln!("[demo] touche inconnue : {arg}"),
                },
                "tenir" if arg == "gauche" => (t.lmb_click, self.demo_boutons[0]) = (true, true),
                "tenir" if arg == "droit" => (t.rmb_click, self.demo_boutons[1]) = (true, true),
                "tenir" => self.demo_tenue = demo_key(arg),
                "lacher" => (self.demo_tenue, self.demo_boutons) = (None, [false; 2]),
                "souris" => {
                    let xy: Vec<f32> = arg.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                    if let [x, y] = xy[..] {
                        self.demo_mouse = Some((x, y));
                    }
                }
                "clic" => (t.lmb_click, t.lmb) = (true, true),
                "clic-droit" => (t.rmb_click, t.rmb) = (true, true),
                "molette" => t.scroll += arg.parse::<f32>().unwrap_or(0.0),
                "texte" => t.text.push_str(arg),
                "photo" => self.demo_shot = Some(arg.to_string()),
                "capture" => self.demo_capture = true,
                // Sur la Terre : `#vers soleil`, `#vers lune`, ou un cap et une hauteur en degres (`#vers 270,10`).
                "vers" => {
                    let p = self.abs(self.pos);
                    let l = horizon::Lieu::new(p.into());
                    let c = self.ciel_terre();
                    let astre = |d: glam::DVec3| {
                        let d = l.axes.transpose() * d;
                        let d = l.s.inverse() * d;
                        (d.x.atan2(d.z) as f32, d.normalize().y.asin() as f32)
                    };
                    let v: Vec<f64> = arg.split(',').filter_map(|v| v.trim().parse().ok()).collect();
                    (self.yaw, self.pitch) = match (arg, &v[..]) {
                        ("soleil", _) => astre(c.vers_le_soleil()),
                        ("lune", _) => astre(c.vers_la_lune(l.oeil)),
                        (_, [cap, h]) => ((shared::planete::globe::nord(p[0], p[2]) - cap.to_radians()) as f32, h.to_radians() as f32),
                        _ => (self.yaw, self.pitch),
                    };
                }
                _ => eprintln!("[demo] geste inconnu : {act}"),
            }
        }
        if let Some(m) = self.demo_mouse {
            t.mouse = m;
        }
        t.keys.extend(self.demo_tenue);
        t.lmb |= self.demo_boutons[0];
        t.rmb |= self.demo_boutons[1];
        t
    }

    fn frame(&mut self, dt: f32, inp: &Input, gfx: &mut Gfx, grabbed: bool, active: bool, st: &Settings, models: &[Model], shapes: &items3d::Shapes) -> FrameOut {
        if self.keys != st.controls {
            self.keys = st.controls.clone();
        }
        // G16 : attaquer et utiliser a bascule (ToggleKeyMapping) : un clic les enclenche, le suivant les defait ; une
        // fenetre ouverte ou la souris rendue les defont.
        let toggled;
        let inp = if (st.toggle_attack || st.toggle_use) && grabbed && self.window == WindowKind::None {
            let mut t = inp.clone();
            if st.toggle_attack {
                self.attack_on ^= inp.lmb_click;
                t.lmb = self.attack_on;
            }
            if st.toggle_use {
                self.use_on ^= inp.rmb_click;
                t.rmb = self.use_on;
            }
            toggled = t;
            &toggled
        } else {
            (self.attack_on, self.use_on) = (false, false);
            inp
        };
        // Le script de demonstration joue des gestes du joueur : touches, souris, clics, molette, texte.
        let acted;
        let inp = if self.demo_acts.is_empty() && self.demo_mouse.is_none() && self.demo_tenue.is_none() && self.demo_boutons == [false; 2] {
            inp
        } else {
            acted = self.demo_input(inp);
            &acted
        };
        if let Some(p) = self.demo_shot.take() {
            gfx.capture = Some(p.into());
        }
        // La souris du script : la fenetre du jeu, sans le focus, garde le curseur capture ; on suit ce que le jeu veut.
        let grabbed = (if self.demo_mouse.is_some() { grabbed && self.want_grab() } else { grabbed }) && !self.bureau.ouvert;
        // Vague 5 des extensions : leurs actions en file, au rythme d'un joueur, et leurs gestes de cette image (des
        // touches et des clics du joueur, que le jeu traite comme les siens).
        self.ext_run_actions();
        let injected;
        let inp = match self.ext_inject(inp, grabbed && active) {
            Some(t) => {
                injected = t;
                &injected
            }
            None => inp,
        };
        prof::mark("reseau");
        let cam = self.relecture_avant();
        self.poll_net(gfx);
        self.relecture_apres(cam);
        prof::mark("jeu");
        self.clock += dt;
        self.border.tick((dt * 1000.0) as i64);
        self.play_songs();
        // Les etoffes des bannieres demandees a l'image d'avant entrent dans l'atlas.
        nobori::flush(gfx);
        // Les cartes ezu regardees qui ont change aussi.
        ezu::flush(gfx);
        self.spin = if self.fx(shared::effects::NAUSEA).is_some() { (self.spin + dt / 7.5).min(1.0) } else { (self.spin - dt).max(0.0) };
        // La pluie et l'orage viennent et s'en vont en cinq secondes (0,01 par tick, comme Minecraft).
        let step = dt * 0.2;
        self.rain = (self.rain + if self.rain_on { step } else { -step }).clamp(0.0, 1.0);
        // Une averse qui s'eloigne tombe encore un quart d'heure en face.
        self.averse = (self.averse - dt * self.echelle as f32 / 900.0).max(self.rain);
        self.thunder = (self.thunder + if self.thunder_on { step } else { -step }).clamp(0.0, 1.0);
        self.flash = (self.flash - dt).max(0.0);
        self.gronder(dt);
        self.maj_tempete(dt);
        self.sky_cols_t -= dt;
        if self.sky_cols_t <= 0.0 {
            self.sky_cols_t = 1.0;
            self.sky_cols.clear();
            self.sky_cols_gen += 1;
        }
        // Les effets s'ecoulent ici entre deux nouvelles du serveur (les effets sans fin restent a -1).
        for e in self.effects.iter_mut().filter(|e| e.2 > 0.0) {
            e.2 = (e.2 - dt * 20.0).max(0.0);
        }
        self.effects.retain(|e| e.2 != 0.0);
        let (w, h) = gfx.size();
        let s = st.fit(w, h);
        let mut pause = false;

        // Aides au developpement.
        if self.joined && self.demo.as_deref().is_some_and(|d| d.starts_with("ecriture")) {
            // L'ecran d'ecriture d'un panneau (« ecriture », ou « ecriture-ema » pour un ema) : on attend que les
            // panneaux de la vitrine soient charges, puis on ouvre le plus proche, comme le ferait le serveur.
            let ema = self.demo.as_deref() == Some("ecriture-ema");
            let eye = self.pos + Vec3::Y * self.eye_h();
            let near = self
                .signs
                .values()
                .flatten()
                .copied()
                .filter(|p| shared::woods::is_ema(self.world.block(p[0], p[1], p[2]).0) == ema)
                .map(|p| (p, (IVec3::from(p).as_vec3() + Vec3::splat(0.5)).distance(eye)))
                .filter(|(_, d)| *d < shared::kanban::REACH as f32)
                .min_by(|a, b| a.1.total_cmp(&b.1));
            if let Some((p, _)) = near {
                self.demo = None;
                self.inbox.push_back(ServerMsg::EditSign { pos: self.abs_cell(p), back: false });
            }
        } else if self.joined {
            match self.demo.take().as_deref() {
                Some("inventaire") | Some("armes") | Some("armure") | Some("creatif") => self.net.send(ClientMsg::OpenInventory),
                Some("infos") => {
                    self.debug = true;
                    self.chunk_borders = true;
                }
                // Pres de la bordure du monde : on affiche les coordonnees et on marche un peu.
                Some("lointain") => {
                    self.debug = true;
                    self.auto_walk = 1.5;
                }
                Some("marche") => self.auto_walk = 2.0,
                // L'ecran de jeu garni sans le serveur : des ofuda d'effets, un titre et son sous-titre, la barre, la
                // liste des joueurs ; ou l'ecran de mort.
                // Une rangee de tsubu devant soi, entretenue a chaque image : fumees, flammes, ki, portail, petales...
                // Un exploit qui glisse en haut a droite, tenu a sa premiere seconde.
                Some("sans-interface") => {
                    self.hide_hud = true;
                    self.demo = Some("sans-interface".into());
                }
                Some("exploit-annonce") => {
                    if let Some(e) = shared::emaki::find("story/mine_diamond") {
                        self.exploit_toasts = vec![(e, self.now() - 1.0)];
                    }
                    self.demo = Some("exploit-annonce".into());
                }
                Some("tsubu") => {
                    let look = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
                    let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
                    let kinds = [0u8, 1, 2, 3, 4, 5, 8, 9, 10, 13, 16, 17, 18, 21, 22];
                    for (k, kind) in kinds.iter().enumerate() {
                        let at = self.pos + Vec3::Y * 1.2 + look * 5.0 + right * (k as f32 - 7.0) * 0.7;
                        let pos = self.abs(at);
                        self.inbox.push_back(ServerMsg::Particles { kind: *kind, pos, delta: [0.12, 0.25, 0.12], speed: 0.0, count: 2 });
                    }
                    self.demo = Some("tsubu".into());
                }
                // Les sous-titres des sons (muets) : un bloc casse a gauche, un oni a droite, le tonnerre partout.
                Some("sons") => {
                    let (eye, right) = (self.pos + Vec3::Y * 1.6, Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin()));
                    audio::show_subtitle("Pierre brisée", Some(eye - right * 5.0));
                    audio::show_subtitle("Un oni grogne", Some(eye + right * 6.0));
                    audio::show_subtitle("Tonnerre", None);
                    audio::show_subtitle("Pas", Some(eye - Vec3::Y));
                    self.demo = Some("sons".into());
                }
                Some("ecran") => {
                    use shared::effects as fx;
                    use shared::proto::titles as t;
                    self.inbox.push_back(ServerMsg::Effects { list: vec![(fx::SPEED, 1, 1200), (fx::NIGHT_VISION, 0, 3600), (fx::REGENERATION, 2, 150), (fx::POISON, 0, 400), (fx::SLOWNESS, 0, -1)] });
                    self.inbox.push_back(ServerMsg::Titles { kind: t::TIMES, text: String::new(), times: [10, 2000, 20] });
                    self.inbox.push_back(ServerMsg::Titles { kind: t::SUBTITLE, text: "Le pont des nuages".into(), times: [0; 3] });
                    self.inbox.push_back(ServerMsg::Titles { kind: t::TITLE, text: "Takamagahara".into(), times: [0; 3] });
                    self.inbox.push_back(ServerMsg::Tab { players: vec![("Aiko".into(), 0, 42, 0, 0), ("Ren".into(), 1, 230, 0, 4), ("Kai".into(), 5, -1, 0, 0), ("Hana".into(), 2, 1400, 3, 1)] });
                    self.show_tab = true;
                }
                Some("mort") => {
                    self.inbox.push_back(ServerMsg::Died { message: "Aiko tombe de trop haut".into(), score: 42 });
                    self.hp = 0.0;
                }
                // Un cahier ouvert sur sa deuxieme page, et un autre en cours de signature ; des livres dans la main.
                Some(w @ ("livre" | "signature")) => {
                    let pages = vec!["Premier jour.\nLe village dort sous la neige.".into(), "Au matin, les grues sont revenues sur la riviere ; je les ai suivies jusqu'au torii du col, ou le vent sentait le cedre et la fumee des forges.\n\nDemain, la montagne.".into()];
                    let mut b = livre::BookScreen::open(shared::soshi::Book { author: "Ren".into(), pages, ..Default::default() }, false, None, 1);
                    b.signing = w == "signature";
                    b.sign_title = if b.signing { "Carnet du col".into() } else { String::new() };
                    self.book = Some(b);
                    self.inv[0] = Some(items::Stack::new(items::WRITABLE_BOOK, 1));
                    self.inv[1] = Some(items::Stack::new(items::WRITTEN_BOOK, 3));
                    self.mode = shared::rules::SURVIVAL;
                }
                // Chat ouvert sur une commande en cours de frappe, avec quelques lignes deja recues.
                Some("chat") => {
                    self.rules.cheats = true;
                    self.chat.push("<Ren> quelqu'un a vu le village au nord ?".into(), 0);
                    self.chat.push("Vous chuchotez à Ren : j'arrive".into(), 3);
                    self.chat.push("Commande inconnue : /voler. Tapez /aide.".into(), 2);
                    self.chat.show("/donner kat");
                }
                // Vitrine de circuits : elle est construite en contrebas, on la regarde de haut.
                Some("circuits") | Some("ferme") => self.pitch = -0.62,
                Some("village") => self.pitch = -0.2,
                // Des commandes au lancement, separees par des points-virgules : « commandes:/temps nuit;/meteo pluie » ;
                // « @8 » : les suivantes huit secondes apres le lancement.
                Some(d) if d.starts_with("commandes:") => {
                    let mut at = 0.0f32;
                    for line in d["commandes:".len()..].split(';').map(str::trim).filter(|l| !l.is_empty()) {
                        if let Some(t) = line.strip_prefix('@').and_then(|t| t.parse::<f32>().ok()) {
                            at = t;
                        } else if at <= 0.0 {
                            self.send_chat(line.to_string());
                        } else {
                            self.demo_later.push((self.clock + at, line.to_string()));
                        }
                    }
                }
                _ => {}
            }
        }
        (self.attack_indicator, self.text_bg, self.music_toast) = (st.attack_indicator, st.text_bg, st.music_toast);
        if self.opts != *st {
            self.opts = st.clone();
            self.chat.drafts = st.chat_drafts;
        }
        self.release_chat();
        (gfx.fade_secs, gfx.improved) = (st.chunk_fade, st.improved_transparency);
        // G29 : lissage de la lumiere et melange des biomes : un changement remaille tout (comme Minecraft).
        {
            use std::sync::atomic::Ordering::Relaxed;
            // n° 120 : le partage du tick des creatures, des le tick suivant.
            server::partage::regler(st.tick_shared);
            let blend = st.biome_blend.min(7);
            if mesh::SMOOTH.load(Relaxed) != st.smooth_light
                || mesh::BLEND.load(Relaxed) != blend
                || mesh::VARIED.load(Relaxed) != st.variants
                || mesh::TUFTS.load(Relaxed) != st.tufts
                || mesh::CONNECTED.load(Relaxed) != st.connected_glass
                || mesh::CUT_LEAVES.load(Relaxed) != st.cutout_leaves
                || mesh::LEAF_FACES.load(Relaxed) != st.leaf_faces
            {
                mesh::CUT_LEAVES.store(st.cutout_leaves, Relaxed);
                mesh::LEAF_FACES.store(st.leaf_faces, Relaxed);
                mesh::SMOOTH.store(st.smooth_light, Relaxed);
                mesh::VARIED.store(st.variants, Relaxed);
                mesh::TUFTS.store(st.tufts, Relaxed);
                mesh::CONNECTED.store(st.connected_glass, Relaxed);
                mesh::BLEND.store(blend, Relaxed);
                let all: Vec<(i32, i32)> = self.world.chunks.keys().copied().collect();
                self.dirty.extend(all);
            }
        }
        // L'eau claire laisse passer le jour : toute la lumiere est a refaire.
        if mesh::EAU_CLAIRE.swap(st.water > 1, std::sync::atomic::Ordering::Relaxed) != (st.water > 1) {
            self.light.clear();
            let all: Vec<(i32, i32)> = self.world.chunks.keys().copied().collect();
            self.dirty.extend(all);
        }
        if st.sim_distance != self.sim {
            self.sim = st.sim_distance;
            self.net.send(ClientMsg::SimDistance(st.sim_distance as u8));
        }
        (self.reduced_local, self.toast_time) = (st.reduced_info, st.toast_time);
        if !self.opts_loaded {
            (self.adv_tips, self.pause_focus, self.opts_loaded) = (st.adv_tips, st.pause_focus, true);
            self.tutorial = st.tutorial;
        }
        if st.view != self.view {
            self.view = st.view;
            self.net.send(ClientMsg::SetView(st.view as u8));
        }

        let look = Vec3::new(self.yaw.sin() * self.pitch.cos(), self.pitch.sin(), self.yaw.cos() * self.pitch.cos());
        // Le panneau qu'on ecrivait n'est plus la, ou l'on s'en est eloigne de plus de huit blocs : l'ecran se ferme
        // (AbstractSignEditScreen.tick).
        if let Some(ed) = &self.sign_edit {
            let center = IVec3::from(ed.pos).as_vec3() + Vec3::splat(0.5);
            let far = (self.pos + Vec3::Y * self.eye_h()).distance(center) > shared::kanban::REACH as f32;
            if far || self.dead() || !shared::woods::is_sign(self.world.block(ed.pos[0], ed.pos[1], ed.pos[2]).0) {
                self.sign_done();
            }
        }
        // Le hinagata dont l'ecran est ouvert n'est plus la : l'ecran se ferme.
        if let Some(sc) = &self.hinagata {
            if self.dead() || self.world.block(sc.pos[0], sc.pos[1], sc.pos[2]).0 != shared::hinagata::HINAGATA {
                self.hinagata = None;
            }
        }
        if self.bureau.ouvert {
            let p = self.bureau.pos;
            let mains = self.bureau.commun.machine.quoi as usize == shared::ateliers::MAINS;
            let poste = self.bureau.commun.poste.is_some() || self.bureau.commun.cases.is_some();
            if self.dead() || !poste && !mains && shared::ateliers::machine(self.world.block(p[0], p[1], p[2]).0).is_none() {
                self.bureau.fermer();
            }
        }
        if self.bureau.commun.cases.is_none() {
            self.window = WindowKind::None;
        }
        for m in std::mem::take(&mut self.bureau.commun.envois) {
            self.net.send(m);
        }
        // Trop loin de son clavier, ou il n'est plus la : on le lache.
        if let Some(m) = &self.mains {
            let q = IVec3::from(self.loc_cell(m.pos));
            let loin = (self.pos + Vec3::Y * self.eye_h()).distance(q.as_vec3() + Vec3::splat(0.5)) > 7.0;
            if self.dead() || loin || self.window != WindowKind::None || self.world.block(q.x, q.y, q.z).0 != shared::apport::PIECE {
                self.lacher_le_clavier();
            }
        }
        // Le multimetre tenu interroge le bloc vise, quatre fois par seconde.
        self.mesure_dans -= dt;
        if self.mesure_dans <= 0.0 && active && self.inv.get(self.sel).copied().flatten().is_some_and(|s| matches!(s.id, shared::apport::MULTIMETRE | shared::apport::ANALYSEUR | shared::apport::OSCILLOSCOPE)) {
            let vise = self.engin_vise.map(|v| shared::science::case_d_engin(v.id, v.piece)).or_else(|| self.target.map(|(p, _)| self.abs_cell(p.to_array())));
            if let Some(pos) = vise {
                self.mesure_dans = 0.25;
                self.net.send(ClientMsg::Mesure { pos });
            }
        }
        if self.mesure.as_ref().is_some_and(|m| self.clock - m.quand > 0.8) {
            self.mesure = None;
        }
        if self.oscillo.as_ref().is_some_and(|m| self.clock - m.quand > 0.8) {
            self.oscillo = None;
        }
        if let Some(sc) = &self.kumiki {
            if self.dead() || self.world.block(sc.pos[0], sc.pos[1], sc.pos[2]).0 != shared::kumiki::KUMIKI {
                self.kumiki = None;
            }
        }
        if let Some(sc) = &self.kensa {
            if self.dead() || self.world.block(sc.pos[0], sc.pos[1], sc.pos[2]).0 != shared::kensa::KENSA {
                self.kensa = None;
            }
        }
        if let Some(sc) = &self.shiken {
            if self.dead() || self.world.block(sc.pos[0], sc.pos[1], sc.pos[2]).0 != shared::kensa::SHIKEN {
                self.shiken = None;
            }
        }
        // Le kendai dont on lit le livre n'est plus garni, ou l'on s'en est eloigne : l'ecran se ferme (LecternMenu.stillValid).
        if let Some(p) = self.book.as_ref().and_then(|b| b.lectern) {
            let (b, m) = self.world.block(p[0], p[1], p[2]);
            let far = (self.pos + Vec3::Y * self.eye_h()).distance(IVec3::from(p).as_vec3() + Vec3::splat(0.5)) > 8.0;
            if far || b != shared::blocks::KENDAI || !shared::kendai::has_book(m) {
                self.book = None;
            }
        }
        // Mort, le livre se referme (ce qu'on y avait ecrit part quand meme).
        if self.dead() {
            if let Some(b) = self.book.as_mut() {
                let out = b.keys(&Input { pressed: vec![KeyCode::Escape], ..Default::default() });
                self.book_outcome(out);
            }
        }
        if active && self.relecture.is_some() {
            // Vague 6 : la relecture : ses touches et la camera libre ; rien d'autre n'agit sur le monde.
            pause = self.relecture_frame(dt, inp, grabbed, st);
        } else if active {
            pause = self.handle_keys(inp, grabbed);
            // Le bouton « Terminé » de l'ecran d'ecriture.
            if self.sign_edit.is_some() && inp.lmb_click && kanban::Editor::done_hit(inp.mouse, w, h, s) {
                self.sign_done();
            }
            if self.bureau.ouvert {
                let c = &mut self.bureau.commun;
                self.bureau.ecran = (w, h);
                (c.creatif, c.inv) = (self.mode == shared::rules::CREATIVE, self.inv.clone());
                self.montrer_les_cases();
                // La fenetre d'une extension couvre l'ecran du jeu : la souris est a elle.
                let rien = Input::default();
                let a_elle = self.bureau.commun.cases.is_some() && self.ext_screen_open();
                self.bureau.image(if a_elle { &rien } else { inp }, (w, h), self.clock, dt);
                self.bureau.commun.vitrine.garnir(shapes, models);
                self.exaucer();
            }
            // Les champs et les boutons de l'ecran du hinagata.
            if inp.lmb_click {
                if let Some(sc) = self.hinagata.as_mut() {
                    let out = sc.click(inp.mouse, w, h, s);
                    self.hinagata_outcome(out);
                }
                if let Some(sc) = self.meirei.as_mut() {
                    let out = sc.click(inp.mouse, w, h, s);
                    self.meirei_outcome(out);
                }
                if let Some(sc) = self.kumiki.as_mut() {
                    let out = sc.click(inp.mouse, w, h, s);
                    self.kumiki_outcome(out);
                }
                if let Some(sc) = self.kensa.as_mut() {
                    let out = sc.click(inp.mouse, w, h, s);
                    self.kensa_outcome(out);
                }
                if let Some(sc) = self.shiken.as_mut() {
                    let out = sc.click(inp.mouse, w, h, s);
                    self.kensa_outcome(out);
                }
            }
            // G21 : les boutons de la boite locale.
            if inp.lmb_click && self.boite.is_some() {
                let labels = self.boite_labels();
                let rects = hud::dialog_buttons(w, h, s, labels.len());
                let hit = |b: &(f32, f32, f32, f32)| inp.mouse.0 >= b.0 && inp.mouse.0 < b.0 + b.2 && inp.mouse.1 >= b.1 && inp.mouse.1 < b.1 + b.3;
                if let Some(k) = rects.iter().position(hit) {
                    audio::play("clic", 0.6);
                    self.boite_choice(k);
                }
            }
            // G12 : les boutons de la boite de `/dialogue`.
            if inp.lmb_click && self.dialog.is_some() {
                let n = self.dialog.as_ref().map_or(0, |d| d.2.len().max(1));
                let rects = hud::dialog_buttons(w, h, s, n);
                let hit = |b: &(f32, f32, f32, f32)| inp.mouse.0 >= b.0 && inp.mouse.0 < b.0 + b.2 && inp.mouse.1 >= b.1 && inp.mouse.1 < b.1 + b.3;
                if let Some(k) = rects.iter().position(hit) {
                    audio::play("clic", 0.6);
                    self.dialog = None;
                    self.net.send(ClientMsg::DialogChoice { button: k as u8 });
                }
            }
            // Les boutons de l'ecran de mort, actifs au bout d'une seconde : reapparaitre (en extreme, devenir
            // spectateur), ou l'ecran titre (a confirmer d'un second clic, sauf en extreme).
            if inp.lmb_click && self.dead() && self.death_t >= 1.0 {
                let [again, out] = hud::death_buttons(w, h, s);
                let hit = |b: (f32, f32, f32, f32)| inp.mouse.0 >= b.0 && inp.mouse.0 < b.0 + b.2 && inp.mouse.1 >= b.1 && inp.mouse.1 < b.1 + b.3;
                if hit(again) {
                    audio::play("clic", 0.6);
                    self.net.send(ClientMsg::Respawn);
                } else if hit(out) {
                    audio::play("clic", 0.6);
                    if self.rules.hardcore || self.death_confirm {
                        self.to_title = true;
                    } else {
                        self.death_confirm = true;
                    }
                }
            }
            // Les boutons du livre.
            if inp.lmb_click {
                if let Some(b) = self.book.as_mut() {
                    let before = b.page;
                    let out = b.click(inp.mouse, w, h, s);
                    if b.page != before {
                        livre::page_sound();
                    }
                    self.book_outcome(out);
                }
            }
            if grabbed {
                let before = self.swing;
                self.swing_told = false;
                self.interact(dt, inp, self.pos + Vec3::Y * self.eye_h(), look);
                if let Some((p, b, m)) = self.predict_now.take() {
                    self.block_change(p, b, m);
                }
                // Clic molette : la pipette prend l'objet du bloc vise ; en spectateur, il ouvre sa barre.
                if inp.mmb_click && self.mode == shared::rules::SPECTATOR {
                    if self.spec_menu.is_none() {
                        self.spec_menu = Some(0);
                    }
                } else if inp.mmb_click {
                    if let Some((p, _)) = self.target {
                        let b = self.world.block(p.x, p.y, p.z).0;
                        self.pick_block(b);
                    }
                }
                // Miner, poser, utiliser : les autres joueurs voient le bras bouger.
                if self.swing > before && !self.swing_told {
                    self.net.send(ClientMsg::Swing { miss: false });
                }
            }
        }
        if !grabbed || !active {
            self.dig = None;
            self.dig_frac = None;
            self.target = None;
        }
        // C14 : une extension tient la camera : le joueur ne bouge plus, ou ne tourne plus la tete ; ce que la souris
        // tourne lui revient (`MouseLook`).
        let cam_ask = self.ext.borrow().layout.cam.clone();
        {
            let sens = st.sens * 0.0025f32.to_degrees();
            let (dx, dy) = (if st.invert_x { -inp.dx } else { inp.dx }, if st.invert_y { -inp.dy } else { inp.dy });
            let look = if grabbed && active { (dx * sens * cam_ask.fov.unwrap_or(1.0), -dy * sens * cam_ask.fov.unwrap_or(1.0)) } else { (0.0, 0.0) };
            self.ext.borrow().io.look.set(look);
        }
        // C15 : « Marcher inventaire ouvert » : dans un ecran du jeu (pas le chat), les touches font encore marcher.
        let walk = !grabbed && active && self.ext.borrow().layout.walk && self.window != WindowKind::None && !self.chat.open && !self.ext_screen_open() && !self.window_typing();
        let held;
        let inp = if walk {
            let mut t = inp.clone();
            (t.dx, t.dy) = (0.0, 0.0);
            t.pressed.clear();
            held = t;
            &held
        } else if cam_ask.freeze || cam_ask.lock_look {
            let mut t = inp.clone();
            (t.dx, t.dy) = (0.0, 0.0);
            if cam_ask.freeze {
                t.keys.clear();
                t.pressed.clear();
                t.stick = None;
            }
            held = t;
            &held
        } else {
            inp
        };
        self.avancer_engins(dt);
        let sprinting = if self.relecture.is_some() { false } else { self.update_player(dt, inp, (grabbed && active) || walk, st) };
        self.rec_tick(dt);
        // Le serveur en tient compte pour la faim : courir affame, marcher non.
        if sprinting != self.sprinting {
            self.net.send(ClientMsg::Sprint(sprinting));
        }
        self.sprinting = sprinting;
        if !self.demo_later.is_empty() {
            let now = self.clock;
            let due: Vec<String> = self.demo_later.iter().filter(|(t, _)| *t <= now).map(|(_, c)| c.clone()).collect();
            self.demo_later.retain(|(t, _)| *t > now);
            for c in due {
                match c.strip_prefix('#') {
                    Some(act) => self.demo_acts.push(act.trim().to_string()),
                    None => self.send_chat(c),
                }
            }
        }
        prof::mark("maillage");
        self.remesh(gfx, dt);
        prof::mark("scene");

        // A l'allure du serveur ; l'heure peut y etre figee. On repart de l'heure qu'il a dite : au temps reel, une image
        // n'avance que d'un cinq-millionieme de jour, trop peu pour s'ajouter sans se perdre.
        self.horloge.0 += dt as f64;
        if self.horloge.2 > 0.0 {
            let (jour, heure) = self.horloge.1;
            let t = heure + self.horloge.0 * self.horloge.2;
            (self.day, self.time) = (jour + t.floor() as u64, (t.fract() as f32).min(0.999_999_9));
        }
        self.fps += (1.0 / dt.max(1e-4) - self.fps) * 0.05;
        self.frames.push(dt * 1000.0);
        if self.frames.len() > 120 {
            self.frames.remove(0);
        }
        // G32 : le tutoriel des premiers pas, en survie (TutorialSteps) : se deplacer et regarder autour (deux secondes
        // chacun), trouver un arbre (le viser ou avoir un tronc), l'abattre (un tronc en poche), ouvrir l'inventaire,
        // fabriquer des planches.
        if self.tutorial < 5 && self.joined && self.mode == shared::rules::SURVIVAL && !self.dead() {
            use shared::woods;
            // (Un tronc, des planches ne tiennent pas dans un sac : un morceau en main suffit ; les planches, leur tas a cote.)
            let has = |inv: &[Slot], f: fn(B) -> bool| inv.iter().flatten().any(|st| f(shared::portage::chose(st) as B));
            let a_terre = |f: fn(B) -> bool| self.tas_proche(f);
            let aimed = self.target.map(|(p, _)| self.world.block(p.x, p.y, p.z).0);
            self.tutorial = match self.tutorial {
                0 => {
                    if Vec3::new(self.vel.x, 0.0, self.vel.z).length() > 0.5 {
                        self.tut_move += dt;
                    }
                    if grabbed && (inp.dx != 0.0 || inp.dy != 0.0) {
                        self.tut_look += dt;
                    }
                    if self.tut_move >= 2.0 && self.tut_look >= 2.0 { 1 } else { 0 }
                }
                1 if has(&self.inv, woods::is_log) => 3,
                1 if aimed.is_some_and(|b| woods::is_log(b) || woods::is_leaves(b)) => 2,
                2 if has(&self.inv, woods::is_log) => 3,
                3 if self.window == WindowKind::Inventory => 4,
                4 if has(&self.inv, woods::is_planks) || a_terre(woods::is_planks) => 5,
                t => t,
            };
        }
        // G31 : le profil de F3 + 1 se releve chaque seconde (la part de chaque etape dans l'image).
        if self.graphs[0] && self.debug {
            self.prof_t += dt;
            if self.prof_t >= 1.0 {
                self.prof_t = 0.0;
                let live = prof::take_live();
                let sum: f64 = live.iter().map(|(_, t)| *t).sum::<f64>().max(1e-9);
                self.prof_shares = live.into_iter().map(|(n, t)| (n, (t / sum) as f32)).collect();
            }
        }
        // G21 : le voile du torii monte de 0,0125 par tick dans un torii allume, retombe de 0,05 dehors.
        let in_veil = [0.1, 1.2].into_iter().find_map(|dy| {
            let p = (self.pos + Vec3::Y * dy).floor();
            let (b, m) = self.world.block(p.x as i32, p.y as i32, p.z as i32);
            shared::portail::voile(b, m).then(|| shared::portail::tile(b).unwrap_or(shared::blocks::t::ABYSS_PORTAL))
        });
        self.portal_tile = in_veil.unwrap_or(self.portal_tile);
        let in_veil = in_veil.is_some();
        self.portal_k = (self.portal_k + (if in_veil { 0.0125 } else { -0.05 }) * dt * 20.0).clamp(0.0, 1.0);
        if let Some(t) = self.credits.as_mut() {
            *t += dt;
            if *t > hud::CREDITS_SECS {
                self.credits = None;
            }
        }
        // G21 : F3 + L : dix secondes mesurees, puis le compte rendu ecrit dans `debug/`.
        // G108 : comme Minecraft, une archive zip `debug/profilage/<date>-<partie>-<version>.zip` (le systeme, les
        // options, les mesures du client et du serveur), annoncee avec sa duree et ses ticks, et un lien vers le dossier.
        if let Some((t, list, server)) = self.profiling.as_mut() {
            *t += dt;
            list.push(dt);
            if *t >= 10.0 {
                let (secs, list, server) = (*t, std::mem::take(list), std::mem::take(server));
                self.profiling = None;
                let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64;
                let system = format!(
                    "Epicube Craft {}\nDate : {}\nSysteme : {} {}\nFils du processeur : {}\nRendu : {}\nPartie : {}\nProtocole : {}\nDistance de vue : {}\nDistance de simulation : {}\nImages par seconde au plus : {}\n",
                    env!("CARGO_PKG_VERSION"),
                    stamp(now),
                    std::env::consts::OS,
                    std::env::consts::ARCH,
                    std::thread::available_parallelism().map_or(1, |n| n.get()),
                    gfx.backend,
                    self.party_label(),
                    shared::proto::PROTOCOL_VERSION,
                    st.view,
                    st.sim_distance,
                    st.fps_max,
                );
                let files = prof::files(&list, &server, &system, &st.text());
                prof::stop();
                let (ticks, tps) = prof::ticks(&server, secs);
                let comma = |s: String| s.replace('.', ",");
                self.debug_say(&format!("profilage arrêté après {} s et {ticks} ticks ({} ticks par seconde)", comma(format!("{secs:.2}")), comma(format!("{tps:.2}"))));
                let path = format!("debug/profilage/{}-{}-{}.zip", stamp(now), self.party_label(), env!("CARGO_PKG_VERSION"));
                let said = match prof::archive(&files).and_then(|zip| plat::store(&path, &zip)) {
                    Ok(()) => format!("Profilage enregistré : {}", shared::texte::event(shared::texte::EV_FILE, "debug/profilage", &format!("§n{path}§r"))),
                    Err(e) => format!("profilage impossible à enregistrer : {e}"),
                };
                self.debug_say(&said);
            }
        }
        // Un ping par seconde.
        self.ping_acc += dt;
        if self.joined && self.ping_acc >= 1.0 {
            self.ping_acc = 0.0;
            self.net.send(ClientMsg::Ping { t: self.born.elapsed().as_micros() as u64 });
        }
        self.chat.tick(dt);
        self.name_t = (self.name_t - dt).max(0.0);
        self.hp_blink = (self.hp_blink - dt).max(0.0);
        self.saving_t = (self.saving_t - dt).max(0.0);
        self.hurt_t = (self.hurt_t - dt).max(0.0);
        self.swing = (self.swing - dt).max(0.0);
        let ground_speed = Vec3::new(self.vel.x, 0.0, self.vel.z).length();
        self.walk += ground_speed * dt * 2.2;
        turn_body(&mut self.body_yaw, self.yaw, ground_speed, dt);
        self.sneak_k += (self.sneaking as u8 as f32 - self.sneak_k) * (dt * 14.0).min(1.0);
        self.guard_k += (self.blocking as u8 as f32 - self.guard_k) * (dt * 12.0).min(1.0);
        // La main suit le regard avec un temps de retard.
        let k = 1.0 - 0.5f32.powf(dt * 20.0);
        self.lag_yaw += (self.yaw - self.lag_yaw) * k;
        self.lag_pitch += (self.pitch - self.lag_pitch) * k;
        // L'objet tenu s'abaisse quand on en change, et pendant que l'arme revient en garde.
        let held = self.inv.get(self.sel).copied().flatten().map(|s| s.id);
        let ready = (self.since_hit * items::weapon(held).speed as f32).clamp(0.0, 1.0);
        let want = if held == self.shown_held { ready * ready * ready } else { 0.0 };
        self.equip += (want - self.equip).clamp(-8.0 * dt, 8.0 * dt);
        if self.equip < 0.1 {
            self.shown_held = held;
        }
        if let Some((_, left)) = &mut self.info {
            *left -= dt;
            if *left <= 0.0 {
                self.info = None;
            }
        }
        for r in self.others.values_mut() {
            let before = r.shown;
            r.shown = r.glide.step(dt, r.shown);
            // Le regard tourne en douceur vers sa nouvelle direction.
            r.yaw += wrap(r.yaw_goal - r.yaw) * (dt * 16.0).min(1.0);
            r.pitch += (r.pitch_goal - r.pitch) * (dt * 16.0).min(1.0);
            let step = Vec3::new(r.shown.x - before.x, 0.0, r.shown.z - before.z).length();
            // Aide au developpement : EPICUBE_MESURE=1 ecrit la regularite de la vitesse des autres joueurs.
            if std::env::var_os("EPICUBE_MESURE").is_some() && step / dt.max(1e-4) > 1.0 {
                self.pace.push(step / dt.max(1e-4));
                if self.pace.len() >= 240 {
                    let n = self.pace.len() as f32;
                    let mean = self.pace.iter().sum::<f32>() / n;
                    let dev = (self.pace.iter().map(|v| (v - mean).powi(2)).sum::<f32>() / n).sqrt();
                    println!("allure vue : {mean:.2} blocs/s, ecart {:.0} %", dev / mean * 100.0);
                    self.pace.clear();
                }
            }
            r.walk += step * 2.2;
            r.hurt = (r.hurt - dt).max(0.0);
            // L'allure et la posture se lisent dans le mouvement : vite, en l'air, accroupi.
            let ease = (dt * 10.0).min(1.0);
            r.speed += (step / dt.max(1e-4) - r.speed) * ease;
            let rising = ((r.shown.y - before.y) / dt.max(1e-4)).abs() > 1.5;
            r.air_k += (rising as u8 as f32 - r.air_k) * ease;
            r.sneak_k += (r.sneak as u8 as f32 - r.sneak_k) * (dt * 14.0).min(1.0);
            r.swing = (r.swing - dt).max(0.0);
            turn_body(&mut r.body_yaw, r.yaw, r.speed, dt);
        }
        self.penche *= (-3.0 * dt).exp();
        let pese = self.pesanteur(self.pos.as_dvec3());
        for d in self.drops.values_mut() {
            d.age += dt;
            step_drop(&self.world, &mut d.pos, &mut d.vel, &d.corps, shared::physics::G * pese, dt);
        }
        // Le titre s'efface au bout de ses trois durees (et son sous-titre avec lui) ; la barre, au bout de trois
        // secondes.
        if let Some((_, t)) = self.title.as_mut() {
            *t += dt;
            if *t > self.title_times.iter().sum::<f32>() {
                (self.title, self.subtitle) = (None, None);
            }
        }
        if let Some(mut a) = self.arrivee.take() {
            let (cx, cz) = (self.pos.x.floor() as i32 >> 4, self.pos.z.floor() as i32 >> 4);
            // Un chunk maille a donne sa lumiere : les neuf d'ici se voient.
            let la = (-1..=1).all(|z| (-1..=1).all(|x| self.light.contains_key(&(cx + x, cz + z))));
            a.avancer(dt, la);
            self.arrivee = (!a.finie()).then_some(a);
        }
        if let Some((_, t)) = self.actionbar.as_mut() {
            *t += dt;
            if *t > 3.0 {
                self.actionbar = None;
            }
        }
        if self.dead() {
            self.death_t += dt;
        } else {
            (self.died, self.death_t, self.death_confirm) = (None, 0.0, false);
        }
        // Les brumes fondent d'elles-memes (3 blocs en 30 secondes).
        for b in self.beams.values_mut() {
            b.1 += dt;
        }
        // G23 : chaque Ryujin garde son cristal tant qu'il est la, sinon prend le plus proche a 32 blocs.
        let wyrms: Vec<(u32, Vec3)> = self.mobs.iter().filter(|(_, m)| m.kind == mk::WYRM).map(|(id, m)| (*id, m.shown)).collect();
        self.ryu_links.retain(|w, c| wyrms.iter().any(|x| x.0 == *w) && self.mobs.get(c).is_some_and(|c| c.kind == mk::REISEKI));
        for (w, at) in wyrms {
            if !self.ryu_links.contains_key(&w) {
                let near = self.mobs.iter().filter(|(_, c)| c.kind == mk::REISEKI && (c.shown - at).abs().max_element() <= 32.0).min_by(|a, b| a.1.shown.distance(at).total_cmp(&b.1.shown.distance(at))).map(|(id, _)| *id);
                if let Some(c) = near {
                    self.ryu_links.insert(w, c);
                }
            }
        }
        for c in self.clouds.values_mut() {
            c.age += dt;
            c.radius = (c.radius - 0.1 * dt).max(0.0);
        }
        // Les orbes, au pas du serveur : elles filent vers le joueur le plus proche a 8 blocs.
        if !self.orbs.is_empty() {
            let mid = |p: Vec3| (p + Vec3::Y * 0.81).as_dvec3();
            let mut players: Vec<glam::DVec3> = self.others.values().filter(|r| r.target != Vec3::ZERO).map(|r| mid(r.shown)).collect();
            if !self.dead() && self.mode != shared::rules::SPECTATOR {
                players.push(mid(self.pos));
            }
            for o in self.orbs.values_mut() {
                o.age += dt;
                o.acc += dt;
                while o.acc >= 0.05 {
                    o.acc -= 0.05;
                    o.prev = o.pos;
                    let target = players.iter().copied().filter(|p| p.distance_squared(o.pos) <= 64.0).min_by(|a, b| a.distance_squared(o.pos).total_cmp(&b.distance_squared(o.pos)));
                    let wet = self.world.water_at((o.pos + glam::DVec3::Y * 0.25).as_vec3());
                    shared::orb::step(&self.world, &mut o.pos, &mut o.vel, target, wet);
                }
            }
        }
        // Les blocs pousses ont fini de glisser : ils reprennent leur case.
        if !self.slides.is_empty() {
            let clock = self.clock;
            let done: Vec<[i32; 3]> = self.slides.iter().filter(|(_, s)| clock - s.3 >= 0.1).map(|(p, _)| *p).collect();
            for p in done {
                let Some((_, b, m, _)) = self.slides.remove(&p) else { continue };
                let key = (p[0] >> 4, p[2] >> 4);
                if let Some(c) = self.world.chunks.get_mut(&key) {
                    let c = Arc::make_mut(c);
                    let i = idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                    if c.b[i] == AIR {
                        (c.b[i], c.m[i]) = (b, m);
                        self.urgent.insert(key);
                    }
                }
            }
        }
        // Les blocs en chute, comme sur le serveur : 0,04 bloc par tick a chaque tick, l'air freine de 2 %.
        for (pos, vel, _, _) in self.falling.values_mut() {
            vel.y -= 0.04 * 20.0 * 20.0 * dt;
            *vel *= 0.98f32.powf(dt * 20.0);
            move_body(&self.world, pos, vel, 0.49, 0.98, 0.0, dt);
        }
        // G42 : les couvercles des jūbako proches s'ouvrent ou se ferment d'un dixieme par tick ; celui qui s'ouvre
        // pousse le joueur hors de la boite, vers sa face (ShulkerBoxBlockEntity.moveCollidedEntities).
        let near: Vec<[i32; 3]> = self.jubakos.values().flatten().copied().filter(|p| IVec3::from(*p).as_vec3().distance(self.pos) < 64.0).collect();
        for p in near {
            let (b, m) = self.world.block(p[0], p[1], p[2]);
            if !shared::jubako::is(b) {
                continue;
            }
            let goal = if m & shared::jubako::OPEN != 0 { 1.0 } else { 0.0 };
            let lid = self.lids.entry(p).or_insert(goal);
            let before = *lid;
            let step = shared::jubako::LID_STEP * 20.0 * dt;
            *lid = if *lid < goal { (*lid + step).min(goal) } else { (*lid - step).max(goal) };
            if *lid > before && self.mode != shared::rules::SPECTATOR {
                let bx = shared::jubako::open_box(m, *lid);
                let o = IVec3::from(p).as_vec3();
                let (lo, hi) = (o + Vec3::new(bx[0], bx[1], bx[2]), o + Vec3::new(bx[3], bx[4], bx[5]));
                let (a, z) = (self.pos - Vec3::new(0.3, 0.0, 0.3), self.pos + Vec3::new(0.3, 1.8, 0.3));
                if a.x < hi.x && z.x > lo.x && a.y < hi.y && z.y > lo.y && a.z < hi.z && z.z > lo.z {
                    let d = shared::signal::DIRS6[shared::jubako::face(m)];
                    let by = match d {
                        [1, 0, 0] => hi.x - a.x,
                        [-1, 0, 0] => z.x - lo.x,
                        [0, 1, 0] => hi.y - a.y,
                        [0, -1, 0] => z.y - lo.y,
                        [0, 0, 1] => hi.z - a.z,
                        _ => z.z - lo.z,
                    };
                    self.pos += IVec3::from(d).as_vec3() * (by + 0.01);
                    if d[1] > 0 {
                        self.vel.y = self.vel.y.max(0.0);
                    }
                }
            }
        }
        // G44 : les tetes animees sous le ki avancent d'un tick par tick.
        let powered: Vec<[i32; 3]> = self.heads.values().flatten().copied().filter(|p| {
            let (b, m) = self.world.block(p[0], p[1], p[2]);
            shared::dokuro::animated(b) && m & shared::dokuro::POWERED != 0
        }).collect();
        for p in powered {
            *self.head_anim.entry(p).or_insert(0.0) += dt * 20.0;
        }
        let tenue = self.brancards.filter(|_| self.riding.is_none()).map(|v| (v, self.pos, self.yaw));
        for (id, m) in self.mobs.iter_mut() {
            let before = m.shown;
            m.shown = m.glide.step(dt, m.shown);
            m.yaw += wrap(m.yaw_goal - m.yaw) * (dt * 12.0).min(1.0);
            // Ce que l'on tient par les brancards suit tout de suite, sans attendre le serveur (sauf quand un mur le retient).
            if let Some((_, pieds, lacet)) = tenue.filter(|t| t.0 == *id) {
                let ([x, z], yaw) = shared::portage::suivre(m.kind, [pieds.x as f64, pieds.z as f64], lacet as f64, [before.x as f64, before.z as f64], m.yaw as f64);
                let la = Vec3::new(x as f32, m.shown.y, z as f32);
                if la.distance(m.target.with_y(la.y)) < 1.4 {
                    m.shown = Vec3::new(before.x, la.y, before.z).lerp(la, (dt * 22.0).min(1.0));
                    m.yaw += wrap(yaw as f32 - m.yaw) * (dt * 22.0).min(1.0);
                }
            }
            m.walk += Vec3::new(m.shown.x - before.x, 0.0, m.shown.z - before.z).length() * 3.0;
            m.hurt = (m.hurt - dt).max(0.0);
            m.glow = (m.glow - dt).max(0.0);
            // G41 : la barque au-dessus d'une colonne de bulles se balance (+0,05 par tick tant qu'elle y est, -0,1 sinon).
            if mk::is_boat(m.kind) {
                let (x, z) = (m.shown.x.floor() as i32, m.shown.z.floor() as i32);
                let over = (m.shown.y.floor() as i32..=(m.shown.y + 0.5).floor() as i32).any(|y| {
                    let (b, bm) = self.world.block(x, y, z);
                    shared::awa::column(b, bm).is_some() && self.world.block(x, y + 1, z).0 == shared::blocks::AIR
                });
                m.rock = (m.rock + (if over { 0.05 } else { -0.1 }) * dt * 20.0).clamp(0.0, 1.0);
            }
            if m.kind == mk::SAZAE_ONI {
                let goal = ((m.state.max(0.0) as i16) & 0x7F) as f32 / 100.0;
                m.peek = if m.peek < goal { (m.peek + dt).min(goal) } else { (m.peek - dt).max(goal) };
            }
            // La meche du chariot a poudre se consume entre deux nouvelles du serveur (20 ticks par seconde).
            if m.kind == mk::TNT_CART && m.state >= 0.0 {
                m.state = (m.state - dt * 20.0).max(0.0);
            }
            if m.kind == mk::WYRM && m.trail.first().is_none_or(|t| t.distance(m.shown) > 1.7) {
                m.trail.insert(0, m.shown);
                m.trail.truncate(14);
            }
        }
        // Le kikansha allume fume : une volute un tick sur quatre, a 0,8 bloc au-dessus de son plancher.
        let seed = (self.clock * 1000.0) as u32;
        let puffs: Vec<(u32, Vec3)> = self
            .mobs
            .iter()
            .filter(|(id, m)| m.kind == mk::FURNACE_CART && m.state > 0.0 && (hash(**id as i32, 0, 1, seed) & 0xFFFF) as f32 / 65535.0 < dt * 5.0)
            .map(|(id, m)| (*id, m.shown + Vec3::Y * 0.8))
            .collect();
        // Les cheminees du train et du bateau a aubes.
        let mut puffs = puffs;
        for (id, m) in &self.mobs {
            let Some(bouches): Option<&[Vec3]> = (match m.kind {
                mk::LOCOMOTIVE => Some(&[Vec3::new(0.0, 2.95, 2.3)][..]),
                mk::CREMAILLERE => Some(&[Vec3::new(0.0, 2.55, 1.55)][..]),
                mk::EXPRESS_CIMES if m.state > 0.0 => Some(&[Vec3::new(0.0, 1.3, 0.62)][..]),
                mk::LOCO_PACIFIQUE if m.state > 0.0 => Some(&[Vec3::new(0.0, 1.6, 0.58)][..]),
                mk::VAPEUR => Some(&[Vec3::new(1.15, 6.5, 3.05), Vec3::new(-1.15, 6.5, 3.05)][..]),
                _ => None,
            }) else { continue };
            let basis = yaw_basis(m.yaw);
            for (k, o) in bouches.iter().enumerate() {
                if (hash(*id as i32, k as i32, 3, seed) & 0xFFFF) as f32 / 65535.0 < dt * 7.0 {
                    puffs.push((id.wrapping_mul(7) + k as u32, m.shown + basis[0] * o.x + basis[1] * o.y + basis[2] * o.z));
                }
            }
        }
        for (id, at) in puffs {
            let drift = |k: i32| ((hash(id as i32, k, 2, seed) & 0xFFFF) as f32 / 65535.0 - 0.5) * 0.4;
            self.particles.push(Particle { pos: at, vel: Vec3::new(drift(0), 0.8, drift(1)), life: 1.4, tile: t::BASALT, grav: -0.4, tint: None, var: 0, start: 0.0 });
        }
        // Les colonnes de bulles proches (BubbleColumnBlock.animateTick) : relues chaque seconde a seize blocs ;
        // dans chacune de leurs cases, quatre bulles par seconde montent, ou descendent.
        self.awa_scan -= dt;
        if self.awa_scan <= 0.0 {
            self.awa_scan = 1.0;
            let me = self.pos.floor().as_ivec3();
            self.awa.clear();
            self.funki.clear();
            for y in -16..=16 {
                for z in -16..=16 {
                    for x in -16..=16 {
                        let q = me + IVec3::new(x, y, z);
                        let (b, m) = self.world.block(q.x, q.y, q.z);
                        if let Some(up) = shared::awa::column(b, m) {
                            self.awa.push((q, up));
                        }
                        if b == shared::kanketsu::FUNKI {
                            self.funki.push(q);
                        }
                    }
                }
            }
        }
        for (k, (q, up)) in self.awa.iter().enumerate() {
            let r = |j: i32| hash(q.x ^ k as i32, q.y + j, q.z, seed ^ 0xB0B1);
            let f = |j: i32| (r(j) & 0xFFFF) as f32 / 65535.0;
            if f(0) < dt * 8.0 {
                let at = q.as_vec3() + Vec3::new(0.2 + f(3) * 0.6, f(4), 0.2 + f(5) * 0.6);
                let vel = Vec3::new(0.0, if *up { 2.4 } else { -1.6 }, 0.0);
                self.particles.push(Particle { pos: at, vel, life: 0.6 + f(6) * 0.4, tile: t::BUBBLE, grav: 0.0, tint: None, var: 0, start: 0.0 });
            }
        }
        // Les funki-ishi proches : le gaz jaune a la surface de l'eau, la gerbe blanche de leur jet.
        for (k, q) in self.funki.iter().enumerate() {
            let (b, m) = self.world.block(q.x, q.y, q.z);
            let Some(h) = shared::kanketsu::depth([q.x, q.y, q.z], |p| self.world.block(p[0], p[1], p[2])).filter(|_| b == shared::kanketsu::FUNKI) else { continue };
            let r = |j: i32| (hash(q.x ^ k as i32, q.y + j, q.z, seed ^ 0x10F) & 0xFFFF) as f32 / 65535.0;
            let surface = (q.y + h + 1) as f32;
            if r(0) < dt * 3.0 {
                let (a, d) = (r(1) * std::f32::consts::TAU, r(2) * 3.0);
                let at = Vec3::new(q.x as f32 + 0.5 + a.cos() * d, surface + 0.05, q.z as f32 + 0.5 + a.sin() * d);
                self.particles.push(Particle { pos: at, vel: Vec3::new(0.0, 0.4, 0.0), life: 1.6, tile: t::ISHI0 + 42, grav: 0.0, tint: None, var: 0, start: 0.0 });
            }
            if m & shared::kanketsu::ERUPTING != 0 {
                let n = (dt * 90.0 + r(3)).floor() as i32;
                for j in 0..n {
                    let s = |i: i32| (hash(q.x ^ j, q.y + i, q.z ^ k as i32, seed ^ 0x1E7) & 0xFFFF) as f32 / 65535.0;
                    let at = Vec3::new(q.x as f32 + 0.2 + s(1) * 0.6, q.y as f32 + 1.0, q.z as f32 + 0.2 + s(2) * 0.6);
                    let speed = shared::kanketsu::LIFT * (0.9 + s(3) * 0.4);
                    let life = (shared::kanketsu::jet_top([q.x, q.y, q.z], h) - q.y) as f32 / speed;
                    self.particles.push(Particle { pos: at, vel: Vec3::new((s(4) - 0.5) * 0.6, speed, (s(5) - 0.5) * 0.6), life, tile: SPRAY, grav: 0.0, tint: None, var: 0, start: 0.0 });
                }
            }
        }
        // Les kusudama proches (SporeBlossomBlock.animateTick) : une spore tombe de dessous la fleur, et d'autres
        // flottent dans l'air au-dessous (21 x 12 x 21), environ une par tick et par fleur.
        let near: Vec<[i32; 3]> = self.spores.values().flatten().copied().filter(|p| IVec3::from(*p).as_vec3().distance(self.pos) < 32.0).collect();
        for (k, p) in near.into_iter().enumerate() {
            let r = |j: i32| (hash(p[0] ^ k as i32, p[1] + j, p[2], seed) & 0xFFFF) as f32 / 65535.0;
            let base = IVec3::from(p).as_vec3();
            if r(0) < dt * 20.0 {
                self.particles.push(Particle { pos: base + Vec3::new(0.3 + r(1) * 0.4, -0.05, 0.3 + r(2) * 0.4), vel: Vec3::new(0.0, -0.8, 0.0), life: 3.0, tile: t::FLORA0 + 11, grav: 0.0, tint: None, var: 0, start: 0.0 });
            }
            if r(3) < dt * 20.0 {
                let at = base + Vec3::new(r(4) * 21.0 - 10.0, -r(5) * 12.0, r(6) * 21.0 - 10.0);
                self.particles.push(Particle { pos: at, vel: Vec3::new(0.0, -0.15, 0.0), life: 2.5, tile: t::FLORA0 + 11, grav: 0.0, tint: None, var: 0, start: 0.0 });
            }
        }
        // Les lucioles des hotarubukuro proches (FireflyBushBlock.animateTick) : quand la lumiere de leur case ne
        // depasse pas 13, sept fois sur dix par tick, une luciole nait dans le pave de 10 x 5 x 10 autour d'eux.
        let darken = if shared::terre::jour(self.dim) { shared::kusa::sky_darken(self.time, self.rain, self.thunder) } else { 0 };
        let bushes: Vec<[i32; 3]> = self.bushes.values().flatten().copied().filter(|p| IVec3::from(*p).as_vec3().distance(self.pos) < 32.0).collect();
        for (k, p) in bushes.into_iter().enumerate() {
            let r = |j: i32| (hash(p[0] ^ k as i32, p[1] + j, p[2], seed ^ 0xF1) & 0xFFFF) as f32 / 65535.0;
            let l = self.light_at(IVec3::from(p).as_vec3() + Vec3::splat(0.5));
            if self.fireflies.len() < 600 && r(0) < dt * 20.0 * 0.7 && shared::kusa::fireflies_out(l[0] / 17, l[1] / 17, darken) {
                let at = shared::kusa::firefly_spot(p, [r(1), r(2), r(3)]);
                let (lo, hi) = shared::kusa::FIREFLY_LIFE;
                self.fireflies.push(Firefly { pos: Vec3::from(at), vel: Vec3::ZERO, age: 0.0, life: lo + r(4) * (hi - lo) });
            }
        }
        self.animate_blocks(dt);
        for (k, f) in self.fireflies.iter_mut().enumerate() {
            let r = |j: i32| (hash(k as i32, j, (f.age * 1000.0) as i32, seed ^ 0xF2) & 0xFFFF) as f32 / 65535.0;
            if f.age == 0.0 || r(0) < dt * 20.0 * 0.05 {
                f.vel = Vec3::new(r(1) - 0.5, r(2) - 0.5, r(3) - 0.5) * 0.1 * 20.0;
            }
            f.vel *= 0.96f32.powf(dt * 20.0);
            f.pos += f.vel * dt;
            f.age += dt;
        }
        let world = &self.world;
        self.fireflies.retain(|f| f.age < f.life && world.block_at(f.pos) == AIR);
        for p in self.projs.values_mut().filter(|p| !p.stuck) {
            // Les boules de feu du wanyudo, de l'okubi et du Ryujin prennent de l'elan, comme sur le serveur.
            if p.kind == 18 {
                // La fusee hanabi monte : a l'horizontale +15 % par tick, en hauteur +0,04 bloc par tick.
                let k = dt * 20.0;
                p.vel.x *= 1.15f32.powf(k);
                p.vel.z *= 1.15f32.powf(k);
                p.vel.y += 0.04 * 20.0 * 20.0 * dt;
            } else if p.kind == 19 || p.kind == 20 {
                // Tiree en biais, ou l'Œil de Ryūjin (dont le serveur renvoie la course) : droit devant.
            } else if p.kind == 1 || p.kind == 13 || p.kind == 14 {
                let u = p.vel.normalize_or_zero();
                p.vel = (p.vel + u * 2.0 * dt * 20.0) * 0.95f32.powf(dt * 20.0);
            } else if p.kind != 1 && p.kind != 4 && p.kind != 15 {
                // Comme sur le serveur : son poids, l'air ou l'eau qui le freine (voir `shared::jet`).
                let eau = self.world.water_at(p.pos);
                p.vel = shared::jet::pas(p.kind, p.vel.as_dvec3(), shared::physics::G * pese as f64, eau, dt as f64).as_vec3();
            }
            p.pos += p.vel * dt;
        }
        // (Pres du sol, le vent souffle moitie moins que la-haut ; sous un toit, pas du tout.)
        let (sens, force) = self.vent_ici();
        let (world, lumiere, vent) = (&self.world, &self.light, sens * force * 0.5);
        let dehors = |p: Vec3| {
            let (x, y, z) = (p.x.floor() as i32, p.y.floor() as i32, p.z.floor() as i32);
            (0..H as i32).contains(&y) && lumiere.get(&(x >> 4, z >> 4)).is_some_and(|l| l.get(idx((x & 15) as usize, y as usize, (z & 15) as usize)) >> 4 > 11)
        };
        let step = |p: &mut Particle| {
            // Une tsubu qui attend (le cri) ne bouge ni ne vieillit encore.
            if let Some(t) = p.tint.as_mut().filter(|t| t.wait > 0.0) {
                t.wait -= dt;
                return;
            }
            p.life -= dt;
            if p.grav <= 0.0 && tsubu::bouffee(p.tile).is_some() {
                // L'air chaud la porte, le vent l'emmene ; sous un plafond, elle s'etale.
                let air = if dehors(p.pos) { vent } else { Vec3::ZERO };
                p.vel += (air + Vec3::Y * (p.grav * -2.5) - p.vel) * (1.0 - (-1.6 * dt).exp());
                let q = p.pos + p.vel * dt;
                if blocks::opaque(world.block_at(q)) {
                    p.vel = Vec3::new(p.vel.x * 0.9, 0.0, p.vel.z * 0.9);
                } else {
                    p.pos = q;
                }
                return;
            }
            p.vel.y -= p.grav * dt;
            p.pos += p.vel * dt;
            // Une bulle creve hors de l'eau.
            if p.tile == t::BUBBLE && !world.water_at(p.pos) {
                p.life = 0.0;
            }
        };
        prof::mark("particules");
        // n° 64 : nombreuses (plus de 4 096), elles avancent sur plusieurs fils.
        if self.particles.len() > 4096 {
            let n = shared::fils::aides(1, 4);
            let per = self.particles.len().div_ceil(n);
            let step = &step;
            std::thread::scope(|s| {
                for part in self.particles.chunks_mut(per) {
                    s.spawn(move || part.iter_mut().for_each(step));
                }
            });
        } else {
            self.particles.iter_mut().for_each(step);
        }
        // Les nouvelles particules tirent leur nombre au hasard.
        {
            let mut r = (self.clock.to_bits() as u64).wrapping_mul(0xD1B5_4A32_D192_ED03) | 1;
            let from = self.part_mark.min(self.particles.len());
            for p in self.particles[from..].iter_mut() {
                r ^= r << 13;
                r ^= r >> 7;
                r ^= r << 17;
                p.var = (r >> 32) as u8;
                p.start = p.life;
            }
        }
        // Particules reduites (deux sur trois gardees) ou minimales (une sur dix) : on eclaircit celles de l'image.
        if st.particles > 0 {
            let keep = if st.particles == 1 { 0.66 } else { 0.1 };
            let mut r = (self.clock.to_bits() as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
            let from = self.part_mark.min(self.particles.len());
            for p in self.particles[from..].iter_mut() {
                r ^= r << 13;
                r ^= r >> 7;
                r ^= r << 17;
                if (r >> 40) as f32 / (1u64 << 24) as f32 > keep {
                    p.life = 0.0;
                }
            }
        }
        self.particles.retain(|p| p.life > 0.0);
        // Un plafond, comme Horizon (16 384) : au-dela, les plus anciennes s'en vont (n° 63).
        if self.particles.len() > MAX_PARTICLES {
            let extra = self.particles.len() - MAX_PARTICLES;
            self.particles.drain(..extra);
        }
        self.part_mark = self.particles.len();
        self.tick_sparks(dt);

        prof::mark("scene");
        // G21 : la capture panoramique : quatre vues de cote, puis le ciel et le sol (comme Minecraft).
        let pano = self.panorama.as_ref().map(|p| p.0);
        let (look, cam_yaw) = match pano {
            Some(k) if k < 4 => {
                let yaw = self.yaw - k as f32 * std::f32::consts::FRAC_PI_2;
                (Vec3::new(yaw.sin(), 0.0, yaw.cos()), yaw)
            }
            Some(4) => (Vec3::Y, self.yaw),
            Some(_) => (-Vec3::Y, self.yaw),
            None => (look, self.yaw),
        };
        // Camera : balancement en marchant, champ elargi en courant.
        let right = Vec3::new(-cam_yaw.cos(), 0.0, cam_yaw.sin());
        let up = right.cross(look).normalize_or(Vec3::Y);
        let mut eye = self.pos + Vec3::Y * self.eye_h();
        // Couche, on voit depuis l'oreiller : la tete est au chevet, les pieds au bout du futon.
        if let Some(yaw) = self.sleep_at.and_then(|_| bed_yaw(&self.world, self.pos)) {
            eye += Vec3::new(yaw.sin(), 0.0, yaw.cos()) * 1.45;
        }
        let moving = Vec3::new(self.vel.x, 0.0, self.vel.z).length().min(4.5) / 4.5;
        let sway = if st.bobbing && self.on_ground && !self.fly && pano.is_none() { moving } else { 0.0 };
        eye += right * (self.bob.sin() * 0.035 * sway) + Vec3::Y * ((self.bob * 2.0).sin().abs() * 0.045 * sway);
        // Le champ de vision s'elargit de 15 % en courant, de 10 % en vol.
        let wide = if sprinting { 1.15 } else if self.fly { 1.1 } else { 1.0 };
        let wide = 1.0 + (wide - 1.0) * st.fov_effects;
        self.fov += (st.fov * wide - self.fov) * (dt * 8.0).min(1.0);
        let dir = look;
        // La tōmegane grossit dix fois (le champ de vision multiplie par 0,1).
        let fov = if self.scope > 0.0 { self.fov * shared::hoiban::ZOOM as f32 } else { self.fov };
        // Une vue panoramique couvre 90 degres, dessinee au carre (G109).
        let fov = if self.globe.is_some() { vue_globe::CHAMP } else if pano.is_some() { 90.0 } else { fov * cam_ask.fov.unwrap_or(1.0) };
        // n° 16 : profondeur inversee (les plans proche et lointain echanges : 1 tout pres, 0 au loin).
        let mut proj = Mat4::perspective_rh(fov.to_radians(), w / h, gfx::FAR, gfx::NEAR);
        // Nausee : l'image se tord en tournant, comme GameRenderer (intensite au carre, 7 degres par tick).
        if self.spin > 0.0 {
            let f1 = self.spin * self.spin * st.distortion;
            let f2 = (5.0 / (f1 * f1 + 5.0) - f1 * 0.04).powi(2);
            let axis = Vec3::new(0.0, std::f32::consts::FRAC_1_SQRT_2, std::f32::consts::FRAC_1_SQRT_2);
            let speed = if self.fx(shared::effects::NAUSEA).is_some() { 7.0 } else { 20.0 };
            let a = (self.clock * 20.0 * speed).to_radians();
            proj = proj * Mat4::from_axis_angle(axis, a) * Mat4::from_scale(Vec3::new(1.0 / f2, 1.0, 1.0)) * Mat4::from_axis_angle(axis, -a);
        }
        // Vue exterieure : la camera recule derriere le joueur (ou passe devant lui), sans traverser les murs.
        let head = eye;
        let dir_of = |yaw: f32, pitch: f32| Vec3::new(yaw.sin() * pitch.cos(), pitch.sin(), yaw.cos() * pitch.cos());
        let (eye, dir, right, up) = if let (Some((p, yaw, pitch)), None) = (cam_ask.free, pano) {
            // C14 : la camera libre d'une extension, ou qu'elle soit.
            let d = dir_of(yaw, pitch);
            let r = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
            (self.loc(p), d, r, r.cross(d).normalize_or(Vec3::Y))
        } else if let (Some([reach, dyaw, dpitch, side]), None) = (cam_ask.orbit, pano) {
            // C14 : la camera autour du joueur, sans traverser les murs, et de cote pour la vue d'epaule.
            let (yaw, pitch) = (self.yaw + dyaw, (self.pitch + dpitch).clamp(-1.55, 1.55));
            let d = dir_of(yaw, pitch);
            let r = Vec3::new(-yaw.cos(), 0.0, yaw.sin());
            let start = head + r * side;
            let mut dist = 0.0;
            while dist < reach && !shared::blocks::solid(self.world.block_at(start - d * (dist + 0.4)), 0) {
                dist += 0.1;
            }
            (start - d * dist, d, r, r.cross(d).normalize_or(Vec3::Y))
        } else if self.cam == 0 || pano.is_some() {
            (eye, dir, right, up)
        } else {
            let away = if self.cam == 1 { -dir } else { dir };
            // G22 : son recul suit son attribut de distance de camera (4 sans ecart), a sa taille.
            let reach = (self.attr(false, self.me, shared::zokusei::CAMERA_DISTANCE, 4.0) * self.attr(false, self.me, shared::zokusei::SCALE, 1.0)) as f32;
            let mut dist = 0.0;
            while dist < reach && !shared::blocks::solid(self.world.block_at(head + away * (dist + 0.4)), 0) {
                dist += 0.2;
            }
            let look = if self.cam == 1 { dir } else { -dir };
            let side = if self.cam == 1 { right } else { -right };
            (head + away * dist, look, side, side.cross(look).normalize_or(Vec3::Y))
        };
        // Un coup recu fait pencher la tete un instant.
        let jolt = (self.hurt_t / 0.4).clamp(0.0, 1.0);
        let roll = ((1.0 - jolt).powi(2) * std::f32::consts::PI).sin() * 0.12 * st.damage_tilt * if jolt > 0.0 { 1.0 } else { 0.0 } + cam_ask.roll + self.penche;
        // La planete (lot P4 du plan Terre) : le jeu reste dans son monde plat ; la camera est posee a sa place sur la
        // boule, et son regard tourne comme le monde plat s'y courbe. Le haut est celui du joueur, loin du centre.
        let boule = shared::terre::planete(self.dim);
        // La Terre (lot S6) : autour du joueur, le monde plat garde la forme de la grille ici (`s`, presque une rotation) ;
        // le regard, l'horizon et le ciel sont dans le repere droit du joueur.
        let lieu = match &self.globe {
            Some(c) => Some(horizon::Lieu::new(shared::planete::globe::a_plat(c.oeil))),
            None => shared::terre::globe(self.dim).then(|| horizon::Lieu::new(self.abs(eye).into())),
        };
        // Du globe, on ne voit que la Terre : les vrais blocs restent loin derriere la camera.
        let (eye, dir) = match (&self.globe, &lieu) {
            (Some(c), Some(l)) => {
                let d = (l.s.inverse() * l.axes.transpose() * c.avant).as_vec3().normalize();
                (eye + d * 100_000.0, d)
            }
            _ => (eye, dir),
        };
        let (eye_g, dir_g, right_g, up_g, haut, repere) = if boule {
            use shared::planete::mini;
            let p = eye.as_dvec3();
            // Les axes du monde plat ici, ramenes a l'unite : en altitude, un pas de cote couvre plus d'espace qu'un
            // pas vers le haut, et le regard garderait sinon moins de pente qu'il n'en a.
            let j = mini::repere(p);
            let j = glam::DMat3::from_cols(j.x_axis.normalize(), j.y_axis.normalize(), j.z_axis.normalize());
            let w = |v: Vec3| (j * v.as_dvec3()).as_vec3().normalize_or(v);
            let haut = mini::monde(p).normalize().as_vec3();
            // Le repere du joueur, droit : l'est, le haut, le nord (la voute du ciel y est tournee).
            let est = (w(Vec3::X) - haut * w(Vec3::X).dot(haut)).normalize_or(Vec3::X);
            (mini::monde(p).as_vec3(), w(dir), w(right), w(up), haut, [est, haut, est.cross(haut)])
        } else {
            (eye, dir, right, up, Vec3::Y, [Vec3::X, Vec3::Y, Vec3::Z])
        };
        let pano_fwd = Vec3::new(self.yaw.sin(), 0.0, self.yaw.cos());
        let up_hint = match pano {
            Some(4) => -pano_fwd,
            Some(5) => pano_fwd,
            _ => haut,
        };
        let view = Mat4::look_to_rh(eye_g, dir_g, Quat::from_axis_angle(dir_g, roll) * up_hint);
        let regard_terre = lieu.map(|l| {
            if let Some(c) = &self.globe {
                return [c.droite, c.haut, c.avant].map(|v| (l.axes.transpose() * v).as_vec3().normalize());
            }
            let s = l.s.as_mat3();
            let d = (s * dir).normalize();
            let h = Quat::from_axis_angle(d, roll) * if pano.is_some() { s * up_hint } else { Vec3::Y };
            let r = d.cross(h).normalize_or(s * right);
            [r, r.cross(d), d]
        });
        let view = match (&lieu, regard_terre) {
            (Some(l), Some([_, h, d])) => Mat4::look_to_rh(Vec3::ZERO, d, h) * Mat4::from_mat3(l.s.as_mat3()) * Mat4::from_translation(-eye),
            _ => view,
        };

        // Ciel : 0 = lever du soleil, 0.25 = midi, 0.5 = coucher, 0.75 = minuit.
        let ang = self.time * std::f32::consts::TAU;
        // Sur la planete, l'heure est celle du lieu : le soleil vu d'ici.
        let mut ciel = self.ciel_terre();
        if let Some(c) = &self.globe {
            ciel.soleil = c.soleil * ciel.soleil.length();
            (self.rain, self.thunder, self.flash) = (0.0, 0.0, 0.0);
            self.tonnerres.clear();
        }
        let soleil_terre = lieu.map(|l| (l.axes.transpose() * ciel.vers_le_soleil()).as_vec3());
        // De haut, l'horizon baisse : le soleil s'y couche plus tard.
        let sn = if let (Some(s), Some(l)) = (soleil_terre, &lieu) { (s.y.clamp(-1.0, 1.0).asin() + l.creux() as f32).sin() } else if boule { haut.dot(Vec3::new(ang.cos(), ang.sin(), 0.25).normalize()) } else { ang.sin() };
        // Les eclipses vues d'ici : la part du soleil que la lune cache (d'apres celle de son diametre), la lune dans l'ombre.
        let eclipse = lieu.filter(|_| self.globe.is_none()).map_or(Default::default(), |l| ciel.eclipse(l.oeil));
        let cache = (eclipse.soleil.min(1.0) as f32).powf(1.5);
        let day = (sn * 3.0 + 0.5).clamp(0.0, 1.0) * (1.0 - 0.95 * cache * cache);
        let dusk = 1.0 - (sn.abs() * 4.0).min(1.0);
        // Sur la Terre, `horizon.wgsl` peint les couleurs du soir du cote du soleil.
        let dusk_ciel = if lieu.is_some() { 0.0 } else { dusk };
        // G60 : a la surface, le ciel de jour de la contree (sa temperature, comme Minecraft), lisse sur les contrees
        // voisines, et le brouillard de jour de Minecraft.
        let cell = (eye.x.floor() as i32 >> 2, eye.z.floor() as i32 >> 2);
        let (sky_day, fog_day) = if shared::terre::jour(self.dim) && self.sky_day.0 == cell {
            (self.sky_day.1, shared::pays::FOG)
        } else if shared::terre::jour(self.dim) {
            let mut acc = [0.0f32; 3];
            for i in -1..=1 {
                for j in -1..=1 {
                    let p = shared::gen::pays_at(self.graine(), eye.x.floor() as i32 + i * 4, eye.z.floor() as i32 + j * 4);
                    let c = p.sky_color();
                    for k in 0..3 {
                        acc[k] += c[k] / 9.0;
                    }
                }
            }
            self.sky_day = (cell, acc);
            (acc, shared::pays::FOG)
        } else {
            ([0.26, 0.50, 0.92], [0.66, 0.82, 0.97])
        };
        // G83 : dans les grottes d'iō, la brume jaune-vert de leur biome (fog_color #8cb831).
        let in_io = shared::terre::jour(self.dim) && !boule && {
            let col = (eye.x.floor() as i32 >> 2, eye.z.floor() as i32 >> 2);
            if self.io_eye.0 != col {
                self.io_eye = (col, shared::gen::io_band(self.graine(), col.0 * 4 + 2, col.1 * 4 + 2));
            }
            self.io_eye.1.is_some_and(|(lo, hi)| (lo..=hi).contains(&(eye.y.floor() as i32)))
        };
        let fog_day = if in_io { shared::gen::IO_FOG.map(|v| v as f32 / 255.0) } else { fog_day };
        let mut zenith = mix3([0.01, 0.015, 0.05], sky_day, day);
        let mut horizon = mix3([0.03, 0.05, 0.11], fog_day, day);
        horizon = mix3(horizon, [0.98, 0.56, 0.28], dusk_ciel * 0.6);
        zenith = mix3(zenith, [0.5, 0.36, 0.5], dusk_ciel * 0.25);
        let mut sun_tint = mix3([0.62, 0.72, 1.0], [1.0, 0.98, 0.93], day);
        sun_tint = mix3(sun_tint, [1.0, 0.72, 0.5], dusk * 0.5);
        let mut daylight = 0.3 + 0.7 * day;
        let mut ambient: f32 = 0.04;
        // La Terre : le ciel est ce que l'air fait de la lumiere (`shared::planete::atmosphere`), et les nuages ce que le temps en fait.
        let mut etoiles_vues = 0.0;
        let mut nues = [0.0f32; 4];
        let assombri = 1.0 - 0.38 * self.thunder * self.rain;
        if let Some(l) = lieu.as_ref().filter(|_| self.globe.is_none()) {
            use shared::planete::atmosphere;
            let d = l.oeil.normalize();
            let sol = gfx.horizon.as_ref().and_then(|h| h.sol(d)).unwrap_or(0.0).max(0.0) as f32;
            self.nuages.suivre(dt, d, sol, &ciel, soleil_terre.map_or(0.0, |s| s.y), Some((self.rain_on, self.thunder_on && self.rain_on)));
            let caches = [cache, eclipse.lune.min(1.0) as f32];
            let astres = self.nuages.astres(l, &ciel, caches);
            let c = atmosphere::couleurs(l.altitude, &astres, self.nuages.couche.brume as f64);
            self.nuages.expo = c.expo;
            etoiles_vues = horizon::etoiles(&astres, l);
            // (La nuit, c'est a la lune que les nuages barrent la route.)
            let astre = if d.dot(ciel.vers_le_soleil()) > 0.03 { ciel.vers_le_soleil() } else { ciel.vers_la_lune(l.oeil) };
            let passe = gfx.horizon.as_ref().filter(|_| st.clouds).map_or([1.0; 2], |h| self.nuages.passe(&h.bruit, l.oeil, l.altitude, d, astre));
            let suit = 1.0 - (-dt * 1.5).exp();
            self.rayons += (passe[0] - self.rayons) * suit;
            self.clairiere += (passe[1] - self.clairiere) * suit;
            // Dessous un ciel couvert, tout vient des nuages : gris, trois fois plus clair en haut qu'a l'horizon.
            let dessous = ((self.nuages.couche.bas - l.altitude as f32) / 200.0).clamp(0.0, 1.0);
            let couvert = (self.nuages.couche.couvert.max(self.rain) * 1.6 - 0.6).clamp(0.0, 1.0) * dessous;
            let (ombre, ouvre) = self.nuages.dessous(l.altitude, &astres, c.expo);
            self.nuages.expo = c.expo * (1.0 + (ouvre - 1.0) * couvert);
            let gris = atmosphere::ecran(ombre, self.nuages.expo as f64);
            zenith = mix3(c.zenith, atmosphere::ecran(ombre * 1.3, self.nuages.expo as f64), 0.9 * couvert);
            horizon = mix3(c.horizon, atmosphere::ecran(ombre * 0.6, self.nuages.expo as f64), 0.9 * couvert);
            // (Les nuages en volume, eux, sont deja dans ce que l'eau renvoie.)
            nues = [gris[0], gris[1], gris[2], if st.clouds { 0.0 } else { 0.75 * couvert }];
            let k = (0.62 + 0.38 * self.clairiere) * assombri;
            sun_tint = mix3([0.62, 0.72, 1.0], mix3([1.0; 3], c.soleil, 0.6), day).map(|x| x * k);
        }
        match self.dim {
            _ if self.globe.is_some() => {}
            // Abime : ni ciel ni jour, une lueur rouge permanente.
            // G60 : le brouillard de chaque contree de Yomi (le fog_color des biomes du Nether).
            shared::terre::YOMI => {
                use shared::gen::Yomi;
                let fog: u32 = match shared::gen::yomi_biome(self.graine(), eye.x.floor() as i32, eye.z.floor() as i32) {
                    Yomi::Wastes => 0x330808,
                    Yomi::Crimson => 0x330303,
                    Yomi::Warped => 0x1A051A,
                    Yomi::Souls => 0x1B4745,
                    Yomi::Basalt => 0x685F70,
                };
                horizon = [(fog >> 16) as f32 / 255.0, ((fog >> 8) & 255) as f32 / 255.0, (fog & 255) as f32 / 255.0];
                zenith = horizon;
                daylight = 0.0;
                ambient = 0.16;
            }
            // Zenith : crepuscule violet fige.
            shared::terre::TAKAMA => {
                zenith = [0.03, 0.01, 0.07];
                horizon = [0.10, 0.05, 0.16];
                sun_tint = [0.82, 0.74, 1.0];
                daylight = 0.8;
                ambient = 0.10;
            }
            // Un monde sans jour ni nuit : une penombre grise qui ne bouge pas.
            d if !shared::terre::jour(d) => {
                zenith = [0.05, 0.05, 0.09];
                horizon = [0.12, 0.12, 0.18];
                sun_tint = [0.8, 0.85, 1.0];
                daylight = 0.5;
                ambient = 0.10;
            }
            _ => {}
        }
        // L'Astral luit de lui-meme : la nuit, on y voit ses etres venir.
        if shared::terre::fige(self.dim) {
            ambient = 0.30;
            daylight = daylight.max(0.62);
            sun_tint = mix3(sun_tint, [0.78, 0.66, 1.0], 0.6);
        }
        // Pluie et orage, comme dans Minecraft : le ciel se ternit (jusqu'aux trois quarts vers le gris) et le
        // jour baisse de 5/16 pour la pluie, autant pour l'orage. Un eclair blanchit le ciel un instant.
        if shared::terre::jour(self.dim) && (self.rain > 0.0 || self.flash > 0.0) {
            let dull = |c: [f32; 3], rain: f32, thunder: f32| -> [f32; 3] {
                let grey = (c[0] * 0.3 + c[1] * 0.59 + c[2] * 0.11) * 0.6;
                let k = 1.0 - rain * 0.75;
                let mut out = c.map(|x| x * k + grey * (1.0 - k));
                let grey2 = (out[0] * 0.3 + out[1] * 0.59 + out[2] * 0.11) * 0.2;
                let k2 = 1.0 - thunder * 0.75;
                out = out.map(|x| x * k2 + grey2 * (1.0 - k2));
                out
            };
            let thunder = self.thunder * self.rain;
            if lieu.is_none() {
                zenith = dull(zenith, self.rain, thunder);
                horizon = dull(horizon, self.rain, thunder);
                daylight *= (1.0 - self.rain * 5.0 / 16.0) * (1.0 - thunder * 5.0 / 16.0);
            }
            // L'eclat de l'eclair, sauf si on l'a masque (accessibilite).
            if self.flash > 0.0 && !st.hide_lightning {
                let f = (self.flash / 0.35).min(1.0);
                zenith = zenith.map(|x| x + (0.9 - x) * f);
                horizon = horizon.map(|x| x + (0.95 - x) * f);
                ambient = ambient.max(0.6 * f);
            }
        }
        // Les tempetes d'Amerique : leur voile prend l'horizon, puis le ciel ; l'orage geant assombrit tout.
        let temps_ici = self.tempete.temps;
        let (voile, part) = shared::ciel::ciel(self.dim).map_or(([0.0; 3], 0.0), |c| temps_ici.voile(c.teintes));
        if part > 0.01 {
            let lueur = (0.12 + 0.88 * day) * (1.0 - 0.25 * temps_ici.geant.max(temps_ici.ouragan));
            let v = voile.map(|x| x * lueur);
            horizon = mix3(horizon, v, part * 0.95);
            zenith = mix3(zenith, v, part * if temps_ici.geant >= part { 0.55 } else { 0.85 });
            // Sous l'orage geant, un jour vert et bas, mais on voit venir la tornade.
            daylight = daylight.max((0.3 + 0.7 * day) * 0.62 * temps_ici.geant.max(temps_ici.ouragan));
            // La neige et la poussiere dans l'air repandent la lumiere : il fait pale, pas noir.
            daylight += ((0.3 + 0.7 * day) - daylight).max(0.0) * temps_ici.blizzard.max(temps_ici.poussiere * 0.8);
            if temps_ici.poussiere > 0.0 {
                sun_tint = mix3(sun_tint, [1.0, 0.62, 0.30], temps_ici.poussiere * 0.8);
            }
        }
        // Le ciel des Alpes : l'orage de montagne assombrit, le foehn rend l'air limpide et bleu, les cimes rosissent
        // au coucher.
        if temps_ici.orage > 0.01 {
            daylight *= 1.0 - 0.35 * temps_ici.orage;
        }
        if temps_ici.foehn > 0.01 {
            zenith = mix3(zenith, [0.20, 0.42, 0.86].map(|x| x * (0.2 + 0.8 * day)), 0.35 * temps_ici.foehn);
        }
        if temps_ici.embrase > 0.01 {
            horizon = mix3(horizon, [1.0, 0.56, 0.62], 0.45 * temps_ici.embrase);
            sun_tint = mix3(sun_tint, [1.0, 0.58, 0.64], 0.85 * temps_ici.embrase);
            // La derniere lumiere s'attarde sur les cimes : assez pour voir leur roche rose.
            daylight = daylight.max((0.55 + 0.35 * day) * temps_ici.embrase);
        }
        // Vision nocturne : tout s'eclaire, et la lumiere vacille dans les dix dernieres secondes.
        if let Some(&(_, _, left)) = self.effects.iter().find(|e| e.0 == shared::effects::NIGHT_VISION) {
            let k = if left < 0.0 || left > 200.0 { 1.0 } else { 0.7 + 0.3 * (left * std::f32::consts::PI * 0.2).sin() };
            ambient = ambient.max(k);
        }
        // L'extension « Vision nocturne » : comme l'effet, sans fin.
        if self.ext_night_vision() {
            ambient = ambient.max(self.ext_night_level());
        }
        let range = st.view as f32 * 16.0;
        // Cecite : on n'y voit qu'a cinq blocs, sous un ciel noir ; tenebres : la vue respire.
        let blind = self.fx(shared::effects::BLINDNESS).is_some();
        if blind {
            (zenith, horizon) = ([0.0; 3], [0.0; 3]);
        }
        let mut fog = [horizon[0], horizon[1], horizon[2], range * 0.55];
        let mut fog_end = range - 8.0;
        if self.dim == shared::terre::YOMI {
            fog[3] = 12.0;
            fog_end = fog_end.min(90.0);
        }
        // n° 45 a 54 : le terrain lointain, a la surface : le brouillard recule jusqu'a son bord.
        let far_on = shared::terre::jour(self.dim) && !boule && lieu.is_none() && st.far_view > st.view && !self.world.chunks.is_empty() && std::env::var("EPICUBE_LOINTAIN").map_or(true, |v| v != "non");
        if far_on {
            let far = st.far_view as f32 * 16.0;
            (fog[3], fog_end) = (fog[3].max(far * 0.45), far - 16.0);
        }
        // La mini-planete est chargee entiere : on la voit d'un bout a l'autre, meme de tout en haut.
        if boule {
            (fog[3], fog_end) = (700.0, 1100.0);
        }
        // Sur la Terre, l'air voile l'horizon lui-meme (`horizon.wgsl`) ; de pres, il ne se voit pas.
        if lieu.is_some() {
            (fog[3], fog_end) = (1.0e6, 2.0e6);
        }
        // Les tempetes d'Amerique ferment la vue ; sous un toit, on y voit plus clair.
        if let Some(v) = temps_ici.vue() {
            let v = v * (1.0 + 3.0 * self.tempete.abri);
            fog_end = fog_end.min(v * 2.0);
            fog[3] = fog[3].min(v * 0.25);
        }
        // Dans la mer de brouillard, tout est gris ; au-dessus, on en sort d'un coup.
        let dessus_lac = (self.abs(self.pos)[1] + 1.62) as f32 - self.graine().sea() as f32;
        if let (Some(v), Some(c)) = (temps_ici.dans_la_mer(dessus_lac), shared::ciel::ciel(self.dim)) {
            fog_end = fog_end.min(v * 2.0);
            fog[3] = fog[3].min(v * 0.2);
            let gris = c.teintes.brume.map(|x| x * (0.25 + 0.75 * day));
            (fog[0], fog[1], fog[2]) = (gris[0], gris[1], gris[2]);
            let k = ((shared::ciel::MER - dessus_lac) / 1.5).clamp(0.0, 1.0) * temps_ici.mer;
            horizon = mix3(horizon, gris, k);
            zenith = mix3(zenith, gris, k * 0.9);
        }
        // Les lunettes de neige : ni tempete ni mer de brouillard ne ferment la vue a moins de trente blocs.
        if self.armor.first().copied().flatten().is_some_and(|c| c.id == shared::apport::LUNETTES_NEIGE) {
            fog[3] = fog[3].max(30.0);
            fog_end = fog_end.max(72.0);
        }
        // Les vrais chunks sont charges dans un cercle de `view` chunks autour de celui du joueur, mais le dernier anneau
        // n'est pas maille (il lui manque ses voisins), d'autres arrivent encore, ou la carte n'a plus de place : le
        // terrain lointain commence au bord du disque vraiment dessine (un chunk et demi plus tot), et s'efface la ou un
        // vrai chunk est dessine (comme Horizon : la tuile grossiere reste tant que le detail manque).
        let meshed = gfx.meshed_radius(((eye.x / 16.0).floor() as i32, (eye.z / 16.0).floor() as i32), st.view);
        let near_r = (meshed as f32 - 1.5).max(0.0) * 16.0;
        if self.debug {
            self.gpu_mem = [gfx.terrain_bytes().0 as u64, gfx.far_bytes()];
        }
        prof::mark("lointain");
        gfx.far_frame(
            far_on.then(|| lointain::Wish {
                seed: self.graine(),
                cam: [eye.x as f64 + self.origin[0] as f64, eye.z as f64 + self.origin[1] as f64],
                far: st.far_view as f64 * 16.0,
                near: near_r as f64,
                view: st.view,
                detail: 1.0,
            }),
            self.origin,
            eye.to_array(),
            proj * view,
        );
        // Plus bas que toutes les fosses des mers : ni horizon ni astres.
        let enfoui = lieu.as_ref().is_some_and(|l| l.altitude < -14_000.0);
        let vue = lieu.zip(regard_terre).filter(|_| !enfoui).map(|(lieu, regard)| horizon::Vue {
            lieu,
            proj,
            regard,
            champ: [1.0 / proj.x_axis.x, 1.0 / proj.y_axis.y],
            oeil_plat: eye,
            ciel,
            nuages: (st.clouds && !self.underlava && self.globe.is_none()).then(|| [self.temps_ici().part, self.rain, self.clock]),
            eclipse: [cache, eclipse.lune.min(1.0) as f32],
            couches: if self.globe.is_some() { Default::default() } else { self.nuages },
            assombri,
            averse: if self.globe.is_none() && self.temps_ici().degres > 0.0 { self.averse } else { 0.0 },
            eclair: if st.hide_lightning { 0.0 } else { (self.flash / 0.35).clamp(0.0, 1.0) },
            // Du globe, aucun vrai bloc ne perce l'horizon.
            vue: if self.globe.is_some() { -1 } else { st.view },
            finesse: if self.globe.is_some() { 3.0 } else { 1.0 },
            mer: st.water > 1,
            saison: self.saison(),
            aspects: self.aspects_de_la_terre(st.water, head),
        });
        if self.recus.back().is_none_or(|d| self.clock - d.0 >= 1.0 || self.clock < d.0) {
            if self.recus.back().is_some_and(|d| self.clock < d.0) {
                self.recus.clear();
            }
            self.recus.push_back((self.clock, self.net.recus.load(std::sync::atomic::Ordering::Relaxed)));
            if self.recus.len() > 11 {
                self.recus.pop_front();
            }
            if std::env::var_os("EPICUBE_DEBIT").is_some() {
                println!("debit {:.0} kbit/s ; horizon (gardees, dessinees, attendues) {:?}", self.debit(), self.compte_horizon);
            }
        }
        gfx.horizon_frame(vue, |k| self.surface_la(k));
        if let Some(h) = gfx.horizon.as_mut().filter(|h| h.actif) {
            let mut list = h.demandes();
            if let Some(a) = &self.horizon_http {
                a.demander(std::mem::take(&mut list));
                let (arrivees, manquent) = a.arrivees();
                h.recevoir(arrivees);
                list = manquent;
            }
            // Le serveur en prend soixante-quatre a la fois.
            for lot in list.chunks(64) {
                self.net.send(ClientMsg::Horizon { list: lot.to_vec() });
            }
            self.compte_horizon = h.compte();
        }
        prof::mark("scene");
        if blind {
            (fog[3], fog_end) = (0.0, 5.0);
        } else if self.fx(shared::effects::DARKNESS).is_some() {
            fog_end = fog_end.min(16.0 + 10.0 * st.darkness_pulse * (self.clock * 1.6).sin().abs());
            fog[3] = fog[3].min(fog_end * 0.3);
        }
        let deja = self.underwater;
        self.underwater = self.world.water_at(eye) && !self.au_sec(eye);
        let mut sous_l_eau = 0.0;
        let mut boit = [0.42, 0.11, 0.10];
        self.sound_frame(dt, if self.globe.is_some() { head } else { eye }, right);
        if self.underwater {
            // Ce que l'eau elle-meme rend de lumiere : elle boit d'abord le rouge, et le jour s'y perd a mesure qu'on descend.
            sous_l_eau = self.world.eau_sur(eye).max(lieu.as_ref().map_or(0.0, |l| -l.altitude as f32)).max(0.01);
            // Un lac, un marais et la mer n'ont pas la meme eau : elle se dit par sa couleur (`charge_de_l_eau`).
            let p = self.abs(eye);
            let c = shared::gen::pays_at(self.graine(), p[0].floor() as i32, p[2].floor() as i32).water_color();
            let suit = if deja { 1.0 - (-dt * 1.5).exp() } else { 1.0 };
            for (t, (c, r)) in self.eau_ici.iter_mut().zip(c.into_iter().zip(shared::gen::Pays::Plains.water_color())) {
                *t += (c as f32 / r as f32 - *t) * suit;
            }
            let x = self.eau_ici[0] / self.eau_ici[2].max(0.05) - 1.0;
            let charge = (x * if x > 0.0 { 0.5 } else { 0.36 }).clamp(-0.21, 6.0);
            boit = std::array::from_fn(|k| [0.42, 0.11, 0.10][k] + [0.06, 0.14, 0.34][k] * charge);
            let jour = 0.8f32.powf(15.0 * (1.0 - daylight));
            horizon = std::array::from_fn(|k| [0.17, 0.31, 0.33][k] * self.eau_ici[k].min(1.6) * jour * (-0.8 * boit[k] * sous_l_eau / 2.2).exp());
            zenith = horizon;
            fog = [horizon[0], horizon[1], horizon[2], 1.0];
            fog_end = 24.0;
            // Le pouvoir des marees : on voit clair et loin sous l'eau (LightTexture, la vision sous l'eau).
            if self.fx(shared::effects::CONDUIT_POWER).is_some() {
                ambient = ambient.max(1.0);
                fog_end = 64.0;
            }
        }
        // La tete dans la neige poudreuse : on n'y voit qu'a deux blocs, dans un blanc bleute (FogRenderer).
        self.underpowder = self.world.block_at(eye) == shared::kori::KONAYUKI;
        if self.underpowder {
            horizon = [0.623, 0.734, 0.785];
            zenith = horizon;
            fog = [0.623, 0.734, 0.785, 0.0];
            fog_end = 2.0;
        }
        let noye = self.world.liquide_en(eye);
        self.brut = noye == Some(BRUT);
        self.underlava = self.brut || noye == Some(LAVA);
        let noyau = lieu.as_ref().is_some_and(|l| shared::planete::profondeur::fer_liquide(l.altitude));
        if self.underlava {
            // Le fer en fusion du noyau eblouit ; dans le petrole, il fait nuit.
            horizon = if self.brut { [0.006, 0.005, 0.003] } else if noyau { [1.0, 0.78, 0.42] } else { [0.6, 0.16, 0.02] };
            zenith = horizon;
            fog = [horizon[0], horizon[1], horizon[2], 0.0];
            fog_end = if self.brut { 0.3 } else { 2.0 };
        } else if enfoui {
            // Sous la croute, le fond est noir, ou de la couleur du fer en fusion.
            horizon = if noyau { [1.0, 0.78, 0.42] } else { [0.02, 0.02, 0.025] };
            zenith = horizon;
            (fog[0], fog[1], fog[2]) = (horizon[0], horizon[1], horizon[2]);
        }
        // La lumiere du ciel vient du soleil, ou de la lune la nuit (plus faible) : elle donne au relief, aux reflets de
        // l'eau et aux ombres portees leur direction. Rien dans l'Abime ; a Zenith, un crepuscule fige.
        // Sur la Terre, sa direction dans le monde plat d'ici.
        let sun_dir = match (soleil_terre, &lieu) {
            (Some(s), Some(l)) => (l.s.inverse().as_mat3() * s).normalize(),
            _ => Vec3::new(ang.cos(), ang.sin(), 0.25).normalize(),
        };
        // La lune : en face du soleil ; sur la Terre, a sa vraie place, d'autant plus claire qu'elle est pleine.
        let (lune_dir, lune_k) = match &lieu {
            Some(l) => {
                let age = ciel.age();
                ((l.s.inverse() * l.axes.transpose() * ciel.vers_la_lune(l.oeil)).as_vec3().normalize(), (0.5 - 0.5 * age.cos()) as f32 * (1.0 - 0.8 * eclipse.lune.min(1.0) as f32))
            }
            None => (-sun_dir, 1.0),
        };
        let rise = |d: Vec3| ((d.dot(haut) - 0.02) / 0.25).clamp(0.0, 1.0);
        let (light_dir, light_k) = match self.dim {
            d if shared::terre::jour(d) => {
                let (ks, km) = (rise(sun_dir) * (1.0 - cache), 0.35 * lune_k * rise(lune_dir));
                let k = if ks >= km { ks } else { km } * if lieu.is_some() { self.rayons } else { 1.0 - self.rain * 0.7 };
                (if ks >= km { sun_dir } else { lune_dir }, k)
            }
            shared::terre::TAKAMA => (Vec3::new(0.4, 0.85, 0.35).normalize(), 0.5),
            _ => (Vec3::Y, 0.0),
        };
        // Les ombres du soleil : sa vue, orthographique, centree sur la camera ; recalee sur les pixels de la carte
        // pour que les ombres ne fourmillent pas quand on bouge. Le soleil n'y avance que par pas d'un quart de
        // degre (un peu plus d'un pas par seconde) : entre deux pas, la carte des ombres du terrain resert (n° 68).
        gfx.set_shadows(if pano.is_some() || boule { 0 } else { st.sun_shadows });
        let shadow_side = gfx.shadow_size;
        let shadow_dir = {
            let step = 0.25f32.to_radians();
            let a = (light_dir.y.atan2(light_dir.x) / step).round() * step;
            Vec3::new(a.cos() * light_dir.truncate().length(), a.sin() * light_dir.truncate().length(), light_dir.z).normalize_or(light_dir)
        };
        let shadow_vp = {
            let light_dir = shadow_dir;
            let up = if light_dir.y.abs() > 0.99 { Vec3::Z } else { Vec3::Y };
            let v = Mat4::look_at_rh(eye + light_dir * 300.0, eye, up);
            let r = gfx::SHADOW_REACH;
            let vp = Mat4::orthographic_rh(-r, r, -r, r, 1.0, 600.0) * v;
            let half = shadow_side.max(1) as f32 / 2.0;
            let o = vp.project_point3(Vec3::ZERO);
            let snap = Mat4::from_translation(Vec3::new((o.x * half).round() / half - o.x, (o.y * half).round() / half - o.y, 0.0));
            snap * vp
        };
        // De l'espace au repere des etoiles.
        let etoiles = shared::planete::astres::tourne(ciel.jd).transpose();
        // La voute du ciel : tournee avec le joueur sur la mini-planete ; sur la Terre, celle des etoiles, qui tourne autour
        // des poles.
        let voute = match &lieu {
            Some(l) => {
                let m = (l.s.inverse() * l.axes.transpose() * shared::planete::astres::tourne(ciel.jd)).as_mat3();
                [m.x_axis, m.y_axis, m.z_axis]
            }
            None => repere,
        };
        let rich = gfx.rich;
        // Le vent, qui ride l'eau. (Ailleurs que sur la Terre, une petite brise.)
        let souffle = if self.tempete.air.is_some() { self.vent_ici() } else { (Vec3::new(0.8, 0.0, 0.6), 3.0) };
        let shadows = if shadow_side > 0 && rich { 0.8 * light_k } else { 0.0 };
        let u = Uniforms {
            view_proj: (proj * view).to_cols_array_2d(),
            cam: [eye_g.x, eye_g.y, eye_g.z, self.clock],
            fog,
            params: [daylight, fog_end, st.brightness, ambient],
            sun: [sun_tint[0], sun_tint[1], sun_tint[2], near_r],
            // Textures en 128 : l'atlas a un niveau de detail de plus, le dernier choisi se decale d'autant.
            opts: [st.filtering as f32, (1u32 << st.aniso) as f32, (st.mipmaps as usize + texres::scale() - 1) as f32, st.cutout_leaves as u8 as f32],
            look: [st.light_steps, if st.smooth_light { st.corner_shadows } else { 0.0 }, st.relief, rich as u8 as f32],
            light: [light_dir.x, light_dir.y, light_dir.z, light_k],
            fx: [if rich { st.relief_mode as f32 } else { 0.0 }, 0.0, shadows, if rich { st.water as f32 } else { st.water.min(1) as f32 }],
            zenith: [zenith[0], zenith[1], zenith[2], shadow_side as f32],
            shadow_vp: shadow_vp.to_cols_array_2d(),
            // Le ciel garde : l'angle du soleil, les etoiles (seulement la nuit), la pluie.
            sky: [ang.cos(), ang.sin(), {
                let night = if self.dim == shared::terre::TAKAMA { 1.0 } else if lieu.is_some() { etoiles_vues } else { (1.0 - day) * (1.0 - self.rain) };
                if night > 0.05 { night } else { 0.0 }
            }, if shared::terre::jour(self.dim) { self.rain } else { 0.0 }],
            horizon: [horizon[0], horizon[1], horizon[2], 0.0],
            // w : jusqu'ou les nuages se voient (en carre autour de la camera, comme quand ils etaient refaits a chaque
            // image) ; ceux construits d'avance au-dela attendent que la camera approche.
            right: [right_g.x, right_g.y, right_g.z, ((fog_end.min(st.cloud_dist as f32 * 16.0) / CLOUD_CELL).ceil() + 1.5) * CLOUD_CELL],
            // w : le terrain lointain se dessine (les chunks qui apparaissent s'y fondent en trame, n° 50).
            up: [up_g.x, up_g.y, up_g.z, if far_on || lieu.is_some() { 1.0 } else { 0.0 }],
            // Les lampes portees sont dans le monde plat ; le shader les compare a des points deja courbes.
            lampes: if boule { [[0.0; 4]; 4] } else { self.lampes_portees(eye) },
            planete: if boule { [1.0, shared::planete::mini::COTE as f32, shared::planete::mini::PAS as f32, 0.0] } else if let Some(l) = &lieu { [(1.0 - (1.0 + l.altitude.max(0.0) / 6_371_000.0).powi(-2)).sqrt() as f32, noyau as u8 as f32, ((l.altitude - 12_000.0) / 40_000.0).clamp(0.0, 1.0) as f32, 1.0] } else { [0.0; 4] },
            plan_sun: [sun_dir.x, sun_dir.y, sun_dir.z, 0.0],
            plan_x: voute[0].extend(0.0).to_array(),
            plan_y: voute[1].extend(0.0).to_array(),
            plan_z: voute[2].extend(0.0).to_array(),
            plan_lune: lieu.map_or([0.0; 4], |l| (etoiles * ciel.vers_la_lune(l.oeil)).as_vec3().extend(0.0).to_array()),
            eau: [gfx::EAU[0], gfx::EAU[1], gfx::EAU[2], souffle.1],
            vent: [souffle.0.x, souffle.0.z, if lieu.is_some() && self.globe.is_none() { 1.0 } else { 0.0 }, sous_l_eau],
            vers: lieu.map_or([[0.0; 4]; 3], |l| {
                let s = l.s.as_mat3();
                [s.x_axis.extend(0.0), s.y_axis.extend(l.creux() as f32), s.z_axis.extend(0.0)].map(|v| v.to_array())
            }),
            gris: nues,
            boit: [boit[0], boit[1], boit[2], gfx.scene_size().1 as f32],
            ..Default::default()
        };
        // La passe finale : le soleil a l'ecran (ses rayons), le halo, l'ambiance de la contree, les nuages en volume.
        let fx = {
            let clip = proj * view * (eye_g + sun_dir * 100.0).extend(1.0);
            let on_screen = clip.w > 0.0;
            let ndc = clip.truncate() / clip.w.max(1e-4);
            let sun_k = rise(sun_dir) * (1.0 - self.rain);
            let surface = shared::terre::jour(self.dim) && !boule && lieu.is_none() && !self.underwater && !self.underlava && !self.underpowder;
            let rays = if st.god_rays && surface && on_screen && pano.is_none() { 0.55 * sun_k } else { 0.0 };
            let target = if st.grading || shared::terre::fige(self.dim) { self.grade_target(eye, day, dusk) } else { [1.0, 1.0, 1.0, 1.0, 1.0] };
            let k = 1.0 - (-dt * 1.2).exp();
            for (g, t) in self.grade.iter_mut().zip(target) {
                *g += (t - *g) * k;
            }
            gfx::PostFx {
                sun_uv: [ndc.x * 0.5 + 0.5, 0.5 - ndc.y * 0.5],
                rays,
                bloom: st.bloom,
                grade: [self.grade[0], self.grade[1], self.grade[2]],
                saturation: self.grade[3],
                contrast: self.grade[4],
                clouds: if st.vol_clouds && st.clouds && surface { 0.48 + 0.4 * self.rain } else { 0.0 },
                cloud_y: CLOUD_Y,
                time: self.clock,
                eye: eye.to_array(),
                right: right.to_array(),
                up: up.to_array(),
                fwd: dir.to_array(),
                aspect: w / h,
                sun_dir: sun_dir.to_array(),
                daylight: day,
                rain: self.rain,
                sun_tint,
                zenith,
                horizon,
            }
        };
        let vol_clouds = fx.clouds > 0.0 && rich;

        prof::mark("blocs animes");
        // Les listes de l'image precedente, videes : leur memoire resert (elles etaient refaites de zero a chaque image).
        let [ents_v, mut glow, mut through, mut overlay] = std::mem::take(&mut self.spare);
        let mut ents = Ents { v: ents_v, boxes: std::mem::take(&mut self.spare_boxes), quads: std::mem::take(&mut self.spare_quads) };
        ents.boxes.clear();
        ents.quads.clear();
        // Ce qui est hors du champ de la camera n'est pas construit (n° 56) ; avec les ombres du soleil, un peu de
        // marge : une creature juste hors champ porte encore son ombre dans le champ.
        let sight = if boule { gfx::Sight::tout() } else { gfx::Sight::new(&(proj * view), if u.fx[2] > 0.0 { 6.0 } else { 0.5 }) };
        for v in [&mut ents, &mut glow, &mut through, &mut overlay] {
            v.clear();
        }
        // Le ciel est garde sur la carte : refait seulement quand ce qu'il montre change (la phase de la lune, ou
        // le monde) ; le shader le fait tourner, lui donne ses couleurs et fait scintiller les etoiles (n° 41).
        let celestial = !self.underwater && !self.underlava && !enfoui && (self.dim == shared::terre::TAKAMA || shared::terre::jour(self.dim));
        // Sur la Terre, les planetes changent de place d'un jour a l'autre.
        let sky_key = 1 + ((self.dim as u64) << 40) + ((celestial as u64) << 4) + ((if lieu.is_some() { ciel.jd as u64 } else { self.day % 8 }) << 8);
        if self.kept_sky != sky_key {
            self.kept_sky = sky_key;
            gfx.keep(gfx::Kept::Sky, sky_key, &self.build_sky(celestial), &[], 0.0);
        }
        // G21 : les ombres des joueurs (rayon 0,5), et leur distance d'affichage (64 blocs fois le reglage).
        let mut player_shadows: Vec<(Vec3, f32, f32)> = Vec::new();
        for (rid, r) in self.others.iter() {
            // Position inconnue : le joueur est dans une autre dimension. Trop pres : on serait dans sa tete.
            if r.target == Vec3::ZERO || r.shown.distance(self.pos) < 0.7 {
                continue;
            }
            if r.shown.distance(self.pos) > 64.0 * st.entity_distance || !sight.sees(r.shown + Vec3::Y, 1.5) {
                continue;
            }
            if st.entity_shadows {
                player_shadows.push((r.shown, 0.5 * self.scale_of(*rid), 1.0));
            }
            let l = self.light_at(r.shown + Vec3::Y);
            let hit = match frozen_swing() {
                Some(p) => (p.sqrt() * std::f32::consts::PI).sin(),
                None if r.swing > 0.0 => ((1.0 - r.swing / SWING).sqrt() * std::f32::consts::PI).sin(),
                None => 0.0,
            };
            // Assis dans un vehicule : a sa place, que l'on calcule ici pour qu'il ne traine pas derriere.
            let seated = r.seat.and_then(|(v, k, n)| self.mobs.get(&v).map(|m| {
                let off = mk::siege_en_pente(m.kind, m.state as i16, mk::seat_offset(m.kind, m.yaw as f64, k as usize, n as usize, true, false), m.yaw as f64);
                let drop = shared::mobs::seat_drop(m.kind, m.state.max(0.0) as i16) as f32;
                let la = Vec3::new(off[0] as f32, off[1] as f32 - drop, off[2] as f32);
                match mk::is_boat(m.kind).then(|| self.bercer(m.shown, m.yaw, coques::TAILLE, souffle.1)).flatten() {
                    Some((haut, q)) => m.shown + q * la + Vec3::Y * haut,
                    None => m.shown + la,
                }
            })).or_else(|| self.engins.keys().find_map(|e| self.siege(*e, *rid)).map(|s| s.0));
            let lain = if r.sleeping { bed_yaw(&self.world, r.shown) } else { None };
            let who = Person { feet: seated.unwrap_or(r.shown), yaw: r.yaw, body_yaw: lain.unwrap_or(r.body_yaw), pitch: r.pitch, walk: r.walk, speed: r.speed, air: if seated.is_some() { 0.0 } else { r.air_k }, sneak: r.sneak_k, hit, guard: r.guard, aim: r.aim, charge: r.charge, lying: r.sleeping, sit: seated.is_some(), held: r.held, off: r.off, art: r.art, gear: r.gear, trims: r.trims, tints: r.tints, hurt: r.hurt > 0.0, breath: self.clock, veiled: r.veiled, scale: self.scale_of(*rid), head_skin: self.head_slot(r.head), face: face_of(*rid, self.clock, r.hurt > 0.0, r.sleeping, hit > 0.05 || r.charge || r.aim, r.talk > 0.0 || r.eating) };
            push_person(&mut ents, &self.skin_models[r.slot], au_sol::Fonds { shapes, corps: models, betes: &self.betes }, &who, l);
            // G21 : en spectateur, la touche des contours fait luire tous les joueurs.
            if r.glow || (self.outlines && self.mode == shared::rules::SPECTATOR) {
                push_person(&mut glow, &self.skin_models[r.slot], au_sol::Fonds { shapes, corps: models, betes: &self.betes }, &Person { veiled: false, ..who }, l);
            }
        }
        // G19 : les wara-ningyo, a l'aspect du joueur que nomme leur profil (sinon la poupee de paille), dans leur pose.
        for (id, m) in self.mobs.iter().filter(|(_, m)| m.kind == mk::WARA_NINGYO) {
            if m.shown.distance_squared(self.pos) > 96.0 * 96.0 {
                continue;
            }
            let d = self.kazari.get(id);
            let slot = d.filter(|d| !d.profile.is_empty()).and_then(|d| self.others.values().find(|r| r.name.eq_ignore_ascii_case(&d.profile))).map_or(skin::DEFAULT, |r| r.slot);
            let pose = d.map_or(shared::kyojin::STANDING, |d| d.pose);
            let l = self.light_at(m.shown + Vec3::Y);
            let lying = matches!(pose, shared::kyojin::SLEEPING | shared::kyojin::SWIMMING | shared::kyojin::FALL_FLYING);
            let who = Person { feet: m.shown, yaw: m.yaw, body_yaw: m.yaw, pitch: 0.0, walk: 0.0, speed: 0.0, air: 0.0, sneak: if pose == shared::kyojin::CROUCHING { 1.0 } else { 0.0 }, hit: 0.0, guard: false, aim: false, charge: false, lying, sit: false, held: m.gear.0, off: 0, art: [0; 2], gear: [m.gear.1, m.gear.2[0], m.gear.2[1], m.gear.2[2]], trims: m.trims, tints: m.tints, hurt: m.hurt > 0.0, breath: self.clock, veiled: false, scale: self.attr(true, *id, shared::zokusei::SCALE, 1.0) as f32, head_skin: None, face: face_of(*id, self.clock, m.hurt > 0.0, lying, false, false) };
            push_person(&mut ents, &self.skin_models[slot], au_sol::Fonds { shapes, corps: models, betes: &self.betes }, &who, l);
        }
        // Les bannieres nobori des alentours : la hampe, la traverse et l'etoffe, qui se balance en cinq secondes,
        // chacune a son rythme (celui de sa case, comme dans Minecraft).
        self.ent_frame = self.ent_frame.wrapping_add(1);
        let mut ent_cache = std::mem::take(&mut self.ent_cache);
        let mut eau_cache = std::mem::take(&mut self.eau_cache);
        for (key, list) in &self.banners {
            let Some(c) = self.world.chunks.get(key) else { continue };
            for p in list {
                let at = Vec3::new(p[0] as f32 + 0.5, p[1] as f32, p[2] as f32 + 0.5);
                if at.distance_squared(self.pos) > 96.0 * 96.0 || !(0..H as i32).contains(&p[1]) || !sight.sees(at + Vec3::Y, 2.0) {
                    continue;
                }
                let (lx, ly, lz) = ((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                let i = idx(lx, ly, lz);
                let (b, m) = (c.b[i], c.m[i]);
                let Some(color) = shared::dyes::banner_any(b) else { continue };
                let w = self.abs_cell(*p);
                let beat = (w[0] as i64 * 7 + w[1] as i64 * 9 + w[2] as i64 * 13).rem_euclid(100) as f32;
                let phase = (beat + self.clock * 20.0).rem_euclid(100.0) / 100.0;
                let cloth = nobori::design(color, c.art_at(lx, ly, lz));
                nobori::push_banner(&mut ents, at, b, m, phase, cloth, self.light_at(at + Vec3::Y * 0.5));
            }
        }
        // Les panneaux kanban et les ema des alentours : la planche de loin, l'ecrit jusqu'a soixante-quatre blocs.
        for (key, list) in &self.signs {
            let Some(c) = self.world.chunks.get(key) else { continue };
            for p in list {
                let at = Vec3::new(p[0] as f32 + 0.5, p[1] as f32, p[2] as f32 + 0.5);
                if at.distance_squared(self.pos) > 96.0 * 96.0 || !(0..H as i32).contains(&p[1]) || !sight.sees(at + Vec3::Y, 2.0) {
                    continue;
                }
                let (lx, ly, lz) = ((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                let i = idx(lx, ly, lz);
                let (b, m) = (c.b[i], c.m[i]);
                if !shared::woods::is_sign(b) {
                    continue;
                }
                let read = at.distance_squared(eye) < kanban::READ * kanban::READ;
                let text = c.text_at(lx, ly, lz).filter(|_| read);
                let light = self.light_at(at + Vec3::Y * 0.5);
                let key = key_of(&(b, m, text, kanban::view_key(at, b, m, eye), light));
                cached(&mut ent_cache, self.ent_frame, *p, key, &mut ents, |out| {
                    let sign = text.map(shared::kanban::Sign::decode);
                    kanban::push_sign(out, at, b, m, sign.as_ref(), eye, light);
                });
            }
        }
        // Ce que portent les tanas des alentours : chaque objet debout devant le dos, au milieu de sa place, tourne
        // vers la facade ; un bloc un peu plus petit et en avant, pour ne pas entrer dans le bois.
        for (key, list) in &self.tanas {
            let Some(c) = self.world.chunks.get(key) else { continue };
            for p in list {
                let corner = IVec3::from(*p).as_vec3();
                let loin = (corner + Vec3::splat(0.5)).distance_squared(eye);
                if loin > 128.0 * 128.0 || !(0..H as i32).contains(&p[1]) || !sight.sees(corner + Vec3::splat(0.5), 1.0) {
                    continue;
                }
                let (lx, ly, lz) = ((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                let i = idx(lx, ly, lz);
                let (b, m) = (c.b[i], c.m[i]);
                // Une piece de l'atelier : sa forme, sa chaleur, la rotation de son rotor depuis la derniere nouvelle.
                if b == shared::apport::PIECE || shared::ro::bati(b) {
                    let art = if b == shared::apport::PIECE { c.art_at(lx, ly, lz) } else { pieces::four(b, m).unwrap_or(0) };
                    // Contre une autre piece, sa peau se prolonge chez elle.
                    let suite = (0..6).filter(|f| { let n = mesh::FACES[*f].0; self.world.block(p[0] + n[0], p[1] + n[1], p[2] + n[2]).0 == shared::apport::PIECE }).fold(0, |a, f| a | 1 << f);
                    let Some(v) = pieces::vue_suivie(art, suite) else { continue };
                    let l = self.light_at(corner + Vec3::splat(0.5));
                    let etat = self.pieces.get(&self.abs_cell(*p));
                    let chaud = etat.map_or(&[][..], |e| &e.0.chaud);
                    let depuis = etat.map_or(0.0, |e| self.clock - e.1);
                    let (m, o) = pieces::place_de(corner, shared::science::tour_de(art), etat.map(|e| &e.0), depuis);
                    let glisses = pieces::glisses(etat.map(|e| &e.0), depuis);
                    // Ce que tiennent ses creux, de pres : du charbon, du minerai, du metal fondu.
                    let tas = etat.map(|e| &e.0).filter(|e| !e.tas.is_empty() && loin < 48.0 * 48.0);
                    let tour = shared::science::tour_de(art);
                    if etat.is_some_and(|e| e.0.rotor.is_some_and(|r| r.3 != 0.0) || e.0.glisses.iter().any(|g| g.3 != 0.0)) {
                        pieces::pousser(&mut ents, &v, m, o, (chaud, &glisses), l, false);
                        if let Some(e) = tas {
                            pieces::pousser_tas(&mut ents, &v, corner, tour, e, l);
                        }
                    } else {
                        // L'ecran et le clavier d'une piece, sur sa vitre.
                        let ici = self.abs_cell(*p);
                        let a_vitre = v.analyse().is_some_and(|a| a.puces.iter().any(|p| p.vitre.is_some()));
                        let touches = self.mains.as_ref().filter(|m| m.pos == ici).map_or(0, |m| m.bits);
                        let vitre = a_vitre.then(|| (self.ecrans.get(&ici).map_or(0, |e| e.version), touches, (loin.sqrt() / 2.0) as u8));
                        let places: Vec<u32> = glisses.iter().map(|g| g.1.element_sum().to_bits()).collect();
                        let amas: Vec<(u16, i32, i32, u16, u8, u8, bool)> = tas.map_or(Vec::new(), |e| e.tas.iter().map(|t| (t.case, (t.morceaux * 64.0) as i32, (t.bain * 64.0) as i32, t.t / 20, t.solide, t.fondu, t.feu)).collect());
                        cached(&mut ent_cache, self.ent_frame, *p, key_of(&((art, suite), chaud, places, amas, etat.and_then(|e| e.0.rotor).map(|r| r.2.to_bits()), l, vitre)), &mut ents, |out| {
                            pieces::pousser(out, &v, m, o, (chaud, &glisses), l, false);
                            if a_vitre {
                                ecrans::pousser(out, &v, m, o, self.ecrans.get_mut(&ici), touches, loin, l);
                            }
                            if let Some(e) = tas {
                                pieces::pousser_tas(out, &v, corner, tour, e, l);
                            }
                        });
                    }
                    // Ce qui cuit, pose sur la sole : de pres seulement.
                    if let Some((e, _)) = etat.filter(|e| !e.0.mets.is_empty() && loin < 32.0 * 32.0) {
                        if let Some((sole, large)) = pieces::sole(&v, tour, e) {
                            let n = e.mets.len() as f32;
                            for (k, (id, _)) in e.mets.iter().enumerate() {
                                let au = if n > 1.0 { large * 0.55 } else { 0.0 };
                                let tourne = k as f32 / n * std::f32::consts::TAU + 0.6;
                                let at = corner + sole + Vec3::new(tourne.cos() * au, 0.012 + 0.004 * k as f32, tourne.sin() * au);
                                // Couche sur le dos.
                                let q = Quat::from_rotation_y(tourne) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                                let basis = [q * Vec3::X, q * Vec3::Y, q * Vec3::Z];
                                let size = au_sol::echelle(shapes, *id, 0).unwrap_or(1.0).min(large * if n > 1.0 { 0.62 } else { 0.95 });
                                match items3d::forme(shapes, *id) {
                                    Some(_) => au_sol::montrer_a(&mut ents, shapes, (*id, 0), at, basis, size, l),
                                    None => push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::new(size * 0.5, size * 0.5, 0.01), [255; 4], Tex::Tile(items::icon(*id)), l),
                                }
                            }
                        }
                    }
                    if v.a_du_verre() {
                        pieces::pousser_verre(&mut overlay, &v, m, o, eye, (chaud, &glisses), l);
                    }
                    // L'eau de ses creux, de pres : au-dela, on n'en verrait rien.
                    if let Some((e, _)) = etat.filter(|e| !e.0.eaux.is_empty() && loin < 48.0 * 48.0) {
                        let hauteurs: Vec<(u16, u32)> = e.eaux.iter().map(|x| (x.0, x.1.to_bits())).collect();
                        let places: Vec<i32> = e.glisses.iter().map(|g| (g.2 * 16.0).round() as i32).collect();
                        cached(&mut eau_cache, self.ent_frame, *p, key_of(&(art, hauteurs, places, l)), &mut overlay, |out| pieces::pousser_eau(out, &v, corner, shared::science::tour_de(art), e, l));
                    }
                    continue;
                }
                if loin > 48.0 * 48.0 {
                    continue;
                }
                // La tokonoma : son objet a plat contre le fond, tourne de son huitieme ; celui de la
                // hotaru-tokonoma luit.
                // La cloche du bonsho, qui se balance quelques secondes apres le coup, autour du haut de la cloche.
                if shared::bonsho::est(b) {
                    let (t, n) = self.bells.get(p).map_or((f32::MAX, None), |x| ((self.clock - x.0) * 20.0, x.1));
                    let n = n.unwrap_or(shared::bonsho::face(m));
                    let g = shared::bonsho::swing(t);
                    let axis = Vec3::NEG_Y.cross(-Vec3::new(n[0] as f32, n[1] as f32, n[2] as f32));
                    let q = if g != 0.0 && axis.length_squared() > 0.0 { Quat::from_axis_angle(axis.normalize(), g) } else { Quat::IDENTITY };
                    let pivot = corner + Vec3::new(0.5, 0.75, 0.5);
                    let rect = |tile: shared::items::Id| {
                        let (u, v) = atlas::tile_uv(tile);
                        [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
                    };
                    let faces: [[f32; 4]; 6] = std::array::from_fn(|f| rect(blocks::tile(b, 0, f)));
                    let l = self.light_at(corner + Vec3::splat(0.5));
                    for bx in shared::bonsho::bell() {
                        let center = corner + Vec3::new((bx[0] + bx[3]) / 2.0, (bx[1] + bx[4]) / 2.0, (bx[2] + bx[5]) / 2.0);
                        let half = Vec3::new(bx[3] - bx[0], bx[4] - bx[1], bx[5] - bx[2]) / 2.0;
                        push_box(&mut ents, pivot + q * (center - pivot), [q * Vec3::X, q * Vec3::Y, q * Vec3::Z], Vec3::ZERO, half, [255; 4], Tex::Faces(&faces), l);
                    }
                    continue;
                }
                // Une jarre haniwa : le tesson de chaque flanc orne, a fleur de son corps.
                if b == shared::haniwa::HANIWA {
                    let rect = |tile: shared::items::Id| {
                        let (u, v) = atlas::tile_uv(tile);
                        [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
                    };
                    let l = self.light_at(corner + Vec3::splat(0.5));
                    for (s, k) in shared::haniwa::sides(c.art_at(lx, ly, lz)).into_iter().enumerate() {
                        let Some(k) = k else { continue };
                        let d = shared::haniwa::side_dir(m, s);
                        let fwd = Vec3::new(d[0] as f32, 0.0, d[2] as f32);
                        let right = Vec3::Y.cross(fwd);
                        let faces: [[f32; 4]; 6] = std::array::from_fn(|f| rect(if f == 4 { t::HANIWA_FACES + k as shared::items::Id } else { t::HANIWA }));
                        let at = corner + Vec3::new(0.5, 6.0 / 16.0, 0.5) + fwd * (7.0 / 16.0 + 0.002);
                        push_box(&mut ents, at, [right, Vec3::Y, fwd], Vec3::ZERO, Vec3::new(7.0 / 16.0, 6.0 / 16.0, 0.002), [255; 4], Tex::Faces(&faces), l);
                    }
                    continue;
                }
                if !shared::woods::is_shelf(b) {
                    continue;
                }
                let f = shared::tana::front(m);
                let (front, yaw) = (Vec3::new(f[0] as f32, 0.0, f[2] as f32), (f[0] as f32).atan2(f[2] as f32));
                let l = self.light_at(corner + Vec3::splat(0.5) + front * 0.5);
                let ids = shared::tana::ids(c.art_at(lx, ly, lz), c.text_at(lx, ly, lz));
                cached(&mut ent_cache, self.ent_frame, *p, key_of(&(b, m, ids, l)), &mut ents, |out| {
                    for (k, id) in ids.into_iter().enumerate() {
                        if id == 0 {
                            continue;
                        }
                        let at = corner + Vec3::from(shared::tana::slot_center(m, k).map(|v| v as f32));
                        // A sa taille, sur la planche du bas.
                        if au_sol::debout(out, shapes, (id, 0), Vec3::new(at.x, corner.y + shared::tana::PLANCHE, at.z), yaw, l) {
                            continue;
                        }
                        let solid = blocks::is_block_item(id) && matches!(blocks::shape(id), Shape::Cube | Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Gate | Shape::Shelf);
                        let (at, size) = if solid { (at + front * 0.04, 0.26) } else { (at, 0.38) };
                        match items3d::forme(shapes, id) {
                            Some(parts) => push_item(out, &parts, at, yaw_basis(yaw), size, l),
                            None => push_box(out, at, yaw_basis(yaw), Vec3::ZERO, Vec3::new(0.14, 0.14, 0.01), [255; 4], Tex::Tile(items::icon(id)), l),
                        }
                    }
                });
            }
        }
        // Ce qui n'a pas servi depuis deux secondes environ est oublie.
        if self.ent_frame % 120 == 0 {
            let now = self.ent_frame;
            ent_cache.retain(|_, e| now.wrapping_sub(e.1) < 240);
            eau_cache.retain(|_, e| now.wrapping_sub(e.1) < 240);
        }
        self.ent_cache = ent_cache;
        self.eau_cache = eau_cache;
        // En vue exterieure, on se voit soi-meme, avec les memes gestes que les autres voient de nous.
        if (self.cam != 0 || cam_ask.detached()) && !self.ext_cam_inside(&cam_ask) && !self.dead() && self.mode != shared::rules::SPECTATOR {
            let hit = if self.swing > 0.0 { ((1.0 - self.swing / SWING).sqrt() * std::f32::consts::PI).sin() } else { 0.0 };
            let gear = [0, 1, 2, 3].map(|i| self.armor.get(i).copied().flatten().map_or(0, |st| st.id));
            let hand = self.inv.get(self.sel).copied().flatten();
            // Les mains prises par des brancards ne tiennent rien d'autre.
            let held = hand.filter(|_| self.brancards.is_none()).map_or(0, |st| st.id);
            let who = Person {
                feet: match self.riding.and_then(|v| self.mobs.get(&v)).filter(|m| mk::is_boat(m.kind)).and_then(|m| Some((m, self.bercer(m.shown, m.yaw, coques::TAILLE, souffle.1)?))) {
                    Some((m, (haut, q))) => m.shown + q * (self.pos - m.shown) + Vec3::Y * haut,
                    None => self.pos,
                },
                yaw: self.yaw,
                body_yaw: self.sleep_at.and_then(|_| bed_yaw(&self.world, self.pos)).unwrap_or(self.body_yaw),
                pitch: self.pitch,
                walk: self.walk,
                speed: Vec3::new(self.vel.x, 0.0, self.vel.z).length(),
                air: if self.on_ground || self.fly { 0.0 } else { 1.0 },
                sneak: self.sneak_k,
                hit,
                guard: self.blocking,
                aim: self.draw_t > 0.0,
                charge: self.charging,
                lying: self.sleep_at.is_some(),
                sit: self.riding.is_some(),
                held,
                off: self.offhand.map_or(0, |st| st.id),
                art: [hand.map_or(0, |st| st.art), self.offhand.map_or(0, |st| st.art)],
                gear,
                trims: [0, 1, 2, 3].map(|i| shared::makie::code(self.armor.get(i).copied().flatten())),
                tints: [0, 1, 2, 3].map(|i| shared::somekawa::code(self.armor.get(i).copied().flatten())),
                hurt: self.hurt_t > 0.0,
                breath: self.clock,
                veiled: false,
                scale: self.scale_of(self.me),
                head_skin: self.head_slot(self.armor.first().copied().flatten().filter(|s| s.id == shared::dokuro::HITO as shared::items::Id).map_or(0, |s| s.art)),
                face: face_of(self.me, self.clock, self.hurt_t > 0.0, self.sleep_at.is_some(), hit > 0.05 || self.charging || self.draw_t > 0.0, self.eat_t > 0.0),
            };
            push_person(&mut ents, &self.skin_models[skin::OWN], au_sol::Fonds { shapes, corps: models, betes: &self.betes }, &who, self.light_at(self.pos + Vec3::Y));
        }
        // G42 : le couvercle des jūbako : il monte d'un demi-bloc en tournant de trois quarts de tour, tourne vers sa
        // face (ShulkerBoxRenderer).
        for (p, lid) in &self.lids {
            let (b, m) = self.world.block(p[0], p[1], p[2]);
            if !shared::jubako::is(b) {
                continue;
            }
            let o = IVec3::from(*p).as_vec3() + Vec3::splat(0.5);
            if o.distance_squared(eye) > 64.0 * 64.0 || !sight.sees(o, 1.0) {
                continue;
            }
            let d = IVec3::from(shared::signal::DIRS6[shared::jubako::face(m)]).as_vec3();
            let q = Quat::from_rotation_arc(Vec3::Y, d) * Quat::from_rotation_y((shared::jubako::LID_TURN * lid).to_radians());
            let basis = [q * Vec3::X, q * Vec3::Y, q * Vec3::Z];
            let l = self.light_at(o + d * 0.6);
            push_box(&mut ents, o, basis, Vec3::new(0.0, (2.0 + 8.0 * lid) / 16.0, 0.0), Vec3::new(0.5, 6.0 / 16.0, 0.5), [255; 4], Tex::Tile(blocks::tile(b, m, 2)), l);
        }
        // G43 : les cranes et tetes poses au sol regardent dans leurs seize directions (SkullBlockRenderer, 22,5 degres
        // par cran) : la boite du crane tourne vers +z, tournee de son cran.
        for p in self.heads.values().flatten() {
            let (b, m) = self.world.block(p[0], p[1], p[2]);
            if !shared::dokuro::is(b) {
                continue;
            }
            let o = Vec3::new(p[0] as f32 + 0.5, p[1] as f32, p[2] as f32 + 0.5);
            if o.distance_squared(eye) > 64.0 * 64.0 || !sight.sees(o, 1.0) {
                continue;
            }
            let wall = m & shared::dokuro::WALL != 0;
            let yaw = if wall {
                [std::f32::consts::FRAC_PI_2, -std::f32::consts::FRAC_PI_2, 0.0, std::f32::consts::PI][(m & 3) as usize]
            } else {
                (m & 15) as f32 * std::f32::consts::TAU / 16.0
            };
            let l = self.light_at(o + Vec3::Y * 0.25);
            // G49 : la tete de joueur a profil montre la peau de ce joueur (la notre, celle d'un present, sinon celle
            // par defaut), chapeau compris, par-dessus la tete du maillage.
            if b == shared::dokuro::HITO {
                let art = self.world.chunks.get(&(p[0] >> 4, p[2] >> 4)).map_or(0, |c| c.art_at((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize));
                if let Some(slot) = self.head_slot(art) {
                    let bx = shared::dokuro::boxes(m)[0];
                    let at = Vec3::new(p[0] as f32 + (bx[0] + bx[3]) / 2.0, p[1] as f32 + (bx[1] + bx[4]) / 2.0, p[2] as f32 + (bx[2] + bx[5]) / 2.0);
                    for (over, half) in [(false, 0.2525), (true, 0.27)] {
                        let rects = skin::head_rects(slot, over);
                        push_box(&mut ents, at, yaw_basis(yaw), Vec3::ZERO, Vec3::splat(half), [255; 4], Tex::Faces(&rects), l);
                    }
                    continue;
                }
            }
            if !wall {
                let tiles: [shared::items::Id; 6] = std::array::from_fn(|f| blocks::tile(b, 0, f));
                let rects = mesh::face_rects(tiles, [0.25, 0.0, 0.25], [0.75, 0.5, 0.75]);
                push_box(&mut ents, o, yaw_basis(yaw), Vec3::Y * 0.25, Vec3::splat(0.25), [255; 4], Tex::Faces(&rects), l);
            }
            // G44 : le museau et la machoire de la tete de Ryūjin, les oreilles de celle d'inoshishi-bito.
            if shared::dokuro::animated(b) {
                let bx = shared::dokuro::boxes(m)[0];
                let center = Vec3::new(p[0] as f32 + (bx[0] + bx[3]) / 2.0, p[1] as f32 + (bx[1] + bx[4]) / 2.0, p[2] as f32 + (bx[2] + bx[5]) / 2.0);
                let t = self.head_anim.get(p).copied().unwrap_or(0.0);
                push_head_parts(&mut ents, center, Quat::from_rotation_y(yaw), 1.0 / 16.0, b, t, blocks::tile(b, m, 2), l);
            }
        }
        let mut masques = Vec::new();
        self.dessiner_engins(&mut ents, &mut overlay, &mut masques, eye, |p, r| sight.sees(p, r));
        // Un bloc pousse glisse de sa case de depart a sa case d'arrivee.
        for (p, &(d, b, m, t0)) in &self.slides {
            let k = ((self.clock - t0) / 0.1).clamp(0.0, 1.0);
            let pos = Vec3::new(p[0] as f32 + 0.5, p[1] as f32, p[2] as f32 + 0.5) - d * (1.0 - k);
            let l = self.light_at(pos + Vec3::Y * 0.5);
            push_box(&mut ents, pos, yaw_basis(0.0), Vec3::Y * 0.5, Vec3::splat(0.5), [255; 4], Tex::Tile(blocks::tile(b, m, 2)), l);
        }
        for &(pos, _, b, m) in self.falling.values() {
            let mut l = self.light_at(pos + Vec3::Y * 0.5);
            // La charge amorcee clignote, blanche un quart de seconde sur deux (PrimedTnt).
            if b == blocks::EXPLOSIVE && m == 1 && (self.clock * 4.0) as i64 % 2 == 0 {
                l = [0, 0, 255, 0];
            }
            push_box(&mut ents, pos, yaw_basis(0.0), Vec3::Y * 0.5, Vec3::splat(0.5), [255; 4], Tex::Tile(blocks::tile(b, m, 2)), l);
        }
        // Orbes d'experience : des hitodama, flammes d'ame vertes qui palpitent, la queue en arriere.
        for o in self.orbs.values() {
            let p = o.prev.lerp(o.pos, (o.acc / 0.05).min(1.0) as f64).as_vec3() + Vec3::Y * 0.2;
            if p.distance_squared(eye) > 48.0 * 48.0 || !sight.sees(p, 0.5) {
                continue;
            }
            let size = 0.06 + shared::orb::icon(o.value) as f32 * 0.012;
            let pulse = ((o.age * 10.0).sin() + 1.0) * 0.5;
            let core = [(110.0 + 120.0 * pulse) as u8, 255, (90.0 + 60.0 * (1.0 - pulse)) as u8, 255];
            let glow = [0, 255, 0, 0];
            push_box(&mut ents, p, yaw_basis(o.age * 4.0), Vec3::ZERO, Vec3::splat(size), core, Tex::Flat, glow);
            // La queue : deux flammeches plus petites, a l'oppose de la course (vers le haut a l'arret).
            let v = o.vel.as_vec3();
            let back = if v.length_squared() > 0.5 { -v.normalize() } else { Vec3::Y };
            let sway = Vec3::new((o.age * 7.0).sin(), 0.0, (o.age * 6.0).cos()) * 0.03;
            for (k, f) in [(1.0, 0.65), (2.0, 0.4)] {
                let q = p + back * size * 1.6 * k + sway * k;
                push_box(&mut ents, q, yaw_basis(o.age * 5.0 + k), Vec3::ZERO, Vec3::splat(size * f), [core[0], core[1], core[2], 255], Tex::Flat, glow);
            }
        }
        let fonds = au_sol::Fonds { shapes, corps: models, betes: &self.betes };
        self.dessiner_les_tas(&mut ents, fonds, eye, |p, r| sight.sees(p, r));
        for (id, m) in self.mobs.iter().filter(|(_, m)| mk::a_bras(m.kind) && sight.sees(m.shown + Vec3::Y * 0.8, 1.2)) {
            self.dessiner_le_chargement(&mut ents, *id, m);
        }
        // Objets au sol : couches, immobiles, a leur vraie taille (`au_sol`).
        for (id, d) in &self.drops {
            let loin = d.pos.distance_squared(eye);
            if loin > 64.0 * 64.0 || !sight.sees(d.pos, 1.0) {
                continue;
            }
            let l = self.light_at(d.pos + Vec3::Y * 0.3);
            // (Un cheveu sous chacun : deux choses plates l'une sur l'autre ne se confondent pas.)
            let ou = d.pos + Vec3::Y * (0.002 + (id % 7) as f32 * 0.0015);
            let (tour, debut, creux) = (self.tour_au_sol(d, *id), ents.mark(), masques.mark());
            au_sol::dessiner(&mut ents, fonds, (d.item, d.art, d.n as usize), ou, tour, l, loin > 20.0 * 20.0);
            if let Some(k) = mk::vehicle_of_item(d.item).filter(|k| mk::is_boat(*k)) {
                coques::couvrir(&mut masques, k, items::fune_of(d.item).map_or(0, |x| x.0), ou, tour);
            }
            // Ce qui flotte suit la houle.
            if d.corps.rho < 1000.0 {
                let b = shared::taille::boite(&shared::items::Stack { art: d.art, ..shared::items::Stack::new(d.item, 1) }).map(|x| (x as f32 * 0.5).max(0.05));
                if let Some((haut, q)) = self.bercer(ou, tour + std::f32::consts::FRAC_PI_2, [b[0], b[1]], souffle.1) {
                    ents.affine_since(debut, ou, Mat3::from_quat(q), Vec3::Y * haut);
                    masques.affine_since(creux, ou, Mat3::from_quat(q), Vec3::Y * haut);
                }
            }
        }
        // G23 : les objets des dōjō maudits, qui tournent en l'air la ou ils tomberont, cernes d'une lueur ofuda.
        for (pos, item, left) in &self.omens {
            let l = [0, 255, 0, 0];
            let spin = yaw_basis(self.clock * 2.0 + left);
            match items3d::forme(shapes, *item) {
                Some(parts) => push_item(&mut ents, &parts, *pos, spin, 0.34, l),
                None => push_box(&mut ents, *pos, spin, Vec3::ZERO, Vec3::splat(0.14), [255; 4], Tex::Tile(items::icon(*item)), l),
            }
            for k in 0..4 {
                let a = self.clock * 1.7 + k as f32 * std::f32::consts::FRAC_PI_2;
                let at = *pos + Vec3::new(a.cos() * 0.4, ((self.clock * 3.0 + k as f32).sin()) * 0.15, a.sin() * 0.4);
                push_box(&mut ents, at, yaw_basis(a), Vec3::ZERO, Vec3::splat(0.03), [90, 190, 210, 255], Tex::Flat, l);
            }
        }
        // G17 : les kazari, un bloc, un objet ou un texte poses dans le monde.
        let mut kazari_back: Vec<Vtx> = Vec::new();
        for (id, m) in self.mobs.iter().filter(|(_, m)| shared::kazari::display(m.kind) || shared::kakeru::is(m.kind)) {
            let Some(d) = self.kazari.get(id) else { continue };
            if m.shown.distance_squared(eye) > 96.0 * 96.0 {
                continue;
            }
            // G105 : les entites accrochees : la peinture du kakejiku, case par case ; la tokonoma et son objet.
            if shared::kakeru::is(m.kind) {
                push_hanging(&mut ents, m.kind, d, &shapes, |p| self.light_at(p));
                continue;
            }
            // Translation x gauche x echelle x droite (Transformation), dans le repere de l'entite ou tourne vers soi.
            let turn = kazari_turn(d.billboard, m.yaw, look);
            let q = |r: [f32; 4]| Mat3::from_quat(Quat::from_xyzw(r[0], r[1], r[2], r[3]).normalize());
            let mat = Mat3::from_cols(turn[0], turn[1], turn[2]) * q(d.left_rotation) * Mat3::from_diagonal(Vec3::from(d.scale)) * q(d.right_rotation);
            let basis = [mat.x_axis, mat.y_axis, mat.z_axis];
            let origin = m.shown + Mat3::from_cols(turn[0], turn[1], turn[2]) * Vec3::from(d.translation);
            let l = self.light_at(origin + mat * Vec3::splat(0.5));
            if m.kind == mk::KAZARI_BAN && d.block != blocks::AIR {
                let faces: [[f32; 4]; 6] = std::array::from_fn(|f| {
                    let (u, v) = atlas::tile_uv(blocks::tile(d.block, d.meta, f));
                    [u + 0.02 / 32.0, v + 0.02 / 32.0, u + 0.98 / 32.0, v + 0.98 / 32.0]
                });
                // Le bloc va de l'entite (son coin) a un bloc plus loin, comme le dessine Minecraft.
                push_box(&mut ents, origin, basis, Vec3::splat(0.5), Vec3::splat(0.5), [255; 4], Tex::Faces(&faces), l);
            } else if m.kind == mk::KAZARI_MONO && d.item != 0 {
                // L'objet, centre sur l'entite, large d'un bloc a l'echelle 1.
                match items3d::forme(shapes, d.item) {
                    Some(parts) => push_item(&mut ents, &parts, origin, basis, 1.0, l),
                    None => push_box(&mut ents, origin, basis, Vec3::ZERO, Vec3::new(0.5, 0.5, 0.02), [255; 4], Tex::Tile(items::icon(d.item)), l),
                }
            } else if m.kind == mk::KAZARI_MOJI && !d.text.is_empty() {
                // G23 : le texte, dans le monde ; vu a travers les murs s'il le demande.
                // Le fond translucide passe avec les transparents ; vu a travers les murs, tout se dessine dans
                // l'ordre, le fond d'abord.
                let l = self.light_at(origin);
                let (mut glyphs, mut back) = (Vec::new(), Vec::new());
                push_kazari_text(&mut glyphs, &mut back, d, origin, basis, l);
                if d.see_through {
                    through.append(&mut back);
                    through.append(&mut glyphs);
                } else {
                    if d.background >> 24 == 0xFF { ents.append(&mut back) } else { kazari_back.append(&mut back) }
                    ents.append(&mut glyphs);
                }
            }
        }
        let inside = self.possess.and_then(|id| self.mobs.get(&id)).map(|m| m as *const MobView);
        // G19 : le kitsune-tsuki invisible montre quatre doubles autour de lui, qui changent de place toutes les
        // minutes (IllusionerRenderer) ; lui-meme ne se voit pas.
        let veiled = |m: &MobView| m.kind == mk::KITSUNE_TSUKI && m.state > 0.0 && (m.state as i16) & shared::kyojin::SHOWN_INVISIBLE != 0;
        let mut doubles: Vec<MobView> = Vec::new();
        // Les modeles des creatures de mods que l'on a autour de soi.
        let tenus = self.others.values().map(|r| r.held).chain(self.shown_held);
        let ranges = self.drops.values().map(|d| d.item).chain(self.tas.values().map(|t| t.0.id)).chain(tenus).filter_map(mk::vehicle_of_item);
        self.betes.charger(self.mobs.values().map(|m| if mk::d_amerique(m.kind) { m.kind } else { m.skin }).filter(|s| *s != 0).chain(ranges));
        if let Some(mods) = self.mods.as_mut() {
            mods.charger_modeles(self.mobs.values().map(|m| m.skin).filter(|s| *s != 0));
        }
        for (id, m) in self.mobs.iter().filter(|(_, m)| veiled(m)) {
            for o in shared::kyojin::illusions(*id as u64 ^ ((self.clock as f64 / 60.0) as u64) << 32) {
                doubles.push(MobView { shown: m.shown + Vec3::from(o), ..m.clone() });
            }
        }
        // G20 : la taille des creatures dont l'attribut s'ecarte.
        let scales: HashMap<*const MobView, f32> = self.mobs.iter().filter_map(|(id, m)| self.attrs.get(&(true, *id)).map(|_| (m as *const MobView, self.attr(true, *id, shared::zokusei::SCALE, 1.0) as f32))).collect();
        // G21 : les ombres a poser sous les entites (centre, rayon, opacite).
        let mut shadows: Vec<(Vec3, f32, f32)> = Vec::new();
        // G23 : les usagi nommes « Toast ».
        let toasts: std::collections::HashSet<*const MobView> = self.mobs.iter().filter(|(id, m)| m.kind == mk::USAGI && self.mob_names.get(*id).is_some_and(|n| n == mk::USAGI_TOAST)).map(|(_, m)| m as *const MobView).collect();
        prof::mark("creatures");
        // C17 : les creatures qu'une extension cache chez soi (un cristal deja frappe, le temps que le serveur reponde).
        let gone: std::collections::HashSet<*const MobView> = {
            let ids = self.ext_hidden();
            self.mobs.iter().filter(|(id, _)| ids.contains(id)).map(|(_, m)| m as *const MobView).collect()
        };
        for m in self.mobs.values().filter(|m| !veiled(m) && !gone.contains(&(*m as *const MobView))).chain(doubles.iter()) {
            // G21 : la distance des entites (Entity.shouldRenderAtSqrDistance) : 64 blocs fois la taille moyenne de
            // sa boite, fois le reglage (50 a 500 %).
            let (sw, sh) = mk::size(m.espece());
            let reach = ((2.0 * sw + sh) / 3.0) as f32 * if m.baby { mk::baby_k(m.kind) } else { 1.0 } * 64.0 * st.entity_distance;
            if m.shown.distance_squared(eye) > reach * reach {
                continue;
            }
            // Le rayon : la plus grande des demi-tailles de sa boite, et de quoi deborder (ailes, queue, cou).
            let span = (sw.max(sh * 0.5) as f32) * if m.baby { mk::baby_k(m.kind) } else { 1.0 } * 1.5 + 1.0;
            if !sight.sees(m.shown + Vec3::Y * (sh as f32 * 0.5), span) {
                continue;
            }
            // n° 57 : dans une tranche que la recherche des grottes n'a pas vue (une caverne derriere la roche), elle
            // n'est pas construite ; celle qui luit (vue a travers les murs) l'est toujours.
            let reach = Vec3::new(span, 0.0, span);
            if m.glow <= 0.0 && !gfx.may_see(m.shown - reach - Vec3::Y, m.shown + reach + Vec3::Y * (sh as f32 * 1.5 + 1.0)) {
                continue;
            }
            if st.entity_shadows && !shared::kazari::is(m.kind) {
                let r = (sw as f32 * 0.75).clamp(0.25, 3.0) * if m.baby { 0.5 } else { 1.0 };
                shadows.push((m.shown, r, 1.0));
            }
            // G17 : les entites techniques n'ont pas de modele (les kazari sont dessines plus haut), le wara-ningyo
            // est dessine en joueur (plus haut aussi).
            if shared::kazari::is(m.kind) || m.kind == mk::WARA_NINGYO {
                continue;
            }
            // En feu : les flammes animees l'entourent, en couches tournees vers la camera (comme dans les jeux de blocs).
            if m.fire && inside != Some(m as *const MobView) {
                let k = scales.get(&(m as *const MobView)).copied().unwrap_or(1.0) * if m.baby { mk::baby_k(m.kind) } else { 1.0 };
                push_flames(&mut ents, m.shown, sw as f32 * k, sh as f32 * k, eye);
            }
            // Le spectateur ne voit pas la creature dans laquelle il est (G11).
            if inside == Some(m as *const MobView) {
                continue;
            }
            // Le gyoshonin qui a bu son remede d'invisibilite ne se voit pas (son etat).
            if m.kind == mk::GYOSHONIN && m.state > 0.0 && (m.state as i16) & 1 != 0 {
                continue;
            }
            // G9 : l'araignee nee invisible non plus (son etat).
            if mk::spider_kind(m.kind) && m.state > 0.0 && (m.state as i16) & 1 != 0 {
                continue;
            }
            let first = ents.mark();
            // Le Braisier brille de lui-meme.
            let mut l = if m.kind == mk::BRAISIER { [0, 255, 0, 0] } else { self.light_at(m.shown + Vec3::Y * 0.5) };
            // La lanterne hantee luit dans le noir.
            if m.kind == mk::BOMBYX {
                l[1] = l[1].max(180);
            }
            // La hotaru-ika luit, sauf frappee depuis peu (son etat, `mer::DARK`).
            if m.kind == mk::HOTARU_IKA && m.state <= 0.0 {
                l[1] = 255;
            }
            let mut k = if m.baby { mk::baby_k(m.kind) } else { 1.0 };
            // La taille du sake, le gonflement du fugu.
            if mk::is_fish(m.kind) {
                k *= mk::fish_scale(m.kind, m.state.max(0.0) as i16) as f32;
            }
            // La taille du nuppeppo et du yogan-nuppeppo (son etat).
            if mk::nuppe_kind(m.kind) {
                k *= mk::nuppe::size(m.state.max(0.0) as i16) as f32;
            }
            // G19 : le daidarabotchi, l'oni six fois plus grand (GiantMobRenderer).
            if m.kind == mk::DAIDARABOTCHI {
                k *= 6.0;
            }
            // G20 : l'attribut de taille.
            k *= scales.get(&(m as *const MobView)).copied().unwrap_or(1.0);
            // Une creature de mod : la silhouette de sa creature de base, a sa taille et a sa teinte.
            let look = shared::mods::with_mob(m.skin, |d| (d.scale, d.color));
            if let Some((scale, _)) = look {
                k *= scale;
            }
            for (i, tr) in m.trail.iter().enumerate().skip(1) {
                let half = 1.05 - i as f32 * 0.06;
                // Corps du dragon : anneaux de jade, un sur trois dore.
                let col = match i % 3 {
                    0 => [244, 204, 92, 255],
                    1 => [64, 176, 126, 255],
                    _ => [40, 128, 96, 255],
                };
                push_box(&mut ents, *tr, yaw_basis(m.yaw), Vec3::Y, Vec3::splat(half), col, Tex::Flat, l);
            }
            // Flash rouge quand la creature vient d'etre touchee (pas le yoroi-kake, de bois, qui tressaille).
            let mut col = if m.hurt > 0.0 && m.kind != mk::YOROI_KAKE && m.kind != mk::ZABUTON { [255, 110, 110, 255] } else { [255; 4] };
            // G19 : le kitsune-tsuki, l'onmyoji aux robes indigo, luit quand il jette un sort.
            if m.kind == mk::KITSUNE_TSUKI {
                for (c, t) in col.iter_mut().zip([150u16, 170, 255]) {
                    *c = (*c as u16 * t / 255) as u8;
                }
                if m.state > 0.0 && (m.state as i16) & shared::kyojin::SHOWN_CASTING != 0 {
                    l[1] = l[1].max(200);
                }
            }
            if let Some((_, tint)) = look {
                for i in 0..3 {
                    col[i] = (col[i] as u16 * tint[i] as u16 / 255) as u8;
                }
            }
            // Orochi qui s'eveille grandit et luit de bleu ; sous son armure, il prend un eclat d'acier bleute.
            if m.kind == mk::OROCHI && m.state > 0.0 {
                let s = m.state as i16;
                let tint: [u16; 3] = if s >= mk::OROCHI_ARMORED { [180, 205, 255] } else { [130, 170, 255] };
                if s < mk::OROCHI_ARMORED {
                    k *= 1.0 - s as f32 / 220.0 * 0.25;
                }
                l[1] = l[1].max(150);
                for i in 0..3 {
                    col[i] = (col[i] as u16 * tint[i] / 255) as u8;
                }
            }
            // La lanterne hantee enfle a mesure que sa meche brule, et clignote de blanc ; chargee par la foudre, elle
            // luit de bleu (son etat : la meche, plus 64 si elle est chargee).
            if m.kind == mk::BOMBYX && m.state > 0.0 {
                let s = m.state as i16;
                let f = ((s & 63) as f32 / 28.0).clamp(0.0, 1.0);
                k *= (1.0 + f.powi(3) * 0.3) * (1.0 + (f * 100.0).sin() * f * 0.01);
                if (f * 10.0) as i32 % 2 == 1 {
                    l[1] = 255;
                }
                if s & 64 != 0 {
                    l[1] = 255;
                    for (c, t) in col.iter_mut().zip([150u16, 200, 255]) {
                        *c = (*c as u16 * t / 255) as u8;
                    }
                }
            }
            // Le train de la pleine lune est pale et luit.
            if matches!(m.kind, mk::LOCOMOTIVE | mk::VOITURE) && mk::convoi_fantome(m.state as i16) {
                l[1] = l[1].max(150);
                col = [150, 190, 236, 255];
            }
            // Une creature de mod peut avoir son propre modele ; sinon, celui de sa creature de base (les
            // chariots et les barques derives prennent celui du chariot ou de la barque).
            if betes_pays::fantome(m.skin) {
                // Les fantomes luisent dans le noir, d'une paleur bleue ; le feu des marais, tout a fait.
                l[1] = l[1].max(if betes_pays::luit(m.skin) { 255 } else { 120 });
            }
            if betes_terre::luit(m.skin) {
                // La luciole s'allume et s'eteint.
                let t = self.clock as f32 * 1.3 + m.phase;
                l[1] = l[1].max((t.sin().max(0.0).powf(0.6) * 255.0) as u8);
            }
            let own = self.betes.modele(if mk::d_amerique(m.kind) { m.kind } else { m.skin }).or_else(|| self.mods.as_ref().and_then(|mods| mods.modele(m.skin)));
            // Un compagnon : sa robe teinte son pelage ; assis ou couche, il se tasse et ne marche plus ; l'okami en
            // colere s'assombrit.
            let pet = (mk::tamable(m.kind) && m.kind != mk::MEJIRO).then(|| m.state.max(0.0) as i16);
            let (mut origin, mut walk) = (m.shown, m.walk);
            if let Some(s) = pet {
                let tint = models::pet_tint(m.kind, mk::pet::variant(s));
                let dim = if s & mk::pet::ANGRY != 0 { 205 } else { 255 };
                for i in 0..3 {
                    col[i] = (col[i] as u32 * tint[i] as u32 * dim / (255 * 255)) as u8;
                }
                if s & (mk::pet::SITTING | mk::pet::LYING) != 0 {
                    walk = 0.0;
                    origin -= Vec3::Y * k * if s & mk::pet::LYING != 0 { 0.24 } else { 0.12 };
                }
            }
            // G9 : le cerf, le sanglier et la grue prennent la teinte de leur climat (tempere, chaud, froid).
            let climate = match m.kind {
                mk::COW | mk::CHICKEN => Some((m.state.max(0.0) as i16 & 3) as u8),
                mk::PIG => Some(mk::steed::robe(m.state.max(0.0) as i16)),
                _ => None,
            };
            if let Some(c) = climate.filter(|c| *c > 0 && own.is_none()) {
                let tint = models::climate_tint(m.kind, c);
                for i in 0..3 {
                    col[i] = (col[i] as u32 * tint[i] as u32 / 255) as u8;
                }
            }
            // Le tsukimono qu'on exorcise tremble (son etat).
            if m.kind == mk::TSUKIMONO && m.state > 0.0 {
                let t = self.clock as f32 * 47.0 + m.yaw * 13.0;
                origin += Vec3::new(t.sin() * 0.035, 0.0, (t * 1.3).cos() * 0.035);
            }
            // Kuraoni sort de terre ou y rentre (son etat : la posture et les ticks ecoules) ; il tremble en rugissant ou
            // en criant, et sa poitrine flambe quand son cri part.
            if m.kind == mk::KURAONI && m.state > 0.0 {
                let s = m.state as i16;
                let (pose, t) = (s / 1000 * 1000, (s % 1000) as f32);
                walk = 0.0;
                match pose {
                    mk::KURAONI_EMERGE => origin -= Vec3::Y * 2.9 * (1.0 - t / 134.0).clamp(0.0, 1.0),
                    mk::KURAONI_DIG => origin -= Vec3::Y * 2.9 * (t / 100.0).clamp(0.0, 1.0),
                    mk::KURAONI_ROAR | mk::KURAONI_SONIC => {
                        let w = self.clock as f32 * 53.0;
                        origin += Vec3::new(w.sin() * 0.03, 0.0, (w * 1.2).cos() * 0.03);
                        if pose == mk::KURAONI_SONIC {
                            l[1] = l[1].max((t / 34.0 * 255.0).min(255.0) as u8);
                        }
                    }
                    _ => {}
                }
            }
            // Pres d'un chikuonki qui joue, le mejiro danse (a 3,46 blocs, Parrot.partyParrot), le kesaran aussi (a
            // 10 blocs, Allay.isDancing) : ils sautillent et se dandinent.
            let reach = match m.kind {
                mk::MEJIRO => 3.46,
                mk::KESARAN => 10.0,
                _ => 0.0,
            };
            if reach > 0.0 && self.songs.keys().any(|c| (IVec3::from(self.loc_cell(*c)).as_vec3() + Vec3::splat(0.5)).distance(m.shown) <= reach) {
                let t = self.clock * if m.kind == mk::MEJIRO { 9.0 } else { 6.0 } + m.yaw;
                origin += Vec3::new((t * 0.5).sin() * 0.07, t.sin().abs() * 0.12, (t * 0.5).cos() * 0.03);
            }
            // G23 : l'inoshishi-bito qui fete la chute d'un yama-inoshishi danse : il sautille et se dandine (son etat).
            if mk::piglin_kind(m.kind) && m.state >= 1.0 {
                let t = self.clock * 7.0 + m.yaw;
                origin += Vec3::new((t * 0.5).sin() * 0.1, t.sin().abs() * 0.15, (t * 0.5).cos() * 0.05);
            }
            // Le kamaitachi flotte sur son tourbillon ; il se gonfle quand il inspire.
            if m.kind == mk::KAMAITACHI {
                origin += Vec3::Y * ((self.clock as f32 * 3.0 + m.yaw).sin() * 0.04 + 0.04);
                if m.state > 0.0 && (m.state as i16) & 3 != 0 {
                    let t = self.clock as f32 * 40.0;
                    origin += Vec3::new(t.sin() * 0.02, 0.0, t.cos() * 0.02);
                }
            }
            // Le shachihoko immobile herisse ses epines (son etat).
            if mk::shachi_kind(m.kind) && m.state > 0.0 && (m.state as i16) & 1 != 0 {
                for (c, h, col) in models::spike_boxes(m.kind) {
                    push_box(&mut ents, m.shown, yaw_basis(m.yaw), Vec3::from(c), Vec3::from(h), [col[0], col[1], col[2], 255], Tex::Flat, l);
                }
            }
            // Le villageois porte son metier : tablier, ruban, accessoire, insigne de son niveau (son etat).
            if m.kind == mk::VILLAGER && m.state > 0.0 && !m.baby {
                let habitant = shared::betes::habitant(m.skin);
                // Assis sous son porche (son etat) : le buste descend a la hauteur du siege, les jambes devant.
                if (m.state as i16) & ASSIS != 0 {
                    origin -= Vec3::Y * 0.66;
                    walk = 0.0;
                }
                let mut atours = betes_pays::atours(m.metier, ((m.state as i16) >> 4 & 7) as u8, !habitant);
                if !habitant {
                    atours.extend(models::folk_boxes(m.state as i16));
                }
                for (c, h, col) in atours {
                    push_box(&mut ents, origin, yaw_basis(m.yaw), Vec3::from(c), Vec3::from(h), [col[0], col[1], col[2], 255], Tex::Flat, l);
                }
            }
            // Le Nio : ses fissures, le lycoris qu'il tend (son etat).
            if m.kind == mk::NIO && m.state > 0.0 {
                for (c, h, col) in models::nio_boxes(m.state as i16) {
                    push_box(&mut ents, m.shown, yaw_basis(m.yaw), Vec3::from(c), Vec3::from(h), [col[0], col[1], col[2], 255], Tex::Flat, l);
                }
            }
            // L'io-mochi plein : le bloc avale, dans sa peau ; sa meche allumee le fait clignoter (son etat).
            if m.kind == mk::IO_MOCHI && m.state > 0.0 {
                let s = m.state as i16;
                if let Some(b) = shared::iomochi::shown_block(s) {
                    let k = if m.baby { 0.5 } else { 1.0 };
                    let lit = s & shared::iomochi::LIT != 0 && (self.clock * 8.0) as i64 % 2 == 0;
                    let tint = if lit { [255, 255, 255, 255] } else { [235, 235, 220, 255] };
                    push_box(&mut ents, m.shown, yaw_basis(m.yaw), Vec3::Y * 0.49 * k, Vec3::splat(0.4 * k), tint, Tex::Tile(blocks::tile(b, 0, 2)), if lit { [255; 4] } else { l });
                }
            }
            // Le kodama frappe en vain tressaille (son etat, bit 2) ; fige sous un regard, il garde sa pose.
            if m.kind == mk::KODAMA_MOB && m.state > 0.0 && (m.state as i16) & 2 != 0 {
                let t = self.clock as f32 * 61.0 + m.yaw * 7.0;
                origin += Vec3::new(t.sin() * 0.05, 0.0, (t * 1.7).cos() * 0.05);
            }
            // Une monture : la robe de l'uma, la toison de la kamoshika teignent leur pelage ; cabree, elle se dresse ;
            // elle ne marche pas en broutant ; le rakuda assis pose son ventre au sol (ses pattes repliees dessous).
            let steed = (mk::equine(m.kind) || mk::stick_steed(m.kind) || mk::omugai_kind(m.kind)).then(|| m.state.max(0.0) as i16);
            if let Some(s) = steed {
                let tint = match m.kind {
                    mk::UMA => Some(models::ROBES[mk::steed::robe(s) as usize % models::ROBES.len()]),
                    mk::KAMOSHIKA => Some(models::FLEECES[mk::steed::robe(s) as usize % models::FLEECES.len()]),
                    _ => None,
                };
                if let Some(tint) = tint {
                    for i in 0..3 {
                        col[i] = (col[i] as u32 * tint[i] as u32 / 255) as u8;
                    }
                }
                if s & (mk::steed::REAR | mk::steed::EAT) != 0 {
                    walk = 0.0;
                }
                if mk::camel_kind(m.kind) {
                    origin -= Vec3::Y * mk::seat_drop(m.kind, s) as f32 * k;
                } else if s & mk::steed::REAR != 0 {
                    origin += Vec3::Y * 0.12 * k;
                }
            }
            // Une barque : le bois de son essence (son etat) teinte sa coque, pas ce qu'elle porte.
            let plain = col;
            if mk::is_boat(m.kind) && own.is_none() {
                let tint = models::boat_tint(m.state.max(0.0) as shared::woods::Essence);
                for i in 0..3 {
                    col[i] = (col[i] as u32 * tint[i] as u32 / 255) as u8;
                }
            }
            // Le zabuton : l'etoffe a sa couleur (son etat).
            // L'assise d'un fauteuil ne se voit pas : le fauteuil suffit.
            if m.kind == mk::ZABUTON && m.state > 100.0 {
                continue;
            }
            if m.kind == mk::ZABUTON && own.is_none() {
                let rgb = shared::dyes::RGB[(m.state.max(0.0) as usize).min(15)];
                for (i, s) in [16, 8, 0].into_iter().enumerate() {
                    col[i] = (col[i] as u32 * ((rgb >> s) & 255) / 255) as u8;
                }
            }
            // Le nettaigyo : son corps a sa couleur de fond, ses yeux tels quels, son seul motif a sa couleur.
            let robe = (m.kind == mk::NETTAIGYO && own.is_none()).then(|| m.state.max(0.0) as u16);
            if let Some(model) = robe.and_then(|r| models.get(models::model_index(m.kind, r as i16))) {
                let r = robe.unwrap_or(0);
                let parts = models::tropical_parts(shared::nettaigyo::shape(r));
                let tint = |c: u8| {
                    let rgb = shared::dyes::RGB[c as usize];
                    let mut out = col;
                    for (i, s) in [16, 8, 0].into_iter().enumerate() {
                        out[i] = (col[i] as u32 * ((rgb >> s) & 255) / 255) as u8;
                    }
                    out
                };
                let pattern = parts.patterns[shared::nettaigyo::pattern(r) as usize].clone();
                push_parts(&mut ents, &model.parts[parts.body], origin, m.yaw, k, walk, tint(shared::nettaigyo::base(r)), l);
                push_parts(&mut ents, &model.parts[parts.eyes], origin, m.yaw, k, walk, col, l);
                push_parts(&mut ents, &model.parts[pattern], origin, m.yaw, k, walk, tint(shared::nettaigyo::color(r)), l);
            } else if let Some(model) = models.get(mk::USAGI as usize).filter(|_| m.kind == mk::USAGI && own.is_none()) {
                // L'usagi : son pelage a la teinte de sa robe, les taches de la robe buchi, son visage tel quel.
                // G23 : le kubikiri-usagi est blanc aux yeux rouges ; « Toast » est sombre, marque de blanc.
                let killer = m.state.round() as i32 == mk::USAGI_KILLER as i32;
                let toast = toasts.contains(&(m as *const MobView));
                let robe = if killer { 1 } else if toast { 2 } else { (m.state.max(0.0) as usize).min(models::USAGI_TINTS.len() - 1) };
                let t = models::USAGI_TINTS[robe];
                let mut fur = col;
                for i in 0..3 {
                    fur[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [coat, spots, face, oni, marks] = models::usagi_parts();
                push_parts(&mut ents, &model.parts[coat], origin, m.yaw, k, walk, fur, l);
                if robe == 3 && !toast {
                    push_parts(&mut ents, &model.parts[spots], origin, m.yaw, k, walk, col, l);
                }
                if toast {
                    push_parts(&mut ents, &model.parts[marks], origin, m.yaw, k, walk, col, l);
                }
                push_parts(&mut ents, &model.parts[face], origin, m.yaw, k, walk, col, l);
                if killer {
                    push_parts(&mut ents, &model.parts[oni], origin, m.yaw, k, walk, col, l);
                }
            } else if let Some(model) = models.get(mk::YAGI as usize).filter(|_| m.kind == mk::YAGI && own.is_none()) {
                // Le yagi : ses cornes, s'il les a encore (un petit n'en a pas).
                let s = m.state.max(0.0) as i16;
                let [body, left, right] = models::yagi_parts();
                push_parts(&mut ents, &model.parts[body], origin, m.yaw, k, walk, col, l);
                for (horn, bit) in [(left, mk::yagi::LEFT_HORN), (right, mk::yagi::RIGHT_HORN)] {
                    if s & bit != 0 && !m.baby {
                        push_parts(&mut ents, &model.parts[horn], origin, m.yaw, k, walk, col, l);
                    }
                }
            } else if let Some(model) = models.get(mk::UMIGAME as usize).filter(|_| m.kind == mk::UMIGAME && own.is_none()) {
                // L'umigame : son ventre rond quand elle porte ses oeufs.
                let [body, egg] = models::umigame_parts();
                push_parts(&mut ents, &model.parts[body], origin, m.yaw, k, walk, col, l);
                if m.state.max(0.0) as i16 & mk::umigame::EGG != 0 {
                    push_parts(&mut ents, &model.parts[egg], origin, m.yaw, k, walk, col, l);
                }
            } else if let Some(model) = models.get(mk::KOKE_SHIKA as usize).filter(|_| m.kind == mk::KOKE_SHIKA && own.is_none()) {
                // Le koke-shika : ses chapeaux a la teinte de ses champignons.
                let t = models::KOKE_TINTS[(m.state.max(0.0) as usize).min(1)];
                let mut cap = col;
                for i in 0..3 {
                    cap[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [body, caps, stems] = models::koke_parts();
                push_parts(&mut ents, &model.parts[body], origin, m.yaw, k, walk, col, l);
                push_parts(&mut ents, &model.parts[caps], origin, m.yaw, k, walk, cap, l);
                push_parts(&mut ents, &model.parts[stems], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(mk::GAMA as usize).filter(|_| m.kind == mk::GAMA && own.is_none()) {
                // Le gama : sa peau a la teinte de sa robe.
                let t = models::GAMA_TINTS[(m.state.max(0.0) as usize).min(2)];
                let mut skin = col;
                for i in 0..3 {
                    skin[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [body, face] = models::gama_parts();
                push_parts(&mut ents, &model.parts[body], origin, m.yaw, k, walk, skin, l);
                push_parts(&mut ents, &model.parts[face], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(models::model_index(m.kind, m.state.max(0.0) as i16)).filter(|_| m.kind == mk::MEJIRO && own.is_none()) {
                // Le mejiro : son plumage a la teinte de sa robe, le cercle de l'oeil et le bec tels quels.
                let s = m.state.max(0.0) as i16;
                let t = models::MEJIRO_TINTS[((s & mk::mejiro::ROBE) as usize).min(4)];
                let mut f = col;
                for i in 0..3 {
                    f[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [feathers, marks] = models::mejiro_parts(s & mk::mejiro::FLYING != 0);
                push_parts(&mut ents, &model.parts[feathers], origin, m.yaw, k, walk, f, l);
                push_parts(&mut ents, &model.parts[marks], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(models::model_index(m.kind, m.state.max(0.0) as i16)).filter(|_| m.kind == mk::OSANSHOUO && own.is_none()) {
                // L'osanshouo : sa peau a la teinte de sa robe, les yeux et la bouche tels quels.
                let s = m.state.max(0.0) as i16;
                let t = models::OSANSHOUO_TINTS[((s & mk::osanshouo::ROBE) as usize).min(4)];
                let mut f = col;
                for i in 0..3 {
                    f[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [skin, marks] = models::osanshouo_parts(s & mk::osanshouo::DEAD != 0);
                push_parts(&mut ents, &model.parts[skin], origin, m.yaw, k, walk, f, l);
                push_parts(&mut ents, &model.parts[marks], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(models::model_index(m.kind, m.state.max(0.0) as i16)).filter(|_| m.kind == mk::KITSUNE && own.is_none()) {
                // Le kitsune : son pelage a la teinte de sa robe (roux, blanc des neiges), ses marques telles quelles.
                let s = m.state.max(0.0) as i16;
                let pose = (models::model_index(m.kind, s) - mk::KITSUNE as usize) as u8;
                let t = models::KITSUNE_TINTS[(s & mk::kitsune::WHITE != 0) as usize];
                let mut fur = col;
                for i in 0..3 {
                    fur[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                }
                let [coat, marks] = models::kitsune_parts(pose);
                push_parts(&mut ents, &model.parts[coat], origin, m.yaw, k, walk, fur, l);
                push_parts(&mut ents, &model.parts[marks], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(models::model_index(m.kind, m.state.max(0.0) as i16)).filter(|_| m.kind == mk::PANDA && own.is_none()) {
                // Le panda : ses parties sombres et son blanc a la teinte de son caractere (brun pour le chairo).
                let s = m.state.max(0.0) as i16;
                let pose = (models::model_index(m.kind, s) - mk::PANDA as usize) as u8;
                let (dark, pale) = models::panda_tints((s & 7) as u8);
                let tint = |t: [u8; 3]| {
                    let mut c = col;
                    for i in 0..3 {
                        c[i] = (col[i] as u32 * t[i] as u32 / 255) as u8;
                    }
                    c
                };
                let [white, black, face] = models::panda_parts(pose);
                push_parts(&mut ents, &model.parts[white], origin, m.yaw, k, walk, tint(pale), l);
                push_parts(&mut ents, &model.parts[black], origin, m.yaw, k, walk, tint(dark), l);
                push_parts(&mut ents, &model.parts[face], origin, m.yaw, k, walk, col, l);
            } else if let Some(model) = models.get(mk::YOROI_KAKE as usize).filter(|_| m.kind == mk::YOROI_KAKE && own.is_none()) {
                push_yoroi(&mut ents, model, shapes, m, origin, k, col, l);
            } else if let Some(model) = own.filter(|_| mk::d_amerique(m.kind)) {
                let pente = mk::pente_du_convoi(m.kind, m.state as i16) as f32;
                let essieu = if mk::a_bras(m.kind) { let e = vehicules_bras::essieu(m.kind); Vec3::new(0.0, e[0], e[1]) } else { Vec3::ZERO };
                push_vehicule(&mut ents, &model.parts, origin, m.yaw, (pente, essieu), walk, col, l);

            } else if let Some(model) = own.filter(|_| shared::betes::habitant(m.skin) && m.state > 0.0 && (m.state as i16) & (ASSIS | SALUE) != 0) {
                push_gens(&mut ents, &model.parts, origin, m.yaw, k, m.state as i16, walk, self.clock as f32, col, l);
            } else if let Some(model) = own.filter(|_| shared::usa::faune::propre(m.skin)) {
                // Les betes sauvages d'Amerique : leurs ailes, leur queue, leurs postures.
                let pose = betes_terre::Pose::de(m.skin, m.state.max(0.0) as i16, walk, self.clock as f32, m.phase);
                push_bete(&mut ents, &model.parts, origin, m.yaw, k, &pose, col, l);
            } else if let Some(model) = own.or_else(|| models.get(models::model_index(m.kind, m.state.max(0.0) as i16))) {
                // L'oni qui tient un objet a pose sa massue (les dernieres pieces de son modele).
                let bare = mk::oni_kind(m.kind) && m.gear.0 != 0 && own.is_none();
                // Le doro-bushi tondu a perdu ses champignons (bit 4 de son etat).
                let shorn = m.kind == mk::DORO_BUSHI && (m.state.max(0.0) as i16) & 16 != 0;
                let n = if bare {
                    model.parts.len().saturating_sub(models::ONI_CLUB_PARTS)
                } else if shorn {
                    model.parts.len().saturating_sub(models::DORO_MUSHROOM_PARTS)
                } else if m.kind == mk::SAZAE_ONI && own.is_none() {
                    // La sazae-oni : sa tete seule ; sa coquille suit, a sa teinte et a son ouverture. Accrochee a un
                    // mur ou au plafond, sa tete reste dans la coquille.
                    if sazae_face(m.state) == 0 { models::sazae_head_parts().min(model.parts.len()) } else { 0 }
                } else {
                    model.parts.len()
                };
                // G23 : le samourai squelette qui tient une autre arme que son arc n'a plus d'arc.
                let armed = mk::bone_kind(m.kind) && m.gear.0 != 0 && m.gear.0 != items::YUMI && own.is_none();
                if armed {
                    let tail = if m.kind == mk::DORO_BUSHI { models::DORO_MUSHROOM_PARTS } else { 0 };
                    let bow_end = model.parts.len().saturating_sub(tail);
                    let bow_start = bow_end.saturating_sub(models::SAMURAI_BOW_PARTS);
                    push_parts(&mut ents, &model.parts[..bow_start.min(n)], origin, m.yaw, k, walk, col, l);
                    if n > bow_end {
                        push_parts(&mut ents, &model.parts[bow_end..n], origin, m.yaw, k, walk, col, l);
                    }
                } else {
                    push_parts(&mut ents, &model.parts[..n], origin, m.yaw, k, walk, col, l);
                }
            }
            // La coquille de la sazae-oni : le socle, et le couvercle qui monte en tournant (ShulkerModel.setupAnim).
            if m.kind == mk::SAZAE_ONI && own.is_none() {
                let s = m.state.max(0.0) as i16;
                let dye = ((s >> 8) & 31) as usize;
                let tint = if dye == 0 { models::SAZAE_NATURAL } else { models::DYES[(dye - 1) & 15] };
                let pi = std::f32::consts::PI;
                let p = m.peek;
                let lift = 0.5 - 0.5 * (p * pi).cos() + if p > 0.5 { (self.clock * 2.0).sin() * 0.7 / 16.0 } else { 0.0 };
                let twist = if p > 0.3 { (-1.0 + (p * pi).cos()).powi(4) * pi * 0.125 } else { 0.0 };
                // Accrochee a un mur ou au plafond, toute la coquille tourne autour du centre de sa case.
                let turn = sazae_turn(sazae_face(m.state));
                let pivot = origin + Vec3::Y * 0.5 * k;
                for (c, h, shade, lid) in models::sazae_shell() {
                    let basis = yaw_basis(if lid { twist } else { 0.0 }).map(|a| turn * a);
                    let c = Vec3::from(c) + if lid { Vec3::Y * lift } else { Vec3::ZERO };
                    let at = pivot + turn * (yaw_basis(if lid { twist } else { 0.0 }).iter().zip([c.x, c.y, c.z]).map(|(a, x)| *a * x).sum::<Vec3>() - Vec3::Y * 0.5) * k;
                    let ch = |i: usize| ((tint[i] as f32 * shade).min(255.0) * col[i] as f32 / 255.0) as u8;
                    push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::from(h) * k, [ch(0), ch(1), ch(2), 255], Tex::Flat, l);
                }
            }
            // Ce qu'elle tient : le hoko de l'oni cavalier, leve en avant, couche droit devant quand il charge.
            // Le karakuri porte ce qu'il range a deux mains, devant lui.
            // Le panda, sa tige de bambou a la gueule, ou dans ses pattes quand il s'assied pour la manger.
            let gage = au_sol::echelle(shapes, m.gear.0, 0);
            if let Some(parts) = items3d::forme(shapes, m.gear.0).filter(|_| m.gear.0 != 0 && m.kind == mk::PANDA) {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let sit = m.state.max(0.0) as i16 & shared::panda::SIT != 0;
                let grip = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(if sit { 0.3 } else { 1.4 });
                let hand = if sit { Vec3::new(0.0, 1.18, 0.42) } else { Vec3::new(0.0, 0.7, 1.1) };
                push_item(&mut ents, &parts, origin + world(hand * k), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], gage.unwrap_or(0.55) * k, l);
            }
            // Le kitsune, ce qu'il tient a la gueule.
            if let Some(parts) = items3d::forme(shapes, m.gear.0).filter(|_| m.gear.0 != 0 && m.kind == mk::KITSUNE) {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let s = m.state.max(0.0) as i16;
                let mouth = if s & mk::kitsune::SLEEPING != 0 {
                    Vec3::new(0.0, 0.08, 0.52)
                } else if s & mk::kitsune::SITTING != 0 {
                    Vec3::new(0.0, 0.58, 0.44)
                } else {
                    Vec3::new(0.0, 0.42, 0.58)
                };
                let grip = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * Quat::from_rotation_x(1.4);
                push_item(&mut ents, &parts, origin + world(mouth * k), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], gage.unwrap_or(0.3) * k, l);
            }
            // Le yurei, le bloc qu'il emporte, tenu devant lui.
            if m.kind == mk::SHADE && m.gear.0 != 0 && own.is_none() {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let at = origin + world(Vec3::new(0.0, 1.5, 0.42) * k);
                match items3d::forme(shapes, m.gear.0) {
                    Some(parts) => push_item(&mut ents, &parts, at, basis, 0.5 * k, l),
                    None => push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::splat(0.25 * k), [255; 4], Tex::Tile(items::icon(m.gear.0)), l),
                }
            }
            // Le kesaran-pasaran, ce qu'on lui a confie, serre dans ses pattes.
            if let Some(parts) = items3d::forme(shapes, m.gear.0).filter(|_| m.gear.0 != 0 && m.kind == mk::KESARAN) {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let grip = Quat::from_rotation_y(std::f32::consts::FRAC_PI_2);
                push_item(&mut ents, &parts, origin + world(Vec3::new(0.0, 0.21, 0.24) * k), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], gage.unwrap_or(0.24) * k, l);
            }
            let bone_armed = mk::bone_kind(m.kind) && m.gear.0 != items::YUMI;
            if let Some(parts) = items3d::forme(shapes, m.gear.0).filter(|_| m.gear.0 != 0 && (mk::oni_kind(m.kind) || mk::piglin_kind(m.kind) || bone_armed || matches!(m.kind, mk::KARAKURI | mk::GAKI | mk::GASHADOKURO))) {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let pi = std::f32::consts::PI;
                let golem = m.kind == mk::KARAKURI;
                let charge = m.state >= 1.0 && !golem && !matches!(m.kind, mk::GAKI | mk::GASHADOKURO) && !mk::piglin_kind(m.kind) && !mk::bone_kind(m.kind);
                let grip = if golem { Quat::from_rotation_y(pi / 2.0) } else { Quat::from_rotation_x(if charge { pi / 2.0 } else { 0.9 }) * Quat::from_rotation_y(pi / 2.0) };
                // (Un geant tient une arme a sa mesure.)
                let size = gage.unwrap_or(if golem { 0.36 } else { 0.6 }) * if m.kind == mk::GASHADOKURO { 1.4 } else { 1.0 };
                // Le gaki, maigre, tient son tachi plus pres du corps.
                let hand = if golem {
                    Vec3::new(0.0, 0.3, 0.22)
                } else if m.kind == mk::GAKI {
                    Vec3::new(0.25, 0.86, 0.1)
                } else if m.kind == mk::GASHADOKURO {
                    // Le gashadokuro, plus grand, au bout de son long bras.
                    Vec3::new(0.38, 0.98, 0.14)
                } else if mk::piglin_kind(m.kind) {
                    // Le peuple sanglier, au bout de son bras velu.
                    Vec3::new(0.4, 0.86, 0.14)
                } else {
                    Vec3::new(0.43, if charge { 1.12 } else { 0.9 }, 0.14)
                };
                let center = (hand + grip * Vec3::Y * size * 0.25) * k;
                push_item(&mut ents, &parts, origin + world(center), [world(grip * Vec3::X), world(grip * Vec3::Y), world(grip * Vec3::Z)], size * k, l);
            }
            // G22 : le lycoris que le Nio a pose sur l'antenne du karakuri.
            if m.kind == mk::KARAKURI && (m.state as i16) & mk::karakuri::FLOWER != 0 {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let id = shared::blocks::FLOWER as shared::items::Id;
                let at = origin + world(Vec3::new(0.0, 1.06, 0.0) * k);
                match items3d::forme(shapes, id) {
                    Some(parts) => push_item(&mut ents, &parts, at, [world(Vec3::X), world(Vec3::Y), world(Vec3::Z)], 0.24 * k, l),
                    None => push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::new(0.12 * k, 0.12 * k, 0.01), [255; 4], Tex::Tile(items::icon(id)), l),
                }
            }
            // Ce qu'elle porte sur la tete : le kabuto de fer des cavaliers du piege.
            // L'oni et le samourai squelette portent une armure entiere, comme un joueur.
            // (Le yoroi-kake porte son armure a sa pose, voir `push_yoroi`.)
            let suited = (mk::oni_kind(m.kind) || mk::bone_kind(m.kind) || mk::piglin_kind(m.kind)) && own.is_none();
            if suited && (m.gear.1 != 0 || m.gear.2 != [0; 3]) {
                let basis = yaw_basis(m.yaw);
                let world = |v: Vec3| basis[0] * v.x + basis[1] * v.y + basis[2] * v.z;
                let pieces = [m.gear.1, m.gear.2[0], m.gear.2[1], m.gear.2[2]];
                // L'oni est plus large que le joueur et a le torse plus haut : ses plaques suivent sa carrure.
                let oni = mk::oni_kind(m.kind);
                gear_boxes(walk, false, pieces, m.trims, m.tints, &mut |center, q, h, col| {
                    let (center, h) = match (oni, center.y > 1.6) {
                        (true, true) => (Vec3::new(center.x * 1.05, center.y + 0.06, center.z * 1.05), h * 1.05),
                        (true, false) => (center * Vec3::new(1.18, 1.1, 1.12), h * Vec3::new(1.18, 1.1, 1.12)),
                        _ => (center, h),
                    };
                    let axes = [world(q * Vec3::X), world(q * Vec3::Y), world(q * Vec3::Z)];
                    push_box(&mut ents, origin + world(center * k), axes, Vec3::ZERO, h * k, [col[0], col[1], col[2], 255], Tex::Flat, l);
                });
            } else if m.gear.1 != 0 && m.kind != mk::YOROI_KAKE {
                let basis = yaw_basis(m.yaw);
                let at = |c: [f32; 3]| origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                for (c, h, rgb) in models::helmet_boxes(m.kind, m.gear.1) {
                    push_box(&mut ents, at(c), basis, Vec3::ZERO, Vec3::from(h) * k, [rgb[0], rgb[1], rgb[2], 255], Tex::Flat, l);
                }
            }
            // Ses marques, sa selle, son bajo, sa malle.
            if let Some(s) = steed {
                let basis = yaw_basis(m.yaw);
                let at = |c: [f32; 3]| origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                if m.kind == mk::UMA {
                    for (c, h, white) in models::markings(mk::steed::marks(s)) {
                        let shade = if white { [248, 246, 240, 255] } else { [44, 38, 42, 255] };
                        push_box(&mut ents, at(c), basis, Vec3::ZERO, Vec3::from(h) * k, shade, Tex::Flat, l);
                    }
                }
                for (c, h, rgb) in models::gear_boxes(m.kind, s & mk::steed::SADDLE != 0, mk::steed::armor(s), s & mk::steed::CHEST != 0, shared::somekawa::rgb_of(m.tints[1])) {
                    push_box(&mut ents, at(c), basis, Vec3::ZERO, Vec3::from(h) * k, [rgb[0], rgb[1], rgb[2], 255], Tex::Flat, l);
                }
            }
            // Le furoshiki de l'ittan-momen, a sa couleur, et ses lunettes de vol.
            if m.kind == mk::ITTAN_MOMEN {
                let st = m.state.max(0.0) as i16;
                if let Some(c) = mk::ittan::harness(st) {
                    let basis = yaw_basis(m.yaw);
                    let d = models::DYES[c as usize & 15];
                    let dye = [d[0], d[1], d[2]];
                    for (c, h, rgb) in models::furoshiki_boxes(dye, st & mk::ittan::RIDDEN != 0) {
                        let at = origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                        push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::from(h) * k, [rgb[0], rgb[1], rgb[2], 255], Tex::Flat, l);
                    }
                }
            }
            // Le collier d'un compagnon apprivoise, a la couleur de sa teinture.
            if let Some(s) = pet.filter(|s| s & mk::pet::TAME != 0) {
                let (c, h) = models::collar_box(m.kind);
                let basis = yaw_basis(m.yaw);
                let at = origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                let dye = models::DYES[mk::pet::collar(s) as usize];
                push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::from(h) * k, [dye[0], dye[1], dye[2], 255], Tex::Flat, l);
                // Son armure d'okami, plus sombre a mesure qu'elle se fend.
                if m.kind == mk::OKAMI && mk::pet::armor(s) > 0 {
                    for (c, h, rgb) in models::yoroi_boxes(mk::pet::armor(s)) {
                        // Teinte, l'armure prend sa couleur sur ses plaques (les fentes restent sombres).
                        let rgb = match shared::somekawa::rgb_of(m.tints[1]) {
                            Some(t) if rgb[0] > 100 || rgb[1] > 70 => {
                                let k = (rgb[0] as shared::items::Id + rgb[1] as shared::items::Id + rgb[2] as shared::items::Id) as f32 / (206.0 + 160.0 + 108.0);
                                t.map(|v| (v as f32 * k).min(255.0) as u8)
                            }
                            _ => rgb,
                        };
                        let at = origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                        push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::from(h) * k, [rgb[0], rgb[1], rgb[2], 255], Tex::Flat, l);
                    }
                }
            }
            // La fourrure du tanuki ou la laine du mouton, a sa couleur, tant qu'il n'est pas tondu (bit 4 de son etat).
            let toison_de_pays = betes_pays::toison_de(m.skin);
            let laine_de_pays = toison_de_pays.is_some();
            if let Some((toison, laine)) = toison_de_pays.filter(|_| (m.state.max(0.0) as i16) & 16 == 0) {
                let basis = yaw_basis(m.yaw);
                let wool = laine.unwrap_or(shared::dyes::WOOL_RGB[(m.state.max(0.0) as usize) & 15]);
                for (c, h, shade) in toison {
                    let ch = |shift: u32, j: usize| ((((wool >> shift) & 0xFF) as f32 * shade).min(255.0) as u32 * col[j] as u32 / 255) as u8;
                    push_box(&mut ents, origin, basis, Vec3::from(c) * k, Vec3::from(h) * k, [ch(16, 0), ch(8, 1), ch(0, 2), 255], Tex::Tile(t::DYED_WOOL), l);
                }
            } else if m.kind == mk::SHEEP && !laine_de_pays && (m.state.max(0.0) as i16) & 16 == 0 {
                let basis = yaw_basis(m.yaw);
                let wool = shared::dyes::WOOL_RGB[(m.state.max(0.0) as usize) & 15];
                for (c, h, shade) in models::fleece_boxes() {
                    let at = origin + (basis[0] * c[0] + basis[1] * c[1] + basis[2] * c[2]) * k;
                    let ch = |shift: u32| ((((wool >> shift) & 0xFF) as f32 * shade).min(255.0)) as u8;
                    push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::from(h) * k, [ch(16), ch(8), ch(0), 255], Tex::Flat, l);
                }
            }
            if let Some(b) = mk::cargo_block(m.kind) {
                push_cargo(&mut ents, m, b, plain, l);
            }
            // Le villageois endormi : tourne dans le sens de son futon, couche sur le dos, la tete au chevet.
            if m.kind == mk::VILLAGER && m.state > 0.0 && (m.state as i16) & 0x80 != 0 {
                if let Some(bed) = bed_yaw(&self.world, m.shown) {
                    let turn = Quat::from_rotation_y(bed - m.yaw);
                    let right = Vec3::new(bed.cos(), 0.0, -bed.sin());
                    let q = Quat::from_axis_angle(right, std::f32::consts::FRAC_PI_2) * turn;
                    ents.affine_since(first, m.shown, Mat3::from_quat(q), Vec3::Y * 0.22);
                }
            }
            // La houle porte une barque et la penche, et l'eau ne se voit pas dans son creux. G41 : elle se balance au-dessus d'une
            // colonne de bulles, de dix degres au plus, autour de sa diagonale (BoatRenderer, bubbleAngle).
            if mk::is_boat(m.kind) {
                let creux = masques.mark();
                coques::couvrir(&mut masques, m.kind, m.state.max(0.0) as shared::woods::Essence, m.shown, m.yaw);
                let (haut, mut q) = self.bercer(m.shown, m.yaw, coques::TAILLE, souffle.1).unwrap_or((0.0, Quat::IDENTITY));
                if m.rock > 0.0 {
                    let basis = yaw_basis(m.yaw);
                    let angle = (10.0 * (self.clock * 20.0 * 0.5).sin() * m.rock).to_radians();
                    q = Quat::from_axis_angle((basis[0] + basis[2]).normalize(), angle) * q;
                }
                if haut != 0.0 || m.rock > 0.0 {
                    ents.affine_since(first, m.shown, Mat3::from_quat(q), Vec3::Y * haut);
                    masques.affine_since(creux, m.shown, Mat3::from_quat(q), Vec3::Y * haut);
                }
            }
            // Elle luit : sa silhouette se voit a travers les murs, comme celle d'un joueur en Surbrillance.
            if m.glow > 0.0 {
                glow.extend_from_slice(&ents.v[first.0..]);
                for b in &ents.boxes[first.1..] {
                    b.expand(&mut glow);
                }
            }
        }
        prof::mark("scene");
        for p in self.projs.values().filter(|p| sight.sees(p.pos, 2.0)) {
            let basis = yaw_basis(p.vel.x.atan2(p.vel.z));
            if p.kind == 1 {
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::splat(0.22), [255, 150, 40, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if p.kind == 13 {
                // La boule de feu de l'okubi : un gros brasier qui tourne, son coeur plus clair.
                let spin = yaw_basis(self.clock * 6.0);
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::splat(0.5), [236, 92, 30, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::splat(0.36), [255, 214, 90, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if p.kind == 18 || p.kind == 19 {
                // La fusee hanabi : un tube de papier rouge, sa coiffe doree, la meche qui crepite.
                let d = p.vel.normalize_or(Vec3::Y);
                let side = d.cross(Vec3::X).normalize_or(Vec3::Z);
                let b = [side, side.cross(d), d];
                push_box(&mut ents, p.pos, b, Vec3::ZERO, Vec3::new(0.06, 0.06, 0.2), [200, 40, 46, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos + d * 0.22, b, Vec3::ZERO, Vec3::new(0.05, 0.05, 0.04), [236, 190, 70, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos - d * 0.25, b, Vec3::ZERO, Vec3::splat(0.03), [255, 240, 200, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if p.kind == 20 {
                // L'Œil de Ryūjin : une bille d'ambre qui tourne, sa pupille fendue, qui luit dans le noir.
                let spin = yaw_basis(self.clock * 7.0);
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::splat(0.13), [236, 168, 40, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos + spin[2] * 0.13, spin, Vec3::ZERO, Vec3::new(0.025, 0.09, 0.01), [40, 24, 16, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if p.kind == 16 || p.kind == 17 {
                // Le crane d'Orochi : une petite tete noire (bleue, le crane qui brise tout), ses orbites rouges.
                let l = self.light_at(p.pos);
                let col = if p.kind == 16 { [46, 40, 44, 255] } else { [120, 170, 236, 255] };
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::splat(0.16), col, Tex::Flat, l);
                for side in [-0.07f32, 0.07] {
                    push_box(&mut ents, p.pos + basis[0] * side + basis[1] * 0.03 + basis[2] * 0.16, basis, Vec3::ZERO, Vec3::new(0.035, 0.03, 0.005), [220, 40, 30, 255], Tex::Flat, [0, 0, 255, 0]);
                }
            } else if p.kind == 15 {
                // La balle de la sazae-oni : une petite perle nacree qui tourne, cerclee de mauve, luisante.
                let spin = yaw_basis(self.clock * 8.0);
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::splat(0.16), [236, 226, 250, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::new(0.2, 0.06, 0.2), [160, 110, 200, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if p.kind == 14 {
                // La boule du Ryujin : une sphere de souffle violet qui tourne, son coeur rose pale.
                let spin = yaw_basis(self.clock * 5.0);
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::splat(0.45), [150, 60, 210, 255], Tex::Flat, [0, 0, 255, 0]);
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::splat(0.3), [236, 180, 255, 255], Tex::Flat, [0, 0, 255, 0]);
            } else if (6..=9).contains(&p.kind) {
                // Boule de neige, oeuf, perle d'esprit, fiole d'experience : de petits objets qui tournent.
                let l = self.light_at(p.pos);
                let spin = yaw_basis(self.clock * 9.0);
                let (half, col) = match p.kind {
                    6 => (Vec3::splat(0.1), [246, 250, 255, 255]),
                    7 => (Vec3::new(0.08, 0.1, 0.08), [240, 226, 196, 255]),
                    8 => (Vec3::splat(0.1), [40, 120, 110, 255]),
                    _ => (Vec3::new(0.09, 0.12, 0.09), [120, 220, 110, 255]),
                };
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, half, col, Tex::Flat, l);
            } else if p.kind == 11 || p.kind == 12 {
                // Le kazedama, la rafale du kamaitachi : une boule de vent pale qui tourne sur elle-meme.
                let l = self.light_at(p.pos);
                let size = if p.kind == 11 { 0.12 } else { 0.17 };
                for (i, col) in [[214, 240, 250, 255], [160, 210, 232, 255]].into_iter().enumerate() {
                    let spin = yaw_basis(self.clock * 14.0 + i as f32 * 0.8);
                    push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::new(size * 1.3, size * (0.5 + 0.4 * i as f32), size * 1.3), col, Tex::Flat, l);
                }
            } else if p.kind == 10 {
                // Le crachat de la kamoshika : une petite boule blanchatre.
                let l = self.light_at(p.pos);
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, Vec3::new(0.07, 0.06, 0.09), [236, 240, 228, 255], Tex::Flat, l);
                push_box(&mut ents, p.pos - p.vel.normalize_or_zero() * 0.12, basis, Vec3::ZERO, Vec3::splat(0.04), [220, 226, 214, 255], Tex::Flat, l);
            } else if p.kind == 5 {
                // Une fiole lancee : un petit tokkuri qui tourne.
                let l = self.light_at(p.pos);
                let spin = yaw_basis(self.clock * 9.0);
                push_box(&mut ents, p.pos, spin, Vec3::ZERO, Vec3::new(0.11, 0.12, 0.11), [236, 228, 214, 255], Tex::Flat, l);
                push_box(&mut ents, p.pos, spin, Vec3::Y * 0.16, Vec3::new(0.05, 0.06, 0.05), [58, 90, 138, 255], Tex::Flat, l);
            } else if p.kind >= shared::registre::PAYS {
                // L'arme de jet d'un pays : son propre modele, couche dans sa course ; le tomahawk tourne.
                let l = self.light_at(p.pos);
                let d = p.vel.normalize_or(Vec3::Z);
                let side = d.cross(Vec3::Y).normalize_or(Vec3::X);
                let up = side.cross(d);
                let (d, up) = if p.kind == shared::apport::TOMAHAWK && !p.stuck {
                    let a = -self.clock * 16.0;
                    (d * a.cos() + up * a.sin(), up * a.cos() - d * a.sin())
                } else {
                    (d, up)
                };
                // L'icone penche de 45 degres, la pointe en haut a droite : on la redresse dans l'axe.
                let k = std::f32::consts::FRAC_1_SQRT_2;
                if let Some(parts) = items3d::forme(shapes, p.kind) {
                    push_item(&mut ents, &parts, p.pos, [(d - up) * k, (d + up) * k, side], 0.8, l);
                }
            } else {
                // Fleche, lance (longue hampe de bois) ou kunai (courte lame sombre).
                let l = self.light_at(p.pos);
                let (half, col) = match p.kind {
                    2 | 4 => (Vec3::new(0.04, 0.04, 0.75), [150, 104, 64, 255]),
                    3 => (Vec3::new(0.06, 0.02, 0.16), [70, 70, 84, 255]),
                    _ => (Vec3::new(0.03, 0.03, 0.3), [200, 190, 170, 255]),
                };
                push_box(&mut ents, p.pos, basis, Vec3::ZERO, half, col, Tex::Flat, l);
            }
        }
        // Les cordes des harpons : de la main au fer.
        for (p, who) in &self.cordes {
            let Some(p) = self.projs.get(p) else { continue };
            let hand = if *who == self.me {
                let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
                self.pos + Vec3::Y * (self.eye_h() - 0.35) + right * 0.35 + look * 0.4
            } else if let Some(r) = self.others.get(who) {
                r.shown + Vec3::Y * 1.2
            } else {
                continue;
            };
            let steps = 14;
            let point = |s: f32| hand.lerp(p.pos, s) - Vec3::Y * 0.35 * (s * std::f32::consts::PI).sin();
            for k in 0..steps {
                let (a, b) = (point(k as f32 / steps as f32), point((k + 1) as f32 / steps as f32));
                let len = (b - a).length().max(1e-4);
                let fwd = (b - a) / len;
                let side = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
                push_box(&mut ents, (a + b) * 0.5, [side, side.cross(fwd), fwd], Vec3::ZERO, Vec3::new(0.018, 0.018, len * 0.5 + 0.01), [[206u8, 184, 140, 255], [168, 144, 102, 255]][k % 2], Tex::Flat, self.light_at(a));
            }
        }
        // Les cables des telesieges : deux brins, un pour l'aller, un pour le retour.
        for c in &self.cables {
            let long = shared::cables::longueur(*c) as f32;
            let (a, b) = (self.loc(shared::cables::crochet(c.0)), self.loc(shared::cables::crochet(c.1)));
            let fwd = (b - a).normalize_or(Vec3::X);
            let t = ((self.pos - a).dot(fwd) / long.max(1.0)).clamp(0.0, 1.0);
            if (a + (b - a) * t).distance(self.pos) > 220.0 {
                continue;
            }
            let cote = Vec3::new(fwd.z, 0.0, -fwd.x).normalize_or(Vec3::X) * shared::cables::COTE as f32;
            let pas = (long / 6.0).ceil().max(2.0) as usize;
            for k in 0..pas {
                let au = |k: usize| self.loc(shared::cables::point(*c, k as f64 / pas as f64));
                let (p, q) = (au(k), au(k + 1));
                let d = q - p;
                let len = d.length().max(1e-4);
                let f = d / len;
                let side = f.cross(Vec3::Y).normalize_or(Vec3::X);
                let l = self.light_at(p + Vec3::Y);
                for s in [1.0, -1.0] {
                    push_box(&mut ents, (p + q) * 0.5 + cote * s, [side, side.cross(f), f], Vec3::ZERO, Vec3::new(0.03, 0.03, len * 0.5 + 0.02), [62, 64, 72, 255], Tex::Flat, l);
                }
            }
            // La traverse de chaque pylone, d'un brin a l'autre.
            for p in [a, b] {
                let side = cote.normalize_or(Vec3::X);
                push_box(&mut ents, p, [side, Vec3::Y, side.cross(Vec3::Y)], Vec3::ZERO, Vec3::new(shared::cables::COTE as f32 + 0.1, 0.05, 0.07), [92, 98, 110, 255], Tex::Flat, self.light_at(p + Vec3::Y));
            }
        }
        // Les flotteurs : un bouchon rouge et blanc (qui plonge quand ca mord), la ligne jusqu'a la main du pecheur.
        for (who, (at, bite)) in &self.hooks {
            let hand = if *who == self.me {
                let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
                self.pos + Vec3::Y * (self.eye_h() - 0.35) + right * 0.35 + look * 0.4
            } else if let Some(r) = self.others.get(who) {
                r.shown + Vec3::Y * 1.3
            } else {
                continue;
            };
            let bob = *at - Vec3::Y * if *bite { 0.2 } else { 0.0 };
            let l = self.light_at(bob);
            push_box(&mut ents, bob, yaw_basis(0.0), Vec3::Y * 0.05, Vec3::new(0.07, 0.05, 0.07), [230, 50, 50, 255], Tex::Flat, l);
            push_box(&mut ents, bob, yaw_basis(0.0), Vec3::Y * 0.13, Vec3::new(0.06, 0.03, 0.06), [245, 245, 245, 255], Tex::Flat, l);
            // La ligne, en dix segments qui pendent un peu.
            let steps = 10;
            for k in 0..steps {
                let t0 = k as f32 / steps as f32;
                let t1 = (k + 1) as f32 / steps as f32;
                let p = |t: f32| hand.lerp(bob + Vec3::Y * 0.15, t) - Vec3::Y * (t * (1.0 - t) * 0.6);
                let (a, b) = (p(t0), p(t1));
                let mid = (a + b) * 0.5;
                let d = b - a;
                let len = d.length().max(1e-4);
                let fwd = d / len;
                let side = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
                let upv = side.cross(fwd);
                push_box(&mut ents, mid, [side, upv, fwd], Vec3::ZERO, Vec3::new(0.008, 0.008, len * 0.5), [30, 30, 30, 255], Tex::Flat, l);
            }
        }
        // Les laisses (EntityRenderer.renderLeash) : une corde de chanvre en 24 segments, du cou de la creature a la
        // main (au noeud, a la creature) qui la tient, en courbe ; les noeuds sur les palissades.
        let rope = [[150u8, 112, 66, 255], [112, 82, 46, 255]];
        for (id, to) in &self.leashes {
            let Some(m) = self.mobs.get(id) else { continue };
            let (hw, h) = mk::size(m.espece());
            let scale = if m.baby { 0.5 } else { 1.0 };
            let front = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
            let start = m.shown + Vec3::Y * (h as f32 * 0.85 * scale) + front * (hw as f32 * 2.0 * 0.4 * scale);
            let end = match *to {
                shared::proto::Tether::Player(p) if p == self.me => {
                    let right = Vec3::new(-self.yaw.cos(), 0.0, self.yaw.sin());
                    self.pos + Vec3::Y * (self.eye_h() - 0.5) + right * 0.35 + look * 0.3
                }
                shared::proto::Tether::Player(p) => match self.others.get(&p) {
                    Some(r) => r.shown + Vec3::Y * 0.9 + Vec3::new(-r.yaw.cos(), 0.0, r.yaw.sin()) * 0.35,
                    None => continue,
                },
                shared::proto::Tether::Mob(o) => match self.mobs.get(&o) {
                    Some(o) => o.shown + Vec3::Y * (mk::size(o.espece()).1 as f32 * 0.85 * 0.7 * if o.baby { 0.5 } else { 1.0 }),
                    None => continue,
                },
                shared::proto::Tether::Knot(k) => {
                    let at = self.loc([k[0] as f64 + 0.5, k[1] as f64, k[2] as f64 + 0.5]);
                    let l = self.light_at(at + Vec3::Y * 0.6);
                    push_box(&mut ents, at + Vec3::Y * 0.625, yaw_basis(0.0), Vec3::ZERO, Vec3::new(0.19, 0.25, 0.19), rope[0], Tex::Flat, l);
                    push_box(&mut ents, at + Vec3::Y * 0.7, yaw_basis(0.0), Vec3::ZERO, Vec3::new(0.2, 0.06, 0.2), rope[1], Tex::Flat, l);
                    at + Vec3::Y * (0.375 + 0.2)
                }
            };
            // G23 : tenue par un ittan-momen, la barque (l'equide, le baku) l'est par quatre cordes, coin a coin
            // (getQuadLeashOffsets, getQuadLeashHolderOffsets).
            let holder = match *to {
                shared::proto::Tether::Mob(o) => self.mobs.get(&o).filter(|o| o.kind == mk::ITTAN_MOMEN),
                _ => None,
            };
            let quad_of = |kind: shared::mobs::Espece| -> Option<[f32; 4]> {
                match kind {
                    k if mk::is_boat(k) => Some([0.0, 0.64, 0.382, 0.88]),
                    mk::KAMOSHIKA => None,
                    k if mk::equine(k) => Some([0.04, 0.52, 0.23, 0.87]),
                    mk::BAKU => Some([-0.01, 0.63, 0.38, 1.15]),
                    _ => None,
                }
            };
            let corners = |v: &MobView, o: [f32; 4]| -> [Vec3; 4] {
                let (hw, h) = mk::size(v.espece());
                let s = if v.baby { mk::baby_k(v.kind) } else { 1.0 };
                let (w, h) = (hw as f32 * 2.0 * s, h as f32 * s);
                let left = Vec3::new(v.yaw.cos(), 0.0, -v.yaw.sin());
                let ahead = Vec3::new(v.yaw.sin(), 0.0, v.yaw.cos());
                let (fo, fb, lr, y) = (o[0] * w, o[1] * w, o[2] * w, o[3] * h);
                [(-lr, fb + fo), (-lr, -fb + fo), (lr, -fb + fo), (lr, fb + fo)].map(|(x, z)| v.shown + left * x + Vec3::Y * y + ahead * z)
            };
            let ropes: Vec<(Vec3, Vec3)> = match (holder, quad_of(m.kind)) {
                (Some(g), Some(o)) => {
                    let (a, b) = (corners(m, o), corners(g, [-0.03125, 0.4375, 0.46875, 0.03125]));
                    (0..4).map(|i| (a[i], b[i])).collect()
                }
                _ => vec![(start, end)],
            };
            for (start, end) in ropes {
                let d = end - start;
                let l = self.light_at(start.lerp(end, 0.5));
                let point = |s: f32| start + Vec3::new(d.x * s, if d.y > 0.0 { d.y * s * s } else { d.y - d.y * (1.0 - s) * (1.0 - s) }, d.z * s);
                let steps = 24;
                for k in 0..steps {
                    let (a, b) = (point(k as f32 / steps as f32), point((k + 1) as f32 / steps as f32));
                    let seg = b - a;
                    let len = seg.length().max(1e-4);
                    let fwd = seg / len;
                    let side = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
                    let upv = side.cross(fwd);
                    push_box(&mut ents, (a + b) * 0.5, [side, upv, fwd], Vec3::ZERO, Vec3::new(0.025, 0.025, len * 0.5 + 0.01), rope[k % 2], Tex::Flat, l);
                }
            }
        }
        // Les rayons des shachihoko (GuardianRenderer) : de l'oeil a la cible, un trait qui passe du violet a l'or a
        // mesure qu'il se charge, et bat de plus en plus vite.
        for (id, (to, age)) in &self.beams {
            let Some(m) = self.mobs.get(id) else { continue };
            let h = mk::size(m.espece()).1 as f32;
            let front = Vec3::new(m.yaw.sin(), 0.0, m.yaw.cos());
            let start = m.shown + Vec3::Y * h * 0.6 + front * h * 0.55;
            let end = match *to {
                shared::proto::Tether::Player(p) if p == self.me => self.pos + Vec3::Y * (self.eye_h() - 0.4),
                shared::proto::Tether::Player(p) => match self.others.get(&p) {
                    Some(r) => r.shown + Vec3::Y * 1.2,
                    None => continue,
                },
                shared::proto::Tether::Mob(o) => match self.mobs.get(&o) {
                    Some(o) => o.shown + Vec3::Y * (mk::size(o.espece()).1 as f32 * 0.5),
                    None => continue,
                },
                shared::proto::Tether::Knot(_) => continue,
            };
            let total = if m.kind == mk::O_SHACHIHOKO { 3.0 } else { 4.0 };
            let f = (age / total).clamp(0.0, 1.0);
            let col = [(64.0 + 191.0 * f) as u8, (32.0 + 200.0 * f * f) as u8, (128.0 - 96.0 * f) as u8, 255];
            let pulse = 0.5 + 0.5 * (age * (4.0 + 20.0 * f)).sin();
            let half = 0.03 + 0.03 * pulse * f;
            let d = end - start;
            let len = d.length().max(1e-4);
            let fwd = d / len;
            let side = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
            let upv = side.cross(fwd);
            push_box(&mut ents, start + d * 0.5, [side, upv, fwd], Vec3::ZERO, Vec3::new(half, half, len * 0.5), col, Tex::Flat, [0, 255, 0, 0]);
        }
        // G23 : le rayon du cristal reiseki qui soigne le Ryujin (EnderDragonRenderer) : du cristal au corps, un trait
        // pale qui ondule ; le cristal est choisi comme au serveur, le plus proche a 32 blocs, garde tant qu'il est la.
        for (wid, w) in self.mobs.iter().filter(|(_, m)| m.kind == mk::WYRM) {
            let keep = self.ryu_links.get(wid).copied().filter(|c| self.mobs.get(c).is_some_and(|c| c.kind == mk::REISEKI));
            let link = keep.or_else(|| {
                self.mobs
                    .iter()
                    .filter(|(_, c)| c.kind == mk::REISEKI && (c.shown - w.shown).abs().max_element() <= 32.0)
                    .min_by(|a, b| a.1.shown.distance(w.shown).total_cmp(&b.1.shown.distance(w.shown)))
                    .map(|(id, _)| *id)
            });
            let Some(c) = link.and_then(|id| self.mobs.get(&id)) else { continue };
            let start = c.shown + Vec3::Y * 1.0;
            let end = w.shown + Vec3::Y * (mk::size(w.espece()).1 as f32 * 0.5);
            let d = end - start;
            let len = d.length().max(1e-4);
            let fwd = d / len;
            let side = fwd.cross(Vec3::Y).normalize_or(Vec3::X);
            let upv = side.cross(fwd);
            let wave = 0.5 + 0.5 * (self.clock * 6.0 + len).sin();
            let col = [(214.0 + 30.0 * wave) as u8, (150.0 + 60.0 * wave) as u8, 255, 255];
            push_box(&mut ents, start + d * 0.5, [side, upv, fwd], Vec3::ZERO, Vec3::new(0.06 + 0.02 * wave, 0.06 + 0.02 * wave, len * 0.5), col, Tex::Flat, [0, 255, 0, 0]);
        }
        // Les eclats des hanabi : de petits points qui luisent de leur couleur, puis de celle de leur fondu, et qui
        // scintillent.
        for sp in self.sparks.iter().filter(|sp| sight.sees(sp.pos, 0.5)) {
            let t = sp.age / sp.life;
            if sp.twinkle && t > 0.3 && ((sp.age * 20.0) as i32 + (sp.life * 97.0) as i32) % 3 == 0 {
                continue;
            }
            let c = match sp.fade {
                Some(f) if t > 0.5 => {
                    let k = ((t - 0.5) * 2.0).min(1.0);
                    std::array::from_fn::<u8, 3, _>(|i| (sp.color[i] as f32 + (f[i] as f32 - sp.color[i] as f32) * k) as u8)
                }
                _ => sp.color,
            };
            let size = 0.1 * (1.0 - t * 0.5);
            push_box(&mut ents, sp.pos, yaw_basis(0.0), Vec3::ZERO, Vec3::splat(size), [c[0], c[1], c[2], 255], Tex::Flat, [0, 0, 255, 0]);
        }
        // Les reperes : l'icone du kekkai ou de l'akari, face a la camera, au milieu de la case.
        for (p, (b, _, _)) in &self.markers {
            let tile = if *b == shared::kekkai::KEKKAI { t::KEKKAI_ICON } else { t::AKARI_ICON };
            push_box(&mut ents, p.as_vec3() + Vec3::splat(0.5), yaw_basis(self.yaw), Vec3::ZERO, Vec3::new(0.5, 0.5, 0.002), [255; 4], Tex::Tile(tile), [255, 255, 0, 0]);
        }
        // Les boites des hinagata (StructureBlockRenderer) : douze aretes blanches ; en mode Garder, les blocs
        // invisibles de la region, l'air en petits cubes bleutes, les kuhaku en petits cubes roses.
        let eye_cell = self.pos.floor().as_ivec3();
        let master = matches!(self.mode, shared::rules::CREATIVE | shared::rules::SPECTATOR);
        for (&(cx, cz), ch) in self.world.chunks.iter().filter(|_| master) {
            if (cx * 16 - eye_cell.x).abs() > 160 || (cz * 16 - eye_cell.z).abs() > 160 {
                continue;
            }
            for (&i, text) in &ch.text {
                let i = i as usize;
                if ch.b[i] != shared::hinagata::HINAGATA {
                    continue;
                }
                let pos = [cx * 16 + (i % 16) as i32, (i / 256) as i32, cz * 16 + (i / 16 % 16) as i32];
                let mode = shared::hinagata::mode(ch.m[i]);
                let d = shared::hinagata::Data::decode(text);
                let Some((lo, hi)) = hinagata::shown_box(pos, mode, &d) else { continue };
                for (a, b) in hinagata::edges(lo, hi) {
                    let (a, b) = (Vec3::from(a), Vec3::from(b));
                    let half = ((b - a) / 2.0).abs().max(Vec3::splat(0.02));
                    push_box(&mut ents, (a + b) / 2.0, yaw_basis(0.0), Vec3::ZERO, half, [250, 250, 250, 255], Tex::Flat, [255, 255, 0, 0]);
                }
                if mode == shared::hinagata::SAVE && d.show_air {
                    let mut shown = 0;
                    'cells: for x in lo[0]..hi[0] {
                        for y in lo[1]..hi[1] {
                            for z in lo[2]..hi[2] {
                                let (b, _) = self.world.block(x, y, z);
                                let color = match b {
                                    AIR => [128, 128, 255, 255],
                                    shared::hinagata::KUHAKU => [255, 190, 190, 255],
                                    _ => continue,
                                };
                                push_box(&mut ents, Vec3::new(x as f32, y as f32, z as f32) + Vec3::splat(0.5), yaw_basis(0.0), Vec3::ZERO, Vec3::splat(0.12), color, Tex::Flat, [255, 255, 0, 0]);
                                shown += 1;
                                if shown >= 4096 {
                                    break 'cells;
                                }
                            }
                        }
                    }
                }
            }
        }
        prof::mark("particules");
        // Les particules : des dessins toujours tournes vers la camera (comme dans les jeux de blocs), teintes de leur
        // couleur ; les eclats de bloc montrent un quart de la texture du bloc.
        let sprite_uv = |k: shared::items::Id| {
            let (u, v) = atlas::tile_uv(pixels::fx::SPRITE0 + k);
            [u, v, u + 1.0 / 32.0, v + 1.0 / 32.0]
        };
        // Hors du champ, les particules ne sont pas construites (n° 66).
        // n° 65 : la lumiere de la derniere case lue est gardee : les particules d'un meme jet tombent souvent dans la
        // meme (jusqu'a 16 384 particules par image).
        let mut last_light: Option<([i32; 3], [u8; 4])> = None;
        // Les fumees et les vapeurs, avec leur distance a l'oeil.
        let mut fumees: Vec<(f32, [Vtx; 6])> = Vec::new();
        // n° 66 : comme l'option d'Horizon, une particule de moins d'un demi-pixel a l'ecran ne se dessine pas.
        let px = h as f32 / (2.0 * (fov.to_radians() * 0.5).tan());
        let tiny = |pos: Vec3, half: f32| 2.0 * half * px < 0.5 * pos.distance(eye);
        // Et, comme son option d'occlusion, celles d'une grotte que la camera ne peut pas voir (n° 57).
        for p in self.particles.iter().filter(|p| sight.sees(p.pos, 0.5) && gfx.may_see(p.pos - Vec3::splat(0.25), p.pos + Vec3::splat(0.25))) {
            let cell = [p.pos.x.floor() as i32, p.pos.y.floor() as i32, p.pos.z.floor() as i32];
            let l = match last_light {
                Some((c, l)) if c == cell => l,
                _ => {
                    let l = self.light_at(p.pos);
                    last_light = Some((cell, l));
                    l
                }
            };
            // Une bulle sous l'eau.
            if p.tile == t::BUBBLE {
                if tiny(p.pos, 0.07) {
                    continue;
                }
                push_sprite(&mut ents, p.pos, right, up, 0.07, 0.0, [215, 240, 255, 255], sprite_uv(pixels::fx::s::BUBBLE), [0, 255, 0, 0]);
                continue;
            }
            if p.tint.is_some_and(|t| t.wait > 0.0) {
                continue;
            }
            // Les etincelles d'un coup critique.
            if p.tile == t::SUN {
                if tiny(p.pos, 0.06 * p.life.clamp(0.4, 1.0) / 0.75) {
                    continue;
                }
                push_sprite(&mut ents, p.pos, right, up, 0.06 * p.life.clamp(0.4, 1.0) / 0.75, 0.0, [255, 236, 170, 255], sprite_uv(pixels::fx::s::SPARK), [0, 0, 255, 0]);
                continue;
            }
            if let Some((r0, cache)) = tsubu::bouffee(p.tile) {
                let (col, _, glow) = tsubu::look(p.tile, p.life).unwrap_or(([96, 96, 100, 255], Vec3::ZERO, false));
                let (col, taille) = p.tint.map_or((col, 1.0), |t| (t.color(p.life), t.size));
                // L'air s'y mele a mesure qu'elle monte : elle gonfle, et se dilue.
                let age = (p.start - p.life).max(0.0);
                let r = r0 * taille + 0.22 * age;
                if tiny(p.pos, r) {
                    continue;
                }
                // (Une grande bouffee s'ouvre devant les yeux qui y entrent.)
                let devant = if r > 1.0 { (p.pos.distance(eye) / r * 1.2 - 0.6).clamp(0.0, 1.0) } else { 1.0 };
                let a = cache * (age / 0.15 + 0.3).min(1.0) * (p.life / 0.7).min(1.0) * (r0 * taille / r).powf(0.7) * devant * col[3] as f32 / 255.0;
                let coin = |a0: f32, b0: f32| Vtx {
                    pos: (p.pos + (right * (a0 * 2.0 - 1.0) + up * (1.0 - b0 * 2.0)) * r).to_array(),
                    uv: [a0, b0],
                    color: [col[0], col[1], col[2], (a * 255.0) as u8],
                    light: [l[0], l[1], if glow { 255 } else { 0 }, gfx::BOUFFEE],
                    tint: [p.var, 128, 128, 255],
                };
                let c = [coin(0.0, 1.0), coin(1.0, 1.0), coin(1.0, 0.0), coin(0.0, 0.0)];
                fumees.push((p.pos.distance_squared(eye), [c[0], c[1], c[2], c[0], c[2], c[3]]));
                continue;
            }
            if let (Some((col, half, glow)), Some((k, own))) = (tsubu::look(p.tile, p.life), tsubu::sprite(p.tile, p.life)) {
                let (col, half) = p.tint.map_or((col, half), |t| (t.color(p.life), half * t.size));
                let col = if own && p.tint.is_none() { [255, 255, 255, 255] } else { col };
                let roll = match p.tile {
                    tsubu::PETAL | tsubu::LEAF | tsubu::MAPLE => p.life * 2.5,
                    _ if (p.var & 1) == 1 && k <= pixels::fx::s::PUFF + 7 => std::f32::consts::FRAC_PI_2,
                    _ => 0.0,
                };
                let size = half.max_element() * if k <= pixels::fx::s::PUFF + 7 { 2.2 } else { 2.4 };
                // Les flammes : la taille de FlameParticle (voir tsubu::flame_half).
                let size = tsubu::flame_half(p.tile, p.var, p.life, p.start).map_or(size, |h| h * p.tint.map_or(1.0, |t| t.size));
                if tiny(p.pos, size) {
                    continue;
                }
                // La flamme d'une torche se tient comme son baton : tournee vers nous, mais penchee comme lui.
                let cell = p.pos.floor().as_ivec3();
                let (tb, tm) = self.world.block(cell.x, cell.y, cell.z);
                let axis = (p.grav == 0.0 && matches!(tb, blocks::TORCH | blocks::COPPER_TORCH | shared::tamashii::TORCH) && tsubu::flame_half(p.tile, 0, 1.0, 1.0).is_some())
                    .then(|| tsubu::torch_axis(cell, tm).1);
                let (right, up) = match axis {
                    Some(axis) => {
                        let view = (eye - p.pos).normalize_or(Vec3::Z);
                        let up = (axis - view * axis.dot(view)).normalize_or(up);
                        (up.cross(view).normalize_or(right), up)
                    }
                    None => (right, up),
                };
                push_sprite(&mut ents, p.pos, right, up, size, roll, col, sprite_uv(k), if glow { [0, 0, 255, 0] } else { l });
                continue;
            }
            // Une tsubu : sa couleur et sa taille ; celles qui luisent ignorent l'eclairage. Celles de /particule
            // prennent la couleur et la taille donnees.
            if let Some((col, half, glow)) = tsubu::look(p.tile, p.life) {
                let (col, half) = p.tint.map_or((col, half), |t| (t.color(p.life), half * t.size));
                let turn = match p.tile {
                    tsubu::SWEEP => self.yaw,
                    tsubu::PETAL | tsubu::LEAF | tsubu::MAPLE => p.life * 2.5,
                    tsubu::DRIP_WATER | tsubu::DRIP_LAVA | tsubu::GLYPH => 0.0,
                    _ => p.life * 7.0,
                };
                if tiny(p.pos, half.max_element()) {
                    continue;
                }
                push_box(&mut ents, p.pos, yaw_basis(turn), Vec3::ZERO, half, col, Tex::Flat, if glow { [0, 0, 255, 0] } else { l });
                continue;
            }
            // Une gouttelette de geyser : une perle blanche, un peu plus grosse.
            if p.tile == SPRAY {
                push_box(&mut ents, p.pos, yaw_basis(0.0), Vec3::ZERO, Vec3::splat(0.06), [225, 240, 255, 255], Tex::Flat, [0, 0, 255, 0]);
                continue;
            }
            let (col, half) = p.tint.map_or(([255; 4], 0.06), |t| (t.color(p.life), 0.06 * t.size));
            let (u, v) = atlas::tile_uv(p.tile);
            // Les icones (coeur, note) se montrent entieres ; un eclat de bloc ou d'objet, un quart de sa texture.
            let rect = if p.tile == t::HEART || p.tile == t::ONPU {
                [u, v, u + 1.0 / 32.0, v + 1.0 / 32.0]
            } else {
                let (a, b) = ((p.var & 3) as f32 * 0.25, ((p.var >> 2) & 3) as f32 * 0.25);
                let (a, b) = (a.min(0.75), b.min(0.75));
                [u + a / 32.0, v + b / 32.0, u + (a + 0.25) / 32.0, v + (b + 0.25) / 32.0]
            };
            let half = if p.tile == t::HEART || p.tile == t::ONPU { half * 2.0 } else { half };
            if tiny(p.pos, half) {
                continue;
            }
            push_sprite(&mut ents, p.pos, right, up, half, 0.0, col, rect, l);
        }
        prof::mark("scene");
        // Les faisceaux des phares tōrō allumes (BeaconRenderer) : une colonne de lumiere qui tourne lentement,
        // troncon par troncon de la couleur des parois shoji qu'elle traverse, jusqu'en haut du monde.
        let toros: Vec<[i32; 3]> = self.toros.values().flatten().copied().filter(|p| IVec3::from(*p).as_vec3().distance(self.pos) < 256.0).collect();
        for p in toros {
            if self.world.block(p[0], p[1], p[2]).1 & shared::toro::LIT == 0 {
                continue;
            }
            let sections = shared::toro::beam(|q| Some(self.world.block(q[0], q[1], q[2]).0), p, H as i32);
            for (k, (y0, rgb)) in sections.iter().enumerate() {
                let y1 = sections.get(k + 1).map_or(H as i32, |s| s.0);
                let col = [((rgb >> 16) & 255) as u8, ((rgb >> 8) & 255) as u8, (rgb & 255) as u8, 255];
                let (lo, hi) = (*y0 as f32, y1 as f32);
                let mid = Vec3::new(p[0] as f32 + 0.5, (lo + hi) * 0.5, p[2] as f32 + 0.5);
                push_box(&mut ents, mid, yaw_basis(self.clock * 0.6), Vec3::ZERO, Vec3::new(0.12, (hi - lo) * 0.5, 0.12), col, Tex::Flat, [0, 255, 0, 0]);
            }
        }
        // Les lucioles : un point jaune-vert qui luit de lui-meme, plus gros a mesure qu'il s'allume.
        for f in &self.fireflies {
            let glow = shared::kusa::firefly_glow(f.age / f.life);
            if glow > 0.02 {
                push_box(&mut ents, f.pos, yaw_basis(0.0), Vec3::ZERO, Vec3::splat(0.035 * glow), [214, 255, 110, 255], Tex::Flat, [0, 255, 0, 0]);
            }
        }
        // Les brumes de remede : des volutes de leur couleur qui montent doucement dans leur cercle.
        for c in self.clouds.values() {
            let col = [((c.color >> 16) & 255) as u8, ((c.color >> 8) & 255) as u8, (c.color & 255) as u8, 255];
            let n = (c.radius * c.radius * 6.0).clamp(6.0, 60.0) as usize;
            for k in 0..n {
                let a = k as f32 * 2.399 + c.age * 0.3;
                let r = c.radius * ((k as f32 * 0.618).fract()).sqrt();
                let rise = ((c.age * 0.6 + k as f32 * 0.37).fract()) * 0.8;
                let p = c.pos + Vec3::new(a.cos() * r, 0.1 + rise, a.sin() * r);
                push_box(&mut ents, p, yaw_basis(a), Vec3::ZERO, Vec3::splat(0.05 * (1.0 - rise)), col, Tex::Flat, [0, 200, 0, 0]);
            }
        }

        overlay.append(&mut kazari_back);
        // G21 : les ombres (EntityRenderer.renderShadow) : sous 16 blocs de la camera, plus pales avec la distance ;
        // elles s'effacent quand l'entite s'eleve (deux blocs a pleine force).
        if st.entity_shadows {
            if (self.cam != 0 || cam_ask.detached()) && !self.ext_cam_inside(&cam_ask) && !self.dead() && self.mode != shared::rules::SPECTATOR {
                player_shadows.push((self.pos, 0.5 * self.scale_of(self.me), 1.0));
            }
            for (at, radius, strength) in shadows.into_iter().chain(player_shadows) {
                let d2 = at.distance_squared(eye);
                if d2 >= 256.0 {
                    continue;
                }
                let power = (1.0 - d2 / 256.0) * strength;
                let (x, z) = (at.x.floor() as i32, at.z.floor() as i32);
                let Some(top) = (0..3).map(|k| at.y.floor() as i32 - k).find(|y| {
                    let (b, bm) = self.world.block(x, *y, z);
                    blocks::solid(b, bm)
                }) else {
                    continue;
                };
                let ground = top as f32 + 1.0;
                let alpha = ((power - (at.y - ground) / 2.0) * 0.5).clamp(0.0, 1.0);
                if alpha > 0.01 {
                    push_shadow(&mut overlay, Vec3::new(at.x, ground + 0.015, at.z), radius, alpha);
                }
            }
        }
        if self.chunk_borders {
            // Frontieres du chunk ou l'on se trouve : quatre aretes jaunes, et un cadre bleu tous les 16 blocs de haut.
            let (cx, cz) = (self.pos.x.div_euclid(16.0) * 16.0, self.pos.z.div_euclid(16.0) * 16.0);
            let mid = (self.pos.y / 16.0).floor() * 16.0 + 8.0;
            let light = [0, 0, 255, 0];
            for (dx, dz) in [(0.0, 0.0), (16.0, 0.0), (0.0, 16.0), (16.0, 16.0)] {
                push_box(&mut overlay, Vec3::new(cx + dx, mid, cz + dz), yaw_basis(0.0), Vec3::ZERO, Vec3::new(0.04, 40.0, 0.04), [255, 220, 60, 255], Tex::Flat, light);
            }
            for k in -2..=3 {
                let y = mid - 8.0 + k as f32 * 16.0;
                for (ox, oz, hx, hz) in [(8.0, 0.0, 8.0, 0.03), (8.0, 16.0, 8.0, 0.03), (0.0, 8.0, 0.03, 8.0), (16.0, 8.0, 0.03, 8.0)] {
                    push_box(&mut overlay, Vec3::new(cx + ox, y, cz + oz), yaw_basis(0.0), Vec3::ZERO, Vec3::new(hx, 0.03, hz), [90, 170, 255, 255], Tex::Flat, light);
                }
            }
        }
        if self.hitboxes && !self.reduced() {
            // G16 : F3 + B : la boite de chaque entite en blanc, la hauteur de ses yeux en rouge, son regard en bleu
            // (EntityRenderDispatcher.renderHitbox).
            let mut boxes: Vec<(Vec3, f32, f32, f32)> = Vec::new();
            for m in self.mobs.values() {
                let (hw, hh) = mk::size(m.espece());
                let k = if m.baby { 0.5 } else { 1.0 };
                boxes.push((m.shown, hw as f32 * k, hh as f32 * k, m.yaw));
            }
            for (rid, r) in self.others.iter() {
                let k = self.scale_of(*rid);
                boxes.push((r.shown, 0.3 * k, (if r.sneak { 1.5 } else { 1.8 }) * k, r.yaw));
            }
            for d in self.drops.values() {
                boxes.push((d.pos, 0.125, 0.25, f32::NAN));
            }
            for (p, hw, hh, yaw) in boxes {
                push_frame(&mut overlay, p + Vec3::Y * (hh / 2.0), Vec3::new(hw, hh / 2.0, hw), 0.01, [255, 255, 255, 255]);
                if yaw.is_finite() {
                    let eye_at = p + Vec3::Y * (hh * 0.85);
                    push_frame(&mut overlay, eye_at, Vec3::new(hw, 0.0, hw), 0.01, [255, 40, 40, 255]);
                    let look = Vec3::new(yaw.sin(), 0.0, yaw.cos());
                    push_box(&mut overlay, eye_at + look, yaw_basis(yaw), Vec3::ZERO, Vec3::new(0.01, 0.01, 1.0), [60, 90, 255, 255], Tex::Flat, [0, 0, 255, 0]);
                }
            }
        }
        // Sur la planete, pas de nuages : leur couche est plate.
        if st.clouds && shared::terre::jour(self.dim) && !shared::terre::planete(self.dim) && !shared::terre::globe(self.dim) && !self.underwater && !vol_clouds {
            self.keep_clouds(gfx, eye, fog_end.min(st.cloud_dist as f32 * 16.0), st.cloud_fast);
        } else if self.kept_clouds.take().is_some() {
            gfx.keep(gfx::Kept::Clouds, 0, &[], &[], 0.0);
        }
        if !self.border.untouched() {
            self.push_border(&mut overlay, fog_end);
        }
        if !self.underwater && !self.underlava {
            self.push_tempete(&mut overlay, day);
            self.push_aurore(&mut overlay, eye);
            self.push_mer(&mut overlay, eye);
            self.push_avalanches(&mut overlay);
        }
        if self.rain > 0.0 && shared::terre::jour(self.dim) && !self.underwater && !self.underlava {
            self.keep_weather(gfx, eye);
        } else if self.kept_weather.take().is_some() {
            gfx.keep(gfx::Kept::Weather, 0, &[], &[], 0.0);
        }
        if let Some((p, _)) = self.target.filter(|_| !self.hide_hud) {
            push_outline(&mut ents, p, st.outline);
            if let Some(frac) = self.dig_frac {
                // Fissures de plus en plus marquees sur le bloc vise.
                let stage = ((frac * 4.0) as shared::items::Id).min(3);
                let c = p.as_vec3() + Vec3::splat(0.5);
                push_box(&mut overlay, c, yaw_basis(0.0), Vec3::ZERO, Vec3::splat(0.503), [255; 4], Tex::Tile(t::CRACK0 + stage), [0, 0, 255, 0]);
            }
        }

        prof::mark("main");
        // Objet tenu en main, en bas a droite de l'ecran : il suit le coup de bras, s'abaisse quand on en
        // change ou que l'arme revient en garde, traine un peu derriere le regard.
        let vue_des_yeux = grabbed && self.cam == 0 && !cam_ask.detached() && !self.hide_hud && !self.dead() && self.mode != shared::rules::SPECTATOR && self.scope == 0.0;
        if vue_des_yeux && !self.mains_aux_brancards(&mut ents) {
            let pi = std::f32::consts::PI;
            let p = frozen_swing().unwrap_or(if self.swing > 0.0 { 1.0 - self.swing / SWING } else { 0.0 });
            let (g, f) = ((p.sqrt() * pi).sin(), (p * p * pi).sin());
            // Repere de la camera : droite, haut, arriere.
            let back = -dir;
            let cam = |v: Vec3| right * v.x + up * v.y + back * v.z;
            let uncam = |v: Vec3| Vec3::new(v.dot(right), v.dot(up), v.dot(back));
            // Le coup : la main part vers le centre, plonge, et l'objet bascule vers l'avant.
            let rot = glam::Mat3::from_rotation_y((45.0 - 20.0 * f).to_radians())
                * glam::Mat3::from_rotation_z((-20.0 * g).to_radians())
                * glam::Mat3::from_rotation_x((-80.0 * g).to_radians())
                * glam::Mat3::from_rotation_y((-45.0f32).to_radians());
            let spin = |v: Vec3| cam(rot * uncam(v));
            let bobx = self.bob.sin() * 0.012 * sway;
            let boby = (self.bob * 2.0).sin().abs() * 0.012 * sway;
            let draw = if self.draw_t > 0.0 { items::draw_power(self.draw_t as f64) as f32 } else { 0.0 };
            let shake = if draw > 0.9 { (self.clock * 45.0).sin() * 0.004 } else { 0.0 };
            // Le geste (garde, corde tendue) est celui de la main qui sert le clic droit.
            let (guard_r, draw_r, guard_l, draw_l) = if self.use_off { (0.0, 0.0, self.guard_k, draw) } else { (self.guard_k, draw, 0.0, 0.0) };
            let (turn_x, turn_y) = ((self.yaw - self.lag_yaw).clamp(-0.6, 0.6) * 0.07, (self.pitch - self.lag_pitch).clamp(-0.6, 0.6) * 0.07);
            let offset = Vec3::new(
                0.36 + bobx - 0.26 * g - 0.16 * guard_r - 0.1 * draw_r + turn_x,
                -0.3 - boby + 0.13 * (p.sqrt() * 2.0 * pi).sin() - 0.36 * (1.0 - self.equip) + 0.08 * guard_r + 0.03 * draw_r + shake - turn_y,
                -0.52 - 0.13 * (p * pi).sin() + 0.08 * draw,
            );
            let origin = eye + cam(offset);
            let l = self.light_at(eye);
            // Legerement tourne vers l'interieur pour donner du volume.
            let (r2, f2) = ((right + dir * 0.45).normalize(), (dir - right * 0.45).normalize());
            // L'ezu dessine tenu en main : sa carte, deja peinte (sinon l'objet, le temps qu'elle le soit).
            let held_map = self.inv.get(self.sel).copied().flatten().filter(|st| self.shown_held == Some(st.id)).and_then(|st| match st.id {
                items::EZU if st.art & shared::ezu::GROW == 0 => Some(st.art as u32),
                // L'atlas s'ouvre a la page d'ou l'on est.
                shared::apport::ATLAS => self.page_atlas,
                _ => None,
            }).and_then(|id| ezu::rect(id).map(|r| (id, r)));
            let parure = |id: shared::items::Id| self.inv.get(self.sel).copied().flatten().filter(|st| st.id == id).map_or(0, |st| st.art);
            match self.shown_held {
                // Ce qui est sur l'epaule, ou sur la tete, se voit la ou il est.
                Some(id) if au_sol::mesure(shapes, id, parure(id)).is_some_and(|m| matches!(m.port, au_sol::Port::Epaule | au_sol::Port::Tete)) && push_a_bras_le_corps(&mut ents, au_sol::Fonds { shapes, corps: models, betes: &self.betes }, (id, parure(id)), self.pos, self.yaw, l) => {}
                Some(_) if held_map.is_some() => {
                    // Comme ItemInHandRenderer.renderTwoHandedMap : la main gauche libre, on la tient des deux mains,
                    // au milieu ; elle se couche quand on regarde devant soi, se dresse face a soi quand on baisse
                    // les yeux. Sinon, plus petite, a droite.
                    let (mid, rect) = held_map.unwrap_or_default();
                    let down = (-self.pitch).to_degrees();
                    let tilt = (1.0 - down / 45.0 + 0.1).clamp(0.0, 1.0);
                    let k = -(tilt * pi).cos() * 0.5 + 0.5;
                    let a = (85.0 * k).to_radians();
                    let (mu, mn) = (up * a.cos() + dir * a.sin(), back * a.cos() + up * a.sin());
                    let md = -mu;
                    let lift = 0.1 * (p * pi).sin();
                    let (half, at) = if self.offhand.is_none() {
                        (0.38, eye + up * (0.04 - 0.5 * k - 1.2 * (1.0 - self.equip) - boby + lift) + dir * 0.72 + right * bobx)
                    } else {
                        (0.2, eye + right * (0.34 + bobx) + up * (-0.2 - 0.3 * k - 0.36 * (1.0 - self.equip) - boby + lift) + dir * 0.6)
                    };
                    let basis = [right, mn, md];
                    push_box(&mut ents, at - mn * 0.004, basis, Vec3::ZERO, Vec3::new(half * 1.07, 0.002, half * 1.07), [190, 160, 112, 255], Tex::Flat, l);
                    let faces = [rect; 6];
                    push_box(&mut ents, at, basis, Vec3::ZERO, Vec3::new(half, 0.001, half), [255; 4], Tex::Faces(&faces), l);
                    // Les marques : la fleche de chacun de ceux qui portent la carte, un rond au bord pour qui en
                    // sort.
                    push_map_marks(&mut ents, mid, at, right, mn, md, half, l, false);
                }
                Some(id) => match items3d::forme_de(shapes, id, self.inv.get(self.sel).copied().flatten().filter(|st| st.id == id).map_or(0, |st| st.art)) {
                    Some(parts) => {
                        // Un vrai modele se tient comme il se doit : l'outil dresse, l'objet pose dans la paume.
                        let pose = itemdefs::pose(id);
                        let (hand, size, lift) = match pose {
                            _ if blocks::is_block_item(id) => (glam::Mat3::IDENTITY, 0.3, 0.0),
                            // Le hoko en charge pointe droit devant, tenu bas.
                            _ if self.charging && items::hoko(id).is_some() => (glam::Mat3::from_rotation_x(std::f32::consts::FRAC_PI_2), 0.5, -0.06),
                            _ if items::hoko(id).is_some() => (pose.hand(), 0.46, 0.14),
                            // Un outil est long : on le remonte pour que la poignee reste a l'ecran.
                            items3d::Pose::Tool => (pose.hand(), 0.38, 0.11),
                            _ if postes::chose::longue(&shared::items::Stack::new(id, 1)) => outil_de_dessin(id),
                            // Une pomme n'est pas un melon : chaque chose a sa taille, tant qu'elle laisse voir devant soi.
                            _ => (pose.hand(), au_sol::echelle(shapes, id, parure(id)).map_or(0.3, |s| s.clamp(0.09, 0.34)), 0.03),
                        };
                        let origin = origin + up * lift;
                        let b = [r2, up, f2];
                        let turn = |v: Vec3| spin(b[0] * v.x + b[1] * v.y + b[2] * v.z);
                        let axes = [turn(hand.x_axis), turn(hand.y_axis), turn(hand.z_axis)];
                        push_item(&mut ents, &parts, origin, axes, size, l);
                        // Le hōi-ban, la boussole des ames, le wadokei : leur aiguille, sur la face du boitier.
                        let held_st = self.inv.get(self.sel).copied().flatten().filter(|st| st.id == id);
                        if let Some(a) = held_st.and_then(|st| self.dials().needle(&st)) {
                            // L'avant du modele tenu est son -z : l'aiguille y pointe quand la cible est droit devant.
                            let n = -(axes[0] * a.sin() + axes[2] * a.cos());
                            let q = axes[0] * a.cos() - axes[2] * a.sin();
                            let top = axes[1] * ((2.5 - 8.0) / 16.0 * size);
                            let (tip, tail) = match id {
                                items::TAMASHII_HOIBAN => ([112, 240, 224, 255], [42, 106, 112, 255]),
                                shared::apport::BOUSSOLE_RIVES => ([176, 36, 56, 255], [42, 78, 154, 255]),
                                items::WADOKEI => ([224, 176, 64, 255], [224, 176, 64, 255]),
                                _ => ([208, 48, 48, 255], [232, 232, 236, 255]),
                            };
                            let (front, back) = if id == items::WADOKEI { (4.6, 0.8) } else { (4.4, 3.2) };
                            for (len, dir, color) in [(front, 1.0, tip), (back, -1.0, tail)] {
                                let half = Vec3::new(0.5, 0.25, len / 2.0) / 16.0 * size;
                                push_box(&mut ents, origin + top + n * (dir * len / 2.0 / 16.0 * size), [q, axes[1], n], Vec3::ZERO, half, color, Tex::Flat, l);
                            }
                        }
                        // Le dokyu bande montre son trait (fleche ou fusee), couche le long de la crosse.
                        let loaded = self.inv.get(self.sel).copied().flatten().filter(|st| st.id == id).and_then(|st| items::dokyu_loaded(&st));
                        let bolt_id = if loaded.as_ref().is_some_and(|(b, _)| b.id == items::HANABI) { items::HANABI } else { items::ARROW };
                        if let Some(bolt) = shapes.get(&bolt_id).filter(|_| loaded.is_some()) {
                            push_item(&mut ents, bolt, origin + axes[2] * size * 0.09, axes, size * 0.85, l);
                        }
                        // Une banniere tenue montre ses motifs (ceux de la case choisie, si c'est bien elle qu'on voit).
                        let art = self.inv.get(self.sel).copied().flatten().filter(|st| st.id == id).map_or(0, |st| st.art);
                        nobori::push_item_cloth(&mut ents, origin, axes, size, id, art, l);
                    }
                    None => push_box(&mut ents, origin, [spin(r2), spin(up), spin(f2)], Vec3::ZERO, Vec3::splat(0.1), [255; 4], Tex::Tile(items::icon(id)), l),
                },
                None if self.offhand.is_some() => {}
                None => {
                    // Main vide : on voit son bras, tel que son skin le dessine (les deux couches).
                    let base = glam::Mat3::from_rotation_y(0.4) * glam::Mat3::from_rotation_x(0.6);
                    let axes = [cam(rot * base.x_axis), cam(rot * base.y_axis), cam(rot * base.z_axis)];
                    let at = origin - up * 0.1 + right * 0.06;
                    // Le bras est une boite haute : son epaule vient vers nous, sa main pointe devant, le dos de la main en haut.
                    let arm = [-axes[0], axes[2], axes[1]];
                    for (over, grow) in [(false, 0.0), (true, 0.006)] {
                        push_box(&mut ents, at, arm, Vec3::ZERO, Vec3::new(0.055 + grow, 0.2 + grow, 0.055 + grow), [255; 4], Tex::Faces(&skin::arm_rects(skin::OWN, over)), l);
                    }
                }
            }
            // La main gauche, en bas a gauche de l'ecran, tournee vers l'interieur elle aussi.
            if let Some(st) = self.offhand {
                let offset = Vec3::new(
                    -0.36 - bobx + 0.16 * guard_l + 0.1 * draw_l + turn_x,
                    -0.3 - boby - 0.36 * (1.0 - self.equip) + 0.08 * guard_l + 0.03 * draw_l - turn_y,
                    -0.52 + 0.08 * draw_l,
                );
                let origin = eye + cam(offset);
                let l = self.light_at(eye);
                let (r2, f2) = ((right - dir * 0.45).normalize(), (dir + right * 0.45).normalize());
                match items3d::forme_de(shapes, st.id, st.art) {
                    Some(parts) => {
                        let pose = itemdefs::pose(st.id);
                        let (hand, size, lift) = match pose {
                            _ if blocks::is_block_item(st.id) => (glam::Mat3::IDENTITY, 0.3, 0.0),
                            items3d::Pose::Tool => (pose.hand(), 0.38, 0.11),
                            _ if postes::chose::longue(&st) => outil_de_dessin(st.id),
                            _ => (pose.hand(), au_sol::echelle(shapes, st.id, st.art).map_or(0.3, |s| s.clamp(0.09, 0.34)), 0.03),
                        };
                        let b = [r2, up, f2];
                        let turn = |v: Vec3| b[0] * v.x + b[1] * v.y + b[2] * v.z;
                        let axes = [turn(hand.x_axis), turn(hand.y_axis), turn(hand.z_axis)];
                        push_item(&mut ents, &parts, origin + up * lift, axes, size, l);
                        nobori::push_item_cloth(&mut ents, origin + up * lift, axes, size, st.id, st.art, l);
                    }
                    None => push_box(&mut ents, origin, [r2, up, f2], Vec3::ZERO, Vec3::splat(0.1), [255; 4], Tex::Tile(items::icon(st.id)), l),
                }
            }
        }

        prof::mark("noms");
        // Pseudos : la tete de chaque joueur projetee a l'ecran.
        self.labels.clear();
        let vp = proj * view;
        // C13 : ou les extensions placent a l'ecran un point du monde.
        self.ext.borrow().io.cam.set(Some(ext_monde::Cam { vp, eye, w, h }));
        for (rid, r) in self.others.iter() {
            let head = r.shown + Vec3::Y * 2.25;
            // G22 : son nom se lit jusqu'a sa distance de nom (64 blocs sans ecart), la ligne du dessous jusqu'a 10.
            let tag = self.attr(false, *rid, shared::zokusei::NAME_TAG_DISTANCE, 64.0) as f32;
            let below_k = self.attr(false, *rid, shared::zokusei::BELOW_NAME_DISTANCE, 10.0) as f32;
            if r.target == Vec3::ZERO || r.shown.distance(self.pos) < 0.7 || head.distance(eye) > tag {
                continue;
            }
            let near = head.distance(eye) < below_k;
            let clip = vp * head.extend(1.0);
            if clip.w > 0.1 {
                let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
                // G12 : le nom que donne son equipe (vide : cache), et la ligne du tableau sous son nom.
                let (shown, below) = self.decor.get(&r.name).map(|d| (d.1.clone(), d.2.clone())).unwrap_or_else(|| (r.name.clone(), String::new()));
                let (x, y) = ((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h);
                if !shown.is_empty() {
                    self.labels.push((x, y, shown, r.platform));
                    if !below.is_empty() && near {
                        self.labels.push((x, y + 11.0 * (h / 360.0).max(1.0).floor(), below, u8::MAX));
                    }
                }
            }
        }
        // G19 : la description du wara-ningyo, sous son nom (« Wara-ningyō » sans description propre).
        for (id, m) in self.mobs.iter().filter(|(_, m)| m.kind == mk::WARA_NINGYO) {
            let d = self.kazari.get(id);
            if d.is_some_and(|d| d.hide_description) || m.shown.distance_squared(self.pos) > 32.0 * 32.0 {
                continue;
            }
            let text = d.and_then(|d| d.description.clone()).unwrap_or_else(|| shared::kyojin::DESCRIPTION.to_string());
            let clip = vp * (m.shown + Vec3::Y * 2.05).extend(1.0);
            if clip.w > 0.1 && !text.is_empty() {
                let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
                self.labels.push(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, text, u8::MAX));
            }
        }
        // G7 : la creature nommee que l'on vise montre son nom au-dessus d'elle (shouldShowName).
        if let Some((m, name)) = self.aimed_mob.and_then(|id| Some((self.mobs.get(&id)?, self.mob_names.get(&id)?))) {
            let tall = mk::size(m.espece()).1 as f32 * if m.baby { mk::baby_k(m.kind) } else { 1.0 };
            let clip = vp * (m.shown + Vec3::Y * (tall + 0.5)).extend(1.0);
            let tag = self.attr(true, self.aimed_mob.unwrap_or(0), shared::zokusei::NAME_TAG_DISTANCE, 64.0) as f32;
            if clip.w > 0.1 && m.shown.distance(eye) < tag {
                let (nx, ny) = (clip.x / clip.w, clip.y / clip.w);
                self.labels.push(((nx * 0.5 + 0.5) * w, (0.5 - ny * 0.5) * h, name.clone(), u8::MAX));
            }
        }

        prof::mark("interface");
        let mut ui = Ui::new(w, h);
        ui.dials = Some(self.dials());
        // G49 : les peaux que montrent les icones des tetes de joueur a profil.
        let mut profiles: HashMap<u64, usize> = self.others.values().map(|r| (shared::dokuro::profile_key(&r.name), r.slot)).collect();
        profiles.insert(shared::dokuro::profile_key(&self.my_name), skin::OWN);
        skin::set_profiles(profiles);
        self.draw_ui(&mut ui, inp, grabbed && active, &gfx.backend, gfx.meshes.len(), s);
        self.ext_world_draw(&mut overlay, &mut through);
        let here = self.abs(self.pos);
        if let Some(m) = self.mods.as_mut() {
            if let Some((name, done, total, part)) = m.progress() {
                // Avant d'entrer : les mods du serveur arrivent, on dit ou l'on en est.
                let line = format!("Téléchargement des mods du serveur : {name} ({}/{total}, {:.0} %)", done + 1, part * 100.0);
                let (bw, y) = (220.0 * s, (h * 0.5).floor());
                ui.text(((w - Ui::text_width(&line, s)) / 2.0).floor(), y - 14.0 * s, s, &line, [1.0; 4]);
                ui.rect(((w - bw) / 2.0).floor(), y, bw, 4.0 * s, [0.05, 0.06, 0.12, 1.0]);
                ui.rect(((w - bw) / 2.0).floor(), y, (bw * (done as f32 + part) / total.max(1) as f32).floor(), 4.0 * s, [0.85, 0.65, 0.16, 1.0]);
            }
            if m.ready && self.joined {
                let screen = m.screen_open();
                if active && !self.chat.open && self.sign_edit.is_none() && self.book.is_none() && self.hinagata.is_none() && self.meirei.is_none() && self.kumiki.is_none() && self.kensa.is_none() && self.shiken.is_none() && !self.bureau.ouvert && (grabbed || screen) {
                    for k in inp.pressed.iter().filter(|k| **k != KeyCode::Escape) {
                        m.key(&format!("{k:?}"));
                    }
                }
                // Fenetre de mod ouverte : la souris et le texte tape lui reviennent.
                let click = if inp.lmb_click { Some(0) } else if inp.rmb_click { Some(1) } else { None };
                m.pointer((inp.mouse.0 / s, inp.mouse.1 / s), click.filter(|_| screen && active), if screen { &inp.text } else { "" });
                let (out, lines) = m.frame(&mut ui, s, here);
                for msg in out {
                    self.net.send(msg);
                }
                for line in lines {
                    self.chat.push(line, shared::proto::chat::INFO);
                }
            }
        }
        prof::mark("extensions");
        // Les extensions installees dessinent par-dessus le jeu (pas quand l'interface est masquee par F1).
        if !(self.hide_hud && (grabbed || self.relecture.is_some())) {
            // Les touches en jeu, dans un ecran du jeu (sauf quand on y ecrit) ou dans la fenetre d'une extension.
            let ext_screen = self.ext_screen_open();
            let keyboard = grabbed || ext_screen || (self.window != WindowKind::None && !self.window_typing());
            let keys: Vec<String> = if active && keyboard && !self.typing() { inp.pressed.iter().filter(|k| **k != KeyCode::Escape).map(|k| format!("{k:?}")).collect() } else { Vec::new() };
            let pointer = extensions::Pointer {
                mouse: inp.mouse,
                held: [inp.lmb, inp.rmb],
                click: if !active || !ext_screen { None } else if inp.lmb_click { Some(0) } else if inp.rmb_click { Some(1) } else { None },
                wheel: if active && ext_screen { inp.scroll } else { 0.0 },
                text: if active && ext_screen { inp.text.clone() } else { String::new() },
                down: if active && keyboard && !self.typing() { inp.keys.iter().chain(inp.pressed.iter()).map(|k| format!("{k:?}")).collect::<std::collections::BTreeSet<_>>().into_iter().collect() } else { Vec::new() },
                game_wheel: if active && (grabbed || (self.window != WindowKind::None && !ext_screen)) { inp.scroll } else { 0.0 },
                in_game: active && grabbed && self.window == WindowKind::None && !ext_screen && !self.chat.open,
            };
            self.run_extensions(&keys, &pointer);
            self.ext_local_hits();
        }
        prof::mark("scene");
        // G21 : la vue panoramique de cette image sera photographiee ; apres la sixieme, l'interface revient.
        if let Some((k, folder, hud)) = self.panorama.take() {
            self.pano_shot = Some(std::path::PathBuf::from(format!("{folder}/panorama_{k}.png")));
            if k < 5 {
                self.panorama = Some((k + 1, folder, hud));
            } else {
                self.hide_hud = hud;
                // G109 : comme Minecraft, « Capture d'écran enregistrée » et le dossier, qui se clique pour l'ouvrir.
                let name = folder.rsplit('/').next().unwrap_or(&folder).to_string();
                self.debug_say(&format!("Capture d'écran enregistrée : {}", shared::texte::event(shared::texte::EV_FILE, &folder, &format!("§n{name}§r"))));
            }
        }
        // De la plus loin a la plus proche.
        fumees.sort_unstable_by(|a, b| b.0.total_cmp(&a.0));
        overlay.extend(fumees.iter().flat_map(|f| f.1));
        let fumees = fumees.len() as u32 * 6;
        FrameOut { u, fx, clear: horizon, eye, dir, ents, overlay, fumees, masques, glow, through, ui, tan_half: if pano.is_some() { 1.0 } else { (self.fov.to_radians() / 2.0).tan() }, pause }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Screen {
    Title,
    /// Les parties en ligne.
    Multi,
    Settings,
    Game,
    Pause,
    PauseSettings,
    /// Le carnet du pelerin (les statistiques), ouvert depuis la pause.
    Stats,
    /// L'encyclopedie de la Terre (touche J, la pause, ou la carte).
    Encyclopedie,
    /// L'emaki des exploits (touche L, ou depuis la pause).
    Emaki,
    /// Les reglages de la partie a creer : la roue dentee de l'ecran Jouer, a cote du « + ».
    Reglages,
    /// C18 : la galerie des captures (`shashin`), depuis l'ecran titre ou la pause.
    Captures,
    /// Vague 6 : les parties enregistrees, a revoir.
    Relectures,
    /// La carte du monde, pour choisir un lieu de la Terre (lot J4, voir `carte`).
    Carte,
    /// La carte de ce que l'on a parcouru (touche M, voir `minimap`).
    Plan,
}

/// Le programme autour de la partie : menus, parametres, ressources.
/// n° 70 de l'audit Horizon : la resolution dynamique. Chaque seconde, le temps moyen de travail d'une image (sans
/// l'attente de la limite) est compare a celui que demande le nombre d'images vise : trop lent, la scene perd 5 % de
/// resolution (jusqu'a la moitie) ; bien plus rapide, elle les reprend.
struct DynRes {
    scale: f32,
    sum: f32,
    n: u32,
}

impl Default for DynRes {
    fn default() -> DynRes {
        DynRes { scale: 1.0, sum: 0.0, n: 0 }
    }
}

impl DynRes {
    fn frame(&mut self, work: f32, fps: u32) {
        self.sum += work;
        self.n += 1;
        if self.sum < 1.0 {
            return;
        }
        let (avg, want) = (self.sum / self.n as f32, 1.0 / fps.max(1) as f32);
        (self.sum, self.n) = (0.0, 0);
        if avg > want * 0.95 {
            self.scale = (self.scale - 0.05).max(0.5);
        } else if avg < want * 0.7 {
            self.scale = (self.scale + 0.05).min(1.0);
        }
    }
}

pub struct Shell {
    pub settings: Settings,
    /// Parametres deja appliques a la fenetre et au rendu.
    applied: Settings,
    /// n° 70 : la resolution dynamique.
    dyn_res: DynRes,
    pub screen: Screen,
    pub game: Option<App>,
    local: Option<Local>,
    /// Compte remis par le launcher ; sans lui, on joue hors ligne sous le pseudo des parametres.
    pub account: Option<account::Account>,
    pub error: Option<String>,
    /// Message affiche dans les parametres (export, rechargement).
    pub status: Option<String>,
    /// Champ de saisie actif : 1 = adresse, 2 = pseudo.
    pub field: u8,
    /// L'ecran des statistiques : l'onglet (general, objets, creatures).
    pub stats_tab: u8,
    /// C18 : la galerie des captures ouverte ; la capture en tres haute definition demandee (F2), prise a l'image
    /// suivante, et l'etat de F1 a remettre apres une capture sans interface.
    pub galerie: Option<shashin::Galerie>,
    pub carte: Option<carte::Carte>,
    /// L'encyclopedie, gardee fermee pour la rouvrir ou on l'avait laissee.
    pub encyclopedie: Option<encyclopedie::Encyclopedie>,
    /// La plus grande texture de la carte et son plus grand tampon (`Gfx::limits`), pour la taille des captures.
    pub shot_limits: (u32, u64),
    shot_wait: Option<std::path::PathBuf>,
    shot_hud: Option<bool>,
    /// L'emaki : le rouleau ouvert, son decalage (glisse a la souris) et le point d'ou l'on tire.
    pub emaki_tab: u8,
    pub emaki_pan: (f32, f32),
    pub emaki_drag: Option<(f32, f32)>,
    /// Les parametres : la rubrique ouverte, le mot cherche. La liste a l'ecran (des reglages ou autre chose) : ou elle en est, et la
    /// glissiere que tient la souris ; celle des modes ou des rubriques, a gauche, a son propre defilement.
    pub rubrique: parametres::Page,
    pub reglage_cherche: String,
    pub reglage_defile: parametres::Defile,
    pub reglage_tenu: Option<String>,
    pub defile_modes: parametres::Defile,
    /// La derniere partie jouee (le rang de son mode, sa sauvegarde), cherchee une fois.
    pub derniere: Option<Option<(usize, saves::Saved)>>,
    /// L'action dont on attend la nouvelle touche.
    pub rebinding: Option<usize>,
    /// Vague 6 : la touche d'extension attendue, le modificateur enfonce seul pendant qu'on choisit (il compte s'il est lache sans
    /// autre touche).
    pub rebinding_ext: Option<(String, String)>,
    pub rebind_mod: Option<KeyCode>,
    /// L'action dont on attend le nouveau bouton de la manette.
    pub pad_rebinding: Option<usize>,
    /// La page des mods, quand elle est ouverte.
    pub library: Option<library::Library>,
    /// Parametres -> Extensions, quand la page est ouverte.
    pub ext_page: Option<extensions::Page>,
    /// Les packs de ressources, quand la page est ouverte.
    pub packs_page: Option<packs::Page>,
    /// L'editeur de skin, quand il est ouvert.
    pub skin: Option<skin::Editor>,
    /// Les commandes tactiles (telephone, tablette).
    pub touch: touch::Touch,
    pub osk: osk::Osk,
    pub pad: pad::Pad,
    /// La liste des parties sauvegardees est ouverte (ecran Jouer), et celle qu'on s'apprete a supprimer.
    pub saves_open: bool,
    pub doomed: Option<String>,
    /// La partie sauvegardee que l'on renomme, et le nom tape.
    pub renaming: Option<(String, String)>,
    /// La bibliotheque de skins, quand son onglet est ouvert.
    pub shelf: Option<skinlib::Shelf>,
    /// L'annuaire des parties en ligne, quand l'ecran Multijoueur est ouvert.
    pub browser: Option<browser::Browser>,
    /// Les amis du joueur ; leur barre s'ouvre sur tous les ecrans.
    pub friends: friends::Friends,
    /// Modes de jeu que l'on peut heberger, et la partie que l'on prepare.
    pub modes: Vec<modes::Mode>,
    pub host: HostForm,
    /// La page des reglages de la partie, quand elle est ouverte (`Screen::Reglages`).
    pub reglages: Option<ReglagesPage>,
    /// Vague 6 : l'ecran « Relectures », quand il est ouvert.
    pub relectures: Option<relecture::Liste>,
    /// La partie que l'on heberge : qui peut la voir (comme `HostForm::visibility`), et le nom de son mode.
    pub party: Option<(u8, String)>,
    /// G97 : la partie solo est ouverte au reseau local ; ce que l'ecran d'ouverture propose (commandes, port).
    /// Monde d'une partie sans lendemain (UHC, Bed Wars...), efface quand elle s'arrete.
    party_dir: Option<PathBuf>,
    /// Micro ouvert pour le chat vocal, erreur d'ouverture s'il y en a eu une, et test « s'entendre ».
    pub mic: Option<mic::Mic>,
    pub mic_error: Option<String>,
    pub mic_echo: bool,
    pub t: f32,
    models: Vec<Model>,
    /// Les skins presents dans l'atlas, par case, et celles qu'il faut y recrire.
    pub skins: Vec<Option<Vec<u8>>>,
    pub skin_dirty: Vec<usize>,
    /// Modeles 3D des objets.
    shapes: items3d::Shapes,
    atlas: atlas::Img,
    /// Graine saisie (chiffres ou texte) ; vide = au hasard. Ne sert qu'a la creation d'un monde.
    pub seed_text: String,
    /// Regles choisies pour un nouveau monde : mode (4 = extreme), difficulte, triche.
    pub new_mode: u8,
    pub new_difficulty: u8,
    pub new_cheats: bool,
    pub world: String,
    quit: bool,
    /// Mode vitrine (EPICUBE_DEMO) : le jeu s'affiche comme en partie, sans capturer la souris
    /// ni se mettre en pause quand la fenetre perd le focus.
    showcase: bool,
    /// De combien la Terre du titre a tourne (degres), et si son image est dans la page des images.
    tour: f32,
    terre_posee: bool,
}

/// La partie que l'on s'apprete a heberger.
pub struct HostForm {
    /// Rang du mode de jeu choisi dans `Shell::modes`.
    pub pick: usize,
    /// 0 : publique, tout le monde la voit et y entre ; 1 : privee, reservee aux amis.
    pub visibility: u8,
    /// Monde, pour les modes qui le gardent d'une partie a l'autre. Le reste (graine, type de monde, places,
    /// regles…) est dans les reglages du mode (`reglages::Reglages`, la roue dentee de l'ecran Jouer).
    pub world: String,
}

/// La page « Reglages de la partie » ouverte : le mode, ses reglages, la rubrique, le defilement, la recherche, et
/// la rangee dont on tape le texte (avec ce texte).
pub struct ReglagesPage {
    pub mode: usize,
    pub r: reglages::Reglages,
    /// Les mods du mode (lus une fois, a l'ouverture) et les rubriques de la page.
    pub packs: Vec<shared::mods::Pack>,
    pub cats: Vec<String>,
    pub cat: usize,
    pub scroll: usize,
    pub query: String,
    pub edit: Option<(reglages::Key, String)>,
}

/// Construit textures et modeles, puis applique le dossier de ressources s'il existe.
/// Les ressources du jeu telles qu'on les voit : le dessin du jeu, les packs allumes, le dossier `assets`, puis la
/// resolution choisie des textures des blocs (`texres`).
fn build_assets() -> (atlas::Img, Vec<Model>, items3d::Shapes, Vec<String>) {
    let mut out = build_raw();
    // Le relief se lit sur l'atlas a la resolution du dessin (les empreintes des blocs dessines par formules).
    texres::make_relief(&out.0);
    texres::apply(&mut out.0);
    out
}

/// Les memes, a la resolution du dessin (pour les exporter).
pub(crate) fn build_raw() -> (atlas::Img, Vec<Model>, items3d::Shapes, Vec<String>) {
    let mut img = atlas::build();
    let mut models = models::build(&mut img);
    texres::clear_hd();
    let mut log = packs::apply(&mut img, &mut models);
    log.extend(assets::load(Path::new(assets::DIR), &mut img, &mut models));
    // Les objets : leurs modeles integres, puis les fichiers Blockbench s'il y en a ; les icones en decoulent.
    let mut shapes = items3d::build(&mut img);
    log.extend(items3d::load(Path::new(assets::DIR), &mut img, &mut shapes));
    items3d::icons(&mut img, &shapes);
    nobori::set_shield_icon(&shapes);
    // Les cartes ezu : la couleur de chaque bloc, tiree de sa texture.
    ezu::set_palette(&img);
    // Les ema d'invocation : les couleurs de leur creature, tirees de son modele.
    ema::set_colors(&img, &models);
    // Le joueur a l'apparence de son skin.
    models[models::PLAYER] = skin::model(skin::OWN);
    (img, models, shapes, log)
}

impl Shell {
    /// Ferme l'editeur de skin : ce qui n'a pas ete enregistre est oublie.
    pub fn close_skin(&mut self) {
        self.shelf = None;
        if let Some(ed) = self.skin.take() {
            self.skins[skin::OWN] = Some(ed.saved().to_vec());
            self.skin_dirty.push(skin::OWN);
        }
    }

    /// Le skin vient d'etre enregistre : en partie, les autres joueurs le recoivent.
    pub fn skin_saved(&mut self) {
        if let (Some(g), Some(px)) = (self.game.as_mut(), self.skins[skin::OWN].as_ref()) {
            if g.joined {
                g.net.send(ClientMsg::Skin { data: skin::encode(px) });
            }
        }
    }

    pub fn is_local(&self) -> bool {
        self.local.is_some()
    }

    fn connect(&mut self, addr: &str) {
        demarrage::note("connexion");
        match Net::connect(addr) {
            Ok(net) => {
                let st = &self.settings;
                let name = self.account.as_ref().map_or(st.name.clone(), |a| a.name.clone());
                let token = self.account.as_ref().map(|a| a.token.clone());
                // Vague 6 : la partie s'enregistre des avant l'accueil du serveur (la relecture commence au meme point).
                let rec = if st.record {
                    let lieu = if self.local.is_some() { "Partie locale".to_string() } else { addr.to_string() };
                    match relecture::Enregistrement::commencer(&net.rec, &name, &lieu, skin::encode(&skin::load())) {
                        Ok(r) => Some(r),
                        Err(e) => {
                            eprintln!("Relecture : enregistrement impossible : {e}");
                            None
                        }
                    }
                } else {
                    None
                };
                net.send(ClientMsg::Hello { version: PROTOCOL_VERSION, name: name.clone(), view: st.view as u8, account: token, platform: shared::proto::platform::here() });
                let mut game = App::new(net, st);
                game.rec = rec;
                game.my_name = name;
                game.session = self.account.as_ref().map(|a| a.secret);
                game.bureau.commun.jeton = self.account.as_ref().filter(|a| !a.expired).map(|a| a.token.clone());
                game.signer = self.account.as_ref().filter(|a| !a.expired).map(|a| (a.secret, a.id));
                game.address = shared::account::normal_address(addr);
                game.place = format!("serveur-{}", game.address);
                self.game = Some(game);
                self.screen = Screen::Game;
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!("Connexion a {addr} impossible : {e}"));
                self.stop_local();
            }
        }
    }

    /// Chat vocal : ouvre le micro si le joueur l'a demande, regle sa porte et envoie ce qu'il capte.
    fn voice_frame(&mut self, inp: &Input) {
        let mode = self.settings.mic;
        if mode == 0 {
            // Micro coupe : on le rend au systeme.
            self.mic = None;
            self.mic_error = None;
        } else if self.mic.is_none() && self.mic_error.is_none() {
            match mic::Mic::open() {
                Ok(m) => {
                    println!("Micro : {}", m.device);
                    self.mic = Some(m);
                }
                Err(e) => {
                    eprintln!("Micro : {e}");
                    self.mic_error = Some(e);
                }
            }
        }
        let Some(mic) = &self.mic else {
            if let Some(g) = self.game.as_mut() {
                g.mic_live = false;
            }
            return;
        };
        // On ne parle qu'en jeu, hors saisie du chat ; la touche V ouvre la porte en mode « appuyer pour parler ».
        let playing = self.screen == Screen::Game && self.game.as_ref().is_some_and(|g| g.joined && !g.typing());
        // La porte : la touche V en mode « appuyer pour parler », toujours ouverte en mode permanent.
        // Pendant le test « s'entendre », elle s'ouvre aussi depuis les menus.
        let here = playing || self.mic_echo;
        let held = here && ((mode == 1 && inp.down(self.settings.controls.key(controls::Act::Voice))) || mode == 3);
        mic.set(held, mode == 2 && here, self.settings.mic_gate);
        let frames = mic.frames();
        let live = mic.talking() && (playing || self.mic_echo);
        for data in frames {
            if self.mic_echo {
                // Test : on s'entend soi-meme, sans rien envoyer.
                audio::voice_feed(u32::MAX, &shared::voice::decode(&data));
                audio::voice_place(u32::MAX, None);
            } else if playing {
                if let Some(g) = self.game.as_mut() {
                    g.net.send(ClientMsg::Voice { data });
                }
            }
        }
        if let Some(g) = self.game.as_mut() {
            g.mic_live = live && !self.mic_echo;
        }
    }

    fn start_solo(&mut self) {
        if self.world.trim().is_empty() {
            self.world = "monde".to_string();
        }
        let dir = PathBuf::from("saves").join(&self.world);
        // Un monde neuf prend la graine saisie (ou une au hasard) et la note dans son dossier ;
        // un monde existant garde la sienne, quoi qu'on ait saisi.
        let note = dir.join("graine.txt");
        let label = if dir.join("monde.bin").exists() || note.exists() {
            std::fs::read_to_string(&note).ok().map(|t| t.trim().to_string())
        } else {
            let n = shared::seed::parse(&self.seed_text).unwrap_or_else(shared::seed::random);
            let _ = std::fs::create_dir_all(&dir);
            let _ = std::fs::write(&note, n.to_string());
            // Les regles choisies a la creation accompagnent le monde.
            let rules = shared::rules::Rules { mode: self.new_mode.min(3), difficulty: self.new_difficulty, fly: false, hardcore: self.new_mode == 4, cheats: self.new_cheats, locked: false }.checked();
            let _ = std::fs::write(dir.join("regles.txt"), rules.to_text());
            Some(n.to_string())
        };
        let seed = label.as_deref().and_then(|t| t.parse::<i64>().ok()).map(shared::seed::fold).unwrap_or(1337);
        // Les mods installes par le joueur s'appliquent a sa partie.
        let (packs, problems) = shared::mods::load_mods(Path::new(shared::mods::DIR));
        for p in problems {
            eprintln!("Mod ignoré - {p}");
        }
        match server::spawn_local(seed, Some(dir), packs) {
            Ok(h) => {
                let addr = format!("127.0.0.1:{}", h.port);
                self.local = Some(h);
                self.connect(&addr);
                if let Some(g) = self.game.as_mut() {
                    g.seed_label = label;
                    g.place = format!("solo-{}", self.world);
                    // n° 84 : ce serveur est dans ce programme : les chunks passeront par la memoire.
                    if std::env::var_os("EPICUBE_SOLO_RESEAU").is_none() {
                        g.net.send(ClientMsg::SameProcess { token: shared::solo::jeton() });
                    }
                }
            }
            Err(e) => self.error = Some(format!("Impossible de demarrer la partie : {e}")),
        }
    }

    /// Arrete le serveur local, qui sauvegarde le monde avant de rendre la main.
    fn stop_local(&mut self) {
        // Vague 6 : l'enregistrement en cours se termine avant le serveur (le jeu se ferme, ou la partie).
        if let Some(g) = self.game.as_mut() {
            g.rec = None;
        }
        if let Some(mut s) = self.local.take() {
            s.stop();
            shared::solo::vider();
        }
        self.party = None;
        // Le monde d'une partie sans lendemain part avec elle.
        if let Some(dir) = self.party_dir.take() {
            let _ = std::fs::remove_dir_all(dir);
        }
    }

    /// Ouvre l'ecran Multijoueur : l'annuaire des parties, et les modes que l'on peut heberger.
    /// L'ecran Jouer, tel que l'ouvre le bouton « Jouer » du titre : sur le premier mode a monde garde (la survie).
    pub fn open_play(&mut self) {
        self.open_multi();
        let first = self.modes.iter().find(|m| m.keep_world).or(self.modes.first()).map(|m| m.id.clone());
        if let Some(b) = self.browser.as_mut() {
            b.mode = first.unwrap_or_default();
        }
        // Qui a deja des parties les retrouve d'abord ; les autres voient celles que l'on peut rejoindre.
        let mode = self.browser.as_ref().map(|b| b.mode.clone()).unwrap_or_default();
        self.saves_open = self.modes.iter().find(|m| m.id == mode && m.keep_world).is_some_and(|m| !saves::list(&m.id, &m.name).is_empty());
    }

    /// Ouvre les reglages de la partie pour ce mode (la roue dentee de l'ecran Jouer).
    pub fn open_reglages(&mut self, mode: usize) {
        let Some(m) = self.modes.get(mode) else { return };
        let packs = reglages::packs(m);
        let r = reglages::Reglages::load_from(&reglages::Reglages::dir(&m.id), m, &packs);
        let cats = reglages::Reglages::categories(&packs);
        // Un mode de jeu qui a ses reglages s'ouvre sur eux ; les autres sur le monde.
        let cat = if m.pack.is_some() && cats.len() > reglages::CATS.len() { reglages::CATS.len() } else { 0 };
        self.reglages = Some(ReglagesPage { mode, r, packs, cats, cat, scroll: 0, query: String::new(), edit: None });
        self.screen = Screen::Reglages;
        self.field = 0;
    }

    pub fn open_multi(&mut self) {
        self.modes = modes::available();
        self.host.pick = self.host.pick.min(self.modes.len().saturating_sub(1));
        self.browser = Some(browser::Browser::open(self.account.as_ref().filter(|a| !a.expired).map(|a| a.token.clone())));
        self.screen = Screen::Multi;
        // La recherche des parties recoit la saisie ; un clic (ou Tab) la donne a celle des modes.
        self.field = 2;
    }

    /// Heberge une partie du mode choisi : le serveur tourne dans le jeu, s'inscrit a l'annuaire
    /// d'Epicube Hub (visible de tous si elle est publique, par son code sinon) et l'on y entre.
    fn host_party(&mut self) {
        let Some(mode) = self.modes.get(self.host.pick).cloned() else { return };
        // Les reglages choisis pour ce mode (la roue dentee de l'ecran Jouer).
        let set = reglages::Reglages::load(&mode);
        let who = self.account.as_ref().map_or(self.settings.name.clone(), |a| a.name.clone());
        let name = match set.name.trim() {
            "" => format!("Partie de {who}"),
            n => n.to_string(),
        };
        // Dans un mode sans fin, la partie garde son monde : on reprend celle que l'on a choisie, ou l'on
        // en cree une neuve, qui se retrouvera sous la disquette de l'ecran Jouer.
        let (world, saved_name) = match self.host.world.trim() {
            "" => saves::fresh(&mode.id, &mode.name),
            w => (w.to_string(), w.to_string()),
        };
        let now = web_time::SystemTime::now().duration_since(web_time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
        // Mondes de parties sans lendemain restes d'une session interrompue : on fait place nette.
        let _ = std::fs::remove_dir_all(PathBuf::from("saves").join(".parties"));
        let dir = if mode.keep_world { PathBuf::from("saves").join(&world) } else { PathBuf::from("saves").join(".parties").join(format!("{}-{now}", mode.id)) };
        // Un monde neuf prend la graine choisie (sinon une au hasard) et les reglages du mode ; un monde existant garde
        // les siens.
        let note = dir.join("graine.txt");
        if !dir.join("monde.bin").exists() && !note.exists() {
            let _ = std::fs::create_dir_all(&dir);
            let n = shared::seed::parse(&set.seed).unwrap_or_else(shared::seed::random);
            let _ = std::fs::write(&note, n.to_string());
            set.apply(&dir);
            // Le pays de depart choisi ; sans choix, le serveur le tire au sort sur la graine, et l'ecrit. Un mini-jeu reste
            // au Japon, ou sont ses cartes.
            let depart = if mode.keep_world { set.depart } else { Some(shared::terre::JAPON) };
            if let Some(mot) = depart.and_then(shared::terre::mot_depart) {
                let _ = std::fs::write(dir.join(shared::terre::PAYS_DEPART), mot);
            }
            if depart == Some(shared::terre::GLOBE) {
                let _ = std::fs::write(dir.join(shared::terre::NAISSANCE_CHOISIE), set.mot_du_lieu());
            }
            // Le type de monde choisi accompagne la version de generation (les quatre bits du haut).
            if mode.keep_world && set.kind != 0 {
                let _ = std::fs::write(dir.join("generation"), shared::gen::Seed::current(0).with_kind(set.kind).v.to_string());
                if set.kind == shared::sekai::SEUL_PAYS {
                    let _ = std::fs::write(dir.join("pays_unique"), set.pays.to_string());
                }
                // G71 : les couches personnalisees d'un monde tatami, si leur texte se lit.
                let flat = set.flat.trim();
                if shared::sekai::flat(set.kind).is_some() && !flat.is_empty() && shared::sekai::parse_layers(flat).is_ok() {
                    let _ = std::fs::write(dir.join("couches_tatami"), flat);
                }
            }
        }
        let label = std::fs::read_to_string(&note).ok().map(|t| t.trim().to_string());
        let seed = label.as_deref().and_then(|t| t.parse::<i64>().ok()).map(shared::seed::fold).unwrap_or(1337);
        // Le mod du mode de jeu ; en survie et en creatif, les mods installes par le joueur.
        let packs: Vec<shared::mods::Pack> = match &mode.pack {
            Some(p) => vec![p.clone()],
            None => modes::extras(),
        };
        let party = server::party::Party {
            name,
            mode: mode.id.clone(),
            mode_name: mode.name.clone(),
            tags: mode.tags.clone(),
            max_players: if set.places == 0 { mode.players } else { set.places },
            // Une partie privee ne se montre qu'aux amis de l'hote : ils demandent a entrer, ou il les invite.
            private: self.host.visibility == 1,
            host: Some(self.account.as_ref().map_or_else(|| shared::account::offline_id(&shared::account::clean_name(&who)), |a| a.id)),
            token: self.account.as_ref().filter(|a| !a.expired).map(|a| a.token.clone()),
            host_name: who,
            annuaire: server::party::annuaire(),
            relay: None,
        };
        let started = std::net::TcpListener::bind("0.0.0.0:0").and_then(|l| server::start_party(l, seed, Some(dir.clone()), server::accounts::Accounts::local(), packs, party));
        match started {
            Ok(h) => {
                let addr = format!("127.0.0.1:{}", h.port);
                self.local = Some(h);
                self.party = Some((self.host.visibility, mode.name.clone()));
                if mode.keep_world {
                    // La partie est sauvegardee toute seule ; on note qu'on y joue.
                    saves::touch(&world, &mode.id, &saved_name);
                }
                self.party_dir = (!mode.keep_world).then_some(dir);
                self.browser = None;
                self.connect(&addr);
                if let Some(g) = self.game.as_mut() {
                    g.seed_label = label;
                    g.place = format!("partie-{}", world);
                    // n° 84 : ce serveur est dans ce programme : les chunks passeront par la memoire.
                    if std::env::var_os("EPICUBE_SOLO_RESEAU").is_none() {
                        g.net.send(ClientMsg::SameProcess { token: shared::solo::jeton() });
                    }
                }
            }
            Err(e) => self.error = Some(format!("Impossible d'héberger la partie : {e}")),
        }
    }

    /// Etat de la partie hebergee, pour l'ecran de pause.
    pub fn party_lines(&self) -> Option<Vec<String>> {
        use std::sync::atomic::Ordering;
        let (visibility, mode) = self.party.as_ref()?;
        let st = &self.local.as_ref()?.status;
        let players = st.players.load(Ordering::Relaxed);
        // Sa mise en ligne, tant qu'elle n'y est pas.
        let who = if *visibility == 0 { "publique" } else { "privée" };
        let mut lines = vec![format!("{mode} {who} - {players} joueur{}", if players > 1 { "s" } else { "" })];
        match (st.error(), st.listed.load(Ordering::Relaxed)) {
            (Some(e), _) => lines.push(format!("Pas encore en ligne : {e}")),
            (None, false) => lines.push("Mise en ligne...".to_string()),
            (None, true) if st.relayed.load(Ordering::Relaxed) || st.reachable.load(Ordering::Relaxed) => {}
            (None, true) => lines.push("Mise en ligne...".to_string()),
        }
        Some(lines)
    }

    /// Vague 6 : ouvre l'ecran des relectures.
    pub fn open_relectures(&mut self) {
        self.relectures = Some(relecture::Liste::ouvrir());
        self.screen = Screen::Relectures;
        self.field = 0;
    }

    /// Vague 6 : regarde une relecture, a partir de `depart` (ms) ; `garde` : le spectateur d'avant un retour en
    /// arriere (sa camera, sa vitesse...).
    pub fn start_replay(&mut self, chemin: &Path, depart: u64, garde: Option<relecture::Garde>) {
        match relecture::ouvrir(chemin, depart) {
            Ok((net, pilote, entete)) => {
                // Une partie d'ailleurs : le monde prepare du solo ne servira pas.
                server::oublier_prepare();
                shared::mods::clear_content();
                let mut game = App::new(net, &self.settings);
                game.mode = shared::rules::SPECTATOR;
                game.place = "relecture".to_string();
                game.my_name = self.settings.name.clone();
                let nom = chemin.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
                let mut vue = relecture::Vue { chemin: chemin.to_path_buf(), nom, pilote, vitesse_cam: 10.0, souris_libre: false, cache: false, relancer: None, garde_cam: None, glisse: None, joueur: if entete.joueur.is_empty() { "Joueur".into() } else { entete.joueur.clone() }, placer: None, nuit: false };
                if let Some(g) = garde {
                    (vue.vitesse_cam, vue.cache, vue.nuit, vue.garde_cam) = (g.vitesse_cam, g.cache, g.nuit, Some(g.cam));
                    if let Ok(mut c) = vue.pilote.lock() {
                        (c.pause, c.vitesse) = (g.pause, g.vitesse);
                    }
                }
                println!("Relecture : {} ({}, {})", chemin.display(), entete.joueur, relecture::temps(entete.duree_ms));
                game.relecture = Some(vue);
                self.game = Some(game);
                self.screen = Screen::Game;
                self.error = None;
            }
            Err(e) => {
                let text = e.to_string();
                eprintln!("{text}");
                match self.relectures.as_mut() {
                    Some(l) => l.message = Some(text),
                    None => {
                        self.relectures = Some(relecture::Liste { message: Some(text), ..relecture::Liste::ouvrir() });
                    }
                }
                self.screen = Screen::Relectures;
            }
        }
    }

    fn leave(&mut self, gfx: &mut Gfx) {
        let replay = self.game.as_ref().is_some_and(|g| g.relecture.is_some());
        self.game = None;
        // L'accueil relit la derniere partie jouee.
        self.derniere = None;
        self.stop_local();
        gfx.clear_meshes();
        // Les blocs et les textures des mods de cette partie s'en vont avec elle.
        shared::mods::clear_content();
        audio::drop_mod_clips();
        pages::sources(Default::default());
        namae::ajouts(1, Default::default());
        namae::ajouts(2, Default::default());
        self.screen = Screen::Title;
        // Vague 6 : une relecture quittee ramene a la liste des relectures.
        if replay {
            self.relectures = Some(relecture::Liste::ouvrir());
            self.screen = Screen::Relectures;
        }
        // n° 107 : la partie quittee, sa memoire retourne au systeme.
        shared::memoire::rendre();
        // n° 140 : le monde quitte a change : il pourra se preparer de nouveau.
        if let Ok(mut l) = LAST_PREPARED.lock() {
            l.clear();
        }
    }

    fn act(&mut self, action: Action, gfx: &mut Gfx) {
        match action {
            Action::None => {}
            Action::Host => self.host_party(),
            Action::AskToJoin(server, host) => self.friends.parties.request(&server, &host),
            Action::Replay(path) => self.start_replay(&path, 0, None),
            Action::JoinAt(addr) => {
                // n° 140 : une partie ailleurs : le monde prepare du solo ne servira pas.
                server::oublier_prepare();
                shared::mods::clear_content();
                self.browser = None;
                self.connect(&addr);
            }
            Action::Quit => self.quit = true,
            Action::Leave => self.leave(gfx),
            Action::Export => {
                // La copie de l'atlas est a la resolution choisie : on refait le dessin du jeu pour l'export.
                let fresh;
                let atlas = if self.atlas.0.is_empty() || texres::level() != 1 {
                    fresh = build_raw().0;
                    &fresh
                } else {
                    &self.atlas
                };
                let both = assets::export(Path::new(assets::DIR), atlas, &self.models)
                    .and_then(|n| items3d::export(Path::new(assets::DIR), atlas, &self.shapes).map(|k| n + k));
                self.status = Some(match both {
                    Ok(n) => format!("{n} fichiers ecrits dans le dossier {}", assets::DIR),
                    Err(e) => format!("Export impossible : {e}"),
                });
            }
            Action::Reload => {
                let log = self.reload_assets(gfx);
                self.status = Some(if log.is_empty() {
                    "Aucun fichier dans assets : ressources integrees".to_string()
                } else {
                    format!("{} fichier(s) de ressources pris en compte", log.len())
                });
                for l in log {
                    println!("{l}");
                }
            }
        }
    }

    /// Refait l'atlas et les modeles (ressources, packs, resolution des textures) et les envoie a la carte.
    fn reload_assets(&mut self, gfx: &mut Gfx) -> Vec<String> {
        let (img, models, shapes, log) = build_assets();
        gfx.set_atlas(&img.0);
        nobori::repaint();
        ezu::repaint();
        self.atlas = img;
        self.models = models;
        self.shapes = shapes;
        log
    }

    fn frame(&mut self, dt: f32, inp: &Input, gfx: &mut Gfx, window: &Window, grabbed: bool) {
        self.t += dt;
        // Vague 6 : les touches combinees (Ctrl + Q...) deviennent les touches que le jeu attend pour leurs actions ;
        // pas pendant qu'on en choisit une dans les Controles.
        let combined;
        let inp = if self.settings.controls.has_combos() && self.rebinding.is_none() {
            let mut t = inp.clone();
            self.settings.controls.combine(&mut t.keys, &mut t.pressed);
            combined = t;
            &combined
        } else {
            inp
        };
        // Textures : une autre resolution ou d'autres packs refont l'atlas (le 128 demande de relancer le jeu, voir
        // `texres`).
        if self.settings.tex_res != texres::level() || self.settings.packs != packs::enabled() {
            texres::set_level(self.settings.tex_res);
            packs::set_enabled(&self.settings.packs);
            for l in self.reload_assets(gfx) {
                println!("{l}");
            }
        }
        audio::volumes(self.settings.volumes());
        if self.game.is_none() {
            audio::hush();
            audio::music(audio::Mood::Menu);
        }
        audio::update(dt);
        self.voice_frame(inp);
        // Parametres modifies : on les applique et on les enregistre une fois le curseur relache.
        // La resolution suit l'ecran ou se trouve la fenetre (sa densite peut changer en passant de l'un a l'autre).
        // n° 70 : en resolution dynamique, la part que `dyn_res` a retiree.
        let k = if self.settings.res == 1 { self.dyn_res.scale } else { 1.0 };
        gfx.set_res(self.settings.res_scale(window.scale_factor()) * k, self.settings.lowres);
        // Le moteur graphique regle a nouveau le filtre de la couche chaque fois qu'il la reconfigure :
        // on le remet a chaque image (quelques appels, sans cout mesurable).
        crisp_scaling(window);
        if self.settings != self.applied && self.reglage_tenu.is_none() {
            gfx.set_vsync(self.settings.vsync);
            gfx.set_msaa(self.settings.msaa);
            if self.settings.fullscreen != self.applied.fullscreen || (self.settings.fullscreen && self.settings.fs_mode != self.applied.fs_mode) {
                window.set_fullscreen(fullscreen_for(window, &self.settings));
            }
            // G21 : une autre sortie du son, ou d'autres packs de ressources (qui peuvent changer les sons) : on la rouvre.
            if self.settings.sound_device != self.applied.sound_device || self.settings.packs != self.applied.packs {
                audio::init(Path::new(audio::DIR), self.settings.volumes(), &self.settings.sound_device);
            }
            self.settings.save();
            self.applied = self.settings.clone();
        }

        // Les amis : reponses du Hub, et Echap qui replie leur barre avant toute autre chose.
        self.friends.poll();
        // Les parties privees (annuaire d'Epicube Craft) : la partie qu'on heberge, pour y inviter ; une
        // demande ou une invitation acceptee fait entrer dans la partie de l'ami.
        {
            self.friends.parties.hosting = self.party.as_ref().and(self.local.as_ref()).map(|l| l.status.id()).filter(|i| !i.is_empty());
            if std::mem::take(&mut self.friends.parties.poked) {
                if let Some(l) = &self.local {
                    l.status.poke.store(true, std::sync::atomic::Ordering::Relaxed);
                }
            }
        }
        if let Some(note) = self.friends.parties.note.take() {
            self.friends.note = Some(note);
        }
        if let Some(addr) = self.friends.parties.poll() {
            if self.game.is_some() {
                self.leave(gfx);
            }
            self.act(menu::Action::JoinAt(addr), gfx);
        }
        let ecrit = self.friends.ecrit(self.screen);
        let closing = ecrit && inp.pressed.contains(&KeyCode::Escape);
        if closing {
            self.friends.fermer();
        }
        // La barre des amis ouverte par-dessus un ecran, ou l'on y ecrit : le clavier lui appartient, et les clics qui tombent dessus aussi.
        let quiet;
        let inp = if ecrit {
            let mut q = inp.clone();
            q.text.clear();
            q.backspace = 0;
            q.pressed.clear();
            q.typed.clear();
            q.keys.clear();
            let width = theme::BARRE * self.settings.fit(gfx.size().0, gfx.size().1);
            if inp.mouse.0 >= gfx.size().0 - width {
                (q.lmb, q.rmb, q.lmb_click, q.rmb_click, q.scroll) = (false, false, false, false, 0.0);
            }
            quiet = (q, inp.clone());
            &quiet.0
        } else {
            quiet = (Input::default(), Input::default());
            inp
        };
        // Les touches telles que le joueur les a vraiment enfoncees, pour la barre des amis.
        let raw = if ecrit { &quiet.1 } else { inp };
        // Les touches apprennent la lettre qu'elles portent sur ce clavier.
        for (code, label) in &inp.typed {
            self.settings.controls.learn(*code, label);
        }
        // Qui meurt voit l'ecran de sa mort : sa carte, son livre, son encyclopedie se ferment.
        if matches!(self.screen, Screen::Plan | Screen::Carte | Screen::Emaki | Screen::Encyclopedie) {
            if let Some(g) = self.game.as_mut().filter(|g| g.dead()) {
                g.carto.get_mut().plan = None;
                self.screen = Screen::Game;
            }
        }
        let active = self.screen == Screen::Game;
        // Les gestes du script de demonstration vont a l'ecran ouvert ; en jeu, `Game::frame` les joue, sauf les touches qui ouvrent une page.
        let pages = [controls::Act::Plan, controls::Act::Encyclopedie, controls::Act::Emaki].map(|a| self.settings.controls.key(a));
        let mut page = None;
        if let Some(g) = self.game.as_mut().filter(|_| active) {
            g.demo_acts.retain(|a| match a.strip_prefix("touche ").and_then(demo_key).filter(|k| pages.contains(k)) {
                Some(k) => {
                    page = Some(Input { pressed: vec![k], ..raw.clone() });
                    false
                }
                None => true,
            });
        }
        let raw = page.as_ref().unwrap_or(raw);
        let joues = self.game.as_mut().filter(|g| !active && (!g.demo_acts.is_empty() || g.demo_mouse.is_some())).map(|g| g.demo_input(inp));
        let inp = joues.as_ref().unwrap_or(inp);
        if !active && inp.pressed.contains(&KeyCode::Escape) && self.rebinding.is_some() {
            // Echap annule le choix d'une touche, sans quitter la page.
            self.rebinding = None;
        } else if !active && inp.pressed.contains(&KeyCode::Escape) && self.pad_rebinding.is_some() {
            // Et celui d'un bouton de la manette.
            self.pad_rebinding = None;
        } else if !active && inp.pressed.contains(&KeyCode::Escape) && self.renaming.is_some() {
            // Echap oublie le nom qu'on tapait, sans quitter l'ecran Jouer.
            self.renaming = None;
        } else if !active && inp.pressed.contains(&KeyCode::Escape) {
            self.screen = match self.screen {
                Screen::Pause => Screen::Game,
                Screen::Stats => Screen::Pause,
                Screen::Settings | Screen::PauseSettings => {
                    // La recherche s'efface d'abord, puis les reglages d'une extension se ferment.
                    if !self.reglage_cherche.is_empty() {
                        self.reglage_cherche.clear();
                    } else if let Some(p) = self.ext_page.as_mut().filter(|p| p.settings.is_some()) {
                        p.settings = None;
                    } else {
                        parametres::quitter(self);
                    }
                    self.screen
                }
                Screen::Encyclopedie => {
                    encyclopedie::quitter(self);
                    self.screen
                }
                Screen::Emaki | Screen::Carte => Screen::Game,
                // Echap finit d'abord le nom que l'on ecrit.
                Screen::Plan => match self.game.as_mut() {
                    Some(g) => {
                        let c = g.carto.get_mut();
                        if c.lacher() {
                            Screen::Plan
                        } else {
                            c.plan = None;
                            Screen::Game
                        }
                    }
                    None => Screen::Game,
                },
                // C18 : Echap ferme d'abord la confirmation, puis l'image en grand, puis la galerie.
                Screen::Captures => match self.galerie.as_mut() {
                    Some(g) if g.confirm => {
                        g.confirm = false;
                        Screen::Captures
                    }
                    Some(g) if g.open.is_some() => {
                        g.open = None;
                        Screen::Captures
                    }
                    Some(g) => g.back,
                    None => Screen::Title,
                },
                Screen::Multi => Screen::Title,
                // Vague 6 : Echap oublie le nom qu'on tapait, sinon ramene au titre.
                Screen::Relectures => match self.relectures.as_mut().filter(|l| l.renommer.is_some()) {
                    Some(l) => {
                        l.renommer = None;
                        Screen::Relectures
                    }
                    None => {
                        self.relectures = None;
                        Screen::Title
                    }
                },
                // Les reglages se gardent a chaque changement : Echap ramene a l'ecran Jouer.
                Screen::Reglages => {
                    self.reglages = None;
                    Screen::Multi
                }
                s => s,
            };
            if self.screen == Screen::Title {
                self.browser = None;
            }
            self.field = 0;
        }

        // Vague 6 : revenir en arriere dans une relecture : elle repart du debut, et rejoue vite jusque-la.
        if let Some(t) = self.game.as_mut().and_then(|g| g.relecture.as_mut()).and_then(|v| v.relancer.take()) {
            let garde = self.game.as_ref().and_then(|g| g.relecture_garde());
            let chemin = self.game.as_ref().and_then(|g| g.relecture.as_ref()).map(|v| v.chemin.clone()).unwrap_or_default();
            self.leave(gfx);
            self.start_replay(&chemin, t, garde);
        }
        // L'ecran de mort mene a l'ecran titre.
        if self.game.as_ref().is_some_and(|g| g.to_title) {
            self.leave(gfx);
        }
        // G12 : envoye vers un autre serveur.
        if let Some(addr) = self.game.as_mut().and_then(|g| g.transfer.take()) {
            self.leave(gfx);
            self.connect(&addr);
        }
        // Refuse avant d'etre entre : on revient au menu, qui affiche le motif.
        if let Some(reason) = self.game.as_ref().filter(|g| !g.joined).and_then(|g| g.lost.clone()) {
            let local = self.is_local();
            self.leave(gfx);
            if local {
                self.screen = Screen::Title;
            } else {
                self.open_multi();
            }
            self.error = Some(reason);
        }
        // G21 : la langue et le narrateur suivent les reglages ; Ctrl + B fait tourner le narrateur ; il annonce
        // l'ecran qui s'ouvre.
        langue::set(self.settings.lang);
        atlas::set_unicode(self.settings.unicode_font);
        ui::set_contrast(self.settings.high_contrast);
        narrateur::set_mode(self.settings.narrator);
        if self.settings.narrator_hotkey && inp.ctrl() && inp.pressed.contains(&KeyCode::KeyB) {
            self.settings.narrator = narrateur::cycle(self.settings.narrator);
            self.settings.save();
        }
        narrateur::screen(match self.screen {
            Screen::Title => "Epicube Craft",
            Screen::Multi => "Jouer",
            Screen::Settings | Screen::PauseSettings => "Paramètres",
            Screen::Pause => "Pause",
            Screen::Stats => "Statistiques",
            Screen::Emaki => "Exploits",
            Screen::Reglages => "Réglages de la partie",
            Screen::Captures => "Captures",
            Screen::Relectures => "Relectures",
            Screen::Carte => "Carte du monde",
            Screen::Plan => "Carte",
            Screen::Encyclopedie => "Encyclopédie",
            Screen::Game => "",
        });
        narrateur::tick();
        // C18 : la capture en tres haute definition demandee a l'image d'avant : celle-ci se dessine hors ecran, a sa
        // taille, sans l'interface si on le veut (F1 le temps d'une image).
        let (mut shot_now, mut shot_note) = (None, None);
        self.shot_limits = gfx.limits();
        if !gfx.in_pano() && !self.game.as_ref().is_some_and(|g| g.panorama.is_some()) {
            if let Some(path) = self.shot_wait.take() {
                let (w, h) = gfx.size();
                let (side, bytes) = gfx.limits();
                let size = shashin::shot_size((w as u32, h as u32), self.settings.shot_size, side, bytes);
                if gfx.begin_shot(size, !self.settings.shot_bare) {
                    if self.settings.shot_bare {
                        if let Some(g) = self.game.as_mut() {
                            self.shot_hud = Some(g.hide_hud);
                            g.hide_hud = true;
                        }
                    }
                    // Annoncee apres l'image, pour ne pas y figurer.
                    if size != (w as u32, h as u32) {
                        shot_note = Some(format!("Capture de {} x {} pixels...", size.0, size.1));
                    }
                } else {
                    shot_note = Some(format!("Pas assez de mémoire graphique pour une capture de {} x {} : elle se fait à la taille de l'écran.", size.0, size.1));
                }
                shot_now = Some(path);
            }
        }
        let (w, h) = gfx.size();
        let s = self.settings.fit(w, h);
        let mut out = match &mut self.game {
            Some(g) => {
                // G109 : les vues d'un panorama se dessinent au carre de 4096, hors ecran (grabPanoramixScreenshot).
                if g.panorama.is_some() {
                    gfx.begin_pano();
                }
                g.globe = self.carte.as_mut().filter(|_| self.screen == Screen::Carte).and_then(|c| c.camera(dt, inp, (w, h), gfx));
                let mut o = g.frame(dt, inp, gfx, grabbed || (self.showcase && active), active, &self.settings, &self.models, &self.shapes);
                if g.globe.is_some() {
                    // Ni la main, ni l'affichage du jeu, ni ce qui se voit a travers les murs.
                    o.ui = Ui::new(w, h);
                    o.overlay.clear();
                    o.masques.clear();
                    o.glow.clear();
                    o.through.clear();
                    o.tan_half = (vue_globe::CHAMP.to_radians() / 2.0).tan();
                }
                Some(o)
            }
            None => None,
        };
        // G16 : F3 + H et F3 + P sont gardes dans les reglages ; F3 + T recharge les ressources.
        if let Some(g) = self.game.as_mut() {
            let reload = std::mem::take(&mut g.reload_asked);
            if g.opts_loaded && g.tutorial != self.settings.tutorial {
                self.settings.tutorial = g.tutorial;
                self.settings.save();
            }
            if g.opts_loaded && (g.adv_tips, g.pause_focus) != (self.settings.adv_tips, self.settings.pause_focus) {
                (self.settings.adv_tips, self.settings.pause_focus) = (g.adv_tips, g.pause_focus);
                self.settings.save();
            }
            if reload {
                self.act(Action::Reload, gfx);
            }
        }
        // L'atlas porte plus de textures de pays qu'il n'a de cases : celles qu'on ne voit plus s'en vont, et tout ce qui
        // est a l'ecran redemande les siennes.
        if pages::pleine() {
            pages::nouveau_monde();
            if let Some(g) = self.game.as_mut() {
                let tous: Vec<(i32, i32)> = g.world.chunks.keys().copied().collect();
                g.dirty.extend(tous);
                gfx.far_again();
            }
        }
        // Les skins qui ont change (le notre, ceux des autres joueurs, ceux de la bibliotheque) rejoignent l'atlas.
        if let Some(g) = self.game.as_mut() {
            for (slot, px) in g.skin_out.drain(..) {
                self.skins[slot] = Some(px);
                self.skin_dirty.push(slot);
            }
        }
        for slot in std::mem::take(&mut self.skin_dirty) {
            if let Some(px) = &self.skins[slot] {
                gfx.write_skin(slot, px);
            }
        }
        let mut ui = match &mut out {
            Some(o) => std::mem::replace(&mut o.ui, Ui::new(w, h)),
            None => Ui::new(w, h),
        };
        ui.dials = self.game.as_ref().map(|g| g.dials());
        // Vague 6 : les commandes de la relecture ; le voyant « REC » d'une partie qui s'enregistre.
        if self.screen == Screen::Game {
            if let Some(g) = self.game.as_mut() {
                if g.relecture.is_some() {
                    relecture::dessiner(g, &mut ui, inp, s);
                } else if g.rec.is_some() && !g.hide_hud {
                    relecture::voyant(&mut ui, s, self.t);
                }
            }
        }
        if out.as_ref().is_some_and(|o| o.pause) && active {
            self.screen = Screen::Pause;
        }
        // Hors partie, la Terre tourne derriere les menus ; ailleurs que sur le titre, un voile la recule.
        if out.is_none() {
            self.tour = (self.tour + dt * 2.0 * self.settings.panorama_speed) % 360.0;
            let titre = self.screen == Screen::Title;
            let place = w - theme::BARRE * s;
            let r = (h * 0.40).min(place * 0.34);
            accueil::terre(&mut ui, (place * 0.56, h * 0.44), r, self.tour, self.t, self.terre_posee);
            if !titre {
                ui.rect(0.0, 0.0, w, h, theme::voile(theme::NUIT, 0.72));
            }
        }
        let mut action = if self.screen != Screen::Game { menu::draw(self, &mut ui, inp, s) } else { Action::None };
        // Sur un ecran tactile, en jeu : le manche et les boutons.
        if self.touch.on && !self.pad.on && self.playing() {
            self.touch.draw(&mut ui, s);
        }
        // La barre des amis, par-dessus tout, sur tous les ecrans. En partie, sa touche la deplie.
        let playing = self.screen == Screen::Game && self.game.as_ref().is_some_and(|g| g.joined && !g.typing());
        let friends_key = self.settings.controls.key(controls::Act::Friends);
        // F2 : capture d'ecran dans le dossier « captures ». F11 : plein ecran, partout.
        let f3_held = self.game.as_ref().is_some_and(|g| g.f3.is_some());
        // C18 : en plus grand que l'ecran, ou sans l'interface, la capture se prend a l'image suivante (`begin_shot`).
        let asked = self.game.as_mut().is_some_and(|g| std::mem::take(&mut g.demo_capture));
        if (asked || raw.pressed.contains(&self.settings.controls.key(controls::Act::Screenshot))) && !f3_held {
            let path = capture_path(std::path::Path::new(shashin::DIR), std::time::SystemTime::now());
            if self.settings.shot_size == 0 && !self.settings.shot_bare {
                gfx.capture = Some(path);
            } else {
                self.shot_wait = Some(path);
            }
        }
        if let Some(p) = shot_now.take() {
            gfx.capture = Some(p);
        }
        // G21, G109 : une vue de la capture panoramique (F3 + F2), dessinee hors ecran au carre.
        if let Some(p) = self.game.as_mut().and_then(|g| g.pano_shot.take()) {
            gfx.capture = Some(p);
        }
        if raw.pressed.contains(&self.settings.controls.key(controls::Act::Fullscreen)) {
            self.settings.fullscreen = !self.settings.fullscreen;
        }
        // La touche de l'emaki l'ouvre en partie, et le referme.
        let emaki_key = self.settings.controls.key(controls::Act::Emaki);
        if raw.pressed.contains(&emaki_key) && !closing && !self.game.as_ref().is_some_and(|g| g.f3.is_some()) {
            if playing && self.game.as_ref().is_some_and(|g| g.free_for_screen()) {
                if let Some(g) = self.game.as_mut() {
                    g.ask_emaki();
                }
                self.screen = Screen::Emaki;
            } else if self.screen == Screen::Emaki {
                self.screen = Screen::Game;
            }
        }
        // M ouvre et ferme la carte ; B pose un repere la ou l'on est.
        let (plan, repere) = (self.settings.controls.key(controls::Act::Plan), self.settings.controls.key(controls::Act::Repere));
        if !closing && !raw.ctrl() && self.game.as_ref().is_some_and(|g| g.f3.is_none()) {
            let libre = playing && self.game.as_ref().is_some_and(|g| g.free_for_screen());
            if let Some(g) = self.game.as_mut() {
                if raw.pressed.contains(&plan) {
                    if libre {
                        g.ouvrir_plan();
                        self.screen = Screen::Plan;
                    } else if self.screen == Screen::Plan && !g.carto.get_mut().ecrit() {
                        g.carto.get_mut().plan = None;
                        self.screen = Screen::Game;
                    }
                }
                if libre && raw.pressed.contains(&repere) {
                    g.poser_repere(None);
                }
            }
        }
        // Celle de l'encyclopedie l'ouvre ; dans la page, les lettres vont a la recherche.
        if raw.pressed.contains(&self.settings.controls.key(controls::Act::Encyclopedie)) && !closing && playing && self.game.as_ref().is_some_and(|g| g.f3.is_none() && g.free_for_screen()) {
            encyclopedie::basculer(self);
        }
        if playing && !self.friends.open && !closing && raw.pressed.contains(&friends_key) {
            self.friends.toggle();
        } else if self.friends.open || !self.game.as_ref().is_some_and(|g| self.screen == Screen::Game && (playing && g.hide_hud || g.bureau.ouvert)) {
            // F1 masque aussi le bouton des amis ; les fenetres d'un atelier prennent tout l'ecran.
            match accueil::barre(self, &mut ui, raw, s, !grabbed) {
                Action::None => {}
                a => action = a,
            }
        }
        // Sans clavier : celui de l'ecran monte des qu'un champ attend du texte. Et le curseur de la manette.
        self.osk.frame(self.touch.on || self.pad.on);
        self.osk.draw(&mut ui, s, raw.mouse);
        if self.pad.on && !self.playing() {
            self.pad.draw(&mut ui, s, raw.mouse);
        }
        // Le menu radial de la manette, tant que son bouton est tenu.
        if self.playing() {
            self.pad.draw_radial(&mut ui, s, w, h);
        }
        // La carte du monde demandee par le serveur s'ouvre ; elle emprunte la page des images de la galerie.
        if let Some(ici) = self.game.as_mut().filter(|_| playing || self.screen == Screen::Carte).and_then(|g| g.carte_du_monde.take()) {
            // Encore ouverte : le lieu choisi n'allait pas.
            match self.carte.as_mut().filter(|c| c.attend()) {
                Some(c) => c.refuser(),
                None => self.carte = Some(carte::Carte::ouvrir(ici)),
            }
            self.screen = Screen::Carte;
        }
        if self.screen == Screen::Carte && self.game.as_mut().is_some_and(|g| std::mem::take(&mut g.arrive)) && self.carte.as_ref().is_some_and(|c| c.attend()) {
            self.screen = Screen::Game;
        }
        if self.screen != Screen::Carte {
            if self.carte.take().is_some() {
                gfx.drop_photos();
            }
        } else if let Some((w, h, rgba)) = self.carte.as_mut().and_then(|c| c.image.take()) {
            gfx.write_photo(0, 0, w, h, &rgba);
        }
        // C18 : les images de la galerie arrivees entrent dans leur page ; la galerie fermee la rend.
        if self.screen != Screen::Captures {
            if self.galerie.take().is_some() {
                gfx.drop_photos();
            }
        } else if let Some(g) = self.galerie.as_mut() {
            for u in g.take_uploads() {
                gfx.write_photo(u.x, u.y, u.w, u.h, &u.rgba);
            }
        }
        // La Terre du titre emprunte la meme page, tant qu'aucune partie ni galerie ne la veut.
        let voulue = out.is_none() && self.screen != Screen::Captures;
        if voulue && !self.terre_posee {
            if let Some((w, h, rgba)) = carte::image_du_monde() {
                gfx.write_photo(0, 0, w, h, &rgba);
            }
        } else if !voulue && self.terre_posee && self.screen != Screen::Captures && self.screen != Screen::Carte {
            gfx.drop_photos();
        }
        self.terre_posee = voulue;
        // Les tuiles de la mini-carte vivent dans la meme page, quand rien d'autre ne la prend.
        let prise = matches!(self.screen, Screen::Captures | Screen::Carte);
        if let Some(g) = self.game.as_mut() {
            let c = g.carto.get_mut();
            if prise || c.cachee {
                c.oublier();
            }
            c.cachee = prise;
            for ([x, y, w, h], px) in c.envois() {
                gfx.write_photo(x, y, w, h, &px);
            }
        }
        gfx.ecrire_lettres();
        gfx.ui_photos = std::mem::take(&mut ui.photos);
        gfx.ui_vues = std::mem::take(&mut ui.vues);
        gfx.demandes = std::mem::take(&mut ui.demandes);
        prof::mark("rendu");
        match &out {
            Some(o) => {
                let ink = self.settings.ink && std::env::var("EPICUBE_INK").map_or(true, |v| v != "0");
                let filter = self.game.as_ref().map_or(0.0, |g| g.screen_filter() as f32);
                // G21 : un menu ouvert en partie (la pause, les parametres, le carnet, l'emaki) floute la scene ;
                // les inventaires, eux, la laissent nette (isInGameUi).
                let globe = self.game.as_ref().is_some_and(|g| g.globe.is_some());
                let blur = if self.screen != Screen::Game && !globe { self.settings.menu_blur as f32 } else { 0.0 };
                let post = Post { tan_half: o.tan_half, ink: if ink { 0.88 } else { 0.0 }, filter, blur, fx: o.fx, fxaa: self.settings.fxaa };
                gfx.render(&o.u, post, o.clear, o.eye, o.dir, &o.ents.v, &o.ents.boxes, &o.ents.quads, (&o.overlay, o.fumees), &o.masques, &o.glow, &o.through, &ui.v)
            }
            // Hors partie, il n'y a que l'interface.
            None => {
                let post = Post { tan_half: 1.0, ink: 0.0, filter: 0.0, blur: 0.0, fx: Default::default(), fxaa: false };
                for k in [gfx::Kept::Sky, gfx::Kept::Clouds, gfx::Kept::Weather] {
                    gfx.keep(k, 0, &[], &[], 0.0);
                }
                gfx.far_frame(None, [0, 0], [0.0; 3], Mat4::IDENTITY);
                gfx.render(&accueil::vide(gfx.size(), self.t), post, [0.012, 0.018, 0.040], Vec3::ZERO, Vec3::Z, &[], &[], &[], (&[], 0), &[], &[], &[], &ui.v);
            }
        }
        demarrage::shown();
        if let (Some(o), Some(g)) = (out, self.game.as_mut()) {
            g.spare = [o.ents.v, o.glow, o.through, o.overlay];
            g.spare_boxes = o.ents.boxes;
            g.spare_quads = o.ents.quads;
        }
        // G109 : le panorama fini (ou abandonne), retour a l'ecran.
        if gfx.in_pano() && !self.game.as_ref().is_some_and(|g| g.panorama.is_some()) {
            gfx.end_pano();
        }
        // C18 : F1 revient tel qu'il etait avant la capture sans interface.
        if let Some(hud) = self.shot_hud.take() {
            if let Some(g) = self.game.as_mut() {
                g.hide_hud = hud;
            }
        }
        if let (Some(note), Some(g)) = (shot_note, self.game.as_mut()) {
            g.chat.push(note, shared::proto::chat::INFO);
        }
        while let Some((path, ok)) = gfx.take_captured() {
            let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
            // G108 : le nom se clique pour ouvrir la capture (OPEN_FILE).
            let shown = shared::texte::event(shared::texte::EV_FILE, &path.to_string_lossy().replace('\\', "/"), &format!("§n{name}§r"));
            let line = if ok { format!("Capture d'écran enregistrée : {shown}") } else { "La capture d'écran a échoué.".to_string() };
            // Les six vues d'un panorama s'annoncent ensemble, a la fin.
            if let Some(g) = self.game.as_mut().filter(|_| !(ok && name.starts_with("panorama_"))) {
                g.chat.push(line, shared::proto::chat::INFO);
            }
            audio::play("clic", 0.6);
        }
        prof::mark("boucle");
        self.act(action, gfx);
    }

    /// La souris doit-elle etre capturee ?
    fn want_grab(&self) -> bool {
        !self.showcase && !self.touch.on && self.playing()
    }

    /// En jeu, sans fenetre ni menu ouvert : les gestes vont au personnage.
    pub fn playing(&self) -> bool {
        !self.friends.open && self.screen == Screen::Game && self.game.as_ref().is_some_and(|g| g.want_grab())
    }
}

/// n° 77 : la limite d'images du mode batterie, comme Horizon : 60 en partie, au premier plan ; 30 ailleurs (0 :
/// pas de limite).
fn battery_cap(cap: u32, playing: bool) -> u32 {
    let b = if playing { 60 } else { 30 };
    if cap == 0 {
        b
    } else {
        cap.min(b)
    }
}

/// n° 76 : la prochaine echeance d'une image, sur la grille de pas `frame` : la suivante de la grille si l'image est
/// a l'heure, sinon la premiere apres `now` ; une grille perdue de plus de quatre pas (un arret, une autre limite)
/// repart de `start`, le debut de l'image.
fn next_slot(prev: Option<Instant>, now: Instant, frame: Duration, start: Instant) -> Instant {
    let Some(prev) = prev else { return start + frame };
    let next = prev + frame;
    if next > now {
        return next;
    }
    let late = now - prev;
    if late > frame * 4 {
        return (start + frame).max(now);
    }
    let steps = (late.as_secs_f64() / frame.as_secs_f64()).floor() as u32 + 1;
    prev + frame * steps
}

fn set_grab(window: &Window, on: bool) -> bool {
    if on {
        let ok = window
            .set_cursor_grab(CursorGrabMode::Locked)
            .or_else(|_| window.set_cursor_grab(CursorGrabMode::Confined))
            .is_ok();
        window.set_cursor_visible(!ok);
        ok
    } else {
        let _ = window.set_cursor_grab(CursorGrabMode::None);
        window.set_cursor_visible(true);
        false
    }
}

/// macOS ne cherche plus les bibliotheques dans les dossiers Homebrew : sans cela,
/// le chargeur Vulkan (MoltenVK) reste introuvable et wgpu se rabat sur Metal.
/// La variable n'est lue qu'au lancement du processus, d'ou le redemarrage.
#[cfg(target_os = "macos")]
fn ensure_vulkan_loader() {
    use std::os::unix::process::CommandExt;
    if std::env::var_os("EPICUBE_RELAUNCHED").is_some() {
        return;
    }
    let dirs: Vec<&str> = ["/usr/local/lib", "/opt/homebrew/lib"]
        .into_iter()
        .filter(|d| std::path::Path::new(d).join("libvulkan.dylib").exists())
        .collect();
    if dirs.is_empty() {
        return;
    }
    let mut path = dirs.join(":");
    if let Ok(old) = std::env::var("DYLD_FALLBACK_LIBRARY_PATH") {
        path = format!("{path}:{old}");
    }
    if let Ok(exe) = std::env::current_exe() {
        // exec ne revient que s'il echoue ; on continue alors normalement.
        let _ = std::process::Command::new(exe)
            .args(std::env::args_os().skip(1))
            .env("DYLD_FALLBACK_LIBRARY_PATH", path)
            .env("EPICUBE_RELAUNCHED", "1")
            .exec();
    }
}

#[cfg(not(target_os = "macos"))]
fn ensure_vulkan_loader() {}

/// Nom d'une capture d'ecran : la date et l'heure (temps universel), et un numero si elle existe deja.
fn capture_path(dir: &std::path::Path, now: std::time::SystemTime) -> std::path::PathBuf {
    let stem = stamp(now.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs()) as i64);
    let mut path = dir.join(format!("{stem}.png"));
    let mut n = 1;
    while path.exists() {
        path = dir.join(format!("{stem}_{n}.png"));
        n += 1;
    }
    path
}

/// G108 : la date et l'heure (temps universel) d'une capture ou d'une archive de profilage : `2026-12-05_14.03.22`.
fn stamp(secs: i64) -> String {
    let (days, rest) = (secs.div_euclid(86_400), secs.rem_euclid(86_400));
    // Jours depuis 1970 -> date civile (algorithme de Howard Hinnant).
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + (month <= 2) as i64;
    format!("{year:04}-{month:02}-{day:02}_{:02}.{:02}.{:02}", rest / 3600, rest / 60 % 60, rest % 60)
}

/// macOS : quand le jeu dessine plus petit que la fenetre (reglage « Resolution »), le systeme agrandit
/// l'image. Par defaut il la lisse, ce qui rend le texte et le pixel art flous ; on lui demande de
/// repeter les pixels tels quels. A la resolution « auto » d'un ecran a haute densite, chaque pixel du
/// jeu couvre exactement deux pixels d'ecran sur deux : l'image est aussi nette qu'en resolution native.
#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)] // les macros d'objc testent une option de clippy que ce paquet ne declare pas

fn crisp_scaling(window: &Window) {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    use winit::raw_window_handle::{HasWindowHandle, RawWindowHandle};
    let Ok(handle) = window.window_handle() else { return };
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else { return };
    let Ok(name) = std::ffi::CString::new("nearest") else { return };
    // La couche d'affichage est celle de la vue, ou l'une de ses sous-couches selon le moteur graphique.
    unsafe {
        let view = appkit.ns_view.as_ptr() as *mut Object;
        let filter: *mut Object = msg_send![class!(NSString), stringWithUTF8String: name.as_ptr()];
        let layer: *mut Object = msg_send![view, layer];
        if layer.is_null() || filter.is_null() {
            return;
        }
        let _: () = msg_send![layer, setMagnificationFilter: filter];
        let subs: *mut Object = msg_send![layer, sublayers];
        if !subs.is_null() {
            let n: usize = msg_send![subs, count];
            for i in 0..n {
                let sub: *mut Object = msg_send![subs, objectAtIndex: i];
                let _: () = msg_send![sub, setMagnificationFilter: filter];
            }
        }
    }
}

#[cfg(not(target_os = "macos"))]
fn crisp_scaling(_window: &Window) {}

/// Icone du jeu : 256 x 256 pixels, RGBA sans compression (client/icon/icon.png).
const ICON_RGBA: &[u8] = include_bytes!("../icon/icon-256.rgba");
const ICON_SIZE: u32 = 256;

/// macOS : le jeu est un executable seul, sans paquet .app pour porter son icone ; on la donne au Dock
/// une fois l'application creee.
#[cfg(target_os = "macos")]
#[allow(unexpected_cfgs)] // les macros d'objc testent une option de clippy que ce paquet ne declare pas
fn dock_icon() {
    use objc::runtime::Object;
    use objc::{class, msg_send, sel, sel_impl};
    let png: &[u8] = include_bytes!("../icon/icon-512.png");
    unsafe {
        let data: *mut Object = msg_send![class!(NSData), dataWithBytes: png.as_ptr() as *const std::ffi::c_void length: png.len()];
        let image: *mut Object = msg_send![class!(NSImage), alloc];
        let image: *mut Object = msg_send![image, initWithData: data];
        if image.is_null() {
            return;
        }
        let app: *mut Object = msg_send![class!(NSApplication), sharedApplication];
        let _: () = msg_send![app, setApplicationIconImage: image];
    }
}

#[cfg(not(target_os = "macos"))]
fn dock_icon() {}

/// Le jeu lit ses sons, ses ressources et ses sauvegardes dans le dossier courant. Lance d'un double
/// clic, ce dossier depend du systeme (le dossier personnel, la racine du disque...) : s'il ne contient
/// pas les donnees du jeu, on se place a cote de l'executable, ou dans le projet qui l'a compile.
fn enter_data_dir() {
    if Path::new(audio::DIR).is_dir() {
        return;
    }
    let Ok(exe) = std::env::current_exe() else { return };
    // A cote de l'executable (jeu distribue), ou deux dossiers plus haut (target/release dans le projet).
    if let Some(dir) = exe.ancestors().skip(1).take(4).find(|d| d.join(audio::DIR).is_dir()) {
        if std::env::set_current_dir(dir).is_ok() {
            println!("Dossier du jeu : {}", dir.display());
        }
    }
}

/// Windows : sans fenetre de terminal a soi, on ecrit dans celle d'ou le jeu a ete lance, s'il y en a une
/// (pour --export-assets, --item-sheet et les messages de demarrage).
#[cfg(windows)]
fn attach_parent_console() {
    #[link(name = "kernel32")]
    extern "system" {
        fn AttachConsole(process: u32) -> i32;
    }
    // u32::MAX designe le processus parent. Un echec (double clic, pas de terminal) est sans consequence.
    unsafe {
        AttachConsole(u32::MAX);
    }
}

#[cfg(not(windows))]
fn attach_parent_console() {}

/// Fichier ou le jeu note pourquoi il s'est arrete, a cote des sauvegardes.
const CRASH_FILE: &str = "plantage.txt";

/// Sous Windows le jeu n'a pas de terminal : une erreur fatale le fermait sans rien dire. On la note
/// dans `plantage.txt` (message, endroit du code, fil, pile d'appels), en plus de l'affichage habituel.
fn report_crashes() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let thread = std::thread::current();
        let report = format!(
            "Epicube Craft ({} {})\nFil : {}\n{info}\n\nPile d'appels :\n{}\n",
            std::env::consts::OS,
            std::env::consts::ARCH,
            thread.name().unwrap_or("sans nom"),
            std::backtrace::Backtrace::force_capture(),
        );
        let _ = std::fs::write(CRASH_FILE, &report);
        default(info);
    }));
}

/// La boucle d'evenements.
fn make_loop() -> EventLoop<()> {
    EventLoop::new().expect("boucle d'evenements")
}

/// Lance le jeu : `main` l'appelle.
pub fn run() {
    // Le fil de l'image passe devant les fils d'aide (voir `shared::fils`) : une image qui perdait son coeur
    // attendait 10 a 200 ms.
    shared::fils::priorite_haute();
    // MoltenVK (Vulkan sur macOS) : agrandir l'image sans la lisser. Lu a la creation du moteur graphique.
    if cfg!(target_os = "macos") && std::env::var_os("MVK_CONFIG_SWAPCHAIN_MIN_MAG_FILTER_USE_NEAREST").is_none() {
        std::env::set_var("MVK_CONFIG_SWAPCHAIN_MIN_MAG_FILTER_USE_NEAREST", "1");
    }
    {
        attach_parent_console();
        enter_data_dir();
        report_crashes();
    }
    // Essai du rapport de plantage : EPICUBE_ESSAI_PLANTAGE=1 arrete le jeu comme le ferait une erreur fatale.
    if std::env::var_os("EPICUBE_ESSAI_PLANTAGE").is_some() {
        panic!("essai du rapport de plantage");
    }
    let args: Vec<String> = std::env::args().collect();
    let arg = |name: &str| args.iter().position(|a| a == name).and_then(|i| args.get(i + 1)).cloned();
    let flag = |name: &str| args.iter().any(|a| a == name);

    // Planche de controle : toutes les icones d'objets, agrandies, dans une seule image.
    if let Some(path) = arg("--item-sheet") {
        let mut img = atlas::build();
        let shapes = items3d::build(&mut img);
        let ids = items3d::ids();
        let (cols, cell, zoom) = (12usize, 136usize, 4usize);
        let (w, h) = (cols * cell, ids.len().div_ceil(cols) * cell);
        let mut sheet = vec![0u8; w * h * 4];
        for px in sheet.chunks_mut(4) {
            px.copy_from_slice(&[72, 74, 96, 255]);
        }
        for (k, id) in ids.iter().enumerate() {
            let icon = items3d::draw_icon(&img, *id, &shapes[id]);
            let (ox, oy) = ((k % cols) * cell + 4, (k / cols) * cell + 4);
            for y in 0..items3d::N * zoom {
                for x in 0..items3d::N * zoom {
                    let c = icon[(y / zoom) * items3d::N + x / zoom];
                    if c[3] > 0 {
                        let i = ((oy + y) * w + ox + x) * 4;
                        sheet[i..i + 4].copy_from_slice(&c);
                    }
                }
            }
        }
        match assets::encode_png(&sheet, w as u32, h as u32).and_then(|png| std::fs::write(&path, png).map_err(|e| e.to_string())) {
            Ok(()) => println!("Planche des objets : {path}"),
            Err(e) => eprintln!("Planche impossible : {e}"),
        }
        return;
    }

    // Export des ressources : pas besoin de fenetre.
    if flag("--export-assets") {
        let mut img = atlas::build();
        let models = models::build(&mut img);
        let shapes = items3d::build(&mut img);
        items3d::icons(&mut img, &shapes);
        match assets::export(Path::new(assets::DIR), &img, &models).and_then(|n| items3d::export(Path::new(assets::DIR), &img, &shapes).map(|k| n + k)) {
            Ok(n) => println!("{n} fichiers ecrits dans le dossier {}", assets::DIR),
            Err(e) => {
                eprintln!("Export impossible : {e}");
                std::process::exit(1);
            }
        }
        return;
    }

    ensure_vulkan_loader();
    // RUST_LOG=warn (ou debug) affiche les journaux de wgpu.
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("error")).init();

    let mut settings = Settings::load();
    // 0.18.1 : le demarrage surveille ; un lancement precedent reste sans image repart en fenetre.
    if demarrage::begin() && settings.fullscreen {
        println!("Démarrage : le lancement précédent n'a montré aucune image ; le jeu repart en fenêtre.");
        settings.fullscreen = false;
        settings.save();
    }
    // n° 140 : pendant que la fenetre, les textures et les menus se preparent, le monde du solo que l'on reprendra
    // (celui de « --world », ou « monde ») se prepare aussi : programmes des mods compiles, fichiers lus.
    if arg("--connect").is_none() {
        prepare_world(&arg("--world").unwrap_or_else(|| "monde".to_string()), || || shared::mods::load_mods(Path::new(shared::mods::DIR)).0);
    }
    demarrage::step("son");
    // Les packs de ressources allumes peuvent remplacer des sons, des textures.
    packs::set_enabled(&settings.packs);
    // n° 139 de l'audit Horizon : les textures se font sur un autre fil pendant que le son s'ouvre (1,3 s chacun
    // sur notre Mac, l'un apres l'autre jusqu'ici). La resolution des textures ; le 128 demande un atlas double,
    // cree avec le moteur graphique.
    texres::set_level(settings.tex_res);
    texres::set_scale(if settings.tex_res == texres::HD { 2 } else { 1 });
    let assets = std::thread::Builder::new().name("textures".into()).spawn(build_assets);
    match audio::init(Path::new(audio::DIR), settings.volumes(), &settings.sound_device) {
        Some(report) => println!("{report}"),
        None => println!("Son : aucune sortie audio, le jeu sera muet"),
    }
    if let Some(n) = arg("--name") {
        settings.name = n.chars().take(16).collect();
    }
    // Compte remis par le launcher. Un compte illisible n'empeche pas de jouer : on le dit et on continue hors ligne.
    let account = match account::from_env() {
        Ok(Some(a)) => {
            println!("Compte : {} ({}){}", a.name, shared::account::format_id(&a.id), if a.expired { " - session expirée" } else { "" });
            Some(a)
        }
        Ok(None) => None,
        Err(e) => {
            eprintln!("Compte ignoré : {e}. Le jeu démarre hors ligne.");
            None
        }
    };
    // n° 139 : la fenetre se fait pendant que les textures finissent (0,6 s sur notre Mac), elle ne les attend plus.
    let event_loop = make_loop();
    let builder = WindowBuilder::new()
        .with_title("Epicube Craft")
        // Fenetre et barre des taches (Windows, Linux).
        .with_window_icon(Icon::from_rgba(ICON_RGBA.to_vec(), ICON_SIZE, ICON_SIZE).ok());
    let builder = builder.with_inner_size(LogicalSize::new(1280.0, 720.0));
    demarrage::step("fenêtre");
    let window = Arc::new(builder.build(&event_loop).expect("fenetre"));
    dock_icon();
    demarrage::step("textures");
    // Sans fil (il n'a pas pu partir), ici.
    let (img, models, shapes, log) = match assets {
        Ok(h) => {
            let out = h.join().unwrap_or_else(|e| std::panic::resume_unwind(e));
            // La palette des cartes ezu est gardee par fil : celui du jeu la veut aussi.
            ezu::set_palette(&out.0);
            out
        }
        Err(_) => build_assets(),
    };
    for l in &log {
        println!("{l}");
    }
    demarrage::step("moteur graphique");
    let mut gfx = Gfx::new(window.clone(), &img.0);
    crisp_scaling(&window);
    demarrage::step("synchronisation verticale");
    gfx.set_vsync(settings.vsync);
    gfx.set_msaa(settings.msaa || std::env::var("EPICUBE_MSAA").is_ok());
    demarrage::step("modes vidéo");
    read_video_modes(&window);
    if settings.fullscreen {
        demarrage::step("plein écran");
        window.set_fullscreen(fullscreen_for(&window, &settings));
    }
    demarrage::step("menus");
    let mut shell = Shell {
        dyn_res: DynRes::default(),
        applied: settings.clone(),
        settings,
        // Pour les photos de verification : EPICUBE_CONTROLES=<recherche> ouvre la page des controles.
        screen: if std::env::var_os("EPICUBE_CONTROLES").is_some() { Screen::Settings } else { Screen::Title },
        game: None,
        local: None,
        account,
        error: None,
        status: None,
        field: 0,
        stats_tab: 0,
        galerie: None,
        carte: None,
        encyclopedie: None,
        shot_limits: (8192, 256 << 20),
        shot_wait: None,
        shot_hud: None,
        emaki_tab: 0,
        emaki_pan: (0.0, 0.0),
        emaki_drag: None,
        rubrique: parametres::Page::Commandes,
        reglage_cherche: std::env::var("EPICUBE_CONTROLES").unwrap_or_default(),
        reglage_defile: Default::default(),
        reglage_tenu: None,
        defile_modes: Default::default(),
        derniere: None,
        rebinding: None,
        rebinding_ext: None,
        rebind_mod: None,
        pad_rebinding: None,
        mic: None,
        mic_error: None,
        mic_echo: false,
        t: 0.0,
        models,
        skins: {
            let mut all = vec![None; skin::SLOTS];
            all[skin::OWN] = Some(skin::load());
            all[skin::DEFAULT] = Some(skin::default_skin());
            all
        },
        skin_dirty: vec![skin::OWN, skin::DEFAULT],
        shapes,
        // La copie de l'atlas (96 Mo) ne sert qu'a l'export.
        atlas: img,
        seed_text: arg("--seed").unwrap_or_default(),
        new_mode: 0,
        new_difficulty: shared::rules::NORMAL,
        new_cheats: false,
        world: arg("--world").unwrap_or_else(|| "monde".to_string()),
        quit: false,
        showcase: false,
        tour: 330.0,
        terre_posee: false,
        library: None,
        ext_page: None,
        packs_page: None,
        skin: None,
        touch: touch::Touch::new(std::env::var_os("EPICUBE_TACTILE").is_some()),
        osk: osk::Osk::default(),
        pad: pad::Pad::new(),
        shelf: None,
        saves_open: false,
        doomed: None,
        renaming: None,
        browser: None,
        modes: Vec::new(),
        friends: friends::Friends::new(None),
        host: HostForm { pick: 0, visibility: 0, world: String::new() },
        reglages: None,
        relectures: None,
        party: None,
        party_dir: None,
    };

    if gfx.software {
        shell.error = Some("Aucun pilote de carte graphique trouve : le jeu tourne en rendu logiciel, tres lent. Installez le pilote de votre carte graphique.".to_string());
    }

    // Les amis du joueur le voient « en jeu » tant que le jeu tourne.
    let token = shell.account.as_ref().filter(|a| !a.expired).map(|a| a.token.clone());
    friends::start_presence(token.clone());
    shell.friends = friends::Friends::new(token);
    // Demarrage direct, sans passer par le menu.
    let demo = std::env::var("EPICUBE_DEMO").ok();
    if let Some(a) = arg("--connect") {
        let addr = if a.contains(':') { a } else { format!("{a}:{}", shared::DEFAULT_PORT) };
        shell.connect(&addr);
    } else if let Some(mode) = arg("--heberger") {
        // Heberge directement une partie de ce mode : « --heberger uhc », avec « --prive » pour une partie privee.
        shell.modes = modes::available();
        match shell.modes.iter().position(|m| m.id == mode) {
            Some(pick) => {
                // « --prive » : reservee aux amis.
                (shell.host.pick, shell.host.visibility) = (pick, u8::from(flag("--prive")));
                // Sans « --world », on reprend le monde d'origine du mode : « monde » pour la survie.
                shell.host.world = arg("--world").unwrap_or_else(|| if mode == "survie" { "monde".to_string() } else { mode.clone() });
                shell.host_party();
            }
            None => eprintln!("Mode de jeu inconnu : {mode}"),
        }
    } else if flag("--solo") || demo.as_deref().is_some_and(|d| !matches!(d, "parametres" | "image" | "rendu" | "performances" | "accessibilite" | "son" | "controles" | "manette" | "skin" | "skins" | "multijoueur" | "sauvegardes" | "renommer" | "prive" | "amis" | "heberger" | "pause-partie" | "titre" | "jouer" | "extensions" | "extensions-magasin" | "captures" | "captures-image" | "captures-supprimer" | "relectures") && !d.starts_with("reglages") && !d.starts_with("relecture")) {
        shell.start_solo();
    }
    match demo.as_deref() {
        // L'emaki, deroule a moitie (rouleau de l'histoire, ou de l'aventure).
        Some(d @ ("emaki" | "emaki-aventure")) => {
            use shared::emaki as em;
            let mut p = em::Progress::default();
            for (i, e) in em::ALL.iter().enumerate() {
                if e.parent.is_none() || (i % 3 != 2 && !e.key.ends_with("enter_the_end") && !e.key.ends_with("kill_all_mobs")) {
                    p.done.insert(e.key.to_string(), true);
                }
            }
            p.done.remove("story/follow_ender_eye");
            p.bits.insert("adventure/kill_all_mobs".into(), 0x3F_FFFF);
            if let Some(g) = shell.game.as_mut() {
                g.emaki = Some(p);
            }
            shell.screen = Screen::Emaki;
            shell.emaki_tab = if d == "emaki" { 0 } else { 1 };
        }
        // Le carnet du pelerin, garni a la main (onglet general, objets ou creatures).
        Some(d @ ("stats" | "stats-objets" | "stats-creatures")) => {
            use shared::kiroku as k;
            let mut st = k::Stats::default();
            for (i, (id, _, _, unit)) in k::CUSTOM.iter().enumerate() {
                let v = (i as u64 * 7919 + 13) % 997;
                st.set(*id, match unit { k::Unit::Time => v * 2400, k::Unit::Distance => v * 1250, k::Unit::Damage => v * 3, k::Unit::Count => v });
            }
            for (n, id) in [shared::items::TOOL_BASE + 2, shared::items::BREAD, shared::blocks::STONE, shared::blocks::LOG, shared::items::ARROW].iter().enumerate() {
                for col in 0..6 {
                    st.item(*id, col, ((n * 37 + col * 11) % 60) as u32);
                }
            }
            for (kind, a, b) in [(shared::mobs::ZOMBIE, 42, 3), (shared::mobs::SKELETON, 17, 5), (shared::mobs::PIG, 8, 0)] {
                st.mobs.insert(kind, [a, b]);
            }
            if let Some(g) = shell.game.as_mut() {
                g.kiroku = Some(st);
            }
            shell.screen = Screen::Stats;
            shell.stats_tab = match d { "stats-objets" => 1, "stats-creatures" => 2, _ => 0 };
        }
        Some("multijoueur") => shell.open_multi(),
        // C18 : la galerie des captures, depuis l'ecran titre ; « captures-image » : la plus recente en grand ;
        // « captures-supprimer » : et la confirmation de sa suppression.
        Some(d @ ("captures" | "captures-image" | "captures-supprimer")) => {
            let mut g = shashin::Galerie::open(Screen::Title);
            if d != "captures" {
                g.show(0);
                g.confirm = d == "captures-supprimer";
            }
            shell.galerie = Some(g);
            shell.screen = Screen::Captures;
        }
        // Vague 6 : l'ecran des relectures ; « relecture » regarde la plus recente (« relecture:commandes:... » y joue
        // des gestes, comme une partie).
        Some("relectures") => shell.open_relectures(),
        Some(d) if d.starts_with("relecture") => {
            shell.open_relectures();
            let first = shell.relectures.as_ref().and_then(|l| l.fiches.first()).map(|f| f.chemin.clone());
            match first {
                Some(p) => shell.start_replay(&p, 0, None),
                None => eprintln!("Aucune relecture dans le dossier {}", relecture::DIR),
            }
            if let Some(g) = shell.game.as_mut() {
                g.demo = d.strip_prefix("relecture:").map(str::to_string);
            }
            shell.showcase = true;
        }
        // L'ecran Jouer entier, tel que l'ouvre le bouton « Jouer » du titre.
        Some("jouer") => shell.open_play(),
        // Les reglages de la partie (la roue dentee), pour la survie ; « reglages-permissions » sur leur rubrique.
        // « reglages-mode-uhc » : ceux d'un mode de jeu, sur la rubrique du mode.
        Some(d) if d.starts_with("reglages") => {
            shell.open_play();
            let id = d.strip_prefix("reglages-mode-");
            shell.open_reglages(id.and_then(|id| shell.modes.iter().position(|m| m.id == id)).unwrap_or(0));
            if let (Some(p), Some(_)) = (shell.reglages.as_mut(), id) {
                p.cat = p.cats.len() - 1;
            }
            if let Some(p) = shell.reglages.as_mut() {
                p.cat = match d {
                    "reglages-permissions" => 2,
                    "reglages-commandes" => 3,
                    "reglages-creatures" => 6,
                    _ => p.cat,
                };
            }
        }
        // L'ecran Jouer, la liste des parties sauvegardees ouverte.
        Some("sauvegardes") => {
            shell.open_multi();
            shell.saves_open = true;
        }
        // La disquette, la premiere partie en train d'etre renommee.
        Some("renommer") => {
            shell.open_play();
            shell.saves_open = true;
            if let Some(m) = shell.modes.get(shell.host.pick) {
                if let Some(first) = saves::list(&m.id, &m.name).first() {
                    shell.renaming = Some((first.world.clone(), format!("{} - le retour", first.name)));
                    shell.field = 0;
                }
            }
        }
        // L'ecran Jouer, l'interrupteur sur « privee ».
        Some("prive") => {
            shell.open_multi();
            shell.host.visibility = 1;
        }
        Some("amis") => {
            // La barre des amis, depliee : sur l'ecran Jouer, ou en partie si l'on en heberge une.
            if shell.game.is_none() {
                shell.open_multi();
            }
            shell.friends.open = true;
        }
        Some("pause-partie") => shell.screen = Screen::Pause,
        Some("pause") => shell.screen = Screen::Pause,
        Some("sons") => {
            shell.settings.subtitles = true;
            shell.settings.vol_master = 0.0;
        }
        // Une rubrique des parametres.
        Some(d @ ("parametres" | "image" | "rendu" | "performances" | "son" | "controles" | "manette" | "accessibilite" | "extensions" | "extensions-magasin" | "skin" | "skins")) => {
            use parametres::Page as P;
            shell.screen = Screen::Settings;
            let p = match d {
                "image" => P::Image,
                "rendu" => P::Rendu,
                "performances" => P::Performances,
                "son" => P::Son,
                "controles" => P::Commandes,
                "manette" => P::Manette,
                "accessibilite" => P::Accessibilite,
                "extensions" | "extensions-magasin" => P::Extensions,
                "skin" | "skins" => P::Skin,
                _ => P::Jeu,
            };
            parametres::aller(&mut shell, p);
            if let Some(e) = shell.skin.as_mut().filter(|_| d == "skins") {
                e.tab = 1;
                shell.shelf = Some(skinlib::Shelf::open(shell.account.as_ref().map(|a| a.token.clone())));
                shell.field = 1;
            }
            if let Some(e) = shell.ext_page.as_mut().filter(|_| d == "extensions-magasin") {
                e.show_hub();
            }
        }
        // La mini-planete se joue pour de vrai : la souris est capturee et le jeu se met en pause comme d'habitude.
        Some("planete") => {}
        Some(_) => shell.showcase = true,
        None => {}
    }

    // Aides au developpement : EPICUBE_REJOINDRE=adresse entre dans une partie ; EPICUBE_GESTE=frappe,garde,
    // arc,accroupi,marche,course,saut,face,profilage,panorama,survol joue ces gestes tout seul ; EPICUBE_CHAT="ligne;ligne" les envoie.
    if let Ok(addr) = std::env::var("EPICUBE_REJOINDRE") {
        shell.connect(&addr);
        shell.showcase = true;
    }
    let gestes: Vec<String> = std::env::var("EPICUBE_GESTE").map(|g| g.split(',').map(str::to_string).collect()).unwrap_or_default();
    let mut lines: Vec<String> = std::env::var("EPICUBE_CHAT").map(|g| g.split(';').map(str::to_string).collect()).unwrap_or_default();
    let mut geste_t = 0.0f32;

    let mut input = Input::default();

    let mut grabbed = false;
    // G75 : la saisie par methode d'entree (le japonais au clavier), seulement quand le clavier sert a ecrire.
    let mut ime: Option<bool> = None;
    // G16 : la limite d'images quand on ne joue plus : la derniere action du joueur, et la fenetre cachee.
    let mut idle_since = Instant::now();
    let mut hidden = false;
    // n° 76 et 77 : la fenetre au premier plan, la grille des images (la prochaine echeance) et le mode batterie
    // applique aux fils.
    let mut focused = true;
    let mut deadline: Option<Instant> = None;
    let mut battery_on = false;
    // EPICUBE_TACTILE=1 : la souris tient lieu de doigt, pour essayer les commandes tactiles sur un ordinateur.
    let mouse_finger = std::env::var_os("EPICUBE_TACTILE").is_some();
    let mut pointer = (0.0f32, 0.0f32);
    let mut last = Instant::now();
    let mut frame_dt = 1.0f32 / 60.0;
    let bench: Option<f32> = std::env::var("EPICUBE_BENCH").ok().and_then(|v| v.parse().ok());
    let (started, mut bench_last, mut bench_frames) = (Instant::now(), Instant::now(), Vec::<f32>::new());

    let handler = move |event: Event<()>, elwt: &winit::event_loop::EventLoopWindowTarget<()>| {
            elwt.set_control_flow(ControlFlow::Poll);
            match event {
                Event::DeviceEvent { event: DeviceEvent::MouseMotion { delta }, .. } => {
                    if grabbed {
                        input.dx += delta.0 as f32;
                        input.dy += delta.1 as f32;
                    }
                }
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => {
                        shell.settings.save();
                        shell.stop_local();
                        gfx::wait_saves(std::time::Duration::from_secs(15));
                        elwt.exit();
                    }
                    WindowEvent::Occluded(o) => hidden = o,
                    WindowEvent::Resized(s) => {
                        hidden = s.width == 0 || s.height == 0;
                        gfx.resize(s.width, s.height);
                        crisp_scaling(&window);
                    }
                    WindowEvent::Focused(true) => focused = true,
                    WindowEvent::Focused(false) => {
                        focused = false;
                        if shell.screen == Screen::Game && !shell.showcase && shell.settings.pause_focus {
                            shell.screen = Screen::Pause;
                        }
                        input.keys.clear();
                        input.lmb = false;
                        input.rmb = false;
                    }
                    // L'interface se dessine dans les pixels de la surface, qui peut etre plus petite que la fenetre.
                    WindowEvent::CursorMoved { position, .. } => {
                        let at = (position.x as f32 * gfx.res(), position.y as f32 * gfx.res());
                        if mouse_finger {
                            // Essai des commandes tactiles a la souris : elle tient lieu de doigt.
                            pointer = at;
                            shell.touch.moved(0, at.0, at.1, &mut input);
                        } else {
                            input.mouse = at;
                            shell.pad.on = false;
                        }
                    }
                    WindowEvent::Touch(t) => {
                        let (x, y) = (t.location.x as f32 * gfx.res(), t.location.y as f32 * gfx.res());
                        let (w, h) = gfx.size();
                        let s = shell.settings.fit(w, h);
                        shell.pad.on = false;
                        match t.phase {
                            TouchPhase::Started if shell.osk.tap(x, y, w, h, s, &mut input) => shell.touch.on = true,
                            TouchPhase::Started => shell.touch.down(t.id, x, y, shell.playing(), w, h, s, &shell.settings.controls.clone(), &mut input),
                            TouchPhase::Moved => shell.touch.moved(t.id, x, y, &mut input),
                            TouchPhase::Ended | TouchPhase::Cancelled => shell.touch.up(t.id, &mut input),
                        }
                    }
                    WindowEvent::MouseWheel { delta, .. } => {
                        let y = match delta {
                            MouseScrollDelta::LineDelta(_, y) => y,
                            MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                        };
                        // G21 : la molette (MouseHandler.onScroll) : un cran par evenement en defilement discret, fois
                        // la sensibilite.
                        let y = if shell.settings.discrete_scroll { y.signum() } else { y };
                        input.scroll += y * shell.settings.wheel_sens;
                    }
                    WindowEvent::MouseInput { state, button: MouseButton::Left, .. } if mouse_finger => {
                        let (w, h) = gfx.size();
                        let s = shell.settings.fit(w, h);
                        if state == ElementState::Pressed && shell.osk.tap(pointer.0, pointer.1, w, h, s, &mut input) {
                        } else if state == ElementState::Pressed {
                            shell.touch.down(0, pointer.0, pointer.1, shell.playing(), w, h, s, &shell.settings.controls.clone(), &mut input);
                        } else {
                            shell.touch.up(0, &mut input);
                        }
                    }
                    WindowEvent::MouseInput { state, button, .. } => {
                        let down = state == ElementState::Pressed;
                        shell.pad.on = false;
                        // G21 : sur Mac, Ctrl + clic fait un clic droit (reglage « Ctrl + clic »), jusqu'au relachement.
                        let ctrl = input.down(KeyCode::ControlLeft) || input.down(KeyCode::ControlRight);
                        let button = if button == MouseButton::Left && cfg!(target_os = "macos") && shell.settings.ctrl_click && ((down && ctrl) || (!down && input.ctrl_right)) {
                            input.ctrl_right = down;
                            MouseButton::Right
                        } else {
                            button
                        };
                        match button {
                            MouseButton::Left => {
                                input.lmb = down;
                                input.lmb_click |= down;
                            }
                            MouseButton::Right => {
                                input.rmb = down;
                                input.rmb_click |= down;
                            }
                            MouseButton::Middle => {
                                input.mmb = down;
                                input.mmb_click |= down;
                            }
                            _ => {}
                        }
                    }
                    // G75 : le texte compose par la methode d'entree (kana, kanji) arrive d'un bloc.
                    WindowEvent::Ime(winit::event::Ime::Commit(txt)) => input.text.push_str(&txt),
                    WindowEvent::KeyboardInput { event: key, .. } => {
                        if key.state == ElementState::Pressed {
                            if key.logical_key == Key::Named(NamedKey::Backspace) {
                                input.backspace += 1;
                            } else if let Some(txt) = &key.text {
                                input.text.push_str(txt);
                            }
                        }
                        // La touche « retour » d'un telephone, d'une telecommande : comme Echap.
                        if key.state == ElementState::Pressed && matches!(key.logical_key, Key::Named(NamedKey::BrowserBack | NamedKey::GoBack)) {
                            input.pressed.push(KeyCode::Escape);
                        }
                        if let PhysicalKey::Code(code) = key.physical_key {
                            if key.state == ElementState::Pressed {
                                if !key.repeat {
                                    input.pressed.push(code);
                                    // La lettre que porte cette touche sur ce clavier.
                                    if let Key::Character(ch) = &key.logical_key {
                                        if ch.chars().count() == 1 {
                                            input.typed.push((code, ch.to_uppercase()));
                                        }
                                    }
                                }
                                input.keys.insert(code);
                            } else {
                                input.keys.remove(&code);
                            }
                        }
                    }
                    WindowEvent::RedrawRequested => {
                        let now = Instant::now();
                        // Le temps mesure entre deux images tremble de quelques millisecondes alors que l'ecran,
                        // lui, les montre a intervalles reguliers : on le lisse, sinon le decor tressaute.
                        let raw = (now - last).as_secs_f32().min(0.05);
                        frame_dt = if (raw - frame_dt).abs() > 0.012 { raw } else { frame_dt * 0.85 + raw * 0.15 };
                        let dt = frame_dt;
                        last = now;
                        if (!gestes.is_empty() || !lines.is_empty()) && shell.game.as_ref().is_some_and(|g| g.joined) {
                            use controls::Act;
                            let before = geste_t;
                            geste_t += dt;
                            let has = |g: &str| gestes.iter().any(|x| x == g);
                            let k = shell.settings.controls.clone();
                            if before < 1.0 && geste_t >= 1.0 {
                                if let Some(g) = shell.game.as_mut() {
                                    for line in lines.drain(..) {
                                        g.net.send(ClientMsg::Chat { text: line });
                                    }
                                }
                            }
                            // « profilage » : F3 + L, comme au clavier.
                            if has("profilage") && before < 1.0 && geste_t >= 1.0 {
                                if let Some(g) = shell.game.as_mut() {
                                    g.f3_combo(KeyCode::KeyL);
                                }
                            }
                            // « survol » : la souris sur la premiere case de la barre, dans l'inventaire ouvert (son infobulle).
                            if has("survol") && geste_t >= 2.0 {
                                input.mouse = (gfx.size().0 * 0.276, gfx.size().1 * 0.704);
                            }
                            // « capture » : F2, a la taille des reglages, une fois les chunks apparus (8 s).
                            if has("capture") && before < 8.0 && geste_t >= 8.0 {
                                input.pressed.push(k.key(Act::Screenshot));
                            }
                            // « panorama » : F3 + F2, la capture panoramique, une fois les chunks apparus (8 s).
                            if has("panorama") && before < 8.0 && geste_t >= 8.0 {
                                if let Some(g) = shell.game.as_mut() {
                                    g.f3_combo(KeyCode::F2);
                                }
                            }
                            // « face » : quelques pas, puis demi-tour pour faire face a qui regarde.
                            let walking = has("face") && geste_t > 1.5 && geste_t < 2.4;
                            if has("face") && before < 2.4 && geste_t >= 2.4 {
                                if let Some(g) = shell.game.as_mut() {
                                    g.yaw += std::f32::consts::PI * if has("profil") { 0.5 } else { 1.0 };
                                }
                            }
                            // « dos » et « devant » : la vue exterieure.
                            if let Some(g) = shell.game.as_mut() {
                                if has("dos") {
                                    g.cam = 1;
                                } else if has("devant") {
                                    g.cam = 2;
                                }
                            }
                            let acting = !has("face") || geste_t > 3.0;
                            let mut hold = |key: KeyCode, on: bool| {
                                if on {
                                    input.keys.insert(key);
                                } else {
                                    input.keys.remove(&key);
                                }
                            };
                            hold(k.key(Act::Forward), walking || (acting && (has("marche") || has("course"))));
                            hold(k.key(Act::Sprint), acting && has("course"));
                            hold(k.key(Act::Down), acting && has("accroupi"));
                            hold(k.key(Act::Jump), acting && has("saut"));
                            input.rmb = acting && (has("garde") || has("arc"));
                            if acting && has("frappe") && (before % 0.9) > (geste_t % 0.9) {
                                input.lmb_click = true;
                            }
                        }
                        {
                            let (playing, s) = (shell.playing(), shell.settings.fit(gfx.size().0, gfx.size().1));
                            let keys = shell.settings.controls.clone();
                            shell.touch.apply(&mut input, &keys, playing, s);
                            let (w, h) = gfx.size();
                            // La page « Manette » attend un bouton : il ne doit rien faire d'autre.
                            shell.pad.set_capture(shell.pad_rebinding.is_some());
                            shell.pad.strength = shell.settings.vibrations;
                            shell.pad.poll();
                            let binds = shell.settings.pad.clone();
                            shell.pad.apply(&mut input, &keys, &binds, playing, dt, w, h, s, &mut shell.osk);
                        }
                        // Au doigt, on joue sans capturer de curseur.
                        let playing = grabbed || (shell.touch.on && shell.playing());
                        shell.frame(dt, &input, &mut gfx, &window, playing);
                        // Erreur du moteur graphique : on quitte la partie avec un message, au lieu de fermer le jeu.
                        if let Some(fault) = gfx.take_fault() {
                            let first = fault.lines().find(|l| !l.trim().is_empty()).unwrap_or("").trim().to_string();
                            let _ = std::fs::write(CRASH_FILE, format!("Epicube Craft ({} {})\nErreur graphique\nRendu : {}\n\n{fault}\n", std::env::consts::OS, std::env::consts::ARCH, gfx.backend));
                            if shell.game.is_some() {
                                shell.leave(&mut gfx);
                            }
                            shell.error = Some(if gfx.software {
                                format!("Erreur graphique ({first}). Aucun pilote de carte graphique n'est installe : installez-le, puis relancez le jeu.")
                            } else {
                                format!("Erreur graphique ({first}). Mettez a jour le pilote de votre carte graphique.")
                            });
                        }
                        // Mode mesure : cadence libre, quelques secondes de chauffe, puis le compte rendu.
                        if let Some(secs) = bench {
                            if std::env::var("EPICUBE_FULL").is_ok() && window.fullscreen().is_none() {
                                window.set_fullscreen(Some(Fullscreen::Borderless(None)));
                            }
                            gfx.set_vsync(false);
                            if let Some(k) = std::env::var("EPICUBE_SCALE").ok().and_then(|v| v.parse().ok()) {
                                gfx.set_scale(k);
                            }
                            let t = started.elapsed().as_secs_f32();
                            if t > BENCH_WARMUP {
                                if bench_frames.is_empty() {
                                    prof::start();
                                    gfx.gpu_times.clear();
                                    gfx.gpu_steps();
                                }
                                bench_frames.push((now - bench_last).as_secs_f32());
                            }
                            bench_last = now;
                            if t > BENCH_WARMUP + secs {
                                let (w, h) = gfx.size();
                                println!("Mesure ({w} x {h}, {} chunks charges, {} dessines, {} triangles de terrain)", gfx.meshes.len(), gfx.drawn.0, gfx.drawn.1);
                                print!("{}", prof::report(&mut bench_frames[1..]));
                                let g = &mut gfx.gpu_times;
                                if !g.is_empty() {
                                    g.sort_unstable_by(f32::total_cmp);
                                    let avg = g.iter().sum::<f32>() / g.len() as f32;
                                    let p99 = g[(g.len() * 99 / 100).min(g.len() - 1)];
                                    println!("Carte graphique : {avg:.2} ms par image en moyenne, 1 % les plus lentes {p99:.2} ms, pire {:.2} ms ({} images)", g[g.len() - 1], g.len());
                                }
                                for (name, ms) in gfx.gpu_steps() {
                                    println!("  carte : {name:<22} {ms:.3} ms");
                                }
                                if let Some(g) = shell.game.as_ref() {
                                    println!("Serveur : {:.1} ticks/s, {:.2} ms par tick", g.server_tps, g.server_mspt);
                                }
                                let (used, kept) = gfx.terrain_bytes();
                                println!("Terrain dans la carte : {:.1} Mo utilises, {:.1} Mo reserves", used as f64 / 1e6, kept as f64 / 1e6);
                                let (quads, full) = gfx.terrain_faces();
                                println!("Faces du terrain : {quads}, dont {:.1} % en quatre sommets", full as f64 * 100.0 / quads.max(1) as f64);
                                let (tiles, quads, runs) = gfx.far_stats();
                                println!("Terrain lointain : {tiles} tuiles, {quads} quads dessines en {runs} appels, {:.1} Mo, {} en attente", gfx.far_bytes() as f64 / 1e6, gfx.far.pending());
                                if let Some(t) = gfx.far.complete {
                                    println!("Terrain lointain complet en {t:.1} s");
                                }
                                shell.stop_local();
                                std::process::exit(0);
                            }
                        }
                        if !input.pressed.is_empty() || !input.keys.is_empty() || input.dx != 0.0 || input.dy != 0.0 || input.lmb || input.rmb || input.scroll != 0.0 {
                            idle_since = Instant::now();
                        }
                        input.pressed.clear();
                        input.text.clear();
                        input.typed.clear();
                        input.backspace = 0;
                        input.dx = 0.0;
                        input.dy = 0.0;
                        input.scroll = 0.0;
                        input.lmb_click = false;
                        input.rmb_click = false;
                        input.mmb_click = false;
                        // Limite d'images : on dort jusqu'a l'echeance, sans la depasser.
                        // G16 : la fenetre cachee, 10 images ; sans rien toucher, 30 apres une minute, 10 apres dix (InactivityFpsLimiter).
                        let idle = idle_since.elapsed().as_secs();
                        let rest = if hidden || (shell.settings.idle_afk && idle >= 600) {
                            10
                        } else if shell.settings.idle_afk && idle >= 60 {
                            30
                        } else {
                            0
                        };
                        let mut fps_cap = match (shell.settings.fps_max, rest) {
                            (0, r) => r,
                            (f, 0) => f,
                            (f, r) => f.min(r),
                        };
                        // n° 77, comme Horizon : le mode batterie, 60 images en partie, 30 dans les menus ou au second
                        // plan, et la moitie des fils de travail.
                        if shell.settings.battery {
                            fps_cap = battery_cap(fps_cap, shell.screen == Screen::Game && focused);
                        }
                        if battery_on != shell.settings.battery {
                            battery_on = shell.settings.battery;
                            shared::fils::batterie(battery_on);
                        }
                        shell.dyn_res.frame(now.elapsed().as_secs_f32(), if fps_cap > 0 { fps_cap } else { 60 });
                        gfx.note_work(now.elapsed().as_secs_f32());
                        if fps_cap > 0 && bench.is_none() {
                            let frame = Duration::from_secs_f64(1.0 / fps_cap as f64);
                            if shell.settings.precise_pacing {
                                // Comme Minecraft : on dort, puis on attend activement les 300 dernieres µs.
                                deadline = None;
                                let spent = now.elapsed();
                                if spent + Duration::from_micros(300) < frame {
                                    std::thread::sleep(frame - spent - Duration::from_micros(300));
                                }
                                while now.elapsed() < frame {
                                    std::hint::spin_loop();
                                }
                            } else {
                                // n° 76, comme Horizon : on dort toute l'attente, sans faire tourner un coeur pour
                                // rien ; les images tombent sur une grille fixe, et un reveil en retard ne fait pas
                                // baisser la cadence.
                                let next = next_slot(deadline, Instant::now(), frame, now);
                                if let Some(wait) = next.checked_duration_since(Instant::now()) {
                                    std::thread::sleep(wait);
                                }
                                deadline = Some(next);
                            }
                        } else {
                            deadline = None;
                        }
                        if shell.quit {
                            shell.settings.save();
                            shell.stop_local();
                            gfx::wait_saves(std::time::Duration::from_secs(15));
                            elwt.exit();
                        }
                        // G75 : pendant le jeu, les touches restent des commandes : la methode d'entree ne s'ouvre
                        // que dans le tchat, les panneaux, les livres et les menus.
                        let writing = !shell.playing();
                        if ime != Some(writing) {
                            window.set_ime_allowed(writing);
                            ime = Some(writing);
                        }
                        let want = shell.want_grab();
                        if want != grabbed {
                            grabbed = set_grab(&window, want);
                            if !grabbed {
                                input.lmb = false;
                                input.rmb = false;
                            }
                        }
                    }
                    _ => {}
                },
                // Le systeme peut retirer la surface d'affichage, puis la rendre.
                Event::Suspended => {
                    gfx.suspend();
                    if shell.screen == Screen::Game && !shell.showcase {
                        shell.screen = Screen::Pause;
                    }
                }
                Event::Resumed => gfx.resume(),
                Event::AboutToWait => window.request_redraw(),
                _ => {}
            }
        };
    demarrage::step("boucle d'événements");
    drive(event_loop, handler);
}

/// Un chunk recu, decode, avec les cases a suivre a part (dans l'ordre : bannieres, panneaux, tana, kusudama,
/// hotarubukuro, toro, jubako, tetes), par leur indice dans le chunk.
pub(crate) struct Decoded {
    pub chunk: Chunk,
    pub marks: [Vec<u32>; 8],
}

/// Decode un chunk recu et releve ses cases a suivre : assez long (un tiers de milliseconde), d'ou le fil reseau.
pub(crate) fn decode_chunk(data: &[u8]) -> Option<Decoded> {
    Chunk::decode(data).map(found_marks)
}

/// Les cases d'un chunk a dessiner a part (bannieres, panneaux...), cherchees hors du fil de l'image.
/// n° 140 : le dernier monde confie a `server::preparer` (le menu demande le sien a chaque image).
static LAST_PREPARED: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());

/// n° 140 : prepare un monde existant (rien pour un monde a creer) avant qu'on y entre ; `mods` : ceux de la
/// partie, lus par le fil de preparation.
/// `mods` ne se fait qu'une fois par monde : le menu l'appelle a chaque image.
pub(crate) fn prepare_world<F: FnOnce() -> Vec<shared::mods::Pack> + Send + 'static>(name: &str, mods: impl FnOnce() -> F) {
    if LAST_PREPARED.lock().map_or(true, |mut l| std::mem::replace(&mut *l, name.to_string()) == name) {
        return;
    }
    let dir = PathBuf::from(saves::DIR).join(name);
    if dir.join("monde.bin").exists() {
        // La graine telle que la calculent `start_solo` et `host_party`.
        let label = std::fs::read_to_string(dir.join("graine.txt")).ok();
        let seed = label.as_deref().and_then(|t| t.trim().parse::<i64>().ok()).map(shared::seed::fold).unwrap_or(1337);
        server::preparer(dir, seed, mods());
    }
}

pub(crate) fn found_marks(chunk: Chunk) -> Decoded {
    let marks = marques(&chunk);
    Decoded { chunk, marks }
}

/// Les cases a dessiner a part d'un chunk, par sorte (voir `Decoded`).
fn marques(chunk: &Chunk) -> [Vec<u32>; 8] {
    let (lo, hi) = (shared::dyes::banner(0), shared::dyes::wall_banner(15));
    let (slo, shi) = (shared::woods::sign(0), shared::woods::wall_ema(shared::woods::TAKE));
    let kind = |b: B| {
        Some(if (lo..=hi).contains(&b) {
            0
        } else if ((slo..=shi).contains(&b) || b >= shared::registre::PAYS) && shared::woods::is_sign(b) {
            1
        } else if shows_items(b) {
            2
        } else if b == shared::flowers::KUSUDAMA {
            3
        } else if b == blocks::HOTARUBUKURO {
            4
        } else if b == shared::toro::TORO {
            5
        } else if shared::jubako::is(b) {
            6
        } else if shared::dokuro::is(b) {
            7
        } else {
            return None;
        })
    };
    let mut marks: [Vec<u32>; 8] = Default::default();
    // Plage par plage : une tranche d'air ou de pierre se saute d'un coup, une plage d'un meme bloc ne se juge qu'une fois.
    let mut i = 0u32;
    chunk.b.runs(|b, len| {
        if let Some(k) = kind(b) {
            marks[k].extend(i..i + len as u32);
        }
        i += len as u32;
    });
    marks
}

/// Fait tourner la boucle d'evenements jusqu'a la fermeture du jeu.
fn drive(event_loop: EventLoop<()>, handler: impl FnMut(Event<()>, &winit::event_loop::EventLoopWindowTarget<()>)) {
    event_loop.run(handler).expect("boucle d'evenements");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// n° 139 : le temps de chaque etape de la fabrication des textures (ignore : `--ignored --nocapture`).
    #[test]
    #[ignore]
    fn chrono_textures() {
        for _ in 0..2 {
            let t = Instant::now();
            let lap = |what: &str, t: &mut Instant| {
                println!("{what} : {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
                *t = Instant::now();
            };
            let mut t0 = t;
            let mut img = atlas::build();
            lap("atlas", &mut t0);
            let mut models = models::build(&mut img);
            lap("modeles", &mut t0);
            texres::clear_hd();
            let _ = packs::apply(&mut img, &mut models);
            let _ = assets::load(Path::new(assets::DIR), &mut img, &mut models);
            lap("packs et fichiers", &mut t0);
            let mut shapes = items3d::build(&mut img);
            let _ = items3d::load(Path::new(assets::DIR), &mut img, &mut shapes);
            lap("objets", &mut t0);
            items3d::icons(&mut img, &shapes);
            lap("icones", &mut t0);
            nobori::set_shield_icon(&shapes);
            ezu::set_palette(&img);
            ema::set_colors(&img, &models);
            lap("palettes", &mut t0);
            texres::make_relief(&img);
            lap("relief", &mut t0);
            texres::apply(&mut img);
            lap("resolution", &mut t0);
            println!("en tout : {:.0} ms", t.elapsed().as_secs_f64() * 1000.0);
        }
    }

    /// n° 76 : les images tombent sur une grille fixe ; un reveil en retard ne decale pas la suivante.
    #[test]
    fn images_sur_une_grille() {
        let t = Instant::now();
        let f = Duration::from_millis(10);
        let a = next_slot(None, t, f, t);
        assert_eq!(a, t + f);
        // Reveil 2 ms en retard, image courte : la suivante reste sur la grille.
        assert_eq!(next_slot(Some(a), a + Duration::from_millis(3), f, a + Duration::from_millis(2)), t + f * 2);
        // Une image trop longue (25 ms) : la premiere case de la grille apres maintenant.
        assert_eq!(next_slot(Some(a), a + Duration::from_millis(25), f, a), t + f * 4);
        // Un arret d'une seconde : la grille repart.
        let late = a + Duration::from_secs(1);
        assert_eq!(next_slot(Some(a), late, f, late), late + f);
    }

    /// n° 77 : le mode batterie ne fait que baisser la limite.
    #[test]
    fn mode_batterie() {
        assert_eq!(battery_cap(0, true), 60);
        assert_eq!(battery_cap(144, true), 60);
        assert_eq!(battery_cap(30, true), 30);
        assert_eq!(battery_cap(144, false), 30);
        assert_eq!(battery_cap(10, false), 10);
    }

    /// Les cases a dessiner a part se trouvent plage par plage comme case par case : bannieres, panneaux, et une
    /// tranche entiere d'un meme bloc.
    #[test]
    fn marques_par_plages() {
        let mut c = shared::gen::generate(0, shared::gen::Seed::current(3), 2, 5);
        c.b[idx(3, 140, 4)] = shared::dyes::banner(2);
        c.b[idx(4, 140, 4)] = shared::dyes::banner(2);
        c.b[idx(9, 200, 1)] = shared::woods::sign(0);
        c.b[idx(0, 2, 0)] = shared::toro::TORO;
        for i in 16 * 4096..17 * 4096 {
            c.b[i] = blocks::HOTARUBUKURO;
        }
        // Case par case, comme avant.
        let (lo, hi) = (shared::dyes::banner(0), shared::dyes::wall_banner(15));
        let (slo, shi) = (shared::woods::sign(0), shared::woods::wall_ema(shared::woods::TAKE));
        let mut want: [Vec<u32>; 8] = Default::default();
        for (i, b) in c.b.iter().enumerate() {
            let k = if (lo..=hi).contains(b) {
                0
            } else if ((slo..=shi).contains(b) || *b >= shared::registre::PAYS) && shared::woods::is_sign(*b) {
                1
            } else if shows_items(*b) {
                2
            } else if *b == shared::flowers::KUSUDAMA {
                3
            } else if *b == blocks::HOTARUBUKURO {
                4
            } else if *b == shared::toro::TORO {
                5
            } else if shared::jubako::is(*b) {
                6
            } else if shared::dokuro::is(*b) {
                7
            } else {
                continue;
            };
            want[k].push(i as u32);
        }
        let got = found_marks(c);
        assert_eq!(got.marks, want);
        assert_eq!(got.marks[0].len(), 2);
        assert_eq!(got.marks[1].len(), 1);
        assert_eq!(got.marks[4].len(), 4096);
        assert_eq!(got.marks[5].len(), 1);
    }

    /// Lot F6 : une capture d'ecran porte sa date et son heure, et ne recouvre jamais la precedente.
    #[test]
    fn screenshots_are_named_by_date() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../target/essai-captures-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        // 5 decembre 2026, 14:03:22 (temps universel).
        let t = std::time::UNIX_EPOCH + std::time::Duration::from_secs(1_796_479_402);
        let first = capture_path(&dir, t);
        assert_eq!(first.file_name().unwrap(), "2026-12-05_14.03.22.png");
        std::fs::write(&first, b"x").unwrap();
        assert_eq!(capture_path(&dir, t).file_name().unwrap(), "2026-12-05_14.03.22_1.png");
        assert_eq!(capture_path(&dir, std::time::UNIX_EPOCH).file_name().unwrap(), "1970-01-01_00.00.00.png");
        let _ = std::fs::remove_dir_all(&dir);
    }
}

/// G12 : la categorie de son d'un numero de `shared::proto::SOUND_CATS`.
fn sound_cat(cat: u8) -> audio::Cat {
    use audio::Cat;
    match cat {
        1 | 2 => Cat::Records,
        3 => Cat::Weather,
        4 => Cat::Blocks,
        5 => Cat::Hostile,
        6 => Cat::Neutral,
        7 | 9 => Cat::Players,
        8 => Cat::Ambient,
        _ => Cat::Ui,
    }
}

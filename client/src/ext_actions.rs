//! Vague 5 du plan des extensions (`docs/plan-extensions.md`) : les extensions qui agissent comme le joueur (C15),
//! le chat (C16) et les effets montres chez soi seulement (C17).
//!
//! Une extension n'agit que si son extension.json le dit (`"actions": true`), et seulement sur un serveur qui le
//! permet (la regle `extensions_agissantes`) ; en solo, toujours. Elle agit au rythme d'un joueur : vingt gestes par
//! seconde au plus, toutes extensions comprises, mis en file ; le serveur juge chacun comme s'il venait du joueur.
//! Ses gestes de jeu passent par les touches et les clics du joueur, que le jeu traite comme les siens (le temps de
//! recharge d'une arme, la portee, la prevision d'un bloc pose).

use crate::extensions::{eop, num, yaw_of, Io, Layout};
use crate::{controls, App, Input};
use shared::proto::SlotRef;
use std::cell::RefCell;
use shared::proto::ClientMsg;
use shared::script::Val;
use std::collections::VecDeque;
use winit::keyboard::KeyCode;

/// Les gestes du joueur qu'une extension peut faire : les noms qu'elle ecrit.
pub const GESTURES: [&str; 11] = ["avancer", "reculer", "gauche", "droite", "sauter", "courir", "accroupir", "attaquer", "utiliser", "jeter", "mains"];
const ATTACK: u8 = 7;
const USE: u8 = 8;

/// Gestes par seconde, toutes extensions comprises, et ce qu'une file peut attendre.
pub const RATE: f32 = 20.0;
pub const MAX_QUEUE: usize = 512;

/// Une action en file, faite a son tour.
#[derive(Clone, Debug, PartialEq)]
pub enum Act {
    /// Un geste d'une image : une touche ou un clic du joueur.
    Press(u8),
    Click { slot: SlotRef, right: bool, shift: bool },
    /// Une touche sur une case d'un ecran : 0 a 8 l'echange avec la barre rapide ; `KEY_OFFHAND`, la main gauche.
    Swap { slot: SlotRef, key: u8 },
    Select(u8),
    /// Poser contre la face d'un bloc (coordonnees du monde ; faces comme `ext_monde::FACES`).
    Place { pos: [i32; 3], face: u8 },
    Attack(u32),
    Say(String),
    Trade(u8),
    /// Fabriquer une recette depuis l'inventaire, ou en remplir la grille (`all` : autant que possible).
    Craft { recipe: shared::items::Id, fill: bool, all: bool },
}

impl Act {
    /// Ce que coute l'action dans le rythme : une ligne du chat en vaut dix (deux par seconde au plus).
    fn cost(&self) -> f32 {
        match self {
            Act::Say(_) => 10.0,
            _ => 1.0,
        }
    }
}

pub fn gesture(a: &[Val], i: usize) -> Result<u8, String> {
    match a.get(i) {
        Some(Val::Str(w)) => GESTURES.iter().position(|g| g == w).map(|p| p as u8).ok_or_else(|| format!("geste « {w} » inconnu ({})", GESTURES.join(", "))),
        _ => Err(format!("un geste est attendu ({})", GESTURES.join(", "))),
    }
}

/// Une case, par son nom (`slot:4`, `cont:12`, `armure:1`...).
pub fn slot(a: &[Val], i: usize) -> Result<SlotRef, String> {
    match a.get(i) {
        Some(Val::Str(w)) => crate::ext_contenu::slot_of(w).ok_or_else(|| format!("case « {w} » inconnue")),
        _ => Err("une case est attendue (slot:0 à slot:35, cont:i, grille:i, resultat, armure:1 à 4, main-gauche)".into()),
    }
}

/// La touche du joueur pour un geste qui en est une.
fn key_of(c: &controls::Controls, g: u8) -> Option<KeyCode> {
    use controls::Act as A;
    Some(c.key(match g {
        0 => A::Forward,
        1 => A::Back,
        2 => A::Left,
        3 => A::Right,
        4 => A::Jump,
        5 => A::Sprint,
        6 => A::Down,
        9 => A::Drop,
        10 => A::SwapHands,
        _ => return None,
    }))
}

/// Ce que les extensions demandent a la file d'actions et au chat, hors d'une image.
#[derive(Default)]
pub struct Acts {
    pub queue: VecDeque<Act>,
    /// Les gestes d'une image a jouer a la prochaine.
    pub presses: Vec<u8>,
    tokens: f32,
    last: f32,
}

impl Acts {
    pub fn push(&mut self, a: Act) -> Result<(), String> {
        if self.queue.len() >= MAX_QUEUE {
            return Err(format!("trop d'actions en attente ({MAX_QUEUE} au plus)"));
        }
        self.queue.push_back(a);
        Ok(())
    }
}

impl App {
    /// Les gestes que les extensions font a cette image : leurs touches et leurs clics, mis a ceux du joueur. Seulement
    /// en jeu (la souris prise) ; ailleurs, ils se perdent.
    pub(crate) fn ext_inject(&mut self, inp: &Input, grabbed: bool) -> Option<Input> {
        let (hold, look) = {
            let rt = self.ext.borrow();
            (rt.layout.hold, rt.layout.look)
        };
        let presses = std::mem::take(&mut self.ext.borrow().io.acts.borrow_mut().presses);
        if hold == 0 && presses.is_empty() && look.is_none() {
            return None;
        }
        if !grabbed {
            return None;
        }
        if let Some((yaw, pitch)) = look {
            self.yaw = yaw;
            self.pitch = pitch;
        }
        let mut t = inp.clone();
        let c = self.keys.clone();
        for g in 0..GESTURES.len() as u8 {
            let (held, pressed) = (hold & (1 << g) != 0, presses.contains(&g));
            if !held && !pressed {
                continue;
            }
            match g {
                ATTACK => {
                    t.lmb = true;
                    t.lmb_click |= pressed;
                }
                USE => {
                    t.rmb = true;
                    t.rmb_click |= pressed;
                }
                _ => {
                    if let Some(k) = key_of(&c, g) {
                        t.keys.insert(k);
                        if pressed && !inp.keys.contains(&k) {
                            t.pressed.push(k);
                        }
                    }
                }
            }
        }
        Some(t)
    }

    /// La file d'actions des extensions, au rythme d'un joueur.
    pub(crate) fn ext_run_actions(&mut self) {
        let mut todo = Vec::new();
        {
            let rt = self.ext.borrow();
            let mut q = rt.io.acts.borrow_mut();
            let dt = if q.last > self.clock { 0.0 } else { (self.clock - q.last).min(1.0) };
            q.last = self.clock;
            q.tokens = (q.tokens + dt * RATE).min(RATE);
            while let Some(a) = q.queue.front() {
                if q.tokens < a.cost().min(RATE) {
                    break;
                }
                q.tokens -= a.cost();
                todo.push(q.queue.pop_front().unwrap_or(Act::Select(0)));
            }
        }
        for a in todo {
            match a {
                Act::Press(g) => self.ext.borrow().io.acts.borrow_mut().presses.push(g),
                Act::Click { slot, right, shift } => {
                    if !self.ext_locked(slot) {
                        self.net.send(ClientMsg::Click { slot, right, shift });
                    }
                }
                Act::Swap { slot, key } => {
                    let bar = (key < 9).then(|| SlotRef::Inv(key));
                    if !self.ext_locked(slot) && !bar.is_some_and(|b| self.ext_locked(b)) {
                        self.net.send(ClientMsg::SlotKey { slot, key });
                    }
                }
                Act::Select(n) => self.select(n as usize % 9),
                Act::Place { pos, face } => {
                    let d = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]][face as usize % 6];
                    let next = [pos[0] + d[0], pos[1] + d[1], pos[2] + d[2]];
                    let hit = [128i32 + d[0] * 127, 128 + d[1] * 127, 128 + d[2] * 127].map(|v| v.clamp(0, 255) as u8);
                    self.net.send(ClientMsg::Use { target: Some((pos, next)), hit });
                    self.swing = crate::SWING;
                }
                Act::Attack(id) => {
                    self.swing = crate::SWING;
                    if self.others.contains_key(&id) {
                        self.net.send(ClientMsg::Hit { id, sprint: false });
                    } else if self.mobs.contains_key(&id) {
                        self.net.send(ClientMsg::Attack { id, sprint: false });
                    }
                    self.ext_hit(id);
                }
                Act::Say(text) => self.send_chat(text),
                Act::Trade(i) => self.net.send(ClientMsg::Trade { index: i }),
                Act::Craft { recipe, fill: false, .. } => self.net.send(ClientMsg::Craft { recipe }),
                Act::Craft { recipe, all, .. } => self.net.send(ClientMsg::FillGrid { recipe, all }),
            }
        }
        // C16 : la ligne du chat que reecrit une extension.
        let set = self.ext.borrow().io.chat_set.borrow_mut().take();
        if let Some(text) = set.filter(|_| self.chat.open) {
            self.chat.text = text;
        }
    }

    /// Une case qu'une extension verrouille (Objets verrouilles) : ni prise, ni jetee, ni echangee.
    pub(crate) fn ext_locked(&self, r: SlotRef) -> bool {
        let Ok(rt) = self.ext.try_borrow() else { return false };
        if rt.layout.locked.is_empty() {
            return false;
        }
        let w = crate::ext_contenu::slot_word(r);
        rt.layout.locked.iter().any(|l| *l == w)
    }

    pub(crate) fn ext_any_locked(&self) -> bool {
        self.ext.try_borrow().is_ok_and(|rt| !rt.layout.locked.is_empty())
    }

    /// C16 : une ligne arrive dans le chat ; les extensions qui l'ecoutent peuvent la reecrire ou la cacher.
    pub(crate) fn ext_chat(&self, text: String, kind: u8) -> Option<String> {
        let Ok(mut rt) = self.ext.try_borrow_mut() else { return Some(text) };
        if !self.joined || !rt.listens("chat") {
            return Some(text);
        }
        let _lent = crate::extensions::Lend::new(self);
        rt.chat_chain(text, kind)
    }

    /// C14 : la camera libre d'une extension est dans la tete du joueur : son corps ne se dessine pas (on verrait
    /// l'envers de son visage).
    pub(crate) fn ext_cam_inside(&self, ask: &crate::extensions::CamAsk) -> bool {
        ask.free.is_some_and(|(p, _, _)| {
            let e = self.abs(self.pos);
            let d = [p[0] - e[0], p[1] - e[1] - 1.62, p[2] - e[2]];
            d[0] * d[0] + d[1] * d[1] + d[2] * d[2] < 0.8
        })
    }

    /// C17 : une entite qu'une extension cache chez soi, le temps que le serveur dise ce qu'elle devient.
    pub(crate) fn ext_hidden(&self) -> std::collections::HashSet<u32> {
        let Ok(rt) = self.ext.try_borrow() else { return Default::default() };
        let mut h = rt.io.hidden.borrow_mut();
        let now = std::time::Instant::now();
        h.retain(|_, until| *until > now);
        h.keys().copied().collect()
    }

    /// C17 : les coups montres chez soi avant la reponse du serveur : le flash rouge de la creature.
    pub(crate) fn ext_local_hits(&mut self) {
        let hits = std::mem::take(&mut *self.ext.borrow().io.hits.borrow_mut());
        for id in hits {
            if let Some(m) = self.mobs.get_mut(&id) {
                m.hurt = m.hurt.max(0.3);
            }
        }
    }
}

fn flag(a: &[Val], i: usize, default: bool) -> bool {
    match a.get(i) {
        Some(Val::Bool(b)) => *b,
        Some(Val::Num(v)) => *v != 0.0,
        _ => default,
    }
}

fn id_of(a: &[Val], i: usize) -> Result<u32, String> {
    num(a, i).filter(|v| *v >= 0.0).map(|v| v as u32).ok_or_else(|| "un numero d'entite est attendu".into())
}

/// Les appels de la vague 5 qui agissent (le droit d'agir est deja verifie).
pub fn op(code: u32, a: &[Val], io: &Io, next: &RefCell<Layout>) -> Result<Vec<Val>, String> {
    let push = |act: Act| io.acts.borrow_mut().push(act).map(|_| Vec::new());
    match code {
        eop::PRESS => push(Act::Press(gesture(a, 0)?)),
        eop::HOLD => {
            let g = gesture(a, 0)?;
            if flag(a, 1, true) {
                next.borrow_mut().hold |= 1 << g;
            }
            Ok(Vec::new())
        }
        eop::CLICK_SLOT => push(Act::Click { slot: slot(a, 0)?, right: flag(a, 1, false), shift: flag(a, 2, false) }),
        eop::SWAP_SLOT => {
            let key = match a.get(1) {
                Some(Val::Str(w)) if w == "main-gauche" => shared::proto::KEY_OFFHAND,
                _ => num(a, 1).filter(|k| (0.0..9.0).contains(k)).ok_or("swapSlot(case, 0 à 8 ou \"main-gauche\")")? as u8,
            };
            push(Act::Swap { slot: slot(a, 0)?, key })
        }
        eop::SELECT => push(Act::Select(num(a, 0).filter(|k| (0.0..9.0).contains(k)).ok_or("select(0 à 8)")? as u8)),
        eop::LOOK_AT => {
            let (Some(h), Some(p)) = (num(a, 0), num(a, 1)) else { return Err("lookAt(cap, inclinaison) : des nombres sont attendus".into()) };
            next.borrow_mut().look = Some((yaw_of(h), (p as f32).to_radians().clamp(-1.55, 1.55)));
            Ok(Vec::new())
        }
        eop::PUT => {
            let (Some(x), Some(y), Some(z)) = (num(a, 0), num(a, 1), num(a, 2)) else { return Err("place(x, y, z, face) : des nombres sont attendus".into()) };
            let face = match a.get(3) {
                Some(Val::Str(f)) => crate::ext_monde::FACES.iter().position(|w| w == f).ok_or_else(|| format!("face « {f} » inconnue (est, ouest, haut, bas, sud, nord)"))? as u8,
                _ => 2,
            };
            push(Act::Place { pos: [x.floor() as i32, y.floor() as i32, z.floor() as i32], face })
        }
        eop::ATTACK => push(Act::Attack(id_of(a, 0)?)),
        eop::SAY => match a.first() {
            Some(Val::Str(t)) if !t.trim().is_empty() => push(Act::Say(t.chars().filter(|c| !c.is_control()).take(256).collect())),
            _ => Err("say(texte) : un texte est attendu".into()),
        },
        eop::TRADE => push(Act::Trade(num(a, 0).filter(|i| (0.0..256.0).contains(i)).ok_or("trade(numéro de l'offre)")? as u8)),
        eop::CRAFT => {
            let recipe = num(a, 0).filter(|r| (0.0..65536.0).contains(r)).ok_or("craft(recette)")? as shared::items::Id;
            push(Act::Craft { recipe, fill: flag(a, 1, false), all: flag(a, 2, false) })
        }
        eop::LOCK => {
            let w = match a.first() {
                Some(Val::Str(w)) if crate::ext_contenu::slot_of(w).is_some() => w.clone(),
                _ => return Err("lock(case) : une case est attendue (slot:0 à slot:35...)".into()),
            };
            let mut l = next.borrow_mut();
            if l.locked.len() < 64 && !l.locked.contains(&w) {
                l.locked.push(w);
            }
            Ok(Vec::new())
        }
        eop::WALK => {
            next.borrow_mut().walk = true;
            Ok(Vec::new())
        }
        eop::THROUGH_PLANTS => {
            next.borrow_mut().through_plants = true;
            Ok(Vec::new())
        }
        eop::HIDE_ENTITY => {
            let id = id_of(a, 0)?;
            let secs = num(a, 1).unwrap_or(1.0).clamp(0.0, 5.0);
            let mut h = io.hidden.borrow_mut();
            if h.len() < 256 {
                h.insert(id, std::time::Instant::now() + std::time::Duration::from_secs_f64(secs));
            }
            Ok(Vec::new())
        }
        eop::LOCAL_HIT => {
            let id = id_of(a, 0)?;
            let mut h = io.hits.borrow_mut();
            if h.len() < 64 {
                h.push(id);
            }
            Ok(Vec::new())
        }
        _ => Err(format!("appel {code} inconnu")),
    }
}

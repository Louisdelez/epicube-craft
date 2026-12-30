//! De vraies fenetres d'application, dans le jeu : on les deplace par leur barre, on les agrandit par leurs bords, on les met en plein
//! ecran d'un double-clic, on les range dans la barre du bas. Ce fichier tient les outils dont elles se dessinent (`Gui` : boutons,
//! champs, listes, menus, bulles) et le bureau qui les porte (`Bureau`).
//!
//! Tout se redessine a chaque image, et repond a la souris au meme endroit ou il se dessine.
use crate::kanban::width;
use crate::ui::Ui;
use crate::Input;
use shared::usa::dits::dit;
use std::collections::HashMap;
use winit::keyboard::KeyCode;

/// Un rectangle, en pixels : x, y, largeur, hauteur.
pub type Rect = [f32; 4];
pub type Coul = [f32; 4];

pub mod teintes {
    use super::Coul;
    const fn g(v: u32) -> Coul {
        [((v >> 16) & 255) as f32 / 255.0, ((v >> 8) & 255) as f32 / 255.0, (v & 255) as f32 / 255.0, 1.0]
    }
    pub const NUIT: Coul = g(0x16181d);
    pub const FOND: Coul = g(0x1e2127);
    pub const PANNEAU: Coul = g(0x262a32);
    pub const TITRE: Coul = g(0x2f343e);
    pub const CREUX: Coul = g(0x14161a);
    pub const BORD: Coul = g(0x0d0e11);
    pub const FILET: Coul = g(0x3a404c);
    pub const BOUTON: Coul = g(0x363c48);
    pub const SURVOL: Coul = g(0x454d5c);
    pub const TEXTE: Coul = g(0xe4e7ee);
    pub const DOUX: Coul = g(0x9aa3b4);
    pub const PALE: Coul = g(0x687084);
    pub const BLEU: Coul = g(0x3d86e0);
    pub const NUANCE: Coul = g(0x274a78);
    pub const VERT: Coul = g(0x4fb477);
    pub const ORANGE: Coul = g(0xe0893a);
    pub const ROUGE: Coul = g(0xe05a4a);
    pub const JAUNE: Coul = g(0xf0c45a);
}
use teintes::*;

pub fn dedans(m: (f32, f32), r: Rect) -> bool {
    m.0 >= r[0] && m.0 < r[0] + r[2] && m.1 >= r[1] && m.1 < r[1] + r[3]
}
/// Un mot de l'interface, dans la langue du joueur.
pub fn mot(fr: &str) -> String {
    crate::redire(dit(fr, &[]))
}
pub fn mots(fr: &str, a: &[&str]) -> String {
    crate::redire(dit(fr, a))
}
/// Le numero d'un element de l'interface, d'apres son nom et son rang.
pub fn num(nom: &str, k: usize) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64 ^ (k as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15);
    for b in nom.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
    }
    h.max(1)
}

/// Une ligne d'un menu.
#[derive(Clone, Debug, Default)]
pub struct Ligne {
    pub code: u32,
    pub nom: String,
    pub touche: &'static str,
    pub coche: bool,
    pub eteinte: bool,
    /// Un filet au-dessus.
    pub trait_: bool,
}
pub fn ligne(code: u32, nom: &str) -> Ligne {
    Ligne { code, nom: mot(nom), ..Default::default() }
}
impl Ligne {
    pub fn touche(mut self, t: &'static str) -> Ligne {
        self.touche = t;
        self
    }
    pub fn coche(mut self, c: bool) -> Ligne {
        self.coche = c;
        self
    }
    pub fn eteinte(mut self, c: bool) -> Ligne {
        self.eteinte = c;
        self
    }
    pub fn filet(mut self) -> Ligne {
        self.trait_ = true;
        self
    }
}

struct Menu {
    id: u64,
    ou: Rect,
    lignes: Vec<Ligne>,
    defile: usize,
    neuf: bool,
}

/// Ce qui reste d'une image a l'autre : ce que la souris tient, le champ ou l'on ecrit, ou en sont les listes.
#[derive(Default)]
pub struct Memoire {
    /// L'element que la souris tient, et ou elle l'a pris.
    pub tenu: u64,
    pub pris: (f32, f32),
    pub focus: u64,
    caret: usize,
    tout: bool,
    defile: HashMap<u64, f32>,
    menu: Option<Menu>,
    choix: Option<(u64, u32)>,
    /// Ce que la souris survole, et depuis quand.
    survol: (u64, f32),
    dernier: (f32, (f32, f32)),
}

/// Ce avec quoi une fenetre se dessine et repond.
pub struct Gui<'a> {
    pub ui: Ui,
    pub inp: &'a Input,
    pub mem: &'a mut Memoire,
    /// Combien de pixels fait un point de l'interface.
    pub k: f32,
    pub t: f32,
    pub dt: f32,
    /// La souris est-elle a cette fenetre ? Le clavier ?
    pub souris: bool,
    pub clavier: bool,
    coupes: Vec<(usize, Rect)>,
    zone: Rect,
    bulle: Option<String>,
    /// Le texte et les touches de cette image ont-ils deja servi ?
    pub ecrit: bool,
    /// La forme du curseur demandee : 1, une fleche double couchee ; 2, debout ; 3, un texte.
    pub curseur: u8,
}

/// La hauteur d'une ligne, d'un bouton (points).
pub const LIGNE: f32 = 13.0;

impl<'a> Gui<'a> {
    pub fn neuf(w: f32, h: f32, inp: &'a Input, mem: &'a mut Memoire, k: f32, t: f32, dt: f32) -> Gui<'a> {
        Gui { ui: Ui::new(w, h), inp, mem, k, t, dt, souris: true, clavier: true, coupes: Vec::new(), zone: [0.0, 0.0, w, h], bulle: None, ecrit: false, curseur: 0 }
    }
    pub fn p(&self, x: f32) -> f32 {
        (x * self.k).round()
    }
    /// Un rectangle, en points depuis le coin de `r`.
    pub fn r(&self, r: Rect, x: f32, y: f32, w: f32, h: f32) -> Rect {
        [r[0] + self.p(x), r[1] + self.p(y), self.p(w), self.p(h)]
    }

    // ---- Ce qui se dessine ----

    pub fn plein(&mut self, r: Rect, c: Coul) {
        self.ui.rect(r[0], r[1], r[2], r[3], c);
    }
    /// Le tour d'un rectangle, en dedans.
    pub fn cadre(&mut self, r: Rect, c: Coul) {
        let e = (self.k * 0.5).round().max(1.0);
        for q in [[r[0], r[1], r[2], e], [r[0], r[1] + r[3] - e, r[2], e], [r[0], r[1], e, r[3]], [r[0] + r[2] - e, r[1], e, r[3]]] {
            self.plein(q, c);
        }
    }
    pub fn large(&self, t: &str) -> f32 {
        width(t) * self.k
    }
    /// Un texte, en pixels, tel quel.
    pub fn txt(&mut self, x: f32, y: f32, t: &str, c: Coul) {
        self.ui.ink(x, y, self.k, t, c);
    }
    /// Un texte qui tient dans cette largeur : la fin se coupe.
    pub fn court(&self, t: &str, large: f32) -> String {
        if self.large(t) <= large {
            return t.into();
        }
        let mut s = String::new();
        let mut l = self.large("..");
        for c in t.chars() {
            l += self.large(c.encode_utf8(&mut [0; 4]));
            if l > large {
                break;
            }
            s.push(c);
        }
        s + ".."
    }
    /// Un texte au milieu de la hauteur, a gauche ou au centre de `r`, coupe s'il deborde.
    pub fn dans(&mut self, r: Rect, t: &str, c: Coul, centre: bool) {
        let t = self.court(t, r[2]);
        let x = if centre { r[0] + (r[2] - self.large(&t)) / 2.0 } else { r[0] };
        self.txt(x.floor(), (r[1] + (r[3] - 8.0 * self.k) / 2.0).floor(), &t, c);
    }
    /// Un texte sur plusieurs lignes ; la hauteur prise (pixels).
    pub fn long(&mut self, r: Rect, t: &str, c: Coul) -> f32 {
        let mut y = r[1];
        for p in t.split('\n') {
            for l in crate::atelier::couper(p, r[2], self.k) {
                self.txt(r[0], y, &l, c);
                y += 10.0 * self.k;
            }
        }
        y - r[1]
    }
    /// Un petit dessin de neuf points de cote.
    pub fn dessin(&mut self, x: f32, y: f32, d: &Dessin, c: Coul) {
        let k = self.k;
        for (j, l) in d.iter().enumerate() {
            let l = l.as_bytes();
            let mut i = 0;
            while i < l.len() {
                let n = l[i..].iter().take_while(|z| **z == l[i]).count();
                if l[i] != b'.' {
                    let c = if l[i] == b'o' { [c[0] * 0.6, c[1] * 0.6, c[2] * 0.6, c[3]] } else { c };
                    self.ui.rect(x.floor() + i as f32 * k, y.floor() + j as f32 * k, n as f32 * k, k, c);
                }
                i += n;
            }
        }
    }
    /// Ce qui suit ne se voit, et ne se touche, que dans ce rectangle, jusqu'a `fin`.
    pub fn debut(&mut self, r: Rect) {
        self.coupes.push((self.ui.v.len(), self.zone));
        let z = self.zone;
        let (x, y) = (r[0].max(z[0]), r[1].max(z[1]));
        self.zone = [x, y, ((r[0] + r[2]).min(z[0] + z[2]) - x).max(0.0), ((r[1] + r[3]).min(z[1] + z[3]) - y).max(0.0)];
    }
    pub fn fin(&mut self) {
        if let Some((m, z)) = self.coupes.pop() {
            self.ui.rogner(m, self.zone);
            self.zone = z;
        }
    }

    /// La part de ce rectangle que l'on voit.
    pub fn visible(&self, r: Rect) -> Rect {
        let z = self.zone;
        let (x, y) = (r[0].max(z[0]), r[1].max(z[1]));
        [x, y, ((r[0] + r[2]).min(z[0] + z[2]) - x).max(0.0), ((r[1] + r[3]).min(z[1] + z[3]) - y).max(0.0)]
    }

    // ---- La souris ----

    /// La souris est-elle dessus, et a nous ?
    pub fn sur(&self, r: Rect) -> bool {
        self.souris && self.mem.menu.is_none() && dedans(self.inp.mouse, r) && dedans(self.inp.mouse, self.zone)
    }
    /// Le clic qui vient de se faire ici.
    pub fn clic(&mut self, r: Rect) -> bool {
        self.inp.lmb_click && self.sur(r)
    }
    pub fn droit(&mut self, r: Rect) -> bool {
        self.inp.rmb_click && self.sur(r)
    }
    /// Un double clic, au meme endroit.
    pub fn double(&mut self, r: Rect) -> bool {
        if !self.clic(r) {
            return false;
        }
        let (t, m) = std::mem::replace(&mut self.mem.dernier, (self.t, self.inp.mouse));
        let oui = self.t - t < 0.4 && (m.0 - self.inp.mouse.0).abs() + (m.1 - self.inp.mouse.1).abs() < 6.0;
        if oui {
            self.mem.dernier.0 = -1.0;
        }
        oui
    }
    /// Tient cet element tant que le bouton gauche est enfonce : de combien la souris a bouge depuis la prise.
    pub fn tirer(&mut self, id: u64, r: Rect) -> Option<(f32, f32)> {
        if self.clic(r) {
            (self.mem.tenu, self.mem.pris) = (id, self.inp.mouse);
        }
        (self.mem.tenu == id).then(|| (self.inp.mouse.0 - self.mem.pris.0, self.inp.mouse.1 - self.mem.pris.1))
    }
    /// Dit ce que fait l'element survole, apres une demi-seconde.
    pub fn aide(&mut self, id: u64, r: Rect, t: &str) {
        if self.sur(r) {
            if self.mem.survol.0 != id {
                self.mem.survol = (id, self.t);
            } else if self.t - self.mem.survol.1 > 0.45 && !self.inp.lmb {
                self.bulle = Some(t.into());
            }
        } else if self.mem.survol.0 == id {
            self.mem.survol.0 = 0;
        }
    }

    // ---- Les elements ----

    pub fn bouton(&mut self, r: Rect, t: &str, genre: Genre) -> bool {
        let sur = self.sur(r) && genre != Genre::Eteint;
        let fond = match genre {
            Genre::Fort => if sur { [0.33, 0.62, 0.98, 1.0] } else { BLEU },
            Genre::Vif => if sur { [0.95, 0.63, 0.32, 1.0] } else { ORANGE },
            Genre::Choisi => if sur { [0.2, 0.36, 0.56, 1.0] } else { NUANCE },
            Genre::Eteint => PANNEAU,
            Genre::Simple => if sur { SURVOL } else { BOUTON },
            Genre::Nu => if sur { SURVOL } else { [0.0; 4] },
        };
        if fond[3] > 0.0 {
            self.plein(r, fond);
            if matches!(genre, Genre::Choisi) {
                self.cadre(r, BLEU);
            }
        }
        let marge = self.p(3.0);
        self.dans([r[0] + marge, r[1], r[2] - 2.0 * marge, r[3]], t, if genre == Genre::Eteint { PALE } else { TEXTE }, true);
        genre != Genre::Eteint && self.clic(r)
    }
    /// Un bouton carre et son dessin ; `on` : il est enfonce.
    pub fn outil(&mut self, r: Rect, d: &Dessin, aide: &str, on: bool) -> bool {
        let sur = self.sur(r);
        if on || sur {
            self.plein(r, if on { NUANCE } else { SURVOL });
        }
        if on {
            self.cadre(r, BLEU);
        }
        let c = 9.0 * self.k;
        self.dessin(r[0] + (r[2] - c) / 2.0, r[1] + (r[3] - c) / 2.0, d, if on || sur { TEXTE } else { DOUX });
        self.aide(num(aide, r[0] as usize), r, aide);
        self.clic(r)
    }
    /// Une case a cocher et son texte.
    pub fn case(&mut self, r: Rect, t: &str, v: &mut bool) -> bool {
        let c = [r[0], r[1] + (r[3] - self.p(9.0)) / 2.0, self.p(9.0), self.p(9.0)];
        self.plein(c, if *v { BLEU } else { CREUX });
        self.cadre(c, if self.sur(r) { DOUX } else { FILET });
        if *v {
            self.dessin(c[0], c[1], &COCHE, TEXTE);
        }
        self.dans([r[0] + self.p(13.0), r[1], r[2] - self.p(13.0), r[3]], t, TEXTE, false);
        let x = self.clic(r);
        if x {
            *v = !*v;
        }
        x
    }
    /// Des onglets cote a cote ; vrai si l'on en change.
    pub fn onglets(&mut self, r: Rect, noms: &[String], ici: &mut usize) -> bool {
        self.plein(r, NUIT);
        let mut x = r[0];
        let mut change = false;
        // S'il manque de place, les onglets se serrent.
        let mots: f32 = noms.iter().map(|n| self.large(n)).sum();
        let vide = ((r[2] - mots) / noms.len().max(1) as f32).clamp(self.p(3.0), self.p(12.0));
        for (k, n) in noms.iter().enumerate() {
            let l = self.large(n) + vide;
            let q = [x, r[1], l, r[3]];
            if k == *ici {
                self.plein(q, PANNEAU);
                self.plein([x, r[1], l, self.p(1.0)], BLEU);
            }
            let c = if k == *ici { TEXTE } else if self.sur(q) { DOUX } else { PALE };
            self.dans(q, n, c, true);
            if self.clic(q) && k != *ici {
                (*ici, change) = (k, true);
            }
            x += l;
        }
        change
    }
    /// Une glissiere : une valeur de zero a un.
    pub fn glissiere(&mut self, id: u64, r: Rect, v: &mut f32) -> bool {
        let y = r[1] + r[3] / 2.0;
        self.plein([r[0], y - self.k, r[2], 2.0 * self.k], CREUX);
        self.plein([r[0], y - self.k, r[2] * *v, 2.0 * self.k], BLEU);
        let x = r[0] + r[2] * *v;
        let tenu = self.tirer(id, r).is_some();
        self.plein([x - 2.0 * self.k, r[1] + self.k, 4.0 * self.k, r[3] - 2.0 * self.k], if tenu { TEXTE } else { DOUX });
        if tenu {
            let n = ((self.inp.mouse.0 - r[0]) / r[2]).clamp(0.0, 1.0);
            let c = n != *v;
            *v = n;
            return c;
        }
        false
    }

    /// Un champ ou l'on ecrit une ligne ; vrai quand on valide par Entree.
    pub fn champ(&mut self, id: u64, r: Rect, v: &mut String, vide: &str, max: usize) -> bool {
        let on = self.mem.focus == id && self.clavier;
        self.plein(r, CREUX);
        self.cadre(r, if on { BLEU } else if self.sur(r) { DOUX } else { FILET });
        if self.sur(r) {
            self.curseur = 3;
        }
        let x0 = r[0] + self.p(3.0);
        let place = r[2] - self.p(6.0);
        if self.inp.lmb_click && self.souris {
            if self.sur(r) {
                let mut x = x0;
                self.mem.caret = 0;
                for c in v.chars() {
                    let l = self.large(c.encode_utf8(&mut [0; 4]));
                    if self.inp.mouse.0 < x + l / 2.0 {
                        break;
                    }
                    x += l;
                    self.mem.caret += 1;
                }
                (self.mem.focus, self.mem.tout) = (id, false);
            } else if on {
                self.mem.focus = 0;
            }
        }
        let mut fini = false;
        if on && !self.ecrit {
            self.ecrit = true;
            crate::osk::want(v);
            let mut l: Vec<char> = v.chars().collect();
            let mut c = self.mem.caret.min(l.len());
            let commande = self.inp.ctrl();
            let mut colle = String::new();
            for k in &self.inp.pressed {
                match k {
                    KeyCode::ArrowLeft => (c, self.mem.tout) = (c.saturating_sub(1), false),
                    KeyCode::ArrowRight => (c, self.mem.tout) = ((c + 1).min(l.len()), false),
                    KeyCode::Home => (c, self.mem.tout) = (0, false),
                    KeyCode::End => (c, self.mem.tout) = (l.len(), false),
                    KeyCode::Delete if c < l.len() => {
                        l.remove(c);
                    }
                    KeyCode::Enter | KeyCode::NumpadEnter => fini = true,
                    KeyCode::Escape => self.mem.focus = 0,
                    _ => {}
                }
            }
            if commande {
                for (_, t) in &self.inp.typed {
                    match t.as_str() {
                        "A" => self.mem.tout = true,
                        "C" => {
                            crate::plat::copy(v);
                        }
                        "V" => colle = crate::plat::paste().unwrap_or_default(),
                        _ => {}
                    }
                }
            } else {
                colle = self.inp.text.clone();
            }
            for _ in 0..self.inp.backspace {
                if std::mem::take(&mut self.mem.tout) {
                    l.clear();
                    c = 0;
                } else if c > 0 {
                    c -= 1;
                    l.remove(c);
                }
            }
            for z in colle.chars().filter(|z| !z.is_control()) {
                if std::mem::take(&mut self.mem.tout) {
                    l.clear();
                    c = 0;
                }
                if l.len() < max {
                    l.insert(c, z);
                    c += 1;
                }
            }
            self.mem.caret = c;
            *v = l.into_iter().collect();
            if fini {
                self.mem.focus = 0;
            }
        }
        self.debut(r);
        if v.is_empty() && !on {
            self.dans([x0, r[1], place, r[3]], vide, PALE, false);
        } else {
            let avant: String = v.chars().take(self.mem.caret).collect();
            let cx = self.large(&avant);
            let glisse = if on { (cx - place).max(0.0) } else { 0.0 };
            let y = (r[1] + (r[3] - 8.0 * self.k) / 2.0).floor();
            if on && self.mem.tout {
                let l = self.large(v);
                self.plein([x0, y - self.k, l, 10.0 * self.k], NUANCE);
            }
            self.txt(x0 - glisse, y, &v.clone(), TEXTE);
            if on && (self.t * 2.0) as i32 % 2 == 0 {
                self.plein([x0 + cx - glisse, y - self.k, self.k, 10.0 * self.k], TEXTE);
            }
        }
        self.fin();
        fini
    }
    /// Un nombre que l'on tire a la souris, ou que l'on monte et descend par ses fleches.
    pub fn compteur(&mut self, id: u64, r: Rect, v: &mut i32, min: i32, max: i32, unite: &str) -> bool {
        let avant = *v;
        let b = self.p(9.0);
        let (g, d) = ([r[0], r[1], b, r[3]], [r[0] + r[2] - b, r[1], b, r[3]]);
        self.plein(r, CREUX);
        self.cadre(r, if self.sur(r) { DOUX } else { FILET });
        let saut = if self.inp.shift() { 10 } else { 1 };
        if self.bouton(g, "<", Genre::Nu) {
            *v -= saut;
        }
        if self.bouton(d, ">", Genre::Nu) {
            *v += saut;
        }
        let milieu = [r[0] + b, r[1], r[2] - 2.0 * b, r[3]];
        if self.tirer(id, milieu).is_some() {
            let pas = 4.0 * self.k;
            let n = ((self.inp.mouse.0 - self.mem.pris.0) / pas) as i32;
            if n != 0 {
                *v += n;
                self.mem.pris.0 += n as f32 * pas;
            }
        }
        if self.sur(milieu) {
            self.curseur = 1;
            if self.inp.scroll != 0.0 {
                *v += self.inp.scroll.signum() as i32 * saut;
            }
        }
        *v = (*v).clamp(min, max);
        self.dans(milieu, &format!("{v}{unite}"), TEXTE, true);
        *v != avant
    }

    /// Une zone qui defile : `haut` est la hauteur de ce qu'elle contient (pixels). Rend ce dont on a deja descendu.
    pub fn defiler(&mut self, id: u64, r: Rect, haut: f32) -> f32 {
        let max = (haut - r[3]).max(0.0);
        let mut v = self.mem.defile.get(&id).copied().unwrap_or(0.0);
        if self.sur(r) && self.inp.scroll != 0.0 {
            v -= self.inp.scroll * 3.0 * LIGNE * self.k;
        }
        if max > 0.0 {
            let b = [r[0] + r[2] - self.p(4.0), r[1], self.p(4.0), r[3]];
            let l = (r[3] * r[3] / haut).max(self.p(12.0));
            let y = r[1] + (r[3] - l) * (v / max).clamp(0.0, 1.0);
            let tenu = self.tirer(id ^ 1, b).is_some();
            if tenu {
                v = max * ((self.inp.mouse.1 - r[1] - l / 2.0) / (r[3] - l)).clamp(0.0, 1.0);
            }
            self.plein(b, NUIT);
            self.plein([b[0], y, b[2], l], if tenu || self.sur(b) { DOUX } else { SURVOL });
        }
        v = v.clamp(0.0, max);
        self.mem.defile.insert(id, v);
        v.round()
    }
    pub fn aller(&mut self, id: u64, v: f32) {
        self.mem.defile.insert(id, v);
    }

    // ---- Les menus ----

    /// Ouvre un menu sous ce rectangle.
    pub fn menu(&mut self, id: u64, ou: Rect, lignes: Vec<Ligne>) {
        self.mem.menu = Some(Menu { id, ou, lignes, defile: 0, neuf: true });
    }
    pub fn menu_ouvert(&self) -> Option<u64> {
        self.mem.menu.as_ref().map(|m| m.id)
    }
    /// Ce qu'on vient de choisir dans ce menu.
    pub fn choix(&mut self, id: u64) -> Option<u32> {
        self.mem.choix.take_if(|c| c.0 == id).map(|c| c.1)
    }
    /// Une barre de menus : ce qu'on y choisit.
    pub fn barre(&mut self, r: Rect, menus: &[(&str, &dyn Fn() -> Vec<Ligne>)]) -> Option<u32> {
        self.plein(r, TITRE);
        let mut x = r[0] + self.p(3.0);
        let mut pris = None;
        for (k, (nom, lignes)) in menus.iter().enumerate() {
            let id = num(nom, k + 1000);
            let t = mot(nom);
            let q = [x, r[1], self.large(&t) + self.p(10.0), r[3]];
            let ouvert = self.menu_ouvert();
            let sur = self.souris && dedans(self.inp.mouse, q);
            if ouvert == Some(id) || sur {
                self.plein(q, SURVOL);
            }
            self.dans(q, &t, TEXTE, true);
            // Un menu ouvert suit la souris d'un titre a l'autre.
            let autre = ouvert.is_some_and(|o| o != id && menus.iter().enumerate().any(|(k, m)| num(m.0, k + 1000) == o));
            if sur && (self.inp.lmb_click && ouvert != Some(id) || autre) {
                self.menu(id, q, lignes());
            }
            pris = pris.or(self.choix(id));
            x += q[2];
        }
        pris
    }
    /// Une liste deroulante : le rang choisi.
    pub fn deroulante(&mut self, id: u64, r: Rect, ici: &str, lignes: &dyn Fn() -> Vec<Ligne>) -> Option<u32> {
        let sur = self.sur(r);
        self.plein(r, if sur { SURVOL } else { BOUTON });
        self.dans([r[0] + self.p(4.0), r[1], r[2] - self.p(14.0), r[3]], ici, TEXTE, false);
        self.dessin(r[0] + r[2] - self.p(11.0), r[1] + (r[3] - self.p(9.0)) / 2.0, &BAS, DOUX);
        if self.clic(r) {
            self.menu(id, r, lignes());
        }
        self.choix(id)
    }

    /// La fin de l'image : le menu ouvert et la bulle, par-dessus tout. Rend le dessin.
    pub fn finir(mut self) -> (Ui, u8) {
        let (w, h) = (self.ui.w, self.ui.h);
        if !self.inp.lmb {
            self.mem.tenu = 0;
        }
        if let Some(mut m) = self.mem.menu.take() {
            let k = self.k;
            let hl = 12.0 * k;
            let large = m.lignes.iter().map(|l| width(&l.nom) + if l.touche.is_empty() { 0.0 } else { width(l.touche) + 14.0 }).fold(60.0, f32::max) * k + 24.0 * k;
            let large = large.max(m.ou[2]);
            let place = (((h - 8.0 * k) / hl) as usize).min(24);
            let n = m.lignes.len().min(place);
            let haut = n as f32 * hl + 4.0 * k;
            let x = m.ou[0].min(w - large).max(0.0).floor();
            let mut y = m.ou[1] + m.ou[3];
            if y + haut > h {
                y = (m.ou[1] - haut).max((h - haut).min(y).max(0.0));
                if y + haut > m.ou[1] && y < m.ou[1] + m.ou[3] {
                    y = (h - haut).max(0.0);
                }
            }
            let y = y.floor();
            let r = [x, y, large, haut];
            self.plein([x + 2.0 * k, y + 2.0 * k, large, haut], [0.0, 0.0, 0.0, 0.35]);
            self.plein(r, PANNEAU);
            self.cadre(r, FILET);
            let dans = dedans(self.inp.mouse, r);
            if dans && self.inp.scroll != 0.0 {
                m.defile = (m.defile as i32 - self.inp.scroll.signum() as i32 * 3).clamp(0, (m.lignes.len() - n) as i32) as usize;
            }
            let mut choisi = None;
            for (i, l) in m.lignes.iter().skip(m.defile).take(n).enumerate() {
                let q = [x + k, y + 2.0 * k + i as f32 * hl, large - 2.0 * k, hl];
                if dedans(self.inp.mouse, q) && !l.eteinte {
                    self.plein(q, BLEU);
                    if self.inp.lmb_click && !m.neuf {
                        choisi = Some(l.code);
                    }
                }
                if l.trait_ {
                    self.plein([q[0] + 4.0 * k, q[1], q[2] - 8.0 * k, (k * 0.5).max(1.0)], FILET);
                }
                if l.coche {
                    self.dessin(q[0] + 3.0 * k, q[1] + 1.5 * k, &COCHE, TEXTE);
                }
                let c = if l.eteinte { PALE } else { TEXTE };
                self.txt(q[0] + 15.0 * k, q[1] + 2.0 * k, &l.nom, c);
                if !l.touche.is_empty() {
                    let lt = width(l.touche) * k;
                    self.txt(q[0] + q[2] - lt - 5.0 * k, q[1] + 2.0 * k, l.touche, DOUX);
                }
            }
            if m.lignes.len() > n {
                let l = haut * n as f32 / m.lignes.len() as f32;
                self.plein([x + large - 2.0 * k, y + haut * m.defile as f32 / m.lignes.len() as f32, 2.0 * k, l], DOUX);
            }
            if let Some(c) = choisi {
                self.mem.choix = Some((m.id, c));
            } else if !(self.inp.lmb_click && !dans && !m.neuf || self.inp.pressed.contains(&KeyCode::Escape)) {
                m.neuf = false;
                self.mem.menu = Some(m);
            }
        } else if let Some(t) = self.bulle.take() {
            let k = self.k;
            let l = crate::atelier::couper(&t, 190.0 * k, k);
            let (lw, lh) = (l.iter().map(|l| width(l) * k).fold(0.0, f32::max) + 8.0 * k, l.len() as f32 * 10.0 * k + 5.0 * k);
            let (x, y) = ((self.inp.mouse.0 + 8.0 * k).min(w - lw).max(0.0).floor(), self.inp.mouse.1 + 12.0 * k);
            let y = if y + lh > h { self.inp.mouse.1 - lh - 3.0 * k } else { y }.floor();
            self.plein([x, y, lw, lh], NUIT);
            self.cadre([x, y, lw, lh], FILET);
            for (i, l) in l.iter().enumerate() {
                self.txt(x + 4.0 * k, y + (3.0 + 10.0 * i as f32) * k, l, TEXTE);
            }
        }
        (self.ui, self.curseur)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Genre {
    Simple,
    /// Le bouton que l'on attend.
    Fort,
    Vif,
    Choisi,
    Eteint,
    /// Sans fond.
    Nu,
}

// ---- Les petits dessins ----

/// Neuf points de cote : `#`, la couleur ; `o`, plus sombre.
pub type Dessin = [&'static str; 9];
macro_rules! dessins {
    ($($nom:ident = $($l:literal)*;)*) => { $(pub const $nom: Dessin = [$($l),*];)* };
}
dessins! {
    COCHE = "........." "........#" ".......##" "......##." "#....##.." "##..##..." ".####...." "..##....." ".........";
    BAS = "........." "........." "........." "#.......#" "##.....##" ".##...##." "..##.##.." "...###..." "....#....";
    CROIX = "........." ".#.....#." "..#...#.." "...#.#..." "....#...." "...#.#..." "..#...#.." ".#.....#." ".........";
    MOINS = "........." "........." "........." "........." "........." ".#######." "........." "........." ".........";
    CARRE = "........." ".#######." ".#.....#." ".#.....#." ".#.....#." ".#.....#." ".#.....#." ".#######." ".........";
    DEUX = "........." "...#####." "...#...#." ".#####.#." ".#...#.#." ".#...###." ".#...#..." ".#####..." ".........";
    PLEIN = "###...###" "#.......#" "#.......#" "........." "........." "........." "#.......#" "#.......#" "###...###";
    CUBE = "....#...." "..##o##.." "##ooooo##" "#.##o##.#" "#...#...#" "#...#...#" "##..#..##" "..#####.." "....#....";
    CODE = "........." "........." "..#...#.." ".#.....#." "#...#...#" ".#.....#." "..#...#.." "........." ".........";
    LIVRE = "........." "##.###.##" "#.##.##.#" "#..#.#..#" "#..#.#..#" "#..#.#..#" "##.#.#.##" ".#######." "....#....";
    CRAYON = "......##." ".....#oo#" "....#oo#." "...#oo#.." "..#oo#..." ".#oo#...." "#oo#....." "#o#......" "##.......";
    GOMME = "........." "....####." "...#oo#.#" "..#oo#..#" ".#oo#..#." "#oo#..#.." "#.#..#..." "#...#...." ".####....";
    BOITE = "#########" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#########";
    TRAIT = "##......." "##......." "..#......" "...#....." "....#...." ".....#..." "......#.." ".......##" ".......##";
    SEAU = "...#....." "..#.#...." ".#...#..." "#######.." ".#ooooo#." "..#ooo#.#" "...#o#..#" "....#...#" "........#";
    PIPETTE = "......##." ".....####" "...#####." "....###.." "...#.##.." "..#.#...." ".#.#....." "#.#......" "##.......";
    CHOIX = "##.##.##." "#.......#" "........." "#.......#" "#.......#" "........." "#.......#" "#.......#" ".##.##.##";
    MIROIR = "....#...." ".#..#..#." ".##.#.##." ".#o#.#o#." ".#oo#oo#." ".#o#.#o#." ".##.#.##." ".#..#..#." "....#....";
    PIVOT = "..#####.." ".#.....#." "#.......#" "#...#...#" "#..###..#" "#...#...#" "#.......#" ".#.....#." "..#####..";
    MAIN = "...#.#..." "...#.#.#." ".#.#.#.#." ".#.#.#.#." ".#.#####." ".#######." "..######." "...####.." "...####..";
    OEIL = "........." "........." "..#####.." ".#.....#." "#..###..#" ".#.....#." "..#####.." "........." ".........";
    ANNULER = "........." "..#......" ".##......" "######..." ".##...#.." "..#....#." ".......#." "......#.." "....##...";
    REFAIRE = "........." "......#.." "......##." "...######" "..#...##." ".#....#.." ".#......." "..#......" "...##....";
    DISQUE = "########." "#.####.##" "#.####..#" "#.####..#" "#.......#" "#.#####.#" "#.#ooo#.#" "#.#ooo#.#" "#########";
    DOSSIER = "........." "####....." "#...####." "#.......#" "#########" "#ooooooo#" "#ooooooo#" "#ooooooo#" "#########";
    PAGE = ".#####..." ".#...##.." ".#...#.#." ".#...###." ".#.....#." ".#.###.#." ".#.....#." ".#.###.#." ".#######.";
    LOUPE = "..###...." ".#...#..." "#.....#.." "#.....#.." "#.....#.." ".#...#..." "..###.#.." ".......#." "........#";
    ROUAGE = "...#.#..." ".#.###.#." "..#####.." ".###.###." "..#...#.." ".###.###." "..#####.." ".#.###.#." "...#.#...";
    ECLAIR = ".....##.." "....##..." "...##...." "..##....." ".######.." "....##..." "...##...." "..##....." ".##......";
    MARTEAU = "..#####.." ".#######." ".#######." "....##..." "....##..." "....##..." "....##..." "....##..." "....##...";
    ETAGES = "....#...." "..##.##.." "##.....##" "..##.##.." "##..#..##" "..##.##.." "##..#..##" "..##.##.." "....#....";
    PLUS = "........." "....#...." "....#...." "....#...." ".#######." "....#...." "....#...." "....#...." ".........";
    LECTURE = "..#......" "..###...." "..#####.." "..######." "..#######" "..######." "..#####.." "..###...." "..#......";
    BULLE = ".#######." "#.......#" "#.##.##.#" "#.......#" "#.####..#" "#.......#" ".###.###." "...#.#..." "...##....";
    COEUR = ".##...##." "#oo#.#oo#" "#ooo#ooo#" "#ooooooo#" "#ooooooo#" ".#ooooo#." "..#ooo#.." "...#o#..." "....#....";
    BRANCHE = ".##......" "#..#..##." ".##..#..#" ".#....##." ".#....#.." ".#..##..." ".###....." ".##......" "#..#.....";
    AIDE = "..#####.." ".#.....#." "#..###..#" "#.....#.#" "#...##..#" "#.......#" "#...#...#" ".#.....#." "..#####..";
    GRILLE = "#..#..#.." "#########" "#..#..#.." "#..#..#.." "#########" "#..#..#.." "#..#..#.." "#########" "#..#..#..";
    CORBEILLE = "...###..." ".#######." "........." ".#######." ".#.#.#.#." ".#.#.#.#." ".#.#.#.#." ".#.#.#.#." "..#####..";
    MAISON = "....#...." "...###..." "..##o##.." ".##ooo##." "##ooooo##" ".#ooooo#." ".#o###o#." ".#o#.#o#." ".###.###.";
}

// ---- Le bureau ----

/// Une application, dans sa fenetre.
pub trait Appli {
    fn titre(&self) -> String;
    fn icone(&self) -> &'static Dessin;
    /// Dessine tout son contenu dans `r`, et repond.
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut crate::bureau::Commun);
    /// La souris est-elle a la vue, comme quand on joue ?
    fn tient_la_souris(&self) -> bool {
        false
    }
    /// Quelle application c'est : on n'en ouvre pas deux pareilles.
    fn genre(&self) -> crate::bureau::Genre;
    fn en_atelier(&mut self) -> Option<&mut crate::batir::Atelier> {
        None
    }
    fn en_code(&mut self) -> Option<&mut crate::code::Code> {
        None
    }
    fn en_bibli(&mut self) -> Option<&mut crate::bibli::Bibli> {
        None
    }
}

pub struct Fenetre {
    pub app: Box<dyn Appli>,
    /// Sa place, en points.
    pub r: Rect,
    pub grande: bool,
    pub rangee: bool,
    id: u64,
}

/// Le plus petit qu'une fenetre peut etre (points).
const MINI: [f32; 2] = [300.0, 180.0];
const HAUT_TITRE: f32 = 14.0;
const HAUT_BARRE: f32 = 17.0;

#[derive(Default)]
pub struct Fenetres {
    /// De la plus au fond a la plus devant.
    pub l: Vec<Fenetre>,
    pub mem: Memoire,
    /// Plus de barre en bas : la fenetre du dessus prend tout l'ecran.
    pub plein: bool,
    suivant: u64,
    depart: Rect,
    zoom: f32,
}

impl Fenetres {
    pub fn points(&self, h: f32) -> f32 {
        let k = (h / 540.0).round().max(1.0);
        (k + self.zoom).max(1.0)
    }
    pub fn ouvrir(&mut self, app: Box<dyn Appli>, ecran: (f32, f32)) {
        let g = app.genre();
        self.l.retain(|f| f.app.genre() != g);
        let k = self.points(ecran.1);
        let (w, h) = (ecran.0 / k, ecran.1 / k - HAUT_BARRE);
        self.suivant += 1;
        // Chacune un peu plus bas que la precedente.
        let d = (self.suivant % 5) as f32 * 9.0;
        let (l, ha) = ((w * 0.86).max(MINI[0]).min(w), (h * 0.88).max(MINI[1]).min(h));
        self.l.push(Fenetre { app, r: [((w - l) * 0.35 + d).min(w - l).floor(), ((h - ha) * 0.3 + d).min(h - ha).max(0.0).floor(), l.floor(), ha.floor()], grande: false, rangee: false, id: self.suivant });
    }
    pub fn devant(&mut self, g: crate::bureau::Genre) -> bool {
        let Some(k) = self.l.iter().position(|f| f.app.genre() == g) else { return false };
        let mut f = self.l.remove(k);
        f.rangee = false;
        self.l.push(f);
        true
    }
    pub fn app(&mut self, g: crate::bureau::Genre) -> Option<&mut Box<dyn Appli>> {
        self.l.iter_mut().map(|f| &mut f.app).find(|a| a.genre() == g)
    }
    pub fn tient_la_souris(&self) -> bool {
        self.l.last().is_some_and(|f| !f.rangee && f.app.tient_la_souris())
    }

    /// Une image du bureau : ce qui se dessine. Vrai : on veut le quitter.
    pub fn image(&mut self, inp: &Input, (w, h): (f32, f32), t: f32, dt: f32, b: &mut crate::bureau::Commun) -> (Ui, bool) {
        let k = self.points(h);
        let mut mem = std::mem::take(&mut self.mem);
        let ecrivait = mem.focus != 0;
        let mut g = Gui::neuf(w, h, inp, &mut mem, k, t, dt);
        let barre = if self.plein { 0.0 } else { g.p(HAUT_BARRE) };
        let (lw, lh) = (w / k, (h - barre) / k);
        let pris = self.tient_la_souris();
        // A qui est la souris : la fenetre la plus haute sous elle.
        let place = |f: &Fenetre| if f.grande { [0.0, 0.0, w, h - barre] } else { [(f.r[0] * k).round(), (f.r[1] * k).round(), (f.r[2] * k).round(), (f.r[3] * k).round()] };
        let bord = 3.0 * k;
        let sous = if g.menu_ouvert().is_some() {
            None
        } else {
            self.l.iter().rposition(|f| {
                let r = place(f);
                let e = if f.grande { 0.0 } else { bord };
                !f.rangee && dedans(inp.mouse, [r[0] - e, r[1] - e, r[2] + 2.0 * e, r[3] + 2.0 * e])
            })
        };
        if (inp.lmb_click || inp.rmb_click) && !pris {
            if let Some(i) = sous.filter(|i| i + 1 != self.l.len()) {
                let f = self.l.remove(i);
                self.l.push(f);
                g.mem.focus = 0;
            }
        }
        let sous = sous.map(|_| self.l.iter().rposition(|f| {
            let r = place(f);
            let e = if f.grande { 0.0 } else { bord };
            !f.rangee && dedans(inp.mouse, [r[0] - e, r[1] - e, r[2] + 2.0 * e, r[3] + 2.0 * e])
        }).unwrap_or(0));
        let n = self.l.len();
        let mut fermer = None;
        let premiere = self.l.iter().rposition(|f| !f.rangee);
        // Une fenetre qui couvre tout cache celles d'en dessous.
        let depuis = self.l.iter().rposition(|f| f.grande && !f.rangee).unwrap_or(0);
        for i in 0..n {
            let f = &mut self.l[i];
            if f.rangee || i < depuis {
                continue;
            }
            let active = Some(i) == premiere;
            let r = place(f);
            let (idf, ht) = (num("fenetre", f.id as usize), g.p(HAUT_TITRE));
            g.souris = sous == Some(i) && !pris;
            g.clavier = active;
            if !f.grande {
                for (e, a) in [(6.0, 0.10), (3.0, 0.16)] {
                    let e = e * k;
                    g.plein([r[0] - e, r[1] - e * 0.5, r[2] + 2.0 * e, r[3] + 1.7 * e], [0.0, 0.0, 0.0, a]);
                }
                // Les bords : on les tire.
                let m = inp.mouse;
                let cote = |v: f32, a: f32, l: f32| if (v - a).abs() <= bord { -1 } else if (v - a - l).abs() <= bord { 1 } else { 0 };
                let (cx, cy) = (cote(m.0, r[0], r[2]), cote(m.1, r[1], r[3]));
                let id = num("bord", f.id as usize);
                let libre = g.souris && g.mem.tenu == 0 && (cx != 0 || cy != 0) && !(cy == -1 && cx == 0 && m.1 > r[1]);
                if libre {
                    g.curseur = if cx != 0 { 1 } else { 2 };
                    if inp.lmb_click {
                        (g.mem.tenu, g.mem.pris, self.depart) = (id ^ ((cx + 1) as u64 | ((cy + 1) as u64) << 2), m, f.r);
                    }
                }
                let quoi = g.mem.tenu ^ id;
                if quoi < 16 && g.mem.tenu != 0 {
                    let (cx, cy) = ((quoi & 3) as i32 - 1, (quoi >> 2) as i32 - 1);
                    let (dx, dy) = ((m.0 - g.mem.pris.0) / k, (m.1 - g.mem.pris.1) / k);
                    let d = self.depart;
                    for (a, c, dd, max) in [(0, cx, dx, lw), (1, cy, dy, lh)] {
                        if c == 1 {
                            f.r[a + 2] = (d[a + 2] + dd).clamp(MINI[a], max - d[a]);
                        } else if c == -1 {
                            let bout = d[a] + d[a + 2];
                            f.r[a] = (d[a] + dd).clamp(0.0, bout - MINI[a]);
                            f.r[a + 2] = bout - f.r[a];
                        }
                    }
                    f.r = f.r.map(|v| v.round());
                }
            }
            let r = place(f);
            g.plein(r, FOND);
            // La barre de titre.
            let titre = [r[0], r[1], r[2], ht];
            g.plein(titre, if active { TITRE } else { FOND });
            if active {
                g.plein([r[0], r[1], r[2], (k * 0.5).max(1.0)], BLEU);
            }
            g.dessin(r[0] + g.p(4.0), r[1] + g.p(2.5), f.app.icone(), if active { JAUNE } else { PALE });
            let bl = g.p(16.0);
            let nom = f.app.titre();
            g.dans([r[0] + g.p(17.0), r[1], r[2] - g.p(20.0) - 4.0 * bl, ht], &nom, if active { TEXTE } else { DOUX }, false);
            let bout = |k: usize| [r[0] + r[2] - bl * (k as f32 + 1.0), r[1], bl, ht];
            let mut ordre = 0;
            for (q, d, a, c) in [(0, &CROIX, "Fermer", 1), (1, if f.grande { &DEUX } else { &CARRE }, "Agrandir", 2), (2, &MOINS, "Ranger dans la barre", 3), (3, &PLEIN, "Plein écran", 4)] {
                let q = bout(q);
                if g.sur(q) {
                    g.plein(q, if c == 1 { ROUGE } else { SURVOL });
                }
                g.dessin(q[0] + (bl - 9.0 * k) / 2.0, q[1] + (ht - 9.0 * k) / 2.0, d, if g.sur(q) { TEXTE } else { DOUX });
                g.aide(num(a, f.id as usize), q, &mot(a));
                if g.clic(q) {
                    ordre = c;
                }
            }
            let prise = [r[0], r[1], r[2] - 4.0 * bl, ht];
            if ordre == 0 && g.double(prise) {
                ordre = 2;
            } else if ordre == 0 && g.clic(prise) && g.mem.tenu == 0 {
                (g.mem.tenu, g.mem.pris, self.depart) = (idf, inp.mouse, f.r);
            }
            if g.mem.tenu == idf {
                let (dx, dy) = ((inp.mouse.0 - g.mem.pris.0) / k, (inp.mouse.1 - g.mem.pris.1) / k);
                if f.grande && dx.abs() + dy.abs() > 4.0 {
                    // Tiree par sa barre, une grande fenetre reprend sa taille sous la souris.
                    f.grande = false;
                    self.depart[0] = inp.mouse.0 / k - f.r[2] * (inp.mouse.0 / w);
                    self.depart[1] = 0.0;
                    g.mem.pris = inp.mouse;
                } else if !f.grande {
                    f.r[0] = (self.depart[0] + dx).clamp(40.0 - f.r[2], lw - 40.0).round();
                    f.r[1] = (self.depart[1] + dy).clamp(0.0, lh - HAUT_TITRE).round();
                    // Contre un bord : la moitie de l'ecran ; contre le haut, tout l'ecran.
                    let m = (inp.mouse.0 / k, inp.mouse.1 / k);
                    let vers = if m.1 < 1.5 { Some([0.0, 0.0, lw, lh]) } else if m.0 < 1.5 { Some([0.0, 0.0, lw / 2.0, lh]) } else if m.0 > lw - 2.0 { Some([lw / 2.0, 0.0, lw / 2.0, lh]) } else { None };
                    if let Some(v) = vers {
                        if inp.lmb {
                            g.plein(v.map(|x| x * k), [0.24, 0.52, 0.88, 0.22]);
                            g.cadre(v.map(|x| x * k), BLEU);
                        } else if v[2] == lw {
                            (f.grande, f.r) = (true, self.depart);
                        } else {
                            f.r = v.map(|x| x.floor());
                        }
                    }
                }
            }
            // Son contenu.
            let c = [r[0], r[1] + ht, r[2], r[3] - ht];
            let tenait = f.app.tient_la_souris();
            g.souris = sous == Some(i) || tenait;
            g.debut(c);
            f.app.image(&mut g, c, b);
            g.fin();
            if !f.grande {
                g.cadre(r, if active { FILET } else { BORD });
            }
            match ordre {
                1 => fermer = Some(i),
                2 => f.grande = !f.grande,
                3 => f.rangee = true,
                4 => {
                    self.plein = !self.plein;
                    f.grande = self.plein || f.grande;
                }
                _ => {}
            }
        }
        // La barre du bas.
        let mut quitter = false;
        g.souris = sous.is_none() && !pris;
        g.clavier = false;
        if !self.plein {
            let r = [0.0, h - barre, w, barre];
            g.plein(r, [NUIT[0], NUIT[1], NUIT[2], 0.96]);
            g.plein([0.0, h - barre, w, (k * 0.5).max(1.0)], FILET);
            let mut x = g.p(4.0);
            for (genre, d, nom) in crate::bureau::APPLIS {
                let ou = self.l.iter().position(|f| f.app.genre() == genre);
                let t = mot(nom);
                let q = [x, r[1] + g.p(2.0), g.large(&t) + g.p(20.0), barre - g.p(4.0)];
                let devant = ou.is_some_and(|i| Some(i) == premiere);
                g.plein(q, if devant { NUANCE } else if g.sur(q) { SURVOL } else if ou.is_some() { BOUTON } else { [0.0; 4] });
                if ou.is_some() {
                    g.plein([q[0], q[1] + q[3] - k, q[2], k], if devant { BLEU } else { PALE });
                }
                g.dessin(q[0] + g.p(4.0), q[1] + (q[3] - 9.0 * k) / 2.0, d, if ou.is_some() { JAUNE } else { DOUX });
                g.dans([q[0] + g.p(16.0), q[1], q[2] - g.p(18.0), q[3]], &t, if ou.is_some() { TEXTE } else { DOUX }, false);
                if g.clic(q) {
                    match ou {
                        Some(i) if devant => self.l[i].rangee = true,
                        Some(_) => {
                            self.devant(genre);
                        }
                        None => b.lancer = Some(genre),
                    }
                    break;
                }
                x += q[2] + g.p(3.0);
            }
            // A droite : la machine, la taille de l'interface, et le retour au jeu.
            let t = mot("Retour au jeu");
            let q = [w - g.large(&t) - g.p(14.0), r[1] + g.p(2.0), g.large(&t) + g.p(10.0), barre - g.p(4.0)];
            quitter = g.bouton(q, &t, Genre::Simple);
            let z = [q[0] - g.p(30.0), q[1], g.p(13.0), q[3]];
            let z2 = [z[0] + g.p(13.0), z[1], z[2], z[3]];
            if g.outil(z, &MOINS, &mot("Interface plus petite"), false) && k > 1.0 {
                self.zoom -= 1.0;
            }
            if g.outil(z2, &PLUS, &mot("Interface plus grande"), false) && k * 400.0 < h {
                self.zoom += 1.0;
            }
            let m = b.machine_dite();
            let l = g.large(&m);
            g.dans([z[0] - l - g.p(10.0), r[1], l + k, barre], &m, DOUX, false);
        }
        if let Some(i) = fermer {
            self.l.remove(i);
            g.mem.focus = 0;
            quitter |= self.l.is_empty();
        }
        // Echap : ce qui est ouvert se referme d'abord ; puis on revient au jeu.
        let (ui, curseur) = {
            let avant = g.menu_ouvert().is_some() || ecrivait || pris || b.echap;
            quitter |= inp.pressed.contains(&KeyCode::Escape) && !avant;
            g.finir()
        };
        b.curseur = curseur;
        self.mem = mem;
        if self.l.iter().all(|f| f.rangee) {
            self.plein = false;
        }
        (ui, quitter)
    }
}

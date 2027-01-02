//! Les postes : ce devant quoi l'on travaille de ses mains, chacun dans sa fenetre. On y voit la vraie machine, on y prend les choses dans
//! son sac pour les y poser, on y pousse ses registres et ses manivelles. Rien ne s'y passe qu'un geste n'ait fait, et rien ne s'y
//! lit que la physique n'ait trouve (`shared::postes`).
mod batisse;
mod besace;
pub mod cases;
pub mod chose;
mod coffre;
mod comptoir;
mod dire;
mod forge;
mod four;
mod machine;
mod meca;
mod metier;
#[cfg(test)]
mod planche;
mod scenes;
pub mod tas;

use crate::bureau::{Commun, Genre as App};
use crate::fenetres::{dedans, ligne, mot, num, Appli, Coul, Dessin, Genre, Gui, Ligne, Rect};
use crate::scene::Oeil;
use crate::theme::*;
use glam::Vec3;
use shared::items::Stack;
use shared::postes::{Geste, Part, Poste, P3};
use shared::proto::{ClientMsg, WindowKind};

/// Ce qu'un poste fait de sa fenetre.
trait Banc {
    fn nom(&self) -> String;
    fn icone(&self) -> &'static Dessin;
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun, l: &mut Lien);
}

/// Ce que l'on dit au serveur de ses gestes.
pub struct Lien<'a> {
    pos: P3,
    envois: &'a mut Vec<ClientMsg>,
}
impl Lien<'_> {
    pub fn geste(&mut self, geste: Geste) {
        self.envois.push(ClientMsg::Poste { pos: self.pos, geste });
    }
}

/// Devant quoi l'on est : un poste, ou ce que l'on ouvre.
#[derive(PartialEq, Clone, Copy)]
enum Sorte {
    Poste(std::mem::Discriminant<Poste>),
    Cases(WindowKind, u32, u32),
}
/// L'ecran de ce que l'on ouvre.
fn banc_de(kind: WindowKind) -> Box<dyn Banc> {
    match kind {
        WindowKind::Inventory => Box::new(besace::Ecran::default()),
        WindowKind::Trade => Box::new(comptoir::Ecran::default()),
        WindowKind::Loom => Box::new(metier::Tissage::default()),
        WindowKind::Cartography => Box::new(metier::Cartes::default()),
        WindowKind::Beacon => Box::new(metier::Phare::default()),
        _ => coffre::banc(kind),
    }
}

/// La fenetre d'un poste.
#[derive(Default)]
pub struct Etal {
    banc: Option<Box<dyn Banc>>,
    sorte: Option<Sorte>,
}
impl Appli for Etal {
    fn titre(&self) -> String {
        self.banc.as_ref().map_or(String::new(), |b| b.nom())
    }
    fn icone(&self) -> &'static Dessin {
        self.banc.as_ref().map_or(&crate::fenetres::CUBE, |b| b.icone())
    }
    fn genre(&self) -> App {
        App::Poste
    }
    fn image(&mut self, g: &mut Gui, r: Rect, b: &mut Commun) {
        let (sorte, pos) = match (&b.poste, &b.cases) {
            (Some(p), _) => (Sorte::Poste(std::mem::discriminant(p)), p.pos()),
            (None, Some(c)) => (Sorte::Cases(c.kind, c.bloc, c.mob), [0; 3]),
            _ => return,
        };
        if self.sorte != Some(sorte) {
            self.banc = match (&b.poste, &b.cases) {
                (Some(Poste::Four(_)), _) => Some(Box::new(four::Ecran::default())),
                (Some(Poste::Machine(_)), _) => Some(Box::new(machine::Ecran::default())),
                (Some(Poste::Forge(_)), _) => Some(Box::new(forge::Ecran::default())),
                (None, c) => c.as_ref().map(|c| banc_de(c.kind)),
            };
            self.sorte = Some(sorte);
        }
        let mut envois = Vec::new();
        if let Some(x) = &mut self.banc {
            x.image(g, r, b, &mut Lien { pos, envois: &mut envois });
        }
        b.envois.append(&mut envois);
    }
}

// ---- Le sac ----

/// Ce que l'on vient de lacher : la case du sac, ce qu'elle tient ; `clic` : sans l'avoir tire nulle part.
pub struct Lache {
    pub case: u8,
    pub st: Stack,
    pub clic: bool,
}
/// Le sac, en bas de la fenetre : rien que ce qui sert ici, et combien l'on en prend a la fois.
#[derive(Default)]
pub struct Sac {
    pub part: Part,
    pris: Option<(u8, Stack)>,
    loin: bool,
}
impl Sac {
    pub const HAUT: f32 = 38.0;
    /// Ce que la souris porte.
    pub fn porte(&self) -> Option<&Stack> {
        self.pris.as_ref().filter(|_| self.loin).map(|p| &p.1)
    }
    pub fn image(&mut self, g: &mut Gui, r: Rect, inv: &[Option<Stack>], utile: &dyn Fn(&Stack) -> bool, vide: &str) -> Option<Lache> {
        self.ranger(g, r, inv, utile, vide, true)
    }
    /// De meme, la ou l'on ne prend jamais qu'une chose.
    pub fn seul(&mut self, g: &mut Gui, r: Rect, inv: &[Option<Stack>], utile: &dyn Fn(&Stack) -> bool, vide: &str) -> Option<Lache> {
        self.ranger(g, r, inv, utile, vide, false)
    }
    fn ranger(&mut self, g: &mut Gui, r: Rect, inv: &[Option<Stack>], utile: &dyn Fn(&Stack) -> bool, vide: &str, parts: bool) -> Option<Lache> {
        g.plein(r, NUIT);
        g.plein([r[0], r[1], r[2], (g.k * 0.5).max(1.0)], FILET);
        // Combien a la fois.
        let (l, h) = (if parts { g.p(46.0) } else { 0.0 }, g.p(11.0));
        for (k, (p, n)) in [(Part::Un, "Un seul"), (Part::Panier, "Un panier"), (Part::Tout, "Tout")].into_iter().enumerate().filter(|_| parts) {
            let q = [r[0] + g.p(4.0), r[1] + g.p(2.0) + k as f32 * (h + g.p(0.5)), l, h];
            if g.bouton(q, &mot(n), if self.part == p { Genre::Choisi } else { Genre::Simple }) {
                self.part = p;
            }
        }
        let zone = [r[0] + l + g.p(10.0), r[1], r[2] - l - g.p(14.0), r[3]];
        let mut sert: Vec<(u8, Stack)> = inv.iter().enumerate().filter_map(|(k, s)| Some((k as u8, (*s)?))).filter(|x| utile(&x.1)).collect();
        sert.sort_by_key(|x| (x.1.id, x.1.art, x.0));
        if sert.is_empty() {
            g.dans(zone, &mot(vide), PALE, false);
        }
        g.debut(zone);
        let c = g.p(28.0);
        let place = ((zone[2] / (c + g.p(3.0))) as usize).max(1);
        // (S'il y en a trop pour la largeur, les cases se serrent.)
        let pas = if sert.len() > place { (zone[2] - c) / (sert.len() - 1).max(1) as f32 } else { c + g.p(3.0) };
        let mut prend = None;
        for (k, (case, st)) in sert.iter().enumerate() {
            let q = [(zone[0] + k as f32 * pas).floor(), r[1] + g.p(4.0), c, c];
            let id = num("sac", *case as usize);
            let tenu = self.pris.is_some_and(|p| p.0 == *case);
            g.rond(q, 5.0, if tenu { NUANCE } else if g.sur(q) { SURVOL } else { PANNEAU });
            let e = g.p(20.0);
            g.ui.item(q[0] + (c - e) / 2.0, q[1] + (c - e) / 2.0, e, st);
            g.aide(id, q, &crate::kinchaku::label(st));
            if g.clic(q) {
                prend = Some((id, *case, *st));
            }
        }
        g.fin();
        if let Some((id, case, st)) = prend {
            (g.mem.tenu, g.mem.pris) = (id, g.inp.mouse);
            (self.pris, self.loin) = (Some((case, st)), false);
        }
        let (case, st) = self.pris?;
        let m = g.inp.mouse;
        self.loin |= (m.0 - g.mem.pris.0).abs() + (m.1 - g.mem.pris.1).abs() > 5.0 * g.k;
        if g.inp.lmb {
            return None;
        }
        self.pris = None;
        // Relache sur le sac : on a change d'avis.
        (!self.loin || !dedans(m, r)).then_some(Lache { case, st, clic: !self.loin })
    }
    /// Ce que la souris porte, par-dessus tout.
    pub fn main(&self, g: &mut Gui) {
        if let Some(st) = self.porte() {
            let (c, m) = (g.p(24.0), g.inp.mouse);
            g.ui.item(m.0 - c / 2.0, m.1 - c / 2.0, c, st);
        }
    }
}

// ---- La vue ----

/// L'oeil d'un poste : il tourne autour de la machine.
pub struct Regard {
    pub oeil: Oeil,
    avant: Option<(f32, f32)>,
}
impl Regard {
    /// Devant une scene de cette taille (en cubes), le regard venu de ce cote.
    pub fn neuf(dims: [usize; 3], lacet: f32, tangage: f32) -> Regard {
        let mut oeil = Oeil::devant(dims);
        (oeil.lacet, oeil.tangage) = (lacet, tangage);
        oeil.cible = Vec3::from(dims.map(|x| x as f32)) * Vec3::new(0.5, 0.46, 0.5);
        oeil.zoomer(0.86);
        Regard { oeil, avant: None }
    }
    /// Autour de ce point, d'assez loin pour voir cette hauteur.
    pub fn autour(cible: Vec3, haut: f32, lacet: f32, tangage: f32) -> Regard {
        let mut oeil = Oeil { ou: Vec3::ZERO, lacet, tangage, cible, loin: haut * 1.08 };
        oeil.tourner(0.0, 0.0);
        Regard { oeil, avant: None }
    }
    /// Tourne, glisse, approche. `libre` : le bouton gauche ne tient rien d'autre.
    pub fn suivre(&mut self, g: &mut Gui, r: Rect, libre: bool) {
        let (inp, id) = (g.inp, num("regard", 0));
        let sur = g.sur(r);
        if sur && libre && inp.lmb_click && g.mem.tenu == 0 || sur && (inp.rmb_click || inp.mmb_click) {
            g.mem.tenu = id;
            self.avant = Some(inp.mouse);
        }
        match self.avant.filter(|_| inp.lmb || inp.rmb || inp.mmb) {
            Some(a) => {
                let (dx, dy) = (inp.mouse.0 - a.0, inp.mouse.1 - a.1);
                self.avant = Some(inp.mouse);
                if inp.mmb || inp.shift() {
                    self.oeil.glisser(dx / r[3] * 1.1, dy / r[3] * 1.1);
                } else {
                    self.oeil.tourner(dx * 0.007, dy * 0.007);
                    let t = self.oeil.tangage.clamp(-1.4, 0.5);
                    self.oeil.tangage = t;
                    self.oeil.tourner(0.0, 0.0);
                }
            }
            None => self.avant = None,
        }
        if sur && inp.scroll != 0.0 {
            self.oeil.zoomer(0.9f32.powf(inp.scroll));
        }
    }
}

/// La couleur d'une chaleur (degres Celsius), sur une carte : du bleu de l'air au blanc du fer qui fond.
pub fn chaleur(t: f32) -> Coul {
    const L: [(f32, [f32; 3]); 9] = [
        (0.0, [0.16, 0.28, 0.62]), (60.0, [0.13, 0.48, 0.74]), (150.0, [0.16, 0.66, 0.60]), (300.0, [0.52, 0.76, 0.34]), (500.0, [0.95, 0.77, 0.25]),
        (750.0, [0.95, 0.46, 0.16]), (950.0, [0.86, 0.20, 0.13]), (1250.0, [1.0, 0.62, 0.42]), (1550.0, [1.0, 0.96, 0.90]),
    ];
    let k = L.iter().rposition(|x| x.0 <= t).unwrap_or(0).min(L.len() - 2);
    let ((a, c), (b, d)) = (L[k], L[k + 1]);
    let f = ((t - a) / (b - a)).clamp(0.0, 1.0);
    [c[0] + (d[0] - c[0]) * f, c[1] + (d[1] - c[1]) * f, c[2] + (d[2] - c[2]) * f, 1.0]
}
pub fn degres(t: f32) -> String {
    format!("{t:.0} °C")
}
pub fn duree(s: f32) -> String {
    let s = s as f64;
    if s >= 7200.0 { format!("{:.0} h", s / 3600.0) } else if s >= 120.0 { format!("{:.0} min", s / 60.0) } else { format!("{:.0} s", s.max(0.0)) }
}
/// L'heure du monde va plus ou moins vite : on le choisit d'ici.
fn vitesse(g: &mut Gui, q: Rect, vite: f32, b: &mut Commun) {
    const CRANS: [i32; 6] = [100, 1000, 6000, 14_400, 60_000, 144_000];
    let t = format!("×{}", crate::atelier::nombre(vite as f64));
    let lignes = || CRANS.iter().map(|c| Ligne { code: *c as u32, nom: format!("×{}", c / 100), coche: (vite * 100.0 - *c as f32).abs() < 1.0, ..ligne(0, "Temps") }).collect::<Vec<_>>();
    g.aide(num("temps", 0), q, &mot("La vitesse du temps dans le monde"));
    if let Some(c) = g.deroulante(num("temps du poste", 0), q, &t, &lignes) {
        b.envois.push(ClientMsg::SetEchelle(c as i32));
    }
}
/// Un conseil, en bas de la vue.
fn conseiller(g: &mut Gui, r: Rect, t: &str, c: Coul) {
    let w = (g.large(t) + g.p(16.0)).min(r[2] - g.p(10.0));
    let q = [(r[0] + (r[2] - w) / 2.0).floor(), r[1] + r[3] - g.p(22.0), w, g.p(16.0)];
    g.rond(q, 5.0, voile(NUIT, 0.86));
    g.dans(q, t, c, true);
}
/// Une colonne d'instruments : ou l'on en est de haut en bas.
pub struct Colonne {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub bas: f32,
}
impl Colonne {
    pub const LARGE: f32 = 168.0;
    /// A droite de la fenetre ; rend aussi la place qui reste a la vue.
    pub fn a_droite(g: &mut Gui, r: Rect) -> (Colonne, Rect) {
        let l = g.p(Self::LARGE).min(r[2] * 0.42);
        let q = [r[0] + r[2] - l, r[1], l, r[3]];
        g.plein(q, FOND);
        g.plein([q[0], q[1], (g.k * 0.5).max(1.0), q[3]], FILET);
        (Colonne { x: q[0] + g.p(8.0), y: q[1] + g.p(6.0), w: l - g.p(16.0), bas: r[1] + r[3] - g.p(6.0) }, [r[0], r[1], r[2] - l, r[3]])
    }
    /// Ce qui compte le plus, en grand, et la vitesse du temps.
    pub fn tete(&mut self, g: &mut Gui, t: &str, c: Coul, vite: f32, b: &mut Commun) {
        g.ui.plat(self.x, self.y, 2.0 * g.k, 1, t, c);
        vitesse(g, [self.x + self.w - g.p(50.0), self.y + g.p(1.0), g.p(50.0), g.p(13.0)], vite, b);
        self.y += g.p(22.0);
    }
    /// Un nom, une valeur.
    pub fn dire(&mut self, g: &mut Gui, nom: &str, v: &str, c: Coul) {
        self.nommer(g, &mot(nom), v, c);
    }
    /// Le meme, quand le nom est deja dans la langue du joueur : celui d'une matiere, d'un objet.
    pub fn nommer(&mut self, g: &mut Gui, nom: &str, v: &str, c: Coul) {
        let lt = g.large(v);
        g.dans([self.x, self.y, self.w - lt - g.p(4.0), g.p(10.0)], nom, DOUX, false);
        g.txt(self.x + self.w - lt, self.y + g.k, v, c);
        self.y += g.p(11.5);
    }
    /// Un registre : son nom, ce qu'il vaut, sa glissiere. Rend vrai tant que la main le tient.
    pub fn registre(&mut self, g: &mut Gui, id: u64, nom: &str, dit: &str, v: &mut f32) -> bool {
        let lt = g.large(dit);
        g.dans([self.x, self.y, self.w - lt - g.p(4.0), g.p(9.0)], &mot(nom), DOUX, false);
        g.txt(self.x + self.w - lt, self.y + g.k, dit, TEXTE);
        let bouge = g.glissiere(id, [self.x + g.p(3.0), self.y + g.p(9.0), self.w - g.p(6.0), g.p(9.0)], v);
        self.y += g.p(21.0);
        bouge || g.mem.tenu == id
    }
    /// Un bouton de toute la largeur, au-dessus de ceux d'avant.
    pub fn pied(&mut self, g: &mut Gui, t: &str, genre: Genre) -> bool {
        let h = g.p(17.0);
        self.bas -= h;
        let q = [self.x, self.bas, self.w, h];
        self.bas -= g.p(3.0);
        g.bouton(q, &mot(t), genre)
    }
    /// Une courbe, dans son cadre, entre zero et `max` ; `bon` : la bande ou elle doit rester.
    pub fn courbe(&mut self, g: &mut Gui, l: &std::collections::VecDeque<f32>, max: f32, bon: Option<(f32, f32)>, c: Coul) {
        let ec = [self.x, self.y, self.w, g.p(30.0)];
        g.rond(ec, 4.0, CREUX);
        let k = g.k;
        let y = move |v: f32| ec[1] + ec[3] - k - (ec[3] - 3.0 * k) * (v / max).clamp(0.0, 1.0);
        if let Some((a, b)) = bon {
            g.plein([ec[0], y(b), ec[2], (y(a) - y(b)).max(1.0)], voile(VERT, 0.20));
        }
        let e = g.k * 0.6;
        for (i, (a, b)) in l.iter().zip(l.iter().skip(1)).enumerate() {
            let (x0, x1) = (ec[0] + ec[2] * i as f32 / 180.0, ec[0] + ec[2] * (i + 1) as f32 / 180.0);
            g.ui.quad4([[x0, y(*a) - e], [x1, y(*b) - e], [x1, y(*b) + e], [x0, y(*a) + e]], [crate::ui::Ui::white(); 4], [c; 4]);
        }
        self.y += ec[3] + g.p(6.0);
    }
}
/// Un registre que la main tient : on dit ou il en est dix fois par seconde, et une fois de plus quand elle le lache.
#[derive(Default)]
pub struct Main {
    tient: Option<(u16, f32)>,
    dit: (f32, f32),
}
impl Main {
    /// Ou l'on en est : la main d'abord, le serveur sinon.
    pub fn lire(&self, quoi: u16, la: f32) -> f32 {
        self.tient.filter(|t| t.0 == quoi).map_or(la, |t| t.1)
    }
    pub fn tenir(&mut self, g: &Gui, l: &mut Lien, quoi: u16, v: f32) {
        if self.tient.is_none_or(|t| t.0 != quoi) {
            self.dit = (-1.0, -1.0);
        }
        self.tient = Some((quoi, v));
        if (v - self.dit.1).abs() > 0.004 && g.t - self.dit.0 > 0.1 {
            self.dit = (g.t, v);
            l.geste(Geste::Regler { quoi, v });
        }
    }
    pub fn suivre(&mut self, g: &Gui, l: &mut Lien) {
        if !g.inp.lmb {
            if let Some((quoi, v)) = self.tient.take().filter(|t| (t.1 - self.dit.1).abs() > 0.004) {
                l.geste(Geste::Regler { quoi, v });
            }
        }
    }
}
/// Une manivelle que la main tourne en rond : son angle, et les tours que l'on n'a pas encore dits.
#[derive(Default)]
pub struct Volee {
    pub angle: f32,
    pub tourne: bool,
    /// Combien de fois on l'a dit.
    pub tours_dits: u32,
    tours: f32,
    dit: f32,
}
impl Volee {
    /// Elle suit la souris : elle va a l'angle ou sa poignee, telle qu'on la voit, en est le plus pres. `ou` : son moyeu, son axe, son
    /// rayon, sa poignee. Vrai si la souris y est.
    pub fn suivre(&mut self, g: &mut Gui, r: Rect, vp: &glam::Mat4, ou: Option<(Vec3, Vec3, f32, Vec3)>, libre: bool, l: &mut Lien) -> bool {
        use std::f32::consts::TAU;
        let Some((o, axe, rayon, poignee)) = ou else { return false };
        let ou = |p: Vec3| crate::scene::a_l_ecran(vp, r, p);
        let id = num("manivelle", 0);
        let m = g.inp.mouse;
        let loin = |p: Option<(f32, f32)>| p.map_or(f32::MAX, |p| (p.0 - m.0).hypot(p.1 - m.1));
        let sur = g.sur(r) && libre && loin(ou(poignee)).min(loin(ou(o))) < g.p(17.0);
        if sur && g.inp.lmb_click && g.mem.tenu == 0 {
            g.mem.tenu = id;
            self.tourne = true;
        }
        self.tourne &= g.inp.lmb;
        if self.tourne {
            // Ou serait sa poignee a cet angle : la meme que `Meca::manivelle`.
            let h = axe.normalize_or(Vec3::X);
            let u = if h.y.abs() > 0.9 { Vec3::X } else { Vec3::Y.cross(h).normalize() };
            let haut = (poignee - o).dot(h);
            let bout = |a: f32| if h.y.abs() > 0.9 { Vec3::new(a.cos(), 0.0, a.sin()) } else { u * a.cos() + u.cross(h) * a.sin() };
            let mieux = (-24..=24).map(|k| k as f32 / 24.0 * 1.1).min_by(|a, b| {
                let d = |x: f32| loin(ou(o + h * haut + bout(self.angle + x) * rayon)) + x.abs() * g.k;
                d(*a).total_cmp(&d(*b))
            }).unwrap_or(0.0);
            // Un bras ne fait pas deux tours par seconde.
            let pas = mieux.clamp(-TAU * 1.6 * g.dt, TAU * 1.6 * g.dt);
            self.angle += pas;
            self.tours += pas / TAU;
        }
        if self.tours.abs() > 0.02 && g.t - self.dit > 0.1 {
            l.geste(Geste::Agir { quoi: shared::postes::TOURNER, force: self.tours.abs().min(1.0), x: 0.0, y: 0.0 });
            (self.tours, self.dit) = (0.0, g.t);
            self.tours_dits += 1;
        }
        if sur || self.tourne {
            g.curseur = 1;
        }
        if let Some(p) = ou(poignee).filter(|_| sur && !self.tourne) {
            etiquette(g, r, (p.0, p.1 - g.p(16.0)), &mot("Tiens-la et tourne"), true);
        }
        sur || self.tourne
    }
}
/// Un anneau qui se remplit : ou en est une chose.
fn anneau(g: &mut Gui, (x, y): (f32, f32), rayon: f32, part: f32, c: Coul) {
    let blanc = crate::ui::Ui::white();
    let e = 1.8 * g.k;
    const N: usize = 36;
    for (de, a, c) in [(0.0, 1.0, voile(NUIT, 0.75)), (0.0, part.clamp(0.0, 1.0), c)] {
        let n = (N as f32 * (a - de)).ceil() as usize;
        for k in 0..n {
            let p = |k: f32, r: f32| { let t = (k / N as f32).min(a) * std::f32::consts::TAU; [x + t.sin() * r, y - t.cos() * r] };
            let (u, v) = (k as f32, k as f32 + 1.0);
            g.ui.quad4([p(u, rayon), p(v, rayon), p(v, rayon - e), p(u, rayon - e)], [blanc; 4], [c; 4]);
        }
    }
}
/// Une etiquette sur la vue : un mot, sur un fond, centre la.
fn etiquette(g: &mut Gui, r: Rect, p: (f32, f32), t: &str, vive: bool) -> Rect {
    etiquette_de(g, r, p, t, if vive { BLEU } else { voile(NUIT, 0.78) })
}
fn etiquette_de(g: &mut Gui, r: Rect, (x, y): (f32, f32), t: &str, fond: Coul) -> Rect {
    let (l, h) = (g.large(t) + g.p(9.0), g.p(11.0));
    let q = [(x - l / 2.0).clamp(r[0], (r[0] + r[2] - l).max(r[0])).floor(), (y - h / 2.0).clamp(r[1], (r[1] + r[3] - h).max(r[1])).floor(), l, h];
    g.rond(q, 4.0, fond);
    g.dans(q, t, if fond[3] > 0.8 { TEXTE } else { DOUX }, true);
    q
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bureau::Bureau;
    use shared::items::{self, Stack};
    use winit::keyboard::KeyCode;

    /// Toutes les machines cote a cote, dans le fichier que dit `EPICUBE_PLANCHE` : on les juge d'un coup d'oeil.
    #[test]
    fn planche_des_postes() {
        let Ok(ou) = std::env::var("EPICUBE_PLANCHE") else { return };
        let mut b = Commun::default();
        let mut img = crate::atlas::build();
        let formes = crate::items3d::build(&mut img);
        let modeles = crate::models::build(&mut img);
        let mut vues: Vec<_> = machine::TOUTES.iter().map(|b| machine::scene_d_essai(*b)).collect();
        for x in forge::TOUTES {
            forge::scene_d_essai(x, &mut b);
            b.vitrine.garnir(&formes, &modeles);
            vues.push(forge::scene_d_essai(x, &mut b));
        }
        let atlas = planche::Feuille::neuve();
        let l: Vec<planche::Planche> = vues.iter().map(|(vp, vif, clair)| {
            let mut p = planche::Planche::neuve(480, 440, meca::FOND);
            p.dessiner(&atlas, vp, vif, true);
            p.dessiner(&atlas, vp, clair, false);
            p
        }).collect();
        planche::Planche::ecrire(&l, 4, &ou);
    }

    fn cases_d_essai() -> Vec<cases::Cases> {
        let mut l = besace::essais();
        l.extend(coffre::essais());
        l.push(comptoir::essai());
        l.extend(metier::essais());
        l.extend(coffre::essais_a_bras());
        l
    }
    fn sac_d_essai() -> Vec<Option<Stack>> {
        let mut inv = vec![None; 36];
        let l = [
            (items::tool_id(items::PICK, 2), 1), (items::tool_id(items::SWORD, 2), 1), (shared::blocks::STONE as items::Id, 64), (items::APPLE, 7), (items::STICK, 12), (items::COAL, 30), (items::KOBAN, 9), (items::DIAMOND, 3), (items::EZU, 1),
            (shared::blocks::DIRT as items::Id, 40), (items::RAW_MEAT, 5), (items::IRON_INGOT, 20), (items::WASHI, 8), (items::EZU_SHIRO, 2), (items::SADDLE, 1), (items::NENDO_BALL, 16), (items::WATER_BUCKET, 1), (shared::dyes::dye(shared::dyes::RED), 4),
            (shared::dyes::banner(shared::dyes::WHITE), 2), (items::ARROW, 32), (items::armor_id(1, 2), 1), (shared::blocks::CHEST as items::Id, 2),
        ];
        for (k, (id, n)) in l.into_iter().enumerate() {
            inv[k + (k > 7) as usize] = Some(Stack::new(id, n));
        }
        inv
    }
    /// Ce qu'un vrai corps en porte : la ceinture, le sac a dos, une charge de pierre dans les bras.
    fn corps_d_essai() -> Vec<Option<Stack>> {
        use shared::portage as pt;
        let mut l = vec![None; pt::GAUCHE + 1];
        let tout = sac_d_essai();
        for st in tout.iter().flatten().filter(|s| !pt::lourd(s)) {
            pt::ranger(&mut l, 0, Stack { n: st.n.min(12), ..*st });
        }
        pt::prendre(&mut l, 0, &Stack::new(shared::blocks::STONE as items::Id, 1), 60.0);
        assert!(pt::va(&l), "{:?}", pt::kilos(&l));
        l.truncate(pt::CASES);
        l
    }
    /// Chaque fenetre entiere, dans le dossier que dit `EPICUBE_FENETRES`.
    #[test]
    fn fenetres_en_image() {
        let Ok(ou) = std::env::var("EPICUBE_FENETRES") else { return };
        let voulu = std::env::var("EPICUBE_VOULU").unwrap_or_default();
        let mut img = crate::atlas::build();
        // Comme le jeu : les betes, les images du dossier, les objets et leurs icones.
        let mut modeles = crate::models::build(&mut img);
        crate::assets::load(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/../assets")), &mut img, &mut modeles);
        let formes = crate::items3d::build(&mut img);
        crate::items3d::icons(&mut img, &formes);
        crate::ezu::set_palette(&img);
        let pays: Vec<u32> = (0..128 * 128).map(|k| {
            let (x, y) = ((k % 128) as f32, (k / 128) as f32);
            let h = (x * 0.09).sin() + (y * 0.07 + x * 0.02).cos();
            (if h < -0.5 { shared::blocks::WATER } else if h < -0.3 { shared::blocks::SAND } else if h < 1.0 { shared::blocks::GRASS } else { shared::blocks::STONE }) | shared::ezu::HIGH << shared::ezu::OMBRE
        }).collect();
        crate::ezu::receive(3, 1, false, Some([12.0, -40.0]), 0, 128, &shared::ezu::pack(&pays, 0, 128));
        let mut b = Bureau::default();
        let (l, h) = (1280usize, 720usize);
        let mut faites = Vec::new();
        for (n, c) in cases_d_essai().into_iter().enumerate().filter(|x| voulu.is_empty() || voulu.split(',').any(|v| v == x.0.to_string())) {
            let (kind, mut c) = (c.kind, Some(c));
            b.ouvrir_cases(kind, 0, 0);
            for k in 0..8 {
                b.commun.inv = if n == 0 { corps_d_essai() } else { sac_d_essai() };
                if let Some(c) = c.take() {
                    b.commun.cases = Some(c);
                }
                let inp = crate::Input { mouse: (l as f32 * 0.40, h as f32 * 0.52), ..Default::default() };
                b.image(&inp, (l as f32, h as f32), 3.0 + k as f32 * 0.2, 0.2);
                b.commun.vitrine.garnir(&formes, &modeles);
                // Les etoffes et les cartes, que le jeu peint sur la carte graphique.
                let img = &mut img.0;
                let mut coller = |t: shared::blocks::Tile, px: &[u8], l: usize| {
                    let (at, tuile) = (crate::atlas::AT, crate::atlas::TILE);
                    let (x, y) = (t as usize % 32 * tuile, t as usize / 32 * tuile);
                    for (r, rang) in px.chunks_exact(l * tuile * 4).enumerate() {
                        let a = ((y + r) * at + x) * 4;
                        img[a..a + rang.len()].copy_from_slice(rang);
                    }
                };
                crate::nobori::verser(&mut |t, px| coller(t, px, 1));
                crate::ezu::verser(&mut |t, px| coller(t, px, 2));
            }
            faites.push((n, b.dessin.borrow_mut().take().unwrap()));
            b.fermer();
        }
        let atlas = planche::Feuille::de(img);
        std::thread::scope(|s| {
            for lot in faites.chunks(faites.len().div_ceil(6).max(1)) {
                let (atlas, ou) = (&atlas, &ou);
                s.spawn(move || for (n, u) in lot {
                    let mut p = planche::Planche::neuve(l, h, [0.35, 0.5, 0.65]);
                    p.fenetre(atlas, u);
                    planche::Planche::ecrire(&[p], 1, &format!("{ou}/f{n:02}.ppm"));
                });
            }
        });
    }

    /// Une main qui clique, tire, glisse et tape partout devant chaque poste, a plusieurs tailles d'ecran : rien ne panique, chaque
    /// phrase est connue, et ce qu'elle demande au serveur se tient.
    #[test]
    fn on_travaille_aux_postes() {
        let mut postes = vec![Poste::Four(Box::new(four::essai(false))), Poste::Four(Box::new(four::essai(true)))];
        postes.extend(machine::TOUTES.iter().map(|b| Poste::Machine(Box::new(machine::essai(*b)))));
        postes.extend(forge::TOUTES.iter().map(|b| Poste::Forge(Box::new(forge::essai(*b)))));
        let mut b = Bureau::default();
        let mut inv = vec![None; 41];
        for (k, id) in [items::COAL, items::RAW_MEAT, items::NENDO_BALL, items::WATER_BUCKET, items::STICK, items::DIAMOND].into_iter().enumerate() {
            inv[k * 3] = Some(Stack::new(id, 9));
        }
        let mut alea = 777u64;
        let mut de = |n: u64| {
            alea = alea.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (alea >> 33) % n
        };
        let mut gestes = std::collections::HashSet::new();
        let mut t = 0.0;
        for ecran in [(1280.0f32, 720.0f32), (1920.0, 1080.0), (640.0, 400.0)] {
            for p in &postes {
                b.ouvrir_poste(p.pos(), p.clone());
                let mut inp = crate::Input::default();
                for _ in 0..1500 {
                    b.commun.inv = inv.clone();
                    (inp.lmb_click, inp.rmb_click, inp.scroll) = (false, false, 0.0);
                    inp.pressed.clear();
                    match de(10) {
                        0..=5 => {
                            inp.mouse = (de(ecran.0 as u64) as f32, de(ecran.1 as u64) as f32);
                            (inp.lmb, inp.lmb_click) = (true, true);
                        }
                        6 => inp.scroll = de(5) as f32 - 2.0,
                        7 => inp.pressed.push([KeyCode::Space, KeyCode::Tab, KeyCode::Digit2][de(3) as usize]),
                        _ => inp.mouse = (inp.mouse.0 + de(120) as f32 - 60.0, inp.mouse.1 + de(120) as f32 - 60.0),
                    }
                    if de(3) == 0 {
                        inp.lmb = false;
                    }
                    t += 0.05;
                    b.image(&inp, ecran, t, 0.05);
                    for e in b.commun.envois.drain(..) {
                        match e {
                            ClientMsg::Poste { pos, geste } => {
                                assert_eq!(pos, p.pos());
                                gestes.insert(format!("{geste:?}").split([' ', '{', '(']).next().unwrap().to_string());
                            }
                            ClientMsg::SetEchelle(n) => assert!((100..=144_000).contains(&n)),
                            _ => {}
                        }
                    }
                    if !b.ouvert {
                        b.ouvrir_poste(p.pos(), p.clone());
                    }
                }
                b.fermer();
                assert!(b.commun.poste.is_none());
                assert!(matches!(b.commun.envois.drain(..).next_back(), Some(ClientMsg::Poste { geste: Geste::Quitter, .. })));
            }
        }
        println!("{gestes:?}");
        for g in ["Mettre", "Prendre", "Regler", "Agir", "Quitter"] {
            assert!(gestes.contains(g), "{g} : {gestes:?}");
        }
    }

    /// La meme main, devant tout ce qui range, s'echange, se tisse et se porte : chaque phrase est connue, rien n'est porte d'une place qui
    /// n'existe pas, et ce que le serveur dit pendant ce temps ne derange rien.
    #[test]
    fn on_ouvre_ce_qui_range() {
        let mut b = Bureau::default();
        let mut alea = 4242u64;
        let mut de = |n: u64| {
            alea = alea.wrapping_mul(6_364_136_223_846_793_005).wrapping_add(1_442_695_040_888_963_407);
            (alea >> 33) % n
        };
        let mut vus = std::collections::BTreeSet::new();
        let mut t = 0.0;
        for ecran in [(1280.0f32, 720.0f32), (640.0, 400.0)] {
            for c in cases_d_essai() {
                b.ouvrir_cases(c.kind, c.bloc, c.mob);
                let mut inp = crate::Input::default();
                for tour in 0..700 {
                    // Ce que le serveur tient est redit a chaque image ; parfois tout y est vide.
                    let vide = tour % 97 > 80;
                    b.commun.inv = if vide { vec![None; 36] } else { sac_d_essai() };
                    let mut dit = c.clone();
                    if vide {
                        dit.cont.iter_mut().for_each(|s| *s = None);
                    }
                    b.commun.cases = Some(dit);
                    (inp.lmb_click, inp.rmb_click, inp.scroll) = (false, false, 0.0);
                    inp.pressed.clear();
                    match de(12) {
                        0..=5 => {
                            inp.mouse = (de(ecran.0 as u64) as f32, de(ecran.1 as u64) as f32);
                            (inp.lmb, inp.lmb_click) = (true, true);
                        }
                        6 => inp.scroll = de(5) as f32 - 2.0,
                        7 => inp.pressed.push([KeyCode::Space, KeyCode::Tab, KeyCode::Digit2, KeyCode::KeyQ, KeyCode::KeyA][de(5) as usize]),
                        8 => inp.rmb_click = true,
                        _ => inp.mouse = (inp.mouse.0 + de(120) as f32 - 60.0, inp.mouse.1 + de(120) as f32 - 60.0),
                    }
                    if de(3) == 0 {
                        inp.lmb = false;
                    }
                    t += 0.05;
                    b.image(&inp, ecran, t, 0.05);
                    for e in b.commun.envois.drain(..) {
                        if let ClientMsg::Porter { de, n, .. } = &e {
                            assert!(*n > 0 && !matches!(de, shared::proto::SlotRef::Inv(36..)), "{e:?}");
                        }
                        vus.insert(format!("{e:?}").split([' ', '{', '(']).next().unwrap().to_string());
                    }
                    if !b.ouvert {
                        b.ouvrir_cases(c.kind, c.bloc, c.mob);
                    }
                }
                b.fermer();
                assert!(b.commun.cases.is_none());
                assert!(b.commun.envois.drain(..).any(|e| matches!(e, ClientMsg::CloseWindow)), "le serveur le sait");
            }
        }
        println!("{vus:?}");
        for g in ["Porter", "CreativeCursor"] {
            assert!(vus.contains(g), "{g} : {vus:?}");
        }
    }
}

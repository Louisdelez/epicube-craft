//! La carte du monde (lot J4 de `docs/plan-terre/07-jeu-et-service.md`) : la Terre a plat, pour choisir ou naitre ou se
//! teleporter (`/carte`). L'image est tiree de la recette (`outils/planete-recette`, `carte-du-monde`). La molette
//! rapproche, on glisse pour se deplacer, un clic pointe un lieu. Un bouton passe de la carte au globe (`vue_globe`).
use crate::carte_ciel::{self, Voile};
use crate::encyclopedie::{Encyclopedie, Montre};
use crate::menu::{GREY, W, WHITE};
use crate::ui::Ui;
use crate::vue_globe::{self, Globe};
use crate::{Input, Screen, Shell};
use shared::planete::astres::Ciel;
use shared::planete::gisements::{self, Gisement};
use shared::planete::{mineraux, vivant};
use shared::proto::ClientMsg;

const IMAGE: &[u8] = include_bytes!("../carte/monde.png");
const MER: &str = "C'est la pleine mer : choisissez un point plus près des terres";
/// De la Terre entiere a une region de deux mille kilometres.
const ZOOM: std::ops::RangeInclusive<f32> = 1.0..=20.0;

/// Ce que la carte montre du sous-sol, bouton apres bouton : rien, puis les matieres de chaque liste.
const SOUS_SOL: [(&str, &[u8]); 9] = [
    ("Sous-sol", &[]),
    ("Pétrole et gaz", &[55, 56, 57, 53, 54]),
    ("Charbon", &[1]),
    ("Or et argent", &[3, 6, 13]),
    ("Métaux", &[0, 2, 25, 10, 8, 9, 7, 11, 12, 14, 15, 16, 17, 21]),
    ("Terres rares", &[24, 22, 23, 18, 19, 20]),
    ("Pierres fines", &[4, 40, 41, 42, 43, 44, 45, 46, 47, 48, 5, 38]),
    ("Sels et roches", &[50, 27, 26, 28, 49, 51, 52, 29, 30, 31, 32, 33, 34, 35, 36, 37, 39]),
    // Ou chaque mineral a ete decrit pour la premiere fois (`shared::planete::mineraux`).
    ("Minéraux découverts", &[]),
];
/// Les couleurs des matieres d'une liste, dans l'ordre.
const TEINTES: [u32; 17] = [
    0xFF9A2A, 0x4AD8F0, 0xF05AC8, 0xE8E04A, 0x7CF07A, 0xF05A46, 0x9A7CF8, 0xF4F4F4, 0x4A7CF0, 0xB07A4A, 0x2EA88A, 0xF8B4A8, 0x9AA0A8, 0xA8205A, 0xC8F0C0, 0x3A3A4A, 0xC8A8F8,
];

fn teinte(k: usize) -> [f32; 3] {
    [16, 8, 0].map(|d| (TEINTES[k % TEINTES.len()] >> d & 255) as f32 / 255.0)
}

/// Ce que veut dire chaque couleur, en bas a gauche, au-dessus de `bas`.
fn legende(wd: &mut W, couche: usize, x: f32, bas: f32) {
    let s = wd.s;
    let noms: Vec<&str> = SOUS_SOL[couche].1.iter().map(|m| gisements::matiere(*m).nom).collect();
    let large = noms.iter().map(|n| Ui::text_width(n, s)).fold(0.0, f32::max) + 14.0 * s;
    let y = bas - noms.len() as f32 * 10.0 * s - 4.0 * s;
    wd.ui.rect(x, y, large, bas - y, [0.0, 0.0, 0.02, 0.6]);
    for (k, n) in noms.iter().enumerate() {
        let (c, y) = (teinte(k), y + 3.0 * s + k as f32 * 10.0 * s);
        wd.ui.rect(x + 3.0 * s, y + s, 5.0 * s, 5.0 * s, [c[0], c[1], c[2], 1.0]);
        wd.ui.text(x + 11.0 * s, y, s, n, WHITE);
    }
}

pub struct Carte {
    /// L'image, a envoyer une fois a la carte graphique.
    pub image: Option<(u32, u32, Vec<u8>)>,
    /// Le milieu de la vue, en parts de la carte (0 a 1 vers l'est, 0 a 1 vers le sud), et le grossissement.
    vue: (f32, f32, f32),
    ici: [f64; 2],
    choix: Option<[f64; 2]>,
    /// Ou le bouton s'est enfonce, et si la carte a glisse depuis.
    prise: Option<((f32, f32), bool)>,
    /// Le globe, a la place de la carte a plat ; la hauteur du sol des deux lieux marques ; et ou commencent, en bas,
    /// les boutons.
    globe: Option<Globe>,
    sols: [f64; 2],
    bord: f32,
    vue_du_globe: Option<vue_globe::Camera>,
    /// Les frontieres des pays a l'ecran du globe.
    frontieres: Vec<[(f64, f64); 2]>,
    /// Et les chemins de fer.
    rails: Vec<[(f64, f64); 2]>,
    /// Le sous-sol : la liste montree, ses gisements (les plus grands d'abord, avec leur couleur), et celui sous la souris.
    couche: usize,
    points: Vec<(&'static Gisement, [f32; 3])>,
    vise: Option<&'static Gisement>,
    /// Le climat, les courants et l'heure (`carte_ciel`).
    voile: Voile,
    /// Ce que l'encyclopedie demande de montrer, et le point sous la souris.
    montre: Option<Montre>,
    /// Les morceaux de la carte ou vit l'espece montree : ligne, premiere et derniere colonne de `vivant::grille`.
    aires: Vec<(u16, u16, u16)>,
    sur: Option<usize>,
    /// Ouverte par l'encyclopedie seule : on regarde, on ne voyage pas.
    lecture: bool,
    /// Depuis quand on attend d'etre au lieu choisi ; le serveur l'a refuse.
    attente: Option<f32>,
    refuse: bool,
}

/// La derniere vue choisie (le globe, ou la carte a plat), gardee jusqu'a la fin du jeu.
static EN_GLOBE: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// La place d'une latitude et d'une longitude sur la carte.
fn place([la, lo]: [f64; 2]) -> (f32, f32) {
    (((lo + 180.0) / 360.0) as f32, ((90.0 - la) / 180.0) as f32)
}

impl Carte {
    pub fn ouvrir(ici: [f64; 2]) -> Carte {
        let image = match crate::assets::decode_png(IMAGE) {
            Ok((rgba, w, h)) => Some((w as u32, h as u32, rgba)),
            Err(e) => {
                eprintln!("la carte du monde : {e}");
                None
            }
        };
        let globe = EN_GLOBE.load(std::sync::atomic::Ordering::Relaxed).then(|| Globe::ouvrir(ici));
        Carte { image, vue: (0.5, 0.5, 1.0), ici, choix: None, prise: None, globe, sols: [0.0; 2], bord: 0.0, vue_du_globe: None, frontieres: Vec::new(), rails: Vec::new(), couche: 0, points: Vec::new(), vise: None, voile: Voile::new(), montre: None, aires: Vec::new(), sur: None, lecture: false, attente: None, refuse: false }
    }

    pub fn attend(&self) -> bool {
        self.attente.is_some()
    }

    pub fn refuser(&mut self) {
        (self.attente, self.refuse) = (None, true);
    }

    /// Passe de la carte au globe, et retour, sans perdre l'endroit qu'on regardait.
    fn changer(&mut self) {
        self.prise = None;
        self.globe = match self.globe.take() {
            Some(g) => {
                let (x, y) = place(g.vise());
                self.vue = (x, y, (15_000_000.0 / g.distance() as f32).clamp(*ZOOM.start(), *ZOOM.end()));
                self.borner();
                None
            }
            None => Some(Globe::ouvrir(if self.vue.2 > 1.0 { self.lieu(0.5, 0.5) } else { self.choix.unwrap_or(self.ici) })),
        };
        EN_GLOBE.store(self.globe.is_some(), std::sync::atomic::Ordering::Relaxed);
    }

    /// Montre la couche suivante du climat, a la place du sous-sol.
    fn aerer(&mut self) {
        self.voile.suivant();
        (self.couche, self.vise) = (0, None);
        self.points.clear();
        self.montrer(None);
    }

    /// Montre la liste suivante du sous-sol.
    fn creuser(&mut self) {
        self.voile.couche = 0;
        self.couche = (self.couche + 1) % SOUS_SOL.len();
        let liste = SOUS_SOL[self.couche].1;
        self.points = gisements::tous().iter().filter_map(|g| g.matieres().iter().find_map(|m| liste.iter().position(|x| x == m)).map(|k| (g, teinte(k)))).collect();
        self.points.sort_by_key(|p| std::cmp::Reverse(p.0.taille));
        self.vise = None;
        self.montrer((self.couche == SOUS_SOL.len() - 1).then(|| Montre { titre: String::new(), points: (0..).zip(mineraux::lieux()).map(|(k, l)| ([l.lat, l.lon], decouverts(k, l.nom))).collect(), lieux: Vec::new() }));
    }

    /// Montre (ou retire) ce que veut l'encyclopedie.
    fn montrer(&mut self, m: Option<Montre>) {
        (self.sur, self.aires) = (None, Vec::new());
        if let Some(m) = m.as_ref().filter(|m| !m.lieux.is_empty()) {
            let dedans: std::collections::HashSet<_> = m.lieux.iter().collect();
            for (l, rang) in (0..).zip(vivant::grille().chunks(vivant::GRILLE.0)) {
                let mut de = None;
                for c in 0..=rang.len() {
                    let oui = rang.get(c).is_some_and(|x| dedans.contains(x));
                    match (de, oui) {
                        (None, true) => de = Some(c),
                        (Some(d), false) => {
                            self.aires.push((l, d as u16, c as u16));
                            de = None;
                        }
                        _ => {}
                    }
                }
            }
        }
        self.montre = m;
    }

    /// Pose les points de l'encyclopedie a l'ecran.
    fn piquer(&mut self, wd: &mut W, cadre: [f32; 4], ou: impl Fn([f64; 2]) -> Option<(f32, f32)>) {
        let s = wd.s.max(1.0);
        let (mut sur, mut pres) = (None, 5.0 * s);
        for (k, (l, _)) in self.montre.iter().flat_map(|m| &m.points).enumerate() {
            let Some((x, y)) = ou(*l).filter(|p| p.0 >= cadre[0] + s && p.0 < cadre[2] - s && p.1 >= cadre[1] + s && p.1 < cadre[3] - s) else { continue };
            wd.ui.rect(x - 1.5 * s, y - 1.5 * s, 3.0 * s, 3.0 * s, [0.05, 0.03, 0.03, 0.9]);
            wd.ui.rect(x - s, y - s, 2.0 * s, 2.0 * s, [1.0, 0.82, 0.25, 1.0]);
            let d = (x - wd.mouse.0).hypot(y - wd.mouse.1);
            if d < pres {
                (sur, pres) = (Some(k), d);
            }
        }
        self.sur = sur;
    }

    /// Pose les gisements a l'ecran : `ou` donne la place d'un lieu, `metre` ce que vaut un metre en pixels.
    fn semer(&mut self, wd: &mut W, cadre: [f32; 4], metre: f32, ou: impl Fn(&Gisement) -> Option<(f32, f32)>) {
        let s = wd.s.max(1.0);
        let maille = 2.0 * s;
        let par = ((cadre[2] - cadre[0]) / maille) as usize + 1;
        let mut pris = vec![false; par * (((cadre[3] - cadre[1]) / maille) as usize + 1)];
        let (mut vise, mut pres) = (None, 7.0 * s);
        for (g, c) in &self.points {
            let Some((x, y)) = ou(g).filter(|p| p.0 >= cadre[0] && p.0 < cadre[2] && p.1 >= cadre[1] && p.1 < cadre[3]) else { continue };
            // Un seul point par petite case : le plus grand gisement passe d'abord.
            let case = ((y - cadre[1]) / maille) as usize * par + ((x - cadre[0]) / maille) as usize;
            if std::mem::replace(&mut pris[case], true) {
                continue;
            }
            let bassin = g.taille == 4;
            let l = if bassin { (20_000.0 * metre).clamp(1.5 * s, 60.0 * s) } else { (g.rayon() as f32 * 2.0 * metre).clamp([1.5, 2.0, 3.0, 4.0][g.taille.min(3) as usize] * s, 40.0 * s) };
            let (a, b) = ((x - l / 2.0).max(cadre[0]), (y - l / 2.0).max(cadre[1]));
            let (w, h) = ((x + l / 2.0).min(cadre[2]) - a, (y + l / 2.0).min(cadre[3]) - b);
            if !bassin && g.taille > 1 {
                wd.ui.rect(a - 1.0, b - 1.0, w + 2.0, h + 2.0, [0.05, 0.03, 0.03, 0.8]);
            }
            wd.ui.rect(a, b, w, h, [c[0], c[1], c[2], if bassin { 0.5 } else { 0.95 }]);
            let d = (x - wd.mouse.0).hypot(y - wd.mouse.1) - if bassin { 0.0 } else { l / 2.0 };
            if d < pres - if bassin { 3.0 * s } else { 0.0 } {
                (vise, pres) = (Some(*g), d);
            }
        }
        self.vise = vise;
    }

    /// Le titre de ce qu'on montre, en haut a gauche.
    fn intitule(&self, wd: &mut W, x: f32, y: f32) {
        let s = wd.s;
        if let Some(m) = self.montre.as_ref().filter(|m| !m.titre.is_empty()) {
            wd.ui.rect(x, y, Ui::text_width(&m.titre, s) + 8.0 * s, 13.0 * s, [0.0, 0.0, 0.02, 0.7]);
            wd.ui.text(x + 4.0 * s, y + 3.0 * s, s, &m.titre, [1.0, 0.86, 0.36, 1.0]);
        }
    }

    /// Le gisement sous la souris, a lire a la suite du lieu.
    fn dessous(&self) -> String {
        if let Some(p) = self.sur.and_then(|k| self.montre.as_ref()?.points.get(k)) {
            return format!("  -  {}", p.1);
        }
        self.vise.map_or(String::new(), |g| format!("  -  {}", g.ecrit()))
    }

    /// La camera du globe pour cette image, s'il est a l'ecran.
    pub fn camera(&mut self, dt: f32, inp: &Input, (w, h): (f32, f32), gfx: &crate::gfx::Gfx) -> Option<vue_globe::Camera> {
        let g = self.globe.as_mut()?;
        let sol = |l: [f64; 2]| gfx.horizon.as_ref().and_then(|z| z.sol(shared::planete::globe::direction_latlon(l[0], l[1])));
        // Le sol arrive peu a peu, de plus en plus fin : la vue ne saute pas.
        if let Some(s) = sol(g.vise()) {
            g.sol += (s.max(0.0) - g.sol) * (1.0 - (-dt as f64 * 8.0).exp());
        }
        for (k, l) in [Some(self.ici), self.choix].into_iter().enumerate() {
            if let Some(s) = l.and_then(sol) {
                self.sols[k] = s.max(0.0);
            }
        }
        let uv = ((inp.mouse.0 / w) as f64, (inp.mouse.1 / h) as f64);
        let dessus = inp.mouse.1 < self.bord;
        if dessus && inp.scroll != 0.0 {
            g.zoomer(uv, 0.72f64.powf(inp.scroll.clamp(-10.0, 10.0) as f64));
        }
        if let Some(l) = g.bouger(dt as f64, (w / h) as f64, uv, dessus, inp.lmb_click, inp.lmb, inp.rmb_click, inp.rmb) {
            (self.choix, self.refuse) = (Some(l), false);
        }
        let cam = g.camera();
        self.frontieres = crate::frontieres::pays().map_or(Vec::new(), |p| cam.frontieres(p.morceaux(g.distance() / 1500.0), g.distance(), &sol));
        self.rails = cam.frontieres(crate::frontieres::rails(g.distance() / 800.0), g.distance(), &sol);
        self.vue_du_globe = Some(cam);
        self.vue_du_globe
    }

    /// Garde la vue sur la carte.
    fn borner(&mut self) {
        let (x, y, z) = &mut self.vue;
        *z = z.clamp(*ZOOM.start(), *ZOOM.end());
        let m = 0.5 / *z;
        (*x, *y) = (x.clamp(m, 1.0 - m), y.clamp(m, 1.0 - m));
    }

    /// Le point de la carte sous ce point du cadre (0 a 1).
    fn sous(&self, u: f32, v: f32) -> (f32, f32) {
        (self.vue.0 + (u - 0.5) / self.vue.2, self.vue.1 + (v - 0.5) / self.vue.2)
    }

    fn lieu(&self, u: f32, v: f32) -> [f64; 2] {
        let (x, y) = self.sous(u, v);
        [(90.0 - y as f64 * 180.0).clamp(-90.0, 90.0), (x as f64 * 360.0 - 180.0).clamp(-180.0, 180.0)]
    }

    /// Grossit de `k` autour du point du cadre (u, v), qui reste ou il est.
    fn zoomer(&mut self, u: f32, v: f32, k: f32) {
        let (x, y) = self.sous(u, v);
        self.vue.2 = (self.vue.2 * k).clamp(*ZOOM.start(), *ZOOM.end());
        (self.vue.0, self.vue.1) = (x - (u - 0.5) / self.vue.2, y - (v - 0.5) / self.vue.2);
        self.borner();
    }
}

pub(crate) fn dessiner(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), haut: f32) {
    let s = wd.s;
    let ciel = sh.game.as_ref().map_or(Ciel::new(0, 0.25), |g| g.ciel_terre());
    let Some(c) = sh.carte.as_mut() else {
        sh.screen = Screen::Game;
        return;
    };
    let bh = 20.0 * s;
    let bas = h - bh - 8.0 * s;
    if c.globe.is_some() {
        le_globe(c, wd, (w, h), bas, &ciel);
    } else {
        // Le cadre, deux fois plus large que haut, au-dessus d'une ligne et des boutons.
        let mw = (w - 16.0 * s).min((bas - 18.0 * s - haut) * 2.0).floor();
        let mh = (mw / 2.0).floor();
        let (mx, my) = (((w - mw) / 2.0).floor(), haut);
        let dessus = wd.over(mx, my, mw, mh);
        let (u, v) = ((wd.mouse.0 - mx) / mw, (wd.mouse.1 - my) / mh);
        if dessus && inp.scroll != 0.0 {
            c.zoomer(u, v, 1.25f32.powf(inp.scroll.clamp(-10.0, 10.0)));
        }
        if wd.click && dessus {
            c.prise = Some((wd.mouse, false));
        }
        if let Some((p, glisse)) = c.prise {
            let (dx, dy) = (wd.mouse.0 - p.0, wd.mouse.1 - p.1);
            if wd.down {
                if glisse || dx.hypot(dy) > 4.0 * s {
                    c.vue.0 -= dx / mw / c.vue.2;
                    c.vue.1 -= dy / mh / c.vue.2;
                    c.borner();
                    c.prise = Some((wd.mouse, true));
                }
            } else {
                if !glisse && dessus {
                    (c.choix, c.refuse) = (Some(c.lieu(u, v)), false);
                }
                c.prise = None;
            }
        }
        let ((x0, y0), (x1, y1)) = (c.sous(0.0, 0.0), c.sous(1.0, 1.0));
        wd.ui.rect(mx - 2.0 * s, my - 2.0 * s, mw + 4.0 * s, mh + 4.0 * s, [0.85, 0.65, 0.16, 1.0]);
        wd.ui.rect(mx, my, mw, mh, [0.09, 0.22, 0.42, 1.0]);
        // L'image prend toute la largeur de la page, et la moitie de sa hauteur.
        wd.ui.photo(mx, my, mw, mh, [x0, y0 * 0.5, x1, y1 * 0.5]);
        let (vue, metre) = (c.vue, mw * c.vue.2 / 40_030_000.0);
        c.voile.peindre(
            wd,
            [mx, my, mx + mw, my + mh],
            &ciel,
            metre,
            |px, py| {
                let (x, y) = (vue.0 + ((px - mx) / mw - 0.5) / vue.2, vue.1 + ((py - my) / mh - 0.5) / vue.2);
                Some([(90.0 - y as f64 * 180.0).clamp(-90.0, 90.0), (x as f64 * 360.0 - 180.0).clamp(-180.0, 180.0)])
            },
            |l| {
                let (x, y) = place(l);
                Some((mx + (x - x0) / (x1 - x0) * mw, my + (y - y0) / (y1 - y0) * mh))
            },
        );
        c.voile.legende(wd, mx + 2.0 * s, my + mh - 2.0 * s);
        if let Some(p) = crate::frontieres::pays() {
            let ecran = |p: [f64; 2]| {
                let (x, y) = place([p[1], p[0]]);
                (mx + (x - x0) / (x1 - x0) * mw, my + (y - y0) / (y1 - y0) * mh)
            };
            let cadre = [mx, my, mx + mw, my + mh];
            let vu = |c: &[f64; 4]| {
                let (a, b) = (ecran([c[0], c[3]]), ecran([c[2], c[1]]));
                b.0 >= cadre[0] && a.0 <= cadre[2] && b.1 >= cadre[1] && a.1 <= cadre[3]
            };
            // Ce que vaut un pixel, en metres.
            let metres = 40_030_000.0 / (mw * c.vue.2) as f64;
            let voies: Vec<_> = crate::frontieres::rails(metres).iter().filter(|m| vu(&m.cadre)).flat_map(|m| m.points.windows(2)).map(|q| [ecran(q[0]), ecran(q[1])]).collect();
            crate::frontieres::tracer_rails(wd.ui, &voies, cadre, (s * 0.5).max(1.0));
            let segments: Vec<_> = p.morceaux(metres / 3.0).iter().filter(|m| vu(&m.cadre)).flat_map(|m| m.points.windows(2)).map(|q| [ecran(q[0]), ecran(q[1])]).collect();
            crate::frontieres::tracer(wd.ui, &segments, cadre, (s * 0.5).max(1.0));
        }
        if c.couche > 0 {
            let metre = mw * c.vue.2 / 40_030_000.0;
            c.semer(wd, [mx, my, mx + mw, my + mh], metre, |g| {
                let (x, y) = place([g.lat, g.lon]);
                Some((mx + (x - x0) / (x1 - x0) * mw, my + (y - y0) / (y1 - y0) * mh))
            });
        }
        if c.couche > 0 {
            legende(wd, c.couche, mx + 2.0 * s, my + mh - 2.0 * s);
        }
        let bout = |(x, y): (f32, f32)| (mx + ((x - x0) / (x1 - x0)).clamp(0.0, 1.0) * mw, my + ((y - y0) / (y1 - y0)).clamp(0.0, 1.0) * mh);
        let (gl, gh) = (vivant::GRILLE.0 as f32, vivant::GRILLE.1 as f32);
        for (l, d, f) in &c.aires {
            let (a, b) = (bout((*d as f32 / gl, *l as f32 / gh)), bout((*f as f32 / gl, (*l as f32 + 1.0) / gh)));
            if b.0 > a.0 && b.1 > a.1 {
                wd.ui.rect(a.0, a.1, b.0 - a.0, b.1 - a.1, AIRE);
            }
        }
        c.piquer(wd, [mx, my, mx + mw, my + mh], |l| {
            let (x, y) = place(l);
            Some((mx + (x - x0) / (x1 - x0) * mw, my + (y - y0) / (y1 - y0) * mh))
        });
        c.intitule(wd, mx + 2.0 * s, my + 2.0 * s);
        let mut marque = |l: [f64; 2], rgb: [f32; 3]| {
            let (x, y) = place(l);
            let (a, b) = ((x - x0) / (x1 - x0), (y - y0) / (y1 - y0));
            if (0.0..=1.0).contains(&a) && (0.0..=1.0).contains(&b) {
                let (px, py) = ((mx + a * mw).floor(), (my + b * mh).floor());
                wd.ui.rect(px - 3.0 * s, py - 3.0 * s, 6.0 * s, 6.0 * s, [0.1, 0.06, 0.05, 1.0]);
                wd.ui.rect(px - 2.0 * s, py - 2.0 * s, 4.0 * s, 4.0 * s, [rgb[0], rgb[1], rgb[2], 1.0]);
            }
        };
        marque(c.ici, [1.0, 1.0, 1.0]);
        if let Some(l) = c.choix {
            marque(l, [0.95, 0.2, 0.15]);
        }
        let ligne = match (c.choix, dessus) {
            _ if c.refuse => MER.into(),
            (_, true) => crate::frontieres::ecrit(c.lieu(u, v)) + &c.dessous() + &c.voile.dire(c.lieu(u, v), &ciel),
            (Some(l), _) => crate::frontieres::ecrit(l) + &c.voile.dire(l, &ciel),
            _ => "Cliquez sur la carte ; molette : zoom, glisser : se déplacer".into(),
        };
        wd.ui.text(((w - Ui::text_width(&ligne, s)) / 2.0).floor(), my + mh + 6.0 * s, s, &ligne, if c.choix.is_some() { WHITE } else { GREY });
    }
    let ecart = 4.0 * s;
    let bw = ((w - 16.0 * s - 6.0 * ecart) / 7.0).min(112.0 * s).floor();
    let x = ((w - 7.0 * bw - 6.0 * ecart) / 2.0).floor();
    let voyage = !c.lecture;
    let aller = voyage && wd.button(x, bas, bw, bh, if c.choix.is_some() { "Aller ici" } else { "Choisir un lieu" });
    let hasard = voyage && wd.button(x + bw + ecart, bas, bw, bh, "Au hasard");
    let retour = wd.button(x + 2.0 * (bw + ecart), bas, bw, bh, if voyage { "Rester ici" } else { "Retour" });
    // Ce que l'on trouve au lieu choisi, ou ici.
    let livre = wd.button(x + 6.0 * (bw + ecart), bas, bw, bh, if c.choix.is_some() { "Ce qui est là" } else { "Encyclopédie" });
    if wd.button(x + 3.0 * (bw + ecart), bas, bw, bh, if c.globe.is_some() { "Carte à plat" } else { "Globe" }) {
        c.changer();
    }
    if wd.button(x + 4.0 * (bw + ecart), bas, bw, bh, SOUS_SOL[c.couche].0) {
        c.creuser();
    }
    if wd.button(x + 5.0 * (bw + ecart), bas, bw, bh, carte_ciel::COUCHES[c.voile.couche]) {
        c.aerer();
    }
    let lieu = if aller { c.choix } else { None };
    if lieu.is_some() || hasard {
        if let Some(g) = &sh.game {
            g.net.send(ClientMsg::Naitre { lieu });
        }
    }
    // La carte reste jusqu'a l'arrivee, ou jusqu'au refus du lieu.
    if lieu.is_some() || hasard {
        c.attente = Some(sh.t);
        if let Some(g) = &mut sh.game {
            g.arrive = false;
        }
    }
    let (ici, choix) = (c.ici, c.choix);
    if livre {
        match sh.encyclopedie.as_mut().filter(|_| choix.is_none()) {
            Some(e) => e.carte = voyage.then_some(ici),
            None => {
                let mut e = Encyclopedie::du_lieu(choix.unwrap_or(ici));
                e.carte = voyage.then_some(ici);
                sh.encyclopedie = Some(e);
            }
        }
        sh.screen = Screen::Encyclopedie;
        return;
    }
    if retour && !voyage {
        sh.screen = Screen::Encyclopedie;
        return;
    }
    if retour || c.attente.is_some_and(|t| !(0.0..10.0).contains(&(sh.t - t))) {
        sh.screen = Screen::Game;
    }
}

/// La couleur de l'aire d'une espece.
const AIRE: [f32; 4] = [1.0, 0.45, 0.1, 0.42];

/// Les mineraux decouverts en un lieu, a lire sous la souris.
fn decouverts(lieu: u16, nom: &str) -> String {
    let l = crate::langue::get() as usize;
    let m = mineraux::du_lieu(lieu);
    let noms: Vec<&str> = m.iter().take(4).map(|k| mineraux::tous()[*k as usize].noms).map(|n| if n[l.min(2)].is_empty() { n[0] } else { n[l.min(2)] }).collect();
    let reste = if m.len() > 4 { format!(", +{}", m.len() - 4) } else { String::new() };
    format!("{nom} : {}{reste}", noms.join(", "))
}

/// L'encyclopedie ouvre la carte sur une de ses pages.
pub(crate) fn montrer(sh: &mut Shell, m: Montre) {
    let Some(e) = sh.encyclopedie.as_ref() else { return };
    let mut c = Carte::ouvrir(e.carte.or(e.ici()).unwrap_or([46.2, 6.1]));
    c.lecture = e.carte.is_none();
    c.montrer(Some(m));
    sh.carte = Some(c);
    sh.screen = Screen::Carte;
}

/// Une distance a lire : « 340 m », « 12 km ».
pub(crate) fn loin(m: f64) -> String {
    if m < 1000.0 { format!("{m:.0} m") } else if m < 20_000.0 { format!("{:.1} km", m / 1000.0).replace('.', ",") } else { format!("{:.0} km", m / 1000.0) }
}

/// Par-dessus le globe, que le jeu dessine : les deux lieux marques et une ligne.
fn le_globe(c: &mut Carte, wd: &mut W, (w, h): (f32, f32), bas: f32, ciel: &Ciel) {
    let s = wd.s;
    c.bord = bas - 14.0 * s;
    let (Some(g), Some(cam)) = (&c.globe, c.vue_du_globe) else { return };
    let e = |p: (f64, f64)| (p.0 as f32 * w, p.1 as f32 * h);
    let metre = h / (0.73 * g.distance() as f32);
    c.voile.peindre(wd, [0.0, 26.0 * s, w, c.bord], ciel, metre, |x, y| g.lieu(((x / w) as f64, (y / h) as f64)), |l| cam.a_l_ecran(vue_globe::point(l, 0.0)).map(e));
    c.voile.legende(wd, 2.0 * s, c.bord - 2.0 * s);
    let voies: Vec<_> = c.rails.iter().map(|q| q.map(e)).collect();
    crate::frontieres::tracer_rails(wd.ui, &voies, [0.0, 0.0, w, c.bord], (s * 0.5).max(1.0));
    let segments: Vec<_> = c.frontieres.iter().map(|q| q.map(e)).collect();
    crate::frontieres::tracer(wd.ui, &segments, [0.0, 0.0, w, c.bord], (s * 0.5).max(1.0));
    if c.couche > 0 {
        let bord = c.bord;
        c.semer(wd, [0.0, 0.0, w, bord], metre, |x| cam.a_l_ecran(vue_globe::point([x.lat, x.lon], 0.0)).map(e));
        legende(wd, c.couche, 2.0 * s, bord - 2.0 * s);
    }
    // L'aire de l'espece, par carres de deux degres et demi au plus ; de pres, ils se serrent.
    let coin = |l: f32, c: f32| cam.a_l_ecran(vue_globe::point([90.0 - l as f64 * 0.5, c as f64 * 0.5 - 180.0], 0.0)).map(|p| [p.0 as f32 * w, p.1 as f32 * h]);
    for (l, d, f) in &c.aires {
        let mut a = *d;
        while a < *f {
            let b = (a + 5).min(*f);
            let (l, x, y) = (*l as f32, a as f32, b as f32);
            if let (Some(p), Some(q), Some(r), Some(t)) = (coin(l, x), coin(l, y), coin(l + 1.0, y), coin(l + 1.0, x)) {
                wd.ui.quad4([p, q, r, t], [Ui::white(); 4], [AIRE; 4]);
            }
            a = b;
        }
    }
    let bord = c.bord;
    c.piquer(wd, [0.0, 0.0, w, bord], |l| cam.a_l_ecran(vue_globe::point(l, 0.0)).map(e));
    c.intitule(wd, 4.0 * s, 28.0 * s);
    let Some(g) = &c.globe else { return };
    for (l, sol, rgb) in [(Some(c.ici), c.sols[0], [1.0, 1.0, 1.0]), (c.choix, c.sols[1], [0.95, 0.2, 0.15])] {
        if let Some((u, v)) = l.and_then(|l| cam.a_l_ecran(vue_globe::point(l, sol))) {
            let (px, py) = ((u as f32 * w).floor(), (v as f32 * h).floor());
            wd.ui.rect(px - 3.0 * s, py - 3.0 * s, 6.0 * s, 6.0 * s, [0.1, 0.06, 0.05, 1.0]);
            wd.ui.rect(px - 2.0 * s, py - 2.0 * s, 4.0 * s, 4.0 * s, [rgb[0], rgb[1], rgb[2], 1.0]);
        }
    }
    let uv = ((wd.mouse.0 / w) as f64, (wd.mouse.1 / h) as f64);
    let lieu = if wd.mouse.1 < c.bord { g.lieu(uv) } else { None }.or(c.choix);
    let ligne = match lieu {
        _ if c.refuse => MER.into(),
        Some(l) => format!("{}{}{}  -  vu de {}", crate::frontieres::ecrit(l), c.dessous(), c.voile.dire(l, ciel), loin(g.distance())),
        None => "Glisser : tourner la Terre ; molette : zoom ; clic droit : pencher ; clic : choisir".into(),
    };
    wd.ui.rect(0.0, bas - 14.0 * s, w, h - bas + 14.0 * s, [0.0, 0.0, 0.02, 0.55]);
    wd.ui.text(((w - Ui::text_width(&ligne, s)) / 2.0).floor(), bas - 10.0 * s, s, &ligne, WHITE);
}

/// Les donnees dont la Terre est faite (lot J6), telles que les dit le manifeste de la recette : noms, versions, licences
/// et credits, mot pour mot.
const SOURCES: &str = include_str!("../carte/sources.json");
/// Celles des pays, que le jeu porte lui-meme.
const SOURCES_DES_PAYS: &str = include_str!("../carte/sources-pays.json");
/// Celles des arbres, des plantes, des animaux et des gisements.
const SOURCES_DES_RICHESSES: &str = include_str!("../carte/sources-richesses.json");
const SOURCES_DES_LIEUX: &str = include_str!("../carte/sources-lieux.json");
const SOURCES_DES_RAILS: &str = include_str!("../carte/sources-rails.json");
const SOURCES_DU_VIVANT: &str = include_str!("../carte/sources-vivant.json");
const SOURCES_DE_L_AIR: &str = include_str!("../carte/sources-air.json");

struct Source {
    nom: String,
    version: String,
    licence: String,
    credit: String,
}

fn sources() -> Vec<Source> {
    let v: Vec<serde_json::Value> = [SOURCES, SOURCES_DES_PAYS, SOURCES_DES_RICHESSES, SOURCES_DES_LIEUX, SOURCES_DES_RAILS, SOURCES_DU_VIVANT, SOURCES_DE_L_AIR].iter().flat_map(|t| serde_json::from_str::<Vec<_>>(t).unwrap_or_default()).collect();
    let mot = |s: &serde_json::Value, k: &str| s[k].as_str().unwrap_or_default().to_string();
    v.iter().map(|s| Source { nom: mot(s, "nom"), version: mot(s, "version"), licence: mot(s, "licence"), credit: mot(s, "credit") }).collect()
}

/// Les lignes de la page, et ce qu'elles sont : 0 un nom, 1 une licence, 2 un credit, 3 rien.
fn lignes(s: f32, large: f32) -> Vec<(u8, String)> {
    let mut l = Vec::new();
    for d in sources() {
        l.push((0, format!("{} ({})", d.nom, d.version)));
        l.extend(crate::chatbox::wrap(&format!("Licence : {}", d.licence), s, large).into_iter().map(|t| (1, t)));
        for part in d.credit.lines() {
            l.extend(crate::chatbox::wrap(part, s, large).into_iter().map(|t| (2, t)));
        }
        l.push((3, String::new()));
    }
    l
}

/// Parametres -> Donnees de la Terre. Vrai quand on la ferme.
pub(crate) fn credits(wd: &mut W, inp: &Input, (w, h): (f32, f32), haut: f32, defile: &mut usize) -> bool {
    let s = wd.s;
    let bas = h - 28.0 * s;
    let pw = (w - 24.0 * s).min(560.0 * s).floor();
    let px = ((w - pw) / 2.0).floor();
    let l = lignes(s, pw - 16.0 * s);
    let n = (((bas - 6.0 * s - haut) / (11.0 * s)) as usize).max(1);
    if inp.scroll != 0.0 {
        *defile = if inp.scroll > 0.0 { defile.saturating_sub(3) } else { *defile + 3 };
    }
    *defile = (*defile).min(l.len().saturating_sub(n));
    wd.ui.rect(px, haut - 4.0 * s, pw, n as f32 * 11.0 * s + 8.0 * s, [0.0, 0.0, 0.02, 0.55]);
    for (k, (sorte, t)) in l.iter().skip(*defile).take(n).enumerate() {
        let c = match sorte {
            0 => [1.0, 0.86, 0.36, 1.0],
            1 => GREY,
            _ => WHITE,
        };
        wd.ui.text(px + 8.0 * s, haut + k as f32 * 11.0 * s, s, t, c);
    }
    let (bw, e) = (90.0 * s, 4.0 * s);
    let x = ((w - 3.0 * bw - 2.0 * e) / 2.0).floor();
    if wd.button(x, bas, bw, 20.0 * s, "Précédent") {
        *defile = defile.saturating_sub(n);
    }
    if wd.button(x + bw + e, bas, bw, 20.0 * s, "Suivant") {
        *defile = (*defile + n).min(l.len().saturating_sub(n));
    }
    wd.button(x + 2.0 * (bw + e), bas, bw, 20.0 * s, "Retour")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// J6 : chaque credit du manifeste est a l'ecran mot pour mot, avec sa version, dans des lettres que la police a.
    #[test]
    fn les_credits_sont_mot_pour_mot() {
        let mots = |t: &str| t.split_whitespace().map(str::to_string).collect::<Vec<_>>();
        let l = lignes(2.0, 700.0);
        let ecran = mots(&l.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(" ")).join(" ");
        assert!(sources().len() >= 22);
        for d in sources() {
            assert!(ecran.contains(&mots(&d.credit).join(" ")), "{}", d.nom);
            assert!(ecran.contains(&format!("{} ({})", d.nom, d.version)));
            assert!(!d.licence.is_empty() && !d.credit.is_empty());
            for c in d.credit.chars().filter(|c| !c.is_whitespace()) {
                assert!(crate::font::shape(c).is_some(), "la police n'a pas {c:?}");
            }
        }
        // La copie du jeu est celle de la recette, si elle est la.
        let racine = std::env::var("EPICUBE_RECETTE").unwrap_or_else(|_| "/Volumes/Gdisk 500to/planete/recette/v1".into());
        if let Ok(t) = std::fs::read_to_string(std::path::Path::new(&racine).join("manifeste.json")) {
            let m: serde_json::Value = serde_json::from_str(&t).unwrap();
            assert_eq!(m["sources"], serde_json::from_str::<serde_json::Value>(SOURCES).unwrap());
        }
    }

    /// J4 : l'image est entiere ; on pointe ce qu'on voit, a tous les grossissements ; la vue reste sur la carte.
    #[test]
    fn la_carte_du_monde_se_pointe() {
        let mut c = Carte::ouvrir([46.2, 6.1]);
        let (w, h, rgba) = c.image.take().expect("l'image");
        assert_eq!((w, h, rgba.len()), (crate::shashin::SIDE, crate::shashin::SIDE / 2, 2048 * 1024 * 4));
        // Le Sahara est ocre, l'Atlantique bleu, l'Antarctique blanc.
        let au = |l: [f64; 2]| { let (x, y) = place(l); let k = ((y * h as f32) as usize * w as usize + (x * w as f32) as usize) * 4; [rgba[k] as i32, rgba[k + 1] as i32, rgba[k + 2] as i32] };
        let (sable, mer, glace) = (au([23.0, 10.0]), au([30.0, -40.0]), au([-80.0, 60.0]));
        assert!(sable[0] > sable[2] + 40 && mer[2] > mer[0] + 40 && glace.iter().all(|v| *v > 200), "{sable:?} {mer:?} {glace:?}");
        let vise = place([45.9763, 7.6586]);
        for _ in 0..12 {
            let (u, v) = ((vise.0 - c.vue.0) * c.vue.2 + 0.5, (vise.1 - c.vue.1) * c.vue.2 + 0.5);
            let l = c.lieu(u, v);
            assert!((l[0] - 45.9763).abs() < 0.01 && (l[1] - 7.6586).abs() < 0.01, "{l:?}");
            c.zoomer(u, v, 1.25);
            assert!(c.sous(0.0, 0.0).0 >= -1e-4 && c.sous(1.0, 1.0).1 <= 1.0001);
        }
        c.vue = (-3.0, 9.0, 0.1);
        c.borner();
        assert_eq!(c.vue, (0.5, 0.5, 1.0));
    }
}

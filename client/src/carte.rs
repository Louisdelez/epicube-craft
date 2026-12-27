//! La carte du monde (lot J4 de `docs/plan-terre/07-jeu-et-service.md`) : la Terre a plat, pour choisir ou naitre ou se
//! teleporter (`/carte`). L'image est tiree de la recette (`outils/planete-recette`, `carte-du-monde`). La molette
//! rapproche, on glisse pour se deplacer, un clic pointe un lieu. Un bouton passe de la carte au globe (`vue_globe`).
use crate::menu::{GREY, W, WHITE};
use crate::ui::Ui;
use crate::vue_globe::{self, Globe};
use crate::{Input, Screen, Shell};
use shared::proto::ClientMsg;

const IMAGE: &[u8] = include_bytes!("../carte/monde.png");
const MER: &str = "C'est la pleine mer : choisissez un point plus près des terres";
/// De la Terre entiere a une region de deux mille kilometres.
const ZOOM: std::ops::RangeInclusive<f32> = 1.0..=20.0;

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
        Carte { image, vue: (0.5, 0.5, 1.0), ici, choix: None, prise: None, globe, sols: [0.0; 2], bord: 0.0, vue_du_globe: None, frontieres: Vec::new(), attente: None, refuse: false }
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
        self.frontieres = crate::frontieres::pays().map_or(Vec::new(), |p| cam.frontieres(p, g.distance(), sol));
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
    let Some(c) = sh.carte.as_mut() else {
        sh.screen = Screen::Game;
        return;
    };
    let bh = 20.0 * s;
    let bas = h - bh - 8.0 * s;
    if c.globe.is_some() {
        le_globe(c, wd, (w, h), bas);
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
            let segments: Vec<_> = p.morceaux(metres / 3.0).iter().filter(|m| vu(&m.cadre)).flat_map(|m| m.points.windows(2)).map(|q| [ecran(q[0]), ecran(q[1])]).collect();
            crate::frontieres::tracer(wd.ui, &segments, cadre, (s * 0.5).max(1.0));
        }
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
            (_, true) => crate::frontieres::ecrit(c.lieu(u, v)),
            (Some(l), _) => crate::frontieres::ecrit(l),
            _ => "Cliquez sur la carte ; molette : zoom, glisser : se déplacer".into(),
        };
        wd.ui.text(((w - Ui::text_width(&ligne, s)) / 2.0).floor(), my + mh + 6.0 * s, s, &ligne, if c.choix.is_some() { WHITE } else { GREY });
    }
    let ecart = 4.0 * s;
    let bw = ((w - 16.0 * s - 3.0 * ecart) / 4.0).min(130.0 * s).floor();
    let x = ((w - 4.0 * bw - 3.0 * ecart) / 2.0).floor();
    let aller = wd.button(x, bas, bw, bh, if c.choix.is_some() { "Aller ici" } else { "Choisissez un lieu" });
    let hasard = wd.button(x + bw + ecart, bas, bw, bh, "Au hasard");
    let retour = wd.button(x + 2.0 * (bw + ecart), bas, bw, bh, "Rester ici");
    if wd.button(x + 3.0 * (bw + ecart), bas, bw, bh, if c.globe.is_some() { "Carte à plat" } else { "Globe" }) {
        c.changer();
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
    if retour || c.attente.is_some_and(|t| !(0.0..10.0).contains(&(sh.t - t))) {
        sh.screen = Screen::Game;
    }
}

/// Une distance a lire : « 340 m », « 12 km ».
fn loin(m: f64) -> String {
    if m < 1000.0 { format!("{m:.0} m") } else if m < 20_000.0 { format!("{:.1} km", m / 1000.0).replace('.', ",") } else { format!("{:.0} km", m / 1000.0) }
}

/// Par-dessus le globe, que le jeu dessine : les deux lieux marques et une ligne.
fn le_globe(c: &mut Carte, wd: &mut W, (w, h): (f32, f32), bas: f32) {
    let s = wd.s;
    c.bord = bas - 14.0 * s;
    let (Some(g), Some(cam)) = (&c.globe, &c.vue_du_globe) else { return };
    let e = |p: (f64, f64)| (p.0 as f32 * w, p.1 as f32 * h);
    let segments: Vec<_> = c.frontieres.iter().map(|q| q.map(e)).collect();
    crate::frontieres::tracer(wd.ui, &segments, [0.0, 0.0, w, c.bord], (s * 0.5).max(1.0));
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
        Some(l) => format!("{}  -  vu de {}", crate::frontieres::ecrit(l), loin(g.distance())),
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

struct Source {
    nom: String,
    version: String,
    licence: String,
    credit: String,
}

fn sources() -> Vec<Source> {
    let v: Vec<serde_json::Value> = [SOURCES, SOURCES_DES_PAYS].iter().flat_map(|t| serde_json::from_str::<Vec<_>>(t).unwrap_or_default()).collect();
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
        assert!(sources().len() >= 16);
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

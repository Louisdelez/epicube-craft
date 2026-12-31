//! L'encyclopedie de la Terre (docs/plan-terre/11-tout-sur-terre.md), ouverte avec sa touche ou depuis la carte :
//! - les 118 elements, dans le tableau periodique ;
//! - tous les mineraux connus, leur formule et ou on les trouve ;
//! - les especes que l'on a vraiment vues ici, ou dans le monde entier.
//! Une recherche lit les noms dans toutes les langues ; « Voir sur la carte » montre ou la chose se trouve.
use crate::langue;
use crate::menu::{coupe, type_into, GREY, W, WHITE};
use crate::ui::Ui;
use crate::{Input, Screen, Shell};
use shared::creatif::fold;
use shared::items::Id;
use shared::planete::elements::{self, Nature};
use glam::{Quat, Vec3};
use shared::planete::{ecoregions, especes, gisements, globe, mineraux, vivant};

const OR: [f32; 4] = crate::theme::TEXTE;
const FOND: [f32; 4] = crate::theme::voile(crate::theme::NUIT, 0.6);
/// Au plus tant d'especes dans une liste : au-dela, on precise sa recherche.
const LONGUE: usize = 3000;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Onglet {
    Elements,
    Mineraux,
    Vivant,
}

/// Ce qui decide d'une liste : elle ne se refait que s'il change.
type Cle = (Onglet, String, Option<u8>, usize, bool);

pub struct Encyclopedie {
    onglet: Onglet,
    texte: String,
    /// L'element dont on veut les mineraux.
    avec: Option<u8>,
    /// Le groupe d'especes montre (indice dans `vivant::GROUPES`).
    groupe: usize,
    /// Seulement ce qui vit ici, pas dans le monde entier.
    pres: bool,
    /// L'endroit dont on parle : le joueur, ou le point choisi sur la carte.
    ici: Option<[f64; 2]>,
    /// L'element choisi, et la ligne choisie de la liste.
    element: usize,
    choix: Option<u32>,
    liste: Vec<u32>,
    cle: Option<Cle>,
    defile: usize,
    /// La carte ouverte par le serveur d'ou l'on vient : on y revient en partant.
    pub carte: Option<[f64; 2]>,
    /// Les endroits de l'espece choisie, et leur nombre.
    lieux: Option<(u32, Vec<vivant::Lieu>)>,
}

/// Une chose a montrer sur la carte.
pub struct Montre {
    pub titre: String,
    pub points: Vec<([f64; 2], String)>,
    pub lieux: Vec<vivant::Lieu>,
}

impl Encyclopedie {
    pub fn ouvrir(ici: Option<[f64; 2]>) -> Encyclopedie {
        Encyclopedie { onglet: Onglet::Elements, texte: String::new(), avec: None, groupe: 0, pres: ici.is_some(), ici, element: 0, choix: None, liste: Vec::new(), cle: None, defile: 0, carte: None, lieux: None }
    }

    /// Ouverte sur ce qui vit a cet endroit.
    pub fn du_lieu(ici: [f64; 2]) -> Encyclopedie {
        Encyclopedie { onglet: Onglet::Vivant, ..Encyclopedie::ouvrir(Some(ici)) }
    }

    pub fn ici(&self) -> Option<[f64; 2]> {
        self.ici
    }

    /// Une autre place, sans perdre ce qu'on lisait.
    pub fn deplacer(&mut self, ici: Option<[f64; 2]>) {
        if self.ici != ici {
            (self.ici, self.cle) = (ici, None);
        }
    }

    fn refaire(&mut self) {
        let cle = (self.onglet, self.texte.clone(), self.avec, self.groupe, self.pres && self.ici.is_some());
        if self.cle.as_ref() == Some(&cle) {
            return;
        }
        let mots: Vec<String> = self.texte.split_whitespace().map(fold).collect();
        self.liste = match self.onglet {
            Onglet::Elements => Vec::new(),
            Onglet::Mineraux => {
                let dit = |m: &mineraux::Mineral| {
                    let t = fold(&format!("{} {} {} {}", m.noms[0], m.noms[1], m.noms[2], m.classe));
                    mots.iter().all(|x| t.contains(x.as_str())) && self.avec.is_none_or(|z| m.elements().contains(&z))
                };
                (0..).zip(mineraux::tous()).filter(|(_, m)| dit(m)).map(|(k, _)| k).collect()
            }
            Onglet::Vivant => {
                let a = vivant::atlas();
                match self.ici.filter(|_| self.pres) {
                    Some([lat, lon]) => {
                        let v = a.especes(lat, lon, self.groupe).iter().copied();
                        if mots.is_empty() {
                            v.collect()
                        } else {
                            v.filter(|e| {
                                let f = a.fiche(*e);
                                let t = fold(&format!("{} {} {} {} {}", f.savant, f.noms[0], f.noms[1], f.noms[2], f.famille));
                                mots.iter().all(|m| t.contains(m.as_str()))
                            })
                            .collect()
                        }
                    }
                    None => a.cherche(&mots, Some(self.groupe), LONGUE),
                }
            }
        };
        (self.cle, self.defile) = (Some(cle), 0);
        self.choix = self.liste.first().copied();
    }
}

/// Ou l'on est sur la Terre, si l'on y est.
fn ici(sh: &Shell) -> Option<[f64; 2]> {
    let g = sh.game.as_ref().filter(|g| shared::terre::globe(g.dim))?;
    let p = g.abs(g.pos);
    let (lat, lon) = globe::latlon_de(p[0], p[2]);
    (!globe::au_coeur(p[2])).then_some([lat, lon])
}

/// La touche de l'encyclopedie : elle rouvre la page ou on l'avait laissee.
pub fn basculer(sh: &mut Shell) {
    let la = ici(sh);
    match sh.encyclopedie.as_mut() {
        Some(e) => e.deplacer(la),
        None => sh.encyclopedie = Some(Encyclopedie::ouvrir(la)),
    }
    // Sur ce que l'on regarde, si c'est une chose qu'elle connait.
    if let (Some(e), Some(v)) = (sh.encyclopedie.as_mut(), sh.game.as_ref().and_then(|g| g.vise_vrai)) {
        e.montrer(v);
    }
    sh.screen = Screen::Encyclopedie;
}

/// Ce que le joueur regarde, sur la vraie Terre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Vise {
    Espece(vivant::Espece),
    Mineral(u16),
}

impl Vise {
    /// Une creature, a cet endroit.
    pub fn bete(e: shared::mobs::Espece, lat: f64, lon: f64) -> Option<Vise> {
        especes::espece_ici(e, lat, lon).map(Vise::Espece)
    }

    /// Un bloc : la plante d'ici, ou le mineral d'une roche a cristaux.
    pub fn bloc((b, m): (shared::blocks::B, u8), p: [i32; 3], lat: f64, lon: f64) -> Option<Vise> {
        if mineraux::CRISTAUX.iter().any(|c| c.0 == b) {
            return Some(Vise::Mineral(mineraux::poche(p, mineraux::ROCHES[(m as usize).min(mineraux::ROCHES.len() - 1)].0)));
        }
        especes::plante_ici(b, p[0], p[2], lat, lon).map(Vise::Espece)
    }

    /// Son nom, et ce que c'est.
    pub fn dire(&self) -> (String, String) {
        match *self {
            Vise::Espece(r) => {
                let a = vivant::atlas();
                let f = a.fiche(r);
                (cap(f.nom(langue::get() as usize)), format!("{} - {}", f.savant, mot(vivant::GROUPES[a.groupe(r)])))
            }
            Vise::Mineral(k) => {
                let m = &mineraux::tous()[k as usize];
                (cap(nom_de(&m.noms)), format!("{} - {}", m.formule, cap(mot(m.classe))))
            }
        }
    }
}

impl Encyclopedie {
    /// Ouvre la fiche de ce que l'on regarde.
    fn montrer(&mut self, v: Vise) {
        let (o, groupe, k) = match v {
            Vise::Espece(r) => (Onglet::Vivant, vivant::atlas().groupe(r), r),
            Vise::Mineral(k) => (Onglet::Mineraux, self.groupe, k as u32),
        };
        (self.onglet, self.groupe, self.avec, self.pres) = (o, groupe, None, true);
        self.texte.clear();
        self.refaire();
        if !self.liste.contains(&k) {
            self.liste.insert(0, k);
        }
        self.defile = self.liste.iter().position(|x| *x == k).unwrap_or(0);
        self.choix = Some(k);
    }
}

/// Le portrait d'une espece : les boites de son modele, qui tournent lentement.
fn portrait(wd: &mut W, (x, y, w, h): (f32, f32, f32, f32), r: vivant::Espece, temps: f32) -> bool {
    let e = especes::numero(r);
    let Some(boites) = especes::de(e).and_then(|_| crate::betes_pays::brut(e)) else { return false };
    // Un fond clair : un merle se voit aussi bien qu'un cygne.
    let c = h.min(w);
    let (x, w) = (x + (w - c * 1.3).max(0.0) / 2.0, w.min(c * 1.3));
    wd.ui.gradient(x, y, w, h, [[0.36, 0.52, 0.62, 0.95], [0.36, 0.52, 0.62, 0.95], [0.2, 0.3, 0.24, 0.95], [0.2, 0.3, 0.24, 0.95]]);
    let blanc = Ui::white();
    for (c, t) in faces(&boites, temps * 0.7, (w, h)) {
        wd.ui.quad4(c.map(|c| [x + c[0], y + c[1]]), [blanc; 4], [t; 4]);
    }
    true
}

/// Les faces d'un modele vues de trois quarts, de la plus lointaine a la plus proche, dans un cadre de (w, h).
pub(crate) fn faces(boites: &[crate::models::Raw], lacet: f32, (w, h): (f32, f32)) -> Vec<([[f32; 2]; 4], [f32; 4])> {
    let vue = Quat::from_rotation_x(0.32) * Quat::from_rotation_y(lacet);
    let mut faces: Vec<(f32, [Vec3; 4], [f32; 4])> = Vec::new();
    let (mut bas, mut haut) = (Vec3::MAX, Vec3::MIN);
    for p in boites {
        let q = Quat::from_euler(glam::EulerRot::ZYX, p.rot.z.to_radians(), p.rot.y.to_radians(), p.rot.x.to_radians());
        let coin = |s: Vec3| p.pivot + q * (p.c + p.h * s - p.pivot);
        for s in [-1.0, 1.0] {
            let c = coin(Vec3::splat(s));
            (bas, haut) = (bas.min(c), haut.max(c));
        }
        for k in 0..3 {
            for s in [-1.0f32, 1.0] {
                let (n, u, v) = (Vec3::AXES[k] * s, Vec3::AXES[(k + 1) % 3], Vec3::AXES[(k + 2) % 3]);
                let nv = vue * (q * n);
                if nv.z <= 0.0 {
                    continue;
                }
                let c = [n - u - v, n + u - v, n + u + v, n - u + v].map(|s| vue * coin(s));
                let lum = 0.55 + 0.35 * nv.y.max(0.0) + 0.25 * nv.z;
                let t = |k: usize| (p.color[k] as f32 / 255.0).powf(2.2) * lum;
                faces.push((c.iter().map(|c| c.z).sum(), c, [t(0), t(1), t(2), 1.0]));
            }
        }
    }
    faces.sort_by(|a, b| a.0.total_cmp(&b.0));
    let milieu = vue * ((bas + haut) / 2.0);
    let k = w.min(h) / (haut - bas).length().max(0.01);
    faces.into_iter().map(|(_, c, t)| (c.map(|c| [w / 2.0 + (c.x - milieu.x) * k, h / 2.0 - (c.y - milieu.y) * k]), t)).collect()
}

/// Le mot dans la langue du joueur.
fn dit(fr: &'static str, en: &'static str, ja: &'static str) -> &'static str {
    [fr, en, ja][(langue::get() as usize).min(2)]
}

/// Les mots des donnees (familles, classes, systemes), dites en francais dans les fichiers.
const MOTS: [(&str, &str, &str); 58] = [
    ("métal alcalin", "alkali metal", "アルカリ金属"),
    ("métal alcalino-terreux", "alkaline earth metal", "アルカリ土類金属"),
    ("métal de transition", "transition metal", "遷移金属"),
    ("métal pauvre", "post-transition metal", "貧金属"),
    ("métalloïde", "metalloid", "半金属"),
    ("non-métal", "nonmetal", "非金属"),
    ("halogène", "halogen", "ハロゲン"),
    ("gaz noble", "noble gas", "貴ガス"),
    ("lanthanide", "lanthanide", "ランタノイド"),
    ("actinide", "actinide", "アクチノイド"),
    ("gaz", "gas", "気体"),
    ("liquide", "liquid", "液体"),
    ("solide", "solid", "固体"),
    ("silicate", "silicate", "ケイ酸塩鉱物"),
    ("oxyde", "oxide", "酸化鉱物"),
    ("sulfure", "sulfide", "硫化鉱物"),
    ("phosphate", "phosphate", "リン酸塩鉱物"),
    ("sulfate", "sulfate", "硫酸塩鉱物"),
    ("arséniate", "arsenate", "ヒ酸塩鉱物"),
    ("carbonate", "carbonate", "炭酸塩鉱物"),
    ("halogénure", "halide", "ハロゲン化鉱物"),
    ("sulfosel", "sulfosalt", "硫塩鉱物"),
    ("borate", "borate", "ホウ酸塩鉱物"),
    ("élément natif", "native element", "元素鉱物"),
    ("vanadate", "vanadate", "バナジン酸塩鉱物"),
    ("organique", "organic", "有機鉱物"),
    ("inconnu", "unknown", "不明"),
    ("monoclinique", "monoclinic", "単斜晶系"),
    ("orthorhombique", "orthorhombic", "直方晶系"),
    ("trigonal", "trigonal", "三方晶系"),
    ("triclinique", "triclinic", "三斜晶系"),
    ("cubique", "cubic", "立方晶系"),
    ("hexagonal", "hexagonal", "六方晶系"),
    ("tétragonal", "tetragonal", "正方晶系"),
    ("connu depuis l'Antiquité", "known since ancient times", "古代から知られる"),
    ("Mammifères", "Mammals", "哺乳類"),
    ("Oiseaux", "Birds", "鳥類"),
    ("Reptiles", "Reptiles", "爬虫類"),
    ("Amphibiens", "Amphibians", "両生類"),
    ("Poissons", "Fish", "魚類"),
    ("Requins et raies", "Sharks and rays", "サメとエイ"),
    ("Insectes", "Insects", "昆虫"),
    ("Araignées et scorpions", "Spiders and scorpions", "クモとサソリ"),
    ("Crustacés", "Crustaceans", "甲殻類"),
    ("Mollusques", "Molluscs", "軟体動物"),
    ("Méduses et coraux", "Jellyfish and corals", "クラゲとサンゴ"),
    ("Étoiles de mer et oursins", "Starfish and urchins", "ヒトデとウニ"),
    ("Éponges", "Sponges", "海綿"),
    ("Plantes", "Plants", "植物"),
    ("Mousses", "Mosses", "コケ"),
    ("Champignons", "Fungi", "キノコ"),
    ("Algues", "Seaweeds", "海藻"),
    ("Vers", "Worms", "ミミズとゴカイ"),
    ("Mille-pattes", "Centipedes and millipedes", "ムカデとヤスデ"),
    ("Ascidies et bryozoaires", "Sea squirts and bryozoans", "ホヤとコケムシ"),
    ("granite", "granite", "花崗岩"),
    ("basalte", "basalt", "玄武岩"),
    ("calcaire", "limestone", "石灰岩"),
];

/// Un mot des donnees, dans la langue du joueur ; le meme s'il n'est pas dans la liste.
fn mot<'a>(m: &'a str) -> &'a str {
    MOTS.iter().find(|x| x.0 == m).map_or(m, |x| dit(x.0, x.1, x.2))
}

/// Une majuscule au debut.
fn cap(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// Ferme l'encyclopedie : retour au jeu, ou a la carte d'ou l'on venait.
pub fn quitter(sh: &mut Shell) {
    match sh.encyclopedie.as_mut().and_then(|e| e.carte.take()) {
        Some(ici) => {
            sh.carte = Some(crate::carte::Carte::ouvrir(ici));
            sh.screen = Screen::Carte;
        }
        None => sh.screen = Screen::Game,
    }
}

/// Un nom parmi ceux d'une chose, dans la langue du joueur.
fn nom_de<'a>(noms: &[&'a str; 3]) -> &'a str {
    let l = langue::get() as usize;
    Some(noms[l.min(2)]).filter(|n| !n.is_empty()).unwrap_or(if l == 0 { noms[0] } else { noms[1] })
}

/// Des kelvins a lire en degres.
fn degres(k: Option<f32>) -> String {
    k.map_or("?".into(), |k| format!("{:.0} °C", k - 273.15))
}

fn lieu_nom(l: vivant::Lieu) -> String {
    if l < 0 {
        let k = (-1 - l) as i32;
        let (la, lo) = (k / 36 * 10 - 85, k % 36 * 10 - 175);
        return format!("{} {}° {}, {}° {}", dit("mer vers", "sea near", "海："), la.abs(), if la < 0 { "S" } else { "N" }, lo.abs(), if lo < 0 { dit("O", "W", "W") } else { "E" });
    }
    ecoregions::fiche(l as u16).map_or(String::new(), |f| f.nom.to_string())
}

pub(crate) fn dessiner(sh: &mut Shell, wd: &mut W, inp: &Input, (w, h): (f32, f32), haut: f32) {
    let s = wd.s;
    let Some(e) = sh.encyclopedie.as_mut() else {
        sh.screen = Screen::Game;
        return;
    };
    let bh = 18.0 * s;
    let bas = h - bh - 6.0 * s;
    // Les onglets.
    let (mx, large) = (8.0 * s, w - 16.0 * s);
    let tw = ((large - 8.0 * s) / 3.0).min(130.0 * s).floor();
    let x0 = ((w - 3.0 * tw - 8.0 * s) / 2.0).floor();
    for (k, (o, nom)) in [(Onglet::Elements, dit("Éléments", "Elements", "元素")), (Onglet::Mineraux, dit("Minéraux", "Minerals", "鉱物")), (Onglet::Vivant, dit("Vivant", "Wildlife", "生き物"))].into_iter().enumerate() {
        let x = x0 + k as f32 * (tw + 4.0 * s);
        if e.onglet == o {
            wd.ui.bevel(x, haut, tw, bh, s, crate::theme::BLEU, crate::theme::BLEU, crate::theme::CREUX);
            wd.ui.text((x + (tw - Ui::text_width(nom, s)) / 2.0).floor(), haut + 5.0 * s, s, nom, WHITE);
        } else if wd.button(x, haut, tw, bh, nom) {
            (e.onglet, e.avec) = (o, None);
            e.texte.clear();
        }
    }
    let haut = haut + bh + 4.0 * s;
    let mut montre = None;
    match e.onglet {
        Onglet::Elements => tableau(e, wd, (mx, haut, large, bas - 4.0 * s - haut)),
        _ => {
            type_into(&mut e.texte, inp, 40, |c| !c.is_control());
            e.refaire();
            montre = liste(e, wd, inp, (mx, haut, large, bas - 4.0 * s - haut), sh.t);
        }
    }
    let rw = 110.0 * s;
    if wd.button(((w - rw) / 2.0).floor(), bas, rw, bh, "Retour") {
        quitter(sh);
        return;
    }
    if let Some(m) = montre {
        crate::carte::montrer(sh, m);
    }
}

/// Le tableau periodique ; la fiche de l'element choisi tient dans le creux du haut, la suite en dessous.
fn tableau(e: &mut Encyclopedie, wd: &mut W, (x0, y0, large, haut): (f32, f32, f32, f32)) {
    let s = wd.s;
    let ch = (((haut - 34.0 * s) / 9.4).min(24.0 * s) / s).floor() * s;
    let cw = ((large / 18.0).min(ch * 1.7) / s).floor() * s;
    let x0 = (x0 + (large - cw * 18.0) / 2.0).floor();
    for (k, a) in elements::tous().iter().enumerate() {
        let (col, rang) = if a.colonne > 0 {
            (a.colonne as f32 - 1.0, a.periode as f32 - 1.0)
        } else {
            ((a.z as i32 - if a.z < 80 { 57 } else { 89 }) as f32 + 2.0, a.periode as f32 + 1.35)
        };
        let (x, y) = ((x0 + col * cw).floor(), (y0 + rang * ch).floor());
        let c = crate::pixel_cristaux::famille(a.famille);
        let dessus = wd.over(x, y, cw - s, ch - s);
        let f = if a.nature == Nature::Fabrique { 0.55 } else { 1.0 } * if dessus { 1.25 } else { 1.0 };
        let v = |d: u32| ((c >> d & 255) as f32 / 255.0).powf(2.2) * f;
        if e.element == k {
            wd.ui.rect(x - s, y - s, cw + s, ch + s, WHITE);
        }
        wd.ui.rect(x, y, cw - s, ch - s, [v(16), v(8), v(0), 1.0]);
        wd.ui.text((x + (cw - s - Ui::text_width(a.symbole, s)) / 2.0).floor(), (y + (ch - 9.0 * s) / 2.0).floor(), s, a.symbole, WHITE);
        if dessus {
            crate::narrateur::hover(nom_de(&a.noms));
            if wd.click {
                e.element = k;
                crate::audio::play("clic", 0.6);
            }
        }
    }
    let a = &elements::tous()[e.element];
    // Dans le creux : colonnes 3 a 12, trois rangees.
    let (cx, cl) = (x0 + 2.0 * cw + 4.0 * s, 10.0 * cw - 8.0 * s);
    let mut y = y0;
    let mut ligne = |wd: &mut W, t: &str, c| {
        if y + 9.0 * s <= y0 + 3.0 * ch {
            wd.ui.text(cx, y, s, &coupe(t, cl, s), c);
        }
        y += 10.0 * s;
    };
    ligne(wd, &format!("{}  {}  {}", a.z, a.symbole, cap(nom_de(&a.noms))), OR);
    ligne(wd, &format!("{} - {}{}", cap(mot(a.famille)), mot(a.etat), if a.radioactif() { dit(" - radioactif", " - radioactive", " - 放射性") } else { "" }), WHITE);
    ligne(wd, &format!("{} {}{}", dit("Masse", "Mass", "原子量"), a.masse, if a.densite.is_empty() { String::new() } else { format!(" - {} g/cm³", a.densite) }), WHITE);
    ligne(wd, &format!("{} {}, {} {}", dit("Fond à", "Melts at", "融点"), degres(a.fusion), dit("bout à", "boils at", "沸点"), degres(a.ebullition)), GREY);
    ligne(wd, &if a.decouverte.starts_with("connu") { cap(mot(a.decouverte)) } else { format!("{} {}", dit("Découvert en", "Discovered in", "発見："), a.decouverte) }, GREY);
    ligne(wd, a.couches, GREY);
    // En dessous : ou il se trouve, et ses mineraux.
    let y = (y0 + 9.4 * ch + 3.0 * s).floor();
    let ecorce = if a.ecorce >= 1000.0 { format!(" ({:.1} % {})", a.ecorce / 10_000.0, dit("de l'écorce", "of the crust", "地殻中")).replace('.', ",") } else if a.ecorce > 0.0 { format!(" ({} g {})", a.ecorce, dit("par tonne d'écorce", "per tonne of crust", "/地殻1トン")).replace('.', ",") } else { String::new() };
    let bw = 128.0 * s;
    let n = mineraux::tous().iter().filter(|m| m.elements().contains(&a.z)).count();
    wd.ui.text(x0, y, s, &coupe(&format!("{}{ecorce}", ou_element(a)), cw * 18.0 - bw - 6.0 * s, s), WHITE);
    let deux = if a.oxydation.is_empty() { String::new() } else { format!("{} {}", dit("Oxydation", "Oxidation", "酸化数"), a.oxydation) };
    wd.ui.text(x0, y + 11.0 * s, s, &coupe(&deux, cw * 18.0 - bw - 6.0 * s, s), GREY);
    if n > 0 && wd.button(x0 + 18.0 * cw - bw, y, bw, 18.0 * s, &format!("{} ({n})", dit("Ses minéraux", "Its minerals", "その鉱物"))) {
        (e.onglet, e.avec) = (Onglet::Mineraux, Some(a.z));
        e.texte.clear();
    }
}

/// La recherche et la liste a gauche, la fiche a droite. Rend ce qu'il faut montrer sur la carte.
fn liste(e: &mut Encyclopedie, wd: &mut W, inp: &Input, (x0, y0, large, haut): (f32, f32, f32, f32), temps: f32) -> Option<Montre> {
    let s = wd.s;
    let gauche = (large * 0.46).floor();
    let blink = (temps * 2.0) as i32 % 2 == 0;
    wd.ui.rect(x0, y0, gauche, 14.0 * s, crate::theme::voile(crate::theme::NUIT, 0.9));
    let t = if e.texte.is_empty() { dit("Rechercher", "Search", "検索").to_string() } else { format!("{}{}", e.texte, if blink { "_" } else { "" }) };
    wd.ui.text(x0 + 4.0 * s, y0 + 3.0 * s, s, &t, if e.texte.is_empty() { GREY } else { WHITE });
    let mut y = y0 + 16.0 * s;
    let half = ((gauche - 3.0 * s) / 2.0).floor();
    if e.onglet == Onglet::Vivant {
        let g = mot(vivant::GROUPES[e.groupe]);
        if wd.button(x0, y, half, 16.0 * s, g) {
            // Clic gauche : le groupe suivant ; avec Maj : le precedent.
            e.groupe = (e.groupe + if inp.shift() { vivant::GROUPES.len() - 1 } else { 1 }) % vivant::GROUPES.len();
        }
        if wd.button(x0 + half + 3.0 * s, y, gauche - half - 3.0 * s, 16.0 * s, if e.pres && e.ici.is_some() { dit("Ici", "Here", "ここ") } else { dit("Partout", "Everywhere", "世界中") }) {
            e.pres = !e.pres;
        }
        y += 18.0 * s;
    } else if let Some(a) = e.avec.and_then(elements::element) {
        if wd.button(x0, y, gauche, 16.0 * s, &format!("{} {} ({})", dit("Avec", "With", "含有："), nom_de(&a.noms), dit("tout revoir", "show all", "すべて表示"))) {
            e.avec = None;
        }
        y += 18.0 * s;
    }
    let pas = if e.onglet == Onglet::Mineraux { 17.0 * s } else { 20.0 * s };
    let n = (((y0 + haut - y - 11.0 * s) / pas) as usize).max(1);
    if inp.scroll != 0.0 {
        e.defile = if inp.scroll > 0.0 { e.defile.saturating_sub(3) } else { e.defile + 3 };
    }
    e.defile = e.defile.min(e.liste.len().saturating_sub(n));
    wd.ui.rect(x0, y, gauche, n as f32 * pas, FOND);
    let l = langue::get() as usize;
    for (k, x) in e.liste.iter().copied().skip(e.defile).take(n).enumerate() {
        let ly = y + k as f32 * pas;
        let dessus = wd.over(x0, ly, gauche - 4.0 * s, pas);
        if e.choix == Some(x) || dessus {
            wd.ui.rect(x0, ly, gauche - 4.0 * s, pas, if e.choix == Some(x) { [0.85, 0.65, 0.16, 0.35] } else { [1.0, 1.0, 1.0, 0.1] });
        }
        if dessus && wd.click {
            e.choix = Some(x);
            crate::audio::play("clic", 0.6);
        }
        if e.onglet == Onglet::Mineraux {
            let m = &mineraux::tous()[x as usize];
            icone(wd, x0 + 2.0 * s, ly + 0.5 * s, 16.0 * s, mineraux::objet(x as usize));
            wd.ui.text(x0 + 21.0 * s, ly + 4.0 * s, s, &coupe(&cap(nom_de(&m.noms)), gauche - 28.0 * s, s), WHITE);
        } else {
            let f = vivant::atlas().fiche(x);
            wd.ui.text(x0 + 4.0 * s, ly + 1.5 * s, s, &coupe(f.nom(l), gauche - 12.0 * s, s), WHITE);
            wd.ui.text(x0 + 4.0 * s, ly + 10.5 * s, s, &coupe(&format!("{} - {}", f.savant, f.famille), gauche - 12.0 * s, s), GREY);
        }
    }
    // Ou l'on en est dans la liste ; on la tire a la souris.
    if e.liste.len() > n {
        let (bx, bl) = (x0 + gauche - 3.0 * s, n as f32 * pas);
        let hb = (bl * n as f32 / e.liste.len() as f32).max(6.0 * s);
        wd.ui.rect(bx, y + (bl - hb) * e.defile as f32 / (e.liste.len() - n) as f32, 3.0 * s, hb, OR);
        if wd.down && wd.over(bx - 3.0 * s, y, 8.0 * s, bl) {
            e.defile = (((wd.mouse.1 - y) / bl).clamp(0.0, 1.0) * (e.liste.len() - n) as f32) as usize;
        }
    }
    let compte = if e.onglet == Onglet::Vivant && !(e.pres && e.ici.is_some()) && e.liste.len() == LONGUE {
        format!("{LONGUE} / {}", vivant::atlas().du_groupe(e.groupe).len())
    } else {
        e.liste.len().to_string()
    };
    wd.ui.text(x0, y0 + haut - 9.0 * s, s, &compte, GREY);
    // La fiche.
    let (fx, fl) = (x0 + gauche + 6.0 * s, large - gauche - 6.0 * s);
    wd.ui.rect(fx, y0, fl, haut, FOND);
    let x = e.choix?;
    let (tx, tl) = (fx + 6.0 * s, fl - 12.0 * s);
    let (lignes, montre) = if e.onglet == Onglet::Mineraux { fiche_mineral(x as usize, e.ici) } else { fiche_espece(e, x) };
    let mut ty = y0 + 6.0 * s;
    if e.onglet == Onglet::Mineraux {
        icone(wd, fx + fl - 38.0 * s, y0 + 4.0 * s, 32.0 * s, mineraux::objet(x as usize));
    }
    let mut fin = y0 + haut - 22.0 * s;
    // Le portrait d'un animal, au-dessus du bouton.
    if e.onglet == Onglet::Vivant && haut > 150.0 * s {
        let hp = (haut * 0.36).min(110.0 * s);
        if portrait(wd, (tx, fin - hp - 2.0 * s, tl, hp), x, temps) {
            fin -= hp + 4.0 * s;
        }
    }
    let bouton = y0 + haut - 22.0 * s;
    for (k, (t, c)) in lignes.iter().enumerate() {
        let l = if ty < y0 + 38.0 * s && e.onglet == Onglet::Mineraux { tl - 38.0 * s } else { tl };
        for t in crate::chatbox::wrap(t, s, l) {
            if ty + 9.0 * s < fin {
                wd.ui.text(tx, ty, s, &t, *c);
            }
            ty += 10.5 * s;
        }
        if k == 0 {
            ty += 2.0 * s;
        }
    }
    let plein = !montre.points.is_empty() || !montre.lieux.is_empty();
    (plein && wd.button(tx, bouton, tl.min(130.0 * s), 18.0 * s, dit("Voir sur la carte", "See on the map", "地図で見る"))).then_some(montre)
}

fn icone(wd: &mut W, x: f32, y: f32, t: f32, id: Id) {
    wd.ui.sprite(x, y, t, t, shared::items::icon(id), WHITE);
}

type Lignes = Vec<(String, [f32; 4])>;

fn fiche_mineral(k: usize, ici: Option<[f64; 2]>) -> (Lignes, Montre) {
    let m = &mineraux::tous()[k];
    let titre = cap(nom_de(&m.noms));
    let mut l: Lignes = vec![(titre.clone(), OR), (if m.formule == "?" { dit("Formule inconnue du jeu", "Formula not known to the game", "化学式は不明").into() } else { m.formule.to_string() }, WHITE)];
    l.push((format!("{} - {}{}", cap(mot(m.classe)), dit("système ", "", ""), mot(mineraux::SYSTEMES[m.systeme as usize])), WHITE));
    let mut mesures = Vec::new();
    if m.durete > 0.0 {
        mesures.push(format!("{} {}", dit("Dureté", "Hardness", "硬度"), m.durete));
    }
    if m.densite > 0.0 {
        mesures.push(format!("{} {}", dit("densité", "density", "比重"), m.densite));
    }
    if !mesures.is_empty() {
        l.push((mesures.join(", "), WHITE));
    }
    let noms: Vec<_> = m.elements().iter().filter_map(|z| elements::element(*z)).map(|e| nom_de(&e.noms)).collect();
    if !noms.is_empty() {
        l.push((format!("{} {}", dit("Éléments :", "Elements:", "成分："), noms.join(", ")), GREY));
    }
    l.push((ou_mineral(m), WHITE));
    let mut points: Vec<([f64; 2], String)> = m.lieux.iter().map(|x| &mineraux::lieux()[*x as usize]).map(|x| ([x.lat, x.lon], x.nom.to_string())).collect();
    for (_, n) in points.iter().skip(1) {
        l.push((format!("- {n}"), GREY));
    }
    if let (true, Some(a)) = (points.is_empty(), m.avec) {
        // Les plus grands gisements d'abord.
        let mut g: Vec<_> = gisements::tous().iter().filter(|g| g.matieres().first() == Some(&a)).collect();
        g.sort_by_key(|g| std::cmp::Reverse(g.taille));
        points = g.iter().take(400).map(|g| ([g.lat, g.lon], g.ecrit())).collect();
    }
    if points.is_empty() {
        let r: Vec<_> = mineraux::ROCHES.iter().filter(|r| mineraux::de_la_roche(r.0).contains(&(k as u16))).map(|r| roche(r.0)).collect();
        l.push((r.join(", "), WHITE));
    } else if let Some(d) = ici.and_then(|i| points.iter().map(|p| ecart(i, p.0)).min_by(f64::total_cmp)) {
        l.push((format!("{} {}", dit("Le plus proche : à", "Nearest:", "最寄り："), crate::carte::loin(d)), WHITE));
    }
    if !m.sure {
        l.push((dit("Couleur déduite de sa chimie", "Colour guessed from its chemistry", "色は成分からの推定").into(), GREY));
    }
    (l, Montre { titre, points, lieux: Vec::new() })
}

fn roche(r: mineraux::Roche) -> &'static str {
    use mineraux::Roche::*;
    match r {
        Granite => dit("granite", "granite", "花崗岩"),
        Basalte => dit("basalte", "basalt", "玄武岩"),
        Calcaire => dit("calcaire", "limestone", "石灰岩"),
        Gres => dit("grès", "sandstone", "砂岩"),
        Schiste => dit("schiste et gneiss", "schist and gneiss", "片岩と片麻岩"),
        Sel => dit("sel et gypse", "salt and gypsum", "岩塩と石膏"),
    }
}

fn ou_mineral(m: &mineraux::Mineral) -> String {
    match (m.lieux.first(), m.avec) {
        (Some(l), _) => format!("{} {}", dit("Décrit la première fois à", "First described at", "原産地："), mineraux::lieux()[*l as usize].nom),
        (None, Some(x)) => format!("{} {}", dit("Près des gisements :", "Near deposits of", "鉱床の近く："), gisements::matiere(x).nom.to_lowercase()),
        _ => dit("Dans les roches :", "In the rocks:", "岩石中：").into(),
    }
}

fn ou_element(e: &elements::Element) -> &'static str {
    match (e.nature, e.z) {
        (Nature::Fabrique, _) => dit(e.ou(), "Not found in nature: made atom by atom", "自然界には存在せず、人工的に合成"),
        (Nature::Traces, _) => dit(e.ou(), "Traces in uranium and thorium ores", "ウランやトリウム鉱石に微量"),
        (_, 2) => dit(e.ou(), "In natural gas", "天然ガス中"),
        (_, 7 | 10 | 18 | 36 | 54) => dit(e.ou(), "In the air", "空気中"),
        (_, 1) => dit(e.ou(), "In water", "水中"),
        _ => dit(e.ou(), "In its minerals", "その鉱物中"),
    }
}

/// La distance entre deux lieux, en metres.
fn ecart(a: [f64; 2], b: [f64; 2]) -> f64 {
    let c = globe::direction_latlon(a[0], a[1]).dot(globe::direction_latlon(b[0], b[1]));
    c.clamp(-1.0, 1.0).acos() * globe::RAYON
}

fn fiche_espece(e: &mut Encyclopedie, x: u32) -> (Lignes, Montre) {
    let a = vivant::atlas();
    let f = a.fiche(x);
    let titre = f.nom(langue::get() as usize).to_string();
    let mut l: Lignes = vec![(titre.clone(), OR), (f.savant.to_string(), WHITE), (format!("{} - {} {}", mot(vivant::GROUPES[a.groupe(x)]), dit("famille", "family", "科："), f.famille), WHITE)];
    let autres: Vec<&str> = f.noms.iter().copied().filter(|n| !n.is_empty() && *n != titre).collect();
    if !autres.is_empty() {
        l.push((autres.join(", "), GREY));
    }
    if e.lieux.as_ref().is_none_or(|q| q.0 != x) {
        e.lieux = Some((x, a.ou(x)));
    }
    let lieux = e.lieux.as_ref().map_or(Vec::new(), |q| q.1.clone());
    if let Some([la, lo]) = e.ici {
        let vit = lieux.contains(&vivant::lieu(la, lo));
        l.push((if vit { dit("Vit ici", "Lives here", "ここに生息").into() } else { dit("Jamais vu ici", "Not seen here", "ここでは未確認").into() }, if vit { [0.5, 0.95, 0.5, 1.0] } else { GREY }));
    }
    l.push((format!("{} {}", dit("Régions où on l'a vu :", "Regions where it was seen:", "確認された地域："), lieux.len()), WHITE));
    l.extend(lieux.iter().take(8).map(|x| (format!("- {}", lieu_nom(*x)), GREY)));
    if lieux.len() > 8 {
        l.push((format!("+ {}", lieux.len() - 8), GREY));
    }
    (l, Montre { titre, points: Vec::new(), lieux })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Tout ce que l'encyclopedie ecrit a ses lettres dans la police.
    #[test]
    fn la_police_a_toutes_les_lettres() {
        let mut manque = std::collections::BTreeSet::new();
        let mut voir = |t: &str| manque.extend(t.chars().filter(|c| *c != ' ' && crate::font::shape(*c).is_none()));
        MOTS.iter().for_each(|m| [m.0, m.1, m.2].iter().for_each(|t| voir(t)));
        for e in elements::tous() {
            e.noms.iter().for_each(|n| voir(n));
            [e.symbole, e.famille, e.etat, e.densite, e.decouverte, e.couches, e.oxydation, e.ou()].iter().for_each(|t| voir(t));
        }
        for m in mineraux::tous() {
            m.noms.iter().for_each(|n| voir(n));
            voir(m.formule);
        }
        mineraux::lieux().iter().for_each(|l| voir(l.nom));
        let a = vivant::atlas();
        for x in 0..a.combien() as u32 {
            let f = a.fiche(x);
            f.noms.iter().for_each(|n| voir(n));
            voir(f.savant);
        }
        assert!(manque.is_empty(), "{manque:?}");
    }

    /// La recherche et les filtres : la malachite par son nom, les mineraux d'or, les betes d'ici.
    #[test]
    fn les_listes_se_filtrent() {
        let mut e = Encyclopedie::ouvrir(Some([46.0, 7.7]));
        e.onglet = Onglet::Mineraux;
        e.texte = "Malachite".into();
        e.refaire();
        assert!(e.liste.iter().any(|k| mineraux::tous()[*k as usize].mot == "malachite") && e.liste.len() < 20);
        e.texte.clear();
        e.avec = elements::du_symbole("Au");
        e.refaire();
        assert!((10..200).contains(&e.liste.len()), "{}", e.liste.len());
        assert!(fiche_mineral(mineraux::rang("franklinite").unwrap(), None).1.points.len() >= 1);
        e.onglet = Onglet::Vivant;
        e.texte = "bouquetin".into();
        e.refaire();
        let x = e.liste[0];
        assert_eq!(vivant::atlas().fiche(x).savant, "Capra ibex");
        let (l, m) = fiche_espece(&mut e, x);
        assert!(l.iter().any(|t| ["Vit ici", "Lives here", "ここに生息"].contains(&t.0.as_str())) && !m.lieux.is_empty());
        assert!(m.lieux.iter().all(|l| !lieu_nom(*l).is_empty()));
    }
}

//! Ce qui se batit sur la Terre (lots N2 a N4 de `docs/plan-terre/09-pays-et-astral.md`) : a chaque vrai lieu (`lieux`),
//! un batiment ou un village fait pour le Japon, les Etats-Unis ou la Suisse, pose sur le vrai sol.
//!
//! Les moteurs des trois pays (`villages`, `haltes`, `structures`) batissent dans un monde de 384 blocs dont la mer est a
//! une hauteur fixe. On leur en prete un : le sol autour du lieu, decale pour que son eau tombe a cette hauteur, ou lui
//! bien au-dessus. Ce qu'ils y ont pose est ensuite rendu a sa vraie place, colonne par colonne. Un lieu qui ne trouve
//! pas de terrain n'est pas bati ; ce qui n'existe pas (les steles qui font naitre des monstres) ne l'est jamais.
use super::globe;
use super::lieux::{self, Genre, Lieu};
use super::rails;
use super::rails_pose::{self, Emprise};
use crate::blocks::*;
use crate::chunk::{idx, Chunk, H};
use crate::gen::Seed;
use crate::haltes::{Halte, Site, Terrain};
use crate::mobs::Espece;
use crate::structures::{self as st, Kind, Style};
use crate::suisse::langues::{self, Langue};
use crate::terre::{self, Terre};
use crate::util::hash;
use crate::villages::{self as vi, Sorte, Village};
use crate::voies::Lignes;
use crate::{suisse, usa, woods as w};
use std::cell::RefCell;
use std::collections::HashMap;

/// Une colonne du vrai sol, comme la lit un chantier.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Col {
    /// Le plan sur lequel on marche, sous l'eau s'il y en a.
    pub sol: i32,
    /// Le dessus de l'eau.
    pub eau: Option<i32>,
    pub dessus: B,
    pub sous: B,
}

/// Ce qu'un lieu met dans un carre de 16 x 16 colonnes.
#[derive(Default)]
pub struct Carre {
    /// De combien le sol monte ou descend sous lui, colonne par colonne ; vide : nulle part.
    pub sols: Vec<i16>,
    /// Ses blocs, l'air compris : (y, colonne, bloc, etat), du bas vers le haut.
    pub cases: Vec<(i16, u8, B, u8)>,
    /// Ce qu'on y lit.
    pub textes: Vec<(i16, u8, String)>,
    /// Le plus haut bloc de chaque colonne batie (`i16::MIN` : aucun) ; vide : rien n'y est bati.
    pub toits: Vec<(i16, B)>,
}

/// Ce qu'il faut savoir d'un lieu bati pour y mettre du monde.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Resume {
    /// Son numero dans `lieux::table`.
    pub lieu: u32,
    /// Ce qui y est bati (« ville de la prairie »).
    pub sorte: String,
    pub pays: Terre,
    pub habite: bool,
    pub site: [i32; 3],
    /// x0, z0, x1, z1.
    pub cadre: [i32; 4],
    /// Les chevets.
    pub lits: Vec<[i32; 3]>,
    /// Les coffres et ce qui se garnit comme eux (jarres, tonneaux), avec leur etat ; les ruches.
    pub coffres: Vec<([i32; 3], u8)>,
    pub ruches: Vec<[i32; 3]>,
    pub betes: Vec<([f64; 3], Espece)>,
    /// L'emprise des batiments, et des rues.
    pub batis: Vec<[i32; 4]>,
    pub rues: Vec<[i32; 4]>,
}

impl Resume {
    /// Le vrai lieu.
    pub fn vrai(&self) -> &'static Lieu {
        &lieux::table().lieux[self.lieu as usize]
    }
    /// Son nom dans la memoire d'une partie : la table des lieux peut changer, pas sa place.
    pub fn cle(&self) -> String {
        let l = self.vrai();
        format!("terre:{:.4},{:.4}", l.lat, l.lon)
    }
    /// Le village tel que le connait la vie des villages d'un pays ; None : un petit lieu, ou un village du Japon.
    pub fn village(&self) -> Option<Village> {
        let u = terre::sol(self.pays)?.villages?;
        let sorte = u.sortes.iter().find(|s| s.nom == self.sorte)?;
        self.habite.then(|| Village::trace(sorte, [self.site[0], self.site[1] - 1, self.site[2]], &self.batis, &self.rues))
    }
}

pub struct Bourg {
    pub resume: Resume,
    pub carres: HashMap<(i32, i32), Carre>,
    /// Les batiments et les rues : rien d'autre n'y pousse.
    rects: Vec<[i32; 4]>,
}

impl Bourg {
    /// Cette colonne est-elle a moins de `m` blocs d'un batiment ou d'une rue ?
    pub fn tient(&self, x: i32, z: i32, m: i32) -> bool {
        let c = self.resume.cadre;
        x >= c[0] - m && z >= c[1] - m && x <= c[2] + m && z <= c[3] + m && self.rects.iter().any(|a| x >= a[0] - m && z >= a[1] - m && x <= a[2] + m && z <= a[3] + m)
    }
}

impl Bourg {
    /// Ce qu'on voit d'ici de loin : la hauteur et l'aspect d'un toit, ou (de combien le sol a bouge, 0).
    pub fn de_loin(&self, x: i32, z: i32) -> Option<(i32, u8)> {
        let (c, k) = (self.carres.get(&(x >> 4, z >> 4))?, ((z & 15) * 16 + (x & 15)) as usize);
        match c.toits.get(k) {
            Some((y, b)) if *y != i16::MIN && self.tient(x, z, 0) => Some((*y as i32 + 1, aspect(*b))),
            _ => c.sols.get(k).map(|d| (*d as i32, 0)),
        }
    }
}

/// Les aspects du bati, vu de loin : la tuile, l'ardoise, le bois et le chaume, le crepi et la pierre (voir
/// `milieu::Aspect` : ils sont les tout derniers, apres les matieres et les milieux).
pub const TOITS: [u8; 4] = [252, 253, 254, 255];
const _: () = assert!(super::milieu::ASPECTS as usize + super::milieu::MILIEUX * 2 <= TOITS[0] as usize);
pub fn bloc_du_toit(k: usize) -> B {
    use crate::ishi;
    [ishi::block(ishi::TUILE_PLATE), ishi::block(ishi::ARDOISE_NOIRE), PLANKS, ishi::block(ishi::MOLASSE)][k]
}

fn aspect(b: B) -> u8 {
    use crate::ishi;
    let f = |k: usize| (0..ishi::FORMS).any(|f| ishi::id(k, f) == Some(b));
    TOITS[if b == BRICK || f(ishi::TUILE_PLATE) { 0 } else if f(ishi::ARDOISE_BRIQUES) || f(ishi::TOIT_ARDOISE_NOIRE) || f(ishi::ARDOISE_NOIRE) { 1 } else if w::of(b).is_some() || b == WARA { 2 } else { 3 }]
}

/// Jusqu'ou un lieu peut batir autour de sa place, en metres.
pub const PORTEE: i32 = 270;
/// De combien un village, un petit lieu, peut se deplacer pour trouver son terrain.
const ECART_VILLAGE: i32 = 96;
const ECART_HALTE: i32 = 40;
/// Ce qui entoure un village : le sol qui vient a lui.
const BORD: i32 = 28;
/// La graine des trois pays sur la Terre : il n'y a qu'une Terre.
const GRAINE: u32 = 2026;

pub fn graine(pays: Terre) -> Seed {
    terre::graine(Seed::current(GRAINE), pays)
}

/// Ce qu'un lieu essaie de batir, dans l'ordre.
#[derive(Clone, Copy)]
enum Plan {
    Ville(&'static Sorte, Assise),
    Halte(&'static Halte),
    Mine,
    Gare(&'static Lignes),
    /// Le batiment d'une vraie gare, le long de son quai.
    Station(u32),
    Japon(Kind, Style),
}

/// Le terrain que veut un village : sa pente au plus, sur le carre des cinq fois cinq points espaces de `pas`, et combien
/// d'entre eux peuvent (et doivent) etre dans l'eau.
#[derive(Clone, Copy)]
struct Assise {
    pente: i32,
    pas: i32,
    eau: (usize, usize),
}
const PLAT: Assise = Assise { pente: 20, pas: 24, eau: (0, 0) };
const COLLINE: Assise = Assise { pente: 32, pas: 24, eau: (0, 0) };
const RIVE: Assise = Assise { pente: 24, pas: 24, eau: (3, 14) };
const MOUILLE: Assise = Assise { pente: 14, pas: 24, eau: (0, 12) };
const GRANDE: Assise = Assise { pente: 24, pas: 48, eau: (0, 0) };

fn us(nom: &str) -> &'static Sorte {
    usa::villages::SORTES.iter().find(|s| s.nom == nom).expect("une sorte des USA")
}
fn ch(nom: &str) -> &'static Sorte {
    suisse::villages::SORTES.iter().find(|s| s.nom == nom).expect("une sorte de la Suisse")
}
fn halte_us(mot: &str) -> Plan {
    Plan::Halte(usa::haltes::HALTES.iter().find(|h| h.mot == mot).expect("un petit lieu des USA"))
}
fn halte_ch(mot: &str) -> Plan {
    Plan::Halte(suisse::haltes::HALTES.iter().chain(suisse::haltes::GRANDS).find(|h| h.mot == mot).expect("un petit lieu de la Suisse"))
}

/// Un des mots, au sort.
fn un(g: u32, mots: &[&'static str]) -> &'static str {
    mots[g as usize % mots.len()]
}

pub fn pays_de(l: &Lieu) -> Terre {
    match &l.pays {
        b"US" => terre::USA,
        b"CH" => terre::SUISSE,
        _ => terre::JAPON,
    }
}

/// La langue d'un lieu de Suisse.
pub fn langue(l: &Lieu) -> Langue {
    match &l.region {
        b"TI" => Langue::Italien,
        b"GE" | b"VD" | b"NE" | b"JU" => Langue::Francais,
        b"FR" if l.lon < 7.12 => Langue::Francais,
        b"VS" if l.lon < 7.5 => Langue::Francais,
        // Le Jura bernois.
        b"BE" if l.lat > 47.1 && l.lon < 7.33 => Langue::Francais,
        b"GR" => {
            let italien = l.lon < 9.27 && l.lat < 46.45 || l.lon > 9.98 && l.lat < 46.38 || l.lon > 9.5 && l.lon < 9.75 && l.lat < 46.38;
            let romanche = l.lon > 9.75 && l.lat > 46.38 && l.lat < 46.95 && !l.nom.contains("Moritz") && !l.nom.contains("Davos") || l.lon < 9.25 && l.lat > 46.55;
            if italien { Langue::Italien } else if romanche { Langue::Romanche } else { Langue::Allemand }
        }
        _ => Langue::Allemand,
    }
}

/// Ce qu'on batit a ce lieu, haut de `alt` metres : le premier choix, puis ce qui le remplace s'il ne trouve pas sa place.
/// `rive` : de l'eau est tout pres ; `mer` : c'est la mer.
fn plans(l: &Lieu, alt: i32, rive: bool, mer: bool, g: u32) -> Vec<Plan> {
    if let Some(g) = l.gare {
        return vec![Plan::Station(g)];
    }
    match pays_de(l) {
        terre::USA => plans_usa(l, alt, rive, mer, g),
        terre::SUISSE => plans_suisse(l, alt, rive, g),
        _ => plans_japon(l, alt, g),
    }
}

fn plans_japon(l: &Lieu, alt: i32, g: u32) -> Vec<Plan> {
    let n: u32 = std::str::from_utf8(&l.region).ok().and_then(|s| s.parse().ok()).unwrap_or(40);
    let style = match n {
        // Les dunes de Tottori.
        41 if (l.lat - 35.54).abs() < 0.03 && (l.lon - 134.23).abs() < 0.06 => Style::Desert,
        // Les paturages d'Aso.
        21 | 30 if alt > 400 => Style::Savanna,
        // Les grands toits de chaume du pays de la neige.
        2 | 6 | 9 | 15 | 29 | 42 | 44 if alt > 220 => Style::Snowy,
        12 | 3 | 16 => Style::Taiga,
        26 if alt > 500 => Style::Taiga,
        _ if alt > 600 => Style::Taiga,
        _ => Style::Plains,
    };
    match l.genre {
        Genre::Village | Genre::Quartier => vec![Plan::Japon(Kind::Village, style)],
        Genre::Sanctuaire => vec![Plan::Japon(Kind::Shrine, style)],
        Genre::Kofun => vec![Plan::Japon(Kind::Kofun, style)],
        Genre::Temple => vec![Plan::Japon(Kind::Temple, style)],
        // De bien des chateaux du Japon, il ne reste qu'une yagura, la tour de guet.
        Genre::Chateau | Genre::Ruine => vec![Plan::Japon(Kind::Yagura, style)],
        // Les phares du Japon sont de la meme famille : des ingenieurs venus d'Europe les ont dresses.
        Genre::Phare => vec![halte_us("phare")],
        Genre::Observatoire => vec![halte_us("observatoire")],
        _ => {
            let _ = g;
            vec![]
        }
    }
}

fn plans_usa(l: &Lieu, alt: i32, rive: bool, mer: bool, g: u32) -> Vec<Plan> {
    let r = &l.region;
    let ici = |t: &[&[u8; 2]]| t.contains(&r);
    match l.genre {
        Genre::Phare => return vec![halte_us("phare")],
        Genre::Moulin => return vec![halte_us("moulin")],
        Genre::Fort => return vec![halte_us("fort_abandonne")],
        Genre::Observatoire => return vec![halte_us("observatoire")],
        Genre::PontCouvert => return vec![halte_us("pont_couvert")],
        Genre::MineDOr => return vec![Plan::Mine],
        Genre::Refuge => return vec![halte_us("cabane_de_trappeur")],
        Genre::Ranch => return vec![halte_us("ranch")],
        Genre::Ferme => return vec![halte_us(un(g, &["grange", "grange", "grange", "tour_a_eau", "moulin", "labyrinthe_de_mais"])), halte_us("grange")],
        Genre::Epave => return vec![halte_us("epave"), halte_us("baleinier_echoue")],
        Genre::Gare => return vec![Plan::Gare(&usa::voies::LIGNES)],
        Genre::VilleMorte if l.lon < -98.0 => return vec![Plan::Ville(&usa::donjons::DONJONS[0].sorte, COLLINE)],
        // A l'est, un hameau qui s'est vide n'a laisse qu'une grange ou une pompe.
        Genre::VilleMorte => return vec![halte_us(un(g, &["grange", "station_service", "tour_a_eau"]))],
        Genre::Village | Genre::Quartier => {}
        _ => return vec![],
    }
    // Les grandes villes, et leurs quartiers.
    let mut v = Vec::new();
    if l.nom.contains("Chinatown") {
        v.push(Plan::Ville(us("quartier chinois"), COLLINE));
    }
    if l.nom.contains("Japantown") || l.nom.contains("Little Tokyo") || ici(&[b"HI"]) && g % 4 == 0 {
        v.push(Plan::Ville(us("quartier japonais"), COLLINE));
    }
    let desert = ici(&[b"NV", b"UT", b"AZ", b"NM", b"WY"]) || l.lon < -104.0 && ici(&[b"MT", b"CO", b"TX"]) || l.lon < -101.0 && ici(&[b"TX"]) || ici(&[b"ID"]) && l.lat < 44.3 || l.lon > -121.0 && ici(&[b"OR", b"WA"]) || ici(&[b"CA"]) && l.lon > -117.6 && l.lat > 33.4;
    let golfe = ici(&[b"LA", b"FL"]) || ici(&[b"MS", b"AL"]) && l.lat < 31.2 || ici(&[b"GA", b"SC"]) && alt < 12 || ici(&[b"HI"]);
    let neuve = ici(&[b"VT", b"NH", b"ME", b"MA", b"CT", b"RI", b"NY", b"NJ"]) || ici(&[b"PA"]) && l.lon > -77.0;
    if l.gens >= 100_000 && !desert {
        v.push(Plan::Ville(us("ville art déco"), GRANDE));
        // Le relief de la recette garde un peu de l'ombre des tours : une tres grande ville s'en accommode.
        if l.gens >= 400_000 {
            v.push(Plan::Ville(us("ville art déco"), Assise { pente: 46, ..GRANDE }));
        }
    }
    if ici(&[b"MA", b"RI", b"CT", b"NY", b"ME", b"NH"]) && rive && mer {
        v.push(Plan::Ville(us("port baleinier"), RIVE));
    }
    let or = alt > 1500 && ici(&[b"CO", b"MT", b"ID", b"WY", b"UT", b"NM", b"CA", b"NV"]) || ici(&[b"AK"]) || ici(&[b"SD"]) && l.lon < -103.0 || alt > 500 && ici(&[b"CA"]) && l.lat > 36.0;
    let hispanique = ici(&[b"CA"]) && (l.lat < 35.3 || l.lon < -121.6 && l.lat < 39.0) || ici(&[b"TX"]) && l.lat < 29.6 || ici(&[b"AZ"]) && l.lat < 32.6;
    v.push(if or {
        Plan::Ville(us("camp de mineurs"), COLLINE)
    } else if hispanique {
        Plan::Ville(us("rancho"), COLLINE)
    } else if golfe {
        Plan::Ville(us("quartier créole"), MOUILLE)
    } else if desert {
        Plan::Ville(us("ville du Far West"), COLLINE)
    } else if ici(&[b"CA", b"OR", b"WA"]) {
        Plan::Ville(us("village de la vallée centrale"), COLLINE)
    } else if neuve {
        Plan::Ville(us("village de Nouvelle-Angleterre"), COLLINE)
    } else if ici(&[b"WV", b"KY", b"TN", b"NC", b"VA", b"GA", b"AL", b"SC", b"MD", b"DE", b"DC", b"PA"]) || ici(&[b"MS", b"AR"]) && alt > 150 || ici(&[b"OH"]) && l.lon > -82.5 && l.lat < 40.3 {
        Plan::Ville(us("hameau des Appalaches"), COLLINE)
    } else {
        Plan::Ville(us("ville de la prairie"), PLAT)
    });
    // Le village n'a pas trouve son terrain : ce qu'il y a au bord de la route.
    v.push(halte_us(if ici(&[b"AZ", b"NM", b"UT", b"CO"]) && l.lat > 35.0 && l.lat < 38.5 && l.lon > -113.0 && l.lon < -106.0 {
        un(g, &["village_des_falaises", "station_service"])
    } else if or {
        "cabane_de_trappeur"
    } else {
        un(g, &["station_service", "tour_a_eau", "grange"])
    }));
    v
}

fn plans_suisse(l: &Lieu, alt: i32, rive: bool, g: u32) -> Vec<Plan> {
    let r = &l.region;
    let ici = |t: &[&[u8; 2]]| t.contains(&r);
    let jura = ici(&[b"NE", b"JU"]) || ici(&[b"VD"]) && l.lon < 6.55 && l.lat > 46.45 || ici(&[b"BE", b"SO"]) && l.lat > 47.12 && l.lon < 7.6 || ici(&[b"BL"]);
    match l.genre {
        Genre::Chateau if rive => return vec![halte_ch("chateau_sur_le_lac"), halte_ch("chateau_fort"), halte_ch("ruine_de_chateau")],
        Genre::Chateau => return vec![halte_ch("chateau_fort"), halte_ch("ruine_de_chateau")],
        Genre::Ruine => return vec![halte_ch("ruine_de_chateau")],
        Genre::Col => return vec![halte_ch("hospice_du_col"), halte_ch("cabane_de_montagne")],
        Genre::Moulin => return vec![halte_ch("moulin")],
        Genre::PontCouvert => return vec![halte_ch("pont_couvert")],
        Genre::PontDuDiable => return vec![halte_ch("pont_du_diable")],
        Genre::Refuge => return vec![halte_ch("cabane_de_montagne")],
        Genre::Observatoire => return vec![halte_us("observatoire"), halte_ch("telescope_de_terrasse")],
        Genre::Gare => return vec![Plan::Gare(&suisse::voies::LIGNES)],
        Genre::Alpe => return vec![halte_ch(un(g, &["chalet_d_alpage", "chalet_d_alpage", "chalet_d_alpage", "raccard", "buvette", "glaciere", "telescope_de_terrasse"])), halte_ch("chalet_d_alpage"), halte_ch("oratoire")],
        Genre::Village | Genre::Quartier => {}
        _ => return vec![],
    }
    let mut v = Vec::new();
    const STATIONS: [&str; 24] = ["Zermatt", "St. Moritz", "Sankt Moritz", "Davos", "Verbier", "Grindelwald", "Gstaad", "Wengen", "Mürren", "Arosa", "Saas-Fee", "Crans", "Montana", "Klosters", "Engelberg", "Adelboden", "Leukerbad", "Villars", "Leysin", "Andermatt", "Pontresina", "Flims", "Laax", "Champéry"];
    if alt > 900 && STATIONS.iter().any(|s| l.nom.starts_with(s)) {
        v.push(Plan::Ville(ch("station de montagne"), COLLINE));
    }
    if l.gens >= 30_000 {
        v.push(Plan::Ville(ch("grande ville"), GRANDE));
    }
    if rive && alt < 1000 {
        v.push(Plan::Ville(ch("port du lac"), RIVE));
    }
    let vigne = ici(&[b"GE"]) || ici(&[b"VD"]) && alt < 700 && l.lat < 46.57 || ici(&[b"NE"]) && alt < 560 || ici(&[b"VS"]) && alt < 700 && l.lon < 7.65 || ici(&[b"BE"]) && l.lat > 47.02 && l.lon < 7.25 && alt < 560;
    v.push(Plan::Ville(ch(if ici(&[b"TI"]) || ici(&[b"GR"]) && langue(l) == Langue::Italien {
        "village de pierre"
    } else if vigne {
        "village vigneron"
    } else if ici(&[b"VS"]) && alt < 1900 {
        "village de madriers"
    } else if ici(&[b"GR"]) && l.lon > 9.7 && l.lat < 46.95 && alt < 1950 {
        "village engadinois"
    } else if alt > 1600 {
        "alpage"
    } else if jura && alt > 700 {
        "village d'horlogers"
    } else if ici(&[b"BE", b"LU"]) && (7.6..8.15).contains(&l.lon) && (46.83..47.12).contains(&l.lat) {
        "hameau de l'Emmental"
    } else if alt > 800 {
        "village de chalets"
    } else {
        "bourg à arcades"
    }), COLLINE));
    // Le hameau sans terrain plat : ce qu'on trouve au bord du chemin.
    let mots: &[&str] = if rive && alt < 1000 {
        &["village_sur_pilotis", "kiosque_a_musique"]
    } else if ici(&[b"VS"]) {
        &["raccard", "bisse_suspendu", "oratoire", "four_a_pain"]
    } else if alt > 1100 {
        &["chalet_d_alpage", "buvette", "oratoire", "glaciere"]
    } else {
        &["oratoire", "four_a_pain", "kiosque_a_musique", "poste_de_douane"]
    };
    v.push(halte_ch(un(g, mots)));
    v.push(halte_ch("oratoire"));
    v
}

/// Le petit monde prete au chantier : le vrai sol, decale de `base`.
struct Pret<'a> {
    col: &'a dyn Fn(i32, i32) -> Col,
    base: i32,
    mer: i32,
}

impl Pret<'_> {
    fn eau(&self, c: &Col) -> bool {
        c.eau.is_some_and(|e| e > c.sol)
    }
    /// Le plus haut bloc solide, dans le petit monde ; une eau y est toujours sous la mer, une terre jamais.
    fn h(&self, x: i32, z: i32) -> i32 {
        let c = (self.col)(x, z);
        let h = c.sol - 1 - self.base;
        if self.eau(&c) { h.min(self.mer - 1).max(3) } else { h.clamp(self.mer + 1, H as i32 - 90) }
    }
    fn terrain(&self, x: i32, z: i32) -> Terrain {
        let c = (self.col)(x, z);
        if self.eau(&c) {
            // Un pont enjambe une riviere a sa vraie hauteur.
            let e = (c.eau.unwrap_or(0) - 1 - self.base).clamp(self.mer, H as i32 - 90);
            Terrain { h: (c.sol - 1 - self.base).min(e - 1).max(3), eau: e, riviere: true }
        } else {
            Terrain { h: self.h(x, z), eau: self.mer, riviere: false }
        }
    }
}

/// Ce qu'un moteur a bati, dans le petit monde.
enum Oeuvre {
    Village(Village),
    Japon(Box<st::Layout>),
}

impl Oeuvre {
    fn epouse(&self, x: i32, z: i32, h: i32) -> i32 {
        match self {
            Oeuvre::Village(v) => vi::epouse(v, x, z, h),
            Oeuvre::Japon(l) => st::epouse(l, x, z, h),
        }
    }
    /// Les batiments, puis les rues.
    fn rects(&self) -> (Vec<[i32; 4]>, Vec<[i32; 4]>) {
        match self {
            Oeuvre::Village(v) => {
                let mut b: Vec<[i32; 4]> = v.batis.iter().map(|b| [b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]).collect();
                if let Some(q) = v.sorte.plat {
                    b.push([v.site[0] - q.demi, v.site[2] - q.demi, v.site[0] + q.demi, v.site[2] + q.demi]);
                }
                (b, v.rues.clone())
            }
            Oeuvre::Japon(l) => {
                let rue = |t: u16| (st::P_STRAIGHT..=st::P_END).contains(&t);
                let r = |p: &crate::haichi::Placed| [p.lo[0], p.lo[2], p.hi[0], p.hi[2]];
                (l.pieces.iter().filter(|p| !rue(p.t)).map(r).collect(), l.pieces.iter().filter(|p| rue(p.t)).map(r).collect())
            }
        }
    }
}

/// Le lieu numero `i`, bati, s'il trouve son terrain. `col` : le vrai sol, sans rien de bati. `voisins` : les villages
/// deja batis autour, qu'un petit lieu evite. `trains` : les vrais chemins de fer passent, et l'on batit autour d'eux.
pub fn batir(i: usize, col: &dyn Fn(i32, i32) -> Col, voisins: &[&Bourg], trains: bool) -> Option<Bourg> {
    let l = lieux::table().lieux.get(i)?;
    // Les gares de GeoNames cedent la place aux vraies, sur leurs lignes.
    if trains && l.genre == Genre::Gare || !trains && l.genre == Genre::Station {
        return None;
    }
    let (x, z) = globe::colonne_de(l.lat, l.lon);
    let emprise = Emprise::autour(if trains { rails::reseau() } else { rails::aucun() }, x, z, PORTEE as f64);
    let (x, z) = (x.floor() as i32, z.floor() as i32);
    // Pas a cheval sur une arete de la Terre : les murs s'y casseraient.
    let r = PORTEE;
    if [(x - r, z - r), (x + r, z - r), (x - r, z + r), (x + r, z + r)].iter().any(|p| !globe::sur_face(p.0, p.1)) {
        return None;
    }
    let vues: RefCell<HashMap<(i32, i32), Col>> = Default::default();
    let col = |x: i32, z: i32| {
        if let Some(c) = vues.borrow().get(&(x, z)) {
            return *c;
        }
        let c = col(x, z);
        vues.borrow_mut().insert((x, z), c);
        c
    };
    let g = hash(x, 0xB0, z, GRAINE);
    let ici = col(x, z);
    // L'eau la plus proche, a cent blocs au plus : son plan est la mer du petit monde.
    let mut eau: Option<(i32, i32)> = None;
    for (a, b) in (-4..=4i32).flat_map(|a| (-4..=4i32).map(move |b| (a * 24, b * 24))) {
        let c = col(x + a, z + b);
        if let Some(e) = c.eau.filter(|e| *e > c.sol) {
            let d = a * a + b * b;
            if eau.is_none_or(|m| d < m.0) {
                eau = Some((d, e));
            }
        }
    }
    let alt = ici.eau.unwrap_or(ici.sol);
    let rive = eau.is_some();
    let sur_mer = eau.is_some_and(|e| e.1.abs() <= 1);
    let pays = pays_de(l);
    let seed = graine(pays);
    let mer = seed.sea();
    // Le dessus de l'eau tombe au niveau de la mer du petit monde ; sans eau, le lieu est vingt blocs au-dessus.
    let base = match eau {
        Some((_, e)) if (e..e + 130).contains(&alt) || ici.eau.is_some() => e - 1 - mer,
        _ => ici.sol - 1 - mer - 20,
    };
    let pret = Pret { col: &col, base, mer };
    let (oeuvre, sorte, seed) = plans(l, alt, rive, sur_mer, g).into_iter().find_map(|p| chercher(p, &pret, seed, x, z, g, voisins, &emprise).map(|(o, s)| (o, s, seed)))?;
    Some(peindre(i, l, &pret, seed, oeuvre, sorte, pays))
}

/// La gare de campagne du Japon : les murs de platre et de cedre, le toit de tuiles qui deborde sur le quai, le guichet.
fn gare_du_japon(g: u32) -> std::rc::Rc<vi::Maquette> {
    use crate::apport::{BAGAGES, BANC, HORLOGE_GARE, TABLEAU_HEURES};
    use vi::{MX, MZ, Z};
    let b = crate::ishi::block;
    let mut q = vi::Maquette::new(15, 11, 8);
    q.toit = crate::ishi::KAWARA;
    q.bois = w::SUGI;
    q.plein([0, 1, 0], [14, 10, 7], AIR);
    q.plein([0, 0, 0], [14, 0, 7], b(crate::ishi::MIKAGE_POLI));
    q.murs([1, 1, 2], [13, 4, 7], b(crate::ishi::PLATRE));
    q.murs([1, 1, 2], [13, 1, 7], w::planks(w::SUGI));
    for (x, z) in [(1, 2), (5, 2), (9, 2), (13, 2), (1, 7), (5, 7), (9, 7), (13, 7)] {
        q.plein([x, 1, z], [x, 4, z], w::log(w::SUGI));
    }
    q.plein([2, 5, 3], [12, 5, 6], w::planks(w::SUGI));
    suisse::bourgs::toit_doux(&mut q, [0, 0, 14, 7], 5, crate::ishi::KAWARA, b(crate::ishi::PLATRE), false);
    for x in [1, 13] {
        q.plein([x, 1, 0], [x, 4, 0], w::log(w::SUGI));
    }
    // De plain-pied d'un cote a l'autre : la rue, la salle, le quai.
    q.plein([7, 1, 2], [7, 3, 2], AIR);
    q.plein([7, 1, 7], [7, 3, 7], AIR);
    for x in [3, 11] {
        q.plein([x, 2, 2], [x, 3, 2], GLASS);
        q.plein([x, 2, 7], [x, 3, 7], GLASS);
    }
    q.met(7, 4, 1, HORLOGE_GARE, MZ);
    q.met(5, 2, 1, TABLEAU_HEURES, MZ);
    q.met(10, 1, 1, BANC, MZ);
    q.met(11, 1, 6, BANC, MZ);
    q.met(12, 1, 6, BANC, MZ);
    q.met(2, 1, 4, if g % 2 == 0 { BAGAGES } else { BANC }, crate::villages::X);
    q.met(3, 1, 6, BAGAGES, MX);
    q.pend(4, 4, 4);
    q.pend(10, 4, 4);
    let _ = Z;
    std::rc::Rc::new(q)
}

/// Les places a essayer, de la plus proche a la plus lointaine.
fn spirale(pas: i32, loin: i32) -> Vec<(i32, i32)> {
    let n = loin / pas;
    let mut v: Vec<(i32, i32)> = (-n..=n).flat_map(|a| (-n..=n).map(move |b| (a * pas, b * pas))).filter(|(a, b)| a * a + b * b <= loin * loin).collect();
    v.sort_by_key(|(a, b)| (a * a + b * b, *a, *b));
    v
}

#[allow(clippy::too_many_arguments)]
fn chercher(p: Plan, t: &Pret, seed: Seed, x: i32, z: i32, g: u32, voisins: &[&Bourg], emprise: &Emprise) -> Option<(Oeuvre, &'static str)> {
    let sol = |x: i32, z: i32| t.h(x, z);
    // Le meilleur terrain d'un village : le moins pentu, en restant pres.
    let terrain = |a: Assise| {
        spirale(24, ECART_VILLAGE).into_iter().filter_map(|(dx, dz)| {
            // Le coeur du village n'est pas sur la voie.
            if emprise.gene([x + dx - 9, z + dz - 9, x + dx + 9, z + dz + 9]) {
                return None;
            }
            let (mut bas, mut haut, mut mouilles) = (i32::MAX, i32::MIN, 0);
            for (i, j) in (-2..=2).flat_map(|i| (-2..=2).map(move |j| (i, j))) {
                let (px, pz) = (x + dx + i * a.pas, z + dz + j * a.pas);
                if t.eau(&(t.col)(px, pz)) {
                    if i == 0 && j == 0 {
                        return None;
                    }
                    mouilles += 1;
                } else {
                    let h = (t.col)(px, pz).sol;
                    (bas, haut) = (bas.min(h), haut.max(h));
                }
            }
            (mouilles >= a.eau.0 && mouilles <= a.eau.1 && haut - bas <= a.pente).then(|| ((haut - bas) * 4 + (((dx * dx + dz * dz) as f64).sqrt() as i32) / 4, x + dx, z + dz))
        }).min().map(|v| [v.1, v.2])
    };
    match p {
        Plan::Ville(s, a) => {
            let [x, z] = terrain(a)?;
            let mut v = vi::batir_sur(seed, s, x, z, &sol);
            v.batis.retain(|b| !emprise.gene([b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]));
            v.lampes.retain(|l| !emprise.gene([l[0], l[1], l[0], l[1]]));
            // Un village d'une ou deux maisons n'en est pas un.
            (v.batis.len() >= 3).then_some((Oeuvre::Village(v), s.nom))
        }
        Plan::Japon(k, style) => {
            let [x, z] = terrain(if k == Kind::Village { COLLINE } else { Assise { pente: 14, pas: 6, eau: (0, 0) } })?;
            let mut l = st::layout_sur(k, style, [x, z], g, t.mer, &sol)?;
            let gene = |p: &crate::haichi::Placed| emprise.gene([p.lo[0], p.lo[2], p.hi[0], p.hi[2]]);
            if k == Kind::Village {
                let avant = l.pieces.len();
                l.pieces.retain(|p| (st::P_STRAIGHT..=st::P_END).contains(&p.t) || !gene(p));
                if avant > 0 && l.pieces.iter().filter(|p| !(st::P_STRAIGHT..=st::P_END).contains(&p.t)).count() < 3 {
                    return None;
                }
            } else if l.pieces.iter().any(gene) {
                return None;
            }
            if k != Kind::Village && !libre(&Oeuvre::Japon(Box::new(l.clone())), voisins) {
                return None;
            }
            let nom = match k {
                Kind::Village => style.name(),
                Kind::Shrine => "Sanctuaire",
                Kind::Temple => "Temple",
                Kind::Yagura => "Tour de guet",
                _ => "Kofun",
            };
            Some((Oeuvre::Japon(Box::new(l)), nom))
        }
        Plan::Station(n) => {
            let r = rails::reseau();
            let q = match &r.gares[n as usize].pays {
                b"US" => (usa::voies::LIGNES.gare)(g),
                b"CH" => (suisse::voies::LIGNES.gare)(g),
                _ => gare_du_japon(g),
            };
            let (c, vers) = rails_pose::batiment(r, n, [q.dim[0], q.dim[2]])?;
            let y = r.quai(n).1.round() as i32 - t.base;
            // Les villages lui ont laisse la place.
            Some((Oeuvre::Village(crate::voies::gare_a(q, vers, c, y, g)), "gare"))
        }
        _ => {
            let c = |x: i32, z: i32| t.terrain(x, z);
            let site = Site { mer: t.mer, torrents: true, col: &c, chemin: &|_, _| f64::MAX, marge: &|_, _| 13 };
            let v = spirale(16, ECART_HALTE).into_iter().find_map(|(dx, dz)| {
                let (x, z) = (x + dx, z + dz);
                let v = match p {
                    Plan::Halte(h) => site.poser(h, x, z, g >> 3),
                    Plan::Mine => usa::donjons::mine_sur(t.mer, &c, x, z, g >> 3),
                    Plan::Gare(l) => {
                        let (h, plat) = (c(x, z), [(-9, -6), (9, -6), (-9, 9), (9, 9)].map(|d| c(x + d.0, z + d.1)));
                        let y = h.h;
                        (!h.riviere && plat.iter().all(|k| !k.riviere && (k.h - y).abs() <= 7)).then(|| crate::voies::gare(l, (g >> 4 & 1) as u8, [x, y + 1, z], y, g))
                    }
                    _ => None,
                }?;
                (libre_village(&v, voisins) && !v.batis.iter().any(|b| emprise.gene([b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]))).then_some(v)
            })?;
            let nom = v.sorte.nom;
            Some((Oeuvre::Village(v), nom))
        }
    }
}

/// Rien d'un village deja bati ne touche ce petit lieu.
fn libre(o: &Oeuvre, voisins: &[&Bourg]) -> bool {
    libre_rects(&o.rects().0, voisins)
}
fn libre_village(v: &Village, voisins: &[&Bourg]) -> bool {
    libre_rects(&v.batis.iter().map(|b| [b.pose.lo[0], b.pose.lo[2], b.pose.hi[0], b.pose.hi[2]]).collect::<Vec<_>>(), voisins)
}
fn libre_rects(rs: &[[i32; 4]], voisins: &[&Bourg]) -> bool {
    !rs.iter().any(|r| voisins.iter().any(|b| b.rects.iter().any(|o| r[0] - 6 <= o[2] && r[2] + 6 >= o[0] && r[1] - 6 <= o[3] && r[3] + 6 >= o[1])))
}

fn peindre(i: usize, l: &Lieu, t: &Pret, seed: Seed, o: Oeuvre, sorte: &'static str, pays: Terre) -> Bourg {
    let (batis, rues) = o.rects();
    let rects: Vec<[i32; 4]> = batis.iter().chain(&rues).copied().collect();
    let cadre = rects.iter().fold([i32::MAX, i32::MAX, i32::MIN, i32::MIN], |a, r| [a[0].min(r[0]), a[1].min(r[1]), a[2].max(r[2]), a[3].max(r[3])]);
    let site = match &o {
        Oeuvre::Village(v) => v.site,
        Oeuvre::Japon(l) => [l.site.x, l.site.y, l.site.z],
    };
    let dans = |r: &[i32; 4], x: i32, z: i32| x >= r[0] && z >= r[1] && x <= r[2] && z <= r[3];
    let ville = matches!(&o, Oeuvre::Village(v) if v.sorte.plat());
    // Le sol venu au village, dans le petit monde ; sous l'eau, il ne bouge que s'il en sort.
    let dresse = |x: i32, z: i32| {
        let h = t.h(x, z);
        let n = o.epouse(x, z, h);
        if t.eau(&(t.col)(x, z)) && n <= t.mer { h } else { n }
    };
    let bois = match pays {
        terre::USA => usa::villages::URBANISME.bois,
        _ => suisse::villages::URBANISME.bois,
    };
    let lg = langue(l);
    let dire = |mot: &'static str| {
        let nom = matches!(mot, "GARE" | "POSTE" | "DEPOT").then(|| l.nom.to_string());
        (if pays == terre::SUISSE { langues::enseigne(lg, mot).to_string() } else { mot.to_string() }, nom)
    };
    let mut carres = HashMap::new();
    let (mut lits, mut coffres, mut ruches, mut betes) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    let rendre = |p: [f64; 3]| [p[0], p[1] + t.base as f64, p[2]];
    let panneau = panneau(&rues, site, &batis, &dresse);
    for cz in (cadre[1] - BORD) >> 4..=(cadre[3] + BORD) >> 4 {
        for cx in (cadre[0] - BORD) >> 4..=(cadre[2] + BORD) >> 4 {
            let mut c = Chunk::new();
            let mut hs = [[0i32; 16]; 16];
            let mut sols = vec![0i16; 256];
            for k in 0..256usize {
                let (lx, lz) = (k % 16, k / 16);
                let (x, z) = (cx * 16 + lx as i32, cz * 16 + lz as i32);
                let real = (t.col)(x, z);
                let (h0, h) = (t.h(x, z), dresse(x, z));
                hs[lz][lx] = h;
                // Le vrai sol, une fois venu au village.
                let vrai = real.sol - 1 - t.base;
                let sol = if h != h0 { h } else { vrai };
                sols[k] = (sol - vrai).clamp(-300, 300) as i16;
                for y in 0..=sol.min(H as i32 - 2) {
                    c.set(lx, y as usize, lz, if y == sol { real.dessus } else if y > sol - 5 { real.sous } else { STONE });
                }
                if let Some(e) = real.eau.filter(|_| h == h0) {
                    for y in (sol + 1).max(0)..(e - t.base).min(H as i32 - 2) {
                        c.set(lx, y as usize, lz, WATER);
                    }
                }
            }
            // Ce qu'il y avait avant de batir, colonne par colonne.
            let avant: Vec<(B, u8)> = (0..H * 256).map(|i| (c.b[i], c.m[i])).collect();
            match &o {
                Oeuvre::Village(v) => {
                    vi::dresser_sur(&mut c, v, (cx, cz), t.mer, &hs, bois, &dresse, &dire);
                    betes.extend(vi::betes(v, cx, cz).into_iter().map(|(p, e)| (rendre(p), e)));
                }
                Oeuvre::Japon(l) => {
                    st::place_layout(&mut c, seed, cx, cz, &hs, l);
                    betes.extend(st::layout_residents(seed, l, cx, cz).into_iter().map(|(p, e)| (rendre(p), e)));
                }
            }
            if let Some((p, meta)) = panneau.filter(|(p, _)| (p[0] >> 4, p[2] >> 4) == (cx, cz)) {
                let j = idx((p[0] & 15) as usize, p[1] as usize, (p[2] & 15) as usize);
                if c.b[j] == AIR && c.b[j - 256] != AIR {
                    (c.b[j], c.m[j]) = (w::sign(bois), meta);
                    let mut s = crate::kanban::Sign::default();
                    for f in &mut s.sides {
                        f.lines[1] = l.nom.to_string();
                    }
                    c.text.insert(j as u32, s.encode());
                }
            }
            let mut out = Carre::default();
            for y in 0..H {
                for k in 0..256usize {
                    let j = y * 256 + k;
                    let (mut b, mut m) = (c.b[j], c.m[j]);
                    // Rien ne fait naitre de monstres sur la Terre, et ses temples ne tirent pas sur les visiteurs.
                    match b {
                        SPAWNER | HOOK | TRIPWIRE => (b, m) = (AIR, 0),
                        DISPENSER => (b, m) = (COBBLE, 0),
                        _ => {}
                    }
                    if (b, m) == avant[j] {
                        continue;
                    }
                    let (x, z) = (cx * 16 + k as i32 % 16, cz * 16 + k as i32 / 16);
                    let real = (t.col)(x, z);
                    // Un ponton sur une eau d'un autre niveau que celle du petit monde la suit.
                    let ecart = match real.eau.filter(|e| *e > real.sol && y as i32 >= t.mer) {
                        Some(e) if !ville && !batis.iter().any(|r| dans(r, x, z)) => e - 1 - t.base - t.mer,
                        _ => 0,
                    };
                    let yy = y as i32 + t.base + ecart;
                    out.cases.push((yy as i16, k as u8, b, m));
                    if b == CHEST {
                        coffres.push(([x, yy, z], m));
                    }
                    if b == BEE_NEST {
                        ruches.push([x, yy, z]);
                    }
                    if is_bed(b) && m & BED_HEAD != 0 {
                        lits.push([x, yy, z]);
                    }
                    if let Some(s) = c.text.get(&(j as u32)) {
                        out.textes.push((yy as i16, k as u8, s.clone()));
                    }
                }
            }
            if out.cases.iter().any(|c| c.2 != AIR) {
                out.toits = vec![(i16::MIN, AIR); 256];
                for (y, k, b, _) in out.cases.iter().filter(|c| c.2 != AIR) {
                    out.toits[*k as usize] = (*y, *b);
                }
            }
            if sols.iter().any(|d| *d != 0) {
                out.sols = sols;
            }
            if !out.cases.is_empty() || !out.sols.is_empty() {
                carres.insert((cx, cz), out);
            }
        }
    }
    let y = site[1] + 1 + t.base;
    let resume = Resume { lieu: i as u32, sorte: sorte.to_string(), pays, habite: l.genre.habite() && batis.len() >= 3, site: [site[0], y, site[2]], cadre, lits, coffres, ruches, betes, batis, rues };
    Bourg { resume, carres, rects }
}

/// Ou planter le panneau au nom du lieu : au bout de la rue la plus longue, a cote d'elle.
fn panneau(rues: &[[i32; 4]], site: [i32; 3], batis: &[[i32; 4]], sol: &dyn Fn(i32, i32) -> i32) -> Option<([i32; 3], u8)> {
    let mut bouts: Vec<([i32; 2], bool)> = rues.iter().flat_map(|r| {
        let large = r[2] - r[0] >= r[3] - r[1];
        if large { [([r[0], r[1] - 1], true), ([r[2], r[3] + 1], true)] } else { [([r[0] - 1, r[1]], false), ([r[2] + 1, r[3]], false)] }
    }).collect();
    bouts.sort_by_key(|(p, _)| -((p[0] - site[0]).pow(2) + (p[1] - site[2]).pow(2)));
    let libre = |p: &[i32; 2]| !batis.iter().chain(rues).any(|r| p[0] >= r[0] && p[1] >= r[1] && p[0] <= r[2] && p[1] <= r[3]);
    let (p, large) = bouts.into_iter().find(|(p, _)| libre(p))?;
    Some(([p[0], sol(p[0], p[1]) + 1, p[1]], if large { 4 } else { 0 }))
}

//! Les cinq merveilles de l'Amerique (lot T11) : la grande arche, le grand geyser, la caverne, la tour de basalte et la
//! chute en fer a cheval. Il y en a une de chaque par traversee et par climat : on les trouve toutes en moins d'une
//! traversee, et aucune n'est au meme endroit deux fois.
use super::contrees as c;
use super::grottes::{self, Grotte};
use super::regions::{lieu, Region, BANDES, CLIMAT, CYCLE};
use crate::blocks::*;
use crate::chunk::{Chunk, H};
use crate::gen::{set_m, Seed};
use crate::util::{hash, noise2, Rng};
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum Sorte {
    Arche,
    Geyser,
    Caverne,
    Tour,
    Chute,
}

pub const SORTES: [Sorte; 5] = [Sorte::Arche, Sorte::Geyser, Sorte::Caverne, Sorte::Tour, Sorte::Chute];

impl Sorte {
    pub fn mot(self) -> &'static str {
        ["grande_arche", "grand_geyser", "caverne", "tour_de_basalte", "fer_a_cheval"][self as usize]
    }

    pub fn nom(self) -> &'static str {
        ["Grande Arche", "Grand Geyser", "Caverne sans fin", "Tour de basalte", "Chute du Fer à cheval"][self as usize]
    }

    /// La region ou on la cherche.
    fn region(self) -> Region {
        match self {
            Sorte::Arche => Region::Deserts,
            Sorte::Geyser => Region::Rocheuses,
            Sorte::Caverne | Sorte::Chute => Region::Interieur,
            Sorte::Tour => Region::Plaines,
        }
    }
}

#[derive(Debug)]
pub struct Merveille {
    pub sorte: Sorte,
    /// Son pied : la premiere case d'air au milieu.
    pub place: [i32; 3],
    /// Son sens.
    angle: f64,
    grain: u32,
    /// La caverne elle-meme.
    pub grotte: Option<Rc<Grotte>>,
    boite: [i32; 4],
}

impl Merveille {
    /// Le sol est-il a elle, a `marge` blocs pres ? Rien n'y pousse et rien ne s'y batit.
    pub fn tient(&self, x: i32, z: i32, marge: i32) -> bool {
        let (dx, dz) = (x - self.place[0], z - self.place[2]);
        let rayon = match self.sorte {
            Sorte::Arche => return self.arche(x, z).0.abs() < DEMI_ARCHE + 9.0 && self.arche(x, z).1.abs() < 8.0 + marge as f64,
            Sorte::Geyser => 17,
            Sorte::Tour => 38,
            Sorte::Caverne => return self.grotte.as_ref().is_some_and(|g| g.ouvre(x, z, marge)),
            Sorte::Chute => return dx.abs() < 120 && dz.abs() < 34 + marge,
        };
        dx * dx + dz * dz <= (rayon + marge) * (rayon + marge)
    }

    /// Les coordonnees d'une colonne le long et en travers de l'arche.
    fn arche(&self, x: i32, z: i32) -> (f64, f64) {
        let (dx, dz) = ((x - self.place[0]) as f64, (z - self.place[2]) as f64);
        let (co, si) = (self.angle.cos(), self.angle.sin());
        (dx * co + dz * si, -dx * si + dz * co)
    }
}

/// La moitie de la portee de l'arche, et sa hauteur.
const DEMI_ARCHE: f64 = 31.0;
const HAUT_ARCHE: f64 = 42.0;
/// La tour : sa hauteur.
const HAUT_TOUR: f64 = 64.0;

// ---------------------------------------------------------------- le grand geyser

/// Il jaillit toutes les quatre-vingt-dix minutes, trois minutes durant, comme le Vieux Fidele ; quand le monde va tres vite,
/// quatre fois par jour, et dix secondes au moins, le temps de le voir.
fn rythme(echelle: f64) -> (f64, f64) {
    let periode = if echelle <= 12.0 { 5400.0 } else { 21_600.0 } / echelle.max(1.0);
    (periode, (180.0 / echelle.max(1.0)).max(10.0).min(periode / 2.0))
}
/// La hauteur du jet.
pub const JET: i32 = 42;
/// Le rayon de la gorge, d'ou l'eau part.
pub const GORGE: f64 = 2.6;

/// La hauteur du jet a cette heure du jour (0 a l'aube) ; None quand il dort. Il monte, tient, et retombe, a la montre du
/// joueur.
pub fn jet(heure: f64, echelle: f64) -> Option<f64> {
    let (periode, duree) = rythme(echelle);
    let t = (heure.rem_euclid(1.0) * crate::temps::JOUR / echelle.max(1.0)) % periode;
    (t < duree).then(|| {
        let monte = (t / 0.75).min(1.0) * ((duree - t) / 2.0).min(1.0);
        JET as f64 * monte * (0.88 + 0.12 * (t * 8.4).sin())
    })
}

/// Le grand geyser gronde avant de jaillir : combien de secondes encore, s'il en reste moins de dix.
pub fn gronde(heure: f64, echelle: f64) -> Option<f64> {
    let periode = rythme(echelle).0;
    let reste = periode - (heure.rem_euclid(1.0) * crate::temps::JOUR / echelle.max(1.0)) % periode;
    (reste <= 10.0).then_some(reste)
}

// ---------------------------------------------------------------- la chute

/// Le plateau d'ou l'eau tombe, et le niveau de l'eau en haut, au-dessus de la mer.
const PLATEAU: f64 = 25.0;
pub const HAUT_CHUTE: i32 = 23;
/// La demi-largeur du fer a cheval.
const FER: f64 = 27.0;

/// Le relief de la chute : la hauteur et le niveau de l'eau, depuis la mer ; None hors d'elle.
/// `a` : vers l'amont (l'est), `b` : en travers. Le grand fleuve passe vers `a` = -90.
struct Profil {
    poids: f64,
    h: f64,
    eau: i32,
}

fn lisse(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// La levre de la chute a cet ecart du milieu : elle recule vers l'amont, en fer a cheval.
fn levre(b: f64) -> f64 {
    34.0 * (1.0 - (b / FER).powi(2)).max(0.0).sqrt() - 24.0
}

fn chute(a: f64, b: f64) -> Profil {
    // Rien n'est droit : les rives et la levre ondulent.
    let n = |k: f64, g: u32| noise2(a / k, b / k, g) as f64;
    let (a, b, rude) = (a + n(13.0, 0x2F31) * 3.0 + n(5.0, 0x2F32), b + n(15.0, 0x2F33) * 4.0 + n(6.0, 0x2F34) * 1.5, n(7.0, 0x2F35) * 0.5 + 0.5);
    if b.abs() <= FER && a > levre(b) {
        // En haut : une riviere large qui se resserre, jusqu'a son etang de source.
        let large = FER - 15.0 * lisse(26.0, 60.0, a);
        let bout = ((a - 92.0).max(0.0).powi(2) + b * b).sqrt();
        if b.abs() < large && bout < large {
            return Profil { poids: 1.0, h: 19.0, eau: HAUT_CHUTE };
        }
        return Profil { poids: 1.0, h: PLATEAU, eau: 0 };
    }
    let (ba, bb) = (b.abs(), b.abs() - FER);
    if bb <= 0.0 {
        // Le bassin, puis la gorge jusqu'au fleuve.
        return Profil { poids: if a > -110.0 { 1.0 } else { 0.0 }, h: -9.0, eau: 0 };
    }
    // Les rives : le plateau, qui descend vers le fleuve et se perd dans le pays.
    let aval = lisse(-92.0, -44.0, a);
    let poids = lisse(112.0, 62.0, ba) * lisse(170.0, 122.0, a) * lisse(-112.0, -70.0, a);
    let h = 1.0 + (PLATEAU - 1.0) * aval * if a > -26.0 { 1.0 } else { lisse(0.0, 2.5 + 10.0 * (1.0 - aval) + 8.0 * rude * lisse(-26.0, -36.0, a), bb) };
    Profil { poids, h, eau: 0 }
}

/// Le relief corrige par une chute proche : la hauteur (depuis la mer), le niveau de l'eau, et s'il y a un lit.
pub fn relief(seed: Seed, x: i32, z: i32, l: &super::regions::Lieu, h: f64) -> (f64, i32, bool) {
    if l.region != Region::Interieur || !(0.1..0.6).contains(&l.chaleur) {
        return (h, 0, false);
    }
    for m in sites(seed, Sorte::Chute, x, z, x, z) {
        let (a, b) = ((x - m.place[0]) as f64, (z - m.place[2]) as f64);
        if !(-112.0..170.0).contains(&a) || b.abs() > 112.0 {
            continue;
        }
        let p = chute(a, b);
        let creux = p.h < 0.0 || p.eau > 0;
        // Le bassin ne remonte pas le lit du fleuve.
        let voulu = if p.h < 0.0 { h.min(p.h) } else { p.h };
        if p.poids > 0.0 {
            // Au bord du fleuve, la rive reste au fleuve.
            let voulu = if h < 0.0 && !creux && super::eaux::au_fleuve(seed, z, l) { h } else { voulu };
            return (h + (voulu - h) * p.poids, p.eau, creux);
        }
    }
    (h, 0, false)
}

// ---------------------------------------------------------------- les places

thread_local! {
    #[allow(clippy::type_complexity)]
    static VUES: RefCell<HashMap<(Seed, Sorte, i32, i32), Option<Rc<Merveille>>>> = RefCell::default();
}

/// Jusqu'ou une merveille s'etend autour de son pied.
const PORTEE: i32 = 260;
/// Le bord est de la premiere traversee.
const BORD: i32 = 700;

/// Le carre de placement qui contient cette colonne : une traversee, un climat.
fn case(x: i32, z: i32) -> (i32, i32) {
    ((BORD - x).div_euclid(CYCLE), (z + CLIMAT as i32 / 2).div_euclid(CLIMAT as i32))
}

/// Le terrain est-il assez plat sur un disque ? Le plus bas et le plus haut.
fn plat(seed: Seed, x: i32, z: i32, r: i32, marche: i32) -> Option<(i32, i32)> {
    let (mut bas, mut haut) = (i32::MAX, i32::MIN);
    for (a, b) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
        let col = super::relief::colonne(seed, x + a * r, z + b * r);
        if col.riviere || col.h <= seed.sea() + 2 {
            return None;
        }
        (bas, haut) = (bas.min(col.h), haut.max(col.h));
    }
    (haut - bas <= marche).then_some((bas, haut))
}

fn placer(seed: Seed, sorte: Sorte, kx: i32, kz: i32) -> Option<Merveille> {
    let grain = hash(kx, 0x2F00 + sorte as i32, kz, seed.n);
    let mut rng = Rng::new((grain as u64) << 8 | 1);
    let debut: i32 = BANDES.iter().take_while(|b| b.0 != sorte.region()).map(|b| b.1).sum();
    let large = BANDES.iter().find(|b| b.0 == sorte.region())?.1;
    let angle = (grain >> 8 & 255) as f64 / 255.0 * std::f64::consts::PI;
    // Un rectangle autour d'un pied.
    let autour = |p: [i32; 3], r: i32| [p[0] - r, p[2] - r, p[0] + r, p[2] + r];
    let libre = |b: [i32; 4]| !super::voies::pres(seed, b) && super::villages::sans_donjons(seed, b[0], b[1], b[2], b[3]).is_empty();
    if sorte == Sorte::Chute {
        // Elle tombe dans le grand fleuve, au nord du pays des chenes.
        let nord = kz * CLIMAT as i32 - CLIMAT as i32 / 2;
        // Un climat sur deux est retourne : le froid est au bout, pas au debut.
        // La ou le fleuve file le plus droit : ni la rive ni le plateau ne lui barrent la route.
        let ecart = |z: i32| (-120..=120).step_by(12).map(|d| (super::eaux::axe(seed, (z + d) as f64) - super::eaux::axe(seed, z as f64)).abs()).fold(0.0, f64::max);
        let z = (0..48)
            .map(|_| {
                let part = 0.33 + 0.12 * rng.f() as f64;
                nord + (if kz.rem_euclid(2) == 0 { part } else { 1.0 - part } * CLIMAT) as i32
            })
            .min_by(|a, b| ecart(*a).total_cmp(&ecart(*b)))?;
        let voulu = super::eaux::axe(seed, z as f64) - 90.0;
        let x0 = 420 - voulu as i32 - kx * CYCLE;
        let x = (x0 - 320..x0 + 320).min_by_key(|x| ((lieu(seed, *x, z).u - voulu).abs() * 16.0) as i64)?;
        let place = [x, seed.sea() + 1, z];
        return Some(Merveille { sorte, place, angle: 0.0, grain, grotte: None, boite: [x - 112, z - 112, x + 170, z + 112] });
    }
    for _ in 0..3000 {
        let x = 420 - debut - rng.range(60, large - 60) - kx * CYCLE;
        let z = kz * CLIMAT as i32 - CLIMAT as i32 / 2 + rng.range(60, CLIMAT as i32 - 60);
        let (h, p) = super::colonne(seed, x, z);
        let bon = match sorte {
            Sorte::Arche => p == c::PLATEAU_ROUGE,
            Sorte::Geyser => p == c::GEYSERS,
            Sorte::Caverne => matches!(p, c::CHENES | c::CORNOUILLERS) && h > seed.sea() + 9,
            _ => matches!(p, c::HERBES_COURTES | c::HERBES_HAUTES | c::BADLANDS | c::SAPINS_NOIRS),
        };
        if !bon {
            continue;
        }
        let (r, marche) = match sorte {
            Sorte::Arche => (30, 20),
            Sorte::Geyser => (14, 6),
            Sorte::Caverne => (60, 40),
            _ => (34, 14),
        };
        let Some((bas, _)) = plat(seed, x, z, r, marche) else { continue };
        let mut place = [x, h + 1, z];
        let mut boite = autour(place, r + 14);
        let mut grotte = None;
        if sorte == Sorte::Geyser {
            place[1] = bas + 1;
        }
        if sorte == Sorte::Caverne {
            let Some(g) = grottes::calcaire(seed, x, z, 2.0, grain) else { continue };
            (place, boite) = (g.entree, g.boite);
            grotte = Some(Rc::new(g));
        }
        if libre(boite) {
            return Some(Merveille { sorte, place, angle, grain, grotte, boite });
        }
    }
    None
}

fn de_la_case(seed: Seed, sorte: Sorte, kx: i32, kz: i32) -> Option<Rc<Merveille>> {
    let cle = (seed, sorte, kx, kz);
    if let Some(v) = VUES.with(|c| c.borrow().get(&cle).cloned()) {
        return v;
    }
    let m = placer(seed, sorte, kx, kz).map(Rc::new);
    VUES.with(|c| {
        let mut c = c.borrow_mut();
        if c.len() > 256 {
            c.clear();
        }
        c.insert(cle, m.clone());
    });
    m
}

/// Les merveilles de cette sorte dont la boite touche ce rectangle.
fn sites(seed: Seed, sorte: Sorte, x0: i32, z0: i32, x1: i32, z1: i32) -> impl Iterator<Item = Rc<Merveille>> {
    // L'ouest a les plus grands rangs.
    let ((kx1, kz0), (kx0, kz1)) = (case(x0 - PORTEE, z0 - PORTEE), case(x1 + PORTEE, z1 + PORTEE));
    (kx0..=kx1)
        .flat_map(move |kx| (kz0..=kz1).map(move |kz| (kx, kz)))
        .filter_map(move |(kx, kz)| de_la_case(seed, sorte, kx, kz))
        .filter(move |m| m.boite[0] <= x1 && m.boite[2] >= x0 && m.boite[1] <= z1 && m.boite[3] >= z0)
}

/// Les merveilles qui touchent ce rectangle de colonnes.
pub fn autour(seed: Seed, x0: i32, z0: i32, x1: i32, z1: i32) -> Vec<Rc<Merveille>> {
    let ici = lieu(seed, (x0 + x1) / 2, (z0 + z1) / 2);
    SORTES.into_iter().filter(|s| s.region() == ici.region || s.region() == ici.voisine.0).flat_map(|s| sites(seed, s, x0, z0, x1, z1)).collect()
}

/// Le pied de la merveille de cette sorte la plus proche.
pub fn chercher(seed: Seed, sorte: Sorte, x: i32, z: i32) -> Option<[i32; 3]> {
    let (kx, kz) = case(x, z);
    (kx - 1..=kx + 1)
        .flat_map(|a| (kz - 1..=kz + 1).map(move |b| (a, b)))
        .filter_map(|(a, b)| de_la_case(seed, sorte, a, b))
        .map(|m| m.place)
        .min_by_key(|p| ((p[0] - x) as i64).pow(2) + ((p[2] - z) as i64).pow(2))
}

// ---------------------------------------------------------------- la pose

pub fn poser(ch: &mut Chunk, seed: Seed, cx: i32, cz: i32, hs: &[[i32; 16]; 16], l: &[Rc<Merveille>]) {
    let (x0, z0) = (cx * 16, cz * 16);
    for m in l {
        for (lz, lx) in (0..16usize).flat_map(|z| (0..16usize).map(move |x| (z, x))) {
            let (x, z, h) = (x0 + lx as i32, z0 + lz as i32, hs[lz][lx]);
            match m.sorte {
                Sorte::Arche => {
                    let (s, t) = m.arche(x, z);
                    if s.abs() > DEMI_ARCHE + 9.0 || t.abs() > 8.0 {
                        continue;
                    }
                    for y in h + 1..(m.place[1] + HAUT_ARCHE as i32 + 12).min(H as i32 - 2) {
                        let v = (y - m.place[1]) as f64;
                        // Une chainette : fine et plate en haut, epaisse et ecartee au pied.
                        let d = ((s / DEMI_ARCHE).powi(2) + (v.max(0.0) / HAUT_ARCHE).powi(2)).sqrt();
                        let bas = 1.0 - (v / HAUT_ARCHE).clamp(0.0, 1.0);
                        let grain = noise2(s * 0.16 + v * 0.05, v * 0.16, m.grain) as f64;
                        let gros = 0.085 + 0.1 * bas + 0.03 * grain;
                        let large = 2.6 + 3.6 * bas + 0.9 * grain;
                        if (d - 1.0).abs() < gros && t.abs() < large {
                            ch.set(lx, y as usize, lz, c::strate(y));
                        }
                    }
                }
                Sorte::Tour => {
                    let (dx, dz) = ((x - m.place[0]) as f64, (z - m.place[2]) as f64);
                    let d = (dx * dx + dz * dz).sqrt();
                    if d > 42.0 {
                        continue;
                    }
                    // Les orgues : chaque colonne a son pied, son sommet et sa gorge.
                    let (kx, kz) = ((x + (z.div_euclid(3) & 1)).div_euclid(3), z.div_euclid(3));
                    let r = hash(kx, 0x2F10, kz, m.grain);
                    let creux = (r % 5) as f64 * 0.55;
                    let sommet = HAUT_TOUR + (r >> 4 & 3) as f64 - if d > 12.0 { (d - 12.0) * 0.5 } else { 0.0 };
                    for y in h + 1..=m.place[1] + sommet as i32 {
                        let v = (y - m.place[1]) as f64;
                        let rayon = 17.0 + 6.5 * (1.0 - v / HAUT_TOUR) + 12.0 * (-v.max(0.0) / 7.0).exp() - creux;
                        if d < rayon {
                            let eboulis = v < 9.0 && d > rayon - 6.0;
                            ch.set(lx, y as usize, lz, if eboulis && r % 3 == 0 { GRAVEL } else { BASALT });
                        }
                    }
                    // L'herbe du sommet.
                    let y = (m.place[1] + sommet as i32) as usize;
                    if d < 15.0 && ch.get(lx, y, lz) == BASALT {
                        ch.set(lx, y, lz, GRASS);
                        if r >> 8 & 3 == 0 {
                            ch.set(lx, y + 1, lz, TALLGRASS);
                        }
                    }
                }
                Sorte::Geyser => {
                    let d = (((x - m.place[0]) as f64).powi(2) + ((z - m.place[2]) as f64).powi(2)).sqrt();
                    if d > 15.0 {
                        continue;
                    }
                    // Un cone de concretions en gradins, une vasque ronde, une gorge sans fond.
                    let d2 = d + noise2(x as f64 / 4.0, z as f64 / 4.0, m.grain) as f64 * 1.2;
                    let dessus = m.place[1] - 1 + (5.0 - (d2 - 5.0).max(0.0) * 0.52).floor().max(0.0) as i32;
                    for y in dessus + 1..=h {
                        ch.set(lx, y as usize, lz, AIR);
                    }
                    for y in h.min(m.place[1] - 4)..=dessus {
                        let blanc = (y + (d2 * 0.7) as i32) % 3 != 0;
                        ch.set(lx, y as usize, lz, if blanc { crate::apport::GYPSE } else { crate::dyes::terracotta(1) });
                    }
                    if d < 4.8 {
                        let fond = if d < GORGE { 24 } else { 1 };
                        for y in (dessus - fond).max(2)..=dessus {
                            ch.set(lx, y as usize, lz, if y == dessus { AIR } else { WATER });
                        }
                        if d < GORGE {
                            ch.set(lx, (dessus - fond - 1).max(1) as usize, lz, crate::awa::ARDENT);
                        }
                    }
                }
                Sorte::Chute => {
                    let mer = seed.sea();
                    let (a, b) = ((x - m.place[0]) as f64, (z - m.place[2]) as f64);
                    let en_haut = |a: f64, b: f64| chute(a, b).eau > 0;
                    // Le rideau : la colonne juste sous la levre, pleine d'eau qui tombe.
                    if h < mer && !en_haut(a, b) && [(1.0, 0.0), (-1.0, 0.0), (0.0, 1.0), (0.0, -1.0)].iter().any(|d| en_haut(a + d.0, b + d.1)) {
                        for y in mer + 1..mer + HAUT_CHUTE {
                            set_m(ch, lx, y as usize, lz, WATER, 8);
                        }
                        set_m(ch, lx, (mer + HAUT_CHUTE) as usize, lz, WATER, 1);
                    }
                }
                Sorte::Caverne => {}
            }
        }
    }
    let g: Vec<Rc<Grotte>> = l.iter().filter_map(|m| m.grotte.clone()).collect();
    if !g.is_empty() {
        grottes::poser(ch, seed, cx, cz, hs, &[[c::CHENES; 16]; 16], &g);
    }
}

/// Le grand geyser a portee de ce point : le milieu de sa vasque, a la surface de l'eau.
pub fn geyser_proche(seed: Seed, x: i32, z: i32, r: i32) -> Option<[i32; 3]> {
    sites(seed, Sorte::Geyser, x - r, z - r, x + r, z + r).map(|m| [m.place[0], m.place[1] + 4, m.place[2]]).next()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::terre::{graine, USA};

    /// T11 : pour vingt graines, chaque merveille est a moins d'une traversee du portail.
    #[test]
    fn chacune_se_trouve_en_moins_d_une_traversee() {
        let graines: Vec<u32> = (0..20).map(|g| g * 7919 + 3).collect();
        crate::util::en_parallele(&graines, |&g| {
            let seed = graine(Seed::current(g), USA);
            for s in SORTES {
                let p = chercher(seed, s, 0, 0).unwrap_or_else(|| panic!("graine {g} : pas de {}", s.nom()));
                let d = ((p[0] as f64).powi(2) + (p[2] as f64).powi(2)).sqrt();
                assert!(d < CYCLE as f64, "graine {g} : {} a {d} blocs", s.nom());
            }
        });
    }

    /// Ce que chacune a de grand : la portee de l'arche et le vide dessous, la hauteur de la tour, le rideau de la
    /// chute, la gorge du geyser.
    #[test]
    fn elles_sont_batties_entieres() {
        let seed = graine(Seed::current(7), USA);
        let chunks: RefCell<HashMap<(i32, i32), Chunk>> = RefCell::default();
        let get = |p: [i32; 3]| {
            let k = (p[0].div_euclid(16), p[2].div_euclid(16));
            chunks.borrow_mut().entry(k).or_insert_with(|| crate::gen::generate(USA, seed, k.0, k.1)).get(p[0].rem_euclid(16) as usize, p[1] as usize, p[2].rem_euclid(16) as usize)
        };
        let p = |s| chercher(seed, s, 0, 0).unwrap();
        let a = p(Sorte::Arche);
        assert!(opaque(get([a[0], a[1] + HAUT_ARCHE as i32, a[2]])) && (4..30).all(|y| get([a[0], a[1] + y, a[2]]) == AIR), "l'arche n'a pas de jour");
        let t = p(Sorte::Tour);
        assert!((1..58).all(|y| get([t[0], t[1] + y, t[2]]) == BASALT));
        let g = p(Sorte::Geyser);
        assert!(get([g[0], g[1] + 3, g[2]]) == WATER && get([g[0], g[1] - 10, g[2]]) == WATER);
        let c = p(Sorte::Chute);
        let mer = seed.sea();
        let haut = (0..60).find(|k| get([c[0] + k, mer + HAUT_CHUTE, c[2]]) == WATER).expect("pas d'eau en haut");
        assert!((1..=HAUT_CHUTE).all(|y| get([c[0] + haut, mer + y, c[2]]) == WATER), "le rideau est troue");
        assert!(get([c[0] + haut - 4, mer, c[2]]) == WATER && get([c[0] + haut - 4, mer + 2, c[2]]) == AIR);
        // L'eau d'en haut est tenue de tous cotes : aucune case d'eau haute ne touche le vide, hors du rideau.
        for x in c[0] - 40..c[0] + 130 {
            for z in c[2] - 40..c[2] + 41 {
                for y in [mer + 20, mer + HAUT_CHUTE] {
                    if get([x, y, z]) == WATER && chute((x - c[0]) as f64, (z - c[2]) as f64).eau > 0 {
                        for d in [[1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1], [0, -1, 0]] {
                            assert!(get([x + d[0], y + d[1], z + d[2]]) != AIR, "fuite en {x} {y} {z} vers {d:?} : a {} b {}, {:?} / {:?}", x - c[0], z - c[2], super::super::relief::colonne(seed, x, z), super::super::relief::colonne(seed, x + d[0], z + d[2]));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn le_geyser_est_a_l_heure() {
        // Au temps reel, trois minutes toutes les quatre-vingt-dix ; a l'ancien rythme, dix secondes quatre fois par jour.
        let h = |s: f64| s / crate::temps::JOUR;
        assert!(jet(0.0, 1.0).is_some_and(|h| h < 5.0) && jet(h(90.0), 1.0).is_some_and(|h| h > 30.0) && jet(h(181.0), 1.0).is_none());
        let coule = |e: f64| (0..86_400).filter(|t| jet(h(*t as f64 + 0.5), e).is_some()).count();
        assert_eq!((coule(1.0), coule(144.0)), (16 * 180, 4 * 1440));
        assert!(gronde(h(5392.0), 1.0).is_some_and(|r| (r - 8.0).abs() < 1e-6) && gronde(h(3000.0), 1.0).is_none());
    }
}

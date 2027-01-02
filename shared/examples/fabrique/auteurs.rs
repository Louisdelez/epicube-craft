//! Ce qui se dessine a la main, avec de vraies cotes : les outils, les armes, les armures, le bois debite, les fours.
use crate::entrees::*;
use shared::blocks as bl;
use shared::craft;
use shared::items::{self as it, Id};
use shared::science::matieres::rang;
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::{Corps, Forme};
use shared::sortes::Sorte;

pub struct Bati {
    pub o: Ouvrage,
    q: u8,
    mm: f64,
}
impl Bati {
    /// Un terrain de tant de cubes, larges de `mm` millimetres.
    pub fn neuf(id: Id, mm: f64, dims: [usize; 3]) -> Bati {
        assert!(shared::science::ouvrage::pas_permis((mm * 1e6) as u32), "{id} : des cubes de {mm} mm n'existent pas");
        Bati { o: Ouvrage::neuf(&it::name(id), (mm * 1e6) as u32, dims), q: 0, mm }
    }
    pub fn etape(&mut self, nom: &str, note: &str) -> &mut Bati {
        self.q = self.o.etape(nom, note);
        self
    }
    /// Pose ce corps partout ou `f` le dit : x et z depuis le milieu, y depuis le bas (mm), au centre de chaque cube.
    pub fn met(&mut self, c: Corps, f: impl Fn(f64, f64, f64) -> bool) -> &mut Bati {
        let (d, mm) = (self.o.dims, self.mm);
        self.o.remplir(c, self.q, |p| f((p[0] as f64 + 0.5 - d[0] as f64 / 2.0) * mm, (p[1] as f64 + 0.5) * mm, (p[2] as f64 + 0.5 - d[2] as f64 / 2.0) * mm));
        self
    }
    pub fn vide(&mut self, f: impl Fn(usize, usize, usize) -> bool) -> &mut Bati {
        self.o.vider(|p| f(p[0], p[1], p[2]));
        self
    }
    pub fn case(&mut self, c: Corps, f: impl Fn(usize, usize, usize) -> bool) -> &mut Bati {
        let q = self.q;
        self.o.remplir(c, q, |p| f(p[0], p[1], p[2]));
        self
    }
}
pub fn massif(m: &str) -> Corps {
    Corps::massif(rang(m).unwrap())
}
pub fn feuille(m: &str, um: u16, axe: u8) -> Corps {
    Corps { matiere: rang(m).unwrap(), forme: Forme::Feuille, mesure: um, axe, taille: (0, 0) }
}
pub fn sorte(m: &str, n: Id) -> Corps {
    Sorte::de(m, n).corps()
}
pub fn bois() -> Corps {
    sorte("pin", craft::ANY_PLANKS)
}
pub fn piece(id: Id) -> Corps {
    sorte("piece", id)
}

/// La matiere d'un outil : son corps, et son tranchant.
fn matieres(t: u8) -> (Corps, Corps) {
    match t {
        0 => (bois(), bois()),
        1 => (sorte("granite", craft::ANY_STONE), sorte("granite", craft::ANY_STONE)),
        2 => (massif("fer"), massif("fer")),
        3 => (massif("fer"), feuille("diamant", 10_000, 0)),
        // Le coeur de fer doux, le tranchant d'acier de tamahagane : la vraie facon des forgerons de sabres.
        4 => (massif("fer"), sorte("acier", it::TAMAHAGANE)),
        5 => (massif("cuivre"), massif("cuivre")),
        _ => (massif("or"), massif("or")),
    }
}
/// La meme, en lame mince quand elle est de metal.
fn lame(c: Corps, um: u16, axe: u8) -> Corps {
    let metal = c.m().nature == shared::science::matieres::Nature::Metal && c.sorte() == 0;
    if metal || c.m().mot == "diamant" { Corps { forme: Forme::Feuille, mesure: if metal { um } else { um.min(1500) }, axe, matiere: c.matiere, taille: (0, 0) } } else { c }
}
const MANCHE: &str = "Fendre une bûche de frêne ou de chêne dans son fil, puis la dresser au rabot.";
fn tete(t: u8) -> &'static str {
    match t {
        0 => "Tailler la tête dans un nœud de bois, et la durcir au feu.",
        1 => "Dégrossir la pierre par éclats, puis l'user sur une pierre mouillée.",
        3 => "Forger le fer, puis sertir le tranchant de plaquettes de diamant.",
        4 => "Souder à la forge l'acier de tamahagane sur un cœur de fer doux, puis tremper à l'eau.",
        5 | 6 => "Battre le métal à froid, le recuire quand il durcit.",
        _ => "Porter le fer au jaune, vers mille deux cents degrés, l'étirer sur l'enclume, puis percer l'œil.",
    }
}

fn outil(id: Id, genre: u8, t: u8) -> Ouvrage {
    let (corps, fil) = matieres(t);
    match genre {
        it::PICK => {
            // Quatre-vingt-dix centimetres de manche, une tete de deux kilos.
            let mut b = Bati::neuf(id, 20.0, [26, 46, 1]);
            b.etape("Le manche", MANCHE).met(bois(), |x, y, _| x.abs() < 20.0 && y < 900.0);
            b.etape("La tête", tete(t));
            let arc = |x: f64| 870.0 - 90.0 * (x / 260.0).powi(2);
            b.met(corps, |x, y, _| (y - arc(x)).abs() < if x.abs() < 80.0 { 20.0 } else { 10.1 });
            b.met(fil, |x, y, _| x.abs() > 220.0 && (y - arc(x)).abs() < 10.1);
            b.o
        }
        it::AXE => {
            let mut b = Bati::neuf(id, 20.0, [11, 41, 1]);
            // Le terrain est centre entre le talon et le tranchant : l'oeil est a gauche.
            let e = -70.0;
            b.etape("Le manche", MANCHE).met(bois(), |x, y, _| (x - e).abs() < 20.0);
            b.etape("La tête", tete(t));
            b.met(lame(corps, 11_000, 4), |x, y, _| {
                let u = x - e;
                (u > 20.0 || u < -20.0) && (y - 700.0).abs() < 40.0 + (u.max(0.0) - 20.0).max(0.0) * 0.33
            });
            b.met(lame(fil, 8_000, 4), |x, y, _| x - e > 160.0 && (y - 700.0).abs() < 90.0);
            b.o
        }
        it::SHOVEL => {
            let large = if t < 2 { 62.5 } else { 112.5 };
            let haut = if t < 2 { 200.0 } else { 300.0 };
            let mut b = Bati::neuf(id, 25.0, [9, 44, 1]);
            b.etape("Le manche", MANCHE).met(bois(), |x, y, _| x.abs() < 13.0 && y < 1100.0 - haut + 50.0);
            b.met(bois(), |x, y, _| y < 25.0 && x.abs() < 60.0);
            b.etape("La lame", tete(t));
            let y0 = 1100.0 - haut;
            let bord = move |x: f64, y: f64| x.abs() < large && y > y0 && y < 1100.0 - (x / large).powi(4) * 60.0;
            b.met(lame(corps, 2_000, 4), move |x, y, _| bord(x, y) && !(x.abs() < 13.0 && y < y0 + 50.0));
            b.met(lame(fil, 2_000, 4), move |x, y, _| bord(x, y) && y > 1070.0);
            b.o
        }
        it::HOE => {
            let mut b = Bati::neuf(id, 20.0, [8, 55, 6]);
            let e = -50.0;
            b.etape("Le manche", MANCHE).met(bois(), |x, y, z| (x - e).abs() < 11.0 && z.abs() < 20.0);
            b.etape("La lame", tete(t));
            b.met(corps, |x, y, z| x - e > 11.0 && x - e < 90.0 && (y - 1070.0).abs() < 11.0 && z.abs() < 20.0);
            let large = if t < 2 { 40.0 } else { 60.0 };
            b.met(lame(corps, 5_000, 0), |x, y, z| (x - e - 100.0).abs() < 10.1 && y > 880.0 && y < 1080.0 && z.abs() < large);
            b.met(lame(fil, 5_000, 0), |x, y, z| (x - e - 100.0).abs() < 10.1 && y > 880.0 && y < if t == 4 { 920.0 } else { 900.0 } && z.abs() < large);
            b.o
        }
        _ => {
            // Un katana : soixante-dix centimetres de lame, vingt-six de poignee, un peu plus d'un kilo.
            let mut b = Bati::neuf(id, 12.5, [6, 79, 6]);
            let sori = |y: f64| -((y - 280.0).max(0.0) / 700.0).powi(2) * 25.0;
            if t == 0 {
                b.etape("Le sabre de bois", "Un bokken se tire d'une seule pièce de chêne, dans le fil.");
                b.met(bois(), |x, y, z| (x - sori(y)).abs() < 19.0 && z.abs() < 13.0);
                return b.o;
            }
            b.etape("La poignée", "Deux moitiés de bois tendre, creusées à la forme de la soie, puis collées.");
            b.met(bois(), |x, y, z| x.abs() < 13.0 && y < 262.5 && z > 0.0 && z < 13.0);
            b.etape("La garde", "La garde arrête la main et équilibre la lame.");
            b.met(if t == 1 { bois() } else { lame(corps, 4_000, 2) }, |x, y, z| y > 262.5 && y < 275.0 && x.hypot(z) < 38.0);
            b.etape("La lame", if t == 1 { "Le corps est de bois ; dans sa rainure, des éclats de pierre collés à la résine font le tranchant." } else { tete(t) });
            let dos = if t == 1 { bois() } else { lame(corps, 8_000, 4) };
            b.met(dos, |x, y, z| y > 275.0 && x - sori(y) <= 0.0 && x - sori(y) > -13.0 && z > 0.0 && z < 13.0);
            let fil = match t { 1 | 4 => fil, 3 => feuille("diamant", 1_200, 4), _ => lame(fil, 4_000, 4) };
            b.met(fil, |x, y, z| y > 275.0 && y < 975.0 && x - sori(y) > 0.0 && x - sori(y) < 13.0 && z > 0.0 && z < 13.0);
            b.o
        }
    }
}
/// Une lance : une hampe d'un metre soixante, un fer en feuille de laurier.
fn lance(id: Id, t: u8, hampe: f64, fer: f64) -> Ouvrage {
    let (corps, fil) = matieres(t);
    let mut b = Bati::neuf(id, 25.0, [3, ((hampe + fer) / 25.0) as usize, 1]);
    b.etape("La hampe", MANCHE).met(bois(), |x, y, _| x.abs() < 13.0 && y < hampe);
    b.etape("Le fer", tete(t));
    let large = move |y: f64| if y > hampe + fer * 0.8 || y < hampe + 25.0 { 13.0 } else { 38.0 };
    b.met(lame(corps, 6_000, 4), move |x, y, _| y > hampe && x.abs() < large(y));
    b.met(lame(fil, 6_000, 4), move |x, y, _| y > hampe + fer * 0.8 && x.abs() < 13.0);
    b.o
}

const TETE: &str = "Couper les plaques sur un patron, les bomber sur un billot creux, puis les river.";
fn armure(id: Id, slot: u8, t: u8) -> Option<Ouvrage> {
    // De quoi elle est faite, et ce qu'on y sertit.
    let (c, serti) = match t {
        0 => (feuille("cuir", 3_000, 0), None),
        1 => (sorte("bambou", bl::BAMBOO as Id).en(taille_ou("Planche", |_, y, _| y < 0.25)), None),
        2 => (feuille("fer", 1_500, 0), None),
        3 => (feuille("or", 1_000, 0), None),
        4 => (feuille("fer", 1_500, 0), Some(it::DIAMOND)),
        5 => (feuille("acier", 1_500, 0), Some(it::TAMAHAGANE)),
        6 => (feuille("cuivre", 1_500, 0), None),
        it::KUSARI_TIER => (feuille("fer", 900, 0), None),
        _ => return None,
    };
    let note = match t {
        0 => "Le cuir se coupe mouillé, se moule sur une forme, et se coud au poinçon.",
        1 => "Des lattes de bambou fendues, cirées, lacées l'une sur l'autre.",
        it::KUSARI_TIER => "Chaque anneau de fil se passe dans quatre autres, puis se rive.",
        _ => TETE,
    };
    let coque = |r: f64, e: f64| r <= 1.0 && r > 1.0 - e;
    let mut b;
    let combien;
    match slot {
        it::HEAD => {
            // Une bombe de vingt-cinq centimetres, un couvre-nuque.
            b = Bati::neuf(id, 25.0, [12, 9, 14]);
            b.etape("Le couvre-nuque", note);
            b.met(c, |x, y, z| y < 100.0 && z < 40.0 && { let r = (x / (150.0 - y * 0.25)).hypot((z - 10.0) / (170.0 - y * 0.25)); r <= 1.0 && r > 0.82 });
            b.etape("La bombe", "");
            b.met(c, |x, y, z| y > 75.0 && { let r = ((x / 128.0).powi(2) + ((y - 90.0) / 130.0).powi(2) + ((z - 15.0) / 140.0).powi(2)).sqrt(); coque(r, 0.2) });
            combien = 5;
        }
        it::BODY => {
            b = Bati::neuf(id, 40.0, [12, 13, 8]);
            b.etape("Le plastron", note);
            let r = |x: f64, z: f64| ((x / 215.0).powi(4) + (z / 155.0).powi(4)).powf(0.25);
            b.met(c, move |x, y, z| y < 480.0 && coque(r(x, z), 0.24) && !(y > 280.0 && y < 440.0 && x.abs() > 170.0 && z.abs() < 80.0));
            b.etape("Les épaules", "");
            b.met(c, move |x, y, z| y > 480.0 && x.abs() > 80.0 && x.abs() < 200.0 && z.abs() < 130.0);
            combien = 8;
        }
        it::LEGS => {
            b = Bati::neuf(id, 40.0, [11, 15, 6]);
            b.etape("Les cuisses", note);
            b.met(c, |x, y, z| y < 480.0 && { let r = ((x.abs() - 110.0) / 95.0).hypot(z / 110.0); r <= 1.08 && r > 0.66 && z > -70.0 });
            b.etape("La ceinture", "");
            b.met(c, |x, y, z| y > 480.0 && { let r = ((x / 215.0).powi(4) + (z / 115.0).powi(4)).powf(0.25); r <= 1.0 && r > 0.66 });
            combien = 7;
        }
        _ => {
            b = Bati::neuf(id, 25.0, [12, 13, 12]);
            b.etape("La semelle", note);
            b.met(c, |x, y, z| y < 25.0 && (x.abs() - 87.0).abs() < 50.0 && z.abs() < 140.0 - ((x.abs() - 87.0) / 50.0).powi(4) * 30.0);
            b.etape("La jambe", "");
            b.met(c, |x, y, z| y > 25.0 && y < 100.0 && { let r = ((x.abs() - 87.0) / 56.0).hypot((z - 10.0) / if z > 10.0 { 130.0 } else { 110.0 }); r <= 1.0 && r > 0.72 && z < 140.0 - (y - 25.0) });
            b.met(c, |x, y, z| y >= 100.0 && { let r = ((x.abs() - 87.0) / 56.0).hypot((z + 50.0) / 62.0); r <= 1.0 && r > 0.55 });
            combien = 4;
        }
    }
    if let Some(s) = serti {
        b.etape("Les ferrures", if s == it::DIAMOND { "Sertir un diamant dans chacune de ces griffes." } else { "Souder à la forge la plaque de tamahagane qui porte le blason." });
        let n = if s == it::DIAMOND { combien } else { 1 };
        // Sur le devant, au milieu, de haut en bas.
        let mut l: Vec<usize> = (0..b.o.cases.len()).filter(|i| b.o.cases[*i] != 0).collect();
        let d = b.o.dims;
        l.sort_by_key(|i| {
            let p = b.o.p(*i);
            let x = (2 * p[0] as i32 + 1 - d[0] as i32).abs();
            let devant = (p[2] + 1..d[2]).all(|z| b.o.cases[b.o.i([p[0], p[1], z])] == 0);
            (!devant, x / 2 % 3, x, (p[1] as i32 - d[1] as i32 / 2).abs() % 3, p[1], p[0])
        });
        let (num, q) = (b.o.numero(piece(s))?, b.q);
        l.truncate(n);
        l.into_iter().for_each(|i| (b.o.cases[i], b.o.quand[i]) = (num, q));
    }
    suivre(&mut b.o);
    Some(b.o)
}
/// Chaque plaque suit la piece : debout sur ses flancs, couchee la ou elle s'etale.
fn suivre(o: &mut Ouvrage) {
    let d = o.dims;
    let plein = |p: [usize; 3], k: usize, s: i32| {
        let v = p[k] as i32 + s;
        let mut q = p;
        q[k] = v.max(0) as usize;
        (0..d[k] as i32).contains(&v) && o.cases[o.i(q)] != 0
    };
    let loin = |p: [usize; 3], k: usize| (p[k] as f64 + 0.5) / d[k] as f64 - 0.5;
    let sens: Vec<(usize, usize, bool)> = (0..o.cases.len()).filter(|i| o.cases[*i] != 0).map(|i| {
        let p = o.p(i);
        let k = (0..3).min_by(|a, b| (plein(p, *a, -1) as u8 + plein(p, *a, 1) as u8).cmp(&(plein(p, *b, -1) as u8 + plein(p, *b, 1) as u8)).then(loin(p, *b).abs().total_cmp(&loin(p, *a).abs()))).unwrap();
        (i, k, loin(p, k) > 0.0)
    }).collect();
    for (i, k, haut) in sens {
        let c = o.corps[o.cases[i] as usize - 1];
        let c = match c.forme {
            Forme::Feuille => Corps { axe: 2 * k as u8, ..c },
            Forme::Massif if !c.entier() => crate::vehicules::plaque(c.en((0, 0)), crate::vehicules::PLANCHE, k, haut),
            _ => continue,
        };
        o.cases[i] = o.numero(c).expect("palette");
    }
    // (Ce qui ne sert plus sort de la palette.)
    let sert: Vec<usize> = (0..o.corps.len()).filter(|k| o.cases.contains(&(*k as u8 + 1))).collect();
    o.cases.iter_mut().filter(|c| **c != 0).for_each(|c| *c = sert.iter().position(|k| *k + 1 == *c as usize).unwrap() as u8 + 1);
    o.corps = sert.into_iter().map(|k| o.corps[k]).collect();
}

/// La taille de ce nom, dans le sens ou elle remplit le mieux ce que dit `f` (dans une case, de 0 a 1).
pub fn taille_ou(nom: &str, f: impl Fn(f64, f64, f64) -> bool) -> (u8, u8) {
    use shared::science::taille as ta;
    let t = ta::TAILLES.iter().position(|t| t.nom == nom).unwrap() as u8;
    let bon = |s: u8| (0..512).filter(|i| { let p = [i % 8, i / 64, i / 8 % 8].map(|v| (v as f64 + 0.5) / 8.0); ta::dedans((t, s), p) == f(p[0], p[1], p[2]) }).count();
    (t, ta::sens(t).into_iter().max_by_key(|s| bon(*s)).unwrap())
}

/// Un four de terre : un dome d'argile sur un socle de pierre, la bouche devant, sa porte et sa prise d'air qui coulissent entre deux
/// rebords, la cheminee dessus et sa cle.
fn four(id: Id) -> Ouvrage {
    let (pierre, terre) = (sorte("granite", craft::ANY_STONE), massif("argile"));
    // Une dalle de pierre qui coulisse d'ouest en est, un doigt de jeu.
    let glisse = Corps { matiere: rang("granite").unwrap(), forme: Forme::Coulisse, mesure: 3_000, axe: 0, taille: (0, 0) };
    let debout = glisse.en(taille_ou("Dalle", |_, _, z| z < 0.5));
    let d = |a: usize, b: usize, v: usize| (a..b).contains(&v);
    // Un rond un peu carre, de ce rayon (en cubes), autour du milieu du four.
    let rond = |r: f64, x: usize, z: usize| ((x as f64 - 3.5).abs().powi(3) + (z as f64 - 3.5).abs().powi(3)).cbrt() < r;
    let mut b = Bati::neuf(id, 125.0, [8, 8, 8]);
    b.etape("Le socle et le cendrier", "De la pierre, à plat sur la terre. La fente du bas laisse entrer l'air ; il monte au milieu des braises. Sans elle, le feu s'étouffe.").case(pierre, |x, y, z| y < 2 && z < 7 && rond(4.4, x, z));
    b.vide(|x, y, z| d(3, 5, x) && (y < 1 && z >= 2 || y == 1 && d(2, 6, z)));
    b.etape("Le foyer", "De l'argile mêlée de paille hachée, montée à la main, deux paumes d'épaisseur. Le premier feu la cuit.").case(terre, |x, y, z| d(2, 6, y) && z < 7 && rond(if y < 5 { 4.4 } else { 4.0 }, x, z));
    b.vide(|x, y, z| d(2, 6, y) && d(2, 6, x) && d(2, 6, z) && (y < 5 || d(3, 5, x) || d(3, 5, z)));
    b.etape("La bouche", "On y passe le bras et la pelle. Le seuil retient les braises.");
    b.vide(|x, y, z| d(3, 5, y) && d(3, 5, x) && z == 6);
    b.etape("Le dôme", "La voûte renvoie la chaleur vers la sole : c'est elle qui dore le pain.").case(terre, |x, y, z| y == 6 && (rond(3.4, x, z) || d(6, 8, x) && d(3, 5, z)));
    b.case(terre, |x, y, z| y == 6 && d(6, 8, x) && d(2, 6, z));
    b.vide(|x, y, z| y == 6 && d(3, 5, x) && d(3, 5, z));
    b.etape("La cheminée", "L'air chaud y monte et tire l'air frais. Un étage de plus tire mieux.").case(terre, |x, y, z| y == 7 && d(2, 8, x) && d(2, 6, z) && !(d(3, 7, x) && d(3, 5, z)));
    // La fente ou passe la cle, couverte.
    b.case(terre.en(taille_ou("Dalle", |_, y, _| y >= 0.5)), |x, y, z| y == 7 && d(5, 7, x) && d(3, 5, z));
    b.etape("La façade", "La porte et la prise d'air se rangent dans l'épaisseur du mur, derrière une feuille de pierre.").case(pierre, |x, y, z| z == 7 && d(2, 8, x) && y < 6 && (d(1, 3, y) || y == 5 || x == 2 || x == 7));
    b.case(pierre.en(taille_ou("Dalle", |_, _, z| z >= 0.5)), |x, y, z| z == 7 && d(5, 7, x) && (y == 0 || d(3, 5, y)));
    b.etape("La porte, la prise d'air et la clé", "Trois dalles qui coulissent. Porte fermée, la chaleur reste ; prise d'air ouverte, le feu s'anime ; clé fermée, le four garde sa chaleur toute une nuit.").case(debout, |x, y, z| z == 7 && d(3, 5, x) && (y == 0 || d(3, 5, y)));
    b.case(glisse.en(taille_ou("Dalle", |_, y, _| y < 0.5)), |x, y, z| y == 7 && d(3, 5, x) && d(3, 5, z));
    b.o
}

/// Ce qui n'avait pas de recette dans la grille : l'acier de tamahagane, les mailles.
pub fn en_plus() -> Vec<Id> {
    let mut l: Vec<Id> = (0..5).map(|k| it::tool_id(k, 4)).collect();
    l.push(it::hoko_id(4));
    l.extend((0..4).map(|s| it::ARMOR_BASE + 20 + s).filter(|id| it::armor(*id).is_some_and(|a| a.1 == 5)));
    l.extend((0..4).map(|s| it::KUSARI_BASE + s));
    l.extend([shared::apport::BROUETTE, shared::apport::CHARRETTE]);
    l
}

/// Des planches de la moitie d'un cube : ou est le plein, dans la case.
fn planche(f: fn(f64, f64, f64) -> bool) -> Corps {
    bois().en(taille_ou("Dalle", f))
}
/// Une roue de bois cerclee de fer : sa jante, quatre rais, son moyeu. `x` : sa tranche ; (`y`, `z`) : son centre ; `r` : son rayon (cubes).
pub fn roue(b: &mut Bati, x: usize, [y0, z0]: [f64; 2], r: f64) {
    let d = move |y: usize, z: usize| (y as f64 + 0.5 - y0).hypot(z as f64 + 0.5 - z0);
    b.case(bois(), move |i, y, z| i == x && (d(y, z) < r - 1.0 && d(y, z) >= r - 2.05 || d(y, z) < r - 1.0 && ((y as f64 + 0.5 - y0).abs() < 0.6 || (z as f64 + 0.5 - z0).abs() < 0.6)));
    // Le cercle suit la roue : couche en haut et en bas, debout devant et derriere.
    let debout = move |y: usize, z: usize| (z as f64 + 0.5 - z0).abs() > (y as f64 + 0.5 - y0).abs();
    b.case(feuille("fer", 4_000, 4), move |i, y, z| i == x && d(y, z) >= r - 1.0 && d(y, z) < r && debout(y, z));
    b.case(feuille("fer", 4_000, 2), move |i, y, z| i == x && d(y, z) >= r - 1.0 && d(y, z) < r && !debout(y, z));
}
/// Un metre cinquante de l'essieu aux poignees, une caisse de cent quatre-vingt-dix litres.
fn brouette(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 50.0, [13, 13, 32]);
    b.etape("La roue", "Des jantes de bois cintrées, un cercle de fer posé rouge : en refroidissant il serre tout, et la roue sonne juste.");
    roue(&mut b, 6, [4.5, 27.5], 4.6);
    b.etape("L'essieu", "Un rond de fer passé dans le moyeu ; la roue tourne dessus, un peu de graisse, et rien ne grince.").case(massif("fer"), |x, y, z| y == 4 && z == 27 && x != 6 && (4..9).contains(&x));
    b.etape("Les longerons", "Deux longues perches de frêne : la roue porte au bout, les mains de l'autre côté. Plus la charge est près de la roue, moins elle pèse aux bras.").case(bois(), |x, y, z| (x == 3 || x == 9) && y == 5 && z < 29);
    b.case(bois(), |x, y, z| (x == 3 || x == 9) && y == 4 && (27..29).contains(&z));
    b.etape("Les pieds", "Deux pieds sous la caisse, à la hauteur de l'essieu : posée, elle ne verse pas.").case(bois(), |x, y, z| (x == 3 || x == 9) && y < 5 && z == 8);
    b.etape("Le fond", "Des planches jointives, clouées en travers des longerons.").case(planche(|_, y, _| y < 0.5), |x, y, z| y == 6 && (2..11).contains(&x) && (8..23).contains(&z));
    b.etape("Les flancs", "Ils s'ouvrent vers le haut ; la charge ne coince pas quand on verse.").case(planche(|x, _, _| x >= 0.5), |x, y, z| x == 1 && (6..12).contains(&y) && (8..23).contains(&z));
    b.case(planche(|x, _, _| x < 0.5), |x, y, z| x == 11 && (6..12).contains(&y) && (8..23).contains(&z));
    b.case(planche(|_, _, z| z >= 0.5), |x, y, z| z == 7 && (6..12).contains(&y) && (1..12).contains(&x));
    b.case(planche(|_, _, z| z < 0.5), |x, y, z| z == 23 && (6..12).contains(&y) && (1..12).contains(&x));
    b.o
}
/// Une caisse d'un metre soixante entre deux roues d'un metre, et des brancards ou l'on se met.
fn charrette(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [12, 13, 28]);
    b.etape("Les roues", "Un mètre de haut : une grande roue passe les ornières où une petite s'arrête. Le cercle de fer se pose rouge et se trempe aussitôt.");
    roue(&mut b, 0, [5.0, 8.0], 5.1);
    roue(&mut b, 11, [5.0, 8.0], 5.1);
    b.etape("L'essieu", "Un carré de fer d'un moyeu à l'autre : c'est lui qui porte la demi-tonne.").case(Corps { matiere: rang("fer").unwrap(), forme: Forme::Fil, mesure: 40_000, axe: 0, taille: (0, 0) }, |x, y, z| y == 4 && z == 7 && (1..11).contains(&x));
    b.etape("Les brancards", "Deux perches d'une seule pièce, sous toute la caisse et jusqu'aux mains.").case(planche(|_, y, _| y < 0.5), |x, y, _| (x == 2 || x == 9) && y == 6);
    b.case(planche(|_, y, _| y < 0.5), |x, y, z| z == 27 && y == 6 && (3..9).contains(&x));
    b.case(planche(|x, _, _| x < 0.5), |x, y, z| (x == 2 || x == 9) && (4..6).contains(&y) && z == 7);
    b.etape("Le plancher", "Des planches de deux doigts, en long : la pelle glisse dessus sans accrocher.").case(planche(|_, y, _| y < 0.5), |x, y, z| y == 7 && (2..10).contains(&x) && z < 16);
    b.etape("Les ridelles", "Des côtés à claire-voie, qui se démontent pour les longues charges.").case(planche(|x, _, _| x >= 0.5), |x, y, z| x == 1 && (y == 7 || y == 8 || y == 11 || y < 12 && y > 6 && z % 5 == 0) && z < 16);
    b.case(planche(|x, _, _| x < 0.5), |x, y, z| x == 10 && (y == 7 || y == 8 || y == 11 || y < 12 && y > 6 && z % 5 == 0) && z < 16);
    b.case(planche(|_, _, z| z < 0.5), |x, y, z| z == 0 && (y == 8 || y == 11) && (2..10).contains(&x));
    b.case(planche(|_, _, z| z >= 0.5), |x, y, z| z == 15 && (y == 8 || y == 11) && (2..10).contains(&x));
    b.o
}

pub fn ouvrage(e: &Entrees, id: Id) -> Option<Ouvrage> {
    if id == shared::apport::BROUETTE {
        return Some(brouette(id));
    }
    if id == shared::apport::CHARRETTE {
        return Some(charrette(id));
    }
    if let Some(o) = crate::vehicules::ouvrage(id).or_else(|| crate::maison::ouvrage(id)) {
        return Some(o);
    }
    if id >= shared::apport::OBJETS {
        return None;
    }
    if let Some((g, t)) = it::tool(id) {
        return Some(outil(id, g, t));
    }
    if let Some(t) = it::hoko(id) {
        return Some(lance(id, t, 1600.0, 250.0));
    }
    if let Some((s, t)) = it::armor(id) {
        return armure(id, s, t);
    }
    // Le bois debite : un tronc donne quatre planches de vingt-cinq centimetres.
    if bl::is_block_item(id) && shared::woods::is_planks(id as bl::B) {
        let tronc = e.devis.get(&id).and_then(|d| d.cells.iter().copied().find(|c| *c != 0)).map(|c| craft::members(c)[0])?;
        let c = Sorte { m: shared::sortes::matiere_de(tronc), n: tronc }.corps();
        let mut b = Bati::neuf(id, 250.0, [4, 1, 4]);
        b.etape("Les planches", "Fendre le tronc au coin, en quartiers, puis en planches ; il en sort quatre, larges de vingt-cinq centimètres.").case(c, |_, _, _| true);
        return Some(b.o);
    }
    match id {
        it::STICK => {
            let mut b = Bati::neuf(id, 25.0, [1, 32, 1]);
            b.etape("Le bâton", "Refendre une planche dans son fil.").case(bois(), |_, _, _| true);
            Some(b.o)
        }
        it::ARROW | it::HOTARU_YA => {
            // Trente grammes : un fut rond de huit millimetres, long comme le bras.
            let mut b = Bati::neuf(id, 8.0, [3, 99, 3]);
            let rond = bois().en(taille_ou("Rondin", |x, _, z| (x - 0.5).powi(2) + (z - 0.5).powi(2) < 0.25));
            let pointe = sorte("silex", it::FLINT).en(taille_ou("Pyramide", |x, y, z| (x - 0.5).abs().max((z - 0.5).abs()) < (1.0 - y) / 2.0));
            b.etape("La hampe", "Une hampe bien droite, aussi longue que le bras.").case(rond, |x, y, z| x == 1 && z == 1 && y < 94);
            b.etape("L'empennage", "Trois demi-plumes, posées de biais : la flèche tourne et vole droit.").case(sorte("plume", it::FEATHER), |x, y, z| (2..12).contains(&y) && (x == 1) != (z == 1) && z != 0);
            b.etape("La pointe", "Débiter la pointe par pression, à la corne.").case(sorte("silex", it::FLINT), |x, y, z| z == 1 && ((95..98).contains(&y) && x == 1 || y == 94));
            b.case(pointe, |x, y, z| z == 1 && x == 1 && y == 98);
            if id == it::HOTARU_YA {
                b.etape("Les grains", "Quatre grammes de cristal pilé, collés à la poix derrière la pointe : ce qu'elle touche luit dix secondes.");
                // (Chaque grain touche le fut : de quel cote il se tient, et ou est son coin plein.)
                for ([cx, cz], [px, pz]) in [([0, 1], [false, true]), ([2, 1], [true, false]), ([1, 0], [true, false]), ([1, 2], [false, true])] {
                    let grain = sorte("gemme", it::EMBER_CRYSTAL).en(taille_ou("Petit cube", |x, y, z| (x < 0.5) == px && y < 0.5 && (z < 0.5) == pz));
                    b.case(grain, move |x, y, z| x == cx && z == cz && (86..94).contains(&y) && y % 2 == 0);
                }
            }
            Some(b.o)
        }
        it::NAGINATA => Some(lance(id, 2, 1400.0, 450.0)),
        _ if id == bl::ANVIL as Id => {
            // Trente kilos de fer plein : quarante-quatre centimetres du talon a la bigorne.
            let mut b = Bati::neuf(id, 20.0, [22, 9, 6]);
            b.etape("Le pied", "Souder à la forge des mises de fer l'une sur l'autre, au blanc.").case(massif("fer"), |x, y, _| y < 2 && (5..17).contains(&x));
            b.etape("Le corps", "Rentrer les flancs au marteau, pour que les coups descendent droit.").case(massif("fer"), |x, y, z| (2..6).contains(&y) && (8..14).contains(&x) && (1..5).contains(&z));
            b.etape("La table", "Dresser le dessus à la lime : une enclume bosselée marque tout ce qu'on y bat.").case(massif("fer"), |x, y, _| y >= 6 && (4..18).contains(&x));
            b.etape("La bigorne", "Étirer la pointe sur laquelle on cintrera les anneaux.").case(massif("fer"), |x, y, z| x < 4 && y >= [8, 7, 7, 6][x] && if x < 2 { (2..4).contains(&z) } else { (1..5).contains(&z) });
            Some(b.o)
        }
        // Trois compartiments dans une auge de chene : l'eau, la saumure, l'huile.
        _ if id == bl::ENCHANT_TABLE as Id => {
            let mut b = Bati::neuf(id, 100.0, [10, 7, 10]);
            let d = |a: usize, b: usize, v: usize| (a..b).contains(&v);
            // Des planches de cinq centimetres : ou est le plein, dans la case.
            let dalle = |f: fn(f64, f64, f64) -> bool| bois().en(taille_ou("Dalle", f));
            b.etape("Le fond", "Des madriers de chêne, jointifs, calfatés à l'étoupe : le bois gonfle, et ne fuit plus.").case(dalle(|_, y, _| y < 0.5), |x, y, z| y == 0 && d(1, 9, x) && d(1, 9, z));
            b.etape("Les flancs", "Des planches de deux doigts, assemblées à queues droites dans quatre montants.").case(bois(), |x, y, z| y > 0 && (x == 1 || x == 8) && (z == 1 || z == 8));
            b.case(dalle(|x, _, _| x < 0.5), |x, y, z| y > 0 && x == 1 && d(2, 8, z));
            b.case(dalle(|x, _, _| x >= 0.5), |x, y, z| y > 0 && x == 8 && d(2, 8, z));
            b.case(dalle(|_, _, z| z < 0.5), |x, y, z| y > 0 && z == 1 && d(2, 8, x));
            b.case(dalle(|_, _, z| z >= 0.5), |x, y, z| y > 0 && z == 8 && d(2, 8, x));
            b.etape("Les deux cloisons", "L'eau trempe vif, la saumure plus vif encore, l'huile en douceur : chacune son compartiment.").case(dalle(|x, _, _| x < 0.5), |x, y, z| d(1, 6, y) && (x == 4 || x == 6) && d(2, 8, z));
            b.etape("Les cercles", "Du feuillard de fer, posé à chaud : il serre en refroidissant.").case(feuille("fer", 3_000, 0), |x, y, z| (y == 1 || y == 5) && (x == 0 || x == 9) && d(1, 9, z));
            b.case(feuille("fer", 3_000, 4), |x, y, z| (y == 1 || y == 5) && (z == 0 || z == 9) && d(1, 9, x));
            Some(b.o)
        }
        _ if id == bl::WIRE as Id => {
            let mut b = Bati::neuf(id, 62.5, [1, 1, 16]);
            // Deux millimetres et demi carres : le fil d'une prise.
            b.etape("Le fil", "Étirer le cuivre à travers des trous de plus en plus fins.").case(Corps { matiere: rang("cuivre")?, forme: Forme::Fil, mesure: 1_780, axe: 4, taille: (0, 0) }, |_, _, _| true);
            Some(b.o)
        }
        _ if id == bl::CRAFT as Id => {
            let mut b = Bati::neuf(id, 250.0, [4, 4, 4]);
            b.etape("Les pieds", "Quatre pieds, plantés dans des mortaises.").case(bois(), |x, y, z| y < 3 && (x == 0 || x == 3) && (z == 0 || z == 3));
            b.etape("Le plateau", "Un plateau épais : tout ce que l'on fera dessus sera d'équerre s'il l'est.").case(bois(), |_, y, _| y == 3);
            Some(b.o)
        }
        _ if id == bl::FURNACE as Id => Some(four(id)),
        // Un gril de brique : un bac a braise, sa prise d'air, sa grille.
        _ if id == bl::SMOKER as Id => {
            let mut b = Bati::neuf(id, 125.0, [8, 5, 8]);
            let dans = |a: usize, b: usize, v: usize| (a..b).contains(&v);
            b.etape("Le bac", "De la brique, montée à joints croisés : elle garde la chaleur, et les braises prennent leur air par le dessus.").case(massif("brique"), |x, y, z| y < 4 && dans(1, 7, x) && dans(1, 7, z));
            b.vide(|x, y, z| y > 0 && dans(2, 6, x) && dans(2, 6, z));
            b.etape("La grille", "Des barreaux de fer, à une main des braises : plus près, tout noircit.").case(Corps { matiere: rang("fer")?, forme: Forme::Fil, mesure: 8_000, axe: 0, taille: (0, 0) }, |x, y, z| y == 4 && dans(1, 7, x) && dans(2, 6, z));
            Some(b.o)
        }
        it::FISHING_ROD => {
            let mut b = Bati::neuf(id, 25.0, [4, 72, 1]);
            b.etape("La canne", "Un bois souple et sans nœud, plus fin vers la pointe.").case(bois(), |x, y, _| x == 0 && y < 71 || x == 1 && y == 71);
            b.etape("La ligne", "De la corde de chanvre, fine, et un hameçon forgé d'un bout de fil de fer.").case(Corps { matiere: rang("corde")?, forme: Forme::Fil, mesure: 1_500, axe: 2, taille: (0, 0) }, |x, y, _| x == 2 && y > 30);
            b.case(Corps { matiere: rang("fer")?, forme: Forme::Fil, mesure: 1_500, axe: 2, taille: (0, 0) }, |x, y, _| x == 2 && y == 30);
            Some(b.o)
        }
        _ if id == bl::TORCH as Id => {
            let mut b = Bati::neuf(id, 62.5, [3, 10, 3]);
            b.etape("Le manche", "Une branche verte brûle moins vite que ce qu'elle porte.").case(bois(), |x, y, z| x == 1 && z == 1 && y < 8);
            b.etape("Le feu", "Le charbon se lie dans une cage de bois fendu.").case(sorte("charbon", craft::ANY_COAL), |x, y, z| (8..10).contains(&y) && x == 1 && z == 1);
            b.case(bois(), |x, y, z| y == 8 && (x == 1) != (z == 1));
            Some(b.o)
        }
        _ if id == bl::LEVER as Id => {
            let mut b = Bati::neuf(id, 31.5, [4, 12, 6]);
            b.etape("Le socle", "Une pierre assez lourde pour ne pas suivre la main.").case(sorte("granite", craft::ANY_STONE), |x, y, z| y < 2 && !(y == 1 && (1..3).contains(&x) && (2..4).contains(&z)));
            b.etape("Le bras", "Le bras pivote sur une cheville de bois.").case(bois(), |x, y, z| y >= 1 && x == 1 && z == 1 + y / 4);
            Some(b.o)
        }
        _ => None,
    }
}

/// Distingue un objet de son sosie : une encoche de plus en haut.
pub fn marquer(o: &mut Ouvrage, k: usize) {
    let mut l: Vec<usize> = (0..o.cases.len()).filter(|i| o.cases[*i] != 0).collect();
    l.sort_by_key(|i| { let p = o.p(*i); (std::cmp::Reverse(p[1]), std::cmp::Reverse(p[2]), p[0]) });
    if l.len() > 6 {
        o.cases[l[k * 2 % l.len()]] = 0;
    }
}

/// Des planches d'images : chaque schema vu de trois quarts, avec les couleurs de ses ingredients.
/// Ce que montre une planche d'images : un ouvrage, sans limite de taille.
struct Grain {
    dims: [usize; 3],
    cases: Vec<u8>,
}
impl Grain {
    fn i(&self, p: [usize; 3]) -> usize {
        p[0] + self.dims[0] * (p[2] + self.dims[2] * p[1])
    }
}
/// Le meme, chaque case en `k` sur `k` sur `k` : une planche y est mince, un poteau y est un poteau.
fn affiner(o: &Ouvrage, k: usize) -> Grain {
    let d = o.dims.map(|x| x * k);
    let mut f = Grain { dims: d, cases: vec![0; d.iter().product()] };
    for i in 0..f.cases.len() {
        let p = [i % d[0], i / (d[0] * d[2]), i / d[0] % d[2]];
        let n = o.cases[o.i(p.map(|x| x / k))];
        if n == 0 {
            continue;
        }
        let c = o.corps[n as usize - 1];
        let q = p.map(|x| (x % k) as f64 / k as f64 + 0.5 / k as f64);
        let axe = c.axe as usize / 2 % 3;
        let dedans = k == 1 || match c.forme {
            Forme::Feuille => (q[axe] - 0.5).abs() < 0.75 / k as f64 && q[axe] < 0.5,
            Forme::Fil => (0..3).filter(|a| *a != axe).all(|a| (q[a] - 0.5).abs() < 0.13),
            _ => shared::science::taille::dedans(c.taille, q),
        };
        if dedans {
            f.cases[i] = n;
        }
    }
    f
}

pub fn planches(e: &Entrees, l: &[(Id, Ouvrage)], dir: &str) {
    // Quelques-uns seulement : de pres, chaque case a sa forme.
    let (t, c, r) = if l.len() <= 24 { (480, 4, 2) } else { (128, 12, 8) };
    #[allow(non_snake_case)]
    let (T, C, R): (usize, usize, usize) = (t, c, r);
    for (page, lot) in l.chunks(C * R).enumerate() {
        let (w, h) = (C * T, R * T);
        let mut img = vec![236u8; w * h * 3];
        for (k, (_, o)) in lot.iter().enumerate() {
            let col: Vec<Col> = o.corps.iter().map(|c| if c.sorte() != 0 { e.couleur(c.sorte()) } else { c.m().couleur.map(|x| x as f32) }).collect();
            let fin = l.len() <= 24;
            let o = affiner(o, if fin { 8 } else { 1 });
            let d = o.dims;
            // L'axe z vient vers nous, a gauche ; x va a droite.
            let ech = ((T as f32 - 8.0) / ((d[0] + d[2]) as f32 * 0.866).max((d[0] + d[2]) as f32 * 0.5 + d[1] as f32)).min(14.0);
            let (ox, oy) = ((k % C * T) as f32 + T as f32 / 2.0 - (d[0] as f32 - d[2] as f32) * 0.433 * ech * 1.0, (k / C * T) as f32 + T as f32 / 2.0 + ((d[0] + d[2]) as f32 * -0.25 + d[1] as f32 * 0.5) * ech);
            for y in 0..d[1] {
                for s in 0..d[0] + d[2] - 1 {
                    for x in 0..d[0] {
                        let Some(z) = s.checked_sub(x).filter(|z| *z < d[2]) else { continue };
                        let n = o.cases[o.i([x, y, z])];
                        if n == 0 {
                            continue;
                        }
                        let c = col[n as usize - 1];
                        let (cx, cy) = (ox + (x as f32 - z as f32) * 0.866 * ech, oy + (x + z) as f32 * 0.5 * ech - y as f32 * ech);
                        let r = ech.ceil() as i32 + 1;
                        for py in -r..=r {
                            for px in -r..=r {
                                let (fx, fy) = (px as f32, py as f32);
                                let u = fx / 0.866 / ech;
                                // Le dessus, puis les deux flancs.
                                let (a, b) = ((fy / ech * 2.0 + u) / 2.0 + 0.5, (fy / ech * 2.0 - u) / 2.0 + 0.5);
                                let ton = if (0.0..1.0).contains(&a) && (0.0..1.0).contains(&b) { 1.08 }
                                    else if (-1.0..0.0).contains(&u) && { let v = fy / ech - (0.5 + u * 0.5); (0.0..1.0).contains(&v) } { 0.86 }
                                    else if (0.0..1.0).contains(&u) && { let v = fy / ech - (0.5 - u * 0.5); (0.0..1.0).contains(&v) } { 0.68 } else { continue };
                                let (qx, qy) = ((cx + fx) as i32, (cy + fy) as i32);
                                if qx >= 0 && qy >= 0 && (qx as usize) < w && (qy as usize) < h {
                                    let i = (qy as usize * w + qx as usize) * 3;
                                    (0..3).for_each(|k| img[i + k] = (c[k] * ton).clamp(0.0, 255.0) as u8);
                                }
                            }
                        }
                    }
                }
            }
        }
        let mut f = format!("P6\n{w} {h}\n255\n").into_bytes();
        f.extend(img);
        std::fs::write(format!("{dir}/p{page:02}.ppm"), f).unwrap();
    }
}

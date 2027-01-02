//! Ce qui porte les gens, bati comme on le batit : des barques de planches, un canoe d'ecorce, un chariot bache, une nacelle d'osier,
//! des patins et des traineaux. Chacun a la taille de son modele dans le monde (`models`, `vehicules_usa`, `vehicules_suisse`).
use crate::auteurs::{bois, feuille, massif, piece, roue, sorte, taille_ou, Bati};
use shared::apport as ap;
use shared::blocks as bl;
use shared::items::{self as it, Id};
use shared::science::matieres::rang;
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::{Corps, Forme};
use shared::woods::{self, Essence};

pub const PLANCHE: (&str, f64) = ("Planche", 0.25);
pub const FINE: (&str, f64) = ("Planche fine", 0.125);

/// Une plaque contre une face de sa case : mince selon cet axe, en bas ou en haut de lui.
pub fn plaque(c: Corps, (nom, e): (&str, f64), axe: usize, haut: bool) -> Corps {
    c.en(taille_ou(nom, |x, y, z| if haut { [x, y, z][axe] >= 1.0 - e } else { [x, y, z][axe] < e }))
}
/// Une piece longue, couchee selon cet axe au milieu de sa case : une barre, un poteau, un rond, un tube.
pub fn long(c: Corps, nom: &str, axe: usize) -> Corps {
    let e = match nom { "Barre" => 0.125, "Poteau" => 0.25, _ => 0.5 };
    c.en(taille_ou(nom, |x, y, z| {
        let d: Vec<f64> = (0..3).filter(|k| *k != axe).map(|k| ([x, y, z][k] - 0.5).abs()).collect();
        match nom {
            "Rond" => d[0].hypot(d[1]) < 0.25,
            "Tube" => (0.25..0.5).contains(&d[0].hypot(d[1])),
            "Rondin" => d[0].hypot(d[1]) < 0.5,
            _ => d[0].max(d[1]) < e,
        }
    }))
}
/// Une joue en biais : la case est pleine du cote ou `f` le dit.
fn biais(c: Corps, f: impl Fn(f64, f64, f64) -> bool) -> Corps {
    c.en(taille_ou("Pente", f))
}
pub fn fil(m: &str, um: u16, axe: u8) -> Corps {
    Corps { matiere: rang(m).unwrap(), forme: Forme::Fil, mesure: um, axe, taille: (0, 0) }
}
fn planches(e: Essence) -> Corps {
    let p = woods::planks(e) as Id;
    shared::sortes::Sorte { m: shared::sortes::matiere_de(p), n: p }.corps()
}
pub fn dans(a: usize, b: usize, v: usize) -> bool {
    (a..b).contains(&v)
}

/// Une malle de planches, posee la.
fn malle(b: &mut Bati, [x0, y0, z0]: [usize; 3], [l, h, p]: [usize; 3]) {
    b.etape("La malle", "Une caisse à part, calée entre deux bancs : elle ne glisse pas quand on tire sur les rames.");
    // Chaque planche est du cote du dedans : elles se touchent aux coins. Les flancs, puis les bouts, puis le fond entre eux ; le couvercle dessus.
    let (gauche, droite, arriere, avant) = (plaque(bois(), PLANCHE, 0, true), plaque(bois(), PLANCHE, 0, false), plaque(bois(), PLANCHE, 2, true), plaque(bois(), PLANCHE, 2, false));
    let (x1, z1, y1) = (x0 + l - 1, z0 + p - 1, y0 + h - 1);
    b.case(gauche, move |x, y, z| x == x0 && dans(y0, y1, y) && dans(z0, z1 + 1, z)).case(droite, move |x, y, z| x == x1 && dans(y0, y1, y) && dans(z0, z1 + 1, z));
    b.case(arriere, move |x, y, z| z == z0 && dans(y0, y1, y) && dans(x0 + 1, x1, x)).case(avant, move |x, y, z| z == z1 && dans(y0, y1, y) && dans(x0 + 1, x1, x));
    b.case(plaque(bois(), PLANCHE, 1, false), move |x, y, z| dans(x0, x1 + 1, x) && dans(z0, z1 + 1, z) && (y == y1 || y == y0 && dans(x0 + 1, x1, x) && dans(z0 + 1, z1, z)));
}

/// Une barque a fond plat : deux metres trente de la poupe a l'etrave, un metre trente de large, des planches de trois centimetres.
fn barque(id: Id, e: Essence, avec_malle: bool) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [15, 9, 23]);
    let bois = planches(e);
    // La demi-largeur : pleine jusqu'a l'epaule, puis la proue se ferme.
    let w = |z: usize| if z < 17 { 6 } else { 22 - z };
    let au = |x: usize| x.abs_diff(7);
    b.etape("Le fond", "Des planches jointives, clouées en travers de deux lattes, puis calfatées à l'étoupe : le bois gonfle dans l'eau, et le joint se ferme tout seul.")
        .case(plaque(bois, PLANCHE, 1, false), |x, y, z| y == 0 && dans(1, 22, z) && au(x) < w(z).max(1));
    // (Chaque planche est du cote du dedans de sa case : elles se touchent aux coins.)
    b.etape("Les flancs", "Trois bordages par côté, courbés à la vapeur et cloués au fond.")
        .case(plaque(bois, PLANCHE, 0, true), |x, y, z| x == 1 && y < 6 && z < 17)
        .case(plaque(bois, PLANCHE, 0, false), |x, y, z| x == 13 && y < 6 && z < 17);
    b.etape("Le tableau", "La planche qui ferme l'arrière : elle tient les deux flancs à leur écart.").case(plaque(bois, PLANCHE, 2, true), |x, y, z| z == 0 && y < 6 && dans(2, 13, x));
    // La proue monte d'une planche, puis de deux.
    let haut = |z: usize| if z < 19 { 6 } else if z < 21 { 7 } else { 8 };
    b.etape("La proue", "Les bordages se rejoignent sur l'étrave, une pièce d'un seul tenant : c'est elle qui fend l'eau.")
        .case(biais(bois, |x, _, z| x + z < 1.0), |x, y, z| dans(17, 22, z) && x > 7 && au(x) == w(z) && dans(0, haut(z), y))
        .case(biais(bois, |x, _, z| (1.0 - x) + z < 1.0), |x, y, z| dans(17, 22, z) && x < 7 && au(x) == w(z) && dans(0, haut(z), y))
        .case(long(bois, "Poteau", 1), |x, y, z| z == 22 && x == 7 && y < 9)
        .case(long(bois, "Poteau", 1), |x, y, z| z == 21 && x == 7 && dans(1, 8, y));
    b.etape("Les bancs", "Trois bancs d'un bord à l'autre : on s'y assied, et ils empêchent les flancs de se refermer.")
        .case(plaque(bois, PLANCHE, 1, true), |x, y, z| y == 3 && dans(2, 13, x) && (z == 4 || z == 5 || z == 10 || z == 11 || z == 16));
    b.etape("Le plat-bord", "Une lisse tout le long des flancs, où l'on pose la main et les rames.").case(plaque(bois, PLANCHE, 1, false), |x, y, z| y == 6 && (x == 1 || x == 13) && z < 17);
    b.etape("Les rames", "Deux mètres de bois droit, la pale amincie au rabot ; couchées sur le plat-bord.")
        .case(long(bois, "Barre", 2), |x, y, z| y == 6 && (x == 0 || x == 14) && dans(4, 17, z))
        .case(plaque(bois, PLANCHE, 0, true), |x, y, z| x == 0 && dans(5, 7, y) && z < 4)
        .case(plaque(bois, PLANCHE, 0, false), |x, y, z| x == 14 && dans(5, 7, y) && z < 4);
    if avec_malle {
        malle(&mut b, [4, 1, 6], [7, 4, 4]);
    }
    b.o
}

/// Un chariot daihachi : une caisse d'un metre entre deux roues cerclees, deux brancards devant. Ce qu'il porte se pose dedans.
fn daihachi(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [12, 15, 17]);
    b.etape("Les roues", "Une jante de bois dans un cercle de fer posé rouge : en refroidissant, il la serre, et la roue sonne juste.");
    roue(&mut b, 0, [2.5, 6.5], 2.6);
    roue(&mut b, 11, [2.5, 6.5], 2.6);
    b.etape("L'essieu", "Un rond de fer de trois centimètres, d'un moyeu à l'autre ; un peu de suif, et il ne grince plus.").case(fil("fer", 30_000, 0), |x, y, z| y == 2 && z == 6 && dans(1, 11, x));
    b.etape("Le fond", "Des planches en long, clouées sur deux traverses.").case(plaque(bois(), PLANCHE, 1, false), |x, y, z| y == 3 && dans(1, 11, x) && z < 13);
    b.etape("Les côtés", "Hauts de quarante centimètres, assemblés aux quatre coins.")
        .case(plaque(bois(), PLANCHE, 0, true), |x, y, z| x == 1 && dans(4, 8, y) && z < 13).case(plaque(bois(), PLANCHE, 0, false), |x, y, z| x == 10 && dans(4, 8, y) && z < 13)
        .case(plaque(bois(), PLANCHE, 2, false), |x, y, z| z == 0 && dans(4, 8, y) && dans(2, 10, x)).case(plaque(bois(), PLANCHE, 2, true), |x, y, z| z == 12 && dans(4, 8, y) && dans(2, 10, x));
    b.etape("Le cerclage", "Une bande de fer sur le bord : c'est lui qui prend les coups.").case(feuille("fer", 1_500, 2), |x, y, z| y == 8 && dans(1, 11, x) && z < 13 && (x == 1 || x == 10 || z == 0 || z == 12));
    b.etape("Les brancards", "Deux perches et une barre : on s'y met pour tirer, ou l'on y attelle le chariot suivant.")
        .case(long(bois(), "Poteau", 2), |x, y, z| y == 3 && (x == 3 || x == 8) && z >= 13).case(long(bois(), "Poteau", 0), |x, y, z| y == 3 && dans(4, 8, x) && z == 16);
    match id {
        it::CHEST_CART => malle(&mut b, [3, 4, 3], [6, 6, 7]),
        it::HOPPER_CART => {
            b.etape("L'entonnoir", "De la tôle pliée à quarante-cinq degrés : ce qui tombe dedans glisse jusqu'au fond, sans un geste.");
            for (r, y0) in [(0usize, 7usize), (1, 6), (2, 5)] {
                let (x0, x1, z0, z1) = (2 + r, 9 - r, 2 + r, 10 - r);
                let tole = |axe| feuille("fer", 2_000, axe);
                b.case(tole(0), move |x, y, z| y == y0 && (x == x0 || x == x1) && dans(z0, z1 + 1, z)).case(tole(4), move |x, y, z| y == y0 && (z == z0 || z == z1) && dans(x0 + 1, x1, x));
            }
        }
        it::TNT_CART => {
            b.etape("Les charges", "La poudre au fond des tubes, bien tassée : au moindre choc trop fort, tout part.").case(sorte("propergol", it::SPORE).en(taille_ou("Dalle", |_, y, _| y < 0.5)), |x, y, z| y == 4 && dans(3, 9, x) && x % 2 == 1 && z % 2 == 1 && dans(2, 11, z));
            b.etape("Les mortiers", "Du papier roulé et collé sur un mandrin, épais d'un doigt.").case(sorte("papier", it::WASHI).en(taille_ou("Tube", |x, _, z| (0.25..0.5).contains(&(x - 0.5).hypot(z - 0.5)))), |x, y, z| dans(5, 8, y) && dans(3, 9, x) && x % 2 == 1 && z % 2 == 1 && dans(2, 11, z));
        }
        it::FURNACE_CART => {
            let r = |x: usize, y: usize| (x as f64 - 5.5).hypot(y as f64 - 7.0);
            b.etape("La chaudière", "De la tôle de cinq millimètres, roulée et rivée : l'eau autour, le feu au milieu.")
                .case(feuille("fer", 5_000, 0), move |x, y, z| (2.1..3.1).contains(&r(x, y)) && dans(3, 11, z) && (x as f64 - 5.5).abs() >= (y as f64 - 7.0).abs())
                .case(feuille("fer", 5_000, 2), move |x, y, z| (2.1..3.1).contains(&r(x, y)) && dans(3, 11, z) && (x as f64 - 5.5).abs() < (y as f64 - 7.0).abs())
                .case(feuille("fer", 5_000, 4), move |x, y, z| r(x, y) < 2.1 && (z == 3 || z == 10));
            b.etape("La cheminée", "Un mètre de tirage : sans elle, le feu s'étouffe dans son tube.").case(long(massif("fer"), "Tube", 1), |x, y, z| x == 5 && z == 9 && dans(10, 15, y));
            b.etape("Le charbon", "Une dizaine de kilos sur le plancher, à portée de pelle.").case(sorte("charbon", shared::craft::ANY_COAL).en(taille_ou("Dalle", |_, y, _| y < 0.5)), |x, y, z| y == 4 && dans(3, 9, x) && dans(1, 3, z));
        }
        _ => {}
    }
    b.o
}

/// Un radeau de douze tiges de bambou, liees sur trois traverses : chaque noeud ferme une chambre d'air.
fn radeau(id: Id, avec_malle: bool) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [14, 8, 19]);
    let tige = sorte("bambou", bl::BAMBOO as Id);
    b.etape("Les tiges", "Douze tiges coupées sous un nœud : chaque nœud est une cloison, et chaque chambre porte sa part d'eau.")
        .case(long(tige, "Tube", 2), |x, y, z| y == 0 && dans(1, 13, x) && (x % 3 == 1 || dans(1, 18, z)));
    b.etape("Les traverses", "Trois tiges en travers : sans elles, la première vague ouvre le radeau.").case(long(tige, "Tube", 0), |x, y, z| y == 1 && dans(1, 13, x) && (z == 3 || z == 9 || z == 15));
    b.etape("Les ligatures", "De la corde de chanvre, trempée avant de serrer : en séchant, elle se tend.").case(fil("corde", 12_000, 0), |x, y, z| y == 2 && dans(1, 13, x) && (z == 3 || z == 15 || z == 9 && !avec_malle));
    b.etape("Les perches", "Deux perches plates : on pousse sur le fond, on pagaie au large.")
        .case(long(tige, "Barre", 2), |x, y, z| y == 1 && (x == 0 || x == 13) && dans(3, 19, z))
        .case(plaque(tige, PLANCHE, 0, true), |x, y, z| x == 0 && y < 3 && z < 3 || x == 0 && y == 1 && z == 3)
        .case(plaque(tige, PLANCHE, 0, false), |x, y, z| x == 13 && y < 3 && z < 3 || x == 13 && y == 1 && z == 3);
    if avec_malle {
        malle(&mut b, [4, 2, 7], [6, 5, 4]);
    }
    b.o
}

/// Un canoe de deux metres quatre-vingt-dix, cousu de l'ecorce de quelques bouleaux : une vingtaine de kilos, que l'on porte sur ses epaules.
fn canoe(id: Id, laque: bool) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [13, 9, 31]);
    let (ecorce, cedre) = (sorte("papier", ap::ECORCE_BOULEAU), massif("pin"));
    let (au, du) = (|x: usize| x.abs_diff(6), |z: usize| z.abs_diff(15));
    let w = |z: usize| match du(z) { 0..=8 => 4, 9 | 10 => 3, 11 | 12 => 2, 13 => 1, _ => 0 };
    let haut = |z: usize| match du(z) { 0..=10 => 5, 11 | 12 => 6, 13 => 7, _ => 8 };
    b.etape("Le fond", "L'écorce se lève au printemps, quand la sève la décolle ; la face claire va au-dedans.").case(plaque(ecorce, FINE, 1, true), |x, y, z| y == 0 && du(z) < 14 && au(x) <= w(z));
    // (Les flancs posent sur le bord du fond ; la ou la coque se resserre, un pan en travers joint l'un a l'autre.)
    b.etape("Les flancs", "On relève les bords entre des piquets plantés en terre, et l'on garde la forme avec des pierres.")
        .case(plaque(ecorce, FINE, 0, false), |x, y, z| x + 4 == 6 && du(z) <= 8 && dans(1, 5, y))
        .case(plaque(ecorce, FINE, 0, true), |x, y, z| x == 10 && du(z) <= 8 && dans(1, 5, y));
    b.etape("La pince", "Aux deux bouts, les flancs se rejoignent et se cousent à la racine d'épinette fendue, puis la couture se bouche à la résine.")
        .case(plaque(ecorce, FINE, 0, false), |x, y, z| x < 6 && dans(9, 14, du(z)) && au(x) == w(z) && dans(1, haut(z), y))
        .case(plaque(ecorce, FINE, 0, true), |x, y, z| x > 6 && dans(9, 14, du(z)) && au(x) == w(z) && dans(1, haut(z), y))
        .case(plaque(ecorce, FINE, 2, true), |x, y, z| z < 7 && au(x) > w(z) && au(x) <= w(z + 1) && dans(1, haut(z + 1), y))
        .case(plaque(ecorce, FINE, 2, false), |x, y, z| z > 23 && au(x) > w(z) && au(x) <= w(z - 1) && dans(1, haut(z - 1), y))
        .case(plaque(cedre, PLANCHE, 2, true), |x, y, z| x == 6 && z == 1 && y < 8).case(plaque(cedre, PLANCHE, 2, false), |x, y, z| x == 6 && z == 29 && y < 8);
    b.etape("Les membrures", "Des lattes de cèdre fendues, pliées à l'eau bouillante et glissées sous les plats-bords : elles tendent l'écorce comme la peau d'un tambour.")
        .case(long(cedre, "Barre", 0), |x, y, z| y == 1 && du(z) < 12 && z % 3 == 0 && au(x) < w(z));
    b.etape("Les plats-bords", "Deux lattes de cèdre de chaque côté, liées à travers l'écorce.")
        .case(long(cedre, "Barre", 2), |x, y, z| y == 5 && du(z) <= 10 && au(x) == w(z));
    b.etape("Les barrots", "Trois traverses : elles ouvrent la coque, et celle du milieu repose sur les épaules quand on portage.")
        .case(plaque(cedre, PLANCHE, 1, false), |x, y, z| y == 5 && (z == 8 || z == 15 || z == 22) && au(x) < 4);
    b.etape("La pagaie", "Taillée dans une seule planche, la pale large comme deux mains.")
        .case(long(cedre, "Barre", 2), |x, y, z| x == 7 && y == 6 && dans(8, 20, z))
        .case(plaque(cedre, FINE, 1, false), |x, y, z| dans(6, 9, x) && y == 6 && dans(20, 24, z));
    if laque {
        let urushi = sorte("laque", bl::URUSHI_KAI as Id);
        b.etape("La laque", "De l'urushi au-dehors, sur chaque couture : il durcit à l'air humide, et ni l'eau ni le sel n'y mordent plus.")
            .case(plaque(urushi, FINE, 0, true), |x, y, z| x == 1 && du(z) <= 8 && (y == 4 || z % 4 == 3 && dans(1, 5, y)))
            .case(plaque(urushi, FINE, 0, false), |x, y, z| x == 11 && du(z) <= 8 && (y == 4 || z % 4 == 3 && dans(1, 5, y)));
    }
    b.o
}

/// Un chariot bache : une caisse de deux metres soixante-quinze, quatre roues d'un metre vingt-cinq, une bache sur ses arceaux.
fn chariot(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 250.0, [8, 10, 16]);
    let chene = massif("chene");
    b.etape("Les roues", "Un mètre vingt-cinq, quatre rais de chêne dans un moyeu d'orme : une grande roue passe l'ornière où une petite s'arrête.");
    for z0 in [3usize, 9] {
        for x0 in [0usize, 7] {
            let (dy, dz) = (|y: usize| y.abs_diff(2), move |z: usize| z.abs_diff(z0));
            b.case(long(chene, "Poteau", 2), move |x, y, z| x == x0 && dy(y) == 2 && dz(z) < 2).case(long(chene, "Poteau", 1), move |x, y, z| x == x0 && dz(z) == 2 && dy(y) < 2);
            // Les quatre coins de la jante, tailles en biais.
            for (haut, loin) in [(false, false), (false, true), (true, false), (true, true)] {
                let coin = biais(chene, |_, y, z| (if haut { y } else { 1.0 - y }) + (if loin { z } else { 1.0 - z }) < 1.0);
                b.case(coin, move |x, y, z| x == x0 && y == (if haut { 4 } else { 0 }) && z == (if loin { z0 + 2 } else { z0 - 2 }));
            }
            b.case(long(chene, "Barre", 1), move |x, y, z| x == x0 && dz(z) == 0 && dy(y) == 1).case(long(chene, "Barre", 2), move |x, y, z| x == x0 && dy(y) == 0 && dz(z) == 1);
            b.case(long(chene, "Poteau", 0), move |x, y, z| x == x0 && y == 2 && z == z0);
        }
    }
    b.etape("Les essieux", "Deux ronds de fer de cinq centimètres, graissés au suif.").case(fil("fer", 50_000, 0), |x, y, z| dans(1, 7, x) && y == 2 && (z == 3 || z == 9));
    b.etape("Le fond", "Des planches serrées et goudronnées : au gué, la caisse flotte.").case(plaque(bois(), PLANCHE, 1, false), |x, y, z| y == 3 && dans(1, 7, x) && dans(1, 12, z));
    b.etape("Les ridelles", "Un demi-mètre de haut, relevées aux deux bouts : la charge ne glisse ni dans les montées, ni dans les descentes.")
        .case(plaque(bois(), PLANCHE, 0, false), |x, y, z| x == 1 && y == 4 && dans(1, 12, z))
        .case(plaque(bois(), PLANCHE, 0, true), |x, y, z| x == 6 && y == 4 && dans(1, 12, z))
        .case(plaque(bois(), PLANCHE, 2, false), |x, y, z| z == 1 && y == 4 && dans(2, 6, x))
        .case(plaque(bois(), PLANCHE, 2, true), |x, y, z| z == 11 && y == 4 && dans(2, 6, x));
    b.etape("Les arceaux", "Trois cercles de hickory, pliés à la vapeur, passés dans des étriers sur les ridelles.");
    for z0 in [1usize, 11] {
        b.case(long(chene, "Barre", 1), move |x, y, z| z == z0 && (x == 1 || x == 6) && dans(5, 8, y)).case(long(chene, "Barre", 0), move |x, y, z| z == z0 && dans(2, 6, x) && y == 8);
    }
    b.case(long(chene, "Barre", 1), |x, y, z| z == 6 && (x == 2 || x == 5) && dans(4, 7, y)).case(long(chene, "Barre", 0), |x, y, z| z == 6 && dans(2, 6, x) && y == 7);
    b.etape("La bâche", "De la toile de coton huilée à l'huile de lin, lacée sous les ridelles et froncée aux deux bouts.");
    b.case(feuille("coton", 1_000, 0), |x, y, z| (x == 1 || x == 6) && dans(5, 8, y) && dans(2, 11, z));
    b.case(feuille("coton", 1_000, 2), |x, y, z| y == 8 && dans(2, 6, x) && dans(2, 11, z));
    b.etape("Le timon", "Une perche d'un mètre vingt-cinq devant l'essieu : les bêtes tirent dessus, et elle guide le train avant.")
        .case(long(chene, "Poteau", 2), |x, y, z| x == 3 && y == 2 && dans(10, 16, z))
        .case(long(chene, "Barre", 0), |x, y, z| dans(1, 7, x) && x != 3 && y == 2 && z == 14)
        .case(fil("fer", 30_000, 0), |x, y, z| x == 4 && y == 2 && z == 15);
    b.etape("Le banc", "Une planche en travers, devant ; le tonneau d'eau, derrière.")
        .case(plaque(bois(), PLANCHE, 1, false), |x, y, z| y == 5 && dans(2, 6, x) && z == 10)
        .case(long(chene, "Tube", 1), |x, y, z| x == 3 && z == 0 && dans(3, 5, y));
    b.o
}

/// La montgolfiere, comme on la transporte : sa nacelle d'osier, et l'enveloppe pliee dedans.
fn montgolfiere(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 125.0, [10, 16, 9]);
    let osier = sorte("bambou", bl::BAMBOO as Id);
    let (bord, pied) = (|x: usize, z: usize| x == 0 || x == 9 || z == 0 || z == 8, |x: usize, z: usize| (x == 1 || x == 8) && (z == 1 || z == 7));
    b.etape("Le plancher", "Des planches, et deux patins dessous : la nacelle se pose, et parfois se traîne.").case(plaque(bois(), PLANCHE, 1, false), |_, y, _| y == 0);
    b.etape("La nacelle", "De l'osier tressé sur des montants : il plie quand la nacelle touche terre, là où du bois casserait.")
        .case(plaque(osier, FINE, 0, true), |x, y, _| x == 0 && dans(1, 8, y)).case(plaque(osier, FINE, 0, false), |x, y, _| x == 9 && dans(1, 8, y))
        .case(plaque(osier, FINE, 2, true), |x, y, z| z == 0 && dans(1, 8, y) && dans(1, 9, x)).case(plaque(osier, FINE, 2, false), |x, y, z| z == 8 && dans(1, 8, y) && dans(1, 9, x));
    b.etape("Les montants", "Quatre tiges : elles portent le brûleur au-dessus des têtes.").case(long(osier, "Barre", 1), |x, y, z| dans(1, 15, y) && pied(x, z));
    b.etape("Le rebord", "Du cuir cousu sur l'osier : c'est là que l'on se tient à l'atterrissage.").case(feuille("cuir", 4_000, 2), |x, y, z| y == 8 && bord(x, z));
    b.etape("L'enveloppe", "Des fuseaux de toile doublés de papier, cousus bord à bord, pliés en accordéon au fond de la nacelle. L'air chaud la déplie et la lève.")
        .case(sorte("coton", ap::COTON_FIL), |x, y, z| y == 1 && dans(1, 9, x) && dans(2, 7, z))
        .case(sorte("papier", it::WASHI), |x, y, z| y == 2 && dans(3, 7, x) && dans(3, 6, z));
    b.etape("Les suspentes", "Des cordes de chanvre, de la nacelle à l'enveloppe : chacune porte sa part.").case(fil("corde", 12_000, 0), |x, y, z| y == 15 && dans(1, 9, x) && (z == 1 || z == 7));
    b.etape("Le brûleur", "Un foyer de cuivre, ouvert vers le haut, sous la bouche de l'enveloppe.")
        .case(fil("fer", 12_000, 0), |x, y, z| y == 14 && z == 4 && dans(1, 9, x)).case(fil("fer", 12_000, 4), |x, y, z| y == 14 && (x == 1 || x == 8) && dans(2, 7, z) && z != 4)
        .case(feuille("cuivre", 1_500, 0), |x, y, z| dans(11, 14, y) && (x == 3 || x == 6) && dans(3, 6, z)).case(feuille("cuivre", 1_500, 4), |x, y, z| dans(11, 14, y) && (z == 3 || z == 5) && dans(4, 6, x))
        .case(feuille("cuivre", 1_500, 2), |x, y, z| y == 11 && dans(4, 6, x) && z == 4);
    b.o
}

/// Une luge de Davos : deux patins de frene ferres, cinq lattes.
fn luge(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 50.0, [17, 9, 28]);
    let frene = planches_de("frene");
    b.etape("Les patins", "Du frêne, cintré à la vapeur à l'avant : il plie sans casser sur les bosses.")
        .case(long(frene, "Poteau", 2), |x, y, z| (x == 1 || x == 15) && y == 1 && z < 24).case(long(frene, "Poteau", 1), |x, y, z| (x == 1 || x == 15) && z == 24 && dans(1, 8, y));
    b.etape("Les semelles", "Un ruban de fer vissé sous chaque patin : poli par la neige, il glisse de mieux en mieux.").case(feuille("fer", 2_000, 2), |x, y, z| (x == 1 || x == 15) && y == 0 && z < 25);
    b.etape("Les pieds", "Quatre pieds courts, chevillés dans les patins.").case(long(frene, "Poteau", 1), |x, y, z| (x == 1 || x == 15) && (z == 4 || z == 18) && dans(2, 7, y));
    b.etape("Les traverses", "Elles portent les lattes et gardent les patins à leur écart.").case(long(frene, "Poteau", 0), |x, y, z| y == 7 && dans(1, 16, x) && (z == 4 || z == 18 || z == 24));
    b.etape("Les lattes", "Cinq lattes, écartées d'un doigt : la neige passe au travers.").case(plaque(frene, PLANCHE, 1, false), |x, y, z| y == 8 && x % 3 == 2 && z < 26);
    b.o
}
pub fn planches_de(mot: &str) -> Corps {
    planches(woods::toutes().find(|e| woods::neuve(*e).is_some_and(|n| n.mot == mot)).unwrap_or(woods::KEYAKI))
}

/// Une paire de skis d'un metre quatre-vingts, cote a cote, tenus par leurs attaches comme on les porte.
fn skis(id: Id, laque: bool) -> Ouvrage {
    let mut b = Bati::neuf(id, 40.0, [5, 3, 45]);
    let frene = planches_de("frene");
    let un = |x: usize| x != 2;
    b.etape("Les planches", "Du frêne fendu dans le fil, jamais scié : une fibre coupée, et le ski casse.").case(plaque(frene, ("Dalle", 0.5), 1, false), |x, y, z| un(x) && y == 0 && z < 42);
    b.etape("Les spatules", "Le bout se trempe dans l'eau bouillante, puis se cintre et sèche sur un gabarit.")
        .case(biais(frene, |_, y, z| y < z), |x, y, z| un(x) && y == 0 && z == 42).case(plaque(frene, ("Dalle", 0.5), 1, false), |x, y, z| un(x) && y == 1 && z >= 43);
    b.etape("Les attaches", "Une lanière de cuir sur les orteils, une autre derrière le talon.").case(feuille("cuir", 3_000, 2), |_, y, z| y == 1 && (z == 20 || z == 25));
    if laque {
        b.etape("La laque", "De l'urushi dessus : la neige ne colle plus, et le bois ne boit plus.").case(sorte("laque", bl::URUSHI_KAI as Id), |x, y, z| un(x) && y == 1 && z < 42 && z != 20 && z != 25 && z % 2 == 0);
    }
    b.o
}

/// Une paire de raquettes : deux cercles de frene, un lacis de peau crue.
fn raquettes(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 25.0, [22, 1, 32]);
    // Un oeuf, puis une queue.
    let bord = |x: usize, z: usize| {
        let (u, v) = ((x % 11) as f64 - 5.0, z as f64 - 21.0);
        let d = (u / 5.0).hypot(v / if v > 0.0 { 10.0 } else { 13.0 });
        (d, u)
    };
    let cadre = move |x: usize, z: usize| { let (d, u) = bord(x, z); (0.80..1.07).contains(&d) || u == 0.0 && z < 9 };
    b.etape("Les cercles", "Une latte de frêne par pied, cintrée à l'eau bouillante, ses deux bouts liés en queue.").case(planches_de("frene").en(taille_ou("Dalle", |_, y, _| y < 0.5)), move |x, _, z| cadre(x, z));
    b.etape("Le lacis", "De la peau crue, tressée mouillée : en séchant, elle se tend comme un tambour.")
        .case(fil("cuir", 4_000, 0), move |x, _, z| bord(x, z).0 < 0.80 && !cadre(x, z) && z % 2 == 0).case(fil("cuir", 4_000, 4), move |x, _, z| bord(x, z).0 < 0.80 && !cadre(x, z) && z % 2 == 1);
    b.o
}

/// Un bob a quatre, celui d'avant la tole : un plancher, des flancs bas, quatre patins d'acier.
fn bob(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [10, 8, 33]);
    let (hickory, frene) = (planches_de("hickory"), planches_de("frene"));
    b.etape("Les patins", "De l'acier poli, arrondi dessous ; ceux de devant tournent.")
        .case(long(massif("acier"), "Poteau", 2), |x, y, z| (x == 1 || x == 8) && y == 0 && (dans(3, 12, z) || dans(21, 30, z)));
    b.etape("Les essieux", "Deux ronds d'acier : celui de derrière porte le frein, celui de devant pivote sous une cheville.")
        .case(long(massif("acier"), "Barre", 1), |x, y, z| (x == 1 || x == 8) && y == 1 && (z == 7 || z == 25)).case(fil("acier", 35_000, 0), |x, y, z| dans(2, 8, x) && y == 1 && (z == 7 || z == 25));
    b.etape("Le plancher", "Trois mètres de hickory, lamellé : il plie dans les virages, et le bob tient la glace.").case(plaque(hickory, PLANCHE, 1, false), |x, y, z| y == 2 && dans(1, 9, x) && dans(1, 29, z));
    b.etape("Les flancs", "Des planches de frêne, hautes comme une hanche : on se couche derrière.")
        .case(plaque(frene, PLANCHE, 0, false), |x, y, z| x == 1 && dans(3, 6, y) && dans(1, 29, z)).case(plaque(frene, PLANCHE, 0, true), |x, y, z| x == 8 && dans(3, 6, y) && dans(1, 29, z))
        .case(plaque(frene, PLANCHE, 2, false), |x, y, z| z == 1 && dans(3, 6, y) && dans(2, 8, x));
    b.etape("Le nez", "De la tôle battue sur une forme : elle ouvre l'air et renvoie la neige.")
        .case(feuille("fer", 1_500, 2), |x, y, z| dans(1, 9, x) && (y == 2 && dans(29, 32, z) || y == 5 && dans(27, 31, z))).case(feuille("fer", 1_500, 4), |x, y, z| dans(1, 9, x) && (y == 3 && z == 32 || y == 4 && z == 31))
        .case(feuille("fer", 1_500, 0), |x, y, z| (x == 1 || x == 8) && (y == 3 && dans(29, 32, z) || y == 4 && dans(29, 31, z)));
    b.etape("Les sièges", "Quatre dossiers bas, garnis de cuir : chacun tient les jambes de celui qui le précède.")
        .case(plaque(hickory, PLANCHE, 2, false), |x, y, z| dans(2, 8, x) && dans(3, 5, y) && (z == 5 || z == 11 || z == 17 || z == 23)).case(feuille("cuir", 4_000, 2), |x, y, z| dans(2, 8, x) && y == 3 && (z == 6 || z == 12 || z == 18 || z == 24));
    b.etape("La direction", "Une barre et deux cordes jusqu'à l'essieu avant ; le frein, des dents qui mordent la glace.")
        .case(fil("acier", 20_000, 0), |x, y, z| dans(2, 8, x) && y == 5 && z == 26).case(fil("acier", 20_000, 2), |x, y, z| (x == 3 || x == 6) && dans(3, 6, y) && z == 2);
    b.o
}

/// Une grande cabine de telepherique : trois metres et demi, des vitres tout autour, et le bras qui la pend au cable.
fn cabine(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 250.0, [10, 14, 14]);
    let fer = massif("fer");
    let flanc = |x: usize, z: usize| (x == 0 || x == 9, z == 0 || z == 13);
    let coin = move |x: usize, z: usize| { let (a, c) = flanc(x, z); a && c || a && z % 4 == 1 && z != 1 || a && z == 5 };
    b.etape("Le plancher", "Des planches sur un cadre de fer : il porte trente personnes debout.").case(plaque(bois(), PLANCHE, 1, false), |_, y, _| y == 0);
    b.etape("Les montants", "Des cornières rivées, du plancher au toit.").case(long(fer, "Barre", 1), move |x, y, z| dans(1, 8, y) && coin(x, z));
    b.etape("Les flancs", "De la tôle de deux millimètres jusqu'à la taille.")
        .case(feuille("fer", 2_000, 0), move |x, y, z| dans(1, 4, y) && flanc(x, z).0 && !coin(x, z)).case(feuille("fer", 2_000, 4), move |x, y, z| dans(1, 4, y) && flanc(x, z).1 && !flanc(x, z).0);
    b.etape("Les vitres", "Du verre de cinq millimètres, dans un joint de toile cirée : la cabine bouge, la vitre non.")
        .case(feuille("verre", 5_000, 0), move |x, y, z| dans(4, 8, y) && flanc(x, z).0 && !coin(x, z)).case(feuille("verre", 5_000, 4), move |x, y, z| dans(4, 8, y) && flanc(x, z).1 && !flanc(x, z).0);
    b.etape("Le toit", "De la tôle, bombée pour que la neige en tombe.").case(feuille("fer", 2_000, 2), |_, y, _| y == 8);
    let toile = sorte("coton", ap::TOILE_CIREE);
    b.etape("Les banquettes", "Deux planches aux deux bouts, sous une toile cirée : les skis mouillés ne les gâtent pas.")
        .case(plaque(bois(), FINE, 1, true), |x, y, z| y == 1 && dans(2, 8, x) && (z == 1 || z == 12)).case(plaque(toile, FINE, 1, false), |x, y, z| y == 2 && dans(2, 8, x) && (z == 1 || z == 12));
    b.etape("Le bras", "Une seule pièce de fer, du toit au chariot : il laisse la cabine pendre droit, quelle que soit la pente.")
        .case(long(fer, "Poteau", 1), |x, y, z| x == 4 && dans(9, 12, y) && z == 6).case(piece(ap::PYLONE as Id), |x, y, z| x == 4 && y == 12 && z == 6);
    b.etape("Le chariot", "Quatre poulies à gorge, sur le câble porteur.").case(long(fer, "Poteau", 2), |x, y, z| x == 4 && y == 13 && dans(4, 9, z)).case(piece(ap::ROUAGE), |x, y, z| x == 5 && y == 13 && (z == 4 || z == 5 || z == 7 || z == 8));
    b.o
}

/// Le train de roues d'un wagon d'un metre : deux essieux, un cadre de bois ferre.
fn train(b: &mut Bati, long_: usize, essieux: &[usize]) {
    b.etape("Les roues", "De la fonte, un boudin au-dedans du rail : c'est lui, et non le conducteur, qui tient la voie.");
    for &z0 in essieux {
        for x0 in [2usize, 9] {
            b.case(feuille("fonte", 12_000, 0), move |x, y, z| x == x0 && y < 4 && dans(z0 - 2, z0 + 2, z) && !((y == 0 || y == 3) && (z == z0 - 2 || z == z0 + 1)));
        }
        b.case(fil("fer", 40_000, 0), move |x, y, z| dans(3, 9, x) && y == 2 && z == z0);
    }
    b.etape("Le châssis", "Deux longerons de bois, tenus par des traverses boulonnées ; un tampon à chaque bout.")
        .case(bois(), move |x, y, z| (x == 2 || x == 9) && y == 4 && dans(1, long_ - 1, z)).case(bois(), move |x, y, z| dans(3, 9, x) && y == 4 && (z == 1 || z == long_ - 2))
        .case(long(massif("fer"), "Poteau", 2), move |x, y, z| (x == 3 || x == 8) && y == 4 && (z == 0 || z == long_ - 1));
}
/// Le wagon-salon : un plancher, des flancs bas, quatre colonnes, un toit, quatre fauteuils.
fn wagon(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [12, 20, 16]);
    train(&mut b, 16, &[4, 12]);
    let sugi = planches(woods::SUGI);
    b.etape("Le plancher", "Du sugi, raboté à la main et posé en long.").case(plaque(sugi, PLANCHE, 1, false), |_, y, z| y == 5 && dans(1, 15, z));
    b.etape("Les flancs", "Hauts comme un accoudoir : on y pose le bras et l'on regarde passer le pays.")
        .case(plaque(sugi, PLANCHE, 0, false), |x, y, z| x == 0 && dans(6, 9, y) && dans(1, 15, z)).case(plaque(sugi, PLANCHE, 0, true), |x, y, z| x == 11 && dans(6, 9, y) && dans(1, 15, z));
    b.etape("Les colonnes", "Quatre colonnes tournées, vernies.").case(long(sugi, "Rond", 1), |x, y, z| (x == 0 || x == 11) && (z == 1 || z == 14) && dans(9, 18, y));
    b.etape("Le toit", "Des planches sous une toile cirée ; l'eau file par les côtés.").case(plaque(sugi, PLANCHE, 1, false), |_, y, _| y == 18)
        .case(plaque(sorte("coton", ap::TOILE_CIREE), FINE, 1, false), |x, y, z| y == 19 && dans(4, 8, x) && dans(1, 15, z));
    b.etape("Les fauteuils", "Une caisse de bois, un coussin de laine bien bourré.");
    let velours = massif("laine");
    for z0 in [3usize, 9] {
        b.case(sugi, move |x, y, z| (dans(1, 5, x) || dans(7, 11, x)) && y == 6 && dans(z0, z0 + 3, z)).case(velours, move |x, y, z| (dans(1, 5, x) || dans(7, 11, x)) && (y == 7 && dans(z0 + 1, z0 + 3, z) || dans(7, 11, y) && z == z0));
    }
    b.o
}
/// Une petite machine a vapeur : la chaudiere couchee, sa cheminee, l'abri derriere. `petrole` : ce qu'elle brule ; `cremaillere` : la roue
/// dentee qui mord dans la voie.
fn locomotive(id: Id, cremaillere: bool) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [12, 18, 19]);
    train(&mut b, 19, &[4, 9, 14]);
    if cremaillere {
        b.etape("La roue dentée", "De l'acier taillé, au milieu de l'essieu : elle mord dans la crémaillère, là où une roue lisse patinerait.")
            .case(feuille("acier", 30_000, 0), |x, y, z| x == 5 && y < 4 && dans(7, 11, z)).case(piece(ap::ROUAGE), |x, y, z| x == 6 && (y == 1 || y == 3) && z == 9);
    }
    // La chaudiere : un tube de tole, son axe a y = 9, de z = 7 a 17.
    let r = |x: usize, y: usize| (x as f64 - 5.5).hypot(y as f64 - 8.5);
    b.etape("La chaudière", "De la tôle de huit millimètres, roulée et rivée à chaud ; l'eau dedans, le feu dans ses tubes.")
        .case(feuille("fer", 8_000, 0), move |x, y, z| (2.9..3.9).contains(&r(x, y)) && dans(8, 18, z) && (x as f64 - 5.5).abs() >= (y as f64 - 8.5).abs())
        .case(feuille("fer", 8_000, 2), move |x, y, z| (2.9..3.9).contains(&r(x, y)) && dans(8, 18, z) && (x as f64 - 5.5).abs() < (y as f64 - 8.5).abs())
        .case(feuille("fer", 8_000, 4), move |x, y, z| r(x, y) < 2.9 && (z == 8 || z == 17));
    b.etape("Les bielles", "De l'acier, parce qu'il plie et se redresse à chaque tour : elles mènent les trois essieux ensemble.")
        .case(long(massif("acier"), "Barre", 2), |x, y, z| (x == 1 || x == 10) && y == 2 && dans(5, 14, z) && z != 9).case(fil("acier", 40_000, 0), |x, y, z| (x == 1 || x == 10) && y == 2 && (z == 4 || z == 9 || z == 14));
    b.etape("Le socle", "Deux berceaux de chêne, du châssis à la chaudière.").case(bois(), |x, y, z| y == 5 && dans(3, 9, x) && (z == 9 || z == 16));
    b.etape("La cheminée", "Évasée en haut : les escarbilles y tournent et retombent au lieu de mettre le feu aux prés.")
        .case(long(massif("fer"), "Tube", 1), |x, y, z| x == 5 && z == 15 && dans(12, 17, y)).case(feuille("laiton", 2_000, 2), |x, y, z| y == 17 && dans(4, 7, x) && dans(14, 17, z))
        .case(feuille("laiton", 2_000, 0), |x, y, z| (x == 4 || x == 7) && dans(12, 14, y) && dans(10, 12, z)).case(feuille("laiton", 2_000, 2), |x, y, z| dans(5, 7, x) && y == 14 && dans(10, 12, z)).case(feuille("laiton", 2_000, 4), |x, y, z| dans(5, 7, x) && dans(12, 14, y) && (z == 10 || z == 11));
    b.etape("L'abri", "Des planches peintes, deux lucarnes : le mécanicien voit la voie des deux côtés de la chaudière.");
    let hickory = planches_de("hickory");
    b.case(plaque(hickory, PLANCHE, 1, false), |x, y, z| y == 5 && dans(1, 11, x) && dans(1, 8, z));
    b.case(plaque(hickory, PLANCHE, 0, false), |x, y, z| x == 1 && dans(6, 12, y) && dans(2, 8, z)).case(plaque(hickory, PLANCHE, 0, true), |x, y, z| x == 10 && dans(6, 12, y) && dans(2, 8, z));
    b.case(plaque(hickory, PLANCHE, 2, true), |x, y, z| z == 7 && dans(6, 12, y) && dans(2, 10, x)).case(feuille("verre", 4_000, 4), |x, y, z| z == 7 && dans(12, 15, y) && dans(2, 10, x) && x != 5 && x != 6);
    b.case(long(hickory, "Poteau", 1), |x, y, z| (x == 1 || x == 10) && (z == 2 || z == 7) && dans(12, 16, y)).case(plaque(hickory, PLANCHE, 1, false), |x, y, z| y == 16 && dans(0, 12, x) && dans(1, 9, z));
    b.etape("La soute", if cremaillere { "De l'huile lourde, qu'un filet de vapeur souffle dans le foyer." } else { "Du pétrole, qu'un filet de vapeur souffle dans le foyer : plus de charbon à pelleter." })
        .case(feuille("fer", 3_000, 2), |x, y, z| y == 6 && dans(3, 9, x) && dans(2, 5, z)).case(sorte("petrole", ap::PETROLE), |x, y, z| y == 7 && dans(3, 9, x) && dans(2, 4, z));
    b.etape("Le chasse-pierres", if cremaillere { "Une lame de tôle au ras de la voie, et un fanal." } else { "Des barreaux en éperon, qui écartent les bisons et les pierres, et un fanal." })
        .case(feuille("fer", 6_000, 4), move |x, y, z| z == 18 && dans(if cremaillere { 2 } else { 3 }, if cremaillere { 10 } else { 9 }, x) && dans(1, 4, y)).case(feuille("verre", 4_000, 4), |x, y, z| dans(5, 7, x) && dans(8, 10, y) && z == 18);
    b.o
}

/// Un collier de perles de verre, trois couleurs : la justice, la foi, le pouvoir.
fn collier(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 12.5, [25, 1, 25]);
    let u = |v: usize| v as f64 - 12.0;
    let anneau = move |x: usize, z: usize| (10.9..12.1).contains(&u(x).hypot(u(z)));
    let part = move |x: usize, z: usize| ((u(z).atan2(u(x)) / std::f64::consts::TAU + 0.5) * 29.999) as usize % 3;
    let note = ["Le violet, pour la justice.", "Le vert, pour la foi.", "L'or, pour le pouvoir. On enfile, et l'on noue."];
    for (k, c) in [shared::dyes::PURPLE, shared::dyes::GREEN, shared::dyes::YELLOW].into_iter().enumerate() {
        let perle = sorte("verre", shared::dyes::glass(c) as Id).en(taille_ou("Boule", |x, y, z| (x - 0.5).hypot(y - 0.5).hypot(z - 0.5) < 0.5));
        b.etape(["Les perles violettes", "Les perles vertes", "Les perles dorées"][k], note[k]).case(perle, move |x, _, z| anneau(x, z) && part(x, z) == k);
    }
    b.o
}

/// Ce que l'on a broye, en deux petits tas : de deux couleurs, ils en font une troisieme.
fn teinture(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 62.5, [2, 1, 1]);
    b.etape("Le tas", "Broyer longtemps, à sec puis à l'eau : plus la poudre est fine, plus la couleur est franche. Un tas rouge contre un tas jaune, et c'est de l'orange.")
        .case(sorte("pigment", id).en(taille_ou("Dôme", |x, y, z| (x - 0.5).powi(2) + (z - 0.5).powi(2) + y * y < 0.25)), |_, _, _| true);
    b.o
}

/// Un seau de lait, et ce qu'il faut de presure pour le faire prendre.
fn empresure(id: Id, lait: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [1, 2, 1]);
    b.etape("Le lait", "Tiède, comme il sort de la bête.").case(piece(lait), |_, y, _| y == 0);
    b.etape("La présure", "Une cuillerée, et l'on remue en faisant des huit ; ensuite, ne plus y toucher.").case(sorte("fromage", ap::PRESURE).en(taille_ou("Baguette", |_, y, z| y < 0.25 && z < 0.25)), |_, y, _| y == 1);
    b.o
}

/// Un cor des Alpes : trois metres et demi d'un jeune epicea pousse en pente, sa courbe deja faite, fendu, creuse et recolle.
fn cor(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 40.0, [5, 8, 86]);
    let epicea = planches_de("epicea");
    let (bas, haut) = ("Un jeune épicéa poussé dans la pente : la neige l'a courbé du pied, et le cor a déjà sa forme.", "On fend le tronc, on creuse chaque moitié à la gouge jusqu'à six millimètres, puis on recolle.");
    b.etape("Le tuyau", bas).case(long(epicea, "Tube", 2), |x, y, z| x == 2 && y == 0 && dans(1, 72, z));
    b.etape("L'embouchure", "Du buis tourné : les lèvres font la note, le tuyau la choisit.").case(massif("chene").en(taille_ou("Cône", |x, y, z| (x - 0.5).hypot(y - 0.5) < (1.0 - z) / 2.0)), |x, y, z| x == 2 && y == 0 && z == 0);
    // Le pavillon monte et s'ouvre : un tube carre dont les joues s'ecartent.
    b.etape("Le pavillon", haut);
    let milieu = |z: usize| match z { 72..=76 => 1, 77..=80 => 2, _ => 3 };
    let (fond, toit, gauche, droite) = (plaque(epicea, PLANCHE, 1, false), plaque(epicea, PLANCHE, 1, true), plaque(epicea, PLANCHE, 0, false), plaque(epicea, PLANCHE, 0, true));
    let large = |z: usize| if z < 81 { 1usize } else { 2 };
    let la = move |x: usize, y: usize, z: usize| dans(72, 86, z) && x.abs_diff(2) <= large(z) && y.abs_diff(milieu(z)) <= large(z);
    b.case(fond, move |x, y, z| la(x, y, z) && y + large(z) == milieu(z) && x.abs_diff(2) < large(z)).case(toit, move |x, y, z| la(x, y, z) && y == milieu(z) + large(z) && x.abs_diff(2) < large(z));
    b.case(gauche, move |x, y, z| la(x, y, z) && x + large(z) == 2).case(droite, move |x, y, z| la(x, y, z) && x == 2 + large(z));
    b.etape("Les ligatures", "Du rotin refendu, serré d'un bout à l'autre : il tient les deux moitiés, et le son ne fuit pas.").case(fil("corde", 3_000, 0), |x, y, z| y == 1 && x == 2 && dans(4, 70, z) && z % 8 == 4);
    b.o
}

pub fn ouvrage(id: Id) -> Option<Ouvrage> {
    if let Some((e, avec_malle)) = it::fune_of(id) {
        return Some(if e == woods::TAKE { radeau(id, avec_malle) } else { barque(id, e, avec_malle) });
    }
    if shared::dyes::dye_color(id).is_some() {
        return Some(teinture(id));
    }
    Some(match id {
        it::CART | it::CHEST_CART | it::HOPPER_CART | it::TNT_CART | it::FURNACE_CART => daihachi(id),
        ap::CANOE_ECORCE => canoe(id, false),
        ap::CANOE_LAQUE => canoe(id, true),
        ap::CHARIOT_BACHE => chariot(id),
        ap::MONTGOLFIERE => montgolfiere(id),
        ap::LUGE => luge(id),
        ap::SKIS => skis(id, false),
        ap::SKIS_LAQUES => skis(id, true),
        ap::RAQUETTES => raquettes(id),
        ap::BOB => bob(id),
        ap::GRANDE_CABINE => cabine(id),
        ap::WAGON_SALON => wagon(id),
        ap::LOCO_PACIFIQUE => locomotive(id, false),
        ap::EXPRESS_CIMES => locomotive(id, true),
        ap::COLLIER_PERLES => collier(id),
        ap::COR_DES_ALPES => cor(id),
        ap::EMPRESURE_PLAINE => empresure(id, ap::LAIT_PLAINE),
        ap::EMPRESURE_MONTAGNE => empresure(id, ap::LAIT_MONTAGNE),
        ap::EMPRESURE_ALPAGE => empresure(id, ap::LAIT_ALPAGE),
        _ => return None,
    })
}

//! Ce qui se monte a la main et que l'image ne disait pas : un lit, un feu de buches, une enclume, un poele, des haches, un arc, une caisse
//! de feux d'artifice, une pierre de curling.
use crate::auteurs::{bois, feuille, massif, sorte, taille_ou, Bati};
use crate::vehicules::{dans, fil, long, planches_de, plaque, FINE, PLANCHE};
use shared::apport as ap;
use shared::blocks as bl;
use shared::craft;
use shared::dyes;
use shared::items::{self as it, Id};
use shared::science::ouvrage::Ouvrage;
use shared::science::plan::Corps;
use shared::sortes::{matiere_de, Sorte};
use shared::woods;

/// Un lit de deux metres : un cadre bas, des lattes, une paillasse, une couverture.
fn lit(id: Id, couverture: Corps) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [10, 6, 20]);
    b.etape("Les pieds", "Six pieds courts : l'air passe dessous, et la paille ne moisit pas.").case(long(bois(), "Poteau", 1), |x, y, z| y < 2 && (x == 0 || x == 9) && (z == 0 || z == 10 || z == 19));
    b.etape("Le cadre", "Quatre planches sur chant, assemblées à tenon : elles empêchent les pieds de s'écarter.")
        .case(plaque(bois(), PLANCHE, 0, true), |x, y, _| y == 2 && x == 0).case(plaque(bois(), PLANCHE, 0, false), |x, y, _| y == 2 && x == 9)
        .case(plaque(bois(), PLANCHE, 2, false), |x, y, z| y == 2 && z == 0 && dans(1, 9, x)).case(plaque(bois(), PLANCHE, 2, true), |x, y, z| y == 2 && z == 19 && dans(1, 9, x));
    b.etape("Les lattes", "Une latte sur deux : elles plient sous le dos, et le matelas respire.").case(plaque(bois(), PLANCHE, 1, true), |_, y, z| y == 3 && z % 2 == 0);
    b.etape("La paillasse", "De la paille battue, et tout autour un bourrelet de laine : il garde la paille en place, et la chaleur dedans.")
        .case(sorte("paille", bl::WARA as Id), |x, y, z| y == 4 && dans(1, 9, x) && dans(1, 19, z))
        .case(massif("laine").en(taille_ou("Dalle", |_, y, _| y < 0.5)), |x, y, z| y == 4 && !(dans(1, 9, x) && dans(1, 19, z)));
    b.etape("La couverture", "Elle se pose en dernier, et se secoue le matin.").case(couverture, |_, y, _| y == 5);
    b.o
}

/// Un feu de camp : quatre buches croisees autour de leurs braises.
fn foyer(id: Id, braise: Corps) -> Ouvrage {
    let mut b = Bati::neuf(id, 100.0, [9, 3, 9]);
    let buche = sorte("pin", craft::ANY_LOG);
    b.etape("Les braises", "Un lit de charbon, au milieu, à même la terre nue.").case(braise, |x, y, z| y == 0 && dans(3, 6, x) && dans(3, 6, z));
    b.etape("Les bûches du bas", "Deux bûches, l'air entre elles : un feu respire par en dessous.").case(long(buche, "Rondin", 2), |x, y, z| y == 0 && (x == 2 || x == 6) && dans(0, 9, z));
    b.etape("Les bûches du haut", "Deux autres en travers : elles sèchent en attendant leur tour.").case(long(buche, "Rondin", 0), |x, y, z| y == 1 && (z == 2 || z == 6) && dans(0, 9, x));
    b.o
}

/// Un yumi de deux metres dix : plus long qu'un homme, tenu au tiers du bas.
fn arc(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 31.5, [10, 66, 1]);
    let bambou = sorte("bambou", bl::BAMBOO as Id).en(taille_ou("Dalle", |_, _, z| z < 0.5));
    // Son ventre : une courbe plus marquee en haut qu'en bas ; les deux bouts reviennent sur la corde.
    let ventre = |y: usize| 1 + (8.0 * (std::f64::consts::PI * (y as f64 + 0.5) / 66.0).sin().powf(0.8)).round() as usize;
    b.etape("Le bois", "Des lattes de bambou collées sur un cœur, serrées entre des coins ; il sèche une saison avant de se tendre.")
        .case(bambou, move |x, y, _| { let (a, c) = (ventre(y), ventre(if y < 33 { y + 1 } else { y - 1 })); dans(a.min(c), a.max(c) + 1, x) });
    b.etape("La corde", "Du chanvre retordu et poissé, aux deux bouts seulement : bandé, l'arc la tend comme une barre.").case(fil("corde", 3_000, 2), |x, y, _| x == 0 && y < 66);
    b.o
}

/// Une caisse de seize mortiers de papier, chacun sa charge au fond.
fn artifice(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 62.5, [9, 7, 9]);
    b.etape("La caisse", "Des planches fines : si une charge part de travers, la caisse s'ouvre au lieu d'éclater.")
        .case(plaque(bois(), PLANCHE, 1, false), |_, y, _| y == 0)
        .case(plaque(bois(), FINE, 0, true), |x, y, _| x == 0 && dans(1, 5, y)).case(plaque(bois(), FINE, 0, false), |x, y, _| x == 8 && dans(1, 5, y))
        .case(plaque(bois(), FINE, 2, false), |x, y, z| z == 0 && dans(1, 5, y) && dans(1, 8, x)).case(plaque(bois(), FINE, 2, true), |x, y, z| z == 8 && dans(1, 5, y) && dans(1, 8, x));
    let la = |x: usize, z: usize| x % 2 == 1 && z % 2 == 1;
    b.etape("Les charges", "Une poignée de poudre au fond de chaque tube : c'est elle qui lance la bombe.").case(sorte("propergol", it::SPORE).en(taille_ou("Rond", |x, _, z| (x - 0.5).hypot(z - 0.5) < 0.25)), move |x, y, z| y == 1 && la(x, z));
    b.etape("Les mortiers", "Du papier roulé et collé sur un mandrin, épais d'un doigt.").case(sorte("papier", it::WASHI).en(taille_ou("Tube", |x, _, z| (0.25..0.5).contains(&(x - 0.5).hypot(z - 0.5)))), move |x, y, z| dans(2, 7, y) && la(x, z));
    b.etape("La mèche", "Une seule mèche court d'un tube à l'autre, et les allume à leur tour.").case(fil("corde", 4_000, 0), |x, y, z| y == 1 && z == 4 && dans(1, 8, x));
    b.o
}

/// Dix-neuf kilos de gneiss poli, vingt-huit centimetres, une poignee de fer.
fn curling(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 25.0, [11, 7, 11]);
    let gneiss = sorte("granite", shared::ishi::block(shared::ishi::GNEISS) as Id);
    let r = |x: f64, z: f64| x.hypot(z);
    b.etape("La pierre", "Tournée puis polie pendant des heures ; dessous, elle ne touche la glace que par un anneau large d'un doigt.")
        .met(gneiss, |x, y, z| y < 125.0 && r(x, z) < if y < 25.0 || y > 100.0 { 120.0 } else { 140.0 });
    b.etape("La poignée", "Un étrier de fer, boulonné au travers : d'un coup de poignet, il fait tourner la pierre, et elle dévie.")
        .case(fil("fer", 14_000, 2), |x, y, z| z == 5 && (x == 3 || x == 7) && y == 5).case(fil("fer", 14_000, 0), |x, y, z| z == 5 && y == 6 && dans(3, 8, x));
    b.o
}

/// La pierre du berger : vingt kilos de gneiss, roules par un torrent.
fn pierre_du_berger(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 20.0, [14, 11, 12]);
    b.etape("La pierre", "Choisie au bord du torrent, qui l'a roulée mille ans : ronde, et juste assez lourde pour que l'on en doute.")
        .met(sorte("granite", shared::ishi::block(shared::ishi::GNEISS) as Id), |x, y, z| (x / 140.0).powi(2) + ((y - 108.0) / 108.0).powi(2) + (z / 118.0).powi(2) < 1.0);
    b.o
}

/// Le tronc de cette essence.
fn tronc(mot: &str) -> Corps {
    let e = woods::toutes().find(|e| woods::neuve(*e).is_some_and(|n| n.mot == mot)).expect("essence");
    let id = woods::id(woods::LOG, e) as Id;
    Sorte { m: matiere_de(id), n: id }.corps()
}
/// Un cone couche, la pointe vers l'est.
fn pointe(c: Corps) -> Corps {
    c.en(taille_ou("Cône", |x, y, z| (y - 0.5).hypot(z - 0.5) < (1.0 - x) / 2.0))
}

/// Une enclume sur son billot : soixante-dix kilos de fer, la table a hauteur de poing.
fn enclume(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 50.0, [13, 13, 8]);
    let fer = massif("fer");
    b.etape("Le billot", "Un tronçon de chêne, le fil debout : il encaisse les coups que l'enclume ne rend pas.").case(sorte("pin", craft::ANY_LOG), |x, y, z| y < 9 && (x as f64 - 5.5).hypot(z as f64 - 3.5) < 4.0);
    b.etape("Le pied", "Large, et cloué au billot par quatre crampons : elle ne danse pas sous le marteau.").case(fer, |x, y, z| y == 9 && dans(3, 9, x) && dans(2, 6, z));
    b.etape("Le corps", "Étroit : le coup descend droit dans le billot.").case(fer, |x, y, z| y == 10 && dans(4, 8, x) && dans(3, 5, z));
    b.etape("La table", "Le plat où l'on forge, dressé à la lime. Un bon marteau y rebondit tout seul.").case(fer, |x, y, z| dans(11, 13, y) && dans(2, 10, x) && dans(3, 5, z));
    b.etape("La bigorne", "Ronde et pointue : on y tourne les anneaux et les crochets.")
        .case(fer.en(taille_ou("Pente", |x, y, _| y > x)), |x, y, z| x == 10 && y == 11 && dans(3, 5, z)).case(fer, |x, y, z| dans(10, 12, x) && y == 12 && dans(3, 5, z))
        .case(fer.en(taille_ou("Pente", |x, y, _| y > x)), |x, y, z| x == 12 && y == 12 && dans(3, 5, z));
    b.o
}

/// Un poele de fonte : une caisse de soixante centimetres sur quatre pieds, sa porte, son tuyau.
fn poele(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 62.5, [10, 18, 8]);
    let fonte = massif("fonte");
    b.etape("Les pieds", "Quatre pieds : l'air passe dessous, et le plancher ne roussit pas.").case(long(fonte, "Poteau", 1), |x, y, z| y < 2 && (x == 0 || x == 9) && (z == 0 || z == 7));
    b.etape("La caisse", "De la fonte coulée dans le sable, épaisse de huit millimètres : elle prend la chaleur lentement, et la rend longtemps.")
        .case(plaque(fonte, FINE, 0, true), |x, y, _| x == 0 && dans(2, 10, y)).case(plaque(fonte, FINE, 0, false), |x, y, _| x == 9 && dans(2, 10, y))
        .case(plaque(fonte, FINE, 2, true), |x, y, z| z == 0 && dans(2, 10, y) && dans(1, 9, x)).case(plaque(fonte, FINE, 2, false), |x, y, z| z == 7 && dans(2, 10, y) && dans(1, 9, x))
        .case(plaque(fonte, FINE, 1, false), |x, y, z| y == 2 && dans(1, 9, x) && dans(1, 7, z));
    b.etape("La sole", "De la pierre sous les braises : à nu, la fonte finirait par se fendre.").case(sorte("granite", craft::ANY_STONE).en(taille_ou("Dalle", |_, y, _| y < 0.5)), |x, y, z| y == 3 && dans(1, 9, x) && dans(1, 7, z));
    b.etape("La porte", "Elle ferme juste. L'air n'entre que par la fente du bas : c'est elle qui règle le feu.")
        .case(plaque(fonte, FINE, 2, true), |x, y, z| z == 7 && dans(5, 9, y) && dans(3, 7, x)).case(bois().en(taille_ou("Petit cube", |x, y, z| x < 0.5 && y < 0.5 && z < 0.5)), |x, y, z| z == 7 && y == 7 && x == 7);
    b.vide(|x, y, z| z == 7 && y == 4 && dans(4, 6, x));
    b.etape("Le dessus", "On y pose la bouilloire : le poêle chauffe la pièce et le thé du même bois.").case(plaque(fonte, FINE, 1, true), |x, y, z| y == 9 && dans(1, 9, x) && dans(1, 7, z));
    b.etape("Le tuyau", "La fumée monte, et tire derrière elle l'air de la porte. Plus il est haut, mieux le feu respire.").case(long(massif("fer"), "Tube", 1), |x, y, z| x == 4 && z == 2 && y >= 9);
    b.o
}

/// Un epouvantail d'un metre soixante-dix : une croix de bois, de la paille, une tete de kabocha.
fn epouvantail(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 80.0, [15, 21, 3]);
    let paille = sorte("paille", ap::GERBE_BLE);
    b.etape("Le pieu", "Enfoncé d'un bon pied dans la terre meuble : le vent le pousse, il ne tombe pas.").case(long(bois(), "Poteau", 1), |x, y, z| x == 7 && z == 1 && y < 18);
    b.etape("Les bras", "Une perche en travers, liée au pieu.").case(long(bois(), "Poteau", 0), |x, y, z| y == 15 && z == 1 && x != 7);
    b.etape("Le corps", "De la paille bourrée autour du pieu, serrée à la ficelle.").case(paille, |x, y, z| dans(8, 15, y) && dans(6, 9, x) && !(x == 7 && z == 1));
    b.etape("L'écharpe", "Un vieux lainage rouge : il bouge au vent, et c'est ce qui bouge qui fait peur.")
        .case(sorte("laine", dyes::wool(dyes::RED) as Id).en(taille_ou("Planche", |_, _, z| z >= 0.75)), |x, y, z| z == 2 && x == 7 && dans(15, 17, y));
    b.etape("La tête", "Un kabocha : de loin, les corneilles y voient quelqu'un.").case(sorte("pin", bl::KABOCHA as Id), |x, y, z| dans(18, 21, y) && dans(6, 9, x) && (x != 7) as u8 + (y != 19) as u8 + (z != 1) as u8 != 3);
    b.o
}

/// Un chevalet de bucheron : deux croix, trois traverses. La buche se cale dans les fourches.
fn chevalet(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 50.0, [14, 18, 15]);
    let sapin = tronc("sapin_blanc");
    b.etape("Les croix", "Quatre perches, mises en croix deux à deux et chevillées : la bûche se cale d'elle-même au fond des fourches.").met(sapin, |x, y, z| z.abs() > 290.0 && z.abs() < 310.0 && (x.abs() - (y - 500.0).abs() * 0.62).abs() < 38.0);
    b.etape("Les traverses", "Elles gardent les croix à leur écart quand la scie tire.")
        .met(long(sapin, "Rondin", 2), |x, y, z| z.abs() < 290.0 && (x.abs() < 26.0 && x > 0.0 && (y - 475.0).abs() < 10.0 || (x.abs() - 225.0).abs() < 10.0 && (y - 125.0).abs() < 10.0));
    b.o
}

/// Une hache d'Amerique : le manche passe dans l'oeil, le fer est large. `cote` : ses cubes ; le reste en millimetres.
fn hache(id: Id, cote: f64, manche: (Corps, f64), fer: (u16, f64, f64)) -> Ouvrage {
    let (long_, haut) = (fer.1, manche.1);
    let mut b = Bati::neuf(id, cote, [((long_ + 4.0 * cote) / cote).round() as usize, (haut / cote).round() as usize, 1]);
    let e = -(long_ / 2.0);
    b.etape("Le manche", "Du hickory fendu dans son fil : il plie sous le coup au lieu de casser, et ménage les poignets.").met(manche.0, |x, _, _| (x - e).abs() < cote);
    b.etape("Le fer", "Porté au jaune, étiré sur l'enclume, percé d'un œil ; un coin de bois dans le bout du manche le tient.")
        .met(feuille("fer", fer.0, 4), |x, y, _| { let u = x - e; (u > cote || u < -cote && u > -2.0 * cote) && (y - (haut - fer.2)).abs() < fer.2 * (0.5 + 0.45 * (u / long_).max(0.0)) });
    b.o
}

/// Un piolet : le pic d'un cote, la panne de l'autre, une pointe au bout du manche.
fn piolet(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 25.0, [13, 33, 1]);
    let acier = sorte("acier", it::TAMAHAGANE);
    b.etape("Le manche", "De l'arole sec, sans un nœud : quatre-vingts centimètres, de la hanche au sol.").case(long(tronc("arole"), "Rondin", 1), |x, y, _| x == 5 && dans(1, 32, y));
    b.etape("La pointe", "Au bout du manche : elle mord la glace quand on s'y appuie.").case(acier.en(taille_ou("Cône", |x, y, z| (x - 0.5).hypot(z - 0.5) < y / 2.0)), |x, y, _| x == 5 && y == 0);
    b.etape("La tête", "Forgée d'une seule pièce : le pic pour s'ancrer, la panne pour tailler les marches.")
        .case(acier, |x, y, _| x == 5 && y == 32).case(long(acier, "Poteau", 0), |x, y, _| y == 32 && dans(6, 12, x)).case(pointe(acier), |x, y, _| y == 32 && x == 12)
        .case(plaque(acier, PLANCHE, 1, false), |x, y, _| y == 32 && dans(1, 5, x));
    b.o
}

/// Un couteau de chasse de vingt-cinq centimetres : des rondelles de cuir enfilees sur la soie.
fn couteau(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 10.0, [25, 3, 3]);
    b.etape("La lame", "Une barre plate étirée et amincie d'un seul côté ; l'autre reste en soie, et file dans le manche.")
        .case(feuille("fer", 4_000, 4), |x, y, z| z == 1 && x > 11 && y as i32 > x as i32 - 23 && !(x == 24 && y < 2)).case(long(massif("fer"), "Poteau", 0), |x, y, z| x < 11 && y == 1 && z == 1);
    b.etape("La garde", "Une petite plaque : la main ne glisse pas sur le fil.").case(feuille("fer", 3_000, 0), |x, _, _| x == 11);
    b.etape("Le manche", "Des rondelles de cuir enfilées, pressées, puis râpées à la main et huilées.").case(massif("cuir"), |x, y, z| x < 11 && (y == 1) != (z == 1));
    b.o
}

/// Une batte de quatre-vingt-quatre centimetres : mince sous les mains, six centimetres au bout.
fn batte(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 20.0, [3, 42, 3]);
    let h = planches_de("hickory");
    let quart = |x0: bool, z0: bool| h.en(taille_ou("Quart de rond", |x, _, z| (if x0 { 1.0 - x } else { x }).hypot(if z0 { 1.0 - z } else { z }) < 1.0));
    let demi = |k: usize, bas: bool| h.en(taille_ou("Demi-rondin", |x, _, z| { let (u, v) = if k == 0 { (x, z) } else { (z, x) }; (if bas { 1.0 - u } else { u }).hypot(v - 0.5) < 0.5 }));
    let (gros, moyen) = (|y: usize| y == 0 || y >= 26, |y: usize| dans(20, 26, y));
    b.etape("Le manche", "Tourné au bois de bout, mince sous les mains, un bouton pour qu'il n'échappe pas.").case(long(h, "Rondin", 1), |x, y, z| x == 1 && z == 1 && dans(1, 20, y)).case(h, |x, y, z| x == 1 && z == 1 && (gros(y) || moyen(y)));
    b.etape("Le tonneau", "Le bout s'élargit : c'est là que la balle part le plus vite.");
    for (k, bas) in [(0, true), (0, false), (1, true), (1, false)] {
        let la = move |x: usize, z: usize| { let (u, v) = if k == 0 { (x, z) } else { (z, x) }; v == 1 && u == if bas { 0 } else { 2 } };
        b.case(demi(k, bas), move |x, y, z| moyen(y) && la(x, z)).case(h, move |x, y, z| gros(y) && la(x, z));
    }
    for (x0, z0) in [(true, true), (true, false), (false, true), (false, false)] {
        b.case(quart(x0, z0), move |x, y, z| gros(y) && x == if x0 { 0 } else { 2 } && z == if z0 { 0 } else { 2 });
    }
    b.o
}

/// La meme, son manche laque : la laque accroche, et la sueur n'entre plus dans le bois.
fn batte_laquee(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 20.0, [3, 42, 3]);
    b.o = batte(id);
    let urushi = sorte(matiere(bl::URUSHI_KAI as Id), bl::URUSHI_KAI as Id);
    b.etape("La laque", "Sept couches sur le manche, poncées une à une au charbon : elle accroche la main, et la sueur n'entre plus dans le bois.");
    for (axe, haut) in [(0, true), (0, false), (2, true), (2, false)] {
        b.case(plaque(urushi, FINE, axe, haut), move |x, y, z| { let (u, v) = if axe == 0 { (x, z) } else { (z, x) }; v == 1 && u == if haut { 0 } else { 2 } && dans(1, 20, y) });
    }
    b.o
}

/// Un harpon de baleinier : trois kilos, deux metres trente ; une hampe de bois dur, un long col de fer doux, une tete a barbes.
fn harpon(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 40.0, [3, 58, 1]);
    b.etape("La hampe", "Du bois dur, pour son poids : c'est elle qui enfonce le fer.").case(long(planches_de("hickory"), "Rondin", 1), |x, y, _| x == 1 && y < 38);
    b.etape("Le col", "Du fer doux, long et mince : quand la bête tire, il plie et ne casse pas.").case(fil("fer", 16_000, 2), |x, y, _| x == 1 && dans(38, 55, y));
    b.etape("La tête", "Une pointe et deux barbes : elle entre, et ne ressort plus.")
        .case(feuille("fer", 6_000, 4), |x, y, _| x != 1 && y == 54 || y == 55 || x == 1 && y > 55);
    b.etape("La ligne", "Un bout de corde épissé sur le col : sans lui, la bête part avec le harpon.").case(fil("corde", 10_000, 2), |x, y, _| x == 2 && dans(24, 38, y)).case(fil("corde", 10_000, 0), |x, y, _| x == 2 && y == 38);
    b.o
}

/// Une cle plate de trente centimetres : une fourche a chaque bout, l'une plus large que l'autre.
fn cle(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 10.0, [7, 1, 30]);
    let fer = massif("fer");
    b.etape("Le manche", "Une barre plate, étirée au marteau : sa longueur fait sa force.").case(fer, |x, _, z| dans(2, 5, x) && dans(6, 25, z));
    // Une machoire ronde, ouverte vers le bout.
    let machoire = |r: f64, x: usize, k: f64| { let u = x as f64 - 3.0; u.hypot(k - 3.0) < r && !(u.abs() < 1.5 && k < 3.5) };
    b.etape("Les mâchoires", "Ouvertes à chaud sur un écrou, puis limées : elles le serrent sur deux faces, sans jeu.")
        .case(fer, move |x, _, z| z < 7 && machoire(3.6, x, z as f64)).case(fer, move |x, _, z| z >= 24 && machoire(3.2, x, 29.0 - z as f64));
    b.o
}

/// Une longue-vue de vingt-six centimetres : un fut de bois a huit pans, un tube de cuivre qui coulisse, une lentille a chaque bout.
fn longue_vue(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 10.0, [5, 5, 26]);
    let pan = |c: Corps, x0: bool, y0: bool| c.en(taille_ou("Pente", move |x, y, _| (if x0 { 1.0 - x } else { x }) + (if y0 { 1.0 - y } else { y }) < 1.0));
    b.etape("Le fût", "Des douves de bois collées autour d'un vide : léger, et il ne se voile pas au soleil.")
        .case(bois(), |x, y, z| z < 15 && ((x == 0 || x == 4) && dans(1, 4, y) || (y == 0 || y == 4) && dans(1, 4, x)));
    for (x0, y0) in [(true, true), (true, false), (false, true), (false, false)] {
        b.case(pan(bois(), x0, y0), move |x, y, z| z < 15 && x == if x0 { 0 } else { 4 } && y == if y0 { 0 } else { 4 });
    }
    let cuivre = massif("cuivre");
    b.etape("Le tube", "Une feuille de cuivre roulée et soudée : on la tire pour mettre au point.")
        .case(plaque(cuivre, FINE, 0, false), |x, y, z| z >= 13 && x == 1 && y == 2).case(plaque(cuivre, FINE, 0, true), |x, y, z| z >= 13 && x == 3 && y == 2)
        .case(plaque(cuivre, FINE, 1, false), |x, y, z| z >= 13 && y == 1 && x == 2).case(plaque(cuivre, FINE, 1, true), |x, y, z| z >= 13 && y == 3 && x == 2);
    for (x0, y0) in [(true, true), (true, false), (false, true), (false, false)] {
        b.case(pan(cuivre, x0, y0), move |x, y, z| z >= 13 && x == if x0 { 1 } else { 3 } && y == if y0 { 1 } else { 3 });
    }
    b.etape("Les lentilles", "Du cristal de roche poli : la grande fait l'image, la petite l'agrandit.")
        .case(feuille("quartz", 4_000, 4), |x, y, z| z == 1 && dans(1, 4, x) && dans(1, 4, y)).case(feuille("quartz", 3_000, 4), |x, y, z| z == 24 && x == 2 && y == 2);
    b.o
}

/// Une fusee de soixante centimetres : un tube de papier a huit pans, sa poudre, ses sels, et la latte qui la tient droite.
fn fusee(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 12.5, [5, 50, 4]);
    let (papier, poudre) = (sorte(matiere(it::WASHI), it::WASHI), sorte(matiere(it::SPORE), it::SPORE));
    let coeur = |x: usize, z: usize| dans(2, 4, x) && dans(1, 3, z);
    let bord = |x: usize, z: usize| x >= 1 && ((x == 1 || x == 4) != (z == 0 || z == 3));
    b.etape("Le tube", "Du papier roulé et collé en vingt tours : il tient la pression le temps de monter.").case(papier, move |x, y, z| dans(31, 48, y) && bord(x, z));
    for (x0, z0) in [(true, true), (true, false), (false, true), (false, false)] {
        let pan = papier.en(taille_ou("Pente", move |x, _, z| (if x0 { 1.0 - x } else { x }) + (if z0 { 1.0 - z } else { z }) < 1.0));
        b.case(pan, move |x, y, z| dans(31, 48, y) && x == if x0 { 1 } else { 4 } && z == if z0 { 0 } else { 3 });
    }
    b.etape("La poudre", "Tassée par petites charges : mal tassée, la fusée éclate dans la main.").case(poudre, move |x, y, z| dans(32, 44, y) && coeur(x, z));
    b.etape("Les sels", "Du borax et du soufre au-dessus de la charge : c'est le bore qui fait le vert.")
        .case(sorte(matiere(ap::BORAX), ap::BORAX), move |x, y, z| dans(44, 46, y) && coeur(x, z)).case(sorte(matiere(it::IO), it::IO), move |x, y, z| dans(46, 48, y) && coeur(x, z));
    b.etape("La coiffe", "Un chapeau pointu, collé en dernier : il fend l'air.");
    for (x0, z0) in [(true, true), (true, false), (false, true), (false, false)] {
        let coin = papier.en(taille_ou("Angle de pente", move |x, y, z| y < (if x0 { x } else { 1.0 - x }).min(if z0 { z } else { 1.0 - z })));
        b.case(coin, move |x, y, z| y == 48 && x == if x0 { 2 } else { 3 } && z == if z0 { 1 } else { 2 });
    }
    b.etape("La latte", "Trois fois longue comme le tube : sans elle, la fusée part en vrille.").case(plaque(sorte("bambou", bl::BAMBOO as Id), PLANCHE, 0, true), |x, y, z| x == 0 && z == 1 && y < 47);
    b.o
}
/// Le mot de la matiere dont cette chose est faite.
fn matiere(id: Id) -> &'static str {
    Sorte { m: matiere_de(id), n: id }.mot()
}

/// Une balle de baseball : un coeur de ficelle, de la laine, deux pieces de cuir cousues.
fn balle(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 10.0, [8, 8, 8]);
    let r = |x: f64, y: f64, z: f64| (x * x + (y - 40.0).powi(2) + z * z).sqrt();
    b.etape("Le cœur", "De la ficelle roulée si serré qu'elle rebondit.").met(massif("corde"), |x, y, z| r(x, y, z) < 20.0);
    b.etape("La laine", "Des centaines de tours de laine, toujours en croix : elle reste ronde.").met(massif("laine"), |x, y, z| (20.0..28.0).contains(&r(x, y, z)));
    b.etape("Le cuir", "Deux pièces en forme de huit, cousues au fil rouge : cent huit points.").met(massif("cuir"), |x, y, z| (28.0..38.0).contains(&r(x, y, z)));
    b.o
}

/// Le palet de hornuss : un disque de six centimetres, que l'on lance a trois cents metres.
fn palet(id: Id) -> Ouvrage {
    let mut b = Bati::neuf(id, 12.5, [5, 2, 5]);
    b.etape("Le palet", "Tourné rond : le moindre défaut le ferait dévier avant les planchettes.").met(sorte("charbon", it::COAL), |x, _, z| x.hypot(z) < 30.0);
    b.o
}

pub fn ouvrage(id: Id) -> Option<Ouvrage> {
    if let Some(c) = dyes::futon_color(id as bl::B).or((id == bl::BED as Id).then_some(dyes::WHITE)).filter(|_| bl::is_block_item(id)) {
        return Some(lit(id, sorte("laine", dyes::wool(c) as Id).en(taille_ou("Planche fine", |_, y, _| y < 0.125))));
    }
    Some(match id {
        _ if id == ap::LIT as Id => lit(id, feuille("coton", 3_000, 2)),
        _ if id == bl::IRORI as Id => foyer(id, massif("charbon").en(taille_ou("Dalle", |_, y, _| y < 0.5))),
        _ if id == shared::tamashii::IRORI as Id => foyer(id, sorte("sable", bl::SOUL_SAND as Id).en(taille_ou("Dalle", |_, y, _| y < 0.5))),
        _ if id == bl::EXPLOSIVE as Id => artifice(id),
        it::YUMI => arc(id),
        _ if id == ap::PIERRE_CURLING => curling(id),
        ap::PIERRE_BERGER => pierre_du_berger(id),
        _ if id == ap::POSTE_FORGERON as Id => enclume(id),
        _ if id == ap::POSTE_CUISINIER as Id => poele(id),
        _ if id == ap::EPOUVANTAIL as Id => epouvantail(id),
        _ if id == ap::CHEVALET as Id => chevalet(id),
        ap::HACHE_BUCHERON => hache(id, 20.0, (planches_de("hickory"), 900.0), (10_000, 180.0, 80.0)),
        ap::TOMAHAWK => hache(id, 16.0, (bois(), 448.0), (7_000, 112.0, 44.0)),
        ap::PIOLET_ARETE => piolet(id),
        ap::COUTEAU => couteau(id),
        ap::BATTE => batte(id),
        ap::BATTE_LAQUEE => batte_laquee(id),
        ap::HARPON => harpon(id),
        ap::CLE_MECANICIEN => cle(id),
        it::TOMEGANE => longue_vue(id),
        ap::HANABI_VERT => fusee(id),
        ap::BALLE => balle(id),
        ap::PALET => palet(id),
        _ => return None,
    })
}

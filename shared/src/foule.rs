//! La foule : deux corps ne tiennent pas au meme endroit. Ils s'ecartent, et le plus leger cede le plus. Le serveur ecarte les betes et les
//! vehicules ; le jeu, son joueur : chacun ne bouge que ce qu'il mene.
use crate::mobs::{self as mk, Espece};
use glam::DVec3;

/// La place que tient un corps.
#[derive(Clone, Copy, Debug)]
pub struct Place {
    /// Ses pieds.
    pub pos: DVec3,
    /// La moitie de sa longueur, dans le sens ou il regarde (m) ; rien pour un corps debout : vu d'en haut, il est rond.
    pub ligne: DVec3,
    /// Ce qui l'entoure, de part et d'autre (m).
    pub rayon: f64,
    pub haut: f64,
    /// Ce qu'il pese (kg). L'infini ne bouge pas.
    pub kg: f64,
    /// En bois, en fer : il ne se serre pas.
    pub dur: bool,
}

/// A quelle vitesse on se degage d'un corps de son poids (m/s) : en insistant, on se faufile entre deux betes ; contre bien plus lourd que
/// soi, non. A travers un bordage non plus.
const SE_FAUFILE: f64 = 3.0;
const DUR: f64 = 8.0;
/// Deux betes qui se croisent dans un couloir finissent par passer.
const SE_CROISENT: f64 = 1.2;
/// La chair et la laine cedent un peu avant de pousser.
const MOU: f64 = 0.93;
/// Ce qu'un corps pousse d'un vehicule pose au sol (N), et la part de son poids que le sol en retient.
pub const POUSSEE: f64 = 350.0;
pub const FROTTE: f64 = 0.5;

/// Cette espece n'a pas de corps que l'on heurte : un effet, un dessin, un coussin, ce qui passe a travers les murs ; ou elle a ses lois a
/// elle (le Wyrm, l'Orochi, ce qui suit son horaire).
pub fn sans_corps(e: Espece) -> bool {
    mk::spectral(e) || mk::a_horaire(e) || matches!(e, mk::WYRM | mk::OROCHI | mk::MAKURA | mk::REISEKI | mk::ZABUTON | mk::YOROI_KAKE) || mk::size(e).0 < 0.02
}

impl Place {
    /// Un corps debout : sa demi-largeur, sa hauteur et son poids.
    pub fn debout(pos: DVec3, demi: f64, haut: f64, kg: f64) -> Place {
        Place { pos, ligne: DVec3::ZERO, rayon: demi, haut, kg, dur: false }
    }

    /// Une bete. Un petit tient la moitie de la place, et pese huit fois moins. La sazae-oni, elle, tient a son rocher.
    pub fn bete(e: Espece, pos: DVec3, (demi, haut): (f64, f64), petit: bool) -> Place {
        let (k, part) = if petit { (0.5, crate::masse::PETIT) } else { (1.0, 1.0) };
        Place::debout(pos, demi * k, haut * k, if e == mk::SAZAE_ONI { f64::INFINITY } else { crate::masse::poids(e) * part })
    }

    /// Un vehicule, et ce qu'il pese charge. Pose au sol, il faut pouvoir le faire glisser.
    pub fn vehicule(k: Espece, pos: DVec3, yaw: f64, kg: f64, pose: bool) -> Option<Place> {
        let (ligne, rayon) = match k {
            mk::BOAT | mk::CHEST_BOAT => (0.45, 0.58),
            mk::CANOE | mk::CANOE_LAQUE => (0.95, 0.42),
            mk::LUGE => (0.35, 0.28),
            mk::BOB => (1.1, 0.4),
            mk::CHARIOT => (1.1, 0.85),
            mk::MONTGOLFIERE => (0.0, 0.8),
            mk::BROUETTE => (0.35, 0.32),
            mk::CHARRETTE => (0.6, 0.55),
            // Contre un chariot de mine on s'appuie, d'une largeur de main ; c'est lui qui part (voir `wagons::cart_push`).
            k if mk::is_cart(k) => (0.0, 0.39),
            _ => return None,
        };
        let kg = if mk::is_cart(k) || pose && kg * crate::physics::G * FROTTE > POUSSEE { f64::INFINITY } else { kg };
        Some(Place { pos, ligne: DVec3::new(yaw.sin(), 0.0, yaw.cos()) * ligne, rayon, haut: mk::size(k).1, kg, dur: true })
    }

    /// Jusqu'ou il va, de part et d'autre de son milieu (m).
    pub fn envergure(&self) -> f64 {
        self.rayon + self.ligne.length()
    }
}

/// Ce que pese un vehicule vide (kg).
pub fn vide(k: Espece) -> f64 {
    mk::vehicle_item(k).map_or(50.0, |i| crate::pesee::kilos(&crate::items::Stack::new(i, 1)))
}

/// Les deux points les plus proches de deux lignes, vues d'en haut.
fn proches(a: &Place, b: &Place) -> (DVec3, DVec3) {
    let plat = |v: DVec3| DVec3::new(v.x, 0.0, v.z);
    let (pa, pb) = (plat(a.pos) - a.ligne, plat(b.pos) - b.ligne);
    let (da, db, r) = (a.ligne * 2.0, b.ligne * 2.0, pa - pb);
    let (aa, bb, f) = (da.length_squared(), db.length_squared(), db.dot(r));
    let (s, t) = if aa < 1e-12 && bb < 1e-12 {
        (0.0, 0.0)
    } else if aa < 1e-12 {
        (0.0, (f / bb).clamp(0.0, 1.0))
    } else if bb < 1e-12 {
        ((-da.dot(r) / aa).clamp(0.0, 1.0), 0.0)
    } else {
        let (c, d) = (da.dot(r), da.dot(db));
        let n = aa * bb - d * d;
        let s = if n > 1e-9 { ((d * f - c * bb) / n).clamp(0.0, 1.0) } else { 0.5 };
        let t = (d * s + f) / bb;
        // Hors de la seconde ligne : on revient a son bout, et la premiere le rejoint.
        if t < 0.0 {
            ((-c / aa).clamp(0.0, 1.0), 0.0)
        } else if t > 1.0 {
            (((d - c) / aa).clamp(0.0, 1.0), 1.0)
        } else {
            (s, t)
        }
    };
    (pa + da * s, pb + db * t)
}

/// Ces deux corps se touchent-ils ? Dans quel sens le premier sort de l'autre, et de combien (m). `germe` depart ceux qui sont au meme
/// point.
pub fn touche(a: &Place, b: &Place, germe: u32) -> Option<(DVec3, f64)> {
    let contact = (a.rayon + b.rayon) * if a.dur || b.dur { 1.0 } else { MOU };
    let (d, loin) = (a.pos - b.pos, a.envergure() + b.envergure());
    if d.x.abs() >= loin || d.z.abs() >= loin || a.pos.y >= b.pos.y + b.haut || b.pos.y >= a.pos.y + a.haut {
        return None;
    }
    // Qui arrive d'en haut dans une barque y entre : son bordage ne le rejette pas.
    let entre = |x: &Place, v: &Place| v.dur && !x.dur && x.pos.y > v.pos.y + v.haut * 0.45;
    if entre(a, b) || entre(b, a) {
        return None;
    }
    let (pa, pb) = proches(a, b);
    let l = pa.distance(pb);
    if l >= contact {
        return None;
    }
    let sens = [pa - pb, DVec3::new(d.x, 0.0, d.z)].into_iter().find(|v| v.length_squared() > 1e-10).map_or_else(
        || {
            let t = germe as f64 * 2.399_963;
            DVec3::new(libm::sin(t), 0.0, libm::cos(t))
        },
        DVec3::normalize,
    );
    Some((sens, contact - l))
}

/// De combien chacun des deux recule en un temps `dt`. `joueur` : l'un des deux en est un.
pub fn ecarter(a: &Place, b: &Place, germe: u32, joueur: bool, dt: f64) -> Option<[DVec3; 2]> {
    let (sens, fond) = touche(a, b, germe)?;
    let part = |x: &Place, y: &Place| match (x.kg.is_infinite(), y.kg.is_infinite()) {
        (true, _) => 0.0,
        (_, true) => 1.0,
        _ => y.kg / (x.kg + y.kg),
    };
    let recul = |part: f64| {
        let vite = if a.dur || b.dur {
            DUR
        } else if joueur {
            SE_FAUFILE * (1.0 + part)
        } else {
            SE_CROISENT
        };
        part * fond.min(vite * dt)
    };
    Some([sens * recul(part(a, b)), -sens * recul(part(b, a))])
}

/// Deux barques qui se heurtent : ce que leurs vitesses deviennent. Le bois rend un peu du choc.
pub fn heurt(a: &Place, b: &Place, sens: DVec3, va: DVec3, vb: DVec3) -> Option<[DVec3; 2]> {
    let vers = (va - vb).dot(sens);
    let (ia, ib) = (1.0 / a.kg, 1.0 / b.kg);
    if vers >= 0.0 || ia + ib <= 0.0 {
        return None;
    }
    let j = -1.2 * vers / (ia + ib);
    Some([va + sens * (j * ia), vb - sens * (j * ib)])
}

/// Ces deux joueurs se poussent-ils, d'apres la regle `collisions` de leurs equipes ? (0 toujours, 1 jamais, 2 seulement entre eux,
/// 3 seulement les autres.) Une bete n'a pas d'equipe.
pub fn se_poussent(a: Option<(&str, u8)>, b: Option<(&str, u8)>) -> bool {
    let regles = [a, b].map(|e| e.map_or(0, |e| e.1));
    let siens = a.is_some() && a.map(|e| e.0) == b.map(|e| e.0);
    !regles.contains(&1) && !(siens && regles.contains(&3)) && (siens || !regles.contains(&2))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bete(e: Espece, x: f64, z: f64) -> Place {
        Place::bete(e, DVec3::new(x, 0.0, z), mk::size(e), false)
    }

    /// Deux betes au meme endroit partent chacune de son cote ; la grue s'ecarte du cerf bien plus que lui d'elle.
    #[test]
    fn le_plus_leger_cede_le_plus() {
        let (a, b) = (bete(mk::COW, 2.5, 0.5), bete(mk::COW, 2.5, 0.5));
        let [da, db] = ecarter(&a, &b, 7, false, 0.05).unwrap();
        assert!(da.length() > 0.01 && (da + db).length() < 1e-9, "{da:?} {db:?}");
        let (cerf, grue) = (bete(mk::COW, 0.0, 0.0), bete(mk::CHICKEN, 0.4, 0.0));
        let [dc, dg] = ecarter(&cerf, &grue, 7, false, 0.05).unwrap();
        assert!(dc.x < 0.0 && dg.x > 3.0 * -dc.x, "{dc:?} {dg:?}");
        // Cote a cote, ou l'un sur le dos de l'autre, ils ne se genent pas.
        assert!(touche(&bete(mk::COW, 0.0, 0.0), &bete(mk::COW, 0.95, 0.0), 0).is_none());
        let dessus = Place { pos: DVec3::new(0.0, mk::size(mk::COW).1, 0.0), ..grue };
        assert!(touche(&cerf, &dessus, 0).is_none());
    }

    /// On se faufile entre des betes de son poids ; un ours, non, ni un petit train de betes plus lourdes.
    #[test]
    fn on_ne_traverse_pas_plus_lourd_que_soi() {
        let moi = Place::debout(DVec3::new(0.0, 0.0, -0.3), 0.3, 1.8, 75.0);
        let recul = |kg: f64| -ecarter(&moi, &Place::debout(DVec3::ZERO, 0.5, 1.5, kg), 0, true, 0.01).unwrap()[0].z / 0.01;
        assert!(recul(75.0) < 3.0, "un homme : {}", recul(75.0));
        assert!(recul(400.0) > 4.4, "un ours : {}", recul(400.0));
        assert!(recul(f64::INFINITY) > 5.9);
    }

    /// Un canoe est long et etroit ; qui saute dedans n'en est pas rejete, et un bateau echoue ne se pousse pas du ventre.
    #[test]
    fn une_coque_est_longue_et_dure() {
        let canoe = |x: f64, z: f64, yaw: f64| Place::vehicule(mk::CANOE, DVec3::new(x, 0.0, z), yaw, 23.0, false).unwrap();
        let homme = |x: f64, y: f64, z: f64| Place::debout(DVec3::new(x, y, z), 0.3, 1.8, 75.0);
        assert!(touche(&homme(0.75, 0.0, 0.0), &canoe(0.0, 0.0, 0.0), 0).is_none(), "contre son flanc");
        assert!(touche(&homme(0.0, 0.0, 1.5), &canoe(0.0, 0.0, 0.0), 0).is_some(), "dans sa proue");
        assert!(touche(&homme(0.0, 0.4, 0.0), &canoe(0.0, 0.0, 0.0), 0).is_none(), "il saute dedans");
        // Deux canoes en croix, bord a bord, bout a bout.
        assert!(touche(&canoe(0.0, 0.0, 0.0), &canoe(0.2, 0.0, 1.57), 0).unwrap().1 > 0.8);
        assert!(touche(&canoe(0.0, 0.0, 0.0), &canoe(0.9, 0.0, 0.0), 0).is_none());
        assert!(touche(&canoe(0.0, 0.0, 0.0), &canoe(0.0, 2.6, 0.0), 0).is_some() && touche(&canoe(0.0, 0.0, 0.0), &canoe(0.0, 2.8, 0.0), 0).is_none());
        let echoue = |k: Espece, kg: f64| Place::vehicule(k, DVec3::ZERO, 0.0, kg, true).unwrap().kg;
        assert!(echoue(mk::BOAT, vide(mk::BOAT)).is_infinite() && echoue(mk::CANOE, vide(mk::CANOE)).is_finite() && echoue(mk::LUGE, vide(mk::LUGE)) < 10.0);
    }

    /// Qui marche contre un chariot s'y appuie de toute sa force (voir `wagons::cart_push`) sans y entrer, leger ou lourd, et quel que soit le
    /// nombre d'images par seconde.
    #[test]
    fn on_pousse_un_chariot_en_marchant() {
        for (k, images) in [(mk::CART, 30.0), (mk::CART, 60.0), (mk::CART, 144.0), (mk::LOCO_PACIFIQUE, 60.0)] {
            let c = Place::vehicule(k, DVec3::ZERO, 0.0, vide(k), true).unwrap();
            let mut moi = Place::debout(DVec3::new(0.0, 0.0, -1.5), 0.3, 1.8, 75.0);
            for _ in 0..images as usize {
                moi.pos.z += 4.3 / images;
                moi.pos += ecarter(&moi, &c, 0, true, 1.0 / images).map_or(DVec3::ZERO, |e| e[0]);
            }
            assert!((moi.pos.z + 0.69).abs() < 0.01, "{k} a {images} images : {}", moi.pos.z);
        }
    }

    /// Un canoe lance sur une barque lui donne de son elan, et la masse en mouvement reste la meme.
    #[test]
    fn deux_barques_se_heurtent() {
        let a = Place::vehicule(mk::CANOE, DVec3::new(0.0, 0.0, -1.5), 0.0, 100.0, false).unwrap();
        let b = Place::vehicule(mk::BOAT, DVec3::new(0.0, 0.0, 0.8), 0.0, 300.0, false).unwrap();
        let (sens, _) = touche(&a, &b, 0).unwrap();
        let [va, vb] = heurt(&a, &b, sens, DVec3::Z * 2.0, DVec3::ZERO).unwrap();
        assert!((100.0 * va.z + 300.0 * vb.z - 200.0).abs() < 1e-9 && vb.z > va.z && vb.z > 0.5, "{va:?} {vb:?}");
        assert!(heurt(&a, &b, sens, va, vb).is_none(), "elles s'eloignent");
    }

    #[test]
    fn les_equipes_disent_qui_se_pousse() {
        let (r, v) = (|k| Some(("rouge", k)), |k| Some(("verte", k)));
        assert!(se_poussent(None, None) && se_poussent(r(0), v(0)) && !se_poussent(r(1), None) && !se_poussent(None, r(1)));
        assert!(se_poussent(r(2), r(2)) && !se_poussent(r(2), v(0)) && !se_poussent(None, r(2)));
        assert!(!se_poussent(r(3), r(3)) && se_poussent(r(3), v(0)) && se_poussent(r(3), None));
    }
}

//! Ce qui vole : une fleche, une lance, une boule de neige, une fiole. Chacune part a la vitesse que l'arc ou le bras sait lui donner d'apres
//! son poids ; l'air la freine comme le carre de sa vitesse, d'autant moins qu'elle est lourde et fine ; l'eau, huit cents fois plus dense,
//! l'arrete en quelques metres, et ce qui est plus leger qu'elle y remonte. Le serveur et le client suivent la meme loi, et qui tire sait ou
//! viser. (Les boules de feu et les rafales des contes ne sont pas de ce monde : elles n'en relevent pas.)
use crate::apport as ap;
use crate::mobs::Espece;
use crate::physics::G;
use glam::DVec3;

/// Un corps qui vole : son poids (kg), la surface qu'il oppose a l'air (m2, son coefficient compris), sa densite (kg/L).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Jet {
    pub kg: f64,
    pub traine: f64,
    pub rho: f64,
}

/// Ce que vaut ce genre de projectile. `None` : il ne suit pas les lois d'ici.
pub fn de(kind: Espece) -> Option<Jet> {
    let j = |kg: f64, traine: f64, rho: f64| Some(Jet { kg, traine, rho });
    match kind {
        // La boule de feu, la lance qui revient a son maitre, la rafale, les boules des contes, la balle de la sazae-oni, l'Œil et les fusees.
        1 | 4 | 11..=20 => None,
        // Une fleche : trente grammes, huit millimetres de fut, un fer et trois plumes.
        0 => j(0.03, 1.1e-4, 0.9),
        // Une lance : deux metres et demi de chene, un fer ; elle file dans l'eau bien mieux qu'une pierre.
        2 => j(2.2, 1.5e-3, 1.1),
        3 => j(0.25, 2.0e-3, 7.8),
        // Une fiole de terre et ce qu'elle tient ; une boule de neige tassee ; un oeuf ; une perle.
        5 | 9 => j(0.8, 3.5e-3, 1.4),
        6 => j(0.06, 1.5e-3, 0.45),
        7 => j(0.06, 7.0e-4, 1.05),
        8 => j(0.04, 4.0e-4, 2.7),
        // Un crachat.
        10 => j(0.01, 3.0e-4, 1.0),
        ap::TOMAHAWK => j(0.7, 1.2e-2, 2.0),
        // Une balle de baseball ; un fer a cheval ; la pierre des bergers ; le palet du hornuss.
        ap::BALLE => j(0.145, 1.5e-3, 0.75),
        ap::FER_LANCER => j(0.45, 5.0e-3, 7.8),
        ap::PIERRE_BERGER => j(20.0, 2.5e-2, 2.65),
        ap::PALET => j(0.078, 1.0e-3, 1.2),
        ap::HARPON => j(3.0, 4.0e-3, 2.0),
        ap::FER_BALEINE => j(3.5, 4.0e-3, 2.0),
        _ => j(0.3, 3.0e-3, 1.5),
    }
}

/// L'air au niveau de la mer, et l'eau (kg/m3).
const AIR: f64 = 1.2;
const EAU: f64 = 1000.0;
/// Un tick, en secondes.
const TIC: f64 = 0.05;
/// Au bout de ce temps (s), un jet qui n'a rien touche est perdu.
pub const VOL: f64 = 20.0;

/// La vitesse d'un jet apres `dt` secondes sous la pesanteur `g`, dans l'air ou dans l'eau.
pub fn pas(kind: Espece, v: DVec3, g: f64, eau: bool, dt: f64) -> DVec3 {
    let Some(j) = de(kind) else { return v };
    let frein = 0.5 * if eau { EAU } else { AIR } * j.traine / j.kg;
    // (Dans l'eau, il faut aussi pousser celle que l'on deplace.)
    let g = if eau { g * (j.rho - 1.0) / (j.rho + 0.5) } else { g };
    v / (1.0 + frein * v.length() * dt) - DVec3::Y * g * dt
}

/// Ce qu'un bras exerce met dans un jet (J), et ce que pese la part du bras qui part avec (kg).
const EFFORT: f64 = 300.0;
const MEMBRE: f64 = 0.7;
/// La vitesse (m/s) a laquelle on jette tant de kilos : une balle a cent kilometres a l'heure, une lance a cinquante, une enclume devant ses
/// pieds.
pub fn bras(kg: f64) -> f64 {
    (2.0 * EFFORT / (kg.max(0.0) + MEMBRE)).sqrt()
}
/// Le geste de qui pose ou jette devant soi, sans forcer, tant de kilos.
pub fn lache(dir: DVec3, kg: f64) -> DVec3 {
    let v = bras(kg).min(6.0);
    (dir + DVec3::Y * 0.25) * v
}

/// La direction ou viser pour qu'un jet parti de `de` a la vitesse `v` touche `but` : il tombe en route, l'air le freine, on vise plus haut.
/// (Hors de portee : a quarante-cinq degres, au mieux.)
pub fn vise(kind: Espece, de: DVec3, but: DVec3, v: f64) -> DVec3 {
    let d = but - de;
    let plat = d.x.hypot(d.z);
    if plat < 0.5 || v < 1.0 {
        return d.normalize_or_zero();
    }
    let sens = DVec3::new(d.x, 0.0, d.z) / plat;
    let vers = |a: f64| sens * a.cos() + DVec3::Y * a.sin();
    let mut hausse = d.y.atan2(plat);
    for _ in 0..8 {
        // La hauteur ou il passe a cette distance.
        let (mut p, mut w) = (DVec3::ZERO, vers(hausse) * v);
        let (mut x, mut y) = (0.0, None);
        for _ in 0..400 {
            w = pas(kind, w, G, false, TIC);
            let avant = (x, p.y);
            p += w * TIC;
            x = p.dot(sens);
            if x >= plat {
                y = Some(avant.1 + (p.y - avant.1) * (plat - avant.0) / (x - avant.0));
                break;
            }
            if p.y < d.y - 60.0 {
                break;
            }
        }
        let manque = y.map_or(plat, |y| d.y - y);
        if manque.abs() < 0.02 {
            break;
        }
        hausse = (hausse + manque * hausse.cos().powi(2) / plat).clamp(-1.5, std::f64::consts::FRAC_PI_4);
    }
    vers(hausse)
}

/// La vitesse qui mene un jet de `a` a `b` en `t` secondes, l'air compris.
pub fn mene(kind: Espece, a: DVec3, b: DVec3, t: f64) -> DVec3 {
    let n = (t / TIC).round().max(1.0);
    let mut v = (b - a) / t + DVec3::Y * G * t / 2.0;
    for _ in 0..6 {
        let (mut p, mut w) = (a, v);
        for _ in 0..n as u32 {
            w = pas(kind, w, G, false, TIC);
            p += w * TIC;
        }
        v += (b - p) / (n * TIC);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{self as it, Stack};

    /// Ou il retombe a la hauteur d'ou il est parti, et en combien de temps.
    fn portee(kind: Espece, v: f64, angle: f64) -> (f64, f64) {
        let a = angle.to_radians();
        let (mut p, mut w, mut t) = (DVec3::ZERO, DVec3::new(0.0, a.sin(), a.cos()) * v, 0.0);
        while p.y >= 0.0 && t < 60.0 {
            w = pas(kind, w, G, false, TIC);
            p += w * TIC;
            t += TIC;
        }
        (p.z, t)
    }

    /// Un arc fort porte a deux cents metres ; on lance une balle a cinquante, une lance a vingt, la pierre des bergers devant soi.
    #[test]
    fn chaque_jet_porte_comme_en_vrai() {
        let (arc, temps) = portee(0, 60.0, 45.0);
        assert!((180.0..300.0).contains(&arc) && (6.0..VOL).contains(&temps), "fleche : {arc:.0} m en {temps:.1} s");
        let main = |kind, kg| portee(kind, bras(kg), 42.0).0;
        let (balle, lance, pierre) = (main(ap::BALLE, 0.145), main(2, 2.2), main(ap::PIERRE_BERGER, 20.0));
        assert!((42.0..75.0).contains(&balle), "balle : {balle:.0} m");
        assert!((16.0..28.0).contains(&lance), "lance : {lance:.0} m");
        assert!((1.5..5.0).contains(&pierre), "pierre : {pierre:.1} m");
        // Une fleche garde l'essentiel de son elan a cinquante metres ; une boule de neige en a perdu la moitie.
        let reste = |kind, v: f64| {
            let (mut w, mut x) = (DVec3::Z * v, 0.0);
            while x < 50.0 {
                w = pas(kind, w, 0.0, false, TIC);
                x += w.z * TIC;
            }
            w.z / v
        };
        assert!((0.82..0.95).contains(&reste(0, 60.0)) && (0.35..0.6).contains(&reste(6, 27.0)), "{} {}", reste(0, 60.0), reste(6, 27.0));
    }

    /// L'eau arrete une fleche en deux metres, une lance en quelques-uns ; la fleche y remonte, le kunai y coule.
    #[test]
    fn l_eau_arrete_les_jets() {
        let dans = |kind, v: f64| {
            let (mut w, mut p) = (DVec3::Z * v, DVec3::ZERO);
            for _ in 0..100 {
                w = pas(kind, w, G, true, TIC);
                p += w * TIC;
            }
            (p.z, w.y)
        };
        let (fleche, lance, kunai) = (dans(0, 60.0), dans(2, 14.0), dans(3, 25.0));
        assert!(fleche.0 < 4.0 && fleche.1 > 0.0, "{fleche:?}");
        assert!((2.0..14.0).contains(&lance.0) && lance.1 < 0.0, "{lance:?}");
        assert!(kunai.0 < 3.0 && kunai.1 < -0.5, "{kunai:?}");
    }

    /// Qui vise touche, de pres comme de loin, plus haut ou plus bas.
    #[test]
    fn qui_vise_touche() {
        for (kind, v) in [(0, 60.0), (0, 32.0), (2, bras(2.2)), (6, 27.0)] {
            for but in [DVec3::new(3.0, 0.0, 2.0), DVec3::new(-8.0, 2.0, 6.0), DVec3::new(0.0, -4.0, 14.0)] {
                let (mut p, mut w) = (DVec3::ZERO, vise(kind, DVec3::ZERO, but, v) * v);
                let mut pres = f64::MAX;
                for _ in 0..200 {
                    w = pas(kind, w, G, false, TIC);
                    for _ in 0..50 {
                        p += w * TIC / 50.0;
                        pres = pres.min(p.distance(but));
                    }
                }
                assert!(pres < 0.15, "{kind} a {v} vers {but} : {pres}");
            }
        }
        // Hors de portee, il tire au plus loin.
        let loin = vise(2, DVec3::ZERO, DVec3::Z * 300.0, 14.0);
        assert!((loin.y - std::f64::consts::FRAC_1_SQRT_2).abs() < 0.01, "{loin}");
        let (a, b) = (DVec3::new(0.0, 1.7, 0.0), DVec3::new(3.0, 1.1, 18.0));
        let (mut p, mut w) = (a, mene(ap::BALLE, a, b, 1.2));
        for _ in 0..24 {
            w = pas(ap::BALLE, w, G, false, TIC);
            p += w * TIC;
        }
        assert!(p.distance(b) < 0.01, "{p}");
    }

    /// Leurs poids sont ceux des objets que l'on tient.
    #[test]
    fn les_jets_pesent_ce_que_pesent_les_objets() {
        let mut faux = Vec::new();
        for (kind, id) in [
            (0, it::ARROW),
            (0, it::TIPPED_ARROW),
            (0, it::HOTARU_YA),
            (2, it::YARI),
            (3, it::KUNAI),
            (5, it::SPLASH_POTION),
            (6, it::SNOWBALL),
            (7, it::EGG),
            (ap::TOMAHAWK, ap::TOMAHAWK),
            (ap::BALLE, ap::BALLE),
            (ap::FER_LANCER, ap::FER_LANCER),
            (ap::PIERRE_BERGER, ap::PIERRE_BERGER),
            (ap::HARPON, ap::HARPON),
            (ap::FER_BALEINE, ap::FER_BALEINE),
        ] {
            let (a, b) = (de(kind).unwrap().kg, crate::pesee::kilos(&Stack::new(id, 1)));
            if !(0.5..2.0).contains(&(a / b)) {
                faux.push(format!("{} : {a} kg en vol, {b} kg en main", it::name(id)));
            }
        }
        assert!(faux.is_empty(), "{faux:#?}");
    }
}

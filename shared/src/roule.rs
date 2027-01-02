//! Ce qui roule : ce qu'une roue frotte selon le sol, ce que l'air et l'eau lui prennent, et l'allure de qui tire.
//!
//! Un chariot a roues cerclees de fer demande 9 % de son poids sur du gravier, 12,5 % sur un pre, 16 % sur une terre cultivee (Tillers
//! International, 2002, des roues de soixante-six centimetres) ; de plus grandes frottent moins, comme la racine de leur diametre. Le meme
//! guide : un attelage tire tout le jour dix a douze pour cent de son poids, et bien plus un court moment.
use crate::apport as ap;
use crate::blocks::{self as bl, B};
use crate::mobs::{self as mk, Espece};
use crate::physics::G;
use crate::props as pr;

/// La roue des mesures (m).
const MESUREE: f64 = 0.66;
/// La roue d'un chariot bache ou d'une charrette, celle d'une brouette (m).
pub const GRANDE: f64 = 1.15;
pub const PETITE: f64 = 0.38;

/// La part de son poids que frotte sur ce sol une roue cerclee de fer, de `d` metres.
pub fn frottement(sol: B, d: f64) -> f64 {
    let f = match sol {
        bl::GRAVEL | crate::tsuika::MICHI => 0.09,
        bl::GRASS => 0.125,
        bl::SAND | bl::AKASUNA | ap::SABLE_CORAIL => 0.30,
        bl::FARMLAND | bl::DORO => 0.16,
        _ if bl::friction(sol) > 0.9 => 0.02,
        _ => match pr::props(sol).map_or(pr::T_AUCUN, |p| p.tool) {
            pr::T_PIOCHE | pr::T_HACHE => 0.025,
            // La terre, l'argile, la neige.
            pr::T_PELLE => 0.14,
            _ => 0.125,
        },
    };
    f * (MESUREE / d).sqrt()
}

/// Ce que l'air prend a un corps large d'un metre (N par (m/s)2), et l'eau a ce qui y trempe a demi.
pub const AIR: f64 = 0.6;
pub const EAU: f64 = 120.0;

/// La vitesse qui reste apres `dt` secondes sans que rien ne pousse : `kg` roulent, les roues frottent `part` de leur poids, et ce qui est
/// devant freine comme le carre de la vitesse.
pub fn ralentit(v: f64, kg: f64, part: f64, devant: f64, dt: f64) -> f64 {
    (v / (1.0 + devant * v * dt / kg) - part * G * dt).max(0.0)
}

/// La vitesse apres `dt` secondes de machine ou de bete : sa puissance (W), et ce qu'elle peut pousser au plus (N).
pub fn pousse(v: f64, kg: f64, watts: f64, newtons: f64, dt: f64) -> f64 {
    v + (watts / v.max(0.1)).min(newtons) / kg * dt
}

/// Ce que donne une bete de trait : trois watts par kilo, le temps d'un trajet (un cheval, deux chevaux-vapeur) ; d'un coup de collier, le
/// tiers de son poids.
pub const BETE_W: f64 = 3.0;
pub const COLLIER: f64 = 0.35;
/// Son trot (m/s) ; une vache, un bison vont au pas, allonge.
pub fn trot(e: Espece) -> f64 {
    if mk::equine(mk::base(e)) { 3.6 } else { 1.8 }
}

/// Ce que donne un homme qui tire longtemps (W), et son pas (m/s).
const HOMME_W: f64 = 200.0;
const PAS: f64 = 1.4;

/// La part de son allure que garde celui qui mene une brouette ou une charrette chargee de `kg`, sur ce sol : une route porte une demi-tonne,
/// un pre la retient, le sable la cloue.
pub fn allure_attelee(k: Espece, kg: f64, sol: B) -> f64 {
    let part = (kg / crate::rangement::du_vehicule(k).map_or(1.0, |d| d.charge)).clamp(0.0, 1.0);
    // La brouette pese sur les bras ; la charrette est en equilibre sur son essieu.
    let (bras, roue) = if k == mk::BROUETTE { (0.92 - 0.34 * part, PETITE) } else { (0.92 - 0.12 * part, GRANDE) };
    let retient = frottement(sol, roue) * (crate::foule::vide(k) + kg) * G;
    bras * (HOMME_W / (retient * PAS)).clamp(0.12, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Le sol decide : la pierre porte, le chemin et le gravier aussi, l'herbe retient, le sable encore plus ; une grande roue passe mieux.
    #[test]
    fn le_sol_retient_la_roue() {
        let f = |b: B| frottement(b, MESUREE);
        let l = [bl::STONE, crate::tsuika::MICHI, bl::GRASS, bl::DIRT, bl::SAND].map(f);
        assert!(l[0] < l[1] && l[1] < l[2] && l[2] < l[3] && l[3] < l[4], "{l:?}");
        assert!(frottement(bl::PLANKS, MESUREE) < 0.03 && frottement(bl::GRASS, GRANDE) < 0.1);
        assert!(frottement(bl::GRASS, PETITE) > 0.15);
    }

    /// Une charrette vide ne se sent presque pas ; une demi-tonne se mene sur une route, peine sur l'herbe, et le sable l'arrete presque.
    #[test]
    fn une_route_change_tout() {
        let a = |kg: f64, b: B| allure_attelee(mk::CHARRETTE, kg, b);
        assert!(a(0.0, bl::GRASS) > 0.9);
        assert!(a(500.0, bl::STONE) > 0.7 && a(500.0, bl::STONE) > 2.0 * a(500.0, bl::GRASS), "{} {}", a(500.0, bl::STONE), a(500.0, bl::GRASS));
        assert!(a(500.0, bl::SAND) < a(500.0, bl::GRASS) && a(500.0, bl::SAND) > 0.05);
        assert!(a(200.0, bl::GRASS) > a(500.0, bl::GRASS));
        let b = |kg: f64| allure_attelee(mk::BROUETTE, kg, bl::GRASS);
        assert!(b(0.0) > 0.85 && (0.3..0.7).contains(&b(120.0)), "{}", b(120.0));
    }

    /// Lance a trois metres par seconde, un wagonnet roule des dizaines de metres sur ses rails, et un plus lourd va plus loin.
    #[test]
    fn un_wagonnet_roule_longtemps() {
        let loin = |kg: f64| {
            let (mut v, mut x) = (3.0, 0.0);
            while v > 0.0 {
                v = ralentit(v, kg, 0.01, AIR, 0.05);
                x += v * 0.05;
            }
            x
        };
        let (vide, plein) = (loin(60.0), loin(400.0));
        assert!((25.0..46.0).contains(&vide) && plein > vide, "{vide} {plein}");
    }
}

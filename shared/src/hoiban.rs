//! L'orientation (D14a) : la boussole hōi-ban, la pierre d'aimant jishaku-ishi, la boussole des ames, l'horloge
//! wadokei et la longue-vue tōmegane (CompassItem, LodestoneTracker, RecoveryCompassItem, ClockItem,
//! SpyglassItem de Minecraft 26.3).
//! - Le **hōi-ban** montre le point d'apparition du monde, a la surface seulement ; ailleurs son aiguille tourne
//!   folle. Frotte contre une **jishaku-ishi**, il s'y aimante : il montre alors cette pierre, dans le monde ou elle
//!   est ; si la pierre disparait, il s'affole (il garde la memoire de la place). Une pile n'en aimante qu'un.
//! - La **boussole des ames** montre le lieu de sa derniere mort, dans le monde ou l'on est mort ; sinon elle tourne.
//! - Le **wadokei** montre l'heure du jour, a la surface seulement : une aiguille sur un cadran aux douze heures,
//!   midi en haut, minuit en bas ; ailleurs elle tourne.
//! - La **tōmegane** grossit dix fois tant qu'on la porte a l'oeil (voir le client).
//!
//! Parure (`Stack::art`) d'un hōi-ban aimante : bits 0-24 x + 2^24, 25-49 z + 2^24, 50-58 y, 59-60 le monde (ses deux
//! premiers bits ; les autres dans `Stack::plus`), bit 61 la pierre est encore la, bit 62 aimante.
use crate::blocks::B;

/// La jishaku-ishi, apres la glycine.
pub const JISHAKU: B = crate::glycine::END;
/// Fin (exclue).
pub const END: B = JISHAKU + 1;

const OFF: i64 = 1 << 24;
const TRACKED: u64 = 1 << 61;
const LODESTONE: u64 = 1 << 62;
/// Une pierre de la Terre : ses bits se lisent autrement (voir `lodestone_art`).
const TERRE: u64 = 1 << 63;
const HAUT: i32 = 1 << 24;

/// La parure d'un hōi-ban aimante a la pierre `pos` du monde `dim`, et sa suite.
pub fn lodestone_art(pos: [i32; 3], dim: crate::terre::Terre) -> (u64, u32) {
    // Sur la Terre, les places vont bien plus loin : x sur 28 bits, z sur 30, y dans la suite.
    if crate::terre::globe(dim) {
        return (pos[0].max(0) as u64 & (1 << 28) - 1 | (pos[2].max(0) as u64 & (1 << 30) - 1) << 28 | TERRE | TRACKED | LODESTONE, (pos[1] + HAUT) as u32);
    }
    let x = ((pos[0] as i64 + OFF).clamp(0, (1 << 25) - 1)) as u64;
    let z = ((pos[2] as i64 + OFF).clamp(0, (1 << 25) - 1)) as u64;
    let y = (pos[1].clamp(0, 511)) as u64;
    (x | z << 25 | y << 50 | ((dim & 3) as u64) << 59 | TRACKED | LODESTONE, dim >> 2)
}

/// La pierre d'un hōi-ban aimante : (place, monde, encore la).
pub fn lodestone_of(art: u64, plus: u32) -> Option<([i32; 3], crate::terre::Terre, bool)> {
    if art & LODESTONE == 0 {
        return None;
    }
    if art & TERRE != 0 {
        let p = [(art & (1 << 28) - 1) as i32, plus as i32 - HAUT, (art >> 28 & (1 << 30) - 1) as i32];
        return Some((p, crate::terre::GLOBE, art & TRACKED != 0));
    }
    let x = (art & ((1 << 25) - 1)) as i64 - OFF;
    let z = ((art >> 25) & ((1 << 25) - 1)) as i64 - OFF;
    let y = ((art >> 50) & 511) as i32;
    Some(([x as i32, y, z as i32], ((art >> 59) & 3) as u32 | plus << 2, art & TRACKED != 0))
}

/// La meme parure, la pierre perdue.
pub fn lost(art: u64) -> u64 {
    art & !TRACKED
}

/// L'angle de l'aiguille qui montre `to` a qui est en `from` et regarde selon `yaw` : 0 droit devant, positif vers
/// la droite (en radians).
pub fn bearing(from: [f64; 3], yaw: f64, to: [f64; 3]) -> f64 {
    let (dx, dz) = (to[0] - from[0], to[2] - from[2]);
    let ahead = dx * yaw.sin() + dz * yaw.cos();
    let right = -dx * yaw.cos() + dz * yaw.sin();
    right.atan2(ahead)
}

/// La meme dans ce monde : sur la Terre, `to` est peut-etre sur une autre face, et l'aiguille suit le plus court chemin.
pub fn bearing_en(dim: crate::terre::Terre, from: [f64; 3], yaw: f64, to: [f64; 3]) -> f64 {
    if !crate::terre::globe(dim) {
        return bearing(from, yaw, to);
    }
    bearing([0.0; 3], yaw, crate::planete::globe::vers(from.into(), to.into()).to_array())
}

/// L'aiguille qui s'affole, au temps `t` (en secondes) : elle tourne vite, en hesitant.
pub fn spin(t: f64) -> f64 {
    t * 7.0 + (t * 2.3).sin() * 1.6
}

/// L'aiguille du wadokei pour l'heure `time` (fraction du jour, 0 au lever du soleil) : midi en haut, minuit en bas,
/// tournant comme le soleil.
pub fn clock(time: f64) -> f64 {
    (time - 0.25) * std::f64::consts::TAU
}

/// Ce que montre une aiguille : le point vise (et le monde ou il est), ou rien (elle s'affole).
pub fn target(id: crate::items::Id, art: u64, plus: u32, (spawn, pays): ([i32; 3], crate::terre::Terre), death: Option<[i32; 4]>) -> Option<([i32; 3], crate::terre::Terre)> {
    use crate::items::{HOIBAN, TAMASHII_HOIBAN};
    match id {
        HOIBAN => match lodestone_of(art, plus) {
            Some((p, d, true)) => Some((p, d)),
            Some(_) => None,
            None => Some((spawn, pays)),
        },
        TAMASHII_HOIBAN => death.map(|d| ([d[0], d[1], d[2]], d[3] as crate::terre::Terre)),
        _ => None,
    }
}

/// L'angle de l'aiguille d'un hōi-ban, d'une boussole des ames ou d'un wadokei pour un joueur en `pos` dans le monde
/// `dim`, qui regarde selon `yaw`, a l'heure `time` et au temps `t` (pour l'affolement). None pour un autre objet.
#[allow(clippy::too_many_arguments)]
pub fn needle(id: crate::items::Id, (art, plus): (u64, u32), pos: [f64; 3], yaw: f64, dim: crate::terre::Terre, spawn: ([i32; 3], crate::terre::Terre), death: Option<[i32; 4]>, time: f64, t: f64) -> Option<f64> {
    use crate::items::{HOIBAN, TAMASHII_HOIBAN, WADOKEI};
    match id {
        WADOKEI => Some(if crate::terre::jour(dim) { clock(time) } else { spin(t) }),
        // Sur la Terre, une boussole montre le vrai nord (lot S3 du plan) ; aimantee, sa pierre.
        HOIBAN if crate::terre::globe(dim) && lodestone_of(art, plus).is_none() => Some(yaw - crate::planete::globe::nord(pos[0], pos[2])),
        HOIBAN | TAMASHII_HOIBAN => Some(match target(id, art, plus, spawn, death) {
            Some((p, d)) if d == dim => bearing_en(dim, pos, yaw, [p[0] as f64 + 0.5, p[1] as f64, p[2] as f64 + 0.5]),
            _ => spin(t),
        }),
        _ => None,
    }
}

/// Le grossissement de la tōmegane (le champ de vision multiplie par 0,1).
pub const ZOOM: f64 = 0.1;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{HOIBAN, TAMASHII_HOIBAN, WADOKEI};

    /// J3 : sur la Terre, une pierre d'aimant garde sa place, si loin qu'elle soit, et l'aiguille y mene par-dessus les aretes.
    #[test]
    fn l_aiguille_passe_les_aretes() {
        use crate::planete::globe as g;
        let globe = crate::terre::GLOBE;
        for p in [[5 * g::PAS + 77, -6000, 8 * g::PAS_COUCHE + 5], [12, 8848, 3]] {
            let (art, plus) = lodestone_art(p, globe);
            assert_eq!(lodestone_of(art, plus), Some((p, globe, true)));
            assert_eq!(lodestone_of(lost(art), plus), Some((p, globe, false)));
        }
        // De Zermatt, Tokyo est au nord-est ; de l'autre cote d'une arete, la pierre est droit devant.
        let place = |la, lo| { let (x, z) = g::colonne_de(la, lo); [x, 0.0, z] };
        let ici = place(46.02, 7.75);
        let a = bearing_en(globe, ici, g::nord(ici[0], ici[2]), place(35.68, 139.77)).to_degrees();
        assert!((20.0..60.0).contains(&a), "{a}");
        let ici = [(g::COTE - 10) as f64, 0.0, 4_000_000.0];
        let la = g::traverser(glam::DVec3::new((g::COTE + 10) as f64, 0.0, 4_000_000.0), 0.0).unwrap().pos;
        assert!(bearing_en(globe, ici, std::f64::consts::FRAC_PI_2, la.to_array()).abs() < 0.2);
    }

    /// D14a : la parure aimantee, l'angle de l'aiguille, l'horloge, ce que montre chaque objet.
    #[test]
    fn the_needles_point_the_way() {
        let (art, plus) = lodestone_art([-1234, 70, 98765], 1);
        assert_eq!(plus, 0, "les mondes du Japon tiennent dans la parure, comme avant");
        assert_eq!(lodestone_of(art, 0), Some(([-1234, 70, 98765], 1, true)));
        assert_eq!(lodestone_of(lost(art), 0), Some(([-1234, 70, 98765], 1, false)));
        assert_eq!(lodestone_of(0, 0), None);
        // N'importe quel monde, si grand que soit son numero.
        for dim in [2, 3, 4, 200, crate::terre::LIBRES, crate::terre::LIBRES + 999] {
            let (art, plus) = lodestone_art([-1234, 70, 98765], dim);
            if !crate::terre::globe(dim) {
                assert_eq!(lodestone_of(art, plus), Some(([-1234, 70, 98765], dim, true)), "monde {dim}");
            }
        }
        // Face a +z (lacet 0) : devant, a droite (-x), derriere.
        let o = [0.0; 3];
        assert!(bearing(o, 0.0, [0.0, 0.0, 10.0]).abs() < 1e-9);
        assert!((bearing(o, 0.0, [-10.0, 0.0, 0.0]) - std::f64::consts::FRAC_PI_2).abs() < 1e-9);
        assert!((bearing(o, 0.0, [0.0, 0.0, -10.0]).abs() - std::f64::consts::PI).abs() < 1e-9);
        // Tourne vers +x : la cible en +x est devant.
        assert!(bearing(o, std::f64::consts::FRAC_PI_2, [10.0, 0.0, 0.0]).abs() < 1e-9);
        // Le wadokei : midi en haut, minuit en bas.
        assert!(clock(0.25).abs() < 1e-9 && (clock(0.75) - std::f64::consts::PI).abs() < 1e-9);
        // Le hōi-ban montre le point d'apparition a la surface, s'affole ailleurs ; aimante, sa pierre.
        let spawn = [0, 64, 10];
        let spawn = (spawn, 0);
        assert_eq!(target(HOIBAN, 0, 0, spawn, None), Some(spawn));
        assert_eq!(target(HOIBAN, 0, 0, (spawn.0, 4), None), Some((spawn.0, 4)), "né aux USA, l'aiguille y mène");
        assert_eq!(target(HOIBAN, art, 0, spawn, None), Some(([-1234, 70, 98765], 1)));
        assert_eq!(target(HOIBAN, lost(art), 0, spawn, None), None);
        assert_eq!(target(TAMASHII_HOIBAN, 0, 0, spawn, None), None);
        assert_eq!(target(TAMASHII_HOIBAN, 0, 0, spawn, Some([5, 6, 7, 2])), Some(([5, 6, 7], 2)));
        let n = needle(HOIBAN, (0, 0), [0.5, 64.0, 0.5], 0.0, 0, spawn, None, 0.0, 0.0).unwrap();
        assert!(n.abs() < 1e-9, "le point d'apparition droit devant");
        assert_eq!(needle(HOIBAN, (0, 0), [0.5, 64.0, 0.5], 0.0, 1, spawn, None, 0.0, 3.0), Some(spin(3.0)), "a Yomi, elle s'affole");
        assert_eq!(needle(WADOKEI, (0, 0), o, 0.0, 0, spawn, None, 0.25, 0.0), Some(0.0));
        assert_eq!(needle(crate::items::ARROW, (0, 0), o, 0.0, 0, spawn, None, 0.25, 0.0), None);
        // Les recettes ; le cristal de roche rend ses eclats de suishō.
        use crate::items::{self as it, Stack};
        let grid = |cells: [crate::items::Id; 9]| cells.map(|id| (id != 0).then(|| Stack::new(id, 1))).to_vec();
        let (i, r) = (it::IRON_INGOT, it::IRON_NUGGET);
        // Une aiguille aimantee sur son pivot, sous un verre ; une horloge de laiton et son ressort.
        assert_eq!(crate::craft::result(&grid([crate::blocks::GLASS as it::Id, 0, 0, r, 0, 0, it::COPPER_NUGGET, 0, 0])).map(|s| s.id), Some(HOIBAN));
        let g = it::COPPER_INGOT;
        assert_eq!(crate::craft::result(&grid([0, g, 0, g, r, g, 0, g, 0])).map(|s| s.id), Some(WADOKEI));
        let (e, c) = (it::HIBIKI, HOIBAN);
        assert_eq!(crate::craft::result(&grid([e, e, e, e, c, e, e, e, e])).map(|s| s.id), Some(TAMASHII_HOIBAN));
        let sc = crate::ishi::block(crate::ishi::ISHIGAKI_SCULPTE) as it::Id;
        assert_eq!(crate::craft::result(&grid([sc, sc, sc, sc, i, sc, sc, sc, sc])).map(|s| s.id), Some(JISHAKU as it::Id));
        let cu = it::COPPER_INGOT;
        assert_eq!(crate::craft::result(&grid([0, it::SUISHO, 0, 0, cu, 0, 0, cu, 0])).map(|s| s.id), Some(it::TOMEGANE));
        let mut rng = crate::util::Rng::new(5);
        let pick = it::TOOL_BASE;
        assert_eq!(it::drops_by(crate::blocks::CRYSTAL, 0, &mut rng, crate::ench::Ench::NONE, Some(pick)), vec![Stack::new(it::SUISHO, 4)]);
        assert_eq!(it::drops_by(crate::blocks::CRYSTAL, 0, &mut rng, crate::ench::Ench::NONE, None), vec![Stack::new(it::SUISHO, 2)]);
        assert_eq!(it::max_stack(it::TOMEGANE), 1);
    }
}

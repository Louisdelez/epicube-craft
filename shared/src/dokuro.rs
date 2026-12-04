//! Le crane de gashadokuro (le crane de squelette wither de Minecraft 26.3, WitherSkullBlock et
//! WitherWallSkullBlock) : une tete d'un demi-bloc, charbonneuse, aux orbites creuses.
//! - Le gashadokuro abattu par un joueur le laisse une fois sur quarante (plus 1 % par niveau de Butin).
//! - Pose sur un sol (ou sous un plafond), il regarde celui qui le pose, en seize directions (meta : bits 0-3) ;
//!   contre un cote, il s'y adosse (bit 4, et bits 0-1 : sa face, celles de `signal::index4`). Il tient sans appui.
//! - Il se porte sur la tete (sans armure) : les gashadokuro voient deux fois moins loin qui le porte.
//! - Trois cranes au-dessus de quatre sable des ames en T font naitre Orochi (voir `orochi`).
//! - 1 de durete, 1 de resistance, sans outil ; le poussoir le detruit.
use crate::blocks::B;

/// Le crane de gashadokuro.
pub const GASHA: B = crate::jubako::END;
/// Fin (exclue) des cranes.
pub const END: B = GASHA + 1;
/// Adosse a un cote (bit 4 de la meta).
pub const WALL: u8 = 16;

/// Un crane.
pub fn is(b: B) -> bool {
    (GASHA..END).contains(&b)
}

/// La meta d'un crane pose au sol, tourne vers `toward` (le vecteur du crane vers celui qui le pose).
pub fn floor_meta(toward: [f64; 3]) -> u8 {
    let a = toward[0].atan2(toward[2]);
    ((a / (std::f64::consts::TAU / 16.0)).round() as i32).rem_euclid(16) as u8
}

/// La meta d'un crane adosse : la face (de `signal::index4`) vers laquelle il regarde.
pub fn wall_meta(face4: u8) -> u8 {
    WALL | (face4 & 3)
}

/// La face (de 0 a 5, celles de `blocks::tile`) que regarde son visage : au sol, la plus proche de ses seize
/// directions.
pub fn front(m: u8) -> usize {
    if m & WALL != 0 {
        [0, 1, 4, 5][(m & 3) as usize]
    } else {
        // 0 : +z, 4 : +x, 8 : -z, 12 : -x.
        [4, 0, 5, 1][(((m & 15) + 2) / 4 % 4) as usize]
    }
}

/// Sa boite, en blocs : au sol 8 x 8 x 8 au milieu ; adosse, contre le bloc derriere lui, a mi-hauteur.
pub fn boxes(m: u8) -> Vec<[f32; 6]> {
    let px = |b: [f32; 6]| b.map(|v| v / 16.0);
    if m & WALL == 0 {
        return vec![px([4.0, 0.0, 4.0, 12.0, 8.0, 12.0])];
    }
    let b = match m & 3 {
        // Il regarde vers +x : adosse au bloc a -x.
        0 => [0.0, 4.0, 4.0, 8.0, 12.0, 12.0],
        1 => [8.0, 4.0, 4.0, 16.0, 12.0, 12.0],
        2 => [4.0, 4.0, 0.0, 12.0, 12.0, 8.0],
        _ => [4.0, 4.0, 8.0, 12.0, 12.0, 16.0],
    };
    vec![px(b)]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// D13f : seize directions au sol, quatre au mur ; le visage vers la bonne face ; la boite contre le mur.
    #[test]
    fn the_skull_faces_its_maker() {
        assert_eq!(floor_meta([0.0, 0.0, 1.0]), 0);
        assert_eq!(floor_meta([1.0, 0.0, 0.0]), 4);
        assert_eq!(floor_meta([0.0, 0.0, -1.0]), 8);
        assert_eq!(floor_meta([-1.0, 0.0, 0.0]), 12);
        assert_eq!(floor_meta([1.0, 0.0, 1.0]), 2);
        assert_eq!((front(0), front(4), front(8), front(12), front(15)), (4, 0, 5, 1, 4));
        assert_eq!((front(wall_meta(0)), front(wall_meta(3))), (0, 5));
        assert_eq!(boxes(wall_meta(2))[0], [0.25, 0.25, 0.0, 0.75, 0.75, 0.5]);
        assert_eq!(boxes(5)[0][4], 0.5);
    }
}

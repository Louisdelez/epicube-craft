//! Le bonsho, la cloche du village (BellBlock, posee au sol) : deux montants de bois, une traverse, la cloche de
//! bronze suspendue. Un clic droit ou un signal la fait sonner : les villageois a 32 blocs courent se cacher a leur
//! futon. Les villageois s'y retrouvent l'apres-midi (le lieu de rassemblement).
use crate::copper::facing;

/// Les boites en seiziemes, pour une cloche tournee vers le nord-sud (`m & 3` = 2) : montants, traverse, cloche, levre.
pub const POSTS: [[f32; 6]; 2] = [[0.0, 0.0, 6.0, 2.0, 16.0, 10.0], [14.0, 0.0, 6.0, 16.0, 16.0, 10.0]];
pub const BEAM: [f32; 6] = [2.0, 13.0, 7.0, 14.0, 15.0, 9.0];
pub const BELL: [f32; 6] = [5.0, 6.0, 5.0, 11.0, 13.0, 11.0];
pub const LIP: [f32; 6] = [4.0, 4.0, 4.0, 12.0, 6.0, 12.0];
/// Ce qui arrete et ce qu'on vise : la largeur des montants, sur dix seiziemes d'epaisseur.
pub const HULL: [f32; 6] = [0.0, 0.0, 4.0, 16.0, 16.0, 12.0];

/// Les villageois qui l'entendent : a 32 blocs.
pub const HEARING: f64 = 32.0;

/// Une boite en seiziemes, tournee selon la cloche.
pub fn turned(b: [f32; 6], m: u8) -> [f32; 6] {
    facing(b.map(|v| v / 16.0), m & 3)
}

/// Le volume qui arrete.
pub fn hull(m: u8) -> [f32; 6] {
    turned(HULL, m)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_frame_turns_with_the_bell() {
        // Vers l'est, les montants passent du cote nord et sud.
        let a = turned(POSTS[0], 2);
        let b = turned(POSTS[0], 1);
        assert!(a[0] < 0.2 && a[2] > 0.3);
        assert!(b[2] < 0.2 || b[5] > 0.8);
        assert_eq!(hull(0)[1], 0.0);
    }
}

//! Les blocs qui manquaient encore (G7, Minecraft 26.3) :
//! - le sceau et la dalle de sumi-ishi (polished_blackstone_button, polished_blackstone_pressure_plate) : comme le
//!   sceau hanko (20 ticks) et la dalle de sanctuaire (les etres vivants seulement), de sumi-ishi poli ;
//! - le chemin de terre battue (dirt_path, PathBlock) : la pelle le trace sur l'herbe ou la terre sous de l'air ;
//!   haut de 15/16 ; un bloc plein pose dessus le refait terre ; casse, il rend de la terre ;
//! - le dōdan rouge (red_shrub, BushBlock) : un buisson rouge de la foret tachetee, qui tient sur la terre, se
//!   casse d'un coup et se rend lui-meme ; l'engrais en pose un autre a cote ;
//! - les gama-tōrō (les lumieres de grenouille, froglight) : lumiere 15, poses selon un axe comme un tronc ; le gama
//!   qui avale un petit yogan-nuppeppo en laisse un de sa robe (temperee : ocre, froide : vert, chaude : nacre).
use crate::blocks::B;

/// Le sceau de sumi-ishi, apres les blocs des ames.
pub const SUMI_BUTTON: B = crate::tamashii::END;
/// La dalle de sumi-ishi (meta : bit 0, enfoncee).
pub const SUMI_PLATE: B = SUMI_BUTTON + 1;
/// Le chemin de terre battue.
pub const MICHI: B = SUMI_BUTTON + 2;
/// Le dōdan rouge.
pub const DODAN: B = SUMI_BUTTON + 3;
/// Les trois gama-tōrō : ocre, vert, nacre (meta : l'axe, comme un tronc).
pub const GAMA_TORO: B = SUMI_BUTTON + 4;
/// Fin (exclue).
pub const END: B = SUMI_BUTTON + 7;

/// La hauteur du chemin (15/16).
pub const PATH_HEIGHT: f32 = 15.0 / 16.0;

/// Un gama-tōrō.
pub fn is_froglight(b: B) -> bool {
    (GAMA_TORO..GAMA_TORO + 3).contains(&b)
}

/// Le gama-tōrō que laisse un gama de cette robe (`mobs::gama`) : temperee ocre, froide vert, chaude nacre.
pub fn froglight_of(variant: u8) -> B {
    use crate::mobs::gama as gv;
    match variant {
        gv::COLD => GAMA_TORO + 1,
        gv::WARM => GAMA_TORO + 2,
        _ => GAMA_TORO,
    }
}

/// La tuile d'une face. Faces : 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z.
pub fn tile(b: B, m: u8, f: usize) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    let sumi = || crate::ishi::FAMS[crate::ishi::SUMI_POLI].tiles[0];
    Some(match b {
        SUMI_BUTTON | SUMI_PLATE => sumi(),
        MICHI if f == 2 => t::G7_TILES + 1,
        MICHI if f == 3 => t::DIRT,
        MICHI => t::G7_TILES + 2,
        DODAN => t::G7_TILES,
        _ if is_froglight(b) => t::G7_TILES + 3 + (b - GAMA_TORO) as crate::blocks::Tile + if crate::woods::log_end(m, f) { 0 } else { 3 },
        _ => return None,
    })
}

/// Le nom d'un de ces blocs.
pub fn name(b: B) -> Option<&'static str> {
    Some(match b {
        SUMI_BUTTON => "Sceau de sumi-ishi",
        SUMI_PLATE => "Dalle de sumi-ishi",
        MICHI => "Chemin de terre battue",
        DODAN => "Dōdan rouge",
        x if x == GAMA_TORO => "Gama-tōrō ocre",
        x if x == GAMA_TORO + 1 => "Gama-tōrō vert",
        x if x == GAMA_TORO + 2 => "Gama-tōrō nacré",
        _ => return None,
    })
}

/// La pelle trace un chemin sur ce bloc (ShovelItem.FLATTENABLES), s'il a de l'air au-dessus.
pub fn flattens(b: B) -> bool {
    use crate::blocks::*;
    matches!(b, GRASS | DIRT | ARETSUCHI | FUYODO | KINSHI | NE_TSUCHI)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn froglights_follow_the_frog() {
        use crate::mobs::gama as gv;
        assert_eq!([gv::TEMPERATE, gv::COLD, gv::WARM].map(froglight_of), [GAMA_TORO, GAMA_TORO + 1, GAMA_TORO + 2]);
        assert!((SUMI_BUTTON..END).all(|b| name(b).is_some() && tile(b, 0, 2).is_some()));
        assert_eq!(crate::blocks::emit(GAMA_TORO + 1, 0), 15);
        assert!(crate::blocks::is_button(SUMI_BUTTON) && crate::blocks::is_plate(SUMI_PLATE) && !crate::blocks::is_wood_plate(SUMI_PLATE));
    }

    /// G8 : la Fortune du gravier, du bloc de braise et de la blende ; le chemin, le daiza et la meule a leurs mesures ;
    /// le kido abaisse entre deux murets ; le basalte selon son axe.
    #[test]
    fn g8_numbers_like_minecraft() {
        use crate::blocks::*;
        use crate::ench::{Ench, FORTUNE, SILK_TOUCH};
        use crate::items::{drops_with, FLINT};
        let mut rng = crate::util::Rng::new(5);
        let flint = |rng: &mut crate::util::Rng, lv: u8| (0..20_000).filter(|_| drops_with(GRAVEL, 0, rng, Ench::NONE.with(FORTUNE, lv)).iter().any(|s| s.id == FLINT)).count() as f64 / 20_000.0;
        let (f0, f1, f2, f3) = (flint(&mut rng, 0), flint(&mut rng, 1), flint(&mut rng, 2), flint(&mut rng, 3));
        assert!((f0 - 0.1).abs() < 0.01 && (f1 - 1.0 / 7.0).abs() < 0.012 && (f2 - 0.25).abs() < 0.012 && f3 == 1.0, "{f0} {f1} {f2} {f3}");
        for _ in 0..500 {
            let n = drops_with(EMBER, 0, &mut rng, Ench::NONE.with(FORTUNE, 3))[0].n;
            assert!((2..=4).contains(&n), "braise : {n}");
            // La blende rend son minerai de zinc, un par bloc, comme les autres.
            let v = drops_with(VOLT_ORE, 0, &mut rng, Ench::NONE)[0];
            assert_eq!((v.id, v.n), (crate::apport::ZINC_BRUT, 1));
        }
        assert_eq!(drops_with(VOLT_ORE_LIT, 0, &mut rng, Ench::NONE.with(SILK_TOUCH, 1))[0].id, VOLT_ORE as crate::items::Id);
        assert_eq!(drops_with(EMBER, 0, &mut rng, Ench::NONE.with(SILK_TOUCH, 1))[0].id, EMBER as crate::items::Id);
        let none = |_: i32, _: i32| (AIR, 0);
        assert_eq!(boxes_in(MICHI, 0, true, none), vec![[0.0, 0.0, 0.0, 1.0, PATH_HEIGHT, 1.0]]);
        assert_eq!(boxes_in(crate::jingu::DAIZA, 0, true, none), vec![[0.0, 0.0, 0.0, 1.0, 13.0 / 16.0, 1.0]]);
        assert_eq!(boxes_in(crate::jingu::DAIZA, crate::jingu::EYE, false, none).len(), 2);
        assert!(!opaque(MICHI) && crate::props::props(ABYSS_PORTAL).is_some_and(|p| p.hardness < 0.0));
        // La meule : au sol la roue en haut, au plafond en bas, au mur loin du mur.
        let wheel = |m: u8| boxes_in(TOISHI, m, true, none)[4];
        assert_eq!((wheel(0)[1], wheel(0)[4]), (0.25, 1.0));
        assert_eq!((wheel(2 << 2)[1], wheel(2 << 2)[4]), (0.0, 0.75));
        let w = wheel(1 << 2 | 2);
        assert_eq!((w[2], w[5]), (0.25, 1.0), "au mur, la roue s'ecarte vers +z");
        // Le kido entre deux murets.
        let gate = crate::woods::gate(0);
        let walled = |dx: i32, _dz: i32| if dx != 0 { (crate::ishi::id(crate::ishi::ISHIGAKI, crate::ishi::WALL).unwrap_or(AIR), 0) } else { (AIR, 0) };
        let (free, low) = (boxes_in(gate, 2 << DOOR_FACING, false, none), boxes_in(gate, 2 << DOOR_FACING, false, walled));
        assert!((free[0][1] - low[0][1] - 3.0 / 16.0).abs() < 1e-6, "abaisse de trois seiziemes");
        assert_eq!((tile(BASALT, 0, 2), tile(BASALT, crate::woods::AXIS_X, 2)), (t::G8_TILES, t::BASALT));
    }
}

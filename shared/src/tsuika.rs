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
pub fn tile(b: B, m: u8, f: usize) -> Option<u16> {
    use crate::blocks::t;
    let sumi = || crate::ishi::FAMS[crate::ishi::SUMI_POLI].tiles[0];
    Some(match b {
        SUMI_BUTTON | SUMI_PLATE => sumi(),
        MICHI if f == 2 => t::G7_TILES + 1,
        MICHI if f == 3 => t::DIRT,
        MICHI => t::G7_TILES + 2,
        DODAN => t::G7_TILES,
        _ if is_froglight(b) => t::G7_TILES + 3 + (b - GAMA_TORO) as u16 + if crate::woods::log_end(m, f) { 0 } else { 3 },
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
}

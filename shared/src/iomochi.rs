//! L'io-mochi, le mochi de soufre (le sulfur cube de Minecraft 26.3) : les blocs qu'il avale et ce qu'ils lui
//! donnent. Un gros io-mochi avale un bloc plein ; il en prend la physique, selon la famille du bloc (son
//! archetype) : resistance au recul, rebond, frottement au sol, frein dans l'air, poussee d'un coup a l'horizontale
//! et a la verticale, et s'il flotte. Les valeurs sont celles du tableau des archetypes de Minecraft.
use crate::blocks::*;

/// La famille d'un bloc avale.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Arch {
    /// Le ballon de caoutchouc : bois, bambou.
    Bouncy,
    /// La balle de golf : citrouilles, pasteques, mousse, nori, wara.
    FastFlat,
    /// Le palet : la neige.
    FastSliding,
    /// La terre des ames : le sable des ames.
    HighResistance,
    /// L'explosif.
    Explosive,
    /// Le ballon de plage : la laine.
    Light,
    /// Le ballon : terres, boue, argile, charbon, os, poudre de beton.
    Regular,
    /// La pierre : roches, briques, minerais, terre cuite, beton.
    SlowBouncy,
    /// Le medecine-ball : les metaux.
    SlowFlat,
    /// La pierre de curling : les champignons geants, le mycelium.
    SlowSliding,
    /// Le collant : la cire.
    Sticky,
    /// G23 : le chaud : la roche ardente ; un ballon qui brule d'un point qui le touche.
    Hot,
}

/// La physique d'un archetype.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Phys {
    /// Resistance au recul (negative : il part plus loin).
    pub resist: f64,
    /// Ce qu'il garde de sa vitesse en rebondissant.
    pub bounce: f64,
    /// Le frottement au sol, en part de l'ordinaire.
    pub friction: f64,
    /// Le frein dans l'air, en part de l'ordinaire.
    pub drag: f64,
    /// La poussee d'un coup, a l'horizontale et a la verticale.
    pub push: f64,
    pub lift: f64,
    /// Il flotte.
    pub floats: bool,
}

const fn p(resist: f64, bounce: f64, friction: f64, drag: f64, push: f64, lift: f64, floats: bool) -> Phys {
    Phys { resist, bounce, friction, drag, push, lift, floats }
}

/// Les valeurs du tableau des archetypes.
pub fn phys(a: Arch) -> Phys {
    match a {
        Arch::Bouncy => p(-2.0, 0.9, 0.3, 0.01, 0.4125, 0.105, true),
        Arch::FastFlat => p(-1.0, 0.5, 0.2, 0.01, 0.9125, 0.09, false),
        Arch::FastSliding => p(0.5, 0.1, 0.05, 0.01, 0.6625, 0.09, false),
        Arch::HighResistance => p(0.7, 0.2, 1.0, 0.01, 0.4125, 0.09, false),
        Arch::Explosive => p(-1.0, 0.5, 0.3, 0.3, 0.4125, 0.09, true),
        Arch::Light => p(-1.0, 1.0, 0.3, 1.8, 0.4125, 0.18, true),
        Arch::Regular | Arch::Hot => p(-1.0, 0.5, 0.3, 0.1, 0.4125, 0.09, true),
        Arch::SlowBouncy => p(0.4, 0.6, 0.3, 0.05, 0.4125, 0.24, false),
        Arch::SlowFlat => p(0.5, 0.4, 0.4, 0.1, 0.4125, 0.105, false),
        Arch::SlowSliding => p(0.8, 0.1, 0.05, 0.01, 0.4125, 0.09, false),
        Arch::Sticky => p(-2.0, 0.0, 2.0, 0.01, 0.4125, 0.09, false),
    }
}

/// La famille d'un bloc que l'io-mochi peut avaler (aucune : il ne l'avale pas). Les dalles, les marches et les
/// murets ne s'avalent pas.
pub fn arch(b: B) -> Option<Arch> {
    if crate::woods::is_pillar(b) || crate::woods::is_planks(b) || crate::woods::is_bamboo_block(b) || matches!(b, LOG | PLANKS) {
        return Some(Arch::Bouncy);
    }
    if b == WOOL || crate::dyes::wool_color(b).is_some() {
        return Some(Arch::Light);
    }
    if crate::dyes::powder_color(b).is_some() {
        return Some(Arch::Regular);
    }
    if crate::dyes::concrete_color(b).is_some() || crate::dyes::terracotta_color(b).is_some() || crate::dyes::glazed_color(b).is_some() {
        return Some(Arch::SlowBouncy);
    }
    if let Some(form) = crate::copper::form(b) {
        return matches!(form, crate::copper::BLOCK | crate::copper::CUT | crate::copper::CHISELED | crate::copper::BULB).then_some(Arch::SlowFlat);
    }
    if crate::ishi::form(b) == Some(crate::ishi::BLOCK) {
        return Some(Arch::SlowBouncy);
    }
    if crate::kinoko::is_block(b) || b == KINSHI {
        return Some(Arch::SlowSliding);
    }
    Some(match b {
        NORI_BLOCK | MOSS | HAIGOKE | KABOCHA | CARVED_KABOCHA | KABOCHA_LANTERN | SUIKA | WARA => Arch::FastFlat,
        SNOW_BLOCK => Arch::FastSliding,
        SOUL_SAND => Arch::HighResistance,
        EXPLOSIVE => Arch::Explosive,
        DIRT | GRASS | ARETSUCHI | NE_TSUCHI | DORO | DORO_KATAME | DORO_NE | NENDO | COAL_BLOCK | BONE_BLOCK => Arch::Regular,
        STONE | COBBLE | BRICK | SLATE | BASALT | OBSIDIAN | ABYSS_ROCK | ZENITH_STONE | CRYSTAL | SUYAKI | COAL_ORE | DIAMOND_ORE | VOLT_ORE | VOLT_ORE_LIT | GUNJO_ORE | DIAMOND_BLOCK | GUNJO_BLOCK | LAMP | OBSERVER => {
            Arch::SlowBouncy
        }
        IRON_BLOCK | GOLD_BLOCK | RAW_IRON_BLOCK | RAW_GOLD_BLOCK | RAW_COPPER_BLOCK | GOLD_ORE | IRON_ORE | COPPER_ORE | crate::maizokin::MAIZOKIN | COPPER_BLOCK | CUT_COPPER | CHISELED_COPPER | COPPER_BULB => Arch::SlowFlat,
        WAX_BLOCK => Arch::Sticky,
        crate::awa::ARDENT => Arch::Hot,
        _ => return None,
    })
}

/// L'etat montre d'un io-mochi : le bloc avale (0 : aucun), plus `LIT` si sa meche brule.
pub const LIT: i16 = 1 << 14;

/// Le bloc avale que montre son etat.
pub fn shown_block(state: i16) -> Option<B> {
    let b = (state.max(0) & (LIT - 1)) as B;
    (b != 0).then_some(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_have_their_archetype() {
        assert_eq!(arch(PLANKS), Some(Arch::Bouncy));
        assert_eq!(arch(WOOL), Some(Arch::Light));
        assert_eq!(arch(STONE), Some(Arch::SlowBouncy));
        assert_eq!(arch(IRON_BLOCK), Some(Arch::SlowFlat));
        assert_eq!(arch(EXPLOSIVE), Some(Arch::Explosive));
        assert_eq!(arch(WAX_BLOCK), Some(Arch::Sticky));
        assert_eq!(arch(SNOW_BLOCK), Some(Arch::FastSliding));
        assert_eq!(arch(DIRT), Some(Arch::Regular));
        assert_eq!(arch(crate::awa::ARDENT), Some(Arch::Hot));
        assert_eq!(phys(Arch::Hot), phys(Arch::Regular));
        // Ni le sable, ni le gravier, ni le bloc de volt (retires dans Minecraft), ni les dalles, ni l'air.
        assert_eq!(arch(SAND), None);
        assert_eq!(arch(GRAVEL), None);
        assert_eq!(arch(VOLT_BLOCK), None);
        assert_eq!(arch(STONE_SLAB), None);
        assert_eq!(arch(AIR), None);
        assert_eq!(shown_block(STONE as i16 | LIT), Some(STONE));
        assert!(phys(Arch::Light).drag > phys(Arch::Regular).drag && phys(Arch::Sticky).bounce == 0.0);
    }
}

//! Les pierres a ishi-mushi (les blocs infestes de Minecraft 26.3, InfestedBlock) : une pierre ou loge un ishi-mushi,
//! le ver de pierre (le poisson d'argent). Elle a l'air de la pierre qu'elle habite ; elle se casse deux fois plus vite
//! qu'elle, sans outil exige, et ne resiste guere aux explosions (0,75). Cassee sans Toucher de soie, elle ne rend rien
//! et libere son ishi-mushi (si la regle `doTileDrops` le permet) ; au Toucher de soie, elle rend la pierre hote, sans
//! ver. Un ishi-mushi oisif s'y glisse : la pierre voisine devient sienne.
//!
//! Sept hotes, comme dans Minecraft : la pierre, la pierre de muraille, les pierres d'ishigaki (les briques de pierre)
//! et leurs variantes moussue, fendue et sculptee, l'ardoise (l'ardoise des profondeurs).
use crate::blocks::{B, COBBLE, SLATE, STONE};

/// Le premier numero : les sept pierres se suivent, dans l'ordre de `hosts`.
pub const START: B = crate::blocks::BAKU_TAMAGO + 1;
pub const COUNT: B = 7;
pub const END: B = START + COUNT;

/// Les pierres hotes, dans l'ordre des numeros.
pub fn hosts() -> [B; COUNT as usize] {
    use crate::ishi::{block, ISHIGAKI, ISHIGAKI_FENDU, ISHIGAKI_MOUSSU, ISHIGAKI_SCULPTE};
    [STONE, COBBLE, block(ISHIGAKI), block(ISHIGAKI_MOUSSU), block(ISHIGAKI_FENDU), block(ISHIGAKI_SCULPTE), SLATE]
}

/// Vrai pour une pierre a ishi-mushi.
#[inline]
pub fn is(b: B) -> bool {
    (START..END).contains(&b)
}

/// La pierre qu'habite cette pierre a ishi-mushi.
pub fn host(b: B) -> Option<B> {
    is(b).then(|| hosts()[(b - START) as usize])
}

/// La pierre a ishi-mushi d'une pierre hote (InfestedBlock.isCompatibleHostBlock).
pub fn infested(host: B) -> Option<B> {
    hosts().iter().position(|h| *h == host).map(|i| START + i as B)
}

/// Les noms a l'ecran.
pub fn name(b: B) -> Option<&'static str> {
    const NAMES: [&str; COUNT as usize] = [
        "Pierre à ishi-mushi",
        "Pierre de muraille à ishi-mushi",
        "Pierres d'ishigaki à ishi-mushi",
        "Pierres d'ishigaki moussues à ishi-mushi",
        "Pierres d'ishigaki fendues à ishi-mushi",
        "Pierre d'ishigaki sculptée à ishi-mushi",
        "Ardoise à ishi-mushi",
    ];
    is(b).then(|| NAMES[(b - START) as usize])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_host_has_its_infested_stone() {
        for (i, h) in hosts().into_iter().enumerate() {
            let b = START + i as B;
            assert_eq!((infested(h), host(b)), (Some(b), Some(h)));
            assert!(crate::props::props(h).is_some() && crate::props::props(b).is_some());
            // Deux fois plus vite casse que son hote, 0,75 aux explosions, sans outil exige.
            let (p, q) = (crate::props::props(b).unwrap(), crate::props::props(h).unwrap());
            assert_eq!((p.hardness, p.resistance, p.needs_tool), (q.hardness / 2.0, 0.75, false));
            // Elle a l'air de sa pierre.
            assert!((0..6).all(|f| crate::blocks::tile(b, 0, f) == crate::blocks::tile(h, 0, f)));
        }
        assert_eq!(infested(crate::blocks::DIRT), None);
        assert!(name(START + 6).is_some() && name(END).is_none());
    }
}

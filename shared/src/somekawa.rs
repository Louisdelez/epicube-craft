//! Le cuir teint (G7 : DyedItemColor, ArmorDyeRecipe et CauldronInteraction.DYED_ITEM de Minecraft 26.3) :
//! - se teignent les quatre pieces de cuir, le bajo de cuir et l'armure d'okami (l'etiquette `dyeable`) ;
//! - a l'etabli, une piece et une a huit teintures (sans forme) : la couleur est la moyenne de celles des teintures
//!   et de la sienne si elle en a une, ramenee a l'eclat moyen des couleurs melangees ;
//! - le kama plein d'eau lave la couleur et baisse d'un niveau ;
//! - sans couleur, le cuir a sa teinte naturelle (0xA06540).
//! La couleur se garde dans la parure, au-dessus de la garniture maki-e : 24 bits a partir du bit 16, et le bit 40.
use crate::items::{self, Id, Slot, Stack};

/// Le bit qui dit qu'une piece est teinte.
pub const DYED: u64 = 1 << 40;
/// La teinte naturelle du cuir.
pub const LEATHER: u32 = 0xA06540;

/// Ce qui se teint.
pub fn dyeable(id: Id) -> bool {
    items::armor(id).is_some_and(|(_, tier)| tier == 0) || id == items::BAJO_BASE || id == items::OKAMI_YOROI
}

/// La couleur d'une piece, si elle est teinte.
pub fn color(st: &Stack) -> Option<u32> {
    (dyeable(st.id) && st.art & DYED != 0).then(|| (st.art >> 16 & 0xFF_FFFF) as u32)
}

/// La couleur montree : la sienne, ou celle du cuir nu (`LEATHER`) ; None pour ce qui ne se teint pas.
pub fn shown(st: &Stack) -> Option<u32> {
    dyeable(st.id).then(|| color(st).unwrap_or(LEATHER))
}

/// La piece teinte de `rgb`, garniture gardee.
pub fn with_color(st: Stack, rgb: u32) -> Stack {
    Stack { art: (st.art & !(DYED | 0xFF_FFFF << 16)) | DYED | (rgb as u64 & 0xFF_FFFF) << 16, ..st }
}

/// La piece lavee.
pub fn washed(st: Stack) -> Stack {
    Stack { art: st.art & !(DYED | 0xFF_FFFF << 16), ..st }
}

/// Ce qu'on dit aux joueurs de la couleur d'une piece portee : la couleur et le bit 24, 0 si elle n'est pas teinte.
pub fn code(st: Option<Stack>) -> u32 {
    st.and_then(|s| color(&s)).map_or(0, |c| c | 1 << 24)
}

/// La couleur d'un `code`, s'il y en a une.
pub fn rgb_of(code: u32) -> Option<[u8; 3]> {
    (code & 1 << 24 != 0).then(|| [(code >> 16) as u8, (code >> 8) as u8, code as u8])
}

/// Le melange (DyedItemColor.applyDyes) : la moyenne des couleurs, ramenee a leur eclat moyen.
pub fn mix(current: Option<u32>, dyes: &[u8]) -> u32 {
    let (mut sum, mut bright, mut n) = ([0u32; 3], 0u32, 0u32);
    let mut add = |rgb: u32| {
        let c = [rgb >> 16 & 255, rgb >> 8 & 255, rgb & 255];
        for k in 0..3 {
            sum[k] += c[k];
        }
        bright += c[0].max(c[1]).max(c[2]);
        n += 1;
    };
    if let Some(c) = current {
        add(c);
    }
    for d in dyes {
        add(crate::dyes::RGB[*d as usize & 15]);
    }
    if n == 0 {
        return current.unwrap_or(LEATHER);
    }
    let avg = sum.map(|s| s / n);
    let (level, top) = (bright / n, avg[0].max(avg[1]).max(avg[2]).max(1));
    let c = avg.map(|a| a * level / top);
    c[0] << 16 | c[1] << 8 | c[2]
}

/// La grille de l'etabli : une piece a teindre et une a huit teintures, rien d'autre (ArmorDyeRecipe).
pub fn craft(grid: &[Slot]) -> Option<Stack> {
    let mut piece = None;
    let mut dyes = Vec::new();
    for st in grid.iter().flatten() {
        if dyeable(st.id) {
            if piece.replace(*st).is_some() {
                return None;
            }
        } else if let Some(c) = crate::dyes::dye_color(st.id) {
            dyes.push(c);
        } else {
            return None;
        }
    }
    let piece = piece?;
    if dyes.is_empty() || dyes.len() > 8 {
        return None;
    }
    Some(with_color(Stack { n: 1, ..piece }, mix(color(&piece), &dyes)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dyes::{BLUE, RED, YELLOW};

    #[test]
    fn leather_takes_the_mixed_color() {
        let cap = items::armor_id(items::HEAD, 0);
        assert!(dyeable(cap) && dyeable(items::OKAMI_YOROI) && !dyeable(items::armor_id(items::HEAD, 2)));
        // Une seule teinture : sa couleur, telle quelle.
        let red = craft(&[Some(Stack::new(cap, 1)), Some(Stack::new(crate::dyes::dye(RED), 1)), None]).unwrap();
        assert_eq!(color(&red), Some(crate::dyes::RGB[RED as usize]));
        // Rouge et jaune : la moyenne, ramenee a l'eclat moyen des deux.
        let both = mix(None, &[RED, YELLOW]);
        assert_eq!(both, {
            let (a, b) = (crate::dyes::RGB[RED as usize], crate::dyes::RGB[YELLOW as usize]);
            let avg = [((a >> 16 & 255) + (b >> 16 & 255)) / 2, ((a >> 8 & 255) + (b >> 8 & 255)) / 2, ((a & 255) + (b & 255)) / 2];
            let level = (176 + 254) / 2;
            let top = avg[0].max(avg[1]).max(avg[2]);
            (avg[0] * level / top) << 16 | (avg[1] * level / top) << 8 | avg[2] * level / top
        });
        // Une piece deja teinte melange sa couleur ; la garniture reste ; le lavage l'ote.
        let trimmed = with_color(Stack { art: 0x0305, ..red }, crate::dyes::RGB[RED as usize]);
        let blue = craft(&[Some(trimmed), Some(Stack::new(crate::dyes::dye(BLUE), 1))]).unwrap();
        assert_eq!(blue.art & 0xFFFF, 0x0305);
        assert_eq!(color(&blue), Some(mix(Some(crate::dyes::RGB[RED as usize]), &[BLUE])));
        assert_eq!(washed(blue).art, 0x0305);
        assert_eq!(shown(&washed(blue)), Some(LEATHER));
        // Pas de teinture, ou autre chose dans la grille : rien.
        assert!(craft(&[Some(Stack::new(cap, 1))]).is_none());
        assert!(craft(&[Some(Stack::new(cap, 1)), Some(Stack::new(crate::dyes::dye(RED), 1)), Some(Stack::new(items::STICK, 1))]).is_none());
    }
}

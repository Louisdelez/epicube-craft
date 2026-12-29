//! G17 : les meirei-ban, les blocs de commande (CommandBlock, CommandBlockEntity, BaseCommandBlock de Minecraft 26.3),
//! le meirei-guruma (MinecartCommandBlock) et le shirabe-bō, le bâton de débogage (DebugStickItem) :
//! - trois blocs du créateur, qui ne se posent, ne s'ouvrent et ne se cassent qu'en créatif (et pour qui peut lancer
//!   les commandes) : l'impulsion (orange) lance sa commande une fois quand le ki arrive ; la répétition (violet) la
//!   lance à chaque tick tant qu'il est là ; la chaîne (vert) la lance quand le bloc qui pointe vers elle vient d'agir ;
//! - chacun regarde vers une des six faces (vers qui le pose) ; « conditionnel » : il n'agit que si le bloc dans son dos
//!   a réussi sa dernière commande ; « toujours actif » : il agit sans ki (une impulsion, une seule fois) ;
//! - la commande part du milieu du bloc ; le nombre de réussites se lit au comparateur ; la dernière réponse se garde
//!   si on la suit ; la règle `blocs_de_commande_actifs` les arrête, `sortie_blocs_de_commande` dit ce qu'ils font aux
//!   opérateurs, `longueur_max_commandes` borne une chaîne ;
//! - le meirei-guruma lance sa commande au plus tous les 4 ticks sur un rail activateur alimenté ;
//! - le shirabe-bō, en créatif : clic gauche, il passe à la propriété suivante du bloc visé ; clic droit, il en change
//!   la valeur (Maj : à rebours). Les propriétés sont celles de la meta du bloc (voir `states`).
use crate::blocks::B;
use crate::items::Id;

/// L'impulsion, la répétition, la chaîne, après le hoshi-momen (G10). Meta : bits 0-2 le regard (`signal::DIRS6`),
/// bit 3 conditionnel, bit 4 le ki reçu.
pub const MEIREI: B = crate::momen::END;
pub const MEIREI_KURI: B = MEIREI + 1;
pub const MEIREI_RENSA: B = MEIREI + 2;
/// Fin (exclue) des blocs.
pub const END: B = MEIREI + 3;

/// Le shirabe-bō et le meirei-guruma, après l'ema de l'ittan-momen.
pub const SHIRABE_BO: Id = crate::momen::ITEMS_END;
pub const GURUMA: Id = SHIRABE_BO + 1;
/// Fin (exclue) des objets.
pub const ITEMS_END: Id = GURUMA + 1;

pub const CONDITIONAL: u8 = 8;
pub const POWERED: u8 = 16;

/// Les trois modes, dans l'ordre du bouton de l'écran (Impulsion, Chaine, Repetition).
pub const IMPULSE: u8 = 0;
pub const CHAIN: u8 = 1;
pub const REPEAT: u8 = 2;
pub const MODES: [&str; 3] = ["Impulsion", "Chaîne", "Répétition"];

/// La longueur d'une commande (MAX_COMMAND_LENGTH… celle de l'écran : 32 500).
pub const MAX_LEN: usize = 32500;
/// Le meirei-guruma attend 4 ticks entre deux commandes (ACTIVATION_DELAY).
pub const CART_DELAY: u64 = 4;

pub fn is(b: B) -> bool {
    (MEIREI..END).contains(&b)
}

/// Le mode d'un bloc de commande.
pub fn mode(b: B) -> u8 {
    match b {
        MEIREI_RENSA => CHAIN,
        MEIREI_KURI => REPEAT,
        _ => IMPULSE,
    }
}

/// Le bloc d'un mode.
pub fn block(mode: u8) -> B {
    match mode {
        CHAIN => MEIREI_RENSA,
        REPEAT => MEIREI_KURI,
        _ => MEIREI,
    }
}

pub fn facing(m: u8) -> u8 {
    (m & 7).min(5)
}

pub fn conditional(m: u8) -> bool {
    m & CONDITIONAL != 0
}

pub fn meta(facing: u8, conditional: bool) -> u8 {
    facing.min(5) | if conditional { CONDITIONAL } else { 0 }
}

/// Ce qu'un bloc de commande porte (les champs de BaseCommandBlock), écrit en texte sur sa case.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Data {
    pub command: String,
    /// La dernière réponse, quand on la suit.
    pub last: String,
    /// « Toujours actif » (auto) ; suivre la réponse (trackOutput).
    pub auto: bool,
    pub track: bool,
    /// Le nombre de réussites de la dernière fois.
    pub success: i32,
    /// Le tick de la dernière commande (une seule par tick).
    pub ran: u64,
}

const SEP: char = '\u{1f}';

impl Data {
    pub fn decode(text: &str) -> Data {
        let mut d = Data { track: true, ..Default::default() };
        let mut parts = text.splitn(6, SEP);
        let flags = parts.next().unwrap_or("");
        if flags.is_empty() && !text.contains(SEP) {
            return d;
        }
        d.auto = flags.contains('a');
        d.track = flags.contains('t');
        d.success = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        d.ran = parts.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        d.last = parts.next().unwrap_or("").to_string();
        d.command = parts.next().unwrap_or("").to_string();
        d
    }

    pub fn encode(&self) -> String {
        let flags = format!("{}{}-", if self.auto { "a" } else { "" }, if self.track { "t" } else { "" });
        let clean = |s: &str| s.replace(SEP, " ");
        format!("{flags}{SEP}{}{SEP}{}{SEP}{}{SEP}{}", self.success, self.ran, clean(&self.last), clean(&self.command).chars().take(MAX_LEN).collect::<String>())
    }

    /// Ce que lit un comparateur (getAnalogOutputSignal).
    pub fn signal(&self) -> u8 {
        self.success.clamp(0, 15) as u8
    }
}

/// Le nom d'un de ces objets.
pub fn name(id: Id) -> Option<&'static str> {
    Some(match id {
        x if x == MEIREI as Id => "Meirei-ban (impulsion)",
        x if x == MEIREI_KURI as Id => "Meirei-ban (répétition)",
        x if x == MEIREI_RENSA as Id => "Meirei-ban (chaîne)",
        SHIRABE_BO => "Shirabe-bō",
        GURUMA => "Meirei-guruma",
        _ => return None,
    })
}

/// Les tuiles des blocs de commande : par mode, le devant, le dos, le flanc, le flanc conditionnel (sa flèche).
/// Faces : 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z, comme `signal::DIRS6`.
pub fn tile(b: B, m: u8, f: usize) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    if !is(b) {
        return None;
    }
    let base = mode(b) as crate::blocks::Tile * 4;
    let front = facing(m) as usize;
    let back = front ^ 1;
    Some(t::g17(if f == front {
        base
    } else if f == back {
        base + 1
    } else if conditional(m) {
        base + 3
    } else {
        base + 2
    }))
}

/// La petite image du shirabe-bō et du meirei-guruma.
pub fn icon(id: Id) -> Option<crate::blocks::Tile> {
    use crate::blocks::t;
    match id {
        SHIRABE_BO => Some(t::g17(12)),
        GURUMA => Some(t::g17(13)),
        _ => None,
    }
}

/// Les propriétés que le shirabe-bō sait changer sur un bloc : (nom, masque de la meta, valeurs possibles).
/// Les blocs à regard, à moitié, à étage, à âge ou à niveau ont les leurs ; les autres n'en ont qu'une, « meta »,
/// sur les quatre bits bas.
pub fn states(b: B) -> Vec<(&'static str, u8, u8)> {
    use crate::blocks::{self, Shape};
    if is(b) {
        return vec![("facing", 7, 6), ("conditional", CONDITIONAL, 2)];
    }
    if b == crate::blocks::AIR {
        return vec![];
    }
    match blocks::shape(b) {
        Shape::Slab => vec![("type", 3, 3)],
        Shape::Stairs => vec![("facing", 3, 4), ("half", 4, 2)],
        Shape::Cube if crate::woods::is_pillar(b) => vec![("axis", 3, 3)],
        _ => vec![("meta", 15, 16)],
    }
}

/// La valeur d'une propriété dans la meta (décalée sur le bit bas de son masque).
pub fn get(m: u8, mask: u8) -> u8 {
    (m & mask) >> mask.trailing_zeros()
}

/// La meta où la propriété prend la valeur suivante (ou précédente), parmi `count`.
pub fn cycle(m: u8, mask: u8, count: u8, back: bool) -> u8 {
    let v = get(m, mask);
    let n = count.max(1);
    let next = if back { (v + n - 1) % n } else { (v + 1) % n };
    (m & !mask) | ((next << mask.trailing_zeros()) & mask)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn command_blocks_keep_their_data() {
        let d = Data { command: "say bonjour".into(), last: "[12:00] ok".into(), auto: true, track: false, success: 3, ran: 77 };
        assert_eq!(Data::decode(&d.encode()), d);
        let blank = Data::decode("");
        assert!(blank.track && !blank.auto && blank.command.is_empty(), "un bloc neuf suit sa réponse");
        assert_eq!((mode(MEIREI), mode(MEIREI_RENSA), mode(MEIREI_KURI)), (IMPULSE, CHAIN, REPEAT));
        assert_eq!((block(CHAIN), block(REPEAT), block(IMPULSE)), (MEIREI_RENSA, MEIREI_KURI, MEIREI));
        assert_eq!((facing(meta(4, true)), conditional(meta(4, true))), (4, true));
        assert_eq!(Data { success: 40, ..Default::default() }.signal(), 15);
        assert_eq!(name(GURUMA), Some("Meirei-guruma"));
        // Le devant, le dos, un flanc conditionnel.
        use crate::blocks::t;
        assert_eq!(tile(MEIREI_KURI, meta(2, true), 2), Some(t::g17(8)));
        assert_eq!(tile(MEIREI_KURI, meta(2, true), 3), Some(t::g17(9)));
        assert_eq!(tile(MEIREI_KURI, meta(2, true), 0), Some(t::g17(11)));
    }

    #[test]
    fn the_debug_stick_cycles_states() {
        assert_eq!(cycle(0b0101, 3, 3, false), 0b0110);
        assert_eq!(cycle(0b0110, 3, 3, false), 0b0100, "trois valeurs : 2 revient à 0");
        assert_eq!(cycle(0b0100, 3, 3, true), 0b0110, "Maj : à rebours");
        assert_eq!(cycle(meta(5, false), 7, 6, false), meta(0, false));
        assert_eq!(get(meta(3, true), CONDITIONAL), 1);
    }
}

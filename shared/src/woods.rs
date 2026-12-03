//! Les essences de bois (les bois de Minecraft Java 26.3), chacune au nom d'un arbre du Japon :
//! - le hinoki, le cypres des charpentes (le chene) : le bois de tous les jours ;
//! - le sugi, le cedre des grandes forets (l'epicea) ;
//! - le shirakaba, le bouleau blanc des hauts plateaux (le bouleau) ;
//! - le kusu, le camphrier geant du sud (l'arbre de la jungle) ;
//! - le matsu, le pin rouge au tronc tordu (l'acacia) ;
//! - le keyaki, le zelkova sombre des bois profonds (le chene noir) ;
//! - le hirugi, le paletuvier des iles du sud (le paletuvier) ;
//! - le sakura, le cerisier (le cerisier) ;
//! - le yanagi, le saule blafard des revenants (le chene pale) ;
//! - le kaede, l'erable aux trois couleurs d'automne (le peuplier de la 26.3).
//!
//! Les blocs d'une essence sont ranges par forme, seize places par forme : numero = `START` + forme x 16 +
//! essence. Les blocs d'avant gardent leur numero : le tronc, les planches et la menuiserie de hinoki, le
//! feuillage et la pousse de sakura, le feuillage de sugi et le feuillage rouge de kaede.
use crate::blocks::{self, B};

/// Les essences.
pub const HINOKI: u8 = 0;
pub const SUGI: u8 = 1;
pub const SHIRAKABA: u8 = 2;
pub const KUSU: u8 = 3;
pub const MATSU: u8 = 4;
pub const KEYAKI: u8 = 5;
pub const HIRUGI: u8 = 6;
pub const SAKURA: u8 = 7;
pub const YANAGI: u8 = 8;
pub const KAEDE: u8 = 9;
/// Nombre d'essences d'arbres. Les places suivantes sont gardees au bambou et aux deux tiges de Yomi.
pub const COUNT: u8 = 10;

/// Les formes ; celles qui n'existent pas encore gardent leur place.
/// Le tronc (la buche) : couche ou debout, son axe dans la meta (voir `AXIS_X`).
pub const LOG: u8 = 0;
/// Le tronc ecorce a la hache : le bois nu sur ses cotes, les cernes a ses bouts.
pub const STRIPPED_LOG: u8 = 1;
/// Le bois (quatre troncs en carre en donnent trois) : l'ecorce sur ses six faces. Et le bois ecorce.
pub const WOOD: u8 = 2;
pub const STRIPPED_WOOD: u8 = 3;
pub const PLANKS: u8 = 4;
/// Le feuillage : la meta dit s'il est venu d'un arbre (voir `LEAF_WILD`).
pub const LEAVES: u8 = 5;
/// La pousse (le plant) : la meta porte son etape (bit 3), comme le jeune cerisier d'avant.
pub const SAPLING: u8 = 6;
pub const SLAB: u8 = 7;
pub const STAIRS: u8 = 8;
pub const FENCE: u8 = 9;
pub const GATE: u8 = 10;
pub const DOOR: u8 = 11;
pub const TRAPDOOR: u8 = 12;
pub const PLATE: u8 = 13;
pub const BUTTON: u8 = 14;
/// Les feuillages de plus : l'orange et le dore du kaede (places 0 et 1).
pub const MORE_LEAVES: u8 = 20;
pub const FORMS: u8 = 32;

/// Premier numero des blocs des essences, et fin (exclue) de leur plage.
pub const START: B = blocks::LOOM + 1;
pub const END: B = START + FORMS as B * 16;

/// Les feuillages orange et dore du kaede (les feuillages orange et jaune du peuplier).
pub const KAEDE_ORANGE: B = START + MORE_LEAVES as B * 16;
pub const KAEDE_GOLD: B = KAEDE_ORANGE + 1;

/// Meta d'un tronc : son axe. 0 debout (y), `AXIS_X` couche d'est en ouest, `AXIS_Z` du nord au sud.
pub const AXIS_X: u8 = 1;
pub const AXIS_Z: u8 = 2;

/// Meta d'un feuillage : venu d'un arbre (pousse ou genere), il se desagrege loin de tout tronc. Sans ce bit,
/// c'est un feuillage pose a la main, ou d'avant : il reste (le `persistent` de Minecraft).
pub const LEAF_WILD: u8 = 1;
/// A combien de feuilles d'un tronc un feuillage tient encore (la distance 6 de Minecraft : a 7, il tombe).
pub const LEAF_REACH: u8 = 6;

/// Le nom de chaque essence, tel qu'on l'ecrit dans le nom des blocs.
pub const NAMES: [&str; COUNT as usize] = ["hinoki", "sugi", "shirakaba", "kusu", "matsu", "keyaki", "hirugi", "sakura", "yanagi", "kaede"];

/// Le bloc de cette forme et de cette essence. Les blocs d'avant gardent leur numero.
pub fn id(form: u8, essence: u8) -> B {
    match (form, essence) {
        (LOG, HINOKI) => blocks::LOG,
        (PLANKS, HINOKI) => blocks::PLANKS,
        (LEAVES, SAKURA) => blocks::LEAVES,
        (LEAVES, SUGI) => blocks::CEDAR_LEAVES,
        (LEAVES, KAEDE) => blocks::MAPLE_LEAVES,
        (SAPLING, SAKURA) => blocks::SAPLING,
        _ => START + form as B * 16 + (essence & 15) as B,
    }
}

/// Les formes qui existent deja pour chaque essence.
const MADE: [u8; 7] = [LOG, STRIPPED_LOG, WOOD, STRIPPED_WOOD, PLANKS, LEAVES, SAPLING];
/// Les quatre formes du tronc (les etiquettes `*_logs` de Minecraft).
const LOG_FORMS: [u8; 4] = [LOG, STRIPPED_LOG, WOOD, STRIPPED_WOOD];

/// La forme et l'essence d'un bloc de bois (les feuillages de plus du kaede sont des `LEAVES` de kaede).
pub fn of(b: B) -> Option<(u8, u8)> {
    match b {
        blocks::LOG => Some((LOG, HINOKI)),
        blocks::PLANKS => Some((PLANKS, HINOKI)),
        blocks::LEAVES => Some((LEAVES, SAKURA)),
        blocks::CEDAR_LEAVES => Some((LEAVES, SUGI)),
        blocks::MAPLE_LEAVES => Some((LEAVES, KAEDE)),
        blocks::SAPLING => Some((SAPLING, SAKURA)),
        KAEDE_ORANGE | KAEDE_GOLD => Some((LEAVES, KAEDE)),
        _ if (START..END).contains(&b) => {
            let k = b - START;
            let (form, essence) = ((k / 16) as u8, (k % 16) as u8);
            // Les places des blocs d'avant restent vides.
            (essence < COUNT && MADE.contains(&form) && id(form, essence) == b).then_some((form, essence))
        }
        _ => None,
    }
}

/// Tous les blocs des essences qui ont leur numero dans la plage (ceux d'avant n'y sont pas).
pub fn range_ids() -> impl Iterator<Item = B> {
    (START..END).filter(|b| of(*b).is_some())
}

fn of_form(b: B, form: u8) -> Option<u8> {
    of(b).filter(|(f, _)| *f == form).map(|(_, e)| e)
}

/// Le tronc, les planches, le feuillage et la pousse d'une essence.
pub fn log(essence: u8) -> B {
    id(LOG, essence)
}

/// Le tronc ecorce, le bois et le bois ecorce d'une essence.
pub fn stripped_log(essence: u8) -> B {
    id(STRIPPED_LOG, essence)
}

pub fn wood(essence: u8) -> B {
    id(WOOD, essence)
}

pub fn stripped_wood(essence: u8) -> B {
    id(STRIPPED_WOOD, essence)
}

/// Les quatre formes du tronc d'une essence : le tronc, le tronc ecorce, le bois, le bois ecorce.
pub fn log_forms(essence: u8) -> [B; 4] {
    LOG_FORMS.map(|form| id(form, essence))
}

/// Ce que devient un tronc ou un bois ecorce a la hache ; rien pour les autres blocs.
pub fn stripped(b: B) -> Option<B> {
    match of(b)? {
        (LOG, e) => Some(stripped_log(e)),
        (WOOD, e) => Some(stripped_wood(e)),
        _ => None,
    }
}

pub fn planks(essence: u8) -> B {
    id(PLANKS, essence)
}

pub fn leaves(essence: u8) -> B {
    id(LEAVES, essence)
}

pub fn sapling(essence: u8) -> B {
    id(SAPLING, essence)
}

/// L'essence d'un tronc, sous l'une de ses quatre formes (les etiquettes `*_logs`), de planches, d'un feuillage
/// ou d'une pousse.
pub fn log_of(b: B) -> Option<u8> {
    of(b).filter(|(form, _)| LOG_FORMS.contains(form)).map(|(_, e)| e)
}

pub fn planks_of(b: B) -> Option<u8> {
    of_form(b, PLANKS)
}

pub fn leaves_of(b: B) -> Option<u8> {
    of_form(b, LEAVES)
}

pub fn sapling_of(b: B) -> Option<u8> {
    of_form(b, SAPLING)
}

/// Un tronc de n'importe quelle essence, ecorce ou non, ou un bois (l'etiquette `logs` de Minecraft) : il donne
/// des planches et du charbon de bois, retient les feuillages et se pose selon la face visee.
pub fn is_log(b: B) -> bool {
    log_of(b).is_some()
}

pub fn is_planks(b: B) -> bool {
    planks_of(b).is_some()
}

/// Un feuillage d'arbre (l'etiquette `leaves`). La glycine celeste n'en est pas : voir `blocks::foliage`.
pub fn is_leaves(b: B) -> bool {
    leaves_of(b).is_some()
}

pub fn is_sapling(b: B) -> bool {
    sapling_of(b).is_some()
}

/// Les trois feuillages du kaede, dans l'ordre : rouge, orange, dore.
pub fn kaede_leaves(color: u8) -> B {
    [blocks::MAPLE_LEAVES, KAEDE_ORANGE, KAEDE_GOLD][(color % 3) as usize]
}

/// La face d'un tronc qui montre ses cernes : ses deux bouts, selon son axe.
pub fn log_end(m: u8, face: usize) -> bool {
    match m & 3 {
        AXIS_X => face < 2,
        AXIS_Z => face >= 4,
        _ => face == 2 || face == 3,
    }
}

/// La face d'un tronc couche dont l'ecorce se dessine couchee : la ou ses fibres, peintes debout, doivent suivre
/// son axe. Les cotes d'un bloc portent leur tuile droite (le haut vers le ciel) ; le dessus et le dessous la
/// portent le haut vers le nord. Un tronc d'est en ouest a donc l'ecorce couchee partout ; un tronc du nord au
/// sud, sur ses seuls cotes.
pub fn log_lying(m: u8, face: usize) -> bool {
    match m & 3 {
        AXIS_X => face >= 2,
        AXIS_Z => face < 2,
        _ => false,
    }
}

/// Les tuiles d'une essence, seize a la suite dans l'atlas (voir `blocks::t::WOOD0`) : l'ecorce, les cernes,
/// le bois ecorce et ses cernes, les planches, le feuillage, la pousse, le bas et le haut de la porte, la trappe,
/// l'ecorce et le bois ecorce couches ; les deux dernieres sont les feuillages orange et dore du kaede.
pub const T_BARK: u16 = 0;
pub const T_RINGS: u16 = 1;
pub const T_STRIPPED: u16 = 2;
pub const T_STRIPPED_RINGS: u16 = 3;
pub const T_PLANKS: u16 = 4;
pub const T_LEAVES: u16 = 5;
pub const T_SAPLING: u16 = 6;
pub const T_DOOR_LOW: u16 = 7;
pub const T_DOOR_HIGH: u16 = 8;
pub const T_TRAPDOOR: u16 = 9;
pub const T_BARK_LYING: u16 = 10;
pub const T_STRIPPED_LYING: u16 = 11;
pub const T_ORANGE: u16 = 14;
pub const T_GOLD: u16 = 15;

/// La tuile `k` d'une essence. Celles d'avant gardent leur place dans l'atlas.
pub fn tile_of(essence: u8, k: u16) -> u16 {
    use blocks::t;
    match (essence, k) {
        (HINOKI, T_BARK) => t::LOG_SIDE,
        (HINOKI, T_RINGS) => t::LOG_TOP,
        (HINOKI, T_PLANKS) => t::PLANKS,
        (SAKURA, T_LEAVES) => t::LEAVES,
        (SAKURA, T_SAPLING) => t::SAPLING,
        (SUGI, T_LEAVES) => t::CEDAR_LEAVES,
        (KAEDE, T_LEAVES) => t::MAPLE_LEAVES,
        _ => t::WOOD0 + essence as u16 * 16 + k,
    }
}

/// La tuile d'une face d'un bloc de bois.
pub fn tile(b: B, m: u8, face: usize) -> Option<u16> {
    let (form, essence) = of(b)?;
    Some(match form {
        LOG if log_end(m, face) => tile_of(essence, T_RINGS),
        STRIPPED_LOG if log_end(m, face) => tile_of(essence, T_STRIPPED_RINGS),
        // Le bois porte son ecorce (ou son bois nu) jusque sur ses bouts.
        LOG | WOOD if log_lying(m, face) => tile_of(essence, T_BARK_LYING),
        LOG | WOOD => tile_of(essence, T_BARK),
        STRIPPED_LOG | STRIPPED_WOOD if log_lying(m, face) => tile_of(essence, T_STRIPPED_LYING),
        STRIPPED_LOG | STRIPPED_WOOD => tile_of(essence, T_STRIPPED),
        PLANKS => tile_of(essence, T_PLANKS),
        LEAVES => match b {
            KAEDE_ORANGE => tile_of(KAEDE, T_ORANGE),
            KAEDE_GOLD => tile_of(KAEDE, T_GOLD),
            _ => tile_of(essence, T_LEAVES),
        },
        _ => tile_of(essence, T_SAPLING),
    })
}

/// L'axe d'un tronc pose contre la face `n` d'un bloc (la normale de la face visee) : il la prolonge.
pub fn axis_meta(n: [i32; 3]) -> u8 {
    if n[0] != 0 {
        AXIS_X
    } else if n[2] != 0 {
        AXIS_Z
    } else {
        0
    }
}

/// Le nom d'un bloc de bois.
pub fn name(b: B) -> Option<String> {
    let (form, essence) = of(b)?;
    let wood = NAMES[essence as usize];
    Some(match form {
        LOG => format!("Tronc de {wood}"),
        STRIPPED_LOG => format!("Tronc écorcé de {wood}"),
        WOOD => format!("Bois de {wood}"),
        STRIPPED_WOOD => format!("Bois écorcé de {wood}"),
        PLANKS => format!("Planches de {wood}"),
        LEAVES => match b {
            blocks::MAPLE_LEAVES => "Feuillage rouge de kaede".to_string(),
            KAEDE_ORANGE => "Feuillage orange de kaede".to_string(),
            KAEDE_GOLD => "Feuillage doré de kaede".to_string(),
            _ => format!("Feuillage de {wood}"),
        },
        _ => format!("Pousse de {wood}"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_wood_has_its_blocks() {
        let mut seen = std::collections::HashSet::new();
        for e in 0..COUNT {
            for form in MADE {
                let b = id(form, e);
                assert_eq!(of(b), Some((form, e)), "{} forme {form}", NAMES[e as usize]);
                assert!(seen.insert(b), "numero en double : {b}");
                assert!(name(b).is_some_and(|n| n.contains(NAMES[e as usize])));
            }
        }
        // Les blocs d'avant gardent leur numero ; leur place dans la plage reste vide.
        assert_eq!((log(HINOKI), planks(HINOKI), leaves(SAKURA), sapling(SAKURA)), (blocks::LOG, blocks::PLANKS, blocks::LEAVES, blocks::SAPLING));
        assert_eq!((leaves(SUGI), leaves(KAEDE)), (blocks::CEDAR_LEAVES, blocks::MAPLE_LEAVES));
        assert_eq!(of(START + LOG as B * 16 + HINOKI as B), None);
        assert_eq!(of(START + LEAVES as B * 16 + SAKURA as B), None);
        // Le kaede a trois feuillages, tous de son essence.
        assert_eq!((0..3).map(kaede_leaves).map(leaves_of).collect::<Vec<_>>(), vec![Some(KAEDE); 3]);
        assert_eq!(name(KAEDE_GOLD).as_deref(), Some("Feuillage doré de kaede"));
        assert_eq!(name(log(SUGI)).as_deref(), Some("Tronc de sugi"));
        // 10 essences x 7 formes, moins les 6 blocs d'avant, plus les 2 feuillages de plus.
        assert_eq!(range_ids().count(), 10 * 7 - 6 + 2);
        assert!(!is_leaves(blocks::WISTERIA) && is_leaves(KAEDE_ORANGE) && is_log(blocks::LOG) && !is_log(blocks::PLANKS));
        // Les quatre formes du tronc sont des troncs de leur essence ; la hache ecorce les deux qui ont leur ecorce.
        assert_eq!(log_forms(HINOKI)[0], blocks::LOG);
        assert!(log_forms(KUSU).iter().all(|b| log_of(*b) == Some(KUSU) && is_log(*b)));
        assert_eq!((stripped(log(KUSU)), stripped(wood(KUSU))), (Some(stripped_log(KUSU)), Some(stripped_wood(KUSU))));
        assert_eq!((stripped(stripped_log(KUSU)), stripped(planks(KUSU)), stripped(blocks::STONE)), (None, None, None));
        assert_eq!(name(stripped_wood(SAKURA)).as_deref(), Some("Bois écorcé de sakura"));
    }

    #[test]
    fn a_lying_log_shows_its_rings_at_both_ends() {
        // Debout : les cernes dessus et dessous. Couche selon x : a l'est et a l'ouest ; selon z : au sud et au nord.
        assert_eq!((0..6).filter(|f| log_end(0, *f)).collect::<Vec<_>>(), vec![2, 3]);
        assert_eq!((0..6).filter(|f| log_end(AXIS_X, *f)).collect::<Vec<_>>(), vec![0, 1]);
        assert_eq!((0..6).filter(|f| log_end(AXIS_Z, *f)).collect::<Vec<_>>(), vec![4, 5]);
        // L'ecorce se dessine couchee la ou ses fibres, peintes debout, doivent suivre l'axe.
        assert!((0..6).all(|f| !log_lying(0, f)));
        assert_eq!((0..6).filter(|f| log_lying(AXIS_X, *f)).collect::<Vec<_>>(), vec![2, 3, 4, 5]);
        assert_eq!((0..6).filter(|f| log_lying(AXIS_Z, *f)).collect::<Vec<_>>(), vec![0, 1]);
        // Le tronc de hinoki garde ses tuiles d'avant ; les autres prennent les leurs, seize par essence.
        assert_eq!((tile(blocks::LOG, 0, 2), tile(blocks::LOG, 0, 0)), (Some(blocks::t::LOG_TOP), Some(blocks::t::LOG_SIDE)));
        assert_eq!(tile(blocks::LOG, AXIS_X, 2), Some(blocks::t::WOOD0 + T_BARK_LYING));
        assert_eq!(tile(log(SUGI), AXIS_Z, 4), Some(blocks::t::WOOD0 + 16 + T_RINGS));
        assert_eq!((tile(KAEDE_GOLD, 0, 0), tile(blocks::STONE, 0, 0)), (Some(blocks::t::WOOD0 + 9 * 16 + T_GOLD), None));
        assert_eq!((axis_meta([1, 0, 0]), axis_meta([0, -1, 0]), axis_meta([0, 0, -1])), (AXIS_X, 0, AXIS_Z));
        // Le tronc ecorce montre ses cernes clairs a ses bouts ; le bois, son ecorce partout ; le bois ecorce, son
        // bois nu partout. Couches, leurs fibres suivent leur axe.
        let at = |k: u16| Some(blocks::t::WOOD0 + 16 + k);
        let faces = |b: B, m: u8| [tile(b, m, 2), tile(b, m, 0), tile(b, m, 4)];
        assert_eq!(faces(stripped_log(SUGI), 0), [at(T_STRIPPED_RINGS), at(T_STRIPPED), at(T_STRIPPED)]);
        assert_eq!(faces(stripped_log(SUGI), AXIS_X), [at(T_STRIPPED_LYING), at(T_STRIPPED_RINGS), at(T_STRIPPED_LYING)]);
        assert_eq!(faces(wood(SUGI), 0), [at(T_BARK), at(T_BARK), at(T_BARK)]);
        assert_eq!(faces(wood(SUGI), AXIS_Z), [at(T_BARK), at(T_BARK_LYING), at(T_BARK)]);
        assert_eq!(faces(stripped_wood(SUGI), AXIS_X), [at(T_STRIPPED_LYING), at(T_STRIPPED), at(T_STRIPPED_LYING)]);
    }
}

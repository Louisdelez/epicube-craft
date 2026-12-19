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
/// G44 : il recoit le ki (bit 5 de la meta, SkullBlock.POWERED) : la tete de Ryūjin claque des machoires, celle
/// d'inoshishi-bito agite les oreilles.
pub const POWERED: u8 = 32;

/// Les autres tetes (D16c : SkullBlock de Minecraft 26.3), apres l'ashiba : le crane de samourai squelette, la tete
/// d'oni, la tete de joueur, la tete de chōchin-obake, la tete de Ryūjin, la tete d'inoshishi-bito.
pub const HONE: B = crate::ashiba::END;
pub const ONI: B = HONE + 1;
pub const HITO: B = HONE + 2;
pub const CHOCHIN: B = HONE + 3;
pub const RYUJIN: B = HONE + 4;
pub const INOSHISHI: B = HONE + 5;
/// Fin (exclue) des tetes.
pub const HEADS_END: B = HONE + 6;

/// G49 : le profil d'une tete de joueur (le composant `profile`) : sa parure est la cle du texte « profil:Nom »,
/// garde avec les noms ; posee ou portee, elle montre la peau du joueur de ce nom (SkullBlockEntity, ResolvableProfile).
pub fn profile_text(name: &str) -> String {
    format!("profil:{name}")
}

/// Sa cle, sur 63 bits : le monde garde le bit du haut de la parure d'un bloc pour l'eau (`shared::mizu`).
pub fn profile_key(name: &str) -> u64 {
    crate::nafuda::key(&profile_text(name)) >> 1
}

/// Le joueur d'un texte de profil.
pub fn profile_name(text: &str) -> Option<&str> {
    text.strip_prefix("profil:").filter(|n| !n.is_empty())
}

/// Le nom d'une tete de joueur a profil : « Tête de Nom » (PlayerHeadItem.getName).
pub fn profile_label(text: &str) -> Option<String> {
    profile_name(text).map(|n| format!("Tête de {n}"))
}

/// Un crane ou une tete.
pub fn is(b: B) -> bool {
    (GASHA..END).contains(&b) || (HONE..HEADS_END).contains(&b)
}

/// Son rang parmi les tetes (0 le crane de gashadokuro, puis dans l'ordre de `HONE`).
pub fn rank(b: B) -> usize {
    if b == GASHA {
        0
    } else {
        (b - HONE) as usize + 1
    }
}

/// La tete que laisse la creature `kind` tuee par le souffle d'une chōchin-obake chargee (Creeper.canDropMobsSkull).
pub fn head_of(kind: crate::mobs::Espece) -> Option<B> {
    use crate::mobs as mk;
    match kind {
        mk::SKELETON => Some(HONE),
        mk::ZOMBIE => Some(ONI),
        mk::BOMBYX => Some(CHOCHIN),
        mk::GASHADOKURO => Some(GASHA),
        mk::INOSHISHI_BITO => Some(INOSHISHI),
        _ => None,
    }
}

/// La creature que trompe la tete portee : elle voit deux fois moins loin qui la porte.
/// La creature dont une tete prete la voix au taiko pose dessous (NoteBlockInstrument des tetes) : la tete de
/// joueur n'en a pas.
pub fn voice(head: B) -> Option<crate::mobs::Espece> {
    use crate::mobs as mk;
    Some(match head {
        GASHA => mk::GASHADOKURO,
        HONE => mk::SKELETON,
        ONI => mk::ZOMBIE,
        CHOCHIN => mk::BOMBYX,
        RYUJIN => mk::WYRM,
        INOSHISHI => mk::INOSHISHI_BITO,
        _ => return None,
    })
}

pub fn fools(head: B, kind: crate::mobs::Espece) -> bool {
    use crate::mobs as mk;
    match head {
        GASHA => kind == mk::GASHADOKURO,
        HONE => kind == mk::SKELETON,
        ONI => kind == mk::ZOMBIE,
        CHOCHIN => kind == mk::BOMBYX,
        INOSHISHI => mk::piglin_kind(kind),
        _ => false,
    }
}

/// G44 : les tetes qui s'animent (la tete de dragon et celle de piglin de Minecraft).
pub fn animated(b: B) -> bool {
    matches!(b, RYUJIN | INOSHISHI)
}

/// G44 : l'ouverture de la machoire de la tete de Ryūjin, en radians, au temps `t` de son animation (en ticks, ou
/// le pas de qui la porte) : de 0 a 0,4 (DragonHeadModel).
pub fn jaw(t: f32) -> f32 {
    ((t * std::f32::consts::PI * 0.2).sin() + 1.0) * 0.2
}

/// G44 : l'ecart des oreilles de la tete d'inoshishi-bito (gauche, droite), en radians, au temps `t` : un peu
/// decalees l'une de l'autre (PiglinHeadModel).
pub fn ears(t: f32) -> (f32, f32) {
    let pi = std::f32::consts::PI;
    (((t * pi * 0.2 * 1.2).cos() + 2.5) * 0.2, ((t * pi * 0.2).cos() + 2.5) * 0.2)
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

    /// D16c : les tetes, leurs rangs, ce qui les laisse, ce qu'elles trompent ; leurs noms.
    #[test]
    fn the_heads_come_from_charged_blasts() {
        use crate::mobs as mk;
        assert!([GASHA, HONE, ONI, HITO, CHOCHIN, RYUJIN, INOSHISHI].iter().all(|b| is(*b)));
        assert_eq!([GASHA, HONE, INOSHISHI].map(rank), [0, 1, 6]);
        assert_eq!(head_of(mk::SKELETON), Some(HONE));
        assert_eq!(head_of(mk::GASHADOKURO), Some(GASHA));
        assert_eq!(head_of(mk::COW), None);
        assert!(fools(HONE, mk::SKELETON) && !fools(HONE, mk::ZOMBIE) && fools(INOSHISHI, mk::INOSHISHI_MUSHA));
        assert!(!fools(HITO, mk::ZOMBIE) && !fools(RYUJIN, mk::WYRM));
        use crate::items::{self as it, Id};
        assert_eq!(it::name(HONE as Id), "Crâne de samouraï squelette");
        assert_eq!(it::name(RYUJIN as Id), "Tête de Ryūjin");
        assert_eq!(it::armor_slot_of(ONI as Id), Some(it::HEAD));
    }
}

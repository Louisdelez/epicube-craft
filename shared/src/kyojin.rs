//! G19 : les créatures que Minecraft 26.3 ne donne qu'aux commandes :
//! - le daidarabotchi, le géant de paille et de terre (Giant) : 100 PV, 50 de coup, une boîte de 3,6 × 12 ; il n'a
//!   aucune IA (ni marche, ni cible, ni coup) : il tombe, on le pousse, il brûle ; c'est un monstre (le mode paisible
//!   le chasse) ;
//! - le kitsune-tsuki, l'illusionniste possédé par un renard (Illusioner) : 32 PV, l'allure de l'onmyoji, 18 blocs de
//!   suivi ; il vise les joueurs, les villageois, le gyoshonin et le Nio ; il tire à l'arc à 15 blocs, une flèche par
//!   seconde ; il jette deux sorts (une seconde de préparation chacun) : le miroir (tous les 17 s, s'il n'est pas déjà
//!   invisible) le rend invisible une minute et fait danser quatre doubles autour de lui ; la cécité (toutes les 9 s,
//!   en difficile, jamais deux fois de suite sur la même cible) aveugle sa cible 20 s ; un assaillant qui le frappe
//!   ne devient pas sa cible ;
//! - le noroi-guruma, le daihachi qui porte une stèle maudite (MinecartSpawner) : la stèle y fait naître ses
//!   créatures comme posée au sol, là où le chariot se trouve ; brisé, il ne rend qu'un daihachi ;
//! - le wara-ningyō, la poupée de paille à l'image d'un joueur (Mannequin) : 20 PV, aucune IA ; elle prend l'aspect
//!   du joueur que nomme son profil, l'une des cinq poses d'un joueur (debout, accroupie, à la nage, en vol plané,
//!   couchée), porte une description sous son nom (« Wara-ningyō » par défaut, qu'on peut cacher) ; immobile, elle
//!   ne bouge même pas sous les coups.

/// Les numéros des créatures, après les entités techniques.
pub const DAIDARABOTCHI: crate::mobs::Espece = 211;
pub const KITSUNE_TSUKI: crate::mobs::Espece = 212;
pub const NOROI_GURUMA: crate::mobs::Espece = 213;
pub const WARA_NINGYO: crate::mobs::Espece = 214;

/// Les poses d'un wara-ningyō (Mannequin.VALID_POSES), et leurs noms de Minecraft.
pub const STANDING: u8 = 0;
pub const CROUCHING: u8 = 1;
pub const SWIMMING: u8 = 2;
pub const FALL_FLYING: u8 = 3;
pub const SLEEPING: u8 = 4;
pub const POSES: [&str; 5] = ["standing", "crouching", "swimming", "fall_flying", "sleeping"];
/// La description d'un wara-ningyō sans description propre.
pub const DESCRIPTION: &str = "Wara-ningyō";

/// Les sorts du kitsune-tsuki : (préparation, repos) en ticks, et la durée de leur effet.
pub const MIRROR: (i32, u64) = (20, 340);
pub const BLIND: (i32, u64) = (20, 180);
pub const INVISIBLE_TICKS: i32 = 1200;
pub const BLIND_TICKS: i32 = 400;
/// Sa portée de tir, et le temps entre deux flèches (RangedBowAttackGoal : 20 ticks, 15 blocs).
pub const BOW_RANGE: f64 = 15.0;
pub const BOW_TICKS: i32 = 20;
/// Ses doubles : quatre, à 3 blocs au plus ; ils changent de place toutes les minutes et quand on le frappe.
pub const ILLUSIONS: usize = 4;
pub const ILLUSION_SPREAD: f32 = 3.0;
/// L'état qu'il montre : invisible (ses doubles dansent), en train de jeter un sort.
pub const SHOWN_INVISIBLE: i16 = 1;
pub const SHOWN_CASTING: i16 = 2;

/// Ceux qui n'ont aucune IA : ils ne marchent, ne visent ni ne frappent.
pub fn mindless(kind: crate::mobs::Espece) -> bool {
    matches!(kind, DAIDARABOTCHI | WARA_NINGYO)
}

/// La pose d'un wara-ningyō d'après son nom de Minecraft.
pub fn pose_of(word: &str) -> Option<u8> {
    POSES.iter().position(|p| *p == word).map(|p| p as u8)
}

/// Les places des doubles du kitsune-tsuki, tirées de `seed` (un pas de 3 ticks entre deux tirages, comme le client
/// de Minecraft) : chaque double à au plus `ILLUSION_SPREAD` blocs en x et z, 1 en y.
pub fn illusions(seed: u64) -> [[f32; 3]; ILLUSIONS] {
    let mut s = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut next = || {
        s ^= s << 13;
        s ^= s >> 7;
        s ^= s << 17;
        (s >> 11) as f32 / (1u64 << 53) as f32
    };
    let mut out = [[0.0; 3]; ILLUSIONS];
    for o in out.iter_mut() {
        *o = [(next() * 2.0 - 1.0) * ILLUSION_SPREAD, (next() * 2.0 - 1.0).max(0.0), (next() * 2.0 - 1.0) * ILLUSION_SPREAD];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::mobs as mk;

    #[test]
    fn the_command_creatures() {
        let g = mk::sheet(DAIDARABOTCHI);
        assert_eq!((g.hp, g.melee, g.size), (100.0, 50.0, (1.8, 12.0)));
        let i = mk::sheet(KITSUNE_TSUKI);
        assert_eq!((i.hp, i.follow), (32.0, 18.0));
        assert_eq!(mk::sheet(WARA_NINGYO).hp, 20.0);
        assert!(mk::hostile(DAIDARABOTCHI) && mk::hostile(KITSUNE_TSUKI) && !mk::hostile(WARA_NINGYO));
        assert!(mindless(DAIDARABOTCHI) && mindless(WARA_NINGYO) && !mindless(KITSUNE_TSUKI));
        assert!(mk::raider(KITSUNE_TSUKI));
        assert!(mk::is_cart(NOROI_GURUMA));
        assert_eq!(mk::cargo_block(NOROI_GURUMA), Some(crate::blocks::SPAWNER));
        assert_eq!(mk::vehicle_item(NOROI_GURUMA), Some(crate::items::CART));
        assert_eq!(mk::vehicle_of_item(crate::items::CART), Some(mk::CART));
        for (w, k) in [("giant", DAIDARABOTCHI), ("illusioner", KITSUNE_TSUKI), ("spawner_minecart", NOROI_GURUMA), ("mannequin", WARA_NINGYO), ("daidarabotchi", DAIDARABOTCHI), ("wara_ningyo", WARA_NINGYO)] {
            assert_eq!(crate::commands::mob_from(w), Some(k), "{w}");
        }
        assert_eq!(pose_of("fall_flying"), Some(FALL_FLYING));
        assert_eq!(pose_of("sitting"), None);
        let a = illusions(7);
        assert!(a.iter().all(|o| o[0].abs() <= ILLUSION_SPREAD && o[2].abs() <= ILLUSION_SPREAD));
        assert_ne!(a, illusions(8));
    }
}

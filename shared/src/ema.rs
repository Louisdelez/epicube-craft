//! Les ema d'invocation : les plaques votives qui font paraitre une creature (les oeufs d'apparition de Minecraft
//! 26.3 : SpawnEggItem, Mob.checkAndHandleImportantInteractions et le lanceur) :
//! - un par creature (87 : toutes, sauf les vehicules, le reiseki et le yoroi-kake) ; ils ne se fabriquent pas
//!   (inventaire creatif, /donner) ; ils s'empilent par 64 ;
//! - utilise sur un bloc, l'ema fait paraitre sa creature, adulte, dans la case visee si on la traverse (herbe, eau...),
//!   sinon contre la face visee ; par le dessus d'un bloc plus haut qu'un bloc (cloture, muret), elle se tient dessus ;
//! - sur une stele maudite, en creatif, il change la creature qu'elle fait naitre ;
//! - utilise sur une creature de son genre qui peut etre petite, il fait paraitre un petit a cote d'elle ;
//! - un lanceur le lance : la creature parait devant lui ;
//! - l'ema s'en va, sauf en creatif ; en paisible, les creatures hostiles ne paraissent pas.
use crate::items::{Id, LATE_BASE};
use crate::mobs as mk;
use mk::*;

/// Les ema, apres les gabarits maki-e.
pub const FIRST: Id = LATE_BASE + 143;
/// Les creatures, dans l'ordre de leurs ema (celui de /invoquer).
pub const KINDS: [mk::Espece; 87] = [
    COW, PIG, SHEEP, CHICKEN, ZOMBIE, SKELETON, SPIDER, BOMBYX, SHADE, BRAISIER, WYRM, VILLAGER, BEE, OKAMI, NEKO,
    UMA, ROBA, RABA, KAMOSHIKA, RAKUDA, HONE_UMA, KUSARE_UMA, KARAKURI, IKA, HOTARU_IKA, SABA, SAKE, FUGU, NETTAIGYO,
    USAGI, YAGI, UMIGAME, PANDA, HIGUMA, GAMA, OTAMA, KOMORI, KOKE_SHIKA, BAKU, SENZANKO, KITSUNE, MEJIRO, YAMANEKO,
    IRUKA, OSANSHOUO, OMUGAI, KESARAN, SUNA_ONI, FUNAYUREI, YUKI_BUSHI, DORO_BUSHI, KARE_BUSHI, JOROGUMO, NUPPEPPO,
    YAMAUBA, ISHI_MUSHI, MAKURA, TSUKIMONO, KODAMA_MOB, KAMAITACHI, KUSARE_OMUGAI, SANGO_OMUGAI, MIIRA_RAKUDA,
    SHACHIHOKO, O_SHACHIHOKO, IO_MOCHI, NIO, YUKI_DARUMA, GYOSHONIN, NOBUSHI, SANZOKU, ONMYOJI, SHIKIGAMI, USHI_ONI,
    GAKI, OKUBI, YOGAN_NUPPE, GASHADOKURO, YAMA_INOSHISHI, TATARIGAMI, INOSHISHI_BITO, INOSHISHI_MUSHA, YOGAN_GANI,
    TAMA_MUSHI, SAZAE_ONI, OROCHI, KURAONI,
];
/// Fin (exclue).
pub const END: Id = FIRST + KINDS.len() as Id;

/// Toutes les creatures qui ont un ema : celles de `KINDS`, puis l'ittan-momen (G10).
pub fn all_kinds() -> impl Iterator<Item = mk::Espece> {
    KINDS.iter().copied().chain([ITTAN_MOMEN]).chain(crate::betes::toutes())
}

/// La creature d'un ema.
pub fn kind_of(id: Id) -> Option<mk::Espece> {
    // G10 : celui de l'ittan-momen vient apres les autres objets (`momen::EMA`).
    if id == crate::momen::EMA {
        return Some(ITTAN_MOMEN);
    }
    if id >= crate::registre::PAYS {
        return crate::apport::ema(id);
    }
    (FIRST..END).contains(&id).then(|| KINDS[(id - FIRST) as usize])
}

/// L'ema d'une creature, s'il en est un.
pub fn ema(kind: crate::mobs::Espece) -> Option<Id> {
    if kind == ITTAN_MOMEN {
        return Some(crate::momen::EMA);
    }
    // Les especes de l'atlas n'en ont pas.
    if kind >= crate::planete::especes::DEBUT {
        return None;
    }
    if crate::betes::fiche(kind).is_some() {
        return Some(crate::apport::EMAS + kind - crate::registre::PAYS);
    }
    KINDS.iter().position(|k| *k == kind).map(|i| FIRST + i as Id)
}

/// Son nom : la creature, sans article.
pub fn name(id: Id) -> Option<String> {
    let label = crate::mobs::label(kind_of(id)?);
    let bare = ["un ", "une ", "le ", "la ", "l'"].iter().find_map(|a| label.strip_prefix(a)).unwrap_or(&label).to_string();
    Some(format!("Ema d'invocation : {bare}"))
}

/// Une creature qui peut etre petite (AgeableMob, et les morts-vivants et le peuple sanglier qui le peuvent aussi).
pub fn can_be_baby(kind: crate::mobs::Espece) -> bool {
    mk::age_lockable(kind) || kind < crate::registre::PAYS && matches!(kind, ITTAN_MOMEN | VILLAGER | HONE_UMA | KUSARE_UMA | ZOMBIE | SUNA_ONI | FUNAYUREI | TSUKIMONO | INOSHISHI_BITO | YAMA_INOSHISHI)
}

/// La case ou parait la creature : la case visee si on la traverse, sinon celle de devant la face visee.
pub fn spawn_cell(pos: [i32; 3], place: [i32; 3], pos_passable: bool) -> [i32; 3] {
    if pos_passable {
        pos
    } else {
        place
    }
}

/// La hauteur ou elle se tient dans sa case (Entity.getYOffset) : sur ce qui s'y dresse (`inside`, le haut de ses
/// boites), et, posee par le dessus, sur le bloc vise s'il depasse d'un bloc (`below`, le haut de ses boites).
pub fn lift(inside: f32, below: Option<f32>) -> f64 {
    inside.max(below.map_or(0.0, |b| b - 1.0)).max(0.0) as f64
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items as it;

    /// D17b : un ema par creature, nomme, empilable par 64, introuvable a l'etabli ; la case et la hauteur ou parait
    /// la creature.
    #[test]
    fn each_creature_has_its_ema() {
        assert_eq!(END, crate::kori::KONAYUKI_BUCKET);
        let mut seen = std::collections::HashSet::new();
        for (i, k) in KINDS.iter().enumerate() {
            assert!(seen.insert(*k), "deux ema pour {k}");
            assert_eq!(ema(*k), Some(FIRST + i as Id));
            assert_eq!(kind_of(FIRST + i as Id), Some(*k));
            assert!(!crate::mobs::label(*k).contains("une créature"), "{k} sans nom");
            assert!(!mk::vehicle(*k));
        }
        assert_eq!((ema(CART), ema(YOROI_KAKE), ema(REISEKI)), (None, None, None));
        assert_eq!((ema(ITTAN_MOMEN), kind_of(crate::momen::EMA)), (Some(crate::momen::EMA), Some(ITTAN_MOMEN)));
        assert_eq!(it::name(crate::momen::EMA), "Ema d'invocation : ittan-momen");
        assert_eq!(it::name(ema(COW).unwrap()), "Ema d'invocation : cerf");
        assert_eq!(it::max_stack(ema(ZOMBIE).unwrap()), 64);
        assert!(crate::modeles::catalogue().iter().all(|m| kind_of(m.id).is_none()));
        assert!(can_be_baby(SHEEP) && can_be_baby(ZOMBIE) && !can_be_baby(SKELETON));
        // Dans l'herbe, a sa place ; contre la pierre, devant ; sur une cloture, dessus.
        assert_eq!(spawn_cell([1, 2, 3], [1, 3, 3], true), [1, 2, 3]);
        assert_eq!(spawn_cell([1, 2, 3], [1, 3, 3], false), [1, 3, 3]);
        assert_eq!(lift(0.0, Some(1.5)), 0.5);
        assert_eq!(lift(0.0, Some(1.0)), 0.0);
        assert_eq!(lift(0.5, None), 0.5);
    }
}

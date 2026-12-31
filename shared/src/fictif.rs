//! Ce qui n'existe pas en vrai (lots R de `docs/plan-terre/09-pays-et-astral.md`) : les esprits, les monstres, les betes
//! des contes. Rien de tout cela ne vit sur la Terre ; tout vit dans l'Astral, chacun dans le pays qui le raconte.
use crate::apport as ap;
use crate::items::{Id, Stack};
use crate::mobs::{self as mk, Espece};
use crate::suisse::betes as ch;
use crate::terre::{self, Terre};
use crate::usa::betes as us;

/// Les etres inventes de chaque pays.
pub const JAPON: &[Espece] = &[
    mk::ZOMBIE, mk::SKELETON, mk::SPIDER, mk::BOMBYX, mk::SHADE, mk::BRAISIER, mk::WYRM, mk::HONE_UMA, mk::KUSARE_UMA, mk::KARAKURI, mk::KOKE_SHIKA, mk::BAKU, mk::KESARAN, mk::SUNA_ONI, mk::FUNAYUREI, mk::YUKI_BUSHI,
    mk::DORO_BUSHI, mk::KARE_BUSHI, mk::JOROGUMO, mk::NUPPEPPO, mk::YAMAUBA, mk::ISHI_MUSHI, mk::MAKURA, mk::TSUKIMONO, mk::KODAMA_MOB, mk::KAMAITACHI, mk::KUSARE_OMUGAI, mk::SANGO_OMUGAI, mk::MIIRA_RAKUDA, mk::SHACHIHOKO,
    mk::O_SHACHIHOKO, mk::IO_MOCHI, mk::NIO, mk::YUKI_DARUMA, mk::ONMYOJI, mk::SHIKIGAMI, mk::KIBA, mk::USHI_ONI, mk::GAKI, mk::OKUBI, mk::YOGAN_NUPPE, mk::GASHADOKURO, mk::YAMA_INOSHISHI, mk::TATARIGAMI, mk::INOSHISHI_BITO,
    mk::INOSHISHI_MUSHA, mk::YOGAN_GANI, mk::TAMA_MUSHI, mk::REISEKI, mk::SAZAE_ONI, mk::OROCHI, mk::KURAONI, mk::ITTAN_MOMEN, mk::DAIDARABOTCHI, mk::KITSUNE_TSUKI, mk::NOROI_GURUMA,
];
pub const USA: &[Espece] = &[
    us::EPOUVANTAIL, us::HORS_LA_LOI, us::FEU_DES_MARAIS, us::MINEUR_FANTOME, us::JACKALOPE, us::SQUONK, us::HIDEBEHIND, us::SPLINTERCAT, us::CHAT_CACTUS, us::HUGAG, us::WAMPUS, us::CAVALIER, us::DIABLE_JERSEY, us::BIGFOOT,
    us::SNALLYGASTER, us::AUTOMATE, us::HOMME_PAPILLON, us::BALEINE_BLANCHE, us::MARTEAU_VAPEUR, us::PIRATE,
];
pub const SUISSE: &[Espece] = &[
    ch::PORTEUR_DE_BORNE, ch::REITRE_DE_FER, ch::CRISTALLIER, ch::BONHOMME_HIVER, ch::VOUIVRE, ch::BASILIC, ch::DAHU, ch::DIABLE_DU_PONT, ch::NAIN, ch::SERVAN, ch::AUTOMATE_HORLOGER, ch::CREATURE_DU_GLACIER, ch::PROCESSION,
    ch::ROLLIBOCK, ch::DRAGON_DU_PILATE,
];

/// Cet etre n'existe-t-il que dans les histoires ?
pub fn etre(e: Espece) -> bool {
    [JAPON, USA, SUISSE].iter().any(|l| l.contains(&e))
}

/// Peut-il naitre dans ce monde ? Sur la Terre, seulement ce qui existe ; dans l'Astral, seulement ce qui n'existe pas.
pub fn permis(d: Terre, e: Espece) -> bool {
    match d {
        terre::GLOBE => !etre(e),
        terre::ASTRAL => etre(e),
        _ => true,
    }
}

/// Les objets et les blocs inventes, par tranches de numeros du registre : la matiere de Yomi et du ciel, les perles et les
/// pierres d'esprit, les remedes, les oeufs, les portails. La poudre qui porte les signaux n'y est pas : c'est de
/// la technique.
const CHOSES: &[(Id, Id)] = &[
    (19, 19), (37, 41), (85, 88), (91, 92), (123, 123), (273, 273), (275, 276), (283, 283), (373, 374), (378, 378), (411, 415), (417, 417), (419, 424), (426, 426),
    (431, 431), (574, 578), (584, 590), (592, 596), (598, 599), (602, 602), (606, 606), (608, 608), (611, 611), (767, 769), (771, 772), (832, 837), (2160, 2167), (2441, 2441),
    (2452, 2452), (2490, 2491), (2506, 2507), (2522, 2523), (2538, 2539), (2554, 2555), (2602, 2603), (2618, 2619), (2634, 2635), (2650, 2651), (2666, 2667), (2682, 2683),
    (2698, 2699), (2714, 2715), (2730, 2731), (2746, 2747), (2762, 2763), (2778, 2779), (2794, 2795), (2995, 2997), (3023, 3023), (3234, 3241), (3243, 3247), (3251, 3251),
    (3255, 3272), (3276, 3276), (3280, 3280), (3284, 3284), (3302, 3302), (3305, 3318), (3320, 3320), (3324, 3325), (3358, 3364), (3366, 3368), (3370, 3370), (3373, 3373),
    (3383, 3383), (3388, 3389), (3391, 3393), (3413, 3433), (3462, 3468), (3471, 3474), (3479, 3483),
];
/// Ceux des autres pays.
const CHOSES_DES_PAYS: &[Id] = &[
    ap::EMPREINTE,
    ap::TELEGRAPHE_PORTAILS,
    ap::MALLE_JUMELLE,
    ap::POSTE_MONDES,
    ap::LARMES_SQUONK,
    ap::MARTEAU_HENRY,
    ap::HACHE_BUNYAN,
    ap::LASSO_PECOS,
    ap::BESACE_JOHNNY,
    ap::FER_BALEINE,
    ap::ARBALETE_TELL,
    ap::ESCARBOUCLE,
    ap::PIERRE_DRAGON,
    ap::CORNE_ROLLIBOCK,
    ap::CLEF_HORLOGER,
];

/// Cette chose n'existe-t-elle que dans les histoires ?
pub fn chose(id: Id) -> bool {
    let k = CHOSES.partition_point(|t| t.1 < id);
    CHOSES.get(k).is_some_and(|t| t.0 <= id) || CHOSES_DES_PAYS.contains(&id)
}

/// La pile telle qu'elle peut etre sur la Terre : sans chose inventee, ni enchantement (la trempe d'un acier n'en est pas un).
pub fn vraie(s: Stack) -> Option<Stack> {
    (!chose(s.id)).then_some(if crate::forge::de_forge(&s) { s } else { Stack { ench: Default::default(), ..s } })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn les_choses_inventees_se_reconnaissent() {
        use crate::{blocks as b, items as i};
        for c in [b::SPAWNER, b::ABYSS_PORTAL, i::PEARL, i::POTION, i::EMBER_CRYSTAL, crate::portail::SCEAU_JAPON, crate::portail::VOILE_TERRE, ap::MARTEAU_HENRY] {
            assert!(chose(c), "{c}");
        }
        for c in [b::STONE, b::CHEST, b::ENCHANT_TABLE, i::VOLT_DUST, i::RAW_FISH, i::ARROW, ap::DOLLAR, ap::MONTRE_TRAITE, b::OBSIDIAN] {
            assert!(!chose(c), "{c}");
        }
        assert!(CHOSES.windows(2).all(|w| w[0].0 <= w[0].1 && w[0].1 < w[1].0));
    }

    #[test]
    fn les_vraies_betes_ne_sont_pas_des_contes() {
        for e in [mk::COW, mk::VILLAGER, mk::KITSUNE, mk::OKAMI, us::MOUTON] {
            assert!(!etre(e) && permis(terre::GLOBE, e) && !permis(terre::ASTRAL, e));
        }
        for e in [mk::ZOMBIE, us::BIGFOOT, ch::DAHU] {
            assert!(etre(e) && !permis(terre::GLOBE, e) && permis(terre::ASTRAL, e));
        }
        // Personne deux fois, et chacun dans son pays.
        for (l, t) in [(USA, terre::USA), (SUISSE, terre::SUISSE)] {
            assert!(l.iter().all(|e| crate::betes::nation(*e).is_some_and(|n| n.terre == t)));
        }
        // La faune de la vraie Terre n'a que des betes vraies.
        assert!(crate::planete::faune::BETES.iter().enumerate().all(|(k, _)| !etre(crate::planete::faune::DEBUT + k as u32)));
    }
}

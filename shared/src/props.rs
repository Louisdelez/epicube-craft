//! La fiche de chaque bloc du jeu : les valeurs de son equivalent dans Minecraft Java 26.3 (Blocks.java,
//! FireBlock.java, etiquettes `mineable`), pour que le minage, les explosions, le feu et les poussoirs se
//! comportent comme dans Minecraft. Voir docs/parite-minecraft.md.
//!
//! Choix faits la ou l'equivalence n'est pas evidente :
//! - eau et lave : incassables (-1) dans Epicube, qui ne les vise pas ; resistance 100 comme Minecraft ;
//! - neige : c'est un sol enneige qui rend de la terre, donc les valeurs du bloc d'herbe enneige ;
//! - glycine celeste : un feuillage (Epicube la traite ainsi), pas la plante de chorus ;
//! - mousse lumineuse : valeurs du lichen lumineux, mais un cube plein, donc pas remplacable ;
//! - voile du torii et porte de lune : encore cassables (5) tant que leurs cadres ne les eteignent pas,
//!   comme ceux de Minecraft ; resistance et lumiere de Minecraft ;
//! - laine : cisaille (x5) ; feuillages : houe, cisaille (x15) et sabre (x1,5) ; toile : sabre ou cisaille.
use crate::blocks::*;

/// Outil qui convient.
pub const T_AUCUN: u8 = 0;
pub const T_PIOCHE: u8 = 1;
pub const T_HACHE: u8 = 2;
pub const T_PELLE: u8 = 3;
pub const T_HOUE: u8 = 4;
pub const T_EPEE: u8 = 5;
pub const T_CISAILLE: u8 = 6;

/// Ce que fait un poussoir de ce bloc : il le pousse, le detruit (en objet), bute dessus, ou le pousse sans
/// pouvoir le tirer.
pub const P_NORMAL: u8 = 0;
pub const P_DETRUIT: u8 = 1;
pub const P_BLOQUE: u8 = 2;
/// Il le pousse, mais un poussoir collant ne le tire pas et les blocs collants ne l'entrainent pas.
pub const P_POUSSE: u8 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Props {
    /// Nom stable, en francais sans accents : il ne change pas quand on renomme le bloc a l'ecran.
    pub key: &'static str,
    /// Duree de minage de base (-1 : incassable).
    pub hardness: f32,
    /// Resistance aux explosions.
    pub resistance: f32,
    /// Lumiere emise (allume, pour les blocs qui s'allument).
    pub light: u8,
    /// Outil qui convient (`T_*`).
    pub tool: u8,
    /// Niveau d'outil exige : 0 aucun, 1 bois, 2 pierre, 3 fer, 4 diamant.
    pub tier: u8,
    /// Sans le bon outil, le bloc ne laisse rien.
    pub needs_tool: bool,
    /// Inflammabilite : chance de prendre feu, chance de bruler (0, 0 : ininflammable).
    pub flame: (u8, u8),
    /// Un bloc pose a sa place le remplace (herbes, eau...).
    pub replaceable: bool,
    /// Ce que fait un poussoir (`P_*`).
    pub piston: u8,
}

type Row = (B, &'static str, f32, f32, u8, u8, u8, bool, (u8, u8), bool, u8);

const ROWS: &[Row] = &[
    (STONE, "pierre", 1.5, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (GRASS, "herbe", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (DIRT, "terre", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (COBBLE, "pierre_de_muraille", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (PLANKS, "planches", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (SAPLING, "jeune_cerisier", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (BEDROCK, "roche_mere", -1.0, 3600000.0, 0, T_AUCUN, 0, false, (0, 0), false, P_BLOQUE),
    (WATER, "eau", -1.0, 100.0, 0, T_AUCUN, 0, false, (0, 0), true, P_DETRUIT),
    (LAVA, "lave", -1.0, 100.0, 15, T_AUCUN, 0, false, (0, 0), true, P_DETRUIT),
    (SAND, "sable", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (GRAVEL, "gravier", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (GOLD_ORE, "minerai_or", 3.0, 3.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (IRON_ORE, "minerai_fer", 3.0, 3.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COAL_ORE, "minerai_charbon", 3.0, 3.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (LOG, "tronc_cedre", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (LEAVES, "feuilles", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (GLASS, "paroi_shoji", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (DIAMOND_ORE, "minerai_diamant", 3.0, 3.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    // Le minerai de redstone ne luit (9) que touche ; Epicube n'a pas encore cet etat : il reste eteint.
    (VOLT_ORE, "minerai_reiseki", 3.0, 3.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (SNOW, "neige", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (ICE, "glace", 0.5, 0.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (CRAFT, "etabli", 2.5, 2.5, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (FURNACE, "fourneau_kamado", 3.5, 3.5, 13, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (CHEST, "coffre_tansu", 2.5, 2.5, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (OBSIDIAN, "obsidienne", 50.0, 1200.0, 0, T_PIOCHE, 4, true, (0, 0), false, P_BLOQUE),
    (FARMLAND, "terre_labouree", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (WHEAT, "riz", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (CARROT, "daikon", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (TORCH, "lanterne_papier", 0.0, 0.0, 14, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (WIRE, "fil_reiseki", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (LEVER, "levier_bambou", 0.5, 0.5, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (SIGTORCH, "lanterne_hitodama", 0.0, 0.0, 7, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (LAMP, "lanterne_andon", 0.3, 0.3, 15, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (EXPLOSIVE, "feux_artifice", 0.0, 0.0, 0, T_AUCUN, 0, false, (15, 100), false, P_NORMAL),
    (BED, "futon", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (WOOL, "fourrure", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (ABYSS_ROCK, "roche_yomi", 0.4, 0.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (EMBER, "bloc_braise", 0.3, 0.3, 15, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (ABYSS_PORTAL, "voile_torii", 5.0, 0.0, 11, T_AUCUN, 0, false, (0, 0), false, P_BLOQUE),
    (ZENITH_STONE, "pierre_celeste", 3.0, 9.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (ZENITH_PORTAL, "porte_lune", 5.0, 3600000.0, 15, T_AUCUN, 0, false, (0, 0), false, P_BLOQUE),
    (BRICK, "tuile_kawara", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (TALLGRASS, "herbes_susuki", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (FLOWER, "lycoris_rouge", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (CACTUS, "cactus", 0.4, 0.4, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (IRON_BLOCK, "bloc_fer", 5.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (DOOR, "porte_fusuma", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (REPEATER, "relais_ofuda", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (COMPARATOR, "balance_onmyo", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (BUTTON, "sceau_hanko", 0.5, 0.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (PLATE, "plancher_rossignol", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (PISTON, "poussoir_karakuri", 1.5, 1.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (STICKY_PISTON, "poussoir_karakuri_gluant", 1.5, 1.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (PISTON_HEAD, "tete_poussoir", 1.5, 1.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_BLOQUE),
    (OBSERVER, "daruma_guetteur", 3.0, 3.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (VOLT_BLOCK, "bloc_reiseki", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (SUNDIAL, "cadran_solaire", 0.2, 0.2, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (DROPPER, "distributeur_karakuri", 3.5, 3.5, 0, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (HOPPER, "tremie_masu", 3.0, 4.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (NOTE, "tambour_taiko", 0.8, 0.8, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (RAIL, "rail", 0.7, 0.7, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (POWERED_RAIL, "rail_reiseki", 0.7, 0.7, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (DETECTOR_RAIL, "rail_guetteur", 0.7, 0.7, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (TRIPWIRE, "corde_shimenawa", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (HOOK, "piquet_shimenawa", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (TARGET, "cible_kyudo", 0.5, 0.5, 0, T_HOUE, 0, false, (15, 20), false, P_NORMAL),
    (SOY, "soja", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (KABU, "kabu", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (SUIKA, "suika", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (SUIKA_STEM, "tige_suika", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (KOKEMOMO, "buisson_kokemomo", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (KAGARI_NAE, "pousse_kagaribibana", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (UTSUBO_NAE, "pousse_utsubokazura", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (TEA, "theier", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (STEM, "tige_kabocha", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (KABOCHA, "kabocha", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (BAMBOO, "bambou", 1.0, 1.0, 0, T_HACHE, 0, false, (60, 60), false, P_DETRUIT),
    (TAKENOKO, "takenoko", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (TSUTA, "tsuta", 0.2, 0.2, 0, T_HACHE, 0, false, (15, 100), true, P_DETRUIT),
    (HOZUKI, "hozuki", 0.0, 0.0, 14, T_AUCUN, 0, false, (15, 60), false, P_DETRUIT),
    (HOZUKI_PLANT, "liane_hozuki", 0.0, 0.0, 14, T_AUCUN, 0, false, (15, 60), false, P_DETRUIT),
    (ONI_SHIITAKE, "chapeau_shiitake", 0.2, 0.2, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (ONI_BENITENGU, "chapeau_beni_tengu", 0.2, 0.2, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (KINOKO_E, "pied_champignon", 0.2, 0.2, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (COMPOSTER, "bac_compost", 0.6, 0.6, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (SMOKER, "gril_shichirin", 3.5, 3.5, 13, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (IRORI, "foyer_irori", 2.0, 2.0, 15, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (CEDAR_LEAVES, "feuillage_cedre", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (MAPLE_LEAVES, "feuillage_erable", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (MOSS, "mousse", 0.1, 0.1, 0, T_HOUE, 0, false, (5, 100), false, P_DETRUIT),
    (WARABI, "warabi", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (KAYA, "kaya", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (ZENMAI, "zenmai", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (KAREKI, "kareki", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (SASA, "sasa", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (KARESHIBA, "kareshiba", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (KARE_SUSUKI, "kare_susuki", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (HOTARUBUKURO, "hotarubukuro", 0.0, 0.0, 2, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (SATSUKI, "satsuki", 0.0, 0.0, 0, T_AUCUN, 0, false, (30, 60), false, P_DETRUIT),
    (SATSUKI_HANA, "satsuki_en_fleurs", 0.0, 0.0, 0, T_AUCUN, 0, false, (30, 60), false, P_DETRUIT),
    (NE_TSUCHI, "nebari_tsuchi", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (HIGENE, "higene", 0.0, 0.0, 0, T_AUCUN, 0, false, (30, 60), true, P_DETRUIT),
    (FUKI, "fuki", 0.0, 0.0, 0, T_CISAILLE, 0, false, (60, 100), false, P_DETRUIT),
    (AKITABUKI, "akitabuki", 0.1, 0.1, 0, T_HACHE, 0, false, (60, 100), false, P_DETRUIT),
    (AKITABUKI_E, "tige_akitabuki", 0.1, 0.1, 0, T_HACHE, 0, false, (60, 100), false, P_DETRUIT),
    (KAKAO, "kakao", 0.2, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (SARU, "saru_no_koshikake", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (OCHIBA, "ochiba", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), true, P_DETRUIT),
    (HAIGOKE, "haigoke", 0.1, 0.1, 0, T_HOUE, 0, false, (5, 100), false, P_DETRUIT),
    (HAIGOKE_SHIKI, "tapis_haigoke", 0.1, 0.1, 0, T_HOUE, 0, false, (5, 100), false, P_DETRUIT),
    (HAIGOKE_SHIKI_UE, "tapis_haigoke_haut", 0.1, 0.1, 0, T_HOUE, 0, false, (5, 100), false, P_DETRUIT),
    (HAIGOKE_TARE, "haigoke_pendante", 0.0, 0.0, 0, T_CISAILLE, 0, false, (5, 100), false, P_DETRUIT),
    (URUSHI_KAI, "amas_urushi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (URUSHI, "bloc_urushi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (KODAMA, "coeur_kodama", 10.0, 10.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (DORO, "boue", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (DORO_KATAME, "boue_tassee", 1.0, 3.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_NORMAL),
    (HIRUGI_NE, "racines_hirugi", 0.7, 0.7, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (DORO_NE, "racines_boueuses", 0.7, 0.7, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (HIRUGI_TSURI, "pousse_pendue_hirugi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (ARETSUCHI, "terre_aride", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (FUYODO, "fuyodo", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (KINSHI, "kinshi", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (HOTARU, "lichen_hotaru", 0.2, 0.2, 7, T_HACHE, 0, false, (15, 100), true, P_DETRUIT),
    (MOSS_CARPET, "tapis_mousse", 0.1, 0.1, 0, T_HOUE, 0, false, (5, 100), false, P_DETRUIT),
    (GLOW_MOSS, "mousse_lumineuse", 0.2, 0.2, 7, T_HACHE, 0, false, (15, 100), false, P_DETRUIT),
    (STALACTITE, "concretion", 1.5, 3.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (SLATE, "ardoise", 3.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (CRYSTAL, "cristal_roche", 1.5, 1.5, 5, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (BASALT, "basalte", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COBWEB, "toile_tsuchigumo", 4.0, 4.0, 0, T_EPEE, 1, true, (0, 0), false, P_DETRUIT),
    (LOTUS, "lotus", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (SPAWNER, "stele_maudite", 5.0, 5.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (CRIMSON_MOSS, "mousse_pourpre", 0.4, 0.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (SOUL_SAND, "sable_ames", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (ONIBI, "onibi", 0.0, 0.0, 10, T_AUCUN, 0, false, (0, 0), true, P_DETRUIT),
    (BONE_BLOCK, "bloc_ossements", 2.0, 2.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (SATETSU, "satetsu", 30.0, 1200.0, 0, T_PIOCHE, 4, true, (0, 0), false, P_NORMAL),
    (WISTERIA, "glycine_celeste", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (GATEWAY, "porte_celeste", -1.0, 3600000.0, 15, T_AUCUN, 0, false, (0, 0), false, P_BLOQUE),
    (VERMILION, "bois_vermillon", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (ENCHANT_TABLE, "autel_enchantement", 5.0, 1200.0, 7, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (BOOKSHELF, "bibliotheque", 1.5, 1.5, 0, T_HACHE, 0, false, (30, 20), false, P_NORMAL),
    (ANVIL, "enclume", 5.0, 1200.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (PLANK_SLAB, "demi_planches", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (STONE_SLAB, "demi_pierre", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COBBLE_SLAB, "demi_muraille", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (KAWARA_SLAB, "demi_tuile_kawara", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (VERMILION_SLAB, "demi_bois_vermillon", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (PLANK_STAIRS, "marches_planches", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (STONE_STAIRS, "marches_pierre", 1.5, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COBBLE_STAIRS, "marches_muraille", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (KAWARA_STAIRS, "marches_tuile_kawara", 2.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (VERMILION_STAIRS, "marches_bois_vermillon", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (PALISADE, "palissade_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (SHOJI, "cloison_shoji", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (ROPE_LADDER, "echelle_corde", 0.4, 0.4, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (TATAMI, "tatami", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (FIRE, "feu", 0.0, 0.0, 15, T_AUCUN, 0, false, (0, 0), true, P_DETRUIT),
    (TOISHI, "meule_toishi", 2.0, 6.0, 0, T_PIOCHE, 0, true, (0, 0), false, P_BLOQUE),
    (YAKUEN, "alambic_yakuen", 0.5, 0.5, 1, T_PIOCHE, 0, true, (0, 0), false, P_BLOQUE),
    (REISHI, "reishi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (MOCHI_BLOCK, "bloc_de_mochi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (MIZUAME_BLOCK, "bloc_de_mizuame", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (WOOD_BUTTON, "sceau_de_kiri", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (STONE_PLATE, "dalle_de_sanctuaire", 0.5, 0.5, 0, T_PIOCHE, 0, true, (0, 0), false, P_DETRUIT),
    (LIGHT_PLATE, "plateau_leger", 0.5, 0.5, 0, T_PIOCHE, 0, true, (0, 0), false, P_DETRUIT),
    (HEAVY_PLATE, "plateau_lourd", 0.5, 0.5, 0, T_PIOCHE, 0, true, (0, 0), false, P_DETRUIT),
    (TRAPPED_CHEST, "tansu_a_clochette", 2.5, 2.5, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (IRON_DOOR, "porte_de_kura", 5.0, 5.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (VOLT_ORE_LIT, "minerai_de_reiseki_allume", 3.0, 3.0, 9, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (SATOKIBI, "satokibi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (SHIITAKE, "shiitake", 0.0, 0.0, 1, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (BENITENGU, "beni_tengu_take", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (CACTUS_FLOWER, "fleur_de_saboten", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (SNOW_LAYER, "couche_de_neige", 0.1, 0.1, 0, T_PELLE, 0, true, (0, 0), true, P_DETRUIT),
    (KAMA, "kama", 2.0, 2.0, 0, T_PIOCHE, 0, true, (0, 0), false, P_NORMAL),
    (KOMBU, "kombu", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (NORI_BLOCK, "bloc_de_nori", 0.5, 2.5, 0, T_HOUE, 0, false, (30, 60), false, P_NORMAL),
    (BEE_NEST, "nid_de_mitsubachi", 0.3, 0.3, 0, T_HACHE, 0, false, (30, 20), false, P_DETRUIT),
    (BEEHIVE, "su_bako", 0.6, 0.6, 0, T_HACHE, 0, false, (5, 20), false, P_DETRUIT),
    (WAX_BLOCK, "bloc_de_cire", 0.6, 0.6, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (DISPENSER, "lanceur_karakuri", 3.5, 3.5, 0, T_PIOCHE, 1, true, (0, 0), false, P_BLOQUE),
    (ARTISAN, "artisan_karakuri", 1.5, 3.5, 0, T_PIOCHE, 0, false, (0, 0), false, P_BLOQUE),
    (ACTIVATOR_RAIL, "rail_d_eveil", 0.7, 0.7, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (SNOW_BLOCK, "bloc_de_neige", 0.2, 0.2, 0, T_PELLE, 0, true, (0, 0), false, P_NORMAL),
    (WARA, "botte_de_wara", 0.5, 0.5, 0, T_HOUE, 0, false, (60, 20), false, P_NORMAL),
    (COPPER_ORE, "minerai_akagane", 3.0, 3.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (RAW_IRON_BLOCK, "bloc_fer_brut", 5.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (RAW_GOLD_BLOCK, "bloc_or_brut", 5.0, 6.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (RAW_COPPER_BLOCK, "bloc_akagane_brut", 5.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (GOLD_BLOCK, "bloc_or", 3.0, 6.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (DIAMOND_BLOCK, "bloc_diamant", 5.0, 6.0, 0, T_PIOCHE, 3, true, (0, 0), false, P_NORMAL),
    (COAL_BLOCK, "bloc_charbon", 5.0, 6.0, 0, T_PIOCHE, 1, true, (5, 5), false, P_NORMAL),
    // L'akagane ouvrage (voir `copper`) : 3 de durete, 6 de resistance, une pioche de pierre au moins ; l'ampoule
    // allumee eclaire de 15, 12, 8 ou 4 selon sa patine.
    (COPPER_BLOCK, "bloc_akagane", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 1, "bloc_akagane_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 2, "bloc_akagane_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 3, "bloc_akagane_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 4, "bloc_akagane_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 5, "bloc_akagane_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 6, "bloc_akagane_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BLOCK + 7, "bloc_akagane_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER, "akagane_taille", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 1, "akagane_taille_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 2, "akagane_taille_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 3, "akagane_taille_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 4, "akagane_taille_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 5, "akagane_taille_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 6, "akagane_taille_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER + 7, "akagane_taille_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER, "akagane_cisele", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 1, "akagane_cisele_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 2, "akagane_cisele_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 3, "akagane_cisele_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 4, "akagane_cisele_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 5, "akagane_cisele_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 6, "akagane_cisele_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CHISELED_COPPER + 7, "akagane_cisele_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE, "grille_akagane", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 1, "grille_akagane_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 2, "grille_akagane_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 3, "grille_akagane_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 4, "grille_akagane_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 5, "grille_akagane_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 6, "grille_akagane_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_GRATE + 7, "grille_akagane_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB, "demi_akagane_taille", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 1, "demi_akagane_taille_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 2, "demi_akagane_taille_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 3, "demi_akagane_taille_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 4, "demi_akagane_taille_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 5, "demi_akagane_taille_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 6, "demi_akagane_taille_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_SLAB + 7, "demi_akagane_taille_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS, "marches_akagane_taille", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 1, "marches_akagane_taille_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 2, "marches_akagane_taille_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 3, "marches_akagane_taille_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 4, "marches_akagane_taille_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 5, "marches_akagane_taille_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 6, "marches_akagane_taille_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (CUT_COPPER_STAIRS + 7, "marches_akagane_taille_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB, "ampoule_akagane", 3.0, 6.0, 15, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 1, "ampoule_akagane_terni", 3.0, 6.0, 12, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 2, "ampoule_akagane_patine", 3.0, 6.0, 8, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 3, "ampoule_akagane_rokusho", 3.0, 6.0, 4, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 4, "ampoule_akagane_cire", 3.0, 6.0, 15, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 5, "ampoule_akagane_terni_cire", 3.0, 6.0, 12, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 6, "ampoule_akagane_patine_cire", 3.0, 6.0, 8, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BULB + 7, "ampoule_akagane_rokusho_cire", 3.0, 6.0, 4, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS, "koshi_akagane", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 1, "koshi_akagane_terni", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 2, "koshi_akagane_patine", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 3, "koshi_akagane_rokusho", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 4, "koshi_akagane_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 5, "koshi_akagane_terni_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 6, "koshi_akagane_patine_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_BARS + 7, "koshi_akagane_rokusho_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN, "kusari_akagane", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 1, "kusari_akagane_terni", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 2, "kusari_akagane_patine", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 3, "kusari_akagane_rokusho", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 4, "kusari_akagane_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 5, "kusari_akagane_terni_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 6, "kusari_akagane_patine_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_CHAIN + 7, "kusari_akagane_rokusho_cire", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (COPPER_LANTERN, "tsuridoro_akagane", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 1, "tsuridoro_akagane_terni", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 2, "tsuridoro_akagane_patine", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 3, "tsuridoro_akagane_rokusho", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 4, "tsuridoro_akagane_cire", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 5, "tsuridoro_akagane_terni_cire", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 6, "tsuridoro_akagane_patine_cire", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_LANTERN + 7, "tsuridoro_akagane_rokusho_cire", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (LIGHTNING_ROD, "hiraishin", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 1, "hiraishin_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 2, "hiraishin_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 3, "hiraishin_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 4, "hiraishin_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 5, "hiraishin_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 6, "hiraishin_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (LIGHTNING_ROD + 7, "hiraishin_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (IRON_BARS, "koshi_fer", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (IRON_CHAIN, "kusari_fer", 5.0, 6.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (LANTERN, "tsuridoro", 3.5, 3.5, 15, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_TORCH, "bonbori_akagane", 0.0, 0.0, 14, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR, "porte_akagane", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 1, "porte_akagane_terni", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 2, "porte_akagane_patine", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 3, "porte_akagane_rokusho", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 4, "porte_akagane_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 5, "porte_akagane_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 6, "porte_akagane_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_DOOR + 7, "porte_akagane_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_TRAPDOOR, "trappe_akagane", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 1, "trappe_akagane_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 2, "trappe_akagane_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 3, "trappe_akagane_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 4, "trappe_akagane_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 5, "trappe_akagane_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 6, "trappe_akagane_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_TRAPDOOR + 7, "trappe_akagane_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (COPPER_CHEST, "tansu_akagane", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 1, "tansu_akagane_terni", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 2, "tansu_akagane_patine", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 3, "tansu_akagane_rokusho", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 4, "tansu_akagane_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 5, "tansu_akagane_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 6, "tansu_akagane_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_CHEST + 7, "tansu_akagane_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_BLOQUE),
    (COPPER_STATUE, "statue_karakuri", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 1, "statue_karakuri_terni", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 2, "statue_karakuri_patine", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 3, "statue_karakuri_rokusho", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 4, "statue_karakuri_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 5, "statue_karakuri_terni_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 6, "statue_karakuri_patine_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (COPPER_STATUE + 7, "statue_karakuri_rokusho_cire", 3.0, 6.0, 0, T_PIOCHE, 0, false, (0, 0), false, P_DETRUIT),
    (CARVED_KABOCHA, "kabocha_sculptee", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (KABOCHA_LANTERN, "kabocha_chochin", 1.0, 1.0, 15, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (TRAPDOOR, "age_buta", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (IRON_TRAPDOOR, "trappe_kura", 5.0, 5.0, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    // Les fourrures teintes (la blanche est WOOL).
    (crate::dyes::START + 1, "fourrure_orange", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 2, "fourrure_magenta", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 3, "fourrure_bleu_clair", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 4, "fourrure_jaune", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 5, "fourrure_vert_clair", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 6, "fourrure_rose", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 7, "fourrure_grise", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 8, "fourrure_gris_clair", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 9, "fourrure_cyan", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 10, "fourrure_violette", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 11, "fourrure_bleue", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 12, "fourrure_brune", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 13, "fourrure_verte", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 14, "fourrure_rouge", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    (crate::dyes::START + 15, "fourrure_noire", 0.8, 0.8, 0, T_CISAILLE, 0, false, (30, 60), false, P_NORMAL),
    // Le mosen (les tapis) : 0,1, inflammable (60, 20). La paroi et la cloison shoji teintes (le verre et les
    // vitres teintes) : 0,3.
    (crate::dyes::START + 16, "mosen_blanc", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 17, "mosen_orange", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 18, "mosen_magenta", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 19, "mosen_bleu_clair", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 20, "mosen_jaune", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 21, "mosen_vert_clair", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 22, "mosen_rose", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 23, "mosen_gris", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 24, "mosen_gris_clair", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 25, "mosen_cyan", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 26, "mosen_violet", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 27, "mosen_bleu", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 28, "mosen_brun", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 29, "mosen_vert", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 30, "mosen_rouge", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 31, "mosen_noir", 0.1, 0.1, 0, T_AUCUN, 0, false, (60, 20), false, P_NORMAL),
    (crate::dyes::START + 32, "paroi_shoji_blanche", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 33, "paroi_shoji_orange", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 34, "paroi_shoji_magenta", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 35, "paroi_shoji_bleu_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 36, "paroi_shoji_jaune", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 37, "paroi_shoji_vert_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 38, "paroi_shoji_rose", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 39, "paroi_shoji_grise", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 40, "paroi_shoji_gris_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 41, "paroi_shoji_cyan", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 42, "paroi_shoji_violette", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 43, "paroi_shoji_bleue", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 44, "paroi_shoji_brune", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 45, "paroi_shoji_verte", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 46, "paroi_shoji_rouge", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 47, "paroi_shoji_noire", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 48, "cloison_shoji_blanche", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 49, "cloison_shoji_orange", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 50, "cloison_shoji_magenta", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 51, "cloison_shoji_bleu_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 52, "cloison_shoji_jaune", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 53, "cloison_shoji_vert_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 54, "cloison_shoji_rose", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 55, "cloison_shoji_grise", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 56, "cloison_shoji_gris_clair", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 57, "cloison_shoji_cyan", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 58, "cloison_shoji_violette", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 59, "cloison_shoji_bleue", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 60, "cloison_shoji_brune", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 61, "cloison_shoji_verte", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 62, "cloison_shoji_rouge", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 63, "cloison_shoji_noire", 0.3, 0.3, 0, T_AUCUN, 0, false, (0, 0), false, P_NORMAL),
    // Le raku (la terre cuite teinte : 1,25 et 4,2, une pioche), le carreau d'Arita (l'emaillee : 1,4 ; un poussoir
    // le pousse mais ne le tire pas), la poudre de shikkui (0,5, a la pelle), le shikkui, son demi-bloc et ses
    // marches (le beton : 1,8, une pioche).
    (crate::dyes::START + 64, "raku_blanc", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 65, "raku_orange", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 66, "raku_magenta", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 67, "raku_bleu_clair", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 68, "raku_jaune", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 69, "raku_vert_clair", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 70, "raku_rose", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 71, "raku_gris", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 72, "raku_gris_clair", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 73, "raku_cyan", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 74, "raku_violet", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 75, "raku_bleu", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 76, "raku_brun", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 77, "raku_vert", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 78, "raku_rouge", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 79, "raku_noir", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 80, "carreau_arita_blanc", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 81, "carreau_arita_orange", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 82, "carreau_arita_magenta", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 83, "carreau_arita_bleu_clair", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 84, "carreau_arita_jaune", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 85, "carreau_arita_vert_clair", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 86, "carreau_arita_rose", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 87, "carreau_arita_gris", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 88, "carreau_arita_gris_clair", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 89, "carreau_arita_cyan", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 90, "carreau_arita_violet", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 91, "carreau_arita_bleu", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 92, "carreau_arita_brun", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 93, "carreau_arita_vert", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 94, "carreau_arita_rouge", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 95, "carreau_arita_noir", 1.4, 1.4, 0, T_PIOCHE, 1, true, (0, 0), false, P_POUSSE),
    (crate::dyes::START + 96, "poudre_shikkui_blanche", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 97, "poudre_shikkui_orange", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 98, "poudre_shikkui_magenta", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 99, "poudre_shikkui_bleu_clair", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 100, "poudre_shikkui_jaune", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 101, "poudre_shikkui_vert_clair", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 102, "poudre_shikkui_rose", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 103, "poudre_shikkui_grise", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 104, "poudre_shikkui_gris_clair", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 105, "poudre_shikkui_cyan", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 106, "poudre_shikkui_violette", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 107, "poudre_shikkui_bleue", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 108, "poudre_shikkui_brune", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 109, "poudre_shikkui_verte", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 110, "poudre_shikkui_rouge", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 111, "poudre_shikkui_noire", 0.5, 0.5, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 112, "shikkui_blanc", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 113, "shikkui_orange", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 114, "shikkui_magenta", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 115, "shikkui_bleu_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 116, "shikkui_jaune", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 117, "shikkui_vert_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 118, "shikkui_rose", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 119, "shikkui_gris", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 120, "shikkui_gris_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 121, "shikkui_cyan", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 122, "shikkui_violet", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 123, "shikkui_bleu", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 124, "shikkui_brun", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 125, "shikkui_vert", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 126, "shikkui_rouge", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 127, "shikkui_noir", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 128, "demi_shikkui_blanc", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 129, "demi_shikkui_orange", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 130, "demi_shikkui_magenta", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 131, "demi_shikkui_bleu_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 132, "demi_shikkui_jaune", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 133, "demi_shikkui_vert_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 134, "demi_shikkui_rose", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 135, "demi_shikkui_gris", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 136, "demi_shikkui_gris_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 137, "demi_shikkui_cyan", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 138, "demi_shikkui_violet", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 139, "demi_shikkui_bleu", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 140, "demi_shikkui_brun", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 141, "demi_shikkui_vert", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 142, "demi_shikkui_rouge", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 143, "demi_shikkui_noir", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 144, "marches_shikkui_blanc", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 145, "marches_shikkui_orange", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 146, "marches_shikkui_magenta", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 147, "marches_shikkui_bleu_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 148, "marches_shikkui_jaune", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 149, "marches_shikkui_vert_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 150, "marches_shikkui_rose", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 151, "marches_shikkui_gris", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 152, "marches_shikkui_gris_clair", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 153, "marches_shikkui_cyan", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 154, "marches_shikkui_violet", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 155, "marches_shikkui_bleu", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 156, "marches_shikkui_brun", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 157, "marches_shikkui_vert", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 158, "marches_shikkui_rouge", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    (crate::dyes::START + 159, "marches_shikkui_noir", 1.8, 1.8, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    // Les futons teints (le blanc est BED) : 0,2, un poussoir les defait. Les bougies rosoku teintes : 0,1, trois de
    // lumiere par bougie allumee, un poussoir les defait.
    (crate::dyes::START + 161, "futon_orange", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 162, "futon_magenta", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 163, "futon_bleu_clair", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 164, "futon_jaune", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 165, "futon_vert_clair", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 166, "futon_rose", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 167, "futon_gris", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 168, "futon_gris_clair", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 169, "futon_cyan", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 170, "futon_violet", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 171, "futon_bleu", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 172, "futon_brun", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 173, "futon_vert", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 174, "futon_rouge", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 175, "futon_noir", 0.2, 0.2, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 176, "bougie_blanche", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 177, "bougie_orange", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 178, "bougie_magenta", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 179, "bougie_bleu_clair", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 180, "bougie_jaune", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 181, "bougie_vert_clair", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 182, "bougie_rose", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 183, "bougie_grise", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 184, "bougie_gris_clair", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 185, "bougie_cyan", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 186, "bougie_violette", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 187, "bougie_bleue", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 188, "bougie_brune", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 189, "bougie_verte", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 190, "bougie_rouge", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::dyes::START + 191, "bougie_noire", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    // Les bannieres nobori, debout puis accrochees (BannerBlock, WallBannerBlock) : 1 de durete, a la hache ; elles
    // ne brulent pas et un poussoir ne les deplace pas (elles gardent leurs motifs a part).
    (crate::dyes::START + 192, "nobori_blanc", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 193, "nobori_orange", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 194, "nobori_magenta", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 195, "nobori_bleu_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 196, "nobori_jaune", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 197, "nobori_vert_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 198, "nobori_rose", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 199, "nobori_gris", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 200, "nobori_gris_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 201, "nobori_cyan", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 202, "nobori_violet", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 203, "nobori_bleu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 204, "nobori_brun", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 205, "nobori_vert", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 206, "nobori_rouge", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 207, "nobori_noir", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 208, "nobori_mural_blanc", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 209, "nobori_mural_orange", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 210, "nobori_mural_magenta", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 211, "nobori_mural_bleu_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 212, "nobori_mural_jaune", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 213, "nobori_mural_vert_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 214, "nobori_mural_rose", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 215, "nobori_mural_gris", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 216, "nobori_mural_gris_clair", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 217, "nobori_mural_cyan", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 218, "nobori_mural_violet", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 219, "nobori_mural_bleu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 220, "nobori_mural_brun", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 221, "nobori_mural_vert", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 222, "nobori_mural_rouge", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    (crate::dyes::START + 223, "nobori_mural_noir", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_BLOQUE),
    // Les petites fleurs (FlowerBlock : se cassent d'un coup, brulent comme le coquelicot).
    (crate::flowers::START + 0, "tanpopo", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 1, "tanpopo_doree", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 2, "kakitsubata", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 3, "azami", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 4, "nazuna", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 5, "tsubaki", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 6, "oniyuri", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 7, "shirayuri", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 8, "nadeshiko", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 9, "nojigiku", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 10, "kikyo", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 11, "suzuran", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    // Les grandes fleurs (TallFlowerBlock) et les petales de sakura (PinkPetalsBlock).
    (crate::flowers::HIMAWARI + 0, "himawari", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::HIMAWARI + 1, "hagi", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::HIMAWARI + 2, "tsutsuji", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::HIMAWARI + 3, "shakuyaku", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::HANABIRA, "hanabira", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 12, "kuro_higanbana", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 13, "kagaribibana", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 14, "gekka_bijin", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::START + 15, "gekka_bijin_ferme", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::UTSUBOKAZURA, "utsubokazura", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::NOBANA, "nobana", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    (crate::flowers::KUSUDAMA, "kusudama", 0.0, 0.0, 0, T_AUCUN, 0, false, (60, 100), false, P_DETRUIT),
    // Le gunjo (le lapis-lazuli) : 3 de durete et de resistance, une pioche de pierre au moins.
    (GUNJO_ORE, "minerai_gunjo", 3.0, 3.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    (GUNJO_BLOCK, "bloc_gunjo", 3.0, 3.0, 0, T_PIOCHE, 2, true, (0, 0), false, P_NORMAL),
    // L'argile nendo (0,6, a la pelle) et la terre cuite suyaki (1,25 et 4,2, une pioche).
    (NENDO, "argile_nendo", 0.6, 0.6, 0, T_PELLE, 0, false, (0, 0), false, P_NORMAL),
    (SUYAKI, "terre_cuite_suyaki", 1.25, 4.2, 0, T_PIOCHE, 1, true, (0, 0), false, P_NORMAL),
    // La bougie rosoku de cire nue (0,1 ; trois de lumiere par bougie allumee) et la natte goza (le lit de paille :
    // 0,2 ; elle brule comme la paille, 30 et 60).
    (ROSOKU, "bougie", 0.1, 0.1, 3, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (GOZA, "natte_goza", 0.2, 0.2, 0, T_AUCUN, 0, false, (30, 60), false, P_DETRUIT),
    // Le metier hataori (le metier a tisser) : 2,5, a la hache ; il ne prend pas feu.
    (LOOM, "metier_hataori", 2.5, 2.5, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    // Les essences de bois (`woods`) : les troncs (2 et 2, a la hache ; ils brulent lentement, 5 et 5), les planches
    // (2 et 3 ; 5 et 20), les feuillages (0,2, a la houe ; 30 et 60 ; un poussoir les defait) et les pousses (cassees
    // d'un coup). Le tronc et les planches de hinoki, le feuillage et la pousse de sakura, le feuillage de sugi et le
    // feuillage rouge de kaede sont plus haut, sous leur nom d'avant.
    (crate::woods::START + 1, "tronc_sugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 2, "tronc_shirakaba", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 3, "tronc_kusu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 4, "tronc_matsu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 5, "tronc_keyaki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 6, "tronc_hirugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 7, "tronc_sakura", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 8, "tronc_yanagi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 9, "tronc_kaede", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 65, "planches_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 66, "planches_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 67, "planches_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 68, "planches_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 69, "planches_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 70, "planches_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 71, "planches_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 72, "planches_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 73, "planches_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 80, "feuillage_hinoki", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 82, "feuillage_shirakaba", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 83, "feuillage_kusu", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 84, "feuillage_matsu", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 85, "feuillage_keyaki", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 86, "feuillage_hirugi", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 88, "feuillage_yanagi", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::START + 96, "pousse_hinoki", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 97, "pousse_sugi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 98, "pousse_shirakaba", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 99, "pousse_kusu", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 100, "pousse_matsu", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 101, "pousse_keyaki", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 102, "pousse_hirugi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 104, "pousse_yanagi", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 105, "pousse_kaede", 0.0, 0.0, 0, T_AUCUN, 0, false, (0, 0), false, P_DETRUIT),
    // Le tronc ecorce, le bois et le bois ecorce de chaque essence : comme le tronc (2 et 2, a la hache ; 5 et 5).
    (crate::woods::START + 16, "tronc_ecorce_hinoki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 17, "tronc_ecorce_sugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 18, "tronc_ecorce_shirakaba", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 19, "tronc_ecorce_kusu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 20, "tronc_ecorce_matsu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 21, "tronc_ecorce_keyaki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 22, "tronc_ecorce_hirugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 23, "tronc_ecorce_sakura", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 24, "tronc_ecorce_yanagi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 25, "tronc_ecorce_kaede", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 32, "bois_hinoki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 33, "bois_sugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 34, "bois_shirakaba", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 35, "bois_kusu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 36, "bois_matsu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 37, "bois_keyaki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 38, "bois_hirugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 39, "bois_sakura", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 40, "bois_yanagi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 41, "bois_kaede", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 48, "bois_ecorce_hinoki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 49, "bois_ecorce_sugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 50, "bois_ecorce_shirakaba", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 51, "bois_ecorce_kusu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 52, "bois_ecorce_matsu", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 53, "bois_ecorce_keyaki", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 54, "bois_ecorce_hirugi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 55, "bois_ecorce_sakura", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 56, "bois_ecorce_yanagi", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 57, "bois_ecorce_kaede", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    // La menuiserie des essences : le demi-plancher, les marches, le kakine (la cloture) et le kido (le portillon),
    // comme leurs planches (2 et 3, a la hache ; 5 et 20). Le demi-plancher et les marches de hinoki sont plus haut.
    (crate::woods::START + 113, "demi_plancher_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 114, "demi_plancher_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 115, "demi_plancher_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 116, "demi_plancher_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 117, "demi_plancher_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 118, "demi_plancher_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 119, "demi_plancher_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 120, "demi_plancher_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 121, "demi_plancher_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 129, "marches_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 130, "marches_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 131, "marches_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 132, "marches_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 133, "marches_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 134, "marches_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 135, "marches_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 136, "marches_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 137, "marches_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 144, "kakine_hinoki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 145, "kakine_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 146, "kakine_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 147, "kakine_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 148, "kakine_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 149, "kakine_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 150, "kakine_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 151, "kakine_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 152, "kakine_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 153, "kakine_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 160, "kido_hinoki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 161, "kido_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 162, "kido_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 163, "kido_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 164, "kido_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 165, "kido_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 166, "kido_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 167, "kido_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 168, "kido_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 169, "kido_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    // Portes fusuma, trappes age-buta, planchers rossignols et sceaux des autres essences : ceux de hinoki ont
    // leur fiche plus haut. Ils ne brulent pas.
    (crate::woods::START + 177, "porte_sugi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 178, "porte_shirakaba", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 179, "porte_kusu", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 180, "porte_matsu", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 181, "porte_keyaki", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 182, "porte_hirugi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 183, "porte_sakura", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 184, "porte_yanagi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 185, "porte_kaede", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 193, "age_buta_sugi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 194, "age_buta_shirakaba", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 195, "age_buta_kusu", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 196, "age_buta_matsu", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 197, "age_buta_keyaki", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 198, "age_buta_hirugi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 199, "age_buta_sakura", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 200, "age_buta_yanagi", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 201, "age_buta_kaede", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 209, "plancher_rossignol_sugi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 210, "plancher_rossignol_shirakaba", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 211, "plancher_rossignol_kusu", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 212, "plancher_rossignol_matsu", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 213, "plancher_rossignol_keyaki", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 214, "plancher_rossignol_hirugi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 215, "plancher_rossignol_sakura", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 216, "plancher_rossignol_yanagi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 217, "plancher_rossignol_kaede", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 225, "sceau_sugi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 226, "sceau_shirakaba", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 227, "sceau_kusu", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 228, "sceau_matsu", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 229, "sceau_keyaki", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 230, "sceau_hirugi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 231, "sceau_sakura", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 232, "sceau_yanagi", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 233, "sceau_kaede", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    // Les panneaux (SignBlock, les quatre formes) : 1, a la hache, qu'un poussoir detruit ; ils ne brulent pas.
    (crate::woods::START + 240, "kanban_hinoki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 241, "kanban_sugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 242, "kanban_shirakaba", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 243, "kanban_kusu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 244, "kanban_matsu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 245, "kanban_keyaki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 246, "kanban_hirugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 247, "kanban_sakura", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 248, "kanban_yanagi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 249, "kanban_kaede", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 256, "kanban_mural_hinoki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 257, "kanban_mural_sugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 258, "kanban_mural_shirakaba", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 259, "kanban_mural_kusu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 260, "kanban_mural_matsu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 261, "kanban_mural_keyaki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 262, "kanban_mural_hirugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 263, "kanban_mural_sakura", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 264, "kanban_mural_yanagi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 265, "kanban_mural_kaede", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 272, "ema_hinoki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 273, "ema_sugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 274, "ema_shirakaba", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 275, "ema_kusu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 276, "ema_matsu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 277, "ema_keyaki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 278, "ema_hirugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 279, "ema_sakura", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 280, "ema_yanagi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 281, "ema_kaede", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 288, "ema_murale_hinoki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 289, "ema_murale_sugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 290, "ema_murale_shirakaba", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 291, "ema_murale_kusu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 292, "ema_murale_matsu", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 293, "ema_murale_keyaki", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 294, "ema_murale_hirugi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 295, "ema_murale_sakura", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 296, "ema_murale_yanagi", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 297, "ema_murale_kaede", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    // Les tanas (ShelfBlock) : 2, a la hache, inflammables comme la bibliotheque ; un poussoir ne les bouge pas.
    (crate::woods::START + 304, "tana_hinoki", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 305, "tana_sugi", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 306, "tana_shirakaba", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 307, "tana_kusu", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 308, "tana_matsu", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 309, "tana_keyaki", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 310, "tana_hirugi", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 311, "tana_sakura", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 312, "tana_yanagi", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 313, "tana_kaede", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    // Le jeu de bambou (essence 10) : comme les autres essences, forme par forme ; la botte comme un tronc, la
    // mosaique comme les planches.
    (crate::woods::START + 10, "botte_bambou", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 26, "botte_bambou_ecorcee", 2.0, 2.0, 0, T_HACHE, 0, false, (5, 5), false, P_NORMAL),
    (crate::woods::START + 74, "planches_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 122, "demi_plancher_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 138, "marches_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 170, "kido_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 186, "porte_bambou", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 202, "age_buta_bambou", 3.0, 3.0, 0, T_HACHE, 0, false, (0, 0), false, P_NORMAL),
    (crate::woods::START + 218, "plancher_rossignol_bambou", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 234, "sceau_bambou", 0.5, 0.5, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 250, "kanban_bambou", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 266, "kanban_mural_bambou", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 282, "ema_bambou", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 298, "ema_murale_bambou", 1.0, 1.0, 0, T_HACHE, 0, false, (0, 0), false, P_DETRUIT),
    (crate::woods::START + 314, "tana_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (30, 20), false, P_BLOQUE),
    (crate::woods::START + 346, "mosaique_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 362, "demi_plancher_mosaique_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::START + 378, "marches_mosaique_bambou", 2.0, 3.0, 0, T_HACHE, 0, false, (5, 20), false, P_NORMAL),
    (crate::woods::KAEDE_ORANGE, "feuillage_kaede_orange", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::KAEDE_GOLD, "feuillage_kaede_dore", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::SATSUKI_LEAVES, "feuillage_satsuki", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
    (crate::woods::SATSUKI_HANA_LEAVES, "feuillage_satsuki_en_fleurs", 0.2, 0.2, 0, T_HOUE, 0, false, (30, 60), false, P_DETRUIT),
];

fn table() -> &'static Vec<Option<Props>> {
    static TABLE: std::sync::OnceLock<Vec<Option<Props>>> = std::sync::OnceLock::new();
    TABLE.get_or_init(|| {
        let mut t = vec![None; row(HIGH_END).max(crate::mods::FIRST_BLOCK as usize)];
        for &(b, key, hardness, resistance, light, tool, tier, needs_tool, flame, replaceable, piston) in ROWS {
            t[row(b)] = Some(Props { key, hardness, resistance, light, tool, tier, needs_tool, flame, replaceable, piston });
        }
        t
    })
}

/// Rang d'un bloc du jeu dans la table : les premiers, puis ceux de `HIGH`.
fn row(b: B) -> usize {
    if b < crate::mods::FIRST_BLOCK {
        b as usize
    } else {
        crate::mods::FIRST_BLOCK as usize + b.saturating_sub(HIGH.start) as usize
    }
}

/// La fiche d'un bloc du jeu (None pour l'air, les blocs de mods et les numeros libres).
pub fn props(b: B) -> Option<&'static Props> {
    if b == AIR || crate::mods::is_mod_block(b) || (b >= crate::mods::FIRST_BLOCK && !(HIGH.start..HIGH_END).contains(&b)) {
        return None;
    }
    table().get(row(b))?.as_ref()
}

/// Nom stable d'un bloc du jeu.
pub fn key(b: B) -> Option<&'static str> {
    props(b).map(|p| p.key)
}

/// Le bloc du jeu qui porte ce nom stable. Les blocs de bois d'avant les essences repondent aussi au nom de leur
/// essence, comme les autres.
pub fn by_key(key: &str) -> Option<B> {
    ROWS.iter().find(|r| r.1 == key).map(|r| r.0).or(match key {
        "tronc_hinoki" => Some(LOG),
        "planches_hinoki" => Some(PLANKS),
        "demi_plancher_hinoki" => Some(PLANK_SLAB),
        "marches_hinoki" => Some(PLANK_STAIRS),
        "porte_hinoki" => Some(DOOR),
        "age_buta_hinoki" => Some(TRAPDOOR),
        "plancher_rossignol_hinoki" => Some(PLATE),
        "sceau_hinoki" => Some(WOOD_BUTTON),
        "feuillage_sakura" => Some(LEAVES),
        "pousse_sakura" => Some(SAPLING),
        "feuillage_sugi" => Some(CEDAR_LEAVES),
        "feuillage_kaede" | "feuillage_kaede_rouge" => Some(MAPLE_LEAVES),
        _ => None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque bloc du jeu a sa fiche, une seule, et chaque nom stable est unique.
    #[test]
    fn every_block_has_one_sheet() {
        let mut keys = std::collections::HashSet::new();
        // Tout bloc qui porte un nom a sa fiche ; les numeros libres n'en ont pas.
        // Les blocs du jeu sont numerotes sans trou de 1 au dernier (le feu, pour l'instant) : chacun a sa
        // fiche, et les numeros libres qui suivent n'en ont pas.
        let missing: Vec<B> = (1..=COAL_BLOCK).filter(|b| props(*b).is_none()).collect();
        assert!(missing.is_empty(), "blocs sans fiche : {missing:?}");
        assert!((COAL_BLOCK + 1..crate::mods::FIRST_BLOCK).all(|b| props(b).is_none()));
        for b in base_ids() {
            let p = props(b).unwrap();
            assert!(keys.insert(p.key), "nom en double : {}", p.key);
            assert_eq!(by_key(p.key), Some(b));
        }
        assert_eq!(ROWS.len(), keys.len(), "une ligne de trop ou en double");
        assert!(props(AIR).is_none() && props(crate::mods::FIRST_BLOCK).is_none());
        // Les blocs de `HIGH` se suivent eux aussi sans trou.
        // L'akagane ouvrage, puis les blocs suivants ; entre les deux, des numeros gardes pour l'akagane.
        assert!((HIGH.start..crate::copper::END).chain(crate::copper::RESERVED_END..crate::dyes::START).all(|b| props(b).is_some()) && props(HIGH_END).is_none());
        // Les blocs teints : chaque forme qui existe en seize couleurs, la place de la fourrure blanche vide.
        let made = (crate::dyes::START..crate::dyes::END).filter(|b| props(*b).is_some()).count();
        // La fourrure et le futon ont leur blanc ailleurs (WOOL, BED) : quinze places chacun.
        assert_eq!(made, 2 * 15 + 16 * (crate::dyes::MADE as usize - 2));
        assert!((1..16).all(|c| props(crate::dyes::wool(c)).is_some_and(|p| p.tool == T_CISAILLE)));
        assert_eq!((crate::woods::START, HIGH_END, TAKENOKO, TSUTA), (LOOM + 1, crate::woods::END + 48, crate::woods::END, crate::woods::END + 1));
        let hard = |b: B| props(b).map(|p| (p.key, p.hardness, p.tool, p.flame, p.piston));
        // Le bambou et sa pousse : 1, a la hache, et le sabre les fend d'un coup.
        assert_eq!((hard(BAMBOO), hard(TAKENOKO)), (Some(("bambou", 1.0, T_HACHE, (60, 60), P_DETRUIT)), Some(("takenoko", 1.0, T_HACHE, (0, 0), P_DETRUIT))));
        // Les essences de bois : chaque bloc de leur plage a sa fiche, les places gardees n'en ont pas.
        assert!((crate::woods::START..crate::woods::END).all(|b| props(b).is_some() == crate::woods::of(b).is_some()));
        assert_eq!(hard(crate::woods::log(crate::woods::SUGI)), Some(("tronc_sugi", 2.0, T_HACHE, (5, 5), P_NORMAL)));
        assert_eq!(hard(crate::woods::planks(crate::woods::KEYAKI)), Some(("planches_keyaki", 2.0, T_HACHE, (5, 20), P_NORMAL)));
        assert_eq!(hard(crate::woods::leaves(crate::woods::HINOKI)), Some(("feuillage_hinoki", 0.2, T_HOUE, (30, 60), P_DETRUIT)));
        assert_eq!(hard(crate::woods::KAEDE_GOLD), Some(("feuillage_kaede_dore", 0.2, T_HOUE, (30, 60), P_DETRUIT)));
        assert_eq!(hard(crate::woods::sapling(crate::woods::KAEDE)), Some(("pousse_kaede", 0.0, T_AUCUN, (0, 0), P_DETRUIT)));
        assert_eq!((by_key("tronc_hinoki"), by_key("tronc_cedre"), by_key("pousse_sakura")), (Some(LOG), Some(LOG), Some(SAPLING)));
        // La menuiserie de chaque essence, comme ses planches.
        let wood = |b: B| hard(b).map(|x| (x.0, x.1, x.2, x.3));
        assert_eq!(wood(crate::woods::slab(crate::woods::SUGI)), Some(("demi_plancher_sugi", 2.0, T_HACHE, (5, 20))));
        assert_eq!(wood(crate::woods::stairs(crate::woods::KAEDE)), Some(("marches_kaede", 2.0, T_HACHE, (5, 20))));
        assert_eq!(wood(crate::woods::fence(crate::woods::HINOKI)), Some(("kakine_hinoki", 2.0, T_HACHE, (5, 20))));
        assert_eq!(wood(crate::woods::gate(crate::woods::YANAGI)), Some(("kido_yanagi", 2.0, T_HACHE, (5, 20))));
        assert_eq!((by_key("demi_plancher_hinoki"), by_key("demi_planches"), by_key("marches_hinoki")), (Some(PLANK_SLAB), Some(PLANK_SLAB), Some(PLANK_STAIRS)));
        assert!((0..crate::woods::COUNT).all(|e| props(crate::woods::gate(e)).is_some_and(|p| p.resistance == 3.0)));
        // Portes et trappes (3, hache), planchers rossignols et sceaux (0,5) de chaque essence : aucun ne brule.
        assert_eq!(wood(crate::woods::door(crate::woods::SUGI)), Some(("porte_sugi", 3.0, T_HACHE, (0, 0))));
        assert_eq!(wood(crate::woods::trapdoor(crate::woods::KAEDE)), Some(("age_buta_kaede", 3.0, T_HACHE, (0, 0))));
        assert_eq!(wood(crate::woods::plate(crate::woods::SAKURA)), Some(("plancher_rossignol_sakura", 0.5, T_HACHE, (0, 0))));
        assert_eq!(wood(crate::woods::button(crate::woods::YANAGI)), Some(("sceau_yanagi", 0.5, T_HACHE, (0, 0))));
        assert_eq!((by_key("porte_hinoki"), by_key("porte_fusuma"), by_key("sceau_hinoki")), (Some(DOOR), Some(DOOR), Some(WOOD_BUTTON)));
        // Les panneaux : 1, a la hache, detruits par un poussoir, sous leurs quatre formes.
        for (b, key) in [(crate::woods::sign(crate::woods::HINOKI), "kanban_hinoki"), (crate::woods::wall_sign(crate::woods::SUGI), "kanban_mural_sugi"), (crate::woods::ema(crate::woods::KAEDE), "ema_kaede"), (crate::woods::wall_ema(crate::woods::YANAGI), "ema_murale_yanagi")] {
            assert_eq!(hard(b), Some((key, 1.0, T_HACHE, (0, 0), P_DETRUIT)));
        }
        // Les tanas : 2 et 3, a la hache, inflammables, immobiles.
        assert_eq!(hard(crate::woods::shelf(crate::woods::KUSU)), Some(("tana_kusu", 2.0, T_HACHE, (30, 20), P_BLOQUE)));
        // Les bannieres nobori (1, a la hache, qu'un poussoir ne bouge pas) et le metier hataori (2,5).
        assert_eq!(hard(crate::dyes::banner(crate::dyes::RED)), Some(("nobori_rouge", 1.0, T_HACHE, (0, 0), P_BLOQUE)));
        assert_eq!(hard(crate::dyes::wall_banner(crate::dyes::WHITE)), Some(("nobori_mural_blanc", 1.0, T_HACHE, (0, 0), P_BLOQUE)));
        assert_eq!(hard(LOOM), Some(("metier_hataori", 2.5, T_HACHE, (0, 0), P_NORMAL)));
        // Les futons et la natte goza : 0,2, defaits par un poussoir ; seule la natte brule. Les bougies : 0,1.
        let soft = |b: B| props(b).map(|p| (p.key, p.hardness, p.flame, p.piston));
        assert_eq!(soft(BED), Some(("futon", 0.2, (0, 0), P_DETRUIT)));
        assert_eq!(soft(crate::dyes::futon(crate::dyes::RED)), Some(("futon_rouge", 0.2, (0, 0), P_DETRUIT)));
        assert_eq!(soft(GOZA), Some(("natte_goza", 0.2, (30, 60), P_DETRUIT)));
        assert_eq!((soft(ROSOKU), soft(crate::dyes::candle(crate::dyes::BLUE))), (Some(("bougie", 0.1, (0, 0), P_DETRUIT)), Some(("bougie_bleue", 0.1, (0, 0), P_DETRUIT))));
        // Le raku et le shikkui demandent une pioche ; la poudre se prend a la pelle ; le carreau ne se tire pas.
        let sheet = |b: B| props(b).map(|p| (p.key, p.hardness, p.resistance, p.tool, p.needs_tool, p.piston));
        assert_eq!(sheet(crate::dyes::terracotta(crate::dyes::RED)), Some(("raku_rouge", 1.25, 4.2, T_PIOCHE, true, P_NORMAL)));
        assert_eq!(sheet(crate::dyes::glazed(crate::dyes::BLUE)), Some(("carreau_arita_bleu", 1.4, 1.4, T_PIOCHE, true, P_POUSSE)));
        assert_eq!(sheet(crate::dyes::powder(crate::dyes::WHITE)), Some(("poudre_shikkui_blanche", 0.5, 0.5, T_PELLE, false, P_NORMAL)));
        assert_eq!(sheet(crate::dyes::concrete_stairs(crate::dyes::BLACK)), Some(("marches_shikkui_noir", 1.8, 1.8, T_PIOCHE, true, P_NORMAL)));
        assert_eq!((sheet(NENDO).map(|x| (x.1, x.3)), sheet(SUYAKI).map(|x| (x.1, x.2, x.3))), (Some((0.6, T_PELLE)), Some((1.25, 4.2, T_PIOCHE))));
        assert!((crate::flowers::START..crate::flowers::END).all(|b| props(b).is_some() == crate::flowers::any(b)));
        assert!((crate::copper::END..crate::copper::RESERVED_END).all(|b| props(b).is_none()));
        assert_eq!(props(LIGHTNING_ROD + 5).map(|p| (p.key, p.tier)), Some(("hiraishin_terni_cire", 2)));
        assert_eq!(props(COPPER_LANTERN + 3).map(|p| p.light), Some(15));
        assert_eq!(props(COPPER_BULB + 2).map(|p| (p.light, p.tier)), Some((8, 2)));
        assert_eq!(props(OBSIDIAN).map(|p| p.resistance), Some(1200.0));
        assert_eq!(props(PLANKS).map(|p| p.flame), Some((5, 20)));
    }
}

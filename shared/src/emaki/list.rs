//! La liste des exploits, rouleau par rouleau, dans l'ordre de l'arbre : les cles et l'arbre de Minecraft 26.3, nos
//! titres et nos objets.
use super::{ev, set, Crit, Exploit, Frame};
use crate::blocks as b;
use crate::effects as fx;
use crate::items::{self as i, Id};
use crate::mobs as m;

const T: Frame = Frame::Task;
const G: Frame = Frame::Goal;
const C: Frame = Frame::Challenge;

const fn x(key: &'static str, parent: Option<&'static str>, icon: Id, frame: Frame, xp: u32, crit: Crit, title: &'static str, desc: &'static str) -> Exploit {
    let tab = match key.as_bytes()[0] {
        b's' => 0,
        b'a' => 1,
        b'n' => 2,
        b'e' => 3,
        _ => 4,
    };
    Exploit { key, tab, parent, icon, title, desc, frame, xp, hidden: false, crit }
}

const fn hidden(e: Exploit) -> Exploit {
    Exploit { hidden: true, ..e }
}

/// Les creatures hostiles de `kill_a_mob` et `kill_all_mobs` (celles de Minecraft, a nos couleurs).
pub const MONSTERS: [crate::mobs::Espece; 39] = [
    m::BRAISIER, m::DORO_BUSHI, m::KAMAITACHI, m::JOROGUMO, m::KODAMA_MOB, m::BOMBYX, m::FUNAYUREI, m::O_SHACHIHOKO, m::WYRM, m::SHADE, m::TAMA_MUSHI, m::ONMYOJI, m::OKUBI,
    m::SHACHIHOKO, m::YAMA_INOSHISHI, m::SUNA_ONI, m::YOGAN_NUPPE, m::MAKURA, m::INOSHISHI_BITO, m::INOSHISHI_MUSHA, m::NOBUSHI, m::USHI_ONI, m::SAZAE_ONI, m::ISHI_MUSHI,
    m::SKELETON, m::NUPPEPPO, m::SPIDER, m::YUKI_BUSHI, m::SHIKIGAMI, m::SANZOKU, m::YAMAUBA, m::OROCHI, m::GASHADOKURO, m::TATARIGAMI, m::ZOMBIE, m::TSUKIMONO, m::GAKI,
    m::KARE_BUSHI, m::KURAONI,
];

/// Les animaux de `bred_all_animals`.
pub const BREEDS: [crate::mobs::Espece; 25] = [
    m::UMA, m::ROBA, m::RABA, m::SHEEP, m::COW, m::KOKE_SHIKA, m::PIG, m::CHICKEN, m::OKAMI, m::YAMANEKO, m::USAGI, m::KAMOSHIKA, m::NEKO, m::PANDA, m::KITSUNE, m::BEE,
    m::YAMA_INOSHISHI, m::YOGAN_GANI, m::YAGI, m::OSANSHOUO, m::GAMA, m::RAKUDA, m::BAKU, m::SENZANKO, m::UMIGAME,
];

/// Les effets des potions de `all_potions`.
pub const POTION_EFFECTS: [u8; 17] = [
    fx::SPEED, fx::SLOWNESS, fx::STRENGTH, fx::JUMP_BOOST, fx::REGENERATION, fx::POISON, fx::WATER_BREATHING, fx::INVISIBILITY, fx::NIGHT_VISION, fx::WEAKNESS,
    fx::FIRE_RESISTANCE, fx::SLOW_FALLING, fx::RESISTANCE, fx::WIND_CHARGED, fx::WEAVING, fx::OOZING, fx::INFESTED,
];

/// Les effets de `all_effects` : tous ceux qui durent (pas les instantanes, la satiete, la chance, ni notre souffle).
pub const LASTING_EFFECTS: [u8; 34] = [
    fx::SPEED, fx::SLOWNESS, fx::HASTE, fx::MINING_FATIGUE, fx::STRENGTH, fx::JUMP_BOOST, fx::NAUSEA, fx::REGENERATION, fx::RESISTANCE, fx::FIRE_RESISTANCE,
    fx::WATER_BREATHING, fx::INVISIBILITY, fx::BLINDNESS, fx::NIGHT_VISION, fx::HUNGER, fx::WEAKNESS, fx::POISON, fx::WITHER, fx::HEALTH_BOOST, fx::ABSORPTION,
    fx::GLOWING, fx::LEVITATION, fx::SLOW_FALLING, fx::CONDUIT_POWER, fx::DOLPHINS_GRACE, fx::BAD_OMEN, fx::HERO_OF_THE_VILLAGE, fx::DARKNESS, fx::TRIAL_OMEN,
    fx::RAID_OMEN, fx::WIND_CHARGED, fx::WEAVING, fx::OOZING, fx::INFESTED,
];

/// Toute pierre a pioche (galet, ardoise, sumi) : le serveur la reconnait par `craft::ANY_STONE`.
const STONES: [Id; 1] = [crate::craft::ANY_STONE];
const IRON_ARMOR: [Id; 4] = [i::armor_id(0, 2), i::armor_id(1, 2), i::armor_id(2, 2), i::armor_id(3, 2)];
const DIAMOND_ARMOR: [Id; 4] = [i::armor_id(0, 4), i::armor_id(1, 4), i::armor_id(2, 4), i::armor_id(3, 4)];
const TAMA_ARMOR: [Id; 4] = [i::armor_id(0, 5), i::armor_id(1, 5), i::armor_id(2, 5), i::armor_id(3, 5)];

pub static ALL: &[Exploit] = &[
    // Histoire.
    x("story/root", None, b::CRAFT as Id, T, 0, Crit::Have(&[b::CRAFT as Id]), "Epicube", "Le cœur du jeu, et son histoire"),
    x("story/mine_stone", Some("story/root"), i::tool_id(i::PICK, 0), T, 0, Crit::Have(&STONES), "Premier coup de pioche", "Extraire de la pierre avec une pioche neuve"),
    x("story/upgrade_tools", Some("story/mine_stone"), i::tool_id(i::PICK, 1), T, 0, Crit::Have(&[i::tool_id(i::PICK, 1)]), "La pioche de pierre", "Façonner une meilleure pioche"),
    x("story/smelt_iron", Some("story/upgrade_tools"), i::IRON_INGOT, T, 0, Crit::Have(&[i::IRON_INGOT]), "Le fer de la forge", "Fondre un lingot de fer"),
    x("story/obtain_armor", Some("story/smelt_iron"), i::armor_id(1, 2), T, 0, Crit::Have(&IRON_ARMOR), "Vêtu de fer", "Se protéger d'une pièce d'armure de fer"),
    x("story/lava_bucket", Some("story/smelt_iron"), i::LAVA_BUCKET, T, 0, Crit::Have(&[i::LAVA_BUCKET]), "Seau brûlant", "Remplir un seau de lave"),
    x("story/iron_tools", Some("story/smelt_iron"), i::tool_id(i::PICK, 2), T, 0, Crit::Have(&[i::tool_id(i::PICK, 2)]), "La pioche du forgeron", "Façonner une pioche de fer"),
    x("story/deflect_arrow", Some("story/obtain_armor"), i::SHIELD, T, 0, Crit::Event(ev::DEFLECT_ARROW), "Le tate tient bon", "Parer un projectile avec un tate"),
    x("story/form_obsidian", Some("story/lava_bucket"), b::OBSIDIAN as Id, T, 0, Crit::Have(&[b::OBSIDIAN as Id]), "Lave figée", "Obtenir de l'obsidienne"),
    x("story/mine_diamond", Some("story/iron_tools"), i::DIAMOND, T, 0, Crit::Have(&[i::DIAMOND]), "Éclats de diamant", "Trouver des diamants"),
    x("story/enter_the_nether", Some("story/form_obsidian"), b::OBSIDIAN as Id, T, 0, Crit::Enter(crate::gen::ABYSS), "Aux portes de Yomi", "Franchir le torii vers le pays des morts"),
    x("story/shiny_gear", Some("story/mine_diamond"), i::armor_id(1, 4), T, 0, Crit::Have(&DIAMOND_ARMOR), "Armure de lumière", "Porter une pièce d'armure de diamant"),
    x("story/enchant_item", Some("story/mine_diamond"), b::ENCHANT_TABLE as Id, T, 0, Crit::Event(ev::ENCHANT), "Le sceau du kannushi", "Enchanter un objet à l'autel"),
    x("story/cure_zombie_villager", Some("story/enter_the_nether"), i::KIN_RINGO, G, 0, Crit::Event(ev::CURE_ZOMBIE), "Exorciste", "Délivrer un villageois possédé"),
    x("story/follow_ender_eye", Some("story/enter_the_nether"), crate::jingu::RYUJIN_ME, T, 0, Crit::Event(ev::FOLLOW_EYE), "Sur la piste de Ryūjin", "Trouver un Chika-jingū"),
    x("story/enter_the_end", Some("story/follow_ender_eye"), b::RYU_TAMA as Id, T, 0, Crit::Enter(crate::gen::ZENITH), "Le ciel de Takamagahara", "Franchir le portail céleste"),
    // Yomi.
    x("nether/root", None, i::EMBER_CRYSTAL, T, 0, Crit::Enter(crate::gen::ABYSS), "Yomi", "Le pays des morts : prévoir de quoi survivre"),
    x("nether/return_to_sender", Some("nether/root"), i::EMBER_CRYSTAL, C, 50, Crit::Event(ev::RETURN_TO_SENDER), "Le feu rendu", "Abattre un ōkubi de sa propre boule de feu"),
    x("nether/find_bastion", Some("nether/root"), b::GOLD_BLOCK as Id, T, 0, Crit::Event(ev::FIND_BASTION), "Onigashima", "Entrer dans une forteresse des oni"),
    x("nether/obtain_ancient_debris", Some("nether/root"), b::SATETSU as Id, T, 0, Crit::Have(&[b::SATETSU as Id]), "Le sable de fer", "Obtenir du satetsu"),
    x("nether/fast_travel", Some("nether/root"), i::HOIBAN, C, 100, Crit::Event(ev::FAST_TRAVEL), "Le raccourci des morts", "Couvrir 7 km de surface en passant par Yomi"),
    x("nether/find_fortress", Some("nether/root"), b::SOUL_SAND as Id, T, 0, Crit::Event(ev::FIND_FORTRESS), "La forteresse noire", "Pénétrer dans une forteresse de Yomi"),
    x("nether/distract_piglin", Some("nether/root"), i::GOLD_INGOT, T, 0, Crit::Event(ev::DISTRACT_PIGLIN), "L'or apaise", "Détourner un inoshishi-bito avec de l'or"),
    x("nether/ride_strider", Some("nether/root"), i::REISHI_STICK, T, 0, Crit::Event(ev::RIDE_STRIDER), "Crabe de lave", "Monter un yōgan-gani, une baguette de reishi en main"),
    x("nether/uneasy_alliance", Some("nether/return_to_sender"), i::EMBER_CRYSTAL, C, 100, Crit::Event(ev::UNEASY_ALLIANCE), "Un ōkubi chez nous", "Abattre un ōkubi sous le ciel de la surface"),
    x("nether/loot_bastion", Some("nether/find_bastion"), b::CHEST as Id, T, 0, Crit::Event(ev::LOOT_BASTION), "Le butin des oni", "Ouvrir un coffre d'Onigashima"),
    x("nether/use_lodestone", Some("nether/obtain_ancient_debris"), crate::hoiban::JISHAKU as Id, T, 0, Crit::Event(ev::LODESTONE), "Le nord, c'est ici", "Aimanter un hōiban sur une jishaku-ishi"),
    x("nether/obtain_crying_obsidian", Some("nether/root"), crate::tamashii::NAMIDA as Id, T, 0, Crit::Have(&[crate::tamashii::NAMIDA as Id]), "Qui coupe des oignons ?", "Obtenir de l'obsidienne en larmes"),
    x("nether/charge_respawn_anchor", Some("nether/obtain_crying_obsidian"), crate::tamashii::ANCHOR as Id, T, 0, Crit::Event(ev::CHARGE_ANCHOR), "Pas tout à fait neuf vies", "Charger un tōrō de rappel au plus haut"),
    x("nether/netherite_armor", Some("nether/obtain_ancient_debris"), i::armor_id(1, 5), C, 100, Crit::HaveAll(&TAMA_ARMOR), "Couvert de tamahagane", "Réunir une armure complète de tamahagane"),
    x("nether/get_wither_skull", Some("nether/find_fortress"), crate::dokuro::GASHA as Id, T, 0, Crit::Have(&[crate::dokuro::GASHA as Id]), "Crâne de géant", "Obtenir un crâne de gashadokuro"),
    x("nether/obtain_blaze_rod", Some("nether/find_fortress"), i::HONOO_BO, T, 0, Crit::Have(&[i::HONOO_BO]), "Bâton de braise", "Arracher son bâton à un wanyūdō"),
    x("nether/ride_strider_in_overworld_lava", Some("nether/ride_strider"), i::REISHI_STICK, T, 0, Crit::Event(ev::STRIDER_OVERWORLD), "Comme chez soi", "Promener un yōgan-gani dans une lave de la surface"),
    x("nether/explore_nether", Some("nether/ride_strider_in_overworld_lava"), i::armor_id(3, 5), C, 500, Crit::Biomes(1), "Les cinq contrées", "Parcourir chaque contrée de Yomi"),
    x("nether/summon_wither", Some("nether/get_wither_skull"), crate::dokuro::GASHA as Id, G, 0, Crit::Event(ev::SUMMON_WITHER), "Le réveil d'Orochi", "Appeler Orochi"),
    x("nether/brew_potion", Some("nether/obtain_blaze_rod"), i::POTION, T, 0, Crit::Event(ev::BREW), "Apothicaire", "Préparer une potion au yakuen"),
    x("nether/create_beacon", Some("nether/summon_wither"), crate::toro::TORO as Id, T, 0, Crit::Event(ev::BEACON), "Allumer le tōrō", "Dresser et allumer un tōrō"),
    x("nether/all_potions", Some("nether/brew_potion"), i::MILK_BUCKET, C, 100, Crit::Effects(&POTION_EFFECTS), "Tous les remèdes", "Porter à la fois l'effet de chaque potion"),
    x("nether/create_full_beacon", Some("nether/create_beacon"), crate::toro::TORO as Id, G, 0, Crit::Event(ev::FULL_BEACON), "Le phare des dieux", "Porter un tōrō à sa pleine puissance"),
    hidden(x("nether/all_effects", Some("nether/all_potions"), i::BUCKET, C, 1000, Crit::Effects(&LASTING_EFFECTS), "Le corps en tempête", "Porter à la fois tous les effets")),
    // Takamagahara.
    x("end/root", None, b::RYU_TAMA as Id, T, 0, Crit::Enter(crate::gen::ZENITH), "Takamagahara", "Le ciel des dieux, et son dragon"),
    x("end/kill_dragon", Some("end/root"), b::RYU_TAMA as Id, T, 0, Crit::Event(ev::KILL_DRAGON), "Vaincre Ryūjin", "Abattre le dragon du ciel"),
    x("end/dragon_egg", Some("end/kill_dragon"), b::RYU_TAMA as Id, G, 0, Crit::Have(&[b::RYU_TAMA as Id]), "La perle du dragon", "Tenir le tama de Ryūjin"),
    x("end/enter_end_gateway", Some("end/kill_dragon"), b::GATEWAY as Id, T, 0, Crit::Event(ev::GATEWAY), "Au-delà des nuages", "Passer une porte céleste vers les îles lointaines"),
    x("end/respawn_dragon", Some("end/kill_dragon"), i::REISEKI, G, 0, Crit::Event(ev::RESPAWN_DRAGON), "Le retour de Ryūjin", "Rappeler le dragon"),
    x("end/dragon_breath", Some("end/kill_dragon"), i::RYUJIN_BREATH, G, 0, Crit::Have(&[i::RYUJIN_BREATH]), "Souffle en bouteille", "Recueillir le souffle de Ryūjin"),
    x("end/find_end_city", Some("end/enter_end_gateway"), b::GATEWAY as Id, T, 0, Crit::Event(ev::FIND_END_CITY), "La cité céleste", "Entrer dans une cité des nuages"),
    x("end/elytra", Some("end/find_end_city"), i::HAGOROMO, G, 0, Crit::Have(&[i::HAGOROMO]), "Le hagoromo", "Trouver la robe de plumes"),
    x("end/levitate", Some("end/find_end_city"), i::HAGOROMO, C, 50, Crit::Effect(&[fx::LEVITATION]), "La vue d'en haut", "S'élever sous le sort d'une sazae-oni"),
    // Aventure.
    x("adventure/root", None, i::EZU, T, 0, Crit::Event(ev::KILL_ANY), "Aventure", "Aventure, exploration, combat"),
    x("adventure/voluntary_exile", Some("adventure/root"), i::OMINOUS_BOTTLE, T, 0, Crit::Event(ev::VOLUNTARY_EXILE), "Exil volontaire", "Abattre le chef d'une bande de nobushi"),
    x("adventure/spyglass_at_parrot", Some("adventure/root"), i::TOMEGANE, T, 0, Crit::Event(ev::SPYGLASS_PARROT), "Un oiseau ?", "Observer un mejiro au tōmegane"),
    x("adventure/kill_a_mob", Some("adventure/root"), i::tool_id(i::SWORD, 2), T, 0, Crit::Kill(&MONSTERS), "Chasseur d'oni", "Abattre une créature hostile"),
    x("adventure/read_power_of_chiseled_bookshelf", Some("adventure/root"), b::SHODANA as Id, T, 0, Crit::Event(ev::CHISELED_BOOKSHELF), "Le savoir pèse", "Faire lire un shodana par une balance"),
    x("adventure/trade", Some("adventure/root"), i::KOBAN, T, 0, Crit::Event(ev::TRADE), "Marché conclu", "Commercer avec un villageois"),
    x("adventure/trim_with_any_armor_pattern", Some("adventure/root"), crate::makie::FIRST, T, 0, Crit::Event(ev::ARMOR_TRIM), "Maki-e", "Orner une armure à la kajiba"),
    x("adventure/honey_block_slide", Some("adventure/root"), b::MIZUAME_BLOCK as Id, T, 0, Crit::Event(ev::HONEY_SLIDE), "Collant", "Glisser le long d'un bloc de mizuame pour amortir sa chute"),
    x("adventure/ol_betsy", Some("adventure/root"), i::DOKYU, T, 0, Crit::Event(ev::OL_BETSY), "Le dokyu", "Tirer un carreau au dokyu"),
    x("adventure/lightning_rod_with_villager_no_fire", Some("adventure/root"), b::LIGHTNING_ROD as Id, T, 0, Crit::Event(ev::LIGHTNING_ROD), "Le hiraishin veille", "Protéger un villageois de la foudre sans un départ de feu"),
    x("adventure/fall_from_world_height", Some("adventure/root"), i::WATER_BUCKET, T, 0, Crit::Event(ev::FALL_FROM_HEIGHT), "Des cimes aux abysses", "Tomber du haut du monde jusqu'en bas, et survivre"),
    x("adventure/salvage_sherd", Some("adventure/root"), crate::hakkutsu::HAKE, T, 0, Crit::Event(ev::SALVAGE_SHERD), "Fouilles", "Dégager un tesson au hake"),
    x("adventure/avoid_vibration", Some("adventure/root"), b::WOOL as Id, T, 0, Crit::Event(ev::AVOID_VIBRATION), "À pas de chat", "Se faufiler accroupi près d'une mimi-goke sans la réveiller"),
    x("adventure/sleep_in_bed", Some("adventure/trade"), b::BED as Id, T, 0, Crit::Event(ev::SLEEP), "Doux rêves", "Dormir dans un futon"),
    x("adventure/hero_of_the_village", Some("adventure/voluntary_exile"), i::KOBAN, C, 100, Crit::Effect(&[fx::HERO_OF_THE_VILLAGE]), "Héros du village", "Repousser une attaque de nobushi"),
    x("adventure/spyglass_at_ghast", Some("adventure/spyglass_at_parrot"), i::TOMEGANE, T, 0, Crit::Event(ev::SPYGLASS_GHAST), "Une tête volante ?", "Observer un ōkubi au tōmegane"),
    x("adventure/throw_trident", Some("adventure/kill_a_mob"), i::YARI, T, 0, Crit::Event(ev::THROW_TRIDENT), "Le yari lancé", "Lancer un yari sur quelque chose"),
    x("adventure/kill_mob_near_sculk_catalyst", Some("adventure/kill_a_mob"), crate::sasayaki::HAHA as Id, T, 0, Crit::Event(ev::KILL_NEAR_CATALYST), "La mousse se nourrit", "Abattre une créature près d'une haha-goke"),
    x("adventure/shoot_arrow", Some("adventure/kill_a_mob"), i::YUMI, T, 0, Crit::Event(ev::SHOOT_ARROW), "Premier trait", "Toucher une créature d'une flèche"),
    x("adventure/kill_all_mobs", Some("adventure/kill_a_mob"), i::tool_id(i::SWORD, 4), C, 100, Crit::KillAll(&MONSTERS), "Chasseur de yōkai", "Abattre une créature hostile de chaque sorte"),
    x("adventure/totem_of_undying", Some("adventure/kill_a_mob"), i::OMAMORI, G, 0, Crit::Event(ev::TOTEM), "L'omamori protège", "Échapper à la mort grâce à un omamori"),
    x("adventure/summon_iron_golem", Some("adventure/trade"), b::KABOCHA as Id, G, 0, Crit::Event(ev::SUMMON_GOLEM), "Le gardien Niō", "Dresser un Niō pour garder le village"),
    x("adventure/trade_at_world_height", Some("adventure/trade"), i::KOBAN, T, 0, Crit::Event(ev::TRADE_AT_HEIGHT), "Marchand des cimes", "Commercer avec un villageois au plafond du monde"),
    x("adventure/trim_with_all_exclusive_armor_patterns", Some("adventure/trim_with_any_armor_pattern"), crate::makie::FIRST, C, 150, Crit::Set(set::TRIMS), "Le maître laqueur", "Orner une armure de chacun des huit maki-e rares"),
    x("adventure/two_birds_one_arrow", Some("adventure/ol_betsy"), i::DOKYU, C, 65, Crit::Event(ev::TWO_BIRDS), "D'une pierre deux coups", "Abattre deux makura-gaeshi d'un seul carreau perçant"),
    x("adventure/whos_the_pillager_now", Some("adventure/ol_betsy"), i::DOKYU, T, 0, Crit::Event(ev::WHO_PILLAGER), "L'arroseur arrosé", "Rendre à un nobushi la monnaie de son dokyu"),
    x("adventure/arbalistic", Some("adventure/ol_betsy"), i::DOKYU, C, 85, Crit::Event(ev::ARBALISTIC), "Cinq d'un coup", "Abattre cinq créatures différentes d'un seul tir de dokyu"),
    x("adventure/craft_decorated_pot_using_only_sherds", Some("adventure/salvage_sherd"), crate::haniwa::HANIWA as Id, T, 0, Crit::Event(ev::DECORATED_POT_SHERDS), "Le haniwa recollé", "Monter un haniwa de quatre tessons"),
    x("adventure/adventuring_time", Some("adventure/sleep_in_bed"), i::tool_id(i::SHOVEL, 4), C, 500, Crit::Biomes(0), "Le grand pèlerinage", "Passer par chaque contrée de la surface"),
    x("adventure/play_jukebox_in_meadows", Some("adventure/sleep_in_bed"), crate::chikuonki::CHIKUONKI as Id, T, 0, Crit::Event(ev::PLAY_RECORD_MEADOW), "La musique des alpages", "Faire chanter un chikuonki à Kirigamine"),
    x("adventure/walk_on_powder_snow_with_leather_boots", Some("adventure/sleep_in_bed"), i::armor_id(3, 0), T, 0, Crit::Event(ev::POWDER_SNOW_BOOTS), "Léger comme un lapin", "Marcher sur la konayuki en bottes de cuir"),
    x("adventure/spyglass_at_dragon", Some("adventure/spyglass_at_ghast"), i::TOMEGANE, T, 0, Crit::Event(ev::SPYGLASS_DRAGON), "Un dragon ?", "Observer Ryūjin au tōmegane"),
    x("adventure/very_very_frightening", Some("adventure/throw_trident"), i::YARI, T, 0, Crit::Event(ev::VERY_FRIGHTENING), "Le ciel en colère", "Changer un villageois en yamauba d'un yari foudroyant"),
    x("adventure/sniper_duel", Some("adventure/shoot_arrow"), i::ARROW, C, 50, Crit::Event(ev::SNIPER_DUEL), "Duel d'archers", "Abattre un samouraï squelette à cinquante blocs"),
    x("adventure/bullseye", Some("adventure/shoot_arrow"), b::TARGET as Id, C, 50, Crit::Event(ev::BULLSEYE), "En plein cœur", "Toucher le centre d'une cible à trente blocs"),
    x("adventure/minecraft_trials_edition", Some("adventure/root"), i::tool_id(i::AXE, 5), T, 0, Crit::Event(ev::TRIALS), "Le dōjō des épreuves", "Entrer dans un dōjō des épreuves"),
    x("adventure/crafters_crafting_crafters", Some("adventure/minecraft_trials_edition"), b::ARTISAN as Id, T, 0, Crit::Event(ev::CRAFTER_CRAFTER), "La machine qui fait des machines", "Voir un karakuri fabriquer un karakuri"),
    x("adventure/lighten_up", Some("adventure/minecraft_trials_edition"), b::COPPER_BULB as Id, T, 0, Crit::Event(ev::LIGHTEN_UP), "Lumière neuve", "Raviver une lampe de cuivre à la hache"),
    x("adventure/who_needs_rockets", Some("adventure/minecraft_trials_edition"), i::KAZEDAMA, T, 0, Crit::Event(ev::WHO_NEEDS_ROCKETS), "Porté par le vent", "Se faire projeter de huit blocs par un kazedama"),
    x("adventure/under_lock_and_key", Some("adventure/minecraft_trials_edition"), crate::shiren::KAGI, T, 0, Crit::Event(ev::UNDER_LOCK), "Sous clé", "Ouvrir un coffre scellé"),
    x("adventure/revaulting", Some("adventure/under_lock_and_key"), crate::shiren::KAGI_MAGA, G, 0, Crit::Event(ev::REVAULTING), "La clé maudite", "Ouvrir un coffre maudit"),
    x("adventure/blowback", Some("adventure/who_needs_rockets"), i::KAZEDAMA, C, 40, Crit::Event(ev::BLOWBACK), "Retour de bourrasque", "Abattre un kamaitachi de son propre vent"),
    x("adventure/overoverkill", Some("adventure/minecraft_trials_edition"), i::TETSUBO, C, 50, Crit::Event(ev::OVEROVERKILL), "Coup de massue", "Infliger cinquante cœurs d'un seul coup de tetsubō"),
    x("adventure/brush_armadillo", Some("adventure/salvage_sherd"), i::SENZANKO_UROKO, T, 0, Crit::Event(ev::BRUSH_ARMADILLO), "Écailles brossées", "Brosser un senzankō"),
    x("adventure/heart_transplanter", Some("adventure/root"), b::KODAMA as Id, T, 0, Crit::Event(ev::HEART_TRANSPLANT), "Le cœur de la forêt", "Poser un cœur de kodama entre deux bûches"),
    // Elevage.
    x("husbandry/root", None, b::WARA as Id, T, 0, Crit::Eat(&[]), "Élevage", "Le monde est plein d'amis et de bonne chère"),
    x("husbandry/safely_harvest_honey", Some("husbandry/root"), i::HACHIMITSU, T, 0, Crit::Event(ev::HONEY), "Sans une piqûre", "Récolter le miel d'une ruche enfumée"),
    x("husbandry/breed_an_animal", Some("husbandry/root"), i::BREAD, T, 0, Crit::Breed(&[]), "Les petits", "Faire naître un petit"),
    x("husbandry/allay_deliver_item_to_player", Some("husbandry/root"), i::HACHIMITSU, T, 0, Crit::Event(ev::ALLAY_DELIVER), "Un ami qui rapporte", "Se faire apporter un objet par un kesaran-pasaran"),
    x("husbandry/ride_a_boat_with_a_goat", Some("husbandry/root"), i::FUNE, T, 0, Crit::Event(ev::BOAT_GOAT), "En barque avec la chèvre", "Naviguer avec un yagi à bord"),
    x("husbandry/tame_an_animal", Some("husbandry/root"), i::BONE, T, 0, Crit::Tame(&[]), "Compagnons", "Apprivoiser un animal"),
    x("husbandry/make_a_sign_glow", Some("husbandry/root"), i::GLOW_INK, T, 0, Crit::Event(ev::GLOW_SIGN), "Encre de lune", "Faire luire un kanban"),
    x("husbandry/fishy_business", Some("husbandry/root"), i::FISHING_ROD, T, 0, Crit::Event(ev::FISH), "Ça mord !", "Pêcher un poisson"),
    x("husbandry/silk_touch_nest", Some("husbandry/root"), b::BEE_NEST as Id, T, 0, Crit::Event(ev::SILK_NEST), "Déménagement en douceur", "Emporter un nid habité, au Toucher de soie"),
    x("husbandry/tadpole_in_a_bucket", Some("husbandry/root"), i::OTAMA_BUCKET, T, 0, Crit::Event(ev::TADPOLE_BUCKET), "Têtard au seau", "Mettre un otama dans un seau"),
    x("husbandry/obtain_sniffer_egg", Some("husbandry/root"), b::BAKU_TAMAGO as Id, T, 0, Crit::Have(&[b::BAKU_TAMAGO as Id]), "Un œuf du fond des âges", "Obtenir un œuf de baku"),
    x("husbandry/place_dried_ghast_in_water", Some("husbandry/root"), crate::momen::HOSHI_MOMEN as Id, T, 0, Crit::Event(ev::DRIED_GHAST_WET), "Bien hydraté !", "Poser un hoshi-momen dans l'eau"),
    x("husbandry/plant_seed", Some("husbandry/root"), i::SEEDS, T, 0, Crit::Place(&[b::WHEAT, b::STEM, b::SUIKA_STEM, b::KABU, b::KAGARI_NAE, b::UTSUBO_NAE]), "Semailles", "Planter une graine et la voir pousser"),
    x("husbandry/wax_on", Some("husbandry/safely_harvest_honey"), i::MITSURO, T, 0, Crit::Event(ev::WAX_ON), "Cire posée", "Cirer un bloc de cuivre"),
    x("husbandry/bred_all_animals", Some("husbandry/breed_an_animal"), i::BREAD, C, 100, Crit::BreedAll(&BREEDS), "Deux de chaque", "Faire naître un petit de chaque espèce"),
    x("husbandry/allay_deliver_cake_to_note_block", Some("husbandry/allay_deliver_item_to_player"), crate::kagami::KAGAMI as Id, T, 0, Crit::Event(ev::ALLAY_CAKE), "Fête au taiko", "Faire porter un kagami-mochi au taiko par un kesaran"),
    x("husbandry/complete_catalogue", Some("husbandry/tame_an_animal"), i::RAW_FISH, C, 50, Crit::Set(set::NEKO), "Tous les chats du monde", "Apprivoiser un neko de chaque robe"),
    x("husbandry/tactical_fishing", Some("husbandry/fishy_business"), i::SABA_BUCKET, T, 0, Crit::Event(ev::BUCKET_FISH), "Pêche au seau", "Attraper un poisson... sans canne"),
    x("husbandry/leash_all_frog_variants", Some("husbandry/tadpole_in_a_bucket"), i::TSUNA, T, 0, Crit::Set(set::GAMA), "La chorale des gama", "Tenir en laisse un gama de chaque robe"),
    x("husbandry/froglights", Some("husbandry/leash_all_frog_variants"), crate::tsuika::GAMA_TORO as Id, C, 0, Crit::HaveAll(&[crate::tsuika::GAMA_TORO as Id, crate::tsuika::GAMA_TORO as Id + 1, crate::tsuika::GAMA_TORO as Id + 2]), "Les trois lanternes", "Avoir un gama-tōrō de chaque robe"),
    x("husbandry/feed_snifflet", Some("husbandry/obtain_sniffer_egg"), i::KAGARI_TANE, T, 0, Crit::Event(ev::FEED_SNIFFLET), "Petit baku", "Nourrir un petit baku"),
    x("husbandry/balanced_diet", Some("husbandry/plant_seed"), i::APPLE, C, 100, Crit::Diet, "Le grand festin", "Manger de tout, même ce qui ne se mange pas"),
    x("husbandry/obtain_netherite_hoe", Some("husbandry/plant_seed"), i::tool_id(i::HOE, 4), C, 100, Crit::Have(&[i::tool_id(i::HOE, 4)]), "La houe de légende", "Façonner une houe de tamahagane... vraiment ?"),
    x("husbandry/wax_off", Some("husbandry/wax_on"), i::tool_id(i::AXE, 2), T, 0, Crit::Event(ev::WAX_OFF), "Cire ôtée", "Gratter la cire d'un bloc de cuivre"),
    x("husbandry/axolotl_in_a_bucket", Some("husbandry/tactical_fishing"), i::OSANSHOUO_BUCKET, T, 0, Crit::Event(ev::BUCKET_AXOLOTL), "La salamandre au seau", "Mettre un osanshōuo dans un seau"),
    x("husbandry/kill_axolotl_target", Some("husbandry/axolotl_in_a_bucket"), i::OSANSHOUO_BUCKET, T, 0, Crit::Event(ev::KILL_AXOLOTL_TARGET), "L'amitié guérit", "Achever une proie avec l'aide d'un osanshōuo"),
    x("husbandry/plant_any_sniffer_seed", Some("husbandry/feed_snifflet"), i::UTSUBO_SAYA, T, 0, Crit::Place(&[b::KAGARI_NAE, b::UTSUBO_NAE]), "Graines d'autrefois", "Planter une graine ancienne"),
    x("husbandry/repair_wolf_armor", Some("husbandry/tame_an_animal"), i::OKAMI_YOROI, T, 0, Crit::Event(ev::REPAIR_WOLF_ARMOR), "Comme neuve", "Réparer l'armure d'un okami avec des écailles de senzankō"),
    x("husbandry/remove_wolf_armor", Some("husbandry/tame_an_animal"), i::SHEARS, T, 0, Crit::Event(ev::REMOVE_WOLF_ARMOR), "Bas l'armure", "Ôter aux cisailles l'armure d'un okami"),
    x("husbandry/whole_pack", Some("husbandry/tame_an_animal"), i::BONE, C, 50, Crit::Set(set::OKAMI), "Toute la meute", "Apprivoiser un okami de chaque robe"),
    // L'Amerique.
    x("adventure/spyglass_at_bigfoot", Some("adventure/spyglass_at_parrot"), i::TOMEGANE, C, 50, Crit::Event(ev::LONGUE_VUE_BIGFOOT), "Personne ne vous croira", "Observer le Bigfoot au tōmegane"),
];

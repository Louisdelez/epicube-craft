//! Registre des blocs : identifiants, formes, proprietes et textures.
#![allow(dead_code)]

/// Numero d'un bloc. Sur 32 bits : les blocs 0 a 255 gardent leur numero d'origine (et leur numero
/// d'objet, le meme) ; les blocs ajoutes ensuite prennent leur numero dans `HIGH`, ou numero de bloc et
/// numero d'objet sont encore egaux. Les objets qui ne sont pas des blocs vivent entre les deux (256 a 1999).
/// Voir `registre` : 32 bits, autant de blocs qu'on veut.
pub type B = u32;

/// Numero d'une tuile de texture (sa page, puis sa place dans la page : voir `client::atlas`).
pub type Tile = u32;

/// Plage des blocs ajoutes apres les 256 premiers (numero de bloc = numero d'objet).
pub const HIGH: std::ops::Range<B> = 2048..16384;

/// Les numeros d'origine s'arretent ici (exclu) ; au-dela, les pays et les mods, decrits par leurs donnees.
pub const ORIGINE_END: B = crate::registre::PAYS;

/// Fin (exclue) des numeros deja donnes dans `HIGH` : chaque bloc ajoute prend le suivant.
pub const HIGH_END: B = crate::portail::END;

/// La tama du Ryujin (l'oeuf de dragon, DragonEggBlock) : posee sur le pilier de l'autel a la premiere victoire.
/// Frappee ou touchee, elle saute ailleurs (jusqu'a 15 blocs de cote, 7 en hauteur) ; elle tombe comme le sable, et
/// ne se recueille qu'en tombant sur ce qui ne la porte pas (une torche) ou poussee par un poussoir.
pub const RYU_TAMA: B = crate::ishi::END4;

/// La palissade de kuro-renga (la barriere en briques du Nether), apres la troisieme plage des familles de pierre :
/// une cloture qui ne se relie qu'a ses pareilles et aux faces pleines, pas aux kakine de bois.
pub const KURO_FENCE: B = crate::ishi::END3;

/// Minerai de gunjo (le lapis-lazuli : la pierre d'outremer des peintres ; meta 1 : pris dans l'ardoise). Il rend
/// 4 a 9 gunjo.
pub const GUNJO_ORE: B = crate::flowers::END;
/// Bloc de gunjo : neuf gunjo.
pub const GUNJO_BLOCK: B = GUNJO_ORE + 1;
/// Argile nendo (l'argile) : la terre des potiers, en disques sous l'eau peu profonde. Elle rend quatre boules.
pub const NENDO: B = GUNJO_BLOCK + 1;
/// Terre cuite suyaki (la terre cuite) : l'argile cuite sans email, que l'on teint ensuite (le raku de `dyes`).
pub const SUYAKI: B = NENDO + 1;
/// Bougie rosoku (la bougie), de cire nue : une a quatre par case, allumees ou non (voir `CANDLE_LIT`). Les seize
/// bougies teintes sont dans `dyes`.
pub const ROSOKU: B = SUYAKI + 1;
/// Natte goza (le lit de paille de la 26.3) : deux cases de long comme un futon. On y passe la nuit sans y fixer
/// son point de reapparition, et elle se defait au reveil.
pub const GOZA: B = ROSOKU + 1;
/// Metier hataori (le metier a tisser) : on y tisse les motifs des bannieres nobori (voir `nobori`). Il regarde
/// celui qui le pose (son sens, indice dans `signal::DIRS4`, dans la meta).
pub const LOOM: B = GOZA + 1;
/// Takenoko (la pousse de bambou de Minecraft) : ce que donne une tige de bambou plantee en terre ; elle devient
/// bambou en poussant. Ce n'est pas un objet : on plante le bambou.
pub const TAKENOKO: B = crate::woods::END;
/// Liane tsuta (le lierre du Japon : la vigne de Minecraft) : elle couvre les faces des blocs qui la portent, pend
/// des feuillages, s'etend et se grimpe (voir `tsuta`).
pub const TSUTA: B = TAKENOKO + 1;
/// Liane hozuki (les lianes des grottes de Minecraft, cave_vines) : son bout, qui pousse vers le bas (meta : bits 0 a
/// 4 son age, de 0 a `HOZUKI_AGE_MAX` ; `HOZUKI_LIT` ses lanternes mures, qui eclairent a 14). On la plante en posant
/// un fruit de hozuki sous un plafond.
pub const HOZUKI: B = TSUTA + 1;
/// La liane hozuki au-dessus de son bout (cave_vines_plant) : meta `HOZUKI_LIT` seulement.
pub const HOZUKI_PLANT: B = TSUTA + 2;
pub const HOZUKI_LIT: u8 = 32;
/// Chapeau de shiitake geant (brown_mushroom_block), chapeau de beni-tengu-take geant (red_mushroom_block) et pied
/// de champignon (mushroom_stem) : les champignons geants (voir `kinoko`). Meta : la chair face par face.
pub const ONI_SHIITAKE: B = TSUTA + 3;
pub const ONI_BENITENGU: B = TSUTA + 4;
pub const KINOKO_E: B = TSUTA + 5;
/// Tapis de mousse (moss_carpet) : une mince couche de mousse, sur tout ce qui n'est pas de l'air.
pub const MOSS_CARPET: B = TSUTA + 6;
/// Lichen hotaru (glow_lichen) : il couvre une a six faces de sa case et eclaire a 7 (voir `hotaru`).
pub const HOTARU: B = TSUTA + 7;
/// Les herbes (voir `kusa`) : fougere warabi (fern), hautes herbes kaya et grande fougere zenmai (tall_grass,
/// large_fern : deux blocs, la moitie haute porte `DOOR_UPPER`), buisson mort kareki (dead_bush), buisson sasa
/// (bush), herbe seche kareshiba et haute herbe seche (short_dry_grass, tall_dry_grass), buisson hotarubukuro
/// (firefly_bush, lumiere 2).
pub const WARABI: B = TSUTA + 8;
pub const KAYA: B = TSUTA + 9;
pub const ZENMAI: B = TSUTA + 10;
pub const KAREKI: B = TSUTA + 11;
pub const SASA: B = TSUTA + 12;
pub const KARESHIBA: B = TSUTA + 13;
pub const KARE_SUSUKI: B = TSUTA + 14;
pub const HOTARUBUKURO: B = TSUTA + 15;
/// L'azalee (voir `satsuki`) : le buisson satsuki (azalea) et le satsuki en fleurs (flowering_azalea), qui
/// donnent l'arbre-satsuki a la poudre d'os ; la terre a racines nebari-tsuchi (rooted_dirt) et les racines
/// pendantes higene (hanging_roots). Leurs feuillages sont des feuillages de hinoki (`woods::SATSUKI_LEAVES`).
pub const SATSUKI: B = TSUTA + 16;
pub const SATSUKI_HANA: B = TSUTA + 17;
pub const NE_TSUCHI: B = TSUTA + 18;
pub const HIGENE: B = TSUTA + 19;
/// Les grandes feuilles des grottes moussues (voir `fuki`) : le fuki (small_dripleaf, deux blocs, la moitie haute
/// porte `DOOR_UPPER`), la feuille de l'akita-buki (big_dripleaf, meta : son sens et sa bascule) et sa tige
/// (big_dripleaf_stem, meta : son sens).
pub const FUKI: B = TSUTA + 20;
pub const AKITABUKI: B = TSUTA + 21;
pub const AKITABUKI_E: B = TSUTA + 22;
/// La cabosse de kakao (cocoa, voir `kakao`) : meta, le cote du tronc et l'age ; elle se pose avec sa feve.
pub const KAKAO: B = TSUTA + 23;
/// La litiere ochiba (leaf_litter) : des feuilles mortes au sol, une a quatre par case, tournees comme les petales
/// (meta : le nombre moins un, puis le sens).
pub const OCHIBA: B = TSUTA + 24;
/// La haigoke du jardin pale (voir `haigoke`) : le bloc, le tapis du bas et celui du haut (meta : leurs pans), la
/// haigoke pendante (meta 1 : son bout).
pub const HAIGOKE: B = TSUTA + 25;
pub const HAIGOKE_SHIKI: B = TSUTA + 26;
pub const HAIGOKE_SHIKI_UE: B = TSUTA + 27;
pub const HAIGOKE_TARE: B = TSUTA + 28;
/// La resine et le coeur de kodama (voir `kodama`) : l'amas d'urushi (meta : ses faces, comme le lichen), le bloc
/// d'urushi, le coeur (meta : son axe, son etat, ne dans un arbre).
pub const URUSHI_KAI: B = TSUTA + 29;
pub const URUSHI: B = TSUTA + 30;
pub const KODAMA: B = TSUTA + 31;
/// La mangrove de hirugi (voir `hirugi`) : la boue, la boue tassee, les racines du hirugi, les racines boueuses, et
/// la pousse pendue sous un feuillage de hirugi (meta : son age, de 0 a 4).
pub const DORO: B = TSUTA + 32;
pub const DORO_KATAME: B = TSUTA + 33;
pub const HIRUGI_NE: B = TSUTA + 34;
pub const DORO_NE: B = TSUTA + 35;
pub const HIRUGI_TSURI: B = TSUTA + 36;
/// Les autres terres : la terre aretsuchi (aride, ou l'herbe ne prend pas), l'humus fuyodo des vieilles forets de
/// sugi, le kinshi (le mycelium, qui gagne la terre comme l'herbe).
pub const ARETSUCHI: B = TSUTA + 37;
pub const FUYODO: B = TSUTA + 38;
pub const KINSHI: B = TSUTA + 39;
/// Le kabu (la betterave de Minecraft) : une culture de quatre ages, sur la terre labouree.
pub const KABU: B = TSUTA + 40;
/// L'age d'un kabu mur (BeetrootBlock.MAX_AGE).
pub const KABU_RIPE: u8 = 3;
/// La suika (la pasteque) et sa tige, qui la fait naitre a cote comme la tige de kabocha.
pub const SUIKA: B = TSUTA + 41;
pub const SUIKA_STEM: B = TSUTA + 42;
/// Le buisson de kokemomo (le buisson de baies sucrees de Minecraft) : quatre ages (meta), des baies rouges aux
/// deux derniers ; ses epines piquent et retiennent ce qui le traverse.
pub const KOKEMOMO: B = TSUTA + 43;
/// Les cultures anciennes (celles du renifleur de Minecraft) : la pousse de kagaribibana (la culture de torchflower),
/// d'age 0 ou 1, qui s'ouvre en kagaribibana ; la pousse d'utsubokazura (la culture de pitcher), d'age 0 a 4 (bits
/// 0-2), sur deux blocs des l'age 3 (le haut porte `DOOR_UPPER`).
pub const KAGARI_NAE: B = TSUTA + 44;
pub const UTSUBO_NAE: B = TSUTA + 45;
/// Le saru-no-koshikake, le champignon en console (voir `saru`).
pub const SARU: B = TSUTA + 46;
/// Apres les familles de pierre (`ishi`) : le sable rouge (red_sand).
pub const AKASUNA: B = crate::ishi::END;
/// Apres la seconde plage des familles de pierre : le taru, le tonneau (voir `kura`).
pub const TARU: B = crate::ishi::END2;
/// Le tatara, le haut fourneau (voir `ro`).
pub const TATARA: B = TARU + 1;
/// L'ishikiri-dai, la tailleuse de pierre (voir `ishikiri`) : meta, l'indice de `signal::DIRS4` vers lequel il regarde.
pub const ISHIKIRI: B = TATARA + 1;
/// La kajiba, la forge (voir `kajiba`).
pub const KAJIBA: B = ISHIKIRI + 1;
/// Le shodana, la bibliotheque sculptee (voir `shodana`).
pub const SHODANA: B = KAJIBA + 1;
/// La table du yumi-shi (la table d'archerie) : le poste du facteur d'arcs, sans fenetre.
pub const YUMISHI: B = SHODANA + 1;
/// Le kendai, le pupitre (voir `kendai`).
pub const KENDAI: B = YUMISHI + 1;
/// L'amamo (l'herbe marine : seagrass et tall_seagrass). Comme le kombu, il vit dans l'eau : une source d'eau dont
/// la meta vaut `AMAMO_SHORT`, ou `AMAMO_LOW` et `AMAMO_HIGH` pour les deux moities du grand ; ce numero sert a
/// l'objet et a son image.
pub const AMAMO: B = KENDAI + 1;
/// Les oeufs d'umigame (turtle_egg, voir `umigame`) : la tortue les pond dans le sable de sa plage natale.
pub const UMIGAME_TAMAGO: B = AMAMO + 1;
/// Le frai de gama (le frai de grenouille) : pose sur une source d'eau, il eclot en otamajakushi (voir `gama`).
pub const GAMA_TAMAGO: B = UMIGAME_TAMAGO + 1;
/// L'oeuf de baku (sniffer_egg) : pondu par deux baku, il se fend deux fois puis eclot ; deux fois plus vite sur la
/// mousse. Sa meta est le nombre de ses fentes (0 a 2, `baku_cracks`).
pub const BAKU_TAMAGO: B = GAMA_TAMAGO + 1;
/// Bonsho, la cloche du village (le bell) : voir `bonsho`. Sa meta tient son orientation.
pub const BONSHO: B = crate::mushi::END;

/// Les fentes d'un oeuf de baku (0 a 2).
pub fn baku_cracks(m: u8) -> u8 {
    m.min(2)
}

/// Le pave de l'oeuf de baku, en seiziemes (SnifferEggBlock.SHAPE).
pub const BAKU_EGG_BOX: [f32; 6] = [1.0, 0.0, 2.0, 15.0, 16.0, 14.0];
/// L'age ou la pousse d'utsubokazura monte sur deux blocs, et son age mur.
pub const UTSUBO_DOUBLE: u8 = 3;
pub const UTSUBO_RIPE: u8 = 4;
/// Meta d'une tige mure accrochee a son fruit (l'attached_stem de Minecraft) : ce bit, et le sens du fruit (indice de
/// `signal::DIRS4`) aux bits 4-5 ; le stade reste celui d'une culture mure.
pub const STEM_ATTACHED: u8 = 0x40;

/// Une tige de kabocha ou de suika.
pub fn is_stem(b: B) -> bool {
    matches!(b, STEM | SUIKA_STEM)
}

/// Le fruit que fait naitre une tige.
pub fn stem_fruit(b: B) -> B {
    if b == SUIKA_STEM {
        SUIKA
    } else {
        KABOCHA
    }
}

/// La meta d'une tige accrochee au fruit qui est vers `DIRS4[dir]`.
pub fn attached_meta(dir: usize) -> u8 {
    crop_meta(CROP_RIPE) | STEM_ATTACHED | (dir as u8 & 3) << 4
}

/// Le sens du fruit d'une tige accrochee (None : elle n'en porte pas).
pub fn stem_dir(m: u8) -> Option<usize> {
    (m & STEM_ATTACHED != 0).then_some(((m >> 4) & 3) as usize)
}
pub const HOZUKI_AGE_MAX: u8 = 25;

/// Une liane hozuki, son bout ou le reste.
pub fn is_hozuki(b: B) -> bool {
    matches!(b, HOZUKI | HOZUKI_PLANT)
}

/// Meta du bambou (BambooStalkBlock) : bit 0 la tige epaisse (`age`), bits 1 et 2 ses feuilles (0 aucune,
/// `BAMBOO_SMALL`, `BAMBOO_LARGE`), bit 3 le sommet arrete (`stage`).
pub const BAMBOO_THICK: u8 = 1;
pub const BAMBOO_SMALL: u8 = 1;
pub const BAMBOO_LARGE: u8 = 2;
pub const BAMBOO_STOP: u8 = 8;

/// Les feuilles d'une tige de bambou (0, `BAMBOO_SMALL`, `BAMBOO_LARGE`).
pub fn bamboo_leaves(m: u8) -> u8 {
    (m >> 1) & 3
}

/// La meta d'une tige : epaisse ou non, ses feuilles, arretee ou non.
pub fn bamboo_meta(thick: bool, leaves: u8, stop: bool) -> u8 {
    thick as u8 | (leaves & 3) << 1 | if stop { BAMBOO_STOP } else { 0 }
}

/// Ou le bambou se plante (l'etiquette `bamboo_plantable_on` : la terre, l'herbe, la mousse, le sable, le
/// gravier), et sur quoi il pousse encore (lui-meme, sa pousse).
pub fn bamboo_ground(b: B) -> bool {
    matches!(b, GRASS | DIRT | MOSS | CRIMSON_MOSS | SAND | AKASUNA | GRAVEL)
}

/// Le bloc que pose l'objet `id` s'il est un bloc (meme numero), sinon None : un bloc du jeu (il a sa fiche,
/// voir `props`) ou un numero de bloc de mod.
#[inline]
pub fn from_item(id: B) -> Option<B> {
    (crate::mods::is_mod_block(id) || crate::props::props(id).is_some()).then_some(id)
}

/// Les numeros des blocs du jeu, hors air et hors blocs de mods : ceux qui ont une fiche.
pub fn base_ids() -> impl Iterator<Item = B> {
    (1..crate::mods::FIRST_BLOCK).chain(HIGH.start..HIGH_END).filter(|b| crate::props::props(*b).is_some()).chain(crate::apport::blocs())
}

/// Tous les blocs de la partie : ceux du jeu, puis ceux que decrivent les pays et les mods.
pub fn all_ids() -> impl Iterator<Item = B> {
    base_ids().chain(crate::mods::content().blocks.iter().map(|d| d.id).collect::<Vec<_>>())
}

/// Vrai si l'objet `id` est un bloc.
#[inline]
pub fn is_block_item(id: B) -> bool {
    from_item(id).is_some()
}

pub const AIR: B = 0;
pub const STONE: B = 1;
pub const GRASS: B = 2;
pub const DIRT: B = 3;
pub const COBBLE: B = 4;
pub const PLANKS: B = 5;
pub const SAPLING: B = 6;
pub const BEDROCK: B = 7;
pub const WATER: B = 8;
pub const LAVA: B = 9;
pub const SAND: B = 10;
pub const GRAVEL: B = 11;
pub const GOLD_ORE: B = 12;
pub const IRON_ORE: B = 13;
pub const COAL_ORE: B = 14;
pub const LOG: B = 15;
pub const LEAVES: B = 16;
pub const GLASS: B = 17;
pub const DIAMOND_ORE: B = 18;
pub const VOLT_ORE: B = 19;
pub const SNOW: B = 20;
pub const ICE: B = 21;
pub const CRAFT: B = 22;
pub const FURNACE: B = 23;
pub const CHEST: B = 24;
pub const OBSIDIAN: B = 25;
pub const FARMLAND: B = 26;
pub const WHEAT: B = 27;
pub const CARROT: B = 28;
pub const TORCH: B = 29;
pub const WIRE: B = 30;
pub const LEVER: B = 31;
pub const SIGTORCH: B = 32;
pub const LAMP: B = 33;
pub const EXPLOSIVE: B = 34;
pub const BED: B = 35;
pub const WOOL: B = 36;
pub const ABYSS_ROCK: B = 37;
pub const EMBER: B = 38;
pub const ABYSS_PORTAL: B = 39;
pub const ZENITH_STONE: B = 40;
pub const ZENITH_PORTAL: B = 41;
pub const BRICK: B = 42;
pub const TALLGRASS: B = 43;
pub const FLOWER: B = 44;
pub const CACTUS: B = 45;
pub const IRON_BLOCK: B = 46;
pub const DOOR: B = 47;
/// Relais : sa bobine, entre ses cotes, ferme un contact de l'arriere vers l'avant.
pub const REPEATER: B = 48;
/// Relais a contact de repos : le meme, ferme quand sa bobine n'a pas de courant.
pub const COMPARATOR: B = 49;
/// Sceau hanko : bouton.
pub const BUTTON: B = 50;
/// Plancher rossignol : dalle sensible au poids.
pub const PLATE: B = 51;
/// Poussoir karakuri.
pub const PISTON: B = 52;
pub const STICKY_PISTON: B = 53;
/// Tete d'un poussoir deploye (jamais en objet).
pub const PISTON_HEAD: B = 54;
/// Daruma : un decor (il guettait les blocs, du temps des signaux).
pub const OBSERVER: B = 55;
/// Batterie de douze volts : son plus regarde `facing6`, sa parure compte les kilojoules donnes.
pub const VOLT_BLOCK: B = 56;
/// Panneau solaire : son plus regarde `facing4`.
pub const SUNDIAL: B = 57;
/// Distributeur karakuri.
pub const DROPPER: B = 58;
/// Tremie masu : fait passer les objets d'un conteneur a l'autre.
pub const HOPPER: B = 59;
/// Tambour taiko.
pub const NOTE: B = 60;
pub const RAIL: B = 61;
/// Rail electrique : lance le chariot quand il est alimente, le freine sinon.
pub const POWERED_RAIL: B = 62;
/// Rail guetteur : donne un signal quand un chariot passe.
pub const DETECTOR_RAIL: B = 63;
/// Corde shimenawa tendue entre deux piquets.
pub const TRIPWIRE: B = 64;
/// Piquet de shimenawa.
pub const HOOK: B = 65;
/// Cible de kyudo.
pub const TARGET: B = 66;
/// Plant de soja (4 stades).
pub const SOY: B = 67;
/// Theier : on cueille ses jeunes feuilles sans l'arracher (4 stades, le dernier porte la recolte).
pub const TEA: B = 68;
/// Tige de kabocha : mure, elle donne une courge sur une case voisine.
pub const STEM: B = 69;
pub const KABOCHA: B = 70;
pub const BAMBOO: B = 71;
/// Bac a compost : niveau 0 a 7, 8 = engrais pret.
pub const COMPOSTER: B = 72;
/// Gril shichirin : pose, il devient un vrai four de pieces (voir `ro`).
pub const SMOKER: B = 73;
/// Foyer irori : cuit quatre aliments a la fois, sans combustible.
pub const IRORI: B = 74;
pub const CEDAR_LEAVES: B = 75;
/// Feuillage rouge des erables.
pub const MAPLE_LEAVES: B = 76;
pub const MOSS: B = 77;
/// Mousse lumineuse des grottes (hikarigoke).
pub const GLOW_MOSS: B = 78;
/// Concretion : stalagmite (0) ou stalactite pendue au plafond (1).
pub const STALACTITE: B = 79;
/// Ardoise : la roche sombre et dure des profondeurs.
pub const SLATE: B = 80;
/// Cristal de roche, au coeur des geodes.
pub const CRYSTAL: B = 81;
pub const BASALT: B = 82;
pub const COBWEB: B = 83;
/// Lotus pose sur l'eau.
pub const LOTUS: B = 84;
/// Stele maudite : tant qu'elle tient debout, des oni sortent de l'ombre autour d'elle.
pub const SPAWNER: B = 85;
/// Mousse pourpre du bois de higanbana (Yomi).
pub const CRIMSON_MOSS: B = 86;
/// Sable des ames : on s'y enfonce et l'on y marche au ralenti.
pub const SOUL_SAND: B = 87;
/// Onibi : flamme bleue des morts.
pub const ONIBI: B = 88;
pub const BONE_BLOCK: B = 89;
/// Sable de fer (satetsu), dont on tire le tamahagane.
pub const SATETSU: B = 90;
/// Tige de glycine celeste (voir `glycine`), qui garde le numero de l'ancien feuillage.
pub const WISTERIA: B = 91;
/// Porte celeste : relie l'ile du Ryujin a l'ile de la pagode.
pub const GATEWAY: B = 92;
/// Bois laque vermillon des torii et des sanctuaires.
pub const VERMILION: B = 93;
/// Bac de trempe : l'eau, la saumure et l'huile ou l'on plonge l'acier rouge (`forge`).
pub const ENCHANT_TABLE: B = 94;
/// Bibliotheque.
pub const BOOKSHELF: B = 95;
/// Enclume : on y reunit deux objets semblables et leurs enchantements.
pub const ANVIL: B = 96;

// Menuiserie et maconnerie : demi-blocs (meta : 0 en bas, 1 en haut, 2 les deux moities), marches
// (meta : bits 0-1 cote haut dans DIRS4, bit 2 renversee), palissade, cloisons, echelle, tatami.
/// Demi-plancher de hinoki (engawa).
pub const PLANK_SLAB: B = 97;
pub const STONE_SLAB: B = 98;
pub const COBBLE_SLAB: B = 99;
/// Demi-tuiles kawara (des tuiles kawara, BRICK).
pub const KAWARA_SLAB: B = 100;
pub const VERMILION_SLAB: B = 101;
/// Marches de hinoki.
pub const PLANK_STAIRS: B = 102;
/// Marches de pierre, comme celles des sanctuaires.
pub const STONE_STAIRS: B = 103;
pub const COBBLE_STAIRS: B = 104;
/// Pente de toit en tuiles kawara.
pub const KAWARA_STAIRS: B = 105;
pub const VERMILION_STAIRS: B = 106;
/// Palissade de bambou : un poteau, relie a ses voisines ; on ne la saute pas.
pub const PALISADE: B = 107;
/// Cloison shoji : une paroi shoji (GLASS) mince, reliee a ses voisines.
pub const SHOJI: B = 108;
/// Echelle de corde, accrochee a un mur (meta comme un sceau : bits 1 a 3).
pub const ROPE_LADDER: B = 109;
/// Tatami : natte de paille posee au sol (meta : bit 0 = tournee d'un quart).
pub const TATAMI: B = 110;
/// Feu (le feu de Minecraft) : il brule, se propage et s'eteint (voir `feu` du serveur).
pub const FIRE: B = 111;
/// Meule toishi (la meule de Minecraft) : elle ote les enchantements et rend leur experience.
pub const TOISHI: B = 112;
/// Alambic yakuen (l'alambic de Minecraft) : trois fioles, un ingredient, le cristal de braise qui chauffe.
pub const YAKUEN: B = 113;
/// Reishi (la verrue du Nether) : champignon de Yomi qui pousse sur le sable des ames (meta : age 0 a 3).
pub const REISHI: B = 114;
/// Bloc de mochi (le bloc de slime) : on y rebondit, il entraine ses voisins quand un poussoir le pousse.
pub const MOCHI_BLOCK: B = 115;
/// Bloc de mizuame (le bloc de miel) : on y colle et on y glisse lentement ; il entraine aussi ses voisins,
/// mais ne colle pas au mochi.
pub const MIZUAME_BLOCK: B = 116;
/// Sceau de kiri (le bouton de bois) : 30 ticks d'appui, une fleche le presse.
pub const WOOD_BUTTON: B = 117;
/// Dalle de sanctuaire (la plaque de pierre) : ne sent que les etres vivants.
pub const STONE_PLATE: B = 118;
/// Plateaux de balance a riz, leger et lourd (les plaques lestees) : force selon le nombre de choses posees
/// (meta : la force, 0 a 15).
pub const LIGHT_PLATE: B = 119;
pub const HEAVY_PLATE: B = 120;
/// Tansu a clochette (le coffre piege) : il donne autant de ki que de joueurs qui l'ouvrent (meta).
pub const TRAPPED_CHEST: B = 121;
/// Porte de kura (la porte en fer) : elle ne s'ouvre qu'au ki (bit 0 : ouverte).
pub const IRON_DOOR: B = 122;
/// Blende qui luit, quand on le touche ou qu'on marche dessus ; il s'eteint de lui-meme.
pub const VOLT_ORE_LIT: B = 123;
/// Satokibi (la canne a sucre) : pousse au bord de l'eau, jusqu'a trois de haut (meta : age, 0 a 15).
pub const SATOKIBI: B = 124;
/// Shiitake et beni-tengu-take (les champignons brun et rouge) : ils s'etendent a l'ombre.
pub const SHIITAKE: B = 125;
pub const BENITENGU: B = 126;
/// Fleur de saboten (la fleur de cactus), qui eclot au sommet d'un cactus.
pub const CACTUS_FLOWER: B = 127;
/// Neige en couches (meta : couches - 1, de 0 a 7), qui tombe pendant les averses de neige et fond a la lumiere.
pub const SNOW_LAYER: B = 128;
/// Kama, le chaudron de fer (meta : niveau dans les bits 0 et 1, contenu dans les bits 2 et 3 : eau, lave,
/// neige poudreuse).
pub const KAMA: B = 129;
/// Kombu (le varech). Dans le monde, il vit dans l'eau : une source d'eau dont la meta vaut KELP + son age
/// (0 a 25) ; ce numero sert a l'objet et a son image.
pub const KOMBU: B = 130;
/// Bloc de nori (le bloc de varech seche) : neuf nori, un combustible.
pub const NORI_BLOCK: B = 131;

/// Nid de mitsubachi (le nid d'abeilles) et su-bako (la ruche) : meta = face avant (bits 0 et 1, un des
/// DIRS4) et miel (bits 2 a 4, 0 a 5). Bloc de cire (le bloc de rayons de miel).
pub const BEE_NEST: B = 132;
pub const BEEHIVE: B = 133;
pub const WAX_BLOCK: B = 134;
/// Lanceur karakuri (le distributeur de Minecraft) : il se sert de l'objet tire au hasard (fleche tiree, seau
/// verse, engrais, cisailles...) ; le distributeur karakuri (le dropper), lui, ne fait que le lacher.
pub const DISPENSER: B = 135;
/// Artisan karakuri (le crafter) : une grille de 3 x 3 cases qui fabrique au signal (meta : face avant,
/// bit 3 : deja declenche). Une case condamnee porte le verrou (`items::LOCKED_SLOT`).
pub const ARTISAN: B = 136;
/// Rail d'eveil (le rail activateur) : alimente, il fait descendre le passager du chariot qui y passe.
pub const ACTIVATOR_RAIL: B = 137;
/// Bloc de neige : quatre boules de neige tassees.
pub const SNOW_BLOCK: B = 138;
/// Botte de wara (la botte de foin) : neuf bottes de riz liees ; elle nourrit les equides et amortit les chutes
/// (un cinquieme des degats).
pub const WARA: B = 139;
/// Minerai d'akagane (le minerai de cuivre ; meta 1 : pris dans l'ardoise). Il rend 2 a 5 akagane brut.
pub const COPPER_ORE: B = 140;
/// Blocs de minerai brut : neuf morceaux de fer, d'or ou d'akagane bruts.
pub const RAW_IRON_BLOCK: B = 141;
pub const RAW_GOLD_BLOCK: B = 142;
pub const RAW_COPPER_BLOCK: B = 143;
/// Blocs de stockage : neuf lingots d'or, neuf diamants, neuf charbons (ce dernier brule 800 secondes).
pub const GOLD_BLOCK: B = 144;
pub const DIAMOND_BLOCK: B = 145;
pub const COAL_BLOCK: B = 146;

// L'akagane ouvrage (voir `copper`) : sept formes, chacune en quatre etats de patine, cirees ou non. Le
// numero de chaque variante est celui de sa forme + 4 si elle est ciree + son etat (0 neuf a 3 rokusho).
/// Bloc d'akagane : neuf lingots.
pub const COPPER_BLOCK: B = HIGH.start;
/// Akagane taille, en briques.
pub const CUT_COPPER: B = HIGH.start + 8;
/// Akagane cisele : un mon (blason) frappe dans le metal.
pub const CHISELED_COPPER: B = HIGH.start + 16;
/// Grille d'akagane : un treillis ajoure qui laisse passer la lumiere.
pub const COPPER_GRATE: B = HIGH.start + 24;
/// Demi-bloc et marches d'akagane taille.
pub const CUT_COPPER_SLAB: B = HIGH.start + 32;
pub const CUT_COPPER_STAIRS: B = HIGH.start + 40;
/// Ampoule d'akagane : chaque front montant du ki l'allume ou l'eteint (bit 0 : allumee ; bit 1 : alimentee).
pub const COPPER_BULB: B = HIGH.start + 48;
/// Koshi d'akagane : des barreaux qui se relient comme une cloison.
pub const COPPER_BARS: B = HIGH.start + 56;
/// Kusari d'akagane : une chaine, debout ou couchee (meta : 0 selon y, 1 selon x, 2 selon z).
pub const COPPER_CHAIN: B = HIGH.start + 64;
/// Tsuri-doro d'akagane : une lanterne posee ou pendue (bit 0), a la flamme verte.
pub const COPPER_LANTERN: B = HIGH.start + 72;
/// Hiraishin : le paratonnerre (bits 1 a 3 : son support, comme un sceau ; bit 0 : frappe, il donne 15 de ki).
pub const LIGHTNING_ROD: B = HIGH.start + 80;
/// Koshi de fer : des barreaux qui se relient comme une cloison.
pub const IRON_BARS: B = crate::copper::RESERVED_END;
/// Kusari de fer : une chaine (meta comme celle d'akagane).
pub const IRON_CHAIN: B = IRON_BARS + 1;
/// Tsuri-doro : la lanterne de fer, posee ou pendue (bit 0).
pub const LANTERN: B = IRON_BARS + 2;
/// Bonbori d'akagane : la lanterne de papier a la flamme verte.
pub const COPPER_TORCH: B = IRON_BARS + 3;
/// Age-buta : la trappe de bois (meta : voir `DOOR_OPEN`).
pub const TRAPDOOR: B = IRON_BARS + 4;
/// Trappe de kura, en fer : elle ne s'ouvre qu'au ki.
pub const IRON_TRAPDOOR: B = IRON_BARS + 5;
/// Porte d'akagane : elle s'ouvre a la main et au ki, et verdit.
pub const COPPER_DOOR: B = HIGH.start + 88;
/// Trappe d'akagane.
pub const COPPER_TRAPDOOR: B = HIGH.start + 96;
/// Tansu d'akagane : le coffre qui verdit (CopperChestBlock).
pub const COPPER_CHEST: B = HIGH.start + 104;
/// Statue de karakuri : le golem d'akagane fige (CopperGolemStatueBlock).
pub const COPPER_STATUE: B = HIGH.start + 112;
/// Kabocha sculptee aux cisailles, un visage tourne vers un cote (meta : son sens, de 0 a 3 dans `DIRS4`).
pub const CARVED_KABOCHA: B = IRON_BARS + 6;
/// Kabocha-chochin : la kabocha sculptee qui abrite une lanterne (15 de lumiere).
pub const KABOCHA_LANTERN: B = IRON_BARS + 7;

/// Meta des portes et des trappes : ouverte.
pub const DOOR_OPEN: u8 = 1;
/// Alimentee : le ki la tient dans l'etat qu'il lui a donne (la main peut encore la basculer).
pub const DOOR_POWERED: u8 = 2;
/// Le sens (indice dans `signal::DIRS4`), dans les bits 2 et 3 : celui du regard de qui l'a posee (porte), ou
/// le cote d'ou elle s'ouvre (trappe).
pub const DOOR_FACING: u8 = 2;
/// Porte : la charniere a droite ; trappe : posee en haut de sa case.
pub const DOOR_HINGE: u8 = 16;
/// Porte : la moitie haute.
pub const DOOR_UPPER: u8 = 32;

/// Futon et natte goza : deux cases, le pied et le chevet. Le sens (indice dans `signal::DIRS4`), du pied vers le
/// chevet, est dans les bits 0 et 1. Ce bit : la moitie du chevet.
pub const BED_HEAD: u8 = 4;
/// Le futon en deux moities. Sans ce bit, c'est un futon d'avant, d'une seule case : il sert encore tel quel.
pub const BED_PAIR: u8 = 8;
/// Quelqu'un y dort.
pub const BED_OCCUPIED: u8 = 16;

/// Bougies : leur nombre moins un dans les bits 0 et 1. Ce bit : allumees.
pub const CANDLE_LIT: u8 = 4;

/// Un futon de n'importe quelle couleur, ou une natte goza : ce sur quoi l'on dort.
pub fn is_bed(b: B) -> bool {
    b == GOZA || crate::dyes::futon_color(b).is_some() || crate::apport::lit_de(b)
}

/// D'une moitie de futon vers l'autre : vers le chevet depuis le pied, vers le pied depuis le chevet.
pub fn bed_other(m: u8) -> [i32; 3] {
    let d = crate::signal::DIRS4[(m & 3) as usize];
    if m & BED_HEAD != 0 {
        crate::signal::neg(d)
    } else {
        d
    }
}

/// La meta d'une moitie de futon : son sens (du pied vers le chevet), et laquelle.
pub fn bed_meta(dir: u8, head: bool) -> u8 {
    (dir & 3) | BED_PAIR | if head { BED_HEAD } else { 0 }
}

/// Une banniere nobori, debout sur sa hampe ou pendue a un mur.
pub fn is_banner(b: B) -> bool {
    crate::dyes::banner_any(b).is_some()
}

/// Ou porte le regard d'une banniere : son sens sur seize pour celle qui est debout (0 vers +z, en tournant vers
/// +x), la face de son mur pour celle qui pend. Un angle, comme celui du regard d'un joueur.
pub fn banner_yaw(b: B, m: u8) -> f64 {
    if crate::dyes::wall_banner_color(b).is_some() {
        let d = crate::signal::DIRS4[(m & 3) as usize];
        (d[0] as f64).atan2(d[2] as f64)
    } else {
        (m & 15) as f64 * std::f64::consts::TAU / 16.0
    }
}

/// Une bougie rosoku, nue ou teinte.
pub fn is_candle(b: B) -> bool {
    b == ROSOKU || crate::dyes::candle_color(b).is_some()
}

/// Combien de bougies dans la case (1 a 4).
pub fn candle_count(m: u8) -> u8 {
    (m & 3) + 1
}

/// Cases d'un conteneur : 27 pour les coffres, 9 pour les distributeurs et lanceurs, 5 pour la tremie et
/// l'alambic.
pub fn container_slots(b: B) -> usize {
    match b {
        DROPPER | DISPENSER | ARTISAN => 9,
        HOPPER | YAKUEN => 5,
        _ if crate::woods::is_shelf(b) => crate::tana::SLOTS,
        SHODANA => crate::shodana::SLOTS,
        KENDAI => 1,
        _ if crate::tokonoma::is(b) => 1,
        crate::chikuonki::CHIKUONKI => 1,
        crate::haniwa::HANIWA => 1,
        _ => 27,
    }
}

/// Miel d'une ruche ou d'un nid (0 a 5).
#[inline]
pub fn honey(m: u8) -> u8 {
    (m >> 2) & 7
}

/// Meta d'une ruche ou d'un nid : face avant et miel.
#[inline]
pub fn hive_meta(front: u8, honey: u8) -> u8 {
    (front & 3) | (honey.min(5) << 2)
}

/// Meta d'une source d'eau qui porte du kombu : KELP + age (0 a 25).
pub const KELP: u8 = 16;

/// Cette eau porte-t-elle du kombu ?
#[inline]
pub fn is_kelp(b: B, m: u8) -> bool {
    b == WATER && (KELP..=KELP + 25).contains(&m)
}

/// Metas d'une source d'eau qui porte de l'amamo : le petit, le bas et le haut du grand.
pub const AMAMO_SHORT: u8 = 48;
pub const AMAMO_LOW: u8 = 49;
pub const AMAMO_HIGH: u8 = 50;

/// Cette eau porte-t-elle de l'amamo ?
#[inline]
pub fn is_amamo(b: B, m: u8) -> bool {
    b == WATER && (AMAMO_SHORT..=AMAMO_HIGH).contains(&m)
}

/// Cette eau porte-t-elle une plante (kombu, amamo, corail sango, umi-hotaru) ?
#[inline]
pub fn sea_plant(b: B, m: u8) -> bool {
    is_kelp(b, m) || is_amamo(b, m) || crate::sango::is_wet(b, m) || crate::umihotaru::of(b, m).is_some_and(|x| x.1)
}

/// Une source de fluide : meta 0, de l'eau qui porte une plante ou qui bouillonne (toujours pleine).
#[inline]
pub fn fluid_source(b: B, m: u8) -> bool {
    m == 0 || sea_plant(b, m) || crate::awa::column(b, m).is_some()
}

/// Indices des tuiles dans l'atlas (32 tuiles de 16 px par ligne).
pub mod t {
    use super::Tile;

    pub const GRASS_TOP: Tile = 0;
    pub const GRASS_SIDE: Tile = 1;
    pub const DIRT: Tile = 2;
    pub const STONE: Tile = 3;
    pub const COBBLE: Tile = 4;
    pub const SAND: Tile = 5;
    pub const GRAVEL: Tile = 6;
    pub const LOG_SIDE: Tile = 7;
    pub const LOG_TOP: Tile = 8;
    pub const LEAVES: Tile = 9;
    pub const PLANKS: Tile = 10;
    pub const BEDROCK: Tile = 11;
    pub const WATER: Tile = 12;
    pub const LAVA: Tile = 13;
    pub const COAL_ORE: Tile = 14;
    pub const IRON_ORE: Tile = 15;
    pub const GOLD_ORE: Tile = 16;
    pub const DIAMOND_ORE: Tile = 17;
    pub const VOLT_ORE: Tile = 18;
    pub const GLASS: Tile = 19;
    pub const SNOW: Tile = 20;
    pub const ICE: Tile = 21;
    pub const CRAFT_TOP: Tile = 22;
    pub const CRAFT_SIDE: Tile = 23;
    pub const FURNACE_FRONT: Tile = 24;
    pub const FURNACE_SIDE: Tile = 25;
    pub const FURNACE_ON: Tile = 26;
    pub const CHEST: Tile = 27;
    pub const OBSIDIAN: Tile = 28;
    pub const FARMLAND: Tile = 29;
    pub const WHEAT0: Tile = 30; // 30..=33
    pub const CARROT0: Tile = 34; // 34..=37
    pub const SAPLING: Tile = 38;
    pub const TORCH: Tile = 39;
    pub const WIRE: Tile = 40;
    pub const LEVER: Tile = 41;
    pub const SIGTORCH_ON: Tile = 42;
    pub const SIGTORCH_OFF: Tile = 43;
    pub const LAMP_OFF: Tile = 44;
    pub const LAMP_ON: Tile = 45;
    pub const EXPLOSIVE: Tile = 46;
    pub const BED: Tile = 47;
    pub const WOOL: Tile = 48;
    pub const ABYSS_ROCK: Tile = 49;
    pub const EMBER: Tile = 50;
    pub const ABYSS_PORTAL: Tile = 51;
    pub const ZENITH_STONE: Tile = 52;
    pub const ZENITH_PORTAL: Tile = 53;
    pub const BRICK: Tile = 54;
    pub const TALLGRASS: Tile = 55;
    pub const FLOWER: Tile = 56;
    pub const CACTUS: Tile = 57;
    pub const IRON_BLOCK: Tile = 58;
    pub const DOOR: Tile = 59;
    pub const WHITE: Tile = 60;
    pub const SNOW_SIDE: Tile = 61;
    /// 20 outils : genre * 4 + niveau.
    pub const ITEM_TOOLS: Tile = 64;
    /// Autres objets : ITEM_MISC + (id - 256).
    pub const ITEM_MISC: Tile = 96;
    pub const HEART: Tile = 160;
    pub const HEART_EMPTY: Tile = 161;
    pub const FOOD: Tile = 162;
    pub const FOOD_EMPTY: Tile = 163;
    pub const BUBBLE: Tile = 164;
    pub const SUN: Tile = 165;
    pub const MOON: Tile = 166;
    /// Quatre stades de fissure pendant le minage.
    pub const CRACK0: Tile = 168;
    /// Disque blanc aux bords doux : coins arrondis de l'interface.
    pub const CIRCLE: Tile = 172;
    /// Boule de nuage, ombree par en dessous.
    pub const PUFF: Tile = 173;
    /// Motif de vagues seigaiha, fond des menus.
    pub const SEIGAIHA: Tile = 174;
    pub const WIRE_DOT: Tile = 128;
    /// Bras de fil, du centre vers la droite.
    pub const WIRE_ARM: Tile = 129;
    /// Fil qui grimpe le long d'un bloc.
    pub const WIRE_V: Tile = 130;
    /// Dessus du relais : 4 retards eteints, puis 4 allumes.
    pub const REPEATER0: Tile = 131;
    /// Dessus de la balance : eteinte, allumee, puis les memes en mode soustraction.
    pub const COMPARATOR0: Tile = 139;
    pub const BUTTON: Tile = 143;
    pub const PLATE: Tile = 144;
    pub const PISTON_FACE: Tile = 145;
    pub const STICKY_FACE: Tile = 146;
    pub const PISTON_SIDE: Tile = 147;
    pub const PISTON_BACK: Tile = 148;
    /// Avant du corps quand la tete est sortie.
    pub const PISTON_OPEN: Tile = 149;
    pub const PISTON_ARM: Tile = 150;
    pub const OBSERVER_FRONT: Tile = 151;
    pub const OBSERVER_SIDE: Tile = 152;
    pub const OBSERVER_BACK: Tile = 153;
    pub const OBSERVER_BACK_ON: Tile = 154;
    pub const VOLT_BLOCK: Tile = 155;
    pub const SUNDIAL_TOP: Tile = 156;
    pub const SUNDIAL_SIDE: Tile = 157;
    pub const DROPPER_FRONT: Tile = 158;
    pub const LEVER_ON: Tile = 159;
    pub const SUNDIAL_NIGHT: Tile = 175;
    pub const DROPPER_SIDE: Tile = 176;
    /// Tranche des plaques minces (relais, balance).
    pub const SLAB_SIDE: Tile = 177;
    pub const HOPPER_TOP: Tile = 178;
    pub const HOPPER_SIDE: Tile = 179;
    pub const NOTE: Tile = 180;
    /// Rail droit, dessine le long de l'axe X.
    pub const RAIL: Tile = 181;
    /// Virage qui relie +X et +Z.
    pub const RAIL_CURVE: Tile = 182;
    pub const POWERED_RAIL: Tile = 183;
    pub const POWERED_RAIL_ON: Tile = 184;
    pub const DETECTOR_RAIL: Tile = 185;
    pub const DETECTOR_RAIL_ON: Tile = 186;
    pub const ROPE: Tile = 187;
    pub const HOOK: Tile = 188;
    pub const TARGET: Tile = 189;
    pub const NOTE_TOP: Tile = 191;
    /// Objets de la cuisine et de la ferme : ITEM_MORE + (id - 320).
    pub const ITEM_MORE: Tile = 192;
    pub const SOY0: Tile = 224; // 224..=227
    pub const TEA0: Tile = 228; // 228..=231
    pub const STEM0: Tile = 232; // 232..=235
    pub const KABOCHA_SIDE: Tile = 236;
    pub const KABOCHA_TOP: Tile = 237;
    pub const BAMBOO: Tile = 238;
    pub const COMPOST_SIDE: Tile = 240;
    pub const COMPOST_TOP: Tile = 241;
    pub const COMPOST_FULL: Tile = 242;
    pub const SMOKER_FRONT: Tile = 243;
    pub const SMOKER_ON: Tile = 244;
    pub const SMOKER_SIDE: Tile = 245;
    pub const IRORI_TOP: Tile = 246;
    pub const IRORI_ON: Tile = 247;
    pub const IRORI_SIDE: Tile = 248;
    pub const SLATE: Tile = 62;
    pub const BASALT: Tile = 63;
    pub const COBWEB: Tile = 190;
    pub const CEDAR_LEAVES: Tile = 217;
    pub const MAPLE_LEAVES: Tile = 218;
    pub const MOSS: Tile = 219;
    pub const GLOW_MOSS: Tile = 220;
    pub const STALACTITE: Tile = 221;
    pub const STALAGMITE: Tile = 222;
    pub const CRYSTAL: Tile = 223;
    pub const LOTUS: Tile = 249;
    pub const SPAWNER: Tile = 250;
    /// Minerais pris dans l'ardoise : charbon, fer, or, diamant, blende.
    pub const SLATE_ORE0: Tile = 251;
    // Tuiles logees a droite des modeles (lignes 12 et 13 de l'atlas).
    pub const CRIMSON_MOSS: Tile = 1011;
    pub const SOUL_SAND: Tile = 1012;
    pub const ONIBI: Tile = 1013;
    pub const BONE_BLOCK: Tile = 1014;
    pub const SATETSU: Tile = 408;
    pub const ABYSS_GOLD: Tile = 409;
    pub const WISTERIA: Tile = 410;
    /// Voile du torii allume.
    pub const VEIL: Tile = 411;
    pub const GATEWAY: Tile = 412;
    pub const VERMILION: Tile = 413;
    pub const ENCHANT_TOP: Tile = 414;
    pub const ENCHANT_SIDE: Tile = 415;
    pub const BOOKSHELF: Tile = 416;
    pub const ANVIL: Tile = 417;
    pub const PALISADE: Tile = 1015;
    pub const LADDER: Tile = 1016;
    pub const TATAMI: Tile = 1017;
    /// Coeurs teintes par les effets : poison (vert), malediction (noir), absorption (dore).
    pub const HEART_POISON: Tile = 1018;
    pub const HEART_WITHER: Tile = 1019;
    pub const HEART_GOLD: Tile = 1020;
    pub const FIRE: Tile = 1021;
    /// Papier washi, livre, makimono.
    pub const ITEM_LORE: [Tile; 3] = [292, 293, 294];
    // Les tuiles 320 a 383 restent vides : les textures des modeles d'objets y ont une rangee de plus.
    /// La meule : sa pierre (cotes) et son bati (dessus et dessous).
    pub const TOISHI: Tile = 295;
    pub const TOISHI_TOP: Tile = 296;
    /// L'enclume ebrechee puis endommagee.
    pub const ANVIL_CHIPPED: Tile = 297;
    pub const ANVIL_DAMAGED: Tile = 298;
    /// Remedes : dix-sept objets a la suite (tokkuri, fioles, ingredients).
    pub const ITEM_ALCHEMY: Tile = 480;
    pub const YAKUEN: Tile = 497;
    pub const YAKUEN_TOP: Tile = 498;
    /// Le reishi a trois ages (petit, moyen, mur).
    pub const REISHI0: Tile = 499;
    pub const MOCHI_BLOCK: Tile = 502;
    pub const MIZUAME_BLOCK: Tile = 503;
    /// Plateau leger (dore), tansu a clochette, porte de kura, blende qui luit (et dans l'ardoise).
    pub const LIGHT_PLATE: Tile = 299;
    pub const TRAPPED_CHEST: Tile = 300;
    pub const IRON_DOOR: Tile = 301;
    pub const VOLT_ORE_LIT: Tile = 302;
    pub const VOLT_ORE_LIT_SLATE: Tile = 303;
    /// Satokibi, shiitake, beni-tengu-take, fleur de saboten, terre labouree humide.
    pub const SATOKIBI: Tile = 421;
    pub const SHIITAKE: Tile = 422;
    pub const BENITENGU: Tile = 423;
    pub const CACTUS_FLOWER: Tile = 448;
    pub const FARMLAND_WET: Tile = 449;
    /// Kama : flanc et rebord.
    pub const KAMA_SIDE: Tile = 450;
    pub const KAMA_TOP: Tile = 451;
    /// Kombu, et les flancs et le dessus du bloc de nori.
    pub const KOMBU: Tile = 452;
    pub const NORI_BLOCK_SIDE: Tile = 453;
    pub const NORI_BLOCK_TOP: Tile = 454;
    /// Troisieme page de l'atlas : ses tuiles commencent a 2048. Les huit premieres rangees (2048 a 2303)
    /// portent les nouveaux blocs (2048 a 2175) et les icones des nouveaux objets (ITEM_EXTRA, 2176 a 2303).
    pub const PAGE3: Tile = 2048;
    pub const ITEM_EXTRA: Tile = PAGE3 + 128;
    /// Nid de mitsubachi, su-bako et bloc de cire, sur la troisieme page.
    pub const NEST_FRONT: Tile = PAGE3;
    pub const NEST_FRONT_HONEY: Tile = PAGE3 + 1;
    pub const NEST_SIDE: Tile = PAGE3 + 2;
    pub const NEST_TOP: Tile = PAGE3 + 3;
    pub const HIVE_FRONT: Tile = PAGE3 + 4;
    pub const HIVE_FRONT_HONEY: Tile = PAGE3 + 5;
    pub const HIVE_SIDE: Tile = PAGE3 + 6;
    pub const HIVE_TOP: Tile = PAGE3 + 7;
    pub const WAX_BLOCK: Tile = PAGE3 + 8;
    pub const DISPENSER_FRONT: Tile = PAGE3 + 9;
    pub const ARTISAN_FRONT: Tile = PAGE3 + 10;
    pub const ARTISAN_SIDE: Tile = PAGE3 + 11;
    pub const ARTISAN_TOP: Tile = PAGE3 + 12;
    pub const ACTIVATOR_RAIL: Tile = PAGE3 + 13;
    pub const ACTIVATOR_RAIL_ON: Tile = PAGE3 + 14;
    /// Botte de wara : flancs (les liens) et bouts.
    pub const WARA_SIDE: Tile = PAGE3 + 15;
    pub const WARA_TOP: Tile = PAGE3 + 16;
    /// Minerai d'akagane, dans la pierre et dans l'ardoise.
    pub const COPPER_ORE: Tile = PAGE3 + 17;
    pub const SLATE_COPPER_ORE: Tile = PAGE3 + 18;
    /// Blocs de minerai brut (fer, or, akagane), puis blocs d'or, de diamant et de charbon.
    pub const RAW_IRON_BLOCK: Tile = PAGE3 + 19;
    pub const RAW_GOLD_BLOCK: Tile = PAGE3 + 20;
    pub const RAW_COPPER_BLOCK: Tile = PAGE3 + 21;
    pub const GOLD_BLOCK: Tile = PAGE3 + 22;
    pub const DIAMOND_BLOCK: Tile = PAGE3 + 23;
    pub const COAL_BLOCK: Tile = PAGE3 + 24;
    /// L'akagane ouvrage : huit tuiles par etat de patine (bloc, taille, cisele, grille, puis l'ampoule eteinte,
    /// allumee, eteinte alimentee, allumee alimentee).
    pub const COPPER0: Tile = PAGE3 + 25;
    /// Suite de l'akagane ouvrage : cinq tuiles par patine (koshi, maillons debout, maillons couches, face du
    /// tsuri-doro, icone du hiraishin).
    pub const COPPER1: Tile = PAGE3 + 57;
    pub const IRON_BARS: Tile = PAGE3 + 77;
    pub const IRON_CHAIN: Tile = PAGE3 + 78;
    pub const IRON_CHAIN_SIDE: Tile = PAGE3 + 79;
    pub const LANTERN: Tile = PAGE3 + 80;
    pub const COPPER_TORCH: Tile = PAGE3 + 81;
    /// Hauts des portes fusuma et de kura (leurs bas sont DOOR et IRON_DOOR).
    pub const DOOR_TOP: Tile = PAGE3 + 82;
    pub const IRON_DOOR_TOP: Tile = PAGE3 + 83;
    /// Portes et trappe d'akagane : trois tuiles par patine (bas, haut, trappe).
    pub const COPPER_DOOR0: Tile = PAGE3 + 84;
    pub const TRAPDOOR: Tile = PAGE3 + 96;
    pub const IRON_TRAPDOOR: Tile = PAGE3 + 97;
    /// Icones des portes entieres : fusuma, kura, puis akagane par patine.
    pub const DOOR_ICONS: Tile = PAGE3 + 98;
    /// Tansu d'akagane, une tuile par patine.
    pub const COPPER_CHEST0: Tile = PAGE3 + 104;
    /// Visage de la kabocha sculptee, eteint et allume (kabocha-chochin).
    pub const KABOCHA_FACE: Tile = PAGE3 + 108;
    pub const KABOCHA_LIT: Tile = PAGE3 + 109;
    /// Quatrieme page de l'atlas (tuiles 3072 a 4095) : les blocs teints. Ses seize premieres rangees (3072 a 3583)
    /// portent des tuiles ; le bas est aux modeles d'objets et a la police (voir `items3d` et `atlas` du client).
    pub const PAGE4: Tile = 3072;
    /// La cinquieme page : les familles de pierre (`crate::ishi`), puis ce qui viendra.
    pub const PAGE5: Tile = 4096;
    /// La fourrure, une tuile par couleur (la blanche comprise).
    pub const DYED_WOOL: Tile = PAGE4;
    /// Les petites fleurs (`flowers`), dans l'ordre de leur plage.
    pub const FLOWERS: Tile = PAGE4 + 16;
    /// Les grandes fleurs : bas puis haut de chacune.
    pub const TALL_FLOWERS: Tile = PAGE4 + 28;
    /// Les petales de sakura, un a quatre.
    pub const PETALS: Tile = PAGE4 + 36;
    /// La litiere ochiba : une, deux et trois feuilles (`OCHIBA`), quatre (`OCHIBA4`), dans des places libres.
    pub const OCHIBA: Tile = PAGE4 + 45;
    pub const OCHIBA4: Tile = PAGE4 + 159;
    /// Minerai de gunjo, dans la pierre et dans l'ardoise, puis le bloc de gunjo.
    pub const GUNJO_ORE: Tile = PAGE4 + 40;
    pub const SLATE_GUNJO_ORE: Tile = PAGE4 + 41;
    pub const GUNJO_BLOCK: Tile = PAGE4 + 42;
    /// L'argile nendo et la terre cuite suyaki.
    pub const NENDO: Tile = PAGE4 + 43;
    pub const SUYAKI: Tile = PAGE4 + 44;
    /// La paroi shoji teinte, une tuile par couleur.
    pub const DYED_GLASS: Tile = PAGE4 + 48;
    /// Le raku, le carreau d'Arita, la poudre de shikkui et le shikkui : une tuile par couleur.
    pub const RAKU: Tile = PAGE4 + 64;
    pub const ARITA: Tile = PAGE4 + 80;
    pub const SHIKKUI_POWDER: Tile = PAGE4 + 96;
    pub const SHIKKUI: Tile = PAGE4 + 112;
    /// Le futon : la couette kakebuton de chaque couleur, puis le matelas shikibuton et l'oreiller makura.
    pub const FUTON_QUILT: Tile = PAGE4 + 128;
    pub const FUTON_MATTRESS: Tile = PAGE4 + 144;
    pub const FUTON_PILLOW: Tile = PAGE4 + 145;
    /// La natte goza : sa paille tressee, et son oreiller de paille roulee.
    pub const GOZA: Tile = PAGE4 + 146;
    pub const GOZA_PILLOW: Tile = PAGE4 + 147;
    /// La meche d'une bougie, eteinte puis allumee (sa flamme).
    pub const CANDLE_WICK: Tile = PAGE4 + 148;
    pub const CANDLE_FLAME: Tile = PAGE4 + 149;
    /// Les icones de la natte goza (roulee) et de la bougie de cire nue, puis la cire nue.
    pub const GOZA_ICON: Tile = PAGE4 + 150;
    pub const ROSOKU_ICON: Tile = PAGE4 + 151;
    pub const ROSOKU: Tile = PAGE4 + 152;
    /// Les bouts de l'oreiller makura et de l'oreiller de paille de la natte.
    pub const FUTON_PILLOW_END: Tile = PAGE4 + 153;
    pub const GOZA_PILLOW_END: Tile = PAGE4 + 154;
    /// Le metier hataori : son dessus, ses cotes et sa face ; puis la hampe laquee des bannieres nobori.
    pub const LOOM_TOP: Tile = PAGE4 + 155;
    pub const LOOM_SIDE: Tile = PAGE4 + 156;
    pub const LOOM_FRONT: Tile = PAGE4 + 157;
    pub const BANNER_POLE: Tile = PAGE4 + 158;
    /// Les icones des futons (plies), la cire des bougies teintes et leurs icones : une tuile par couleur.
    pub const FUTON_ICONS: Tile = PAGE4 + 160;
    pub const CANDLES: Tile = PAGE4 + 176;
    pub const CANDLE_ICONS: Tile = PAGE4 + 192;
    /// Les icones des bannieres nobori, une par couleur.
    pub const BANNER_ICONS: Tile = PAGE4 + 208;
    /// Les essences de bois : seize tuiles par essence, a la suite (rangees 7 a 15 de la page ; voir
    /// `woods::tile_of`).
    pub const WOOD0: Tile = PAGE4 + 224;
    /// Les etoffes des bannieres a motifs, que le client peint a mesure qu'il en voit : `DESIGN_SLOTS` cases d'une
    /// tuile de large et deux de haut, en quatre bandes de trente-deux (rangees de tuiles 22 a 29 de la page, sous
    /// les modeles d'objets).
    /// Les images des barques des autres essences : seize funes, puis seize funes a malle.
    pub const ITEM_FUNE_WOODS: Tile = PAGE4 + 384;
    /// Les images des panneaux : seize kanban, puis seize ema, par essence.
    pub const SIGN_ICONS: Tile = PAGE4 + 416;
    /// Les images des objets ajoutes apres les barques (`items::LATE_BASE`) : seize places (la suite a `ITEM_LATE2`).
    pub const ITEM_LATE: Tile = PAGE4 + 448;
    /// Les seize tuiles du bambou (`woods::tile_of`) : sa botte, ses planches, sa mosaique, ses portes.
    pub const TAKE0: Tile = PAGE4 + 464;
    /// Les plantes venues ensuite (rangee 15 de la page) : kuro-higanbana, kagaribibana, gekka bijin eclos et
    /// ferme, l'utsubokazura (bas, haut), les nobana (un a quatre), le kusudama, ses spores, la liane tsuta, le bout de
    /// la liane hozuki (nu, mur), la liane hozuki (nue, mure), la peau des chapeaux de shiitake et de beni-tengu geants, celle du pied, leur chair, le lichen hotaru, les herbes de `kusa` (warabi, kaya bas et haut, zenmai bas et haut, kareki, sasa,
    /// kareshiba, kare-susuki, hotarubukuro).
    pub const FLORA0: Tile = PAGE4 + 480;
    /// La suite des plantes, au bout des nouveaux blocs de la troisieme page (18 places) : le satsuki (dessus,
    /// cotes), le satsuki en fleurs (dessus, cotes), leurs tiges, leurs feuillages (simple, en fleurs), la terre a
    /// racines et les racines pendantes ; le fuki (bas, haut), la feuille de l'akita-buki (dessus, dessous et
    /// tranche), sa tige ; la cabosse de kakao a ses trois ages, sa queue.
    pub const FLORA1: Tile = PAGE3 + 110;
    /// Les plantes suivantes, sur la troisieme page juste apres les icones des objets `EXTRA_BASE..EXTRA_END`
    /// (`ITEM_EXTRA` + 76), jusqu'au bout de ses huit rangees de tuiles (52 places) : la haigoke (bloc, tapis, pan
    /// bas, pan haut, pan du tapis du haut, pendante, son bout).
    pub const FLORA2: Tile = ITEM_EXTRA + 76;
    /// Les pierres des familles `ishi` : au bas de la troisieme page, sous les icones des objets (rangees 23 a 31,
    /// 288 places).
    pub const ISHI0: Tile = PAGE5;
    /// La tama du Ryujin, apres les pierres des familles `ishi`.
    pub const RYU_TAMA: Tile = ISHI0 + 61;
    /// Les jūbako, nu puis teints : dix-sept tuiles de laque.
    pub const JUBAKO: Tile = ISHI0 + 62;
    /// Le crane de gashadokuro : son visage au sol, adosse, son crane nu.
    pub const DOKURO: Tile = ISHI0 + 79;
    /// Le bloc de koban, celui de tamahagane, le coeur du phare tōrō, sa lanterne de cristal.
    pub const TORO: Tile = ISHI0 + 82;
    /// La sasayaki-goke : la mousse ; le dessus et le flanc du mimi-goke, ses vrilles au repos, eveillees ; le
    /// cristal de l'accorde ; le flanc et les machoires du sakebi-goke ; le dessus et le flanc de la haha-goke.
    pub const SASAYAKI: Tile = ISHI0 + 86;
    /// Le shinbitsu : sa face, son dessus, son flanc.
    pub const SHINBITSU: Tile = ISHI0 + 96;
    /// Les briques celestes, le jade lilas, le pilier de jade lilas (bout, flanc), le shakujo celeste.
    pub const CELESTE_BRIQUES: Tile = ISHI0 + 99;
    pub const JADE: Tile = ISHI0 + 100;
    pub const JADE_PILIER: Tile = ISHI0 + 101;
    pub const SHAKUJO: Tile = ISHI0 + 103;
    /// La glycine celeste : sa tige, son bouton, son bouton fane.
    pub const GLYCINE: Tile = ISHI0 + 104;
    /// La jishaku-ishi : son dessus, son flanc.
    pub const JISHAKU: Tile = ISHI0 + 107;
    /// L'ezu-dai : dessus, flanc, facade.
    pub const EZUDAI: Tile = ISHI0 + 109;
    /// Les coraux sango, dans l'ordre de leurs blocs (`crate::sango`) : trente tuiles apres les cases des cartes.
    pub const SANGO: Tile = ISHI0 + 192;
    /// La lanterne de Ryugu (les pierres de Ryugu sont en ISHI0 + 112 a 114, voir `crate::ishi`).
    pub const RYUGU_TORO: Tile = ISHI0 + 115;
    /// Le kaimen, sec et gorge d'eau.
    pub const KAIMEN: Tile = ISHI0 + 116;
    /// Le kanju, endormi et eveille.
    pub const KANJU: Tile = ISHI0 + 118;
    /// Les umi-hotaru : flanc, dessus ; la roche ardente.
    pub const UMIHOTARU: Tile = ISHI0 + 120;
    pub const ARDENT: Tile = ISHI0 + 122;
    /// La roche de shōnyū, et les concretions qui en sont faites.
    pub const SHONYU: Tile = ISHI0 + 123;
    /// Le suishō : son bloc, sa roche-mere, son cristal, le kage-shōji ; les images des trois pousses.
    pub const SUISHO_BLOCK: Tile = ISHI0 + 124;
    pub const BUDDING: Tile = ISHI0 + 125;
    pub const SUISHO_CRYSTAL: Tile = ISHI0 + 126;
    pub const KAGE_SHOJI: Tile = ISHI0 + 127;
    /// Les images des trois pousses et du cristal de roche (ISHI0 + 224 a 227).
    pub const BUD_ICONS: Tile = ISHI0 + 224;
    /// La sasayaki-suji, les veines de la mousse des murmures.
    pub const SUJI: Tile = ISHI0 + 228;
    /// La funki-ishi : son flanc, son dessus ; l'iō-toge en main.
    pub const FUNKI: Tile = ISHI0 + 229;
    pub const TOGE_ICON: Tile = ISHI0 + 231;
    /// Le hachi : son flanc, son dessus (le bord et la terre).
    pub const HACHI: Tile = ISHI0 + 232;
    /// L'ashiba : son plancher (dessus), son chant, ses croisillons.
    pub const ASHIBA: Tile = ISHI0 + 234;
    /// Les tetes (D16c) : pour chacune, son visage au sol, adosse, et le reste ; dans l'ordre de `dokuro::HONE`.
    pub const HEADS: Tile = ISHI0 + 237;
    /// Le rangement (`crate::kura`), au milieu de la cinquieme page : la face du tansu seule, de sa moitie de
    /// gauche, de droite (vues de face), son flanc ; de meme pour le tansu a clochette ; le taru (dessus ferme,
    /// ouvert, flanc, dessous).
    pub const KURA0: Tile = PAGE5 + 256;
    /// La suite des images des objets tardifs (`items::LATE_BASE` + 16 et au-dela) : vingt-quatre places, au
    /// rangement, entre le kendai et les facades du shodana (le kendai reprend `KURA0` + 56 a 58).
    pub const ITEM_LATE2: Tile = KURA0 + 32;
    /// L'amamo : le petit, le bas et le haut du grand, apres les facades du shodana (`KURA0` + 64 a 127) ; pas dans
    /// les places des objets tardifs, que les icones prennent.
    pub const AMAMO: Tile = KURA0 + 131;
    /// Les oeufs d'umigame : entiers, fendus une fois, deux fois.
    pub const UMIGAME_EGG: Tile = KURA0 + 134;
    /// Le frai de gama, a plat sur l'eau.
    pub const GAMA_TAMAGO: Tile = KURA0 + 137;
    /// L'oeuf de baku : flanc puis dessus, entier, fendu une fois, deux fois.
    pub const BAKU_TAMAGO: Tile = KURA0 + 138;
    /// La suite des images des objets tardifs (`items::LATE_BASE` + 40 et au-dela) : seize places, apres l'oeuf de baku.
    pub const ITEM_LATE3: Tile = KURA0 + 144;
    /// Le bronze du bonsho : son flanc, son dessus.
    pub const BONSHO: Tile = KURA0 + 160;
    /// La suite encore (`items::LATE_BASE` + 56 et au-dela) : seize places, apres le bronze du bonsho.
    pub const ITEM_LATE4: Tile = KURA0 + 162;
    /// La suite encore (`items::LATE_BASE` + 72 et au-dela) : seize places, apres celles-ci.
    pub const ITEM_LATE5: Tile = KURA0 + 178;
    /// La decoration (D16), apres les objets tardifs : d'abord la tokonoma (son fond de cuir, son cadre ; ceux de la
    /// hotaru-tokonoma).
    pub const DECOR0: Tile = KURA0 + 200;
    pub const TOKONOMA: Tile = DECOR0;
    /// Le dos et la tranche des kakejiku.
    pub const KAKEJIKU: Tile = DECOR0 + 4;
    /// Les peintures des kakejiku, quatre cases par tuile (seize pixels par bloc, comme dans Minecraft) : les
    /// soixante-quatre premieres tuiles dans la place libre des pierres, la suite apres le dos (`kakejiku::cell`).
    pub const PAINTINGS: Tile = ISHI0 + 128;
    pub const PAINTINGS2: Tile = DECOR0 + 5;
    /// Les icones des rekōdo et de leur eclat (`items::LATE_BASE` + 77 et au-dela), apres les peintures.
    pub const ITEM_LATE6: Tile = DECOR0 + 22;
    /// Le chikuonki : son flanc, son dessus ; puis la note de musique qui s'en echappe.
    pub const CHIKUONKI: Tile = DECOR0 + 45;
    pub const ONPU: Tile = DECOR0 + 47;
    /// Les icones du hake et des tessons (`items::LATE_BASE` + 100 et au-dela) : la rangee libre sous les etoffes
    /// des bannieres, au bas de la quatrieme page (sous 4096, comme les icones que l'experience Roblox lit).
    pub const ITEM_LATE7: Tile = PAGE4 + 960;
    /// L'archeologie, au bas de la sixieme page (sous les modeles de creatures) : le sable a fouiller a ses quatre
    /// usures, puis le gravier.
    pub const HORI: Tile = PAGE5 + 1024 + 28 * 32;
    /// La jarre haniwa : son flanc nu, son dessus, son dessous ; puis ses vingt-trois flancs ornes, un par tesson.
    pub const HANIWA: Tile = HORI + 8;
    pub const HANIWA_FACES: Tile = HANIWA + 3;
    /// L'icone de la jarre, apres celles des tessons.
    pub const HANIWA_ICON: Tile = ITEM_LATE7 + 24;
    /// Le kagami-mochi : son flanc, son dessus, sa coupe, son dessous (apres les flancs ornes de la jarre) ; son
    /// icone, apres celle de la jarre.
    pub const KAGAMI: Tile = HANIWA_FACES + 23;
    pub const KAGAMI_ICON: Tile = HANIWA_ICON + 1;
    /// L'icone du yoroi-kake (`items::LATE_BASE` + 124, dont la place ordinaire est celle de la jarre).
    pub const YOROI_KAKE_ICON: Tile = ITEM_LATE7 + 26;
    /// Les dix-huit gabarits maki-e (`makie`) : la rangee libre de la troisieme page, entre les cases d'objets et les
    /// modeles de creatures qui les suivent (2528 a 2545).
    pub const MAKIE_ICON: Tile = PAGE3 + 15 * 32;
    /// Les icones du kekkai et de l'akari (et leurs reperes), a la suite.
    pub const KEKKAI_ICON: Tile = MAKIE_ICON + 18;
    pub const AKARI_ICON: Tile = MAKIE_ICON + 19;
    /// L'ema d'invocation : sa plaque et ses motifs, que le client teinte aux couleurs de chaque creature.
    pub const EMA_ICON: Tile = MAKIE_ICON + 20;
    pub const EMA_SPOTS: Tile = MAKIE_ICON + 21;
    /// Le hinagata, une face par mode (Garder, Charger, Coin, Donnee) ; le kuhaku.
    pub const HINAGATA: Tile = MAKIE_ICON + 22;
    pub const KUHAKU_ICON: Tile = MAKIE_ICON + 26;
    /// Le kumiki : son devant (le tenon), ses flancs, son dos.
    pub const KUMIKI: Tile = MAKIE_ICON + 27;
    /// Le kensa, une face par mode (Depart, Note, Echec, Reussite) ; le shiken, une par etat (pret, en cours, reussi,
    /// echoue) : au bas de la sixieme page, juste avant l'archeologie.
    pub const KENSA: Tile = PAGE5 + 1024 + 26 * 32 + 12;
    pub const SHIKEN: Tile = KENSA + 4;
    /// La glace tassee, la glace bleue (voir `crate::kori`).
    pub const ASSHUKU: Tile = KENSA + 8;
    pub const AOGORI: Tile = KENSA + 9;
    /// La neige poudreuse, et l'image de son seau.
    pub const KONAYUKI: Tile = KENSA + 10;
    pub const KONAYUKI_BUCKET_ICON: Tile = KENSA + 11;
    /// Le maizōkin, dans la pierre et dans l'ardoise : la rangee libre sous les cases d'objets de la sixieme page,
    /// juste au-dessus de l'archeologie (`HORI`).
    pub const MAIZOKIN: Tile = PAGE5 + 1024 + 27 * 32;
    /// Les blocs de Yomi (`crate::yomi`), dans la place libre de la troisieme page (rangee 22, colonnes 8 a 31) : la
    /// mousse asagi (dessus), les flancs des deux mousses, la terre des ames, le chōchin-take, les pousses, le
    /// minerai de sekiei ; l'icone de l'eclat de sekiei.
    pub const YOMI0: Tile = PAGE3 + 712;
    /// Les tuiles des deux tiges de Yomi (`woods::tile_of`), seize chacune (rangee 23) : leurs places de feuillage, de
    /// pousse, de mosaique et de feuillages de plus portent leurs blocs de reishi (les chapeaux), leurs champignons, leurs racines,
    /// le bout et le corps de leurs lianes.
    pub const YOMI_WOOD: Tile = PAGE3 + 736;
    pub const SLATE_MAIZOKIN: Tile = MAIZOKIN + 1;
    /// Le daiza du Chika-jingū : son flanc, son dessus vide, son dessus a l'oeil, son dessous.
    pub const DAIZA: Tile = MAIZOKIN + 2;
    /// L'ardoise scellee de la Cite de Kurayami : son dessus (et dessous), son flanc.
    pub const FUIN: Tile = MAIZOKIN + 6;
    /// L'autel des épreuves : ses flancs (en attente, en eveil, maudit, endormi), son dessus ; le coffre scellé : sa face
    /// (fermee, ouverte, maudite fermee, maudite ouverte), ses flancs (ordinaire, maudit), son dessus ; le cœur de fer.
    pub const SHIREN: Tile = MAIZOKIN + 8;
    pub const HOKO: Tile = MAIZOKIN + 13;
    pub const KAKU: Tile = MAIZOKIN + 20;
    /// Les icones de la clé du dōjō et de la clé maudite, apres celle de l'Œil de Ryūjin.
    pub const KAGI_ICON: Tile = ITEM_LATE7 + 28;
    /// L'icone de la hotaru-ya, dans une tuile restee libre de la troisieme page (rangee 9, colonne 8).
    pub const HOTARU_YA_ICON: Tile = PAGE3 + 296;
    /// G7 : l'ayashii-jiru, la nafuda et les dix-sept bourses kinchaku (rangee 10, colonnes 0 a 18).
    pub const G7_ICONS: Tile = PAGE3 + 320;
    /// G7 : le dōdan rouge, le dessus et le flanc du chemin de terre battue, les bouts des trois gama-tōrō, puis
    /// leurs flancs (rangee 10, colonnes 28 a 36).
    pub const G7_TILES: Tile = PAGE3 + 348;
    /// G7 : les icones des seize zabuton (rangee 11, colonnes 5 a 20).
    pub const ZABUTON_ICONS: Tile = PAGE3 + 357;
    /// G8 : le bout du basalte, la face et le dos du coeur de l'himawari, puis les icones du mouton cru et cuit et du
    /// charbon de bois (rangee 11, colonnes 37 a 42).
    pub const G8_TILES: Tile = PAGE3 + 373;
    /// G9 : l'oeuf bleu et l'oeuf brun.
    pub const G9_ICONS: Tile = PAGE3 + 379;
    /// G10 : le hoshi-momen, ses flancs, ses dessus et son visage a chaque degre (sixieme page, rangee 29, colonnes
    /// 6 a 17), puis l'icone du furoshiki (colonne 18).
    pub const G10_TILES: Tile = PAGE5 + 1024 + 29 * 32 + 6;
    pub const FUROSHIKI_ICON: Tile = G10_TILES + 12;
    /// G17 : les blocs de commande (quatre faces par mode), le shirabe-bō et le meirei-guruma, au bout des deux
    /// dernieres rangees de la sixieme page (colonnes 24 a 31, a droite des cases d'objets) : voir `g17`.
    pub const G17_TILES: Tile = PAGE5 + 1024 + 30 * 32 + 24;
    /// La tuile G17 numero `k` : huit sur la rangee 30, les suivantes sur la rangee 31.
    pub const fn g17(k: Tile) -> Tile {
        if k < 8 {
            G17_TILES + k
        } else {
            G17_TILES + 24 + k
        }
    }
    /// Les blocs des âmes : la lanterne d'onibi, le tsuri-dōrō d'onibi, l'obsidienne en larmes (rangee 9, colonnes
    /// 9 a 11) ; l'irori d'onibi allume, le flanc du tōrō de rappel, son dessus a chaque charge et son dessous
    /// (rangee 9, colonnes 16 a 23).
    pub const TAMASHII0: Tile = PAGE3 + 297;
    pub const TAMASHII1: Tile = PAGE3 + 304;
    /// L'icone de l'Œil de Ryūjin, apres celle du yoroi-kake.
    pub const RYUJIN_ME_ICON: Tile = ITEM_LATE7 + 27;
    /// Une goutte de la barre de soif, au bout de la meme rangee.
    pub const GOUTTE: Tile = ITEM_LATE7 + 31;
    pub const DESIGNS: Tile = PAGE4 + 704;
    pub const DESIGN_SLOTS: usize = 128;
    /// Phases de la lune (eclairees a droite) ; la pleine lune est MOON.
    pub const MOON_GIBBOUS: Tile = 1022;
    pub const MOON_QUARTER: Tile = 1023;
    pub const MOON_CRESCENT: Tile = 167;
    /// Objets des autres mondes : ITEM_REALM + (id - 372).
    pub const ITEM_REALM: Tile = 436;
    /// Pieces d'armure : trois rangees de huit tuiles, a droite des modeles de creatures.
    pub const ITEM_ARMOR: [Tile; 3] = [440, 472, 504];
    /// Barre d'armure de l'interface : plastron plein, plastron vide.
    pub const ARMOR: Tile = 1009;
    pub const ARMOR_EMPTY: Tile = 1010;

    /// Les tuiles par leur nom, pour les packs de ressources (`textures/blocs/<nom>.png`) : le nom de la constante,
    /// en minuscules. Toute constante de ce module doit y etre (l'essai `noms_des_tuiles` y veille).
    pub const NAMES: &[(&str, Tile)] = &[
        ("grass_top", GRASS_TOP),
        ("grass_side", GRASS_SIDE),
        ("dirt", DIRT),
        ("stone", STONE),
        ("cobble", COBBLE),
        ("sand", SAND),
        ("gravel", GRAVEL),
        ("log_side", LOG_SIDE),
        ("log_top", LOG_TOP),
        ("leaves", LEAVES),
        ("planks", PLANKS),
        ("bedrock", BEDROCK),
        ("water", WATER),
        ("lava", LAVA),
        ("coal_ore", COAL_ORE),
        ("iron_ore", IRON_ORE),
        ("gold_ore", GOLD_ORE),
        ("diamond_ore", DIAMOND_ORE),
        ("volt_ore", VOLT_ORE),
        ("glass", GLASS),
        ("snow", SNOW),
        ("ice", ICE),
        ("craft_top", CRAFT_TOP),
        ("craft_side", CRAFT_SIDE),
        ("furnace_front", FURNACE_FRONT),
        ("furnace_side", FURNACE_SIDE),
        ("furnace_on", FURNACE_ON),
        ("chest", CHEST),
        ("obsidian", OBSIDIAN),
        ("farmland", FARMLAND),
        ("wheat0", WHEAT0),
        ("carrot0", CARROT0),
        ("sapling", SAPLING),
        ("torch", TORCH),
        ("wire", WIRE),
        ("lever", LEVER),
        ("sigtorch_on", SIGTORCH_ON),
        ("sigtorch_off", SIGTORCH_OFF),
        ("lamp_off", LAMP_OFF),
        ("lamp_on", LAMP_ON),
        ("explosive", EXPLOSIVE),
        ("bed", BED),
        ("wool", WOOL),
        ("abyss_rock", ABYSS_ROCK),
        ("ember", EMBER),
        ("abyss_portal", ABYSS_PORTAL),
        ("zenith_stone", ZENITH_STONE),
        ("zenith_portal", ZENITH_PORTAL),
        ("brick", BRICK),
        ("tallgrass", TALLGRASS),
        ("flower", FLOWER),
        ("cactus", CACTUS),
        ("iron_block", IRON_BLOCK),
        ("door", DOOR),
        ("white", WHITE),
        ("snow_side", SNOW_SIDE),
        ("item_tools", ITEM_TOOLS),
        ("item_misc", ITEM_MISC),
        ("heart", HEART),
        ("heart_empty", HEART_EMPTY),
        ("food", FOOD),
        ("food_empty", FOOD_EMPTY),
        ("goutte", GOUTTE),
        ("bubble", BUBBLE),
        ("sun", SUN),
        ("moon", MOON),
        ("crack0", CRACK0),
        ("circle", CIRCLE),
        ("puff", PUFF),
        ("seigaiha", SEIGAIHA),
        ("wire_dot", WIRE_DOT),
        ("wire_arm", WIRE_ARM),
        ("wire_v", WIRE_V),
        ("repeater0", REPEATER0),
        ("comparator0", COMPARATOR0),
        ("button", BUTTON),
        ("plate", PLATE),
        ("piston_face", PISTON_FACE),
        ("sticky_face", STICKY_FACE),
        ("piston_side", PISTON_SIDE),
        ("piston_back", PISTON_BACK),
        ("piston_open", PISTON_OPEN),
        ("piston_arm", PISTON_ARM),
        ("observer_front", OBSERVER_FRONT),
        ("observer_side", OBSERVER_SIDE),
        ("observer_back", OBSERVER_BACK),
        ("observer_back_on", OBSERVER_BACK_ON),
        ("volt_block", VOLT_BLOCK),
        ("sundial_top", SUNDIAL_TOP),
        ("sundial_side", SUNDIAL_SIDE),
        ("dropper_front", DROPPER_FRONT),
        ("lever_on", LEVER_ON),
        ("sundial_night", SUNDIAL_NIGHT),
        ("dropper_side", DROPPER_SIDE),
        ("slab_side", SLAB_SIDE),
        ("hopper_top", HOPPER_TOP),
        ("hopper_side", HOPPER_SIDE),
        ("note", NOTE),
        ("rail", RAIL),
        ("rail_curve", RAIL_CURVE),
        ("powered_rail", POWERED_RAIL),
        ("powered_rail_on", POWERED_RAIL_ON),
        ("detector_rail", DETECTOR_RAIL),
        ("detector_rail_on", DETECTOR_RAIL_ON),
        ("rope", ROPE),
        ("hook", HOOK),
        ("target", TARGET),
        ("note_top", NOTE_TOP),
        ("item_more", ITEM_MORE),
        ("soy0", SOY0),
        ("tea0", TEA0),
        ("stem0", STEM0),
        ("kabocha_side", KABOCHA_SIDE),
        ("kabocha_top", KABOCHA_TOP),
        ("bamboo", BAMBOO),
        ("compost_side", COMPOST_SIDE),
        ("compost_top", COMPOST_TOP),
        ("compost_full", COMPOST_FULL),
        ("smoker_front", SMOKER_FRONT),
        ("smoker_on", SMOKER_ON),
        ("smoker_side", SMOKER_SIDE),
        ("irori_top", IRORI_TOP),
        ("irori_on", IRORI_ON),
        ("irori_side", IRORI_SIDE),
        ("slate", SLATE),
        ("basalt", BASALT),
        ("cobweb", COBWEB),
        ("cedar_leaves", CEDAR_LEAVES),
        ("maple_leaves", MAPLE_LEAVES),
        ("moss", MOSS),
        ("glow_moss", GLOW_MOSS),
        ("stalactite", STALACTITE),
        ("stalagmite", STALAGMITE),
        ("crystal", CRYSTAL),
        ("lotus", LOTUS),
        ("spawner", SPAWNER),
        ("slate_ore0", SLATE_ORE0),
        ("crimson_moss", CRIMSON_MOSS),
        ("soul_sand", SOUL_SAND),
        ("onibi", ONIBI),
        ("bone_block", BONE_BLOCK),
        ("satetsu", SATETSU),
        ("abyss_gold", ABYSS_GOLD),
        ("wisteria", WISTERIA),
        ("veil", VEIL),
        ("gateway", GATEWAY),
        ("vermilion", VERMILION),
        ("enchant_top", ENCHANT_TOP),
        ("enchant_side", ENCHANT_SIDE),
        ("bookshelf", BOOKSHELF),
        ("anvil", ANVIL),
        ("palisade", PALISADE),
        ("ladder", LADDER),
        ("tatami", TATAMI),
        ("heart_poison", HEART_POISON),
        ("heart_wither", HEART_WITHER),
        ("heart_gold", HEART_GOLD),
        ("fire", FIRE),
        ("toishi", TOISHI),
        ("toishi_top", TOISHI_TOP),
        ("anvil_chipped", ANVIL_CHIPPED),
        ("anvil_damaged", ANVIL_DAMAGED),
        ("item_alchemy", ITEM_ALCHEMY),
        ("yakuen", YAKUEN),
        ("yakuen_top", YAKUEN_TOP),
        ("reishi0", REISHI0),
        ("mochi_block", MOCHI_BLOCK),
        ("mizuame_block", MIZUAME_BLOCK),
        ("light_plate", LIGHT_PLATE),
        ("trapped_chest", TRAPPED_CHEST),
        ("iron_door", IRON_DOOR),
        ("volt_ore_lit", VOLT_ORE_LIT),
        ("volt_ore_lit_slate", VOLT_ORE_LIT_SLATE),
        ("satokibi", SATOKIBI),
        ("shiitake", SHIITAKE),
        ("benitengu", BENITENGU),
        ("cactus_flower", CACTUS_FLOWER),
        ("farmland_wet", FARMLAND_WET),
        ("kama_side", KAMA_SIDE),
        ("kama_top", KAMA_TOP),
        ("kombu", KOMBU),
        ("nori_block_side", NORI_BLOCK_SIDE),
        ("nori_block_top", NORI_BLOCK_TOP),
        ("page3", PAGE3),
        ("item_extra", ITEM_EXTRA),
        ("nest_front", NEST_FRONT),
        ("nest_front_honey", NEST_FRONT_HONEY),
        ("nest_side", NEST_SIDE),
        ("nest_top", NEST_TOP),
        ("hive_front", HIVE_FRONT),
        ("hive_front_honey", HIVE_FRONT_HONEY),
        ("hive_side", HIVE_SIDE),
        ("hive_top", HIVE_TOP),
        ("wax_block", WAX_BLOCK),
        ("dispenser_front", DISPENSER_FRONT),
        ("artisan_front", ARTISAN_FRONT),
        ("artisan_side", ARTISAN_SIDE),
        ("artisan_top", ARTISAN_TOP),
        ("activator_rail", ACTIVATOR_RAIL),
        ("activator_rail_on", ACTIVATOR_RAIL_ON),
        ("wara_side", WARA_SIDE),
        ("wara_top", WARA_TOP),
        ("copper_ore", COPPER_ORE),
        ("slate_copper_ore", SLATE_COPPER_ORE),
        ("raw_iron_block", RAW_IRON_BLOCK),
        ("raw_gold_block", RAW_GOLD_BLOCK),
        ("raw_copper_block", RAW_COPPER_BLOCK),
        ("gold_block", GOLD_BLOCK),
        ("diamond_block", DIAMOND_BLOCK),
        ("coal_block", COAL_BLOCK),
        ("copper0", COPPER0),
        ("copper1", COPPER1),
        ("iron_bars", IRON_BARS),
        ("iron_chain", IRON_CHAIN),
        ("iron_chain_side", IRON_CHAIN_SIDE),
        ("lantern", LANTERN),
        ("copper_torch", COPPER_TORCH),
        ("door_top", DOOR_TOP),
        ("iron_door_top", IRON_DOOR_TOP),
        ("copper_door0", COPPER_DOOR0),
        ("trapdoor", TRAPDOOR),
        ("iron_trapdoor", IRON_TRAPDOOR),
        ("door_icons", DOOR_ICONS),
        ("copper_chest0", COPPER_CHEST0),
        ("kabocha_face", KABOCHA_FACE),
        ("kabocha_lit", KABOCHA_LIT),
        ("page4", PAGE4),
        ("page5", PAGE5),
        ("dyed_wool", DYED_WOOL),
        ("flowers", FLOWERS),
        ("tall_flowers", TALL_FLOWERS),
        ("petals", PETALS),
        ("ochiba", OCHIBA),
        ("ochiba4", OCHIBA4),
        ("gunjo_ore", GUNJO_ORE),
        ("slate_gunjo_ore", SLATE_GUNJO_ORE),
        ("gunjo_block", GUNJO_BLOCK),
        ("nendo", NENDO),
        ("suyaki", SUYAKI),
        ("dyed_glass", DYED_GLASS),
        ("raku", RAKU),
        ("arita", ARITA),
        ("shikkui_powder", SHIKKUI_POWDER),
        ("shikkui", SHIKKUI),
        ("futon_quilt", FUTON_QUILT),
        ("futon_mattress", FUTON_MATTRESS),
        ("futon_pillow", FUTON_PILLOW),
        ("goza", GOZA),
        ("goza_pillow", GOZA_PILLOW),
        ("candle_wick", CANDLE_WICK),
        ("candle_flame", CANDLE_FLAME),
        ("goza_icon", GOZA_ICON),
        ("rosoku_icon", ROSOKU_ICON),
        ("rosoku", ROSOKU),
        ("futon_pillow_end", FUTON_PILLOW_END),
        ("goza_pillow_end", GOZA_PILLOW_END),
        ("loom_top", LOOM_TOP),
        ("loom_side", LOOM_SIDE),
        ("loom_front", LOOM_FRONT),
        ("banner_pole", BANNER_POLE),
        ("futon_icons", FUTON_ICONS),
        ("candles", CANDLES),
        ("candle_icons", CANDLE_ICONS),
        ("banner_icons", BANNER_ICONS),
        ("wood0", WOOD0),
        ("item_fune_woods", ITEM_FUNE_WOODS),
        ("sign_icons", SIGN_ICONS),
        ("item_late", ITEM_LATE),
        ("take0", TAKE0),
        ("flora0", FLORA0),
        ("flora1", FLORA1),
        ("flora2", FLORA2),
        ("ishi0", ISHI0),
        ("ryu_tama", RYU_TAMA),
        ("jubako", JUBAKO),
        ("dokuro", DOKURO),
        ("toro", TORO),
        ("sasayaki", SASAYAKI),
        ("shinbitsu", SHINBITSU),
        ("celeste_briques", CELESTE_BRIQUES),
        ("jade", JADE),
        ("jade_pilier", JADE_PILIER),
        ("shakujo", SHAKUJO),
        ("glycine", GLYCINE),
        ("jishaku", JISHAKU),
        ("ezudai", EZUDAI),
        ("sango", SANGO),
        ("ryugu_toro", RYUGU_TORO),
        ("kaimen", KAIMEN),
        ("kanju", KANJU),
        ("umihotaru", UMIHOTARU),
        ("ardent", ARDENT),
        ("shonyu", SHONYU),
        ("suisho_block", SUISHO_BLOCK),
        ("budding", BUDDING),
        ("suisho_crystal", SUISHO_CRYSTAL),
        ("kage_shoji", KAGE_SHOJI),
        ("bud_icons", BUD_ICONS),
        ("suji", SUJI),
        ("funki", FUNKI),
        ("toge_icon", TOGE_ICON),
        ("hachi", HACHI),
        ("ashiba", ASHIBA),
        ("heads", HEADS),
        ("kura0", KURA0),
        ("item_late2", ITEM_LATE2),
        ("amamo", AMAMO),
        ("umigame_egg", UMIGAME_EGG),
        ("gama_tamago", GAMA_TAMAGO),
        ("baku_tamago", BAKU_TAMAGO),
        ("item_late3", ITEM_LATE3),
        ("bonsho", BONSHO),
        ("item_late4", ITEM_LATE4),
        ("item_late5", ITEM_LATE5),
        ("decor0", DECOR0),
        ("tokonoma", TOKONOMA),
        ("kakejiku", KAKEJIKU),
        ("paintings", PAINTINGS),
        ("paintings2", PAINTINGS2),
        ("item_late6", ITEM_LATE6),
        ("chikuonki", CHIKUONKI),
        ("onpu", ONPU),
        ("item_late7", ITEM_LATE7),
        ("hori", HORI),
        ("haniwa", HANIWA),
        ("haniwa_faces", HANIWA_FACES),
        ("haniwa_icon", HANIWA_ICON),
        ("kagami", KAGAMI),
        ("kagami_icon", KAGAMI_ICON),
        ("yoroi_kake_icon", YOROI_KAKE_ICON),
        ("makie_icon", MAKIE_ICON),
        ("kekkai_icon", KEKKAI_ICON),
        ("akari_icon", AKARI_ICON),
        ("ema_icon", EMA_ICON),
        ("ema_spots", EMA_SPOTS),
        ("hinagata", HINAGATA),
        ("kuhaku_icon", KUHAKU_ICON),
        ("kumiki", KUMIKI),
        ("kensa", KENSA),
        ("shiken", SHIKEN),
        ("asshuku", ASSHUKU),
        ("aogori", AOGORI),
        ("konayuki", KONAYUKI),
        ("konayuki_bucket_icon", KONAYUKI_BUCKET_ICON),
        ("maizokin", MAIZOKIN),
        ("yomi0", YOMI0),
        ("yomi_wood", YOMI_WOOD),
        ("slate_maizokin", SLATE_MAIZOKIN),
        ("daiza", DAIZA),
        ("fuin", FUIN),
        ("shiren", SHIREN),
        ("hoko", HOKO),
        ("kaku", KAKU),
        ("kagi_icon", KAGI_ICON),
        ("hotaru_ya_icon", HOTARU_YA_ICON),
        ("g7_icons", G7_ICONS),
        ("g7_tiles", G7_TILES),
        ("zabuton_icons", ZABUTON_ICONS),
        ("g8_tiles", G8_TILES),
        ("g9_icons", G9_ICONS),
        ("g10_tiles", G10_TILES),
        ("furoshiki_icon", FUROSHIKI_ICON),
        ("g17_tiles", G17_TILES),
        ("tamashii0", TAMASHII0),
        ("tamashii1", TAMASHII1),
        ("ryujin_me_icon", RYUJIN_ME_ICON),
        ("designs", DESIGNS),
        ("moon_gibbous", MOON_GIBBOUS),
        ("moon_quarter", MOON_QUARTER),
        ("moon_crescent", MOON_CRESCENT),
        ("item_realm", ITEM_REALM),
        ("armor", ARMOR),
        ("armor_empty", ARMOR_EMPTY),
    ];

    /// La tuile d'un nom de `NAMES`.
    pub fn by_name(name: &str) -> Option<Tile> {
        NAMES.iter().find(|(n, _)| *n == name).map(|(_, t)| *t)
    }

    #[cfg(test)]
    mod tests {
        #[test]
        fn noms_des_tuiles() {
            // Chaque constante du module a son nom dans la liste, une seule fois.
            // Sous Windows, git peut rendre le fichier avec des fins de ligne CRLF.
            let source = include_str!("blocks.rs").replace("\r\n", "\n");
            let start = source.find("pub mod t {").unwrap();
            let body = &source[start..start + source[start..].find("\n}\n").unwrap()];
            let consts: Vec<String> = body.lines().filter_map(|l| l.trim().strip_prefix("pub const ")?.split_once(": Tile =").map(|(n, _)| n.to_lowercase())).collect();
            assert_eq!(consts.len(), super::NAMES.len());
            for c in &consts {
                assert!(super::NAMES.iter().filter(|(n, _)| n == c).count() == 1, "{c} manque dans NAMES");
            }
            assert_eq!(super::by_name("grass_top"), Some(super::GRASS_TOP));
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    None,
    Cube,
    Cross,
    Flat,
    Fluid,
    /// Petit volume pose ou accroche, qu'on traverse : relais, balance, sceau, dalle.
    Thin,
    /// Demi-bloc : en bas, en haut, ou les deux moities (alors un cube plein).
    Slab,
    /// Marche : un demi-bloc et un quart de bloc par-dessus, du cote haut.
    Stairs,
    /// Cloture (le kakine de bois, la palissade de bambou) : un poteau et des traverses vers ses voisines ; haute
    /// d'un bloc et demi pour qui s'y heurte.
    Fence,
    /// Cloison mince (shoji, vitre), reliee a ses voisines.
    Pane,
    /// Echelle accrochee a un mur : on la traverse, on y grimpe.
    Ladder,
    /// Natte posee au sol, epaisse d'un seizieme de bloc.
    Mat,
    /// Petit modele en volume, qui arrete les corps : chaine, tsuri-doro, hiraishin (voir `copper::model_boxes`).
    Model,
    /// Porte : deux cases de haut, un panneau de trois seiziemes qui pivote sur sa charniere.
    Door,
    /// Trappe : un panneau de trois seiziemes, couche en bas ou en haut de sa case, dresse quand elle s'ouvre.
    Trapdoor,
    /// Futon ou natte goza : une moitie d'un couchage de deux cases, bas (neuf seiziemes, quatre pour la natte).
    Bed,
    /// Bougies : une a quatre petites colonnes de cire.
    Candle,
    /// Banniere nobori : une hampe et son etoffe, ou l'etoffe seule pendue a un mur ; on la traverse.
    Banner,
    /// Kido (le portillon) : deux battants entre deux montants, en travers de son sens ; ferme, il arrete les corps
    /// sur un bloc et demi comme une cloture, ouvert il laisse passer.
    Gate,
    /// Panneau : le kanban sur son pied ou plaque a un mur, l'ema pendu a ses chaines ou a sa potence. Dessine a
    /// chaque image avec son texte, comme la banniere ; on le traverse (sauf la potence).
    Sign,
    /// Tana (l'etagere) : un dos, deux planches et, sans lien, deux cloisons ; les objets poses sur ses trois places
    /// se dessinent a chaque image (voir `tana`).
    Shelf,
    /// Tige de bambou : une colonne fine ou epaisse et, vers le sommet, ses feuilles en croix (BambooStalkBlock) ;
    /// elle arrete les corps sur trois seiziemes de large.
    Bamboo,
    /// Liane tsuta : un plan mince contre chaque face qu'elle couvre (voir `tsuta`) ; on la traverse, on y grimpe.
    Vine,
    /// Buisson satsuki (AzaleaBlock) : un pave de feuilles sur la moitie haute, sur deux plans de tiges en croix ;
    /// il arrete les corps (le pave, et une tige de quatre seiziemes).
    Bush,
    /// Akita-buki (BigDripleafBlock) : sa tige derriere, et, pour la feuille, un plan qui penche et bascule (voir
    /// `fuki`) ; la feuille arrete les corps tant qu'elle n'a pas bascule, la tige seule les laisse passer.
    Leaf,
    /// Cabosse de kakao (CocoaBlock) : un pave qui grossit avec l'age, contre le flanc d'un tronc, et sa queue.
    Pod,
    /// Tapis de haigoke (MossyCarpetBlock) : un tapis (celui du bas) et des pans contre les murs qu'il touche.
    MossyMat,
    /// Muret (WallBlock) : un poteau et, vers ses voisins, des murs plus bas et plus minces (voir `ishi`) ; haut d'un
    /// bloc et demi pour qui s'y heurte.
    Wall,
}

/// La forme, le plein opaque et l'opacite de chaque bloc du jeu, lus une fois : ces trois fonctions sont de grands
/// `match` gardes par d'autres fonctions, appelees des dizaines de fois par bloc a chaque maillage et a chaque pas
/// de la lumiere. Les blocs des mods, qui vont et viennent, sont lus a chaque fois.
struct Fast {
    shape: Box<[Shape]>,
    /// Le plein opaque (bit 7), `MAY_EMIT` (bit 4) et l'opacite (4 bits bas).
    flags: Box<[u8]>,
}

/// Dans `light_table` : le bloc peut emettre de la lumiere (pour au moins une de ses metadonnees).
pub const MAY_EMIT: u8 = 16;

/// n° 88 de l'audit Horizon : l'opacite (4 bits bas) et `MAY_EMIT` des blocs du jeu, pour les boucles de la lumiere
/// qui en lisent des centaines de milliers ; les blocs au-dela de la table et ceux des mods se lisent par `opacity`
/// et `emit`.
pub fn light_table() -> Option<&'static [u8]> {
    fast(AIR).map(|(f, _)| &f.flags[..HIGH_END as usize])
}

static FAST: std::sync::OnceLock<Fast> = std::sync::OnceLock::new();
static FAST_BUILDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// La table, si elle est prete ; le premier appel la construit (les appels faits pendant ce temps, du meme fil ou
/// d'un autre, lisent les fonctions telles quelles).
fn fast(b: B) -> Option<(&'static Fast, usize)> {
    let k = if b < HIGH_END {
        if crate::mods::is_mod_block(b) {
            return None;
        }
        b as usize
    } else {
        // Les blocs des pays suivent ceux du jeu d'origine.
        HIGH_END as usize + crate::apport::place(b)?
    };
    if let Some(f) = FAST.get() {
        return Some((f, k));
    }
    if FAST_BUILDING.swap(true, std::sync::atomic::Ordering::AcqRel) {
        return None;
    }
    let (mut shape, mut flags) = (Vec::new(), Vec::new());
    for id in (0..HIGH_END).chain(crate::apport::places()) {
        if crate::mods::is_mod_block(id) {
            shape.push(Shape::None);
            flags.push(0);
            continue;
        }
        shape.push(shape_slow(id));
        let glows = (0..=255u8).any(|m| emit(id, m) > 0);
        flags.push((opaque_slow(id) as u8) << 7 | (glows as u8) << 4 | opacity_slow(id));
    }
    let _ = FAST.set(Fast { shape: shape.into(), flags: flags.into() });
    FAST.get().map(|f| (f, k))
}

pub fn shape(b: B) -> Shape {
    match fast(b) {
        Some((f, k)) => f.shape[k],
        None => shape_slow(b),
    }
}

fn shape_slow(b: B) -> Shape {
    if crate::mods::is_mod_block(b) {
        return if crate::mods::with(b, |d| d.shape) == Some(1) { Shape::Cross } else { Shape::Cube };
    }
    if let Some(s) = crate::apport::forme(b) {
        return s;
    }
    match b {
        AIR => Shape::None,
        WATER | LAVA => Shape::Fluid,
        SAPLING | WHEAT | CARROT | TORCH | COPPER_TORCH | LEVER | SIGTORCH | TALLGRASS | FLOWER | SOY | KABU | KOKEMOMO | KAGARI_NAE | UTSUBO_NAE | TEA | STEM | SUIKA_STEM | TAKENOKO | COBWEB | ONIBI | FIRE | REISHI | SATOKIBI | SHIITAKE | BENITENGU | CACTUS_FLOWER | KOMBU | AMAMO | HOZUKI | HOZUKI_PLANT | crate::tamashii::TORCH | crate::tsuika::DODAN => Shape::Cross,
        b if crate::sango::is(b) && b >= crate::sango::START + 10 => Shape::Cross,
        WARABI | KAYA | ZENMAI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO | HIGENE | FUKI | HAIGOKE_TARE | HIRUGI_TSURI => Shape::Cross,
        _ if crate::yomi::is_floor_plant(b) || crate::yomi::is_vine(b) => Shape::Cross,
        _ if crate::flowers::index(b).is_some() || crate::flowers::tall(b) => Shape::Cross,
        BAMBOO => Shape::Bamboo,
        TSUTA | HOTARU | URUSHI_KAI | crate::goke::SUJI => Shape::Vine,
        SATSUKI | SATSUKI_HANA => Shape::Bush,
        AKITABUKI | AKITABUKI_E => Shape::Leaf,
        KAKAO | SARU | ISHIKIRI | KENDAI | UMIGAME_TAMAGO | BAKU_TAMAGO | BONSHO | crate::toro::TORO | crate::sasayaki::MIMI | crate::sasayaki::MIMI_CHOSEI | crate::sasayaki::SAKEBI | crate::hachi::HACHI | crate::ashiba::ASHIBA | crate::tokonoma::TOKONOMA | crate::tokonoma::HOTARU | crate::kakejiku::KAKEJIKU | crate::haniwa::HANIWA | crate::kagami::KAGAMI | crate::kagami::KAGAMI_ROSOKU | crate::kekkai::KEKKAI | crate::kekkai::AKARI | crate::hinagata::KUHAKU | crate::momen::HOSHI_MOMEN | FURNACE | SMOKER => Shape::Pod,
        HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE => Shape::MossyMat,
        // Les essences de bois : la pousse en croix, la menuiserie selon sa forme.
        _ if crate::woods::of(b).is_some() && b >= crate::woods::START => match crate::woods::form(b) {
            Some(crate::woods::SAPLING) => Shape::Cross,
            Some(crate::woods::SLAB | crate::woods::MOSAIC_SLAB) => Shape::Slab,
            Some(crate::woods::STAIRS | crate::woods::MOSAIC_STAIRS) => Shape::Stairs,
            Some(crate::woods::FENCE) => Shape::Fence,
            Some(crate::woods::GATE) => Shape::Gate,
            Some(crate::woods::DOOR) => Shape::Door,
            Some(crate::woods::TRAPDOOR) => Shape::Trapdoor,
            Some(crate::woods::PLATE | crate::woods::BUTTON) => Shape::Thin,
            Some(crate::woods::SIGN | crate::woods::WALL_SIGN | crate::woods::EMA | crate::woods::WALL_EMA) => Shape::Sign,
            Some(crate::woods::SHELF) => Shape::Shelf,
            _ => Shape::Cube,
        },
        crate::flowers::HANABIRA | crate::flowers::NOBANA | OCHIBA => Shape::Flat,
        crate::flowers::KUSUDAMA => Shape::Cross,
        WIRE | RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL | TRIPWIRE | LOTUS | GAMA_TAMAGO => Shape::Flat,
        REPEATER | COMPARATOR | BUTTON | PLATE | HOOK | WOOD_BUTTON | STONE_PLATE | LIGHT_PLATE | HEAVY_PLATE | crate::tsuika::SUMI_BUTTON | crate::tsuika::SUMI_PLATE => Shape::Thin,
        PLANK_SLAB..=VERMILION_SLAB => Shape::Slab,
        crate::kaseki::KASEKI_ITA => Shape::Slab,
        PLANK_STAIRS..=VERMILION_STAIRS => Shape::Stairs,
        CUT_COPPER_SLAB..CUT_COPPER_STAIRS => Shape::Slab,
        CUT_COPPER_STAIRS..COPPER_BULB => Shape::Stairs,
        PALISADE | KURO_FENCE => Shape::Fence,
        SHOJI | IRON_BARS => Shape::Pane,
        _ if crate::dyes::pane_color(b).is_some() => Shape::Pane,
        _ if crate::dyes::carpet_color(b).is_some() => Shape::Mat,
        _ if crate::dyes::of(b).is_some_and(|(f, _)| f == crate::dyes::CONCRETE_SLAB_FORM || f == crate::dyes::WOOL_SLAB_FORM) => Shape::Slab,
        _ if crate::dyes::of(b).is_some_and(|(f, _)| f == crate::dyes::CONCRETE_STAIRS_FORM || f == crate::dyes::WOOL_STAIRS_FORM) => Shape::Stairs,
        // Les familles de pierre : demi-blocs, marches, murets.
        _ if crate::ishi::form(b) == Some(crate::ishi::SLAB) => Shape::Slab,
        _ if crate::ishi::form(b) == Some(crate::ishi::STAIRS) => Shape::Stairs,
        _ if crate::ishi::form(b) == Some(crate::ishi::WALL) => Shape::Wall,
        DOOR | IRON_DOOR => Shape::Door,
        TRAPDOOR | IRON_TRAPDOOR => Shape::Trapdoor,
        _ if crate::copper::form(b) == Some(crate::copper::DOOR) => Shape::Door,
        _ if crate::copper::form(b) == Some(crate::copper::TRAPDOOR) => Shape::Trapdoor,
        crate::tsuika::MICHI | crate::jingu::DAIZA | TOISHI => Shape::Model,
        IRON_CHAIN | LANTERN | crate::tamashii::TORO | RYU_TAMA | crate::shakujo::SHAKUJO | WISTERIA | crate::glycine::BUD | crate::kanju::KANJU | crate::shiren::KAKU | crate::umihotaru::UMIHOTARU | STALACTITE | crate::kanketsu::TOGE | CRYSTAL | crate::suisho::BUD_S | crate::suisho::BUD_M | crate::suisho::BUD_L => Shape::Model,
        _ if crate::jubako::is(b) => crate::jubako::shape(),
        _ if crate::dokuro::is(b) => Shape::Model,
        _ if crate::copper::form(b) == Some(crate::copper::BARS) => Shape::Pane,
        _ if crate::copper::form(b).is_some_and(|f| matches!(f, crate::copper::CHAIN | crate::copper::LANTERN | crate::copper::ROD | crate::copper::STATUE)) => Shape::Model,
        ROPE_LADDER => Shape::Ladder,
        TATAMI | SNOW_LAYER | MOSS_CARPET => Shape::Mat,
        _ if is_bed(b) => Shape::Bed,
        _ if is_candle(b) => Shape::Candle,
        _ if is_banner(b) => Shape::Banner,
        _ => Shape::Cube,
    }
}

/// Un sceau (le bouton) : le hanko de pierre, ou le sceau de bois de n'importe quelle essence.
pub fn is_button(b: B) -> bool {
    b == BUTTON || b == crate::tsuika::SUMI_BUTTON || crate::woods::is_button(b)
}

/// Un plancher rossignol, la dalle de pression de bois de n'importe quelle essence : tout ce qui la touche
/// l'enfonce.
pub fn is_wood_plate(b: B) -> bool {
    crate::woods::is_plate(b)
}

/// Une dalle de pression, de bois, de pierre ou de metal.
pub fn is_plate(b: B) -> bool {
    is_wood_plate(b) || matches!(b, STONE_PLATE | LIGHT_PLATE | HEAVY_PLATE | crate::tsuika::SUMI_PLATE)
}

/// Blocs qui participent aux circuits.
pub fn is_signal(b: B) -> bool {
    matches!(
        b,
        WIRE | LEVER | SIGTORCH | LAMP | DOOR | EXPLOSIVE | REPEATER | COMPARATOR | BUTTON | PLATE | PISTON | STICKY_PISTON | VOLT_BLOCK | SUNDIAL | DROPPER | HOPPER | NOTE | POWERED_RAIL | DETECTOR_RAIL | TRIPWIRE | HOOK | TARGET | SPAWNER
            | WOOD_BUTTON | STONE_PLATE | LIGHT_PLATE | HEAVY_PLATE | TRAPPED_CHEST | IRON_DOOR | KAMA | BEE_NEST | BEEHIVE | DISPENSER | ARTISAN | ACTIVATOR_RAIL | BONSHO
    ) || crate::copper::is_bulb(b)
        || crate::woods::is_shelf(b)
        || crate::copper::is_rod(b)
        || matches!(shape(b), Shape::Door | Shape::Trapdoor | Shape::Gate)
        || is_button(b)
        || is_plate(b)
        || crate::sasayaki::is_sensor(b)
        || b == crate::hinagata::HINAGATA
        || crate::meirei::is(b)
        || b == crate::kensa::KENSA
        || b == crate::shiren::SHIREN
        || b == crate::shiren::HOKO
        || crate::dokuro::is(b)
        // L'horloge de clocher ferme son contact ; l'automate a figure y repond.
        || b == crate::apport::HORLOGE_CLOCHER
        || b == crate::apport::AUTOMATE_FIGURE
        // Le vitrail des heures change de couleur avec elles : le serveur doit savoir ou il est.
        || b == crate::apport::VITRAIL_HEURES
        || matches!(b, crate::apport::PIECE | crate::apport::TRINGLERIE)
}

/// Le bloc arrete-t-il les entites ? (`m` = metadonnee, ex. porte ouverte). Demi-blocs, marches, palissades
/// et cloisons comptent : leurs volumes exacts sont dans `boxes`.
pub fn solid(b: B, m: u8) -> bool {
    match shape(b) {
        // L'ashiba se traverse (on tient sur son dessus : voir `physics`).
        Shape::Pod if b == crate::ashiba::ASHIBA => false,
        // L'akari se traverse.
        Shape::Pod if b == crate::kekkai::AKARI => false,
        // Une piece presque vide (un cable, une helice) aussi.
        Shape::Pod if b == crate::apport::PIECE => m & crate::science::FINE == 0,
        // Le kuhaku se traverse.
        Shape::Pod if b == crate::hinagata::KUHAKU => false,
        // Une base de baseball, une roue posee contre un mur : on passe.
        Shape::Pod if matches!(b, crate::apport::BASE_BASEBALL | crate::apport::ROUE_CHARIOT | crate::apport::GIROUETTE) => false,
        // La tokonoma ne retient rien.
        Shape::Pod if crate::tokonoma::is(b) || b == crate::kakejiku::KAKEJIKU => false,
        // Le voile d'un torii allume (bit 1) se traverse ; on s'enfonce dans la neige poudreuse (on ne tient sur son
        // dessus qu'avec des bottes de cuir : voir `physics`).
        Shape::Cube => !crate::portail::voile(b, m) && b != crate::kori::KONAYUKI,
        // Une seule couche de neige ne retient rien.
        Shape::Mat => b != SNOW_LAYER || m & 7 > 0,
        Shape::Slab | Shape::Stairs | Shape::Fence | Shape::Wall | Shape::Pane | Shape::Model | Shape::Door | Shape::Trapdoor | Shape::Bed | Shape::Candle | Shape::Shelf | Shape::Bamboo | Shape::Bush | Shape::Pod => true,
        Shape::MossyMat => b == HAIGOKE_SHIKI,
        // La feuille de l'akita-buki, tant qu'elle n'a pas bascule ; pas sa tige.
        Shape::Leaf => b == AKITABUKI && crate::fuki::tilt(m) != crate::fuki::FULL,
        // Le kido ouvert se traverse.
        Shape::Gate => m & DOOR_OPEN == 0,
        // Des panneaux, seule la potence de l'ema d'un mur arrete les corps.
        Shape::Sign => crate::woods::form(b) == Some(crate::woods::WALL_EMA),
        _ => false,
    }
}

/// Matiere d'un demi-bloc ou d'une marche : le bloc plein dont il prend l'aspect, la durete et l'outil.
pub fn material(b: B) -> B {
    match b {
        PLANK_SLAB | PLANK_STAIRS | crate::kaseki::KASEKI_ITA => PLANKS,
        STONE_SLAB | STONE_STAIRS => STONE,
        COBBLE_SLAB | COBBLE_STAIRS => COBBLE,
        KAWARA_SLAB | KAWARA_STAIRS => BRICK,
        VERMILION_SLAB | VERMILION_STAIRS => VERMILION,
        // Le demi-bloc et les marches d'akagane : l'akagane taille du meme etat, cire ou non.
        _ if crate::copper::of(b).is_some_and(|c| matches!(c.form, crate::copper::SLAB | crate::copper::STAIRS)) => {
            let c = crate::copper::of(b).unwrap();
            crate::copper::id(crate::copper::CUT, c.age, c.waxed)
        }
        // Une pierre a ishi-mushi : sa pierre hote.
        _ if crate::mushi::is(b) => crate::mushi::host(b).unwrap_or(STONE),
        // Les formes d'une famille de pierre : son bloc.
        _ if crate::ishi::of(b).is_some_and(|x| x.1 != crate::ishi::BLOCK) => crate::ishi::block(crate::ishi::of(b).unwrap().0),
        // Le demi-bloc et les marches de shikkui : le shikkui de la meme couleur.
        _ if crate::dyes::concrete_any(b).is_some() => crate::dyes::concrete(crate::dyes::concrete_any(b).unwrap_or(0)),
        // G7 : le demi-bloc et les marches de fourrure : la fourrure de la meme couleur.
        _ if crate::dyes::wool_cut(b).is_some() => crate::dyes::wool(crate::dyes::wool_cut(b).unwrap_or(0)),
        // La menuiserie d'une essence (demi-plancher, marches, kakine, kido) : ses planches.
        _ => match crate::woods::of(b) {
            Some((crate::woods::SLAB | crate::woods::STAIRS | crate::woods::FENCE | crate::woods::GATE, e)) => crate::woods::planks(e),
            _ => b,
        },
    }
}

/// Les voisins d'un bloc, pour ce qui depend d'eux : `near(dx, dz)` donne le bloc a cote, a la meme hauteur, et sa
/// meta. On ne lui demande que les huit cases autour.
pub type Near<'a> = &'a dyn Fn(i32, i32) -> (B, u8);

/// Les blocs auxquels une cloture ne se relie jamais, meme pleins (isExceptionForConnection de Minecraft) : les
/// feuillages et les kabocha ; le kama aussi, dont les cotes ne sont pas pleins.
fn never_links(n: B) -> bool {
    foliage(n) || matches!(n, KABOCHA | CARVED_KABOCHA | KABOCHA_LANTERN | KAMA)
}

/// La face du bloc `n` tournee vers `side` est-elle pleine (isFaceSturdy de Minecraft), de quoi tenir la traverse
/// d'une cloture ? Un bloc plein, le dos d'une marche, un panneau plaque contre ce cote. `near` donne les voisins
/// de `n` (ses marches voisines lui font un coin).
pub fn sturdy_side(n: B, nm: u8, side: [i32; 3], near: Near) -> bool {
    if !solid(n, nm) || never_links(n) {
        return false;
    }
    if shape(n) == Shape::Cube {
        return n != CACTUS;
    }
    // Une cloture, un muret, une cloison n'ont jamais une face entiere ; et leur forme depend de leurs voisins : le leur
    // demander ferait tourner en rond un muret et la cloture d'a cote.
    if matches!(shape(n), Shape::Fence | Shape::Wall | Shape::Pane) {
        return false;
    }
    let all = boxes_near(n, nm, true, near);
    let (axis, far) = if side[0] != 0 { (0, side[0] > 0) } else { (2, side[2] > 0) };
    let u = 2 - axis;
    let touches = |x: &Box6| if far { x[axis + 3] >= 1.0 } else { x[axis] <= 0.0 };
    // Seize points de la face : chacun doit etre couvert par une boite qui la touche.
    (0..16).all(|k| {
        let (pu, pv) = ((k % 4) as f32 / 4.0 + 0.125, (k / 4) as f32 / 4.0 + 0.125);
        all.iter().any(|x| touches(x) && x[u] <= pu && pu <= x[u + 3] && x[1] <= pv && pv <= x[4])
    })
}

/// Un kido relie les clotures de ses deux bouts : celles du cote `d` quand il est en travers de ce cote
/// (FenceGateBlock.connectsToDirection).
fn gate_across(m: u8, d: [i32; 3]) -> bool {
    (facing_of(m)[0] != 0) != (d[0] != 0)
}

/// Une palissade, une cloture ou une cloison se relie-t-elle au bloc `n` (de meta `nm`) qui est du cote `d` ? `near`
/// donne les voisins de `n`.
pub fn links(b: B, n: B, nm: u8, d: [i32; 3], near: Near) -> bool {
    match shape(b) {
        // Une cloture : a ses pareilles (les kakine de toutes les essences et la palissade de bambou), a un kido en
        // travers, et a toute face pleine (FenceBlock.connectsTo).
        // La palissade de kuro-renga ne se relie qu'a ses pareilles parmi les clotures (FenceBlock.isSameFence).
        Shape::Fence => (shape(n) == Shape::Fence && (b == KURO_FENCE) == (n == KURO_FENCE)) || (shape(n) == Shape::Gate && gate_across(nm, d)) || sturdy_side(n, nm, crate::signal::neg(d), near),
        // Un muret : a ses pareils, aux cloisons, a un kido en travers, et a toute face pleine (WallBlock.connectsTo).
        Shape::Wall => matches!(shape(n), Shape::Wall | Shape::Pane) || (shape(n) == Shape::Gate && gate_across(nm, d)) || sturdy_side(n, nm, crate::signal::neg(d), near),
        // Une cloison s'attache aussi a une paroi shoji (une vitre a un bloc de verre), et aux murets.
        Shape::Pane => matches!(shape(n), Shape::Pane | Shape::Wall) || opaque(n) || crate::dyes::is_glass(n),
        _ => false,
    }
}

/// La meme question quand on ne connait du voisin que son numero.
pub fn links_to(b: B, n: B) -> bool {
    links(b, n, 0, [1, 0, 0], &|_, _| (AIR, 0))
}

/// Les quatre cotes (dans l'ordre de `DIRS4`) ou une palissade, une cloture ou une cloison se relie. `near(dx, dz)`
/// donne le bloc voisin a la meme hauteur et sa meta ; on ne lui demande que les huit cases autour.
pub fn arm_links(b: B, near: Near) -> [bool; 4] {
    std::array::from_fn(|k| {
        let d = crate::signal::DIRS4[k];
        let (n, nm) = near(d[0], d[2]);
        // Les voisins du voisin, vus d'ici : au-dela des huit cases autour, on ne sait pas.
        let around = |dx: i32, dz: i32| {
            let (x, z) = (d[0] + dx, d[2] + dz);
            if x.abs() <= 1 && z.abs() <= 1 {
                near(x, z)
            } else {
                (AIR, 0)
            }
        };
        links(b, n, nm, d, &around)
    })
}

/// Les formes d'une marche (StairBlock.getStairsShape de Minecraft) : droite, ou en coin quand une marche voisine
/// tourne. Le coin rentrant ajoute un quart de bloc a gauche ou a droite du cote bas ; le coin sortant ne garde
/// qu'un quart du cote haut. La gauche et la droite se lisent en regardant vers le cote haut.
pub const STAIR_STRAIGHT: u8 = 0;
pub const STAIR_INNER_LEFT: u8 = 1;
pub const STAIR_INNER_RIGHT: u8 = 2;
pub const STAIR_OUTER_LEFT: u8 = 3;
pub const STAIR_OUTER_RIGHT: u8 = 4;

/// La forme d'une marche de meta `m` selon ses voisines : `near(dx, dz)` donne le bloc voisin et sa meta. Seules
/// comptent les marches de la meme moitie (en bas, ou renversees) ; celles de toutes les matieres se repondent.
pub fn stair_form(m: u8, near: Near) -> u8 {
    let f = crate::signal::DIRS4[(m & 3) as usize];
    // La marche voisine du cote `d`, si elle est de la meme moitie : son sens.
    let stair = |d: [i32; 3]| {
        let (b, nm) = near(d[0], d[2]);
        (shape(b) == Shape::Stairs && (nm ^ m) & 4 == 0).then(|| crate::signal::DIRS4[(nm & 3) as usize])
    };
    // On ne tourne pas vers une marche pareille (meme sens, meme moitie) : elle continue la volee (canTakeShape).
    let free = |d: [i32; 3]| stair(d) != Some(f);
    let turns = |nf: [i32; 3]| (nf[0] != 0) != (f[0] != 0);
    if let Some(nf) = stair(f).filter(|nf| turns(*nf) && free(crate::signal::neg(*nf))) {
        return if nf == counter_clockwise(f) { STAIR_OUTER_LEFT } else { STAIR_OUTER_RIGHT };
    }
    if let Some(nf) = stair(crate::signal::neg(f)).filter(|nf| turns(*nf) && free(*nf)) {
        return if nf == counter_clockwise(f) { STAIR_INNER_LEFT } else { STAIR_INNER_RIGHT };
    }
    STAIR_STRAIGHT
}

/// Les boites d'une marche : le demi-bloc (en bas, ou en haut si elle est renversee) et, dans l'autre moitie, les
/// quarts de bloc de sa forme.
pub fn stair_boxes(m: u8, form: u8) -> Vec<Box6> {
    let flip = m & 4 != 0;
    let (lo, hi) = if flip { (0.5, 0.0) } else { (0.0, 0.5) };
    let f = crate::signal::DIRS4[(m & 3) as usize];
    let (left, right, back) = (counter_clockwise(f), clockwise(f), crate::signal::neg(f));
    // Le pave du cote `a` (une moitie), ou du coin entre `a` et `b` (un quart).
    let part = |a: [i32; 3], b: [i32; 3]| -> Box6 {
        let span = |v: i32| if v > 0 { (0.5, 1.0) } else if v < 0 { (0.0, 0.5) } else { (0.0, 1.0) };
        let ((x0, x1), (z0, z1)) = (span(a[0] + b[0]), span(a[2] + b[2]));
        [x0, hi, z0, x1, hi + 0.5, z1]
    };
    let mut v = vec![[0.0, lo, 0.0, 1.0, lo + 0.5, 1.0]];
    match form {
        STAIR_OUTER_LEFT => v.push(part(f, left)),
        STAIR_OUTER_RIGHT => v.push(part(f, right)),
        STAIR_INNER_LEFT => v.extend([part(f, [0; 3]), part(back, left)]),
        STAIR_INNER_RIGHT => v.extend([part(f, [0; 3]), part(back, right)]),
        _ => v.push(part(f, [0; 3])),
    }
    v
}

/// Les pieces d'un kido, dessine le sens vers +z, en seiziemes (les modeles template_fence_gate et
/// template_fence_gate_open) : deux montants ; ferme, les deux battants en travers ; ouvert, rabattus vers son sens.
fn gate_parts(m: u8) -> Vec<Box6> {
    const POSTS: [[f32; 6]; 2] = [[0.0, 5.0, 7.0, 2.0, 16.0, 9.0], [14.0, 5.0, 7.0, 16.0, 16.0, 9.0]];
    const CLOSED: [[f32; 6]; 5] = [[6.0, 6.0, 7.0, 10.0, 15.0, 9.0], [2.0, 6.0, 7.0, 6.0, 9.0, 9.0], [2.0, 12.0, 7.0, 6.0, 15.0, 9.0], [10.0, 6.0, 7.0, 14.0, 9.0, 9.0], [10.0, 12.0, 7.0, 14.0, 15.0, 9.0]];
    const OPEN: [[f32; 6]; 6] =
        [[0.0, 6.0, 13.0, 2.0, 15.0, 15.0], [14.0, 6.0, 13.0, 16.0, 15.0, 15.0], [0.0, 6.0, 9.0, 2.0, 9.0, 13.0], [0.0, 12.0, 9.0, 2.0, 15.0, 13.0], [14.0, 6.0, 9.0, 16.0, 9.0, 13.0], [14.0, 12.0, 9.0, 16.0, 15.0, 13.0]];
    let leaves: &[[f32; 6]] = if m & DOOR_OPEN != 0 { &OPEN } else { &CLOSED };
    POSTS.iter().chain(leaves).map(|px| turned(*px, (m >> DOOR_FACING) & 3)).collect()
}

/// Boite d'un bloc, de (x0, y0, z0) a (x1, y1, z1), en blocs depuis son coin.
pub type Box6 = [f32; 6];

/// Les boites d'un panneau (StandingSignBlock, WallSignBlock, CeilingHangingSignBlock, WallHangingSignBlock) : on
/// le vise par son pied (une colonne de huit seiziemes), par sa planche plaquee au mur, par la planche de l'ema
/// (ou une colonne de dix seiziemes quand il pend en biais), par sa potence et sa planche. Pour les corps, il n'y
/// a que la potence : deux seiziemes en haut de la case, d'un bord a l'autre.
fn sign_boxes(b: B, m: u8, collide: bool) -> Vec<Box6> {
    use crate::woods::{EMA, WALL_EMA, WALL_SIGN};
    const BOARD: Box6 = [0.0625, 0.0, 0.4375, 0.9375, 0.625, 0.5625];
    const BAR: Box6 = [0.0, 0.875, 0.375, 1.0, 1.0, 0.625];
    match crate::woods::form(b) {
        Some(WALL_EMA) if collide => vec![crate::copper::facing(BAR, m & 3)],
        _ if collide => vec![],
        Some(WALL_EMA) => vec![crate::copper::facing(BAR, m & 3), crate::copper::facing(BOARD, m & 3)],
        Some(WALL_SIGN) => vec![crate::copper::facing([0.0, 0.28125, 0.0, 1.0, 0.78125, 0.125], m & 3)],
        Some(EMA) => match crate::kanban::axis(b, m) {
            Some(0) => vec![BOARD],
            Some(_) => vec![crate::copper::facing(BOARD, 0)],
            None => vec![[0.1875, 0.0, 0.1875, 0.8125, 1.0, 0.8125]],
        },
        _ => vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]],
    }
}

/// Les boites d'un bloc quand on ne connait de ses voisins que leur numero (ou rien : un bloc seul, une icone).
pub fn boxes(b: B, m: u8, collide: bool, near: impl Fn(i32, i32) -> B) -> Vec<Box6> {
    boxes_in(b, m, collide, |dx, dz| (near(dx, dz), 0))
}

/// Les boites d'un bloc : `collide` pour les corps (une cloture monte alors plus haut qu'un saut), sinon pour
/// le dessin. `near(dx, dz)` donne le bloc voisin a la meme hauteur et sa meta, pour les clotures, les cloisons et
/// les marches en coin ; on ne lui demande que les huit cases autour.
/// Vide pour un bloc qu'on traverse ou qui n'a pas de forme a lui.
pub fn boxes_in(b: B, m: u8, collide: bool, near: impl Fn(i32, i32) -> (B, u8)) -> Vec<Box6> {
    boxes_near(b, m, collide, &near)
}

fn boxes_near(b: B, m: u8, collide: bool, near: Near) -> Vec<Box6> {
    let arms = |w: f32, h: f32| -> Vec<Box6> {
        let (a, z) = (0.5 - w, 0.5 + w);
        let links = arm_links(b, near);
        let mut v = vec![[a, 0.0, a, z, h, z]];
        // Une cloison seule se tend d'un bord a l'autre ; une palissade seule n'est qu'un poteau.
        let lone = !links.iter().any(|l| *l) && shape(b) == Shape::Pane;
        for (k, d) in crate::signal::DIRS4.iter().enumerate() {
            if links[k] || (lone && k < 2) {
                v.push(match d {
                    [1, _, _] => [z, 0.0, a, 1.0, h, z],
                    [-1, _, _] => [0.0, 0.0, a, a, h, z],
                    [_, _, 1] => [a, 0.0, z, z, h, 1.0],
                    _ => [a, 0.0, 0.0, z, h, a],
                });
            }
        }
        v
    };
    // Neige : une hauteur de deux seiziemes par couche, une de moins pour ce qui la touche.
    if b == SNOW_LAYER {
        let layers = (m & 7) as f32 + 1.0;
        let h = if collide { layers - 1.0 } else { layers } / 8.0;
        return if h > 0.0 { vec![[0.0, 0.0, 0.0, 1.0, h, 1.0]] } else { vec![] };
    }
    // La boue : on s'y enfonce de deux seiziemes (MudBlock.SHAPE), mais elle se voit et se vise pleine.
    if b == DORO && collide {
        return vec![[0.0, 0.0, 0.0, 1.0, 0.875, 1.0]];
    }
    // Le chemin de terre battue : quinze seiziemes (DirtPathBlock.SHAPE).
    if crate::apport::cactus_de(b) {
        return crate::usa::plantes::boites(b, &|dx, dz| near(dx, dz).0);
    }
    if b == crate::tsuika::MICHI && collide {
        return vec![[0.0, 0.0, 0.0, 1.0, crate::tsuika::PATH_HEIGHT, 1.0]];
    }
    // Kama : un fond et quatre parois de deux seiziemes ; on peut y entrer.
    if b == KAMA {
        if !collide {
            return vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]];
        }
        return vec![
            [0.0, 0.0, 0.0, 1.0, 0.25, 1.0],
            [0.0, 0.25, 0.0, 0.125, 1.0, 1.0],
            [0.875, 0.25, 0.0, 1.0, 1.0, 1.0],
            [0.125, 0.25, 0.0, 0.875, 1.0, 0.125],
            [0.125, 0.25, 0.875, 0.875, 1.0, 1.0],
        ];
    }
    match shape(b) {
        Shape::Slab => match m & 3 {
            0 => vec![[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]],
            1 => vec![[0.0, 0.5, 0.0, 1.0, 1.0, 1.0]],
            _ => vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]],
        },
        Shape::Stairs => stair_boxes(m, stair_form(m, near)),
        // Une cloture arrete les corps sur un bloc et demi : on ne la saute pas (FenceBlock, 24 seiziemes).
        Shape::Fence if collide => arms(0.125, 1.5),
        // Le kakine : un poteau de quatre seiziemes et, vers chaque voisin, deux traverses (les modeles fence_post et
        // fence_side). La palissade de bambou, elle, tend ses cannes sur toute sa hauteur.
        Shape::Fence if crate::woods::is_fence(b) || b == KURO_FENCE || b == crate::apport::CLOTURE_RANCH => {
            let mut v = vec![[0.375, 0.0, 0.375, 0.625, 1.0, 0.625]];
            for (k, on) in arm_links(b, near).into_iter().enumerate() {
                if on {
                    v.extend([(0.375, 0.5625), (0.75, 0.9375)].map(|(y0, y1)| crate::copper::facing([0.4375, y0, 0.625, 0.5625, y1, 1.0], k as u8)));
                }
            }
            v
        }
        Shape::Fence => arms(0.125, 1.0),
        Shape::Wall => crate::ishi::wall_boxes(arm_links(b, near), m, collide),
        // Le kido ferme arrete les corps comme une cloture, en travers de son sens ; ouvert, il laisse passer
        // (FenceGateBlock). Son dessin : ses montants et ses battants.
        Shape::Gate if collide && m & DOOR_OPEN != 0 => vec![],
        Shape::Gate if collide => vec![crate::copper::facing([0.0, 0.0, 0.375, 1.0, 1.5, 0.625], (m >> DOOR_FACING) & 3)],
        // Entre deux murets (ou contre un), le kido se dessine trois seiziemes plus bas (FenceGateBlock.IN_WALL).
        Shape::Gate => {
            let (dx, dz) = if (m >> DOOR_FACING) & 3 < 2 { (0, 1) } else { (1, 0) };
            let wall = |x: i32, z: i32| shape(near(x, z).0) == Shape::Wall;
            let low = if wall(dx, dz) || wall(-dx, -dz) { 3.0 / 16.0 } else { 0.0 };
            gate_parts(m).into_iter().map(|[x0, y0, z0, x1, y1, z1]| [x0, y0 - low, z0, x1, y1 - low, z1]).collect()
        }
        Shape::Pane => arms(0.0625, 1.0),
        Shape::Mat => vec![[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]],
        Shape::Model => crate::copper::model_boxes(model_kind(b), m, collide),
        // Le contour vise est le volume qui arrete : le detail du dessin est dans `parts`.
        Shape::Bed => bed_boxes(b, m),
        Shape::Candle => vec![candle_box(m)],
        // La banniere se traverse ; on la vise par sa hampe (une colonne de huit seiziemes), ou, pendue, par la
        // traverse plaquee au mur (BannerBlock, WallBannerBlock).
        Shape::Sign => sign_boxes(b, m, collide),
        Shape::Shelf => crate::tana::boxes(m),
        // Le bambou arrete sur trois seiziemes ; on le vise sur six, ou dix sous ses grandes feuilles.
        Shape::Bamboo if collide => vec![[6.5, 0.0, 6.5, 9.5, 16.0, 9.5].map(|v| v / 16.0)],
        Shape::Bamboo if bamboo_leaves(m) == BAMBOO_LARGE => vec![[3.0, 0.0, 3.0, 13.0, 16.0, 13.0].map(|v| v / 16.0)],
        Shape::Bamboo => vec![[5.0, 0.0, 5.0, 11.0, 16.0, 11.0].map(|v| v / 16.0)],
        // Le satsuki : son pave de feuilles, et sa tige au milieu (AzaleaBlock.SHAPE).
        Shape::Bush => vec![[0.0, 0.5, 0.0, 1.0, 1.0, 1.0], [6.0, 0.0, 6.0, 10.0, 8.0, 10.0].map(|v| v / 16.0)],
        Shape::Pod if crate::apport::meuble_de(b) => crate::usa::meubles::boites(b, m, collide),
        Shape::Pod if crate::ro::bati(b) => vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]],
        Shape::Pod if b == crate::apport::PIECE => if collide && m & crate::science::FINE != 0 { Vec::new() } else { vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]] },
        Shape::Pod if b == SARU => crate::saru::boxes(m),
        Shape::Pod if b == ISHIKIRI => vec![[0.0, 0.0, 0.0, 1.0, 9.0 / 16.0, 1.0]],
        Shape::Pod if b == KENDAI => crate::kendai::BOXES.iter().map(|bx| bx.map(|v| v / 16.0)).collect(),
        Shape::Pod if b == UMIGAME_TAMAGO => vec![crate::umigame::collision(m).map(|v| v / 16.0)],
        Shape::Pod if b == BAKU_TAMAGO => vec![BAKU_EGG_BOX.map(|v| v / 16.0)],
        Shape::Pod if b == crate::momen::HOSHI_MOMEN => vec![crate::momen::BOX.map(|v| v / 16.0)],
        Shape::Pod if b == crate::haniwa::HANIWA => vec![crate::haniwa::HULL.map(|v| v / 16.0)],
        Shape::Pod if crate::kagami::is(b) => crate::kagami::hull(b, m),
        // Le kekkai, plein ; l'akari, rien (on ne le vise qu'en le tenant : voir le client).
        Shape::Pod if crate::kekkai::is(b) => crate::kekkai::hull(b),
        // Le kuhaku ne retient rien ; on vise son petit cube du milieu.
        Shape::Pod if b == crate::hinagata::KUHAKU => if collide { Vec::new() } else { vec![crate::hinagata::VOID_BOX] },
        Shape::Pod if crate::bonsho::est(b) => crate::bonsho::hull(m),
        Shape::Pod if b == crate::toro::TORO => vec![crate::toro::SHELL],
        Shape::Pod if b == crate::hachi::HACHI => vec![crate::hachi::POT],
        Shape::Pod if b == crate::ashiba::ASHIBA => vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]],
        Shape::Pod if crate::tokonoma::is(b) => vec![crate::tokonoma::frame(m)],
        Shape::Pod if b == crate::kakejiku::KAKEJIKU => vec![crate::kakejiku::plate(m)],
        Shape::Pod if crate::sasayaki::is(b) => vec![crate::sasayaki::SLAB],
        Shape::Pod => vec![crate::kakao::pod_box(m)],
        Shape::MossyMat if b == HAIGOKE_SHIKI => vec![[0.0, 0.0, 0.0, 1.0, 0.0625, 1.0]],
        Shape::MossyMat if collide => vec![],
        Shape::MossyMat => vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]],
        // L'akita-buki : la feuille et le haut de sa tige ; sa tige seule se traverse, on la vise quand meme.
        Shape::Leaf if b == AKITABUKI => crate::fuki::head_boxes(m),
        Shape::Leaf if collide => vec![],
        Shape::Leaf => vec![crate::fuki::stem_box(m, 16.0)],
        Shape::Banner if !collide && crate::dyes::wall_banner_color(b).is_some() => vec![crate::copper::facing([0.0, 0.0, 0.0, 1.0, 0.78125, 0.125], m & 3)],
        Shape::Banner if !collide => vec![[0.25, 0.0, 0.25, 0.75, 1.0, 0.75]],
        Shape::Door => vec![panel(door_side(m))],
        Shape::Trapdoor if m & DOOR_OPEN != 0 => vec![panel(facing_of(m))],
        Shape::Trapdoor if m & DOOR_HINGE != 0 => vec![[0.0, 0.8125, 0.0, 1.0, 1.0, 1.0]],
        Shape::Trapdoor => vec![[0.0, 0.0, 0.0, 1.0, 0.1875, 1.0]],
        Shape::Vine if !collide => crate::tsuta::boxes(m),
        Shape::Ladder if !collide => {
            let a = crate::signal::attach_of(m);
            vec![match a {
                [1, _, _] => [0.9375, 0.0, 0.0, 1.0, 1.0, 1.0],
                [-1, _, _] => [0.0, 0.0, 0.0, 0.0625, 1.0, 1.0],
                [_, _, 1] => [0.0, 0.0, 0.9375, 1.0, 1.0, 1.0],
                _ => [0.0, 0.0, 0.0, 1.0, 1.0, 0.0625],
            }]
        }
        // Le cactus est rentre d'un seizieme sur les cotes et en haut : on s'y pique en le touchant.
        Shape::Cube if b == CACTUS => vec![[0.0625, 0.0, 0.0625, 0.9375, 0.9375, 0.9375]],
        Shape::Cube if collide && solid(b, m) => vec![[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]],
        _ => vec![],
    }
}

/// Une piece du dessin d'un bloc fait de plusieurs boites qui n'ont pas toutes la meme texture : la boite, ses six
/// tuiles (dans l'ordre des faces), et vrai pour deux plans en croix (une meche, une flamme) plutot qu'un pave.
pub type Piece = (Box6, [Tile; 6], bool);

/// La boite d'une piece dessinee le chevet vers +z, en seiziemes, tournee vers le sens `dir` du bloc.
fn turned(px: [f32; 6], dir: u8) -> Box6 {
    crate::copper::facing(px.map(|v| v / 16.0), dir)
}

/// Ce qui arrete les corps sur un futon ou une natte goza. Le futon monte a neuf seiziemes (le lit de Minecraft) ;
/// la natte a quatre, et a cinq sous son oreiller, au bout du chevet (StrawBedBlock).
fn bed_boxes(b: B, m: u8) -> Vec<Box6> {
    if b != GOZA {
        return vec![[0.0, 0.0, 0.0, 1.0, 0.5625, 1.0]];
    }
    let mut v = vec![[0.0, 0.0, 0.0, 1.0, 0.25, 1.0]];
    if m & BED_HEAD != 0 {
        v.push(turned([0.0, 0.0, 8.0, 16.0, 5.0, 16.0], m & 3));
    }
    v
}

/// Les bougies d'une case, en seiziemes : le coin (x, z) de chacune et sa hauteur (les modeles de Minecraft). Chaque
/// bougie fait deux seiziemes de cote.
pub fn candle_spots(m: u8) -> &'static [(f32, f32, f32)] {
    match candle_count(m) {
        1 => &[(7.0, 7.0, 6.0)],
        2 => &[(5.0, 7.0, 5.0), (9.0, 6.0, 6.0)],
        3 => &[(7.0, 9.0, 3.0), (5.0, 7.0, 5.0), (8.0, 6.0, 6.0)],
        _ => &[(6.0, 8.0, 3.0), (9.0, 8.0, 5.0), (5.0, 5.0, 5.0), (8.0, 5.0, 6.0)],
    }
}

/// Ce qui arrete les corps devant des bougies : une seule boite autour d'elles, haute de six seiziemes
/// (CandleBlock.SHAPES).
fn candle_box(m: u8) -> Box6 {
    let px = match candle_count(m) {
        1 => [7.0, 0.0, 7.0, 9.0, 6.0, 9.0],
        2 => [5.0, 0.0, 6.0, 11.0, 6.0, 9.0],
        3 => [5.0, 0.0, 6.0, 10.0, 6.0, 11.0],
        _ => [5.0, 0.0, 5.0, 11.0, 6.0, 10.0],
    };
    px.map(|v: f32| v / 16.0)
}

/// Les pieces du dessin d'un futon, d'une natte goza ou de bougies.
/// - Le futon : le matelas shikibuton, blanc, de cinq seiziemes ; par-dessus, la couette kakebuton de la couleur,
///   qui couvre le pied et le debut du chevet, son col blanc rabattu, et l'oreiller makura. Un futon d'avant,
///   d'une seule case, tient tout cela en raccourci.
/// - La natte goza : la paille tressee, de quatre seiziemes, et au chevet son oreiller de paille roulee.
/// - Les bougies : une colonne de cire par bougie, et sa meche (ou sa flamme, allumee), en croix.
pub fn parts(b: B, m: u8) -> Vec<Piece> {
    let dir = m & 3;
    // Le bambou : sa tige (deux seiziemes, trois quand elle est epaisse) et ses feuilles, deux plans en croix au
    // milieu de la case.
    if b == BAMBOO {
        let w = if m & BAMBOO_THICK != 0 { 1.5 } else { 1.0 };
        let stalk = [t::TAKE0 + 15; 6];
        let mut v = vec![([8.0 - w, 0.0, 8.0 - w, 8.0 + w, 16.0, 8.0 + w].map(|k| k / 16.0), stalk, false)];
        let leaf = match bamboo_leaves(m) {
            BAMBOO_SMALL => Some(t::TAKE0 + 14),
            BAMBOO_LARGE => Some(t::TAKE0 + crate::woods::T_LEAVES),
            _ => None,
        };
        if let Some(leaf) = leaf {
            v.push(([0.0, 0.0, 0.5, 1.0, 1.0, 0.5], [leaf; 6], true));
            v.push(([0.5, 0.0, 0.0, 0.5, 1.0, 1.0], [leaf; 6], true));
        }
        return v;
    }
    // L'akita-buki : sa tige, deux plans a plat en croix au milieu de sa boite, et sa feuille au bout.
    if shape(b) == Shape::Leaf {
        let stem = [t::FLORA1 + 13; 6];
        let top = if b == AKITABUKI_E { 16.0 } else { 14.0 };
        let planes = [[8.0, 0.0, 2.0, 8.0, top, 8.0], [5.0, 0.0, 5.0, 11.0, top, 5.0]];
        let mut v: Vec<Piece> = planes.iter().map(|p| (crate::copper::facing(p.map(|k| k / 16.0), dir), stem, true)).collect();
        if b == AKITABUKI {
            v.push((crate::fuki::leaf_box(m), std::array::from_fn(|f| tile(b, m, f)), false));
        }
        return v;
    }
    // Le tapis de haigoke : le tapis (en bas), et un plan a plat contre chaque mur, bas, haut ou du tapis du haut.
    if shape(b) == Shape::MossyMat {
        let mut v: Vec<Piece> = Vec::new();
        if b == HAIGOKE_SHIKI {
            v.push(([0.0, 0.0, 0.0, 1.0, 0.0625, 1.0], [t::FLORA2 + 1; 6], false));
        }
        let e = 0.01;
        for k in 0..4 {
            let tile = match (b, crate::haigoke::side(m, k)) {
                (_, crate::haigoke::NONE) => continue,
                (HAIGOKE_SHIKI_UE, _) => t::FLORA2 + 4,
                (_, crate::haigoke::TALL) => t::FLORA2 + 3,
                _ => t::FLORA2 + 2,
            };
            let bx = match k {
                0 => [1.0 - e, 0.0, 0.0, 1.0 - e, 1.0, 1.0],
                1 => [e, 0.0, 0.0, e, 1.0, 1.0],
                2 => [0.0, 0.0, 1.0 - e, 1.0, 1.0, 1.0 - e],
                _ => [0.0, 0.0, e, 1.0, 1.0, e],
            };
            v.push((bx, [tile; 6], true));
        }
        return v;
    }
    // Les meubles et les machines des USA.
    if crate::apport::meuble_de(b) {
        return crate::usa::meubles::parts(b, m);
    }
    // Le saru-no-koshikake : ses consoles, le chapeau dessus.
    // L'ishikiri-dai : son socle de neuf seiziemes, et la lame de sa scie, dans le sens de son regard.
    if b == ISHIKIRI {
        let tiles: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        let blade = if m & 3 < 2 { [1.0, 9.0, 8.0, 15.0, 16.0, 8.0] } else { [8.0, 9.0, 1.0, 8.0, 16.0, 15.0] };
        return vec![([0.0, 0.0, 0.0, 1.0, 9.0 / 16.0, 1.0], tiles, false), (blade.map(|v| v / 16.0), [t::KURA0 + 19; 6], true)];
    }
    // Le kendai : son socle, son pied, sa tablette, et le livre ouvert dessus.
    if b == KENDAI {
        let (top, side, base, post) = (t::KURA0 + 30, t::KURA0 + 31, t::KURA0 + 56, t::KURA0 + 58);
        let [socle, pied, tablette] = crate::kendai::BOXES.map(|bx| bx.map(|v| v / 16.0));
        let mut v = vec![(socle, [side, side, base, base, side, side], false), (pied, [post; 6], false), (tablette, [side, side, top, base, side, side], false)];
        if crate::kendai::has_book(m) {
            v.push((crate::kendai::book_box(m).map(|x| x / 16.0), [t::KURA0 + 57; 6], false));
        }
        return v;
    }
    // Le bonsho : le bois qui le porte ; sa cloche, qui se balance, se dessine a part (`bonsho::bell`).
    if crate::bonsho::est(b) {
        let bois = if b == BONSHO { t::KURA0 + 58 } else { crate::woods::tile_of(crate::woods::CHENE_BLANC, crate::woods::T_PLANKS) };
        return crate::bonsho::frame(m).into_iter().map(|bx| (bx, [bois; 6], false)).collect();
    }
    // La jarre haniwa : son corps, son col, sa levre (ses tessons se dessinent a part).
    if b == crate::haniwa::HANIWA {
        return crate::haniwa::parts();
    }
    // Le kekkai et l'akari ne se voient pas.
    if crate::kekkai::is(b) || b == crate::hinagata::KUHAKU {
        return Vec::new();
    }
    // Le kagami-mochi, entame ou portant sa bougie.
    if crate::kagami::is(b) {
        return crate::kagami::parts(b, m);
    }
    // Le hachi : son pot, sa plante.
    if b == crate::hachi::HACHI {
        return crate::hachi::parts(m);
    }
    // L'ashiba : ses planchers, ses poteaux, ses croisillons.
    if b == crate::ashiba::ASHIBA {
        return crate::ashiba::parts(m);
    }
    // La tokonoma : son fond, son cadre.
    if crate::tokonoma::is(b) {
        return crate::tokonoma::parts(b, m);
    }
    // Le kakejiku se dessine a part, case par case, d'apres sa parure.
    if b == crate::kakejiku::KAKEJIKU {
        return Vec::new();
    }
    // Le phare tōrō : sa lanterne de verre, son socle d'obsidienne, son coeur.
    if b == crate::toro::TORO {
        use crate::toro as tr;
        return vec![(tr::SHELL, [t::TORO + 3; 6], false), (tr::PLINTH, [t::OBSIDIAN; 6], false), (tr::CORE, [t::TORO + 2; 6], false)];
    }
    // Les mimi-goke : leur demi-bloc de mousse, leurs vrilles (qui luisent eveillees) ; l'accorde, son cristal.
    // Le sakebi-goke : son demi-bloc, ses machoires dessus.
    if crate::sasayaki::is(b) {
        use crate::sasayaki as sk;
        let tiles: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        let mut v = vec![(sk::SLAB, tiles, false)];
        if sk::is_sensor(b) {
            let lit = sk::phase(m) == sk::ACTIVE;
            v.push(([3.0 / 16.0, 0.5, 3.0 / 16.0, 13.0 / 16.0, 1.0, 13.0 / 16.0], [t::SASAYAKI + 3 + lit as Tile; 6], true));
        }
        if b == sk::MIMI_CHOSEI {
            v.push(([6.0 / 16.0, 0.5, 6.0 / 16.0, 10.0 / 16.0, 14.0 / 16.0, 10.0 / 16.0], [t::SASAYAKI + 5; 6], false));
        }
        return v;
    }
    // Le hoshi-momen : son pave, plus gonfle a chaque degre.
    if b == crate::momen::HOSHI_MOMEN {
        let tiles: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        return vec![(crate::momen::BOX.map(|v| v / 16.0), tiles, false)];
    }
    // L'oeuf de baku : son pave, plus fendu a chaque degre.
    if b == BAKU_TAMAGO {
        let tiles: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        return vec![(BAKU_EGG_BOX.map(|v| v / 16.0), tiles, false)];
    }
    // Les oeufs d'umigame : un pave par oeuf, plus fendu a chaque degre.
    if b == UMIGAME_TAMAGO {
        let shell = [t::UMIGAME_EGG + crate::umigame::hatch(m) as Tile; 6];
        return crate::umigame::egg_boxes(m).into_iter().map(|bx| (bx.map(|v| v / 16.0), shell, false)).collect();
    }
    if b == SARU {
        let tiles: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        return crate::saru::boxes(m).into_iter().map(|bx| (bx, tiles, false)).collect();
    }
    // La cabosse de kakao : son pave, et sa queue, un plan a plat jusqu'au tronc.
    if b == KAKAO {
        let pod = [t::FLORA1 + 14 + crate::kakao::age(m) as Tile; 6];
        return vec![(crate::kakao::pod_box(m), pod, false), (crate::kakao::stem_box(m), [t::FLORA1 + 17; 6], true)];
    }
    // Le satsuki : son pave de feuilles sur la moitie haute, et ses tiges, deux plans a plat en croix dessous.
    if shape(b) == Shape::Bush {
        let stems = [t::FLORA1 + 4; 6];
        let leafy: [Tile; 6] = std::array::from_fn(|f| tile(b, m, f));
        return vec![
            ([0.0, 0.5, 0.0, 1.0, 1.0, 1.0], leafy, false),
            ([0.0, 0.0, 0.5, 1.0, 0.5, 0.5], stems, true),
            ([0.5, 0.0, 0.0, 0.5, 0.5, 1.0], stems, true),
        ];
    }
    if let Some(e) = crate::woods::shelf_essence(b) {
        return crate::tana::parts(m, crate::woods::tile_of(e, crate::woods::T_STRIPPED), crate::woods::tile_of(e, crate::woods::T_PLANKS));
    }
    if is_candle(b) {
        let wax = [tile(b, m, 0); 6];
        let wick = [if m & CANDLE_LIT != 0 { t::CANDLE_FLAME } else { t::CANDLE_WICK }; 6];
        let mut v = Vec::new();
        for &(x, z, h) in candle_spots(m) {
            v.push(([x, 0.0, z, x + 2.0, h, z + 2.0].map(|k| k / 16.0), wax, false));
            // La meche, un seizieme de cote ; la flamme, large de trois et haute de quatre, deborde un peu la cire.
            let (side, top) = if m & CANDLE_LIT != 0 { (1.5, 4.0) } else { (0.5, 1.0) };
            let (cx, cz) = (x + 1.0, z + 1.0);
            v.push(([cx - side, h, cz - side, cx + side, h + top, cz + side].map(|k| k / 16.0), wick, true));
        }
        return v;
    }
    // Un oreiller est couche en travers : ses deux bouts regardent les cotes du futon (x du dessin), donc x ou z du
    // monde selon le sens ; le reste montre sa longueur.
    let pillow_tiles = |long: Tile, end: Tile| -> [Tile; 6] {
        if dir < 2 {
            [long, long, long, long, end, end]
        } else {
            [end, end, long, long, long, long]
        }
    };
    if b == GOZA {
        let mut v = vec![(turned([0.0, 0.0, 0.0, 16.0, 4.0, 16.0], dir), [t::GOZA; 6], false)];
        if m & BED_HEAD != 0 {
            v.push((turned([1.0, 4.0, 10.0, 15.0, 6.0, 15.0], dir), pillow_tiles(t::GOZA_PILLOW, t::GOZA_PILLOW_END), false));
        }
        return v;
    }
    let quilt = [tile(b, m, 0); 6];
    if crate::apport::lit_de(b) {
        // Le lit a courtepointe : deux pieds et un cadre de bois, le matelas, la courtepointe qui retombe ; au chevet,
        // une tete de lit, le drap rabattu et l'oreiller.
        let bois = [quilt[0] + 1; 6];
        let (white, pillow) = ([t::FUTON_MATTRESS; 6], pillow_tiles(t::FUTON_PILLOW, t::FUTON_PILLOW_END));
        let v: &[([f32; 6], [Tile; 6])] = if m & BED_HEAD != 0 {
            &[([0.0, 0.0, 14.0, 2.0, 14.0, 16.0], bois), ([14.0, 0.0, 14.0, 16.0, 14.0, 16.0], bois), ([2.0, 5.0, 14.5, 14.0, 13.0, 15.5], bois), ([0.0, 3.0, 0.0, 16.0, 5.0, 14.0], bois), ([0.5, 5.0, 0.0, 15.5, 8.0, 14.0], white), ([0.0, 4.5, 0.0, 16.0, 9.0, 5.0], quilt), ([2.5, 8.0, 8.0, 13.5, 10.5, 13.5], pillow)]
        } else {
            &[([0.0, 0.0, 0.0, 2.0, 9.0, 2.0], bois), ([14.0, 0.0, 0.0, 16.0, 9.0, 2.0], bois), ([0.0, 3.0, 0.0, 16.0, 5.0, 16.0], bois), ([0.5, 5.0, 1.0, 15.5, 8.0, 16.0], white), ([0.0, 4.5, 1.5, 16.0, 9.0, 16.0], quilt)]
        };
        return v.iter().map(|(px, tiles)| (turned(*px, dir), *tiles, false)).collect();
    }
    let (white, pillow) = ([t::FUTON_MATTRESS; 6], pillow_tiles(t::FUTON_PILLOW, t::FUTON_PILLOW_END));
    let mut v = vec![(turned([0.0, 0.0, 0.0, 16.0, 5.0, 16.0], dir), white, false)];
    let top: &[([f32; 6], [Tile; 6])] = if m & BED_PAIR == 0 {
        // Le futon d'une seule case : la couette sur la moitie du pied, le col, l'oreiller.
        &[([0.0, 5.0, 0.0, 16.0, 9.0, 8.0], quilt), ([0.0, 5.0, 8.0, 16.0, 9.0, 10.0], white), ([3.0, 5.0, 11.0, 13.0, 8.0, 15.0], pillow)]
    } else if m & BED_HEAD != 0 {
        &[([0.0, 5.0, 0.0, 16.0, 9.0, 5.0], quilt), ([0.0, 5.0, 5.0, 16.0, 9.0, 7.0], white), ([3.0, 5.0, 9.0, 13.0, 8.0, 14.0], pillow)]
    } else {
        &[([0.0, 5.0, 0.0, 16.0, 9.0, 16.0], quilt)]
    };
    v.extend(top.iter().map(|(px, tiles)| (turned(*px, dir), *tiles, false)));
    v
}

/// Les quarts de tour du dessus d'une piece dessinee le chevet vers +z, pour le sens `dir` du bloc (voir `turned`).
pub fn top_turns(dir: u8) -> usize {
    [3, 1, 0, 2][(dir & 3) as usize]
}

/// Le sens d'une porte ou d'une trappe (bits 2 et 3 de sa meta).
pub fn facing_of(m: u8) -> [i32; 3] {
    crate::signal::DIRS4[((m >> DOOR_FACING) & 3) as usize]
}

/// Un quart de tour dans le sens des aiguilles d'une montre, vu d'en haut : -z, +x, +z, -x.
pub fn clockwise(d: [i32; 3]) -> [i32; 3] {
    [-d[2], 0, d[0]]
}

/// Un quart de tour dans l'autre sens.
pub fn counter_clockwise(d: [i32; 3]) -> [i32; 3] {
    [d[2], 0, -d[0]]
}

/// Le cote vers lequel regarde le panneau d'une porte : son sens quand elle est fermee ; ouverte, il a tourne
/// d'un quart vers sa charniere (DoorBlock.getShape).
pub fn door_side(m: u8) -> [i32; 3] {
    let f = facing_of(m);
    match (m & DOOR_OPEN != 0, m & DOOR_HINGE != 0) {
        (false, _) => f,
        (true, true) => counter_clockwise(f),
        (true, false) => clockwise(f),
    }
}

/// Le panneau de trois seiziemes plaque contre le cote oppose a `d`.
fn panel(d: [i32; 3]) -> Box6 {
    const T: f32 = 0.1875;
    match d {
        [1, _, _] => [0.0, 0.0, 0.0, T, 1.0, 1.0],
        [-1, _, _] => [1.0 - T, 0.0, 0.0, 1.0, 1.0, 1.0],
        [_, _, 1] => [0.0, 0.0, 0.0, 1.0, 1.0, T],
        _ => [0.0, 0.0, 1.0 - T, 1.0, 1.0, 1.0],
    }
}

/// Une porte, une trappe ou un kido qui s'ouvre a la main (pas les portes et les trappes de fer).
pub fn opens_by_hand(b: B) -> bool {
    matches!(shape(b), Shape::Door | Shape::Trapdoor | Shape::Gate) && !matches!(b, IRON_DOOR | IRON_TRAPDOOR)
}

/// n° 93 de l'audit Horizon : un cube simple, que le client pose d'avance sans attendre le serveur (comme Minecraft) :
/// plein, opaque, sans lumiere, pose tel quel (metadonnee 0, rien autour) et sans usage au clic droit. Le serveur
/// renvoie toujours l'etat de la case, qui corrige un refus (mode, protection, mod). Le test du serveur
/// `les_cubes_simples_se_posent_comme_le_client_le_predit` les pose tous.
pub fn plain_cube(b: B) -> bool {
    static TABLE: std::sync::OnceLock<Vec<bool>> = std::sync::OnceLock::new();
    let t = TABLE.get_or_init(|| {
        (0..HIGH_END)
            .chain(crate::apport::places())
            .map(|b| {
                b != AIR
                    && shape(b) == Shape::Cube
                    && opaque(b)
                    && emit(b, 0) == 0
                    && !opens_by_hand(b)
                    && !is_chest(b)
                    && !placed_otherwise(b)
            })
            .collect()
    });
    let k = if b < HIGH_END { Some(b as usize) } else { crate::apport::place(b).map(|k| HIGH_END as usize + k) };
    k.and_then(|k| t.get(k)).copied().unwrap_or(false) && !crate::mods::is_mod_block(b)
}

/// Les cubes pleins que le serveur pose autrement (tournes vers le joueur, ranges selon la face visee, allumes) ou
/// qui servent au clic droit (`Server::place`, `Server::use_hand`).
fn placed_otherwise(b: B) -> bool {
    // Tournes vers le joueur ou la face visee, allumes, ou lies a ce qui les entoure.
    crate::woods::is_pillar(b)
        || crate::apport::poste_de(b)
        || crate::ishi::is_pillar(b)
        || crate::tsuika::is_froglight(b)
        || crate::ro::is_oven(b)
        || crate::dyes::glazed_color(b).is_some()
        || crate::sango::is(b)
        || crate::tamashii::is_irori(b)
        || crate::meirei::is(b)
        || crate::kensa::is(b)
        || matches!(
            b,
            ENCHANT_TABLE | PISTON | STICKY_PISTON | OBSERVER | VOLT_BLOCK | DROPPER | DISPENSER | ARTISAN | HOPPER | BEE_NEST | BEEHIVE | BASALT | WARA | DORO_NE | KODAMA | CARVED_KABOCHA | TARU | crate::hinagata::HINAGATA | crate::kumiki::KUMIKI
        )
        // Ce qui sert au clic droit : on l'utilise au lieu de poser contre lui.
        || matches!(b, VOLT_ORE | CRAFT | NOTE | ANVIL | LOOM | TATARA | ISHIKIRI | KAJIBA | SHODANA | crate::ezu::EZUDAI)
}

/// Un coffre de 27 cases : le tansu, le tansu a clochette, celui d'akagane.
pub fn is_chest(b: B) -> bool {
    matches!(b, CHEST | TRAPPED_CHEST) || crate::copper::form(b) == Some(crate::copper::CHEST)
}

/// Un rangement de 27 cases : un tansu, le taru, ou un jūbako.
pub fn is_store(b: B) -> bool {
    is_chest(b) || b == TARU || crate::jubako::is(b)
}

/// Une porte fermee : on ne passe pas (les chemins la contournent).
pub fn closed_door(b: B, m: u8) -> bool {
    shape(b) == Shape::Door && m & DOOR_OPEN == 0
}

/// Le bloc remplit-il toute sa case pour les corps (isCollisionShapeFullBlock) ?
pub fn full_block(b: B, m: u8) -> bool {
    solid(b, m) && boxes(b, m, true, |_, _| AIR) == [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
}

/// Le dessus du bloc est-il plein, de quoi porter une porte ou un feu (isFaceSturdy vers le haut) ? Un bloc plein,
/// un demi-bloc du haut, une marche renversee, une trappe fermee en haut ; pas une palissade ni une chaine.
pub fn sturdy_up(b: B, m: u8) -> bool {
    // La boue porte ce qu'on pose dessus comme un bloc plein (son support reste plein).
    b == DORO
        || solid(b, m) && b != CACTUS && boxes(b, m, true, |_, _| AIR).iter().any(|x| x[0] == 0.0 && x[2] == 0.0 && x[3] == 1.0 && x[4] == 1.0 && x[5] == 1.0)
}

/// Le bloc est-il massif, de quoi porter une banniere (BlockState.isSolid de Minecraft) ? Ce qui arrete les corps
/// sur un volume assez grand (0,729 de cote en moyenne : un demi-bloc, une trappe, une malle) ou assez haut (une
/// case : une palissade, une cloison, une chaine dressee) ; les bannieres et les dalles de pression aussi, qui ne
/// retiennent pourtant rien ; jamais l'echelle de corde.
pub fn massive(b: B, m: u8) -> bool {
    if is_banner(b) || is_plate(b) || crate::woods::is_sign(b) {
        return true;
    }
    if b == ROPE_LADDER || !solid(b, m) {
        return false;
    }
    let all = boxes(b, m, true, |_, _| AIR);
    let Some(first) = all.first() else { return shape(b) == Shape::Cube };
    let k = all.iter().fold(*first, |a, x| [a[0].min(x[0]), a[1].min(x[1]), a[2].min(x[2]), a[3].max(x[3]), a[4].max(x[4]), a[5].max(x[5])]);
    let size = [k[3] - k[0], k[4] - k[1], k[5] - k[2]];
    (size[0] + size[1] + size[2]) / 3.0 >= 0.729 || size[1] >= 1.0
}

/// La sorte de modele d'un bloc de forme `Model` (une forme de `copper`) : la chaine, le tsuri-doro ou le
/// hiraishin, de fer ou d'akagane.
pub fn model_kind(b: B) -> u8 {
    match b {
        IRON_CHAIN => crate::copper::CHAIN,
        LANTERN | crate::tamashii::TORO => crate::copper::LANTERN,
        RYU_TAMA => crate::copper::EGG,
        _ if crate::jubako::is(b) => crate::copper::JUBAKO,
        _ if crate::dokuro::is(b) => crate::copper::SKULL,
        crate::shakujo::SHAKUJO => crate::copper::SHAKUJO,
        WISTERIA => crate::copper::GLYCINE,
        crate::glycine::BUD => crate::copper::GLYCINE_BUD,
        crate::kanju::KANJU => crate::copper::KANJU,
        crate::shiren::KAKU => crate::copper::CORE,
        crate::tsuika::MICHI => crate::copper::PATH,
        crate::jingu::DAIZA => crate::copper::DAIZA,
        TOISHI => crate::copper::GRINDSTONE,
        crate::umihotaru::UMIHOTARU => crate::copper::PICKLE,
        STALACTITE | crate::kanketsu::TOGE => crate::copper::DRIPSTONE,
        CRYSTAL | crate::suisho::BUD_S | crate::suisho::BUD_M | crate::suisho::BUD_L => crate::copper::BUD + crate::suisho::stage(b).unwrap_or(0),
        _ => crate::copper::form(b).unwrap_or(crate::copper::ROD),
    }
}

/// Une chaine, de fer ou d'akagane.
pub fn is_chain(b: B) -> bool {
    shape(b) == Shape::Model && model_kind(b) == crate::copper::CHAIN
}

/// Un tsuri-doro, de fer ou d'akagane.
pub fn is_lantern(b: B) -> bool {
    shape(b) == Shape::Model && model_kind(b) == crate::copper::LANTERN
}

/// Un feuillage : celui d'un arbre de n'importe quelle essence. Il laisse passer un peu de
/// lumiere, ne cache pas ses voisins, se coupe a la cisaille et porte la neige.
pub fn foliage(b: B) -> bool {
    crate::woods::is_leaves(b)
}

/// Ce qui se pose par une a quatre pieces tournees dans une case : les petales, les nobana, la litiere ochiba.
pub fn segmented(b: B) -> bool {
    crate::flowers::petals(b) || b == OCHIBA
}

/// La glissance d'un bloc (Block.getFriction) : 0,98 pour la glace et la glace tassee, 0,989 pour la glace bleue,
/// 0,8 pour le mochi (le bloc de slime), 0,6 sinon.
pub fn friction(b: B) -> f32 {
    match b {
        ICE | crate::kori::ASSHUKU => 0.98,
        crate::kori::AOGORI => 0.989,
        MOCHI_BLOCK => 0.8,
        _ => 0.6,
    }
}

/// Ce a quoi l'on grimpe (l'etiquette `climbable`) : l'echelle de corde, les lianes tsuta et hozuki.
pub fn climbable(b: B) -> bool {
    matches!(b, ROPE_LADDER | TSUTA | HOZUKI | HOZUKI_PLANT | crate::ashiba::ASHIBA) || crate::yomi::is_vine(b)
}

/// Cube plein qui cache les faces voisines et bloque la lumiere.
pub fn opaque(b: B) -> bool {
    match fast(b) {
        Some((f, k)) => f.flags[k] & 0x80 != 0,
        None => opaque_slow(b),
    }
}

fn opaque_slow(b: B) -> bool {
    if crate::mods::is_mod_block(b) {
        return crate::mods::with(b, |d| !d.clear && d.shape != 1).unwrap_or(true);
    }
    shape(b) == Shape::Cube
        && !matches!(b, GLASS | DOOR | IRON_DOOR | PISTON_HEAD | SUNDIAL | ABYSS_PORTAL | MOCHI_BLOCK | MIZUAME_BLOCK | CACTUS | KAMA | HIRUGI_NE)
        && !foliage(b)
        && !crate::copper::is_grate(b)
        && crate::dyes::glass_color(b).is_none()
        && b != crate::suisho::KAGE_SHOJI
        && b != crate::kori::KONAYUKI
        && crate::portail::mene(b).is_none()
}

/// Attenuation supplementaire de la lumiere (15 = bloque tout).
pub fn opacity(b: B) -> u8 {
    match fast(b) {
        Some((f, k)) => f.flags[k] & 15,
        None => opacity_slow(b),
    }
}

fn opacity_slow(b: B) -> u8 {
    if crate::mods::is_mod_block(b) {
        return if opaque(b) { 15 } else { 0 };
    }
    match b {
        WATER => 2,
        _ if foliage(b) => 1,
        // Les racines du hirugi, ajourees, comme un feuillage.
        HIRUGI_NE => 1,
        // La neige poudreuse, comme un feuillage.
        crate::kori::KONAYUKI => 1,
        LAVA | crate::apport::NAPPE_PETROLE => 15,
        // Le kage-shōji laisse voir mais arrete la lumiere.
        crate::suisho::KAGE_SHOJI => 15,
        // Un toit de demi-tuiles fait de l'ombre ; le bloc prend alors la lumiere de ses voisins.
        _ if matches!(shape(b), Shape::Slab | Shape::Stairs) => 15,
        _ if opaque(b) => 15,
        _ => 0,
    }
}

/// La terre et ce qui en tient lieu (l'etiquette `dirt`) : ce qui porte les pousses, les fleurs, les champignons
/// geants, et que l'humus fuyodo recouvre au pied des sugi geants.
pub fn is_dirt(b: B) -> bool {
    matches!(b, GRASS | DIRT | SNOW | MOSS | HAIGOKE | NE_TSUCHI | DORO | DORO_NE | ARETSUCHI | FUYODO | KINSHI) || crate::apport::terre(b)
}

/// Lumiere emise par le bloc (0..=15).
/// Ce que l'eau et la lave emportent en coulant (l'etiquette `washed_away_by_fluids` de Minecraft) : herbes,
/// fleurs, pousses, cultures, lanternes, fils, leviers, relais, rails, cordes, toile, tatami...
pub fn washed_away(b: B) -> bool {
    matches!(
        b,
        TALLGRASS | FLOWER | SAPLING | WHEAT | CARROT | SOY | KABU | KOKEMOMO | KAGARI_NAE | UTSUBO_NAE | STEM | SUIKA_STEM | TEA | LOTUS | TORCH | COPPER_TORCH | crate::tamashii::TORCH | crate::tsuika::DODAN | SIGTORCH | WIRE | LEVER | BUTTON | REPEATER | COMPARATOR
            | RAIL | POWERED_RAIL | DETECTOR_RAIL | ACTIVATOR_RAIL | TRIPWIRE | HOOK | COBWEB | TATAMI | ONIBI | FIRE | REISHI
            | SHIITAKE | BENITENGU | SARU | CACTUS_FLOWER | SNOW_LAYER | TSUTA | HOZUKI | HOZUKI_PLANT | MOSS_CARPET | HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE
            | WARABI | KAYA | ZENMAI | KAREKI | SASA | KARESHIBA | KARE_SUSUKI | HOTARUBUKURO
    ) || is_button(b)
        || crate::flowers::any(b)
        || crate::apport::plante_de(b)
        || crate::apport::culture_de(b)
        || crate::apport::agee(b)
        || crate::apport::liane_de(b)
        || crate::dyes::carpet_color(b).is_some()
        || crate::woods::is_sapling(b)
        || crate::yomi::is_floor_plant(b)
        || crate::yomi::is_vine(b)
}

/// Ou un fluide peut couler : l'air, un fluide, ou ce qu'il emporte.
pub fn holds_fluid(b: B) -> bool {
    matches!(b, AIR | WATER | LAVA | crate::apport::NAPPE_PETROLE) || washed_away(b)
}

/// Stade d'une culture (riz, daikon, soja, tige de kabocha), de 0 a 7 comme dans Minecraft. La metadonnee
/// porte le stade avec le bit 8 ; sans lui, c'est l'ancien format a 4 stades (0 a 3), lu comme 0, 2, 4, 7 :
/// une culture mure le reste.
pub fn crop_stage(m: u8) -> u8 {
    if m & 8 != 0 {
        m & 7
    } else {
        [0, 2, 4, 7][m.min(3) as usize]
    }
}

/// Metadonnee d'une culture au stade `stage` (0 a 7).
pub fn crop_meta(stage: u8) -> u8 {
    8 | stage.min(7)
}

/// Stade d'une culture mure.
pub const CROP_RIPE: u8 = 7;

/// La meta d'un feu de bois : son age. Celle d'un feu qui court dans l'herbe (voir `feu_d_herbe`) : d'ou le vent couche ses flammes, leur hauteur,
/// et s'il laisse ses voisins eclairer pour lui.
pub const FEU_AGE: u8 = 15;
const FEU_SOMBRE: u8 = 128;
/// Un cran de hauteur de ses flammes (m).
const FLAMME: f32 = 0.75;

/// Un feu dans l'herbe : des flammes de `haut` metres, que le vent couche vers `vers` (un huitieme de tour, de 0 a 7).
pub fn feu_d_herbe(haut: f32, vers: Option<u8>, sombre: bool) -> u8 {
    ((haut / FLAMME).round().clamp(1.0, 7.0) as u8) << 4 | vers.map_or(0, |v| v % 8 + 1) | if sombre { FEU_SOMBRE } else { 0 }
}

/// La hauteur de ses flammes (m), et vers ou le vent les couche ; None : un feu de bois.
pub fn flammes_d_herbe(m: u8) -> Option<(f32, Option<u8>)> {
    let n = m >> 4 & 7;
    (n > 0).then(|| (n as f32 * FLAMME, (m & 15).checked_sub(1)))
}

/// Lumiere emise, comme dans Minecraft : les blocs qui s'allument (four, gril, lanterne andon, lanterne
/// hitodama) n'eclairent qu'allumes ; les autres prennent la valeur de leur fiche (`props`).
pub fn emit(b: B, m: u8) -> u8 {
    if crate::mods::is_mod_block(b) {
        return crate::mods::with(b, |d| d.light.min(15)).unwrap_or(0);
    }
    match b {
        FURNACE | SMOKER | TATARA | LAMP | SIGTORCH if m & 1 == 0 => 0,
        // Des flammes basses eclairent moins.
        FIRE => if m & FEU_SOMBRE != 0 { 0 } else { flammes_d_herbe(m).map_or(15, |(h, _)| (9.0 + 1.5 * h).min(15.0) as u8) },
        // Sous sa croute, la lave luit de moins en moins.
        LAVA => [15, 13, 10, 7, 4][crate::liquide::croute(b, m) as usize],
        // Le foyer irori n'eclaire qu'allume (CampfireBlock.LIT) ; le tōrō de rappel selon sa charge.
        IRORI if m & 1 == 0 => 0,
        // Une piece eclaire de ce que rayonnent ses parties chaudes (voir `science`).
        crate::apport::PIECE => m & 15,
        crate::tamashii::IRORI | crate::tamashii::ANCHOR => crate::tamashii::emit(b, m).unwrap_or(0),
        // La liane hozuki n'eclaire que par ses lanternes mures (CaveVines.emission).
        HOZUKI | HOZUKI_PLANT if m & HOZUKI_LIT == 0 => 0,
        // L'ampoule d'akagane n'eclaire qu'allumee : 15, 12, 8 ou 4 selon sa patine (sa fiche).
        _ if crate::copper::is_bulb(b) && m & 1 == 0 => 0,
        // Les bougies : trois de lumiere chacune, allumees (CandleBlock.LIGHT_EMISSION).
        _ if is_candle(b) => if m & CANDLE_LIT != 0 { 3 * candle_count(m) } else { 0 },
        // L'autel des épreuves : 4 en attente ou endormi, 8 en eveil (TrialSpawnerState.lightLevel).
        crate::shiren::SHIREN if matches!(crate::shiren::look(m), crate::shiren::WAITING | crate::shiren::COOLDOWN) => 4,
        // Le kagami-mochi a la bougie, allumee (CandleCakeBlock).
        _ if crate::kagami::is(b) => crate::kagami::emit(b, m),
        // L'akari, de sa lumiere (LightBlock.LEVEL).
        _ if crate::kekkai::is(b) => crate::kekkai::emit(b, m),
        // Un kama de lave eclaire comme la lave.
        KAMA => if (m >> 2) & 3 == 1 && m & 3 > 0 { 15 } else { 0 },
        // Les umi-hotaru luisent dans l'eau.
        WATER => crate::umihotaru::of(b, m).map_or(0, |(n, wet)| crate::umihotaru::light(n, wet)),
        _ => crate::props::props(b).map_or(0, |p| p.light),
    }
}

/// La meta qui compte pour l'apparence d'un bloc : la plus petite qui lui donne les memes textures et la
/// meme lumiere. Deux blocs voisins de meme apparence peuvent etre dessines d'un seul tenant (pont Roblox).
pub fn look_meta(b: B, m: u8) -> u8 {
    static TABLE: std::sync::OnceLock<Vec<[u8; 256]>> = std::sync::OnceLock::new();
    if crate::mods::is_mod_block(b) {
        return 0;
    }
    let table = TABLE.get_or_init(|| {
        (0..crate::mods::FIRST_BLOCK)
            .chain(HIGH.start..HIGH_END)
            .chain(crate::apport::places())
            .map(|b| {
                let mut first: std::collections::HashMap<([Tile; 6], u8), u8> = std::collections::HashMap::new();
                let mut out = [0u8; 256];
                for m in 0..=255u8 {
                    let key = (std::array::from_fn(|f| tile(b, m, f)), emit(b, m));
                    out[m as usize] = *first.entry(key).or_insert(m);
                }
                out
            })
            .collect()
    });
    // Les blocs du jeu sont ranges a la suite : les premiers, puis ceux de `HIGH`.
    let jeu = crate::mods::FIRST_BLOCK as usize;
    let row = if b < crate::mods::FIRST_BLOCK {
        b as usize
    } else if let Some(k) = crate::apport::place(b) {
        jeu + (HIGH_END - HIGH.start) as usize + k
    } else {
        jeu + b.saturating_sub(HIGH.start) as usize
    };
    table.get(row).map_or(m, |r| r[m as usize])
}

/// Tuile de l'atlas pour une face. Faces : 0 +X, 1 -X, 2 +Y, 3 -Y, 4 +Z, 5 -Z.
pub fn tile(b: B, m: u8, f: usize) -> Tile {
    // Un bloc decrit par ses donnees (pays, mod) : dessus, cotes, dessous.
    if crate::mods::is_mod_block(b) {
        return crate::mods::with(b, |d| d.tiles[match f {
            2 => 0,
            3 => 2,
            _ => 1,
        }])
        .unwrap_or(t::WHITE);
    }
    // Les blocs seuls des autres pays.
    if let Some(tile) = crate::apport::tile(b, m, f) {
        return tile;
    }
    // Les bois : troncs (debout ou couches), planches, feuillages et pousses de chaque essence.
    if let Some(tile) = crate::woods::tile(b, m, f) {
        return tile;
    }
    // Les portails entre pays.
    if let Some(tile) = crate::portail::tile(b) {
        return tile;
    }
    // Les blocs de Yomi.
    if let Some(tile) = crate::yomi::tile(b, m, f) {
        return tile;
    }
    // Les blocs des âmes.
    if let Some(tile) = crate::tamashii::tile(b, m, f) {
        return tile;
    }
    // Les blocs de G7.
    if let Some(tile) = crate::tsuika::tile(b, m, f) {
        return tile;
    }
    // Le hoshi-momen (G10).
    if let Some(tile) = crate::momen::tile(b, m, f) {
        return tile;
    }
    // Les blocs de commande (G17).
    if let Some(tile) = crate::meirei::tile(b, m, f) {
        return tile;
    }
    // Une pierre a ishi-mushi a l'air de sa pierre hote.
    if let Some(h) = crate::mushi::host(b) {
        return tile(h, 0, f);
    }
    // Les familles de pierre : leurs tuiles, ou celles du bloc d'avant dont elles reprennent l'aspect.
    // Le pilier de jade lilas montre ses bouts selon son axe, comme un tronc.
    if b == crate::ishi::block(crate::ishi::JADE_PILIER) {
        return if crate::woods::log_end(m, f) { t::JADE_PILIER } else { t::JADE_PILIER + 1 };
    }
    if crate::ishi::is_pillar(b) {
        let fam = crate::ishi::of(b).map_or(0, |x| x.0);
        return crate::ishi::FAMS[fam].tiles[if crate::woods::log_end(m, f) { 0 } else { 1 }];
    }
    if let Some((fam, form)) = crate::ishi::of(b) {
        return if crate::ishi::FAMS[fam].tiles[0] != 0 { crate::ishi::tile(fam, f) } else if form == crate::ishi::BLOCK { 0 } else { tile(material(b), 0, f) };
    }
    match b {
        STONE => t::STONE,
        GRASS => match f {
            2 => t::GRASS_TOP,
            3 => t::DIRT,
            _ => t::GRASS_SIDE,
        },
        DIRT => t::DIRT,
        COBBLE => t::COBBLE,
        BEDROCK => t::BEDROCK,
        WATER => t::WATER,
        LAVA => t::LAVA,
        SAND => t::SAND,
        AKASUNA => t::ISHI0 + 31,
        GRAVEL => t::GRAVEL,
        GOLD_ORE => {
            if m & 2 != 0 {
                t::ABYSS_GOLD
            } else if m & 1 == 1 {
                t::SLATE_ORE0 + 2
            } else {
                t::GOLD_ORE
            }
        }
        IRON_ORE => {
            if m & 1 == 1 {
                t::SLATE_ORE0 + 1
            } else {
                t::IRON_ORE
            }
        }
        COAL_ORE => {
            if m & 1 == 1 {
                t::SLATE_ORE0 + 0
            } else {
                t::COAL_ORE
            }
        }
        GLASS => t::GLASS,
        DIAMOND_ORE => {
            if m & 1 == 1 {
                t::SLATE_ORE0 + 3
            } else {
                t::DIAMOND_ORE
            }
        }
        VOLT_ORE => {
            if m & 1 == 1 {
                t::SLATE_ORE0 + 4
            } else {
                t::VOLT_ORE
            }
        }
        SNOW => match f {
            2 => t::SNOW,
            3 => t::DIRT,
            _ => t::SNOW_SIDE,
        },
        ICE => t::ICE,
        CRAFT => match f {
            2 => t::CRAFT_TOP,
            3 => t::PLANKS,
            _ => t::CRAFT_SIDE,
        },
        FURNACE => {
            if f == crate::ro::front(m) {
                if m & 1 == 1 {
                    t::FURNACE_ON
                } else {
                    t::FURNACE_FRONT
                }
            } else {
                t::FURNACE_SIDE
            }
        }
        TATARA => {
            if f == crate::ro::front(m) {
                t::KURA0 + 12 + (m & 1) as Tile
            } else if f == 2 || f == 3 {
                t::KURA0 + 15
            } else {
                t::KURA0 + 14
            }
        }
        CHEST | TRAPPED_CHEST => {
            let k = if b == CHEST { 0 } else { 4 };
            let front = [0usize, 1, 4, 5][crate::kura::facing(m)];
            t::KURA0 + k + if f == front { [0, 2, 1, 0][crate::kura::half(m) as usize] } else { 3 }
        }
        // Le shodana : ses six cases en facade, pleines ou vides ; des planches ailleurs.
        SHODANA => {
            if f == [0, 1, 4, 5][crate::shodana::facing(m)] {
                t::KURA0 + 64 + crate::shodana::filled(m) as Tile
            } else if f == 2 || f == 3 {
                t::KURA0 + 28
            } else {
                t::KURA0 + 29
            }
        }
        // Le kendai : sa tablette dessus, son socle dessous, le bois sur les flancs.
        KENDAI => t::KURA0
            + match f {
                2 => 30,
                3 => 56,
                _ => 31,
            },
        // La table du yumi-shi : plumes et fleches dessus, arcs en facade, carquois sur les flancs.
        YUMISHI => t::KURA0
            + match f {
                2 => 24,
                3 => 27,
                4 | 5 => 26,
                _ => 25,
            },
        // La kajiba : son enclume sur l'etabli, sa facade a outils devant et derriere, ses flancs, son pied.
        KAJIBA => t::KURA0
            + match f {
                2 => 20,
                3 => 23,
                4 | 5 => 22,
                _ => 21,
            },
        ISHIKIRI => t::KURA0
            + match f {
                2 => 16,
                3 => 18,
                _ => 17,
            },
        TARU => {
            let face = crate::kura::barrel_face(m);
            t::KURA0 + if f == face { 8 + (m & crate::kura::OPEN != 0) as Tile } else if f == face ^ 1 { 11 } else { 10 }
        }
        OBSIDIAN => t::OBSIDIAN,
        // Humide (meta 1 a 7), la terre labouree fonce.
        FARMLAND => {
            if f == 2 {
                if m > 0 {
                    t::FARMLAND_WET
                } else {
                    t::FARMLAND
                }
            } else {
                t::DIRT
            }
        }
        // Huit stades, quatre images : deux stades par image, la derniere pour la culture mure.
        WHEAT => t::WHEAT0 + [0, 0, 1, 1, 2, 2, 2, 3][crop_stage(m) as usize],
        CARROT => t::CARROT0 + [0, 0, 1, 1, 2, 2, 2, 3][crop_stage(m) as usize],
        SOY => t::SOY0 + [0, 0, 1, 1, 2, 2, 2, 3][crop_stage(m) as usize],
        // Le kabu : un age par image.
        KABU => t::FLORA2 + 31 + crop_stage(m).min(KABU_RIPE) as Tile,
        TEA => t::TEA0 + m.min(3) as Tile,
        // Accrochee a son fruit, la tige se courbe vers lui ; les deux tiges se ressemblent, comme dans Minecraft.
        STEM | SUIKA_STEM if m & STEM_ATTACHED != 0 => t::FLORA2 + 35,
        STEM | SUIKA_STEM => t::STEM0 + [0, 0, 1, 1, 2, 2, 2, 3][crop_stage(m) as usize],
        SUIKA => t::FLORA2 + 36 + matches!(f, 2 | 3) as Tile,
        KOKEMOMO => t::FLORA2 + 38 + m.min(3) as Tile,
        KAGARI_NAE => t::FLORA2 + 42 + m.min(1) as Tile,
        // Mure, la pousse d'utsubokazura a l'air de la plante.
        UTSUBO_NAE if m & 7 >= UTSUBO_RIPE => t::FLORA0 + 4 + (m & DOOR_UPPER != 0) as Tile,
        UTSUBO_NAE if m & DOOR_UPPER != 0 => t::FLORA2 + 48,
        UTSUBO_NAE => t::FLORA2 + 44 + (m & 7).min(3) as Tile,
        KABOCHA => {
            if f == 2 || f == 3 {
                t::KABOCHA_TOP
            } else {
                t::KABOCHA_SIDE
            }
        }
        // Le visage sur la face de son sens (DIRS4 : +x, -x, +z, -z ; faces 0, 1, 4, 5).
        CARVED_KABOCHA | KABOCHA_LANTERN => match f {
            2 | 3 => t::KABOCHA_TOP,
            _ if f == [0, 1, 4, 5][(m & 3) as usize] => {
                if b == KABOCHA_LANTERN {
                    t::KABOCHA_LIT
                } else {
                    t::KABOCHA_FACE
                }
            }
            _ => t::KABOCHA_SIDE,
        },
        BAMBOO => t::BAMBOO,
        TAKENOKO => t::TAKE0 + crate::woods::T_SAPLING,
        TSUTA => t::FLORA0 + 12,
        HOTARU => t::FLORA0 + 21,
        WARABI => t::FLORA0 + 22,
        KAYA => t::FLORA0 + 23 + (m & DOOR_UPPER != 0) as Tile,
        ZENMAI => t::FLORA0 + 25 + (m & DOOR_UPPER != 0) as Tile,
        KAREKI => t::FLORA0 + 27,
        SASA => t::FLORA0 + 28,
        KARESHIBA => t::FLORA0 + 29,
        KARE_SUSUKI => t::FLORA0 + 30,
        HOTARUBUKURO => t::FLORA0 + 31,
        SATSUKI | SATSUKI_HANA => t::FLORA1 + 2 * (b == SATSUKI_HANA) as Tile + (f != 2) as Tile,
        NE_TSUCHI => t::FLORA1 + 7,
        HIGENE => t::FLORA1 + 8,
        FUKI => t::FLORA1 + 9 + (m & DOOR_UPPER != 0) as Tile,
        // La feuille : son dessus en haut ; pendante, partout.
        AKITABUKI => t::FLORA1 + 11 + (f != 2 && crate::fuki::tilt(m) != crate::fuki::FULL) as Tile,
        AKITABUKI_E => t::FLORA1 + 13,
        KAKAO => t::FLORA1 + 14 + crate::kakao::age(m) as Tile,
        // Le saru-no-koshikake : son chapeau dessus, sa chair dessous et sur la tranche.
        SARU => t::FLORA2 + [50, 50, 49, 51, 50, 50][f.min(5)],
        HAIGOKE => t::FLORA2,
        HAIGOKE_SHIKI | HAIGOKE_SHIKI_UE => t::FLORA2 + 1,
        HAIGOKE_TARE => t::FLORA2 + 5 + (m & 1) as Tile,
        // Le coeur : ses bouts dans son axe, sa face ailleurs, selon qu'il est deracine, endormi ou eveille.
        KODAMA => t::FLORA2 + 7 + crate::kodama::state(m).min(2) as Tile + if crate::woods::log_end(m, f) { 3 } else { 0 },
        URUSHI_KAI => t::FLORA2 + 13,
        URUSHI => t::FLORA2 + 14,
        DORO => t::FLORA2 + 15,
        DORO_KATAME => t::FLORA2 + 16,
        HIRUGI_NE => t::FLORA2 + 17 + matches!(f, 2 | 3) as Tile,
        // Les racines boueuses se couchent comme une buche : leurs bouts dans leur axe.
        DORO_NE => t::FLORA2 + 19 + crate::woods::log_end(m, f) as Tile,
        HIRUGI_TSURI => t::FLORA2 + 21 + m.min(4) as Tile,
        ARETSUCHI => t::FLORA2 + 26,
        FUYODO | KINSHI => match f {
            2 => t::FLORA2 + 27 + 2 * (b == KINSHI) as Tile,
            3 => t::DIRT,
            _ => t::FLORA2 + 28 + 2 * (b == KINSHI) as Tile,
        },
        ONI_SHIITAKE | ONI_BENITENGU | KINOKO_E if m >> f & 1 != 0 => t::FLORA0 + 20,
        ONI_SHIITAKE => t::FLORA0 + 17,
        ONI_BENITENGU => t::FLORA0 + 18,
        KINOKO_E => t::FLORA0 + 19,
        HOZUKI => t::FLORA0 + 13 + (m & HOZUKI_LIT != 0) as Tile,
        HOZUKI_PLANT => t::FLORA0 + 15 + (m & HOZUKI_LIT != 0) as Tile,
        SATOKIBI => t::SATOKIBI,
        SHIITAKE => t::SHIITAKE,
        BENITENGU => t::BENITENGU,
        CACTUS_FLOWER => t::CACTUS_FLOWER,
        SNOW_LAYER => t::SNOW,
        KOMBU => t::KOMBU,
        AMAMO => t::AMAMO,
        UMIGAME_TAMAGO => t::UMIGAME_EGG + crate::umigame::hatch(m) as Tile,
        GAMA_TAMAGO => t::GAMA_TAMAGO,
        BAKU_TAMAGO => t::BAKU_TAMAGO + 2 * baku_cracks(m) as Tile + matches!(f, 2 | 3) as Tile,
        BONSHO => t::BONSHO + matches!(f, 2 | 3) as Tile,
        crate::chikuonki::CHIKUONKI => t::CHIKUONKI + (f == 2) as Tile,
        crate::haniwa::HANIWA => t::HANIWA + [0, 0, 1, 2, 0, 0][f.min(5)],
        crate::kagami::KAGAMI | crate::kagami::KAGAMI_ROSOKU => t::KAGAMI + [0, 0, 1, 3, 0, 0][f.min(5)],
        crate::kekkai::KEKKAI => t::KEKKAI_ICON,
        crate::kekkai::AKARI => t::AKARI_ICON,
        crate::hinagata::HINAGATA => t::HINAGATA + crate::hinagata::mode(m) as Tile,
        crate::hinagata::KUHAKU => t::KUHAKU_ICON,
        crate::kensa::KENSA => t::KENSA + crate::kensa::mode(m) as Tile,
        crate::kensa::SHIKEN => t::SHIKEN + (m & 3) as Tile,
        crate::kori::ASSHUKU => t::ASSHUKU,
        crate::kori::AOGORI => t::AOGORI,
        crate::kori::KONAYUKI => t::KONAYUKI,
        crate::maizokin::MAIZOKIN => t::MAIZOKIN + (m & 1) as Tile,
        crate::kurayami::FUIN => t::FUIN + (f != 2 && f != 3) as Tile,
        crate::shiren::SHIREN if f == 2 || f == 3 => t::SHIREN + 4,
        crate::shiren::SHIREN if crate::shiren::look(m) == crate::shiren::COOLDOWN => t::SHIREN + 3,
        crate::shiren::SHIREN if crate::shiren::ominous(m) => t::SHIREN + 2,
        crate::shiren::SHIREN => t::SHIREN + (crate::shiren::look(m) != crate::shiren::WAITING) as Tile,
        crate::shiren::HOKO if f == 2 || f == 3 => t::HOKO + 6,
        crate::shiren::HOKO => {
            let om = crate::shiren::vault_ominous(m);
            if f == [0, 1, 4, 5][(m & 3) as usize] {
                t::HOKO + 2 * om as Tile + (crate::shiren::vault_state(m) != crate::shiren::V_INACTIVE) as Tile
            } else {
                t::HOKO + 4 + om as Tile
            }
        }
        crate::shiren::KAKU => t::KAKU,
        crate::jingu::DAIZA => t::DAIZA + match f {
            2 => 1 + crate::jingu::has_eye(m) as Tile,
            3 => 3,
            _ => 0,
        },
        crate::kumiki::KUMIKI => {
            let front = crate::kumiki::front(m) as usize;
            t::KUMIKI + if f == front { 0 } else if f == (front ^ 1) { 2 } else { 1 }
        }
        crate::hakkutsu::HORI_SUNA | crate::hakkutsu::HORI_JARI => t::HORI + 4 * (b == crate::hakkutsu::HORI_JARI) as Tile + crate::hakkutsu::dusted(m) as Tile,
        // La face avant (celle de la meta) montre l'entree, coulante de miel quand il y en a cinq.
        BEE_NEST | BEEHIVE => {
            let nest = b == BEE_NEST;
            let front = [0usize, 1, 4, 5][(m & 3) as usize];
            if f == 2 || f == 3 {
                if nest { t::NEST_TOP } else { t::HIVE_TOP }
            } else if f == front {
                match (nest, honey(m) >= 5) {
                    (true, true) => t::NEST_FRONT_HONEY,
                    (true, false) => t::NEST_FRONT,
                    (false, true) => t::HIVE_FRONT_HONEY,
                    (false, false) => t::HIVE_FRONT,
                }
            } else if nest {
                t::NEST_SIDE
            } else {
                t::HIVE_SIDE
            }
        }
        WAX_BLOCK => t::WAX_BLOCK,
        SNOW_BLOCK => t::SNOW,
        // La botte de wara se couche comme un tronc (la botte de foin, RotatedPillarBlock).
        WARA => {
            if crate::woods::log_end(m, f) {
                t::WARA_TOP
            } else {
                t::WARA_SIDE
            }
        }
        NORI_BLOCK => {
            if f == 2 || f == 3 {
                t::NORI_BLOCK_TOP
            } else {
                t::NORI_BLOCK_SIDE
            }
        }
        KAMA => {
            if f == 2 {
                t::KAMA_TOP
            } else {
                t::KAMA_SIDE
            }
        }
        MOSS | MOSS_CARPET => t::MOSS,
        GLOW_MOSS => t::GLOW_MOSS,
        // La concretion : la pierre de shōnyū, en troncons qui s'affinent.
        STALACTITE => t::SHONYU,
        SLATE => t::SLATE,
        // Le cristal de roche et les pousses de suishō : leur cristal ; le bloc, la roche-mere, le kage-shōji.
        CRYSTAL | crate::suisho::BUD_S | crate::suisho::BUD_M | crate::suisho::BUD_L => t::SUISHO_CRYSTAL,
        crate::suisho::SUISHO_BLOCK => t::SUISHO_BLOCK,
        crate::suisho::BUDDING => t::BUDDING,
        crate::suisho::KAGE_SHOJI => t::KAGE_SHOJI,
        crate::goke::SUJI => t::SUJI,
        crate::kanketsu::TOGE => t::ISHI0 + 42,
        crate::kanketsu::FUNKI if f == 2 => t::FUNKI + 1,
        crate::kanketsu::FUNKI => t::FUNKI,
        crate::hachi::HACHI if f == 2 => t::HACHI + 1,
        crate::hachi::HACHI => t::HACHI,
        crate::ashiba::ASHIBA if f == 2 || f == 3 => t::ASHIBA,
        crate::ashiba::ASHIBA => t::ASHIBA + 1,
        // Le basalte se pose selon un axe, comme un tronc (G8).
        BASALT if crate::woods::log_end(m, f) => t::G8_TILES,
        BASALT => t::BASALT,
        COBWEB => t::COBWEB,
        LOTUS => t::LOTUS,
        SPAWNER => t::SPAWNER,
        // Les mousses de Yomi : la mousse dessus, la roche dessous, la roche frangee de mousse sur les flancs.
        CRIMSON_MOSS => match f {
            2 => t::CRIMSON_MOSS,
            3 => t::ABYSS_ROCK,
            _ => t::YOMI0 + 1,
        },
        SOUL_SAND => t::SOUL_SAND,
        ONIBI => t::ONIBI,
        FIRE => t::FIRE,
        BONE_BLOCK => t::BONE_BLOCK,
        SATETSU => t::SATETSU,
        WISTERIA => t::GLYCINE,
        crate::hoiban::JISHAKU => t::JISHAKU + (f != 2 && f != 3) as Tile,
        // L'ezu-dai : son plateau a la carte, son flanc aux rouleaux, sa facade aux tiroirs.
        b if crate::sango::is(b) => t::SANGO + (b - crate::sango::START),
        crate::ryugu::TORO => t::RYUGU_TORO,
        crate::kaimen::KAIMEN | crate::kaimen::NURE => t::KAIMEN + (b - crate::kaimen::KAIMEN),
        crate::kanju::KANJU => t::KANJU + (m & crate::kanju::ACTIVE != 0) as Tile,
        crate::umihotaru::UMIHOTARU => t::UMIHOTARU + (f == 2) as Tile,
        crate::awa::ARDENT => t::ARDENT,
        crate::shonyu::SHONYU => t::SHONYU,
        crate::ezu::EZUDAI => {
            t::EZUDAI
                + match f {
                    2 => 0,
                    4 | 5 => 2,
                    _ => 1,
                }
        }
        crate::glycine::BUD if m >= crate::glycine::DEAD => t::GLYCINE + 2,
        crate::glycine::BUD => t::GLYCINE + 1,
        GATEWAY => t::GATEWAY,
        VERMILION => t::VERMILION,
        ENCHANT_TABLE => match f {
            2 => t::ENCHANT_TOP,
            3 => t::PLANKS,
            _ => t::ENCHANT_SIDE,
        },
        BOOKSHELF => match f {
            2 | 3 => t::PLANKS,
            _ => t::BOOKSHELF,
        },
        ANVIL => match m {
            0 => t::ANVIL,
            1 => t::ANVIL_CHIPPED,
            _ => t::ANVIL_DAMAGED,
        },
        YAKUEN => match f {
            2 => t::YAKUEN_TOP,
            3 => t::COBBLE,
            _ => t::YAKUEN,
        },
        REISHI => t::REISHI0 + [0, 1, 1, 2][m.min(3) as usize],
        MOCHI_BLOCK => t::MOCHI_BLOCK,
        WOOD_BUTTON => t::PLANKS,
        STONE_PLATE => t::STONE,
        LIGHT_PLATE => t::LIGHT_PLATE,
        HEAVY_PLATE => t::IRON_BLOCK,
        IRON_DOOR if m & DOOR_UPPER != 0 => t::IRON_DOOR_TOP,
        IRON_DOOR => t::IRON_DOOR,
        VOLT_ORE_LIT => {
            if m & 1 == 1 {
                t::VOLT_ORE_LIT_SLATE
            } else {
                t::VOLT_ORE_LIT
            }
        }
        MIZUAME_BLOCK => t::MIZUAME_BLOCK,
        TOISHI => match f {
            2 | 3 => t::TOISHI_TOP,
            _ => t::TOISHI,
        },
        PLANK_SLAB..=VERMILION_STAIRS => tile(material(b), 0, f),
        crate::kaseki::KASEKI_ITA => tile(PLANKS, 0, f),
        COPPER_BLOCK..crate::copper::END => crate::copper::tile(b, m, f),
        IRON_BARS => t::IRON_BARS,
        IRON_CHAIN => crate::copper::chain_tile(m, f, t::IRON_CHAIN, t::IRON_CHAIN_SIDE, t::IRON_BLOCK),
        LANTERN if f == 2 || f == 3 => t::IRON_BLOCK,
        LANTERN => t::LANTERN,
        COPPER_TORCH => t::COPPER_TORCH,
        TRAPDOOR => t::TRAPDOOR,
        IRON_TRAPDOOR => t::IRON_TRAPDOOR,
        PALISADE => t::PALISADE,
        KURO_FENCE => t::ISHI0 + 50,
        RYU_TAMA => t::RYU_TAMA,
        _ if crate::jubako::is(b) => t::JUBAKO + (b - crate::jubako::START),
        // Le crane : son visage (au sol, adosse), son crane nu ailleurs.
        _ if crate::dokuro::is(b) => {
            let base = if b == crate::dokuro::GASHA { t::DOKURO } else { t::HEADS + 3 * (b - crate::dokuro::HONE) };
            match (f == crate::dokuro::front(m), m & crate::dokuro::WALL != 0) {
                (true, false) => base,
                (true, true) => base + 1,
                _ => base + 2,
            }
        }
        crate::toro::KOBAN_BLOCK => t::TORO,
        crate::toro::TAMAHAGANE_BLOCK => t::TORO + 1,
        crate::toro::TORO => t::TORO + 2,
        crate::sasayaki::GOKE => t::SASAYAKI,
        crate::sasayaki::MIMI | crate::sasayaki::MIMI_CHOSEI => match f {
            2 => t::SASAYAKI + 1,
            3 => t::SASAYAKI,
            _ => t::SASAYAKI + 2,
        },
        crate::sasayaki::SAKEBI => match f {
            2 => t::SASAYAKI + 7,
            3 => t::SASAYAKI,
            _ => t::SASAYAKI + 6,
        },
        crate::sasayaki::HAHA => match f {
            2 => t::SASAYAKI + 8,
            3 => t::SASAYAKI,
            _ => t::SASAYAKI + 9,
        },
        // Le shinbitsu : sa face (son fermoir de jade) vers son regard.
        crate::shinbitsu::SHINBITSU => {
            if f == [0usize, 1, 4, 5][crate::kura::facing(m)] {
                t::SHINBITSU
            } else if f == 2 || f == 3 {
                t::SHINBITSU + 1
            } else {
                t::SHINBITSU + 2
            }
        }
        crate::shakujo::SHAKUJO => t::SHAKUJO,
        SHOJI => t::GLASS,
        ROPE_LADDER => t::LADDER,
        TATAMI => t::TATAMI,
        COMPOSTER => {
            if f != 2 {
                t::COMPOST_SIDE
            } else if m >= 8 {
                t::COMPOST_FULL
            } else if m > 0 {
                t::COMPOST_TOP
            } else {
                t::HOPPER_TOP
            }
        }
        SMOKER => {
            if f != crate::ro::front(m) {
                t::SMOKER_SIDE
            } else if m & 1 == 1 {
                t::SMOKER_ON
            } else {
                t::SMOKER_FRONT
            }
        }
        IRORI => {
            if f != 2 {
                t::IRORI_SIDE
            } else if m & 1 == 1 {
                t::IRORI_ON
            } else {
                t::IRORI_TOP
            }
        }
        TORCH => t::TORCH,
        WIRE => t::WIRE,
        LEVER => {
            if m & 1 == 1 {
                t::LEVER_ON
            } else {
                t::LEVER
            }
        }
        SIGTORCH => {
            if m & 1 == 1 {
                t::SIGTORCH_ON
            } else {
                t::SIGTORCH_OFF
            }
        }
        LAMP => {
            if m & 1 == 1 {
                t::LAMP_ON
            } else {
                t::LAMP_OFF
            }
        }
        EXPLOSIVE => t::EXPLOSIVE,
        // Le metier hataori : la chaine tendue sur sa face (celle de la meta), l'etoffe enroulee dessus.
        LOOM => match f {
            2 => t::LOOM_TOP,
            3 => t::PLANKS,
            _ if f == [0, 1, 4, 5][(m & 3) as usize] => t::LOOM_FRONT,
            _ => t::LOOM_SIDE,
        },
        // La banniere nobori : l'etoffe de sa couleur (ses motifs se peignent a part, voir le client).
        _ if is_banner(b) => t::DYED_WOOL + crate::dyes::banner_any(b).unwrap_or(0) as Tile,
        // Le futon : sa couette (les pieces de son dessin sont dans `parts`) ; la natte goza ; la cire des bougies.
        _ if crate::dyes::futon_color(b).is_some() => t::FUTON_QUILT + crate::dyes::futon_color(b).unwrap_or(0) as Tile,
        GOZA => t::GOZA,
        ROSOKU => t::ROSOKU,
        _ if crate::dyes::candle_color(b).is_some() => t::CANDLES + crate::dyes::candle_color(b).unwrap_or(0) as Tile,
        WOOL => t::DYED_WOOL,
        _ if crate::dyes::wool_color(b).is_some() => t::DYED_WOOL + crate::dyes::wool_color(b).unwrap_or(0) as Tile,
        _ if crate::dyes::wool_cut(b).is_some() => t::DYED_WOOL + crate::dyes::wool_cut(b).unwrap_or(0) as Tile,
        // Le mosen a le dessin de la fourrure de sa couleur ; la paroi et la cloison teintes, le meme papier.
        _ if crate::dyes::carpet_color(b).is_some() => t::DYED_WOOL + crate::dyes::carpet_color(b).unwrap_or(0) as Tile,
        _ if crate::dyes::glass_color(b).or(crate::dyes::pane_color(b)).is_some() => t::DYED_GLASS + crate::dyes::glass_color(b).or(crate::dyes::pane_color(b)).unwrap_or(0) as Tile,
        ABYSS_ROCK => t::ABYSS_ROCK,
        EMBER => t::EMBER,
        ABYSS_PORTAL => {
            if m & 2 != 0 {
                t::VEIL
            } else {
                t::ABYSS_PORTAL
            }
        }
        ZENITH_STONE => t::ZENITH_STONE,
        ZENITH_PORTAL => t::ZENITH_PORTAL,
        BRICK => t::BRICK,
        TALLGRASS => t::TALLGRASS,
        FLOWER => t::FLOWER,
        _ if crate::flowers::index(b).is_some_and(|i| i >= 12) => t::FLORA0 + crate::flowers::index(b).unwrap_or(0) as Tile - 12,
        _ if crate::flowers::index(b).is_some() => t::FLOWERS + crate::flowers::index(b).unwrap_or(0) as Tile,
        crate::flowers::UTSUBOKAZURA => t::FLORA0 + 4 + (m & crate::flowers::UPPER != 0) as Tile,
        _ if crate::flowers::tall(b) => t::TALL_FLOWERS + 2 * crate::flowers::tall_index(b).unwrap_or(0) as Tile + (m & crate::flowers::UPPER != 0) as Tile,
        crate::flowers::HANABIRA => t::PETALS + (m & 3) as Tile,
        // La litiere : une, deux, trois feuilles cote a cote, quatre a part.
        OCHIBA if m & 3 == 3 => t::OCHIBA4,
        OCHIBA => t::OCHIBA + (m & 3) as Tile,
        crate::flowers::NOBANA => t::FLORA0 + 6 + (m & 3) as Tile,
        crate::flowers::KUSUDAMA => t::FLORA0 + 10,
        GUNJO_ORE => t::GUNJO_ORE + (m & 1) as Tile,
        GUNJO_BLOCK => t::GUNJO_BLOCK,
        NENDO => t::NENDO,
        SUYAKI => t::SUYAKI,
        _ if crate::dyes::terracotta_color(b).is_some() => t::RAKU + crate::dyes::terracotta_color(b).unwrap_or(0) as Tile,
        _ if crate::dyes::glazed_color(b).is_some() => t::ARITA + crate::dyes::glazed_color(b).unwrap_or(0) as Tile,
        _ if crate::dyes::powder_color(b).is_some() => t::SHIKKUI_POWDER + crate::dyes::powder_color(b).unwrap_or(0) as Tile,
        _ if crate::dyes::concrete_any(b).is_some() => t::SHIKKUI + crate::dyes::concrete_any(b).unwrap_or(0) as Tile,
        CACTUS => t::CACTUS,
        IRON_BLOCK => t::IRON_BLOCK,
        COPPER_ORE => {
            if m & 1 == 1 {
                t::SLATE_COPPER_ORE
            } else {
                t::COPPER_ORE
            }
        }
        RAW_IRON_BLOCK => t::RAW_IRON_BLOCK,
        RAW_GOLD_BLOCK => t::RAW_GOLD_BLOCK,
        RAW_COPPER_BLOCK => t::RAW_COPPER_BLOCK,
        GOLD_BLOCK => t::GOLD_BLOCK,
        DIAMOND_BLOCK => t::DIAMOND_BLOCK,
        COAL_BLOCK => t::COAL_BLOCK,
        DOOR if m & DOOR_UPPER != 0 => t::DOOR_TOP,
        DOOR => t::DOOR,
        REPEATER => {
            if f == 2 {
                crate::apport::T_SCIENCE + crate::apport::S_RELAIS + (m & 16 != 0) as Tile
            } else {
                t::SLAB_SIDE
            }
        }
        COMPARATOR => {
            if f == 2 {
                crate::apport::T_SCIENCE + crate::apport::S_RELAIS + 2 + (m & 16 != 0) as Tile
            } else {
                t::SLAB_SIDE
            }
        }
        BUTTON => t::BUTTON,
        HOPPER => {
            if f == 2 {
                t::HOPPER_TOP
            } else {
                t::HOPPER_SIDE
            }
        }
        NOTE => {
            if f == 2 || f == 3 {
                t::NOTE_TOP
            } else {
                t::NOTE
            }
        }
        RAIL => {
            if m & 7 >= 2 {
                t::RAIL_CURVE
            } else {
                t::RAIL
            }
        }
        POWERED_RAIL => {
            if m & 8 != 0 {
                t::POWERED_RAIL_ON
            } else {
                t::POWERED_RAIL
            }
        }
        DETECTOR_RAIL => {
            if m & 8 != 0 {
                t::DETECTOR_RAIL_ON
            } else {
                t::DETECTOR_RAIL
            }
        }
        ACTIVATOR_RAIL => {
            if m & 8 != 0 {
                t::ACTIVATOR_RAIL_ON
            } else {
                t::ACTIVATOR_RAIL
            }
        }
        TRIPWIRE => t::ROPE,
        HOOK => t::HOOK,
        TARGET => t::TARGET,
        PLATE => t::PLATE,
        PISTON | STICKY_PISTON => {
            let front = (m & 7) as usize;
            if f == front {
                if m & 8 != 0 {
                    t::PISTON_OPEN
                } else if b == STICKY_PISTON {
                    t::STICKY_FACE
                } else {
                    t::PISTON_FACE
                }
            } else if f == front ^ 1 {
                t::PISTON_BACK
            } else {
                t::PISTON_SIDE
            }
        }
        PISTON_HEAD => {
            if m & 8 != 0 {
                t::STICKY_FACE
            } else {
                t::PISTON_FACE
            }
        }
        OBSERVER => {
            let front = (m & 7) as usize;
            if f == front {
                t::OBSERVER_FRONT
            } else if f == front ^ 1 {
                if m & 8 != 0 {
                    t::OBSERVER_BACK_ON
                } else {
                    t::OBSERVER_BACK
                }
            } else {
                t::OBSERVER_SIDE
            }
        }
        VOLT_BLOCK => {
            let plus = crate::signal::facing6(m);
            let face = [[1, 0, 0], [-1, 0, 0], [0, 1, 0], [0, -1, 0], [0, 0, 1], [0, 0, -1]][f.min(5)];
            crate::apport::T_SCIENCE + if face == plus { crate::apport::S_PLUS } else if face == crate::signal::neg(plus) { crate::apport::S_MOINS } else { crate::apport::S_BATTERIE }
        }
        SUNDIAL => {
            crate::apport::T_SCIENCE + if f == 2 { crate::apport::S_SOLAIRE } else { crate::apport::S_SOLAIRE_BORD }
        }
        ARTISAN => {
            if f == (m & 7) as usize {
                t::ARTISAN_FRONT
            } else if f == 2 {
                t::ARTISAN_TOP
            } else {
                t::ARTISAN_SIDE
            }
        }
        DROPPER | DISPENSER => {
            if f == (m & 7) as usize {
                if b == DISPENSER { t::DISPENSER_FRONT } else { t::DROPPER_FRONT }
            } else {
                t::DROPPER_SIDE
            }
        }
        _ => t::WHITE,
    }
}

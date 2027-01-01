//! Creatures : genres et caracteristiques communes au client et au serveur.
//! Les identifiants decrivent un comportement ; leur apparence est japonaise :
//! COW = cerf sika, PIG = sanglier, SHEEP = tanuki, CHICKEN = grue, ZOMBIE = oni,
//! SKELETON = samourai squelette, SPIDER = tsuchigumo, BOMBYX = lanterne hantee,
//! SHADE = yurei, BRAISIER = wanyudo, WYRM = Ryujin ; les montures : UMA = cheval, ROBA = ane, RABA = mulet,
//! KAMOSHIKA = lama, RAKUDA = chameau, HONE_UMA = cheval squelette, KUSARE_UMA = cheval zombie ; la mer : IKA = calmar,
//! HOTARU_IKA = calmar luisant.
use crate::items::{self, Id};

/// Le genre d'une creature (ou d'un vehicule, d'une entite technique) : voir `registre`.
pub type Espece = u32;

pub const COW: Espece = 0;
pub const PIG: Espece = 1;
pub const SHEEP: Espece = 2;
pub const CHICKEN: Espece = 3;
pub const ZOMBIE: Espece = 4;
pub const SKELETON: Espece = 5;
pub const SPIDER: Espece = 6;
/// Creature a spores qui explose pres du joueur.
pub const BOMBYX: Espece = 7;
/// Ombre qui se teleporte.
pub const SHADE: Espece = 8;
/// Esprit de feu volant de l'Abime.
pub const BRAISIER: Espece = 9;
/// Dragon du Zenith.
pub const WYRM: Espece = 10;
/// Chariot daihachi : roule sur les rails, se monte et se casse comme un objet. (11 est le modele du joueur.)
pub const CART: Espece = 12;
/// Villageois : paisible, il commerce. Son metier tient dans son age (0 a 4).
pub const VILLAGER: Espece = 13;
/// Mitsubachi, l'abeille.
pub const BEE: Espece = 14;
/// Fune, la barque de bois : elle flotte, se conduit et porte deux passagers.
pub const BOAT: Espece = 15;
/// L'okami (le loup de Minecraft) : sauvage, il chasse les tanuki et les samourais squelettes et se fache en
/// meute ; un os l'apprivoise une fois sur trois. Il suit alors son maitre, s'assied sur ordre, le defend.
pub const OKAMI: Espece = 16;
/// Le neko (le chat) : farouche, il s'approche du poisson cru et s'apprivoise une fois sur trois ; il suit son
/// maitre, dort sur son futon et lui laisse parfois un cadeau au matin ; la lanterne hantee le fuit.
pub const NEKO: Espece = 17;
/// L'uma (le cheval de Minecraft) : sauvage, il se laisse monter mais desarconne son cavalier tant qu'il ne lui
/// fait pas confiance ; apprivoise, il prend une selle et un bajo (armure), et saute d'autant plus haut que le
/// saut a ete prepare. Ses qualites (vie, vitesse, saut) lui sont propres et passent a ses petits.
pub const UMA: Espece = 18;
/// La roba (l'ane) : comme l'uma, plus lente, sans armure, mais elle porte une malle de quinze cases.
pub const ROBA: Espece = 19;
/// Le raba (le mulet), ne d'un uma et d'une roba : il porte une malle et ne se reproduit pas.
pub const RABA: Espece = 20;
/// La kamoshika (le lama) : un equide de bat qui ne se mene pas ; sa force (1 a 5) fixe la taille de sa malle
/// (3 cases par point) ; elle crache sur qui la frappe et sur les okami sauvages.
pub const KAMOSHIKA: Espece = 21;
/// Le rakuda (le chameau) : toujours apprivoise, deux places, un elan au lieu du saut ; il s'assied souvent.
pub const RAKUDA: Espece = 22;
/// Le hone-uma (le cheval squelette) : un uma d'os blanchis. Il ne nait que de la foudre, en piege : quatre
/// samourais squelettes en selle surgissent quand un joueur approche. Sauvage, il ne se laisse pas approcher ;
/// apprivoise (ceux du piege le sont), il se monte comme un uma et file sous l'eau sans couler.
pub const HONE_UMA: Espece = 23;
/// Le kusare-uma (le cheval zombie) : un uma pourrissant. Il nait la nuit dans les plaines, un oni en selle qui
/// tient un hoko de fer ; il brule au soleil sans bajo ; il s'apprivoise comme l'uma et mange le beni-tengu-take.
pub const KUSARE_UMA: Espece = 24;
/// Le karakuri, le golem d'akagane (CopperGolem) : une poupee mecanique nee d'une kabocha sculptee posee sur un
/// bloc d'akagane. Il porte ce qu'il trouve dans les tansu d'akagane jusqu'aux tansu de bois, verdit avec les
/// annees et, rokusho, finit en statue. Ses modeles suivants (25 a 28) sont ceux de ses quatre patines.
pub const KARAKURI: Espece = 25;
/// L'ika, le calmar (Squid) : il nage au hasard a coups de bras, fuit qui le frappe en crachant son encre sumi, et
/// etouffe hors de l'eau. (29 est le modele du radeau de bambou.)
pub const IKA: Espece = 30;
/// La hotaru-ika, le calmar luisant (GlowSquid) : l'ika des eaux noires des profondeurs. Elle luit, sauf cent ticks
/// apres un coup, et laisse son encre qui luit.
pub const HOTARU_IKA: Espece = 31;
/// Les poissons (AbstractFish) : le saba (la morue) et le sake (le saumon, en trois tailles) nagent en bancs et
/// fuient les joueurs ; le fugu (le poisson-globe) se gonfle quand on l'approche et pique.
pub const SABA: Espece = 32;
pub const SAKE: Espece = 33;
pub const FUGU: Espece = 34;
/// Le nettaigyo (le poisson tropical) : en bancs de sept, dans les eaux chaudes, a l'une des 3 072 robes de
/// `nettaigyo` ; son modele suit sa forme (36 la petite, 37 la grande).
pub const NETTAIGYO: Espece = 36;
pub const NETTAIGYO_LARGE: Espece = 37;
/// L'usagi (le lapin) : il va par bonds, fuit les joueurs, l'okami et les monstres, grignote les daikon murs ; six
/// robes selon son pays (`USAGI_ROBES`).
pub const USAGI: Espece = 38;
/// Le yagi (la chevre) : des Alpes ; il charge tete baissee ce qui l'approche, fait de grands sauts, perd ses cornes
/// contre la pierre et se trait ; deux sur cent crient (voir `yagi`).
pub const YAGI: Espece = 39;
/// L'umigame (la tortue de mer) : elle nage, revient pondre sur sa plage natale, et son petit laisse une ecaille en
/// grandissant (voir `umigame`).
pub const UMIGAME: Espece = 40;
/// Le panda, des forets de bambou : sept caracteres herites de ses parents (voir `panda`) ; il mange le bambou
/// assis, eternue petit, se roule, se couche, et riposte quand on le frappe. Ses modeles : debout (41), assis (42),
/// couche sur le dos (43).
pub const PANDA: Espece = 41;
pub const PANDA_SITTING: Espece = 42;
pub const PANDA_LYING: Espece = 43;
/// Le higuma, l'ours d'Hokkaido (l'ours blanc) : neutre, il defend ses oursons et se dresse avant de frapper (voir
/// `higuma`). Ses modeles : a quatre pattes (44), dresse (45).
pub const HIGUMA: Espece = 44;
pub const HIGUMA_STANDING: Espece = 45;
/// Le gama, la grenouille des marais : il saute, se nourrit de mochi, et pond son frai sur l'eau ; sa robe vient du
/// climat ou il a grandi (voir `gama`). L'otamajakushi, son tetard, nage comme un poisson et devient gama.
pub const GAMA: Espece = 46;
pub const OTAMA: Espece = 47;
/// La komori, la chauve-souris des grottes : elle vole au hasard et se suspend au plafond (voir `komori`). Ses
/// modeles : en vol (48), suspendue la tete en bas (49).
pub const KOMORI: Espece = 48;
pub const KOMORI_HANGING: Espece = 49;
/// Le koke-shika, le cerf moussu couvert de champignons (la vache-champignon) : beni-tengu-take ou shiitake
/// (voir `koke`).
pub const KOKE_SHIKA: Espece = 50;
/// Le baku, la grande bete ancienne qui renifle et fouille la terre (le renifleur) : il en deterre des graines
/// anciennes ; il pond un oeuf (voir `baku`). Ses modeles : debout (51), le museau dans la terre (52).
pub const BAKU: Espece = 51;
pub const BAKU_DIGGING: Espece = 52;
/// Le senzankō, le petit animal cuirasse des terres seches (le tatou) : il se roule en boule face au danger et perd
/// ses ecailles (voir `senzanko`). Ses modeles : debout (53), roule en boule (54).
pub const SENZANKO: Espece = 53;
pub const SENZANKO_ROLLED: Espece = 54;
/// Le kitsune, le renard roux ou blanc des forets et des neiges : il dort le jour, chasse la nuit, cueille les
/// baies et garde un objet en gueule (voir `kitsune`). Ses modeles : debout (55), endormi en boule (56), assis (57).
pub const KITSUNE: Espece = 55;
pub const KITSUNE_SLEEPING: Espece = 56;
pub const KITSUNE_SITTING: Espece = 57;
/// Le mejiro, l'oiseau compagnon (le perroquet) ; son modele en vol.
pub const MEJIRO: Espece = 58;
pub const MEJIRO_FLYING: Espece = 59;
/// Le yamaneko, le chat sauvage d'Iriomote (l'ocelot).
pub const YAMANEKO: Espece = 60;
/// L'iruka, le dauphin.
pub const IRUKA: Espece = 61;
/// L'osanshouo, la salamandre (l'axolotl) ; couche sur le flanc quand il fait le mort.
pub const OSANSHOUO: Espece = 62;
pub const OSANSHOUO_DEAD: Espece = 63;
/// L'omugai, le nautile : une monture sous l'eau.
pub const OMUGAI: Espece = 64;
/// Le kesaran-pasaran, la boule de duvet qui porte bonheur et rapporte les objets (l'allay).
pub const KESARAN: Espece = 65;
/// Le suna-oni, l'oni des sables (le husk) : ne brule pas au soleil, affame qui il frappe, redevient oni dans l'eau.
pub const SUNA_ONI: Espece = 66;
/// Le funayurei, le fantome des noyes (le drowned) : nage, lance son yari, brule au soleil ; l'oni noye le devient.
pub const FUNAYUREI: Espece = 67;
/// Le yuki-bushi, le samourai squelette des neiges (le stray) : ses fleches ralentissent.
pub const YUKI_BUSHI: Espece = 68;
/// Le doro-bushi, le samourai squelette des marais (le bogged) : 16 PV, fleches empoisonnees, des champignons
/// sur le casque, qu'on tond.
pub const DORO_BUSHI: Espece = 69;
/// Le kare-bushi, le samourai squelette desseche des dunes (le parched) : 16 PV, fleches de faiblesse, ne brule
/// pas au soleil.
pub const KARE_BUSHI: Espece = 70;
/// La jorogumo, l'araignee des galeries (l'araignee venimeuse) : petite, 12 PV, sa morsure empoisonne.
pub const JOROGUMO: Espece = 71;
/// Le nuppeppo, l'amas de chair qui saute (le slime) : de taille 1, 2 ou 4 (son etat), il se divise a sa mort.
pub const NUPPEPPO: Espece = 72;
/// Le yamauba, la sorciere des montagnes (la sorciere) : jette des fioles, en boit, resiste a la magie.
pub const YAMAUBA: Espece = 73;
/// L'ishi-mushi, le ver de pierre (le poisson d'argent) : 8 PV, loge dans les pierres, reveille ses freres.
pub const ISHI_MUSHI: Espece = 74;
/// Le makura-gaeshi, l'esprit des nuits sans sommeil (le fantome) : vole en cercle, pique sur qui ne dort pas.
pub const MAKURA: Espece = 75;
/// Le tsukimono, le villageois possede (le villageois zombie) : un oni qui garde son metier ; affaibli et nourri
/// d'une kin-ringo, il redevient villageois.
pub const TSUKIMONO: Espece = 76;
/// Le kodama, l'esprit des yanagi (le creaking) : le gardien que reveille le coeur de kodama ; fige sous le regard,
/// invulnerable tant que son coeur bat.
pub const KODAMA_MOB: Espece = 77;
/// Le kamaitachi, la belette du vent (le breeze) : il bondit autour de sa proie et lui souffle des rafales ; les tirs
/// rebondissent sur lui.
pub const KAMAITACHI: Espece = 78;
/// Le kusare-omugai, le nautile mort-vivant (zombie nautilus) : un omugai qui ne craint pas l'air mais brule au soleil ;
/// le funayurei arme d'un yari le monte parfois.
pub const KUSARE_OMUGAI: Espece = 79;
/// Le sango-omugai, le kusare-omugai des mers chaudes, couvert de corail (la variante corail du zombie nautilus).
pub const SANGO_OMUGAI: Espece = 80;
/// Le miira-rakuda, le rakuda momifie (camel husk) : le suna-oni des dunes le monte, un kare-bushi en croupe ; sans
/// cavalier, il se selle et se mene comme le rakuda.
pub const MIIRA_RAKUDA: Espece = 81;
/// Le shachihoko, la carpe a tete de tigre des toits des chateaux (le guardian) : il garde les palais engloutis,
/// charge un rayon sur sa proie et herisse ses epines.
pub const SHACHIHOKO: Espece = 82;
/// L'o-shachihoko, son aine (l'elder guardian) : plus grand, plus lent, il alourdit les bras de qui l'approche.
pub const O_SHACHIHOKO: Espece = 83;
/// L'io-mochi, le mochi de soufre des grottes d'io (le sulfur cube) : il saute au hasard, avale un bloc plein et en
/// prend la physique ; on le frappe alors comme un ballon. Gros ou petit (le petit est son « petit »).
pub const IO_MOCHI: Espece = 84;
/// Le modele de l'io-mochi qui a avale un bloc (son cadre, le bloc dedans).
pub const IO_MOCHI_FULL: Espece = 85;
/// Le Nio, gardien de fer des temples (l'iron golem) : il garde les villages, ecrase les monstres et lance en l'air
/// qui fache les villageois ; quatre blocs de fer et une kabocha sculptee l'eveillent.
pub const NIO: Espece = 86;
/// Le yuki-daruma, le bonhomme de neige coiffe d'une kabocha (le snow golem) : il lance des boules de neige aux
/// monstres et seme la neige sous ses pas ; deux blocs de neige et une kabocha sculptee l'eveillent.
pub const YUKI_DARUMA: Espece = 87;
/// Le modele du yuki-daruma sans sa kabocha.
pub const YUKI_DARUMA_BARE: Espece = 88;
/// Le gyoshonin, le marchand ambulant (le wandering trader) : il passe avec deux kamoshika, vend des articles rares
/// et rachete ce dont il a besoin, puis s'en va.
pub const GYOSHONIN: Espece = 89;
/// Le nobushi, bandit des montagnes (le pillard, Pillager) : 24 PV, il tire au dokyu a 8 blocs sur les joueurs, les
/// villageois, le Nio et le gyoshonin ; il va en bande, a la suite de son chef qui porte la hata dans son dos.
pub const NOBUSHI: Espece = 90;
/// Le modele du chef de bande, la hata des nobushi plantee dans le dos (son etat, bit 1).
pub const NOBUSHI_TAISHO: Espece = 91;
/// Le sanzoku, brigand a la hache (le vindicateur, Vindicator) : 24 PV, il fond sur les joueurs, les villageois et
/// le Nio et frappe de sa masakari de fer, qui abat les boucliers.
pub const SANZOKU: Espece = 92;
/// L'onmyoji renegat (l'evocateur, Evoker) : 24 PV, il fuit les joueurs a 8 blocs et jette ses sorts : trois
/// shikigami, les kiba qui sortent du sol, et le tanuki bleu qu'il fait rouge.
pub const ONMYOJI: Espece = 93;
/// Le shikigami, l'esprit de papier qu'appelle l'onmyoji (le vex) : 14 PV, il vole a travers les murs, un tanto a
/// la main, et se defait de lui-meme passe son temps.
pub const SHIKIGAMI: Espece = 94;
/// Les kiba, les crocs de l'onmyoji (les crocs d'evocateur, EvokerFangs) : ils sortent du sol, mordent de 6 et
/// rentrent. Ce n'est pas une creature : on ne la frappe pas, elle ne se sauve pas.
pub const KIBA: Espece = 95;
/// L'ushi-oni, le boeuf-demon des assaillants (le ravageur, Ravager) : 100 PV, 12 de coup ; pare au bouclier, il
/// est etourdi puis rugit et rejette tout autour de lui ; il brise les feuillages.
pub const USHI_ONI: Espece = 96;
/// Le gaki, l'affame de Yomi (le piglin zombifie, ZombifiedPiglin) : 20 PV, 2 d'armure, 5 de coup et un tachi d'or ;
/// neutre, il ne s'en prend qu'a qui le frappe, et toute la bande avec lui ; le feu ne le blesse pas.
pub const GAKI: Espece = 97;
/// L'okubi, la tete geante qui flotte dans Yomi (le ghast, Ghast) : 10 PV, 4 x 4 x 4 ; il crache une grosse boule de
/// feu qui explose, qu'un coup renvoie.
pub const OKUBI: Espece = 98;
/// Le modele de l'okubi qui va cracher (la bouche ouverte, les yeux rouges).
pub const OKUBI_FIRE: Espece = 99;
/// Le yogan-nuppeppo, l'amas de lave de Yomi (le cube de magma, MagmaCube) : un nuppeppo de braise, de taille 1, 2 ou
/// 4, 3 d'armure par taille, qui frappe de sa taille plus 2 ; il bondit quatre fois moins souvent mais plus haut,
/// nage dans la lave, et ne craint pas le feu.
pub const YOGAN_NUPPE: Espece = 100;
/// Le gashadokuro, le grand squelette noir des forteresses de Yomi (le squelette wither, WitherSkeleton) : 20 PV,
/// 2,4 blocs de haut, un katana de pierre (8 de coup) ; son coup fletrit (fletrissement, 10 s) ; le feu ne le
/// blesse pas.
pub const GASHADOKURO: Espece = 101;
/// Le modele du wanyudo embrase, qui va cracher ses boules de feu.
pub const WANYUDO_LIT: Espece = 102;
/// Le yama-inoshishi, le grand sanglier du bois de higanbana (le hoglin, Hoglin) : 40 PV, il charge le joueur et le
/// projette en l'air ; le lycoris rouge le fait s'accoupler ; hors de Yomi il devient tatari-gami.
pub const YAMA_INOSHISHI: Espece = 103;
/// Le tatari-gami, le sanglier maudit (le zoglin, Zoglin) : il s'en prend a tout ce qui vit ; un mort-vivant.
pub const TATARIGAMI: Espece = 104;
/// L'inoshishi-bito, le peuple sanglier de Yomi (le piglin, Piglin) : 16 PV, dokyu ou katana d'or ; il laisse en paix
/// qui porte de l'or, troque un lingot d'or contre ce qu'il a, chasse le yama-inoshishi ; hors de Yomi il devient gaki.
pub const INOSHISHI_BITO: Espece = 105;
/// L'inoshishi-musha, le guerrier des bastions (la brute piglin, PiglinBrute) : 50 PV, hache d'or, toujours hostile.
pub const INOSHISHI_MUSHA: Espece = 106;

/// Le yōgan-gani, le crabe de lave de Yomi (l'arpenteur, Strider) : 20 PV, il marche sur la lave et grelotte hors
/// d'elle ; le reishi le nourrit ; on le monte selle, le reishi au bout d'un baton a la main.
pub const YOGAN_GANI: Espece = 107;
/// Le modele du yōgan-gani qui grelotte, hors de la lave.
pub const YOGAN_GANI_COLD: Espece = 108;

/// La tama-mushi, le scarabee-joyau qui sort d'une perle d'esprit lancee (l'endermite, Endermite) : 8 PV, 2 de
/// morsure ; elle s'en va au bout de deux minutes, et le yurei la chasse.
pub const TAMA_MUSHI: Espece = 109;

/// Le cristal reiseki (l'EndCrystal) : il soigne le Ryujin et eclate au moindre coup (voir le serveur, `ryujin`).
pub const REISEKI: Espece = 110;

/// La sazae-oni, l'oni de la coquille turban des cites de Takamagahara (le shulker, Shulker) : 30 PV, une boite
/// d'un bloc tenue au sol ; fermee, 20 d'armure et les fleches rebondissent ; ouverte, elle tire une balle qui suit
/// sa proie et la fait leviter (voir le serveur, `sazae`).
pub const SAZAE_ONI: Espece = 111;

/// Orochi, le serpent-dragon a trois tetes qu'eveillent trois cranes de gashadokuro sur quatre sable des ames (le
/// wither, WitherBoss) : 300 PV, 4 d'armure ; il vole, crache des cranes qui explosent et fletrissent, et casse les
/// blocs autour de lui quand on le blesse (voir le serveur, `orochi`).
pub const OROCHI: Espece = 112;
/// L'etat visible d'Orochi sous son armure (sous la moitie de sa vie) ; de 1 a 220, son eveil.
pub const OROCHI_ARMORED: i16 = 300;

/// Kuraoni, l'oni aveugle des abimes qu'appelle le sakebi-goke (le gardien, Warden) : 500 PV, 30 de coup, 0,9 x 2,9 ;
/// il entend, flaire, rugit, et crie a travers les murs (voir le serveur, `kuraoni`).
pub const KURAONI: Espece = 113;
/// Le yoroi-kake, le porte-armure (l'armor stand) : immobile, il porte ce qu'on lui donne (voir `yoroikake`).
pub const YOROI_KAKE: Espece = 114;
/// Le zabuton pose, le coussin ou l'on s'assied (voir `zabuton`) ; son etat est sa couleur.
pub const ZABUTON: Espece = 115;
/// G10 : l'ittan-momen, le rouleau d'etoffe volant (le ghast heureux) : il nait d'un hoshi-momen regonfle, grandit a
/// la boule de neige, prend un furoshiki et porte quatre passagers (voir `momen` et le serveur, `ittan`).
pub const ITTAN_MOMEN: Espece = 116;
/// Les postures visibles de Kuraoni : l'etat vaut la posture plus les ticks ecoules (sortir de terre, y rentrer,
/// rugir, flairer, charger son cri).
pub const KURAONI_EMERGE: i16 = 1000;
pub const KURAONI_DIG: i16 = 2000;
pub const KURAONI_ROAR: i16 = 3000;
pub const KURAONI_SNIFF: i16 = 4000;
pub const KURAONI_SONIC: i16 = 5000;

/// Les montures qu'on mene d'un appat au bout d'un baton (ItemSteerable) : le sanglier et le yōgan-gani.
pub fn stick_steed(kind: Espece) -> bool {
    matches!(kind, PIG | YOGAN_GANI)
}

/// Le peuple sanglier de Yomi (AbstractPiglin) : l'inoshishi-bito et l'inoshishi-musha.
pub fn piglin_kind(kind: Espece) -> bool {
    matches!(kind, INOSHISHI_BITO | INOSHISHI_MUSHA)
}

/// Les nuppeppo, a taille (la classe Slime) : le nuppeppo et le yogan-nuppeppo.
pub fn nuppe_kind(kind: Espece) -> bool {
    matches!(kind, NUPPEPPO | YOGAN_NUPPE)
}

/// Les assaillants des villages (Raider) : ils ne se blessent pas entre eux.
pub fn raider(kind: Espece) -> bool {
    matches!(kind, NOBUSHI | SANZOKU | ONMYOJI | USHI_ONI | KITSUNE_TSUKI)
}

/// Les amis des assaillants (le tag illager_friends) : les crocs les epargnent.
pub fn raider_friend(kind: Espece) -> bool {
    raider(kind) || kind == SHIKIGAMI
}

/// Ce qui n'est qu'un effet, pas une creature : ni frappe, ni visee, ni sauvee.
pub fn spectral(kind: Espece) -> bool {
    kind == KIBA || crate::kazari::is(kind)
}

/// Le shachihoko et son aine (Guardian, ElderGuardian).
pub fn shachi_kind(kind: Espece) -> bool {
    matches!(kind, SHACHIHOKO | O_SHACHIHOKO)
}

/// Le rakuda et sa momie (Camel, CamelHusk).
pub fn camel_kind(kind: Espece) -> bool {
    matches!(kind, RAKUDA | MIIRA_RAKUDA)
}

/// L'omugai et ses morts-vivants (AbstractNautilus).
pub fn omugai_kind(kind: Espece) -> bool {
    matches!(kind, OMUGAI | KUSARE_OMUGAI | SANGO_OMUGAI)
}

/// Le nautile mort-vivant, nu ou couvert de corail (ZombieNautilus).
pub fn kusare_omugai(kind: Espece) -> bool {
    matches!(kind, KUSARE_OMUGAI | SANGO_OMUGAI)
}
/// Le modele du fugu gonfle (un modele seulement : il n'y a pas de genre 35).
pub const FUGU_PUFFED: Espece = 35;
/// Les chariots qui portent un bloc (les wagonnets derives de Minecraft) : le daihachi a malle (coffre de
/// 27 cases), le daihachi-entonnoir (tremie de 5 cases qui avale ce qui passe au-dessus), le daihachi a poudre
/// (explosif) et le kikansha, la locomotive a charbon. Aucun ne prend de passager. Les vehicules derives sont
/// numerotes a partir de 200 : en dessous, le numero d'une creature est aussi celui de son modele.
pub const CHEST_CART: Espece = 200;
pub const HOPPER_CART: Espece = 201;
pub const TNT_CART: Espece = 202;
pub const FURNACE_CART: Espece = 203;
/// Fune a malle : la barque, un coffre de 27 cases a l'arriere, une seule place.
pub const CHEST_BOAT: Espece = 204;
/// G17 : le meirei-guruma, le daihachi qui porte un bloc de commande (MinecartCommandBlock).
pub const GURUMA: Espece = 205;
/// Les vehicules d'Amerique : le canoe d'ecorce (deux places, plus vif que la fune), le chariot bache (deux betes
/// attelees, 54 cases, deux places), le bateau a aubes qui va et vient sur le fleuve, la locomotive et sa voiture.
pub const CANOE: Espece = 230;
pub const CHARIOT: Espece = 231;
/// Ce que l'on tient par les brancards (voir `portage::suivre`).
pub const BROUETTE: Espece = 228;
pub const CHARRETTE: Espece = 229;
pub const VAPEUR: Espece = 232;
pub const LOCOMOTIVE: Espece = 233;
pub const VOITURE: Espece = 234;
/// Ceux des deux rives (lot O12) : la montgolfiere, qui monte et suit le vent ; le canoe laque, le plus vif ; le
/// wagon-salon et ses quatre fauteuils ; la locomotive du Pacifique, qui tire huit wagons.
pub const MONTGOLFIERE: Espece = 235;
pub const CANOE_LAQUE: Espece = 236;
pub const WAGON_SALON: Espece = 237;
pub const LOCO_PACIFIQUE: Espece = 238;
/// La luge de la Suisse (lot M9) : une barque des neiges a deux places, qui file sur la neige et la glace.
pub const LUGE: Espece = 239;
/// Ceux des lignes de la Suisse (lots G8, G9, M10) : la diligence postale, le siege et la cabine d'un cable, la
/// locomotive a cremaillere, chaudiere penchee.
pub const POSTALE: Espece = 240;
pub const TELESIEGE: Espece = 241;
pub const CABINE: Espece = 242;
pub const CREMAILLERE: Espece = 243;
/// Ceux des croises de la Suisse (lot M15) : le bob a quatre places, l'Express des cimes qui tire huit wagons meme
/// dans la pente, la grande cabine d'un cable de 160 blocs.
pub const BOB: Espece = 244;
pub const EXPRESS_CIMES: Espece = 245;
pub const GRANDE_CABINE: Espece = 246;
/// Les rames des vrais chemins de fer de la Terre : pour chacune, la motrice (elle a une cabine de conduite) et la
/// voiture. Le train de banlieue du Japon, celui des Etats-Unis, celui de la Suisse, le Shinkansen.
pub const RAMES: [[Espece; 2]; 4] = [[247, 248], [249, 250], [251, 252], [253, 254]];
pub const RAME_JAPON: usize = 0;
pub const RAME_USA: usize = 1;
pub const RAME_SUISSE: usize = 2;
pub const SHINKANSEN: usize = 3;
/// Un vehicule d'une de ces rames : laquelle, et est-ce une motrice.
pub fn rame(kind: Espece) -> Option<(usize, bool)> {
    let k = kind.checked_sub(RAMES[0][0]).filter(|k| *k < 8)? as usize;
    Some((k / 2, k % 2 == 0))
}
/// G17 : les entites techniques (voir `kazari`).
pub const SHIRUSHI: Espece = crate::kazari::SHIRUSHI;
pub const SAWARI: Espece = crate::kazari::SAWARI;
pub const KAZARI_BAN: Espece = crate::kazari::KAZARI_BAN;
pub const KAZARI_MONO: Espece = crate::kazari::KAZARI_MONO;
pub const KAZARI_MOJI: Espece = crate::kazari::KAZARI_MOJI;
/// G19 : les creatures de commande (voir `kyojin`).
pub const DAIDARABOTCHI: Espece = crate::kyojin::DAIDARABOTCHI;
pub const KITSUNE_TSUKI: Espece = crate::kyojin::KITSUNE_TSUKI;
pub const NOROI_GURUMA: Espece = crate::kyojin::NOROI_GURUMA;
pub const WARA_NINGYO: Espece = crate::kyojin::WARA_NINGYO;
/// G105 : les entités accrochées (voir `kakeru`).
pub const KAKEJIKU_E: Espece = crate::kakeru::KAKEJIKU;
pub const TOKONOMA_E: Espece = crate::kakeru::TOKONOMA;
pub const HOTARU_E: Espece = crate::kakeru::HOTARU;
pub const WYRM_HP: f64 = 200.0;

pub fn hostile(kind: Espece) -> bool {
    let kind = base(kind);
    (ZOMBIE..=WYRM).contains(&kind) || matches!(kind, SUNA_ONI | FUNAYUREI | YUKI_BUSHI | DORO_BUSHI | KARE_BUSHI | JOROGUMO | NUPPEPPO | YAMAUBA | ISHI_MUSHI | MAKURA | TSUKIMONO | KODAMA_MOB | KAMAITACHI | SHACHIHOKO | O_SHACHIHOKO | NOBUSHI | SANZOKU | ONMYOJI | SHIKIGAMI | USHI_ONI | GAKI | OKUBI | YOGAN_NUPPE | GASHADOKURO | YAMA_INOSHISHI | TATARIGAMI | INOSHISHI_BITO | INOSHISHI_MUSHA | TAMA_MUSHI | SAZAE_ONI | OROCHI | KURAONI | DAIDARABOTCHI | KITSUNE_TSUKI)
}

/// Le genre dont une creature de pays a le comportement (voir `betes`) ; les autres sont leur propre genre.
pub fn base(kind: Espece) -> Espece {
    if kind < crate::registre::PAYS {
        return kind;
    }
    crate::betes::fiche(kind).map_or(kind, |b| b.base)
}

/// Ce que le feu et la lave ne blessent pas (EntityType.fireImmune) : le wanyudo, le gaki, l'okubi.
pub fn fire_immune(kind: Espece) -> bool {
    matches!(kind, BRAISIER | GAKI | OKUBI | YOGAN_NUPPE | GASHADOKURO | YOGAN_GANI | OROCHI | KURAONI)
}

/// Les samourais squelettes, de toutes les sortes (AbstractSkeleton) : celui de partout, le yuki-bushi, le
/// doro-bushi et le kare-bushi.
pub fn bone_kind(kind: Espece) -> bool {
    matches!(kind, SKELETON | YUKI_BUSHI | DORO_BUSHI | KARE_BUSHI)
}

/// Le nuppeppo (Slime) : sa taille est son etat (1, 2 ou 4) ; sa boite fait 0,52 x taille de cote, ses PV le carre de
/// sa taille, ses coups sa taille (rien a la taille 1), sa vitesse 0,2 + 0,1 x taille (en blocs par seconde ici, a la
/// mesure de l'oni).
pub mod nuppe {
    /// La taille d'un nuppeppo d'apres son etat (1 au moins).
    pub fn size(state: i16) -> u8 {
        state.clamp(1, 127) as u8
    }
    pub fn hp(size: u8) -> f64 {
        (size as f64) * (size as f64)
    }
    pub fn damage(size: u8) -> f64 {
        if size > 1 {
            size as f64
        } else {
            0.0
        }
    }
    /// Le coup du yogan-nuppeppo : sa taille plus 2, meme le plus petit (MagmaCube.getAttackDamage).
    pub fn magma_damage(size: u8) -> f64 {
        size as f64 + 2.0
    }
    /// Son armure : 3 par taille (MagmaCube.setSize).
    pub fn magma_armor(size: u8) -> f64 {
        3.0 * size as f64
    }
    pub fn speed(size: u8) -> f64 {
        (0.2 + 0.1 * size as f64) * 2.4 / 0.23
    }
    /// Sa boite : demi-largeur et hauteur.
    pub fn dims(size: u8) -> (f64, f64) {
        (0.26 * size as f64, 0.52 * size as f64)
    }
}

/// Les araignees (la classe Spider) : la tsuchigumo et la jorogumo.
pub fn spider_kind(kind: Espece) -> bool {
    matches!(kind, SPIDER | JOROGUMO)
}

/// Les oni (la classe Zombie de Minecraft) : l'oni, le suna-oni, le funayurei.
pub fn oni_kind(kind: Espece) -> bool {
    matches!(kind, ZOMBIE | SUNA_ONI | FUNAYUREI | TSUKIMONO)
}

/// La fiche d'une espece : ses chiffres, ceux de son modele dans Minecraft (createAttributes, EntityType).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheet {
    /// Points de vie.
    pub hp: f64,
    /// Vitesse de marche, en blocs par seconde.
    pub speed: f64,
    /// Degats au contact (difficulte normale).
    pub melee: f64,
    /// Points d'armure.
    pub armor: f64,
    /// Portee de suivi (follow_range) : a quelle distance elle repere un joueur.
    pub follow: f64,
    /// Demi-largeur et hauteur de la boite de collision d'un adulte.
    pub size: (f64, f64),
}

const fn sh(hp: f64, speed: f64, melee: f64, armor: f64, follow: f64, size: (f64, f64)) -> Sheet {
    Sheet { hp, speed, melee, armor, follow, size }
}

/// Les fiches : le cerf (la vache), le sanglier (le cochon), le tanuki (le mouton), la grue (la poule), l'oni (le
/// zombie : 20 PV, 3 de degats, 2 d'armure, 35 blocs de suivi), le samourai squelette (le squelette), la
/// tsuchigumo (l'araignee : 16 PV, 2 de degats, 1,4 x 0,9), la lanterne hantee (le creeper), le yurei
/// (l'enderman : 40 PV, 7 de degats, 64 blocs, 2,9 de haut), le wanyudo (le blaze : 20 PV, 6 au contact,
/// 48 blocs), le Ryujin (le dragon : 200 PV), le villageois, la mitsubachi (l'abeille : 10 PV, 2 de piqure).
/// Les animaux gardent la taille de leur dessin.
pub fn sheet(kind: Espece) -> Sheet {
    if let Some(b) = crate::betes::fiche(kind) {
        let s = sheet(b.base);
        return Sheet { hp: b.hp, speed: s.speed * b.pas, melee: if b.degats > 0.0 { b.degats } else { s.melee }, size: b.taille, ..s };
    }
    match kind {
        COW => sh(10.0, 1.2, 0.0, 0.0, 16.0, (0.4, 1.5)),
        PIG => sh(10.0, 1.3, 0.0, 0.0, 16.0, (0.42, 0.95)),
        SHEEP => sh(8.0, 1.2, 0.0, 0.0, 16.0, (0.32, 0.95)),
        CHICKEN => sh(4.0, 1.0, 0.0, 0.0, 16.0, (0.22, 1.3)),
        ZOMBIE | SUNA_ONI | FUNAYUREI | TSUKIMONO => sh(20.0, 2.4, 3.0, 2.0, 35.0, (0.3, 1.95)),
        SKELETON | YUKI_BUSHI => sh(20.0, 2.0, 0.0, 0.0, 16.0, (0.3, 1.99)),
        DORO_BUSHI | KARE_BUSHI => sh(16.0, 2.0, 0.0, 0.0, 16.0, (0.3, 1.99)),
        SPIDER => sh(16.0, 3.2, 2.0, 0.0, 16.0, (0.7, 0.9)),
        JOROGUMO => sh(12.0, 3.2, 2.0, 0.0, 16.0, (0.35, 0.5)),
        // Le nuppeppo de taille 1 : ses chiffres suivent sa taille (`nuppe`).
        NUPPEPPO => sh(1.0, 3.1, 0.0, 0.0, 16.0, (0.26, 0.52)),
        YAMAUBA => sh(26.0, 2.0, 0.0, 0.0, 16.0, (0.3, 1.95)),
        // Le poisson d'argent : 8 PV, vitesse 0,25, 1 de morsure, 0,4 x 0,3.
        ISHI_MUSHI => sh(8.0, 2.6, 1.0, 0.0, 16.0, (0.2, 0.3)),
        // L'endermite : 8 PV, vitesse 0,25, 2 de morsure, 0,4 x 0,3.
        TAMA_MUSHI => sh(8.0, 2.6, 2.0, 0.0, 16.0, (0.2, 0.3)),
        // Le cristal de l'End : 2 x 2, immobile.
        REISEKI => sh(1.0, 0.0, 0.0, 0.0, 0.0, (1.0, 2.0)),
        // Le shulker : 30 PV, immobile, un bloc de cote ; son armure fermee vient du serveur (`sazae`).
        SAZAE_ONI => sh(30.0, 0.0, 0.0, 0.0, 16.0, (0.5, 1.0)),
        OROCHI => sh(300.0, 0.0, 0.0, 4.0, 40.0, (0.45, 3.5)),
        // Le gardien : 500 PV, vitesse 0,3, 30 de coup, 24 blocs de suivi, 0,9 x 2,9.
        KURAONI => sh(500.0, 3.1, 30.0, 0.0, 24.0, (0.45, 2.9)),
        // Le porte-armure : 20 PV, immobile, 0,5 x 1,975.
        YOROI_KAKE => sh(crate::yoroikake::HP, 0.0, 0.0, 0.0, 0.0, (crate::yoroikake::HALF, crate::yoroikake::HEIGHT)),
        // Le coussin : 1 x 0,25, immobile ; un coup le defait.
        ZABUTON => sh(1.0, 0.0, 0.0, 0.0, 0.0, (crate::zabuton::HALF, crate::zabuton::HEIGHT)),
        // Le ghast heureux : 20 PV, 4 x 4 x 4 ; il vole (vitesse de vol 0,05 : voir le serveur, `ittan`).
        ITTAN_MOMEN => sh(20.0, 0.0, 0.0, 0.0, 16.0, (2.0, 4.0)),
        // Le fantome : 20 PV, 6 de morsure, 0,9 x 0,5 ; il vole (voir le serveur, `makura`).
        MAKURA => sh(20.0, 0.0, 6.0, 0.0, 64.0, (0.45, 0.5)),
        // Le creaking : 1 PV, vitesse 0,4, 3 de coup, 32 blocs, 0,9 x 2,7.
        KODAMA_MOB => sh(1.0, 4.2, 3.0, 0.0, 32.0, (0.45, 2.7)),
        // Le breeze : 30 PV, vitesse 0,63, 24 blocs, 0,6 x 1,77 ; il ne frappe pas, il souffle (voir `kamaitachi`).
        KAMAITACHI => sh(30.0, 6.6, 0.0, 0.0, 24.0, (0.3, 1.77)),
        BOMBYX => sh(20.0, 2.2, 0.0, 0.0, 16.0, (0.35, 1.3)),
        SHADE => sh(40.0, 3.0, 7.0, 0.0, 64.0, (0.3, 2.9)),
        BRAISIER => sh(20.0, 2.4, 6.0, 0.0, 48.0, (0.3, 1.8)),
        WYRM => sh(WYRM_HP, 4.0, 10.0, 0.0, 128.0, (1.5, 2.0)),
        CART => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.5, 0.75)),
        VILLAGER => sh(20.0, 1.0, 0.0, 0.0, 16.0, (0.3, 1.95)),
        // L'abeille vole a 4,44 × 0,6 (FlyingMoveControl).
        BEE => sh(10.0, 2.67, 2.0, 0.0, 16.0, (0.35, 0.6)),
        // Le loup : 8 PV (40 apprivoise), vitesse 0,3, 4 de morsure, 0,6 x 0,85.
        OKAMI => sh(8.0, 3.2, 4.0, 0.0, 16.0, (0.3, 0.85)),
        // Le chat : 10 PV, vitesse 0,3, 3 de griffes, 0,6 x 0,7.
        NEKO => sh(10.0, 3.2, 3.0, 0.0, 16.0, (0.3, 0.7)),
        // Le cheval : 1,4 x 1,6, sa vie et sa vitesse tirees a la naissance (voir `steed_stats`) ; l'ane, 1,5 de
        // haut ; le mulet, 1,6. La vitesse de marche est celle d'un attribut moyen (0,225 ; 0,175).
        UMA => sh(22.0, 2.2, 0.0, 0.0, 16.0, (0.7, 1.6)),
        ROBA => sh(22.0, 1.35, 0.0, 0.0, 16.0, (0.7, 1.5)),
        RABA => sh(22.0, 1.35, 0.0, 0.0, 16.0, (0.7, 1.6)),
        // Le lama : 0,9 x 1,87, 0,175 de vitesse, 40 blocs de suivi ; le chameau : 32 PV, 1,7 x 2,375, 0,09 de
        // vitesse (qu'il double en flanant).
        KAMOSHIKA => sh(22.0, 1.35, 0.0, 0.0, 40.0, (0.45, 1.87)),
        RAKUDA | MIIRA_RAKUDA => sh(32.0, 1.45, 0.0, 0.0, 16.0, (0.85, 2.375)),
        // Le shachihoko nage a 0,5 (9 blocs par seconde au plus), son aine a 0,3 ; ils frappent du rayon (6 et 8).
        SHACHIHOKO => sh(30.0, 9.0, 6.0, 0.0, 16.0, (0.425, 0.85)),
        O_SHACHIHOKO => sh(80.0, 5.4, 8.0, 0.0, 16.0, (0.99875, 1.9975)),
        // Le gros io-mochi : 8 PV, 0,98 de cote ; le petit, la moitie.
        IO_MOCHI => sh(8.0, 2.0, 0.0, 0.0, 16.0, (0.49, 0.98)),
        // Le golem de fer : 100 PV, 0,25 de vitesse (2,2 blocs par seconde, comme le karakuri a 0,2 pour 1,76), 15 de
        // base, 1,4 x 2,7.
        NIO => sh(100.0, 2.2, 15.0, 0.0, 16.0, (0.7, 2.7)),
        // Le golem de neige : 4 PV, 0,2 de vitesse, 0,7 x 1,9.
        YUKI_DARUMA => sh(4.0, 1.76, 0.0, 0.0, 16.0, (0.35, 1.9)),
        // Le marchand ambulant : 20 PV, 0,7 de vitesse (il flane a 0,35 : 2,2 blocs par seconde), 0,6 x 1,95.
        GYOSHONIN => sh(20.0, 2.2, 0.0, 0.0, 16.0, (0.3, 1.95)),
        // Le pillard : 24 PV, 0,35 de vitesse, 5 de coup, 32 blocs de suivi, 0,6 x 1,95.
        NOBUSHI => sh(24.0, 3.1, 5.0, 0.0, 32.0, (0.3, 1.95)),
        // Le vindicateur : 24 PV, 0,35 de vitesse, 5 de coup (plus sa hache), 12 blocs de suivi.
        SANZOKU => sh(24.0, 3.1, 5.0, 0.0, 12.0, (0.3, 1.95)),
        // L'evocateur : 24 PV, 0,5 de vitesse, 12 blocs de suivi.
        ONMYOJI => sh(24.0, 4.4, 0.0, 0.0, 12.0, (0.3, 1.95)),
        // Le vex : 14 PV, 4 de coup et son epee de fer (9), 0,4 x 0,8 ; il vole.
        SHIKIGAMI => sh(14.0, 4.4, 9.0, 0.0, 16.0, (0.2, 0.8)),
        // Les crocs : 0,5 x 0,8.
        KIBA => sh(1.0, 0.0, 6.0, 0.0, 0.0, (0.25, 0.8)),
        // Le ravageur : 100 PV, 0,3 de vitesse, 12 de coup, 32 blocs de suivi, 1,95 x 2,2.
        USHI_ONI => sh(100.0, 2.65, 12.0, 0.0, 32.0, (0.975, 2.2)),
        // Le piglin zombifie : 20 PV, 0,23 de vitesse, 5 de coup, 2 d'armure, 35 blocs de suivi, 0,6 x 1,95.
        GAKI => sh(20.0, 2.4, 5.0, 2.0, 35.0, (0.3, 1.95)),
        // Le ghast : 10 PV, 100 blocs de suivi, 4 x 4 (il vole : sa vitesse vient de ses elans).
        OKUBI => sh(10.0, 2.0, 0.0, 0.0, 100.0, (2.0, 4.0)),
        YOGAN_NUPPE => sh(1.0, 3.1, 0.0, 0.0, 16.0, (0.26, 0.52)),
        GASHADOKURO => sh(20.0, 2.0, 4.0, 0.0, 16.0, (0.35, 2.4)),
        YAMA_INOSHISHI | TATARIGAMI => sh(40.0, 3.1, 6.0, 0.0, 16.0, (0.7, 1.4)),
        // L'inoshishi-bito : 16 PV, 0,35 de vitesse, 5 d'attaque ; l'inoshishi-musha : 50 PV, 7 d'attaque.
        INOSHISHI_BITO => sh(16.0, 3.1, 5.0, 0.0, 16.0, (0.3, 1.95)),
        INOSHISHI_MUSHA => sh(50.0, 3.1, 7.0, 0.0, 16.0, (0.3, 1.95)),
        // Le yōgan-gani : 20 PV, 0,175 de vitesse (1,54 bloc par seconde), 0,9 x 1,7.
        YOGAN_GANI => sh(20.0, 1.54, 0.0, 0.0, 16.0, (0.45, 1.7)),
        // Le cheval squelette : 15 PV, 0,2 de vitesse ; le cheval zombie : 25 PV, (9 + 3 tirages) / 42,16 de vitesse
        // (0,249 en moyenne). Tous deux de la taille du cheval.
        HONE_UMA => sh(15.0, 1.95, 0.0, 0.0, 16.0, (0.7, 1.6)),
        KUSARE_UMA => sh(25.0, 2.43, 0.0, 0.0, 16.0, (0.7, 1.6)),
        // Le golem de cuivre : 12 PV, 0,2 de vitesse (1,76 bloc par seconde), 0,49 x 0,98.
        KARAKURI => sh(12.0, 1.76, 0.0, 0.0, 16.0, (0.245, 0.98)),
        // Le calmar et le calmar luisant : 10 PV, 0,8 x 0,8 ; ils nagent a leur rythme (voir `server::mobs::mer`).
        IKA | HOTARU_IKA => sh(10.0, 0.0, 0.0, 0.0, 16.0, (0.4, 0.8)),
        // Les poissons : 3 PV ; la morue 0,5 x 0,3, le saumon moyen 0,7 x 0,4, le poisson-globe degonfle
        // 0,35 x 0,35 (voir `fish_scale`).
        SABA => sh(3.0, 0.0, 0.0, 0.0, 16.0, (0.25, 0.3)),
        SAKE => sh(3.0, 0.0, 0.0, 0.0, 16.0, (0.35, 0.4)),
        FUGU => sh(3.0, 0.0, 0.0, 0.0, 16.0, (0.175, 0.35)),
        // Le poisson tropical : 0,5 x 0,4.
        NETTAIGYO => sh(3.0, 0.0, 0.0, 0.0, 16.0, (0.25, 0.4)),
        // Le lapin : 3 PV, vitesse 0,3, 0,4 x 0,5.
        USAGI => sh(3.0, 3.2, 0.0, 0.0, 16.0, (0.2, 0.5)),
        // La chevre : 10 PV, vitesse 0,2, 2 de charge, 0,9 x 1,3.
        YAGI => sh(10.0, 1.7, 2.0, 0.0, 16.0, (0.45, 1.3)),
        // La tortue : 30 PV, 1,2 x 0,4 ; lente a terre, vive dans l'eau (voir `server::mobs::umigame`).
        UMIGAME => sh(30.0, 0.31, 0.0, 0.0, 16.0, (0.6, 0.4)),
        // Le panda : 20 PV (10 pour le faible), vitesse 0,15 (0,07 pour le paresseux), 2 de degats (6 pour le
        // bagarreur), 1,3 x 1,25.
        PANDA => sh(20.0, 1.56, 2.0, 0.0, 16.0, (0.65, 1.25)),
        HIGUMA => sh(30.0, 2.5, 6.0, 0.0, 20.0, (0.7, 1.4)),
        GAMA => sh(10.0, 1.2, 0.0, 0.0, 16.0, (0.25, 0.5)),
        OTAMA => sh(6.0, 1.4, 0.0, 0.0, 16.0, (0.2, 0.3)),
        KOMORI => sh(6.0, 4.0, 0.0, 0.0, 16.0, (0.25, 0.9)),
        KOKE_SHIKA => sh(10.0, 1.2, 0.0, 0.0, 16.0, (0.4, 1.5)),
        // Le renifleur : 14 PV, vitesse 0,1, 1,9 x 1,75.
        BAKU => sh(14.0, 0.6, 0.0, 0.0, 16.0, (0.95, 1.75)),
        // Le tatou : 12 PV, vitesse 0,14, 0,7 x 0,65.
        SENZANKO => sh(12.0, 0.84, 0.0, 0.0, 16.0, (0.35, 0.65)),
        // Le renard : 10 PV, vitesse 0,3, 2 de morsure, 32 de suivi, 0,6 x 0,7.
        KITSUNE => sh(10.0, 1.8, 2.0, 0.0, 32.0, (0.3, 0.7)),
        MEJIRO => sh(6.0, 1.2, 3.0, 0.0, 16.0, (0.25, 0.9)),
        YAMANEKO => sh(10.0, 1.8, 3.0, 0.0, 16.0, (0.3, 0.7)),
        IRUKA => sh(10.0, 7.2, 3.0, 0.0, 16.0, (0.45, 0.6)),
        OSANSHOUO => sh(14.0, 6.0, 2.0, 0.0, 16.0, (0.375, 0.42)),
        OMUGAI => sh(15.0, 6.0, 3.0, 0.0, 16.0, (0.4375, 0.95)),
        // Le zombie nautilus : un dixieme plus vif.
        KUSARE_OMUGAI | SANGO_OMUGAI => sh(15.0, 6.6, 3.0, 0.0, 16.0, (0.4375, 0.95)),
        // L'allay : 20 PV, 0,35 x 0,6.
        KESARAN => sh(20.0, 1.6, 0.0, 0.0, 16.0, (0.175, 0.6)),
        CHEST_CART | HOPPER_CART | TNT_CART | FURNACE_CART | GURUMA | NOROI_GURUMA => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.5, 0.75)),
        // G19 : le geant (100 PV, 50 de coup, 3,6 x 12), l'illusionniste (32 PV, 18 blocs), le mannequin (20 PV).
        DAIDARABOTCHI => sh(100.0, 4.4, 50.0, 0.0, 16.0, (1.8, 12.0)),
        KITSUNE_TSUKI => sh(32.0, 4.4, 0.0, 0.0, 18.0, (0.3, 1.95)),
        WARA_NINGYO => sh(20.0, 0.0, 0.0, 0.0, 0.0, (0.3, 1.8)),
        // Les entites techniques n'ont pas de corps (la boite du sawari est dans ses donnees).
        SHIRUSHI..=KAZARI_MOJI | KAKEJIKU_E..=HOTARU_E => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.0, 0.0)),
        // La barque : 1,375 bloc de large, 0,5625 de haut.
        BOAT | CHEST_BOAT | CANOE | CANOE_LAQUE | LUGE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.6875, 0.5625)),
        BOB => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.6875, 0.7)),
        EXPRESS_CIMES => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.5, 1.3)),
        GRANDE_CABINE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (1.1, 2.4)),
        CHARIOT => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.95, 1.4)),
        BROUETTE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.35, 0.65)),
        CHARRETTE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.6, 1.15)),
        MONTGOLFIERE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.8, 1.2)),
        WAGON_SALON | LOCO_PACIFIQUE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.5, 1.2)),
        VAPEUR => sh(1.0, 0.0, 0.0, 0.0, 0.0, (2.5, 4.0)),
        TELESIEGE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.6, 1.8)),
        CABINE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.9, 2.3)),
        LOCOMOTIVE | VOITURE | CREMAILLERE | POSTALE => sh(1.0, 0.0, 0.0, 0.0, 0.0, (0.9, 2.4)),
        k if rame(k).is_some() => sh(1.0, 0.0, 0.0, 0.0, 0.0, (2.0, 3.4)),
        _ => sh(20.0, 4.0, 0.0, 0.0, 16.0, (0.3, 1.8)),
    }
}

/// Le nom d'une creature dans les messages de mort.
pub fn label(kind: Espece) -> String {
    if let Some(b) = crate::betes::fiche(kind) {
        return b.nom.to_string();
    }
    use crate::mobs as mk;
    match kind {
        mk::COW => "un cerf",
        mk::PIG => "un sanglier",
        mk::SHEEP => "un tanuki",
        mk::CHICKEN => "une grue",
        mk::ZOMBIE => "un oni",
        mk::SKELETON => "un samouraï squelette",
        mk::YUKI_BUSHI => "un yuki-bushi",
        mk::DORO_BUSHI => "un doro-bushi",
        mk::KARE_BUSHI => "un kare-bushi",
        mk::JOROGUMO => "une jorōgumo",
        mk::NUPPEPPO => "un nuppeppō",
        mk::YOGAN_NUPPE => "un yōgan-nuppeppō",
        mk::GASHADOKURO => "un gashadokuro",
        mk::YAMA_INOSHISHI => "un yama-inoshishi",
        mk::TATARIGAMI => "un tatari-gami",
        mk::INOSHISHI_BITO => "un inoshishi-bito",
        mk::INOSHISHI_MUSHA => "un inoshishi-musha",
        mk::YOGAN_GANI => "un yogan-gani",
        mk::YAMAUBA => "une yamauba",
        mk::ISHI_MUSHI => "un ishi-mushi",
        mk::TAMA_MUSHI => "une tama-mushi",
        mk::REISEKI => "un cristal reiseki",
        mk::SAZAE_ONI => "une sazae-oni",
        mk::OROCHI => "Orochi",
        mk::KURAONI => "Kuraoni",
        mk::MAKURA => "un makura-gaeshi",
        mk::TSUKIMONO => "un tsukimono",
        mk::SPIDER => "une tsuchigumo",
        mk::BOMBYX => "une lanterne hantée",
        mk::SHADE => "un yūrei",
        mk::KODAMA_MOB => "un kodama",
        mk::KAMAITACHI => "un kamaitachi",
        mk::BRAISIER => "un wanyūdō",
        mk::WYRM => "le Ryūjin",
        mk::VILLAGER => "un villageois",
        mk::BEE => "une mitsubachi",
        mk::OKAMI => "un ōkami",
        mk::NEKO => "un neko",
        mk::UMA => "un uma",
        mk::ROBA => "une roba",
        mk::RABA => "un raba",
        mk::KAMOSHIKA => "une kamoshika",
        mk::RAKUDA => "un rakuda",
        mk::HONE_UMA => "un hone-uma",
        mk::KUSARE_UMA => "un kusare-uma",
        mk::MIIRA_RAKUDA => "un miira-rakuda",
        mk::SHACHIHOKO => "un shachihoko",
        mk::O_SHACHIHOKO => "un o-shachihoko",
        mk::IO_MOCHI => "un io-mochi",
        mk::NIO => "un Nio",
        mk::NOBUSHI => "un nobushi",
        mk::SANZOKU => "un sanzoku",
        mk::ONMYOJI => "un onmyōji",
        mk::SHIKIGAMI => "un shikigami",
        mk::KIBA => "les kiba d'un onmyōji",
        mk::USHI_ONI => "un ushi-oni",
        mk::GAKI => "un gaki",
        mk::OKUBI => "un ōkubi",
        mk::YUKI_DARUMA => "un yuki-daruma",
        mk::GYOSHONIN => "un gyoshonin",
        mk::KARAKURI => "un karakuri",
        mk::IKA => "un ika",
        mk::HOTARU_IKA => "une hotaru-ika",
        mk::SABA => "un saba",
        mk::SAKE => "un sake",
        mk::FUGU => "un fugu",
        mk::NETTAIGYO => "un nettaigyo",
        mk::USAGI => "un usagi",
        mk::YAGI => "un yagi",
        mk::UMIGAME => "une umigame",
        mk::PANDA => "un panda",
        mk::HIGUMA => "un higuma",
        mk::GAMA => "un gama",
        mk::OTAMA => "un otamajakushi",
        mk::KOMORI => "une komori",
        mk::KOKE_SHIKA => "un koke-shika",
        mk::BAKU => "un baku",
        mk::SENZANKO => "un senzankō",
        mk::KITSUNE => "un kitsune",
        mk::MEJIRO => "un mejiro",
        mk::YAMANEKO => "un yamaneko",
        mk::IRUKA => "un iruka",
        mk::OSANSHOUO => "un ōsanshōuo",
        mk::OMUGAI => "un ōmugai",
        mk::KUSARE_OMUGAI => "un kusare-ōmugai",
        mk::SANGO_OMUGAI => "un sango-ōmugai",
        mk::KESARAN => "un kesaran-pasaran",
        mk::SUNA_ONI => "un suna-oni",
        mk::FUNAYUREI => "un funayūrei",
        mk::YOROI_KAKE => "un yoroi-kake",
        mk::ZABUTON => "un zabuton",
        mk::SHIRUSHI => "un shirushi",
        mk::SAWARI => "un sawari",
        mk::KAZARI_BAN | mk::KAZARI_MONO | mk::KAZARI_MOJI => "un kazari",
        mk::ITTAN_MOMEN => "un ittan-momen",
        mk::DAIDARABOTCHI => "un daidarabotchi",
        mk::KITSUNE_TSUKI => "un kitsune-tsuki",
        mk::NOROI_GURUMA => "un noroi-guruma",
        mk::WARA_NINGYO => "un wara-ningyō",
        mk::KAKEJIKU_E => "un kakejiku",
        mk::TOKONOMA_E => "une tokonoma",
        mk::HOTARU_E => "une hotaru-tokonoma",
        k if rame(k).is_some_and(|r| r.0 == SHINKANSEN) => "un Shinkansen",
        k if rame(k).is_some() => "un train",
        _ => "une créature",
    }
    .to_string()
}

/// Les petits que la tanpopo doree garde petits (AgeableMob, sauf l'etiquette `cannot_be_age_locked` : les chevaux
/// morts-vivants et les villageois).
pub fn age_lockable(kind: Espece) -> bool {
    let kind = base(kind);
    matches!(kind, COW | PIG | SHEEP | CHICKEN | BEE | OKAMI | NEKO | UMA | ROBA | RABA | KAMOSHIKA | RAKUDA | IKA | HOTARU_IKA | USAGI | YAGI | UMIGAME | PANDA | HIGUMA | OTAMA | KOKE_SHIKA | BAKU | SENZANKO | KITSUNE | YAMANEKO | IRUKA | OSANSHOUO | OMUGAI | IO_MOCHI | YOGAN_GANI | ITTAN_MOMEN)
}

/// Une creature de l'eau : elle nage, ne marche pas, et etouffe a l'air (WaterAnimal).
pub fn aquatic(kind: Espece) -> bool {
    matches!(kind, IKA | HOTARU_IKA | IRUKA | OSANSHOUO) || omugai_kind(kind) || is_fish(kind)
}

/// Un poisson (AbstractFish) : 3 PV, il frétille hors de l'eau et se prend au seau.
pub fn is_fish(kind: Espece) -> bool {
    matches!(kind, SABA | SAKE | FUGU | NETTAIGYO | OTAMA)
}

/// Un poisson de banc (AbstractSchoolingFish) et la taille de son banc au plus (le saba neuf, le sake sept).
pub fn school(kind: Espece) -> Option<usize> {
    match kind {
        SABA => Some(9),
        SAKE => Some(7),
        NETTAIGYO => Some(7),
        _ => None,
    }
}

/// La taille d'un poisson selon son etat : le sake petit, moyen ou grand (0,5, 1, 1,5), le fugu degonfle, a demi
/// ou tout gonfle (1, 1,4, 2 fois sa taille degonflee).
pub fn fish_scale(kind: Espece, state: i16) -> f64 {
    match (kind, state) {
        (SAKE, 0) => 0.5,
        (SAKE, 2) => 1.5,
        (FUGU, 1) => 1.4,
        (FUGU, 2) => 2.0,
        _ => 1.0,
    }
}

/// Un compagnon : il s'apprivoise, suit son maitre et s'assied sur ordre (TamableAnimal).
pub fn tamable(kind: Espece) -> bool {
    matches!(kind, OKAMI | NEKO | MEJIRO)
}

/// Les PV d'un okami apprivoise.
pub const OKAMI_TAME_HP: f64 = 40.0;

/// L'etat du yagi (`MobState`, gardee dans sa robe) : il crie, il a sa corne gauche, sa corne droite ; il baisse la
/// tete pour charger.
/// L'etat visible de l'umigame : elle porte ses oeufs, elle creuse son nid.
/// Les robes du gama (FrogVariant), selon le climat ou il a grandi : tempere (brun-orange), chaud (blanc creme),
/// froid (vert) ; son etat visible est sa robe.
pub mod gama {
    pub const TEMPERATE: u8 = 0;
    pub const WARM: u8 = 1;
    pub const COLD: u8 = 2;
}

/// Les couleurs du koke-shika : rouge (beni-tengu-take), brune (shiitake) ; son etat visible.
pub mod koke {
    pub const RED: u8 = 0;
    pub const BROWN: u8 = 1;
}

/// L'etat visible du baku (SnifferState) : il renifle l'air, il fouille, il se releve content.
pub mod baku {
    pub const SNIFFING: i16 = 1;
    pub const DIGGING: i16 = 2;
    pub const RISING: i16 = 4;
}

/// L'etat visible du kitsune : sa robe (bit 0 : blanche), il dort, il est assis, il guette sa proie.
/// L'etat visible du mejiro : sa robe (bits 0 a 2 : rouge, bleu, vert, bleu clair, gris), en vol, sur une epaule.
pub mod mejiro {
    pub const VARIANTS: u8 = 5;
    pub const ROBE: i16 = 7;
    pub const FLYING: i16 = 8;
    pub const PERCHED: i16 = 16;
    pub const SITTING: i16 = 32;
}

/// L'etat visible de l'osanshouo : sa robe (bits 0 a 2 : rose, brune, doree, cyan, bleue), il fait le mort.
pub mod osanshouo {
    pub const VARIANTS: u8 = 5;
    /// Les quatre robes qui naissent d'elles-memes ; la bleue ne vient que d'un accouplement (1 sur 1 200).
    pub const COMMON: u8 = 4;
    pub const BLUE: u8 = 4;
    pub const ROBE: i16 = 7;
    pub const DEAD: i16 = 8;
}

pub mod kitsune {
    pub const RED: u8 = 0;
    pub const SNOW: u8 = 1;
    pub const WHITE: i16 = 1;
    pub const SLEEPING: i16 = 2;
    pub const SITTING: i16 = 4;
    pub const CROUCHING: i16 = 8;
}

/// L'etat visible du senzankō : roule en boule.
pub mod senzanko {
    pub const ROLLED: i16 = 1;
}

/// L'etat visible de la komori : suspendue.
pub mod komori {
    pub const HANGING: i16 = 1;
}

/// L'etat visible du higuma : dresse sur ses pattes arriere.
pub mod higuma {
    pub const STANDING: i16 = 1;
}

pub mod umigame {
    pub const EGG: i16 = 1;
    pub const DIGGING: i16 = 2;
}

pub mod yagi {
    pub const SCREAMING: i16 = 1;
    pub const LEFT_HORN: i16 = 2;
    pub const RIGHT_HORN: i16 = 4;
    pub const RAM: i16 = 8;
}

/// Les robes de l'usagi (Rabbit.Variant) : chairo (brun), shiro (blanc), kuro (noir), buchi (blanc tache de noir),
/// kin (dore), goma (sel et poivre).
pub const USAGI_ROBES: [&str; 6] = ["chairo", "shiro", "kuro", "buchi", "kin", "goma"];

/// G23 : la robe du kubikiri-usagi, l'usagi tueur (Rabbit.Variant.EVIL, 99) : il ne nait que d'une commande.
pub const USAGI_KILLER: u8 = 99;
/// Son nom, quand il n'en a pas d'autre.
pub const USAGI_KILLER_NAME: &str = "Kubikiri-usagi";
/// G23 : l'usagi nomme ainsi porte une robe a part (le « Toast » de Minecraft).
pub const USAGI_TOAST: &str = "Toast";

/// La robe d'un usagi qui nait (Rabbit.getRandomRabbitVariant) : dans les neiges, shiro huit fois sur dix, sinon
/// buchi ; dans les dunes, kin ; ailleurs chairo (50 %), goma (40 %) ou kuro (10 %). `roll` va de 0 a 99.
pub fn usagi_robe(snowy: bool, desert: bool, roll: u32) -> u8 {
    match (snowy, desert, roll) {
        (true, _, r) => if r < 80 { 1 } else { 3 },
        (_, true, _) => 4,
        (_, _, r) if r < 50 => 0,
        (_, _, r) if r < 90 => 5,
        _ => 2,
    }
}

/// Les robes : celle de l'okami depend de son biome (gris des cedres, roux des cerisiers et des erables,
/// blanc des neiges) ; le neko en a onze.
pub const OKAMI_VARIANTS: u8 = 9;

/// G9 : les neuf robes de l'okami (WolfVariant), chacune de son pays (voir `server::mobs::climat`) ; les trois
/// premieres gardent leur numero d'avant.
pub mod okami_robe {
    pub const PALE: u8 = 0;
    pub const WOODS: u8 = 1;
    pub const SNOWY: u8 = 2;
    pub const ASHEN: u8 = 3;
    pub const BLACK: u8 = 4;
    pub const CHESTNUT: u8 = 5;
    pub const RUSTY: u8 = 6;
    pub const SPOTTED: u8 = 7;
    pub const STRIPED: u8 = 8;
}
pub const NEKO_VARIANTS: u8 = 11;

/// L'etat visible d'un compagnon (`MobState`) : assis, apprivoise, en colere, couche ; puis la couleur du collier
/// (4 bits, a partir de 16) et la robe (4 bits, a partir de 256).
pub mod pet {
    pub const SITTING: i16 = 1;
    pub const TAME: i16 = 2;
    pub const ANGRY: i16 = 4;
    pub const LYING: i16 = 8;

    pub fn pack(sitting: bool, tame: bool, angry: bool, lying: bool, collar: u8, variant: u8) -> i16 {
        let flag = |on: bool, bit: i16| if on { bit } else { 0 };
        flag(sitting, SITTING) | flag(tame, TAME) | flag(angry, ANGRY) | flag(lying, LYING) | ((collar as i16 & 15) << 4) | ((variant as i16 & 15) << 8)
    }

    pub fn collar(state: i16) -> u8 {
        ((state >> 4) & 15) as u8
    }

    pub fn variant(state: i16) -> u8 {
        ((state >> 8) & 15) as u8
    }

    /// L'armure d'okami portee (bits 12-14) : 0 aucune, 1 intacte, 2 a 4 de plus en plus fendue.
    pub fn armor(state: i16) -> u8 {
        ((state >> 12) & 7) as u8
    }

    pub fn with_armor(state: i16, armor: u8) -> i16 {
        (state & 0x0FFF) | ((armor as i16 & 7) << 12)
    }

    /// Le degre de fente d'une armure d'okami selon son usure restante (sur 64) : intacte, puis fendue a 60, 44 et
    /// 20 points.
    pub fn armor_look(dur: u16) -> u8 {
        match dur {
            61.. => 1,
            45..=60 => 2,
            21..=44 => 3,
            _ => 4,
        }
    }
}

/// Un equide : uma, roba, raba, kamoshika, rakuda, hone-uma, kusare-uma (AbstractHorse).
pub fn equine(kind: Espece) -> bool {
    matches!(kind, UMA | ROBA | RABA | KAMOSHIKA | RAKUDA | HONE_UMA | KUSARE_UMA | MIIRA_RAKUDA)
}

/// Les montures mortes-vivantes : le hone-uma, le kusare-uma et le miira-rakuda (SkeletonHorse, ZombieHorse,
/// CamelHusk).
pub fn undead_steed(kind: Espece) -> bool {
    matches!(kind, HONE_UMA | KUSARE_UMA | MIIRA_RAKUDA)
}

/// Ce qui porte un bajo (canUseSlot(BODY)) : l'uma, le hone-uma et le kusare-uma.
pub fn wears_bajo(kind: Espece) -> bool {
    matches!(kind, UMA | HONE_UMA | KUSARE_UMA)
}

/// L'elan d'une monture menee par une creature qui charge (chargeSpeedModifier) : 1,4 pour le kusare-uma.
pub fn charge_speed(kind: Espece) -> f64 {
    match kind {
        KUSARE_UMA => 1.4,
        // Le miira-rakuda, si lent, s'elance a 4 (CamelHusk.chargeSpeedModifier).
        MIIRA_RAKUDA => 4.0,
        _ => 1.0,
    }
}

/// Un equide qui peut porter une malle (AbstractChestedHorse).
pub fn chested(kind: Espece) -> bool {
    matches!(kind, ROBA | RABA | KAMOSHIKA)
}

/// Ce qui prend une selle (can_equip_saddle) : les equides, sauf la kamoshika, et le sanglier.
pub fn saddleable(kind: Espece) -> bool {
    matches!(kind, UMA | ROBA | RABA | RAKUDA | PIG | YOGAN_GANI | HONE_UMA | KUSARE_UMA | MIIRA_RAKUDA) || omugai_kind(kind)
}

/// Un equide qui se cabre (canPerformRearing) : tous, sauf le rakuda.
pub fn rears(kind: Espece) -> bool {
    equine(kind) && !camel_kind(kind)
}

/// Un equide qui broute l'herbe (canEatGrass) : tous, sauf la kamoshika.
pub fn grazes(kind: Espece) -> bool {
    equine(kind) && kind != KAMOSHIKA
}

/// La confiance qu'il faut gagner (getMaxTemper) : 100, 30 pour la kamoshika.
pub fn max_temper(kind: Espece) -> i32 {
    if kind == KAMOSHIKA {
        30
    } else {
        100
    }
}

/// Ce qui se monte : les vehicules, les equides et le sanglier sous sa selle.
pub fn rideable(kind: Espece) -> bool {
    vehicle(kind) || equine(kind) || stick_steed(kind) || omugai_kind(kind) || kind == ITTAN_MOMEN
}

/// Les qualites d'un equide : (vie, vitesse, saut), en attributs de Minecraft (la vitesse en blocs par tick).
/// Le cheval tire sa vie de 15 + [0, 8) + [0, 9) (15 a 30), sa vitesse de (0,45 + 3 tirages de 0,3) x 0,25 (0,1125
/// a 0,3375) et son saut de 0,4 + 3 tirages de 0,2 (0,4 a 1) ; l'ane, le mulet et la kamoshika tirent leur vie de
/// meme, mais vont a 0,175 et sautent a 0,5 ; le rakuda a 32 PV, va a 0,09 et saute a 0,42 ; le hone-uma a 15 PV,
/// va a 0,2 et saute comme le cheval ; le kusare-uma a 25 PV, va a (9 + 3 tirages) / 42,16 (0,213 a 0,285) et saute
/// a 0,5 + 3 tirages de 0,0667 (0,5 a 0,7). `d` tire un nombre de [0, 1).
pub fn steed_stats(kind: Espece, mut d: impl FnMut() -> f64) -> [f64; 3] {
    match kind {
        RAKUDA | MIIRA_RAKUDA => return [32.0, 0.09, 0.42],
        HONE_UMA => return [15.0, 0.2, 0.4 + d() * 0.2 + d() * 0.2 + d() * 0.2],
        KUSARE_UMA => {
            let speed = (9.0 + d() + d() + d()) / 42.16;
            let jump = 0.5 + (d() + d() + d()) * 0.066_666_666_666_666_67;
            return [25.0, speed, jump];
        }
        _ => {}
    }
    let hp = 15.0 + (d() * 8.0).floor().min(7.0) + (d() * 9.0).floor().min(8.0);
    if kind == UMA {
        let speed = (0.45 + d() * 0.3 + d() * 0.3 + d() * 0.3) * 0.25;
        let jump = 0.4 + d() * 0.2 + d() * 0.2 + d() * 0.2;
        [hp, speed, jump]
    } else {
        [hp, 0.175, 0.5]
    }
}

/// Deux animaux peuvent s'accoupler : de la meme espece, ou uma et roba (le raba est sterile, les montures
/// mortes-vivantes aussi).
pub fn mates(a: Espece, b: Espece) -> bool {
    match (a, b) {
        (UMA, ROBA) | (ROBA, UMA) => true,
        _ => a == b && !matches!(a, RABA | HONE_UMA | KUSARE_UMA | MIIRA_RAKUDA | MEJIRO | IRUKA),
    }
}

/// L'espece du petit : un raba quand un uma et une roba s'accouplent, sinon celle des parents.
pub fn offspring(a: Espece, b: Espece) -> Espece {
    if a != b && equine(a) && equine(b) {
        RABA
    } else {
        a
    }
}

/// Bornes des qualites du cheval (pour celles des petits) : vie, vitesse, saut.
pub const STEED_MIN: [f64; 3] = [15.0, 0.1125, 0.4];
pub const STEED_MAX: [f64; 3] = [30.0, 0.3375, 1.0];

/// Les robes de l'uma : shiroge (blanc), tsukige (creme), kurige (alezan), kage (bai), aoge (noir), ashige (gris),
/// kurokage (bai brun) ; et ses marques : aucune, liste blanche, grandes taches blanches, mouchetures blanches,
/// mouchetures noires.
pub const ROBES: u8 = 7;
pub const MARKINGS: u8 = 5;
/// Les toisons de la kamoshika : creme, blanche, brune, grise ; une harde partage la sienne.
pub const FLEECES: u8 = 4;
/// La force d'une kamoshika qui nait (setRandomStrength) : 1 a 3, ou 1 a 5 une fois sur 25.
pub fn llama_strength(mut d: impl FnMut() -> f64) -> u8 {
    let top = if d() < 0.04 { 5.0 } else { 3.0 };
    1 + (d() * top).floor().min(top - 1.0) as u8
}
/// Le rakuda : 55 ticks entre deux elans ; 20 s au moins dans une posture avant d'en changer seul ; 40 ticks pour
/// s'asseoir, 52 pour se relever.
pub const DASH_COOLDOWN: i32 = 55;
pub const SIT_MIN: i32 = 400;
pub const SIT_DOWN: i32 = 40;
pub const STAND_UP: i32 = 52;

/// L'etat visible d'une monture (`MobState`) : apprivoisee, sellee, avec sa malle, cabree, qui broute ; son bajo
/// (3 bits a partir de 32 : aucun, cuir, fer, or, diamant, tamahagane), sa robe (3 bits a partir de 256) et ses
/// marques (3 bits a partir de 2048).
pub mod steed {
    pub const TAME: i16 = 1;
    pub const SADDLE: i16 = 2;
    pub const CHEST: i16 = 4;
    pub const REAR: i16 = 8;
    pub const EAT: i16 = 16;
    /// Le rakuda (qui ne se cabre jamais) est assis.
    pub const SIT: i16 = REAR;
    /// Le yōgan-gani (qui ne se cabre pas non plus) grelotte, hors de la lave.
    pub const COLD: i16 = REAR;

    pub fn pack(flags: i16, armor: u8, robe: u8, marks: u8) -> i16 {
        (flags & 31) | ((armor as i16 & 7) << 5) | ((robe as i16 & 7) << 8) | ((marks as i16 & 7) << 11)
    }

    pub fn armor(state: i16) -> u8 {
        ((state >> 5) & 7) as u8
    }

    pub fn robe(state: i16) -> u8 {
        ((state >> 8) & 7) as u8
    }

    pub fn marks(state: i16) -> u8 {
        ((state >> 11) & 7) as u8
    }
}

/// L'etat visible d'un karakuri (`MobState`) : sa patine (bits 0-1), sa cire (bit 2), ce qu'il fait devant un
/// tansu (bits 3-5 : rien, il prend, il ne trouve rien, il depose, il ne peut rien deposer ; CopperGolemState).
pub mod karakuri {
    pub const WAXED: i16 = 4;
    /// G22 : le lycoris que le Nio a pose sur son antenne (CopperGolem.EQUIPMENT_SLOT_ANTENNA).
    pub const FLOWER: i16 = 64;
    pub const IDLE: u8 = 0;
    pub const GETTING: u8 = 1;
    pub const GETTING_NONE: u8 = 2;
    pub const DROPPING: u8 = 3;
    pub const DROPPING_NONE: u8 = 4;

    pub fn pack(age: u8, waxed: bool, action: u8) -> i16 {
        (age as i16 & 3) | if waxed { WAXED } else { 0 } | ((action as i16 & 7) << 3)
    }

    pub fn age(state: i16) -> u8 {
        (state & 3) as u8
    }

    pub fn action(state: i16) -> u8 {
        ((state >> 3) & 7) as u8
    }
}

/// Le modele d'une creature selon son etat visible : le karakuri a un modele par patine.
pub fn model_of(kind: Espece, state: i16) -> Espece {
    if kind == KARAKURI {
        KARAKURI + karakuri::age(state.max(0)) as Espece
    } else if kind == FUGU && state > 0 {
        FUGU_PUFFED
    } else if kind == PANDA && state > 0 && state & crate::panda::LIE != 0 {
        PANDA_LYING
    } else if kind == PANDA && state > 0 && state & (crate::panda::SIT | crate::panda::SCARED) != 0 {
        PANDA_SITTING
    } else if kind == KOMORI && state > 0 && state & komori::HANGING != 0 {
        KOMORI_HANGING
    } else if kind == OSANSHOUO && state > 0 && state & osanshouo::DEAD != 0 {
        OSANSHOUO_DEAD
    } else if kind == MEJIRO && state > 0 && state & mejiro::FLYING != 0 {
        MEJIRO_FLYING
    } else if kind == KITSUNE && state > 0 && state & kitsune::SLEEPING != 0 {
        KITSUNE_SLEEPING
    } else if kind == KITSUNE && state > 0 && state & kitsune::SITTING != 0 {
        KITSUNE_SITTING
    } else if kind == SENZANKO && state > 0 && state & senzanko::ROLLED != 0 {
        SENZANKO_ROLLED
    } else if kind == BAKU && state > 0 && state & baku::DIGGING != 0 {
        BAKU_DIGGING
    } else if kind == HIGUMA && state > 0 && state & higuma::STANDING != 0 {
        HIGUMA_STANDING
    } else if kind == IO_MOCHI && crate::iomochi::shown_block(state).is_some() {
        IO_MOCHI_FULL
    } else if kind == NETTAIGYO {
        NETTAIGYO + crate::nettaigyo::shape(state.max(0) as u16) as Espece
    } else if kind == YUKI_DARUMA && state > 0 && state & 1 != 0 {
        YUKI_DARUMA_BARE
    } else if kind == NOBUSHI && state > 0 && state & 1 != 0 {
        NOBUSHI_TAISHO
    } else if kind == YOGAN_GANI && state > 0 && state & steed::COLD != 0 {
        YOGAN_GANI_COLD
    } else if kind == BRAISIER && state > 0 {
        WANYUDO_LIT
    } else if kind == OKUBI && state > 0 {
        OKUBI_FIRE
    } else {
        model(kind)
    }
}

/// Un chariot : il roule sur les rails.
pub fn is_cart(kind: Espece) -> bool {
    matches!(kind, CART | CHEST_CART | HOPPER_CART | TNT_CART | FURNACE_CART | GURUMA | NOROI_GURUMA | WAGON_SALON | LOCO_PACIFIQUE | EXPRESS_CIMES)
}

/// Une barque : elle flotte.
pub fn is_boat(kind: Espece) -> bool {
    matches!(kind, BOAT | CHEST_BOAT | CANOE | CANOE_LAQUE | LUGE | BOB)
}

/// Une locomotive que l'on charge de charbon.
pub fn a_vapeur(kind: Espece) -> bool {
    matches!(kind, FURNACE_CART | LOCO_PACIFIQUE | EXPRESS_CIMES)
}

/// Un vehicule qui suit sa ligne tout seul : le bateau a aubes, le train. Rien ne le casse, personne ne le conduit.
pub fn a_horaire(kind: Espece) -> bool {
    matches!(kind, VAPEUR | LOCOMOTIVE | VOITURE | POSTALE | TELESIEGE | CABINE | CREMAILLERE | GRANDE_CABINE) || rame(kind).is_some()
}

/// Un vehicule d'Amerique ou de Suisse : il a son modele a lui.
pub fn d_amerique(kind: Espece) -> bool {
    (CANOE..=GRANDE_CABINE).contains(&kind) || rame(kind).is_some() || a_bras(kind)
}
/// Ce que l'on pousse ou tire soi-meme.
pub fn a_bras(kind: Espece) -> bool {
    matches!(kind, BROUETTE | CHARRETTE)
}

/// A quelle distance on monte dans un vehicule : le bateau a aubes est grand.
pub fn portee(kind: Espece) -> f64 {
    if a_horaire(kind) { 11.0 } else { 6.0 }
}

/// Un vehicule : il ne vit pas, il se monte (ou s'ouvre) et se casse comme un objet.
pub fn vehicle(kind: Espece) -> bool {
    is_cart(kind) || is_boat(kind) || d_amerique(kind)
}

/// Ce que dit l'etat d'un train ou d'une diligence : est-ce le train fantome, et sa pente en degres (le nez en l'air).
pub fn etat_du_convoi(fantome: bool, pente: f64) -> i16 {
    fantome as i16 | (pente.round() as i16 + 90) << 1
}

pub fn convoi_fantome(etat: i16) -> bool {
    etat > 0 && etat & 1 == 1
}

pub fn pente_du_convoi(kind: Espece, etat: i16) -> f64 {
    // La charrette posee pique sur ses brancards ; la brouette tenue se leve de ses pieds.
    if a_bras(kind) {
        return match (kind, etat > 0) {
            (CHARRETTE, false) => -14.0,
            (BROUETTE, true) => -11.0,
            _ => 0.0,
        };
    }
    if etat < 2 || !matches!(kind, LOCOMOTIVE | VOITURE | CREMAILLERE | POSTALE) && rame(kind).is_none() { 0.0 } else { ((etat >> 1) - 90) as f64 }
}

/// Un siege monte ou descend avec la pente de son vehicule.
pub fn siege_en_pente(kind: Espece, etat: i16, off: [f64; 3], yaw: f64) -> [f64; 3] {
    let avant = off[0] * yaw.sin() + off[2] * yaw.cos();
    [off[0], off[1] + avant * pente_du_convoi(kind, etat).to_radians().sin(), off[2]]
}

/// Places d'un vehicule : une dans le chariot et dans la fune a malle, deux dans la barque, aucune dans un
/// chariot qui porte un bloc.
pub fn seats(kind: Espece) -> usize {
    match kind {
        BOAT | CANOE | CANOE_LAQUE | LUGE | MONTGOLFIERE | CHARIOT | LOCOMOTIVE | TELESIEGE | CREMAILLERE => 2,
        WAGON_SALON | BOB => 4,
        VAPEUR | CABINE | GRANDE_CABINE => 8,
        VOITURE | POSTALE => 6,
        k if rame(k).is_some() => if rame(k).is_some_and(|r| r.1) { 6 } else { 8 },
        RAKUDA | MIIRA_RAKUDA => 2,
        ITTAN_MOMEN => crate::momen::SEATS,
        CART | CHEST_BOAT | ZABUTON | UMA | ROBA | RABA | KAMOSHIKA | PIG | YOGAN_GANI | HONE_UMA | KUSARE_UMA | OMUGAI | KUSARE_OMUGAI | SANGO_OMUGAI => 1,
        _ => 0,
    }
}

/// Cases du coffre que porte un vehicule : 27 pour la malle, 5 pour l'entonnoir.
pub fn cargo_slots(kind: Espece) -> usize {
    match kind {
        CHEST_CART | CHEST_BOAT | POSTALE | BROUETTE => 27,
        CHARIOT | VAPEUR | CHARRETTE => 54,
        HOPPER_CART => 5,
        _ => 0,
    }
}

/// Le bloc que porte un vehicule : le coffre, la tremie, l'explosif ou le fourneau.
pub fn cargo_block(kind: Espece) -> Option<crate::blocks::B> {
    use crate::blocks::*;
    match kind {
        CHEST_CART | CHEST_BOAT => Some(CHEST),
        HOPPER_CART => Some(HOPPER),
        TNT_CART => Some(EXPLOSIVE),
        FURNACE_CART => Some(FURNACE),
        GURUMA => Some(crate::meirei::MEIREI),
        NOROI_GURUMA => Some(SPAWNER),
        _ => None,
    }
}

/// Le modele d'une creature : les chariots derives ont celui du chariot, la fune a malle celui de la barque
/// (le bloc qu'ils portent est dessine par-dessus).
pub fn model(kind: Espece) -> Espece {
    if is_cart(kind) {
        CART
    } else if is_boat(kind) {
        BOAT
    } else if kind == DAIDARABOTCHI || kind == WARA_NINGYO {
        // Le geant a la silhouette de l'oni (six fois plus grand) ; le wara-ningyo, dessine en joueur, garde une boite.
        ZOMBIE
    } else if kind == KITSUNE_TSUKI {
        ONMYOJI
    } else {
        kind
    }
}

/// L'essence d'une barque : celle d'un arbre qui n'existe pas (une vieille partie) redevient du hinoki.
pub fn flotte(essence: crate::woods::Essence) -> crate::woods::Essence {
    if essence < crate::woods::ALL || crate::woods::neuve(essence).is_some() { essence } else { crate::woods::HINOKI }
}

/// L'objet que redevient une barque brisee, selon le bois de son essence.
pub fn boat_item(kind: Espece, essence: crate::woods::Essence) -> Option<Id> {
    match kind {
        BOAT => Some(items::fune(flotte(essence))),
        CHEST_BOAT => Some(items::chest_fune(flotte(essence))),
        _ => None,
    }
}

/// L'objet que redevient un vehicule brise, et le vehicule que pose un objet.
pub fn vehicle_item(kind: Espece) -> Option<Id> {
    Some(match kind {
        CART => items::CART,
        CHEST_CART => items::CHEST_CART,
        HOPPER_CART => items::HOPPER_CART,
        TNT_CART => items::TNT_CART,
        FURNACE_CART => items::FURNACE_CART,
        GURUMA => crate::meirei::GURUMA,
        // Le noroi-guruma brise ne rend qu'un daihachi (MinecartSpawner.getDropItem).
        NOROI_GURUMA => items::CART,
        BOAT => items::FUNE,
        CHEST_BOAT => items::CHEST_FUNE,
        CANOE => crate::apport::CANOE_ECORCE,
        CHARIOT => crate::apport::CHARIOT_BACHE,
        BROUETTE => crate::apport::BROUETTE,
        CHARRETTE => crate::apport::CHARRETTE,
        MONTGOLFIERE => crate::apport::MONTGOLFIERE,
        CANOE_LAQUE => crate::apport::CANOE_LAQUE,
        WAGON_SALON => crate::apport::WAGON_SALON,
        LOCO_PACIFIQUE => crate::apport::LOCO_PACIFIQUE,
        LUGE => crate::apport::LUGE,
        BOB => crate::apport::BOB,
        EXPRESS_CIMES => crate::apport::EXPRESS_CIMES,
        _ => return None,
    })
}

/// Le vehicule que pose cet objet.
pub fn vehicle_of_item(id: Id) -> Option<Espece> {
    // Une barque de n'importe quelle essence.
    if let Some((_, chest)) = items::fune_of(id) {
        return Some(if chest { CHEST_BOAT } else { BOAT });
    }
    [CART, CHEST_CART, HOPPER_CART, TNT_CART, FURNACE_CART, GURUMA, BOAT, CHEST_BOAT, CANOE, CHARIOT, BROUETTE, CHARRETTE, MONTGOLFIERE, CANOE_LAQUE, WAGON_SALON, LOCO_PACIFIQUE, LUGE, BOB, EXPRESS_CIMES].into_iter().find(|k| vehicle_item(*k) == Some(id))
}

/// Ou s'assied le passager numero `k` (sur `n`) d'un vehicule tourne vers `yaw`, par rapport au vehicule (ses
/// pieds) : dans la barque, devant (0,2 bloc) et derriere (-0,6) quand ils sont deux, un animal 0,2 plus en avant,
/// a 0,1875 du fond (un joueur, assis, 0,35 sous le vehicule : ses jambes reposent sur le plancher, au-dessus de
/// l'eau) ; seul dans la fune a malle, 0,15 en avant de son coffre ; dans le chariot, sur son plancher.
pub fn seat_offset(kind: Espece, yaw: f64, k: usize, n: usize, player: bool, animal: bool) -> [f64; 3] {
    match kind {
        BOAT | CHEST_BOAT => {
            let single = if kind == CHEST_BOAT { 0.15 } else { 0.0 };
            let mut f = if n > 1 { if k == 0 { 0.2 } else { -0.6 } } else { single };
            if n > 1 && animal {
                f += 0.2;
            }
            let lift = if player { -0.35 } else { 0.1875 };
            [yaw.sin() * f, lift, yaw.cos() * f]
        }
        // Le canoe : l'un devant, l'autre derriere.
        CANOE | CANOE_LAQUE | LUGE => {
            let f = if n > 1 { if k == 0 { 0.45 } else { -0.75 } } else { -0.15 };
            [yaw.sin() * f, if player { -0.35 } else { 0.1875 }, yaw.cos() * f]
        }
        // Le bob : quatre a la file, bien serres.
        BOB => {
            let f = 0.95 - k as f64 * 0.62;
            [yaw.sin() * f, if player { -0.35 } else { 0.1875 }, yaw.cos() * f]
        }
        // La nacelle : cote a cote, debout presque ; le wagon-salon : deux rangs de deux fauteuils, face a la voie.
        MONTGOLFIERE => {
            let c = if n > 1 { if k == 0 { 0.32 } else { -0.32 } } else { 0.0 };
            [yaw.cos() * c, if player { -0.1 } else { 0.2 }, -yaw.sin() * c]
        }
        WAGON_SALON => {
            let (c, f) = (if k % 2 == 0 { 0.34 } else { -0.34 }, if k < 2 { 0.42 } else { -0.48 });
            [yaw.sin() * f + yaw.cos() * c, if player { -0.05 } else { 0.4 }, yaw.cos() * f - yaw.sin() * c]
        }
        // Le banc du chariot, les bancs du pont du bateau, la cabine et les banquettes du train : (cote, hauteur,
        // avant), le joueur assis s'enfonce de 0,6.
        k_ if rame(k_).is_some() || matches!(k_, CHARIOT | VAPEUR | LOCOMOTIVE | VOITURE | CREMAILLERE | POSTALE | TELESIEGE | CABINE | GRANDE_CABINE) => {
            let cote = if k % 2 == 0 { 1.0 } else { -1.0 };
            let (c, y, f) = match kind {
                CHARIOT => (0.36 * cote, 0.72, 1.12),
                VAPEUR => (1.3 * cote, 3.42, -0.6 - (k / 2) as f64 * 1.15),
                LOCOMOTIVE => (0.4 * cote, 0.82, -1.95),
                CREMAILLERE => (0.4 * cote, 0.82, -1.1),
                // Quatre dans la caisse, deux sur l'imperiale, au grand air.
                POSTALE if k < 4 => (0.38 * cote, 0.72, 0.35 - (k / 2) as f64 * 0.95),
                POSTALE => (0.38 * cote, 2.02, -0.1),
                TELESIEGE => (0.36 * cote, -0.05, 0.05),
                // Quatre rangs dans une voiture, trois derriere la cabine de conduite.
                _ if rame(kind).is_some() => (0.72 * cote, 1.02, if rame(kind).is_some_and(|r| r.1) { 0.9 } else { 2.55 } - (k / 2) as f64 * 1.7),
                CABINE | GRANDE_CABINE => (0.5 * cote, 0.0, 1.0 - (k / 2) as f64 * 0.66),
                _ => (0.44 * cote, 0.82, 1.5 - (k / 2) as f64 * 1.5),
            };
            [yaw.sin() * f + yaw.cos() * c, y, yaw.cos() * f - yaw.sin() * c]
        }
        // Le cavalier a cheval : la selle a 1,44375 (1,1125 sur l'ane, 1,2125 sur le mulet, 0,86875 sur le
        // sanglier, un peu plus haut chez nous), moins les 0,6 dont le joueur s'enfonce en selle.
        UMA => [0.0, 0.84375, 0.0],
        // Les montures mortes-vivantes portent leur cavalier a 1,31875.
        HONE_UMA | KUSARE_UMA => [0.0, 0.71875, 0.0],
        ROBA => [0.0, 0.5125, 0.0],
        RABA => [0.0, 0.6125, 0.0],
        // Sur la kamoshika : 1,87 - 0,25, un peu en arriere ; sur le rakuda, a 2 blocs (2,375 - 0,375), 0,5 en
        // avant, le second 0,7 en arriere (un animal 0,2 plus en avant).
        KAMOSHIKA => [-yaw.sin() * 0.3, 1.02, -yaw.cos() * 0.3],
        RAKUDA | MIIRA_RAKUDA => {
            let mut f = if n > 1 && k > 0 { -0.7 } else { 0.5 };
            if n > 1 && animal {
                f += 0.2;
            }
            [yaw.sin() * f, 1.4, yaw.cos() * f]
        }
        PIG => [0.0, 0.32, 0.0],
        // Sur le zabuton : a son dessus (0,25), moins les 0,6 du joueur assis.
        ZABUTON => [0.0, -0.35, 0.0],
        // Sur le yōgan-gani : a 1,7 - 0,19, moins les 0,6 du cavalier.
        YOGAN_GANI => [0.0, 0.91, 0.0],
        // Le cavalier de l'ushi-oni : sa selle a 2,1375, moins les 0,6 dont il s'y enfonce.
        USHI_ONI => [0.0, 1.5375, 0.0],
        // Le petit oni sur sa poule : a mi-hauteur moins 0,1, un dixieme de bloc en arriere (Chicken.positionRider).
        CHICKEN => [-yaw.sin() * 0.1, 0.25, -yaw.cos() * 0.1],
        // Le samourai squelette sur sa tsuchigumo : a cheval sur son dos (Spider : attache a 0,65).
        SPIDER => [0.0, 0.68, 0.0],
        // Sur l'omugai : a cheval sur sa coquille.
        OMUGAI | KUSARE_OMUGAI | SANGO_OMUGAI => [-yaw.sin() * 0.1, 0.45, -yaw.cos() * 0.1],
        // Sur l'ittan-momen : sur son dessus (4 blocs), devant, a gauche, derriere, a droite, a 1,7 du milieu ; le
        // joueur s'y enfonce de 0,6 (passengerAttachments).
        ITTAN_MOMEN => {
            let (side, fwd) = [(0.0, 1.7), (-1.7, 0.0), (0.0, -1.7), (1.7, 0.0)][k % 4];
            let (fx, fz) = (yaw.sin(), yaw.cos());
            let (rx, rz) = (-yaw.cos(), yaw.sin());
            [fx * fwd + rx * side, if player { 3.4 } else { 4.0 }, fz * fwd + rz * side]
        }
        _ => [0.0, 0.3, 0.0],
    }
}

/// La taille d'un petit par rapport a l'adulte, a l'ecran : 0,55 pour tous, sauf le petit ittan-momen, a peine plus
/// grand qu'un bloc (HappyGhast.BABY_SCALE).
pub fn baby_k(kind: Espece) -> f32 {
    if kind == ITTAN_MOMEN {
        crate::momen::BABY_SCALE as f32
    } else {
        0.55
    }
}

/// L'etat visible d'un ittan-momen (`MobState`) : la couleur de son furoshiki plus un (bits 0-4, 0 sans furoshiki),
/// immobile (bit 5 : un joueur se tient dessus), mene (bit 6 : il baisse ses lunettes).
pub mod ittan {
    pub const HARNESS: i16 = 31;
    pub const STILL: i16 = 32;
    pub const RIDDEN: i16 = 64;

    /// La couleur de son furoshiki, s'il en porte un.
    pub fn harness(state: i16) -> Option<u8> {
        let c = state & HARNESS;
        (c > 0).then(|| (c - 1) as u8)
    }
}

/// De combien s'abaisse la place d'un passager selon l'etat de sa monture : le rakuda assis pose son ventre au sol
/// (1,23 bloc plus bas).
pub fn seat_drop(kind: Espece, state: i16) -> f64 {
    if camel_kind(kind) && state & steed::SIT != 0 {
        1.23
    } else {
        0.0
    }
}

/// (demi-largeur, hauteur) de la boite de collision d'un adulte.
pub fn size(kind: Espece) -> (f64, f64) {
    sheet(kind).size
}

pub fn max_hp(kind: Espece) -> f64 {
    sheet(kind).hp
}

/// Vitesse de marche en blocs par seconde, au modificateur de but 1 : pour qui marche comme un mob de Minecraft,
/// celle de son attribut (`attr`, `ground`) ; pour les autres (qui volent, nagent, bondissent), celle de sa fiche.
pub fn speed(kind: Espece) -> f64 {
    if let Some(b) = crate::betes::fiche(kind) {
        return speed(b.base) * b.pas;
    }
    attr(kind).map_or(sheet(kind).speed, ground)
}

/// La vitesse au sol, en blocs par seconde, d'une creature dont l'attribut de vitesse fois le modificateur du but
/// vaut `x` (MoveControl, LivingEntity.travel) : elle avance de x par tick d'une entree qui vaut elle-meme x, freinee
/// de 0,546 par tick, d'ou 44,05·x² ; passe 1, l'entree est ramenee a 1 et la vitesse ne croit plus que comme x.
pub fn ground(x: f64) -> f64 {
    44.05 * x * x.min(1.0)
}

/// Ce que vaut un modificateur de but `k` (ou un attribut multiplie par `k`) sur la vitesse au sol : son carre.
pub fn pace(k: f64) -> f64 {
    k * k
}

/// L'attribut de vitesse (MOVEMENT_SPEED de Minecraft) de ceux qui marchent ; None pour qui vole, nage ou bondit.
/// La grenouille a terre : 1,0 × 0,1.
pub fn attr(kind: Espece) -> Option<f64> {
    Some(match kind {
        COW | KOKE_SHIKA | HONE_UMA | KARAKURI | YUKI_DARUMA | YAGI => 0.2,
        PIG | CHICKEN | SKELETON | YUKI_BUSHI | DORO_BUSHI | KARE_BUSHI | GASHADOKURO | BOMBYX | NIO | YAMAUBA | ISHI_MUSHI | TAMA_MUSHI | HIGUMA => 0.25,
        SHEEP | ZOMBIE | SUNA_ONI | FUNAYUREI | TSUKIMONO | BRAISIER | GAKI => 0.23,
        SPIDER | JOROGUMO | SHADE | OKAMI | NEKO | YAMANEKO | USHI_ONI | YAMA_INOSHISHI | TATARIGAMI | KURAONI | KITSUNE => 0.3,
        VILLAGER | ONMYOJI | KITSUNE_TSUKI | DAIDARABOTCHI => 0.5,
        UMA => 0.225,
        ROBA | RABA | KAMOSHIKA | YOGAN_GANI => 0.175,
        RAKUDA | MIIRA_RAKUDA => 0.09,
        KUSARE_UMA => 0.249,
        GYOSHONIN => 0.7,
        NOBUSHI | SANZOKU | INOSHISHI_BITO | INOSHISHI_MUSHA => 0.35,
        KODAMA_MOB => 0.4,
        KAMAITACHI => 0.63,
        PANDA => 0.15,
        GAMA | BAKU => 0.1,
        SENZANKO => 0.14,
        _ => return None,
    })
}

/// Les modificateurs des buts d'une creature qui marche (`speedModifier` de ses Goal) : flaner, paniquer, suivre la
/// nourriture, suivre un parent, rejoindre un partenaire, attaquer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goals {
    pub wander: f64,
    pub panic: f64,
    pub tempt: f64,
    pub parent: f64,
    pub mate: f64,
    pub attack: f64,
}

pub fn goals(kind: Espece) -> Goals {
    let g = |wander, panic, tempt, parent, mate, attack| Goals { wander, panic, tempt, parent, mate, attack };
    match kind {
        COW | KOKE_SHIKA => g(1.0, 2.0, 1.25, 1.25, 1.0, 1.0),
        PIG => g(1.0, 1.25, 1.2, 1.1, 1.0, 1.0),
        SHEEP => g(1.0, 1.25, 1.1, 1.1, 1.0, 1.0),
        CHICKEN => g(1.0, 1.4, 1.0, 1.1, 1.0, 1.0),
        GASHADOKURO => g(1.0, 1.0, 1.0, 1.0, 1.0, 1.2),
        SPIDER | JOROGUMO | BOMBYX => g(0.8, 1.0, 1.0, 1.0, 1.0, 1.0),
        VILLAGER => g(0.5, 0.75, 1.0, 1.0, 0.5, 1.0),
        OKAMI => g(1.0, 1.5, 1.0, 1.0, 1.0, 1.0),
        NEKO => g(0.8, 1.5, 0.6, 1.0, 0.8, 0.8),
        YAMANEKO => g(0.8, 1.33, 0.6, 1.0, 0.8, 0.8),
        UMA | ROBA | RABA | KAMOSHIKA => g(0.7, 1.2, 1.25, 1.0, 1.0, 1.0),
        RAKUDA | MIIRA_RAKUDA => g(2.0, 4.0, 2.5, 2.5, 1.0, 1.0),
        HONE_UMA => g(0.7, 1.0, 1.0, 1.0, 1.0, 1.0),
        KUSARE_UMA => g(0.7, 1.0, 1.25, 1.0, 1.0, 1.0),
        KARAKURI => g(1.0, 1.5, 1.0, 1.0, 1.0, 1.0),
        NIO => g(0.6, 1.0, 1.0, 1.0, 1.0, 1.0),
        YUKI_DARUMA => g(1.0, 1.0, 1.0, 1.0, 1.0, 1.25),
        GYOSHONIN => g(0.35, 0.5, 1.0, 1.0, 1.0, 1.0),
        NOBUSHI | SANZOKU | ONMYOJI | INOSHISHI_BITO | INOSHISHI_MUSHA | KAMAITACHI => g(0.6, 1.0, 1.0, 1.0, 1.0, 1.0),
        USHI_ONI | TATARIGAMI => g(0.4, 1.0, 1.0, 1.0, 1.0, 1.0),
        YAMA_INOSHISHI => g(0.4, 1.3, 1.0, 0.6, 0.6, 1.0),
        YOGAN_GANI => g(1.0, 1.65, 1.4, 1.0, 1.0, 1.0),
        KURAONI => g(0.5, 1.0, 1.0, 1.0, 1.0, 1.2),
        KODAMA_MOB => g(0.3, 1.0, 1.0, 1.0, 1.0, 1.0),
        YAGI => g(1.0, 2.0, 1.25, 1.25, 1.0, 1.0),
        PANDA => g(1.0, 2.0, 1.0, 1.25, 1.0, 1.2),
        HIGUMA => g(1.0, 2.0, 1.0, 1.25, 1.0, 1.25),
        GAMA => g(1.0, 2.0, 1.25, 1.0, 1.0, 1.0),
        BAKU => g(1.0, 2.0, 1.25, 1.0, 1.0, 1.0),
        SENZANKO => g(1.0, 2.0, 1.25, 1.25, 1.0, 1.0),
        KITSUNE => g(1.0, 2.2, 1.0, 1.25, 1.0, 1.2),
        UMIGAME => g(1.0, 1.2, 1.1, 1.0, 1.0, 1.0),
        // Le lapin, par bonds : flaner 0,6, s'accoupler 0,8 (sa fuite a 2,2 est dans `usagi`).
        USAGI => g(0.6, 2.2, 1.0, 1.0, 0.8, 1.0),
        _ => g(1.0, 1.25, 1.0, 1.0, 1.0, 1.0),
    }
}

/// Points d'armure.
pub fn armor(kind: Espece) -> f64 {
    sheet(kind).armor
}

/// Aliment qui attire l'animal et le met en mode reproduction.
pub fn lure(kind: Espece) -> Option<Id> {
    match kind {
        COW | SHEEP | YAGI | KOKE_SHIKA => Some(items::WHEAT_ITEM),
        PIG => Some(items::CARROT_ITEM),
        YOGAN_GANI => Some(crate::blocks::REISHI as Id),
        CHICKEN => Some(items::SEEDS),
        USAGI => Some(items::CARROT_ITEM),
        UMIGAME => Some(crate::blocks::AMAMO as Id),
        PANDA => Some(crate::blocks::BAMBOO as Id),
        GAMA | OTAMA => Some(items::MOCHI),
        BAKU => Some(items::KAGARI_TANE),
        SENZANKO => Some(items::SPIDER_EYE),
        KITSUNE => Some(items::KOKEMOMO_MI),
        YAMANEKO => Some(items::RAW_FISH),
        _ => None,
    }
}

/// Ce qu'un animal mange (et suit) : le riz pour le cerf et le tanuki (le ble), le daikon pour le sanglier
/// (la carotte), toutes les graines pour la grue (riz, kabocha, soja, comme les graines du poulet).
pub fn food(kind: Espece, id: Id) -> bool {
    if base(kind) != kind {
        return crate::betes::mange(kind, id) || !crate::usa::faune::propre(kind) && food(base(kind), id);
    }
    match kind {
        COW | SHEEP | YAGI | KOKE_SHIKA => id == items::WHEAT_ITEM,
        // Le sanglier, comme le cochon : le daikon, le soja (la pomme de terre) et le kabu (la betterave).
        PIG => matches!(id, items::CARROT_ITEM | items::SOY_BEANS | items::KABU_ITEM),
        CHICKEN => matches!(id, items::SEEDS | items::KABOCHA_SEEDS | items::SOY_BEANS | items::KABU_SEEDS | items::SUIKA_SEEDS | items::KAGARI_TANE | items::UTSUBO_SAYA),
        // Le lapin : la carotte, la carotte doree et le pissenlit (le daikon, le daikon dore, la tanpopo).
        USAGI => matches!(id, items::CARROT_ITEM | items::GOLDEN_DAIKON) || id == crate::flowers::TANPOPO as Id,
        // L'abeille, les fleurs.
        BEE => crate::flowers::bee_food(id),
        // La tortue : l'amamo.
        UMIGAME => id == crate::blocks::AMAMO as Id,
        // L'ittan-momen : la boule de neige (happy_ghast_food).
        ITTAN_MOMEN => id == items::SNOWBALL,
        // Le panda : le bambou.
        PANDA => id == crate::blocks::BAMBOO as Id,
        // Le gama et l'otamajakushi : le mochi (la boule de slime).
        GAMA | OTAMA => id == items::MOCHI,
        // Le yama-inoshishi : le lycoris rouge (le champignon carmin).
        YAMA_INOSHISHI => id == crate::blocks::FLOWER as Id,
        // Le yōgan-gani : le reishi (le champignon biscornu).
        YOGAN_GANI => id == crate::blocks::REISHI as Id,
        // Le baku : les graines de kagaribibana.
        BAKU => id == items::KAGARI_TANE,
        // Le senzankō : l'oeil de tsuchigumo.
        SENZANKO => id == items::SPIDER_EYE,
        // Le kitsune : les baies de kokemomo et de hozuki (les baies sucrees et lumineuses).
        KITSUNE => matches!(id, items::KOKEMOMO_MI | items::HOZUKI_MI),
        // Le yamaneko : le saba et le sake crus (OCELOT_FOOD : la morue et le saumon crus).
        YAMANEKO | IRUKA => matches!(id, items::RAW_FISH | items::RAW_SAKE),
        OSANSHOUO => id == items::NETTAIGYO_BUCKET,
        // L'omugai : tout poisson, cru ou grille, et tout seau de poisson.
        OMUGAI | KUSARE_OMUGAI | SANGO_OMUGAI => matches!(id, items::RAW_FISH | items::RAW_SAKE | items::COOKED_FISH | items::COOKED_SABA | items::FUGU | items::NETTAIGYO) || items::fish_bucket(id).is_some_and(|k| k != OTAMA && k != OSANSHOUO),
        // Le mejiro : toutes les graines (PARROT_FOOD : ble, melon, citrouille, betterave, torche-fleur, sarracenie).
        MEJIRO => matches!(id, items::SEEDS | items::KABOCHA_SEEDS | items::SUIKA_SEEDS | items::KABU_SEEDS | items::KAGARI_TANE | items::UTSUBO_SAYA),
        // Le loup : toutes les viandes et tous les poissons (WOLF_FOOD) ; le chat, le poisson cru (CAT_FOOD).
        OKAMI => matches!(id, items::RAW_MEAT | items::COOKED_MEAT | items::RAW_MUTTON | items::COOKED_MUTTON | items::ROTTEN | items::RAW_BIRD | items::YAKITORI | items::RAW_FISH | items::COOKED_FISH | items::RAW_SAKE | items::COOKED_SABA | items::FUGU | items::NETTAIGYO),
        NEKO => matches!(id, items::RAW_FISH | items::RAW_SAKE),
        // Les equides (HORSE_FOOD) : le riz, le kuromitsu (le sucre), la botte de wara, la pomme, le daikon et le
        // daikon dore ; la kamoshika, le riz et la wara ; le rakuda, le cactus.
        UMA | ROBA | RABA | HONE_UMA => matches!(id, items::WHEAT_ITEM | items::KUROMITSU | items::APPLE | items::CARROT_ITEM | items::GOLDEN_DAIKON) || id == crate::blocks::WARA as Id,
        // Le kusare-uma : le champignon rouge, le beni-tengu-take (ZOMBIE_HORSE_FOOD).
        KUSARE_UMA => id == crate::blocks::BENITENGU as Id,
        KAMOSHIKA => id == items::WHEAT_ITEM || id == crate::blocks::WARA as Id,
        RAKUDA => id == crate::blocks::CACTUS as Id,
        // Le miira-rakuda : la patte d'usagi (CAMEL_HUSK_FOOD).
        MIIRA_RAKUDA => id == items::USAGI_FOOT,
        _ => false,
    }
}

/// Ce qui attire un equide (HORSE_TEMPT_ITEMS, a 1,25) : le daikon dore ; la kamoshika, la botte de wara. Le
/// sanglier suit aussi le radis au bout d'un baton (a 1,2).
pub fn tempts(kind: Espece, id: Id) -> bool {
    if base(kind) != kind {
        return crate::betes::mange(kind, id) || !crate::usa::faune::propre(kind) && tempts(base(kind), id);
    }
    match kind {
        UMA | ROBA | RABA => id == items::GOLDEN_DAIKON,
        KAMOSHIKA => id == crate::blocks::WARA as Id,
        // Le hone-uma ne suit rien ; le kusare-uma suit le beni-tengu-take.
        HONE_UMA => false,
        KUSARE_UMA => id == crate::blocks::BENITENGU as Id,
        PIG => id == items::CARROT_ITEM || id == items::DAIKON_STICK,
        YOGAN_GANI => id == crate::blocks::REISHI as Id || id == items::REISHI_STICK,
        // Le kitsune ne suit pas la nourriture tenue : il faut l'approcher accroupi.
        KITSUNE => false,
        // Le mejiro ne suit pas les graines tenues ; le yamaneko approche a sa facon (voir `yamaneko`).
        MEJIRO | YAMANEKO | IRUKA | OSANSHOUO | OMUGAI | KESARAN | ITTAN_MOMEN => false,
        _ => food(kind, id),
    }
}

/// Le modificateur d'un animal qui suit la nourriture (TemptGoal) : voir `goals`.
pub fn tempt_speed(kind: Espece) -> f64 {
    goals(kind).tempt
}

/// Elevage, comme Animal de Minecraft : 30 s d'envie, 5 min de repos pour les parents, 20 min pour qu'un petit
/// grandisse, des partenaires cherches a 8 blocs, qui doivent rester 3 s a moins de 3 blocs l'un de l'autre.
pub const LOVE_TIME: f64 = 30.0;
pub const BABY_TIME: f64 = 1200.0;
pub const MATE_RANGE: f64 = 8.0;
pub const MATE_CLOSE: f64 = 3.0;
pub const MATE_TIME: f64 = 3.0;
/// La nourriture se voit a 10 blocs ; l'animal s'arrete a 2,5 blocs du joueur.
pub const TEMPT_RANGE: f64 = 10.0;

/// Portee de suivi (l'attribut `follow_range` de Minecraft) : a quelle distance un monstre repere un
/// joueur, et jusqu'ou il le poursuit.
pub fn follow_range(kind: Espece) -> f64 {
    sheet(kind).follow
}

/// Degats infliges au joueur au contact.
pub fn melee(kind: Espece) -> f64 {
    sheet(kind).melee
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Chaque engin a un corps et son numero a lui : aucun ne prend celui d'une autre chose.
    #[test]
    fn chaque_engin_a_son_corps() {
        let l: Vec<Espece> = (1..400).filter(|k| vehicle_item(*k).is_some()).collect();
        assert!(l.contains(&BROUETTE) && l.contains(&CHARRETTE));
        for k in l {
            assert!(size(k).0 > 0.0 && size(k).1 > 0.0, "{k} n'a pas de corps");
            assert!(!(crate::kazari::SHIRUSHI..=crate::kakeru::HOTARU).contains(&k) || k == NOROI_GURUMA, "{k} est deja pris");
        }
    }


    fn close(a: f64, b: f64) -> bool {
        (a - b).abs() < 0.02
    }

    /// G1b : un seul bareme, la loi du sol de Minecraft (44,05 × (attribut × but)²).
    #[test]
    fn walkers_follow_the_ground_law() {
        // Au flaner : vache 1,76, cochon et poule 2,75, mouton et oni 2,33, villageois 2,75, renard 3,96.
        let wander = |k: Espece| speed(k) * pace(goals(k).wander);
        for (k, v) in [(COW, 1.76), (PIG, 2.75), (CHICKEN, 2.75), (SHEEP, 2.33), (ZOMBIE, 2.33), (VILLAGER, 2.75), (KITSUNE, 3.96), (YAMA_INOSHISHI, 0.63), (USHI_ONI, 0.63), (KODAMA_MOB, 0.63), (NIO, 0.99), (GYOSHONIN, 2.64), (RAKUDA, 1.43), (KAMAITACHI, 6.29)] {
            assert!(close(wander(k), v), "{k} {} {v}", wander(k));
        }
        // En panique : vache 7,05, renard 19,2 ; la chevre qui charge (3,0) 15,9 ; le gardien en combat 5,71.
        assert!(close(speed(COW) * pace(goals(COW).panic), 7.05));
        assert!(close(speed(KITSUNE) * pace(goals(KITSUNE).panic), 19.19));
        assert!(close(speed(YAGI) * pace(3.0), 15.86));
        assert!(close(speed(KURAONI) * pace(goals(KURAONI).attack), 5.71));
        // Passe 1, l'entree est ramenee a 1 : la vitesse ne croit plus que lineairement.
        assert!(close(ground(1.2), 52.86));
        // Ceux qui volent, nagent ou bondissent gardent l'allure de leur fiche.
        assert_eq!(attr(BEE), None);
        assert_eq!(speed(BEE), 2.67);
    }
}

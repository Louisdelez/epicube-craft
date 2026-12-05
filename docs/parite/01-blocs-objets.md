# Parité 01 — Blocs et objets : Minecraft Java 26.3 face à Epicube Craft

Inventaire fait le 1er décembre 2026. Côté Minecraft : registres `net/minecraft/world/level/block/Blocks.java`
(878 blocs déclarés un par un, plus 18 familles de 16 couleurs et 15 familles de cuivre à 8 états),
`net/minecraft/world/item/Items.java`, `ToolMaterial.java`, `equipment/ArmorMaterials.java`, `food/Foods.java`,
`MaceItem.java`, `TridentItem.java`, et la liste exhaustive des noms donnée par `assets/minecraft/blockstates/` (1 288)
et `assets/minecraft/items/` (1 658). Côté Epicube : `shared/src/blocks.rs`, `items.rs`, `craft.rs`, avec quelques
vérifications dans `server/src/` et `client/src/lib.rs`. Sauf mention, les chemins Epicube sont relatifs à
`EpicubeCraft/shared/src/`.

Le comptage est fait par un script sur la liste complète des **1815 noms internes** de Minecraft (blocs et objets
réunis : un bloc qui a son objet compte une fois) : chaque nom est rangé dans exactement une ligne des tableaux,
aucun n'est oublié. Le nombre entre parenthèses (×n) dit combien de noms la ligne regroupe.

## Résumé chiffré

| | éléments | part |
|---|---:|---:|
| Noms internes Minecraft 26.3 (blocs 1288 + objets seuls 527) | **1815** | 100 % |
| **identique** (même rôle et mêmes chiffres, au thème près) | **92** | 5 % |
| **différent** (présent, mais au moins un chiffre ou une règle s'écarte) | **160** | 9 % |
| **absent** | **1563** | 86 % |
| dont éléments techniques ou créatifs (air de grotte, blocs de commande, œufs d'apparition…) | 104 | |
| absents qui comptent en survie (hors techniques) | 1467 | |

| Catégorie | éléments | identique | différent | absent |
|---|---:|---:|---:|---:|
| 1. Terrains et roches naturelles | 169 | 10 | 10 | 149 |
| 2. Minerais et blocs de matière | 30 | 4 | 10 | 16 |
| 3. Cuivre | 120 | 0 | 0 | 120 |
| 4. Végétation, arbres et cultures | 169 | 6 | 26 | 137 |
| 5. Eau, lave et océan | 69 | 1 | 1 | 67 |
| 6. Maçonnerie | 68 | 3 | 5 | 60 |
| 7. Couleurs | 357 | 0 | 3 | 354 |
| 8. Yomi (équivalent du Nether) | 20 | 0 | 4 | 16 |
| 9. Zénith (équivalent de l'End) | 7 | 0 | 6 | 1 |
| 10. Signal (redstone) | 31 | 8 | 13 | 10 |
| 11. Rails et chariots | 9 | 1 | 3 | 5 |
| 12. Lumière | 14 | 1 | 1 | 12 |
| 13. Utilitaires, stockage et postes de métier | 47 | 3 | 13 | 31 |
| 14. Décoration et divers | 16 | 0 | 0 | 16 |
| 15. Blocs techniques et créatif | 10 | 0 | 0 | 10 |
| 16. Bois et menuiserie | 239 | 3 | 4 | 232 |
| 17. Matériaux | 65 | 16 | 6 | 43 |
| 18. Outils | 73 | 3 | 23 | 47 |
| 19. Armes | 33 | 3 | 14 | 16 |
| 20. Armures | 42 | 12 | 12 | 18 |
| 21. Nourriture | 37 | 16 | 6 | 15 |
| 22. Transport | 23 | 0 | 0 | 23 |
| 23. Objets de collection et créatif | 167 | 2 | 0 | 165 |
| **Total** | **1815** | **91** | **159** | **1565** |

Epicube possède aujourd'hui **111 identifiants de blocs** (0 à 110, air compris, `blocks.rs:6-168`) et **116 objets**
(`items.rs:69-169`, dont 25 outils, 7 armes et 24 pièces d'armure). La plupart de ce qui existe est fidèle : les dégâts et
cadences des outils et épées, les points d'armure, la robustesse et la formule d'armure, la vitesse de minage par
matériau, la formule du temps de casse, la Fortune, les valeurs de faim et de saturation, les durées de combustion,
le portail de Yomi (cadre 2×3, 4 s, rapport 8). Ce qui manque, c'est surtout de la **largeur** : les couleurs, les
essences de bois, le cuivre, les potions, l'océan et la décoration.

### Écarts transversaux (valables pour tous les blocs)

1. **Pas de résistance aux explosions.** Epicube n'a qu'une dureté : une explosion casse tout bloc de dureté < 20
   (`server/src/mobs.rs:745-752`) et en rend 30 %. Minecraft lance des rayons dont l'énergie est rongée par la
   résistance de chaque bloc (pierre 6, planches 3, obsidienne et table d'enchantement 1 200, roche-mère 3 600 000),
   et rend 1/rayon des blocs (25 % pour la TNT). Conséquence : chez Epicube, l'autel d'enchantement et l'enclume
   (dureté 5, résistance 1 200 dans Minecraft) sautent à la dynamite. Dans les tableaux, une ligne reste
   « identique » si tout le reste concorde : la résistance est traitée ici, une fois pour toutes.
2. **Identifiants de blocs sur 8 bits** (`pub type B = u8`, `blocks.rs:4`), et les mods commencent à 160
   (`mods.rs:33`) : il reste **49 places** pour les blocs du jeu, alors que Minecraft en a 1288. Tout ajout
   d'envergure passe d'abord par là.
3. **Durabilités décalées d'une unité** : Epicube donne 60/132/251/1 562/2 032 usages (`items.rs:262`) quand
   Minecraft casse l'outil à 59/131/250/1 561/2 031 (`ItemStack.isBroken`, dégât ≥ maximum). Un coup de plus par outil.
4. **Cuisson en 8 s** (`craft.rs:295`) au lieu de 200 ticks = 10 s (fumoir 5 s au lieu de 4 s chez Epicube).
5. **Outil requis pour récolter** : Minecraft en marque plusieurs centaines (147 déclarations
   `requiresCorrectToolForDrops` dans `Blocks.java`, que les copies et les familles de couleurs et de cuivre multiplient) ; Epicube
   n'en connaît que 18 (`items.rs:570-579`). Tremie, distributeur, daruma, autel, enclume, bloc de reiseki, os,
   mousse pourpre se récoltent donc à la main chez Epicube.
6. **Peu d'orientation libre** : piliers, citrouilles sculptées, etc. n'ont pas d'axe (les troncs ont le leur depuis
   D6a, et les marches prennent leurs coins depuis D6c).

## Les 15 manques les plus importants pour le jeu (classés)

| # | Manque | Pourquoi d'abord | Proposition japonaise |
|---:|---|---|---|
| 1 | **Feu** (`fire`, `soul_fire`) : propagation, bois qui brûle, briquet qui enflamme, dégâts | la lave, le briquet, Yomi, les flèches enflammées, le fumoir… tout s'appuie dessus | « Kaji » : flammes orangées ; à Yomi, l'onibi déjà présent devient vrai feu bleu |
| 2 | **Potions et alambic** (≈ 20 objets et blocs : alambic, fioles, verrue, poudre de blaze, œil fermenté, melon scintillant, souffle de dragon…) | effets, combat, exploration de Yomi ; c'est un des grands systèmes du jeu | « Kusuri » : remèdes de l'herboriste dans des fioles de céramique, alambic « yakken » (mortier à remèdes) |
| 3 | **Perle lancée, œil et cadre du portail de l'End** | sans eux, pas de progression vers le dragon telle que Minecraft la règle (forteresses, 12 cadres) | Perle d'esprit qu'on lance pour se téléporter ; « Œil de Ryūjin » qui guide vers le sanctuaire ; cadres de « porte de lune » |
| 4 | **Bateaux** (11 bateaux et radeaux, 11 avec coffre) | seul moyen de traverser l'océan ; pêche, exploration | Barque « sampan », radeau de bambou « ikada », « tarai-bune » (cuve flottante) |
| 5 | **Cuivre** (minerai, lingot, 7 outils et armes, 4 armures, 120 blocs qui vert-de-grisent, paratonnerre, ampoule, golem) | tout un palier d'outils et de construction des versions récentes | Cuivre « dō » qui prend la patine vert-de-gris « rokushō » des toits de temples |
| 6 | **Minerais bruts et pépites** (fer, or, cuivre bruts, pépites, blocs bruts) | règle la Fortune, la fonte en haut-fourneau, les butins | « Minerai brut » en pépites « tsubu » ; lingots coulés en barres « ita-gane » |
| 7 | **Lapis-lazuli** (minerai, objet, bloc) — fait (D5d) : le gunjō | coût de chaque enchantement ; sans lui, l'autel n'a pas la règle de Minecraft | « Pierre d'ultramarine (gunjō) » des peintres |
| 8 | **Teintures et les 16 couleurs** (≈ 350 noms : laine, tapis, verre, béton, terre cuite, lits, bannières, bougies…) | construction et décoration ; plus gros bloc d'absents | Teintures végétales « some » (indigo aizome, garance akane, carthame beni…) |
| 9 | **Carte, boussole, horloge, longue-vue** (+ 16 cartes d'explorateur) | orientation et commerce des cartographes | Carte « ezu », boussole « hōi-ban », horloge « wadokei » à heures temporaires |
| 10 | **Stockage** : tonneau, coffre piégé, coffre de l'Ender, boîtes de shulker, coffre double | le cœur de l'organisation d'une partie | Jarre « kame », coffre piégé « karakuri », « Coffre du kami » partagé, « furoshiki » enchanté |
| 11 | **Postes de métier** : table de forge, meule, tailleur de pierre, métier à tisser, table de cartographie, d'archerie, pupitre, haut-fourneau | métiers des villageois, amélioration au tamahagane, réparation | Forge « kajiba », meule « toishi », tailleur « ishiku », métier « hata », table du cartographe, de l'archer, pupitre « kendai », haut-fourneau « tatara » |
| 12 | **Les autres essences de bois** et leurs déclinaisons (trappes, portillons, panneaux, boutons, plaques, écorçage) | construction de base ; trappes et portillons sont des blocs de jeu, pas que de déco | Hinoki, matsu, kiri, keyaki, ichō, sakura… ; trappe « tsuki-ita », portillon « kido » |
| 13 | **Pommes et carottes dorées, totem d'immortalité** | survie, combats de boss | « Pêche d'or de longévité », « Daikon doré », « Omamori d'immortalité » |
| 14 | **Arbalète, flèches spéciales, charges** (arbalète, flèche spectrale, flèches à effet, boule de feu, charge de vent) | armes à distance et redstone (distributeurs) | Arbalète « dōkyū », flèche « kaburaya » sifflante (spectrale), « ofuda de vent » |
| 15 | **Océan** (prismarine, varech, herbes et coraux, conduit, éponge, lanterne marine, cœur de la mer) | un tiers du monde ; monuments et ruines | Palais de Ryūgū-jō : « pierre de corail », « lanterne de Ryūgū », « joyau des marées » (conduit) |

## Conventions des tableaux

- **Élément Minecraft** : nom interne ; `*` remplace un mot (ex. `minecraft:*_wool` = les 16 laines).
- **état** : `identique`, `différent` (en quoi, chiffres à l'appui) ou `absent`. Une famille est notée par son état
  dominant ; l'écart est précisé.
- Chiffres de dureté donnés en « dureté / résistance » ; temps de casse = dureté × 1,5 s avec le bon outil.
- Quand l'élément Epicube remplace plusieurs éléments Minecraft (fusion), la ligne le dit.

---

## Blocs

### 1. Terrains et roches naturelles

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:air` | vide | `AIR` blocks.rs:6 | identique | — |
| `minecraft:cave_air` `minecraft:void_air` (×2) | air technique des grottes et hors du monde | — | absent (technique, sans effet visible) | — |
| `minecraft:stone` | 1,5/6 ; pioche bois ; donne la pierre taillée | Pierre `STONE` blocks.rs:7 | identique | — |
| `minecraft:grass_block` | 0,6 ; pelle ; donne de la terre ; s'étend sur la terre éclairée | Herbe `GRASS` blocks.rs:8 (propagation `server/src/sim.rs:311`) | identique | — |
| `minecraft:dirt` | 0,5 ; pelle | Terre `DIRT` blocks.rs:9 | identique | — |
| `minecraft:coarse_dirt` `minecraft:rooted_dirt` `minecraft:podzol` `minecraft:mycelium` (×4) | terre stérile, terre à racines (racines pendantes), podzol (champignons), mycélium (s'étend, champignons) ; 0,5–0,6 | Terre nebari `NE_TSUCHI` (D6f), terre aretsuchi `ARETSUCHI`, humus fuyodo `FUYODO`, kinshi `KINSHI` (D6) | identique : terre à racines (0,5, houe → terre et racines, engrais → racines dessous, sol des plantes, sous l'arbre-satsuki et ses racines), terre stérile (houe → terre, boue), podzol et mycélium (rendent la terre sans soie, champignons à toute lumière, le mycélium s'étend) ; le podzol ne s'enneige pas, et il n'y a pas encore de chemin de terre | terre sèche de rizière, terre à racines de cèdre, humus de cryptomeria, « terre à shiitake » |
| `minecraft:dirt_path` | chemin (pelle sur l'herbe), haut de 15/16, 0,65 | — | absent | « Sentier sandō » de gravier tassé |
| `minecraft:farmland` | 0,6 ; houe ; humide à ≤ 4 de l'eau ; piétinée, redevient terre | Terre labourée `FARMLAND` blocks.rs:32 | différent : dureté 0,5 (items.rs:528) ; piétinement non trouvé | — |
| `minecraft:clay` | 0,6 ; pelle ; donne 4 boules d'argile | Argile nendo `NENDO` (D5f) | différent : dureté, pelle, quatre boules (sans Fortune), Toucher de soie, 4 boules → un bloc, cuisson, flûte sous le tambour comme Minecraft ; se trouve en disques sous l'eau peu profonde et en taches dans les grottes moussues (D6f) | — |
| `minecraft:mud` `minecraft:packed_mud` `minecraft:mud_bricks` `minecraft:mud_brick_*` (×6) | boue (eau sur terre), boue tassée, briques crues et leurs demi-blocs, marches, muret | Boue `DORO`, boue tassée `DORO_KATAME` (`shared/src/hirugi.rs`, D6) | partiel : boue (collision 14/16, pelle 0,5, fiole d'eau sur la terre, sol de la mangrove) et boue tassée (boue + blé, 1 / 3) identiques ; briques de doro et leurs formes identiques (D7a) ; la boue sur les concrétions qui s'égoutte en argile reste à faire | boue de rizière « doro », torchis « tsuchikabe » et ses briques |
| `minecraft:sand` | 0,5 ; pelle ; tombe | Sable `SAND` blocks.rs:16 (chute `server/src/sim.rs:69`) | identique | — |
| `minecraft:red_sand` | sable rouge des badlands | Sable rouge `AKASUNA` (D7a) | partiel : 0,5 à la pelle, tombe, cuit en verre, porte cactus et satokibi, fait l'akasagan ; les badlands qui le portent restent à faire (E2) | sable volcanique rouge d'Aso |
| `minecraft:gravel` | 0,6 ; pelle ; tombe ; silex 10 % (14,3 / 25 / 100 % selon Fortune) | Gravier `GRAVEL` blocks.rs:17 | différent : silex 12,5 % sans table Fortune (items.rs:718-724) | — |
| `minecraft:suspicious_sand` `minecraft:suspicious_gravel` (×2) | archéologie : se brossent et rendent un objet | Sable à fouiller `hakkutsu::HORI_SUNA`, gravier à fouiller `hakkutsu::HORI_JARI` (D16i) | identique : 0,25, rien à la casse, tombent et se brisent ; dix coups de hake (un par 10 ticks), paliers 1/3/6, l'objet devant la face brossée, rebouchés après 2 s ; tables du kofun du désert (pyramide) et des ruines enfouies (sous les torii en ruine) ; puits du désert et ruines marines absents (E) | « Sable de kofun à fouiller » |
| `minecraft:bedrock` | incassable | Roche-mère `BEDROCK` blocks.rs:13 | identique | — |
| `minecraft:snow_block` | 0,2 ; pelle requise ; donne 4 boules de neige | Neige `SNOW` blocks.rs:20 | différent : c'est un sol enneigé (0,5, donne de la terre, items.rs:528 et 678), qui tient le rôle de l'herbe sous la neige ; aucun vrai bloc de neige | « Neige tassée (yukimuro) » |
| `minecraft:snow` | couche de neige de 1 à 8 étages ; 0,1 ; pelle | — | absent | couches de neige poudreuse « yuki » |
| `minecraft:powder_snow` | on s'y enfonce et on gèle ; s'escalade en bottes de cuir | neige poudreuse konayuki `kori::KONAYUKI` (E2e) | identique : on s'y enfonce (0,9 du pas, sans élan), on y gèle (140 ticks, puis 1 point toutes les 40, 5 aux créatures de feu, ralenti jusqu'à moitié), le cuir en garde, les bottes de cuir portent et font remonter, elle éteint en fondant, efface la chute, ne laisse rien ; le samouraï squelette y devient yuki-bushi | « Neige de yuki-onna » |
| `minecraft:ice` | 0,5 ; pioche ; ne donne rien ; glisse (0,98) ; devient eau si on la casse, fond à la lumière ≥ 12 | Glace `ICE` blocks.rs:21 | différent : glisse comme il faut (`client/src/lib.rs:2051`) mais ne fond pas et ne laisse pas d'eau | — |
| `minecraft:packed_ice` `minecraft:blue_ice` (×2) | glace compacte (0,5, ne fond pas) ; glace bleue (2,8, glisse 0,989) | glace tassée `kori::ASSHUKU` et glace bleue aogōri `kori::AOGORI` (E2d) | identique : 0,5 et 2,8, ne fondent pas, Toucher de soie seul, glissance 0,98 et 0,989, recettes de neuf | glace du lac Suwa, glace bleue de la mer d'Okhotsk |
| `minecraft:frosted_ice` | glace temporaire des Semelles givrantes | — | absent | givre laissé par les waraji de yuki-onna |
| `minecraft:obsidian` | 50/1 200 ; pioche diamant ; cadre de portail | `OBSIDIAN` blocks.rs:31 | identique | — |
| `minecraft:crying_obsidian` | 50/1 200 ; lumière 10 ; sert à l'ancre de réapparition | — | absent | « Obsidienne en larmes » de Yomi |
| `minecraft:granite` `minecraft:polished_granite` `minecraft:granite_*` `minecraft:polished_granite_*` (×7) | granite, poli, demi-blocs, marches, muret ; 1,5/6 | Mikage-ishi et mikage-ishi poli, leurs demi-blocs, marches, muret (`shared/src/ishi.rs`, D7a) | partiel : blocs, formes, dureté, poli (4 → 4) et amas du monde (2 par chunk sous 60, un chunk sur 6 de 64 à 128, D7b) identiques ; sa recette (diorite + quartz) attend le quartz (D12) | granit « mikage » rose de Kobe |
| `minecraft:diorite` `minecraft:polished_diorite` `minecraft:diorite_*` `minecraft:polished_diorite_*` (×7) | idem | Senryoku-gan et senryoku-gan poli, et leurs formes (D7a) | partiel : comme le granite, en amas dans le monde (D7b) ; sa recette (muraille + quartz) attend le quartz (D12) | diorite tachetée « senryoku-gan » |
| `minecraft:andesite` `minecraft:polished_andesite` `minecraft:andesite_*` `minecraft:polished_andesite_*` (×7) | idem | Anzan-gan et anzan-gan poli, et leurs formes (D7a) | identique : diorite + muraille → 2, poli 4 → 4, amas du monde (D7b) | andésite d'Izu « anzan-gan » |
| `minecraft:calcite` | 0,75 ; pioche ; autour des géodes | Hōkai-seki (D7a) | identique : le bloc, et sa couche dans la paroi des géodes (D7b) | calcite « hōkai-seki » |
| `minecraft:*tuff*` (×14) | tuf et sa famille (poli, briques, sculpté, demi-blocs, marches, murets) ; 1,5/6 | Ōya-ishi, poli, briques, sculpté, briques sculptées, et leurs formes (D7a) | identique (blocs, formes, recettes, amas de l'ardoise : 2 par chunk, D7b) | pierre d'Ōya, tuf vert taillé en briques |
| `minecraft:deepslate` | 3,0/6 ; pioche ; donne l'ardoise taillée ; sous y = 0 | Ardoise `SLATE` blocks.rs:113 | identique : rend l'ardoise de muraille (elle-même au Toucher de soie), ne cuit pas (D7b) ; commence sous la cote 64 du monde d'Epicube | — |
| `minecraft:cobbled_deepslate*` `minecraft:polished_deepslate*` `minecraft:deepslate_brick*` `minecraft:deepslate_tile*` `minecraft:chiseled_deepslate` `minecraft:cracked_deepslate_*` (×19) | ardoise taillée, polie, briques, carreaux, fendue, sculptée, avec demi-blocs, marches, murets ; 3,5/6 | Ardoise de muraille, polie, briques, carreaux, fendus, sculptée, et leurs formes (D7a) | identique : blocs, formes, recettes et four ; l'ardoise minée rend l'ardoise de muraille (D7b) | ardoise d'Ogatsu « suzuri-ishi » (pierre à encre) en dalles et carreaux |
| `minecraft:reinforced_deepslate` | 55/1 200, insensible aux pistons ; cités anciennes | Ardoise scellée `kurayami::FUIN` (E7c) : 55 à la main, 1 200 aux explosions, aucun poussoir ne la bouge, ne rend rien ; l'Ōmon des Cités de Kurayami | identique | — |
| `minecraft:infested_*` (×7) | blocs piégés : un poisson d'argent en sort | 7 pierres à ishi-mushi (`shared/src/mushi.rs`, D10j) | fait | pierre hantée par les « mushi » |
| `minecraft:pointed_dripstone` | 1,5/3 ; stalactite qui tombe et blesse, stalagmite qui double les dégâts de chute ; goutte vers un chaudron | Concrétion `STALACTITE` (D15f, module `shonyu`) : sens et épaisseur, soudure, chute et pointe qui blesse, pointe dressée, pousse, gouttes vers le kama, boue en argile | conforme (ni trident, ni créatures empalées, ni gouttes visibles) | concrétion de shōnyū |
| `minecraft:dripstone_block` | 1,5/1 ; fait pousser les concrétions sous l'eau | Roche de shōnyū `shonyu::SHONYU` (D15f) : quatre concrétions, grottes à concrétions, pousse sous une source | conforme | roche de grotte calcaire « shōnyū-seki » |
| `minecraft:amethyst_cluster` | 1,5 ; lumière 5 ; 4 éclats à la pioche (Fortune) ; pousse sur l'améthyste bourgeonnante | Cristal de roche `CRYSTAL` blocks.rs:115 : 4 éclats de suishō à la pioche (Fortune), 2 sinon, lui-même au Toucher de soie (D14a) ; six sens, lumière 5, pousse sur la roche-mère (D15g) | conforme | — |
| `minecraft:amethyst_block` `minecraft:budding_amethyst` `minecraft:small_amethyst_bud` `minecraft:medium_amethyst_bud` `minecraft:large_amethyst_bud` (×5) | bloc d'améthyste (1,5, carillonne) ; bloc bourgeonnant (inamovible, ne se récolte pas) ; 3 tailles de bourgeons (lumière 1 / 2 / 4) | Bloc de suishō, roche-mère, petite pousse, pousse, grande pousse (`suisho`, D15g) : carillon, pousse de stade en stade, lumières 1/2/4, Toucher de soie, roche-mère sans récolte et cassée par les poussoirs | conforme (pas de pousse dans l'eau) | roche-mère de cristal « suishō » qui bourgeonne, pousses de cristal |
| `minecraft:basalt` | 1,25/4,2 ; pioche ; orientable | Basalte `BASALT` blocks.rs:116 | différent : dureté 1,5 (items.rs:531), sans axe | — |
| `minecraft:polished_basalt` `minecraft:smooth_basalt` (×2) | basalte poli et lisse | — | absent | basalte poli de Genbudō |
| `minecraft:magma_block` | 0,5 ; brûle qui marche dessus (sauf accroupi) ; lumière 3 ; bulles descendantes | Roche ardente `awa::ARDENT` (D15e) : quatre crèmes de braise, filons de Yomi, brûlure, colonne descendante | conforme (les créatures ne s'y brûlent pas) | — |
| `minecraft:netherrack` | 0,4 ; pioche requise ; brûle sans fin une fois allumé | Roche de Yomi `ABYSS_ROCK` blocks.rs:43 | identique (le feu éternel suivra le feu, manque n° 1) | — |
| `minecraft:soul_sand` | 0,5 ; pelle ; vitesse × 0,4 ; colonnes de bulles montantes | Sable des âmes `SOUL_SAND` blocks.rs:125 | différent : vitesse × 0,58 (`client/src/lib.rs:2033`) ; colonnes de bulles montantes (D15e) | — |
| `minecraft:soul_soil` | 0,5 ; feu bleu ; pas de ralentissement | — | absent | « Terre des âmes » |
| `minecraft:crimson_nylium` | 0,4 ; pioche ; donne de la netherrack sans Toucher de soie | Mousse pourpre `CRIMSON_MOSS` blocks.rs:123 | différent : dureté 0,5 (items.rs:528), récoltable sans pioche | — |
| `minecraft:warped_nylium` | idem, bleu | — | absent | mousse bleu-vert du bois des âmes |
| `minecraft:*blackstone*` (×17) | pierre noire, polie, briques, dorée (donne parfois des pépites), bouton, plaque, demi-blocs, marches, murets | Sumi-ishi : familles `ishi` 50 à 55 (D12i) | partiel : brut, poli, briques, fendues, sculpté, doré, avec demi-blocs, marches et murets ; pépites du doré (Fortune), four, scie, pierre des outils et du four ; pas encore de bouton ni de plaque de sumi-ishi | pierre noire de Nachi (« nachiguro », celle des pions de go) |
| `minecraft:end_stone` | 3,0/9 ; pioche | Pierre céleste `ZENITH_STONE` blocks.rs:46 | identique | — |
| `minecraft:end_stone_brick*` (×4) | briques de pierre de l'End et dérivés | Briques célestes `ishi::CELESTE` (D13l) : bloc, demi-bloc, marches, muret | identique | — |
| `minecraft:purpur_*` (×4) | blocs, piliers, demi-blocs, marches des cités de l'End | Jade lilas `ishi::JADE` et son pilier `ishi::JADE_PILIER` (D13l) | différent : pas encore de cités du Zénith (E7) | — |
| `minecraft:sulfur` `minecraft:sulfur_slab` `minecraft:sulfur_stairs` `minecraft:sulfur_wall` `minecraft:polished_sulfur*` `minecraft:sulfur_brick*` `minecraft:chiseled_sulfur` (×13) | **nouveau en 26.3** : roche de soufre (1,5/6, pioche) et sa famille de 13 | Iō-ishi, poli, briques, sculpté, et leurs formes (D7c) | partiel : blocs, formes et recettes (4 → 4 polis → 4 briques, sculpté de deux demi-blocs) identiques ; le soufre des pointes et le soufre actif sont faits (D15i) ; les grottes d'iō les portent (E3) | soufre jaune des sources chaudes « iō » (Owakudani) |
| `minecraft:potent_sulfur` | **26.3** : sous l'eau, devient geyser (sec, mouillé, dormant, éruption, continu) | Funki-ishi `kanketsu::FUNKI` (D15i) | identique : 9 iō, 1,5/6 à la pioche ; gaz de nausée, somnolence et jets sur la roche ardente, jet sans fin sur la lave, hauteur 5 × l'eau ; la vitesse du jet est la nôtre | « Kanketsusen », geyser d'onsen qui projette vers le haut |
| `minecraft:sulfur_spike` | **26.3** : pointe de soufre (1,5/3), pousse comme une concrétion | Iō-toge `kanketsu::TOGE` (D15i), et l'iō `items::IO` (4 iō-toge) | identique : formes, soudure, chute et appui des concrétions, pousse sous l'iō-ishi (3 cases au plus) ; jamais gorgée d'eau | aiguille de soufre des fumerolles |
| `minecraft:cinnabar` `minecraft:cinnabar_*` `minecraft:polished_cinnabar*` `minecraft:chiseled_cinnabar` (×13) | **26.3** : cinabre (1,5/6) et sa famille de 13 | Shinsha, poli, briques, sculpté, et leurs formes (D7c) | partiel : blocs, formes et recettes identiques ; on le trouve dans les grottes d'iō (E3) | cinabre « shu », le rouge des torii ; s'accorde avec le bois laqué vermillon |

### 2. Minerais et blocs de matière

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:coal_ore` | 3,0/3 ; pioche bois ; 1 charbon ; 0–2 XP ; Fortune | Minerai de charbon `COAL_ORE` blocks.rs:20 | identique (items.rs:679, 636) | — |
| `minecraft:deepslate_coal_ore` `minecraft:deepslate_iron_ore` `minecraft:deepslate_gold_ore` `minecraft:deepslate_diamond_ore` `minecraft:deepslate_redstone_ore` (×5) | minerais dans l'ardoise : dureté 4,5 | les mêmes minerais, méta 1 (blocks.rs:578-623) | différent : dureté 3,0 au lieu de 4,5 (items.rs:535) | — |
| `minecraft:iron_ore` | 3,0 ; pioche pierre ; 1 fer brut (Fortune) | Minerai de fer `IRON_ORE` | identique (D4a) : 1 fer brut, Fortune ; 4,5 dans l'ardoise | — |
| `minecraft:gold_ore` | 3,0 ; pioche fer ; 1 or brut | Minerai d'or `GOLD_ORE` | identique (D4a) | — |
| `minecraft:nether_gold_ore` | 3,0 ; toute pioche ; 2–6 pépites ; 0–1 XP | `GOLD_ORE` méta 2, « or de Yomi » | identique (D4a) | — |
| `minecraft:diamond_ore` | pioche fer ; 1 diamant ; 3–7 XP | `DIAMOND_ORE` blocks.rs:24 | identique | — |
| `minecraft:redstone_ore` | pioche fer ; 4–5 poudres ; 1–5 XP ; s'allume (9) quand on le touche | Minerai de reiseki `VOLT_ORE` blocks.rs:25 | différent : 3–5 poudres (items.rs:681), ne s'allume pas | — |
| `minecraft:copper_ore` `minecraft:deepslate_copper_ore` (×2) | pioche pierre ; 2–5 cuivre brut | Minerai d'akagane `COPPER_ORE` (méta 1 : dans l'ardoise, 4,5) | identique (D4a) | minerai d'akagane |
| `minecraft:lapis_ore` `minecraft:deepslate_lapis_ore` (×2) | pioche pierre ; 4–9 lapis ; 2–5 XP | Minerai de gunjō `GUNJO_ORE` (méta 1 : dans l'ardoise, 4,5) | identique (D5d) | « Pierre d'ultramarine (gunjō) » |
| `minecraft:emerald_ore` `minecraft:deepslate_emerald_ore` (×2) | montagnes ; 1 émeraude ; 3–7 XP | Maizōkin `maizokin::MAIZOKIN` (meta 1 : dans l'ardoise), E4 | identique : 1 koban (Fortune), 3 à 7 points, pioche de fer, 3 ou 4,5 de dureté, Toucher de soie, four | koban enfouis des montagnes (maizōkin) |
| `minecraft:nether_quartz_ore` | 1 quartz ; 2–5 XP | — | absent | filon de cristal de braise dans la roche de Yomi |
| `minecraft:ancient_debris` | 30/1 200 ; pioche diamant ; cuit en fragment | Sable de fer `SATETSU` blocks.rs:130 | identique (items.rs:539, 576 ; cuisson craft.rs:261 ; survit aux explosions) | — |
| `minecraft:iron_block` | 5/6 ; pioche pierre ; 9 lingots | Bloc de fer `IRON_BLOCK` blocks.rs:52 | identique (craft.rs:128-129) | — |
| `minecraft:redstone_block` | 5/6 ; pioche ; source de 15, sans lumière | Bloc de reiseki `VOLT_BLOCK` blocks.rs:70 | différent : émet 4 de lumière (blocks.rs:528), se récolte à la main | — |
| `minecraft:gold_block` `minecraft:diamond_block` `minecraft:emerald_block` `minecraft:lapis_block` (×4) | blocs de stockage 9 → 1 ; 3 à 5 de dureté ; base de balise | Blocs d'or et de diamant `GOLD_BLOCK`, `DIAMOND_BLOCK` (D4a) | différent : or, diamant et gunjō (`GUNJO_BLOCK`, D5d) identiques, base du phare tōrō (D13h) ; l'émeraude est le bloc de koban (`toro::KOBAN_BLOCK`, D13h) | blocs de koban, d'ultramarine |
| `minecraft:coal_block` | 9 charbons ; combustible 800 s | Bloc de charbon `COAL_BLOCK` (D4a) | identique | — |
| `minecraft:netherite_block` | 50/1 200 ; 9 lingots ; base de balise | Bloc de tamahagane `toro::TAMAHAGANE_BLOCK` (D13h) | fait | bloc de tamahagane |
| `minecraft:raw_iron_block` `minecraft:raw_gold_block` `minecraft:raw_copper_block` (×3) | 9 minerais bruts | Blocs de fer, d'or et d'akagane bruts (D4a) | identique (les veines géantes qui les sèment attendent E) | — |

### 3. Cuivre

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*copper_block` `minecraft:*exposed_copper` `minecraft:*weathered_copper` `minecraft:*oxidized_copper` `minecraft:*cut_copper*` `minecraft:*chiseled_copper` (×40) | cuivre plein, taillé, sculpté, demi-blocs et marches ; 4 états de vert-de-gris + 4 cirés ; 3/6 ; s'oxyde au hasard, se gratte à la hache | Bloc d'akagane, akagane taillé, ciselé (mon en losange), demi-bloc et marches, neuf, terni, patiné, rokushō, cirés ou non (D4c, `copper.rs`) | identique (patine, cire, hache, foudre, recettes ; les découpes au tailleur de pierre viendront avec lui) | — |
| `minecraft:*copper_door` `minecraft:*copper_trapdoor` (×16) | porte et trappe de cuivre, s'ouvrent à la main **et** au signal | Porte d'akagane (fenêtre à croisillons kumiko) et trappe d'akagane, 4 patines, cirées ou non (D4e, `portes.rs`) | identique (3/6, recettes de six et quatre lingots, patine, cire, hache) | — |
| `minecraft:*copper_grate` (×8) | grille ajourée, laisse passer la lumière et l'eau | Grille d'akagane, 4 patines, cirée ou non (D4c) | différent : laisse passer la lumière et le regard, mais ne se remplit pas d'eau (pas encore de blocs gorgés d'eau) | — |
| `minecraft:*copper_bulb` (×8) | ampoule : bascule à chaque impulsion ; lumière 15/12/8/4 selon l'oxydation | Ampoule d'akagane à croisillons kumiko (D4c) : bascule au front montant, lumière 15/12/8/4, balance 15, ne conduit pas | identique | — |
| `minecraft:*copper_chest` (×8) | coffre de cuivre, rangé par le golem de cuivre | Tansu d'akagane `COPPER_CHEST` (D4f, shared/src/copper.rs) | différent : 3/6, pioche de pierre, 27 cases, verdit, se cire et se gratte sans perdre son contenu, trémie et balance ; se double avec son pareil de même patine (D8a) ; le karakuri y puise (D4g) | tansu aux ferrures d'akagane |
| `minecraft:*copper_golem_statue` (×8) | statue du golem de cuivre (oxydé jusqu'à se figer) ; 4 poses, clic → pose suivante, comparateur = pose + 1, hache → golem | Statue de karakuri `COPPER_STATUE` (D4g, `server/src/mobs/karakuri.rs`) : 4 patines cirées ou non, 4 poses | identique (3/6, se rend avec sa pose, poussée → objet, patine, cire, hache, ranimée par la hache neuve et non cirée) | statue « karakuri ningyō » figée par la patine |
| `minecraft:*lightning_rod` (×8) | paratonnerre : attire la foudre (rayon 128), donne un signal | Hiraishin, 4 patines, ciré ou non (D4d) : 3/6, pioche de pierre, adossé à la face visée ; attire la foudre à 128 blocs s'il est le plus haut de sa colonne ; frappé, 15 de ki 8 ticks (fort vers son support), redevient neuf | différent : pas d'étincelles pendant l'orage (les particules viendront en F4), ne se remplit pas d'eau | — |
| `minecraft:*copper_bars` `minecraft:*copper_chain` `minecraft:*copper_lantern` (×24) | barreaux, chaînes et lanternes de cuivre (lanterne : lumière 15) | Koshi, kusari et tsuri-doro d'akagane, 4 patines, cirés ou non (D4d) : comme ceux de fer, verdissent ; le tsuri-doro à flamme verte | différent : ne se remplissent pas d'eau | — |

### 4. Végétation, arbres et cultures

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:flower_pot` `minecraft:potted_*` (×40) | pot de fleurs et ses états garnis (une plante par état) | Hachi `hachi::HACHI` (D16a) | identique : 3 briques en V, plante mise et reprise, rend pot et plante ; 44 plantes (pas encore les racines de Yomi ni la propagule) | pot de bonsaï « hachi » |
| `minecraft:cherry_leaves` | 0,2 ; cisailles ; donne des pousses (5 %) et des bâtons ; se désagrège sans tronc à ≤ 6 | Feuillage de sakura `LEAVES` (essences de `woods.rs`, D6a) | identique : pousse 5 %, un ou deux bâtons 2 %, chances de la Fortune (`leaf_drops`, items.rs) ; venu d'un arbre, il tombe à plus de six feuillages d'un tronc (`server/src/arbres.rs`) ; posé à la main, il reste ; les ciseaux le rendent tel quel | — |
| `minecraft:oak_leaves` | idem, plus 0,5 % de pomme | Feuillage de hinoki (D6a) | identique : comme le feuillage de sakura, plus 0,5 % de pomme | — |
| `minecraft:spruce_leaves` | 0,2 ; pousse 5 %, bâtons 2 % | Feuillage de sugi `CEDAR_LEAVES` (D6a) | identique : pousse 5 %, bâtons 2 %, se désagrège loin d'un tronc | — |
| `minecraft:red_poplar_leaves` | **26.3** : feuillage rouge du peuplier (automne) | Feuillage rouge de kaede `MAPLE_LEAVES` (D6a) | identique : butin et désagrégation des feuillages ; le kaede a son tronc | — |
| `minecraft:birch_leaves` `minecraft:jungle_leaves` `minecraft:acacia_leaves` `minecraft:dark_oak_leaves` `minecraft:pale_oak_leaves` `minecraft:mangrove_leaves` `minecraft:orange_poplar_leaves` `minecraft:yellow_poplar_leaves` (×8) | les 8 autres feuillages d'arbres (bouleau, jungle, acacia, chêne noir, pâle, palétuvier, peuplier orange et jaune) | Feuillages de shirakaba, kusu, matsu, keyaki, yanagi et hirugi ; feuillages orange et doré du kaede (`woods.rs`, D6a) | identique : butin de chaque table (pousse 2,5 % pour le kusu, aucune pour le hirugi, pomme 0,5 % pour le keyaki), désagrégation, ciseaux ; le feuillage de hirugi ne porte pas encore de pousse pendue | — |
| `minecraft:azalea_leaves` `minecraft:flowering_azalea_leaves` (×2) | feuillages d'azalée | Feuillages de satsuki `woods::SATSUKI_LEAVES`, `SATSUKI_HANA_LEAVES` (D6f) | identique : feuillages (chute loin du tronc, feu 30/60, ciseaux), lâchent leur satsuki à 5 % (Fortune), bâtons 2 %, compost 30 % et 50 % | satsuki (皐月, azalée du Japon) |
| `minecraft:bamboo` `minecraft:bamboo_sapling` (×2) | 1,0 ; cassé d'un coup à l'épée ; pousse jusqu'à 12–16 ; combustible 2,5 s | Bambou `BAMBOO` et sa pousse takenoko `TAKENOKO` (`server/src/croissance.rs`, D6f) | identique : 1,0 (la pousse aussi), cassés d'un coup à l'épée ; planté dans la terre il devient pousse, qui sort sa tige une fois sur trois au tick (lumière 9) ; tige fine puis épaisse dès la troisième, petites feuilles puis grandes aux deux du sommet, arrêt une fois sur quatre dès 11 et toujours à 16 ; posé sur une tige il en garde l'épaisseur ; l'engrais sur la tige comme sur la pousse ; combustible 2,5 s ; la tige n'est pas décalée au hasard dans sa case | — |
| `minecraft:cherry_sapling` | pousse : 0 ; se plante sur terre ; 45 % par engrais | Pousse de sakura `SAPLING` (`server/src/arbres.rs`, engrais `server/src/farm.rs`) | identique : deux étapes à 1/7 sous 9 de lumière, 45 % par engrais, nid de mitsubachi 5 % près des fleurs | — |
| `minecraft:oak_sapling` `minecraft:spruce_sapling` `minecraft:birch_sapling` `minecraft:jungle_sapling` `minecraft:acacia_sapling` `minecraft:dark_oak_sapling` `minecraft:pale_oak_sapling` `minecraft:poplar_sapling` (×8) | 8 autres pousses ; géants à quatre pousses (épicéa, jungle), chêne noir et chêne pâle à quatre seulement | Pousses de hinoki, sugi, shirakaba, kusu, matsu, keyaki, yanagi et kaede (`woods.rs`, `grown` de `trees.rs`, D6a) | identique : mêmes arbres (un grand hinoki sur dix, un kaede de l'une des trois couleurs), mêmes géants, même place demandée | — |
| `minecraft:mangrove_propagule` | pousse de palétuvier : pend aux feuilles (engrais), se plante aussi sous l'eau | Pousse de hirugi, pousse pendue `HIRUGI_TSURI` (D6a, D6) | partiel : se plante (aussi sur l'argile nendo et la boue) et pousse sur ses racines ; la pousse pendue (âge 0 à 4, un âge par tick au hasard ou poudre d'os, rendue mûre seulement, née de la poudre d'os sur un feuillage ou sous les feuillages du monde) est identique ; elle ne vit pas encore sous l'eau | — |
| `minecraft:short_grass` | herbe haute ; 0 ; remplaçable ; 12,5 % de graines de blé | Herbes susuki `TALLGRASS` blocks.rs:43 | différent : donne aussi soja 5 %, daikon 4 %, graines de kabocha 3 % (items.rs) ; pour le reste identique : ciseaux, engrais → hautes herbes kaya, touffes `patch_grass_*` (D6f) | — |
| `minecraft:tall_grass` `minecraft:fern` `minecraft:large_fern` `minecraft:bush` `minecraft:short_dry_grass` `minecraft:tall_dry_grass` `minecraft:dead_bush` `minecraft:red_shrub` (×8) | herbes de 2 blocs, fougères, buisson, herbes sèches, buisson mort, arbuste rouge (**26.3**) | Hautes herbes kaya `KAYA`, fougère warabi `WARABI`, grande fougère zenmai `ZENMAI`, sasa `SASA`, kareshiba `KARESHIBA`, haute herbe sèche `KARE_SUSUKI`, kareki `KAREKI` (`shared/src/kusa.rs`, D6f) | identique pour les sept premiers : sols, deux blocs, engrais (grandir, essaimer), butin (graines 12,5 %, ciseaux, bâtons 0–2), compost, feu, touffes `patch_*` par biome ; l'arbuste rouge reste absent | fougère « warabi », « zenmai », bambou nain « sasa » |
| `minecraft:poppy` | fleur ; 0 ; teinture rouge ; compost 65 % | Lycoris rouge `FLOWER` blocks.rs:44 | identique (teinture rouge depuis D5a) | — |
| `minecraft:dandelion` `minecraft:golden_dandelion` `minecraft:blue_orchid` `minecraft:allium` `minecraft:azure_bluet` `minecraft:*_tulip` `minecraft:oxeye_daisy` `minecraft:cornflower` `minecraft:lily_of_the_valley` (×12) | petites fleurs (une teinture chacune), touffes par biome, engrais sur l'herbe, butinées ; pissenlit doré (**26.3**) : 8 pépites autour d'un pissenlit, garde un petit petit | Tanpopo, tanpopo dorée, kakitsubata, azami, nazuna, tsubaki, oniyuri, shirayuri, nadeshiko, nojigiku, kikyō, suzuran (`shared/src/flowers.rs`, D5b) | différent : teintures, touffes (`flower_default`, `flower_warm`, `flower_plains` et son bruit, `flower_swamp`, `flower_flower_forest`), engrais, abeilles, compost 65 %, feu et tanpopo dorée comme Minecraft ; ni soupe suspecte (pas d'effet), ni pot de fleurs | — |
| `minecraft:sunflower` `minecraft:lilac` `minecraft:rose_bush` `minecraft:peony` (×4) | grandes fleurs de deux blocs, deux teintures, engrais qui en fait tomber une ; tournesol des plaines aux tournesols, les trois autres dans les forêts de fleurs ; le tournesol regarde l'est | Himawari, hagi, tsutsuji, shakuyaku (`shared/src/flowers.rs`, D5c) | différent : deux moitiés, pose, casse, support, teintures, engrais, compost, touffes `patch_sunflower` et `forest_flowers` comme Minecraft ; l'himawari ne se tourne pas vers l'est | — |
| `minecraft:pink_petals` | 1 à 4 pétales tournés, ajoutés au clic et à l'engrais, une teinture rose ; tapis des bosquets de cerisiers | Pétales de sakura `flowers::HANABIRA` (D5c) | identique : nombre et sens, ajout, engrais, casse, teinture, compost 30 %, touffes `flower_cherry` | — |
| `minecraft:wither_rose` `minecraft:torchflower` `minecraft:pitcher_plant` `minecraft:wildflowers` `minecraft:open_eyeblossom` `minecraft:closed_eyeblossom` `minecraft:spore_blossom` (×7) | autres fleurs (une teinture chacune) ; rose du wither : inflige le wither ; fleur-œil : s'ouvre la nuit | Kuro-higanbana, kagaribibana, gekka bijin éclos et fermé, utsubokazura, nobana, kusudama (`shared/src/flowers.rs`, D6f) | différent : sept sur sept ; teintures, compost, feu, pose (le kuro-higanbana aussi sur les sols de Yomi, le kusudama sous un appui), fanaison au contact du kuro-higanbana (joueurs seulement), gekka bijin qui s'ouvre la nuit et se ferme le jour en entraînant ses voisins, nobana comme les pétales, spores du kusudama ; touffes `wildflowers_birch_forest`, `pale_garden_flowers`, `flower_pale_garden` ; graines anciennes en D6g (sans renifleur), ni poison des abeilles, ni sons du gekka bijin | higanbana blanc (wither), fleur de lune « gekka bijin » (s'ouvre la nuit) |
| `minecraft:cactus` | 0,4 ; sur le sable ; blesse au contact (1 par coup) ; détruit les objets | Cactus `CACTUS` blocks.rs:45 | identique : pique joueurs et mobs au contact (un point par demi-seconde, `server/src/lib.rs`, `server/src/mobs.rs`), détruit les objets tombés dessus | saboten |
| `minecraft:cactus_flower` | fleur posée sur un cactus | Fleur de saboten `CACTUS_FLOWER` (`server/src/croissance.rs`) | identique : éclot au sommet d'un saboten (10 %, 25 % à trois de haut, quatre côtés libres), arrête sa pousse, se pose aussi sur un champ ou un appui en son milieu, teinture rose, compost 30 % ; un saboten des dunes sur quatre fleuri (D6f) | fleur de figuier de Barbarie |
| `minecraft:sugar_cane` | canne : pousse près de l'eau jusqu'à 3 ; donne papier et sucre | Satokibi `SATOKIBI` (`server/src/croissance.rs`) | identique : pousse au bord de l'eau jusqu'à 3, papier et sucre | roseau « yoshi » (papier washi) et canne à sucre d'Okinawa |
| `minecraft:vine` | lianes : s'étendent, se grimpent | Liane tsuta `TSUTA` (`shared/src/tsuta.rs`) | identique : cinq faces (pas le dessous), appui sur une face pleine ou sous une liane, pose dans l'ordre du regard, faces qui tombent, propagation de VineBlock (1 sur 4, cinq dans 9 × 3 × 9, coins, haut, bas), règle `spread_vines`, escalade, ciseaux seuls (× 2), 0,2 à la hache, feu (15, 100), compost 50 %, katagami yamagata ; décorateurs des kusu, kusu géants, hinoki des marais (25 %) et hirugi (12,5 %), 127 essais par chunk dans les jungles (D6f) ; différent : pas de teinte du biome | lierre du Japon « tsuta » |
| `minecraft:glow_lichen` | 0,2 ; lumière 7 ; se pose sur toute face ; cisailles pour le récolter | Lichen hotaru `HOTARU` (`shared/src/hotaru.rs`, D6f) | identique : une à six faces contre une face pleine, faces qui tombent, pose dans l'ordre du regard et ajout, lumière 7, engrais (MultifaceSpreader : même case, même plan, autour du coin), 0,2 à la hache, ciseaux seuls (une pièce par face, × 2), feu (15, 100), remplaçable, compost 50 % ; grottes (104–156 essais, 13 sous le sol, recherche à 20) ; pas encore dans l'eau | lichen « hotaru » |
| `minecraft:moss_block` `minecraft:moss_carpet` (×2) | mousse : 0,1 ; houe ; l'engrais la propage ; tapis de mousse | Mousse `MOSS`, tapis de mousse `MOSS_CARPET` (`server/src/croissance.rs`, D6f) | identique : 0,1 à la houe, feu (5, 100), poussoir qui la détruit, compost 65 % / 30 % ; engrais : la tache `moss_patch_bonemeal` (rayons 2–3, bords 75 %, sol remplaçable, végétation 60 %), 2 mousses → 3 tapis, tapis sur tout sauf l'air ; grottes moussues tapissées, végétation complète (satsuki, tapis, herbes, grandes herbes) | — |
| `minecraft:pale_moss_block` `minecraft:pale_moss_carpet` `minecraft:pale_hanging_moss` (×3) | mousse pâle du jardin pâle | Haigoke `HAIGOKE`, tapis `HAIGOKE_SHIKI` (et son haut `HAIGOKE_SHIKI_UE`), pendante `HAIGOKE_TARE` (`shared/src/haigoke.rs`, D6f) | identique : 0,1 à la houe, feu (5, 100), tache à l'engrais, tapis qui montent contre les murs et tapis du haut, pendante aux ciseaux, allongée à l'engrais ; au pied des yanagi du jardin pâle et sous leurs branches | haigoke, la mousse cendrée du jardin de yanagi |
| `minecraft:creaking_heart` | cœur d'arbre qui fait naître un « grinceur » la nuit | Cœur de kodama `KODAMA` (`shared/src/kodama.rs`, D6f) | identique pour le bloc : déraciné, endormi le jour, éveillé la nuit entre deux bûches de yanagi, hache 10 / 10, poussoir bloqué, 1 à 3 amas d'urushi (+ Fortune), soie, 20 à 24 d'expérience né dans l'arbre, recette, un yanagi sur dix du jardin pâle ; le kodama qu'il fait naître aussi (D10o) | cœur de « kodama », l'esprit des arbres |
| `minecraft:resin_clump` `minecraft:resin_block` `minecraft:*resin_brick*` (×8) | résine (déposée quand on frappe le grinceur), bloc, briques | Amas d'urushi `URUSHI_KAI`, bloc d'urushi `URUSHI`, brique d'urushi `URUSHI_RENGA` (D6f) | identique pour l'amas (faces comme le lichen, une pièce par face, 9 ↔ bloc), le bloc (cassé d'un coup) et la brique (four, 0,1) ; les briques d'urushi, leurs formes et les briques sculptées (D7a) aussi ; la résine des coups au kodama aussi (D10o) | laque brute « urushi » et briques de laque |
| `minecraft:azalea` `minecraft:flowering_azalea` (×2) | buissons d'azalée (pousse d'arbre des grottes) | Satsuki `SATSUKI`, `SATSUKI_HANA` (D6f) | identique : pavé sur tiges, sols, engrais 45 % → arbre-satsuki (BendingTrunkPlacer, RandomSpreadFoliagePlacer, terre nebari), compost 65/85 %, végétation de la mousse (4 et 7 sur 96), arbre enraciné au-dessus des grottes moussues | satsuki |
| `minecraft:cave_vines` `minecraft:cave_vines_plant` (×2) | lianes des grottes ; baies lumineuses (lumière 14) | Liane hozuki `HOZUKI`, `HOZUKI_PLANT` (`server/src/croissance.rs`) | identique : bout qui pousse vers le bas (une fois sur dix, jusqu'à l'âge 25, mûr une fois sur neuf), bout et liane qui s'échangent, appui sous une face pleine ou une liane, lumière 14 mûre, cueillette au clic, engrais qui mûrit, ne rend que ses lanternes, s'escalade, feu (15, 60), l'eau l'emporte ; 188 essais par chunk dans les grottes moussues (colonnes de cave_vines) (D6f) | lianes à lanternes « hōzuki » |
| `minecraft:big_dripleaf` `minecraft:big_dripleaf_stem` `minecraft:small_dripleaf` (×3) | grande feuille qui bascule sous le poids | Akita-buki `AKITABUKI`, tige `AKITABUKI_E`, fuki `FUKI` (`shared/src/fuki.rs`, D6f) | identique : bascule 10/10/100 sous un corps, flèche qui la fait basculer, ki qui la redresse, plus rien ne tient sur la feuille basculée, appuis (big et small_dripleaf_placeable), pièces qui tombent ensemble, 0,1 (hache) et 0 (ciseaux seuls), engrais (+1 ; fuki → 2 à 5), compost 65/30 %, feu (60, 100), taches d'argile et mares des grottes moussues ; différent : ni eau dans leurs cases (pas de waterlogging), ni fuki sur la terre sous l'eau | pétasites « fuki » et « akita-buki » |
| `minecraft:hanging_roots` `minecraft:leaf_litter` `minecraft:firefly_bush` (×3) | racines pendantes, litière de feuilles, buisson à lucioles (lumière 2) | Buisson hotarubukuro `HOTARUBUKURO`, racines higene `HIGENE` (D6f) | le buisson à lucioles est identique (lumière 2, engrais qui essaime, se rend lui-même, touffes au bord de l'eau et au marais), avec ses lucioles (lumière ≤ 13, 0,7 par tick, 10 × 5 × 10, 10 à 15 s ; pas sur Roblox) ; les racines pendantes aussi (sous une face pleine, ciseaux, compost 30 %, feu, sous les grottes de l'arbre-satsuki), sans tenir l'eau ; la litière ochiba `OCHIBA` aussi (une à quatre feuilles tournées, empilement, une pièce par feuille, sol plein, remplaçable sauf par elle-même pleine, feu 60/100, compost 30 %, combustible 5 s, feuillage au four → litière, PlaceOnGroundDecorator 96/4/2 au pied des arbres des forêts mêlées, bois de keyaki et érablières) | litière de momiji « ochiba », « hotarubukuro » |
| `minecraft:brown_mushroom` `minecraft:red_mushroom` `minecraft:brown_mushroom_block` `minecraft:red_mushroom_block` `minecraft:mushroom_stem` (×5) | champignons (lumière 1 pour le brun), géants à l'engrais | Shiitake `SHIITAKE`, beni-tengu-take `BENITENGU`, chapeaux `ONI_SHIITAKE` `ONI_BENITENGU` et pied `KINOKO_E` (`shared/src/kinoko.rs`, D6f) | identique : ombre (< 13) sur un bloc plein, extension 1 sur 25 (cinq dans 9 × 3 × 9), lumière 1 pour le shiitake ; géants à l'engrais (40 %, sur la terre), formes, hauteurs, place et faces de Minecraft, bois sombres (2,5 % et 5 %) ; 0,2 à la hache, butin de -6 à 2, pied au Toucher de soie, compost 85 / 65 % ; touffes de surface (`brown/red_mushroom_normal`, `_taiga`, `_old_growth`, `_swamp` : 96 essais, 7 / 3, à couvert) | shiitake, beni-tengu-take géants |
| `minecraft:shelf_mushroom` | **26.3** : champignon en console sur un tronc | Saru-no-koshikake `blocks::SARU`, règles dans `shared/src/saru.rs` (D6g) | partiel : petit ou grand, sur tout flanc plein, tombe sans appui, emporté par l'eau et le poussoir, engrais, 1 ou 2, 0, inflammable, compost 65 %, rebond aux trois quarts et chute de moitié, kinoko-jiru, kaede de l'érablière et kaede poussés (fréquence choisie : 1 arbre sur 3) ; manquent le colporteur, le ragoût de lièvre et la soupe suspecte | « saru-no-koshikake » (polypore) |
| `minecraft:lily_pad` | 0 ; sur l'eau ; on marche dessus | Lotus `LOTUS` blocks.rs:119 | identique | — |
| `minecraft:wheat` | culture (8 stades) et gerbe ; mûr : 1 gerbe + 1–4 graines | Riz `WHEAT` blocks.rs:33, gerbe `WHEAT_ITEM` items.rs:76 | identique (D6g : 8 stades, engrais +2–5 ; mûr : 1 gerbe + 1–4 graines, Fortune +1 essai aux graines, `items::crop_drops`) | — |
| `minecraft:wheat_seeds` | se sèment ; compost 30 % | Grains de riz `SEEDS` items.rs:75 | identique | — |
| `minecraft:carrots` `minecraft:carrot` (×2) | culture et carotte (3 / 3,6) ; mûre : 1–4 | Daikon `CARROT` blocks.rs:34, `CARROT_ITEM` items.rs:78 | identique (D6g : 8 stades ; mûr : 2–5, Fortune +1 essai ; pas mûr : 1) | — |
| `minecraft:potatoes` `minecraft:potato` (×2) | culture et pomme de terre (1 / 0,6) ; 2–5 ; 2 % de pomme de terre empoisonnée | Soja `SOY` blocks.rs:91, `SOY_BEANS` items.rs:105 (1 / 0,6) | identique (D6g : 8 stades ; mûr : 2–5, Fortune +1 essai ; 2 % de soja noirci en plus, sans Fortune) | — |
| `minecraft:poisonous_potato` | 2 / 1,2 ; 60 % de poison | Soja noirci `items::SOJA_NOIRCI` | identique (D6g : 2 / 1,2, Poison I 5 s six fois sur dix ; ni compost, ni semis) | — |
| `minecraft:baked_potato` | 5 / 6 | Edamame `EDAMAME` items.rs:106 (cuisson craft.rs:265) | identique | — |
| `minecraft:beetroots` `minecraft:beetroot` `minecraft:beetroot_seeds` `minecraft:beetroot_soup` (×4) | betterave (1 / 1,2), graines, soupe (6 / 7,2) | Kabu `KABU`, `KABU_ITEM`, `KABU_SEEDS`, kabu-jiru `KABU_JIRU` | identique (D6g : 4 âges, pousse 2 fois sur 3, engrais +1 trois fois sur quatre ; mûr : 1 kabu + 1–4 graines ; teinture rouge ; soupe de six kabu ; champs de village, coffres des maisons ; sanglier et grue) | — |
| `minecraft:pumpkin` | 1,0 ; hache ; se sculpte aux cisailles (4 graines) | Kabocha `KABOCHA` blocks.rs:96 | identique (D4f : 1,0, hache ; les cisailles la sculptent et projettent 4 graines devant, `server/src/golem.rs` ; D6g : quatre graines à l'établi, touffes de 96 un chunk sur 300) | — |
| `minecraft:pumpkin_stem` `minecraft:attached_pumpkin_stem` (×2) | tige (8 stades) qui fait naître la citrouille à côté | Tige de kabocha `STEM` blocks.rs:95 | différent : 4 stades | — |
| `minecraft:pumpkin_seeds` | 4 par citrouille aux cisailles | Graines de kabocha `KABOCHA_SEEDS` items.rs:122 | différent : 1 graine par tranche (craft.rs:92) | — |
| `minecraft:melon` `minecraft:melon_stem` `minecraft:attached_melon_stem` (×3) | pastèque : 3–7 tranches à la casse ; tige à 8 stades | Suika `SUIKA`, tige `SUIKA_STEM` | identique (D6g : dureté 1, hache ; 3–7 tranches, Fortune +0 à son niveau, 9 au plus, entière au Toucher de soie ; tige à 8 stades qui s'accroche à son fruit et se redresse quand on le cueille ; touffes dans la bambouseraie) | — |
| `minecraft:melon_slice` | 2 / 1,2 | Tranche de suika `SUIKA_SLICE` | identique (D6g : 2 / 1,2, compost 50 %, neuf font la suika) | — |
| `minecraft:melon_seeds` | 1 tranche → 1 graine | Graines de suika `SUIKA_SEEDS` | identique (D6g : une tranche, une graine ; compost 30 %) | — |
| `minecraft:carved_pumpkin` `minecraft:jack_o_lantern` (×2) | citrouille sculptée (se porte, cache des enderman), lanterne (lumière 15) | Kabocha sculptée `CARVED_KABOCHA`, kabocha-chochin `KABOCHA_LANTERN` (D4f) | fait : posées face au joueur, 1,0, hache, la chochin éclaire de 15 et se fabrique sur une torche ; la kabocha sculptée se porte sur la tête et cache du yūrei (D10n) | visage d'oni sculpté, chochin |
| `minecraft:sweet_berry_bush` `minecraft:sweet_berries` (×2) | buisson (4 stades) qu'on cueille sans l'arracher ; épines ; baie 2 / 0,4 | Buisson de kokemomo `KOKEMOMO`, baies `KOKEMOMO_MI` (D6g) ; le théier `TEA` reste à part | identique (D6g : âges 0–3, une fois sur cinq avec 9 de lumière au-dessus, engrais +1 ; cueilli à 2 ou 3 : 1–2 baies, une de plus à 3, retour à 1 ; cassé : 1–2 / 2–3 baies + Fortune ; épines : 1 point à qui y bouge (sauf l'abeille), pas à 0,8, chute à 0,75 ; baie 2 / 0,4, se plante sur la terre ou la terre labourée, compost 30 % ; brûle (60, 100) ; touffes de 96 en taïga, un chunk sur 12) ; le kitsune les cueille (D9o) | — |
| `minecraft:glow_berries` | 2 / 0,4 ; se plante au plafond | Fruit de hozuki `items::HOZUKI_MI` | identique : 2 / 0,4, se pose sous un plafond (liane au-dessus d'une liane), compost 30 % (D6f) | baie de « hōzuki » lumineuse |
| `minecraft:cocoa` `minecraft:cocoa_beans` (×2) | cabosse sur bois de jungle ; teinture brune, cookies | Cabosse de kakao `KAKAO`, fève `KAKAO_MAME` (`shared/src/kakao.rs`, D6f) | identique : contre le flanc d'un tronc de kusu (bille, bois, écorcés ou non), tournée vers lui, trois âges (une chance sur cinq par tic aléatoire, engrais +1), formes de 4 + 2 × âge sur 5 + 2 × âge, 1 fève (3 mûre), 0,2 à la hache, résistance 3, ne brûle pas, compost 65 %, teinture brune, biscuits ; kusu des jungles une fois sur cinq (CocoaDecorator : trois bûches du bas, un côté sur quatre, âge au hasard), jamais sur ceux d'une pousse | cacaoyer « kakao » |
| `minecraft:torchflower_crop` `minecraft:torchflower_seeds` `minecraft:pitcher_crop` `minecraft:pitcher_pod` (×4) | cultures anciennes du renifleur | Pousse de kagaribibana `KAGARI_NAE`, graines `KAGARI_TANE` ; pousse d'utsubokazura `UTSUBO_NAE`, cosse `UTSUBO_SAYA` (D6g) | différent : identiques à la terre labourée (kagaribibana : âges 0–1, deux tentatives sur trois avec 9 de lumière, s'ouvre en fleur ; utsubokazura : âges 0–4, 8 de lumière, deux blocs dès l'âge 3 s'il y a de l'air, mûre elle rend la plante ; engrais +1 ; graine ou cosse avant ; compost 30 % ; la grue les mange) ; on ne les trouve pas encore, faute de renifleur (D9) | — |
| `minecraft:hay_block` | 9 blés ; 0,5 ; réduit de 80 % les dégâts de chute | Botte de wara `WARA` blocks.rs:433 | identique : 9 gerbes de riz, 0,5, à la houe, brûle (60, 20), 80 % de la chute retenus, couchée comme un tronc selon la face visée (D6), nourrit les montures, compost 85 % | botte de paille de riz « wara-zuka » |

### 5. Eau, lave et océan

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:water` | source et écoulement (portée 7), seau | Eau `WATER` blocks.rs:14 | identique (écoulement détaillé dans la note fluides) | — |
| `minecraft:lava` | source et écoulement (4 en surface, 8 dans le Nether), lumière 15, met le feu | Lave `LAVA` blocks.rs:15 (coule 4 fois moins vite, `server/src/sim.rs:76`) | différent : ne met pas le feu ; on la traverse côté client (note 00, problème 2) | — |
| `minecraft:bubble_column` | colonne de bulles (montante sur sable des âmes, descendante sur magma) | Colonne de bulles `awa` (D15e) : metas `UP`/`DOWN` d'une source d'eau, poussée, jet au sommet, souffle repris, bulles | conforme (ni objets, ni bateaux, ni créatures portés ; ni remous ni son) | — |
| `minecraft:kelp` `minecraft:kelp_plant` `minecraft:dried_kelp_block` (×3) | varech qui pousse ; bloc séché, combustible 200 s | Kombu `KOMBU` (dans l'eau, meta `KELP` + âge), bloc de nori `NORI_BLOCK` | identique | — |
| `minecraft:seagrass` `minecraft:tall_seagrass` `minecraft:sea_pickle` (×3) | herbes marines ; cornichons de mer (lumière 6 à 15 selon le nombre) | Amamo `AMAMO` (D9f), petit et grand, dans l'eau (meta `AMAMO_*`) ; ciseaux, poudre d'os ; umi-hotaru `umihotaru::UMIHOTARU` (D15e), une à quatre, dans l'eau ou à sec | conforme | lucioles de mer « umi-hotaru » |
| `minecraft:dead_*coral*` (×20) | coraux morts (blocs, coraux, éventails) | Sango blanchis `sango` (D15a) : bloc, corail, éventail au sol ou au mur | identique | — |
| `minecraft:*coral_block` `minecraft:*coral_fan` `minecraft:*coral_wall_fan` `minecraft:*_coral` (×20) | 5 coraux vivants en 4 formes ; meurent hors de l'eau | Coraux sango `sango` (D15a) : kuda, momo, awa, hi, tsuno ; blanchissent hors de l'eau ; récifs des mers chaudes | identique | — |
| `minecraft:prismarine*` `minecraft:dark_prismarine*` (×12) | pierres du monument et dérivés, éclats et cristaux de prismarine | Pierres de Ryūgū `ishi::RYUGU`, `RYUGU_BRIQUES`, `RYUGU_SOMBRE` (D15b), demi-blocs, marches, muret ; éclats et perles de Ryūgū | identique (sans l'animation de couleur de la prismarine) | — |
| `minecraft:sea_lantern` | 0,3 ; lumière 15 | Lanterne de Ryūgū `ryugu::TORO` (D15b) | identique | — |
| `minecraft:sponge` `minecraft:wet_sponge` (×2) | absorbe l'eau (rayon 7, 65 blocs) ; sèche au four | Kaimen `kaimen::KAIMEN`, kaimen gorgé d'eau `kaimen::NURE` (D15c) | identique (sans les gouttes qui tombent du kaimen gorgé d'eau) | — |
| `minecraft:conduit` | conduit : respiration et vision sous l'eau, attaque les monstres | Kanju `kanju::KANJU` (D15d) | identique (sans la cage qui tourne ni l'œil qui suit ; l'eau ne se voit pas dans sa case) | — |
| `minecraft:turtle_egg` `minecraft:sniffer_egg` `minecraft:frogspawn` `minecraft:dried_ghast` (×4) | œufs de tortue, de renifleur, frai ; ghast desséché (se réhydrate) | Œufs d'umigame `UMIGAME_TAMAGO` (D9f), frai de gama `GAMA_TAMAGO` (D9i), œuf de baku `BAKU_TAMAGO` (D9l) | différent : pas de ghast desséché | œufs de tortue de mer, frai de grenouille « kaeru », « kappa desséché » à réhydrater |

### 6. Maçonnerie

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:cobblestone` | 2/6 ; pioche ; cuit en pierre | Pierre de muraille `COBBLE` blocks.rs:10 | identique | — |
| `minecraft:cobblestone_slab` | 2/6 | Demi-muraille `COBBLE_SLAB` blocks.rs:149 | identique | — |
| `minecraft:cobblestone_stairs` | marches à coins | Marches de muraille `COBBLE_STAIRS` blocks.rs:157 | identique : coins sortants et rentrants calculés sur les marches voisines (D6c, `blocks::stair_form`) | — |
| `minecraft:stone_slab` | demi-dalle de pierre : 2,0/6 | Dalle de pierre `STONE_SLAB` blocks.rs:148 | différent : dureté 1,5 (prise sur la pierre, items.rs:516) | — |
| `minecraft:stone_stairs` | marches de pierre | Marches de sanctuaire `STONE_STAIRS` blocks.rs:156 | identique : coins (D6c) | — |
| `minecraft:bricks` | 2/6 ; 4 briques cuites (argile) | Tuiles kawara `BRICK` blocks.rs:48 | identique : quatre tuiles kawara cuites (boule d'argile au four, 0,3) (D7b) | — |
| `minecraft:brick_slab` | | Demi-tuiles kawara `KAWARA_SLAB` blocks.rs:151 | identique | — |
| `minecraft:brick_stairs` | | Pente de toit kawara `KAWARA_STAIRS` blocks.rs:159 | identique : coins (D6c) | — |
| `minecraft:*_wall` (×9) | murets de pierre, pierre moussue, briques, briques de pierre, grès, briques du Nether : poteaux reliés, hauts de 1,5 pour qui saute | Murets de toutes les familles de pierre (`ishi::wall_boxes`, D7a) | identique : 6 par recette, raccords aux murets, palissades, kido en travers et faces pleines, poteau absent en ligne droite, côtés hauts sous un dessous plein, poteau gardé par un muret, une torche, un panneau, une bannière, une dalle, un fil ou ce qui pose au milieu (D7c), 1,5 de haut ; murets du Nether avec lui (D12) ; la coupe à la tailleuse de pierre vient avec les établis (D8) | murets « ishigaki » de château |
| `minecraft:mossy_cobblestone*` `minecraft:*stone_brick*` `minecraft:smooth_stone` `minecraft:smooth_stone_slab` (×13) | pierre moussue, briques de pierre (moussues, fendues, sculptées), pierre lisse et dérivés | Muraille moussue, pierres d'ishigaki (moussues, fendues, sculptée), pierre lisse et leurs formes (D7a) | identique (recettes à la mousse ou à la liane, four, demi-blocs sculptés) | pierres de rempart « kirikomi-hagi », moussues |
| `minecraft:*sandstone*` (×18) | grès, sculpté, taillé, lisse, rouge, et dérivés | Sagan et akasagan, sculptés, taillés, lisses, et leurs formes (D7a) | identique : blocs, formes, duretés (0,8, demi-blocs 2), recettes, et le sagan sous le sable des plages (6) et du désert (30) (D7b) ; l'akasagan des badlands vient avec eux (E2) | grès des dunes de Tottori |
| `minecraft:quartz_*` `minecraft:*_quartz*` (×9) | quartz (bloc, pilier, briques, sculpté, lisse, dérivés) ; le minerai est déjà rangé | — | absent | marbre blanc « dairi-seki » |
| `minecraft:nether_bricks` `minecraft:nether_brick_*` `minecraft:*_nether_brick*` (×9) | briques du Nether (rouges, fendues, sculptées) et barrière | `shared/src/ishi.rs` (`KURO`, `KURO_FENDU`, `KURO_SCULPTE`, `BENI`), `KURO_FENCE` | fait (D12h) : bloc, demi-bloc, marches, muret des kuro-renga et des beni-renga ; fendues au four, sculptées de deux demi-blocs ; palissade (4 blocs + 2 briques → 6) qui ne se relie qu'à ses pareilles ; dureté 2, résistance 6 | **kuro-renga** (briques noires des forteresses de Yomi), **beni-renga** (rouges) |
| `minecraft:terracotta` | terre cuite : 1,25/4,2 | Terre cuite suyaki `SUYAKI` (D5f) | différent : argile cuite (0,35), 1,25/4,2, pioche, comme Minecraft ; pas de pays de canyons où la trouver (E2) | — |
| `minecraft:petrified_oak_slab` | ancienne dalle de chêne (technique) | — | absent (technique) | — |

### 7. Couleurs

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:white_wool` | 0,8 ; 4 ficelles ; cisailles × 5 | Fourrure blanche `WOOL` blocks.rs:36 (craft.rs:101) | identique : 0,8, 4 ficelles, cisailles × 5 (items.rs) | — |
| `minecraft:*_wool` (×15) | 15 autres laines (teinture) | Fourrures de couleur `dyes::wool` (D5a, `shared/src/dyes.rs`) | identique : 0,8, cisailles × 5, teinture + fourrure d'une autre couleur (dye_*_wool), inflammables, son et note de la laine | soies teintes « kinu » : indigo, garance… |
| `minecraft:*_wool_stairs` `minecraft:*_wool_slab` (×32) | **26.3** : marches et demi-blocs de laine (16 × 2) | — | absent | coussins « zabuton » empilés |
| `minecraft:white_carpet` | tapis : 0,1 ; 2 laines → 3 ; 1/16 de haut | Mōsen blanc `dyes::carpet` (D5e) ; le tatami `TATAMI` (6 gerbes → 2) est un bloc propre à Epicube | identique : 0,1, 2 fourrures → 3, natte d'un seizième, support, feu, eau, combustible | — |
| `minecraft:*_carpet` (×15) | 15 autres tapis | Mōsen de couleur `dyes::carpet` (D5e) | identique : teinture + mōsen d'une autre couleur (dye_*_carpet) | tapis de feutre « mōsen » des cérémonies |
| `minecraft:straw_bed` | **26.3** : lit de paille (0,2), sans couleur ; 3 bottes de foin → 4 ; ne fixe pas la réapparition, se défait quand on le quitte | Natte goza `GOZA` (D5g) | identique : 3 bottes de wara → 4, pile de 16, 0,2, deux cases, base de 4/16 et oreiller de 5/16, inflammable (30/60), compost 85 % ; passe la nuit sans fixer la réapparition ; se défait sans rien rendre dès qu'on la quitte, et à l'usage hors de la surface | — |
| `minecraft:red_bed` | lit : 2 blocs ; dort la nuit, fixe la réapparition ; explose ailleurs (5) ; rebond 0,75, chute ÷ 2 | Futon rouge `dyes::futon` (D5g) | identique : deux cases (pied visé, chevet devant soi), 0,2, défait par un poussoir, butin du chevet seul, moitié orpheline défaite avec son butin, rebond 0,75 (sauf accroupi) et chute ÷ 2, explosion 5 avec le feu hors de la surface (`server/src/sommeil.rs`, `server/src/lib.rs`) | — |
| `minecraft:*_bed` (×15) | 15 autres couleurs | Futons de couleur `dyes::futon` (D5g) ; le blanc est `BED` | identique : 3 fourrures de la couleur sur 3 planches ; une teinture reteint un futon d'une autre couleur (`dye_*_bed`) | — |
| `minecraft:*_dye` (×16) | 16 teintures (fleurs, encre, lapis, cacao, os…) | Teintures `dyes::dye` (D5a, objets 475 à 490) | différent : les 16 teintures, leurs neuf mélanges, la fourrure, le tanuki et les colliers comme Minecraft ; sources : os → blanche, lycoris → rouge, fleur de saboten → rose, saboten au four → verte ; les fleurs (D5b, D5c) et le gunjō (D5d) donnent les autres ; fève de kakao → brune (D6f) ; il manque la source de la noire (encre D9) et la teinture du cuir et des panneaux | teintures végétales « some » : indigo « ai », garance « akane », carthame « beni », gardénia « kuchinashi » |
| `minecraft:*_stained_glass` `minecraft:*_stained_glass_pane` (×32) | verre et vitres teints (16 + 16) | Parois et cloisons shoji teintes `dyes::glass`, `dyes::pane` (D5e) | différent : recettes, dureté, lumière, Toucher de soie et liaisons comme Minecraft ; du papier opaque à l'œil, pas un verre translucide ; pas de couleur de faisceau (pas de balise) | papier shoji teint « iro-washi » |
| `minecraft:*_glazed_terracotta` (×16) | terre cuite émaillée : motif orienté, inamovible au piston gluant | Carreaux d'Arita `dyes::glazed` (D5f) | différent : cuisson du raku (0,1), 1,4, pioche, tourné vers le joueur, poussé mais jamais tiré ni entraîné par un bloc collant, comme Minecraft ; quatre motifs (kiku, seigaiha, asanoha, karakusa) pour seize couleurs, les mêmes sur les six faces | — |
| `minecraft:*_terracotta` (×16) | 16 terres cuites teintes | Raku `dyes::terracotta` (D5f) | identique (8 suyaki autour d'une teinture → 8 ; 1,25/4,2 ; pioche ; couleurs moyennes de Minecraft) | — |
| `minecraft:*_concrete_powder` (×16) | poudre (tombe) qui durcit au contact de l'eau | Poudre de shikkui `dyes::powder` (D5f) | identique (teinture, 4 sables, 4 graviers sans forme → 8 ; 0,5 ; pelle ; tombe ; durcit dessus et sur les côtés, à la pose dans l'eau, et dans la première eau rencontrée en tombant) | — |
| `minecraft:*_concrete` `minecraft:*_concrete_stairs` `minecraft:*_concrete_slab` (×48) | béton 1,8/1,8 et (**26.3**) ses marches et demi-blocs | Shikkui `dyes::concrete`, `concrete_slab`, `concrete_stairs` (D5f) | différent : 1,8/1,8, pioche, 3 → 6 demi-blocs, 6 → 4 marches comme Minecraft ; pas encore de découpe au tailleur de pierre (D8) ; marches sans coins | — |
| `minecraft:*_banner` (×32) | bannières et bannières murales (16 + 16), motifs | Bannières nobori `dyes::banner`, `dyes::wall_banner` (D5h, `shared/src/nobori.rs`, `server/src/banniere.rs`) | identique : 6 fourrures d'une couleur sur un bâton, pile de 16, 1 de dureté, hache, sans collision, inamovible au poussoir, 16 sens debout et 4 au mur, appui massif, pose qui suit les directions du regard ; 6 motifs au plus parmi 42, gardés par le bloc et rendus à la chute ; copie à l'établi, lavage au kama, combustible 300 ticks, note du bois | — |
| `minecraft:candle` `minecraft:*_candle` (×17) | bougies (1 à 4, lumière 3/6/9/12), 17 couleurs | Bougie rōsoku `ROSOKU` et bougies teintes `dyes::candle` (D5g) | différent : une corde sur un rayon de cire, teinte sans reteinte, 1 à 4 par case, 0,1, appui au centre, lumière 3 par bougie allumée, briquet, lanceur et tir enflammé, mouchée de la main vide, comme Minecraft ; ne se gorge pas d'eau (l'eau ne l'éteint pas), pas de charge de vent pour la moucher, ni flammèche ni grésillement | — |
| `minecraft:candle_cake` `minecraft:*_candle_cake` (×17) | gâteau surmonté d'une bougie | Kagami-mochi à la bougie `kagami::KAGAMI_ROSOKU` (D16k, la bougie dans la meta) | identique : bougie piquée sur un mochi entier (17 sortes), briquet, hidama, flèche enflammée et lance-objets l'allument (3), la main vide sur la bougie ou le kamaitachi la mouche, une part mangée la fait tomber, cassé il ne rend que la bougie, balance 14 ; l'eau ne l'éteint pas | kagami-mochi à la bougie |
| `minecraft:shulker_box` `minecraft:*_shulker_box` (×17) | boîte qui garde son contenu une fois cassée (27 cases), 17 couleurs | D13e | fait (couvercle qui saute sans tourner ; collision d'un bloc entier, ouvert ou non ; pas de pose par distributeur ; pas d'infobulle du contenu) | **jūbako**, la boîte laquée à couvercle, nue mauve nacré ou teinte (`jubako::START..END`) |
| `minecraft:*_bundle` `minecraft:bundle` (×17) | sac à 64 places de poids (1 + 16 couleurs) | — | absent | bourse « kinchaku » |
| `minecraft:*_cushion` (×16) | **26.3** : coussin posable (pile de 16), 16 couleurs | — | absent | coussin « zabuton » |
| `minecraft:*_harness` (×16) | harnais du ghast heureux (16 couleurs) | — | absent | harnais de nuage pour un « kumo » apprivoisé |

### 8. Yomi (équivalent du Nether)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:nether_portal` | voile du portail : incassable (−1) ; lumière 11 ; 4 s ; rapport 8 | Voile de torii `ABYSS_PORTAL` blocks.rs:45 (voyage `server/src/lib.rs:2128` ; 4 s et rapport 8 : `docs/monde.md`) | différent : dureté 5 (items.rs:537), on peut le casser comme un bloc | — |
| `minecraft:fire` | feu : se propage, brûle bois et laine, blesse, s'éteint sous la pluie ; lumière 15 | — | absent | flammes « kaji » |
| `minecraft:soul_fire` | feu bleu sur sable et terre des âmes ; lumière 10 ; blesse plus | Onibi `ONIBI` blocks.rs:127 | différent : ne blesse pas, ne s'allume pas au briquet (pas de feu) | — |
| `minecraft:glowstone` | 0,3 ; lumière 15 ; 2–4 poudres (Fortune, max 4) | Bloc de braise `EMBER` blocks.rs:38 | différent : toujours 2 cristaux (items.rs:682) | — |
| `minecraft:shroomlight` | 1,0 ; lumière 15 ; sur les champignons géants | — | absent | lampion-champignon « hitodama-take » |
| `minecraft:nether_wart` `minecraft:nether_wart_block` `minecraft:warped_wart_block` (×3) | verrue (culture de Yomi, base des potions) ; blocs de verrue | — | absent | « Herbe de Yomi » (yomogi des morts), base des remèdes |
| `minecraft:crimson_fungus` `minecraft:warped_fungus` `minecraft:crimson_roots` `minecraft:warped_roots` `minecraft:nether_sprouts` `minecraft:weeping_vines*` `minecraft:twisting_vines*` (×9) | champignons qui font des arbres à l'engrais, racines, pousses, lianes pleureuses et tordues | — | absent | champignons géants « oni-take », lianes de cheveux de yūrei |
| `minecraft:respawn_anchor` | ancre : réapparition à Yomi, 4 charges ; explose à la surface | — | absent | « Stèle des ancêtres » chargée d'obsidienne en larmes |
| `minecraft:lodestone` | magnétite : aimante une boussole | Jishaku-ishi `hoiban::JISHAKU` (D14a, `shared/src/hoiban.rs`, `server/src/hoiban.rs`) | identique : 3,5, pioche, recette (pierre d'ishigaki sculptée × 8 et un lingot de fer), aimante un hōi-ban (un seul d'une pile), l'affole quand elle disparaît | pierre d'aimant « jishaku-ishi » |
| `minecraft:bone_block` | 2/2 ; pioche ; 9 poudres d'os | Bloc d'ossements `BONE_BLOCK` blocks.rs:89 | différent : récoltable sans pioche (absent d'items.rs:570-579) | — |

### 9. Zénith (équivalent de l'End)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:end_portal` | incassable ; lumière 15 ; s'ouvre quand les 12 cadres ont un œil | Porte de lune `ZENITH_PORTAL` | différent : dans la génération 2 (E7a), elle s'ouvre quand les douze daiza ont leur œil et ne se fabrique plus ; la génération 1 la fabrique encore à l'établi ; dureté 5 | — |
| `minecraft:end_portal_frame` | cadre du sanctuaire (incassable), reçoit un œil | Daiza du sanctuaire `jingu::DAIZA` (E7a) : incassable, lumière 1, tourné vers qui le pose, reçoit l'Œil de Ryūjin | différent : un cube plein (13/16 de haut dans Minecraft) | — |
| `minecraft:end_gateway` | passage vers les îles extérieures, lumière 15 | Porte céleste `GATEWAY` blocks.rs:134 | identique : lumière 15 (fiche `porte_celeste`) | — |
| `minecraft:dragon_egg` | trophée ; se téléporte quand on le frappe | Tama du Ryūjin `RYU_TAMA` (`shared/src/blocks.rs`, saut `server/src/mobs/ryujin.rs`) | **identique** (D13c) : bloc posé sur le pilier à la première victoire, saute à la frappe et au clic (1000 essais, ±15/±7), tombe, détruit par un poussoir, lumière 1 | — |
| `minecraft:chorus_plant` `minecraft:chorus_flower` (×2) | plante qui pousse en arbre ; donne le fruit qui téléporte | Glycine céleste : tige `glycine::STEM` (l'ancien `WISTERIA`) et bouton `glycine::BUD` (D13p, `shared/src/glycine.rs`, `server/src/glycine.rs`) | identique : liens aux six voisines, tenue, effondrement au tick suivant, pousse du bouton (monter, ramifier, faner), arbre de génération (écart 8), 0,4 à la hache, pêche une fois sur deux, flèche qui casse le bouton ; différent : un arbre au plus par chunk | — |
| `minecraft:end_rod` | baguette : lumière 14, orientable | Shakujō céleste `shakujo::SHAKUJO` (D13l) | différent : pas de lueurs flottantes | — |

### 10. Signal (redstone)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:redstone_wire` | fil : force 0–15, −1 par bloc | Fil de reiseki `WIRE` blocks.rs:36 | identique | — |
| `minecraft:redstone_torch` `minecraft:redstone_wall_torch` (×2) | inverseur ; lumière 7 ; au sol ou au mur | Lanterne hitodama `SIGTORCH` blocks.rs:38 | identique (sol et mur, items.rs:481) | — |
| `minecraft:repeater` | relais 1–4 ticks, verrouillable ; aucune lumière | Relais ofuda `REPEATER` blocks.rs:55 | différent : émet 5 de lumière allumé (blocks.rs:526) | — |
| `minecraft:comparator` | compare, soustrait, lit les conteneurs ; aucune lumière | Balance onmyō `COMPARATOR` blocks.rs:57 | différent : émet 5 de lumière (blocks.rs:527) | — |
| `minecraft:lever` | 0,5 ; levier | Levier de bambou `LEVER` blocks.rs:37 | différent : dureté 0 (items.rs:524) | — |
| `minecraft:stone_button` | 0,5 ; impulsion 20 ticks (1 s) | Sceau hanko `BUTTON` | identique : 0,5/0,5, 20 ticks (`props.rs`, `server/src/signal.rs`) | — |
| `minecraft:stone_pressure_plate` | plaque de pierre : joueurs et créatures seulement | Dalle de sanctuaire `STONE_PLATE` | identique : 0,5, ne sent que les êtres vivants | — |
| `minecraft:light_weighted_pressure_plate` `minecraft:heavy_weighted_pressure_plate` (×2) | plaques pondérées : signal selon le nombre d'entités | Plateaux de balance léger et lourd `LIGHT_PLATE`, `HEAVY_PLATE` | identique : un cran par entité, un cran par dix | — |
| `minecraft:piston` `minecraft:sticky_piston` `minecraft:piston_head` (×3) | poussoir (12 blocs), gluant ; tête 1,5 | Poussoirs karakuri `PISTON` `STICKY_PISTON` `PISTON_HEAD` blocks.rs:63-66 | identique (recette gluante : un mochi, la boule de slime, sur le poussoir — D10h) | — |
| `minecraft:moving_piston` | bloc technique du piston en mouvement (animation) | — | absent (technique) | — |
| `minecraft:observer` | 3/3 ; pioche requise ; impulsion au changement | Daruma guetteur `OBSERVER` blocks.rs:68 | différent : récoltable à la main | — |
| `minecraft:redstone_lamp` | 0,3 ; lumière 15 alimentée ; 4 poudres + 1 pierre lumineuse | Lanterne andon `LAMP` blocks.rs:39 | différent : recette 4 shoji + 1 poudre (craft.rs:132) | — |
| `minecraft:tnt` | 0 ; amorce 80 ticks (4 s) ; devient une entité qui tombe ; puissance 4 ; en chaîne 10–30 ticks | Feux d'artifice `EXPLOSIVE` blocks.rs:40 (`server/src/sim.rs:25-48`) | différent : amorce 2,5 s au briquet, reste un bloc fixe, chaîne 0,2–0,7 s ; puissance 4 identique | — |
| `minecraft:daylight_detector` | 0,2 ; signal selon le soleil, inversable | Cadran solaire `SUNDIAL` blocks.rs:72 | différent : recette avec 3 planches au lieu de 3 demi-blocs (craft.rs:146) ; le reste concorde | — |
| `minecraft:dropper` | 3,5 ; pioche requise ; éjecte un objet | Distributeur karakuri `DROPPER` blocks.rs:74 | différent : se récolte sans pioche | — |
| `minecraft:dispenser` | lance flèches, seaux, feux, œufs… selon l'objet | même bloc `DROPPER` (tire aussi des flèches) | différent : fusionné avec le distributeur, ne sait lancer que des flèches | « Lanceur karakuri » à part |
| `minecraft:hopper` | 3/4,8 ; pioche requise ; 1 objet / 8 ticks | Trémie masu `HOPPER` blocks.rs:76 | différent : se récolte sans pioche | — |
| `minecraft:crafter` | fabrique au signal | — | absent | atelier automate « karakuri-shokunin » |
| `minecraft:note_block` | 0,8 ; 25 notes ; instrument selon le bloc dessous (16 instruments, et 4 trompettes sur le cuivre) | Tambour taiko `NOTE` blocks.rs:78 : 20 timbres selon le bloc dessous, dont les 4 rappa de l'akagane (D4c) | différent : pas de têtes de monstres dessus ; recette en cuir (craft.rs:150) | — |
| `minecraft:target` | 0,5 ; signal selon la précision | Cible de kyūdō `TARGET` blocks.rs:89 | différent : dureté 0,8 (items.rs:530) ; une gerbe au lieu d'une botte de paille (craft.rs:175) | — |
| `minecraft:tripwire` `minecraft:tripwire_hook` (×2) | fil de détente et crochets | Corde et piquets de shimenawa `TRIPWIRE` `HOOK` blocks.rs:85-87 | identique | — |
| `minecraft:sculk_sensor` `minecraft:calibrated_sculk_sensor` (×2) | capteur de vibrations (rayon 8), fréquence filtrée | Mimi-goke `sasayaki::MIMI` et mimi-goke accordé `sasayaki::MIMI_CHOSEI` (D13i) : 8 et 16 blocs, 30 et 10 ticks, force par la distance, fréquence à la balance, filtre par l'arrière | identique : l'accordé se fait de trois éclats de suishō sur un mimi-goke (D15h) | clochettes « fūrin » qui frémissent au bruit |
| `minecraft:slime_block` `minecraft:honey_block` (×2) | rebond, colle aux pistons ; miel : ralentit, colle | — | absent | bloc de mochi rebondissant, bloc de mizuame collant |
| `minecraft:bell` | cloche : révèle les pillards, appelle les villageois | Bonshō `BONSHO` (D11c : `shared/src/bonsho.rs`) | identique : 5 de dureté et de résistance, au sol, au plafond, au mur ou entre deux murs (D16f), sonne au clic sur son flanc, sous une flèche et au signal, se balance dans le sens du coup, cache les villageois à 32 blocs, lieu de rassemblement, révèle les assaillants (D11k), au puits de chaque village, vendu 36 kobans ; un appui doit être plein | cloche de temple « bonshō » |

### 11. Rails et chariots

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:rail` | 0,7 ; 6 fers + bâton → 16 ; virages | Rail `RAIL` blocks.rs:79 | différent : dureté 0,3 (items.rs:526) | — |
| `minecraft:powered_rail` | 0,7 ; propulse | Rail de reiseki `POWERED_RAIL` blocks.rs:81 | différent : dureté 0,3 | — |
| `minecraft:detector_rail` | 0,7 ; signal au passage | Rail guetteur `DETECTOR_RAIL` | identique : 0,7 (`props.rs`) ; six lingots de fer, une dalle de sanctuaire, une poudre de reiseki → 6 (D6d) | — |
| `minecraft:activator_rail` | 0,7 ; éjecte, amorce la TNT du wagonnet | — | absent | rail à sceau « fūin » |
| `minecraft:minecart` | wagonnet (5 fers), pile de 1 | Chariot daihachi `CART` items.rs:98 | identique (craft.rs:176) | — |
| `minecraft:chest_minecart` `minecraft:furnace_minecart` `minecraft:tnt_minecart` `minecraft:hopper_minecart` (×4) | wagonnets à coffre, à moteur, explosif, à trémie | — | absent | daihachi à tansu, à fourneau, à feux d'artifice, à trémie masu |

### 12. Lumière

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:torch` | torche : lumière 14, 0 ; charbon + bâton → 4 | Lanterne de papier `TORCH` blocks.rs:35 (craft.rs:57) | identique | — |
| `minecraft:wall_torch` | torche au mur | — | absent : la lanterne ne se pose qu'au sol (items.rs:479-485) | lanterne murale « kabe-chōchin » |
| `minecraft:soul_torch` `minecraft:soul_wall_torch` `minecraft:copper_torch` `minecraft:copper_wall_torch` (×4) | torche des âmes (10), torche de cuivre (14, flamme verte) | Bonbori d'akagane `COPPER_TORCH` (D4d) : 14, flamme verte, pépite/charbon/bâton → 4 | différent : la torche des âmes manque (avec le Yomi, D12), et comme la lanterne de papier il ne s'accroche pas aux murs | lanterne d'onibi |
| `minecraft:lantern` `minecraft:soul_lantern` (×2) | lanterne (3,5 ; lumière 15 / 10), suspendue ou posée | Tsuri-doro `LANTERN` (D4d) : 3,5, lumière 15, posé ou pendu selon le regard, appui central, cassé par le poussoir | différent : la lanterne des âmes manque (D12), pas d'eau dedans | lanterne de pierre « tōrō » posée |
| `minecraft:campfire` | 2/2 ; lumière 15 ; cuit 4 aliments en 30 s sans combustible ; blesse ; fumée-signal ; donne 2 charbons de bois | Foyer irori `IRORI` blocks.rs:103 | différent : lumière 13 (blocks.rs:521), ne blesse pas, se rend lui-même | — |
| `minecraft:soul_campfire` | feu de camp des âmes (10) | — | absent | irori d'onibi |
| `minecraft:ochre_froglight` `minecraft:verdant_froglight` `minecraft:pearlescent_froglight` (×3) | lumières de grenouille (15) | — | absent | « lanternes de luciole » de trois couleurs |
| `minecraft:beacon` | balise : effets à 20–50 blocs sur pyramide de minerais | Phare tōrō `toro::TORO` (D13h) : pyramide, faisceau teint, cinq effets premiers et second pouvoir, paiement | fait (le faisceau n'est pas dessiné sur Roblox, ni la fenêtre ; pas de progrès) | « Phare de sanctuaire » au sommet d'une pyramide d'or |

### 13. Utilitaires, stockage et postes de métier

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:crafting_table` | 2,5 ; grille 3 × 3 | Établi `CRAFT` blocks.rs:28 | identique | — |
| `minecraft:furnace` | 3,5 ; pioche ; cuisson 10 s ; lumière 13 | Fourneau kamado `FURNACE` blocks.rs:29 | identique : 10 s, lumière 13 allumé, tourné vers le joueur (D8b, shared/src/ro.rs) | — |
| `minecraft:smoker` | aliments deux fois plus vite | Gril shichirin `SMOKER` blocks.rs:101 | identique : la cuisine seule, en 5 s, combustible brûlé deux fois plus vite, tourné vers le joueur (D8b) | — |
| `minecraft:blast_furnace` | minerais deux fois plus vite | Tatara `TATARA` (D8b, shared/src/ro.rs) | identique : 5 fer, four, 3 pierres lisses ; minerais, métaux bruts, débris et outils et armures de métal en 5 s, combustible deux fois plus vite, 3,5, pioche, lumière 13 ; pas encore de poste d'armurier (villages vivants, D11) | fourneau « tatara » |
| `minecraft:chest` | 2,5 ; 27 cases ; double si deux côte à côte | Coffre tansu `CHEST` blocks.rs:30 (D8a, shared/src/kura.rs) | identique : 2,5, 27 cases, tourné vers le joueur ; deux côte à côte tournés pareil font un tansu double de 54 cases (pose, accroupi au flanc, séparation à la casse), bloqué sous un bloc plein ou un neko | — |
| `minecraft:trapped_chest` | coffre qui donne un signal à l'ouverture | Tansu à clochette `TRAPPED_CHEST` | identique : un cran par joueur qui le regarde, se double avec son pareil et compte les deux moitiés (D8a) | tansu à clochette |
| `minecraft:barrel` | tonneau 27 cases, s'ouvre même sous un bloc | Taru `TARU` (D8a) | identique : planches et deux demi-blocs, 2,5, hache, tourné vers six côtés, couvercle ouvert tant qu'on y regarde, trémie, lanceur, balance, combustible 15 s | tonneau de saké « taru » |
| `minecraft:ender_chest` | 22,5/600 ; contenu propre à chaque joueur, partout | Shinbitsu `shinbitsu::SHINBITSU` (D13k) : 27 cases par joueur, gardées dans sa sauvegarde | différent : recette à la perle d'esprit (l'œil viendra en E7), pas de couvercle animé ni de particules | « Coffre du kami » relié à chaque voyageur |
| `minecraft:composter` | niveaux 0–7, engrais au 8e | Bac à compost `COMPOSTER` blocks.rs:99 | différent : chances fidèles (items.rs:406-421), recette de 7 demi-blocs de bois comme Minecraft (craft.rs) | — |
| `minecraft:enchanting_table` | 5/1 200 ; pioche requise ; lumière 7 ; livre + 2 diamants + 4 obsidiennes | Autel d'enchantement `ENCHANT_TABLE` blocks.rs:138 | identique : 5 / 1 200, pioche, lumière 7, recette au livre et paiement en gunjō (D5d) | — |
| `minecraft:bookshelf` | 1,5 ; donne 3 livres ; 6 planches + 3 livres | Bibliothèque `BOOKSHELF` | conforme (1,5, trois livres, six planches et trois livres) | — |
| `minecraft:chiseled_bookshelf` | étagère à 6 livres (visée, trémies, balance) | Shodana `SHODANA` (shared/src/shodana.rs, server/src/shodana.rs) | conforme (D8e) : six cases visées de la gauche de qui regarde (6/5/5 seizièmes), livres et makimono, trémies, balance sur la dernière case touchée, 1,5, hache, brûle ; les livres écrits viendront avec eux | shodana |
| `minecraft:lectern` | pupitre (livre, signal) | Kendai `KENDAI` (shared/src/kendai.rs, server/src/kendai.rs) | conforme (D8g) : livre posé (cahier ou soshi), lu, page gardée, pris ; battement de deux ticks à chaque page (15 autour, fort dessous), balance sur la page (1 à 15, 0 sans livre), pas de trémie, 2,5, hache, brûle ; recette demi-blocs et bibliothèque ; dans Roblox, il se voit mais ne s'ouvre pas | kendai |
| `minecraft:anvil` | 5/1 200 ; tombe et blesse ; s'abîme (12 %) | Enclume `ANVIL` blocks.rs:142 | différent : ne tombe pas, ne s'abîme pas | — |
| `minecraft:chipped_anvil` `minecraft:damaged_anvil` (×2) | enclume ébréchée, endommagée | — | absent | enclumes fendues |
| `minecraft:stonecutter` | tailleur de pierre : 3,5, pioche, bas (9/16), tourné ; une case, recettes sans perte | Ishikiri-dai `ISHIKIRI` (D8c, shared/src/ishikiri.rs) | identique : fer sur trois pierres ; demi-blocs par deux, marches, murets et familles qui descendent (poli, briques, carreaux, sculpté, taillé), akagane coupé par quatre et huit ; choix gardé pour la même pierre ; ne blesse pas (comme Minecraft) ; pas de fenêtre sur Roblox | ishikiri-dai à la scie |
| `minecraft:smithing_table` | table de forge : 2,5, hache ; gabarit, pièce, ajout | Kajiba `KAJIBA` (D8d) | quasi identique : 2 fer sur 4 planches, trois cases, amélioration au tamahagane, garnitures maki-e (D16m) ; pas l'aperçu sur le mannequin | forge « kajiba » |
| `minecraft:cartography_table` | cartographie | ezu-dai : `shared/src/ezu.rs` (`table`), fenêtre `WindowKind::Cartography` (D14c) | identique | ezu-dai |
| `minecraft:fletching_table` | poste de métier, sans fenêtre | Table du yumi-shi `YUMISHI` | conforme (D8e) : deux silex sur quatre planches, 2,5, hache, brûle, sans fenêtre (le métier viendra avec les villageois) | table du yumi-shi |
| `minecraft:grindstone` | meule : désenchante (sauf malédictions) en rendant de l'expérience, réunit deux objets (+5 %) ; 2/6, pioche | Meule toishi `TOISHI` (C8) | différent : recette (2 bâtons, une dalle de pierre, 2 planches), 2/6, pioche, inamovible au poussoir, désenchantement et réunion comme Minecraft ; un bloc plein sans orientation (ni accrochée au mur, ni au plafond) ; pas encore le poste de l'armurier (D11) | — |
| `minecraft:loom` | métier à tisser : pose un motif sur une bannière (bannière, teinture, motif d'objet facultatif) ; 2,5, hache | Métier hataori `LOOM` (D5h, `server/src/banniere.rs`) | différent : 2 cordes sur 2 planches, 2,5, hache, combustible 300 ticks, trois cases, 32 motifs libres ou celui du pochoir, une bannière et une teinture par tissage, comme Minecraft ; pas encore le poste du berger (D11) | — |
| `minecraft:brewing_stand` `minecraft:cauldron` `minecraft:water_cauldron` `minecraft:lava_cauldron` `minecraft:powder_snow_cauldron` (×5) | alambic ; chaudron (eau, lave, neige, potion), lave les teintures | — | absent | alambic de l'herboriste, chaudron « kama » |
| `minecraft:jukebox` | joue les disques ; signal selon le disque | Chikuonki `chikuonki::CHIKUONKI` (D16g : `shared/src/chikuonki.rs`, `server/src/chikuonki.rs`) | identique : 8 planches de toute essence et un diamant, 2 de dureté, 6 de résistance, hache ; la rekōdo posée joue (gardée en créatif), un clic la fait sauter par-dessus ; 15 tout autour pendant le morceau, la force du disque à la balance tant qu'il y est ; trémie et lance-objets y mettent une rekōdo s'il est vide, une trémie dessous la reprend ; « En écoute » à 64 blocs, une note par seconde ; casse, il la rend ; les mejiro et kesaran dansent près de lui (D16h) | gramophone de l'ère Meiji « chikuonki » |
| `minecraft:spawner` | 5/5 ; 15–43 XP ; fait apparaître des monstres autour | Stèle maudite `SPAWNER` blocks.rs:121 | identique (items.rs:640) | — |
| `minecraft:trial_spawner` `minecraft:vault` `minecraft:heavy_core` (×3) | générateur et coffre des salles d'épreuves ; cœur lourd (masse) | Autel des épreuves `shiren::SHIREN`, coffre scellé `shiren::HOKO`, cœur de fer `shiren::KAKU` (E7d) : l'autel s'éveille à 14 blocs à la vue d'un joueur, 6 créatures (+2 par joueur), 3 à la fois (+0,5), une par seconde à 4 blocs ; vaincues, un lot par joueur (clé une fois sur deux, sinon vivres), 30 minutes de sommeil ; maudit au présage de l'épreuve (double pour celles qui ne s'arment pas, une de plus à la fois, ofuda toutes les 8 s, clé maudite 3 fois sur 10) ; le coffre scellé s'éveille à 3 blocs, s'ouvre à la clé une fois par joueur (128 retenus), 2 à 5 lots à une seconde ; le cœur de fer 10/1 200, se rend toujours | différent : les créatures de l'autel maudit ne sont pas armées | « salle des épreuves du dōjō », coffre scellé, cœur de fer du tetsubō |
| `minecraft:sculk` `minecraft:sculk_vein` `minecraft:sculk_catalyst` `minecraft:sculk_shrieker` (×4) | sculk qui se répand à la mort des créatures ; hurleur qui appelle le gardien | Sasayaki-goke `sasayaki::GOKE`, haha-goke `HAHA`, sakebi-goke `SAKEBI` (D13i) : avertissements, obscurité, appel de Kuraoni | identique : veines `goke::SUJI` et étalement à la mort par charges (D15h, `server/src/goke.rs`) ; charges non sauvegardées | « Encre des abysses » qui gagne les pierres ; gong qui réveille l'oni aveugle |
| `minecraft:bee_nest` `minecraft:beehive` `minecraft:honeycomb_block` (×3) | nid et ruche (miel, rayons), bloc de rayons | Nid de mitsubachi `BEE_NEST`, su-bako `BEEHIVE`, bloc de cire `WAX_BLOCK` (`server/src/mobs/abeilles.rs`) | identique : 0,3 et 0,6 de dureté, trois abeilles, cinq miels, ciseaux (trois rayons) ou tokkuri, fumée de l'irori ; depuis D6a le nid pend sous le feuillage des sakura, des hinoki et des shirakaba comme le pose `BeehiveDecorator` (monde : 5 % des sakura des bois et des hinoki de la plaine, 0,2 % en forêt ; pousse entourée de fleurs : 5 %) | — |
| `minecraft:scaffolding` | échafaudage : grimpe, se pose en porte-à-faux sur 6 | Ashiba `ashiba::ASHIBA` (D16b) | identique : recette, distance 0 à 6, plancher du bas, pose au bout de la colonne ou de la rangée, on tient dessus sauf accroupi, grimpable ; jamais gorgé d'eau | échafaudage de bambou « ashiba » |
| `minecraft:ladder` | 0,4 ; hache ; 7 bâtons → 3 | Échelle de corde `ROPE_LADDER` blocks.rs:166 | différent : 2 bâtons + 4 cordes → 3 (craft.rs:169), soit 6 objets au lieu de 7 bâtons ; dureté et usage identiques | — |
| `minecraft:glass` | 0,3 ; ne rend rien ; sable cuit | Paroi shoji `GLASS` blocks.rs:23 | identique | — |
| `minecraft:glass_pane` | 0,3 ; 6 → 16 ; ne rend rien sans Toucher de soie | Cloison shoji `SHOJI` blocks.rs:108 | identique : ne rend rien sans Toucher de soie (D5e) | — |
| `minecraft:tinted_glass` | verre teinté : bloque la lumière | Kage-shōji `suisho::KAGE_SHOJI` (D15g) : opacité 15, transparent au regard, se récolte toujours, recette | conforme | shōji au papier fumé « kage-shōji » |
| `minecraft:iron_bars` `minecraft:iron_chain` (×2) | barreaux, chaîne (5/6) | Koshi de fer `IRON_BARS` et kusari de fer `IRON_CHAIN` (D4d) : 5/6, pioche de bois ; le koshi se relie comme une cloison, la chaîne suit l'axe de la face visée | identique (sauf l'eau qu'ils ne retiennent pas) | — |
| `minecraft:cobweb` | 4,0 ; épée ou cisailles pour la ficelle ; ralentit × 0,25 | Toile de tsuchigumo `COBWEB` blocks.rs:117 | différent : 2,0 (items.rs:532), rend toujours une ficelle, ne ralentit pas | — |

### 14. Décoration et divers

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_skull` `minecraft:*_head` `minecraft:*_wall_skull` `minecraft:*_wall_head` (×14) | 7 têtes (squelette, wither, zombie, joueur, creeper, dragon, piglin), au sol et au mur ; se portent, réduisent la détection | crâne de gashadokuro `dokuro::GASHA` (D13f), crâne de samourai squelette, têtes d'oni, de joueur, de chōchin-obake, de Ryūjin, d'inoshishi-bito `dokuro::HONE`..`INOSHISHI` (D16c) | différent : les sept (sol en seize directions, mur, portées, vue des leurs divisée par deux, tombent du souffle d'une chōchin-obake chargée) ; rendu au sol arrondi au quart de tour ; ni bloc musical, ni distributeur, ni animation, tête de joueur sans peau | masques de nō et têtes de yōkai |
| `minecraft:decorated_pot` | jarre décorée de 4 tessons ; se brise | Jarre haniwa `haniwa::HANIWA` (D16j : `shared/src/haniwa.rs`, `server/src/haniwa.rs`) | identique : 4 tuiles ou tessons en croix, face vers qui la pose, 0 de dureté ; une pile d'un objet (clic, trémie, lance-objets, balance) ; éclate sous un outil ou une arme sans Toucher de soie et sous une flèche, entière sinon avec ses ornements ; ne tressaille pas, ne se gorge pas d'eau ; pas encore dans les ruines (E) | jarre « haniwa » ornée |
| `minecraft:cake` | 7 parts de 2 / 0,4 | Kagami-mochi `kagami::KAGAMI` (D16k : `shared/src/kagami.rs`, `server/src/kagami.rs`) | identique : lait, kuromitsu, œuf, blé (seaux vides rendus), pile de 1, 0,5, sur un bloc massif, sept parts de 2 / 0,4 si l'on a faim (toujours en créatif), mangées de l'ouest, ne rend rien, balance 2 par part ; pas de miettes | gâteau de mochi « kagami-mochi » |

### 15. Blocs techniques et créatif

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:command_block` `minecraft:repeating_command_block` `minecraft:chain_command_block` (×3) | blocs de commande (créatif) | — | absent (technique, les modes Epicube ont leurs scripts) | — |
| `minecraft:structure_block` `minecraft:structure_void` `minecraft:jigsaw` `minecraft:test_block` `minecraft:test_instance_block` (×5) | outils de structures et de tests (créatif) | — | fait (D17c, D17d, D17e) | hinagata, kūhaku, kumiki, kensa, shiken |
| `minecraft:barrier` `minecraft:light` (×2) | bloc invisible et lumière invisible (créatif) | Kekkai `kekkai::KEKKAI`, akari `kekkai::AKARI` (D17a : `shared/src/kekkai.rs`, `server/src/kekkai.rs`) | identique : -1 / 3 600 000,8, rien laissé ; kekkai plein et invisible, fixe au poussoir ; akari 0 à 15, traversé, visé en main, un cran au clic droit en créatif, remplacé par un bloc ; repères en créatif ; pas l'eau dans l'akari ni son niveau sur l'icône | barrière « kekkai », lumière « akari » |

### 16. Bois et menuiserie

Minecraft a 10 essences d'arbres (chêne, épicéa, bouleau, jungle, acacia, chêne noir, chêne pâle, palétuvier, cerisier,
peuplier **nouveau en 26.3**), plus le bambou et 2 « tiges » du Nether. Epicube a depuis D6a les dix essences d'arbres
(hinoki, sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura, kaede : `woods.rs`), chacune avec son tronc, ses
planches, son feuillage et sa pousse, depuis D6b son tronc écorcé, son bois et son bois écorcé, et depuis D6c son
demi-plancher, ses marches, son kakine (barrière) et son kido (portillon), et depuis D6d sa fusuma (porte), son age-buta
(trappe), son plancher rossignol (dalle de pression) et son sceau (bouton) ; pancartes, étagères et barques viennent en D6e,
et le bois laqué vermillon reste propre à Epicube.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:oak_log` | 2/2 ; hache ; 4 planches ; orientable sur 3 axes | Tronc de hinoki `LOG` (D6a) | identique : 2/2, hache, quatre planches, couché ou debout selon la face visée (l'axe dans la meta, `woods::AXIS_X`) | — |
| `minecraft:stripped_oak_log` `minecraft:stripped_spruce_log` `minecraft:stripped_birch_log` `minecraft:stripped_jungle_log` `minecraft:stripped_acacia_log` `minecraft:stripped_dark_oak_log` `minecraft:stripped_pale_oak_log` `minecraft:stripped_mangrove_log` `minecraft:stripped_cherry_log` `minecraft:stripped_poplar_log` (×10) | bûches écorcées : la hache, clic droit sur une bûche ; 2/2 ; l'axe gardé | Troncs écorcés des dix essences (`woods::stripped_log`, D6b) | identique : la hache écorce d'un clic droit (`Server::strip_log`, le `block_transformer` de la hache), l'axe est gardé, la hache s'use d'un point, rien avec un bouclier levé ; 2/2, hache ; quatre planches, charbon de bois, 15 s au four | — |
| `minecraft:stripped_oak_wood` `minecraft:stripped_spruce_wood` `minecraft:stripped_birch_wood` `minecraft:stripped_jungle_wood` `minecraft:stripped_acacia_wood` `minecraft:stripped_dark_oak_wood` `minecraft:stripped_pale_oak_wood` `minecraft:stripped_mangrove_wood` `minecraft:stripped_cherry_wood` `minecraft:stripped_poplar_wood` (×10) | bois écorcés : la hache sur un bois, ou 4 bûches écorcées → 3 | Bois écorcés des dix essences (`woods::stripped_wood`, D6b) | identique : les deux voies, le bois nu sur six faces | — |
| `minecraft:stripped_crimson_stem` `minecraft:stripped_warped_stem` `minecraft:stripped_crimson_hyphae` `minecraft:stripped_warped_hyphae` `minecraft:stripped_bamboo_block` (×5) | tiges et hyphes écorcées de Yomi, bloc de bambou écorcé | Botte de bambou écorcée (`woods::stripped_log(TAKE)`, D6f) | partiel : la botte écorcée existe (la hache sur une botte, trois axes, deux planches, 2/2, combustible 15 s) ; manquent les tiges et hyphes du Yomi | tige pelée de higanbana géant ; botte de bambou fendu |
| `minecraft:oak_wood` `minecraft:spruce_wood` `minecraft:birch_wood` `minecraft:jungle_wood` `minecraft:acacia_wood` `minecraft:dark_oak_wood` `minecraft:pale_oak_wood` `minecraft:mangrove_wood` `minecraft:cherry_wood` `minecraft:poplar_wood` (×10) | bois à 6 faces d'écorce : 4 bûches en carré → 3 ; 2/2 | Bois des dix essences (`woods::wood`, D6b) | identique : quatre troncs en carré → 3, l'écorce sur six faces, orientable, 2/2, hache ; il retient le feuillage comme un tronc (`#logs`) | — |
| `minecraft:crimson_hyphae` `minecraft:warped_hyphae` (×2) | hyphes de Yomi (6 faces d'écorce) | — | absent | écorce de higanbana géant |
| `minecraft:spruce_log` `minecraft:birch_log` `minecraft:jungle_log` `minecraft:acacia_log` `minecraft:dark_oak_log` `minecraft:pale_oak_log` `minecraft:mangrove_log` `minecraft:cherry_log` `minecraft:poplar_log` (×9) | 9 autres bûches | Troncs de sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura et kaede (`woods.rs`, D6a) | identique : 2/2, hache, trois axes, quatre planches de leur essence, charbon de bois au four, 15 s de combustible | — |
| `minecraft:crimson_stem` `minecraft:warped_stem` `minecraft:bamboo_block` (×3) | 2 tiges de Yomi, bloc de bambou | Botte de bambou (`woods::log(TAKE)`, D6f) | partiel : neuf bambous → une botte, qui donne deux planches ; 2/2, hache, trois axes, combustible 15 s ; elle ne soutient ni feuillage ni charbon de bois (pas une bûche) ; manquent les deux tiges du Yomi | tige de higanbana géant à Yomi ; botte de bambou |
| `minecraft:mangrove_roots` `minecraft:muddy_mangrove_roots` (×2) | racines de palétuvier | Racines de hirugi `HIRUGI_NE`, racines boueuses `DORO_NE` (D6) | partiel : dureté, outil, feu, combustible, compost, recette, couchées comme une bûche, et racines de l'arbre (MangroveRootPlacer) identiques ; elles ne retiennent pas l'eau | racines du hirugi, le palétuvier d'Iriomote |
| `minecraft:oak_planks` | 2/3 ; combustible 15 s | Planches de hinoki `PLANKS` blocks.rs:11 | identique (quatre par tronc de hinoki, sous ses quatre formes : la famille `LOGS_OF` de craft.rs, le `#oak_logs` de Minecraft ; les recettes de planches acceptent toutes les essences, `ANY_PLANKS`) | — |
| `minecraft:spruce_planks` `minecraft:birch_planks` `minecraft:jungle_planks` `minecraft:acacia_planks` `minecraft:dark_oak_planks` `minecraft:pale_oak_planks` `minecraft:mangrove_planks` `minecraft:cherry_planks` `minecraft:poplar_planks` (×9) | 9 autres planches | Planches de sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura et kaede (`woods.rs`, D6a) | identique : 2/3, hache, 15 s de combustible, quatre par tronc ; elles se mêlent dans les recettes | — |
| `minecraft:bamboo_planks` `minecraft:crimson_planks` `minecraft:warped_planks` `minecraft:bamboo_mosaic` (×4) | planches de bambou et des 2 tiges, mosaïque de bambou | Planches de bambou et mosaïque de bambou (`woods::planks(TAKE)`, `woods::mosaic`, D6f) | partiel : planches 2/3, deux par botte ; deux demi-planchers de bambou → une mosaïque, avec ses demi-planchers et ses marches ; manquent les planches des deux tiges du Yomi | planches de bambou ; tressage de bambou « ajiro » |
| `minecraft:oak_slab` | 3 → 6 ; haut, bas, double | Demi-plancher `PLANK_SLAB` blocks.rs:147 | identique (craft.rs:162) | — |
| `minecraft:oak_stairs` | 6 → 4 ; coins intérieurs et extérieurs | Marches de hinoki `PLANK_STAIRS` blocks.rs:154 | identique : 6 → 4, coins sortants et rentrants (D6c, `blocks::stair_form`, la règle de `StairBlock.getStairsShape`) | — |
| `minecraft:*_slab` `minecraft:*_stairs` (×26) | demi-blocs et marches des 12 autres bois | Demi-plancher et marches de chacune des neuf autres essences d'arbres (D6c, `woods::slab`, `woods::stairs`) | différent : 2/3, hache, 3 → 6 et 6 → 4, feu 5/20, combustible 7,5 s et 15 s, coins ; ceux du bambou et de sa mosaïque (D6f) ; manquent ceux des deux tiges du Nether | (avec chaque essence) |
| `minecraft:bamboo_fence` | barrière 2/3 ; 1,5 de haut | Palissade de bambou `PALISADE` blocks.rs:162 | différent : 2/3 et un bloc et demi pour les corps (D6c), se relie aux kakine ; deux planches de bambou et un bâton → 3, comme la barrière de bambou (D6f) | — |
| `minecraft:*_fence` (×12) | 12 autres barrières de bois | Kakine, un par essence d'arbre (D6c, `woods::fence`) | différent : dix sur douze (manquent les deux tiges du Nether) ; 2/3, hache, 4 planches et 2 bâtons → 3, un bloc et demi pour les corps, poteau et deux traverses, reliées entre barrières de bois, au kido en travers et aux côtés pleins (`blocks::links`, la règle de `FenceBlock.connectsTo`), nœud de tsuna | barrières « kakine » |
| `minecraft:*_fence_gate` (×13) | portillons (s'ouvrent, au signal aussi) | Kido, un par essence d'arbre (D6c, `woods::gate`, `Server::toggle_gate`) | différent : onze sur treize, le bambou compris (D6f) ; manquent les tiges du Nether ; 2/3, hache, 4 bâtons et 2 planches → 1, posé en travers du regard, ouvert s'il reçoit du ki, s'ouvre à la main du côté opposé au joueur, obéit au ki, arrête sur un bloc et demi fermé ; pas d'abaissement entre murets, pas d'ouverture à la bourrasque | portillon « kido » |
| `minecraft:iron_door` `minecraft:iron_trapdoor` (×2) | porte et trappe de fer : seulement au signal | Porte de kura `IRON_DOOR` (plaques rivetées, judas) et trappe de kura `IRON_TRAPDOOR` (D4e) | identique (5/5 ; la porte se ramasse à la main, la trappe veut une pioche) | — |
| `minecraft:oak_door` | 3/3 ; 2 blocs de haut, 3/16 d'épaisseur ; 6 planches → 3 | Porte fusuma `DOOR` (paysage à l'encre, hikite), `server/src/portes.rs` (D4e) | identique (deux moitiés, charnière de getHinge, panneau qui tourne, ki par l'une ou l'autre moitié, appui plein, butin de la moitié basse) | — |
| `minecraft:*_door` (×12) | 12 autres portes de bois | Fusuma de chacune des neuf autres essences d'arbres (D6d, `woods::door`) | différent : 3/3, hache, six planches de l'essence → 3, mêmes règles que la fusuma de hinoki, combustible 10 s ; un même paysage à l'encre, seul le cadre change de bois ; celle du bambou aussi (D6f) ; manquent les tiges du Nether | portes coulissantes « shōji-do », « amado » |
| `minecraft:oak_trapdoor` | 3/3 ; 6 planches → 2 ; haut ou bas, s'ouvre à la main et au signal | Age-buta `TRAPDOOR` (D4e) | identique | — |
| `minecraft:*_trapdoor` (×12) | 12 autres trappes de bois | Age-buta de chacune des neuf autres essences (D6d, `woods::trapdoor`) | différent : 3/3, hache, six planches → 2, main et ki, combustible 15 s ; celle du bambou aussi (D6f) ; manquent les tiges du Nether | (avec chaque essence) |
| `minecraft:oak_pressure_plate` | plaque de bois 0,5 : toute entité | Plancher rossignol de hinoki `PLATE` | identique : 0,5, deux planches de hinoki → 1, tout ce qui le touche l'enfonce | — |
| `minecraft:*_pressure_plate` (×12) | 12 autres plaques de bois | Plancher rossignol de chacune des neuf autres essences (D6d, `woods::plate`) | différent : 0,5, hache, deux planches → 1, toute entité, combustible 15 s ; celle du bambou aussi (D6f) ; manquent les tiges du Nether | (avec chaque essence) |
| `minecraft:*_button` (×13) | boutons de bois (impulsion 30 ticks, flèches) | Sceau de bois de chacune des dix essences (D6d, `woods::button` ; celui de hinoki est l'ancien sceau de kiri) | différent : onze sur treize, le bambou compris (D6f) ; manquent les tiges du Nether ; 0,5, hache, une planche → 1, 30 ticks, la flèche l'enfonce, sol, mur ou plafond, combustible 5 s | sceau de bois « ki-in » |
| `minecraft:*_sign` (×52) | panneaux, muraux, suspendus (13 essences × 4) : texte, teinture, cire | Kanban et ema des dix essences (`woods::SIGN`, `WALL_SIGN`, `EMA`, `WALL_EMA`), règles dans `shared/src/kanban.rs` (D6e) | partiel : quarante-quatre blocs sur cinquante-deux ; quatre lignes par face, seize sens, pose droite, en biais ou à potence, teinture, lueur, cire, un écrivain à la fois ; manquent les deux bois du Yomi | viendront avec ces bois |
| `minecraft:*_shelf` (×13) | étagères (13 essences) : 3 objets exposés, échange avec la barre d'action | Tana des dix essences (`woods::SHELF`), règles dans `shared/src/tana.rs` et `server/src/tana.rs` (D6e) | partiel : onze blocs sur treize ; 2 et 3, hache, inflammable, immobile, 15 s au four, six troncs écorcés → 6 ; échange d'une place, rangées liées de trois au plus et échange avec la barre alignée à droite, balance par le dos (1, 2, 4), trémies ; manquent les deux bois du Yomi, l'eau dans le tana | viendront avec ces bois |

---

## Objets

### 17. Matériaux

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:stick` | 2 planches → 4 ; 2 bambous → 1 ; combustible 5 s | Bâton `STICK` items.rs:69 (craft.rs:55, 100) | identique | — |
| `minecraft:coal` | combustible 80 s | Charbon `COAL` items.rs:70 | identique (craft.rs:285) | — |
| `minecraft:charcoal` | charbon de bois (bûche cuite), même rôle | même objet `COAL` (bûche cuite, craft.rs:262) | différent : fusionné avec le charbon | — |
| `minecraft:iron_ingot` `minecraft:gold_ingot` `minecraft:diamond` (×3) | lingots et gemme | `IRON_INGOT` `GOLD_INGOT` `DIAMOND` items.rs:71-73 | identique | — |
| `minecraft:raw_iron` `minecraft:raw_gold` `minecraft:raw_copper` (×3) | minerais bruts (Fortune), à cuire | Fer, or et akagane bruts (D4a) | identique (sans le haut-fourneau, qui n'existe pas encore) | — |
| `minecraft:iron_nugget` `minecraft:gold_nugget` `minecraft:copper_nugget` (×3) | pépites (9 → 1 lingot) ; outils fondus au four | Pépites de fer, d'or et d'akagane (D4a) | identique (les outils d'akagane et d'or viennent en D4b) | — |
| `minecraft:copper_ingot` | lingot de cuivre | Lingot d'akagane (D4a) | identique | — |
| `minecraft:redstone` | poudre : fil, recettes | Poudre de reiseki `VOLT_DUST` items.rs:74 | identique (se pose en fil, items.rs:463) | — |
| `minecraft:emerald` | monnaie des villageois | Koban `KOBAN` items.rs:164 | identique : le maizōkin des montagnes le donne (E4) | — |
| `minecraft:lapis_lazuli` | coût des enchantements, teinture bleue | Gunjō `items::GUNJO` (D5d) | différent : paie l'autel, teinture bleue, bloc, four, coffres des mines comme Minecraft ; pas encore vendu par le prêtre ni dans les autres coffres ; ni étoile de feu d'artifice ni bannière | pigment « gunjō » |
| `minecraft:quartz` | comparateur, observateur, capteur de jour | — (rôle tenu par le cristal de braise `EMBER_CRYSTAL` dans ces recettes, craft.rs:137, 143, 146) | différent : fusionné | — |
| `minecraft:glowstone_dust` | 4 → bloc ; potions | Cristal de braise `EMBER_CRYSTAL` items.rs:89 | différent : sert aussi de quartz et de poudre de blaze (fusion) | — |
| `minecraft:blaze_rod` | 120 s de combustible ; alambic ; œil de l'Ender | même cristal de braise (lâché par le wanyūdō, 0-1 tué par un joueur : `server/src/mobs/wanyudo.rs`, D12d) | différent : fusionné, n'est pas un combustible | — |
| `minecraft:amethyst_shard` | longue-vue, verre teinté, cloche ; garnitures | Éclat de suishō `SUISHO` (D14a) | différent : sert à la tōmegane, au bloc de suishō et au kage-shōji (D15g) ; pas encore de garnitures | éclat de cristal « suishō » |
| `minecraft:netherite_scrap` | fragment (ancien débris cuit) | Éclat de tamahagane `TAMA_SHARD` items.rs:158 | identique | — |
| `minecraft:netherite_ingot` | 4 fragments + 4 lingots d'or | Lingot de tamahagane `TAMAHAGANE` items.rs:100 | identique (sans forme depuis D8d) | — |
| `minecraft:flint` | silex | Silex `FLINT` items.rs:95 | identique | — |
| `minecraft:string` `minecraft:feather` `minecraft:leather` `minecraft:bone` (×4) | ficelle, plume, cuir, os | `STRING` `FEATHER` `LEATHER` `BONE` items.rs:81-85 | identique (butins `server/src/mobs.rs:84-90`) | — |
| `minecraft:bone_meal` | engrais : cultures (+2 à 5 stades sur 8), pousses 45 %, herbe et fleurs | Engrais `FERTILIZER` items.rs:126 | identique pour cultures et pousses (`server/src/farm.rs:140-151`) ; sur l'herbe, 128 marches, herbes, et une fois sur huit la fleur du biome (D5b), les pétales sous les cerisiers ; sur une grande fleur, une de plus ; sur des pétales, une poignée (D5c) | — |
| `minecraft:gunpowder` | poudre à canon : TNT, feux | Poudre de lanterne `SPORE` items.rs:87 | identique (craft.rs:133) | — |
| `minecraft:ender_pearl` | se lance : téléporte (5 dégâts) ; œil de l'Ender | Perle d'esprit `PEARL` items.rs:88 | différent : se lance, téléporte (5 dégâts), fait naître la tama-mushi une fois sur vingt (D13a) ; sert d'ingrédient à la porte de lune, pas encore d'œil | — |
| `minecraft:ender_eye` | se lance vers le sanctuaire, ouvre le portail | Œil de Ryūjin `jingu::RYUJIN_ME` (E7a) : perle + cristal de braise ; lancé, il file vers le Chika-jingū le plus proche et retombe quatre fois sur cinq ; dans un daiza, il ouvre la porte de lune | identique | — |
| `minecraft:slime_ball` | piston gluant, laisse, cream | — (l'onigiri tient le rôle pour le poussoir gluant) | absent | boule de mochi |
| `minecraft:writable_book` `minecraft:written_book` (×2) | livre et plume (écrit, 100 pages de 1024 lettres), signé (titre de 32 lettres, auteur, génération), copie à l'établi | Cahier et fude `WRITABLE_BOOK`, soshi `WRITTEN_BOOK` (shared/src/soshi.rs, server/src/soshi.rs, client/src/livre.rs) | conforme (D8f) : livre + encre + plume, 100 pages de 14 lignes et 1024 lettres, titre de 1 à 32 lettres, auteur, quatre générations, copie sur des cahiers (l'original reste), une copie de copie ne se recopie pas, par 1 et par 16 ; pas d'écran du livre dans Roblox | cahier et fude, soshi |
| `minecraft:paper` `minecraft:book` `minecraft:enchanted_book` `minecraft:knowledge_book` (×4) — le livre : trois papiers et un cuir, sans forme (D8e) | papier (canne), livre, livre à écrire et signé, livre enchanté (porte un enchantement), livre de recettes | — | absent | papier washi, rouleau « makimono », rouleau de technique secrète (enchanté) |
| `minecraft:sugar` `minecraft:clay_ball` `minecraft:brick` `minecraft:nether_brick` `minecraft:resin_brick` `minecraft:honeycomb` `minecraft:ink_sac` `minecraft:glow_ink_sac` (×7) | sucre, argile, briques, rayon (cire), encres | Boule d'argile `NENDO_BALL` (D5f), rayon `MITSURO`, poche d'encre sumi `INK_SAC` et encre de hotaru-ika `GLOW_INK` (D6e) ; le reste — | différent : la boule d'argile existe (quatre par bloc, quatre → un bloc), le rayon cire l'akagane et les panneaux, les encres teignent, font luire et éteignent le texte des panneaux (l'ika et la hotaru-ika les laissent, D9a) ; la tuile kawara `KAWARA_HEN` est la brique (D7b), le kuro-renga `KURO_HEN` la brique du Nether (la roche de Yomi au four, D12h) ; sucre absent | sucre « wasanbon », tuile crue, cire « rō », encre de seiche « sumi » |
| `minecraft:ghast_tear` `minecraft:magma_cream` `minecraft:blaze_powder` `minecraft:fermented_spider_eye` `minecraft:spider_eye` `minecraft:phantom_membrane` `minecraft:rabbit_foot` `minecraft:glistering_melon_slice` (×8) | ingrédients de potions (œil d'araignée : 2 / 3,2, poison) | — | absent | larme d'ōkubi (`YUREI_TEAR`, que laisse l'ōkubi depuis D12b), crème de braise (`EMBER_CREAM`, que laisse le yōgan-nuppeppō depuis D12c), œil de tsuchigumo, voile de « kasa-obake », patte d'usagi `USAGI_FOOT` (que laisse l'usagi depuis D9d) |
| `minecraft:rabbit_hide` | peau ; quatre font un cuir ; cadeau du chat | Peau d'usagi `USAGI_HIDE` (D9d) | identique | — |
| `minecraft:turtle_scute` (D9f : écaille d'umigame `UMIGAME_UROKO`) `minecraft:armadillo_scute` (D9m : écaille de senzankō `SENZANKO_UROKO`) `minecraft:nautilus_shell` (D9t : coquille d'ōmugai `OMUGAI_KARA`) `minecraft:heart_of_the_sea` (D15d : umi-no-kokoro `UMI_KOKORO`, sans source avant les trésors enfouis, E) `minecraft:prismarine_shard` (D10s : éclat de Ryūgū `RYUGU_KAKERA`) `minecraft:prismarine_crystals` (D10s : perle de Ryūgū `RYUGU_TAMA`) `minecraft:shulker_shell` (D13d : coquille de sazae `SAZAE_GARA`) `minecraft:echo_shard` (D14a : éclat de hibiki `HIBIKI`, sans source avant les cités de Kurayami, E7) `minecraft:breeze_rod` (D10p : manche de kama `KAMA_E`) `minecraft:nether_star` (D13g : étoile d'Orochi `OROCHI_HOSHI`) `minecraft:dragon_breath` `minecraft:popped_chorus_fruit` (D13l : pêche grillée `YAKI_MOMO`) `minecraft:disc_fragment_5` (×12) | peaux, écailles, coquilles, cœur de la mer, éclats, étoile du Nether (balise), souffle de dragon… | — | absent | écaille de kappa, coquille de sazae, perle de Ryūgū, plume de tengu (bâton de brise), étoile d'Amaterasu |

### 18. Outils

Chiffres Minecraft (`ToolMaterial.java`) : durabilité bois 59, pierre 131, cuivre 190, fer 250, diamant 1 561, or 32,
netherite 2 031 ; vitesse 2 / 4 / 5 / 6 / 8 / 12 / 9. Epicube : `items.rs:262` et `items.rs:603`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:wooden_pickaxe` `minecraft:wooden_axe` `minecraft:wooden_shovel` `minecraft:wooden_hoe` (×4) | outils de bois : 59 usages, vitesse 2 ; dégâts 2 / 7 / 2,5 / 1 ; cadence 1,2 / 0,8 / 1,0 / 1,0 | outils de bois `tool_id(k, 0)` items.rs:229 ; recettes craft.rs:60-68 | différent : 60 usages (+1) ; reste identique | — |
| `minecraft:stone_pickaxe` `minecraft:stone_axe` `minecraft:stone_shovel` `minecraft:stone_hoe` (×4) | 131 usages, vitesse 4 ; hache 9 / 0,8 ; houe cadence 2 | outils de pierre | différent : 132 usages (+1) | — |
| `minecraft:iron_pickaxe` `minecraft:iron_axe` `minecraft:iron_shovel` `minecraft:iron_hoe` (×4) | 250, vitesse 6 ; hache 9 / 0,9 ; houe 3 | outils de fer | différent : 251 usages (+1) | — |
| `minecraft:diamond_pickaxe` `minecraft:diamond_axe` `minecraft:diamond_shovel` `minecraft:diamond_hoe` (×4) | 1 561, vitesse 8 ; hache 9 / 1,0 ; houe 4 | outils de diamant | différent : 1 562 usages (+1) | — |
| `minecraft:netherite_pickaxe` `minecraft:netherite_axe` `minecraft:netherite_shovel` `minecraft:netherite_hoe` (×4) | 2 031, vitesse 9 ; ne brûlent pas ; amélioration à la table de forge avec un gabarit | outils de tamahagane `TOOL4_BASE` items.rs:139 | différent : 2 032 usages ; amélioration à la kajiba avec le gabarit, enchantements et usure gardés, comme Minecraft (D8d) | — |
| `minecraft:copper_pickaxe` `minecraft:copper_axe` `minecraft:copper_shovel` `minecraft:copper_hoe` (×4) | 190 usages, vitesse 5, dégâts +1 | Pioche, hache ono, pelle et houe kuwa d'akagane (D4b) | identique (minent comme la pierre) | — |
| `minecraft:golden_pickaxe` `minecraft:golden_axe` `minecraft:golden_shovel` `minecraft:golden_hoe` (×4) | 32 usages, vitesse 12, enchantabilité 22 | Pioche, hache ono, pelle et houe kuwa en or (D4b) | identique (minent comme le bois) | — |
| `minecraft:shears` | 238 ; × 15 feuilles et toiles, × 5 laine, × 2 lianes ; tond | Ciseaux `SHEARS` items.rs:127 | identique : × 15 sur les feuillages et les toiles, × 5 sur la fourrure (`break_time_at`, items.rs) ; depuis D6a ils rendent le feuillage tel quel et s'usent d'un point par bloc coupé, quel qu'il soit (`ShearsItem.mineBlock`) ; les lianes tsuta (× 2), qu'eux seuls récoltent, depuis D6f | — |
| `minecraft:flint_and_steel` | 64 ; allume le feu, la TNT, le portail | Briquet `LIGHTER` items.rs:93 (`server/src/lib.rs:2309`) | différent : n'allume ni feu ni bois (le feu n'existe pas) | — |
| `minecraft:fishing_rod` | 64 ; pêche, accroche les créatures | Canne à pêche `FISHING_ROD` items.rs:128 | identique (butin de pêche dans une autre note) | — |
| `minecraft:brush` | 64 ; brosse le sable suspect | Hake `hakkutsu::HAKE` (D16i) | identique : plume, lingot d'akagane, bâton ; 64 ; un cran par objet sorti, seize par écaille de senzankō ; le geste est le coup de bras ordinaire | pinceau d'archéologue « hake » |
| `minecraft:bucket` | seau vide, pile de 16 | Seau en bois `BUCKET` items.rs:90 | différent : pile de 1 (items.rs:340) | — |
| `minecraft:water_bucket` `minecraft:lava_bucket` (×2) | seaux d'eau (s'évapore au Nether) et de lave (1 000 s de combustible) | `WATER_BUCKET` `LAVA_BUCKET` items.rs:91-92 | identique (`server/src/lib.rs:2319-2329`, craft.rs:286) | — |
| `minecraft:milk_bucket` | retire tous les effets | Seau de lait `MILK_BUCKET` (D9e) : du cerf ou du yagi, se boit même le ventre plein | identique | — |
| `minecraft:powder_snow_bucket` `minecraft:*_bucket` (×8) | seau de neige poudreuse ; seaux à poisson, axolotl, têtard, cube de soufre (**26.3**) | Seaux de saba, de sake, de fugu, de nettaigyo `SABA_BUCKET` `SAKE_BUCKET` `FUGU_BUCKET` `NETTAIGYO_BUCKET` (D9b, D9c), seau d'otamajakushi `OTAMA_BUCKET` (D9i), seau d'ōsanshōuo `OSANSHOUO_BUCKET` (D9s), seau d'iō-mochi `IO_MOCHI_BUCKET` (D10t) | différent : les quatre seaux à poisson, celui du têtard (il garde son âge), celui de l'axolotl (robe, âge, vie) et celui du cube de soufre (son bloc) sont là ; le seau de konayuki `kori::KONAYUKI_BUCKET` (E2e) prend et repose la neige poudreuse, et vide ou remplit le kama | seau à poisson rouge « kingyo » |
| `minecraft:compass` `minecraft:recovery_compass` `minecraft:clock` `minecraft:spyglass` (×4) | boussole, boussole de récupération (lieu de la mort), horloge, longue-vue | Hōi-ban `HOIBAN`, boussole des âmes `TAMASHII_HOIBAN`, wadokei `WADOKEI`, tōmegane `TOMEGANE` (D14a) | identique : recettes, point d'apparition / pierre / lieu de mort dans le bon monde, affolement ailleurs, heure à la surface, grossissement ×10, regard 8 fois plus lent, pas à 20 % ; différent : l'aiguille ne se voit qu'à l'inventaire et en main (pas au sol), la tōmegane ne se voit pas à l'œil des autres | boussole « hōi-ban », boussole des âmes, horloge « wadokei », lunette « tōmegane » |
| `minecraft:map` `minecraft:filled_map` (×2) | carte vierge et carte remplie (zoom 0–4) | ezu vierge, ezu dessiné : `shared/src/ezu.rs`, `server/src/ezu.rs` (D14b, D14c) | identique (sans cadre, D16) | carte « ezu » |
| `minecraft:*_map` (×16) | 16 cartes d'explorateur (trésor, monument, manoir, villages…) | la carte au trésor des coffres de l'épave (E7e, un ezu tracé vers le coffre des wakō, croix rouge) ; les quinze autres pas encore | absent | cartes au trésor des pirates « wakō » |
| `minecraft:lead` `minecraft:name_tag` `minecraft:saddle` `minecraft:carrot_on_a_stick` `minecraft:warped_fungus_on_a_stick` (×5) | laisse, étiquette, selle, cannes à carotte et à champignon | — | absent | longe « tazuna », plaque de nom « nafuda », selle « kura », daikon sur un bâton, reishi sur un bâton (D12g) |
| `minecraft:goat_horn` | 8 sons de corne | Horagai `HORAGAI` (D9e) : 8 airs, 256 blocs, 7 s de repos | identique (sans le repos montré sur la barre) | conque des yamabushi |
| `minecraft:debug_stick` | bâton de débogage (créatif) | — | absent (technique) | — |

Comportements d'outils (non comptés à part) : la hache d'Epicube écorce les troncs et les bois (D6b,
`Server::strip_log`), gratte la cire et la patine de l'akagane (D4d) et abat le bouclier cinq secondes ; la houe est
le bon outil des feuillages et de la cible ; la pelle ne trace pas encore de chemin (pas de `dirt_path`).

### 19. Armes

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:wooden_sword` `minecraft:stone_sword` `minecraft:iron_sword` `minecraft:diamond_sword` `minecraft:netherite_sword` (×5) | 4 / 5 / 6 / 7 / 8 dégâts, 1,6 coup/s ; × 15 sur toiles, bambou instantané | Bokken et katanas items.rs:304, 606 | différent : dégâts et cadence identiques, durabilité +1 | — |
| `minecraft:copper_sword` `minecraft:golden_sword` (×2) | cuivre 5 dégâts / 190 ; or 4 / 32 | Katana d'akagane, katana en or (D4b) | identique | — |
| `minecraft:bow` | 384 ; puissance (t² + 2t) / 3 | Arc yumi `YUMI` items.rs:142 (items.rs:329-332) | identique | — |
| `minecraft:arrow` | flèche ; silex + bâton + plume → 4 | Flèche `ARROW` items.rs:97 (craft.rs:110) | identique | — |
| `minecraft:spectral_arrow` `minecraft:tipped_arrow` (×2) | flèche lumineuse (silhouette 10 s), flèches à effet | — | absent | flèche sifflante « kaburaya », flèches trempées dans un remède |
| `minecraft:crossbow` | 465 ; se charge, tir multiple, perforation | Dōkyū `items::DOKYU` (D11h, `server/src/combat.rs`) | identique : 465 d'usure, recette, 25 ticks à bander (Charge rapide), flèche gardée, 3,15 blocs par tick critique, Tir multiple, Perforation, deux mains, four 15 s, yumishi ; fusée de l'autre main avant les flèches, 1,6 bloc par tick, 3 d'usure (D13o) | arbalète « dōkyū » |
| `minecraft:trident` | 9 dégâts, 1,1 coup/s, 250 ; se lance ; Loyauté, Impulsion ; non fabricable | Lance yari `YARI` items.rs:144 (items.rs:315, 267) | différent : 7 dégâts au lieu de 9 ; se fabrique (craft.rs:106) | — |
| `minecraft:mace` | 6 dégâts, 0,6 coup/s, 500 ; frappe écrasante : bonus selon la chute | Massue tetsubō `TETSUBO` items.rs:150 (items.rs:314) ; dans la génération 2, cœur de fer sur manche de kama (E7d) | différent : 9 dégâts fixes, recul × 1,7 | — |
| `minecraft:iron_spear` | lance (26.x) : attaque chargée selon la vitesse du porteur (désarçonne, repousse) | Naginata `NAGINATA` items.rs:146 (6 dégâts, 1,1 coup/s, allonge +1,5, 300) | différent : allonge et fauchage au lieu de la charge cinétique | — |
| `minecraft:*_spear` (×6) | 6 autres lances (bois, pierre, cuivre, or, diamant, netherite) | Hoko de bois, pierre, akagane, or, diamant, tamahagane (D3f, D4b) | identique | — |
| `minecraft:shield` | 336 ; 6 planches + 1 fer ; bloque, désarmé par la hache ; se pare d'une bannière | Bouclier tate `SHIELD` items.rs:154 | identique (craft.rs:112) ; paré d'une bannière à l'établi (`nobori::decorate`, D5i) | — |
| `minecraft:totem_of_undying` | évite la mort, régénère | Omamori d'immortalité `items::OMAMORI` (D11i) | identique | « Omamori d'immortalité » |
| `minecraft:elytra` | 432 ; planer, porté sur le torse | Robe hagoromo `HAGOROMO` (`server/src/hagoromo.rs`, D13m) | identique : portée sur le torse, inutilisable à un cran ; poussée par les fusées hanabi (D13n) | — |
| `minecraft:firework_rocket` `minecraft:firework_star` (×2) | fusées (propulsent l'élytre, explosent) | Fusée hanabi `HANABI` et étoile `HANABI_BOSHI` (D13n, `shared/src/hanabi.rs`) | différent : couleurs en ensemble (une teinture comptée une fois) ; tirées au dokyu (D13o) | — |
| `minecraft:snowball` `minecraft:egg` `minecraft:blue_egg` `minecraft:brown_egg` (×4) | projectiles ; l'œuf lancé : 1/8 poussin (1/32 : 4) | Œuf `EGG` items.rs:83 (se pose sur un bloc, 1/8, `server/src/farm.rs:125`) | différent : ne se lance pas, jamais 4 poussins ; pas de boule de neige ni d'œufs bleus/bruns | — |
| `minecraft:wind_charge` `minecraft:fire_charge` (×2) | charge de vent (propulse), boule de feu | Kazedama `KAZEDAMA` (D10p) ; hidama `HIDAMA` (D13n) | identique : le kazedama (lancé, lanceur, rafale) ; le hidama allume en se consumant, le lanceur le tire | ofuda de vent, ofuda de feu |
| `minecraft:end_crystal` | se pose, explose (6), ressuscite le dragon | Cristal reiseki `REISEKI` (`shared/src/items.rs`, pose `server/src/mobs/ryujin.rs`) | **identique** (D13b) : se fabrique (perle d'esprit à la place de l'œil de l'Ender), se pose sur obsidienne ou roche-mère, explose (6)  ; rappelle le Ryūjin à quatre sur l'autel (D13c) | — |

### 20. Armures

Points par pièce casque / plastron / jambières / bottes ; durabilité = multiplicateur × 11 / 16 / 15 / 13.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:leather_helmet` `minecraft:leather_chestplate` `minecraft:leather_leggings` `minecraft:leather_boots` (×4) | 1 / 3 / 2 / 1 ; × 5 ; teignables | tenue de voyageur items.rs:198, 259 | différent : points et durées identiques, mais pas de teinture | — |
| `minecraft:copper_helmet` `minecraft:copper_chestplate` `minecraft:copper_leggings` `minecraft:copper_boots` (×4) | 2 / 4 / 3 / 1 ; × 11 | Armure d'akagane (D4b) : kabuto, dō, haidate, suneate | identique (enchantabilité 8 ; les monstres ne la portent qu'avec leurs équipements, D10) | — |
| `minecraft:chainmail_helmet` `minecraft:chainmail_chestplate` `minecraft:chainmail_leggings` `minecraft:chainmail_boots` (×4) | 2 / 5 / 4 / 1 ; × 15 ; non fabricable | Armure de mailles kusari `KUSARI_BASE` (D10a) : 2/5/4/1, ×15, enchantabilité 12, réparée au fer, portée par les monstres | différent : pas encore vendue par l'armurier (D11) | armure de mailles « kusari-katabira » |
| `minecraft:iron_helmet` `minecraft:iron_chestplate` `minecraft:iron_leggings` `minecraft:iron_boots` (×4) | 2 / 6 / 5 / 2 ; × 15 | kabuto, dō, haidate, suneate de fer | identique | — |
| `minecraft:golden_helmet` `minecraft:golden_chestplate` `minecraft:golden_leggings` `minecraft:golden_boots` (×4) | 2 / 5 / 3 / 1 ; × 7 | pièces d'or | identique | — |
| `minecraft:diamond_helmet` `minecraft:diamond_chestplate` `minecraft:diamond_leggings` `minecraft:diamond_boots` (×4) | 3 / 8 / 6 / 3 ; × 33 ; robustesse 2 | pièces de diamant | identique | — |
| `minecraft:netherite_helmet` `minecraft:netherite_chestplate` `minecraft:netherite_leggings` `minecraft:netherite_boots` (×4) | 3 / 8 / 6 / 3 ; × 37 ; robustesse 3 ; recul 10 % | pièces de tamahagane (items.rs:204-209) | identique : chiffres de Minecraft, amélioration à la kajiba avec le gabarit (D8d) | — |
| `minecraft:turtle_helmet` | 2 ; × 25 ; respiration 10 s en sortant de l'eau | Carapace de kappa `KAPPA_SHELL` (D9f) : casque, 5 écailles | identique | — |
| `minecraft:*_horse_armor` `minecraft:wolf_armor` `minecraft:*_nautilus_armor` (×12) | armures de cheval (6), de loup, de nautile (5) | Bajo de cuir, fer, or, diamant, tamahagane (D3d) et d'akagane (D4b) ; armure d'okami `OKAMI_YOROI` (D9n) ; armures d'ōmugai `OMUGAI_YOROI_*` d'akagane, fer, or, diamant, tamahagane (D9t) | différent : celles de l'ōmugai ne se trouvent pas dans les coffres ; l'armure d'okami ne se teint pas | armure de chien shiba, armure de tortue de mer |
| `minecraft:armor_stand` | support d'armure | Yoroi-kake `yoroikake::YOROI_KAKE` (D16l) | identique : six baguettes et un demi-bloc de pierre lisse, pile de 16, posé sur le dessus ou le flanc d'un bloc, face à qui le pose ; voir 02 pour la figure | mannequin « yoroi-kake » |

Les garnitures d'armure (gabarits de forge) sont avec les objets de collection.

### 21. Nourriture

Faim / saturation (saturation = faim × modificateur × 2). Epicube : `items.rs:349-379`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:apple` | 4 / 2,4 | Pomme `APPLE` items.rs:94 | identique | — |
| `minecraft:golden_apple` `minecraft:enchanted_golden_apple` (×2) | 4 / 9,6 ; absorption, régénération (et résistances) | Kin-ringo `KIN_RINGO`, kin-ringo bénie `KIN_RINGO_KAMI` (D10l) | fait (recette, effets, coffres des tombeaux et des temples) | pêche d'or de longévité, pêche des immortels |
| `minecraft:bread` | 5 / 6 ; 3 blés | Onigiri `BREAD` items.rs:77 | différent : 3 riz **cuits** (craft.rs:83), donc une cuisson de plus | — |
| `minecraft:beef` `minecraft:porkchop` (×2) | 3 / 1,8 | Viande crue `RAW_MEAT` items.rs:79 (vache et sanglier, `server/src/mobs.rs:84-85`) | identique (bœuf et porc fusionnés, mêmes chiffres) | — |
| `minecraft:cooked_beef` `minecraft:cooked_porkchop` (×2) | 8 / 12,8 | Viande cuite `COOKED_MEAT` items.rs:80 | identique | — |
| `minecraft:mutton` `minecraft:cooked_mutton` (×2) | 2 / 1,2 et 6 / 9,6 | le mouton donne la viande commune (`server/src/mobs.rs:86`) | différent : 3 / 1,8 et 8 / 12,8 | — |
| `minecraft:chicken` | 2 / 1,2 ; 30 % de faim | Volaille crue `RAW_BIRD` items.rs:110 | identique (items.rs:396) | — |
| `minecraft:cooked_chicken` | 6 / 7,2 | Yakitori `YAKITORI` items.rs:111 | identique | — |
| `minecraft:rabbit` `minecraft:cooked_rabbit` (×2) | 3 / 1,8 et 5 / 6 | Usagi cru `RAW_USAGI`, usagi grillé `COOKED_USAGI` (D9d) | identique | — |
| `minecraft:rabbit_stew` | 10 / 12 ; bol | Marmite nabe `NABE` items.rs:109 | identique : sa recette du ragoût (usagi grillé, daikon, edamame, shiitake ou beni-tengu-take, bol) depuis D9d, et la nabe d'Epicube | — |
| `minecraft:mushroom_stew` | 6 / 7,2 ; bol ; pile de 1 | Kinoko-jiru `items::KINOKO_JIRU` (D6f) | identique : un bol et deux champignons (shiitake, beni-tengu-take, saru-no-koshikake), sans forme ; 6 / 7,2, pile de 1, le bol revient | ragoût de champignons japonais |
| `minecraft:suspicious_stew` | 6 / 7,2 + effet de la fleur | — | absent | soupe de l'herboriste |
| `minecraft:cod` `minecraft:salmon` (×2) | 2 / 0,4 | Saba cru `RAW_FISH`, sake cru `RAW_SAKE` (D9b) | identique | — |
| `minecraft:cooked_cod` | 5 / 6 | Saba grillé `COOKED_SABA` (D9b) | identique | — |
| `minecraft:cooked_salmon` | 6 / 9,6 | Sake grillé `COOKED_FISH` | identique | — |
| `minecraft:cooked_cod` | 5 / 6 | même poisson grillé | différent : 6 / 9,6 (fusion avec le saumon) | — |
| `minecraft:tropical_fish` | 1 / 0,2 | Nettaigyo `NETTAIGYO` (D9c) | identique | — |
| `minecraft:pufferfish` | 1 / 0,2 ; faim III, nausée, poison II 60 s | Fugu `FUGU` items.rs:114 | identique (durées des effets non vérifiées) | — |
| `minecraft:rotten_flesh` | 4 / 0,8 ; 80 % de faim | Chair d'oni `ROTTEN` items.rs:86 | identique | — |
| `minecraft:dried_kelp` | 1 / 0,6 ; mangé vite | Algue nori `NORI` items.rs:116 | différent : ne se mange pas (ingrédient) | — |
| `minecraft:chorus_fruit` | 4 / 2,4 ; téléporte (jusqu'à 8 blocs) | Pêche céleste `PEACH` items.rs:162 (`server/src/farm.rs:295`) | identique (portée non vérifiée) | — |
| `minecraft:honey_bottle` | 6 / 1,2 ; guérit le poison | Thé vert `GREEN_TEA` items.rs:119 | différent : 1 / 1,2, retire aussi la nausée et rend un peu de vie | — |
| `minecraft:golden_carrot` `minecraft:pumpkin_pie` `minecraft:cookie` (×3) | 6 / 14,4 ; 8 / 4,8 ; 2 / 0,4 | Biscuit au kakao `KUKKI` (D6f), tarte au kabocha `KABOCHA_PAI` (D6g) | le biscuit est identique (2 / 0,4, huit pour une fève et deux gerbes, compost 85 %) ; la tarte aussi (une kabocha, un kuromitsu, un œuf ; 8 / 4,8 ; compost 100 %) ; daikon doré absent | daikon doré, tarte au kabocha, biscuit « kukkī » |
| `minecraft:glass_bottle` `minecraft:potion` `minecraft:splash_potion` `minecraft:lingering_potion` `minecraft:experience_bottle` (×5) | fioles, potions buvables, jetables, persistantes ; fiole d'expérience | — | absent | fioles de céramique « kusuri-bin », remèdes à jeter, encens persistant |
| `minecraft:ominous_bottle` | bue, Mauvais présage I à V pour 100 minutes ; laissée par le chef d'une bande | Fiole du mauvais présage `items::OMINOUS_BOTTLE` (D11k) | identique | tokkuri laqué noir au masque d'oni |
| `minecraft:bowl` | 3 planches → 4 ; rendu après la soupe | Bol `BOWL` items.rs:125 | identique (craft.rs:86) | — |

### 22. Transport

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_boat` `minecraft:*_raft` (×22) | 11 bateaux et 11 avec coffre (radeaux de bambou compris) ; flottent, 2 passagers | Fune et fune à malle de chaque essence (`items::fune`, `chest_fune`, `fune_of` ; `server/src/bateau.rs`) | partiel : les dix essences ont leur fune (5 planches de l'essence) et leur fune à malle (malle + fune), au bois de l'essence, rendue à la casse (lot D6e) ; le bambou fait le radeau ikada et l'ikada à malle (cinq planches de bambou), un radeau de tiges liées (D6f) | radeau « ikada » de bambou |
| `minecraft:command_block_minecart` | wagonnet à commande (créatif) | — | absent (technique) | — |

### 23. Objets de collection et créatif

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_spawn_egg` (×88) | œufs d'apparition (créatif, et changent une stèle) | — | fait (D17b) : 87 ema, créature, petit, stèle en créatif, lanceur | plaques votives « ema » d'invocation |
| `minecraft:music_disc_*` (×22) `minecraft:disc_fragment_5` | disques (signal du tourne-disque selon le disque), éclat du disque 5 | Rekōdo `chikuonki::id(k)` et éclat `chikuonki::KAKERA` (D16g) | différent : les 22 aux forces et durées de Minecraft, nos titres et des airs composés par le programme sur des gammes japonaises ; douze du chōchin tué par une flèche de samouraï squelette, « Namida » de l'okubi tué par sa boule renvoyée, « Yōgan-dori » du petit tué sur sa poule, « Go » de neuf éclats ; pas encore dans les coffres des structures (E6) | disques de shamisen, de biwa, de koto |
| `minecraft:*_pottery_sherd` (×23) | tessons de poterie (archéologie) | Tessons `hakkutsu::tesson` (D16i) | identique : vingt-trois, aux motifs à nous (Tsuribito, Yumitori, Banzai…) ; vingt se trouvent à la fouille, trois attendent les chambres d'épreuve (E) ; ils ornent la jarre haniwa (D16j) | tessons de haniwa |
| `minecraft:*_smithing_template` (×19) | gabarits : amélioration en netherite et 18 garnitures d'armure | Gabarit du tamahagane `TAMA_GABARIT` (D8d, shared/src/kajiba.rs) | quasi identique : le gabarit du tamahagane (consommé, recopié avec 7 diamants et de la roche de Yomi), dans les coffres des forteresses de Yomi (1 sur 10) et des bastions (toujours au trésor, 1 sur 10 ailleurs) ; les 18 gabarits maki-e (`makie`, D16m), recopiés chacun sur son bloc, 10 trouvés dans les coffres et l'ō-shachihoko, 8 en attente de leurs structures (E) | patrons de laque « maki-e » (ornements d'armure) |
| `minecraft:*_banner_pattern` (×10) | motifs de bannière | Katagami `items::KATAGAMI` (D5h, objets 493 à 502) | différent : les dix pochoirs, que le métier n'use pas ; trois recettes (washi et liane tsuta pour le yamagata, washi et tuiles kawara pour le champ ishigaki, washi et nojigiku pour le chrysanthème) ; les sept autres attendent les têtes, la pomme d'or enchantée, le cartographe, les bastions et les salles d'épreuves (créatif seulement) ; pas de rareté | pochoirs « katagami » |
| `minecraft:painting` `minecraft:item_frame` `minecraft:glow_item_frame` (×3) | tableaux, cadres (lumineux) | Kakejiku `kakejiku::KAKEJIKU` (D16e), tokonoma `tokonoma::TOKONOMA`, hotaru-tokonoma `tokonoma::HOTARU` (D16d) | différent : des blocs et non des entités ; 51 peintures originales aux tailles de Minecraft, au hasard parmi les plus grandes ; cadres dans les six sens, un objet, huit tours, signal de 1 à 8, objet luisant | rouleau suspendu « kakejiku », présentoir « tokonoma » |
| `minecraft:trial_key` `minecraft:ominous_trial_key` (×2) | clés des salles d'épreuves | Clé du dōjō `shiren::KAGI` et clé maudite `shiren::KAGI_MAGA` (E7d) : consommées par le coffre scellé (ordinaire ou maudit) | identique | clés de dōjō |

---

## Ce qu'Epicube a en plus (sans équivalent Minecraft, non comptés)

| Élément Epicube | Rôle | Remarque |
|---|---|---|
| Dague tantō `TANTO` items.rs:148 | 3,5 dégâts, 2,6 coups/s, recul 0,6, 250 usages | aucune arme aussi rapide dans Minecraft |
| Kunai `KUNAI` items.rs:152 | lame de jet, pile de 16, 4 dégâts (`server/src/combat.rs:48-50`) | proche d'un projectile type boule de neige, mais qui blesse |
| Bois laqué vermillon `VERMILION` et ses demi-blocs et marches, blocks.rs:136, 152, 160 | planche teinte (8 planches + 1 fleur → 8) | tient lieu de seconde essence et de couleur |
| Riz cuit, tofu, sushi, tamagoyaki, bento, kabocha rôti, thé séché (items.rs:104-124) | cuisine | 3 / 3,6 ; 4 / 4,8 ; 5 / 6 ; 4 / 4,8 ; 12 / 14,4 ; 5 / 6 |
| Mousse pourpre, onibi, sable de fer, glycine céleste | mêmes rôles que des blocs du Nether et de l'End (rangés plus haut) | — |
| Tamahagane pour 5e niveau d'outil | rôle de la netherite | rangé plus haut |
| Réparation de deux outils dans la grille avec 5 % de bonus (craft.rs:220-232) | Minecraft aussi (bonus 5 %) | identique, hors inventaire |

## Ordre de travail proposé

Les lots sont rangés pour que chacun s'appuie sur les précédents.

| Lot | Contenu | Pourquoi à ce rang | Effort |
|---|---|---|---|
| 0. Fondations | Identifiants de blocs sur 16 bits (le `u8` et la limite des mods à 160 bloquent tout ajout) ; table de propriétés par bloc en données (dureté, **résistance**, lumière, outil et niveau requis, « récolte sans outil », remplaçable, inflammable) au lieu des `match` d'`items.rs:512-579` ; noms internes stables ; explosions par rayons avec résistance et taux de 1/rayon | sans place et sans table, chaque bloc ajouté coûte trois `match` et finit en écart de chiffres | gros |
| 1. Recalage des chiffres | Toutes les lignes « différent » chiffrées : durabilités −1, cuisson 10 s, duretés (terre labourée, levier, bouton, rails, cible, kabocha, bambou, basalte, toile, bibliothèque, concrétion, mousse…), lumières (relais, balance, bloc de reiseki, autel 7, foyer 15, portes 15), butins (feuilles, herbes, gravier, carotte, blé, braise, vitre, bibliothèque), cisailles × 5 sur la laine, sable des âmes × 0,4, outil requis sur les 8 blocs repérés | petit à faire, et rend « identique » une centaine d'éléments | petit |
| 2. Feu | Bloc de feu, propagation et inflammabilité (via la table du lot 0), briquet qui l'allume, lave qui enflamme, feu des âmes qui blesse, cactus et feu de camp qui blessent | prérequis du Nether, des potions de résistance au feu, des flèches enflammées | moyen |
| 3. Minerais et métaux | Minerais bruts et pépites (Fortune), cuivre (minerai, lingot, outils, armure, blocs vieillissants, paratonnerre), or (outils, épée), lapis, émeraude ou filon de koban, quartz, blocs de stockage, haut-fourneau « tatara » | progression du joueur et coût de l'enchantement ; le cuivre a besoin du lot 0 (120 blocs) | moyen |
| 4. Couleurs | 16 teintures, puis laine, tapis, verre, vitres, béton, poudre, terre cuite, émaillée, lits, bougies, bannières, boîtes, bourses, coussins | ≈ 350 noms : impossible sans le lot 0 ; les teintures viennent des fleurs du lot 5 | moyen |
| 5. Bois et végétation | 9 essences et leurs déclinaisons (planches, demi-blocs, marches, barrières, portillons, portes, trappes, boutons, plaques, panneaux, étagères), écorçage, bûches orientées, coins des marches, désagrégation des feuilles, fleurs, canne à sucre, lianes, champignons | construction de base ; donne le papier (livres) et les teintures | gros |
| 6. Maçonnerie et roches | granite, diorite, andésite, tuf, grès, briques d'argile (argile, brique cuite), briques de pierre, murets, ardoise taillée, quartz, soufre et cinabre (26.3) | variété de construction ; dépend des recettes du lot 0 | moyen |
| 7. Stockage et métiers | coffre double, tonneau, coffre piégé, coffre de l'Ender, boîtes ; table de forge (amélioration au tamahagane avec gabarit), meule, tailleur, métier, cartographie, archerie, pupitre, livres et livre enchanté | dépend des lots 3 à 5 ; ouvre les métiers des villageois | moyen |
| 8. Potions | alambic, fioles, verrue de Yomi, ingrédients (blaze, larme, crème, œil fermenté, melon scintillant…), chaudron, seau de lait, potions jetables et persistantes, flèches à effet, soupe suspecte | gros système ; demande le feu (lot 2) et Yomi complété | gros |
| 9. Progression du Zénith | perle qui se lance, œil de Ryūjin, cadres de porte de lune dans un sanctuaire, totem, pommes dorées, fusées | aligne la fin de partie sur la règle de Minecraft | moyen |
| 10. Transport et navigation | bateaux et radeaux, wagonnets spéciaux, rail activateur, selle, laisse ; carte, boussole, horloge, longue-vue, cartes d'explorateur | dépend des essences (lot 5) et des métiers (lot 7) | moyen |
| 11. Océan et grottes | varech, herbes, coraux, prismarine, éponge, conduit ; concrétions qui tombent, géodes qui poussent, grottes luxuriantes, sculk, jardin pâle | dépend de la génération ; beaucoup de blocs (lot 0) | gros |
| 12. Décoration et collection | pots, cadres, tableaux, têtes, cloche, échafaudage, gâteau, tourne-disque et disques, archéologie (pinceau, sable suspect, tessons, jarres), garnitures d'armure, armures d'animaux | finitions, à faire en dernier | moyen |
| 13. Technique et créatif | air de grotte, barrière, lumière invisible, blocs de structure, œufs d'apparition | utile aux modes et à l'édition ; aucun effet en survie | petit |

# Parité 01 — Blocs et objets : Minecraft Java 26.3 face à Epicube Craft

**Recompté le 5 décembre 2026**, nom par nom, sur le code du jour (le premier inventaire, du 1er décembre 2026, avait
été fait quand le jeu comptait 111 blocs). Côté Minecraft : registres `net/minecraft/world/level/block/Blocks.java`,
`net/minecraft/world/item/Items.java`, `ToolMaterial.java`, `equipment/ArmorMaterials.java`, `food/Foods.java`, et la
liste exhaustive des noms donnée par `assets/minecraft/blockstates/` (1 288) et `assets/minecraft/items/` (1 658). Côté
Epicube : la fiche de chaque bloc (`props.rs` : dureté, résistance, lumière, outil et niveau requis, inflammabilité,
poussoirs), `blocks.rs`, `items.rs`, `craft.rs`, les modules de famille (`woods`, `dyes`, `ishi`, `copper`, `yomi`,
`sango`, `potion`…) et `server/src/` pour les règles en jeu. Sauf mention, les chemins sont relatifs à
`EpicubeCraft/shared/src/`. Les numéros de ligne qui avaient vieilli ont été retirés : les noms de constantes et de
fonctions font foi.

Le comptage est fait par un script sur la liste complète des **1815 noms internes** de Minecraft (blocs et objets
réunis : un bloc qui a son objet compte une fois) : chaque nom est rangé dans exactement une ligne des tableaux (un nom
écrit en toutes lettres prime ; sinon il va à la première ligne dont le motif le couvre), aucun n'est oublié. Le nombre
entre parenthèses (×n) dit combien de noms la ligne regroupe.

## Résumé chiffré

| | éléments | part | au 1er décembre |
|---|---:|---:|---:|
| Noms internes Minecraft 26.3 (blocs 1288 + objets seuls 527) | **1815** | 100 % | 1815 |
| **identique** (même rôle et mêmes chiffres, au thème près) | **1421** | 78 % | 92 |
| **différent** (présent, mais au moins un chiffre ou une règle s'écarte) | **282** | 16 % | 160 |
| **absent** | **112** | 6 % | 1563 |
| dont éléments techniques ou créatifs (ema, blocs de structure, kekkai, air de grotte, blocs de commande…) | 105 | | 104 |
| — identiques | 95 | | |
| — absents | 10 | | |
| absents qui comptent en survie (hors techniques) | **102** | | 1467 |

| Catégorie | éléments | identique | différent | absent |
|---|---:|---:|---:|---:|
| 1. Terrains et roches naturelles | 169 | 146 | 20 | 3 |
| 2. Minerais et blocs de matière | 30 | 29 | 1 | 0 |
| 3. Cuivre | 120 | 120 | 0 | 0 |
| 4. Végétation, arbres et cultures | 168 | 95 | 73 | 0 |
| 5. Eau, lave et océan | 67 | 62 | 5 | 0 |
| 6. Maçonnerie | 68 | 67 | 0 | 1 |
| 7. Couleurs | 357 | 195 | 81 | 81 |
| 8. Yomi (équivalent du Nether) | 20 | 18 | 2 | 0 |
| 9. Zénith (équivalent de l'End) | 7 | 2 | 5 | 0 |
| 10. Signal (redstone) | 31 | 27 | 3 | 1 |
| 11. Rails et chariots | 9 | 9 | 0 | 0 |
| 12. Lumière | 14 | 11 | 0 | 3 |
| 13. Utilitaires, stockage et postes de métier | 47 | 40 | 7 | 0 |
| 14. Décoration et divers | 16 | 2 | 14 | 0 |
| 15. Blocs techniques et créatif | 10 | 7 | 0 | 3 |
| 16. Bois et menuiserie | 239 | 226 | 13 | 0 |
| 17. Matériaux | 67 | 55 | 11 | 1 |
| 18. Outils | 73 | 51 | 5 | 17 |
| 19. Armes | 33 | 26 | 7 | 0 |
| 20. Armures | 42 | 26 | 16 | 0 |
| 21. Nourriture | 37 | 30 | 6 | 1 |
| 22. Transport | 23 | 22 | 0 | 1 |
| 23. Objets de collection et créatif | 168 | 155 | 13 | 0 |
| **Total** | **1815** | **1421** | **282** | **112** |

(Les catégories 4, 5, 17, 21 et 23 ont bougé d'un ou deux noms depuis le 1er décembre : un doublon de `cooked_cod` est
retiré, les éclats et cristaux de prismarine et la brique de résine sont rangés avec les matériaux, l'éclat de disque
avec les disques.)

Epicube possède aujourd'hui **1 150 blocs** (chacun sa fiche dans `props.rs`, air non compris : 146 sous le numéro 256,
les autres dans la plage `HIGH`) et **466 objets** qui ne sont pas des blocs (`commands::plain_items` : outils, armes,
armures, nourriture, teintures, fioles, rekōdo, tessons, gabarits, ema…). Les phases A à F ont comblé presque toute la
largeur qui manquait : couleurs, dix essences et les deux bois de Yomi, cuivre, pierres, océan, Yomi, Takamagahara,
remèdes, circuits, rangement, postes de métier, décoration et collection.

Les **102 absents de survie** tiennent en peu de familles : les nouveautés de 26.3 en laine (32 marches et demi-blocs,
16 coussins), les 17 bourses, les 16 harnais, les 16 cartes d'explorateur, et cinq blocs isolés (chemin de terre,
trois lumières de grenouille, soupe suspecte). Les lumières murales, les blocs des âmes et le tōrō de rappel sont venus
avec le lot G4 (`shared/src/tamashii.rs`, `server/src/tamashii.rs`), l'eau dans les blocs avec G5 (`shared/src/mizu.rs`). Le lot G7 a comblé la laine de 26.3 (marches, demi-blocs, zabuton), les bourses, les cartes d'explorateur, la nafuda, le chemin de terre, les gama-tōrō, le dōdan rouge, la soupe suspecte, le sceau et la dalle de sumi-ishi : restent les 16 harnais (G10). Les **282 « différent »** sont pour moitié des familles où un seul membre manque ou s'écarte (pots garnis,
fleurs sans soupe suspecte, têtes sans bloc musical, verre en papier opaque, carreaux d'Arita à quatre motifs).

### Écarts transversaux (valables pour tous les blocs)

1. **L'eau dans les blocs : réglée** (G5, `shared/src/mizu.rs`). Grilles, barreaux, chaînes et tsuri-doro, hiraishin,
   racines du hirugi, propagule, bougies, tana, akita-buki, lichen hotaru, échafaudage, marches, demi-blocs, clôtures,
   murets, trappes, échelles, kanban, rails, feuillages gardent une source dans leur case comme l'état `waterlogged` de
   Minecraft (le kanju, le corail et les umi-hotaru avaient déjà la leur).
2. **Résistance aux explosions : réglée** (A1b, C4). Chaque bloc a la sienne dans `props.rs` (pierre 6, planches 3,
   obsidienne, autel et enclume 1 200, roche-mère 3 600 000) et les explosions vont par rayons. Seul reste que l'explosif
   amorcé demeure un bloc qui luit, pas une entité qui tombe (ligne de la TNT).
3. **Identifiants sur 16 bits : réglé** (A1a). `pub type B = u16` (`blocks.rs:7`) : les numéros 1 à 159 pour le jeu
   (146 pris), 160 à 255 pour les mods (`mods.rs`), puis la plage `HIGH` (2 048 à 16 383), où il reste plus de 12 000 numéros libres.
4. **Durabilités : réglées** : 59 / 131 / 250 / 1 561 / 2 031, akagane 190, or 32 (`items::max_dur`), plus de coup en
   trop.
5. **Cuisson : réglée** : 10 s au four (`craft::COOK_TIME`), 5 s au gril shichirin et au tatara.
6. **Outil requis : réglé** : 439 blocs portent `needs_tool` dans leur fiche, avec le niveau d'outil exigé (`props.rs`) ;
   trémie, distributeur, daruma guetteur, autel, enclume, bloc de reiseki, bloc d'ossements et mousse pourpre en sont.
7. **Fortune** : les blocs sans table à eux prennent la formule des minerais (le butin multiplié, `items::drops_with`) ;
   elle s'écarte pour le gravier (silex 10 / 14 / 25 / 100 %), le bloc de braise (2 à 4, plafonné à 4) et le minerai
   de reiseki (4 à 5, plus 0 à n), où Minecraft ajoute un bonus.
8. **Orientation** : troncs, bois, piliers, bottes de wara et marches ont leurs axes et leurs coins ; restent sans axe
   le basalte. La lanterne de papier, le bonbori d'akagane et la lanterne d'onibi se posent au sol ou au mur (G4).
9. **Fusions voulues** (comptées « différent ») : charbon et charbon de bois ; bœuf, porc et mouton dans la même viande ;
   poudre de pierre lumineuse et poudre de blaze dans le cristal de braise ; verre en papier shoji opaque.

## Ce qui manque encore (classé)

| # | Manque | Éléments Minecraft | Pourquoi d'abord | Proposition japonaise |
|---:|---|---|---|---|
| 1 | ~~**Eau dans les blocs**~~ (fait, G5) | état `waterlogged` (écart transversal 1) | ferme des dizaines de petits écarts d'un coup (lanternes, grilles, racines, bougies, échafaudages sous l'eau) | — |
| 2 | **Bourses** | `bundle` et ses 16 couleurs | rangement de poche, très utilisé en survie | bourse « kinchaku » |
| 3 | **Cartes d'explorateur et étiquette de nom** | 15 `*_map`, `name_tag` | commerce du cartographe, nommer et garder ses bêtes | cartes de l'ezushi, plaque « nafuda » |
| 4 | **Ghast heureux** | `dried_ghast`, 16 `*_harness`, son ema | monture volante de 26.x (la créature est dans la fiche 02) | « ittan-momen » desséché, harnais de nuage |
| 5 | **Nouveautés de laine de 26.3** | 32 `*_wool_stairs` / `*_wool_slab`, 16 `*_cushion`, `red_shrub` | familles mécaniques, déjà prévues par la table des couleurs | coussins « zabuton », arbuste rouge |
| 6 | **Petits manques de l'herboriste** | `suspicious_stew`, `spectral_arrow`, `dirt_path`, trois `*_froglight` | effets de fleurs, silhouette des cibles, sentiers des villages | soupe de l'herboriste, flèche « kaburaya », sentier « sandō », lanternes de luciole |

---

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
| `minecraft:air` | vide | `AIR` blocks.rs:254 | identique | — |
| `minecraft:cave_air` `minecraft:void_air` (×2) | air technique des grottes et hors du monde | — | absent (technique, sans effet visible) | — |
| `minecraft:stone` | 1,5/6 ; pioche bois ; donne la pierre taillée | Pierre `STONE` blocks.rs:255 | identique | — |
| `minecraft:grass_block` | 0,6 ; pelle ; donne de la terre ; s'étend sur la terre éclairée | Herbe `GRASS` blocks.rs:256 (propagation `server/src/sim.rs`) | identique | — |
| `minecraft:dirt` | 0,5 ; pelle | Terre `DIRT` blocks.rs:257 | identique | — |
| `minecraft:coarse_dirt` `minecraft:rooted_dirt` `minecraft:podzol` `minecraft:mycelium` (×4) | terre stérile, terre à racines (racines pendantes), podzol (champignons), mycélium (s'étend, champignons) ; 0,5–0,6 | Terre nebari `NE_TSUCHI` (D6f), terre aretsuchi `ARETSUCHI`, humus fuyodo `FUYODO`, kinshi `KINSHI` (D6) | identique : terre à racines (0,5, houe → terre et racines, engrais → racines dessous, sol des plantes, sous l'arbre-satsuki et ses racines), terre stérile (houe → terre, boue), podzol et mycélium (rendent la terre sans soie, champignons à toute lumière, le mycélium s'étend) ; le podzol ne s'enneige pas | terre sèche de rizière, terre à racines de cèdre, humus de cryptomeria, « terre à shiitake » |
| `minecraft:dirt_path` | chemin (pelle sur l'herbe), haut de 15/16, 0,65 | chemin de terre battue `tsuika::MICHI` (G7) | identique : la pelle le trace sous de l'air, 15/16, 0,65, la houe le laboure, un bloc plein posé dessus le refait terre, rend de la terre | « Sentier sandō » de gravier tassé |
| `minecraft:farmland` | 0,6 ; houe ; humide à ≤ 4 de l'eau ; piétinée, redevient terre | Terre labourée `FARMLAND` (fiche `terre_labouree`) | identique : 0,6 à la pelle (`props.rs`), humide près de l'eau, piétinée en retombant (chance = hauteur − 0,5, `server/src/lib.rs`), redevient terre | — |
| `minecraft:clay` | 0,6 ; pelle ; donne 4 boules d'argile | Argile nendo `NENDO` (D5f) | identique : 0,6, pelle, quatre boules (sans Fortune), Toucher de soie, 4 boules → un bloc, cuisson, flûte sous le tambour ; disques sous l'eau peu profonde et taches des grottes moussues (D6f) | — |
| `minecraft:mud` `minecraft:packed_mud` `minecraft:mud_bricks` `minecraft:mud_brick_*` (×6) | boue (eau sur terre), boue tassée, briques crues et leurs demi-blocs, marches, muret | Boue `DORO`, boue tassée `DORO_KATAME` (`shared/src/hirugi.rs`), briques de doro et leurs formes (`ishi`, D7a) | identique : boue (collision 14/16, pelle 0,5, fiole d'eau sur la terre, sol de la mangrove), boue tassée (boue + blé, 1 / 3), briques (1,5 / 3) et leurs formes ; la boue posée sur une concrétion s'égoutte en argile (D15f) | boue de rizière « doro », torchis « tsuchikabe » et ses briques |
| `minecraft:sand` | 0,5 ; pelle ; tombe | Sable `SAND` blocks.rs:264 (chute `server/src/sim.rs`) | identique | — |
| `minecraft:red_sand` | sable rouge des badlands | Sable rouge `AKASUNA` (D7a) | identique : 0,5 à la pelle, tombe, cuit en verre, porte saboten et satokibi, fait l'akasagan ; badlands (E2) | sable volcanique rouge d'Aso |
| `minecraft:gravel` | 0,6 ; pelle ; tombe ; silex 10 % (14,3 / 25 / 100 % selon Fortune) | Gravier `GRAVEL` (`items::drops`) | identique : silex 10 %, puis 1/7, 1/4 et toujours selon la Fortune (G8, `items::drops_with`) | — |
| `minecraft:suspicious_sand` `minecraft:suspicious_gravel` (×2) | archéologie : se brossent et rendent un objet | Sable à fouiller `hakkutsu::HORI_SUNA`, gravier à fouiller `hakkutsu::HORI_JARI` (D16i) | identique : 0,25, rien à la casse, tombent et se brisent ; dix coups de hake (un par 10 ticks), paliers 1/3/6, l'objet devant la face brossée, rebouchés après 2 s ; tables du kofun du désert, du puits du désert, des ruines marines froides et chaudes et des ruines enfouies (`hakkutsu.rs`) | « Sable de kofun à fouiller » |
| `minecraft:bedrock` | incassable | Roche-mère `BEDROCK` blocks.rs:261 | identique | — |
| `minecraft:snow_block` | 0,2 ; pelle requise ; donne 4 boules de neige | Bloc de neige `SNOW_BLOCK` (fiche `bloc_de_neige`) ; le sol enneigé `SNOW` tient lieu d'herbe sous la neige | identique : 0,2, pelle requise, quatre boules de neige yukidama sans Fortune, lui-même au Toucher de soie | « Neige tassée (yukimuro) » |
| `minecraft:snow` | couche de neige de 1 à 8 étages ; 0,1 ; pelle | Couche de neige `SNOW_LAYER` (C13b) | identique : 1 à 8 couches, 0,1 à la pelle, déposée par la neige, fond à la lumière (C13b) | couches de neige poudreuse « yuki » |
| `minecraft:powder_snow` | on s'y enfonce et on gèle ; s'escalade en bottes de cuir | neige poudreuse konayuki `kori::KONAYUKI` (E2e) | identique : on s'y enfonce (0,9 du pas, sans élan), on y gèle (140 ticks, puis 1 point toutes les 40, 5 aux créatures de feu, ralenti jusqu'à moitié), le cuir en garde, les bottes de cuir portent et font remonter, elle éteint en fondant, efface la chute, ne laisse rien ; le samouraï squelette y devient yuki-bushi | « Neige de yuki-onna » |
| `minecraft:ice` | 0,5 ; pioche ; ne donne rien ; glisse (0,98) ; devient eau si on la casse, fond à la lumière ≥ 12 | Glace `ICE` blocks.rs:275 | identique : glisse (0,98), laisse de l'eau cassée sans Toucher de soie (`server/src/lib.rs`), fond à la lumière (C13b) | — |
| `minecraft:packed_ice` `minecraft:blue_ice` (×2) | glace compacte (0,5, ne fond pas) ; glace bleue (2,8, glisse 0,989) | glace tassée `kori::ASSHUKU` et glace bleue aogōri `kori::AOGORI` (E2d) | identique : 0,5 et 2,8, ne fondent pas, Toucher de soie seul, glissance 0,98 et 0,989, recettes de neuf | glace du lac Suwa, glace bleue de la mer d'Okhotsk |
| `minecraft:frosted_ice` | glace temporaire des Semelles givrantes | Glace givrée : `ICE` méta 1 à 4 (`Server::frosted_tick`, `server/src/meteo.rs`) | identique : posée par les Semelles givrantes (C8), vieillit une fois sur trois et fond, entraîne ses voisines | givre laissé par les waraji de yuki-onna |
| `minecraft:obsidian` | 50/1 200 ; pioche diamant ; cadre de portail | `OBSIDIAN` blocks.rs:279 | identique | — |
| `minecraft:crying_obsidian` | 50/1 200 ; lumière 10 ; sert à l'ancre de réapparition | Obsidienne en larmes `tamashii::NAMIDA` (G4) | identique : 50/1 200, pioche de diamant, lumière 10, larmes qui tombent ; troc des inoshishi-bito (1 à 3, 40/459), cadres des torii en ruine ; six autour de trois blocs de braise font le tōrō de rappel | « Obsidienne en larmes » de Yomi |
| `minecraft:granite` `minecraft:polished_granite` `minecraft:granite_*` `minecraft:polished_granite_*` (×7) | granite, poli, demi-blocs, marches, muret ; 1,5/6 | Mikage-ishi et mikage-ishi poli, leurs demi-blocs, marches, muret (`shared/src/ishi.rs`, D7a) | identique : blocs, formes, dureté, poli (4 → 4), amas du monde (D7b) ; recette senryoku-gan + éclat de sekiei (E8a) | granit « mikage » rose de Kobe |
| `minecraft:diorite` `minecraft:polished_diorite` `minecraft:diorite_*` `minecraft:polished_diorite_*` (×7) | idem | Senryoku-gan et senryoku-gan poli, et leurs formes (D7a) | identique : comme le granite, en amas dans le monde (D7b) ; recette deux pierres de muraille et deux éclats de sekiei en damier → 2 (E8a) | diorite tachetée « senryoku-gan » |
| `minecraft:andesite` `minecraft:polished_andesite` `minecraft:andesite_*` `minecraft:polished_andesite_*` (×7) | idem | Anzan-gan et anzan-gan poli, et leurs formes (D7a) | identique : diorite + muraille → 2, poli 4 → 4, amas du monde (D7b) | andésite d'Izu « anzan-gan » |
| `minecraft:calcite` | 0,75 ; pioche ; autour des géodes | Hōkai-seki (D7a) | identique : le bloc, et sa couche dans la paroi des géodes (D7b) | calcite « hōkai-seki » |
| `minecraft:*tuff*` (×14) | tuf et sa famille (poli, briques, sculpté, demi-blocs, marches, murets) ; 1,5/6 | Ōya-ishi, poli, briques, sculpté, briques sculptées, et leurs formes (D7a) | identique (blocs, formes, recettes, amas de l'ardoise : 2 par chunk, D7b) | pierre d'Ōya, tuf vert taillé en briques |
| `minecraft:deepslate` | 3,0/6 ; pioche ; donne l'ardoise taillée ; sous y = 0 | Ardoise `SLATE` blocks.rs:361 | identique : rend l'ardoise de muraille (elle-même au Toucher de soie), ne cuit pas (D7b) ; commence sous la cote 64 du monde d'Epicube | — |
| `minecraft:cobbled_deepslate*` `minecraft:polished_deepslate*` `minecraft:deepslate_brick*` `minecraft:deepslate_tile*` `minecraft:chiseled_deepslate` `minecraft:cracked_deepslate_*` (×19) | ardoise taillée, polie, briques, carreaux, fendue, sculptée, avec demi-blocs, marches, murets ; 3,5/6 | Ardoise de muraille, polie, briques, carreaux, fendus, sculptée, et leurs formes (D7a) | identique : blocs, formes, recettes et four ; l'ardoise minée rend l'ardoise de muraille (D7b) | ardoise d'Ogatsu « suzuri-ishi » (pierre à encre) en dalles et carreaux |
| `minecraft:reinforced_deepslate` | 55/1 200, insensible aux pistons ; cités anciennes | Ardoise scellée `kurayami::FUIN` (E7c) : 55 à la main, 1 200 aux explosions, aucun poussoir ne la bouge, ne rend rien ; l'Ōmon des Cités de Kurayami | identique | — |
| `minecraft:infested_*` (×7) | blocs piégés : un poisson d'argent en sort | 7 pierres à ishi-mushi (`shared/src/mushi.rs`, D10j) | identique : 7 pierres à ishi-mushi (`shared/src/mushi.rs`, D10j) ; cassées sans Toucher de soie, le ver en sort | pierre hantée par les « mushi » |
| `minecraft:pointed_dripstone` | 1,5/3 ; stalactite qui tombe et blesse, stalagmite qui double les dégâts de chute ; goutte vers un chaudron | Concrétion `STALACTITE` (D15f, module `shonyu`) : sens et épaisseur, soudure, chute et pointe qui blesse, pointe dressée, pousse, gouttes vers le kama, boue en argile | identique : sens et épaisseur, soudure, chute et pointe qui blesse, pointe dressée, pousse, gouttes vers le kama, boue en argile (sans trident ni gouttes visibles) | concrétion de shōnyū |
| `minecraft:dripstone_block` | 1,5/1 ; fait pousser les concrétions sous l'eau | Roche de shōnyū `shonyu::SHONYU` (D15f) : quatre concrétions, grottes à concrétions, pousse sous une source | identique | roche de grotte calcaire « shōnyū-seki » |
| `minecraft:amethyst_cluster` | 1,5 ; lumière 5 ; 4 éclats à la pioche (Fortune) ; pousse sur l'améthyste bourgeonnante | Cristal de roche `CRYSTAL` blocks.rs:363 : 4 éclats de suishō à la pioche (Fortune), 2 sinon, lui-même au Toucher de soie (D14a) ; six sens, lumière 5, pousse sur la roche-mère (D15g) | identique | — |
| `minecraft:amethyst_block` `minecraft:budding_amethyst` `minecraft:small_amethyst_bud` `minecraft:medium_amethyst_bud` `minecraft:large_amethyst_bud` (×5) | bloc d'améthyste (1,5, carillonne) ; bloc bourgeonnant (inamovible, ne se récolte pas) ; 3 tailles de bourgeons (lumière 1 / 2 / 4) | Bloc de suishō, roche-mère, petite pousse, pousse, grande pousse (`suisho`, D15g) : carillon, pousse de stade en stade, lumières 1/2/4, Toucher de soie, roche-mère sans récolte et cassée par les poussoirs | identique (pas de pousse dans l'eau) | roche-mère de cristal « suishō » qui bourgeonne, pousses de cristal |
| `minecraft:basalt` | 1,25/4,2 ; pioche ; orientable | Basalte `BASALT` blocks.rs:364 | identique : 1,25/4,2 à la pioche, posé selon un axe comme un tronc (G8) | — |
| `minecraft:polished_basalt` `minecraft:smooth_basalt` (×2) | basalte poli (orientable, 4 basaltes → 4, tailleuse) et lisse (basalte fondu) ; 1,25/4,2 | Basalte poli et basalte lisse (`ishi::BASALTE_POLI`, `ishi::BASALTE_LISSE`, E8a) | identique : dureté, pioche, axe du basalte poli, recettes, tailleuse, fusion | basalte poli de Genbudō |
| `minecraft:magma_block` | 0,5 ; brûle qui marche dessus (sauf accroupi) ; lumière 3 ; bulles descendantes | Roche ardente `awa::ARDENT` (D15e) : quatre crèmes de braise, filons de Yomi, brûlure, colonne descendante | identique : joueurs et créatures s'y brûlent (G8), sauf accroupis, créatures du feu et Semelle de givre | — |
| `minecraft:netherrack` | 0,4 ; pioche requise ; brûle sans fin une fois allumé | Roche de Yomi `ABYSS_ROCK` blocks.rs:291 | identique : 0,4, pioche requise ; le feu y brûle sans fin (`server/src/feu.rs`, C3) | — |
| `minecraft:soul_sand` | 0,5 ; pelle ; vitesse × 0,4 ; colonnes de bulles montantes | Sable des âmes `SOUL_SAND` (`client/src/lib.rs`) | identique : 0,5 à la pelle ; le pas retenu à 58 % (jugé exact en B3), Agilité des âmes ; colonnes de bulles montantes (D15e) ; l'onibi y brûle | — |
| `minecraft:soul_soil` | 0,5 ; feu bleu ; pas de ralentissement | Terre des âmes `yomi::TAMA_TSUCHI` (E8a) | identique : 0,5 à la pelle, sans ralentir ; l'onibi y brûle ; boussole des âmes | « Terre des âmes » |
| `minecraft:crimson_nylium` | 0,4 ; pioche ; donne de la netherrack sans Toucher de soie | Mousse pourpre `CRIMSON_MOSS` | identique (E8a) : 0,4 à la pioche, roche de Yomi sans Toucher de soie, redevient roche sous un bloc qui cache la lumière, engrais (végétation pourpre) ; la roche voisine prend la mousse à l'engrais | — |
| `minecraft:warped_nylium` | idem, bleu | Mousse asagi `yomi::ASAGI_KOKE` (`shared/src/yomi.rs`, E8a) | identique : comme la mousse pourpre ; l'engrais y fait aussi des pousses et, une fois sur huit, des nejire-zuru | mousse bleu-vert du bois des âmes |
| `minecraft:*blackstone*` (×17) | pierre noire, polie, briques, dorée (donne parfois des pépites), bouton, plaque, demi-blocs, marches, murets | Sumi-ishi : familles `ishi` 50 à 55 (D12i) | identique : brut, poli, briques, fendues, sculpté, doré, avec demi-blocs, marches et murets ; pépites du doré (Fortune), four, scie ; sceau et dalle de sumi-ishi (G7, `tsuika::SUMI_BUTTON`, `SUMI_PLATE`) | pierre noire de Nachi (« nachiguro », celle des pions de go) |
| `minecraft:end_stone` | 3,0/9 ; pioche | Pierre céleste `ZENITH_STONE` blocks.rs:294 | identique | — |
| `minecraft:end_stone_brick*` (×4) | briques de pierre de l'End et dérivés | Briques célestes `ishi::CELESTE` (D13l) : bloc, demi-bloc, marches, muret | identique | — |
| `minecraft:purpur_*` (×4) | blocs, piliers, demi-blocs, marches des cités de l'End | Jade lilas `ishi::JADE` et son pilier `ishi::JADE_PILIER` (D13l) | identique : les cités célestes en sont bâties (E9b) | — |
| `minecraft:sulfur` `minecraft:sulfur_slab` `minecraft:sulfur_stairs` `minecraft:sulfur_wall` `minecraft:polished_sulfur*` `minecraft:sulfur_brick*` `minecraft:chiseled_sulfur` (×13) | **nouveau en 26.3** : roche de soufre (1,5/6, pioche) et sa famille de 13 | Iō-ishi, poli, briques, sculpté, et leurs formes (D7c) | identique : blocs, formes et recettes (4 → 4 polis → 4 briques, sculpté de deux demi-blocs) ; soufre des pointes et soufre actif (D15i) ; grottes d'iō (E3) | soufre jaune des sources chaudes « iō » (Owakudani) |
| `minecraft:potent_sulfur` | **26.3** : sous l'eau, devient geyser (sec, mouillé, dormant, éruption, continu) | Funki-ishi `kanketsu::FUNKI` (D15i) | identique : 9 iō, 1,5/6 à la pioche ; gaz de nausée, somnolence et jets sur la roche ardente, jet sans fin sur la lave, hauteur 5 × l'eau ; la vitesse du jet est la nôtre | « Kanketsusen », geyser d'onsen qui projette vers le haut |
| `minecraft:sulfur_spike` | **26.3** : pointe de soufre (1,5/3), pousse comme une concrétion | Iō-toge `kanketsu::TOGE` (D15i), et l'iō `items::IO` (4 iō-toge) | identique : formes, soudure, chute et appui des concrétions, pousse sous l'iō-ishi (3 cases au plus) ; gorgée d'eau dans une source | aiguille de soufre des fumerolles |
| `minecraft:cinnabar` `minecraft:cinnabar_*` `minecraft:polished_cinnabar*` `minecraft:chiseled_cinnabar` (×13) | **26.3** : cinabre (1,5/6) et sa famille de 13 | Shinsha, poli, briques, sculpté, et leurs formes (D7c) | identique : blocs, formes et recettes ; grottes d'iō (E3) | cinabre « shu », le rouge des torii ; s'accorde avec le bois laqué vermillon |

### 2. Minerais et blocs de matière

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:coal_ore` | 3,0/3 ; pioche bois ; 1 charbon ; 0–2 XP ; Fortune | Minerai de charbon `COAL_ORE` | identique | — |
| `minecraft:deepslate_coal_ore` `minecraft:deepslate_iron_ore` `minecraft:deepslate_gold_ore` `minecraft:deepslate_diamond_ore` `minecraft:deepslate_redstone_ore` (×5) | minerais dans l'ardoise : dureté 4,5 | les mêmes minerais, méta 1 (`items::hardness_at`) | identique : 4,5 (`deep_ore`) | — |
| `minecraft:iron_ore` | 3,0 ; pioche pierre ; 1 fer brut (Fortune) | Minerai de fer `IRON_ORE` | identique (D4a) : 1 fer brut, Fortune ; 4,5 dans l'ardoise | — |
| `minecraft:gold_ore` | 3,0 ; pioche fer ; 1 or brut | Minerai d'or `GOLD_ORE` | identique (D4a) | — |
| `minecraft:nether_gold_ore` | 3,0 ; toute pioche ; 2–6 pépites ; 0–1 XP | `GOLD_ORE` méta 2, « or de Yomi » | identique (D4a) | — |
| `minecraft:diamond_ore` | pioche fer ; 1 diamant ; 3–7 XP | `DIAMOND_ORE` blocks.rs:272 | identique | — |
| `minecraft:redstone_ore` | pioche fer ; 4–5 poudres ; 1–5 XP ; s'allume (9) quand on le touche | Minerai de reiseki `VOLT_ORE` et minerai allumé `VOLT_ORE_LIT` (lumière 9) | identique : 4–5 poudres, 0 à n de plus à la Fortune (G8), 1–5 d'expérience, s'allume au toucher | — |
| `minecraft:copper_ore` `minecraft:deepslate_copper_ore` (×2) | pioche pierre ; 2–5 cuivre brut | Minerai d'akagane `COPPER_ORE` (méta 1 : dans l'ardoise, 4,5) | identique (D4a) | minerai d'akagane |
| `minecraft:lapis_ore` `minecraft:deepslate_lapis_ore` (×2) | pioche pierre ; 4–9 lapis ; 2–5 XP | Minerai de gunjō `GUNJO_ORE` (méta 1 : dans l'ardoise, 4,5) | identique (D5d) | « Pierre d'ultramarine (gunjō) » |
| `minecraft:emerald_ore` `minecraft:deepslate_emerald_ore` (×2) | montagnes ; 1 émeraude ; 3–7 XP | Maizōkin `maizokin::MAIZOKIN` (meta 1 : dans l'ardoise), E4 | identique : 1 koban (Fortune), 3 à 7 points, pioche de fer, 3 ou 4,5 de dureté, Toucher de soie, four | koban enfouis des montagnes (maizōkin) |
| `minecraft:nether_quartz_ore` | 1 quartz ; 2–5 XP | Minerai de sekiei `yomi::SEKIEI_ORE` (E8a) | identique : 3,0 à la pioche, un éclat (Fortune), 2 à 5 d'expérience, fondu en un éclat (0,2) ; filons du monde avec la génération de Yomi (E8c) | filon de sekiei (quartz « sekiei ») dans la roche de Yomi |
| `minecraft:ancient_debris` | 30/1 200 ; pioche diamant ; cuit en fragment | Sable de fer `SATETSU` | identique : 30/1 200, pioche de diamant, cuit en éclat, survit aux explosions | — |
| `minecraft:iron_block` | 5/6 ; pioche pierre ; 9 lingots | Bloc de fer `IRON_BLOCK` | identique | — |
| `minecraft:redstone_block` | 5/6 ; pioche ; source de 15, sans lumière | Bloc de reiseki `VOLT_BLOCK` | identique : 5/6, pioche requise, aucune lumière, source de 15 (`props.rs`) | — |
| `minecraft:gold_block` `minecraft:diamond_block` `minecraft:emerald_block` `minecraft:lapis_block` (×4) | blocs de stockage 9 → 1 ; 3 à 5 de dureté ; base de balise | Blocs d'or et de diamant `GOLD_BLOCK`, `DIAMOND_BLOCK` (D4a), de gunjō `GUNJO_BLOCK` (D5d), de koban `toro::KOBAN_BLOCK` (D13h) | identique : or 3/6, diamant 5/6, gunjō 3/3, koban 5/6 ; neuf → un ; base du phare tōrō | blocs de koban, d'ultramarine |
| `minecraft:coal_block` | 9 charbons ; combustible 800 s | Bloc de charbon `COAL_BLOCK` (D4a) | identique | — |
| `minecraft:netherite_block` | 50/1 200 ; 9 lingots ; base de balise | Bloc de tamahagane `toro::TAMAHAGANE_BLOCK` (D13h) | identique : 50/1 200, neuf lingots, base du phare tōrō | bloc de tamahagane |
| `minecraft:raw_iron_block` `minecraft:raw_gold_block` `minecraft:raw_copper_block` (×3) | 9 minerais bruts | Blocs de fer, d'or et d'akagane bruts (D4a) | identique (semés par les veines géantes, `gen.rs`) | — |

### 3. Cuivre

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*copper_block` `minecraft:*exposed_copper` `minecraft:*weathered_copper` `minecraft:*oxidized_copper` `minecraft:*cut_copper*` `minecraft:*chiseled_copper` (×40) | cuivre plein, taillé, sculpté, demi-blocs et marches ; 4 états de vert-de-gris + 4 cirés ; 3/6 ; s'oxyde au hasard, se gratte à la hache | Bloc d'akagane, akagane taillé, ciselé (mon en losange), demi-bloc et marches, neuf, terni, patiné, rokushō, cirés ou non (D4c, `copper.rs`) | identique (patine, cire, hache, foudre, recettes ; découpes par quatre et huit à l'ishikiri-dai, D8c) | — |
| `minecraft:*copper_door` `minecraft:*copper_trapdoor` (×16) | porte et trappe de cuivre, s'ouvrent à la main **et** au signal | Porte d'akagane (fenêtre à croisillons kumiko) et trappe d'akagane, 4 patines, cirées ou non (D4e, `portes.rs`) | identique (3/6, recettes de six et quatre lingots, patine, cire, hache) | — |
| `minecraft:*copper_grate` (×8) | grille ajourée, laisse passer la lumière et l'eau | Grille d'akagane, 4 patines, cirée ou non (D4c) | identique : laisse passer la lumière et le regard (l'eau dans la case : écart transversal 1) | — |
| `minecraft:*copper_bulb` (×8) | ampoule : bascule à chaque impulsion ; lumière 15/12/8/4 selon l'oxydation | Ampoule d'akagane à croisillons kumiko (D4c) : bascule au front montant, lumière 15/12/8/4, balance 15, ne conduit pas | identique | — |
| `minecraft:*copper_chest` (×8) | coffre de cuivre, rangé par le golem de cuivre | Tansu d'akagane `COPPER_CHEST` (D4f, shared/src/copper.rs) | identique : 3/6, pioche de pierre, 27 cases, verdit, se cire et se gratte sans perdre son contenu, trémie et balance ; double avec son pareil de même patine (D8a) ; le karakuri y puise (D4g) | tansu aux ferrures d'akagane |
| `minecraft:*copper_golem_statue` (×8) | statue du golem de cuivre (oxydé jusqu'à se figer) ; 4 poses, clic → pose suivante, comparateur = pose + 1, hache → golem | Statue de karakuri `COPPER_STATUE` (D4g, `server/src/mobs/karakuri.rs`) : 4 patines cirées ou non, 4 poses | identique (3/6, se rend avec sa pose, poussée → objet, patine, cire, hache, ranimée par la hache neuve et non cirée) | statue « karakuri ningyō » figée par la patine |
| `minecraft:*lightning_rod` (×8) | paratonnerre : attire la foudre (rayon 128), donne un signal | Hiraishin, 4 patines, ciré ou non (D4d) : 3/6, pioche de pierre, adossé à la face visée ; attire la foudre à 128 blocs s'il est le plus haut de sa colonne ; frappé, 15 de ki 8 ticks (fort vers son support), redevient neuf | identique : attire la foudre à 128 blocs s'il est le plus haut, 15 de ki 8 ticks, redevient neuf (l'eau dans la case : écart transversal 1) | — |
| `minecraft:*copper_bars` `minecraft:*copper_chain` `minecraft:*copper_lantern` (×24) | barreaux, chaînes et lanternes de cuivre (lanterne : lumière 15) | Koshi, kusari et tsuri-doro d'akagane, 4 patines, cirés ou non (D4d) : comme ceux de fer, verdissent ; le tsuri-doro à flamme verte | identique (l'eau dans la case : écart transversal 1) | — |

### 4. Végétation, arbres et cultures

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:flower_pot` `minecraft:potted_*` (×40) | pot de fleurs et ses états garnis (une plante par état) | Hachi `hachi::HACHI` (D16a) | identique : 3 briques en V, plante mise et reprise, rend pot et plante ; 48 plantes, champignons et racines de Yomi compris (G8, `hachi::plants`) ; la propagule va au pot par la pousse de hirugi, le gekka bijin éclos ou fermé aussi | pot de bonsaï « hachi » |
| `minecraft:cherry_leaves` | 0,2 ; cisailles ; donne des pousses (5 %) et des bâtons ; se désagrège sans tronc à ≤ 6 | Feuillage de sakura `LEAVES` (essences de `woods.rs`, D6a) | identique : pousse 5 %, un ou deux bâtons 2 %, chances de la Fortune (`leaf_drops`, items.rs) ; venu d'un arbre, il tombe à plus de six feuillages d'un tronc (`server/src/arbres.rs`) ; posé à la main, il reste ; les ciseaux le rendent tel quel | — |
| `minecraft:oak_leaves` | idem, plus 0,5 % de pomme | Feuillage de hinoki (D6a) | identique : comme le feuillage de sakura, plus 0,5 % de pomme | — |
| `minecraft:spruce_leaves` | 0,2 ; pousse 5 %, bâtons 2 % | Feuillage de sugi `CEDAR_LEAVES` (D6a) | identique : pousse 5 %, bâtons 2 %, se désagrège loin d'un tronc | — |
| `minecraft:red_poplar_leaves` | **26.3** : feuillage rouge du peuplier (automne) | Feuillage rouge de kaede `MAPLE_LEAVES` (D6a) | identique : butin et désagrégation des feuillages ; le kaede a son tronc | — |
| `minecraft:birch_leaves` `minecraft:jungle_leaves` `minecraft:acacia_leaves` `minecraft:dark_oak_leaves` `minecraft:pale_oak_leaves` `minecraft:mangrove_leaves` `minecraft:orange_poplar_leaves` `minecraft:yellow_poplar_leaves` (×8) | les 8 autres feuillages d'arbres (bouleau, jungle, acacia, chêne noir, pâle, palétuvier, peuplier orange et jaune) | Feuillages de shirakaba, kusu, matsu, keyaki, yanagi et hirugi ; feuillages orange et doré du kaede (`woods.rs`, D6a) | identique : butin de chaque table (pousse 2,5 % pour le kusu, aucune pour le hirugi, pomme 0,5 % pour le keyaki), désagrégation, ciseaux ; la pousse pendue sous le feuillage de hirugi | — |
| `minecraft:azalea_leaves` `minecraft:flowering_azalea_leaves` (×2) | feuillages d'azalée | Feuillages de satsuki `woods::SATSUKI_LEAVES`, `SATSUKI_HANA_LEAVES` (D6f) | identique : feuillages (chute loin du tronc, feu 30/60, ciseaux), lâchent leur satsuki à 5 % (Fortune), bâtons 2 %, compost 30 % et 50 % | satsuki (皐月, azalée du Japon) |
| `minecraft:bamboo` `minecraft:bamboo_sapling` (×2) | 1,0 ; cassé d'un coup à l'épée ; pousse jusqu'à 12–16 ; combustible 2,5 s | Bambou `BAMBOO` et sa pousse takenoko `TAKENOKO` (`server/src/croissance.rs`, D6f) | identique : 1,0 (la pousse aussi), cassés d'un coup à l'épée ; planté dans la terre il devient pousse, qui sort sa tige une fois sur trois au tick (lumière 9) ; tige fine puis épaisse dès la troisième, petites feuilles puis grandes aux deux du sommet, arrêt une fois sur quatre dès 11 et toujours à 16 ; posé sur une tige il en garde l'épaisseur ; l'engrais sur la tige comme sur la pousse ; combustible 2,5 s ; la tige n'est pas décalée au hasard dans sa case | — |
| `minecraft:cherry_sapling` | pousse : 0 ; se plante sur terre ; 45 % par engrais | Pousse de sakura `SAPLING` (`server/src/arbres.rs`, engrais `server/src/farm.rs`) | identique : deux étapes à 1/7 sous 9 de lumière, 45 % par engrais, nid de mitsubachi 5 % près des fleurs | — |
| `minecraft:oak_sapling` `minecraft:spruce_sapling` `minecraft:birch_sapling` `minecraft:jungle_sapling` `minecraft:acacia_sapling` `minecraft:dark_oak_sapling` `minecraft:pale_oak_sapling` `minecraft:poplar_sapling` (×8) | 8 autres pousses ; géants à quatre pousses (épicéa, jungle), chêne noir et chêne pâle à quatre seulement | Pousses de hinoki, sugi, shirakaba, kusu, matsu, keyaki, yanagi et kaede (`woods.rs`, `grown` de `trees.rs`, D6a) | identique : mêmes arbres (un grand hinoki sur dix, un kaede de l'une des trois couleurs), mêmes géants, même place demandée | — |
| `minecraft:mangrove_propagule` | pousse de palétuvier : pend aux feuilles (engrais), se plante aussi sous l'eau | Pousse de hirugi, pousse pendue `HIRUGI_TSURI` (D6a, D6) | identique : se plante (aussi sur l'argile nendo et la boue) et pousse sur ses racines ; pousse pendue (âge 0 à 4, un âge par tick au hasard ou poudre d'os, rendue mûre seulement) (l'eau dans la case : écart transversal 1) | — |
| `minecraft:short_grass` | herbe haute ; 0 ; remplaçable ; 12,5 % de graines de blé | Herbes susuki `TALLGRASS` blocks.rs:297 | différent : donne aussi soja 5 %, daikon 4 %, graines de kabocha 3 % (items.rs) ; pour le reste identique : ciseaux, engrais → hautes herbes kaya, touffes `patch_grass_*` (D6f) | — |
| `minecraft:tall_grass` `minecraft:fern` `minecraft:large_fern` `minecraft:bush` `minecraft:short_dry_grass` `minecraft:tall_dry_grass` `minecraft:dead_bush` `minecraft:red_shrub` (×8) | herbes de 2 blocs, fougères, buisson, herbes sèches, buisson mort, arbuste rouge (**26.3**) | Hautes herbes kaya `KAYA`, fougère warabi `WARABI`, grande fougère zenmai `ZENMAI`, sasa `SASA`, kareshiba `KARESHIBA`, haute herbe sèche `KARE_SUSUKI`, kareki `KAREKI` (`shared/src/kusa.rs`, D6f) | identique : les sept premiers (sols, deux blocs, engrais, butin : graines 12,5 %, ciseaux, bâtons 0–2 ; compost, feu, touffes `patch_*`) ; l'arbuste rouge est le dōdan rouge `tsuika::DODAN` (G7) des forêts tachetées et des érables | fougère « warabi », « zenmai », bambou nain « sasa » |
| `minecraft:poppy` | fleur ; 0 ; teinture rouge ; compost 65 % | Lycoris rouge `FLOWER` | identique (teinture rouge depuis D5a) | — |
| `minecraft:dandelion` `minecraft:golden_dandelion` `minecraft:blue_orchid` `minecraft:allium` `minecraft:azure_bluet` `minecraft:*_tulip` `minecraft:oxeye_daisy` `minecraft:cornflower` `minecraft:lily_of_the_valley` (×12) | petites fleurs (une teinture chacune), touffes par biome, engrais sur l'herbe, butinées ; pissenlit doré (**26.3**) : 8 pépites autour d'un pissenlit, garde un petit petit | Tanpopo, tanpopo dorée, kakitsubata, azami, nazuna, tsubaki, oniyuri, shirayuri, nadeshiko, nojigiku, kikyō, suzuran (`shared/src/flowers.rs`, D5b) | différent : teintures, touffes, engrais, abeilles, compost 65 %, feu, hachi et tanpopo dorée comme Minecraft ; pas de soupe suspecte, donc pas d'effet | — |
| `minecraft:sunflower` `minecraft:lilac` `minecraft:rose_bush` `minecraft:peony` (×4) | grandes fleurs de deux blocs, deux teintures, engrais qui en fait tomber une ; tournesol des plaines aux tournesols, les trois autres dans les forêts de fleurs ; le tournesol regarde l'est | Himawari, hagi, tsutsuji, shakuyaku (`shared/src/flowers.rs`, D5c) | différent : deux moitiés, pose, casse, support, teintures, engrais, compost, touffes `patch_sunflower` et `forest_flowers` comme Minecraft ; le cœur de l'himawari regarde l'est, penché (G8) | — |
| `minecraft:pink_petals` | 1 à 4 pétales tournés, ajoutés au clic et à l'engrais, une teinture rose ; tapis des bosquets de cerisiers | Pétales de sakura `flowers::HANABIRA` (D5c) | identique : nombre et sens, ajout, engrais, casse, teinture, compost 30 %, touffes `flower_cherry` | — |
| `minecraft:wither_rose` `minecraft:torchflower` `minecraft:pitcher_plant` `minecraft:wildflowers` `minecraft:open_eyeblossom` `minecraft:closed_eyeblossom` `minecraft:spore_blossom` (×7) | autres fleurs (une teinture chacune) ; rose du wither : inflige le wither ; fleur-œil : s'ouvre la nuit | Kuro-higanbana, kagaribibana, gekka bijin éclos et fermé, utsubokazura, nobana, kusudama (`shared/src/flowers.rs`, D6f) | différent : sept sur sept ; teintures, compost, feu, pose (le kuro-higanbana aussi sur les sols de Yomi, le kusudama sous un appui), fanaison au contact du kuro-higanbana (joueurs seulement), gekka bijin qui s'ouvre la nuit et se ferme le jour en entraînant ses voisins, nobana comme les pétales, spores du kusudama ; touffes `wildflowers_birch_forest`, `pale_garden_flowers`, `flower_pale_garden` ; graines anciennes en D6g (sans renifleur), ni poison des abeilles, ni sons du gekka bijin | higanbana blanc (wither), fleur de lune « gekka bijin » (s'ouvre la nuit) |
| `minecraft:cactus` | 0,4 ; sur le sable ; blesse au contact (1 par coup) ; détruit les objets | Cactus saboten `CACTUS` | identique : pique joueurs et mobs au contact (un point par demi-seconde, `server/src/lib.rs`, `server/src/mobs.rs`), détruit les objets tombés dessus | saboten |
| `minecraft:cactus_flower` | fleur posée sur un cactus | Fleur de saboten `CACTUS_FLOWER` (`server/src/croissance.rs`) | identique : éclot au sommet d'un saboten (10 %, 25 % à trois de haut, quatre côtés libres), arrête sa pousse, se pose aussi sur un champ ou un appui en son milieu, teinture rose, compost 30 % ; un saboten des dunes sur quatre fleuri (D6f) | fleur de figuier de Barbarie |
| `minecraft:sugar_cane` | canne : pousse près de l'eau jusqu'à 3 ; donne papier et sucre | Satokibi `SATOKIBI` (`server/src/croissance.rs`) | identique : pousse au bord de l'eau jusqu'à 3, papier et sucre | roseau « yoshi » (papier washi) et canne à sucre d'Okinawa |
| `minecraft:vine` | lianes : s'étendent, se grimpent | Liane tsuta `TSUTA` (`shared/src/tsuta.rs`) | identique : cinq faces (pas le dessous), appui sur une face pleine ou sous une liane, pose dans l'ordre du regard, faces qui tombent, propagation de VineBlock (1 sur 4, cinq dans 9 × 3 × 9, coins, haut, bas), règle `spread_vines`, escalade, ciseaux seuls (× 2), 0,2 à la hache, feu (15, 100), compost 50 %, katagami yamagata ; décorateurs des kusu, kusu géants, hinoki des marais (25 %) et hirugi (12,5 %), 127 essais par chunk dans les jungles (D6f) ; différent : pas de teinte du biome | lierre du Japon « tsuta » |
| `minecraft:glow_lichen` | 0,2 ; lumière 7 ; se pose sur toute face ; cisailles pour le récolter | Lichen hotaru `HOTARU` (`shared/src/hotaru.rs`, D6f) | identique : une à six faces contre une face pleine, faces qui tombent, pose dans l'ordre du regard et ajout, lumière 7, engrais (MultifaceSpreader : même case, même plan, autour du coin), 0,2 à la hache, ciseaux seuls (une pièce par face, × 2), feu (15, 100), remplaçable, compost 50 % ; grottes (104–156 essais, 13 sous le sol, recherche à 20) (l'eau dans la case : écart transversal 1) | lichen « hotaru » |
| `minecraft:moss_block` `minecraft:moss_carpet` (×2) | mousse : 0,1 ; houe ; l'engrais la propage ; tapis de mousse | Mousse `MOSS`, tapis de mousse `MOSS_CARPET` (`server/src/croissance.rs`, D6f) | identique : 0,1 à la houe, feu (5, 100), poussoir qui la détruit, compost 65 % / 30 % ; engrais : la tache `moss_patch_bonemeal` (rayons 2–3, bords 75 %, sol remplaçable, végétation 60 %), 2 mousses → 3 tapis, tapis sur tout sauf l'air ; grottes moussues tapissées, végétation complète (satsuki, tapis, herbes, grandes herbes) | — |
| `minecraft:pale_moss_block` `minecraft:pale_moss_carpet` `minecraft:pale_hanging_moss` (×3) | mousse pâle du jardin pâle | Haigoke `HAIGOKE`, tapis `HAIGOKE_SHIKI` (et son haut `HAIGOKE_SHIKI_UE`), pendante `HAIGOKE_TARE` (`shared/src/haigoke.rs`, D6f) | identique : 0,1 à la houe, feu (5, 100), tache à l'engrais, tapis qui montent contre les murs et tapis du haut, pendante aux ciseaux, allongée à l'engrais ; au pied des yanagi du jardin pâle et sous leurs branches | haigoke, la mousse cendrée du jardin de yanagi |
| `minecraft:creaking_heart` | cœur d'arbre qui fait naître un « grinceur » la nuit | Cœur de kodama `KODAMA` (`shared/src/kodama.rs`, D6f) | identique pour le bloc : déraciné, endormi le jour, éveillé la nuit entre deux bûches de yanagi, hache 10 / 10, poussoir bloqué, 1 à 3 amas d'urushi (+ Fortune), soie, 20 à 24 d'expérience né dans l'arbre, recette, un yanagi sur dix du jardin pâle ; le kodama qu'il fait naître aussi (D10o) | cœur de « kodama », l'esprit des arbres |
| `minecraft:resin_clump` `minecraft:resin_block` `minecraft:*resin_brick*` (×7) | résine (déposée quand on frappe le grinceur), bloc, briques (la brique-objet est avec les matériaux) | Amas d'urushi `URUSHI_KAI`, bloc d'urushi `URUSHI`, briques d'urushi et leurs formes, briques sculptées (D6f, D7a) | identique : amas (faces comme le lichen, une pièce par face, 9 ↔ bloc), bloc (cassé d'un coup), briques et formes ; la résine des coups au kodama (D10o) | laque brute « urushi » et briques de laque |
| `minecraft:azalea` `minecraft:flowering_azalea` (×2) | buissons d'azalée (pousse d'arbre des grottes) | Satsuki `SATSUKI`, `SATSUKI_HANA` (D6f) | identique : pavé sur tiges, sols, engrais 45 % → arbre-satsuki (BendingTrunkPlacer, RandomSpreadFoliagePlacer, terre nebari), compost 65/85 %, végétation de la mousse (4 et 7 sur 96), arbre enraciné au-dessus des grottes moussues | satsuki |
| `minecraft:cave_vines` `minecraft:cave_vines_plant` (×2) | lianes des grottes ; baies lumineuses (lumière 14) | Liane hozuki `HOZUKI`, `HOZUKI_PLANT` (`server/src/croissance.rs`) | identique : bout qui pousse vers le bas (une fois sur dix, jusqu'à l'âge 25, mûr une fois sur neuf), bout et liane qui s'échangent, appui sous une face pleine ou une liane, lumière 14 mûre, cueillette au clic, engrais qui mûrit, ne rend que ses lanternes, s'escalade, feu (15, 60), l'eau l'emporte ; 188 essais par chunk dans les grottes moussues (colonnes de cave_vines) (D6f) | lianes à lanternes « hōzuki » |
| `minecraft:big_dripleaf` `minecraft:big_dripleaf_stem` `minecraft:small_dripleaf` (×3) | grande feuille qui bascule sous le poids | Akita-buki `AKITABUKI`, tige `AKITABUKI_E`, fuki `FUKI` (`shared/src/fuki.rs`, D6f) | identique : bascule 10/10/100 sous un corps, flèche, ki qui la redresse, appuis, pièces qui tombent ensemble, 0,1 (hache) et 0 (ciseaux seuls), engrais (+1 ; fuki → 2 à 5), compost 65/30 %, feu (60, 100), taches d'argile et mares des grottes moussues (l'eau dans la case : écart transversal 1) | pétasites « fuki » et « akita-buki » |
| `minecraft:hanging_roots` `minecraft:leaf_litter` `minecraft:firefly_bush` (×3) | racines pendantes, litière de feuilles, buisson à lucioles (lumière 2) | Buisson hotarubukuro `HOTARUBUKURO`, racines higene `HIGENE` (D6f) | identique : buisson à lucioles (lumière 2, engrais qui essaime, se rend lui-même, touffes au bord de l'eau et au marais, lucioles) ; racines higene (sous une face pleine, ciseaux, compost 30 %, feu) ; litière ochiba (une à quatre feuilles, empilement, sol plein, feu 60/100, compost 30 %, combustible 5 s, PlaceOnGroundDecorator) | litière de momiji « ochiba », « hotarubukuro » |
| `minecraft:brown_mushroom` `minecraft:red_mushroom` `minecraft:brown_mushroom_block` `minecraft:red_mushroom_block` `minecraft:mushroom_stem` (×5) | champignons (lumière 1 pour le brun), géants à l'engrais | Shiitake `SHIITAKE`, beni-tengu-take `BENITENGU`, chapeaux `ONI_SHIITAKE` `ONI_BENITENGU` et pied `KINOKO_E` (`shared/src/kinoko.rs`, D6f) | identique : ombre (< 13) sur un bloc plein, extension 1 sur 25 (cinq dans 9 × 3 × 9), lumière 1 pour le shiitake ; géants à l'engrais (40 %, sur la terre), formes, hauteurs, place et faces de Minecraft, bois sombres (2,5 % et 5 %) ; 0,2 à la hache, butin de -6 à 2, pied au Toucher de soie, compost 85 / 65 % ; touffes de surface (`brown/red_mushroom_normal`, `_taiga`, `_old_growth`, `_swamp` : 96 essais, 7 / 3, à couvert) | shiitake, beni-tengu-take géants |
| `minecraft:shelf_mushroom` | **26.3** : champignon en console sur un tronc | Saru-no-koshikake `blocks::SARU`, règles dans `shared/src/saru.rs` (D6g) | différent : petit ou grand, sur tout flanc plein, tombe sans appui, emporté par l'eau et le poussoir, engrais, rebond aux trois quarts et chute de moitié, kinoko-jiru, kaede de l'érablière ; manquent le colporteur et la soupe suspecte | « saru-no-koshikake » (polypore) |
| `minecraft:lily_pad` | 0 ; sur l'eau ; on marche dessus | Lotus `LOTUS` | identique | — |
| `minecraft:wheat` | culture (8 stades) et gerbe ; mûr : 1 gerbe + 1–4 graines | Riz `WHEAT`, gerbe `WHEAT_ITEM` | identique (D6g : 8 stades, engrais +2–5 ; mûr : 1 gerbe + 1–4 graines, Fortune +1 essai aux graines, `items::crop_drops`) | — |
| `minecraft:wheat_seeds` | se sèment ; compost 30 % | Grains de riz `SEEDS` | identique | — |
| `minecraft:carrots` `minecraft:carrot` (×2) | culture et carotte (3 / 3,6) ; mûre : 1–4 | Daikon `CARROT`, `CARROT_ITEM` | identique (D6g : 8 stades ; mûr : 2–5, Fortune +1 essai ; pas mûr : 1) | — |
| `minecraft:potatoes` `minecraft:potato` (×2) | culture et pomme de terre (1 / 0,6) ; 2–5 ; 2 % de pomme de terre empoisonnée | Soja `SOY`, `SOY_BEANS` (1 / 0,6) | identique (D6g : 8 stades ; mûr : 2–5, Fortune +1 essai ; 2 % de soja noirci en plus, sans Fortune) | — |
| `minecraft:poisonous_potato` | 2 / 1,2 ; 60 % de poison | Soja noirci `items::SOJA_NOIRCI` | identique (D6g : 2 / 1,2, Poison I 5 s six fois sur dix ; ni compost, ni semis) | — |
| `minecraft:baked_potato` | 5 / 6 | Edamame `EDAMAME` (soja cuit) | identique | — |
| `minecraft:beetroots` `minecraft:beetroot` `minecraft:beetroot_seeds` `minecraft:beetroot_soup` (×4) | betterave (1 / 1,2), graines, soupe (6 / 7,2) | Kabu `KABU`, `KABU_ITEM`, `KABU_SEEDS`, kabu-jiru `KABU_JIRU` | identique (D6g : 4 âges, pousse 2 fois sur 3, engrais +1 trois fois sur quatre ; mûr : 1 kabu + 1–4 graines ; teinture rouge ; soupe de six kabu ; champs de village, coffres des maisons ; sanglier et grue) | — |
| `minecraft:pumpkin` | 1,0 ; hache ; se sculpte aux cisailles (4 graines) | Kabocha `KABOCHA` | identique (D4f : 1,0, hache ; les cisailles la sculptent et projettent 4 graines devant, `server/src/golem.rs` ; D6g : quatre graines à l'établi, touffes de 96 un chunk sur 300) | — |
| `minecraft:pumpkin_stem` `minecraft:attached_pumpkin_stem` (×2) | tige (8 stades) qui fait naître la citrouille à côté | Tige de kabocha `STEM` | identique : 8 stades (B3), s'accroche à son fruit comme la tige de suika (D6g) | — |
| `minecraft:pumpkin_seeds` | 4 par citrouille aux cisailles | Graines de kabocha `KABOCHA_SEEDS` | identique : une kabocha → 4 graines à l'établi (`craft.rs`) ; Epicube en tire aussi une par tranche | — |
| `minecraft:melon` `minecraft:melon_stem` `minecraft:attached_melon_stem` (×3) | pastèque : 3–7 tranches à la casse ; tige à 8 stades | Suika `SUIKA`, tige `SUIKA_STEM` | identique (D6g : dureté 1, hache ; 3–7 tranches, Fortune +0 à son niveau, 9 au plus, entière au Toucher de soie ; tige à 8 stades qui s'accroche à son fruit et se redresse quand on le cueille ; touffes dans la bambouseraie) | — |
| `minecraft:melon_slice` | 2 / 1,2 | Tranche de suika `SUIKA_SLICE` | identique (D6g : 2 / 1,2, compost 50 %, neuf font la suika) | — |
| `minecraft:melon_seeds` | 1 tranche → 1 graine | Graines de suika `SUIKA_SEEDS` | identique (D6g : une tranche, une graine ; compost 30 %) | — |
| `minecraft:carved_pumpkin` `minecraft:jack_o_lantern` (×2) | citrouille sculptée (se porte, cache des enderman), lanterne (lumière 15) | Kabocha sculptée `CARVED_KABOCHA`, kabocha-chochin `KABOCHA_LANTERN` (D4f) | identique : posées face au joueur, 1,0, hache ; la chochin éclaire de 15 et se fabrique sur une torche ; la kabocha sculptée se porte sur la tête et cache du yūrei (D10n) | visage d'oni sculpté, chochin |
| `minecraft:sweet_berry_bush` `minecraft:sweet_berries` (×2) | buisson (4 stades) qu'on cueille sans l'arracher ; épines ; baie 2 / 0,4 | Buisson de kokemomo `KOKEMOMO`, baies `KOKEMOMO_MI` (D6g) ; le théier `TEA` reste à part | identique (D6g : âges 0–3, une fois sur cinq avec 9 de lumière au-dessus, engrais +1 ; cueilli à 2 ou 3 : 1–2 baies, une de plus à 3, retour à 1 ; cassé : 1–2 / 2–3 baies + Fortune ; épines : 1 point à qui y bouge (sauf l'abeille), pas à 0,8, chute à 0,75 ; baie 2 / 0,4, se plante sur la terre ou la terre labourée, compost 30 % ; brûle (60, 100) ; touffes de 96 en taïga, un chunk sur 12) ; le kitsune les cueille (D9o) | — |
| `minecraft:glow_berries` | 2 / 0,4 ; se plante au plafond | Fruit de hozuki `items::HOZUKI_MI` | identique : 2 / 0,4, se pose sous un plafond (liane au-dessus d'une liane), compost 30 % (D6f) | baie de « hōzuki » lumineuse |
| `minecraft:cocoa` `minecraft:cocoa_beans` (×2) | cabosse sur bois de jungle ; teinture brune, cookies | Cabosse de kakao `KAKAO`, fève `KAKAO_MAME` (`shared/src/kakao.rs`, D6f) | identique : contre le flanc d'un tronc de kusu (bille, bois, écorcés ou non), tournée vers lui, trois âges (une chance sur cinq par tic aléatoire, engrais +1), formes de 4 + 2 × âge sur 5 + 2 × âge, 1 fève (3 mûre), 0,2 à la hache, résistance 3, ne brûle pas, compost 65 %, teinture brune, biscuits ; kusu des jungles une fois sur cinq (CocoaDecorator : trois bûches du bas, un côté sur quatre, âge au hasard), jamais sur ceux d'une pousse | cacaoyer « kakao » |
| `minecraft:torchflower_crop` `minecraft:torchflower_seeds` `minecraft:pitcher_crop` `minecraft:pitcher_pod` (×4) | cultures anciennes du renifleur | Pousse de kagaribibana `KAGARI_NAE`, graines `KAGARI_TANE` ; pousse d'utsubokazura `UTSUBO_NAE`, cosse `UTSUBO_SAYA` (D6g) | identique : à la terre labourée (kagaribibana : âges 0–1, s'ouvre en fleur ; utsubokazura : âges 0–4, deux blocs dès l'âge 3), engrais +1, compost 30 %, la grue les mange ; le baku (le renifleur, D9l) déterre les graines | — |
| `minecraft:hay_block` | 9 blés ; 0,5 ; réduit de 80 % les dégâts de chute | Botte de wara `WARA` | identique : 9 gerbes de riz, 0,5, à la houe, brûle (60, 20), 80 % de la chute retenus, couchée comme un tronc selon la face visée (D6), nourrit les montures, compost 85 % | botte de paille de riz « wara-zuka » |

### 5. Eau, lave et océan

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:water` | source et écoulement (portée 7), seau | Eau `WATER` | identique (écoulement détaillé dans la note fluides) | — |
| `minecraft:lava` | source et écoulement (4 en surface, 8 dans le Nether), lumière 15, met le feu | Lave `LAVA` | identique : écoulement et pente de Minecraft (C1), lumière 15, allume ce qui brûle autour (C3, `server/src/feu.rs`) | — |
| `minecraft:bubble_column` | colonne de bulles (montante sur sable des âmes, descendante sur magma) | Colonne de bulles `awa` (D15e) : metas `UP`/`DOWN` d'une source d'eau, poussée, jet au sommet, souffle repris, bulles | différent : portent joueurs, créatures et objets (G8) ; ni barques, ni remous, ni son | — |
| `minecraft:kelp` `minecraft:kelp_plant` `minecraft:dried_kelp_block` (×3) | varech qui pousse ; bloc séché, combustible 200 s | Kombu `KOMBU` (dans l'eau, meta `KELP` + âge), bloc de nori `NORI_BLOCK` | identique | — |
| `minecraft:seagrass` `minecraft:tall_seagrass` `minecraft:sea_pickle` (×3) | herbes marines ; cornichons de mer (lumière 6 à 15 selon le nombre) | Amamo `AMAMO` (D9f), petit et grand, dans l'eau (meta `AMAMO_*`) ; ciseaux, poudre d'os ; umi-hotaru `umihotaru::UMIHOTARU` (D15e), une à quatre, dans l'eau ou à sec | identique | lucioles de mer « umi-hotaru » |
| `minecraft:dead_*coral*` (×20) | coraux morts (blocs, coraux, éventails) | Sango blanchis `sango` (D15a) : bloc, corail, éventail au sol ou au mur | identique | — |
| `minecraft:*coral_block` `minecraft:*coral_fan` `minecraft:*coral_wall_fan` `minecraft:*_coral` (×20) | 5 coraux vivants en 4 formes ; meurent hors de l'eau | Coraux sango `sango` (D15a) : kuda, momo, awa, hi, tsuno ; blanchissent hors de l'eau ; récifs des mers chaudes | identique | — |
| `minecraft:prismarine*` `minecraft:dark_prismarine*` (×10) | pierres du monument et dérivés (éclats et cristaux : avec les matériaux) | Pierres de Ryūgū `ishi::RYUGU`, `RYUGU_BRIQUES`, `RYUGU_SOMBRE` (D15b), demi-blocs, marches, muret | identique (sans l'animation de couleur de la prismarine) | — |
| `minecraft:sea_lantern` | 0,3 ; lumière 15 | Lanterne de Ryūgū `ryugu::TORO` (D15b) | identique | — |
| `minecraft:sponge` `minecraft:wet_sponge` (×2) | absorbe l'eau (rayon 7, 65 blocs) ; sèche au four | Kaimen `kaimen::KAIMEN`, kaimen gorgé d'eau `kaimen::NURE` (D15c) | identique (sans les gouttes qui tombent du kaimen gorgé d'eau) | — |
| `minecraft:conduit` | conduit : respiration et vision sous l'eau, attaque les monstres | Kanju `kanju::KANJU` (D15d) | identique (sans la cage qui tourne ni l'œil qui suit ; l'eau ne se voit pas dans sa case) | — |
| `minecraft:turtle_egg` `minecraft:sniffer_egg` `minecraft:frogspawn` `minecraft:dried_ghast` (×4) | œufs de tortue, de renifleur, frai ; ghast desséché (se réhydrate) | Œufs d'umigame `UMIGAME_TAMAGO` (D9f), frai de gama `GAMA_TAMAGO` (D9i), œuf de baku `BAKU_TAMAGO` (D9l) | différent : œufs d'umigame, frai de gama, œuf de baku ; pas de ghast desséché (ni d'ittan-momen à faire naître) | œufs de tortue de mer, frai de grenouille « kaeru », « kappa desséché » à réhydrater |

### 6. Maçonnerie

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:cobblestone` | 2/6 ; pioche ; cuit en pierre | Pierre de muraille `COBBLE` | identique | — |
| `minecraft:cobblestone_slab` | 2/6 | Demi-muraille `COBBLE_SLAB` | identique | — |
| `minecraft:cobblestone_stairs` | marches à coins | Marches de muraille `COBBLE_STAIRS` | identique : coins sortants et rentrants calculés sur les marches voisines (D6c, `blocks::stair_form`) | — |
| `minecraft:stone_slab` | demi-dalle de pierre : 2,0/6 | Dalle de pierre `STONE_SLAB` | identique : 2/6 (`props.rs`) | — |
| `minecraft:stone_stairs` | marches de pierre | Marches de sanctuaire `STONE_STAIRS` | identique : coins (D6c) | — |
| `minecraft:bricks` | 2/6 ; 4 briques cuites (argile) | Tuiles kawara `BRICK` | identique : quatre tuiles kawara cuites (boule d'argile au four, 0,3) (D7b) | — |
| `minecraft:brick_slab` | demi-bloc de briques : 2/6 | Demi-tuiles kawara `KAWARA_SLAB` | identique | — |
| `minecraft:brick_stairs` | marches de briques, à coins | Pente de toit kawara `KAWARA_STAIRS` | identique : coins (D6c) | — |
| `minecraft:*_wall` (×9) | murets de pierre, pierre moussue, briques, briques de pierre, grès, briques du Nether : poteaux reliés, hauts de 1,5 pour qui saute | Murets de toutes les familles de pierre (`ishi::wall_boxes`, D7a) | identique : 6 par recette, raccords aux murets, palissades, kido en travers et faces pleines, poteau absent en ligne droite, côtés hauts sous un dessous plein, poteau gardé par un muret, une torche, un panneau, une bannière, une dalle, un fil ou ce qui pose au milieu (D7c), 1,5 de haut ; murets de Yomi (D12h) et coupe à l'ishikiri-dai (D8c) | murets « ishigaki » de château |
| `minecraft:mossy_cobblestone*` `minecraft:*stone_brick*` `minecraft:smooth_stone` `minecraft:smooth_stone_slab` (×13) | pierre moussue, briques de pierre (moussues, fendues, sculptées), pierre lisse et dérivés | Muraille moussue, pierres d'ishigaki (moussues, fendues, sculptée), pierre lisse et leurs formes (D7a) | identique (recettes à la mousse ou à la liane, four, demi-blocs sculptés) | pierres de rempart « kirikomi-hagi », moussues |
| `minecraft:*sandstone*` (×18) | grès, sculpté, taillé, lisse, rouge, et dérivés | Sagan et akasagan, sculptés, taillés, lisses, et leurs formes (D7a) | identique : blocs, formes, duretés (0,8, demi-blocs 2), recettes, et le sagan sous le sable des plages (6) et du désert (30) (D7b), l'akasagan sous les badlands (E2) | grès des dunes de Tottori |
| `minecraft:quartz_*` `minecraft:*_quartz*` (×9) | quartz (bloc, pilier, briques, sculpté, lisse, dérivés) ; le minerai est déjà rangé | Sekiei, ses demi-blocs et marches, sekiei sculpté, pilier de sekiei, briques de sekiei, sekiei lisse et ses formes (`ishi::SEKIEI`…`SEKIEI_LISSE`, E8a) | identique : 0,8 (lisse 2,0/6,0), 4 éclats → bloc, pilier ×2 orientable, sculpté de deux demi-blocs, briques ×4, lisse au four, tailleuse | quartz blanc « sekiei » |
| `minecraft:nether_bricks` `minecraft:nether_brick_*` `minecraft:*_nether_brick*` (×9) | briques du Nether (rouges, fendues, sculptées) et barrière | `shared/src/ishi.rs` (`KURO`, `KURO_FENDU`, `KURO_SCULPTE`, `BENI`), `KURO_FENCE` | identique (D12h) : bloc, demi-bloc, marches, muret des kuro-renga et des beni-renga ; fendues au four, sculptées de deux demi-blocs ; palissade (4 blocs + 2 briques → 6) qui ne se relie qu'à ses pareilles ; 2/6 | **kuro-renga** (briques noires des forteresses de Yomi), **beni-renga** (rouges) |
| `minecraft:terracotta` | terre cuite : 1,25/4,2 | Terre cuite suyaki `SUYAKI` (D5f) | identique : argile cuite (0,35), 1,25/4,2, pioche ; badlands (E2) | — |
| `minecraft:petrified_oak_slab` | ancienne dalle de chêne (technique) | — | absent (technique) | — |

### 7. Couleurs

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:white_wool` | 0,8 ; 4 ficelles ; cisailles × 5 | Fourrure blanche `WOOL` | identique : 0,8, 4 ficelles, cisailles × 5 (items.rs) | — |
| `minecraft:*_wool` (×15) | 15 autres laines (teinture) | Fourrures de couleur `dyes::wool` (D5a, `shared/src/dyes.rs`) | identique : 0,8, cisailles × 5, teinture + fourrure d'une autre couleur (dye_*_wool), inflammables, son et note de la laine | soies teintes « kinu » : indigo, garance… |
| `minecraft:*_wool_stairs` `minecraft:*_wool_slab` (×32) | **26.3** : marches et demi-blocs de laine (16 × 2) | marches et demi-blocs de fourrure des seize couleurs (G7, `dyes::WOOL_STAIRS_FORM`, `WOOL_SLAB_FORM`) | identique : formes, recettes, teinture et combustible (5 et 2,5 s) | marches et demi-blocs de fourrure |
| `minecraft:white_carpet` | tapis : 0,1 ; 2 laines → 3 ; 1/16 de haut | Mōsen blanc `dyes::carpet` (D5e) ; le tatami `TATAMI` (6 gerbes → 2) est un bloc propre à Epicube | identique : 0,1, 2 fourrures → 3, natte d'un seizième, support, feu, eau, combustible | — |
| `minecraft:*_carpet` (×15) | 15 autres tapis | Mōsen de couleur `dyes::carpet` (D5e) | identique : teinture + mōsen d'une autre couleur (dye_*_carpet) | tapis de feutre « mōsen » des cérémonies |
| `minecraft:straw_bed` | **26.3** : lit de paille (0,2), sans couleur ; 3 bottes de foin → 4 ; ne fixe pas la réapparition, se défait quand on le quitte | Natte goza `GOZA` (D5g) | identique : 3 bottes de wara → 4, pile de 16, 0,2, deux cases, base de 4/16 et oreiller de 5/16, inflammable (30/60), compost 85 % ; passe la nuit sans fixer la réapparition ; se défait sans rien rendre dès qu'on la quitte, et à l'usage hors de la surface | — |
| `minecraft:red_bed` | lit : 2 blocs ; dort la nuit, fixe la réapparition ; explose ailleurs (5) ; rebond 0,75, chute ÷ 2 | Futon rouge `dyes::futon` (D5g) | identique : deux cases (pied visé, chevet devant soi), 0,2, défait par un poussoir, butin du chevet seul, moitié orpheline défaite avec son butin, rebond 0,75 (sauf accroupi) et chute ÷ 2, explosion 5 avec le feu hors de la surface (`server/src/sommeil.rs`, `server/src/lib.rs`) | — |
| `minecraft:*_bed` (×15) | 15 autres couleurs | Futons de couleur `dyes::futon` (D5g) ; le blanc est `BED` | identique : 3 fourrures de la couleur sur 3 planches ; une teinture reteint un futon d'une autre couleur (`dye_*_bed`) | — |
| `minecraft:*_dye` (×16) | 16 teintures (fleurs, encre, lapis, cacao, os…) | Teintures `dyes::dye` (D5a, objets 475 à 490) | différent : les 16 teintures, leurs mélanges, la fourrure, le tanuki et les colliers comme Minecraft ; os → blanche, lycoris → rouge, saboten au four → verte, fleurs (D5b, D5c), gunjō (D5d), kakao → brune, poche d'encre sumi → noire (D9a) ; mais le cuir ne se teint pas (`trade.rs` le dit) | teintures végétales « some » : indigo « ai », garance « akane », carthame « beni », gardénia « kuchinashi » |
| `minecraft:*_stained_glass` `minecraft:*_stained_glass_pane` (×32) | verre et vitres teints (16 + 16) | Parois et cloisons shoji teintes `dyes::glass`, `dyes::pane` (D5e) | différent : recettes, dureté, lumière, Toucher de soie, liaisons et couleur du faisceau du phare comme Minecraft ; mais du papier opaque à l'œil, pas un verre translucide | papier shoji teint « iro-washi » |
| `minecraft:*_glazed_terracotta` (×16) | terre cuite émaillée : motif orienté, inamovible au piston gluant | Carreaux d'Arita `dyes::glazed` (D5f) | différent : cuisson du raku (0,1), 1,4, pioche, tourné vers le joueur, poussé mais jamais tiré ni entraîné par un bloc collant, comme Minecraft ; quatre motifs (kiku, seigaiha, asanoha, karakusa) pour seize couleurs, les mêmes sur les six faces | — |
| `minecraft:*_terracotta` (×16) | 16 terres cuites teintes | Raku `dyes::terracotta` (D5f) | identique (8 suyaki autour d'une teinture → 8 ; 1,25/4,2 ; pioche ; couleurs moyennes de Minecraft) | — |
| `minecraft:*_concrete_powder` (×16) | poudre (tombe) qui durcit au contact de l'eau | Poudre de shikkui `dyes::powder` (D5f) | identique (teinture, 4 sables, 4 graviers sans forme → 8 ; 0,5 ; pelle ; tombe ; durcit dessus et sur les côtés, à la pose dans l'eau, et dans la première eau rencontrée en tombant) | — |
| `minecraft:*_concrete` `minecraft:*_concrete_stairs` `minecraft:*_concrete_slab` (×48) | béton 1,8/1,8 et (**26.3**) ses marches et demi-blocs | Shikkui `dyes::concrete`, `concrete_slab`, `concrete_stairs` (D5f) | identique : 1,8/1,8, pioche, 3 → 6 demi-blocs, 6 → 4 marches (avec coins), ishikiri-dai (D8c) | — |
| `minecraft:*_banner` (×32) | bannières et bannières murales (16 + 16), motifs | Bannières nobori `dyes::banner`, `dyes::wall_banner` (D5h, `shared/src/nobori.rs`, `server/src/banniere.rs`) | identique : 6 fourrures d'une couleur sur un bâton, pile de 16, 1 de dureté, hache, sans collision, inamovible au poussoir, 16 sens debout et 4 au mur, appui massif, pose qui suit les directions du regard ; 6 motifs au plus parmi 42, gardés par le bloc et rendus à la chute ; copie à l'établi, lavage au kama, combustible 300 ticks, note du bois | — |
| `minecraft:candle` `minecraft:*_candle` (×17) | bougies (1 à 4, lumière 3/6/9/12), 17 couleurs | Bougie rōsoku `ROSOKU` et bougies teintes `dyes::candle` (D5g) | identique : une corde sur un rayon de cire, teinte sans reteinte, 1 à 4 par case, 0,1, lumière 3 par bougie allumée, briquet, lanceur et tir enflammé, mouchée de la main vide ou au kazedama (l'eau dans la case : écart transversal 1) | — |
| `minecraft:candle_cake` `minecraft:*_candle_cake` (×17) | gâteau surmonté d'une bougie | Kagami-mochi à la bougie `kagami::KAGAMI_ROSOKU` (D16k, la bougie dans la meta) | identique : bougie piquée sur un mochi entier (17 sortes), briquet, hidama, flèche enflammée et lance-objets l'allument (3), la main vide sur la bougie ou le kamaitachi la mouche, une part mangée la fait tomber, cassé il ne rend que la bougie, balance 14 ; l'eau ne l'éteint pas | kagami-mochi à la bougie |
| `minecraft:shulker_box` `minecraft:*_shulker_box` (×17) | boîte qui garde son contenu une fois cassée (27 cases), 17 couleurs | Jūbako, la boîte laquée à couvercle, nue ou teinte (`jubako::START..END`, D13e) | différent : garde ses 27 cases une fois cassée, 17 couleurs ; mais le couvercle saute sans tourner, collision d'un bloc entier ouvert ou non, pas de pose par distributeur, pas d'infobulle du contenu | **jūbako**, la boîte laquée à couvercle, nue mauve nacré ou teinte (`jubako::START..END`) |
| `minecraft:*_bundle` `minecraft:bundle` (×17) | sac à 64 places de poids (1 + 16 couleurs) | kinchaku et ses seize teintes (G7, `shared/src/kinchaku.rs`, `server/src/kinchaku.rs`) | identique : 64 parts de poids, bourse dans la bourse, clics de fenêtre, vidage à la main, contenu répandu | bourse « kinchaku » |
| `minecraft:*_cushion` (×16) | **26.3** : coussin posable (pile de 16), 16 couleurs | zabuton des seize couleurs (G7, `shared/src/zabuton.rs`, `server/src/mobs/zabuton.rs`) | identique : 1 × 0,25, posé sur le dessus, on s'y assoit, cassé d'un coup ou par le feu, se décroche sans appui | coussin « zabuton » |
| `minecraft:*_harness` (×16) | harnais du ghast heureux (16 couleurs) | — | absent | harnais de nuage pour un « kumo » apprivoisé |

### 8. Yomi (équivalent du Nether)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:nether_portal` | voile du portail : incassable (−1) ; lumière 11 ; 4 s ; rapport 8 | Voile de torii `ABYSS_PORTAL` (fiche `voile_torii`) | identique : incassable (G8), tombe avec son cadre ; lumière 11, 4 s, rapport 8 | — |
| `minecraft:fire` | feu : se propage, brûle bois et laine, blesse, s'éteint sous la pluie ; lumière 15 | Feu `FIRE` (`server/src/feu.rs`, C3) | identique : âge 0 à 15, repasse toutes les 30 à 39 ticks, consume selon l'inflammabilité de la fiche, embrase jusqu'à 4 blocs au-dessus, sans fin sur la roche de Yomi, rayon de 128 blocs, 1 point et 8 s de brûlure, lumière 15 | flammes « kaji » |
| `minecraft:soul_fire` | feu bleu sur sable et terre des âmes ; lumière 10 ; blesse plus | Onibi `ONIBI` (feu des âmes) | identique : lumière 10, 2 points à qui y marche (`server/src/feu.rs`) | — |
| `minecraft:glowstone` | 0,3 ; lumière 15 ; 2–4 poudres (Fortune, max 4) | Bloc de braise `EMBER` | identique : 2 à 4 cristaux, la Fortune en ajoute sans dépasser 4 (G8) | — |
| `minecraft:shroomlight` | 1,0 ; lumière 15 ; sur les champignons géants | Chōchin-take `yomi::CHOCHIN` (E8a) | identique : 1,0 à la houe, lumière 15, posé sous les chapeaux des champignons géants, compost 65 % | lampion-champignon « chōchin-take » |
| `minecraft:nether_wart` `minecraft:nether_wart_block` `minecraft:warped_wart_block` (×3) | verrue (culture de Yomi, base des potions) ; blocs de verrue | Reishi `REISHI` (culture, D12) ; bloc de reishi `yomi::KOBU` et bloc de reishi asagi `yomi::KOBU_ASAGI` (E8a) | identique : 1,0 à la houe, neuf reishi → un bloc, chapeaux des champignons géants, compost 85 % | reishi (champignon de longévité) |
| `minecraft:crimson_fungus` `minecraft:warped_fungus` `minecraft:crimson_roots` `minecraft:warped_roots` `minecraft:nether_sprouts` `minecraft:weeping_vines*` `minecraft:twisting_vines*` (×9) | champignons qui font des arbres à l'engrais, racines, pousses, lianes pleureuses et tordues | Champignons kurenai et asagi, racines kurenai et asagi, pousses de Yomi, shidare-zuru et nejire-zuru (bout et corps) (`shared/src/yomi.rs`, `server/src/yomi.rs`, E8a) | identique : sols (mousses, terre des âmes, terre, terre labourée), champignon géant à l'engrais quatre fois sur dix sur sa mousse (HugeFungusFeature : tige, chapeau, chōchin-take, lianes sous le kurenai), lianes qui poussent (âge 25, 10 %), engrais (plusieurs blocs), bout et corps, appuis, butin 33 % (Fortune), ciseaux, Toucher de soie, escalade ; végétation du monde avec E8c | champignons « kurenai-take » et « asagi-take », lianes « shidare » et « nejire » |
| `minecraft:respawn_anchor` | ancre : réapparition à Yomi, 4 charges ; explose à la surface | Tōrō de rappel `tamashii::ANCHOR` (G4, `server/src/tamashii.rs`) | identique : 50/1 200, pioche de diamant ; un bloc de braise (la pierre lumineuse) par charge, quatre au plus ; lumière 0/3/7/11/15 et balance ⌊15·c/4⌋ ; chargé, il garde le point à Yomi et y ramène (une charge par retour, à côté de lui, les cases sûres d'abord) ; ailleurs, il explose (puissance 5, feu, sans dégâts aux blocs si de l'eau le touche) | tōrō de pierre chargé de braise |
| `minecraft:lodestone` | magnétite : aimante une boussole | Jishaku-ishi `hoiban::JISHAKU` (D14a, `shared/src/hoiban.rs`, `server/src/hoiban.rs`) | identique : 3,5, pioche, recette (pierre d'ishigaki sculptée × 8 et un lingot de fer), aimante un hōi-ban (un seul d'une pile), l'affole quand elle disparaît | pierre d'aimant « jishaku-ishi » |
| `minecraft:bone_block` | 2/2 ; pioche ; 9 poudres d'os | Bloc d'ossements `BONE_BLOCK` | identique : 2/2, pioche requise (`props.rs`), neuf os | — |

### 9. Zénith (équivalent de l'End)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:end_portal` | incassable ; lumière 15 ; s'ouvre quand les 12 cadres ont un œil | Porte de lune `ZENITH_PORTAL` | différent : dans la génération 2 (E7a), elle s'ouvre quand les douze daiza ont leur œil et ne se fabrique plus ; la génération 1 la fabrique encore à l'établi ; dureté 5 | — |
| `minecraft:end_portal_frame` | cadre du sanctuaire (incassable), reçoit un œil | Daiza du sanctuaire `jingu::DAIZA` (E7a) : incassable, lumière 1, tourné vers qui le pose, reçoit l'Œil de Ryūjin | identique : 13/16 de haut, l'œil posé dessus (G8) | — |
| `minecraft:end_gateway` | passage vers les îles extérieures, lumière 15 | Porte céleste `GATEWAY` blocks.rs:382 | identique : lumière 15 (fiche `porte_celeste`) | — |
| `minecraft:dragon_egg` | trophée ; se téléporte quand on le frappe | Tama du Ryūjin `RYU_TAMA` (`shared/src/blocks.rs`, saut `server/src/mobs/ryujin.rs`) | identique (D13c) : posée sur le pilier à la première victoire, saute à la frappe et au clic (1 000 essais, ±15/±7), tombe, détruite par un poussoir, lumière 1 | — |
| `minecraft:chorus_plant` `minecraft:chorus_flower` (×2) | plante qui pousse en arbre ; donne le fruit qui téléporte | Glycine céleste : tige `glycine::STEM` (l'ancien `WISTERIA`) et bouton `glycine::BUD` (D13p, `shared/src/glycine.rs`, `server/src/glycine.rs`) | différent : liens aux six voisines, tenue, effondrement, pousse du bouton, 0,4 à la hache, pêche une fois sur deux, flèche qui casse le bouton comme Minecraft ; mais un arbre au plus par chunk dans la génération | — |
| `minecraft:end_rod` | baguette : lumière 14, orientable | Shakujō céleste `shakujo::SHAKUJO` (D13l) | différent : pas de lueurs flottantes | — |

### 10. Signal (redstone)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:redstone_wire` | fil : force 0–15, −1 par bloc | Fil de reiseki `WIRE` | identique | — |
| `minecraft:redstone_torch` `minecraft:redstone_wall_torch` (×2) | inverseur ; lumière 7 ; au sol ou au mur | Lanterne hitodama `SIGTORCH` | identique (sol et mur, lumière 7) | — |
| `minecraft:repeater` | relais 1–4 ticks, verrouillable ; aucune lumière | Relais ofuda `REPEATER` | identique : aucune lumière (`props.rs`), 1–4 ticks, verrouillable | — |
| `minecraft:comparator` | compare, soustrait, lit les conteneurs ; aucune lumière | Balance onmyō `COMPARATOR` | identique : aucune lumière, compare, soustrait, lit les conteneurs | — |
| `minecraft:lever` | 0,5 ; levier | Levier de bambou `LEVER` | identique : 0,5 | — |
| `minecraft:stone_button` | 0,5 ; impulsion 20 ticks (1 s) | Sceau hanko `BUTTON` | identique : 0,5/0,5, 20 ticks (`props.rs`, `server/src/signal.rs`) | — |
| `minecraft:stone_pressure_plate` | plaque de pierre : joueurs et créatures seulement | Dalle de sanctuaire `STONE_PLATE` | identique : 0,5, ne sent que les êtres vivants | — |
| `minecraft:light_weighted_pressure_plate` `minecraft:heavy_weighted_pressure_plate` (×2) | plaques pondérées : signal selon le nombre d'entités | Plateaux de balance léger et lourd `LIGHT_PLATE`, `HEAVY_PLATE` | identique : un cran par entité, un cran par dix | — |
| `minecraft:piston` `minecraft:sticky_piston` `minecraft:piston_head` (×3) | poussoir (12 blocs), gluant ; tête 1,5 | Poussoirs karakuri `PISTON` `STICKY_PISTON` `PISTON_HEAD` | identique (recette gluante : un mochi, la boule de slime, sur le poussoir — D10h ; quasi-connectivité, C12) | — |
| `minecraft:moving_piston` | bloc technique du piston en mouvement (animation) | — | absent (technique) | — |
| `minecraft:observer` | 3/3 ; pioche requise ; impulsion au changement | Daruma guetteur `OBSERVER` | identique : 3/3, pioche requise (`props.rs`) | — |
| `minecraft:redstone_lamp` | 0,3 ; lumière 15 alimentée ; 4 poudres + 1 pierre lumineuse | Lanterne andon `LAMP` | identique : 4 poudres de reiseki + 1 bloc de braise (G8) ; 0,3, lumière 15 alimentée | — |
| `minecraft:tnt` | 0 ; amorce 80 ticks (4 s) ; devient une entité qui tombe ; puissance 4 ; en chaîne 10–30 ticks | Feux d'artifice `EXPLOSIVE` (`server/src/sim.rs`, `server/src/chute.rs`) | identique : explosion par rayons, puissance 4, réactions en chaîne (C4) ; amorcé, il devient une charge qui tombe et se laisse pousser, 80 ticks partout (G3) | — |
| `minecraft:daylight_detector` | 0,2 ; signal selon le soleil, inversable | Cadran solaire `SUNDIAL` | identique : 0,2, verre, sekiei et demi-blocs de bois (`craft.rs`), inversable | — |
| `minecraft:dropper` | 3,5 ; pioche requise ; éjecte un objet | Distributeur karakuri `DROPPER` | identique : 3,5, pioche requise, éjecte un objet | — |
| `minecraft:dispenser` | lance flèches, seaux, feux, œufs… selon l'objet | Lanceur karakuri `DISPENSER` (C15a, `server/src/lanceur.rs`) | identique : un geste selon l'objet (flèches, fioles, seaux, bougies allumées…), comme le distributeur de Minecraft (`Server::dispense`) | « Lanceur karakuri » à part |
| `minecraft:hopper` | 3/4,8 ; pioche requise ; 1 objet / 8 ticks | Trémie masu `HOPPER` | identique : 3/4,8, pioche requise, 1 objet / 8 ticks, 5 cases | — |
| `minecraft:crafter` | fabrique au signal | Artisan karakuri `ARTISAN` (C15b) | identique : fabrique au signal, cases condamnables | atelier automate « karakuri-shokunin » |
| `minecraft:note_block` | 0,8 ; 25 notes ; instrument selon le bloc dessous (16 instruments, et 4 trompettes sur le cuivre) | Tambour taiko `NOTE` | identique : 20 timbres selon le bloc dessous, dont les 4 rappa de l'akagane ; une tête posée dessus lui prête la voix de sa créature ; 8 planches et 1 poudre de reiseki (G8) | — |
| `minecraft:target` | 0,5 ; signal selon la précision | Cible de kyūdō `TARGET` | identique : 0,5 à la houe, signal selon la précision ; 4 poudres de reiseki autour d'une botte de paille (G8) | — |
| `minecraft:tripwire` `minecraft:tripwire_hook` (×2) | fil de détente et crochets | Corde et piquets de shimenawa `TRIPWIRE` `HOOK` | identique | — |
| `minecraft:sculk_sensor` `minecraft:calibrated_sculk_sensor` (×2) | capteur de vibrations (rayon 8), fréquence filtrée | Mimi-goke `sasayaki::MIMI` et mimi-goke accordé `sasayaki::MIMI_CHOSEI` (D13i) : 8 et 16 blocs, 30 et 10 ticks, force par la distance, fréquence à la balance, filtre par l'arrière | identique : l'accordé se fait de trois éclats de suishō sur un mimi-goke (D15h) | clochettes « fūrin » qui frémissent au bruit |
| `minecraft:slime_block` `minecraft:honey_block` (×2) | rebond, colle aux pistons ; miel : ralentit, colle | Bloc de mochi `MOCHI_BLOCK`, bloc de mizuame `MIZUAME_BLOCK` (C12) | identique : rebond, ralentissement, collent aux poussoirs (blocs collants, C12) | bloc de mochi rebondissant, bloc de mizuame collant |
| `minecraft:bell` | cloche : révèle les pillards, appelle les villageois | Bonshō `BONSHO` (D11c : `shared/src/bonsho.rs`) | identique : 5 de dureté et de résistance, au sol, au plafond, au mur ou entre deux murs (D16f), sonne au clic sur son flanc, sous une flèche et au signal, se balance dans le sens du coup, cache les villageois à 32 blocs, lieu de rassemblement, révèle les assaillants (D11k), au puits de chaque village, vendu 36 kobans ; un appui doit être plein | cloche de temple « bonshō » |

### 11. Rails et chariots

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:rail` | 0,7 ; 6 fers + bâton → 16 ; virages | Rail `RAIL` | identique : 0,7 | — |
| `minecraft:powered_rail` | 0,7 ; propulse | Rail de reiseki `POWERED_RAIL` | identique : 0,7, propulse | — |
| `minecraft:detector_rail` | 0,7 ; signal au passage | Rail guetteur `DETECTOR_RAIL` | identique : 0,7 (`props.rs`) ; six lingots de fer, une dalle de sanctuaire, une poudre de reiseki → 6 (D6d) | — |
| `minecraft:activator_rail` | 0,7 ; éjecte, amorce la TNT du wagonnet | Rail d'éveil `ACTIVATOR_RAIL` (C15c) | identique : 0,7 | rail à sceau « fūin » |
| `minecraft:minecart` | wagonnet (5 fers), pile de 1 | Chariot daihachi `CART` | identique | — |
| `minecraft:chest_minecart` `minecraft:furnace_minecart` `minecraft:tnt_minecart` `minecraft:hopper_minecart` (×4) | wagonnets à coffre, à moteur, explosif, à trémie | Chariots à tansu, à trémie, à feux d'artifice, à fourneau `CHEST_CART` `HOPPER_CART` `TNT_CART` `FURNACE_CART` (D3b) | identique | daihachi à tansu, à fourneau, à feux d'artifice, à trémie masu |

### 12. Lumière

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:torch` | torche : lumière 14, 0 ; charbon + bâton → 4 | Lanterne de papier `TORCH` | identique | — |
| `minecraft:wall_torch` | torche au mur | Lanterne de papier `TORCH`, posée contre un mur (G4) | identique : au mur, penchée, sa flamme décalée ; tombe sans son appui (`items::support_dir`) | — |
| `minecraft:soul_torch` `minecraft:soul_wall_torch` `minecraft:copper_torch` `minecraft:copper_wall_torch` (×4) | torche des âmes (10), torche de cuivre (14, flamme verte) | Bonbori d'akagane `COPPER_TORCH` (D4d) ; lanterne d'onibi `tamashii::TORCH` (G4) | identique : le bonbori (14, flamme verte, pépite/charbon/bâton → 4) et la lanterne d'onibi (10, flamme bleue, charbon/bâton/sable ou terre des âmes → 4), au sol ou au mur | lanterne d'onibi |
| `minecraft:lantern` `minecraft:soul_lantern` (×2) | lanterne (3,5 ; lumière 15 / 10), suspendue ou posée | Tsuri-doro `LANTERN` (D4d) ; tsuri-dōrō d'onibi `tamashii::TORO` (G4) | identique : 3,5, lumière 15 et 10, posé ou pendu selon le regard, appui central, cassé par le poussoir ; huit pépites autour de la lanterne | lanterne de pierre « tōrō » posée |
| `minecraft:campfire` | 2/2 ; lumière 15 ; cuit 4 aliments en 30 s sans combustible ; blesse ; fumée-signal ; donne 2 charbons de bois | Foyer irori `IRORI` (`server/src/farm.rs`, `server/src/tamashii.rs`) | identique : posé allumé (éteint dans l'eau), lumière 15 allumé, cuit 4 aliments en 30 s tant qu'il brûle (rien en créatif), 1 point à qui marche dessus sans mettre le feu, fumée-signal sur une botte de wara, éteint à la pelle ou à l'eau jetée (les aliments tombent), rallumé au briquet, au hidama ou d'une flèche enflammée, deux charbons (le charbon de bois est fondu dans le charbon, écart 9), lui-même au Toucher de soie ; enfume les ruches | — |
| `minecraft:soul_campfire` | feu de camp des âmes (10) | Irori d'onibi `tamashii::IRORI` (G4) | identique : comme l'irori, lumière 10, 2 points, braises bleues ; rend sa terre des âmes | irori d'onibi |
| `minecraft:ochre_froglight` `minecraft:verdant_froglight` `minecraft:pearlescent_froglight` (×3) | lumières de grenouille (15) | gama-tōrō ocre, vert et nacré (G7, `shared/src/tsuika.rs`) | identique : lumière 15, posés selon un axe, laissés par le gama qui avale un petit yōgan-nuppeppō selon sa robe | « lanternes de luciole » de trois couleurs |
| `minecraft:beacon` | balise : effets à 20–50 blocs sur pyramide de minerais | Phare tōrō `toro::TORO` (D13h) : pyramide, faisceau teint, cinq effets premiers et second pouvoir, paiement | identique : pyramide, faisceau teint, cinq effets et second pouvoir, paiement (le faisceau et la fenêtre ne se voient pas sur Roblox) | « Phare de sanctuaire » au sommet d'une pyramide d'or |

### 13. Utilitaires, stockage et postes de métier

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:crafting_table` | 2,5 ; grille 3 × 3 | Établi `CRAFT` | identique | — |
| `minecraft:furnace` | 3,5 ; pioche ; cuisson 10 s ; lumière 13 | Fourneau kamado `FURNACE` | identique : 10 s, lumière 13 allumé, tourné vers le joueur (D8b, shared/src/ro.rs) | — |
| `minecraft:smoker` | aliments deux fois plus vite | Gril shichirin `SMOKER` | identique : la cuisine seule, en 5 s, combustible brûlé deux fois plus vite, tourné vers le joueur (D8b) | — |
| `minecraft:blast_furnace` | minerais deux fois plus vite | Tatara `TATARA` (D8b, shared/src/ro.rs) | identique : 5 fer, four, 3 pierres lisses ; minerais, métaux bruts, débris et pièces de métal en 5 s, combustible deux fois plus vite, 3,5, pioche, lumière 13 ; poste de l'armurier | fourneau « tatara » |
| `minecraft:chest` | 2,5 ; 27 cases ; double si deux côte à côte | Coffre tansu `CHEST` (D8a, `shared/src/kura.rs`) | identique : 2,5, 27 cases, tourné vers le joueur ; deux côte à côte tournés pareil font un tansu double de 54 cases (pose, accroupi au flanc, séparation à la casse), bloqué sous un bloc plein ou un neko | — |
| `minecraft:trapped_chest` | coffre qui donne un signal à l'ouverture | Tansu à clochette `TRAPPED_CHEST` | identique : un cran par joueur qui le regarde, se double avec son pareil et compte les deux moitiés (D8a) | tansu à clochette |
| `minecraft:barrel` | tonneau 27 cases, s'ouvre même sous un bloc | Taru `TARU` (D8a) | identique : planches et deux demi-blocs, 2,5, hache, tourné vers six côtés, couvercle ouvert tant qu'on y regarde, trémie, lanceur, balance, combustible 15 s | tonneau de saké « taru » |
| `minecraft:ender_chest` | 22,5/600 ; contenu propre à chaque joueur, partout | Shinbitsu `shinbitsu::SHINBITSU` (D13k) : 27 cases par joueur, gardées dans sa sauvegarde | identique : 22,5/600, 27 cases par joueur, gardées dans sa sauvegarde ; 8 obsidiennes autour de l'œil de Ryūjin (G8) | « Coffre du kami » relié à chaque voyageur |
| `minecraft:composter` | niveaux 0–7, engrais au 8e | Bac à compost `COMPOSTER` | identique : chances de Minecraft (`items::compost_chance`), 7 demi-blocs de bois | — |
| `minecraft:enchanting_table` | 5/1 200 ; pioche requise ; lumière 7 ; livre + 2 diamants + 4 obsidiennes | Autel d'enchantement `ENCHANT_TABLE` | identique : 5 / 1 200, pioche, lumière 7, recette au livre et paiement en gunjō (D5d) | — |
| `minecraft:bookshelf` | 1,5 ; donne 3 livres ; 6 planches + 3 livres | Bibliothèque `BOOKSHELF` | identique (1,5, trois livres, six planches et trois livres) | — |
| `minecraft:chiseled_bookshelf` | étagère à 6 livres (visée, trémies, balance) | Shodana `SHODANA` (shared/src/shodana.rs, server/src/shodana.rs) | identique (D8e) : six cases visées, livres et makimono, trémies, balance sur la dernière case touchée, 1,5, hache, brûle | shodana |
| `minecraft:lectern` | pupitre (livre, signal) | Kendai `KENDAI` (shared/src/kendai.rs, server/src/kendai.rs) | identique (D8g) : livre posé, lu, page gardée, pris ; battement de deux ticks à chaque page, balance sur la page ; 2,5, hache ; dans Roblox, il se voit mais ne s'ouvre pas | kendai |
| `minecraft:anvil` | 5/1 200 ; tombe et blesse ; s'abîme (12 %) | Enclume `ANVIL` (chute : `server/src/chute.rs`) | identique : 5/1 200, pioche requise, tombe et blesse (C2), s'abîme une fois sur huit environ (12 %) | — |
| `minecraft:chipped_anvil` `minecraft:damaged_anvil` (×2) | enclume ébréchée, endommagée | Méta de l'enclume `ANVIL` (ébréchée, endommagée) | identique | enclumes fendues |
| `minecraft:stonecutter` | tailleur de pierre : 3,5, pioche, bas (9/16), tourné ; une case, recettes sans perte | Ishikiri-dai `ISHIKIRI` (D8c, shared/src/ishikiri.rs) | identique : fer sur trois pierres ; demi-blocs par deux, marches, murets et familles qui descendent (poli, briques, carreaux, sculpté, taillé), akagane coupé par quatre et huit ; choix gardé pour la même pierre ; ne blesse pas (comme Minecraft) ; pas de fenêtre sur Roblox | ishikiri-dai à la scie |
| `minecraft:smithing_table` | table de forge : 2,5, hache ; gabarit, pièce, ajout | Kajiba `KAJIBA` (D8d) | identique : 2 fer sur 4 planches, trois cases, amélioration au tamahagane, garnitures maki-e (D16m) ; pas d'aperçu sur le mannequin | forge « kajiba » |
| `minecraft:cartography_table` | cartographie | ezu-dai : `shared/src/ezu.rs` (`table`), fenêtre `WindowKind::Cartography` (D14c) | identique | ezu-dai |
| `minecraft:fletching_table` | poste de métier, sans fenêtre | Table du yumi-shi `YUMISHI` | identique (D8e) : deux silex sur quatre planches, 2,5, hache, brûle, sans fenêtre ; poste du yumi-shi | table du yumi-shi |
| `minecraft:grindstone` | meule : désenchante (sauf malédictions) en rendant de l'expérience, réunit deux objets (+5 %) ; 2/6, pioche | Meule toishi `TOISHI` (C8) | identique : recette, 2/6, pioche, désenchantement et réunion ; son modèle au sol, au mur ou au plafond (G8, `copper::grindstone_boxes`) | — |
| `minecraft:loom` | métier à tisser : pose un motif sur une bannière (bannière, teinture, motif d'objet facultatif) ; 2,5, hache | Métier hataori `LOOM` (D5h, `server/src/banniere.rs`) | identique : 2 cordes sur 2 planches, 2,5, hache, combustible 15 s, trois cases, motifs libres ou celui du pochoir ; poste du berger (`trade.rs`) | — |
| `minecraft:brewing_stand` `minecraft:cauldron` `minecraft:water_cauldron` `minecraft:lava_cauldron` `minecraft:powder_snow_cauldron` (×5) | alambic ; chaudron (eau, lave, neige, potion), lave les teintures | Alambic yakuen `YAKUEN` (C9, `shared/src/potion.rs`, `server/src/remedes.rs`), kama `KAMA` (eau, lave, neige poudreuse dans la méta, C13b) | identique : 0,5, lumière 1, trois fioles, combustible de cristal de braise ; kama 2/2 qui se remplit d'eau, de lave ou de konayuki, lave les teintures et les nobori | alambic de l'herboriste, chaudron « kama » |
| `minecraft:jukebox` | joue les disques ; signal selon le disque | Chikuonki `chikuonki::CHIKUONKI` (D16g : `shared/src/chikuonki.rs`, `server/src/chikuonki.rs`) | identique : 8 planches de toute essence et un diamant, 2 de dureté, 6 de résistance, hache ; la rekōdo posée joue (gardée en créatif), un clic la fait sauter par-dessus ; 15 tout autour pendant le morceau, la force du disque à la balance tant qu'il y est ; trémie et lance-objets y mettent une rekōdo s'il est vide, une trémie dessous la reprend ; « En écoute » à 64 blocs, une note par seconde ; casse, il la rend ; les mejiro et kesaran dansent près de lui (D16h) | gramophone de l'ère Meiji « chikuonki » |
| `minecraft:spawner` | 5/5 ; 15–43 XP ; fait apparaître des monstres autour | Stèle maudite `SPAWNER` | identique | — |
| `minecraft:trial_spawner` `minecraft:vault` `minecraft:heavy_core` (×3) | générateur et coffre des salles d'épreuves ; cœur lourd (masse) | Autel des épreuves `shiren::SHIREN`, coffre scellé `shiren::HOKO`, cœur de fer `shiren::KAKU` (E7d) : l'autel s'éveille à 14 blocs à la vue d'un joueur, 6 créatures (+2 par joueur), 3 à la fois (+0,5), une par seconde à 4 blocs ; vaincues, un lot par joueur (clé une fois sur deux, sinon vivres), 30 minutes de sommeil ; maudit au présage de l'épreuve (double pour celles qui ne s'arment pas, une de plus à la fois, ofuda toutes les 8 s, clé maudite 3 fois sur 10) ; le coffre scellé s'éveille à 3 blocs, s'ouvre à la clé une fois par joueur (128 retenus), 2 à 5 lots à une seconde ; le cœur de fer 10/1 200, se rend toujours | différent : les créatures de l'autel maudit ne sont pas armées | « salle des épreuves du dōjō », coffre scellé, cœur de fer du tetsubō |
| `minecraft:sculk` `minecraft:sculk_vein` `minecraft:sculk_catalyst` `minecraft:sculk_shrieker` (×4) | sculk qui se répand à la mort des créatures ; hurleur qui appelle le gardien | Sasayaki-goke `sasayaki::GOKE`, haha-goke `HAHA`, sakebi-goke `SAKEBI` (D13i) : avertissements, obscurité, appel de Kuraoni | identique : veines `goke::SUJI` et étalement à la mort par charges (D15h, `server/src/goke.rs`) ; charges non sauvegardées | « Encre des abysses » qui gagne les pierres ; gong qui réveille l'oni aveugle |
| `minecraft:bee_nest` `minecraft:beehive` `minecraft:honeycomb_block` (×3) | nid et ruche (miel, rayons), bloc de rayons | Nid de mitsubachi `BEE_NEST`, su-bako `BEEHIVE`, bloc de cire `WAX_BLOCK` (`server/src/mobs/abeilles.rs`) | identique : 0,3 et 0,6 de dureté, trois abeilles, cinq miels, ciseaux (trois rayons) ou tokkuri, fumée de l'irori ; depuis D6a le nid pend sous le feuillage des sakura, des hinoki et des shirakaba comme le pose `BeehiveDecorator` (monde : 5 % des sakura des bois et des hinoki de la plaine, 0,2 % en forêt ; pousse entourée de fleurs : 5 %) | — |
| `minecraft:scaffolding` | échafaudage : grimpe, se pose en porte-à-faux sur 6 | Ashiba `ashiba::ASHIBA` (D16b) | identique : recette, distance 0 à 6, plancher du bas, pose au bout de la colonne ou de la rangée, on tient dessus sauf accroupi, grimpable ; gorgé d'eau dans une source | échafaudage de bambou « ashiba » |
| `minecraft:ladder` | 0,4 ; hache ; 7 bâtons → 3 | Échelle de corde `ROPE_LADDER` blocks.rs:414 | identique : 7 bâtons → 3 (G8) ; dureté et usage | — |
| `minecraft:glass` | 0,3 ; ne rend rien ; sable cuit | Paroi shoji `GLASS` blocks.rs:271 | identique | — |
| `minecraft:glass_pane` | 0,3 ; 6 → 16 ; ne rend rien sans Toucher de soie | Cloison shoji `SHOJI` blocks.rs:412 | identique : ne rend rien sans Toucher de soie (D5e) | — |
| `minecraft:tinted_glass` | verre teinté : bloque la lumière | Kage-shōji `suisho::KAGE_SHOJI` (D15g) : opacité 15, transparent au regard, se récolte toujours, recette | identique | shōji au papier fumé « kage-shōji » |
| `minecraft:iron_bars` `minecraft:iron_chain` (×2) | barreaux, chaîne (5/6) | Koshi de fer `IRON_BARS` et kusari de fer `IRON_CHAIN` (D4d) : 5/6, pioche de bois ; le koshi se relie comme une cloison, la chaîne suit l'axe de la face visée | identique (l'eau dans la case : écart transversal 1) | — |
| `minecraft:cobweb` | 4,0 ; épée ou cisailles pour la ficelle ; ralentit × 0,25 | Toile de tsuchigumo `COBWEB` | identique : 4,0, épée ou ciseaux, une ficelle ; elle retient joueurs et créatures au quart du pas, la moitié sous Tissage, sauf les tsuchigumo (G8) | — |

### 14. Décoration et divers

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_skull` `minecraft:*_head` `minecraft:*_wall_skull` `minecraft:*_wall_head` (×14) | 7 têtes (squelette, wither, zombie, joueur, creeper, dragon, piglin), au sol et au mur ; se portent, réduisent la détection | crâne de gashadokuro `dokuro::GASHA` (D13f), crâne de samourai squelette, têtes d'oni, de joueur, de chōchin-obake, de Ryūjin, d'inoshishi-bito `dokuro::HONE`..`INOSHISHI` (D16c) | différent : les sept (sol en seize directions, mur, portées, vue des leurs divisée par deux, tombent du souffle d'une chōchin-obake chargée) ; rendu au sol arrondi au quart de tour ; voix sur le taiko (G8) ; ni distributeur, ni animation, tête de joueur sans peau | masques de nō et têtes de yōkai |
| `minecraft:decorated_pot` | jarre décorée de 4 tessons ; se brise | Jarre haniwa `haniwa::HANIWA` (D16j : `shared/src/haniwa.rs`, `server/src/haniwa.rs`) | identique : 4 tuiles ou tessons en croix, face vers qui la pose, 0 de dureté ; une pile d'un objet (clic, trémie, lance-objets, balance) ; éclate sous un outil ou une arme sans Toucher de soie et sous une flèche, entière sinon avec ses ornements ; ne tressaille pas ; on ne la trouve pas encore toute faite dans les ruines des pistes | jarre « haniwa » ornée |
| `minecraft:cake` | 7 parts de 2 / 0,4 | Kagami-mochi `kagami::KAGAMI` (D16k : `shared/src/kagami.rs`, `server/src/kagami.rs`) | identique : lait, kuromitsu, œuf, blé (seaux vides rendus), pile de 1, 0,5, sur un bloc massif, sept parts de 2 / 0,4 si l'on a faim (toujours en créatif), mangées de l'ouest, ne rend rien, balance 2 par part ; pas de miettes | gâteau de mochi « kagami-mochi » |

### 15. Blocs techniques et créatif

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:command_block` `minecraft:repeating_command_block` `minecraft:chain_command_block` (×3) | blocs de commande (créatif) | — | absent (technique, les modes Epicube ont leurs scripts) | — |
| `minecraft:structure_block` `minecraft:structure_void` `minecraft:jigsaw` `minecraft:test_block` `minecraft:test_instance_block` (×5) | outils de structures et de tests (créatif) | Hinagata, kūhaku, kumiki, kensa, shiken (`hinagata`, `kumiki`, `kensa`, D17c à D17e) | identique (créatif) | hinagata, kūhaku, kumiki, kensa, shiken |
| `minecraft:barrier` `minecraft:light` (×2) | bloc invisible et lumière invisible (créatif) | Kekkai `kekkai::KEKKAI`, akari `kekkai::AKARI` (D17a : `shared/src/kekkai.rs`, `server/src/kekkai.rs`) | identique (créatif) : -1 / 3 600 000,8, rien laissé ; kekkai plein et invisible, fixe au poussoir ; akari 0 à 15, traversé, un cran au clic droit en créatif | barrière « kekkai », lumière « akari » |

### 16. Bois et menuiserie

Minecraft a 10 essences d'arbres (chêne, épicéa, bouleau, jungle, acacia, chêne noir, chêne pâle, palétuvier, cerisier,
peuplier **nouveau en 26.3**), plus le bambou et 2 « tiges » du Nether. Epicube a les dix essences d'arbres (hinoki,
sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura, kaede : `woods.rs`, D6a à D6e), le bambou (D6f) et les deux
bois de Yomi, kurenai et asagi (E8a), chacun avec toute sa menuiserie : tronc, écorcé, bois, planches, demi-plancher,
marches, kakine, kido, fusuma, age-buta, plancher rossignol, sceau, kanban, ema, tana et barques ; le bois laqué
vermillon reste propre à Epicube.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:oak_log` | 2/2 ; hache ; 4 planches ; orientable sur 3 axes | Tronc de hinoki `LOG` (D6a) | identique : 2/2, hache, quatre planches, couché ou debout selon la face visée (l'axe dans la meta, `woods::AXIS_X`) | — |
| `minecraft:stripped_oak_log` `minecraft:stripped_spruce_log` `minecraft:stripped_birch_log` `minecraft:stripped_jungle_log` `minecraft:stripped_acacia_log` `minecraft:stripped_dark_oak_log` `minecraft:stripped_pale_oak_log` `minecraft:stripped_mangrove_log` `minecraft:stripped_cherry_log` `minecraft:stripped_poplar_log` (×10) | bûches écorcées : la hache, clic droit sur une bûche ; 2/2 ; l'axe gardé | Troncs écorcés des dix essences (`woods::stripped_log`, D6b) | identique : la hache écorce d'un clic droit (`Server::strip_log`, le `block_transformer` de la hache), l'axe est gardé, la hache s'use d'un point, rien avec un bouclier levé ; 2/2, hache ; quatre planches, charbon de bois, 15 s au four | — |
| `minecraft:stripped_oak_wood` `minecraft:stripped_spruce_wood` `minecraft:stripped_birch_wood` `minecraft:stripped_jungle_wood` `minecraft:stripped_acacia_wood` `minecraft:stripped_dark_oak_wood` `minecraft:stripped_pale_oak_wood` `minecraft:stripped_mangrove_wood` `minecraft:stripped_cherry_wood` `minecraft:stripped_poplar_wood` (×10) | bois écorcés : la hache sur un bois, ou 4 bûches écorcées → 3 | Bois écorcés des dix essences (`woods::stripped_wood`, D6b) | identique : les deux voies, le bois nu sur six faces | — |
| `minecraft:stripped_crimson_stem` `minecraft:stripped_warped_stem` `minecraft:stripped_crimson_hyphae` `minecraft:stripped_warped_hyphae` `minecraft:stripped_bamboo_block` (×5) | tiges et hyphes écorcées de Yomi, bloc de bambou écorcé | Botte de bambou écorcée (D6f) ; tiges et hyphes écorcées kurenai et asagi (`woods::KURENAI`, `woods::ASAGI`, E8a) | identique : la hache écorce, trois axes, ininflammables | tige pelée de kurenai ou d'asagi ; botte de bambou fendu |
| `minecraft:oak_wood` `minecraft:spruce_wood` `minecraft:birch_wood` `minecraft:jungle_wood` `minecraft:acacia_wood` `minecraft:dark_oak_wood` `minecraft:pale_oak_wood` `minecraft:mangrove_wood` `minecraft:cherry_wood` `minecraft:poplar_wood` (×10) | bois à 6 faces d'écorce : 4 bûches en carré → 3 ; 2/2 | Bois des dix essences (`woods::wood`, D6b) | identique : quatre troncs en carré → 3, l'écorce sur six faces, orientable, 2/2, hache ; il retient le feuillage comme un tronc (`#logs`) | — |
| `minecraft:crimson_hyphae` `minecraft:warped_hyphae` (×2) | hyphes de Yomi (6 faces d'écorce) | Hyphes de kurenai et d'asagi (E8a) | identique : quatre tiges → trois, six faces d'écorce, ininflammables | hyphes de kurenai, d'asagi |
| `minecraft:spruce_log` `minecraft:birch_log` `minecraft:jungle_log` `minecraft:acacia_log` `minecraft:dark_oak_log` `minecraft:pale_oak_log` `minecraft:mangrove_log` `minecraft:cherry_log` `minecraft:poplar_log` (×9) | 9 autres bûches | Troncs de sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura et kaede (`woods.rs`, D6a) | identique : 2/2, hache, trois axes, quatre planches de leur essence, charbon de bois au four, 15 s de combustible | — |
| `minecraft:crimson_stem` `minecraft:warped_stem` `minecraft:bamboo_block` (×3) | 2 tiges de Yomi, bloc de bambou | Botte de bambou (D6f) ; tiges de kurenai et d'asagi (`woods::log(KURENAI)`, E8a) | identique : 2/2, hache, trois axes, quatre planches, ininflammables, pas de charbon de bois | tige de kurenai, d'asagi ; botte de bambou |
| `minecraft:mangrove_roots` `minecraft:muddy_mangrove_roots` (×2) | racines de palétuvier | Racines de hirugi `HIRUGI_NE`, racines boueuses `DORO_NE` (D6) | identique : dureté, outil, feu, combustible, compost, recette, couchées comme une bûche, racines de l'arbre (MangroveRootPlacer) (l'eau dans la case : écart transversal 1) | racines du hirugi, le palétuvier d'Iriomote |
| `minecraft:oak_planks` | 2/3 ; combustible 15 s | Planches de hinoki `PLANKS` | identique (quatre par tronc de hinoki, sous ses quatre formes : la famille `LOGS_OF` de craft.rs, le `#oak_logs` de Minecraft ; les recettes de planches acceptent toutes les essences, `ANY_PLANKS`) | — |
| `minecraft:spruce_planks` `minecraft:birch_planks` `minecraft:jungle_planks` `minecraft:acacia_planks` `minecraft:dark_oak_planks` `minecraft:pale_oak_planks` `minecraft:mangrove_planks` `minecraft:cherry_planks` `minecraft:poplar_planks` (×9) | 9 autres planches | Planches de sugi, shirakaba, kusu, matsu, keyaki, yanagi, hirugi, sakura et kaede (`woods.rs`, D6a) | identique : 2/3, hache, 15 s de combustible, quatre par tronc ; elles se mêlent dans les recettes | — |
| `minecraft:bamboo_planks` `minecraft:crimson_planks` `minecraft:warped_planks` `minecraft:bamboo_mosaic` (×4) | planches de bambou et des 2 tiges, mosaïque de bambou | Planches de bambou, mosaïque (D6f) ; planches de kurenai et d'asagi et toute leur menuiserie (demi-planchers, marches, kakine, kido, porte, age-buta, plancher rossignol, sceau, kanban, ema, tana ; E8a) | identique : planches ininflammables, qui ne brûlent pas au four | planches pourpres et sarcelle |
| `minecraft:oak_slab` | 3 → 6 ; haut, bas, double | Demi-plancher `PLANK_SLAB` | identique | — |
| `minecraft:oak_stairs` | 6 → 4 ; coins intérieurs et extérieurs | Marches de hinoki `PLANK_STAIRS` blocks.rs:402 | identique : 6 → 4, coins sortants et rentrants (D6c, `blocks::stair_form`, la règle de `StairBlock.getStairsShape`) | — |
| `minecraft:*_slab` `minecraft:*_stairs` (×26) | demi-blocs et marches des 12 autres bois | Demi-plancher et marches des neuf autres essences, du bambou, de sa mosaïque, du kurenai et de l'asagi (`woods::slab`, `woods::stairs`) | identique : 2/3, hache, 3 → 6 et 6 → 4, feu 5/20 (pas pour ceux de Yomi), combustible 7,5 s et 15 s, coins | (avec chaque essence) |
| `minecraft:bamboo_fence` | barrière 2/3 ; 1,5 de haut | Palissade de bambou `PALISADE` | identique : 2/3, un bloc et demi pour les corps, se relie aux kakine ; deux planches de bambou et un bâton → 3 | — |
| `minecraft:*_fence` (×12) | 12 autres barrières de bois | Kakine des neuf autres essences, du kurenai et de l'asagi (`woods::fence`) | identique : 2/3, hache, 4 planches et 2 bâtons → 3, un bloc et demi, poteau et deux traverses, reliés entre barrières de bois, au kido et aux côtés pleins, nœud de tsuna ; ceux de Yomi ne brûlent pas | barrières « kakine » |
| `minecraft:*_fence_gate` (×13) | portillons (s'ouvrent, au signal aussi) | Kido de chaque essence, du bambou, du kurenai et de l'asagi (`woods::gate`, `Server::toggle_gate`) | différent : 2/3, hache, 4 bâtons et 2 planches → 1, ouverture à la main et au ki comme Minecraft ; abaissé de 3/16 entre murets (G8) ; pas d'ouverture à la bourrasque | portillon « kido » |
| `minecraft:iron_door` `minecraft:iron_trapdoor` (×2) | porte et trappe de fer : seulement au signal | Porte de kura `IRON_DOOR` (plaques rivetées, judas) et trappe de kura `IRON_TRAPDOOR` (D4e) | identique (5/5 ; la porte se ramasse à la main, la trappe veut une pioche) | — |
| `minecraft:oak_door` | 3/3 ; 2 blocs de haut, 3/16 d'épaisseur ; 6 planches → 3 | Porte fusuma `DOOR` (paysage à l'encre, hikite), `server/src/portes.rs` (D4e) | identique (deux moitiés, charnière de getHinge, panneau qui tourne, ki par l'une ou l'autre moitié, appui plein, butin de la moitié basse) | — |
| `minecraft:*_door` (×12) | 12 autres portes de bois | Fusuma des neuf autres essences, du bambou, du kurenai et de l'asagi (`woods::door`) | identique : 3/3, hache, six planches → 3, mêmes règles que la fusuma de hinoki, combustible 10 s (un même paysage à l'encre, seul le cadre change) | portes coulissantes « shōji-do », « amado » |
| `minecraft:oak_trapdoor` | 3/3 ; 6 planches → 2 ; haut ou bas, s'ouvre à la main et au signal | Age-buta `TRAPDOOR` (D4e) | identique | — |
| `minecraft:*_trapdoor` (×12) | 12 autres trappes de bois | Age-buta des neuf autres essences, du bambou, du kurenai et de l'asagi (`woods::trapdoor`) | identique : 3/3, hache, six planches → 2, main et ki, combustible 15 s | (avec chaque essence) |
| `minecraft:oak_pressure_plate` | plaque de bois 0,5 : toute entité | Plancher rossignol de hinoki `PLATE` | identique : 0,5, deux planches de hinoki → 1, tout ce qui le touche l'enfonce | — |
| `minecraft:*_pressure_plate` (×12) | 12 autres plaques de bois | Plancher rossignol des neuf autres essences, du bambou, du kurenai et de l'asagi (`woods::plate`) | identique : 0,5, hache, deux planches → 1, toute entité, combustible 15 s | (avec chaque essence) |
| `minecraft:*_button` (×13) | boutons de bois (impulsion 30 ticks, flèches) | Sceau de bois des dix essences, du bambou, du kurenai et de l'asagi (`woods::button` ; celui de hinoki est l'ancien sceau de kiri) | identique : 0,5, hache, une planche → 1, 30 ticks, la flèche l'enfonce, sol, mur ou plafond, combustible 5 s | sceau de bois « ki-in » |
| `minecraft:*_sign` (×52) | panneaux, muraux, suspendus (13 essences × 4) : texte, teinture, cire | Kanban et ema des dix essences, du bambou, du kurenai et de l'asagi (`woods::SIGN`, `WALL_SIGN`, `EMA`, `WALL_EMA`), règles dans `shared/src/kanban.rs` (D6e, E8a) | identique : cinquante-deux blocs ; quatre lignes par face, seize sens, pose droite, en biais ou à potence, teinture, lueur, cire, un écrivain à la fois | viendront avec ces bois |
| `minecraft:*_shelf` (×13) | étagères (13 essences) : 3 objets exposés, échange avec la barre d'action | Tana des dix essences, du bambou, du kurenai et de l'asagi (`woods::SHELF`), règles dans `shared/src/tana.rs` et `server/src/tana.rs` | identique : treize blocs ; 2 et 3, hache, immobile, 15 s au four, six troncs écorcés → 6 ; échange d'une place, rangées liées de trois et échange avec la barre, balance par le dos, trémies (l'eau dans la case : écart transversal 1) | viendront avec ces bois |

---

## Objets

### 17. Matériaux

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:stick` | 2 planches → 4 ; 2 bambous → 1 ; combustible 5 s | Bâton `STICK` | identique | — |
| `minecraft:coal` | combustible 80 s | Charbon `COAL` | identique | — |
| `minecraft:charcoal` | charbon de bois (bûche cuite), même rôle | même objet `COAL` (bûche cuite) | identique : charbon de bois sumi à part (G8, `items::CHARCOAL`), d'un tronc cuit, combustible de 80 s, vaut le charbon dans les recettes `#coals` | — |
| `minecraft:iron_ingot` `minecraft:gold_ingot` `minecraft:diamond` (×3) | lingots et gemme | `IRON_INGOT` `GOLD_INGOT` `DIAMOND` | identique | — |
| `minecraft:raw_iron` `minecraft:raw_gold` `minecraft:raw_copper` (×3) | minerais bruts (Fortune), à cuire | Fer, or et akagane bruts (D4a) | identique (le tatara les fond en 5 s, D8b) | — |
| `minecraft:iron_nugget` `minecraft:gold_nugget` `minecraft:copper_nugget` (×3) | pépites (9 → 1 lingot) ; outils fondus au four | Pépites de fer, d'or et d'akagane (D4a) | identique (outils et armures de métal fondus en pépites) | — |
| `minecraft:copper_ingot` | lingot de cuivre | Lingot d'akagane (D4a) | identique | — |
| `minecraft:redstone` | poudre : fil, recettes | Poudre de reiseki `VOLT_DUST` | identique (se pose en fil) | — |
| `minecraft:emerald` | monnaie des villageois | Koban `KOBAN` | identique : le maizōkin des montagnes le donne (E4) | — |
| `minecraft:lapis_lazuli` | coût des enchantements, teinture bleue | Gunjō `items::GUNJO` (D5d) | identique : paie l'autel, teinture bleue, bloc, four, coffres, vendu par le prêtre (`trade.rs`), garniture maki-e | pigment « gunjō » |
| `minecraft:quartz` | comparateur, observateur, capteur de jour ; bloc de quartz ; diorite et granite | Éclat de sekiei `yomi::SEKIEI` (E8a) | identique : comparateur, observateur, capteur de jour, bloc, senryoku-gan, mikage-ishi | éclat de sekiei |
| `minecraft:glowstone_dust` | 4 → bloc ; potions | Cristal de braise `EMBER_CRYSTAL` | différent : tient aussi le rôle de la poudre de blaze (combustible de l'alambic, `potion::FUEL`) : fusion | — |
| `minecraft:blaze_rod` | 120 s de combustible ; alambic ; œil de l'Ender | même cristal de braise (lâché par le wanyūdō, 0-1 tué par un joueur : `server/src/mobs/wanyudo.rs`, D12d) | différent : fusionné, n'est pas un combustible | — |
| `minecraft:amethyst_shard` | longue-vue, verre teinté, cloche ; garnitures | Éclat de suishō `SUISHO` (D14a) | identique : tōmegane, bloc de suishō, kage-shōji, mimi-goke accordé, garnitures maki-e (D16m) | éclat de cristal « suishō » |
| `minecraft:netherite_scrap` | fragment (ancien débris cuit) | Éclat de tamahagane `TAMA_SHARD` | identique | — |
| `minecraft:netherite_ingot` | 4 fragments + 4 lingots d'or | Lingot de tamahagane `TAMAHAGANE` | identique (sans forme depuis D8d) | — |
| `minecraft:flint` | silex | Silex `FLINT` | identique | — |
| `minecraft:string` `minecraft:feather` `minecraft:leather` `minecraft:bone` (×4) | ficelle, plume, cuir, os | `STRING` `FEATHER` `LEATHER` `BONE` | identique | — |
| `minecraft:bone_meal` | engrais : cultures (+2 à 5 stades sur 8), pousses 45 %, herbe et fleurs | Engrais `FERTILIZER` (`server/src/farm.rs`) | identique pour cultures et pousses (`server/src/farm.rs`) ; sur l'herbe, 128 marches, herbes, et une fois sur huit la fleur du biome (D5b), les pétales sous les cerisiers ; sur une grande fleur, une de plus ; sur des pétales, une poignée (D5c) | — |
| `minecraft:gunpowder` | poudre à canon : TNT, feux | Poudre de lanterne `SPORE` | identique | — |
| `minecraft:ender_pearl` | se lance : téléporte (5 dégâts) ; œil de l'Ender | Perle d'esprit `PEARL` | identique : se lance, téléporte (5 dégâts), fait naître la tama-mushi une fois sur vingt (D13a), fait l'œil de Ryūjin (E7a) | — |
| `minecraft:ender_eye` | se lance vers le sanctuaire, ouvre le portail | Œil de Ryūjin `jingu::RYUJIN_ME` (E7a) : perle + cristal de braise ; lancé, il file vers le Chika-jingū le plus proche et retombe quatre fois sur cinq ; dans un daiza, il ouvre la porte de lune | identique | — |
| `minecraft:slime_ball` | piston gluant, laisse, cream | Mochi `MOCHI` (riz cuit ×2 ; neuf font le bloc de mochi) | identique : poussoir collant, tsuna, crème de braise | boule de mochi |
| `minecraft:writable_book` `minecraft:written_book` (×2) | livre et plume (écrit, 100 pages de 1024 lettres), signé (titre de 32 lettres, auteur, génération), copie à l'établi | Cahier et fude `WRITABLE_BOOK`, soshi `WRITTEN_BOOK` (shared/src/soshi.rs, server/src/soshi.rs, client/src/livre.rs) | identique (D8f) : livre + encre + plume, 100 pages de 14 lignes et 1 024 lettres, titre de 1 à 32 lettres, auteur, quatre générations, copie sur des cahiers ; pas d'écran du livre dans Roblox | cahier et fude, soshi |
| `minecraft:paper` `minecraft:book` `minecraft:enchanted_book` (×3) | papier (canne), livre (trois papiers et un cuir), livre enchanté (porte un enchantement) | Papier washi `WASHI`, livre `BOOK`, makimono `MAKIMONO` (`items.rs`, C8) | identique : washi de satokibi, livre sans forme (D8e), makimono à l'enclume et chez le shoshi | papier washi, rouleau « makimono » |
| `minecraft:knowledge_book` | livre de recettes (créatif) | — | absent (créatif) | — |
| `minecraft:sugar` `minecraft:clay_ball` `minecraft:brick` `minecraft:nether_brick` `minecraft:resin_brick` `minecraft:honeycomb` `minecraft:ink_sac` `minecraft:glow_ink_sac` (×8) | sucre, argile, briques, rayon (cire), encres | Kuromitsu `KUROMITSU` (C9), boule d'argile `NENDO_BALL` (D5f), tuile kawara `KAWARA_HEN` (D7b), kuro-renga `KURO_HEN` (D12h), brique d'urushi `URUSHI_RENGA` (D6f), rayon `MITSURO` (C14c), poche d'encre sumi `INK_SAC` et encre de hotaru-ika `GLOW_INK` (D6e) | identique : le kuromitsu est le sucre (alambic, tarte, kagami-mochi), la boule d'argile (quatre par bloc), les briques au four, le rayon cire l'akagane et les panneaux, les encres teignent, font luire et éteignent le texte (l'ika et la hotaru-ika les laissent, D9a) | sucre noir « kuromitsu », tuile crue, cire « rō », encre de seiche « sumi » |
| `minecraft:ghast_tear` `minecraft:magma_cream` `minecraft:blaze_powder` `minecraft:fermented_spider_eye` `minecraft:spider_eye` `minecraft:phantom_membrane` `minecraft:rabbit_foot` `minecraft:glistering_melon_slice` (×8) | ingrédients de potions (œil d'araignée : 2 / 3,2, poison) | Larme d'ōkubi `YUREI_TEAR`, crème de braise `EMBER_CREAM`, cristal de braise (poudre de blaze), œil de tsuchigumo `SPIDER_EYE` et œil fermenté `FERMENTED_EYE`, voile de makura-gaeshi `YUREI_VEIL`, patte d'usagi `USAGI_FOOT`, kabocha dorée `GOLDEN_KABOCHA` (C9) | différent : les huit rôles à l'alambic comme Minecraft ; mais la poudre de blaze est le cristal de braise, et l'œil de tsuchigumo se mange (2 / 3,2, poison, G7) | larme d'ōkubi (`YUREI_TEAR`, que laisse l'ōkubi depuis D12b), crème de braise (`EMBER_CREAM`, que laisse le yōgan-nuppeppō depuis D12c), œil de tsuchigumo, voile de « kasa-obake », patte d'usagi `USAGI_FOOT` (que laisse l'usagi depuis D9d) |
| `minecraft:rabbit_hide` | peau ; quatre font un cuir ; cadeau du chat | Peau d'usagi `USAGI_HIDE` (D9d) | identique | — |
| `minecraft:turtle_scute` `minecraft:armadillo_scute` `minecraft:nautilus_shell` `minecraft:heart_of_the_sea` `minecraft:prismarine_shard` `minecraft:prismarine_crystals` `minecraft:shulker_shell` `minecraft:echo_shard` `minecraft:breeze_rod` `minecraft:nether_star` `minecraft:dragon_breath` `minecraft:popped_chorus_fruit` (×12) | écailles, coquilles, cœur de la mer, éclats et cristaux de prismarine, éclat d'écho, bâton de brise, étoile du Nether, souffle de dragon, fruit éclaté | Écaille d'umigame `UMIGAME_UROKO` (D9f), de senzankō `SENZANKO_UROKO` (D9m), coquille d'ōmugai `OMUGAI_KARA` (D9t), umi-no-kokoro `UMI_KOKORO` (D15d), éclat et perle de Ryūgū `RYUGU_KAKERA` `RYUGU_TAMA` (D10s), coquille de sazae `SAZAE_GARA` (D13d), éclat de hibiki `HIBIKI` (D14a), manche de kama `KAMA_E` (D10p), étoile d'Orochi `OROCHI_HOSHI` (D13g), souffle de Ryūjin `RYUJIN_BREATH` (C9), pêche grillée `YAKI_MOMO` (D13l) | identique : mêmes sources (créatures, trésors, cités de Kurayami) et mêmes usages (carapace, armure d'okami, kanju, coffres de jūbako, boussole des âmes, kazedama, phare, fioles persistantes, jade lilas) | — |

### 18. Outils

Chiffres Minecraft (`ToolMaterial.java`) : durabilité bois 59, pierre 131, cuivre 190, fer 250, diamant 1 561, or 32,
netherite 2 031 ; vitesse 2 / 4 / 5 / 6 / 8 / 12 / 9. Epicube : `items::max_dur` et `items::tool_speed`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:wooden_pickaxe` `minecraft:wooden_axe` `minecraft:wooden_shovel` `minecraft:wooden_hoe` (×4) | outils de bois : 59 usages, vitesse 2 ; dégâts 2 / 7 / 2,5 / 1 ; cadence 1,2 / 0,8 / 1,0 / 1,0 | outils de bois `tool_id(k, 0)` ; recettes `craft.rs` | identique : 59 usages (`items::max_dur`), vitesse 2, dégâts et cadences de Minecraft | — |
| `minecraft:stone_pickaxe` `minecraft:stone_axe` `minecraft:stone_shovel` `minecraft:stone_hoe` (×4) | 131 usages, vitesse 4 ; hache 9 / 0,8 ; houe cadence 2 | outils de pierre | identique : 131 usages | — |
| `minecraft:iron_pickaxe` `minecraft:iron_axe` `minecraft:iron_shovel` `minecraft:iron_hoe` (×4) | 250, vitesse 6 ; hache 9 / 0,9 ; houe 3 | outils de fer | identique : 250 usages | — |
| `minecraft:diamond_pickaxe` `minecraft:diamond_axe` `minecraft:diamond_shovel` `minecraft:diamond_hoe` (×4) | 1 561, vitesse 8 ; hache 9 / 1,0 ; houe 4 | outils de diamant | identique : 1 561 usages | — |
| `minecraft:netherite_pickaxe` `minecraft:netherite_axe` `minecraft:netherite_shovel` `minecraft:netherite_hoe` (×4) | 2 031, vitesse 9 ; ne brûlent pas ; amélioration à la table de forge avec un gabarit | outils de tamahagane `TOOL4_BASE` | identique : 2 031 usages, vitesse 9 ; amélioration à la kajiba avec le gabarit, enchantements et usure gardés (D8d) | — |
| `minecraft:copper_pickaxe` `minecraft:copper_axe` `minecraft:copper_shovel` `minecraft:copper_hoe` (×4) | 190 usages, vitesse 5, dégâts +1 | Pioche, hache ono, pelle et houe kuwa d'akagane (D4b) | identique (minent comme la pierre) | — |
| `minecraft:golden_pickaxe` `minecraft:golden_axe` `minecraft:golden_shovel` `minecraft:golden_hoe` (×4) | 32 usages, vitesse 12, enchantabilité 22 | Pioche, hache ono, pelle et houe kuwa en or (D4b) | identique (minent comme le bois) | — |
| `minecraft:shears` | 238 ; × 15 feuilles et toiles, × 5 laine, × 2 lianes ; tond | Ciseaux `SHEARS` | identique : × 15 sur les feuillages et les toiles, × 5 sur la fourrure (`break_time_at`, items.rs) ; depuis D6a ils rendent le feuillage tel quel et s'usent d'un point par bloc coupé, quel qu'il soit (`ShearsItem.mineBlock`) ; les lianes tsuta (× 2), qu'eux seuls récoltent, depuis D6f | — |
| `minecraft:flint_and_steel` | 64 ; allume le feu, la TNT, le portail | Briquet `LIGHTER` | identique : 64, allume le feu (C3), l'explosif, les bougies, le portail | — |
| `minecraft:fishing_rod` | 64 ; pêche, accroche les créatures | Canne à pêche `FISHING_ROD` | identique (butin de pêche dans une autre note) | — |
| `minecraft:brush` | 64 ; brosse le sable suspect | Hake `hakkutsu::HAKE` (D16i) | identique : plume, lingot d'akagane, bâton ; 64 ; un cran par objet sorti, seize par écaille de senzankō ; le geste est le coup de bras ordinaire | pinceau d'archéologue « hake » |
| `minecraft:bucket` | seau vide, pile de 16 | Seau en bois `BUCKET` | identique : pile de 16 | — |
| `minecraft:water_bucket` `minecraft:lava_bucket` (×2) | seaux d'eau (s'évapore au Nether) et de lave (1 000 s de combustible) | `WATER_BUCKET` `LAVA_BUCKET` | identique (1 000 s de combustible pour la lave) | — |
| `minecraft:milk_bucket` | retire tous les effets | Seau de lait `MILK_BUCKET` (D9e) : du cerf ou du yagi, se boit même le ventre plein | identique | — |
| `minecraft:powder_snow_bucket` `minecraft:*_bucket` (×8) | seau de neige poudreuse ; seaux à poisson, axolotl, têtard, cube de soufre (**26.3**) | Seaux de saba, de sake, de fugu, de nettaigyo `SABA_BUCKET` `SAKE_BUCKET` `FUGU_BUCKET` `NETTAIGYO_BUCKET` (D9b, D9c), seau d'otamajakushi `OTAMA_BUCKET` (D9i), seau d'ōsanshōuo `OSANSHOUO_BUCKET` (D9s), seau d'iō-mochi `IO_MOCHI_BUCKET` (D10t) | identique : les quatre seaux à poisson, celui du têtard (il garde son âge), de l'axolotl (robe, âge, vie), du cube de soufre (son bloc) ; le seau de konayuki prend et repose la neige poudreuse et remplit le kama | seau à poisson rouge « kingyo » |
| `minecraft:compass` `minecraft:recovery_compass` `minecraft:clock` `minecraft:spyglass` (×4) | boussole, boussole de récupération (lieu de la mort), horloge, longue-vue | Hōi-ban `HOIBAN`, boussole des âmes `TAMASHII_HOIBAN`, wadokei `WADOKEI`, tōmegane `TOMEGANE` (D14a) | identique : recettes, point d'apparition / pierre / lieu de mort dans le bon monde, affolement ailleurs, heure à la surface, grossissement ×10 (l'aiguille ne se voit pas au sol) | boussole « hōi-ban », boussole des âmes, horloge « wadokei », lunette « tōmegane » |
| `minecraft:map` `minecraft:filled_map` (×2) | carte vierge et carte remplie (zoom 0–4) | ezu vierge, ezu dessiné : `shared/src/ezu.rs`, `server/src/ezu.rs` (D14b, D14c) | identique (tokonoma pour les présenter, D16d) | carte « ezu » |
| `minecraft:*_map` (×16) | 16 cartes d'explorateur (trésor, monument, manoir, villages…) | les seize ezu d'explorateur (E7e puis G7, `ezu::explorer`, `ezu::KINDS`) : trésor des wakō, cinq villages, jungle, marais, monument, épreuves, yashiki, campement, cité, mine, tombe, ruines chaudes | identique : tracés vers l'ouvrage le plus proche de leur genre et marqués de son emblème, vendus par l'ezushi et trouvés dans les coffres | cartes au trésor des pirates « wakō » |
| `minecraft:lead` `minecraft:name_tag` `minecraft:saddle` `minecraft:carrot_on_a_stick` `minecraft:warped_fungus_on_a_stick` (×5) | laisse, étiquette, selle, cannes à carotte et à champignon | Tsuna `TSUNA` (D3h), selle `SADDLE` (D3d), daikon au bout d'un bâton `DAIKON_STICK` (D3d), reishi au bout d'un bâton `REISHI_STICK` (D12g) | identique : laisse, selle, les deux bâtons, et la nafuda (G7, `shared/src/nafuda.rs`) nommée à l'enclume qui nomme une créature et la garde | longe « tazuna », plaque de nom « nafuda », selle « kura », daikon sur un bâton, reishi sur un bâton (D12g) |
| `minecraft:goat_horn` | 8 sons de corne | Horagai `HORAGAI` (D9e) : 8 airs, 256 blocs, 7 s de repos | identique (sans le repos montré sur la barre) | conque des yamabushi |
| `minecraft:debug_stick` | bâton de débogage (créatif) | — | absent (technique) | — |

Comportements d'outils (non comptés à part) : la hache d'Epicube écorce les troncs et les bois (D6b,
`Server::strip_log`), gratte la cire et la patine de l'akagane (D4d) et abat le bouclier cinq secondes ; la houe est
le bon outil des feuillages et de la cible ; la pelle trace le chemin de terre battue (G7).

### 19. Armes

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:wooden_sword` `minecraft:stone_sword` `minecraft:iron_sword` `minecraft:diamond_sword` `minecraft:netherite_sword` (×5) | 4 / 5 / 6 / 7 / 8 dégâts, 1,6 coup/s ; × 15 sur toiles, bambou instantané | Bokken et katanas `tool_id(SWORD, k)` | identique : 4 / 5 / 6 / 7 / 8 dégâts, 1,6 coup/s, 59 / 131 / 250 / 1 561 / 2 031 usages | — |
| `minecraft:copper_sword` `minecraft:golden_sword` (×2) | cuivre 5 dégâts / 190 ; or 4 / 32 | Katana d'akagane, katana en or (D4b) | identique | — |
| `minecraft:bow` | 384 ; puissance (t² + 2t) / 3 | Arc yumi `YUMI` | identique | — |
| `minecraft:arrow` | flèche ; silex + bâton + plume → 4 | Flèche `ARROW` | identique | — |
| `minecraft:spectral_arrow` `minecraft:tipped_arrow` (×2) | flèche lumineuse (silhouette 10 s), flèches à effet | Hotaru-ya `HOTARU_YA` (G3), ya enduites `TIPPED_ARROW` (C9) | identique : la hotaru-ya fait luire 10 s ce qu'elle touche ; flèches à effet comme Minecraft | — |
| `minecraft:crossbow` | 465 ; se charge, tir multiple, perforation | Dōkyū `items::DOKYU` (D11h, `server/src/combat.rs`) | identique : 465 d'usure, recette, 25 ticks à bander (Charge rapide), flèche gardée, 3,15 blocs par tick critique, Tir multiple, Perforation, deux mains, four 15 s, yumishi ; fusée de l'autre main avant les flèches, 1,6 bloc par tick, 3 d'usure (D13o) | arbalète « dōkyū » |
| `minecraft:trident` | 9 dégâts, 1,1 coup/s, 250 ; se lance ; Loyauté, Impulsion ; non fabricable | Lance yari `YARI` | identique : 9 dégâts, 1,1 coup/s, 250, se lance ; ne se forge pas, vient des funayūrei et des coffres scellés (G8) | — |
| `minecraft:mace` | 6 dégâts, 0,6 coup/s, 500 ; frappe écrasante : bonus selon la chute | Massue tetsubō `TETSUBO` (`items::smash_bonus`) ; dans la génération 2, cœur de fer sur manche de kama (E7d) | identique : 6 dégâts, 0,6 coup/s, 500, frappe écrasante selon la chute | — |
| `minecraft:iron_spear` | lance (26.x) : attaque chargée selon la vitesse du porteur (désarçonne, repousse) | Hoko de fer `HOKO_IRON` (D3f) | identique : coup planté de 2 à 4,5 blocs, charge selon la vitesse du porteur (`items::hoko_stats`) | — |
| `minecraft:*_spear` (×6) | 6 autres lances (bois, pierre, cuivre, or, diamant, netherite) | Hoko de bois, pierre, akagane, or, diamant, tamahagane (D3f, D4b) | identique | — |
| `minecraft:shield` | 336 ; 6 planches + 1 fer ; bloque, désarmé par la hache ; se pare d'une bannière | Bouclier tate `SHIELD` | identique (craft.rs) ; paré d'une bannière à l'établi (`nobori::decorate`, D5i) | — |
| `minecraft:totem_of_undying` | évite la mort, régénère | Omamori d'immortalité `items::OMAMORI` (D11i) | identique | « Omamori d'immortalité » |
| `minecraft:elytra` | 432 ; planer, porté sur le torse | Robe hagoromo `HAGOROMO` (`server/src/hagoromo.rs`, D13m) | identique : portée sur le torse, inutilisable à un cran ; poussée par les fusées hanabi (D13n) | — |
| `minecraft:firework_rocket` `minecraft:firework_star` (×2) | fusées (propulsent l'élytre, explosent) | Fusée hanabi `HANABI` et étoile `HANABI_BOSHI` (D13n, `shared/src/hanabi.rs`) | différent : couleurs en ensemble (une teinture comptée une fois) ; tirées au dokyu (D13o) | — |
| `minecraft:snowball` `minecraft:egg` `minecraft:blue_egg` `minecraft:brown_egg` (×4) | projectiles ; l'œuf lancé : 1/8 poussin (1/32 : 4) | Boule de neige yukidama `SNOWBALL`, œuf `EGG` (D2), œuf bleu `AO_TAMAGO` et œuf brun `CHA_TAMAGO` (G9) | identique : boule de neige et œufs se lancent ; les œufs bleus et bruns, pondus par les grues froides et chaudes, font éclore une grue de leur climat et valent l'œuf dans les recettes (`#eggs`) | — |
| `minecraft:wind_charge` `minecraft:fire_charge` (×2) | charge de vent (propulse), boule de feu | Kazedama `KAZEDAMA` (D10p) ; hidama `HIDAMA` (D13n) | identique : le kazedama (lancé, lanceur, rafale) ; le hidama allume en se consumant, le lanceur le tire | ofuda de vent, ofuda de feu |
| `minecraft:end_crystal` | se pose, explose (6), ressuscite le dragon | Cristal reiseki `REISEKI` (`shared/src/items.rs`, pose `server/src/mobs/ryujin.rs`) | identique (D13b) : se fabrique (perle d'esprit à la place de l'œil de l'Ender), se pose sur obsidienne ou roche-mère, explose (6)  ; rappelle le Ryūjin à quatre sur l'autel (D13c) | — |

### 20. Armures

Points par pièce casque / plastron / jambières / bottes ; durabilité = multiplicateur × 11 / 16 / 15 / 13.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:leather_helmet` `minecraft:leather_chestplate` `minecraft:leather_leggings` `minecraft:leather_boots` (×4) | 1 / 3 / 2 / 1 ; × 5 ; teignables | tenue de voyageur `ARMOR_BASE` | identique : points et durées ; teinte au mélange des teintures, lavée au chaudron (G7, `shared/src/somekawa.rs`) | — |
| `minecraft:copper_helmet` `minecraft:copper_chestplate` `minecraft:copper_leggings` `minecraft:copper_boots` (×4) | 2 / 4 / 3 / 1 ; × 11 | Armure d'akagane (D4b) : kabuto, dō, haidate, suneate | identique (enchantabilité 8 ; les monstres ne la portent qu'avec leurs équipements, D10) | — |
| `minecraft:chainmail_helmet` `minecraft:chainmail_chestplate` `minecraft:chainmail_leggings` `minecraft:chainmail_boots` (×4) | 2 / 5 / 4 / 1 ; × 15 ; non fabricable | Armure de mailles kusari `KUSARI_BASE` (D10a) : 2/5/4/1, ×15, enchantabilité 12, réparée au fer, portée par les monstres | identique : vendue par l'armurier (`trade.rs`) | armure de mailles « kusari-katabira » |
| `minecraft:iron_helmet` `minecraft:iron_chestplate` `minecraft:iron_leggings` `minecraft:iron_boots` (×4) | 2 / 6 / 5 / 2 ; × 15 | kabuto, dō, haidate, suneate de fer | identique | — |
| `minecraft:golden_helmet` `minecraft:golden_chestplate` `minecraft:golden_leggings` `minecraft:golden_boots` (×4) | 2 / 5 / 3 / 1 ; × 7 | pièces d'or | identique | — |
| `minecraft:diamond_helmet` `minecraft:diamond_chestplate` `minecraft:diamond_leggings` `minecraft:diamond_boots` (×4) | 3 / 8 / 6 / 3 ; × 33 ; robustesse 2 | pièces de diamant | identique | — |
| `minecraft:netherite_helmet` `minecraft:netherite_chestplate` `minecraft:netherite_leggings` `minecraft:netherite_boots` (×4) | 3 / 8 / 6 / 3 ; × 37 ; robustesse 3 ; recul 10 % | pièces de tamahagane (items.rs) | identique : chiffres de Minecraft, amélioration à la kajiba avec le gabarit (D8d) | — |
| `minecraft:turtle_helmet` | 2 ; × 25 ; respiration 10 s en sortant de l'eau | Carapace de kappa `KAPPA_SHELL` (D9f) : casque, 5 écailles | identique | — |
| `minecraft:*_horse_armor` `minecraft:wolf_armor` `minecraft:*_nautilus_armor` (×12) | armures de cheval (6), de loup, de nautile (5) | Bajo de cuir, fer, or, diamant, tamahagane (D3d) et d'akagane (D4b) ; armure d'okami `OKAMI_YOROI` (D9n) ; armures d'ōmugai `OMUGAI_YOROI_*` d'akagane, fer, or, diamant, tamahagane (D9t) | différent : celles de l'ōmugai ne se trouvent pas dans les coffres ; l'armure d'okami ne se teint pas | armure de chien shiba, armure de tortue de mer |
| `minecraft:armor_stand` | support d'armure | Yoroi-kake `yoroikake::YOROI_KAKE` (D16l) | identique : six baguettes et un demi-bloc de pierre lisse, pile de 16, posé sur le dessus ou le flanc d'un bloc, face à qui le pose ; voir 02 pour la figure | mannequin « yoroi-kake » |

Les garnitures d'armure (gabarits de forge) sont avec les objets de collection.

### 21. Nourriture

Faim / saturation (saturation = faim × modificateur × 2). Epicube : `items::meal` et `items::food_effects`.

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:apple` | 4 / 2,4 | Pomme `APPLE` | identique | — |
| `minecraft:golden_apple` `minecraft:enchanted_golden_apple` (×2) | 4 / 9,6 ; absorption, régénération (et résistances) | Kin-ringo `KIN_RINGO`, kin-ringo bénie `KIN_RINGO_KAMI` (D10l) | identique : recette, effets, coffres des tombeaux et des temples | pêche d'or de longévité, pêche des immortels |
| `minecraft:bread` | 5 / 6 ; 3 blés | Onigiri `BREAD` | identique : 5 / 6, de 3 gerbes de riz (G8) | — |
| `minecraft:beef` `minecraft:porkchop` (×2) | 3 / 1,8 | Viande crue `RAW_MEAT` (vache et sanglier) | identique (bœuf et porc fusionnés, mêmes chiffres) | — |
| `minecraft:cooked_beef` `minecraft:cooked_porkchop` (×2) | 8 / 12,8 | Viande cuite `COOKED_MEAT` | identique | — |
| `minecraft:mutton` `minecraft:cooked_mutton` (×2) | 2 / 1,2 et 6 / 9,6 | le mouton donne la viande commune `RAW_MEAT` | identique : mouton cru et grillé à part (G8, `items::RAW_MUTTON`), 2 / 1,2 et 6 / 9,6, cuit s'il brûlait | — |
| `minecraft:chicken` | 2 / 1,2 ; 30 % de faim | Volaille crue `RAW_BIRD` | identique (faim 30 %) | — |
| `minecraft:cooked_chicken` | 6 / 7,2 | Yakitori `YAKITORI` | identique | — |
| `minecraft:rabbit` `minecraft:cooked_rabbit` (×2) | 3 / 1,8 et 5 / 6 | Usagi cru `RAW_USAGI`, usagi grillé `COOKED_USAGI` (D9d) | identique | — |
| `minecraft:rabbit_stew` | 10 / 12 ; bol | Marmite nabe `NABE` | identique : sa recette du ragoût (usagi grillé, daikon, edamame, shiitake ou beni-tengu-take, bol) depuis D9d, et la nabe d'Epicube | — |
| `minecraft:mushroom_stew` | 6 / 7,2 ; bol ; pile de 1 | Kinoko-jiru `items::KINOKO_JIRU` (D6f) | identique : un bol et deux champignons (shiitake, beni-tengu-take, saru-no-koshikake), sans forme ; 6 / 7,2, pile de 1, le bol revient | ragoût de champignons japonais |
| `minecraft:suspicious_stew` | 6 / 7,2 + effet de la fleur | ayashii-jiru (G7, `shared/src/ayashi.rs`) | identique : bol, deux champignons et une fleur ; l'effet et la durée de chaque fleur ; le koke-shika brun nourri d'une fleur en remplit un bol | soupe de l'herboriste |
| `minecraft:cod` `minecraft:salmon` (×2) | 2 / 0,4 | Saba cru `RAW_FISH`, sake cru `RAW_SAKE` (D9b) | identique | — |
| `minecraft:cooked_cod` | 5 / 6 | Saba grillé `COOKED_SABA` (D9b) | identique | — |
| `minecraft:cooked_salmon` | 6 / 9,6 | Sake grillé `COOKED_FISH` | identique | — |
| `minecraft:tropical_fish` | 1 / 0,2 | Nettaigyo `NETTAIGYO` (D9c) | identique | — |
| `minecraft:pufferfish` | 1 / 0,2 ; faim III, nausée, poison II 60 s | Fugu `FUGU` | identique : faim III, nausée, poison II 60 s | — |
| `minecraft:rotten_flesh` | 4 / 0,8 ; 80 % de faim | Chair d'oni `ROTTEN` | identique | — |
| `minecraft:dried_kelp` | 1 / 0,6 ; mangé vite | Algue nori `NORI` | identique : 1 / 0,6, mangée vite | — |
| `minecraft:chorus_fruit` | 4 / 2,4 ; téléporte (jusqu'à 8 blocs) | Pêche céleste `PEACH` (`server/src/farm.rs`) | identique (se mange le ventre plein) | — |
| `minecraft:honey_bottle` | 6 / 1,2 ; guérit le poison | Hachimitsu `HACHIMITSU` (C14c) ; le thé vert `GREEN_TEA` est en plus | identique : 6 / 1,2, pile de 16, guérit le poison, rend le tokkuri | — |
| `minecraft:golden_carrot` `minecraft:pumpkin_pie` `minecraft:cookie` (×3) | 6 / 14,4 ; 8 / 4,8 ; 2 / 0,4 | Daikon doré `GOLDEN_DAIKON` (C9), biscuit au kakao `KUKKI` (D6f), tarte au kabocha `KABOCHA_PAI` (D6g) | identique : biscuit 2 / 0,4, tarte 8 / 4,8, daikon doré 6 / 14,4 (G7) | daikon doré, tarte au kabocha, biscuit « kukkī » |
| `minecraft:glass_bottle` `minecraft:potion` `minecraft:splash_potion` `minecraft:lingering_potion` `minecraft:experience_bottle` (×5) | fioles, potions buvables, jetables, persistantes ; fiole d'expérience | Tokkuri `TOKKURI`, fioles `POTION` `SPLASH_POTION` `LINGERING_POTION` (C9), fiole d'expérience `XP_BOTTLE` (D2) | identique : 20 familles, prolonger, renforcer, inverser, jetables et persistantes ; fiole d'expérience lancée | fioles de céramique « kusuri-bin », remèdes à jeter, encens persistant |
| `minecraft:ominous_bottle` | bue, Mauvais présage I à V pour 100 minutes ; laissée par le chef d'une bande | Fiole du mauvais présage `items::OMINOUS_BOTTLE` (D11k) | identique | tokkuri laqué noir au masque d'oni |
| `minecraft:bowl` | 3 planches → 4 ; rendu après la soupe | Bol `BOWL` | identique | — |

### 22. Transport

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_boat` `minecraft:*_raft` (×22) | 11 bateaux et 11 avec coffre (radeaux de bambou compris) ; flottent, 2 passagers | Fune et fune à malle de chaque essence (`items::fune`, `chest_fune`, `fune_of` ; `server/src/bateau.rs`) | identique : les dix essences ont leur fune (5 planches) et leur fune à malle, rendues à la casse (D6e) ; le bambou fait le radeau ikada et l'ikada à malle (D6f) | radeau « ikada » de bambou |
| `minecraft:command_block_minecart` | wagonnet à commande (créatif) | — | absent (technique) | — |

### 23. Objets de collection et créatif

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `minecraft:*_spawn_egg` (×88) | œufs d'apparition (créatif, et changent une stèle) | Ema `ema::FIRST..END` (D17b) | identique (créatif) : 87 ema sur 88 (l'ittan-momen manque), créature, petit, stèle en créatif, lanceur | plaques votives « ema » d'invocation |
| `minecraft:music_disc_*` `minecraft:disc_fragment_5` (×23) | disques (signal du tourne-disque selon le disque), éclat du disque 5 | Rekōdo `chikuonki::id(k)` et éclat `chikuonki::KAKERA` (D16g) | identique : les 22 aux forces et durées de Minecraft, nos titres et des airs composés par le programme ; butins de créatures, « Go » de neuf éclats, coffres des structures et des ruines | disques de shamisen, de biwa, de koto |
| `minecraft:*_pottery_sherd` (×23) | tessons de poterie (archéologie) | Tessons `hakkutsu::tesson` (D16i) | identique : vingt-trois, aux motifs à nous ; fouille et salles d'épreuves ; ils ornent la jarre haniwa (D16j) | tessons de haniwa |
| `minecraft:*_smithing_template` (×19) | gabarits : amélioration en netherite et 18 garnitures d'armure | Gabarit du tamahagane `TAMA_GABARIT` (D8d) et 18 gabarits maki-e (`makie`, D16m) | identique : gabarit du tamahagane (consommé, recopié avec 7 diamants), forteresses et bastions ; les 18 maki-e recopiés chacun sur son bloc, tous trouvables (coffres, fouilles, ō-shachihoko, dōjō des épreuves) | patrons de laque « maki-e » (ornements d'armure) |
| `minecraft:*_banner_pattern` (×10) | motifs de bannière | Katagami `items::KATAGAMI` (D5h, objets 493 à 502) | différent : les dix pochoirs, que le métier n'use pas ; six recettes (yamagata, ishigaki, chrysanthème, lanterne hantée, crâne, mitsudomoe), le globe chez l'ezushi (8 koban), le sanglier dans les coffres d'Onigashima, l'uzumaki et le kaze dans les coffres scellés (G8) ; pas de rareté | pochoirs « katagami » |
| `minecraft:painting` `minecraft:item_frame` `minecraft:glow_item_frame` (×3) | tableaux, cadres (lumineux) | Kakejiku `kakejiku::KAKEJIKU` (D16e), tokonoma `tokonoma::TOKONOMA`, hotaru-tokonoma `tokonoma::HOTARU` (D16d) | différent : des blocs et non des entités ; 51 peintures originales aux tailles de Minecraft ; cadres dans les six sens, un objet, huit tours, signal de 1 à 8, objet luisant | rouleau suspendu « kakejiku », présentoir « tokonoma » |
| `minecraft:trial_key` `minecraft:ominous_trial_key` (×2) | clés des salles d'épreuves | Clé du dōjō `shiren::KAGI` et clé maudite `shiren::KAGI_MAGA` (E7d) : consommées par le coffre scellé (ordinaire ou maudit) | identique | clés de dōjō |

---

## Ce qu'Epicube a en plus (sans équivalent Minecraft, non comptés)

| Élément Epicube | Rôle | Remarque |
|---|---|---|
| Dague tantō `TANTO` | 3,5 dégâts, 2,6 coups/s, recul 0,6, 250 usages | aucune arme aussi rapide dans Minecraft |
| Kunai `KUNAI` | lame de jet, pile de 16, 4 dégâts (`server/src/combat.rs`) | proche d'un projectile type boule de neige, mais qui blesse |
| Bois laqué vermillon `VERMILION` et ses demi-blocs et marches | planche teinte (8 planches + 1 fleur → 8) | tient lieu de seconde essence et de couleur |
| Riz cuit, tofu, sushi, tamagoyaki, bento, kabocha rôti, thé vert (`items::meal`) | cuisine | 3 / 3,6 ; 4 / 4,8 ; 5 / 6 ; 4 / 4,8 ; 12 / 14,4 ; 5 / 6 ; 1 / 1,2 |
| Sol enneigé `SNOW`, tatami `TATAMI`, théier `TEA`, mousse lumineuse `GLOW_MOSS` | blocs propres à Epicube | le vrai bloc de neige est `SNOW_BLOCK` |
| Tamahagane pour 5e niveau d'outil | rôle de la netherite | rangé plus haut |
| Réparation de deux outils dans la grille avec 5 % de bonus (`craft.rs`) | Minecraft aussi (bonus 5 %) | identique, hors inventaire |

## Phase G proposée

Les manques et les écarts qui restent, regroupés en lots ; « survie » : ce qui change une partie ordinaire ;
« technique » : sans effet en survie.

| Lot | Contenu | Genre | Ampleur |
|---|---|---|---|
| G1. Lumières murales et feux des âmes | fait (lot G4 du plan) : torche murale et bonbori mural ; torche, lanterne et feu de camp des âmes ; l'irori qui blesse (1, 2 pour celui des âmes) et rend deux charbons | survie | moyenne |
| G2. Réapparition à Yomi | fait (lot G4 du plan) : obsidienne en larmes (50/1 200, lumière 10) ; ancre (quatre charges de pierre lumineuse, explose à la surface et au Zénith) | survie | petite |
| G3. Eau dans les blocs | fait (lot G5 du plan) : l'état gorgé d'eau sur les blocs ajourés et non pleins (écart transversal 1) ; l'eau qui coule des demi-blocs et des marches | survie | grosse |
| G4. Bourses, cartes et étiquettes | bourse et ses 16 couleurs (64 places de poids, fenêtre) ; 15 cartes d'explorateur vendues par l'ezushi ; étiquette de nom (enclume) | survie | moyenne |
| G5. Ghast heureux | ghast desséché qui se réhydrate, 16 harnais, la créature et son ema (avec la fiche 02) | survie | grosse |
| G6. Laine de 26.3 et petits blocs | 32 marches et demi-blocs de laine, 16 coussins, arbuste rouge, trois lumières de grenouille, chemin de terre, bouton et plaque de sumi-ishi | survie (construction) | moyenne |
| G7. Herboriste et archer | soupe suspecte (effets des fleurs), flèche lumineuse, daikon doré et œil de tsuchigumo qui se mangent, cuir et armure d'okami teignables, œufs bleus et bruns | survie | petite |
| G8. Recalage des écarts chiffrés | Fortune du gravier, du bloc de braise et du reiseki ; axe du basalte ; roche ardente qui brûle les créatures ; toile qui ralentit ; voile de torii incassable ; daiza de 13/16 ; explosif amorcé en entité ; yari non fabricable ; recettes de la lanterne andon, du taiko, de la cible, de l'échelle, de l'onigiri et du shinbitsu ; mouton et charbon de bois à part ; himawari tourné vers l'est ; plantes de Yomi et propagule au hachi ; meule au mur et au plafond ; kido abaissé entre murets ; bulles qui portent objets et créatures ; sept katagami ; têtes sur le taiko | survie | moyenne |
| G9. Technique et créatif | air de grotte et du vide, piston en mouvement, ancienne dalle de chêne, blocs et chariot de commande, bâton de débogage, livre de recettes | technique | petite |

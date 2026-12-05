# 04 — Parité : le monde et sa génération

Comparaison entre **Minecraft Java 26.3** (code décompilé, `sources/client-26.3`) et **Epicube Craft**
(ce dépôt, chemins ci-dessous relatifs à sa racine). Domaine : dimensions,
biomes, structures, grottes, minerais, nappes et lave, hauteur du monde, météo, jour/nuit et lune,
bordure, graine et types de monde. Complète la note `notes/02-generation-du-monde.md` (mécanique interne
du générateur), sans la répéter.

Conventions :
- **Y Epicube = Y Minecraft + 64** (le sol de roche-mère d'Epicube est à 0, celui de Minecraft à −64).
  Quand un chiffre Epicube est donné « (MC x) », c'est sa valeur ramenée à l'échelle de Minecraft.
- « Par chunk » : nombre moyen par colonne de 16 × 16 blocs.
- Un équivalent japonais d'Epicube compte comme présent quand il tient le **même rôle de jeu**.
  `identique` = même rôle **et** mêmes règles/chiffres ; `différent` = même rôle, règles ou chiffres
  autres ; `absent` = rien ne tient ce rôle.
- Ce qui n'a pas pu être vérifié est signalé « non vérifié ».

---

## Résumé chiffré

**231 éléments Minecraft** comparés : **27 identiques** (12 %), **95 différents** (41 %),
**109 absents** (47 %). Comptage fait par script sur les lignes des tableaux ci-dessous (la ligne
des quatre biomes des îles extérieures de l'End compte pour quatre).

| Catégorie | Éléments | Identiques | Différents | Absents |
|---|---|---|---|---|
| 1. Hauteur, graine, types de monde, bordure | 20 | 8 | 5 | 7 |
| 2. Générateur de terrain | 21 | 1 | 11 | 9 |
| 3. Mécanique des biomes | 7 | 0 | 3 | 4 |
| 4. Biomes de la surface | 52 | 0 | 27 | 25 |
| 5. Grottes et biomes souterrains | 13 | 5 | 8 | 0 |
| 6. Minerais | 21 | 15 | 3 | 3 |
| 7a. Placement des structures | 9 | 8 | 1 | 0 |
| 7b. Ouvrages de la surface et souterrains | 24 | 8 | 16 | 0 |
| 7c. Petits ouvrages de décoration | 6 | 1 | 3 | 2 |
| 8a. Nether ↔ Yomi | 27 | 9 | 12 | 6 |
| 8b. End ↔ Takamagahara | 16 | 2 | 9 | 5 |
| 9. Météo | 10 | 0 | 0 | 10 |
| 10. Jour, nuit et lune | 6 | 2 | 1 | 3 |
| **Total** | **232** | **59** | **99** | **74** |

Lecture : les règles des **portails, de l'échelle 1:8, de la hauteur du monde, de la bordure fixe, du
jour de 20 minutes** sont déjà celles de Minecraft. Le gros de l'écart est dans la **variété** (biomes,
structures, minerais) et dans les **systèmes entiers** encore absents (météo, océans, lune, types de
monde).

### Les 15 manques les plus importants pour le jeu (classés)

1. **Météo complète** (pluie, neige, orage, foudre, accumulation de neige, gel) — rien n'existe ; elle
   touche le sommeil, l'apparition des monstres, les cultures, la pêche, le feu.
2. **Océans** (9 biomes) et tout ce qui s'y rattache : monuments, épaves, ruines sous-marines,
   trésors enfouis, icebergs, récifs. Epicube n'a que des cuvettes d'eau sans biome.
3. **Terrain en densité 3D** (surplombs, falaises, arches, pics dentelés, splines continentalité /
   érosion / crêtes) : la base de tous les paysages de montagne et de côte de Minecraft.
4. **Fort et chemin vers l'End** : chez Minecraft on cherche un fort (128 en anneaux) et on remplit
   12 cadres d'yeux ; chez Epicube la « porte de lune » se fabrique et s'utilise n'importe où.
5. **Sombres profondeurs + cités anciennes** (biome, sculk, gardien, butin rare).
6. **Chambres d'épreuves** (donjon souterrain à générateurs d'épreuves, clé et coffre-fort).
7. **≈ 30 biomes de surface manquants** dont les familles entières savane, jungle, badlands,
   bouleaux, forêt sombre, champignons, pics enneigés distincts.
8. **Répartition des minerais** : émeraude, quartz absents (cuivre : D4a, lapis : D5d) ; diamant ~6 fois plus rare
   que chez Minecraft ; pas de veines géantes (les amas de granite, diorite, andésite et tuf sont là depuis D7b).
9. **Bastions** du Nether (et 5ᵉ biome du Nether, la forêt distordue).
10. **Variantes de villages** (désert, savane, neige, taïga) et **avant-postes de pillards**.
11. **Placement des structures par « sets »** (espacement / séparation / sel / exclusion propres à chaque
    type) : chez Epicube une seule grille de 10 chunks, une structure au plus par région, d'où des
    villages ~4 fois plus serrés.
12. **Types de monde** : plat (et ses 9 préréglages), grands biomes, amplifié, biome unique.
13. **Phases de lune** (8, luminosité de nuit, influence sur certaines apparitions).
14. **Aquifères locaux, sources et lacs de lave** : nappes à hauteurs variées séparées par des parois,
    25 sources d'eau et 20 de lave par chunk, lacs de lave en surface et sous terre.
15. **Petites structures de surface** : cabane de sorcière, igloo, puits du désert, fossiles, manoir,
    camp abandonné, ruines de piste.

---

## 1. Hauteur du monde, graine, types de monde, bordure

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Hauteur `min_y = -64`, `height = 384` (`NoiseSettings.OVERWORLD_NOISE_SETTINGS`) | volume jouable | chunk de 384 de haut, Y 0..383 — `shared/src/chunk.rs:5` | `identique` | — |
| Limites de construction (Y −64 à 319) | où l'on peut poser | `server/src/world.rs:333` (Y 1..383 = MC −63..319 ; Y 0 = roche-mère) | `identique` | — |
| Niveau de la mer `sea_level = 63` | hauteur des mers, plages, apparitions aquatiques | génération 2 (E1, mondes neufs) : `chikei::SEA = 127` = MC 63 ; les mondes d'avant gardent 120 (`gen::Seed::sea`) | `identique` | — |
| Chunk 16 × 384 × 16 | unité de génération/chargement | `shared/src/chunk.rs:1-11` | `identique` | — |
| Roche-mère : dégradé `vertical_gradient` sur 5 blocs (100 % → 0 %) | fond incassable | génération 2 (E1) : plein en Y 0, puis 80, 60, 40, 20 % en Y 1..4 — `chikei::bedrock` ; les mondes d'avant gardent leurs 4 couches | `identique` | — |
| Transition ardoise (`deepslate`) : dégradé de Y 0 à Y 8 | sous-sol plus dur, minerais « profonds » | ardoise sous `SLATE_Y + hasard(0..7)` — `shared/src/gen.rs:57`, `:953` (Y 64..71 = MC 0..7) | `identique` | — |
| Graine 64 bits, texte réduit par `String.hashCode` | partager un monde | `shared/src/seed.rs:6-20` | `identique` | — |
| Graine utilisée en entier par la génération (64 bits) | nombre de mondes possibles | `shared/src/seed.rs:36` (`fold`) réduit à 32 bits | `différent` : 2³² mondes au lieu de 2⁶⁴ ; deux graines MC différentes peuvent donner le même monde | — |
| Commande `/seed` | lire la graine | `/graine` — `server/src/chat.rs:255` | `identique` | — |
| Génération déterministe, indépendante de l'ordre des chunks | même monde pour tous | `gen::generate` fonction pure — `shared/src/gen.rs:460` | `identique` | — |
| Point d'apparition (`spawn_target` + rayon aléatoire `spawn_radius` 10) | lieu de départ | `find_spawn` — `server/src/lib.rs:3124` : 1ʳᵉ colonne sèche sur une ligne fixe, point unique | `différent` : pas de recherche climatique ni de dispersion des joueurs | — |
| Préréglage `normal` | monde standard | seul monde proposé | `différent` : voir catégories 2 à 4 | — |
| Préréglage `flat` + 9 préréglages plats (`classic_flat`, `tunnelers_dream`, `water_world`, `overworld`, `snowy_kingdom`, `bottomless_pit`, `desert`, `redstone_ready`, `the_void`) | construire, tester | — | `absent` | « Monde tatami » : couches réglables (roche-mère, terre, herbe) et préréglages « Rizière », « Plaine de neige », « Vide céleste » |
| Préréglage `large_biomes` (biomes × 4) | grands espaces | — | `absent` | « Grand archipel » : échelle des bruits de climat ÷ 4 |
| Préréglage `amplified` (offset × 2, jaggedness × 2) | relief extrême | — | `absent` | « Monde des kami » : montagnes démultipliées (dépend du terrain 3D, cat. 2) |
| Préréglage `single_biome_surface` | un seul biome partout | — | `absent` | « Monde d'un seul pays » : choisir un biome |
| Préréglage `debug_all_block_states` | outil de développement | — | `absent` | (faible priorité) grille de tous les blocs |
| Préréglages de bruit `caves`, `floating_islands` (données seulement) | mondes spéciaux pour packs | — | `absent` | « Monde-grotte » et « Monde des nuages » pour les modes de jeu |
| Bordure fixe à ±29 999 984 (`absoluteMaxSize`) | fin du monde | `WORLD_BORDER` — `shared/src/lib.rs:29`, blocage `server/src/lib.rs:1563` | `identique` | — |
| Bordure réglable `/worldborder` (centre, taille, rétrécissement dans le temps, dégâts 0,2/bloc au-delà de 5 blocs de marge, alerte à 5 blocs / 15 s, mur visible) | jeu de survie en arène, UHC | — (les mods UHC la simulent par des dégâts, `server/src/mods.rs:550`) | `absent` | « Kekkai » : barrière sacrée de shimenawa lumineuse, réglable par commande |

## 2. Générateur de terrain

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Densité 3D `final_density` (pierre si > 0) | surplombs, arches, falaises | génération 2 (E1) : gradient de hauteur décalé et raidi par les courbes, ×4 sous le sol et ¼ au-dessus, plus un bruit 3D d'autant plus fort que le relief est peu raide ; pierre si > 0 — `shared/src/chikei.rs` | `différent` : même principe ; le bruit 3D est un bruit de valeur à trois octaves, pas le bruit mélangé de Minecraft | — |
| 6 bruits climatiques (`continentalness`, `erosion`, `ridges`, `temperature`, `vegetation`, `depth`) | forme + climat cohérents | génération 2 (E1) : continentalité, érosion, bizarrerie et pics-et-vallées, température, humidité, sur un décalage de coordonnées — `chikei::climate` ; la profondeur est le gradient de hauteur | `différent` : mêmes grandeurs, échelles et répartitions refaites ; le biome n'en tire encore qu'une cascade (E2) | — |
| Splines `offset` / `factor` / `jaggedness` (`TerrainProvider`) | plages, plateaux, piémonts, pics | génération 2 (E1) : trois courbes à la main — décalage (fosse −0,26, océan −0,15, rivage 0, terres selon l'érosion et les crêtes, fleuves au fond des vallées), facteur 3 à 6 selon l'érosion, dentelé jusqu'à 0,63 sur les pics — `chikei::shape` | `différent` : mêmes rôles et ordres de grandeur, pas les splines exactes | — |
| Pics dentelés (`jagged` × `jaggedness`) | sommets acérés | génération 2 (E1) : bruit serré × dentelé (½ en négatif) sur les pics des terres — `chikei::density` | `identique` | « Crêtes de Yari » : aiguilles rocheuses des Alpes japonaises |
| Rivières (biome `river` posé par la bizarrerie, lit sous la mer) | eau douce, navigation, poissons de rivière | lit creusé où un bruit passe par 0 — `shared/src/gen.rs:84-88` | `différent` : pas de biome rivière (le biome reste celui des rives), largeur fixe |  — |
| Continents et océans (`continentalness` < −0,19 → océan, < −0,455 → profond) | séparer les terres | cuvettes sous la mer quand `cont` est bas ; fond le plus bas ≈ Y 95 (MC 31) | `différent` : pas de biome océan, pas de fosse profonde distincte | voir cat. 4 (océans) |
| Bruit de Perlin à gradient, double échantillon ×1,018, normalisation (`NormalNoise`) | paysage sans grille visible | bruit de valeur lissé — `shared/src/util.rs:65-102` | `différent` : aspect plus « en grille », graines `seed + N` au lieu d'une graine par nom | — |
| Interpolation 4 × 8 × 4 de la densité | vitesse de génération | génération 2 (E1) : densité aux coins de cellules 4 × 8 × 4, interpolée — `chikei::levels` | `identique` | (technique) |
| Règles de surface : couche de `bruit×2,75 + 3 + aléa×0,25` blocs (0 à 6) | épaisseur de terre/sable variable | dessus + 3 blocs de remplissage fixes — `shared/src/gen.rs:902-936`, `:951` | `différent` : épaisseur constante | — |
| Aquifères locaux (cellules 16 × 12 × 16, niveau par cellule, barrières de pierre) | lacs souterrains à hauteurs variées | génération 2 (E1) : cellules de 16 × 12 × 16 ; sous la mer, le niveau de la mer ; près de la surface, sèches ; plus bas, une sur trois noyée à un niveau tiré dans la cellule ; lave sous Y 10 (MC −54) — `chikei::aquifer` | `différent` : pas de barrières de pierre entre deux nappes, ni d'eau qui coule entre elles | — |
| Lave globale sous Y −54 (`createFluidPicker`) | danger du fond | lave dans les vides sous Y 12 (MC −52) — `shared/src/gen.rs:968` | `différent` : 2 blocs plus haut | — |
| Lave d'aquifère (bruit `lava`, cellules 64 × 40 × 64, sous Y −10) | poches de lave éparses | — | `absent` | « Poches de magma » sous la cote MC −10 |
| Veines géantes `OreVeinRule` (cuivre Y 0..50 + granite, fer Y −60..−8 + tuf, 70 % plein, richesse 10–30 %, 2 % de blocs bruts) | gros filons rentables | — | `absent` | « Filons de dragon » (ryūmyaku) : longs rubans de fer dans la roche sombre, de cuivre dans le granite |
| Blobs de roche : granite, diorite, andésite (taille 64, 2/chunk sous Y 60 + 1/6 entre 64 et 128), tuf (taille 64, 2/chunk sous Y 0) | pierres décoratives | amas de 64 (segment de 16, boules qui gonflent au milieu), mêmes nombres et cotes décalées de 64 ; les minerais s'y logent — `shared/src/gen.rs` `rock_blobs` (D7b) | `identique` | « Pierres de jardin » : granit de Mikage, andésite d'Izu, tuf d'Ōya (Ōya-ishi) |
| 11 étapes de décoration + graine par élément (`GenerationStep.Decoration`, `FeatureSorter`) | stabilité du monde quand on ajoute du contenu | ordre fixe codé à la main — `shared/src/gen.rs:1133-1279` | `absent` | (technique) |
| Décoration qui déborde sur les voisins (rayon 1 chunk) | arbres sans couture | arbres des colonnes voisines relus sur 11 blocs (`FAR`, le plus large des houppiers), chacun reconstruit tout pareil sur le relief de `column` — `surface` de `shared/src/gen.rs` | `identique` | — |
| `Beardifier` : le terrain épouse la structure | pas de bâtiments sur pilotis | comble de pierre taillée sous les pièces — `shared/src/structures.rs:342-346` | `différent` : colonnes de pierre au lieu d'un talus de terre | — |
| Mélange des biomes (`BiomeManager` « fiddle ») | frontières dentelées | frontières nettes du bruit | `absent` | (technique) |
| Sources `spring_water` (25/chunk, Y ≤ 192) et `spring_lava` (20/chunk, biaisé vers le bas) | cascades, coulées dans les parois | génération 2 : 25 et 20 essais, quatre roches et un trou, la source coule au chargement du chunk — `gen::springs` | `différent` : pas de source au bord du chunk | « Wakimizu » : sources jaillissant des falaises ; « coulées de magma » |
| Lacs de lave `lake_lava_surface` (1 chunk sur 200) et `lake_lava_underground` (1 sur 9) | obsidienne, danger | génération 2 : les deux, forme et bords de LakeFeature — `gen::lava_lakes`, `gen::lake` ; bassins des terres volcaniques en plus | `différent` : la boîte du lac est celle du chunk | — |
| Disques `disk_sand` (3/chunk), `disk_clay`, `disk_gravel` sous l'eau ; rochers moussus `forest_rock` | argile, décor | Disques d'argile nendo (D5f) ; génération 2 : disques de sable (3, rayon 2 à 6, sagan sur le vide) et de gravier (1, rayon 2 à 5) sur la terre du fond — `gen::disks` ; deux rochers moussus par chunk dans les vieilles forêts de sugi (BlockBlobFeature) — `gen::forest_rocks` | `différent` : le disque d'argile change aussi le lit de sable | « pierres moussues » des forêts de cèdres |

## 3. Mécanique des biomes

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Choix du biome au plus proche voisin climatique (`Climate`, 7 paramètres, R-tree) | biomes voisins logiques, variantes rares | génération 2 (E2a) : le constructeur des biomes de la surface — bandes de température, d'humidité, d'érosion, continentalité et tranches de bizarrerie, tables du milieu, des plateaux, des pentes, des pics et des terres battues des vents avec leurs variantes — `shared/src/pays.rs` (`pick`) ; génération 1 : cascade de `if` | `différent` : les tables sont celles de Minecraft, lues comme des cases et non au plus proche voisin (mêmes pays dans les cases, sans les points en profondeur) ; pas de biome souterrain (E3) | — |
| Biomes en 3D (un tous les 4 × 4 × 4 blocs, profondeur) | biomes souterrains réels | pays de surface par colonne ; paysage souterrain case par case selon le climat et la profondeur sous le sol — `gen::cave_kind`, `gen::cavern_at` (génération 2) | `différent` : la profondeur se lit sous le sol réel, pas sous un sol moyen ; la génération 1 garde son bruit 2D | — |
| Couleurs d'herbe, de feuillage et d'eau par biome (température, humidité, couleurs fixes ex. marais `#617b64`) | lire le paysage | teintes par pays (E2b) : herbe, feuillage et eau, d'un triangle de couleurs lu par la température et l'humidité, et les couleurs fixes (marais, mangrove, canyon, bois sombre, sakura, jardin pâle, érablière ; eaux des mers chaudes, froides, gelées, des marais) — `Pays::grass_color`, `foliage_color`, `water_color` ; mélangées sur huit blocs — `client/src/mesh.rs` (`Tints`) | `différent` : notre triangle plutôt que la palette de Minecraft ; le flanc du bloc d'herbe n'est pas teint | teintes propres : herbe dorée des susuki, eau émeraude des onsen, feuillage rouge des érables |
| Température du biome, refroidie avec l'altitude (−0,05/40 par bloc au-dessus de la mer + 17) | neige en altitude, gel | génération 2 (E2a) : température de base par pays, refroidie de 0,00125 par bloc au-dessus de 144 (la cote 80) — `Pays::temperature_at` | `différent` : sans le bruit qui fait varier la hauteur de la limite | — (vient avec la météo, cat. 9) |
| Précipitation par biome (`has_precipitation`, neige si T < 0,15) | désert sec, montagnes enneigées | génération 2 (E2a) : pluie par pays (`Pays::rains`), neige sous 0,15 — `gen::precip_at` ; glace et neige du dessus à la génération | `identique` | — (cat. 9) |
| Créatures par biome (`spawners`, `spawn_costs`) | faune propre à chaque lieu | listes par biome à la surface (`monsters`, `creatures` de `server/src/naissance.rs`) ; à Yomi, les listes et les coûts du Nether par contrée (`yomi_monsters`, `soul_room`, D12a) | `différent` : contrées de la surface moins nombreuses ; les créatures de Yomi arrivent lot par lot | ex. kamoshika des pentes, grues des marais, singes des onsen |
| Ambiance par biome (ciel, brouillard, sons, musique, particules) | atmosphère | non vérifié côté client (aucune lecture du biome hors écran F3, `client/src/hud.rs:515`) | `absent` | chants de cigales en été, brume des cèdres, lucioles des rizières |

## 4. Biomes de la surface

Densités d'arbres Minecraft lues dans `placed_feature/trees_*.json` (essais par chunk). Epicube, depuis D6a : chaque
biome boisé se partage en **bois** (`wood` et les `Wood` de `shared/src/gen.rs`) qui reprennent ces essais (`tries`, pour
10 000 colonnes) et ces mélanges d'arbres ; un arbre ne pousse ni sous le houppier d'un voisin planté avant lui, ni là
où le relief ne lui laisse pas sa place (`shaded`, `grow`). Un essai sur quatre-vingts d'un hinoki, d'un shirakaba, d'un
sugi ou d'un kusu donne un **arbre tombé** de son essence (`fallen_trees`, relu sur 18 blocs autour du chunk).

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `plains` | plaine ouverte, villages, chevaux | Plaine de susuki — bois « Plaine » (`OPEN_PLAIN`, D6a) : 0,05 essai par chunk, hinoki et grand hinoki (un sur trois), un nid de mitsubachi sur vingt arbres | `différent` : arbres, densité et nids de Minecraft ; pas de chevaux | — |
| `sunflower_plains` | variante fleurie, tournesols | pays « Plaine de himawari » : les touffes de himawari (une sur trois par chunk) et les fleurs de la plaine (E2c) | `identique` | « Plaine de himawari » : champs de tournesols de Hokuryū |
| `snowy_plains` | plaine gelée, igloos, villages enneigés | Pays de neige, bois « Champs de neige » (`SNOW_FIELD`, D6a) : 0,1 essai de sugi par chunk | `différent` : arbres et densité de Minecraft ; bloc de neige plein (pas de couche) ; le higuma y naît (1, par 1 ou 2, le second ourson) faute de mer gelée (D9h) | — |
| `ice_spikes` | pics de glace tassée | pays « Forêt de juhyō » (E2a) : neige, colonnes de glace tassée de 5 à 10 blocs (3 essais par tronçon) et flèches de 18 à 45 blocs (1 sur 60) — `gen::ice_features` (E2d) | `différent` : nos colonnes sont des disques qui s'amincissent, pas la forme de Minecraft | « Forêt de juhyō » : monstres de givre de Zaō, colonnes de glace |
| `desert` | sable, cactus, pyramides, villages, puits | Dunes — `shared/src/gen.rs:23`, `:103-107` | `différent` : 3 blocs de sable sans grès dessous, 1,6 cactus/chunk, pas de buissons morts ; l'usagi kin y naît (D9d) | — |
| `swamp` | eaux basses, nénuphars, sorcières, slimes | Marais de lotus — bois « Marais » (`MARSH`, D6a) : hinoki des marais, 2,1 essais par chunk, jusque sous deux cases d'eau | `différent` : arbres et densité de Minecraft, sans leurs lianes ; lotus 1 case sur 6 ; pas de cabane ni de couleur d'eau ; gama (10 sur 50, par 2 à 5) depuis D9i | — |
| `mangrove_swamp` | mangrove, vase, racines | Mangrove de hirugi (`HIRUGI_MANGROVE`, D6a), dans les contrées chaudes du marais de lotus : 25 essais par chunk, grand hirugi (85 %) et hirugi | `différent` : arbres, densité, sol de boue (quatre cases), racines (MangroveRootPlacer, boueuses dans la boue, tapis de mousse) et pousses pendues (0,14) de Minecraft ; pas de biome propre, ni grenouilles | « Mangrove d'Iriomote » : palétuviers hirugi, vase de lagune |
| `forest` | forêt tempérée de base, loups | Forêt mêlée (`MIXED_FOREST`, D6a), un cinquième de la forêt de cerisiers (`Biome::Forest`) : 10,1 essais par chunk, hinoki 72 %, shirakaba 20 %, grand hinoki 8 %, un nid sur 500 arbres | `différent` : arbres, proportions, densité et nids de Minecraft ; une tache de la forêt de cerisiers, sans arbres couchés ni litière de feuilles | — |
| `flower_forest` | fleurs variées (teintures), abeilles | pays « Jardin de Hitachi » : grandes fleurs et les onze fleurs du jardin, forêt mêlée (E2c) | `différent` : densité d'arbres de la forêt mêlée | « Jardin de Hitachi » : némophiles, azalées, pavots |
| `birch_forest` | bouleaux | Bois de shirakaba (`SHIRAKABA_GROVE`, D6a), un sixième de la forêt de cerisiers : 10,1 essais par chunk, des shirakaba, un nid sur 500 arbres | `différent` : arbre, densité et nids de Minecraft ; une tache de la forêt, pas un biome | « Forêt de shirakaba » (bouleaux blancs de Hokkaidō) |
| `old_growth_birch_forest` | bouleaux géants | Vieux bois de shirakaba (`OLD_SHIRAKABA_GROVE`, D6a), au cœur des bois de shirakaba : un arbre sur deux est un grand shirakaba (tronc de 5 à 13) | `différent` : arbres et densité de Minecraft ; une tache de la forêt, pas un biome | « Vieille forêt de shirakaba » |
| `dark_forest` | canopée fermée, champignons géants, manoirs | Bois sombre de keyaki (`KEYAKI_WOOD`, D6a), un huitième de la forêt de cerisiers : 16 essais par chunk, keyaki à tronc de quatre 62 %, hinoki 22 %, shirakaba 6 %, grand hinoki 2,5 % | `différent` : arbres, proportions et densité de Minecraft ; la part des champignons géants (7 %) reste nue ; ni manoir, ni biome propre | « Aokigahara, mer d'arbres » : sous-bois obscur où rôdent les monstres de jour |
| `pale_garden` | forêt pâle, créature « creaking » | Jardin pâle de yanagi (`YANAGI_GARDEN`, D6a), au cœur des plus grands bois sombres : 16 essais par chunk, des yanagi à tronc de quatre | `différent` : arbre et densité de Minecraft ; la haigoke, le cœur de kodama (D6f) et le kodama (D10o) y sont | « Jardin des brumes » : érables pâles, mousse pendante, kodama qui grince |
| `dappled_forest` (nouveau 26.x) | forêt d'automne orangée | Érablière rouge — bois « Érablière » (`KAEDE_WOOD`, D6a) : 6 essais par chunk, kaede rouges (44 %), orange (21 %) et dorés (13 %), quelques sugi | `différent` : arbres et densité de Minecraft, le rouge d'abord (Minecraft : l'orange) ; la part des arbres couchés reste nue ; pas de teinte d'herbe orange ni de buissons rouges | — |
| `cherry_grove` | cerisiers en altitude, pétales, abeilles | Bois de sakura (`SAKURA_GROVE`, D6a), près de la moitié de la forêt de cerisiers : 10,1 essais par chunk, des sakura, un nid sur vingt arbres ; pétales de sakura en touffes (D5c) | `différent` : arbre, densité et nids de Minecraft ; en plaine (pas en pente d'altitude) | — |
| `taiga` | conifères, loups, renards, baies | Forêt de cèdres — bois « Forêt de sugi » (`SUGI_FOREST`, D6a) : 10,1 essais par chunk, sugi (deux sur trois) et sugi élancé | `différent` : arbres, proportions et densité de Minecraft ; buissons de kokemomo un chunk sur 12 (D6g) ; kitsune roux (D9o) | — |
| `snowy_taiga` | conifères enneigés, igloos | Pays de neige, bois « Forêt de sugi enneigée » (`SNOWY_SUGI_FOREST`, D6a), quatre dixièmes du pays : 10,1 essais par chunk, sugi et sugi élancé | `différent` : arbres et densité de Minecraft ; buissons de kokemomo (D6g) ; un seul biome pour la plaine et la forêt enneigées | — |
| `old_growth_pine_taiga` | grands pins 2 × 2, podzol, rochers moussus | Vieille forêt de sugi élancés (`OLD_SLIM_FOREST`, D6a), par taches dans la forêt de cèdres : 10,1 essais par chunk, sugi géant élancé à tronc de quatre 30 %, sugi géant 2,6 %, sugi élancé 22,5 %, sugi 45 % | `différent` : arbres, proportions, densité, sol (podzol et terre stérile selon le bruit de surface) et podzol au pied des géants de Minecraft ; ni rochers moussus, ni biome propre | « Forêt de Yakusugi » : cèdres millénaires 2 × 2, sol d'aiguilles, rochers moussus |
| `old_growth_spruce_taiga` | grands épicéas 2 × 2 | Vieille forêt de sugi (`OLD_SUGI_FOREST`, D6a), par taches dans la forêt de cèdres : 10,1 essais par chunk, un sugi géant à tronc de quatre sur trois | `différent` : arbres, proportions, densité, sol (podzol et terre stérile selon le bruit de surface) et podzol au pied des géants de Minecraft ; ni biome propre | « Futaie de Yakusugi » (variante plus dense) |
| `savanna` | herbes sèches, acacias, chevaux, lamas | Savane de matsu (`MATSU_SAVANNA`, D6a), dans les contrées chaudes de la plaine de susuki : 1,1 essai par chunk, matsu (quatre sur cinq) et hinoki | `différent` : arbres, proportions et densité de Minecraft ; ni herbes sèches, ni biome propre, ni lamas | « Prairies d'Aso » : herbes hautes, pins parasols, chevaux sauvages |
| `savanna_plateau` | plateau de savane | pays « Caldera d'Aso » (E2a) ; animaux de son biome (E2f) : ferme, uma, roba, senzankō, kamoshika par 4 | `proche` : son bois et ses herbes sont ceux de la savane ; les arbres du plateau suivent nos règles | « Caldera d'Aso » |
| `windswept_savanna` | savane fracassée | pays « Hautes terres d'Aso » (E2a) ; animaux de son biome (E2f) : sol de terre aretsuchi, bancs de pierre et d'herbe (E2f) | `proche` : seuils de bruit refaits à la main ; pas de pierre en à-pic | « Hautes terres d'Aso battues des vents » |
| `windswept_hills` | collines rocheuses, émeraudes, lamas | Alpes — `shared/src/gen.rs:27`, `:95-100` | `différent` : massifs uniquement (masque > 0,55 et Y > 158), pas d'émeraude | — |
| `windswept_gravelly_hills` | collines de gravier | pays « Éboulis de Kamikōchi » (E2a) ; animaux de son biome (E2f) : gravier, pierre et herbe par taches (E2a), kamoshika par 4 à 6 | `proche` : seuils de bruit refaits à la main | « Éboulis de Kamikōchi » |
| `windswept_forest` | collines boisées | pays « Crêtes de pins tordus » (E2a) ; animaux de son biome (E2f) : herbe et bancs de pierre (E2f), pins, kamoshika par 4 à 6 | `proche` : seuils de bruit refaits à la main | « Crêtes de pins tordus » (matsu battus par le vent) |
| `jungle` | jungle dense (50 arbres/chunk), ocelots, perroquets, temples | Jungle de kusu (`KUSU_JUNGLE`, D6a), un tiers de la bambouseraie : 50,1 essais par chunk, kusu 30 %, buisson de kusu 45 %, kusu géant à tronc de quatre 15 %, grand hinoki 10 % | `différent` : arbres, proportions et densité de Minecraft ; ni lianes, ni cacaoyers, ni temples (le mejiro, perroquet, D9p, et le yamaneko, ocelot, D9q, naissent dans la bambouseraie) ; pas de biome propre | « Forêt de Yanbaru » : banians gajumaru, chat d'Iriomote, perroquets → ibis |
| `sparse_jungle` | lisière de jungle | pays « Lisière de Yanbaru » (E2a) ; animaux de son biome (E2f) : ferme et okami par 2 à 4, arbres clairsemés, bambou rare (E2c) | `proche` : pas de pastèques sauvages | « Lisière de Yanbaru » |
| `bamboo_jungle` | bambous, pandas, temples de jungle | Bambouseraie — bois « Bambouseraie » (`BAMBOO_GROVE`, D6a) : bambou 1 colonne sur 5 (≈ 51 touffes/chunk) ; les arbres de la lisière de jungle, 2,1 essais par chunk (kusu, buisson de kusu, grand hinoki) | `différent` : Minecraft y serre 30 essais par chunk dont 70 % de géants ; la bambouseraie reste claire, pour le thème ; pandas (poids 35, par 1 ou 2) depuis D9g | — |
| `badlands` | terre cuite en strates, or abondant, mines en surface | pays « Canyon de Shigaraki » (E2a) : sable rouge au bas, strates de terre cuite (nue, orange, jaune, brune, rouge, blanche, gris clair) au-dessus et jusqu'un peu sous la mer — `gen::band` ; senzankō seuls (E2c) | `différent` : strates à nous (paquets de trois couches et fines couches), pas d'or abondant ni de mines en surface | « Canyon de Shigaraki » : strates de terre cuite colorée, or affleurant |
| `eroded_badlands` | cheminées de fée | pays « Canyon de Shigaraki érodé » : cheminées de fée en strates jusqu'à 34 blocs — `gen::hoodoo` (E2c) | `différent` : forme des cheminées à nous | « Canyon de Shigaraki érodé » |
| `wooded_badlands` | plateau boisé de badlands | pays « Plateau de Shigaraki boisé » : herbe et terre aretsuchi sur le plateau, hinoki (5 essais par chunk, `SHIGARAKI_WOOD`) (E2c) | `différent` : pas de seuil de hauteur exact | « Plateau de Shigaraki boisé » |
| `meadow` | alpage fleuri, abeilles, villages | pays « Alpage de Kirigamine » : fleurs sauvages et fleurs de la plaine, herbes hautes (E2c) | `différent` : pas les fleurs propres à l'alpage ni ses ruches | « Alpage de Kirigamine » |
| `grove` | bosquet de sapins enneigés | pays « Bosquet de Hakkōda » (E2a) : neige sur terre, traînées de neige poudreuse (bande 0,45 à 0,58 d'un bruit lent, deux blocs au plus) — `gen::powder_band` (E2e) | `différent` : notre bruit n'est pas celui de Minecraft ; pas encore de renards des neiges ni de loups propres au bosquet | « Bosquet de Hakkōda » |
| `snowy_slopes` | pentes enneigées, chèvres, neige poudreuse | pays « Pentes de Hakuba » (E2a) : neige sur pierre, traînées de neige poudreuse (bande 0,35 à 0,6, deux blocs au plus) — `gen::powder_band` (E2e) | `différent` : les pentes raides ne passent pas encore à la pierre nue ; notre bruit n'est pas celui de Minecraft | « Pentes de Hakuba » : neige poudreuse, kamoshika (au lieu des chèvres) |
| `frozen_peaks` | sommets gelés, glace tassée | pays « Sommets gelés » (E2a) : neige et plaques de glace tassée (E2d) | `différent` : pas encore de neige poudreuse (E2e) | — |
| `jagged_peaks` | pics acérés enneigés | Alpes | `différent` : pas de pics dentelés (cat. 2) | — |
| `stony_peaks` | sommets de roche, calcite | pays « Pics de pierre » (E2a) : pierre nue veinée de calcite hokai-seki (E2d) | `différent` : nos veines sont des bandes inclinées refaites à la main ; la moitié des pics sont nos terres volcaniques | — |
| `river` | eau douce, saumons, argile, canne à sucre | lit de rivière sans biome — `shared/src/gen.rs:84-88` | `différent` : pas de faune ni de flore de rivière | — |
| `frozen_river` | rivière gelée | glace au niveau de la mer dans le Pays de neige — `shared/src/gen.rs:944` | `différent` : glace posée à la génération seulement | — |
| `beach` | sable, tortues | rivage de sable quand le sol est à ≤ 1 bloc de la mer — `shared/src/gen.rs:901`, `:910-916` | `différent` : pas un biome ; les umigame y naissent (D9f) | — |
| `snowy_beach` | plage enneigée | rivage de sable même en zone froide | `différent` : pas de neige sur la plage | — |
| `stony_shore` | côte rocheuse | pays « Falaises de Tōjinbō » (E2a) : pierre nue, aucun animal (E2f) | `identique` au thème près | « Falaises de Tōjinbō » : orgues de basalte en bord de mer |
| `ocean` | mer, épaves, ruines | pays « Mer intérieure de Seto » : gravier, kelp (1 colonne sur 5), amamo (1 sur 3, grand 3 fois sur 10), saba, sake et ika (E2f) — `gen::sea_plants` | `proche` : nos densités, pas les comptes de Minecraft ; épaves et ruines viennent avec les structures (E6, E7) | « Mer intérieure de Seto » |
| `deep_ocean` | mer profonde, monuments | pays « Fosse du Japon » : kelp, amamo souvent grand (8 fois sur 10) (E2f) — `gen::sea_plants` | `proche` : le Ryūgū-jō s'y dresse (E7b) | « Fosse du Japon » |
| `warm_ocean` | coraux, poissons tropicaux | pays « Récifs d'Okinawa » : sable, récifs de sango (E2a), amamo dru (1 sur 2), umi-hotaru, pas de kelp, poissons tropicaux (E2f) — `gen::sea_plants` | `proche` : nos densités | « Récifs d'Okinawa » |
| `lukewarm_ocean` | mer tiède | pays « Mer du Kuroshio » : sable, kelp (1 sur 6), amamo dru, umi-hotaru (E2f) — `gen::sea_plants` | `proche` : nos densités | « Mer du Kuroshio » |
| `deep_lukewarm_ocean` | mer tiède profonde | pays « Fosse du Kuroshio » : kelp, amamo dru et souvent grand, umi-hotaru (E2f) — `gen::sea_plants` | `proche` : nos densités | « Fosse du Kuroshio » |
| `cold_ocean` | mer froide, ruines froides | pays « Mer du Japon » : gravier, kelp dense (1 sur 4), amamo plus rare (1 sur 4), sake (E2f) — `gen::sea_plants` | `proche` : nos densités ; ruines froides avec les structures (E6) | « Mer du Japon » |
| `deep_cold_ocean` | mer froide profonde | pays « Fosse du Japon nord » : kelp dense, amamo rare et souvent grand (E2f) — `gen::sea_plants` | `proche` : nos densités | « Fosse du Japon nord » |
| `frozen_ocean` | banquise, icebergs, ours | pays « Mer d'Okhotsk » (E2a) : eau gelée en surface, gravier au fond, icebergs (E2d) | `différent` : pas d'ours blanc | « Mer d'Okhotsk » : glaces dérivantes (ryūhyō) de Shiretoko |
| `deep_frozen_ocean` | banquise profonde | pays « Fosse d'Okhotsk » : gravier sous la banquise, ni kelp ni amamo, icebergs (E2d) (E2f) — `gen::sea_plants` | `proche` : pas d'ours blanc sur la glace | « Fosse d'Okhotsk » |
| `mushroom_fields` | île sans monstres, vaches-champignons | pays « Île des shiitake » : kinshi, champignons géants (un par chunk, `SHIITAKE_ISLAND`), aucun monstre, koke-shika seuls (E2c) ; plus rare que nos bruits ne la feraient | `différent` : densités de champignons à nous | « Île des shiitake » : champignons géants, ushi-kinoko (vache-champignon), aucun yōkai |

En plus chez Epicube (pas de modèle Minecraft) : **Terres volcaniques** (basalte, sources chaudes, lave,
`shared/src/gen.rs:36`, `:979-985`).

## 5. Grottes et biomes souterrains

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Grottes « fromage » (`cave_cheese`, grandes salles) | exploration, minage | génération 2 : grandes salles plus nombreuses en profondeur, en étages (bruit de couche), à plus de 8 blocs du sol — `gen::cave_deep` | `différent` : nos propres bruits et seuils | — |
| Spaghetti 2D / 3D (tunnels où deux bruits valent ~0) | longues galeries | tunnels là où abs(n1) < 0,12 et abs(n2) < 0,12 — `shared/src/gen.rs:166-172` | `différent` : rareté non modulée (MC : 0,75/1/1,5/2), pas de rugosité des parois | — |
| Nouilles (`noodle`, Y −60..320) | boyaux très fins | génération 2 : boyaux de 4 à 384 (MC −60 à 320) — `gen::cave_deep` | `identique` (hauteurs) ; bruit à nous | — |
| Piliers (`pillars`) | colonnes dans les salles | génération 2 : bruit étiré en hauteur et bruit de rareté qui laissent la pierre dans les grandes salles — `gen::pillar` | `différent` : nos propres seuils | « Piliers de stalagmites » géants |
| Entrées de grottes vers la surface (`cave_entrance`) | accès aux grottes | zones où un bruit 2D > 0,5 laissent percer — `shared/src/gen.rs:124-126`, `:959-966` | `identique` | — |
| Carver `cave` (vers, proba 0,15/chunk, jusqu'à 14 départs, Y ≤ 180) et `cave_extra_underground` (0,07, Y ≤ 47) | tunnels anciens | génération 2 : départs à 8 chunks à la ronde, salle ronde une fois sur 4, tunnels de 84 à 112 pas qui se fendent, plancher de −1 à −0,4 — `shared/src/anagura.rs` | `identique` (règles et chiffres) ; tirages à nous | « boyaux de taupe » |
| Carver `canyon` / ravins (proba 0,01/chunk, épaisseur 0–6, ×3 en hauteur) | ravins à ciel ouvert | génération 2 : ravin d'un chunk sur cent, Y 74..131 (MC 10..67), parois en gradins (largeur qui change une hauteur sur trois) — `anagura::canyon` ; la génération 1 garde ses ravins de bruit | `identique` (règles et chiffres) | — |
| Lichen lumineux (`glow_lichen`) | lumière naturelle des grottes | mousse lumineuse 1 plafond sur 70 — `shared/src/gen.rs:1021-1025` | `identique` | — |
| `lush_caves` (humidité ≥ 0,7, profondeur 0,2–0,9) | mousse, azalées, baies lumineuses, axolotls | grottes moussues : humidité ≥ 0,7, profondeur 0,2 à 1 (génération 2) ; mousse, satsuki, lianes hozuki, fuki et akita-buki, argile et mares, ōsanshōuo | `différent` : pas de plafonds de mousse ni de fleur à spores | — |
| `dripstone_caves` (continentalité ≥ 0,8) | spéléothèmes, eau/lave goutte à goutte | grottes à concrétions : continentalité ≥ 0,8, profondeur 0,2 à 1 ; roche de shōnyū, concrétions, grandes concrétions (10 à 48 essais/chunk, cônes de rayon 2 à 6) — `gen::big_dripstones` ; funayurei 95 | `différent` : grandes concrétions dans leur chunk, sans vent ni émoussement ; pas de surplus de cuivre (E4) | — |
| `deep_dark` (érosion la plus basse, tout au fond) | sculk, gardien aveugle, cités anciennes | gouffre de Kurayami : érosion < −0,375, 128 blocs sous le sol au moins ; aucun monstre — `gen::kurayami_decor` | `différent` : sasayaki-goke par plaques ; la cité vient avec E8 | « Gouffre de Kurayami » : mousse des murmures qui alerte un gardien aveugle |
| `sulfur_caves` (nouveau 26.x : côtes/intérieur, érosion haute, vallées) | soufre, sources, pointes de soufre | grottes d'iō : bizarrerie −1,1..−0,85, continentalité −0,19..0,55, érosion ≥ 0,45, profondeur 0,2 à 1 ; iō-ishi et shinsha à parts égales, iō-toge, mares sur funki-ishi ; iō-mochi 100 (2 à 4) — `gen::io_decor` | `différent` : pas de brume ni d'eau verte, pas de source enracinée | « Grottes d'iō » : soufre jaune, sources fumantes comme à Owakudani |
| Sculk (`sculk_vein`, `sculk_patch_deep_dark` 256/chunk) | détection du bruit | sasayaki-goke au sol et au plafond, veines de sasayaki, mimi-goke 1 %, sakebi-goke 0,4 % (appellent Kuraoni), haha-goke 0,3 % | `différent` : plaques par bruit, pas de charges | « Mousse des murmures » |

## 6. Minerais

Chiffres Minecraft : `placed_feature/ore_*.json` (tirages par chunk, plage Y, loi) et `feature/ore_*.json`
(taille, `discard_chance_on_air_exposure`). Epicube : appels de `vein` — `shared/src/gen.rs:1135-1144`
(tirages, plage Y, « milieu » = loi triangulaire, « bas » = biaisée vers le bas, taille = pas de la marche
aléatoire, timidité).

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Charbon `ore_coal_lower` (20, trapèze Y 0..192, taille 17, timide 0,5) + `ore_coal_upper` (30, uniforme Y 136..320, taille 17) | combustible, torches | génération 2 : les deux placements, Y 64..256 et 200..383 — `gen::ORES` ; génération 1 : 60 filons en marche au hasard | `identique` (placements, forme d'amas, timidité) | — |
| Fer `ore_iron_middle` (10, trapèze Y −24..56, taille 9) + `ore_iron_small` (10, uniforme −64..72, taille 4) + `ore_iron_upper` (90, trapèze Y 80..384, taille 9) | outils, armures | génération 2 : les trois placements — `gen::ORES` | `identique` | — |
| Cuivre `ore_copper` (16, trapèze Y −16..112, taille 10 ; 20 en grottes à concrétions) | cuivre, paratonnerre | génération 2 : akagane, 16 amas de 10, de 20 dans les grottes à concrétions — `gen::ORES` ; veines géantes d'akagane — `gen::ore_vein` | `identique` | « Akagane » (cuivre rouge) : toitures vert-de-gris des temples |
| Or `ore_gold` (4, trapèze Y −64..32, taille 9, timide 0,5) + `ore_gold_lower` (0–1, Y −64..−48) | or, objets dorés | génération 2 : les deux placements — `gen::ORES` | `identique` | — |
| Or des badlands `ore_gold_extra` (50, uniforme Y 32..256) | or abondant en surface | génération 2 : 50 amas de 9 de 96 à 320 dans les trois canyons de Shigaraki — `gen::ORES` | `identique` | (vient avec le Canyon de Shigaraki) |
| Redstone `ore_redstone` (4, uniforme Y −64..15, taille 8) + `ore_redstone_lower` (8, trapèze −96..−32, taille 8) | circuits | génération 2 : reiseki, les deux placements — `gen::ORES` | `identique` | — |
| Lapis `ore_lapis` (2, trapèze Y −32..32, taille 7) + `ore_lapis_buried` (4, uniforme −64..64, timide 1,0) | teinture bleue, enchantement | Gunjō : 2 filons de 7 en trapèze de 32 à 96, 4 de 7 uniformes de 0 à 128 qui ne touchent pas l'air (`shared/src/gen.rs`, D5d) | `identique` (aux filons en marche au hasard près, comme les autres minerais) | « Gunjō » : pigment bleu des peintures de temple |
| Diamant `ore_diamond` (7, trapèze −144..16, taille 4, timide 0,5) + `_medium` (2, Y −64..−4, taille 8) + `_large` (1 chunk sur 9, taille 12, timide 0,7) + `_buried` (4, taille 8, timide 1,0) | matériau le plus fort | génération 2 : les quatre placements — `gen::ORES` ; génération 1 : 2 filons | `identique` | — |
| Émeraude `ore_emerald` (100 tirages, taille 3, trapèze −16..480, montagnes seulement) | monnaie des villageois | génération 2 : **maizōkin** (koban enfouis, rend un koban), 100 amas de 3 de 48 à 544 dans les monts, l'alpage, le bosquet, les pentes, les pics, le bois de sakura — `shared/src/maizokin.rs`, `gen::ORES` | `identique` | « Maizōkin » : l'or caché des seigneurs dans la roche des monts |
| Gravier `ore_gravel` (14, toute la hauteur, taille 33) | gravier, silex | génération 2 : 14 amas de 33 de 0 à 383 — `gen::ORES` | `identique` | — |
| Terre `ore_dirt` (7, Y 0..160, taille 33) | terre | génération 2 : 7 amas de 33 de 64 à 224 — `gen::ORES` | `identique` | — |
| Argile `ore_clay` (46 dans les grottes moussues, taille 33) | argile, briques | génération 2 : 46 amas de 33 dans les grottes moussues — `gen::ORES` | `identique` | « Argile de Bizen » (poterie) |
| Pierre infestée `ore_infested` (14, Y −64..63, montagnes) | piège à poissons d'argent | 14 filons de 9 dans la pierre et l'ardoise des Alpes, de 0 à 128 (D10j) | `identique` | « Pierre à mukade » : un mille-pattes en surgit quand on la casse |
| Minerais de la roche sombre (`deepslate_*_ore`) | variante profonde, plus dure | le minerai garde la roche sombre — `shared/src/gen.rs:257-258` | `identique` | — |
| Timidité à l'air (`discard_chance_on_air_exposure`) | minerais rares cachés des grottes | `shy` (diamant 0,5) — `shared/src/gen.rs:237-256` | `identique` | — |
| Quartz du Nether `ore_quartz_nether` (16, taille 14) + deltas (32) | quartz, comparateurs | minerai de sekiei : 16 amas de 14 de 10 à 117, 32 dans les coulées — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) | `identique` (génération 2) | minerai de sekiei |
| Or du Nether `ore_gold_nether` (10, taille 10) + deltas (20) | pépites d'or | or de Yomi : 10 amas de 10 de 10 à 117, 20 dans les coulées — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) ; génération 1 : 9 tirages de 6 | `identique` (génération 2) | — |
| Débris antiques `ore_ancient_debris_large` (1, trapèze Y 8..24, taille 3, caché) + `_small` (1, Y 8..119, taille 2, caché) | matériau ultime | sable de fer (satetsu) : un amas de 3 de 8 à 24 en triangle et un de 2 de 8 à 119, jamais à l'air — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) | `identique` (génération 2) | — |
| Magma `ore_magma` (4, Y 27..36, taille 33) | sol brûlant, colonnes de bulles | roche ardente : 4 amas de 33 de 27 à 36 — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) | `identique` | « Roche ardente » près de la mer de lave de Yomi |
| Sable des âmes `ore_soul_sand` (12, Y 0..31, taille 12) | sol lent | 12 amas de 12 de 0 à 31 dans la vallée des âmes — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) | `identique` (génération 2) | — |
| Pierre noire `ore_blackstone` (2, Y 5..31, taille 33) + gravier du Nether (2, Y 5..41) | pierre de construction du Nether | sumi-ishi (2 amas de 33 de 5 à 31) et gravier (2 de 33 de 5 à 41) partout ; amas de basalte (75) et de sumi-ishi (25) dans les coulées (ReplaceBlobs) — génération 2 — `meido::ores` (`shared/src/meido.rs`, E8c) | `identique` (génération 2) | — |

## 7. Structures

### 7a. Placement

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `random_spread` par set (espacement / séparation / sel propres, ex. villages 34/8, pyramides 32/8, manoirs 80/20) | densité réglée par type, jamais deux trop proches | génération 2 : les vingt ensembles de Minecraft (villages 34/8, tombes du désert 32/8, manoirs 80/20 triangulaire, palais de Ryūgū 32/5 triangulaire, torii en ruine 40/15…) et les sanctuaires d'Epicube (28/8), avec leurs fréquences (avant-postes 0,2, trésors 0,01, mines 0,004) — `shared/src/haichi.rs` (`SETS`, `potential`, `is_start`, `starts_in`) ; la génération 1 garde sa grille de 160 blocs | `identique` : nos tirages, pas ceux de Minecraft | — |
| `exclusion_zone` (avant-postes à ≥ 10 chunks des villages) | éviter les conflits | `Set::exclusion` (avant-postes, 10 chunks des villages) — `haichi::is_start` | `identique` (la yagura des rōnin s'y bâtit, E6d) | — |
| `concentric_rings` (128 forts, 1ᵉʳ anneau à 32 chunks, biomes préférés) | forts à chercher | `haichi::rings` : 128 positions, 3 puis 6, 10, 15, 21, 28, 36 et 9 par anneau, glissées vers une terre à 112 blocs | `identique` (le Chika-jingū s'y bâtit depuis E7a) | — |
| Vérification du biome au point de départ (`biomes`) | structures adaptées au lieu | le pays du chunk de départ — `structures::make_layout` (villages : plaines, tournesols, prairie, savane, plaines enneigées, taïga, désert) | `identique` | — |
| Vérification du terrain (hauteur projetée, `start_height`) | pas de structure en l'air | génération 2 : au plus bas des quatre coins pour les ouvrages d'une pièce (`getLowestY`), au sol pour le village ; aucune pente refusée, le terrain épouse | `identique` | — |
| Assemblage jigsaw (pools, taille 2 à 20, rayon 80 ou 116) | villages et donjons variés | `haichi::assemble` : connecteurs face à face, quatre quarts de tour, réservoirs pondérés et repli, profondeur 6 et rayon 80 pour le village, pièces rigides au sol sous leur connecteur ; le village : place du puits, rues (droite, courte, coudes, carrefour, T), culs-de-sac et torii, maisons, champs, lanternes — `structures::VILLAGE_PLAN` | `identique` : la mécanique ; les pièces sont les nôtres | — |
| Le terrain qui épouse les pièces (`Beardifier`, `beard_thin`) | pas de maison sur pilotis ni dans la pente | `structures::beard` : sous une pièce rigide le sol affleure son plancher, autour il s'en rapproche sur six blocs ; avant la végétation, et les arbres évitent les ouvrages | `différent` : la colonne est remontée ou creusée après le relief, pas la densité | — |
| Monstres propres à la structure (`spawn_overrides` : forteresse, monument, cabane, avant-poste) | gardiens attitrés | la forteresse de Yomi, dans ses pièces (`shared::toride::inside`, `yomi_monsters` de `server/src/naissance.rs`, D12a, D12h) ; la cabane de la yamauba (`structures::in_hut`, E6c) ; la yagura des rōnin, dans toute sa boîte, le nobushi seul, à 8 au plus de lumière des blocs (`structures::in_outpost`, E6d) | `identique` : et le Ryūgū-jō, sous l'eau, le shachihoko seul (`structures::in_monument`, E7b) | zones où n'apparaissent que les gardiens du lieu |
| Structure identique quel que soit l'ordre des chunks | cohérence multijoueur | chaque chunk relit les structures qui le touchent (`structures::near_chunk`), assemblées d'après la seule graine | `identique` | — |

### 7b. Ouvrages de la surface (Overworld)

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `village_plains` (plaines, prairie) | commerce, lits, nourriture | Village des plaines (génération 2) : assemblé par pièces autour de la place du puits et de son bonsho, rues, maisons minka tournées vers elles, champs, lanternes, torii au bout des rues ; un villageois par futon, un Nio près du bonsho — `shared/src/structures.rs` (`VILLAGE_PLAN`, `Style::Plains`), `server/src/village.rs`, `server/src/mobs/nio.rs` | `différent` : une seule maison (avec son métier) par style, là où Minecraft en a une vingtaine ; pas d'enclos à bêtes | — |
| `village_desert` | village du désert | « Village des dunes de Tottori » : maisons de grès à toit plat crénelé, puits et rues de grès lisse, champs de blé — `Style::Desert` | `différent` : mêmes pièces que les plaines, aux matériaux du désert | « Village des dunes de Tottori » : maisons de terre, puits couvert |
| `village_savanna` | village de savane | « Village d'éleveurs d'Aso » : bois de matsu, toits de chaume — `Style::Savanna` | `différent` : pas d'enclos ni de bêtes | « Village d'éleveurs d'Aso » |
| `village_snowy` | village enneigé | « Village de gasshō-zukuri » : grands toits de chaume en mains jointes, poteaux de sugi, champs de kabu et de soja — `Style::Snowy` | `différent` : une seule forme de maison | « Village de gasshō-zukuri » (Shirakawa-gō, toits de chaume) |
| `village_taiga` | village de taïga | « Village de bûcherons de Kiso » : sugi, toits lestés de pierres moussues — `Style::Taiga` | `différent` : une seule forme de maison | « Village de bûcherons de Kiso » |
| `desert_pyramid` (désert ; 4 coffres, 9 TNT sous une plaque) | trésor piégé | Tombe kofun du désert (génération 2, ensemble des tombes du désert 32/8) : tertre de sable, couloir, 4 coffres autour d'une dalle, 9 charges en carré dessous, sable à fouiller dans le tertre — `structures::kofun` | `identique` : le tertre kofun remplace la pyramide | — |
| `jungle_pyramid` (jungle, bambous ; fils, 2 distributeurs, énigme de 3 leviers, 2 coffres) | trésor piégé | Temple moussu (génération 2, jungle et bambouseraie) : corde tendue et 2 distributeurs de flèches, coffre au fond ; une cache derrière une niche : 3 leviers, le levier du milieu l'ouvre si le premier reste levé (lanterne hitodama, poussoir gluant) ; second coffre — `structures::temple`, `temple_cache` | `différent` : un seul piège à fil (Minecraft en a deux), énigme à notre façon | — |
| `swamp_hut` (marais ; sorcière, chat noir) | sorcière, chaudron | « Cabane de la yamauba » (ensemble des cabanes 32/8, marais) : planches de sugi sur quatre pilotis, porche, toit de chaume, établi et chaudron ; la yamauba et un neko tout noir y naissent avec elle et restent ; dans la cabane, seule la yamauba naît (`structures::hut`, `residents`, `in_hut`) | `identique` | « Cabane de la yamauba » sur pilotis, avec un bakeneko |
| `igloo` (neige ; sous-sol secret, villageois zombie) | abri, secret de guérison | « Kamakura » (ensemble des kamakura 32/8 ; plaines enneigées, taïga enneigée, pentes enneigées) : dôme de neige, tunnel, fenêtres de glace, futon, établi, four ; une sur deux a sa cave : trappe, puits à échelle de 12 à 33 cases, salle de pierre moussue (alambic, chaudron, coffre à la pomme dorée), deux geôles à barreaux avec un villageois et un tsukimono (`structures::kamakura`) | `différent` : l'alambic est vide (pas de fiole de faiblesse), pas de panneaux | « Kamakura » : hutte de neige à cave secrète |
| `mansion` (forêt sombre, jardin pâle ; espacement 80/20) | gros donjon de surface | « Yashiki hanté d'Aokigahara » (E6f, ensemble 80/20 triangulaire, forêt sombre et jardin pâle) : plan tiré de sa graine, quatre à six cases de huit blocs de côté, deux ou trois étages tous reliés à l'échelle de corde, poteaux de keyaki, shikkui blanc, shoji, toits de tuiles, fondations de pierre ; salles : passage, chambre, bibliothèque, réserve, dojo, geôle (deux kesaran), salle aux toiles, oratoire, et une salle secrète murée ; sanzoku (deux au dojo, parfois ailleurs) et onmyoji (oratoire, parfois bibliothèque) ; coffres `LOOT_MANSION` (tsuna, pommes dorées, rekōdo, armures, houe de diamant, gabarit du shikigami) — `structures::yashiki`, `yashiki_plan` | `différent` : plan par cases et non par couloirs, moins de sortes de salles (Minecraft en a une soixantaine), ni statues ni salles à pièges | — |
| `pillager_outpost` (fréquence 0,2, hors des villages) | pillards, raids | « Yagura des rōnin » (E6d) : tour de guet (socle de pierre, étages de shirakaba, poteaux de keyaki, plate-forme et coffre `LOOT_OUTPOST` : dokyu, vivres, keyaki, matériel d'archer, makimono, gabarits de la sentinelle, horagai à l'un des quatre airs calmes), deux à quatre abords (cages du Nio, cage de deux kesaran, jinmaku, makiwara, tas de bois), dans les pays de l'avant-poste ; le Nio de la cage n'est pas fabriqué ; seul le nobushi y naît (un sur seize est chef, sa hata donne le mauvais présage) — `structures::yagura`, `yagura_pieces`, `in_outpost` | `identique` : une seule forme de tour, des abords posés autour d'elle plutôt qu'assemblés par plaques | — |
| `ruined_portal` (standard) | obsidienne, or, accès rapide au Nether | Torii en ruine (génération 2, ensemble 40/15, tous les pays) : cadre d'obsidienne toujours incomplet, un sur vingt géant ; sol de roche de Yomi qui s'éclaircit en s'éloignant, roche ardente, une case de lave (roche ardente au froid et sous l'eau), pierre moussue ; éclats d'obsidienne, blocs d'or, coffre au butin de l'or (`LOOT_RUIN` : obsidienne, silex, pépites, briquet, armes, outils et armures d'or, pomme dorée, bajo d'or, cloche, pomme divine) ; gravier à fouiller dessous — `structures::ruin_piece`, `ruin_column` | `différent` : pas d'obsidienne pleureuse (le bloc manque), un dessin de cadre (et sa forme géante) au lieu de treize, jamais couché | — |
| `ruined_portal_desert` / `_jungle` / `_swamp` / `_mountain` / `_ocean` | variantes selon le lieu | Sortes du torii en ruine (`RuinKind`) selon le pays : ensablé au désert (une ou deux cases sous le sable), envahi de mousse et de lianes à la jungle, à demi noyé au marais, pris dans la montagne dans sa poche d'air (ou posé dessus), englouti au fond de la mer ; ailleurs à la surface ou sous terre dans sa poche d'air ; à la surface, posé là où trois coins touchent le sol — démo `torii:<sorte>` | `identique` | — |
| `mineshaft` (fréquence 0,004/chunk) | rails, coffres, araignées de grotte | Galeries de mine (E7h, génération 2, un chunk sur 250, partout) : salle de départ au sol de terre (7 à 12 de côté, 4 à 9 de haut) et ses sorties ; couloirs de 3 × 3 de deux à quatre sections de cinq (le plus long qui tient), poteaux de kakine et poutre de planches tous les cinq, embranchements, suite tout droit ou en coude ; carrefours (un sur quatre à deux étages), descentes de cinq ; huit pièces de profondeur, 80 blocs du départ, jamais deux pièces l'une dans l'autre ; un couloir sur trois a ses rails (sept sur dix), un sur vingt-trois est un repaire de jorōgumo (toiles, stèle) ; un daihachi à malle une fois sur cent par section, au butin de la mine ; un plancher de planches au-dessus du vide ; tout le réseau descend sous la mer (son haut au moins 10 sous elle) — `shared/src/kozan.rs` ; génération 1 : les anciennes galeries (`gen::mineshaft`) | `identique` (au plan près des pièces) | — |
| `mineshaft_mesa` (badlands, bois sombre, affleure) | mine en surface | « Galeries de Shigaraki » (E7h) : les mêmes galeries en keyaki sous les badlands, la salle de départ entre la mer et 20 blocs au-dessus, si bien qu'elles affleurent aux falaises — `kozan::plan` | `identique` | — |
| `stronghold` (128 forts en anneaux, portail de l'End à 12 cadres) | chemin vers l'End | « Chika-jingū » (E7a, génération 2) aux 128 places des anneaux, enfoui entre 60 et 30 blocs sous la mer (`shared/src/jingu.rs`) : quadrillage de neuf cases sur neuf, un arbre de couloirs de trois de large tiré au hasard puis élagué à trente ou quarante-huit cases ; pierre taillée fendue, moussue, parfois habitée d'ishi-mushi ; croisements à fontaine, à pilier et à réserve, geôles aux portes de fer, couloirs à coffre, bibliothèque de rouleaux à balcon (sept fois sur dix) ; salle du portail au bout d'un seul couloir : estrade, bassin de lave, douze daiza tournés vers le centre (un œil sur dix), stèle d'ishi-mushi ; coffres `LOOT_CORRIDOR`, `LOOT_CROSSING`, `LOOT_LIBRARY` | `différent` : un seul niveau et des pièces à nous (pas d'escalier en colimaçon au départ, pas de « cinq voies »), la bibliothèque n'a qu'une taille | — |
| `ancient_city` (sombres profondeurs, Y −27) | butin rare, gardien | « Cité de Kurayami » (E7c, génération 2, ensemble 24/8, là où la case de départ, à la cote 37, est du gouffre de Kurayami) : voûte creusée sur 80 blocs de côté, le grand Ōmon d'ardoise scellée sur son estrade (masque d'oni sculpté, sasayaki-goke sous l'arche, sakebi-goke qui appellent Kuraoni, haha-goke), deux avenues, seize parcelles (maisons d'ardoise aux feux d'onibi, tours crénelées, himuro de glace tassée, ruines, jardins de sasayaki-goke), mousse par plaques, bougies ; coffres `LOOT_CITY` (hibiki, Marche furtive, éclat et rekōdo, pomme divine, gabarits de la garde et du silence, jambières enchantées) et `LOOT_ICEBOX` ; aucun monstre n'y naît — `shared/src/kurayami.rs` | `différent` : un plan à nous, d'un seul tenant (pas de pièces assemblées), pas de salles de signal ni de mécanisme caché | « Cité engloutie de Kurayami » |
| `trial_chambers` (34/12, Y ≤ −20, taille 20) | épreuves de combat, clés, coffres-forts | « Dōjō des épreuves » (E7d, génération 2, ensemble 34/12, plancher entre les cotes 24 et 44, partout sauf dans le gouffre de Kurayami) : grande salle d'ōya-ishi aux piliers sculptés et aux ampoules d'akagane, estrade et autel du kamaitachi, deux coffres scellés et deux maudits, deux coffres d'entrée ; quatre couloirs au plafond d'akagane ; quatre salles d'épreuves (corps à corps, archers, petits, archers lents), deux autels, un coffre scellé et un maudit, un coffre de vivres — `shiren::dojo` | `différent` : un plan fixe à nous et non assemblé par pièces, ni pièges ni pots | « Dōjō des épreuves » : sceaux d'épreuve qui libèrent des vagues d'adversaires |
| `trail_ruins` (taïga, jungle ; enfouies Y −15) | archéologie, poteries | « Relais de poste enseveli » (E7g, génération 2, ensemble 34/8 ; taïgas, vieilles forêts de shirakaba, jungle) : le pied de la tour 15 blocs sous la surface ; tour de guet de briques de doro ceinte de bandes de raku, comblée de gravier, sa tête au ras du sol ; deux à quatre chemins de gravier bordés de briques vers des maisons écroulées (sol de raku en damier, murs écornés) pleines de terre et de gravier ; un gravier sur quatre à fouiller (ruines des pistes, la table rare une fois sur vingt-trois) — `shared/src/shukuba.rs` | `différent` : un plan tiré au sort (tour, chemins, maisons) au lieu des gabarits jigsaw ; la table rare n'est pas plafonnée | — |
| `abandoned_camp` (nouveau 26.x, 18 variantes forestières, 37/8) | petit campement à piller | « Campement de rōnin abandonné » (génération 2, ensemble 37/8, forêts et taïgas) : irori éteint sur la terre battue, deux troncs couchés, tente de toile brune et son coffre (`LOOT_CAMP` : pain, charbon, fil, flèches, torches, silex, koban, casque de cuir, katana de fer, makimono), tonneau, botte de paille — `structures::camp` | `différent` : le contenu de Minecraft n'est connu que par les noms de ses pools ; un seul campement, sans arbres propres | — |
| `monument` (mer profonde ; gardiens, éponges, or) | donjon marin | « Ryūgū-jō » (E7b, génération 2, ensemble des monuments 32/5 en mer profonde, tout le pourtour en eau) : plancher 24 blocs sous la mer, enceinte crénelée de pierre de Ryūgū et sa porte, deux ailes aux éponges gorgées d'eau, donjon de trois étages de briques, toits et chambre murée de pierre sombre autour de huit blocs d'or, lanternes de Ryūgū ; trois o-shachihoko ; seul le shachihoko y naît — `structures::ryugu`, `in_monument` | `différent` : un palais d'un seul tenant à nous, et non les pièces du monument | — | « Ryūgū-jō » : palais englouti du roi dragon, gardé par des umibōzu |
| `ocean_ruin_cold` / `ocean_ruin_warm` | ruines sous-marines | « Torii engloutis » (E7f, génération 2, ensemble 20/8) : pierres d'ishigaki moussues et fendues dans les mers froides et tempérées, sagan dans les chaudes et tièdes ; trois fois sur dix le grand sanctuaire (estrade, piliers du haiden, mur du fond, bouts de toit, torii au pilier cassé, deux tōrō), entouré neuf fois sur dix de quatre à huit petites ruines sur les huit places voisines ; sinon une petite ruine seule (cinq à huit de côté, murs usés, torii, tōrō, piliers ou autel) ; chacune au plus bas du fond sous ses coins, à demi enfouie ; intégrité 0,9 et 0,8 ; gravier ou sable à fouiller (tables des ruines froides et chaudes) ; coffres underwater_ruin_small et _big (la carte au trésor une fois sur deux, canne et makimono enchantés) ; funayurei dans les ruines — `shared/src/minasoko.rs` | `identique` (formes propres au thème) | — |
| `shipwreck` / `shipwreck_beached` | épaves, cartes au trésor | « Épave de kitamaebune » (E7e, génération 2, ensemble des épaves 24/4) : dans toutes les mers, posée à la hauteur moyenne du fond, ou échouée sur les plages, enfouie à mi-hauteur sous le plus bas du sable (moins 0 à 2) ; vingt façons au fond (droite, couchée ou retournée ; entière, proue ou poupe brisée en dents de scie ; avec son mât et sa voile de bandes de coton ; intacte ou rongée d'un bloc sur quatre), onze sur la plage ; coque en bois tiré parmi six essences, château de poupe, gouvernail, étrave, deux écoutilles, cale pleine d'eau sous la mer ; trois coffres aux tables de Minecraft : vivres à la proue (`nanpa::LOOT_SUPPLY`), carte et trésor à la poupe (`LOOT_MAP` : la carte au trésor, `LOOT_TREASURE`), et le gabarit maki-e de la côte — `shared/src/nanpa.rs` | `différent` : une seule coque dessinée (Minecraft a un gabarit par variante) ; ni pomme de terre empoisonnée ni ragoût suspect (le nabe tient la place du ragoût) | — |
| `buried_treasure` (fréquence 0,01, plages) | trésor des cartes | « Coffre des wakō » (E7e, génération 2, un chunk sur cent, au bloc 9, 9 du chunk, sur les plages) : enterré au bas du sable, posé sur la pierre ou le grès, le vide autour bouché de sable (de grès s'il n'a rien dessous) ; butin de buried_treasure (cœur de la mer, fer, or, poudre, koban, diamant, perles de Ryūgū, armure de cuir ou katana de fer, poisson cuit) ; la carte au trésor de l'épave (`ezu::TREASURE`) se trace vers le plus proche à 50 chunks, à l'échelle 1:2, avec l'aperçu des eaux et la croix rouge — `shared/src/nanpa.rs`, `server/src/ezu.rs` | `identique` | — |

### 7c. Petits ouvrages posés par la décoration

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| `monster_room` (10 essais/chunk + 4 profonds ; il faut 1 à 5 ouvertures sur une grotte ; 2 coffres max, stèle zombie/squelette/araignée) | donjon à stèle | Tanière : salle 7 × 7 × 5 de pierre moussue, stèle, 2 coffres, 1 chunk sur 14, Y 16..99 (MC −48..35) — `shared/src/gen.rs:1107-1131` | `différent` : posée même loin de toute grotte, toujours 2 coffres | — |
| `amethyst_geode` (1 chunk sur 24, Y −58..30, 4 couches dont 8,3 % d'améthyste bourgeonnante, fissure 95 %) | cristaux qui repoussent | Géode : basalte + cristal + vide, rayon 5–7, 1 région de 16 chunks sur 3,3 (≈ 1/53 chunks), Y 12..96 (MC −52..32) — `shared/src/gen.rs:312-320`, `:1031-1051` | `différent` : 2× plus rare, pas de cristal qui pousse, pas de fissure ; la couche de calcite (hōkai-seki) y est depuis D7b | — |
| `fossil_upper` / `fossil_lower` (1 chunk sur 64) | os, décor, charbon/diamant | « Os de dragon » (E7g, génération 2, un chunk sur 64) : une échine et ses côtes ou un crâne de blocs d'ossements, tourné au hasard, un sur dix manquant ; en haut (cotes 64 à 127) un bloc voisin sur dix devient du charbon, en bas (0 à 56) du diamant ; jamais plus de quatre os à l'air — `shukuba::fossil` | `différent` : deux formes dessinées au lieu de huit gabarits ; tient dans son chunk | — |
| `desert_well` (1 chunk sur 1 000 dans le désert) | eau en désert, archéologie | Puits du désert (génération 2, un chunk du désert sur mille, sur le sable) : bassin de grès, eau en croix, margelle, quatre piliers, toit de demi-dalles ; deux cases de sable à fouiller sous l'eau (table du puits) — `structures::desert_well` | `identique` | — |
| `iceberg_packed` (1/16) / `iceberg_blue` (1/200), `blue_ice` | glace, navigation | icebergs de glace tassée au centre d'un tronçon sur 16 des mers d'Okhotsk, cœur de glace bleue 1 fois sur 12 (≈ 1/192) — `gen::ice_features` (E2d) | `différent` : forme refaite à la main, l'iceberg reste dans son tronçon | « Ryūhyō » (glaces dérivantes) |
| `ice_spike` (3/chunk) | pics de glace | — | `absent` | (vient avec la Forêt de juhyō) |

## 8. Dimensions

### 8a. Le Nether ↔ Yomi

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Portail : cadre d'obsidienne, intérieur 2..21 × 3..21 (`PortalShape`) | accès | torii — `server/src/realms.rs:27-71` | `identique` | — |
| Allumage (briquet, boule de feu, feu) | ouvrir le portail | briquet — `server/src/realms.rs:73-88` | `différent` : boule de feu et propagation du feu non vérifiées | — |
| Temps de passage 80 ticks (4 s) en survie | éviter les passages involontaires | `VEIL_TIME = 4.0` — `server/src/realms.rs:14` | `identique` | — |
| Échelle des coordonnées 1:8 (`coordinate_scale 8`) | voyage rapide | `YOMI_SCALE = 8` — `server/src/realms.rs:16`, `server/src/lib.rs:2161-2162` | `identique` | — |
| Recherche du portail d'arrivée : rayon 128 côté surface, 16 côté Nether | relier deux portails | rayon 16 dans les deux sens — `server/src/realms.rs:132` | `différent` : à la surface on recrée un torii là où MC aurait trouvé l'ancien | — |
| Portail créé s'il n'y en a pas (cadre 4 × 5, plateforme) | ne jamais rester bloqué | `server/src/realms.rs:158-178` | `identique` | — |
| Portail qui s'éteint si le cadre est cassé | règle du cadre | `veil_holds` — `server/src/realms.rs:90-98`, `server/src/sim.rs:82-87` | `identique` | — |
| Hauteur logique 128, plafond | monde fermé | `YOMI_TOP = 127` — `shared/src/gen.rs:59` | `identique` | — |
| Roche-mère du sol et du plafond (dégradé sur 5 blocs) | bornes | génération 2 : pleine en 0 et 127, puis 80, 60, 40, 20 % — `meido::bedrock` (`shared/src/meido.rs`, E8b) | `identique` (génération 2) | — |
| Mer de lave (`sea_level 32`, lave jusqu'à Y 31) | danger, paysage | génération 2 : le vide sous 32 est de lave — `meido::LAVA_SEA` (E8b) | `identique` (génération 2) | — |
| L'eau s'évapore (`water_evaporates`) | règle propre | `server/src/lib.rs:2326-2327` | `identique` | — |
| Les lits explosent (puissance 5, avec feu) | règle propre | futon : explosion de puissance 5, avec le feu, hors de la surface — `sleep` de `server/src/lib.rs` ; la natte goza s'y défait sans exploser | `identique` | — |
| Ancre de réapparition (`respawn_anchor_works`) | réapparaître dans le Nether | — | `absent` | « Lanterne d'ancrage » (tōrō d'âmes) chargée de pierres d'âme |
| Lave rapide (`fast_lava` : 10 ticks au lieu de 30, coule sur 7 blocs au lieu de 3) | danger accru | lave 4× plus lente que l'eau et 3 blocs partout — `server/src/sim.rs:76-78`, `:116` | `différent` : même vitesse et portée dans les deux mondes | — |
| Temps fixe, pas de lumière du ciel, pas de cycle | ambiance | `is_day` faux hors surface — `server/src/sim.rs:20-22` | `identique` | — |
| Boussole et horloge folles | règle propre | — (pas d'objet boussole/horloge) | `absent` | (vient avec les objets) |
| Piglins zombifiés sortant des portails de la surface | menace près des portails | — | `absent` | « Gaki » (spectres affamés) qui franchissent les torii |
| `nether_wastes` | contrée de base | Landes de braise ; génération 2 : au plus proche climat (0, 0), sable des âmes et gravier au bord de la lave — `meido::biome`, `meido::surface` (E8b) | `partiel` : relief et sols ; le décor (feu, braise, champignons, minerais, sources) est fait (E8c) | — |
| `crimson_forest` | champignons géants rouges, hoglins | Bois de higanbana ; génération 2 : (0,4, 0), mousse pourpre, taches de bloc de reishi et de roche nue — E8b | `partiel` : relief et sols ; champignons géants (8 par étage), végétation (6 par étage) et shidare-zuru des plafonds (E8c) | — |
| `warped_forest` | forêt bleue, endermen | Bois d'asagi (génération 2, `Yomi::Warped`) : (0, 0,5 ; écart 0,375), mousse asagi, bloc de reishi asagi, yūrei seuls — E8b | `partiel` : relief, sols et créatures ; champignons géants (8), végétation (5), pousses (4) et nejire-zuru (E8c) | « Bois d'asagi » |
| `soul_sand_valley` | sable des âmes, feu d'âme, fossiles, ghasts | Vallée des âmes ; génération 2 : (0, −0,5), sols et plafonds de sable et de terre des âmes, gravier au bord de la lave — E8b | `partiel` : relief et sols ; feu des âmes, piliers de basalte et amas de sable des âmes (E8c) ; fossiles avec E8d | — |
| `basalt_deltas` | basalte, magma, cubes de magma | Coulées de basalte ; génération 2 : (−0,5, 0 ; écart 0,175), plafonds de basalte, sols de basalte et de sumi-ishi, gravier au bord de la lave — E8b ; créatures du Nether (yōgan-nuppeppō 100, ōkubi 40) | `partiel` : relief et sols ; deltas de lave bordés de roche ardente (40 par étage), petites et grandes colonnes de basalte, amas (E8c) | — |
| `fortress` (set commun 27/4 avec les bastions, poids 2/5) | stèles, verrues, squelettes noirs | Forteresse de Yomi — `shared/src/toride.rs` (D12h) : régions de 27 chunks, 4 de séparation, forteresse 2/5 (les bastions 3/5, forteresse à leur place dans les coulées de basalte) ; quatorze pièces aux poids et limites de NetherFortressPieces, 5 essais par sortie, 30 de profondeur, 112 blocs de portée, sorties tirées dans le désordre, hauteur 48-70 ; kuro-renga, palissades, piles jusqu'à la roche ; stèle de wanyūdō au trône, reishi sur sable des âmes, puits de lave, coffres des tournants (1/3, table nether_bridge) | `différent` : plan des pièces propre au jeu (mêmes tailles et sorties) ; le jardin a une porte de côté au lieu d'une galerie haute | — |
| `bastion_remnant` (poids 3/5) | or, butin, piglins brutes | Onigashima en ruine — `shared/src/onigashima.rs` (D12i) : 3 régions sur 5, à 33, quatre formes (logis, étables, trésor, pont), sumi-ishi usé, coffres aux quatre tables du bastion, gardes posés à la naissance (inoshishi-bito, musha, yama-inoshishi), stèles de yōgan-nuppeppō au trésor | `différent` : plan en quatre formes propres au jeu, pas les gabarits jigsaw de Minecraft | « Onigashima en ruine » : château des oni plein d'or |
| `nether_fossil` (2/1, vallée des âmes) | décor d'os | fossiles de la vallée des âmes (génération 2) : une place tous les deux chunks, sol cherché en descendant d'une hauteur tirée de 32 à 120 (souvent aucun), squelette d'os à demi enfoui (échine, côtes en arceaux, crâne) de six formes, tourné — `meido::fossil` (E8d) | `partiel` : formes propres au jeu au lieu des quatorze gabarits | — |
| `ruined_portal_nether` | portail en ruine côté Nether | torii en ruine de Yomi (génération 2) : un par région de 40 chunks (15 d'écart), hauteur IN_NETHER (poche d'air de 32 à 100 une fois sur deux, sinon 27-29 ou 29-100), cadre d'obsidienne incomplet, un sur vingt géant, sol de roche de Yomi et de roche ardente bordé de sumi-ishi et de briques de sumi-ishi, case de lave, pied qui descend, or, éclats, coffre des ruines — `meido::ruin_at`, `meido::place_ruin` (E8d) | `identique` (génération 2) : formes du cadre propres au jeu, comme à la surface | torii en ruine dans Yomi |
| Glowstone au plafond | lumière, poudre | grappes de braise qui pendent des plafonds (GlowstoneFeature : 1500 essais, 10 + 0 à 9 par chunk) — `meido::glowstone` (E8c) | `identique` (génération 2) | — |

### 8b. L'End ↔ Takamagahara (Zénith)

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Accès : fort + 12 cadres + yeux de l'Ender (perle + poudre de blaze) | quête de fin de jeu | génération 2 (E7a) : l'Œil de Ryūjin (perle + cristal de braise) lancé file vers le Chika-jingū le plus proche (douze blocs dans sa direction, huit plus haut, 80 ticks, retombe quatre fois sur cinq) ; douze yeux dans les douze daiza ouvrent la porte de lune ; elle ne se fabrique plus — `shared/src/jingu.rs`, `server/src/ryujin_me.rs` ; la génération 1 garde la porte fabriquée | `identique` (génération 2) | — |
| Arrivée sur une plateforme d'obsidienne 5 × 5 en (100, 49, 0) | début du combat | génération 2 : plate-forme d'obsidienne de 5 × 5 en (100, 48, 0), trois cases d'air au-dessus, arrivée en (100, 49, 0) — `travel` de `server/src/lib.rs` (E9a) | `identique` (génération 2) | — |
| Piliers d'obsidienne : 10, rayon 42, hauteur 76 + 3×i, rayon 2 + i/3, 2 en cage | cristaux qui soignent le boss | 8 piliers, rayon 42, sommets vers Y 80 à 92 (MC : 76 à 103), rayon ≈ 2,4 — `shared/src/gen.rs:725`, `:751-764`, `:836-843` | `différent` : 8 au lieu de 10, aucune cage, tous du même rayon (MC 2 à 5) | — |
| Cristaux qui soignent le dragon (1 PV / 10 ticks = 2 PV/s) | rendre le combat tactique | 2 PV/s tant qu'un cristal brille — `server/src/mobs.rs:1104-1105` | `identique` | — |
| Portail de sortie actif seulement après la victoire | pas d'échappatoire | porte de lune de retour au centre dès la génération — `shared/src/gen.rs:847-851` | `différent` : on peut repartir sans combattre | — |
| Passerelles de l'End (jusqu'à 20, en cercle à 96 blocs, une par victoire) vers les îles extérieures (> 1 024 blocs) | exploration d'après-boss | vingt portes célestes à 96 blocs, une par victoire (`ryujin::gateways`) ; génération 2 : elles mènent à 1024 blocs dans leur direction, sur la plus haute terre trouvée en revenant puis en repartant par pas de 16 (un îlot sinon), une porte du retour dix blocs au-dessus — `takama::exit_target`, `use_far_gateway` de `server/src/realms.rs` (E9a) | `identique` (génération 2) : la porte lointaine ramène sur l'île du Ryūjin plutôt qu'à la porte d'où l'on vient | — |
| Îles extérieures (au-delà de 64 chunks, bruit < −0,9) | exploration lointaine | génération 2 : la hauteur des îles d'EndIslandDensityFunction (île centrale qui descend de 8 par case de 8 blocs, îles semées une case de 16 sur cent au-delà de 64 chunks, chacune de sa pente), densité interpolée sur des cellules de 8 × 4 × 8 avec les glissements du haut (dès 56) et du bas (sous 32) — `shared/src/takama.rs` (E9a) | `identique` (génération 2) | — |
| Cités de l'End (20/11 triangulaire, highlands) et navires (élytres, tête de dragon) | butin final | une pagode à 3 étages, coffre avec la robe hagoromo — `shared/src/gen.rs:766-823` | `différent` : une seule, à position fixe | — |
| Chorus (plante + fruit qui téléporte à ±8 blocs, 16 essais) | nourriture, téléportation | glycine céleste (décor) ; la pêche céleste téléporte à ±8, 16 essais, mais vient des coffres — `shared/src/gen.rs:864-881`, `server/src/realms.rs:211-227` | `différent` : la plante ne donne pas le fruit | — |
| Hauteur de l'End (0..256) | volume | génération 2 : les hauteurs de Minecraft (île centrale vers 60, dessous vers 12) — `shared/src/takama.rs` | `identique` (génération 2) | — |
| `the_end` (île centrale) | arène | génération 2 : à moins de 64 chunks, l'île de la densité de Minecraft (≈ 100 blocs de rayon) — `shared/src/takama.rs` | `identique` (génération 2) | — |
| `end_highlands` / `end_midlands` / `end_barrens` / `small_end_islands` | biomes des îles extérieures | génération 2 : hautes terres célestes, terres célestes, terres célestes nues, îlots célestes selon la hauteur des îles au milieu de la case de 16 (0,25 / −0,0625 / −0,21875) ; glycines (0 à 3 par chunk) et portes du retour (1 sur 700) des hautes terres, îlots flottants (1 sur 14, de 55 à 70) — `takama::biome`, `takama::generate` (E9a) | `identique` (génération 2) | « Hautes terres célestes »… |
| `the_void` | biome vide | — | `absent` | « Vide céleste » (pour le monde plat du même nom) |

## 9. Météo

Tout est absent chez Epicube (`docs/monde.md:156` : « Pas de météo »).

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Pluie : délai 12 000–180 000 ticks, durée 12 000–24 000 (`RAIN_DELAY`, `RAIN_DURATION`) | ambiance, pêche, cultures | — | `absent` | « Tsuyu » : pluies de saison, gouttes sur les toits de tuiles |
| Orage : délai 12 000–180 000, durée 3 600–15 600 (`THUNDER_*`) | danger, sommeil de jour | — | `absent` | « Raijin » : orage où tonnent les tambours du dieu |
| Foudre : 1 chance sur 100 000 par chunk et par tick d'orage ; paratonnerre ; piège à chevaux squelettes ; nettoie le cuivre frappé | feu, transformations de créatures | `server/src/meteo.rs` (`lightning`), l'akagane frappé remis à neuf avec 3 à 5 chemins autour (D4c), le hiraishin le plus proche à 128 blocs, sinon une créature sous le ciel à 3 blocs (D4d, `server/src/akagane.rs`) | `identique` | éclair de Raijin, « paratonnerre de cuivre » sur les pagodes |
| Neige qui tombe là où la température < 0,15 (altitude comprise) | hiver, montagnes | — | `absent` | « Yuki » : neige poudreuse des Alpes japonaises |
| Accumulation de couches de neige (règle `max_snow_accumulation_height`, 1 par défaut, jusqu'à 8) | paysage qui change | — | `absent` | couches de neige qui s'empilent sur les toits |
| Gel de l'eau en glace (`shouldFreeze`, 1 essai sur 48 par chunk et par tick) | lacs gelés | — | `absent` | étangs gelés des jardins |
| Biomes sans pluie (désert, savane, badlands, Nether, End) | climat lisible | — | `absent` | — |
| Pluie qui éteint le feu et les créatures en flammes, remplit les chaudrons | interactions | — | `absent` | pluie qui remplit les tsukubai (bassins de pierre) |
| Ciel assombri par l'orage (apparition de monstres et sommeil possibles de jour) | danger de jour | — | `absent` | — |
| Commande `/weather` | contrôle | — | `absent` | `/meteo` |

## 10. Jour, nuit et lune

| Élément Minecraft (nom interne) | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Jour de 24 000 ticks (20 min) | rythme de jeu | `DAY_SECONDS = 600` — `shared/src/lib.rs:26`, `server/src/lib.rs:2864` | `identique` | — |
| Partage jour/nuit (sommeil possible dès le tick 12 542 = 52,3 % du cycle) | moment des monstres | `is_day` : ≈ 52,1 % de jour — `server/src/sim.rs:20-22` | `identique` | — |
| Sommeil : tous les joueurs (règle à 100 %), aucun monstre à 8 blocs, passe au matin | sauter la nuit | un seul joueur suffit, sans contrôle des monstres — `server/src/lib.rs:2263-2280` | `différent` | — |
| Phases de lune : 8, une par jour (`MoonPhase`, `PHASE_LENGTH 24000`) | rythme sur 8 jours | — (une lune fixe, `client/src/atlas.rs:845`) | `absent` | « Tsukimi » : 8 phases, pleine lune de la fête des lunes |
| Luminosité de la lune par phase (1, 0,75, 0,5, 0,25, 0, …) | nuits plus ou moins noires | — | `absent` | — |
| Effets de la phase (slimes des marais plus nombreux à la pleine lune, difficulté locale) | variété des nuits | — | `absent` | yōkai plus nombreux les nuits de pleine lune |

---

## Ordre de travail proposé

Les lots sont classés par dépendances : on fixe d'abord les fondations (hauteurs, graine, générateur),
puis ce qui s'appuie dessus. Changer la génération change les mondes : prévoir dès le lot 0 un
**numéro de version de génération** dans la sauvegarde pour garder les anciens chunks intacts.

| Lot | Contenu | Dépend de | Effort |
|---|---|---|---|
| 0. Fondations | niveau de la mer à 127 (MC 63) ; graine 64 bits jusque dans la génération ; version de génération dans la sauvegarde ; roche-mère en dégradé sur 5 blocs | — | petit |
| 1. Générateur 3D | bruits à gradient nommés ; 6 bruits climatiques (continentalité, érosion, crêtes, température, humidité, profondeur) ; splines offset/factor/jaggedness ; densité 3D interpolée 4 × 8 × 4 ; règles de surface à épaisseur variable ; aquifères locaux et barrières ; lave sous MC −54 | 0 | gros |
| 2. Biomes | choix au plus proche voisin climatique, biomes en 3D par quarts, mélange des frontières ; températures (avec altitude), précipitations, teintes d'herbe/feuillage/eau ; puis les familles manquantes : océans (9), montagnes (6), forêts (8), chaudes (savane, jungle, badlands : 9), froides (4), côtes (2), champignons | 1 | gros |
| 3. Grottes | piliers, nouilles sur toute la hauteur, carvers (vers, ravins à 1 %) ; biomes souterrains par climat (moussues, concrétions) ; Gouffre de Kurayami et Grottes d'iō | 1, 2 | moyen |
| 4. Minerais et décoration | étapes de décoration et graine par élément ; distributions MC exactes (charbon, fer, or, reiseki, diamant) ; cuivre, ruri, hisui, argile, pierre à mukade ; blobs de roche ; veines géantes ; sources ; lacs de lave ; disques ; rochers moussus | 1, 2 | moyen |
| 5. Météo, ciel, lune | pluie, orage, foudre, neige et gel par température, accumulation ; 8 phases de lune ; sommeil multijoueur avec contrôle des monstres | 2 (températures) | moyen |
| 6. Placement des structures | sets à espacement/séparation/sel par type, exclusion, anneaux ; assemblage jigsaw ; terrain qui épouse (beardifier) ; zones de gardiens | 1 | moyen |
| 7. Structures de surface | 4 variantes de villages + plan jigsaw, avant-postes et raids, cabane de la yamauba, kamakura, yashiki hanté, puits, os de dragon, campement, relais enseveli, variantes de torii en ruine | 2, 6 | gros |
| 8. Structures souterraines et marines | Chika-jingū (forts + accès au Zénith), Dōjō des épreuves, Cité de Kurayami, Ryūgū-jō, torii engloutis, épaves, trésors des wakō, ryūhyō ; galeries et géodes aux chiffres MC | 2, 3, 6 | gros |
| 9. Yomi complet | dégradé de roche-mère, lave à Y 31, lave rapide (10 ticks, 7 blocs), recherche des torii à 128, Bois d'aoi-onibi, Onigashima, cristal de braise en minerai, magma, pierre noire, ancre d'âmes, densité des forteresses MC | 6 | moyen |
| 10. Zénith complet | 10 piliers dont 2 en cage, plateforme d'arrivée, portail de retour après victoire, 20 portes célestes, îles extérieures à 1 024 blocs avec leurs 4 biomes, pagodes multiples, glycine qui donne la pêche | 8 (Chika-jingū) | moyen |
| 11. Types de monde et bordure | monde tatami (plat) et préréglages, grand archipel, monde des kami (amplifié), monde d'un seul pays ; kekkai (bordure réglable) | 1, 2 | moyen |

---

## Sources vérifiées

- Minecraft : `data/minecraft/worldgen/{biome,structure,structure_set,placed_feature,feature,carver,noise_settings,world_preset,flat_level_generator_preset}`, `data/minecraft/dimension_type/*.json`, `data/minecraft/tags/worldgen/biome/has_structure/*.json`, `net/minecraft/server/level/ServerLevel.java` (météo, foudre, neige), `net/minecraft/world/level/MoonPhase.java`, `world/level/dimension/DimensionType.java`, `world/level/border/WorldBorder.java`, `world/level/portal/{PortalShape,PortalForcer}.java`, `world/level/block/BedBlock.java`, `world/level/biome/{Biome,OverworldBiomeBuilder}.java`, `world/level/levelgen/feature/EndSpikeFeature.java`, `world/level/levelgen/NoiseRouterData.java`, `world/level/dimension/end/EnderDragonFight.java`.
- Epicube : `shared/src/{gen,structures,chunk,seed,lib,craft,util}.rs`, `server/src/{world,village,realms,sim,mobs,lib,chat,mods}.rs`, `client/src/{hud,atlas}.rs`, `docs/monde.md`.
- Non vérifié : allumage du torii autrement qu'au briquet ; fréquence réelle des grottes moussues ; taille de l'île centrale de l'End ; contenu exact du `abandoned_camp` (lu seulement par les noms de ses pools).

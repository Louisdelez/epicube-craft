# 02. Les chunks cubiques (lots C)

> La Terre fait près de 20 000 blocs du fond des fosses au sommet de l'Everest, et 6 378 km du centre à la surface. Une colonne fixe de 384 blocs ne peut pas suivre. Le monde doit devenir une pile de cubes de 16 × 16 × 16, chargés seulement autour des joueurs, vers le haut comme vers le bas.
>
> C'est le plus gros chantier du plan. Il touche **tous** les mondes, mais le Japon, les USA et la Suisse ne doivent pas changer d'un bloc. Constats relevés au commit `da81a319`, le 21 décembre 2026. Rien n'est programmé.

## 1. Ce qui est déjà prêt

| Déjà fait | Où |
|---|---|
| La tranche de 4 096 blocs (16³) en palette : c'est déjà un chunk cubique, rangé dans une colonne | `shared/src/tranches.rs:16-27` |
| Le client maille et éclaire déjà par tranche (`SECTIONS = H/16`, masque de tranches) | `client/src/lumiere.rs:8`, `client/src/gfx.rs:154` |
| Des numéros de blocs sur 32 bits | `shared/src/blocks.rs:8` |
| Seuls les chunks modifiés sont sauvegardés ; les autres sont régénérés | `server/src/world.rs:1533`, `docs/serveur.md:214` |
| Des marques de format et de génération dans la sauvegarde | `server/src/world.rs:84-86`, `:870-890` |
| Les empreintes qui figent le relief des pays | `shared/tests/empreinte_japon.rs`, `shared/tests/empreinte_generation.rs`, `shared/src/usa/empreinte.rs:203` |

## 2. Ce qui ne l'est pas

| Constat | Ampleur |
|---|---|
| La hauteur est une constante : `chunk::H = 384`, la mer à 120 | `shared/src/chunk.rs:7-13` ; 52 fichiers importent `H`, dont 102 usages dans `gen.rs` |
| Le chunk est une colonne indexée `(y × 16 + z) × 16 + x` | `shared/src/chunk.rs:16` |
| La clé d'un chunk est `(i32, i32)`, sans hauteur | 292 lignes dans 88 fichiers (`[0] >> 4`, `[2] >> 4`) |
| Des bornes « `y < 0` » ou « `>= H` » | 43 lignes, 18 fichiers ; `384` ou `383` écrits en dur : 52 lignes |
| La lumière du ciel monte la colonne jusqu'à `H` | `server/src/lumiere.rs:74`, `client/src/mesh.rs:550`, `client/src/relight.rs:13-25` |
| Le réseau envoie une colonne entière : `Chunk { cx, cz, data }` | `shared/src/proto.rs:684`, vue circulaire en X et Z (`server/src/lib.rs:7930-8110`) |
| Une sauvegarde est un fichier par colonne, `c_{x}_{z}.bin`, la colonne entière | `server/src/world.rs:986` |
| Un chunk tout juste généré est marqué modifié quand on le peuple (villageois, coffres) | `server/src/world.rs:1108-1266` |
| L'origine flottante ne déplace pas Y | `client/src/lib.rs:4400` |

## 3. Comment on s'y prend

**Un seul moteur.** On ne fait pas un second moteur pour la planète. Tous les mondes passent aux chunks cubiques. Les mondes plats gardent leurs limites (de 0 à 384) dans leur fiche (`terre::Fiche`, qui a déjà `plafond`) ; la planète n'en a pas.

**La clé d'un cube** : `(monde, face, cx, cy, cz)` en `i32`. Les mondes plats n'ont qu'une face.

**Les pays générés comme avant.** Les générateurs du Japon, des USA et de la Suisse produisent toujours une colonne de 384 blocs. Un adaptateur la découpe en 24 cubes. Leur code ne change pas, et leurs empreintes non plus.

**La lumière du ciel sans monter jusqu'au plafond.** Chaque colonne garde son **toit**, c'est-à-dire la hauteur du premier bloc opaque. Il vient du générateur, puis est corrigé par les joueurs, et il est envoyé avec les cubes. Au-dessus du toit, c'est le plein jour. En dessous, la lumière se propage dans les cubes chargés, comme aujourd'hui dans la colonne.

**Le réseau** envoie des cubes, et la vue devient une **sphère** autour du joueur, pas un cylindre. Un cube entièrement plein ou entièrement vide pèse quelques octets.

**La sauvegarde** garde la **différence** de chaque cube avec ce que le générateur aurait donné : la liste des blocs changés, ou le cube entier s'il en a beaucoup. Chaque cube note sa version de génération. Pour la planète, on range tout dans une petite base clé → valeur, et non dans un fichier par cube : les cubes touchés y sont des millions, éparpillés. Pour les mondes plats, le format d'aujourd'hui reste lisible et se convertit au premier chargement.

**Ne marquer « modifié » que ce qu'un joueur a changé.** Peupler un chunk neuf (bêtes, coffres) ne doit plus forcer sa sauvegarde entière. Sur une planète, ce serait des téraoctets.

**L'origine flottante en 3D**, Y compris.

## 4. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **C1** | Figer : empreinte de la Suisse comme celles du Japon et des USA ; un vieux monde de chaque pays mis de côté pour l'essai d'ouverture | — | l'essai échoue si l'on change un seul bloc exprès, dans chacun des trois pays |
| **C2** | Le cube : type `Cube` de 16³ (palette des tranches), clé `(monde, face, cx, cy, cz)`, adaptateur colonne → 24 cubes | C1 | empreintes identiques ; un cube vide ou plein pèse moins de 16 octets en mémoire |
| **C3** | Le serveur : stockage, chargement et génération par cube, vue en sphère, limites de hauteur lues dans la fiche du monde | C2 | une partie complète au Japon, aux USA et en Suisse, avec des essais existants tous verts |
| **C4** | Le réseau : messages de cubes, du toit des colonnes et de leur déchargement ; nouvelle version du protocole | C3 | un client et un serveur échangent des cubes ; une vieille version de client est refusée proprement |
| **C5** | Le client : maillage et lumière par cube, toit des colonnes, origine flottante en 3D | C4 | photos identiques, au pixel près, à celles d'avant sur dix vues de référence des trois pays |
| **C6** | La sauvegarde : différences par cube, versions, base clé → valeur pour la planète ; lecture et conversion des vieux mondes | C3 | un vieux monde s'ouvre, se convertit et se rouvre identique ; un cube cassé puis reposé à l'identique ne pèse plus rien |
| **C7** | Retirer `H` du code de jeu : les 52 fichiers lisent les limites de leur monde, plus de `384` écrit en dur | C3, C5 | un essai refuse `chunk::H` et `384` hors de l'adaptateur des pays ; un monde d'essai sans limite descend à −100 000 et monte à +100 000 |
| **C8** | Mesures : mémoire, temps de génération, débit réseau, images par seconde, avant et après | C5, C6 | pas plus lent qu'avant sur la vue la plus chargée de chaque pays ; chiffres écrits dans cette fiche |

**À la fin de C8**, le joueur des pays ne voit aucune différence, et le moteur sait gérer un monde sans plafond ni plancher. La mini-planète de [la fiche 01](01-mini-planete.md) passe alors aux cubes à son tour (une ligne dans sa fiche de monde).

## 5. Où on en est (21 décembre 2026)

**Ce qu'on a choisi en route.**
- **Des colonnes de cubes clairsemées.** Un `Chunk` reste une colonne (clé `(cx, cz)`), mais il ne garde que ses cubes chargés : `bas` (le rang du premier) et `presents` (lesquels sont là). Une colonne de pays commence au cube 0 et les a tous les 24 : pour elle, rien ne change. Les cubes d'un monde sans bornes s'y rangent à n'importe quelle hauteur. Limite connue : entre deux cubes chargés, la colonne garde un rang (vide) par cube manquant. Un joueur ne charge que les cubes autour de lui, donc c'est sans effet en jeu, mais il faudra le mesurer en C8 avec plusieurs joueurs à des hauteurs très différentes.
- **La face de la planète reste dans `cx`.** Les six faces sont déjà côte à côte en X (`mini`). La clé d'un cube est donc `(monde, cx, cy, cz)`.
- **Le cube** (`shared/src/cube.rs`) : uniforme (16 octets en mémoire, 6 sur le disque) ou plein. Il voyage dégonflé (deflate) au-delà de 64 octets.
- **Une fenêtre de 384 blocs.** Le client garde toute sa mécanique de colonnes de 24 cubes (maillage, lumière, physique). Dans un monde sans bornes, il la place autour du joueur (`cube::fenetre`), comme l'origine flottante en X et Z, et redemande tout quand il en sort. Sur la mini-planète et dans les pays, la fenêtre va de 0 à 384.
- **Le toit** de chaque colonne est envoyé avant ses cubes (`ServerMsg::Toit`). Au-dessus, c'est le plein ciel. Le maillage du client (`mesh.rs`) et sa lumière bloc par bloc (`relight.rs`) ne le font pas descendre plus bas, même au-dessus d'un cube absent.
- **La sauvegarde** d'un monde cubique est une base clé → valeur en journal (`<monde>cubes.base`, `server/src/cubes.rs`). Chaque cube y garde sa différence avec le générateur : une courte liste de blocs, ou le cube entier au-delà de 600. Un cube redevenu identique au générateur est effacé.

| Lot | État |
|---|---|
| C1 | Fait. Empreinte de la Suisse ; un vieux monde de chaque pays dans `server/tests/vieux-mondes/` (`vieux_mondes_essais.rs`). |
| C2 | Fait. Le cube et l'adaptateur colonne → 24 cubes. |
| C3 | Fait pour les mondes cubiques. Le serveur charge, génère (par lots dans le pool) et sauve par cube. La vue est une sphère, mesurée de nouveau quand le joueur bouge de plus de quatre blocs. Les pays restent en colonnes entières. |
| C4 | Fait. Protocole 63 : `Cube`, `CubesOublies`, `Toit`. |
| C5 | Fait, sauf l'origine en Y, écrite mais pas encore essayée dans un monde sans bornes. Les photos de la mini-planète en cubes sont identiques à celles en colonnes (4 vues). |
| C6 | La base est faite. Les vieux mondes plats ne sont pas convertis : ils restent dans leur format, toujours lisible. |
| C7 | En partie. Le cœur du monde serveur (blocs, parures, eau gardée, écrits, sauvegarde) n'a plus de bornes dans un monde cubique : un essai pose et relit à −100 000, à 150 et à +100 000 (`un_monde_sans_bornes_va_de_moins_a_plus_cent_mille`). Ce qui cherche le dessus d'une colonne part du haut de ses cubes chargés (`World::haut`). Le critère d'origine (« plus de `H` hors de l'adaptateur ») ne tient plus avec la fenêtre : `H` y reste la hauteur de la fenêtre du client et de la colonne des pays. Restent des bornes de jeu liées aux 384 blocs (exploits de hauteur, plafond des croisées, arbres et lianes qui poussent), justes tant que la planète tient dans la fenêtre. |
| C8 | Mesuré sur la mini-planète (`cube::tests::mesures_c8`, et en jeu), voir le tableau ci-dessous. |

**La mini-planète est passée aux cubes** (`terre::CUBIQUE_PLANETE`), avant C7 : ses photos ne bougent pas, et elle tient dans la fenêtre de 0 à 384.

**Mesures de C8** (mini-planète, graine 7, 1 734 colonnes, 41 616 cubes, dont 96 % uniformes) :

| | En colonnes | En cubes |
|---|---|---|
| Envoyé au joueur pour toute la planète | 0,50 Mo | 0,88 Mo : 0,77 Mo de cubes et 0,11 Mo de toits emballés. Les 27 982 cubes d'air au-dessus du toit ne partent pas. |
| Préparation de l'envoi | 57 ms | 127 ms |
| Génération | 0,41 ms par colonne | la même : les cubes sont découpés dans la colonne générée, gardée en cache |
| Mémoire d'un cube uniforme | — | 16 octets (`Cube`) ; une colonne garde en plus 24 octets de `presents` et, chez le client, son toit (1 Ko) |
| Images par seconde à l'entrée, pendant l'arrivée | 120 | 85 à 100 |
| Vue complète à l'entrée / après une téléportation | 2 s / aussitôt | 2 s / aussitôt |
| Photos (4 vues) | référence | moins de 0,3 % de pixels différents, autant qu'entre deux photos des colonnes : la case visée et sa bulle |

Avant ces deux retouches (toit emballé, ciel pas envoyé), l'envoi pesait 3,05 Mo, dont 1,78 Mo de toits bruts. Ce qui reste en plus vient surtout des 13 600 messages de cubes, chacun avec ses coordonnées. On pourra les grouper par colonne si le débit compte à taille réelle.


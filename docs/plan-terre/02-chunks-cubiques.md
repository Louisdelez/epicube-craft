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

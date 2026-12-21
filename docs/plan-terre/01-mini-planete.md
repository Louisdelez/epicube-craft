# 01. La mini-planète (lots P)

> Avant de toucher à la vraie Terre, on prouve l'idée sur une planète de 150 m de rayon : on en fait le tour à pied, on ne marche jamais la tête en bas, on passe les arêtes du cube sans rien sentir. Tout ce qui est risqué pour le joueur se voit ici en quelques minutes.
>
> Constats relevés dans le code au commit `da81a319`, le 21 décembre 2026. Les lots P1 à P7 sont programmés le même jour : voir la section 6.

## 1. L'idée qui rend tout possible : une grille locale « Y en haut », cousue

Une planète en sphère-cube, ce sont **six faces**. Chacune est une grille de colonnes de blocs, et dans chaque colonne, le bloc suivant est **plus haut**, c'est-à-dire plus loin du centre. À l'intérieur d'une face, le monde est donc **exactement le monde d'aujourd'hui** : des blocs en `(x, y, z)` avec Y vers le haut, la gravité vers −Y, les voisins en ±1.

Ce qui change :

- **les coutures** entre deux faces. En sortant d'une face par son bord, on entre dans la voisine, dont les axes sont tournés ;
- **la vraie forme**, pour l'image : chaque chunk est dessiné à sa vraie place et dans sa vraie orientation autour de la boule ;
- **le repère du joueur**, c'est-à-dire la caméra, le haut et la direction du regard, qui doit suivre le sol sans à-coup.

La physique, les collisions, l'eau, la lumière des colonnes et les bêtes **restent écrites en Y vers le haut**. On ne les réécrit pas : on leur apprend à passer les coutures. C'est ce qui rend le projet faisable, alors que le moteur suppose « −Y = en bas » à des centaines d'endroits :

| Ce qui suppose « Y = haut » | Combien |
|---|---|
| `Vec3::Y` / `NEG_Y` | 738 lignes, 107 fichiers |
| `pos.y` ou `pos[1]` | 562 lignes, 138 fichiers |
| voisins `y - 1` | 326 lignes, 120 fichiers |
| `on_ground` | 243 lignes, 71 fichiers |
| appels à `move_body` (collisions) | 51, dans 30 fichiers |

Avec une grille locale, presque toutes ces lignes restent justes.

## 2. Ce qui est déjà prêt

| Déjà fait | Où |
|---|---|
| Positions du serveur en double précision (`DVec3`) | `server/src/lib.rs:140`, `shared/src/physics.rs:196` |
| Physique et collisions en blocs, indépendantes du monde (`BlockSource`) | `shared/src/physics.rs:7`, `:82` |
| Une tranche de 16 × 16 × 16 blocs en palette | `shared/src/tranches.rs:16` |
| Plusieurs mondes dans une partie, ouverts à la première visite | `server/src/lib.rs:3985`, `shared/src/terre.rs` |
| Des mondes d'essai à part (plats, de débug) dans le générateur | `shared/src/gen.rs:4133` |
| Une origine flottante côté client, en X et Z | `client/src/lib.rs:4383` |

## 3. Ce qui ne l'est pas

| Constat | Conséquence |
|---|---|
| Le chunk est une clé `(i32, i32)` : pas de face | Il faut un moyen de dire « quelle face » |
| La caméra se construit avec `up_hint = Vec3::Y` (`client/src/lib.rs:8662`), et le regard avec un lacet et un tangage dans le monde (`:8622`) | Elle doit se construire dans le repère du sol |
| Le soleil suit le même arc partout (`client/src/lib.rs:8881`) | Sur une boule, la moitié doit être dans la nuit |
| L'origine flottante ne déplace jamais Y (`client/src/lib.rs:4400`) | Autour d'une boule, Y n'a plus de sens global |
| Le maillage pose des cubes alignés sur les axes du monde | Il doit poser chaque chunk à sa vraie place |
| Le terrain lointain est un quadtree plat en X et Z (`client/src/lointain.rs`) | Il ne sait pas dessiner une boule : on l'éteint sur la mini-planète |

## 4. Comment on s'y prend

**Sans attendre les chunks cubiques.** Une planète de 150 m de rayon tient dans les colonnes de 384 blocs d'aujourd'hui : `y` est la distance au centre en mètres. Le sol est vers `y = 150`, et il reste 234 blocs d'air au-dessus. On peut donc tester tout ce qui touche au joueur avant le gros chantier de [la fiche 02](02-chunks-cubiques.md).

**Les six faces posées côte à côte.** Pour le serveur d'aujourd'hui, la mini-planète est un monde plat fait de six carrés séparés : la face `f` occupe les `x` de `f × N` à `(f + 1) × N`. Seuls la couture, le rendu et la caméra savent qu'il s'agit d'une boule. Avec un côté de face `N = 240` blocs (15 chunks), un bloc fait environ 1 m au sol.

**Le cœur plein.** Sous 48 m du centre, les colonnes deviennent trop fines. Pour la mini-planète, ce cœur est un bloc incassable qu'on ne dessine pas. La vraie solution, avec des couches de colonnes, est dans [la fiche 06](06-interieur-ciel.md).

**La grille choisie par mesure.** Plusieurs façons de gonfler un cube en sphère existent :

- l'équiangulaire, qui donne des blocs presque carrés au centre des faces et jusqu'à environ 30 % plus étroits au milieu des arêtes ;
- la « sphérification » de Nowell ;
- les grilles à aire égale.

Le lot P1 les mesure toutes à la taille de la mini-planète **et** à celle de la Terre, sur trois critères : le rapport entre les deux côtés d'un bloc, l'angle de ses coins et l'écart de surface. On garde celle qui donne les blocs les plus carrés.

**La couture.** Une fonction unique traduit une case hors de sa face en case de la face voisine, avec la rotation de ses axes. Tout ce qui lit un voisin (blocs, lumière, eau, collisions, maillage) passe par elle au bord d'une face. Une entité qui traverse voit sa position, sa vitesse et son lacet tournés d'autant.

**Le repère du joueur.** On le calcule à partir de la grille à l'endroit où il se trouve : le haut, et les deux directions des lignes de la grille. Le lacet est compté dans ce repère, et sur une couture on le corrige pour que le regard ne bouge pas. La caméra suit le repère en douceur : pas de saut visible, même aux 8 coins du cube.

**L'image.** Le maillage reste celui d'aujourd'hui, mais chaque sommet passe par la fonction de la grille. Il arrive à sa vraie place, calculée en double précision, puis rendue relative à la caméra. Deux chunks voisins calculent leurs coins communs avec la même fonction et les mêmes nombres : **aucune fente**, même aux coins.

## 5. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **P1** | La grille : face, case ↔ direction, voisins, rotation des axes à chaque couture ; mesure des grilles candidates (côtés, angles, surfaces) pour la mini-planète et pour la Terre | — | aller-retour direction → case → direction juste à 1 mm sur un million de points ; chaque case a 4 voisines ; 3 cases se rejoignent à chacun des 8 coins ; le tableau des mesures est écrit dans cette fiche |
| **P2** | La couture : lire un bloc au-delà du bord ; tourner position, vitesse et lacet | P1 | un objet qui avance tout droit le long d'une ligne de la grille fait le tour et revient au départ, dans la même direction |
| **P3** | Le monde « mini-planète » : un monde d'essai à part, hors du tirage des pays, avec roche, terre, herbe, une petite mer et un cœur plein | P1 | il s'ouvre par une commande de débug ; le Japon, les USA et la Suisse ont la même empreinte qu'avant |
| **P4** | Le repère du joueur et la caméra : le haut local, la marche, le saut et le regard dans le repère du sol | P2, P3 | aucun saut de caméra de plus d'un demi-degré en passant une arête ou un coin, vérifié par un essai qui fait le tour |
| **P5** | L'image : les sommets passent par la grille, rendus relatifs à la caméra ; la boule se voit d'en haut | P1, P3 | photo depuis 600 m de haut : une boule entière ; aucune fente aux coutures (essai : sommets communs strictement égaux) |
| **P6** | Les entités : objets lâchés, flèches, bêtes et blocs qui tombent passent les coutures | P2 | une flèche tirée par-dessus une arête retombe au bon endroit ; une bête suit un joueur d'une face à l'autre |
| **P7** | Le soleil vu d'une boule : une moitié de jour, une moitié de nuit, et l'ombre des colonnes dans le repère local | P5 | photo : la ligne jour-nuit traverse la planète ; à minuit sous ses pieds, le joueur voit le ciel de nuit |

**À la fin de P7, premier moment pour juger l'idée en jeu.** Faire le tour de la planète en deux minutes, passer les coins, creuser, construire une maison sur une arête. Si quelque chose gêne, c'est ici qu'on le corrige, avant les 6 371 km.

## 6. Ce qui est fait (21 décembre 2026)

On y va avec `EPICUBE_DEMO=planete`, ou en jeu avec `/executer dans planete run tp @s 1080 175 120` (triche permise). On arrive au milieu de la face du haut.

### Les mesures de P1

Cinq façons de gonfler le cube, mesurées sur une face (toutes les faces sont pareilles), avec `cargo test -p shared mesures_des_grilles -- --ignored --nocapture`. La « Terre » est la limite continue (4 000 cases par côté suffisent : les chiffres ne bougent plus). La **cassure** est l'angle dont tourne une rangée de blocs en passant d'une face à l'autre.

| Projection | Taille | Côtés (pire rapport) | Angle (pire écart à 90°) | Surfaces (plus grande / plus petite) | Cassure aux arêtes, hors des 10 % des bouts |
|---|---|---|---|---|---|
| gnomonique | Terre | 1,414 | 30,0° | 5,194 | 56,4° |
| équiangulaire | mini-planète (240) | 1,410 | 30,0° | 1,410 | 54,5° |
| équiangulaire | Terre | 1,414 | 30,0° | 1,414 | 54,5° |
| Nowell | Terre | 1,731 | 30,0° | 1,333 | 46,9° |
| quadratique (S2) | Terre | 1,442 | 30,0° | 2,095 | 55,2° |
| **équiangulaire raccordée** | **mini-planète (240)** | **1,639** | **37,4°** | **1,845** | **10,4°** |
| **équiangulaire raccordée** | **Terre** | **1,642** | **37,0°** | **1,846** | **10,4°** |

**Premier choix, puis révision après l'essai en jeu.** L'équiangulaire avait les blocs les plus carrés. Mais en marchant, Louis a vu les arêtes : toutes ces grilles cassent les rangées de blocs en passant d'une face à l'autre, de 0° au milieu de l'arête jusqu'à 60° au coin. Les blocs penchent d'un côté sur une face, de l'autre sur la voisine. **Cette cassure ne dépend pas de la taille** : elle serait la même sur la Terre.

**Choix : l'équiangulaire raccordée** (`grille::plier`). C'est l'équiangulaire, pliée doucement dans une bande près de chaque arête (la moitié extérieure de la face) : chaque rangée qui traverse une arête y arrive à angle droit, et repart tout droit sur la face voisine. Cassure : 0° sur les 70 % du milieu de chaque arête, 1,3° à 80 %, 10° à 90 %. Le reste de la déformation est poussé vers les 8 coins du cube, là où trois faces se rejoignent et où aucune grille ne peut l'éviter. Sur la Terre, ces coins seront posés en mer (fiche 04). Sur la mini-planète, le pli se fait sur 60 blocs ; sur la Terre, sur 2 500 km : il y est imperceptible.

**Le bord de chaque face lit la voisine.** Le jeu remplit la bande d'air autour de chaque face avec les colonnes de la face voisine (`mini::reflet`) : le bord d'une face se dessine, s'éclaire et cache ses faces de bloc comme si la voisine continuait sans couture.

### L'état des lots

| Lot | État | Où |
|---|---|---|
| **P1** | Fait. Aller-retour à moins d'un millimètre sur un million de points pour chaque projection ; les 8 coins où trois faces se rejoignent ; un essai vérifie que la projection choisie passe les arêtes sans cassure, et que le shader plie la grille avec les mêmes nombres. | `shared/src/planete/grille.rs` |
| **P2** | Fait. Un corps qui avance tout droit passe quatre arêtes et revient à moins d'un mètre de son départ. Passer une arête ne tourne pas le regard (écart sous un millionième de radian). Au-delà d'une arête, on lit la case voisine sur la boule. | `shared/src/planete/mini.rs` (`traverser`, `bloc`) |
| **P3** | Fait. Monde n° 6, `planete`, hors du tirage des pays : roche, terre, herbe, sable, mer, et un cœur de bedrock sous 48 m. Le serveur envoie la planète entière (six faces et leur anneau d'air). Les empreintes du Japon, des USA et de la Suisse sont inchangées. | `shared/src/terre.rs`, `server/src/lib.rs` |
| **P4** | Fait. La caméra est posée à sa place sur la boule ; le haut est celui du lieu. Le regard garde sa pente, même en altitude, où un pas de côté couvre plus d'espace qu'un pas vers le haut. Passer une arête n'a aucun à-coup (photo 4). | `client/src/lib.rs` (rendu, `update_player`) |
| **P5** | Fait. Le shader courbe chaque sommet ; l'élagage (pyramide de vue, grottes, occlusion), le terrain lointain et les ombres du soleil sont coupés sur la planète, qui est petite. Vue du ciel, la boule est entière et sans fente (photo 2). | `client/src/shader.wgsl` (`courbe`), `client/src/gfx.rs` |
| **P6** | En partie. Les bêtes et les objets lâchés passent les arêtes (le serveur les fait sauter sur la face voisine). Restent les flèches, les blocs qui tombent, les bateaux et les wagonnets. | `server/src/lib.rs` (`planete_tick`) |
| **P7** | Fait. Chaque point de la boule a son heure : la ligne jour-nuit la traverse (photo 5), le soleil se lève à l'est de là où l'on est (photo 6). La voûte du ciel suit le haut du joueur. Ni nuages ni pluie : leur couche est plate. | `client/src/lib.rs`, `client/src/shader.wgsl` (`jour_ici`) |

Les photos sont dans `/Volumes/Dev/atelier-epicube/planete/`.

### Ce qui reste approché

- **La visée** suit une ligne droite du monde plat. Au sol, à 5 blocs, l'écart est invisible ; de très haut, le bloc visé n'est plus tout à fait sous la croix.
- **Les lampes portées** n'éclairent pas sur la planète, et l'ordre de l'eau translucide est approximatif.
- **Les dessins 3D des extensions** sont dans le monde plat et se courbent comme les blocs. Par exemple, le faisceau de la mini-carte sur le lieu d'une mort part maintenant du centre de la boule.
- **Les 8 coins du cube** : à moins d'un dixième d'arête d'un coin, les rangées cassent encore (jusqu'à 10°, puis 60° sur le coin même), et les blocs y sont en losange. C'est inévitable avec un cube ; sur la Terre, ces coins seront en mer.

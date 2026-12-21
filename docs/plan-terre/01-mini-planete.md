# 01. La mini-planète (lots P)

> Avant de toucher à la vraie Terre, on prouve l'idée sur une planète de 150 m de rayon : on en fait le tour à pied, on ne marche jamais la tête en bas, on passe les arêtes du cube sans rien sentir. Tout ce qui est risqué pour le joueur se voit ici en quelques minutes.
>
> Constats relevés dans le code au commit `da81a319`, le 21 décembre 2026. Rien n'est programmé.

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

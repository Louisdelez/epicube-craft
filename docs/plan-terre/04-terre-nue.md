# 04. La Terre nue, à taille réelle (lots S)

> La grille de la mini-planète passe à 6 371 km de rayon, et le relief vient des données réelles. À la fin de cette fiche, on marche sur la vraie Terre, nue : roche, terre, sable, eau de mer et glace, partout sur la planète, avec l'horizon jusqu'à la courbure.
>
> Programmée le 22 décembre 2026 : ce qui a été fait, mesuré et choisi est à la section 8.

## 1. Les nombres de la grille

| Mesure | Valeur |
|---|---|
| Rayon moyen (même surface que l'ellipsoïde WGS84) | 6 371 007 m |
| Côté d'une face, en blocs | **9 220 608** (576 288 chunks de 16), pour un bloc moyen de 1 m² |
| Colonnes sur toute la planète | 6 × 9 220 608² ≈ **5,1 × 10¹⁴** |
| Numéro de colonne | tient dans un `i32` |
| Hauteur d'un bloc | **1 m exactement** de −100 km à +100 km autour du niveau de la mer (voir plus bas) |

## 2. L'altitude réglée sur le niveau de la mer

La Terre n'est pas une boule : elle fait 21 km de plus à l'équateur qu'aux pôles, et le niveau de la mer (le **géoïde**) ondule encore d'environ ±100 m autour de cette forme. Si `y` était la distance au centre, la surface de la mer monterait d'un bloc tous les 500 m environ vers les latitudes moyennes. L'océan serait fait de marches, et l'eau coulerait sans fin.

On mesure donc `y` **depuis le niveau de la mer de chaque colonne** :

- `y = 0` est la surface de la mer, partout sur la planète, comme `SEA` aujourd'hui. L'océan est plat en blocs.
- Entre −100 km et +100 km, `y` compte des mètres exacts le long de la colonne. L'Everest fait 8 849 blocs, la fosse des Mariannes −10 935.
- Plus bas, les blocs s'allongent ou raccourcissent de 0,2 % au plus, pour que toutes les colonnes arrivent au centre ensemble. Personne ne le voit : c'est à plus de 100 km sous terre.
- Deux colonnes voisines ont des niveaux de mer qui diffèrent d'une fraction de millimètre. Leurs blocs sont donc penchés d'un angle invisible, et les coins restent communs, donc aucune fente.

## 3. Les coins du cube en mer

On fait tourner le cube avant de le gonfler, pour que ses **8 coins** tombent en pleine mer, loin des côtes. C'est là que 3 blocs se rejoignent au lieu de 4. La rotation se cherche une fois pour toutes, par calcul, avec le masque terre-mer de [la recette](03-recette.md), puis elle est **figée** : la changer déplacerait toute la planète.

## 4. Le service Terre

Le serveur de partie ne lit pas la recette lui-même. Il demande « le cube à telle adresse » à un **service Terre**, qui :

1. convertit l'adresse en latitude, longitude et altitude ;
2. lit les données de la recette autour de ce point, avec un cache des tuiles décodées en mémoire ;
3. applique les règles, puis renvoie le cube, **toujours identique** pour une même version.

Au début, le service est un module du serveur de jeu, dans le même programme (`server/src/planete/`, avec les règles dans `shared/src/planete/`). On en fera un programme à part seulement quand la charge le demandera ([fiche 07](07-jeu-et-service.md)).

**Toujours identique, même sur une autre machine.** Les règles utilisent des fonctions mathématiques écrites en Rust pur (`libm`), et non celles du système, qui peuvent différer d'un processeur à l'autre au dernier chiffre. Une empreinte de mille cubes, répartis sur toute la planète, le vérifie.

**Les sommets épinglés.** Un point tous les 30 m tombe rarement pile sur un sommet. Pour chaque sommet connu, on relève donc le relief en douceur autour de lui, jusqu'à sa vraie altitude officielle.

## 5. L'horizon

Le client ne peut pas fabriquer l'horizon lui-même comme aujourd'hui (`client/src/lointain.rs:450` appelle le générateur) : il n'a pas la recette. L'horizon vient du serveur.

- **Un quadtree par face** : au sommet, une tuile couvre toute la face ; chaque niveau la coupe en 4. Avec des tuiles de 256 × 256 points, il faut **11 niveaux** pour passer d'environ 36 km entre deux points à environ 35 m, la précision des données.
- **Les niveaux grossiers sont calculés d'avance**, soit quelques Go. **Les niveaux fins sont fabriqués à la demande**, puis gardés en cache : précalculer les niveaux fins de toute la planète coûterait plus de 1 To.
- **On voit loin** : 5 km depuis le sol, 113 km depuis 1 000 m, 336 km depuis le sommet de l'Everest, 2 300 km depuis 400 km d'altitude.
- **Le passage aux blocs** : près du joueur, les vrais cubes remplacent l'horizon, sans trou ni marche visible (une bordure qui descend sous la surface, comme dans les moteurs de globes).
- **Le format** s'inspire de 3D Tiles (Cesium), un format ouvert fait pour ça. Au début, les tuiles passent par la connexion du jeu ; plus tard, elles pourront passer par un cache web ([fiche 07](07-jeu-et-service.md)).

## 6. Les coordonnées

Chaque bloc a une latitude, une longitude et une altitude (WGS84, le système du GPS et de Google Maps).

- `/tp 45.9763 7.6586` pose le joueur sur le sol à ces coordonnées (ici, le sommet du Cervin).
- L'écran de débug affiche la latitude, la longitude et l'altitude du joueur.
- La boussole montre le vrai nord.

## 7. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **S1** | La grille de la Terre : taille des faces, rotation qui met les coins en mer (calculée puis figée) | P1, D4 | les 8 coins sont à plus de 100 km de toute terre ; la rotation est écrite en dur, avec un essai qui l'empêche de bouger |
| **S2** | L'altitude réglée sur le niveau de la mer : `y = 0` sur le géoïde, mètres exacts entre −100 et +100 km, raccord jusqu'au centre | S1, D5 | la mer est plate en blocs sur toute la planète ; un essai mesure 1 m ± 1 mm de hauteur de bloc à cent endroits |
| **S3** | Les coordonnées : latitude, longitude, altitude ↔ case ; `/tp` en degrés, écran de débug, vrai nord | S1, S2 | aller-retour à 10 cm près ; Genève, le Cervin et Tokyo tombent au bon endroit |
| **S4** | Le service Terre : adresse → données → cube, cache des tuiles, règles en Rust pur | C3, D9, S2 | un cube sort en moins de 2 ms en moyenne une fois les tuiles en cache ; l'empreinte de mille cubes est identique sur Mac et sur Linux |
| **S5** | Le terrain nu : roche, terre, sable, eau de mer, glace, fonds marins ; sommets épinglés | S4 | les cent points de contrôle de la recette ([D10](03-recette.md)) sont justes dans le jeu |
| **S6** | L'horizon : quadtree par face, niveaux grossiers d'avance, niveaux fins à la demande, passage aux blocs | S4, P5, D11 | photos depuis le sol, 1 000 m, l'Everest et 400 km d'altitude ; aucune marche visible entre horizon et blocs |
| **S7** | Le monde Terre : un monde à part, ses règles de naissance, et les portails avec les pays (selon les décisions 4 et 5) | S5 | on y entre et on en sort par un portail ; les pays ont la même empreinte |
| **S8** | Mesures : temps par cube, mémoire, débit par joueur à pied et en vol, place sur le SSD | S6 | chiffres écrits dans cette fiche ; un joueur à pied demande moins de 1 Mbit/s |

**À la fin de S8, deuxième moment pour juger en jeu** : marcher au Cervin, longer le Grand Canyon, regarder le Fuji depuis la mer, voler au-dessus des Alpes. La Terre est nue et sans végétation, mais elle est à sa vraie taille.

## 8. Ce qui est fait (22 décembre 2026)

**Pour y aller** : `/tp 45.9763 7.6586` depuis n'importe quel pays (triche permise), un portail au **sceau de la Terre**, ou `EPICUBE_DEMO=terre` au lancement (avec `EPICUBE_LIEU="45.97 7.65"` pour choisir le lieu). Il faut le SSD branché : la recette et l'horizon y sont (`EPICUBE_RECETTE` et `EPICUBE_HORIZON` donnent d'autres dossiers). Sans eux, le jeu le dit et rien d'autre ne change.

| Lot | État | Mesure ou preuve |
|---|---|---|
| S1 | fait | les 8 coins sont à 148 km au moins de toute terre ; rotation figée dans `shared/src/planete/globe.rs`, gardée par un essai |
| S2 | fait | hauteur d'un bloc : 1 m ± 1 mm en cent endroits |
| S3 | fait | aller-retour à moins de 10 cm ; `/tp` en degrés ; GPS, cap et heure du soleil sur l'écran F3 ; boussole, hōi-ban et mini-carte montrent le vrai nord |
| S4 | fait, sauf Linux | 0,02 ms par cube, tuiles de la recette déjà en mémoire (la première lecture sur le SSD n'est pas comptée) ; empreinte de mille cubes `7e952a5ce70a469e` sur Mac. **Pas encore comparée sur Linux** ; un essai interdit déjà toute fonction mathématique du système dans le terrain |
| S5 | fait | 95 points de contrôle sur 95 ; sommets vérifiés dans les blocs (Cervin 4 478 m à 3 m près, Everest 8 849 m à 3 m près) |
| D11 | fait | 524 000 tuiles, 630 Mo, 51 minutes de calcul ; la Terre entière vue de 20 000 km, tirée de ces seules tuiles |
| S6 | fait | photos au sol, à 1 000 m, à 9 500 m, à 400 km, au Grand Canyon, au Fuji depuis la mer, à l'aube et de nuit |
| S7 | fait | essai de l'aller-retour Japon ↔ Terre, puis Terre → USA ; l'empreinte des USA et celle des vieux mondes n'ont pas bougé |
| S8 | fait | tableau ci-dessous |

| Mesure | Valeur |
|---|---|
| Débit d'un joueur à pied (4,3 m/s) | **45 kbit/s**, vingt fois sous la limite |
| Débit en vol à 72 km/h | 200 kbit/s |
| À l'arrivée dans un lieu | jusqu'à 8 Mbit/s, pendant une douzaine de secondes, environ 7,5 Mo |
| Images par seconde (Radeon Pro 5500M, 1280 × 720, vue de 12 chunks) | 430 à 670 sans synchro verticale |
| Place sur le SSD | recette 163 Go, horizon 0,6 Go |

### Les choix

- **La Terre est le monde n° 7** (`terre::GLOBE`). La mini-planète reste le n° 6.
- **Près du joueur, le monde reste plat dans le moteur** ; la caméra lui donne la forme exacte de la grille à cet endroit. L'horizon, lui, est dessiné sur la vraie boule.
- **Six faces côte à côte** dans l'axe X. Au-delà d'une arête, les cubes montrent ceux de la face voisine ; un bloc posé s'écrit sur sa vraie face et sur chaque copie. Le joueur change de face 32 blocs plus loin, sans le sentir.
- **Les tuiles d'horizon ont 64 × 64 cases**, sur 18 niveaux : les 9 premiers sont calculés d'avance, les autres à la demande. Chaque sommet glisse vers la tuile plus grosse avec la distance, donc rien ne saute.
- **L'heure est celle du soleil** : midi arrive à Greenwich puis file vers l'ouest. `/heure midi` veut dire midi là où l'on est.
- **Les portails** : depuis un pays, on arrive à son vrai endroit, Fujiyoshida au pied du Fuji, le bord sud du Grand Canyon, Zermatt. Depuis la Terre, le sceau d'un pays mène à ce pays, d'où que l'on parte. Le sceau de la Terre se fait avec une boussole, de l'akagane et de la terre.
- **La naissance** sans lieu choisi se fait sur une terre basse et tempérée, toujours la même pour une partie.

**Corrigé après le premier essai en survie** : la bordure des pays (30 millions de blocs) tuait à l'arrivée partout au-delà, donc au Cervin, et leur vide tuait sous −64 m. La Terre n'a plus ni bordure ni vide ; `la_terre_ne_tue_pas` y fait vivre un joueur en survie en cinq lieux.

### Les limites connues

- Deux joueurs de part et d'autre d'une arête, chacun sur sa face, ne se voient pas.
- L'horizon ne montre pas ce que les joueurs bâtissent, ni les grottes.
- Pas de météo ni de créatures sur la Terre : la météo vient avec le climat (étape 5), les bêtes à l'étape 7.

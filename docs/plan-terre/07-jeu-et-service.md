# 07. Le jeu entier sur la planète, et le service (lots J)

> Une fois la Terre debout, tout le jeu doit y vivre : les bêtes, l'eau, les véhicules, les cartes, les sauvegardes qui durent d'une version de la recette à l'autre. Et le service Terre doit pouvoir servir beaucoup de joueurs.
>
> Rien n'est programmé. **Rien n'est mis en service ni publié sans que Louis le demande.**

## 1. Ce qui doit passer les coutures

Toute la mécanique du jeu travaille dans la grille locale, Y en haut ([fiche 01](01-mini-planete.md)). Ce qui doit apprendre les coutures (arêtes du cube, coins, couches profondes) :

| Mécanique | Où aujourd'hui |
|---|---|
| Bêtes, leur chemin et leur IA | `server/src/mobs.rs` et `server/src/mobs/` |
| Eau, lave, sable, blocs qui tombent, explosifs | `server/src/sim.rs:536-721`, `server/src/chute.rs` |
| Bateaux, rails, pêche | `server/src/bateau.rs`, `server/src/rails.rs`, `server/src/peche.rs` |
| Objets lâchés, flèches, orbes, particules | `client/src/lib.rs:8296`, `:8509`, `shared/src/orb.rs` |
| Cartes (ezu), boussole, carnet | `server/src/world.rs:1281` et suivants |

## 2. Le contenu de la planète

La Terre nue est le calque du bas. Par-dessus, un **calque contenu** peut poser ce que le jeu ajoute, sans toucher ni aux données ni aux joueurs :

- **D'abord, les bêtes sauvages** de chaque région : celles du Japon au Japon, des USA en Amérique du Nord, de la Suisse dans les Alpes. Puis de nouvelles bêtes par grande région du monde.
- **Plus tard, si Louis le veut**, les villages et les lieux des pays, à leur vraie place (décision 5).

## 3. Durer d'une version de la recette à l'autre

Chaque cube sauvegardé note la version de la recette et des règles qui l'ont généré ([fiche 02](02-chunks-cubiques.md)). Quand une version change :

- **là où personne n'a rien touché**, le nouveau terrain apparaît tout seul ;
- **autour des constructions**, avec une marge de deux ou trois chunks, l'ancienne version reste ;
- **entre les deux**, une bande de transition de quelques dizaines de mètres mélange l'ancien relief et le nouveau, sans marche. Minecraft a fait la même chose en 1.18.

Le service Terre garde donc toutes les versions de la recette qu'une partie utilise encore.

## 4. Servir beaucoup de joueurs

- **Le joueur ne télécharge que le jeu**, quelques centaines de Mo. Ensuite, il reçoit les cubes autour de lui et l'horizon, avec un cache de taille limitée sur son disque.
- **Le service Terre** devient un programme à part, que plusieurs serveurs de partie peuvent interroger. Chaque partie garde son propre calque de joueurs.
- **L'horizon est le même pour tous** : ses tuiles passent en HTTP, donc elles peuvent être mises en cache par un réseau de diffusion, ce qui coûte bien moins cher que de passer par le serveur de jeu.
- **Les ordres de grandeur, estimés** : environ 100 Ko/s par joueur qui marche. Pour 1 000 joueurs en même temps, cela fait environ 100 Mo/s, à mesurer au lot J7.
- **Sans internet** : rien au début. Des packs de régions facultatifs plus tard, si Louis le demande (décision 14).

## 5. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **J1** | Bêtes : chemins et IA à travers les coutures ; les bêtes sauvages des pays dans leurs vraies régions | S7, V6 | un loup suit sa proie par-dessus une arête ; les bêtes japonaises vivent au Japon, les américaines dans la prairie |
| **J2** | Eau, lave, sable, blocs qui tombent et explosifs, à travers coutures et couches ; l'océan immobile tant qu'on n'y touche pas | S5, I3 | une rivière détournée coule d'une face à l'autre ; ouvrir une digue au bord de la mer ne fait pas tourner toute la planète |
| **J3** | Bateaux, rails, pêche, cartes en latitude et longitude, boussole, carnet | S3, J2 | une carte faite au Cervin porte ses coordonnées ; un bateau traverse le lac Léman puis passe une arête |
| **J4** | La naissance sur la Terre selon la décision 9 ; un écran pour choisir son lieu sur une carte du monde | S7 | cent naissances au hasard, toutes sur la terre ferme et loin des pôles |
| **J5** | Les versions de la recette : garder l'ancienne autour des constructions, bande de transition | C6, S4 | une ville construite en v1 reste intacte en v2, sans marche visible autour |
| **J6** | L'écran « Données de la Terre » : sources, versions et crédits exigés par les licences | D9 | chaque texte de crédit du manifeste est affiché mot pour mot |
| **J7** | Le service à part : programme séparé, horizon en HTTP prêt pour un cache, essais de charge avec 100 puis 1 000 joueurs simulés | S8 | chiffres de débit, de mémoire et de processeur écrits ici ; rien n'est mis en ligne |
| **J8** | Le guide d'installation du service : matériel, place sur disque, sauvegardes, surveillance, et ce qui se passe si le service tombe | J7 | un serveur neuf démarre avec ce seul guide, sur une machine de test |

# 07. Le jeu entier sur la planète, et le service (lots J)

> Une fois la Terre debout, tout le jeu doit y vivre : les bêtes, l'eau, les véhicules, les cartes, les sauvegardes qui durent d'une version de la recette à l'autre. Et le service Terre doit pouvoir servir beaucoup de joueurs.
>
> **État : les lots J1 à J8 sont programmés (décembre 2026) ; il reste à Louis à juger en jeu.** Ce qui a été fait, et ce qui s'écarte de cette fiche, est à la section 7. **Rien n'est mis en service ni publié sans que Louis le demande.**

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

## 6. Les chiffres mesurés

Le 23 décembre 2026, sur le Mac de Louis (Intel, 8 cœurs, 16 Go), programmes optimisés, recette sur le SSD externe. **Les joueurs simulés tournent sur la même machine**, et lui prennent donc une part de ses cœurs. Outil : `epicube-craft-charge`.

### Le service Terre seul (l'horizon en HTTP)

| Essai | Tuiles par seconde | Débit | Réponse : milieu / 95 sur 100 | Mémoire | Processeur |
|---|---|---|---|---|---|
| 1 joueur, un horizon entier (974 tuiles) en 6 s | 160 | 1 Mo/s | 5 ms / 255 ms | 1,0 Go | |
| 100 joueurs, 10 lieux neufs, 46 s | 1 272 | 7,8 Mo/s | 5 ms / 1 030 ms | 4,1 Go | 350 s |
| 100 joueurs, 100 lieux neufs, 45 s | 1 104 | 7,0 Mo/s | 6 ms / 765 ms | 4,3 Go | 324 s |
| 1 000 joueurs, 10 lieux déjà calculés, 45 s | 8 120 | 49,9 Mo/s | 20 ms / 68 ms | 4,1 Go | 18 s |

Aucune demande perdue. Une tuile pèse 6 Ko en moyenne. **Tout le coût est dans le premier calcul** : une fois faite, une tuile ne coûte presque rien, d'où l'intérêt d'un cache devant. L'outil n'ouvre que 200 connexions à la fois.

### Une vraie partie

Chaque joueur naît ailleurs et vole sans arrêt vers du terrain neuf : c'est le pire cas. Le but est un tour de jeu sous 50 ms.

| Essai | Tour de jeu | Premier cube : milieu / 95 sur 100 | Débit par joueur | Mémoire |
|---|---|---|---|---|
| **40 joueurs** | **19 ms** | 0,1 s / 0,1 s | 21 Ko/s | 0,7 Go |
| 100 joueurs | 60 à 76 ms | 0,1 s / 1,4 s | 17 Ko/s | 1,2 Go |
| 100 joueurs, service à part sur le même Mac | 77 à 97 ms | 0,1 s / 0,8 s | 15 Ko/s | 0,5 Go, plus 0,8 Go pour le service |
| 1 000 joueurs | **ne tient pas** : 421 entrés en 90 s, un tour de plus d'une seconde | 20,8 s / 55 s | | 2,7 Go |

- **Une partie tient une quarantaine de joueurs éparpillés à pleine vitesse**, et en reçoit une centaine en ralentissant un peu.
- **Pour 1 000 joueurs, il faut plusieurs parties** qui partagent le même service Terre. Au-delà de quelques centaines, ce sont les créatures qui coûtent : chacune est comparée à chaque joueur, dans un seul fil.
- Les 100 Ko/s par joueur estimés plus haut étaient trop prudents : on mesure une vingtaine de Ko/s de cubes, plus l'horizon à l'arrivée (6 Mo, gardés ensuite sur le disque du joueur).

## 7. Ce qui est fait (23 décembre 2026)

### Pour essayer

- **Une partie sur la Terre** : « Jouer », réglages de la partie, **Pays de départ : La Terre à 1:1**. La ligne **Lieu de naissance** paraît alors : au hasard, ou sur la carte du monde.
- `/carte` ouvre la carte du monde dans n'importe quelle partie où les commandes sont permises : un clic, « Aller ici », et l'on y est.
- **Le bouton « Globe »** de cette carte montre la vraie Terre, comme Google Earth : on la fait tourner en la tirant, la molette descend de l'espace jusqu'au relief sous la souris, le clic droit penche et tourne la vue, un clic choisit le lieu. « Carte à plat » revient.
- **Paramètres → Données de la Terre** : les seize sources, leurs versions, leurs licences et leurs crédits.

### Lot par lot

| Lot | Ce qui est fait | L'essai qui le prouve |
|---|---|---|
| **J1** | Une créature passe d'une face à l'autre avec sa proie, son maître et son cavalier. Trente animaux nouveaux, et ceux des pays, vivent dans leurs vraies régions | `chaque_region_de_la_terre_se_peuple`, `coutures_essais.rs` |
| **J2** | Eau, lave, sable, explosions à travers arêtes et couches ; l'océan dort tant qu'on n'y touche pas | `coutures_essais.rs` |
| **J3** | Bateaux et wagonnets passent les arêtes avec leur passager ; les cartes ont le nord en haut et disent leur latitude et leur longitude ; la boussole vise juste d'une face à l'autre ; le carnet se remplit des bêtes du pays où l'on est | `une_carte_faite_au_cervin_porte_ses_coordonnees`, `un_bateau_passe_l_arete`, `l_aiguille_passe_les_aretes` |
| **J4** | Chacun naît ailleurs, sur une terre tempérée tirée pour lui, et y renaît sans futon ; ou choisit sur la carte | `cent_naissances_sur_la_terre_ferme`, `choisir_son_lieu_sur_la_carte` |
| **Le globe** (demandé par Louis pendant l'étape) | Une seconde vue de la carte du monde, dessinée par le moteur de l'horizon : les mêmes tuiles, une caméra qui tourne autour (`client/src/vue_globe.rs`), toujours de jour et sans nuages. Il marche aussi depuis les mondes des pays | `on_montre_ce_qu_on_voit`, `on_attrape_la_terre` |
| **Les pays** (demandé par Louis le 27 décembre 2026) | F3 dit le pays où l'on est, sous les coordonnées ; la carte et le globe tracent les frontières et nomment le pays pointé. Détails plus bas | `chaque_lieu_a_son_pays`, `les_frontieres_se_voient_et_coutent_peu` |
| **J5** | Une partie se souvient des versions qu'elle a connues (`d7_editions.json`) : l'ancien terrain reste à moins de 48 m de ce qui a été changé et des joueurs absents, puis se mélange au nouveau sur 64 m | `une_ville_passe_d_une_version_a_l_autre` (v1, puis v2, puis v3) |
| **J6** | L'écran des sources, tiré du manifeste | `les_credits_sont_mot_pour_mot` |
| **J7** | Le programme `epicube-craft-terre` ; l'horizon en HTTP, gardé aussi chez le joueur (400 Mo au plus) ; l'outil de charge `epicube-craft-charge` | `le_service_a_part_donne_la_meme_terre` (bloc pour bloc) |
| **J8** | [Le guide d'installation](service.md) | suivi à la lettre dans un dossier vide du Mac, avec les seuls programmes : le service et la partie démarrent, le service coupé six secondes en pleine partie est attendu puis retrouvé, 403 sans la clé, sauvegarde propre. **Pas encore essayé sur un vrai Linux** (systemd, nginx) |

### Ce qui s'écarte de la fiche

- **Aucun monstre sur la Terre**, seulement de vrais animaux.
- **La version n'est pas écrite dans chaque cube sauvegardé** mais une fois par partie, avec la liste des colonnes qui gardent l'ancien terrain. Le résultat est le même, et les mondes déjà sauvés n'ont pas à être réécrits.
- **Une construction garde son terrain, pas les animaux apprivoisés laissés loin de tout** : ils peuvent se retrouver sur un sol qui a bougé.
- **Le service ne garde aucune partie** : si l'on lui redemande une version mélangée qu'il a oubliée, le serveur de partie la lui redit.

### Les pays et leurs frontières

- **Deux sources, toutes deux du domaine public**, dans `brut/frontieres/` : les tracés LSIB 11.4 du département d'État des États-Unis (la plupart à moins de 100 m du vrai) et Natural Earth 5.1.1, version française (tous les pays, toutes les îles, les noms).
- LSIB dit quels pays un tracé sépare, mais pas de quel côté est chacun : `planete-prep pays client/carte/pays.bin` l'établit, en suivant les tracés qui se rejoignent, puis avec Natural Earth. Les enclaves y sont (Büsingen, Llívia, Campione, Baerle-Duc maison par maison ou presque). Une minute de calcul ; il faut `sqlite3`, déjà sur macOS.
- Le fichier (4 Mo) est dans le jeu : rien ne passe par le serveur. À moins de 4 km d'une frontière, c'est le tracé qui répond ; ailleurs, une grille de 930 m. En mer, le pays se dit jusqu'à douze milles (22 km) des côtes, puis « haute mer ».
- **Là où deux pays se disputent un endroit**, le jeu suit les sources : le sommet du Mont-Blanc est « France ou Italie (sommet contesté) », la Crimée est en Ukraine, le Sahara occidental au Maroc, le Kosovo, Taïwan et la Palestine ont leur nom. Un nom se change dans `outils/planete-prep/src/pays.rs`.
- Près de l'endroit où une frontière arrive à la mer, l'erreur peut atteindre quelques centaines de mètres.

### Les limites connues

- Un circuit ou un entonnoir est coupé juste sur la ligne d'une arête.
- Le texte d'une pancarte et le dessin d'une bannière ne se voient pas depuis l'autre face.
- Une créature ne voit que les joueurs de sa face quand deux joueurs se tiennent de part et d'autre d'une arête.
- Les villages et les lieux des pays n'existent pas sur la Terre (décision 5) : le carnet ne s'y remplit que par les bêtes et les objets.

# La Terre à 1:1 : le plan

> Un nouveau monde : la vraie planète, ronde, à sa vraie taille, du centre jusqu'à l'espace, sans rien de ce que l'homme a construit.
>
> Plan écrit le 21 décembre 2026 en lisant le code au commit `da81a319`. Étapes 1 à 4 faites au 22 décembre 2026, étapes 5 à 7 au 23 décembre 2026 (à juger en jeu). Les sources de données ont été vérifiées le même jour sur leurs pages officielles, sans rien télécharger. Les nombres dits « estimés » n'ont pas été mesurés.

## En bref

- **Toute la Terre, à 1:1.** 1 bloc = 1 m. 6 378 km du centre à l'équateur, 40 075 km de tour, l'Everest à 8 849 blocs, la fosse des Mariannes à −10 935.
- **Ronde, avec la vraie gravité.** On marche partout normalement, jamais la tête en bas. Le haut, c'est toujours « loin du centre ».
- **Des cubes, comme aujourd'hui.** Chaque colonne de blocs pointe vers le centre. Sous les pieds du joueur, le monde est une grille de cubes avec Y en haut.
- **La Terre nue** : relief, mers, lacs, rivières, glaces, forêts, déserts. Ni villes, ni routes, ni champs, ni barrages.
- **Une recette, pas un monde stocké** : des données réelles figées, 175 Go une fois converties, plus des règles et une petite seed. La planète n'est jamais chargée en entier. On ne sauvegarde que ce que les joueurs changent.
- **Léger pour le joueur** : le serveur a la recette et génère, le joueur ne reçoit que ce qu'il voit.
- **Les vraies coordonnées** : on copie un point de Google Maps, et `/tp` y pose le joueur.
- **60 lots, en sept étapes.** Dès la première, on fait le tour d'une petite planète.
- **Quinze décisions**, chacune avec un conseil. Sans réponse, le conseil s'applique.

## Ce que le joueur vit

| Sujet | Sur la Terre |
|---|---|
| Taille | la vraie : traverser la Suisse à pied demande une vingtaine d'heures de marche réelle ; l'Atlantique se traverse en bateau |
| Forme | une boule ; l'horizon s'arrondit en avion ; d'orbite, on voit la planète entière |
| Gravité | vers le centre ; un peu plus forte au bord du noyau, nulle au centre, plus faible en altitude |
| Profondeur | la croûte, le manteau solide, le noyau de fer liquide, la graine solide, le centre |
| Hauteur | l'atmosphère jusqu'à 100 km, puis le noir de l'espace |
| Ciel | le vrai soleil, la vraie lune et les vraies étoiles, selon le lieu et l'heure ; saisons, soleil de minuit |
| Paysage | les couleurs réelles du sol : forêts, prairies, déserts, toundra, glaciers ; les champs et les villes redeviennent nature |
| Coordonnées | latitude, longitude et altitude du GPS, à l'écran et dans `/tp` |
| Précision | relief à 30 m près entre deux mesures, sommets à leur altitude officielle, fonds marins à environ 450 m |

## Comment ça marche

Pour chaque bloc, le jeu lit les calques de haut en bas. Le premier qui dit quelque chose gagne.

```
   4. LES JOUEURS     ce qu'ils ont cassé ou posé       ← seul calque sauvegardé
   3. LE CONTENU      bêtes, plus tard lieux du jeu
   2. LES RÈGLES      données → blocs, petite seed       ← toujours le même résultat
   1. LES DONNÉES     relief, mers, sol, glaces, climat  ← figées à une version
```

```
   recette (SSD) ──► SERVICE TERRE ──► SERVEUR DE PARTIE ──► joueur
                    génère les cubes    + calque joueurs      reçoit ce qu'il voit
                    et l'horizon        + bêtes, eau…         (quelques Mo)
```

- **La grille.** Un cube gonflé en sphère : 6 faces, chacune de 9 220 608 × 9 220 608 colonnes. Ses 8 coins sont en pleine mer, et `y = 0` est le niveau de la mer partout ([fiches 01](plan-terre/01-mini-planete.md) et [04](plan-terre/04-terre-nue.md)).
- **Les chunks** deviennent des cubes de 16 × 16 × 16, sans plafond ni plancher, pour tous les mondes. Le Japon, les USA et la Suisse ne changent pas d'un bloc ([fiche 02](plan-terre/02-chunks-cubiques.md)).
- **La Terre est un monde à part**, dans la même partie que les pays (décisions 4 et 5).

## La feuille de route

| Étape | Ce qu'on peut jouer à la fin | Lots | Nombre |
|---|---|---|---|
| **1. La mini-planète** | Le tour d'une planète de 150 m de rayon, à pied ; jour et nuit sur la boule | P1 à P7 | 7 |
| **2. Les chunks cubiques** | Rien ne change pour le joueur des pays ; le moteur n'a plus de plafond | C1 à C8 | 8 |
| **3. La recette** (faite le 22 décembre 2026) | Rien encore en jeu ; des cartes du monde tirées de la recette | D1 à D10 | 10 |
| **4. La Terre nue** (faite le 22 décembre 2026) | La vraie Terre à taille réelle, en roche, terre, sable, eau et glace ; l'horizon jusqu'à l'espace ; `/tp` en coordonnées | S1 à S8, D11 | 9 |
| **5. La surface vivante** (faite le 23 décembre 2026) | Forêts, déserts, toundra, lacs, rivières, glaciers, roches du sous-sol | V1 à V8 | 8 |
| **6. L'intérieur et le ciel** (faite le 23 décembre 2026) | Descendre jusqu'au centre ; le vrai soleil, la lune, les étoiles, l'atmosphère | I1 à I4, K1 à K6 | 10 |
| **7. Le jeu entier** (faite le 23 décembre 2026 ; rien n'est en service) | Les bêtes, l'eau, les véhicules et les cartes partout ; les versions de la recette ; le service prêt pour beaucoup de joueurs | J1 à J8 | 8 |
| | | **Total** | **60** |

On peut s'arrêter après chaque étape : le jeu reste entier. Les étapes 5 et 6 peuvent avancer en même temps.

**L'ampleur.** C'est le plus gros chantier du projet. L'étape 2 touche presque tous les fichiers du moteur : la clé de chunk est écrite dans 88 fichiers, la hauteur de 384 dans 52. L'ordre de grandeur, non mesuré, est de plusieurs dizaines de milliers de lignes, plus les dessins des nouveaux arbres, sols et roches.

## Par où commencer

1. **P1 à P7, la mini-planète.** Elle ne demande ni données ni chunks cubiques, et elle répond tout de suite à la vraie question : est-ce agréable de marcher sur une boule de cubes ? **Premier moment pour juger en jeu.**
2. **D1 et D2 en même temps** : préparer le SSD et faire l'inventaire exact des téléchargements, **sans rien télécharger**. Louis donne alors son feu vert sur un chiffre précis.
3. **C1 à C8**, les chunks cubiques, protégés par les empreintes des trois pays.

## Où vont les fichiers

| Quoi | Où | Taille estimée |
|---|---|---|
| Le code | le dépôt, sur le disque Dev | — |
| Les données brutes | `/Volumes/Dev/PlaneteArchive/brut/` (tranché le 21 décembre 2026 : une seule copie, sur Dev) | **625 Go** mesurés, dont 432 Go pour le relief GEDTM30 |
| La recette convertie | `/Volumes/Gdisk 500to/planete/recette/v1/` | **175 Go** mesurés |
| L'horizon grossier | `/Volumes/Gdisk 500to/planete/horizon/v1/` | quelques Go |

L'inventaire du 21 décembre 2026 (lot D2) a mesuré 625 Go de brut : **il ne tient pas sur le SSD de 466 Go** avec la recette. Tranché le 21 décembre 2026 : le brut une seule fois sur Dev (2,7 To libres), le SSD pour la recette, l'horizon et les fichiers de travail. Aucune donnée n'entre dans git. Le détail est dans [la fiche 03](plan-terre/03-recette.md).

## Ce qui peut mal tourner

| Risque | Parade |
|---|---|
| **Les pays changent sans qu'on le veuille** pendant le passage aux chunks cubiques | Empreintes des trois pays, photos identiques au pixel sur dix vues de référence, vieux mondes rouverts (C1, C5, C6) |
| **Marcher sur une boule de cubes est désagréable** : coutures, coins, caméra | On le sait dès l'étape 1, sur la mini-planète, avant tout le reste |
| **Les blocs sont trop déformés** près des arêtes | P1 mesure les grilles et garde la plus carrée ; les coins sont mis en mer |
| **Le jeu ralentit** : double précision, génération, grande vue | Mesures à C8, S8 et J7 ; un cube en moins de 2 ms ; un joueur à pied à moins de 1 Mbit/s |
| **Un même cube sort différent** d'une machine à l'autre, et crée des marches au bord des constructions | Mathématiques en Rust pur (`libm`), empreinte de mille cubes vérifiée sur Mac et Linux |
| **Le relief GEDTM30 déçoit** : c'est une version récente, dite « pour essai » | Cent points de contrôle (D10) ; sinon, décision 1 |
| **Une source disparaît ou change de version** | Copie de sécurité du brut sur Dev, manifeste avec sommes de contrôle |
| **Une licence pose problème** : Köppen-Geiger et CRUST1.0 sont incertaines, HydroRIVERS ne se distribue qu'intégrée | On écrit aux auteurs (D2) ; en attendant, des règles simples à leur place |
| **Le SSD se remplit ou se débranche** | la recette seule, 175 Go sur 500, si le brut va sur Dev ; le jeu refuse proprement d'ouvrir la Terre si la recette manque ou ne correspond pas au manifeste |
| **Une Terre immense et vide** | Bêtes de chaque région (J1), puis le calque contenu ; trains et bateaux existants, portails vers les pays |
| **Le service coûte cher** quand les joueurs sont nombreux | Horizon en cache web, cubes populaires en cache, essais de charge avant toute mise en ligne (J7) |

## Les décisions à prendre

| N° | Question | Conseil | Pourquoi |
|---|---|---|---|
| 1 | Quel relief nu pour les terres ? | **GEDTM30** (libre, CC BY 4.0). S'il échoue aux points de contrôle, demander un prix à Fathom pour FABDEM+ | C'est le seul relief nu mondial à 30 m utilisable dans un jeu vendu ; FABDEM est meilleur mais non commercial |
| 2 | Le jeu sera-t-il vendu ? | Faire comme si : seulement des sources utilisables commercialement | Changer de source plus tard obligerait à refaire la recette et à migrer les mondes |
| 3 | Quelle façon de gonfler le cube en sphère ? | Celle que P1 mesure comme donnant les blocs les plus carrés | C'est un calcul, pas un goût |
| 4 | La Terre remplace-t-elle les pays ? | **Oui** (Louis, 27 décembre 2026) : le Japon, les USA et la Suisse sont posés sur la planète, à leur vraie place ; les anciens mondes restent aux parties qui les ont | [Fiche 09](plan-terre/09-pays-et-astral.md) |
| 5 | Comment relier pays et Terre ? | **Plus de portail** (Louis, 27 décembre 2026) : rien d'inventé sur la Terre ; ce qui n'existe pas en vrai vit dans l'Astral, le même monde vu d'un autre côté (`/astral`) | [Fiche 09](plan-terre/09-pays-et-astral.md) |
| 6 | Quelle gravité ? | La sensation de saut et de chute d'aujourd'hui à la surface, multipliée par les vraies variations (plus faible en altitude, plus forte au bord du noyau, nulle au centre) | 9,81 m/s² brut rendrait les sauts flottants par rapport au reste du jeu |
| 7 | Jusqu'où construire en hauteur ? | Jusqu'à 100 km (ligne de Kármán). Au-delà, plus tard, des grilles libres pour les stations et les vaisseaux | À 400 km, des blocs posés sur la grille de la Terre seraient 6 % plus larges |
| 8 | Quel rythme pour le temps ? | La vraie géométrie (latitude, saisons, jour polaire), au temps réel, que l'hôte peut accélérer (décision d'origine : dix minutes par jour ; changée le 31/12/2026, voir `plan-temps.md`) | Tout est vrai, le rythme compris |
| 9 | Où naît-on sur la Terre ? | Au hasard sur la terre ferme, dans une région tempérée, loin des pôles et des hautes montagnes ; un réglage pour choisir sur une carte du monde | Comme le pays de départ aujourd'hui : au hasard par défaut |
| 10 | Que deviennent les champs et les villes ? | La végétation naturelle du climat, sauf au Japon, aux USA et en Suisse, où les villages du jeu sont posés à la place des vrais (27 décembre 2026) | [Fiche 09](plan-terre/09-pays-et-astral.md) |
| 11 | Et les lacs de barrage, les carrières ? | Les lacs restent, comme des lacs naturels, et leur mur devient de la roche. Les grandes carrières restent | Le terrain d'avant n'est pas connu ; vider un lac laisserait un trou sans données |
| 12 | Peut-on utiliser GDAL pour préparer les données ? | **Pas besoin** (22 décembre 2026) : tout se lit en Rust | `netcdf-reader` lit BedMachine, dont les grilles restent dans leur projection |
| 13 | Que fait la chaleur en profondeur ? | Des dégâts qui commencent vers 5 km sous la surface et augmentent ; un équipement à inventer plus tard pour descendre ; rien en mode créatif | Vrai et jouable : on peut tout de même aller au centre |
| 14 | Jouer sans internet ? | Non au début ; des packs de régions facultatifs plus tard, si Louis le demande | Le choix de départ est de ne pas faire télécharger la planète au joueur |
| 15 | Où héberger le service Terre ? | Décider à l'étape 7, chiffres de J7 en main ; rien n'est mis en service sans demande | On saura alors ce qu'il consomme vraiment |

## Ce qui revient à Louis

- Trancher les décisions, ou laisser les conseils s'appliquer.
- Donner le feu vert du téléchargement, sur le chiffre exact de l'inventaire (D2).
- Juger en jeu à la fin de P7 (la mini-planète), de S8 (la Terre nue) et de V8 (la surface vivante).
- Juger les nouveaux dessins (sols, roches, arbres) avant qu'on les multiplie.
- Si GEDTM30 déçoit : décider s'il faut acheter une licence FABDEM+.
- Choisir où héberger le service, le moment venu.

## Les fiches

1. [La mini-planète](plan-terre/01-mini-planete.md) (lots P)
2. [Les chunks cubiques](plan-terre/02-chunks-cubiques.md) (lots C)
3. [La recette](plan-terre/03-recette.md) (lots D)
4. [La Terre nue, à taille réelle](plan-terre/04-terre-nue.md) (lots S)
5. [La surface vivante](plan-terre/05-surface.md) (lots V)
6. [L'intérieur et le ciel](plan-terre/06-interieur-ciel.md) (lots I et K)
7. [Le jeu entier sur la planète, et le service](plan-terre/07-jeu-et-service.md) (lots J)
8. [Les richesses et la vie](plan-terre/08-richesses-et-vie.md) : gisements, plantes et animaux, là où ils sont en vrai
9. [Les pays sur la Terre, et le monde Astral](plan-terre/09-pays-et-astral.md) : le Japon, les USA et la Suisse à leur vraie place ; tout ce qui est inventé, de l'autre côté
10. [Les vrais chemins de fer](plan-terre/10-trains.md) : les vraies lignes et les vraies gares des trois pays, et leurs trains
11. [Tout ce que l'on trouve sur Terre](plan-terre/11-tout-sur-terre.md) : les éléments, les minéraux et les espèces, leur encyclopédie et leurs cartes
12. [L'air, la mer et l'heure](plan-terre/12-air-mer-et-heure.md) : températures, vents, météo, cyclones, courants marins et fuseaux horaires, d'après les mesures

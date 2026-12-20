# Le monde des USA : le plan

> Un monde par pays, dans la même partie, reliés par des portails. Le Japon existe. Voici les USA, puis la méthode pour tous les suivants.
>
> Plan écrit le 19 décembre 2026 en lisant le code au commit `871154d6`. **Les six étapes sont faites** : le jeu n'a plus de limite, les portails mènent aux USA, la terre est entière, et des gens y vivent : onze autres sortes de villes et de villages, quinze petits lieux, des trains, huit fêtes, des jeux, des conteurs, la cuisine et le carnet de route ; des créatures de légende, deux boss, six donjons et trente recettes croisées. Les villages des nations sont bâtis mais **éteints** : ils attendent leurs lecteurs (lots H3 et H4). Les sons et les musiques propres aux USA restent à générer : la liste est dans [sons-usa.md](sons-usa.md), et le jeu joue les plus proches en attendant. Les nombres dits « estimés » ou « proposés » n'ont pas été mesurés. Les faits historiques viennent des sources citées dans les fiches.

## En bref

- **Aucune limite.** Le jeu en avait : trois mondes écrits en dur, 256 créatures, 744 objets. Elles dataient de l'époque où il n'y avait que le Japon. L'étape 1 les a enlevées, une fois pour toutes.
- **On voyage sans rien perdre.** On bâtit un portail au Japon, le même apparaît aux USA, et on le reprend pour rentrer. Sac, armure, cheval et bêtes en laisse passent avec le joueur.
- **Les USA sont un pays entier** : 48 contrées, de l'Atlantique au Pacifique, 14 arbres, une quarantaine de bêtes, 19 créatures de légende, 12 sortes de villages, 8 fêtes, une quarantaine de plats.
- **Les pays ont besoin l'un de l'autre, sans se bloquer.** 30 recettes demandent des matières des deux, et se font n'importe où. Chaque pays seul reste un jeu complet.
- **87 lots, en six étapes.** Dès la troisième, on joue dans une première Amérique.
- **On naît n'importe où.** Le pays de départ est tiré au hasard, sauf si on le choisit en créant le monde.
- **Douze décisions**, chacune avec un conseil ; la 12 est déjà prise. Sans réponse, le conseil s'applique.

## Ce qui est demandé, et ce que fait le plan

| La demande | Ce que fait le plan | Fiche |
|---|---|---|
| Un monde par pays, à terme tous les pays | Une liste de pays ouverte : un pays neuf est une fiche et son contenu | [01](plan-usa/01-sans-limite.md), [07](plan-usa/07-pays-suivants.md) |
| Autant de blocs, d'objets, de créatures et de mondes qu'on veut | Des numéros sur 32 bits, un nom écrit pour chaque chose, et seulement le nécessaire en mémoire | [01](plan-usa/01-sans-limite.md) |
| Pas des mondes séparés : on s'y rejoint | La même partie, les mêmes joueurs, le même chat | [02](plan-usa/02-mondes-portails.md) |
| On garde équipement et objets | Tout passe, et tout objet marche dans tout pays | [02](plan-usa/02-mondes-portails.md), [06](plan-usa/06-objets.md) |
| Un portail au Japon crée le même aux USA, et on rentre par lui | Deux portails jumeaux, de même taille et de même sens, qui se connaissent | [02](plan-usa/02-mondes-portails.md) |
| Plus tard, un portail par pays | Un sceau par pays choisit la destination | [02](plan-usa/02-mondes-portails.md) |
| On naît dans un pays au hasard, ou dans celui qu'on choisit à la création du monde | Le réglage « Pays de départ », sur *Aléatoire* par défaut ; la liste grandit avec les pays | [02](plan-usa/02-mondes-portails.md) |
| Des blocs et objets parfois différents, parfois non | Une base commune, plus ce qui est propre au pays | [03](plan-usa/03-terre.md), [06](plan-usa/06-objets.md) |
| Certains objets demandent des matières d'un autre pays, mais se font partout | 30 recettes croisées | [06](plan-usa/06-objets.md) |
| Des animaux différents | Une quarantaine de bêtes ; on peut emmener celles qu'on élève | [04](plan-usa/04-vivant.md) |
| Des cultures qui ne poussent pas partout, d'autres qui s'exportent bien | Chaque culture a son climat : elle s'y plaît, elle survit, ou elle ne prend pas | [04](plan-usa/04-vivant.md) |
| Coutumes, mœurs, histoire, esprit, croyances, habitudes | Peuples, villages, métiers, fêtes, jeux, récits, carnet de route | [05](plan-usa/05-peuples.md) |

## Comment ça marche

```
        JAPON                                          USA
  portail + sceau américain  ── 4 secondes ──►  le même portail
  le portail d'où l'on est parti  ◄──────────   on le reprend
        │
   torii d'obsidienne
        ▼
      YOMI ──► TAKAMAGAHARA        puis : un sceau par pays, sans fin
```

## La feuille de route

| Étape | Ce qu'on peut jouer à la fin | Lots | Nombre |
|---|---|---|---|
| **1. Sans limite** (faite) | Rien de neuf à l'écran. Le jeu accepte autant de choses qu'on veut, et les vieux mondes s'ouvrent | L1 à L11 | 11 |
| **2. Le portail** (faite) | On passe au pays voisin et on revient, avec son cheval | P1 à P11 | 11 |
| **3. Première Amérique** (faite) | Toutes les contrées, une ville de la prairie, des bisons, des champs, des nuits dangereuses, six recettes croisées | T1 à T5, T8, V1, V3, V8, V9, V15, H1, H2, H5, O1, O2, O6, O10 | 18 |
| **4. La terre entière** (faite) | Séquoias, grottes, fleuves, tempêtes, toutes les bêtes et cultures | T6, T7, T9 à T14, V2, V4 à V7, V10 à V14 | 18 |
| **5. Les gens** (faite) | Tous les villages, les nations, les trains, les fêtes, la cuisine, les quêtes | H3, H4, H6 à H9, H11 à H17, O3 à O5, O7, O8 | 18 |
| **6. Légendes et liens** (faite) | Créatures rares, deux boss, donjons, les 24 autres recettes, sons, équilibre | V16 à V19, H10, O9, O11 à O15 | 11 |
| | | **Total** | **87** |

**Après** : Alaska et Hawaï, un « autre monde » américain, puis le pays suivant.

On peut s'arrêter après chaque étape : le jeu reste entier.

## Par où commencer

1. **L1 et L4** : le registre des noms et la liste de mondes ouverte. Tout le reste en dépend.
2. **L2, L3, L8** : les numéros sur 32 bits et la conversion des sauvegardes, sur des copies. C'est la partie la plus risquée du plan.
3. **P1 à P6** : le portail, vers une terre nue. **Premier moment pour juger l'idée en jeu.**
4. **O1** : dix textures témoins, pour choisir l'allure de l'Amérique avant d'en dessiner des centaines.

## Ce qui peut mal tourner

| Risque | Parade |
|---|---|
| **L'ampleur** | Une première Amérique jouable à l'étape 3 ; chaque étape se tient seule |
| **Les mondes existants** | Conversion essayée sur des copies, l'ancien monde gardé à côté, comparaison bloc à bloc |
| **Le Japon change sans qu'on le veuille** | Un essai compare mille chunks du Japon avant et après, à chaque lot qui touche au générateur |
| **Des objets doublés** au passage d'un portail ou dans la malle jumelle | Cent allers-retours automatiques, et une coupure forcée au milieu |
| **Le jeu ralentit** avec deux pays habités à la fois | Un pays vide s'endort ; mesure avec dix joueurs dans chaque pays |
| **Une Amérique de carte postale, ou blessante** | Des nations nommées, jamais ennemies ; aucune croyance vivante en monstre ; relecture avant publication |
| **Trop d'images et de sons à créer** | Une région à la fois ; un son manquant utilise le plus proche |

## Les décisions à prendre

| N° | Question | Conseil | Pourquoi |
|---|---|---|---|
| 1 | Enlever les limites avant de créer les USA ? | Oui | Le faire après obligerait à reprendre tout le contenu américain |
| 2 | Les USA ou le plan Astral d'abord ? | L'étape 1, puis au choix | Elle sert aux deux plans |
| 3 | Une vraie carte des USA ou un pays infini ? | Infini, avec les régions dans l'ordre réel | Une carte a des bords et se termine ; ici on construit toujours plus loin |
| 4 | Quelle époque ? | Une par région, jusqu'à 1930 environ | C'est ce que fait le Japon du jeu ; au-delà, on passe aux voitures et aux écrans |
| 5 | Le jour et la nuit sont-ils décalés ? | Oui, une demi-journée | On sent la planète, et le portail permet de fuir la nuit |
| 6 | Yomi s'ouvre-t-il des USA ? | Non | Chaque pays garde ses légendes, et le Japon garde ses matières |
| 7 | Des armes à feu ? | Non | Il n'y en a aucune dans le jeu ; lasso, harpon et arbalète suffisent |
| 8 | Les tornades cassent-elles les maisons ? | Non, sauf si la règle du serveur le dit | Perdre sa maison par hasard n'amuse personne |
| 9 | Faire relire la partie sur les nations ? | Oui, avant toute publication | Ce sont des peuples vivants |
| 10 | Quelle monnaie ? | Le dollar d'argent, changé un pour un contre le koban | Chaque pays a la sienne, sans perte |
| 11 | Le kuzu envahit-il vraiment ? | Oui, avec une portée limitée | C'est drôle et vrai, sans ruiner une base |
| 12 | Où commence une partie ? | **Décidé par Louis** : pays tiré au hasard, sauf si l'on en choisit un dans les paramètres du monde | Chaque nouvelle partie est une surprise, et on garde le choix |

## Ce qui revient à Louis

- Trancher les décisions, ou laisser les conseils s'appliquer.
- Juger en jeu à la fin de P6, de O1 et de l'étape 3.
- Générer les sons et les musiques.
- Trouver les lecteurs des nations, ou demander qu'on propose des contacts.
- Décider de chaque version publiée.

## Les fiches

1. [Aucune limite](plan-usa/01-sans-limite.md)
2. [Les pays et leurs portails](plan-usa/02-mondes-portails.md)
3. [La terre des USA](plan-usa/03-terre.md)
4. [Le vivant](plan-usa/04-vivant.md)
5. [Les gens](plan-usa/05-peuples.md)
6. [Blocs, objets, cuisine et recettes croisées](plan-usa/06-objets.md)
7. [Faire le pays suivant](plan-usa/07-pays-suivants.md)

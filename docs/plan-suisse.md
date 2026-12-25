# Le monde de la Suisse : le plan

> Le troisième pays, après le Japon et les USA. Même partie, mêmes portails, même méthode.
>
> Plan écrit le 20 décembre 2026 en lisant le code au commit `e163b898`. **L'étape 1 (lots F1 à F6) est programmée** depuis le même jour, **l'étape 2 (17 lots) depuis le 21 décembre**, **l'étape 3 (17 lots) depuis le 23 décembre** ; le reste ne l'est pas. Les nombres dits « proposés » ou « estimés » n'ont pas été mesurés. Les faits historiques viennent des sources citées dans les fiches, lues en extraits de recherche et non en entier ; ceux qui n'ont pas encore de source sont listés dans [la fiche 04](plan-suisse/04-gens.md#9-à-vérifier-avant-décrire-le-carnet).

## En bref

- **Un pays vertical.** Le Japon se parcourt par ses climats, les USA par leur largeur. Ici, c'est l'altitude qui commande : en montant de 200 blocs, on passe des vignes au glacier.
- **Un pays entier** : 38 contrées, du Jura au Tessin, 12 arbres, 34 bêtes, 13 créatures de légende et 2 boss, 12 sortes de villages, 8 fêtes, 36 plats.
- **Trois savoir-faire qu'aucun autre pays n'a** : le fromage qui s'affine en cave, la montre qu'on assemble pièce par pièce, les trains et les câbles qui grimpent.
- **Quatre langues**, d'ouest en est et au sud : les enseignes, les saluts et les noms changent quand on change de vallée.
- **30 recettes croisées** : 12 avec le Japon, 12 avec les USA, et 6 qui demandent les **trois** pays.
- **68 lots, en cinq étapes**, contre 87 pour les USA : les numéros sans limite et les portails sont déjà payés. Dès la deuxième étape, on joue dans une première Suisse.
- **Treize décisions**, chacune avec un conseil. Sans réponse, le conseil s'applique.

## La fiche du pays

C'est la fiche demandée à chaque pays par [la méthode](plan-usa/07-pays-suivants.md).

| Sujet | Réponse pour la Suisse |
|---|---|
| Esprit | la pente, les cloches au loin, le travail bien fait ; chaque vallée est un petit pays |
| Époque | une par région, jusqu'à 1930 environ ; le cœur est la Belle Époque, celle des trains de montagne et des grands hôtels |
| Terre | on sait où l'on est en regardant l'altitude, et de quel côté des Alpes on se trouve |
| Contrées uniques | glacier, alpage, coteau de vignes, pâturage boisé, forêt d'aroles, châtaigneraie |
| Sous-sol | cristal de roche, sel des montagnes, asphalte, gneiss et serpentine |
| Cultures | la pomme de terre et le seigle partent bien ; le safran et la gentiane refusent presque partout ailleurs |
| Bête symbole | le bouquetin, disparu puis revenu |
| Légendes | vouivre, dragon du Pilate, basilic, dahu ; la procession des âmes n'est pas un monstre |
| Peuples | quatre communautés de langue ; Yéniches et Sinti, à faire relire |
| Dix lieux reconnus de loin | château sur le lac, viaduc courbe, grand hôtel, chalet, raccard sur pilotis, hospice du col, pont du Diable, vignes en terrasses, clocher à bulbe, gare au sommet |
| Table | chaque jour : pain de seigle, soupe, rösti ; la fête : fondue partagée, raclette au feu |
| Fêtes et jeux qui se jouent | lutte, hornuss, lancer de pierre, course de luges, poya |
| Musique | cor des Alpes, accordéon schwytzois, hackbrett, yodel, fifres et tambours |
| Liens vrais | Japon : traité de 1864, montres, alpinisme, Heidi. USA : New Glarus, la vache brune, les ponts d'Ammann |
| Portail | sceau à l'edelweiss, voile rouge aux éclats blancs |

## Comment ça marche

```
        JAPON  ◄────────►  USA
           ▲                ▲
           │                │        un portail par destination,
           └──►  SUISSE  ◄──┘        le même retour
```

- Le sceau suisse se fabrique avec des matières communes à tous les pays, comme les deux autres.
- Le pays entre dans le tirage du pays de départ **à la fin de l'étape 2**, quand on peut vraiment y vivre. C'est fait : un tiers des parties y naissent, sur le Plateau.
- Yomi et Takamagahara restent au Japon. Les légendes suisses vivent chez elles.

## La feuille de route

| Étape | Ce qu'on peut jouer à la fin | Lots | Nombre |
|---|---|---|---|
| **1. Le socle** (faite) | On passe un portail vers une Suisse encore nue. Rien ne change au Japon ni aux USA | F1 à F6 | 6 |
| **2. Première Suisse** (faite) | Toutes les contrées, un bourg à arcades, des vaches, du fromage, une montre, des nuits dangereuses, 12 recettes croisées | A1 à A5, A11, B1, B4, B11, G1, G2, M1, M2, M5, M6, M8, M14 | 17 |
| **3. La montagne entière** (faite) | Lacs, glaciers, cristaux, avalanches, fœhn, toutes les bêtes, la montée à l'alpage, le ski | A6 à A10, A12 à A14, B2, B3, B5 à B10, M9 | 17 |
| **4. Les gens** (faite) | Tous les villages, les trains à crémaillère, les câbles, les fêtes, les jeux, la cuisine, les quêtes | G3 à G15, M3, M4, M7, M10 à M12 | 19 |
| **5. Légendes et liens** | Créatures rares, deux boss, six donjons, les 18 autres recettes croisées, sons, équilibre à trois pays | B12 à B14, G16, M13, M15 à M18 | 9 |
| | | **Total** | **68** |

On peut s'arrêter après chaque étape : le jeu reste entier.

**L'ampleur.** Les étapes 3 à 6 des USA ont ajouté environ 34 600 lignes de code. La Suisse demandera moins de fondations mais autant de dessins : compter le même ordre de grandeur, un peu en dessous.

## Par où commencer

1. ~~**F1** : figer l'empreinte des USA.~~ Fait.
2. ~~**F2 à F6** : rendre commun ce qui ne l'était pas, et ouvrir une Suisse nue.~~ Fait.
3. ~~**A1 à A3** : le relief et les contrées.~~ Fait. **Premier moment pour juger l'idée en jeu** : est-ce qu'on a le vertige ? Les photos de l'étape 2 attendent l'avis de Louis.
4. ~~**M1** : dix textures témoins.~~ Faites, et approuvées par Louis le 21 décembre 2026.
5. ~~**Étape 3** : la montagne entière.~~ Faite le 23 décembre 2026.
6. ~~**Étape 4** : les gens.~~ Faite le 25 décembre 2026.
7. ~~**Étape 5** : légendes et liens.~~ Faite le 25 décembre 2026.

## Ce qui peut mal tourner

| Risque | Parade |
|---|---|
| **Le Japon ou les USA changent sans qu'on le veuille** | L'empreinte de mille chunks de chaque pays, vérifiée à chaque lot qui touche au code commun |
| **Une montagne pénible à traverser** | Un col praticable à pied par massif, garanti par un essai ; puis les tunnels, les trains et les câbles |
| **Le jeu ralentit** : grandes pentes, beaucoup de faces visibles | Mesure sur la vue la plus chargée à l'étape 2, avant de remplir ; comparaison avec les Rocheuses |
| **Un relief qui touche le plafond du monde** | Les sommets s'arrêtent à 225 blocs au-dessus des lacs, comme ceux des USA ; il reste 31 blocs au-dessus |
| **Une Suisse de boîte de chocolats** | Une époque et un métier par région, les pages noires dites dans le carnet, des relecteurs par langue |
| **Trop d'images et de sons à créer** | Une région à la fois ; un son manquant utilise le plus proche |
| **Des marques ou des emblèmes protégés** | Aucun nom de marque ; un edelweiss sur le sceau, pas le drapeau ni la croix rouge |

## Les décisions à prendre

| N° | Question | Conseil | Pourquoi |
|---|---|---|---|
| 1 | Une vraie carte ou un pays infini ? | Infini, avec les régions dans l'ordre réel | Comme les USA : on construit toujours plus loin |
| 2 | Que trouve-t-on au bout, puisqu'il n'y a pas de mer ? | Le pays repart en miroir : après le Tessin, les Alpes reviennent dans l'autre sens | Chaque région garde ses vraies voisines, et on n'invente pas de mer |
| 3 | Quelle époque ? | Une par région, jusqu'à 1930 | La même règle que les deux autres pays |
| 4 | De vraies saisons ? | Non. La neige suit l'altitude et le temps ; seuls les troupeaux suivent un calendrier | Changer tout le paysage coûterait cher, et toucherait aux autres pays |
| 5 | Les avalanches cassent-elles les maisons ? | Non, sauf si le serveur le règle | Même choix que les tornades, même règle de partie |
| 6 | Quel décalage d'heure ? | Seize heures d'avance sur le Japon, soit huit de retard | C'est l'écart réel en hiver, et il reste différent de celui des USA |
| 7 | Du vin, du kirsch, de l'absinthe ? | Non : jus de raisin et sirop. La fondue se fait au jus de raisin | Il n'y a pas d'alcool dans le jeu aujourd'hui |
| 8 | Des armes à feu ? | Non. Le tir se fait à l'arbalète, comme dans la légende de Tell | Il n'y en a aucune dans le jeu |
| 9 | Faire relire les pages sur les Yéniches, les Sinti et les enfants placés ? | Oui, et les laisser éteintes jusque-là | Même règle que pour les nations d'Amérique |
| 10 | Quelle monnaie ? | Le franc, changé un pour un contre le koban et le dollar | Chaque pays a la sienne, sans perte |
| 11 | Traduire le jeu en allemand, italien, romanche ? | Non. On les voit et on les entend dans le décor ; l'interface reste en français, anglais et japonais | Ce serait un autre chantier, pour tout le jeu |
| 12 | D'où vient le cacao ? | Du Japon, où pousse déjà le kakao, ou de l'épicier du bourg, cher et rare | Il n'a jamais poussé en Suisse : il a toujours été importé |
| 13 | La Suisse ou autre chose d'abord ? | La Suisse, mais après avoir joué l'Amérique | Les six étapes des USA sont toutes neuves ; un défaut trouvé maintenant ne sera pas recopié |

## Ce qui revient à Louis

- Trancher les décisions, ou laisser les conseils s'appliquer.
- Dire « oui » aux dix textures témoins (M1), et juger en jeu après A3 et à la fin de chaque étape.
- Générer les sons et les musiques.
- Trouver des relecteurs : un par langue, et les représentants des Yéniches et des Sinti. Le plan peut proposer des contacts.
- Décider de chaque version publiée.

## Les fiches

1. [Le socle : ce que le code doit d'abord partager](plan-suisse/01-socle.md)
2. [La terre](plan-suisse/02-terre.md)
3. [Le vivant](plan-suisse/03-vivant.md)
4. [Les gens](plan-suisse/04-gens.md)
5. [Blocs, objets, cuisine et recettes croisées](plan-suisse/05-objets.md)

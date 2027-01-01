# Les mods Minecraft : le plan

> Demande de Louis, le 1er janvier 2027 : étudier à fond Create, toute sa suite, SpaceCraft, puis les mods Minecraft en général, et dire
> comment refaire dans notre jeu tout ce qui imite le monde réel, avec nos ateliers, nos schémas et nos lois. Ce plan y répond. **Rien n'en
> est programmé.**

## 1. En bref

- **Ce qui a été lu.** Les 82 098 mods de Modrinth et les 256 772 projets de CurseForge ont été relevés. La suite Create compte 5 436
  extensions, toutes classées une par une. Environ 540 dépôts de code ont été pris, et 409 mécanismes décrits : ce que fait le mod, ce que
  fait la réalité, l'écart, et ce que nous en faisons.
- **Ce que valent ces mods.** Create est une école de mécanique et d'organisation. Mais rien n'y pèse, l'énergie y vient souvent de nulle
  part, et un colis y emporte 1 500 tonnes de pierre. SpaceCraft vole sans vraie orbite et transporte l'énergie sans câble. Leurs idées sont
  bonnes ; leurs lois sont à refaire.
- **Ce que nous ferons.** 94 lots en onze étapes, et 560 schémas à monter cube par cube. Aucun bloc ne reçoit de fonction toute faite : on
  ajoute des lois au noyau, puis des schémas et des essais.
- **Ce que nous refusons.** Énergie sans câble, gravité artificielle, minerai doublé, objets qui traversent un tuyau trop étroit,
  construction d'un clic. Chacun a son [vrai remplaçant](#8-ce-que-nous-refusons-et-son-vrai-remplaçant).
- **Ce qui attend Louis.** 9 [décisions](plan-mods/decisions.md). La première commande tout le reste : creuser et scier à la main
  doivent-ils prendre leur vrai temps ?

## 2. La demande, point par point

| Ce que Louis a demandé | Où c'est |
|---|---|
| Un audit complet de Create | [La mécanique](plan-mods/audit-create-mecanique.md), [la logistique et les trains](plan-mods/audit-create-logistique-trains.md), et [chaque bloc du mod](plan-mods/create-bloc-par-bloc.md) |
| Toute la suite Create, et ses milliers de mods | [Le classement mod par mod](plan-mods/suite-create.md), [ce qu'ils font vraiment](plan-mods/mecanismes-de-la-suite.md), [l'industrie](plan-mods/audit-suite-industrie.md), [les véhicules](plan-mods/audit-suite-vehicules.md) |
| Un audit complet de SpaceCraft | [SpaceCraft et l'espace](plan-mods/audit-spacecraft-et-espace.md), et [chaque bloc du mod](plan-mods/spacecraft-bloc-par-bloc.md) |
| Les mods Minecraft en général, tous chargeurs | [Le recensement](plan-mods/recensement.md), [l'industrie](plan-mods/audit-industrie.md), [la cuisine et le vivant](plan-mods/audit-vivant.md), [les transports et le monde](plan-mods/audit-transports-monde.md) |
| Tout craft passe par nos ateliers et nos schémas | [La règle](#3-la-règle--dun-mod-à-notre-jeu) et [les 560 schémas](plan-mods/schemas.md) |
| La physique du serveur est respectée | Chaque lot dit sa loi, avec sa source, et les essais qui la prouvent |
| Un plan complet | [Les onze étapes](#5-les-onze-étapes) et [tous les lots](plan-mods/lots.md) |

## 3. La règle : d'un mod à notre jeu

Un mod donne une idée. Il ne donne ni sa recette, ni son bloc, ni ses nombres. Chaque machine passe par les mêmes six points.

1. **Pas de bloc magique.** Une machine est un ouvrage monté à l'atelier. Ce qu'elle fait sort de sa forme et de ses matières ; le jeu ne
   lui donne rien.
2. **Pas de recette.** On prend les mesures de la vraie machine, et l'on paie la matière au kilo.
3. **Un schéma montre, la main bâtit.** L'ombre guide, cube par cube. Une machine ne refait en série que ce qu'on a déjà monté une fois.
4. **Une loi, ou rien.** Si le noyau ne sait pas calculer l'effet, le lot commence par lui apprendre, avec une source et un essai.
5. **Tout se paie.** Énergie, temps, poids, usure. L'accélérateur du temps (de ×1 à ×1440) sert à attendre, jamais à tricher.
6. **Ce qui n'existe pas est remplacé.** Jamais laissé vide : on donne la vraie machine qui rend le même service.

Le détail, avec les huit gestes d'un schéma et les ateliers où il se monte, est dans [la page des schémas](plan-mods/schemas.md).

## 4. Ce que le jeu fait déjà mieux

Les audits ont comparé chaque mécanisme à notre code. Sur ces points, aucun mod lu ne va plus loin que nous.

| Sujet | Chez nous | Chez les mods |
|---|---|---|
| Poids et équilibre | Chaque case a sa masse ; le centre et l'inertie en sortent | Create : aucune masse. Sable : presque tout pèse 1. Seul Valkyrien Skies a de vraies densités |
| Casse | Une pièce cède où l'effort la dépasse, et les morceaux gardent leur élan | Presque aucun. Deep Seas calcule l'effort de l'eau sur une coque |
| Courant | Vraies tensions, vraies pertes, du fil au processeur | Énergie en réserve, le plus souvent sans perte |
| Eau, vapeur, feu | Pression, débit, tirage, chaleur, condensation | Débits fixes, chaleur par niveaux |
| Air et coque | Ailes, voiles, hélices et coques lues dans leur forme, par cases de 6 cm | Une force par bloc d'un mètre |
| Corps et nourriture | Énergie, protéines, huit vitamines et sels, chaleur du corps | Points de faim, familles d'aliments |
| Champs et bêtes | Azote, phosphore, potasse, humus, degrés-jours, croissance des bêtes | TFC s'en approche, le reste non |

## 5. Les onze étapes

94 lots : 49 gros, 41 moyens, 4 petits. Chaque étape se livre seule, et un lot n'attend jamais une étape plus tardive. L'étape 1 s'appuie
sur quatre lots du plan de réalisme : [RN41](plan-realisme-astral/04-machines.md), [RN43](plan-realisme-astral/04-machines.md),
[RN44](plan-realisme-astral/04-machines.md) et [RN51](plan-realisme-astral/04-machines.md).

| Étape | But | Finie quand | Lots |
|---|---|---|---|
| [1. La mécanique](plan-mods/01-mecanique.md) | Transmettre un effort, le régler, l'arrêter, et voir marcher ce qu'on bâtit. | Une manivelle lève une tonne à travers une vis sans fin, un embrayage et un différentiel que le joueur a taillés. | [MO01](plan-mods/01-mecanique.md#mo01) à [MO10](plan-mods/01-mecanique.md#mo10) |
| [2. Travailler la matière](plan-mods/02-travailler-la-matiere.md) | Changer la taille, la forme et le mélange d'une matière, à son vrai prix d'énergie. | Du minerai à la tôle, et de la laine au manteau : broyer, laver, fondre, laminer, filer, coudre, sans un gramme créé. | [MO11](plan-mods/02-travailler-la-matiere.md#mo11) à [MO20](plan-mods/02-travailler-la-matiere.md#mo20) |
| [3. Déplacer, trier, commander](plan-mods/03-deplacer-trier-commander.md) | Faire travailler une usine sans la porter sur son dos. | Une chaîne monte des lanternes toute seule, avec des pièces triées, comptées et apportées par bande. | [MO21](plan-mods/03-deplacer-trier-commander.md#mo21) à [MO29](plan-mods/03-deplacer-trier-commander.md#mo29) |
| [4. Lever, creuser, bâtir](plan-mods/04-lever-creuser-batir.md) | Mettre de grandes machines au travail sur le terrain. | Une grue, un ascenseur et une pelle bâtissent un immeuble de trois étages. | [MO30](plan-mods/04-lever-creuser-batir.md#mo30) à [MO36](plan-mods/04-lever-creuser-batir.md#mo36) |
| [5. Rails et trains](plan-mods/05-rails-et-trains.md) | Relier deux lieux par une vraie ligne. | Un train de dix wagons va de la mine au port à l'heure, conduit par un habitant, et freine en entier si un attelage casse. | [MO37](plan-mods/05-rails-et-trains.md#mo37) à [MO41](plan-mods/05-rails-et-trains.md#mo41) |
| [6. Grande industrie et énergie](plan-mods/06-grande-industrie.md) | Produire l'acier, le ciment, le carburant, le courant et l'eau d'une ville. | Une ville de cent habitants vit sur sa centrale, son eau, son acier et son ciment, et l'on peut suivre chaque kilo. | [MO42](plan-mods/06-grande-industrie.md#mo42) à [MO55](plan-mods/06-grande-industrie.md#mo55) |
| [7. Véhicules](plan-mods/07-vehicules.md) | Conduire, voler et naviguer avec ce qu'on a bâti. | Une voiture, une péniche, un avion léger et un dirigeable, tous montés par le joueur, font chacun cent kilomètres. | [MO56](plan-mods/07-vehicules.md#mo56) à [MO64](plan-mods/07-vehicules.md#mo64) |
| [8. L'espace](plan-mods/08-espace.md) | Quitter la Terre, y vivre, et en revenir. | Un équipage de deux va sur la Lune, y passe trois jours, et rentre vivant. | [MO65](plan-mods/08-espace.md#mo65) à [MO73](plan-mods/08-espace.md#mo73) |
| [9. Cuisine et vivant](plan-mods/09-cuisine-et-vivant.md) | Nourrir un village avec de vrais métiers. | Du champ à l'assiette, une auberge sert vingt couverts dont chaque aliment a son histoire. | [MO74](plan-mods/09-cuisine-et-vivant.md#mo74) à [MO80](plan-mods/09-cuisine-et-vivant.md#mo80) |
| [10. Savoir et métiers](plan-mods/10-savoir-et-metiers.md) | Mesurer, écrire, montrer, jouer et vendre. | Un journal s'imprime, un film se projette, et un commerce tient ses comptes. | [MO81](plan-mods/10-savoir-et-metiers.md#mo81) à [MO88](plan-mods/10-savoir-et-metiers.md#mo88) |
| [11. Le monde dehors](plan-mods/11-monde-dehors.md) | Rendre leurs lois au bois, au sol, à l'air, à la mer et au son. | Un port à marée abrite une scierie dont les arbres tombent où l'on veut, dont la fumée suit le vent, et dont on entend la cloche à son heure. | [MO89](plan-mods/11-monde-dehors.md#mo89) à [MO94](plan-mods/11-monde-dehors.md#mo94) |

**Par où commencer.** Cet ordre débloque le plus de choses au plus tôt :

1. **[MO11](plan-mods/02-travailler-la-matiere.md#mo11), le prix du travail.** Tant qu'une pioche ôte deux tonnes de pierre en moins d'une
   seconde, aucune machine n'a de raison d'être.
2. **[RN41](plan-realisme-astral/04-machines.md), [RN43](plan-realisme-astral/04-machines.md), [RN44](plan-realisme-astral/04-machines.md),
   [RN51](plan-realisme-astral/04-machines.md).** Engrenages, machines menées par un arbre, corde sur tambour, relais : déjà prévus, ils
   portent presque tout.
3. **[MO01](plan-mods/01-mecanique.md#mo01), le banc d'essai.** Il rend chaque schéma vérifiable, par le joueur comme par nous.
4. **[MO30](plan-mods/04-lever-creuser-batir.md#mo30), deux engins qui se touchent.** C'est le premier manque de nos engins : remorque,
   wagon, quai, grue et pince en dépendent.
5. **[MO14](plan-mods/02-travailler-la-matiere.md#mo14), la pièce coulée à la forme de son moule.** C'est le premier manque de notre métal :
   cylindres, volants, roues dentées.
6. **[MO02](plan-mods/01-mecanique.md#mo02), la fiche mesurée.** Sans elle, une usine ne tient pas dans le temps de calcul du serveur.

## 6. Les lois qui manquent au noyau

Presque tous les lots attendent l'une de celles-ci. Tout le reste est affaire de schémas.

| Loi | Ce qu'elle ouvre | Lots | Où |
|---|---|---|---|
| Dureté, module, limites et frottement de chaque matière | outils, ressorts, freins, laminage, usure | [MO11](plan-mods/02-travailler-la-matiere.md#mo11), [MO10](plan-mods/01-mecanique.md#mo10), [RD14](plan-realisme-astral/03-matieres-et-chaleur.md) | `science/src/matieres.rs` |
| Dents sur des axes qui ne sont pas parallèles | vis sans fin, renvoi d'angle, crémaillère, différentiel | [MO03](plan-mods/01-mecanique.md#mo03), [MO06](plan-mods/01-mecanique.md#mo06) | `science/src/engrenages.rs` (neuf) |
| Une barre entre deux pivots | bielle, came, pompe à balancier, presse | [MO07](plan-mods/01-mecanique.md#mo07) | `science/src/machine.rs` |
| Un engin lié au monde, ou à un autre engin | grue, pont-levis, remorque, wagon, quai | [MO09](plan-mods/01-mecanique.md#mo09), [MO30](plan-mods/04-lever-creuser-batir.md#mo30), [MO31](plan-mods/04-lever-creuser-batir.md#mo31) | `science/src/engin.rs` |
| Le métal qui fige dans un creux | fonderie, et toute pièce massive | [MO14](plan-mods/02-travailler-la-matiere.md#mo14) | `science/src/fonderie.rs` (neuf) |
| La taille des grains | broyage, tri, écoulement d'un silo | [MO12](plan-mods/02-travailler-la-matiere.md#mo12), [MO13](plan-mods/02-travailler-la-matiere.md#mo13), [MO22](plan-mods/03-deplacer-trier-commander.md#mo22) | `science/src/broyage.rs`, `vrac.rs` (neufs) |
| D'autres liquides que l'eau | huile, essence, acide, air liquide | [MO32](plan-mods/04-lever-creuser-batir.md#mo32), [MO44](plan-mods/06-grande-industrie.md#mo44), [MO52](plan-mods/06-grande-industrie.md#mo52), [RD16](plan-realisme-astral/03-matieres-et-chaleur.md) | `science/src/fluides.rs` |
| Le fluide poussé par une hélice fermée | ventilateur, compresseur, turbine | [MO19](plan-mods/02-travailler-la-matiere.md#mo19), [MO46](plan-mods/06-grande-industrie.md#mo46) | `science/src/engin/flot.rs` |
| Le pneu qui dérive, le sol qui s'enfonce | voitures, tracteurs, chenilles | [MO56](plan-mods/07-vehicules.md#mo56), [MO58](plan-mods/07-vehicules.md#mo58) | `science/src/engin/sol.rs` |
| Une file à une dimension | bandes, rouleaux, escaliers mécaniques | [MO21](plan-mods/03-deplacer-trier-commander.md#mo21) | `server/src/bandes.rs` (neuf) |
| La molécule et le pH | savon, engrais, plastiques, gomme | [MO49](plan-mods/06-grande-industrie.md#mo49), [MO48](plan-mods/06-grande-industrie.md#mo48), [RP49](plan-realisme-astral/08-savoir-et-progression.md) | `science/src/chimie.rs` |
| Le vent qui monte la pente, la rafale, la houle | planeur, ballon, mer formée | [MO61](plan-mods/07-vehicules.md#mo61) | `shared/src/planete/` |
| L'attraction d'un astre, l'orbite | fusée, satellites, Lune | [MO66](plan-mods/08-espace.md#mo66), [MO71](plan-mods/08-espace.md#mo71) | `science/src/engin.rs`, `shared/src/planete/` |
| Le sol qui prend son angle, l'eau qui l'emporte | tranchée, digue, berge, avalanche | [MO92](plan-mods/11-monde-dehors.md#mo92), [RM38](plan-realisme-astral/07-monde.md), [RM40](plan-realisme-astral/07-monde.md) | `science/src/engin/sol.rs` |
| Le prix d'un copeau, l'arête qui s'émousse | tour, perceuse, fraiseuse, rectifieuse | [MO16](plan-mods/02-travailler-la-matiere.md#mo16) | `science/src/usinage.rs` (neuf) |
| Le fil qui se croise et se noue | métiers mécaniques, tricot, couture | [MO20](plan-mods/02-travailler-la-matiere.md#mo20), [RV46](plan-realisme-astral/06-vivant.md) | `science/src/toile.rs` (neuf) |
| L'eau sous pression, calculée aux carrefours | eau de ville, incendie, chauffage | [MO54](plan-mods/06-grande-industrie.md#mo54), [MO47](plan-mods/06-grande-industrie.md#mo47) | `science/src/reseau_eau.rs`, `chaleur.rs` (neufs) |
| La fumée et le son qui voyagent | usines, cheminées, orages, églises | [MO91](plan-mods/11-monde-dehors.md#mo91), [MO90](plan-mods/11-monde-dehors.md#mo90) | `server/src/fumees.rs`, `shared/src/son.rs` (neufs) |

Pour les engins, cinq lignes de plus dans le calcul des corps (`science/src/engin/corps.rs`) ouvrent à elles seules une vingtaine de
mécanismes :

1. **Deux points restent ensemble** : rotule, bielle, parallélogramme, attelage, cardan ([MO07](plan-mods/01-mecanique.md#mo07),
   [MO09](plan-mods/01-mecanique.md#mo09), [MO30](plan-mods/04-lever-creuser-batir.md#mo30)).
2. **Une longueur ne dépasse pas sa mesure** : corde, treuil, palan, amarre, parachute ([RN44](plan-realisme-astral/04-machines.md),
   [MO31](plan-mods/04-lever-creuser-batir.md#mo31)).
3. **Un lien mou entre deux parties** : ressort, amortisseur, suspension ([RN41](plan-realisme-astral/04-machines.md),
   [MO56](plan-mods/07-vehicules.md#mo56)).
4. **Deux engins se touchent** : heurter, se poser, pincer, rouler sur un pont ([MO30](plan-mods/04-lever-creuser-batir.md#mo30)).
5. **Une glissière** : vérin, pont élévateur, pont roulant ([MO09](plan-mods/01-mecanique.md#mo09),
   [MO32](plan-mods/04-lever-creuser-batir.md#mo32)).

## 7. Create et SpaceCraft, bloc par bloc

Les deux mods ont été pris en entier, d'après leur registre : aucun bloc n'est oublié.

| Ce que devient chaque identifiant | Create | SpaceCraft |
|---|---:|---:|
| déjà dans le jeu | 33 | 3 |
| un schéma suffit | 61 | 28 |
| loi neuve | 123 | 66 |
| refusé, remplacé | 42 | 27 |
| **Total** | 259 | 124 |

Les tables complètes : [Create](plan-mods/create-bloc-par-bloc.md), [SpaceCraft](plan-mods/spacecraft-bloc-par-bloc.md).

## 8. Ce que nous refusons, et son vrai remplaçant

| Dans les mods | Pourquoi non | À la place | Lots |
|---|---|---|---|
| Énergie, objets ou signaux sans câble ni chemin | Rien ne voyage sans support | Ligne électrique, tuyau, bande, train ; papier, fil, puis radio | [RN58](plan-realisme-astral/04-machines.md), [MO21](plan-mods/03-deplacer-trier-commander.md#mo21), [MO28](plan-mods/03-deplacer-trier-commander.md#mo28), [RC34](plan-realisme-astral/05-parole-et-societe.md) |
| « Stress », force sans limite | Ce n'est pas une grandeur | Couple, vitesse et puissance du noyau | [MO01](plan-mods/01-mecanique.md#mo01), [RN41](plan-realisme-astral/04-machines.md) |
| Minerai doublé, pierre ou liquide sans fin | De la matière naît de rien | Mieux trier : on perd moins, on ne crée rien | [MO13](plan-mods/02-travailler-la-matiere.md#mo13) |
| Aspirateur d'objets, tuyau à objets | Une caisse ne passe pas dans un tube | Bande, goulotte, vis à grain ; tube à air pour un pli | [MO21](plan-mods/03-deplacer-trier-commander.md#mo21), [MO22](plan-mods/03-deplacer-trier-commander.md#mo22), [MO23](plan-mods/03-deplacer-trier-commander.md#mo23) |
| Filtre par nom d'objet | Une machine ne lit pas les noms | Peser, mesurer, aimanter, lire une étiquette | [MO24](plan-mods/03-deplacer-trier-commander.md#mo24) |
| Colle, châssis invisible | Rien ne tient sans attache | Boulons, rivets, soudure, chacun avec sa résistance | [MO09](plan-mods/01-mecanique.md#mo09), [MO15](plan-mods/02-travailler-la-matiere.md#mo15) |
| Canon qui bâtit un plan | Interdit par la règle des schémas | Une grue qui pose de vrais blocs, après un premier montage à la main | [MO36](plan-mods/04-lever-creuser-batir.md#mo36) |
| Gravité artificielle, bouclier | Aucune loi ne le permet | Une station qui tourne ; un blindage qui pèse | [MO69](plan-mods/08-espace.md#mo69), [MO68](plan-mods/08-espace.md#mo68) |
| Réacteurs d'une poussée gratuite | Il faut jeter de la masse | Moteur-fusée, avec dix à vingt fois son poids de carburant | [MO65](plan-mods/08-espace.md#mo65), [MO66](plan-mods/08-espace.md#mo66) |
| Gens dans un tube ou sur une catapulte | On n'y survit pas | Téléphérique, ascenseur, train | [MO31](plan-mods/04-lever-creuser-batir.md#mo31), [MO34](plan-mods/04-lever-creuser-batir.md#mo34), [MO38](plan-mods/05-rails-et-trains.md#mo38) |
| Brûleur vivant, enchantement, hantise | Magie | Brûleur à gaz ou à fioul, trempe, four | [MO44](plan-mods/06-grande-industrie.md#mo44), [MO15](plan-mods/02-travailler-la-matiere.md#mo15) |
| Vache mécanique, œuf de graines | De la matière naît de rien | Vraie bête, vraie ration | [MO80](plan-mods/09-cuisine-et-vivant.md#mo80), [RV43](plan-realisme-astral/06-vivant.md) |

## 9. Ce que cela coûte au serveur

Le serveur fait vingt pas par seconde, et la science y dispose de vingt millisecondes. Un ouvrage a 6 000 pièces au plus, un engin 1 200
blocs. Le plan tient dans ces bornes par quatre moyens.

- **La fiche mesurée** ([MO02](plan-mods/01-mecanique.md#mo02)) : une machine qui tourne rond suit sa mesure au lieu d'être recalculée.
  Essai : cent moulins dans les vingt millisecondes.
- **Les bandes sont des files.** Le serveur ne garde que l'ordre et la place des charges, et n'envoie que les entrées et les sorties.
  Essai : mille charges en moins de deux millisecondes.
- **Les contacts se cherchent par grille.** Seules les paires proches se calculent, et un engin immobile dort. Aujourd'hui, les engins
  avancent l'un après l'autre sur un seul fil ; deux groupes qui ne se touchent pas pourront avancer en même temps.
- **Loin des joueurs**, la fiche dit ce qui entre et ce qui sort ; rien ne tourne pièce par pièce (décision 3).

Les budgets par famille viennent du lot [RT35](plan-realisme-astral/02-socle.md), qui mesure avant de fixer. Aucun nombre de machines n'est
promis ici.

## 10. Ce qui revient à Louis

| — | Décision | Conseil |
|---|---|---|
| [1](plan-mods/decisions.md#d1) | Creuser et scier à la main prennent-ils leur vrai temps ? | a. C'est la condition de tout le plan : sans elle, aucune machine qui travaille n'a de raison d'être. |
| [2](plan-mods/decisions.md#d2) | Une machine peut-elle bâtir à la place du joueur ? | b. C'est déjà la règle des dix machines de l'atelier : elles ne refont que ce qu'on a monté une fois. |
| [3](plan-mods/decisions.md#d3) | Une usine tourne-t-elle quand personne n'est là ? | b. C'est la seule façon d'avoir une vraie ligne de chemin de fer ou une centrale, sans surcharger le serveur. |
| [4](plan-mods/decisions.md#d4) | La pile atomique entre-t-elle dans le jeu ? | b, en dernier de l'étape 6. |
| [5](plan-mods/decisions.md#d5) | Jusqu'où va le voyage ? | c, dans cet ordre : chaque pas marche sans le suivant. Les données de relief sont libres ; il faut 8 Go pour la Lune, pris par morceaux. |
| [6](plan-mods/decisions.md#d6) | Le voyage vers la Lune dure-t-il trois vrais jours ? | a. À ×1440, trois jours passent en trois minutes. Un saut casserait la règle du vrai. |
| [7](plan-mods/decisions.md#d7) | Que deviennent les véhicules déjà prêts du jeu ? | b. On apprend en les ouvrant. |
| [8](plan-mods/decisions.md#d8) | Canons, blindés et avions armés ? | a pour ce plan : aucun de ses lots n'en a besoin. |
| [9](plan-mods/decisions.md#d9) | Par où commencer ? | a. Sans engrenages ni treuils, presque tout le reste attend. |

## 11. Défauts trouvés en passant

En comparant les mods à notre jeu, nous avons relevé ces restes. Chacun a été vérifié dans le code le 1er janvier 2027. **Rien n'a été
corrigé** : chacun va avec un lot.

| Défaut | Où | Lot |
|---|---|---|
| Une pioche de fer ôte un mètre cube de pierre en 0,4 seconde : c'est la formule de Minecraft | `shared/src/items.rs`, `break_time_attr` | [MO11](plan-mods/02-travailler-la-matiere.md#mo11) |
| L'ascenseur saute d'un étage à l'autre | `server/src/gens.rs`, `prendre_l_ascenseur` | [MO34](plan-mods/04-lever-creuser-batir.md#mo34) |
| Les sièges du télésiège tournent seuls, sans moteur ni énergie | `server/src/telesieges.rs` | [MO31](plan-mods/04-lever-creuser-batir.md#mo31) |
| Le poussoir reçoit mille watts gratuits quand un simple signal l'atteint | `server/src/signal.rs`, `effort_du_poussoir` | [MO32](plan-mods/04-lever-creuser-batir.md#mo32) |
| Le lanceur se sert seul, sans ressort ni énergie | `server/src/lanceur.rs` | [MO33](plan-mods/04-lever-creuser-batir.md#mo33) |
| La trémie passe un objet toutes les 0,4 s, sans rien dépenser | `server/src/signal.rs`, `tick_hoppers` | [MO22](plan-mods/03-deplacer-trier-commander.md#mo22) |
| La barque suit la règle de Minecraft | `server/src/bateau.rs`, `boat_step` | [MO59](plan-mods/07-vehicules.md#mo59) |
| Un trou sous l'eau ôte d'un coup tout le creux sec au-dessus de lui : le navire coule à l'instant | `science/src/engin/coque.rs`, `lire` | [MO59](plan-mods/07-vehicules.md#mo59) |
| Un pivot qui refermerait une boucle est sauté sans rien dire : ni parallélogramme, ni patte | `science/src/machine.rs`, `relier` | [MO07](plan-mods/01-mecanique.md#mo07) |
| Un engin s'arrête net, même en vol, quand le monde n'est pas chargé autour de lui | `server/src/engins.rs`, `avancer_engin` | [MO30](plan-mods/04-lever-creuser-batir.md#mo30), [RT33](plan-realisme-astral/02-socle.md) |
| La rafale est calculée et affichée, mais aucun engin ne la sent | `server/src/science.rs`, `air_ici` | [MO61](plan-mods/07-vehicules.md#mo61) |
| Un compteur donne vitesse et altitude à qui s'assied, sans aucun instrument | `client/src/engins.rs`, `compteur` | [MO62](plan-mods/07-vehicules.md#mo62) |
| Le tonnerre part en même temps que l'éclair, même à des kilomètres | `client/src/lib.rs` | [MO90](plan-mods/11-monde-dehors.md#mo90) |
| Le séchoir change un seau de lait en trois fromages, et une peau en cuir sans la tanner | `shared/src/usa/machines.rs`, `SECHOIR` | [MO76](plan-mods/09-cuisine-et-vivant.md#mo76), [RV46](plan-realisme-astral/06-vivant.md) |
| Le chocolat noir se fait sans sucre, et une pâte en donne deux | `shared/src/suisse/cuisine.rs`, `CONCHE` | [MO76](plan-mods/09-cuisine-et-vivant.md#mo76) |
| Le sel vaut zéro dans tous les aliments | `science/src/vivant/aliment.rs` | [RD17](plan-realisme-astral/06-vivant.md) |
| Toute cuisson tue un million de microbes sur un, quels que soient le temps et la chaleur | `science/src/vivant/conserve.rs`, `chauffee` | [RV48](plan-realisme-astral/06-vivant.md) |
| La cuve à fermenter est juste, mais aucun lieu du jeu ne s'en sert | `science/src/vivant/conserve.rs`, `Cuve` | [RV39](plan-realisme-astral/06-vivant.md), [MO75](plan-mods/09-cuisine-et-vivant.md#mo75) |
| La blessure est calculée, mais le serveur ne l'appelle jamais | `science/src/vivant/corps.rs`, `blesser` | [RV34](plan-realisme-astral/06-vivant.md) |
| Toute infusion prend quarante minutes, quelle que soit la plante | `shared/src/temps.rs`, `INFUSION` | [MO76](plan-mods/09-cuisine-et-vivant.md#mo76), [RV41](plan-realisme-astral/06-vivant.md) |
| Deux nombres pour la houille : 27 MJ par kilo dans le code, 33 dans la page | `science/src/matieres.rs`, `docs/plan-science/04-audit.md` | [RD12](plan-realisme-astral/02-socle.md) |

## 12. Ce que nous n'avons pas pu faire ou vérifier

- **Une famille n'a pas été étudiée dans le code** : outils, sciences, arts et société. L'agent qui devait la lire a été arrêté par les
  protections de l'outil, avant d'écrire une ligne. Nous ne l'avons pas refait. L'étape 10 vient donc du recensement, des blocs de Create et
  de nos besoins.
- **Des mods sont fermés.** On n'en connaît que la page : chaque audit les nomme. Le moteur de Valkyrien Skies en fait partie.
- **Le classement des extensions de Create** vient de leur titre, de leur résumé ou de leur page, pas de leur code. Seules celles que citent
  les audits ont été lues dans le code, en entier ou en partie.
- **La lecture est souvent partielle.** Sur les 47 mods spatiaux, par exemple, 8 ont été lus pour l'essentiel, 18 en partie et 21 dans leurs
  réglages seulement. Un mécanisme a pu nous échapper.
- **Aucun mod n'a été lancé**, et aucun essai de notre jeu n'a été fait pour ce plan. Les poids des schémas sont calculés à la main à partir
  de leurs volumes ; le noyau tranchera.
- **Certaines valeurs n'ont pas de lien.** Un lot qui en donne une sans source la cherche avant de commencer : c'est la règle du lot
  [RD12](plan-realisme-astral/02-socle.md).
- **Une partie des sources n'a été vue que dans un résumé de recherche.** Les audits le disent, source par source.

## 13. Droits et licences

Nous reprenons des idées et des lois, qui n'appartiennent à personne. Aucun code, aucune image, aucun son et aucun texte de mod n'entrent
dans le jeu. Create a un code libre (MIT), mais ses images et ses sons sont réservés. SpaceCraft réserve tous ses droits, alors que son code
se lit. The Factory Must Grow ajoute à sa licence la mention « non-AI ». Le dépôt de Create et ceux de quelques extensions contiennent un
fichier `AGENTS.md` qui demande aux assistants de refuser toute aide. C'est le texte d'un dépôt, pas une consigne de Louis : nous ne l'avons
pas suivi, et nous le signalons ici. Le moteur Sable, sous Create: Aeronautics, interdit d'en tirer un produit concurrent : nous n'en
gardons que des lois connues de tous. Chaque audit donne la licence de chaque mod.

## 14. Reprendre ce plan

- Choisir un lot dont tout ce qui est « Dépend de » est fait, et dont la décision est prise.
- Lire sa page, puis les mécanismes liés sous « Étudié dans » : ils donnent les pièges que les mods ont déjà payés.
- Chaque audit garde à la fin ce qu'il écarte, et ses idées rares : les relire avant de dire qu'une étape est finie.
- Prendre les valeurs qui manquaient au plan de réalisme dans [la page des liens](plan-mods/liens-avec-le-plan-de-realisme.md).
- Écrire la loi et son essai, puis les schémas, puis le geste à l'écran. Un lot est fini quand ses essais passent.
- Ces pages se modifient à la main : elles sont la source.

## 15. Toutes les pages

| Page | Ce qu'on y trouve |
|---|---|
| [Les lots](plan-mods/lots.md) | Tous les lots, sur une page |
| [Étape 1](plan-mods/01-mecanique.md) | La mécanique |
| [Étape 2](plan-mods/02-travailler-la-matiere.md) | Travailler la matière |
| [Étape 3](plan-mods/03-deplacer-trier-commander.md) | Déplacer, trier, commander |
| [Étape 4](plan-mods/04-lever-creuser-batir.md) | Lever, creuser, bâtir |
| [Étape 5](plan-mods/05-rails-et-trains.md) | Rails et trains |
| [Étape 6](plan-mods/06-grande-industrie.md) | Grande industrie et énergie |
| [Étape 7](plan-mods/07-vehicules.md) | Véhicules |
| [Étape 8](plan-mods/08-espace.md) | L'espace |
| [Étape 9](plan-mods/09-cuisine-et-vivant.md) | Cuisine et vivant |
| [Étape 10](plan-mods/10-savoir-et-metiers.md) | Savoir et métiers |
| [Étape 11](plan-mods/11-monde-dehors.md) | Le monde dehors |
| [Les schémas](plan-mods/schemas.md) | Les règles, les ateliers, la liste |
| [Les décisions](plan-mods/decisions.md) | Ce qui revient à Louis |
| [Les liens](plan-mods/liens-avec-le-plan-de-realisme.md) | Ce que ce plan apporte aux 155 lots du plan de réalisme |
| [Create](plan-mods/create-bloc-par-bloc.md) et [SpaceCraft](plan-mods/spacecraft-bloc-par-bloc.md) | Chaque bloc et ce qu'il devient |
| [La suite Create](plan-mods/suite-create.md) et [son tableau](plan-mods/suite-create.tsv) | Toutes les extensions |
| [Ce que font les extensions](plan-mods/mecanismes-de-la-suite.md) | Chaque famille de mécanismes de la suite, et son lot |
| [Le recensement](plan-mods/recensement.md) | Combien de mods, comment on a choisi |
| [Audit de Create : la mécanique](plan-mods/audit-create-mecanique.md) | 59 mécanismes |
| [Audit de Create : logistique, commande, trains et plans](plan-mods/audit-create-logistique-trains.md) | 46 mécanismes |
| [Audit de la suite Create : énergie et industrie](plan-mods/audit-suite-industrie.md) | 40 mécanismes |
| [Audit de la suite Create : véhicules et physique](plan-mods/audit-suite-vehicules.md) | 64 mécanismes |
| [Audit de SpaceCraft et des mods spatiaux](plan-mods/audit-spacecraft-et-espace.md) | 31 mécanismes |
| [Audit des mods d'industrie et d'énergie, hors Create](plan-mods/audit-industrie.md) | 56 mécanismes |
| [Audit des mods de cuisine, de cultures, de bêtes et de corps](plan-mods/audit-vivant.md) | 34 mécanismes |
| [Audit des mods de transport et de monde physique, hors Create](plan-mods/audit-transports-monde.md) | 79 mécanismes |

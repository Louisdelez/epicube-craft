# 08 — Le vivant et la société (étape S8)

Une culture n'avance plus « une chance sur sept par tick ». Elle vit ses journées : elle reçoit la lumière de sa latitude, boit ce
que l'air lui prend, puise l'azote de sa terre, fait des feuilles puis du grain, et meurt si l'une de ces choses manque. La terre
garde ce qu'on lui rend et perd ce qu'on lui prend. Une bête mange, grandit, donne du lait ou des œufs selon ce qu'elle reçoit. Un
corps brûle ce qu'il mange et refroidit selon ce qu'il porte.

Rien n'est tiré au sort. Tout est comparé à de vraies mesures : les rendements de la FAO, les cent cinquante ans de Broadbalk, les
registres de fourrures de la baie d'Hudson, les rennes de Saint-Matthieu, les comptages de Mendel, la courbe d'Ebbinghaus.

## Où c'est

| Quoi | Fichier |
|---|---|
| Le ciel d'une journée : rayonnement, durée du jour, évapotranspiration | `science/src/vivant/ciel.rs` |
| Un mètre carré de terre : eau, azote, phosphore, potasse, humus, pH | `science/src/vivant/sol.rs` |
| Les 33 cultures et leurs constantes | `science/src/vivant/cultures.rs` |
| Une plante : lumière interceptée, croissance, stades, freins, récolte | `science/src/vivant/plante.rs` |
| Ce que valent les aliments : énergie, vitamines, poison | `science/src/vivant/aliment.rs` |
| Un corps : ce qu'il brûle, son eau, sa chaleur, son sang, ses manques | `science/src/vivant/corps.rs` |
| Les bêtes de ferme : entretien, croissance, lait, œufs, portées | `science/src/vivant/bete.rs` |
| Les populations : prise durable, proie et chasseur, troupeau et pâture | `science/src/vivant/peuple.rs` |
| L'hérédité : Mendel, sélection, consanguinité | `science/src/vivant/heredite.rs` |
| Ce qui se garde et ce qui se gâte ; la fermentation | `science/src/vivant/conserve.rs` |
| Ce qu'un champ nourrit, apprentissage, oubli, prix du grain | `science/src/vivant/societe.rs` |
| Les blocs du jeu traduits en cultures et en terres | `shared/src/vivant_jeu.rs` |
| De quoi chaque mets est fait, et combien de temps il se garde | `shared/src/aliments.rs` |
| La vraie terre des champs du monde, sauvegardée à côté de lui | `server/src/terroir.rs` |
| Les bêtes de ferme du monde : ce qu'elles paissent, donnent et portent | `server/src/etable.rs` |
| Le corps de chaque joueur : faim, soif, chaleur, vitamines | `server/src/organisme.rs` |
| Les vivres qui se gâtent et le prix du grain | `server/src/vivres.rs` |
| Le gibier de chaque région, que la chasse entame | `server/src/gibier.rs` |

## Les lois

- **Le ciel.** Le rayonnement hors atmosphère vient de la latitude et du jour de l'année (FAO 56) ; les nuages en laissent passer du
  quart aux trois quarts (Ångström). L'évapotranspiration de référence est celle de Penman-Monteith.
- **La plante.** Ses feuilles interceptent la lumière selon Beer et Lambert ; chaque mégajoule intercepté fait tant de grammes de
  matière sèche, selon l'espèce (2,6 pour le blé, 3,3 pour le maïs en C4). La chaleur règle son rythme (Wang-Engel) et ses stades se
  comptent en degrés-jours. Elle boit ce que l'air lui prend, et ferme ses feuilles quand ses racines ne trouvent plus assez. Le plus
  rare de ses besoins la freine, et lui seul (Liebig) : froid, chaleur, ombre, soif, noyade, azote, phosphore, potasse, acidité,
  abeilles. Une légumineuse prend son azote à l'air.
- **La terre.** Son eau suit un bilan qui se ferme : la pluie entre, ce qu'elle ne tient pas s'écoule, le soleil et la plante en
  prennent. Son humus se minéralise comme dans RothC, avec son facteur de chaleur et son rapport carbone sur azote de onze : le
  fumier lui en rend, la paille lui en prend d'abord. Six textures, du sable à la tourbe, chacune avec son eau utile et son
  pouvoir tampon.
- **Le corps.** Il brûle ce que dit Mifflin-St Jeor, multiplié par son effort. Sa chaleur suit un bilan de peau : convection,
  rayonnement, évaporation, sueur (Gagge, ISO 7730) ; dans l'eau froide, cent fois plus vite. Le frisson le réchauffe mais use le
  sucre de ses muscles : au bout de trois heures il faiblit, et le froid gagne. Son eau se perd par la peau, le souffle et les
  reins ; ses huit vitamines ont chacune sa réserve et son mal.
- **Les bêtes.** L'entretien suit la loi de Kleiber (la masse à la puissance trois quarts) ; ce qui reste fait du croît, selon la
  courbe de Gompertz de l'espèce. Le ruminant tire son énergie des fibres, le porc et la poule du grain. Le lait suit la courbe de
  Wood ; la poule pond quand les jours sont longs.
- **Les populations.** Croissance logistique et plus grande prise durable à `rK/4` (Schaefer) : en prendre plus, et le stock
  s'éteint. Proie et chasseur selon Rosenzweig-MacArthur. Un troupeau sur une pâture qui repousse lentement la dépasse, puis
  s'effondre.
- **L'hérédité.** Chaque parent donne au hasard l'un de ses deux gènes ; le dominant cache le récessif. Ce qu'une lignée gagne est
  l'héritabilité fois l'écart des parents choisis (`R = h²S`). Un petit troupeau perd sa diversité de `1/(2 Ne)` par génération.
- **Les microbes.** Leur croissance suit Ratkowsky et s'arrête quand l'eau libre ou l'acidité manquent : c'est pourquoi le sel, le
  sucre, le séchage, le vinaigre et le froid conservent. La levure fait 0,47 gramme d'alcool par gramme de sucre et s'arrête vers
  quinze degrés.

## Ce qui est vérifié

Les essais sont dans `science/tests/vivant.rs` (32 essais), et dans les cinq fichiers du serveur (`terroir`, `etable`, `gibier`,
`organisme`, `vivres`).

| Essai | Ce qu'il compare | Résultat |
|---|---|---|
| `le_ciel_de_la_fao` | L'exemple 18 de la FAO 56 (Bruxelles) | 3,88 mm contre 3,9 |
| `les_champs_du_monde` | Blé à Paris, maïs dans l'Iowa, riz aux Philippines, soja, pommes de terre, betteraves, orge, tournesol | 9,6 — 12,0 — 8,0 — 4,1 — 83,8 — 62,6 — 6,7 — 4,0 t/ha |
| `cent_ans_de_blé` | Broadbalk, Rothamsted, depuis 1843 | rien 1,0 t/ha, fumier 6,7, azote seul 2,8 |
| `l_azote_se_compte` | Le bilan d'azote se ferme à 1e-6 près ; fixation d'un haricot | 41 kg N/ha pris à l'air |
| `chaque_echec_a_sa_raison` | Riz sur sable, thé en terre calcaire, courges sans abeilles, orge dans le noir | chaque frein nommé |
| `la_rotation_nourrit` | Blé après blé, après paille, après soja enfoui | la rotation vaut deux tonnes |
| `ce_qu_il_brule` | Mifflin-St Jeor, 70 kg et 60 kg | 1 649 et 1 302 kcal |
| `le_froid_et_le_chaud` | ISO 11079 : les clo qu'il faut à -10 et -30 degrés ; l'eau glacée | assis il faut 4,5 clo ; cœur à 28 degrés en 1,9 h |
| `sans_manger_sans_boire` | Jeûne total ; soif à l'ombre et au désert | 56 jours ; 4,7 jours et 0,8 |
| `les_maux_de_la_disette` | Riz blanc, pain et lard, maïs seul | béribéri 36 j, scorbut 62, pellagre 72 |
| `le_sang_et_le_poison` | Une plaie d'un demi-litre à l'heure ; un litre perdu | mort en 4,5 h ; plasma en 70 h, globules en 26 j |
| `le_poulet_et_le_cochon` | Indices de consommation réels | poulet 2,72 kg et 1,53 ; cochon 93 jours et 2,46 |
| `le_lait` | Une Holstein bien nourrie, et au foin | 7 755 L et 4 895 L en dix mois |
| `les_oeufs` | Pondeuse sous seize heures de lumière, et au jour de Paris | 328 et 167 œufs par an |
| `les_petits` | Gestations : vache 283 j, mouton 147, lapin 31, cochon 114 | à un jour près |
| `la_plus_grande_prise` | Schaefer : prendre 0,9 puis 1,1 fois `rK/4` | tient ; éteint en 39 ans |
| `le_lievre_et_le_lynx` | Baie d'Hudson : un tour en 9,6 ans | 9,4 ans, le lynx suit de 3 |
| `les_rennes_de_saint_matthieu` | 29 en 1944, 6 000 en 1963, 42 en 1966 | 1 099 en 1957, 5 883 en 1963, 20 en 1966 |
| `les_pois_de_mendel` | 5 474 ronds pour 1 850 ridés ; 315-108-101-32 | 3,04 pour 1 ; khi-deux 4,1 |
| `l_equation_de_l_eleveur` | `R = h²S` ; le progrès laitier de la Holstein | 0,30 ; 130 kg par an |
| `le_petit_troupeau` | Wright : un taureau pour cinquante vaches | Ne = 3,92 ; diversité 0,61 après dix générations |
| `ce_qui_se_garde` | Viande, lait pasteurisé, pain | 15 j à 0 degré, 6,2 à 4, 1,0 à 20 ; pain moisi en 7 j |
| `le_sel_le_sec_et_l_acide` | Jambon sec, viande séchée, choucroute, miel, confiture | tous passent l'année |
| `le_vin` | Un moût à 220 g de sucre par litre | 13,0 degrés en 13 jours |
| `la_loi_de_king` | Gregory King, 1696 | à 12 % près sur les cinq paliers |
| `la_courbe_de_l_oubli` | Ebbinghaus, 1885, sept points | à 4 points de pourcentage près |
| `le_ble_vit_sa_saison` | Un blé de printemps dans le jeu, semé en avril | mûr en 100 jours, 2,9 t/ha sans engrais, 5,5 avec |
| `la_terre_s_epuise_et_se_refait` | Vingt ans de blé sur blé dans le jeu | de 3,4 à 2,4 t/ha (moyennes de cinq ans), puis 5,5 avec du fumier |
| `le_pre_nourrit_selon_sa_taille` | Une vache sur 46 m de pré, puis sur 6 m | elle donne son lait ; elle meurt de faim en 54 jours |
| `une_portee` | Une truie saillie dans le jeu | 11 porcelets au bout de 114 jours |
| `la_selection` | Deux cents bêtes, cinq générations, un cinquième gardé : les meilleures, ou au hasard | 1,40 fois la race ; 1,01 |
| `la_chasse_vide_et_la_region_se_refait` | Les ours d'une région vidée | 29 % en cinq ans, 97 % en vingt |
| `un_jour_sans_boire_ni_manger` | Le joueur privé de tout | faim 8 sur 20 après un jour ; mort de soif en trois jours |
| `le_froid` | Une nuit d'hiver dehors ; l'eau glacée, habillé | cœur à 35,8 degrés, vivant ; mort en 3,6 h |
| `la_cave_et_la_glace` | Soixante viandes, trois jours, à 21 et à 2 degrés | 2 restent ; 45 restent |
| `le_prix_du_grain` | Huit années dans la plaine du Kanto, en Suisse et dans l'Iowa | de 0,95 à 1,00 ; de 1,00 à 2,29 ; de 1,00 à 1,68 fois le cours |

## Dans le jeu

- Chaque case labourée a son mètre carré de terre : son eau, son azote, son humus, son pH, et la plante qui s'y trouve. Tout cela
  est gardé dans `champs_d<monde>.txt`, à côté du monde, comme les meules de fromage.
- Le temps se compte sur l'horloge du monde, pas sur les ticks du chunk : un champ laissé seul a poussé quand on revient. Un jour
  du monde (vingt-quatre heures à l'échelle ×1, voir `../plan-temps.md`) vaut un jour de plante. Au-delà de quatre cents jours sans visite, on ne rattrape pas plus loin.
- Le climat est le vrai : sur la Terre, les normales ERA5 du lieu et du mois (`planete::air`) ; ailleurs, celles du lieu que le pays
  déclare (`vivant_jeu::lieu_du_monde`). La pluie du mois tombe les jours où il pleut, pas tous les jours.
- La terre vient du bloc : une terre labourée vaut un limon, le sable reste du sable, la tourbe est acide et riche. Plus il pleut
  dans l'année, plus la terre est acide et riche en humus.
- Semer pose la plante ; récolter emporte le grain et laisse la paille, qui rend son azote. Ce que l'on ramasse est proportionné à ce
  que la plante a vraiment fait : une plante à moitié freinée rend la moitié. Les graines, elles, viennent toujours.
- Un champ que personne n'a semé (celui d'un village, celui d'un monde d'avant) est pris où il en est, avec les feuilles et l'azote
  qu'il doit avoir. Le paysan moissonne, arrache les plantes mortes et ressème.
- La courge et la pastèque ne vivent qu'une saison : la tige mûre donne un fruit, un seul, puis il faut la ressemer.
- Arrachée avant l'heure, une plante rend ce qu'on avait mis en terre, rien de plus.
- La lumière et la pluie viennent du ciel : sous un toit, pas une goutte et la seule lumière de côté ; sous un feuillage, sept
  gouttes sur dix et une part du jour. Une serre de verre laisse passer le jour mais pas la pluie. Une lanterne ne fait pas pousser le blé. Essai : 481 g/m² de blé dehors,
  4 sous la pierre, 265 sous une serre qu'on n'arrose pas.
- La houe, sur une terre labourée ou une plante, dit ce qu'il en est, sans rien user : la terre, son eau, son azote, son pH, le temps
  du jour, le stade et la masse de la plante, ce qui l'a le plus freinée, l'eau voisine et l'ombre. En français, anglais et japonais.
- L'engrais ne hâte plus rien par lui-même : une poignée vaut une vraie fumure, 120 kg d'azote, 40 de phosphore et 80 de potassium
  à l'hectare, et la plante s'en sert si elle en manque.
- La règle `vrai_vivant` (vraie par défaut) commande tout cela, champs et bêtes ; levée, l'ancienne règle revient. Rien de tout
  cela dans l'Astral, qui ne change pas.
- La règle `rythme_du_vivant` (1 par défaut, la réalité) fait vivre aux plantes et aux bêtes plusieurs journées par jour du monde.

### Les bêtes de ferme

- La vache, le mouton, le yack, la chèvre, le cochon et la poule vivent selon `bete.rs`. Le cheval, le lapin et la dinde gardent
  l'ancienne règle.
- Ce qu'une bête paît, c'est l'herbe qu'elle peut atteindre : les blocs d'herbe d'un seul tenant, jusqu'à vingt-quatre mètres,
  clôtures comprises. Un pré donne ce que sa lumière, sa chaleur et son eau lui permettent ; les bêtes qui l'habitent se le partagent.
  L'hiver, il ne donne presque rien : il faut du foin.
- Une botte de foin ou de paille à six blocs se partage entre elles ; à la main, chaque fourrage compte pour son vrai poids sec.
- Le lait suit la courbe de lactation, et il faut avoir vêlé ; la laine pousse au jour le jour ; la poule pond selon la durée du
  jour ; une portée dure sa vraie gestation. La viande et la laine rendues suivent le vrai poids.
- Le fumier d'une bête va aux terres labourées à huit blocs : l'azote revient au champ.
- Chaque bête vaut plus ou moins que sa race : d'une vache à l'autre le lait varie d'un cinquième, et trois dixièmes de cette variance
  se transmettent. Garder les meilleures à chaque génération améliore le troupeau, comme dans une vraie ferme.
- La main vide sur une bête dit son poids, sa faim, son lait, sa laine et ses petits.
- Une bête dont personne ne s'est jamais occupé trouve toujours de quoi vivre ; loin des joueurs, le temps des autres attend.

### Le gibier

- Chaque espèce sauvage peuple chaque carré de deux kilomètres. Ce que la région porte suit la loi de Damuth (plus une bête est
  grosse, moins il y en a) ; la vitesse à laquelle elle se refait suit celle de Hennemann (un lapin vite, un ours en vingt ans).
- Une bête tuée par un joueur est une bête de moins. Là où il n'en reste que la moitié, il en naît deux fois moins ; là où il n'en
  reste pas, on n'en voit plus, jusqu'à ce que les régions voisines la repeuplent. Le jeu prévient à la moitié et à la dernière.
- Les bêtes d'un éleveur ou d'un maître ne comptent pas.

### Le corps du joueur

- La barre de faim est son sucre (8 400 kJ dans le foie et les muscles) et ce que son ventre digère. Vide, elle ne tue pas : le
  corps vit sur sa graisse, puis sur ses muscles, et meurt en des semaines. Mais on ne court plus.
- Une barre de gouttes montre son eau. On boit la main vide sur l'eau douce, au tokkuri, au lait, au thé, et par ce qu'on mange.
  L'eau de mer donne plus soif encore. Vide (dix pour cent de moins), on délire ; à dix-sept, on meurt.
- Il brûle ce que ses efforts valent en kilojoules, au mètre couru et au bloc cassé, et refroidit selon l'air, le vent, l'eau, le
  toit, le feu et ce qu'il porte. On s'habille selon la saison ; les pièces chaudes s'y ajoutent.
- Huit vitamines : le jeu dit laquelle s'épuise et quoi manger ; chaque manque ôte quelque chose (les bras, les yeux la nuit, les
  jambes, la tête). `/corps` dit tout.
- Chaque mets a sa composition d'après les tables de l'USDA : 161 plats des pays et 47 du Japon. On ne peut pas manger plus que son
  ventre ne tient.
- La règle `vrai_corps` commande tout cela. Rien en créatif ni en Paisible ; dans l'Astral, le corps attend sur la Terre.

### Les vivres et leur prix

- Chaque jour, une pile perd sa part de ce qui se gâte à la température du lieu. La viande tient un jour ou deux à vingt degrés, une
  semaine à quatre, toujours au gel ; le pain une semaine ; une pomme un mois, tout l'hiver au froid. Le grain sec, la viande séchée,
  le miel, le sucre et le cidre ne se perdent pas.
- Une cave reste à la moyenne de l'année ; un coffre contre de la glace ou de la neige, à deux degrés. C'est la règle
  `vivres_perissables`.
- Les années ne se valent pas : chaque trimestre est plus ou moins mouillé, gris et chaud que la normale. La pluie d'une année varie
  d'environ un sixième, et le trimestre d'un degré.
- Les villages achètent et vendent le grain et le pain à leur cours : cinq années de blé vécues sur place par la vraie plante, un
  grenier de quatre mois, et la loi de King.

## Les approximations, dites franchement

- **Un seul mètre carré par case.** Une case de un mètre porte une plante, pas un peuplement : la densité de semis n'existe pas.
- **Le jour du jeu vaut le jour de la plante.** Dix minutes de jeu font une journée de blé. C'est un choix de jeu, pas une mesure.
- **Le thé, l'airelle et la canne à sucre** ne sont pas suivis : dans le jeu ils gardent l'ancienne règle des stades.
- **Pas de lampe horticole** : la lumière d'une ampoule du système électrique ne compte pas encore pour les plantes.
- **L'ombre se juge à la visite** : un toit posé aujourd'hui vaut pour les jours qu'on rattrape.
- **Le temps d'un jour précis reste inventé.** Seules les moyennes du mois sont vraies ; la pluie de tel jour ne l'est pas.
- **Pas de maladies ni de ravageurs** : ni rouille, ni mildiou, ni criquets. Le jeu n'en a pas.
- **Le corps du joueur vit au jour du monde** : un jour du monde, réel ou accéléré, est un jour de faim et de soif. Ses efforts, eux, comptent
  pour ce qu'ils sont. Ses plaies ne saignent pas encore selon `corps.rs` : les coups gardent la vie du jeu.
- **Une pile n'a pas de date** : chaque pièce a chaque jour la même chance de se perdre. La durée moyenne est vraie, pas l'écart.
- **Le froid n'abîme pas les fruits** qui le craignent (la banane, la patate douce), et un vivre gelé se retrouve intact.
- **Seul le prix du grain bouge** avec les récoltes. L'apprentissage, l'oubli et la fermentation sont dans le noyau,
  vérifiés, mais rien dans le monde du jeu ne les suit encore.
- **Le gibier se compte par région, pas par tête** : ni saison des amours, ni âges ; un loup qui tue un lapin ne le décompte pas.
- **Pas d'acides aminés, ni d'eau à boire pour les bêtes, ni de comportement** : une seule réserve, la graisse.
- **Une bonne laitière mange comme une autre** : ce qu'elle donne de plus ne lui coûte pas de fourrage de plus.
- **Les populations n'ont ni âges ni sexes** : des densités moyennes, sans hasard.
- **Les microbes de maladie n'existent pas** : seulement ceux qui gâtent les denrées et ceux qui fermentent.

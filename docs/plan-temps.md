# Plan : le temps réel, et son accélérateur

Demande de Louis (31/12/2026) : que tout le temps du serveur soit réel (jour, nuit, plantations, toute l'échelle du temps), avec de
vraies durées recherchées ; et un système pour l'accélérer : ×1, ×1,5, ×2, ×3, ×4 ou plus.

## 1. Le principe

- **×1 est le temps réel, et c'est le réglage de départ.** Une seconde du monde dure une seconde : un jour fait vingt-quatre heures,
  un hiver trois mois.
- **Un seul curseur accélère tout.** ×2 va deux fois plus vite pour le soleil, les saisons, la météo, les plantes, les bêtes, le
  corps, les fours, les machines et ce qui mûrit. Seize crans, de ×1 à ×1440 (un jour par minute). ×144 est l'ancien rythme du jeu
  (un jour en dix minutes). `/echelle` accepte aussi les valeurs entre les crans.
- **Le joueur garde sa montre.** Marcher, tomber, miner, se battre, tourner une manivelle : à la seconde du joueur, quelle que soit
  l'échelle. De même pour ce à quoi il doit réagir : une flèche, une mèche, une flamme qui court, une tornade, une avalanche. Ces
  dangers partent à l'heure du monde, mais durent et bougent en vraies secondes.
- **Le temps ne se perd pas.** Dormir ou régler l'heure fait vivre le monde d'autant : les champs, les fours et les bêtes prennent la
  nuit entière. La partie fermée, le monde continue au temps réel (règle `vie_hors_jeu`), cinq ans au plus. Personne n'a faim pendant
  une absence : ni les bêtes, ni les joueurs.
- **Les contes gardent leur part.** Une chose qui n'existe pas (un œuf de baku, une plante de Yomi) prend dans un vrai jour ce qu'elle
  prenait dans un jour de vingt minutes.

## 2. Choisir l'échelle

| Où | Comment |
|---|---|
| Menu Pause | Le curseur « Temps », pour l'hôte et les opérateurs |
| Commande | `/echelle` la dit ; `/echelle 1`, `/echelle 1.5`, `/echelle 4` la changent |
| Création du monde | Réglages, règle « Échelle du temps » |
| Serveur | `echelle_du_temps=1` dans `regles_du_jeu.txt` ; l'ancienne `duree_du_jour` se convertit toute seule (10 minutes devient ×144) |
| F3 | La ligne « Temps » |

Un monde d'avant qui n'avait rien réglé passe donc au temps réel ; `/echelle 144` lui rend son ancien rythme.

## 3. Les durées

« Choisi » veut dire : ordre de grandeur courant, posé sans source précise. À corriger si on trouve mieux.

### Les plantes (un bloc fait un mètre)

| Chose | Durée | D'où |
|---|---|---|
| Blé et cultures suivies | leurs vraies journées (un blé en cent dix jours) | `plan-science/08-vivant.md` |
| Arbre | 6 m à la vitesse de son essence (0,1 à 1,5 m par an) : bouleau 15 ans | [bouleau](https://www.woodlandtrust.org.uk/blog/2018/10/fast-growing-trees/), [épicéa](https://pub.epsilon.slu.se/id/document/2130) ; les autres essences : choisi |
| Bambou | 2,9 jours le mètre | [Moso, 1](https://www.nature.com/articles/srep25908), [Moso, 2](https://link.springer.com/article/10.1186/s40529-016-0126-x) |
| Canne à sucre | 80 jours le mètre | [FAO](https://www.fao.org/land-water/databases-software/crop-information/sugarcane/en/), [étude](https://link.springer.com/article/10.1007/s12355-023-01273-0) |
| Kombu | 7 mois le mètre | [étude 1](https://www.jstage.jst.go.jp/article/jsap/5/2/5_53/_article/-char/en), [étude 2](https://eprints.lib.hokudai.ac.jp/repo/huscap/all/87876/are_15612.pdf) |
| Cactus | 15 ans le mètre | [saguaro](https://www.nps.gov/sagu/learn/nature/saguaro-growth.htm) |
| Lierre et lianes | 2 ans le mètre | [lierre 1](https://ask.ifas.ufl.edu/publication/EP243/pdf), [lierre 2](https://www.theplantcompany.co.nz/explore/hedera-helix-growth-rate) |
| Herbe | 1 an pour gagner un mètre | [pâturin](https://extension.psu.edu/kentucky-bluegrass) |
| Cabosse de cacao | 6 mois | [Floride](https://ask.ifas.ufl.edu/publication/HS307/pdf) |
| Champignon | 1 an | [Ohio](https://ohioline.osu.edu/factsheet/f-0042), [Cornell](https://smallfarms.cornell.edu/guide/seven-stages-of-cultivation-4-7/) |
| Kuzu, glycine, thé, airelle, coqueret, palétuvier, arbre de Josué, reishi | de 3 jours à 20 ans | choisi |
| Dose d'engrais | 10 jours de pousse pour un jeune arbre ou un verger, de quoi nourrir un mètre carré de champ ; rien d'autre ne pousse d'un coup (hors créatif) | choisi |
| Un kilo de charbon dans une petite locomotive | 25 minutes, à un kilowatt et cinq pour cent de rendement | calculé |
| Compost | 90 jours à 20 °C, bien plus s'il fait froid | [EPA](https://www.epa.gov/recycle/composting-home), [Central Bedfordshire](https://www.centralbedfordshire.gov.uk/waste-and-recycling/home-composting/how-long-does-home-composting-take) |
| Herbe brûlée | 20 jours pour reverdir, quand il fait doux et qu'il pleut | choisi |

### Les bêtes

| Chose | Durée | D'où |
|---|---|---|
| Gestation, incubation, enfance | celles de l'espèce : cerf 7 mois et demi, poussin 21 jours | [poule](https://extension.msstate.edu/agriculture/livestock/poultry/incubation-duration-periods) ; les autres : choisi |
| Œufs de tortue | 55 jours | [parc de Cape Hatteras](https://www.nps.gov/caha/learn/nature/seaturtles.htm) |
| Frai et têtards | 20 jours | [muséum de Londres](https://nhm.ac.uk/discover/frogspawn-tadpoles-and-froglets.html) |
| Rayon de miel | 12 jours par cran | [étude](https://agronomy.emu.ee/wp-content/uploads/2022/04/AR2022_047_Zacepins_V_doi_017.pdf) |
| Une touche à la pêche | 42 minutes en moyenne | [New York](https://extapps.dec.ny.gov/docs/fish_marine_pdf/crots.pdf), [Minnesota](https://files.dnr.state.mn.us/areas/fisheries/lanesboro/2013-su-creel.pdf) |
| Toison du tanuki | 4 mois | choisi |

### Le feu, les fours, la cuisine

| Chose | Durée | D'où |
|---|---|---|
| Rôtir une viande, un poisson | selon la pièce | [viandes](https://www.foodsafety.gov/food-safety-charts/meat-poultry-charts), [poissons](https://www.aol.com/articles/10-minute-rule-cooking-fish-162500832.html) |
| Poterie | une cuisson au bois | [four à bois](https://ceramicartsnetwork.org/pottery-making-illustrated/pottery-making-illustrated-article/in-the-studio--woodfiring-recipes) |
| Charbon de bois | une meule | [FAO](https://www.fao.org/4/X5328E/x5328e07.htm) |
| Viande séchée | des jours | [FAO](https://www.fao.org/4/x6932e/X6932E02.htm) |
| Bûche qui brûle | 0,65 mm par minute : trente fois plus lente qu'une feuille | [Eurocode 5](https://eurocodes.jrc.ec.europa.eu/sites/default/files/2022-06/08-FRANGI-EC-FireDesign-WS.pdf) |
| Fromage d'alpage | 5, 9 et 14 mois | [gruyère AOP](https://gruyere.com/fr/cahier-des-charges) |
| Fromages de plaine et de montagne, cuve, presse | 14 jours à 6 mois ; 2 h ; 18 h | choisi |
| Foin | 3,5 jours | [New Hampshire](https://extension.unh.edu/resource/haymaking), [Maryland](https://www.extension.umd.edu/resource/optimizing-drying-hay-and-baleage) |
| Infusion, fumage, friture, sirop, derrick | de quelques minutes à quelques heures | choisi |

### Le ciel, l'eau, la pierre

| Chose | Durée | D'où |
|---|---|---|
| Neige qui fond | 4 mm d'eau par jour et par degré | [étude](https://tc.copernicus.org/articles/17/211/2023/) |
| Lac qui gèle | 25 degrés-jours pour 10 cm | [loi de Stefan](https://en.wikipedia.org/wiki/Stefan%27s_equation) |
| Stalactite | 0,13 mm par an | [Wikipédia](https://en.wikipedia.org/wiki/Stalactite), [UNSW](https://www.unsw.edu.au/newsroom/news/2021/04/_like-a-metronome--stalagmite-growth-found-to-be-surprisingly-co) |
| Cuivre qui verdit | 1, 8 puis 25 ans | [étude 1](https://www.mdpi.com/2079-6412/9/12/837/html), [étude 2](https://pmc.ncbi.nlm.nih.gov/articles/PMC5503407) |
| Pluie, éclaircie, orage | 3 à 12 h ; 12 h à 6 jours ; 1 à 4 h | choisi |
| Tornade | 5 minutes au plus, en vraies secondes | choisi |
| Grand geyser | 3 minutes toutes les 90 | choisi, sur l'allure du Vieux Fidèle |
| Terre labourée, boue, empreintes, cristaux, soufre | de 6 heures à 5 000 ans | choisi |

## 4. Ce qui reste à la montre du joueur

Les effets des remèdes, l'expérience, les portails, les combats, l'apparition des monstres. (Sur la Terre, la vie remonte au temps du
monde, et un objet par terre y reste : voir `plan-realisme.md`.) Et, pour les bêtes des contes, la nourriture qui fait grandir un petit : celles du vrai monde grandissent à leur rythme.

## 5. Dans le code

- `shared/src/temps.rs` : l'échelle et toutes les durées, à un seul endroit.
- `server/src/temps.rs` : l'âge du monde, les absences, les tirages au hasard.
- `server/src/portees.rs` : les petits, les portées. `server/src/fours.rs` : les fours.
- Les essais tournent à ×144, sauf ceux qui demandent le temps réel.

# Plan : les ateliers, comme de vraies applications

Demande de Louis (30/12/2026) : refaire les ateliers et l'éditeur de code en vraies fenêtres d'application dans le jeu ; construire
avec des cubes, comme dans Minecraft, sur un terrain quadrillé et borné, à l'échelle que l'on choisit ; poser le résultat à sa vraie
taille ; avoir plusieurs machines selon la finesse et la grandeur, comme dans la réalité ; et partager des schémas de construction.

## 1. Les fenêtres

- Un bureau par-dessus le jeu : des fenêtres que l'on déplace par leur barre, que l'on agrandit par leurs bords, en plein écran d'un
  double-clic, réduites dans la barre du bas. Menus, barres d'outils, onglets, panneaux, barre d'état.
- Trois applications : **Atelier** (dessiner en 3D), **Code** (circuits et programmes), **Bibliothèque** (schémas partagés).
- La vue 3D se dessine dans sa propre image, avec sa caméra et sa profondeur, puis se pose dans la fenêtre.

## 2. L'ouvrage

- Un ouvrage est un volume de cubes, d'au plus 128 de côté, tous de la même taille : de 13 nanomètres à 8 mètres.
- Une case n'est pas forcément un cube : trente-quatre formes (dalle, planche, escalier, pente, rondin, tube, arche, boule...), que l'on tourne
  dans les vingt-quatre sens. Chacune pèse et coûte son vrai volume, et ne touche ses voisines que par ce qu'elle leur montre
  (`science/src/taille.rs`).
- Fini, l'ouvrage n'a plus de cubes apparents : sa peau est continue (voir [plan-fabrication.md](plan-fabrication.md)).
- On le bâtit sur un sol de papier millimétré : un carreau par cube, un trait fort tous les cinq et tous les dix, les cotes sur les
  bords dans la bonne unité.
- Deux façons de travailler : **Bâtir** (on vole, clic gauche casse, clic droit pose, la molette choisit la matière) et **Souris**
  (la caméra tourne autour ; boîte, ligne, remplir, sélectionner, copier, miroir, tourner).
- Le module fait 16 cubes : c'est la pièce du noyau. Une articulation (pivot, contact libre) se met entre deux modules.

## 3. L'échelle dans le noyau

- Le noyau comptait « un bloc = un mètre » à 250 endroits. Il compte maintenant à l'échelle de la pièce (`plan::cube`, `plan::pave`) :
  résistance, masse, inertie, champ, chaleur, eau, gaz, air. À l'échelle ordinaire, rien n'a changé.
- Cubes d'un seizième de mètre et plus : l'ouvrage devient des blocs du monde, câblés et reliés comme les autres.
- Cubes plus petits : l'ouvrage est un corps libre, avec sa propre machine, posé dans le monde à sa vraie taille : il roule, flotte,
  tourne, chauffe. Un coup de main le reprend ; la clé de mécanicien, s'il pèse plus de soixante kilos.
- Sous un centimètre, il ne se pose pas seul : c'est un composant. Une puce sort nue de la machine qui la grave ; l'atelier de montage ou la
  graveuse de cartes la soude ensuite dans un ouvrage à sa taille.

## 4. Les machines

| Machine | Cube le plus fin | Plus grand ouvrage | D'où viennent ces chiffres |
|---|---|---|---|
| Atelier de montage | 5 mm | 8 m, et 2 m pour une pièce de métal ou de gomme d'un seul tenant | le travail à la main (ordre de grandeur) |
| Tour d'horloger | 0,1 mm | 10 cm | ordre de grandeur |
| Centre d'usinage | 1 mm | 2 m | tolérance courante de 0,1 mm ([Protolabs](https://www.protolabs.com/en-gb/resources/design-tips/fine-tuning-tolerances-for-cnc-machined-parts/)) : un cube vaut dix fois la tolérance |
| Graveuse de cartes | 0,1 mm | 60 cm | piste de 0,1 mm ([PCBWay](https://www.pcbway.com/capabilities.html)), panneau de 18 × 24 pouces ([AdvancedPCB](https://www.advancedpcb.com/en-us/resources/manufacturing-capabilities/)) |
| Aligneur à lampe au mercure | 1 µm | 10 cm | [EPFL, Süss MJB4](https://www.epfl.ch/research/facilities/cmi/equipment/photolithography/suss-mjb4/), [UCSB, MA-6](https://wiki.nanofab.ucsb.edu/wiki/Contact_Aligner_(SUSS_MA-6)) |
| Scanner à immersion (193 nm) | 40 nm | 33 mm | 38 à 40 nm en une exposition ([ASML NXT:2000i](https://www.asml.com/products/duv-lithography-systems/twinscan-nxt2000i)) |
| Scanner EUV (13,5 nm) | 13 nm | 33 mm | 13 nm ([Tom's Hardware](https://www.tomshardware.com/tech-industry/semiconductors/asml-lithograpy-roadmap-examined-from-duv-to-hyper-na)), champ de 26 × 33 mm ([ASML NXE:3600D](https://asml.com/en/products/euv-lithography-systems/twinscan-nxe-3600d)) |
| Presse à pneus géants | 2,5 cm | 5 m | presses de 122 à 212 pouces ([Himile](https://www.directindustry.com/prod/himile-mechanical-science-and-technology-shandong-co-ltd/product-236887-2390175.html)), pneus de quatre mètres ([Linglong](https://www.tiretechnologyinternational.com/news/new-tires-news/linglong-unveils-4m-otr-tire.html), [Bridgestone](https://c-2745-20170322-www-gcrtires-com.i.icims.com/content/dam/commercial/bridgestone/images/mastercore/pdf/VREV-MasterCore-BSAM.pdf)) |
| Fonderie | 1 cm | 8 m | ordre de grandeur |
| Chantier naval | 25 cm | 128 m | portiques de 1 500 à 2 000 tonnes ([Marine Insight](https://www.marineinsight.com/know-more/6-largest-gantry-cranes-in-the-world/)) |

- Chaque machine a ses matières et ses formes : une presse à pneus ne travaille pas le silicium. À la main, on scie et on soude un
  transistor seul, comme les premiers ; en graver des milliers sur une plaquette demande un aligneur ou un scanner.
- Son horloge est celle du soleil, comme celle des fours : au temps réel par défaut, plus vite si l'hôte accélère le temps (voir `plan-temps.md`).
  L'énergie reste la vraie ; c'est l'attente qui raccourcit.
- Elle prend du courant et du temps : 240 volts entre deux de ses faces, et les joules qu'il faut pour couper, fondre, cuire ou graver
  cette masse-là. Moins de volts, moins de watts, plus de temps. En créatif, ni l'un ni l'autre.
- Les grandes ont besoin de place : des châssis de machine posés contre elles, de deux à quarante.
- Chacune se fabrique avec ce que donnent les précédentes.

## 5. La bibliothèque

- Un schéma : l'ouvrage, son auteur, sa catégorie, sa description, ses étapes, sa liste de matières, sa machine, son procédé.
- Il ne donne pas l'objet : il montre comment le construire. Les cubes à poser apparaissent en transparence, étape par étape.
- On publie, on demande de l'aide, on commente, on propose une version améliorée d'un schéma, on garde la trace des versions.
- **Un schéma n'est qu'un plan : on le construit soi-même, comme un Lego.** L'atelier montre ses cubes en transparence, étape par étape et
  couche par couche. On vole autour et l'on pose chaque cube comme un bloc du monde : clic droit pour poser, clic gauche pour casser, avec
  ses propres matériaux, comptés dans le sac. Les cubes à poser maintenant se voient dans leur matière ; le reste de l'objet n'est
  qu'une ombre bleue. Les outils qui vont plus vite (pinceau, ligne, boîte, seau, copier) restent, mais ne posent
  que les cubes attendus, dans la couche en cours, et seulement ce que l'on a de quoi poser. Un montage laissé en route se reprend.
- La machine ne fait en série que ce que l'on a monté une fois de ses mains.
- **Une seule bibliothèque pour tout le jeu** : le service `annuaire` la tient (`annuaire/src/schemas.rs`), le jeu la lit
  (`client/src/mondiale.rs`), dans n'importe quel monde, seul ou sur un serveur. Lire est ouvert à tous ; publier, aimer et commenter
  demandent un compte Epicube. Sans réseau, on retrouve les schémas du jeu et ceux que l'on a déjà vus (dossier `bibliotheque/`).
- Contre les abus : une cadence par compte, des signalements qui cachent un schéma ou un message en attendant sa relecture, des modérateurs.
- Un schéma s'exporte aussi dans un fichier.
- Le jeu y met dix-sept schémas de départ (`shared/src/departs.rs`), de la pile de Volta à la puce de treize nanomètres, et ceux de ses
  2 492 objets (`shared/data/schemas.bin`).

## 6. Ce qui est simplifié, et dit comme tel

- Sous une dizaine de nanomètres, les effets quantiques ne sont pas calculés.
- Une pièce du noyau fait toujours 16 cubes ; ce qui tourne doit occuper ses propres modules.
- Un objet libre n'a pas de prise sur le courant du monde : il lui faut ses propres piles. Une carte ou une pièce d'un mètre, si.
- Les puissances et les énergies des scanners sont des ordres de grandeur, rapportés à une plaquette.
- Sous le micron, la tension, le retard et la densité suivent des lois ajustées sur les vraies puces (`informatique/procede.rs`) : un volt
  et douze picosecondes à quarante nanomètres, soixante-quatorze millions de transistors par millimètre carré à treize.

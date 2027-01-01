# Audit de Create : logistique, commande, trains et plans

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Étude du 1er janvier 2027. Create 6.0.11, puis 51 extensions. Les nombres viennent du code, avec leur fichier et leur ligne.

**En cinq phrases.**
- La logistique de Create est une très bonne **école d'organisation** : adresse, consigne de stock, commande, tournée, canton, horaire.
- Mais rien n'y pèse. Un colis emporte 1 500 t de pierre, un bras en déplace 1,5 million de tonnes par heure, un train n'a pas de masse.
- Et l'information y circule sans fil et sans délai : stock, commandes, signaux, liaisons. C'est là que se trouve l'essentiel du travail.
- Chez nous, l'idée à prendre est presque toujours la **règle** (quand commander, qui passe le premier, quand freiner), jamais la machine.
- Trois vrais porteurs remplacent le sans-fil : le **papier** qui voyage, le **fil** (relais, télégraphe), et plus tard la **radio**.

**Chemins courts.** `CR/` = `sources/create/src/main/java/com/simibubi/create/`. `SNR/` =
`sources/railway/common/src/main/java/com/railwayteam/railways/`. `CRN/` = `sources/create-train-navigator/common/src/main/java/de/mrjulsen/crn/`.
`LOC/` = `sources/create-loconautics/src/main/java/com/lycoris/loconautics/`. `TPR/` =
`sources/createtrainphysicsreloaded/src/main/java/dev/szedann/create_train_physics/`. `REA/` =
`sources/createrealism/common/src/main/java/net/Realism/`. `EVO/` = `sources/railway-evolution/src/main/java/com/fizzylovely/railwayevolution/`.
`TRAM/` = `sources/tramways/src/main/java/purplecreate/tramways/content/`. Les autres chemins partent de `sources/`. Un nom de fichier seul suit le
dossier cité juste avant lui. Un tic = 1/20 s. Un bloc = 1 m et 2,65 t s'il est de pierre. « tr/min » = vitesse de Create, 256 au plus.

**Deux notes sœurs.** `create-mecanique.md` traite la bande comme machine (M10) et la chaîne porteuse (M11). `transports-monde.md` traite le rail hors
Create : adhérence (A1), rampe (A3), freins (A4), attelages (A5), boudin (A6), voie (A7), vapeur (A8), signaux (A11), horaires (A12). Ici on ne les
refait pas ; on y renvoie, et on ajoute ce que Create et ses extensions apportent.

## 1. Mods lus

Téléchargements Modrinth au 1er janvier 2027. « oui » = mécanisme lu dans le code. « réglages » = seulement la configuration. « structure » =
seulement l'arborescence et les noms.

| mod | dépôt et version lus | licence | téléch. | ce qu'il apporte | lu dans le code ? |
|---|---|---|---|---|---|
| Create | `Creators-of-Create/Create` 6.0.11 | code MIT, images et sons réservés | 29,6 M | toute la base de cette note | oui |
| Ponder (bibliothèque) | `Creators-of-Create/Ponder` | MIT | — | les leçons animées | oui |
| Steam 'n' Rails | `Layers-of-Railways/Railway` 1.8.2 | LGPL-3.0 | 14,1 M | aiguilles, attelages, sémaphores, conducteurs | oui |
| Railways Navigator | `MisterJulsen/Create-Train-Navigator` 0.10.2 | LGPL-3.0 | 2,4 M | itinéraires, retards, annonces | oui |
| Pantographs & Wires | `create-pantographs-and-wires` 0.2.3 | GPL-3.0 | 295 k | caténaires | oui |
| Loconautics | `create-loconautics` 0.1.6 | MIT | 110 k | vraies masses, chaudière, attelages, freins | oui |
| Track Map | `create-track-map` | MIT | 457 k | carte en direct sur une page web | oui |
| Trainutilities | `create-trainutilities` 4.0.0-beta.2 | AGPL-3.0 | 367 k | portes et départ verrouillés | oui |
| Blocks & Bogies | `blocks-and-bogies` | LGPL-3.0 | 1,2 M | essieux, embiellage Walschaerts | oui |
| Train Physics Reloaded | `createtrainphysicsreloaded` 0.2.0-beta.4 | GPL-2.0 | 3 k | masse, puissance, adhérence | oui |
| Create Realism | `createrealism` 0.7.2 | MIT | 35 k | ETCS, vitesse limite par courbe | oui |
| Railway Evolution | `railway-evolution` 1.20.1 | CC-BY-NC-4.0 | 14 k | cantons mobiles, freinage d'urgence | oui |
| Tramways | `tramways` 0.4.3 | MIT | 40 k | panneaux, feux, arrêt à la demande | oui |
| Immersive Signals | `swe-signal` | LGPL-3.0 | 11 k | signaux suédois et polonais, manœuvre | oui |
| Movable Tracks | `movable-tracks` | tous droits réservés | 51 k | plaque tournante, chariot transbordeur | oui |
| Who Touched My Train | `who-touched-my-train` | MIT | 13 k | clés de train à trois niveaux | oui |
| Train Parts | `create-train-parts` | MIT | 656 k | moteur électrique, batterie | oui |
| Dispatcher | `stacode123/createdispatcher` | MIT | 0,3 k | simulation d'horaires et conflits | oui |
| Maintenance Control | `DanteMinecraft/Create-Maintenance` | GPL-3.0 | 5 k | gare fermée pour travaux | structure, README |
| Rail Grinding | `createrailgrinding` | MIT | 128 k | glisser sur un rail | réglages |
| Trains on Trains | `create-trains-on-trains` | LGPL | 20 k | rail posé dans un train | structure |
| Numismatics | `createnumismatics` | LGPL-3.0 | 1,6 M | pièces, comptes, caisses automatiques | oui |
| Trading Floor | `create-trading-floor` | MIT | 1,9 M | villageois qui échange tout seul | oui |
| Stock Market | `create-stockmarket` | AGPL-3.0 | 27 k | cours moyen des boutiques | oui |
| Tradeworks | `tradeworks` | MIT | 77 k | étagères et nappes de boutique | structure |
| Mobile Packages | `create-mobile-packages` | MIT | 725 k | livreur volant | oui |
| More: Package Couriers | `create-more-package-couriers` | Lambda | 436 k | avion en carton, livreurs | oui |
| Factory Logistics | `createfactorylogistics` | tous droits réservés | 634 k | liquides en colis, commande en cascade | réglages |
| FluidLogistics | `createfluidlogistic` | BSD-3 | 153 k | emballer, compter, pomper des liquides | réglages |
| Repackaged | `repackaged` | MIT | 27 k | colis de liquide et d'énergie | réglages |
| Extra Gauges | `createextragauges` | MIT | 710 k | jauges de calcul, trop-plein | oui |
| Factory Controller | `create-factory-controller` | MIT | 95 k | calcul des besoins, ordres de fabrication | oui |
| Additional Logistics | `createadditionallogistics` | MIT | 429 k | caisse, carnet de ventes, réétiqueteuse | oui |
| CC: Total Logistics | `create-cc-logistics` | LGPL-3.0 | 110 k | ordinateur qui lit le stock et commande | oui |
| Meta Logistics | `create-meta-logistics` | GPL-3.0 | 46 k | inventaire sur papier, bons de commande | oui |
| Automated Logistics | `create-aeronautics-automated-logistics` | MIT | 136 k | trajets enregistrés, quais réservés | oui |
| Delivery Director | `LIUKRAST/DeliveryDirector` | MIT | 154 k | réécrire l'adresse d'un colis | oui |
| Stock Bridge | `create-stock-bridge` | MIT | 152 k | pont vers un réseau de stockage AE2 | structure |
| Pattern Schematics | `pattern-schematics-multiloader` | MIT | 2,3 M | plan répété en plusieurs copies | oui |
| FastSchematicCannon | `create-fastcannon` | MIT | 839 k | canon à plans plus rapide | réglages |
| SchematicChecker | `create-schematicchecker` | GPL-3.0 | 480 k | plans interdits filtrés | oui |
| Overpressure | `Homewar/boilingpoint-template-1.21.1` | MIT | 6 k | tubes pneumatiques | oui |
| Hypertubes | `createhypertubes` | Apache-2.0 | 1,4 M | voyager dans un tube | réglages |
| Escalated | `create-escalated` | MIT | 1,2 M | escaliers et trottoirs roulants | structure |
| Ropeways | `LIUKRAST/Ropeways` | MIT | 0,2 k | télécabines et téléphériques | réglages |
| Connected | `create_connected` | AGPL-3.0 | 8,1 M | silo, tableau de bord, impulsions en suite | structure |
| IDLX, Beamline | `create-idlx`, `beamline` | MIT, Apache-2.0 | 14 k, 18 k | affichage à texte libre, plusieurs sources | structure, README |
| Villager Labor | `create_villager_labor` | Apache-2.0 | 15 k | habitant assis qui travaille à la machine | réglages |
| Buzzy Bees | `create-construction-robots` | MIT | 32 k | robots qui bâtissent un plan | réglages |
| Wear & Tear | `RBXLU/Create-Wear-Tear` | MIT | 40 | usure et pannes | réglages |
| Schematic Compute | `create-schematic-compute` | MIT | 251 k | graphe de nœuds programmable | réglages |
| Create Security | `create_security` | CC-BY-ND-4.0 | 58 k | cartes et portillons | structure |

Les 1 738 mods de la suite ont été lus en liste ; les autres listes (machines, technologie, véhicules, société) ont été balayées au-dessus de 20 000
téléchargements. Ce qui n'apporte rien de neuf est au chapitre 3, ce qui est rare au chapitre 4.

## 2. Mécanismes

Les pièces « à construire » sont des estimations à moi, calculées avec les densités usuelles (acier 7,85, fonte 7,2, chêne 0,7, pin 0,5). Les sources
entre crochets sont à la fin du chapitre.

### A. Faire circuler la matière

<a id="a1"></a>

#### A1. La goulotte : laisser tomber dans un conduit

- **Dans notre plan** : [MO22](03-deplacer-trier-commander.md#mo22).
- Mods : Create ; Direct Chute, Kinetic Chutes (variantes vues en liste).
- Le mod : sans ventilateur, tout descend à 4 m/s, quel que soit l'objet ; un ventilateur à 256 tr/min remonte à 4 m/s, ou descend à 8 m/s
  (`CR/content/logistics/chute/ChuteBlockEntity.java:583-591`). Un seul tas à la fois. La version « fine » filtre, compte et s'arrête sur signal
  (`SmartChuteBlockEntity.java:35-55`).
- Réalité : en chute libre, v = √(2·g·h). Dans une glissière inclinée de θ : a = g·(sin θ − µ·cos θ) ; le frottement freine. Au-dessus de l'**angle de
  talus**, un tas coule tout seul : blé 27-28°, sable sec 34-35°, houille 35-40°, pierre concassée 38-45° [TALUS].
- Écart : 3 m de chute libre donnent 7,7 m/s, presque deux fois le mod. Une glissière d'acier à 45° (µ ≈ 0,5, valeur choisie) donne 4,6 m/s au bout de
  3 m : le mod est juste pour une pente, faux pour un puits.
- Verdict : **refaire selon la loi**. Une glissière doit avoir une pente plus raide que le talus de ce qu'elle porte, sinon elle se bouche.
- Chez nous : en partie. Les tas existent (`server/src/tas.rs`) ; un conduit qui porte et laisse glisser manque. Aucun lot ne le prévoit.
- À construire : glissière de planches de pin 30 × 25 cm, 3 m, doublée de tôle de 1 mm (28 kg) ; porte à guillotine de tôle de 2 mm (1,5 kg).

<a id="a2"></a>

#### A2. La trémie et l'entonnoir : vider un tas dans un trou

- **Dans notre plan** : [MO22](03-deplacer-trier-commander.md#mo22).
- Mods : Create (entonnoir) ; Omnihopper, Hopper Gadgetry, Copper Hopper (variantes) ; la trémie de Minecraft.
- Le mod : l'entonnoir de laiton sort 1 à 64 objets toutes les 8 tics, soit 160 objets par seconde
  (`CR/content/logistics/funnel/FunnelBlockEntity.java:235-252`) ; il s'arrête sur signal (`:103-105`) et attend si la sortie est pleine (`:130-155`).
- Réalité : loi de Beverloo : W = C·ρ·√g·(D − k·d)^2,5, avec C entre 0,55 et 0,65, et k entre 1 et 2 [BEV]. Le débit ne dépend **pas** de la hauteur
  du tas. Sous 4,94 grains de diamètre, une voûte se forme et bloque [VOUTE].
- Écart : du blé (770 kg/m³, grains de 4 mm) sort d'un trou de 5 cm à 2,1 t/h ; de 10 cm, 14 t/h ; de 20 cm, 84 t/h. Notre trémie sort un objet toutes
  les 4 mesures, qu'il pèse 1 g ou 50 kg.
- Verdict : **refaire selon la loi** pour tout ce qui est en grains ou en morceaux. C'est le premier calcul à écrire : il sert partout (silo, wagon).
- Chez nous : existe à l'ancienne : `server/src/signal.rs` (`tick_hoppers`, `HOPPER_BEATS = 4`). Le bon point : un morceau trop gros ne passe pas
  (`shared/src/rangement.rs`, `combien`).
- À construire : trémie de tôle de 2 mm, 80 × 80 cm en haut, trou de 20 cm, parois à 60° (19 kg), trappe à glissière (3 kg), pieds de chêne (20 kg).

<a id="a3"></a>

#### A3. La bande porteuse, comme flux

- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21).
- Mods : Create ; Additional Logistics (bande raide). La machine est traitée en M10.
- Le mod : vitesse tr/min ÷ 24 en m/s (`CR/content/kinetics/belt/BeltBlockEntity.java:314-315`), un tas de 64 par mètre
  (`belt/transport/BeltInventory.java:95`). La bande raide, même formule (`verticalBelt/VerticalBeltBlockEntity.java:81-83`).
- Réalité : débit = vitesse × section × densité. Une bande de 500 mm à 1 m/s porte 87 m³/h ; de 1 000 mm à 2,5 m/s, 994 m³/h [MEKA]. Pente : −6 % à
  20°. Le plus long convoyeur d'une seule portée mesure 31 km, et une ligne de charbon de 26,8 km porte 2 400 t/h [CDB].
- Écart : à 256 tr/min, Create porte 6,5 millions de tonnes de pierre par heure. La bande d'un mètre en porte 1 590 (pierre cassée, 1,6 t/m³).
- Verdict : **refaire selon la loi**. Le débit utile d'un atelier tient dans une bande de 50 cm : 140 t/h de pierre cassée, c'est déjà énorme.
- Chez nous : manque (voir M10).
- À construire : comme en M10, plus une **trémie de chargement** (A2) et un **racleur** de caoutchouc en bout.

<a id="a4"></a>

#### A4. Le répartiteur : partager entre plusieurs sorties

- **Dans notre plan** : [MO24](03-deplacer-trier-commander.md#mo24), [MO22](03-deplacer-trier-commander.md#mo22).
- Mods : Create (tunnel de laiton) ; Extra Gauges, Horizontal Chute (un pousseur qui trie).
- Le mod : sept façons de partager : à parts égales, à parts égales forcées, tour à tour, tour à tour forcé, au plus proche, au hasard, tous ensemble
  (`CR/content/logistics/tunnel/BrassTunnelBlockEntity.java:760-767`), toutes les 10 tics (`:191`). Les sorties filtrées passent d'abord.
- Réalité : un **volet** dévie le flux à gauche ou à droite ; un pousseur pousse un colis ; un tambour à étoile sert tour à tour. Pour les lettres,
  une trieuse du service postal américain fait environ 36 000 plis par heure [TRI].
- Écart : le mod répartit au hasard et au plus juste sans rien mesurer. En vrai, le partage vient d'une pièce (volet, étoile, balance).
- Verdict : **reprendre** les sept règles comme **réglages**, **refaire** la pièce qui les fait : volet, étoile, compteur.
- Chez nous : manque. Lot RN51 pour le volet commandé par relais.
- À construire : tambour à étoile de chêne Ø 40 × 30 cm, 6 cloisons (15 kg avec sa caisse), arbre d'acier de 30 mm, sous une trémie ; ou volet de tôle
  de 2 mm, 40 × 40 cm (2,5 kg).

<a id="a5"></a>

#### A5. Le bras de manutention

- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26).
- Mods : Create ; Villager Labor (une personne assise à la machine, 16 à 128 tr/min, par lots de 1 à 4) ; Brass Golem.
- Le mod : portée 5 m ; un cycle (prendre, poser) en 8 tics à 256 tr/min, avec un tas entier de 64
  (`CR/content/kinetics/mechanicalArm/ArmBlockEntity.java:199`, `CLogistics.java:10`). Trois choix : d'abord, tour à tour, tour à tour forcé
  (`:251-328`).
- Réalité : un robot de palettisation soulève 180 kg à 3,15 m et fait 1 570 cycles par heure, soit 283 t/h [IRB].
- Écart : Create : 9 000 cycles par heure de 170 t, soit 1,5 million de tonnes par heure. 5 400 fois le robot.
- Verdict : **refaire selon la loi** : un bras est fait de leviers, de moteurs et d'un contrepoids ; sa charge dépend de ses moteurs.
- Chez nous : manque. Lots RN44 (lever), RN51 (relais), RN53 (pièces réglables).
- À construire, dans cet ordre : une **potence** : mât en tube d'acier Ø 9 cm × 5 mm × 3 m (32 kg), bras de 3 m en IPN 100 (25 kg), palan de 250 kg
  (RN44) ; puis plus tard un bras à trois axes, motoréduit, pour 30 kg.

<a id="a6"></a>

#### A6. Le lanceur (éjecteur)

- **Dans notre plan** : [MO33](04-lever-creuser-batir.md#mo33).
- Mods : Create.
- Le mod : jette un tas à 32 m au plus ; recharge = 256 × distance ÷ tr/min tics (`CR/content/logistics/depot/EjectorBlockEntity.java:509-520`) ;
  détecte un obstacle toutes les 120 tics ; lance aussi joueurs et bêtes (`:160-199`).
- Réalité : pour 32 m à 45°, il faut v = √(32·g) = 17,7 m/s. Pour 30 kg, c'est 4,7 kJ ; pour un bloc de pierre, 416 kJ ; pour un tas, 26,6 MJ.
- Écart : lancer un corps sur 1 m de course à 17,7 m/s demande 16 g : plus qu'un siège éjectable courant (12 à 14 g), qui tasse déjà souvent les
  vertèbres [EJECTABLE]. Le mod ne compte ni masse ni accélération.
- Verdict : **refaire selon la loi** : un ressort, un contrepoids ou un tambour rapide lance des choses légères (balles de foin, sacs de sable).
  **Écarter** le lancement de personnes.
- Chez nous : en partie : les objets lancés volent selon la gravité ; le lanceur de karakuri existe (`server/src/lanceur.rs`, `eject`).
- À construire : bascule de chêne de 2 m (20 kg), contrepoids de fonte de 120 kg, cuillère ; ou deux rouleaux caoutchoutés Ø 20 cm à 1 700 tr/min.

<a id="a7"></a>

#### A7. Le coffre géant, le silo et le rayonnage

- **Dans notre plan** : [MO22](03-deplacer-trier-commander.md#mo22), [MO28](03-deplacer-trier-commander.md#mo28).
- Mods : Create (coffre géant), Connected (silo), Create Logistics (Item Silo, non lu), Vibrant Vaults, Better Item Vaults ; Create: Storage (boîtes
  et sacs à dos).
- Le mod : 20 tas par bloc (`CR/infrastructure/config/CLogistics.java:14`), jusqu'à 3 × 3 × 9 blocs (`vault/ItemVaultBlockEntity.java:382-412`) : 103
  680 objets dans 81 m³. Soit 1 280 objets par m³.
- Réalité : 1 m³ de pierre pleine pèse 2,65 t, en vrac 1,6 t. Une palette Europe mesure 0,8 × 1,2 m, pèse 25 kg et porte 1 500 kg [EUR]. Un silo de
  blé de 4 m de diamètre et 8 m de haut tient 77 t (770 kg/m³).
- Écart : 3 390 t de pierre par m³ dans Create : plus dense que toute matière connue, hors étoiles.
- Verdict : **refaire selon la loi** : en vrac dans un silo (débit par A2), en pièces sur des **palettes** dans un rayonnage.
- Chez nous : en partie : coffre de 500 kg, double de 1 000 kg, tonneau de 450 kg (`docs/plan-postes.md`). Il manque le vrac en grand et la palette.
- À construire : palette de pin, 9 dés et 11 planches, 78 pointes (25 kg) ; rayonnage d'acier 2,7 × 1 × 3 m, trois niveaux, 3 t par niveau (150 kg) ;
  silo de tôle ondulée de 3 mm, 4 × 8 m, avec cône à 60° et trou de 20 cm (3,5 t).

<a id="a8"></a>

#### A8. Monter du vrac : vis, godets, air

- **Dans notre plan** : [MO22](03-deplacer-trier-commander.md#mo22).
- Mods : Create (bande en pente), Additional Logistics (bande raide) ; Overpressure pour l'air (A9).
- Le mod : la bande raide monte aussi vite qu'à plat, sans effort (`VerticalBeltBlockEntity.java:81-83`).
- Réalité : puissance = m·g·h par seconde. Vis d'Archimède de 9 pouces (23 cm), remplie à 45 % : 36 m³/h à 155 tr/min ; à 30 %, 15 m³/h à 100 tr/min
  [KWS]. Transport par l'air : plus de 20 m/s pour entraîner des grains dilués, et moins de 15 kg de grain par kg d'air ; en dense, 1 à 3 m/s [AIR].
- Écart : monter 140 t/h de 3 m demande 1,1 kW de plus ; le mod demande 0.
- Verdict : **refaire selon la loi**. Un moulin à étages monte son blé par godets : c'est un plan à faire tôt.
- Chez nous : manque. Lot RN43 (une machine prend son effort sur un arbre).
- À construire : élévateur à godets : courroie de toile 15 cm, 30 godets de tôle de 0,5 L (150 g), deux tambours de chêne Ø 30 cm (5 kg), gaine de
  pin. Vis : tôle de 2 mm en hélice Ø 23 cm sur un tube d'acier de 48 mm, 3 m (22 kg), dans une auge de tôle (23 kg).

<a id="a9"></a>

#### A9. Le tube pneumatique

- **Dans notre plan** : [MO23](03-deplacer-trier-commander.md#mo23).
- Mods : Overpressure (objets) ; Hypertubes (joueurs et bêtes).
- Le mod : 12 tics par bloc sans pompe (1,7 m/s), 2 au mieux avec pompes (10 m/s)
  (`boilingpoint-template-1.21.1/.../PneumaticTubeBlockEntity.java:41-42`) ; il sait faire la queue quand la sortie est bouchée, trier, et signaler un
  bouchon. Hypertubes : un joueur y voyage dès 16 tr/min (`createhypertubes/.../TravelConstants.java:33`).
- Réalité : les vrais réseaux vont vers 7,5 m/s, 10 au plus. Paris en avait 467 km en 1934, Berlin 400 km en 1940. Les gros portent jusqu'à 50 kg
  [TUBE]. La poussée est Δp × surface : 0,1 bar dans un tube de 15 cm pousse à 177 N.
- Écart : faible pour Overpressure : c'est un des mods les plus justes de la suite. Hypertubes transporte des gens dans un tube étroit, sans air.
- Verdict : **reprendre** pour des lettres et des petites pièces ; **écarter** les gens dans le tube.
- Chez nous : manque. Le noyau sait l'air sous pression (`science/src/fluides.rs`). Lot à créer, après RN45 et RC27.
- À construire : tube de tôle Ø 10 cm × 1 mm (2,5 kg/m), cartouche de cuir et de laiton (300 g), soufflante à deux rotors de fonte (0,1 bar), sas à
  deux trappes à chaque poste.

<a id="a10"></a>

#### A10. Le convoyeur aérien et le port à grenouille

- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21), [MO27](03-deplacer-trier-commander.md#mo27).
- Mods : Create ; Vertical Chain Conveyors (au sol, au mur, au plafond), More Conveyor (câbles et cordes), Frogport Reworked, Beyond the Belt (ports
  sur l'eau et dans l'air), Living Logistics (bêtes en cage).
- Le mod : chaîne de 32 m au plus entre deux roues, 20 colis par roue, tr/min ÷ 18 en m/s
  (`CR/content/kinetics/chainConveyor/ChainConveyorBlockEntity.java:143`). Un « port » attrape les colis qui portent son adresse, prévenu 4 tics avant
  (`:210-233`). Un colis sans destinataire tourne sans fin.
- Réalité : un convoyeur « power and free » va de 0,5 à 12 m/min et porte 800 kg à 6 t par chariot ; un modèle à chaîne simple atteint 0,3 m/s
  [AERIEN].
- Écart : 14,2 m/s contre 0,3 : 47 fois trop vite, et sans masse.
- Verdict : **refaire selon la loi** (M11 pour le câble). Garder l'idée du port : un **crochet à came** qui retient les chariots d'une certaine clé.
- Chez nous : en partie : câbles de 96 m à sièges (`shared/src/cables.rs`, `server/src/telesieges.rs`), sans moteur ni charge.
- À construire : rail de tôle en C, chaîne à maillons de 50 mm (2,2 kg/m), chariots à deux galets (1,5 kg), crochet d'acier à came réglable (0,8 kg).

<a id="a11"></a>

#### A11. Escaliers mécaniques et trottoirs roulants

- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21).
- Mods : Escalated (trottoirs et escaliers, main courante ; code non lu, sauf la vitesse).
- Le mod : vitesse du trottoir = tr/min ÷ 480 par tic, donc tr/min ÷ 24 m/s comme une bande (`create-escalated/.../WalkwayBlockEntity.java`,
  `getWalkwayMovementSpeed`).
- Réalité : 0,3 à 0,9 m/s, à 30° ou 35° ; une file de gens à 0,5 m/s fait environ 2 000 personnes par heure [ESC].
- Écart : 10,7 m/s à 256 tr/min : 21 fois la vraie vitesse ; un passant serait jeté par terre.
- Verdict : **refaire selon la loi** : c'est une bande (M10) à marches, avec son moteur, sa main courante et son arrêt d'urgence.
- Chez nous : manque. Après M10 et RN44.
- À construire : 20 marches de fonte de 40 cm (15 kg pièce), deux chaînes, motoréducteur de 4 kW, main courante de caoutchouc.

<a id="a12"></a>

#### A12. L'ascenseur et le monte-charge

- **Dans notre plan** : [MO34](04-lever-creuser-batir.md#mo34).
- Mods : Create (poulie et contact d'étage) ; Trainutilities (pas de départ porte ouverte), CC:LiftLink ; Moving Elevators (hors suite).
- Le mod : 20 m/s à 256 tr/min, accélération 3 à 7 m/s², freinage exact (v² = 2·a·d)
  (`CR/content/contraptions/elevator/ElevatorPulleyBlockEntity.java:163-190`) ; corde de 384 m ; un contact nommé par étage, le dernier appel gagne
  (`ElevatorContactBlock.java:109-178`). Ni contrepoids, ni masse.
- Réalité : avec moteur à engrenages, 3 m/s au plus ; sans, jusqu'à 20 m/s ; hydraulique, 1 m/s. Le contrepoids pèse la cabine plus 40 à 50 % de la
  charge [ASC]. Sans lui, monter 1,1 t à 1 m/s demande 10,8 kW ; avec lui, 2,9 kW.
- Écart : la vitesse est réelle, mais pas l'accélération : 7 m/s² fait tomber tout le monde (une rame de métro accélère à 1,3 m/s² au plus, A12 de la
  note sœur).
- Verdict : **refaire selon la loi** : câble, poulie, contrepoids, parachute à coins, contacts d'étage. La règle « un étage, un nom, un appel » est à
  **reprendre**.
- Chez nous : en partie : une cabine toute faite (à remplacer, décision 04.7). Lot RN44.
- À construire : gaine de 1,5 × 1,5 m, guides d'acier en T (8 kg/m), cabine de chêne (250 kg), contrepoids de fonte (550 kg), câble de 10 mm (0,35
  kg/m), poulie de fonte Ø 50 cm (60 kg), parachute à coins (20 kg), moteur de 4 kW.

### B. Colis, adresses, stock, commerce

<a id="b1"></a>

#### B1. Le colis : emballer pour voyager

- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27).
- Mods : Create (emballeuse, déballeuse) ; Repackaged, Portable Packaging (emballer à la main), Packagers PSI Compat (emballer depuis un engin).
- Le mod : un colis en une seconde (`CR/content/logistics/packager/PackagerBlockEntity.java:86`), neuf cases
  (`CR/content/logistics/box/PackageItem.java:57`), soit 576 objets ; pas de boîte dans une boîte (`:77-80`) ; un objet encombrant voyage seul
  (`:446-449` de l'emballeuse). Le carton naît de rien.
- Réalité : un colis postal pèse 30 kg au plus (La Poste, Poste suisse), 31,5 kg (DHL) [COLIS]. Carton ondulé : deux feuilles de 175 g/m² et une
  cannelure de 140 g/m², soit 0,55 kg/m² ; jusqu'à 5 kg en simple cannelure, 30 kg en double [CARTON]. Au-delà : la palette, 1,5 t [EUR].
- Écart : 576 blocs de pierre font 1 526 t dans une boîte de 75 cm. 50 000 fois la limite postale.
- Verdict : **refaire selon la loi** : le colis est un **contenant construit**, que l'on remplit à la main, ferme, étiquette et porte.
- Chez nous : en partie : le rangement range déjà à taille et à poids réels (`shared/src/rangement.rs`, `arrimer`). Il manque une caisse **fermée**
  que l'on porte pleine, avec son étiquette. Lot RC27 (écrits cachetés), RN40 (coffre embarqué).
- À construire : caisse de sapin de 18 mm, 60 × 40 × 40 cm, 40 pointes (11,5 kg) ; ou carton double cannelure de même taille (0,9 kg) ; ou sac de jute
  de 50 kg (0,6 kg) ; ficelle, cachet de cire, étiquette de papier.

<a id="b2"></a>

#### B2. L'adresse et le tri

- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27), [MO24](03-deplacer-trier-commander.md#mo24).
- Mods : Create ; Delivery Director (réécrire une adresse), Additional Logistics (réétiqueteuse à règles), Create Regex ; Shipping, Mailboxes (boîtes
  aux lettres, hors suite).
- Le mod : l'adresse s'écrit sur un panneau voisin de l'emballeuse (`PackagerBlockEntity.java:538-569`) ; `*` remplace n'importe quoi, des deux côtés
  (`PackageItem.java:180-192`). Une machine change l'adresse selon une règle (`deliverydirector/.../PackageRewriterBlockEntity.java`).
- Réalité : code postal : quatre chiffres en Suisse depuis 1964, cinq en France depuis 1972, et les deux premiers disent le département [CODE]. Une
  trieuse lit l'adresse et classe 36 000 lettres par heure, à 99 % de réussite [TRI]. Le premier code-barres de magasin a été lu le 26 juin 1974
  [BARRE].
- Écart : la règle est la bonne. Ce qui manque au mod, c'est le coût de lire : chez lui, lire une adresse est gratuit et sans erreur.
- Verdict : **reprendre** : une adresse **du plus large au plus étroit** (pays, ville, rue, nom). Trier, c'est lire les premiers signes.
- Chez nous : manque. Lot RC27. Un code en barres lisibles par une photorésistance (RN54) viendra après l'ordinateur (RC38).
- À construire : casier de tri de pin, 24 cases de 25 × 30 × 35 cm (45 kg), étiquettes de tôle émaillée ; timbre et cachet de laiton à date (250 g).

<a id="b3"></a>

#### B3. Le chemin des colis : chaque nœud sait à qui passer

- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27).
- Mods : Create (convoyeur à chaîne) ; Frogport Networks (adresses comme dans un réseau d'ordinateurs), Distance Routing.
- Le mod : chaque nœud tient une table « pour telle adresse, tant de mètres, par ce voisin » ; il l'envoie à ses voisins quand elle change ou toutes
  les 80 tics, et oublie une ligne vieille de 100 tics (`CR/content/kinetics/chainConveyor/ChainConveyorRoutingTable.java:52-95`). Il ne renvoie
  jamais une route à celui qui la lui a donnée (`:66`) : c'est le protocole RIP d'Internet, mais en mètres.
- Réalité : un bureau de poste connaît le prochain bureau, pas le chemin entier. Les routeurs d'Internet font pareil : avec RIP, chacun redit sa table
  toutes les 30 s, oublie une route muette depuis 180 s, et 15 étapes est le maximum [RIP]. Le défaut connu : deux nœuds qui se renvoient un colis en
  boucle quand une route casse.
- Écart : faible. Un vrai nœud n'a pas besoin de connaître le monde entier pour faire partir un colis dans la bonne direction.
- Verdict : **reprendre** pour la poste des joueurs et pour les relais (pigeon, train, chaîne). C'est la plus belle idée de ce chapitre.
- Chez nous : manque. Lots RC27 et RC38.
- À construire : rien de mécanique ; un **registre de relais** en papier, que l'on met à jour à chaque passage du courrier.

<a id="b4"></a>

#### B4. La commande éclatée, puis regroupée

- **Dans notre plan** : [MO28](03-deplacer-trier-commander.md#mo28).
- Mods : Create (regroupeur) ; God Damn Repackager (plusieurs regroupeurs pour une commande), Transit (commander d'un réseau à l'autre), Precise
  Ordering.
- Le mod : si un entrepôt ne suffit pas, la commande part de plusieurs endroits ; chaque colis porte le numéro de commande et sa part
  (`PackageItem.java:420-434`). Au bout, le regroupeur attend que **toutes** les parts soient là, puis refait des colis dans l'ordre demandé
  (`CR/content/logistics/packager/repackager/PackageRepackageHelper.java:33-173`).
- Réalité : c'est le bon de livraison et la messagerie : au centre de tri, chaque envoi est pesé et comparé à son papier ; trié une seule fois, il
  arrive le jour ouvré suivant ; chaque tri de plus rallonge [GROUPAGE]. On ne part pas tant que tout n'est pas arrivé, ou l'on livre en plusieurs
  fois, et on le dit.
- Écart : aucun sur le principe.
- Verdict : **reprendre** : le papier d'expédition porte le numéro, la part et le total (« 2 sur 5 »).
- Chez nous : manque. Lot RC40 (comptoir). C'est une règle d'écriture, pas une machine.
- À construire : rien ; bon de commande et bon de livraison en papier, et une table de regroupement (4 m²).

<a id="b5"></a>

#### B5. L'inventaire et le guichet tenu

- **Dans notre plan** : [MO28](03-deplacer-trier-commander.md#mo28).
- Mods : Create (registre et guichet de stock) ; Easy Stock Ticker, Access Denied, Remote Terminal, Stock Bridge, Vault Statistics, CC: Total
  Logistics.
- Le mod : le stock de tout le réseau est compté chaque seconde, une seule fois par coffre (`packagerLink/LogisticsManager.java:38-70`), et l'on
  commande depuis un écran. Le guichet ne marche que si un **habitant est assis devant** (`stockTicker/StockTickerInteractionHandler.java:198-227`).
  On peut le verrouiller.
- Réalité : un magasin tient un registre : entrée, sortie, reste. Et le registre se trompe : sur près de 370 000 lignes de stock relevées dans 37
  magasins, 65 % étaient fausses [INVENTAIRE]. Compter tout prend des heures ; peser un tas suffit souvent. Une balance sous chaque casier donne le
  reste sans compter : reste = masse ÷ masse d'une pièce.
- Écart : le mod sait tout, partout, sans regarder. C'est l'information gratuite que nos règles refusent.
- Verdict : **refaire selon la loi** : compteur à l'entrée et à la sortie, ou balance, puis le **fil** ou le **papier** (B6) jusqu'au bureau. Le
  guichet tenu par une personne est à **reprendre** tel quel : c'est un métier de village.
- Chez nous : en partie : le comparateur lit le volume ou la charge, le plus plein des deux (`shared/src/signal.rs`, `fullness`). Lots RP44 (balance),
  RC40 (comptoir).
- À construire : balance à plateau sous une étagère (fléau d'acier, ressort, 12 kg), cadran de tôle ; registre à souche relié.

<a id="b6"></a>

#### B6. Le manifeste papier : l'inventaire qui voyage

- **Dans notre plan** : [MO28](03-deplacer-trier-commander.md#mo28), [RC27](../plan-realisme-astral/05-parole-et-societe.md).
- Mods : Meta Logistics (la meilleure idée de la suite, à notre goût) ; Create (planchette à pince), CC: Total Logistics.
- Le mod : un « compilateur » imprime l'inventaire d'un entrepôt sur une feuille en 80 tics (`create-meta-logistics/.../MyConfig.kt:23-31`). La
  feuille part en train. Un lecteur, ailleurs, la lit et imprime des bons de commande, qui repartent.
- Réalité : c'est la **lettre de voiture** et le **manifeste** : la liste de ce que porte un wagon, qui voyage avec lui ou le précède. La règle des
  routes d'Europe en demande trois exemplaires signés : un à l'expéditeur, un avec la marchandise, un au transporteur ; le nombre de colis et le poids
  brut y sont écrits [CMR].
- Écart : le mod traite 1,6 Mo de texte par feuille. Une vraie feuille tient 60 lignes.
- Verdict : **reprendre**. C'est exactement notre réponse au réseau sans fil : l'information va à la vitesse du train.
- Chez nous : manque. Lot RC27, et RC32 (télégraphe) pour aller plus vite que le train.
- À construire : papier (5 g la feuille), plume, encre ; planchette à pince de laiton (300 g) ; plus tard une machine à écrire (fonte et acier, 15
  kg).

<a id="b7"></a>

#### B7. La consigne de stock : commander avant de manquer

- **Dans notre plan** : [MO28](03-deplacer-trier-commander.md#mo28).
- Mods : Create (jauge d'usine, demandeur) ; Extra Gauges (jauges de calcul, trop-plein), Factory Controller, Factory Logistics (commandes en
  cascade), Refilling Boxes (réserve tenue sur soi).
- Le mod : toutes les 100 tics, la jauge compare **stock + commandes en route** à la consigne ; s'il manque, elle commande, tous les ingrédients ou
  rien (`CR/content/logistics/factoryBoard/FactoryPanelBehaviour.java:367-515`). Une promesse oubliée s'efface au bout de 30 s, n minutes ou jamais
  (`:797-804`). Le trop-plein se déclenche à 1 000 et s'arrête à 500 (`createextragauges/.../OverflowPanelBehaviour.java:54-147`). Factory Controller
  descend du produit fini vers les matières et soustrait à chaque étage le stock et les promesses (`PassiveDemandSolver.java:40-118`).
- Réalité : **point de commande** = usage pendant le délai de livraison + réserve : 50 par jour, 7 jours, réserve 0 : on commande à 350 [COMMANDE].
  **Kanban** de Toyota : nombre de cartes = usage × délai ÷ contenu × (1 + α), α ≤ 10 % [KANBAN]. Pas de production sans carte. Le calcul des besoins
  (MRP) : besoin net = besoin brut − stock − commandes reçues, jamais sous zéro [MRP].
- Écart : aucun sur la loi. Mais le mod ne connaît pas le délai de livraison : c'est au joueur de mettre la consigne assez haut.
- Verdict : **reprendre**, et même en faire le cœur de notre logistique. Le kanban de Toyota marche avec du **carton** : il est tout à fait à notre
  portée.
- Chez nous : manque. Le marchand a déjà un cours qui monte et baisse avec son stock (`shared/src/trade.rs`, `price_au_cours`), mais il ne commande
  pas.
- À construire : trois bacs de pin par matière (usine, magasin, fournisseur), une carte de bois par bac (80 g), un tableau à crochets (6 kg) ; version
  électrique : flotteur ou balance, contact, sonnette (RN51, RN54).

<a id="b8"></a>

#### B8. La boutique, la caisse et la monnaie

- **Dans notre plan** : [MO88](10-savoir-et-metiers.md#mo88), [RC40](../plan-realisme-astral/05-parole-et-societe.md).
- Mods : Create (nappe) ; Additional Logistics (caisse), Numismatics, Trading Floor, Tradeworks, Stock Market, Marketplace, Networking, Hammer & Bid,
  Kontor, Commerce, Item Sink.
- Le mod : on pose la marchandise sur une nappe, avec une étiquette de prix ; chaque clic ajoute un achat à une **liste de courses** en papier ; on
  paie au guichet, qui refuse si la caisse est pleine (`CR/content/logistics/tableCloth/TableClothBlockEntity.java:182-326`,
  `StockTickerInteractionHandler.java:97-190`). La caisse garde un carnet de 1 000 ventes, à emporter
  (`createadditionallogistics/.../CashRegisterBlockEntity.java:140-152`). Numismatics : six pièces de 1 à 4 096
  (`createnumismatics/.../Coin.java:46-52`), comptes avec plafond et liste de confiance (`SubAccount.java:43-70`). Stock Market relève le cours moyen
  toutes les 10 minutes (`MarketConfig.java:51-52`) : il n'invente pas de prix.
- Réalité : une pièce d'un euro pèse 7,5 g et mesure 23,25 mm [EURO]. Mille pièces font 7,5 kg : on comprend la banque, le billet et la traite.
- Écart : les pièces du mod ne pèsent rien et se fabriquent ; une fortune tient dans une case.
- Verdict : **reprendre** l'étal, l'étiquette, la liste de courses, le guichet tenu et le carnet de ventes. **Écarter** le compte qui se vide à
  distance et la pièce que tout joueur peut frapper (décision 14 de RC40 : le joueur ne frappe pas monnaie).
- Chez nous : en partie : le marchand paie au cours, à la charretée (`server/src/village.rs`, `open_trade`, `trade` ; `shared/src/trade.rs`,
  `par_charretee`). Lot RC40.
- À construire : comptoir de chêne de 2 × 0,6 × 1 m (70 kg), étagères, ardoise des prix, caisse de bois à tiroir et timbre (8 kg), balance à deux
  plateaux (3 kg).

<a id="b9"></a>

#### B9. Les livreurs

- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27), [RC27](../plan-realisme-astral/05-parole-et-societe.md).
- Mods : Mobile Packages (robot), More: Package Couriers (avion en carton), Envelope (pigeon, hors suite).
- Le mod : le robot vole à 6 m/s, sans énergie et sans limite de distance (`create-mobile-packages/.../CMPServer.java:8-15`). L'avion en carton fait
  16 m/s, puis est **téléporté** près du but au bout de 120 tics (`create-more-package-couriers/.../plane/CardboardPlane.java:90-92`).
- Réalité : un pigeon voyageur fait environ 97 km/h sur 965 km et porte 75 g [PIGEON]. Un drone de livraison (Zipline P2) porte 3,6 kg au plus, à 16
  km, à environ 112 km/h [DRONE]. Une personne porte 30 kg ; un train, des tonnes.
- Écart : un vrai drone est limité par sa batterie et par le poids ; celui du mod ne l'est pas.
- Verdict : **écarter** le robot et la téléportation. **Reprendre** le pigeon (un message, jamais un colis), la personne avec sa charrette, et le
  train.
- Chez nous : manque. Lots RC27 et RN40. Un drone ne se refait que si sa batterie (RN52), ses hélices et sa radio (RC34) tiennent toutes seules.
- À construire : pigeonnier de pin de 2 × 1 × 2 m (80 kg), bague de laiton, étui d'os ou de laiton (4 g), cage de voyage d'osier (1,5 kg).

<a id="b10"></a>

#### B10. Les liquides en récipients

- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27), [MO44](06-grande-industrie.md#mo44).
- Mods : Factory Logistics (jarre), FluidLogistics (emballeuse, pompe à portée, compteur, trémie à liquide), Repackaged (bouteille, batterie).
- Le mod : un colis de liquide tient 1 000 mB, c'est-à-dire un seau, donc 1 m³ d'eau dans l'échelle de Minecraft ; le robinet donne 250 mB d'un coup
  (`createfluidlogistic/.../FaucetBlockEntity.java:50`). Repackaged emballe l'énergie, et la boîte foudroie qui l'ouvre à plus de 100 000 unités.
- Réalité : 1 m³ d'eau pèse 1 t. On le transporte en fût de 200 L (58 cm de large, 88 cm de haut) [FUT], en tonneau, en cuve d'1 m³ sur palette, ou en
  wagon-citerne.
- Écart : un seau d'un mètre cube. Chez nous, le seau fait 10 L.
- Verdict : **refaire selon la loi** : un fût est un objet plein, qui a une masse et qui fuit. L'énergie en colis : une vraie **batterie** qui voyage
  (RN52).
- Chez nous : en partie : tonneau de 450 kg, seau de 10 L, vraies lois de l'eau (`docs/plan-realisme.md`).
- À construire : fût de tôle de 1,2 mm, 200 L, Ø 58 × 88 cm, deux cerclages (20 kg), bonde de 50 mm ; robinet de laiton (600 g) ; diable d'acier (18
  kg).

<a id="b11"></a>

#### B11. Trier selon la matière

- **Dans notre plan** : [MO24](03-deplacer-trier-commander.md#mo24).
- Mods : Create (filtre à attributs), FluidLogistics, Extra Gauges, Filters Anywhere.
- Le mod : 28 critères, dont « se brûle », « se fond », « se fume », « se composte », « est enchanté », « ajouté par tel mod »
  (`CR/content/logistics/item/filter/attribute/AllItemAttributeTypes.java:41-75`). On les combine par ET, OU, NON
  (`filter/FilterItemStack.java:151-213`).
- Réalité : une machine ne trie que ce qu'elle **mesure** : la taille (tamis), la densité (eau), le fer (aimant), le poids (balance), la couleur
  (cellule). Dans une laverie de charbon, une eau alourdie de magnétite fait flotter le charbon et couler la pierre [LAVERIE].
- Écart : « se composte » est une propriété qu'aucune machine ne lit. Elle demande un œil ou un livre.
- Verdict : **refaire selon la loi** : le filtre est une machine à mesurer. Garder les combinaisons ET, OU, NON entre deux machines en série.
- Chez nous : en partie : l'aimant et les matières existent au noyau ; l'aimant qui attire (RN51), la photorésistance (RN54) et la balance (RP44) sont
  prévus.
- À construire : tamis vibrant à trois toiles de fil d'acier, 1 × 2 m (60 kg) ; tambour à aimants permanents Ø 30 × 50 cm (70 kg).

### C. Commander et afficher

<a id="c1"></a>

#### C1. La liaison à distance

- **Dans notre plan** : [MO25](03-deplacer-trier-commander.md#mo25), [RC34](../plan-realisme-astral/05-parole-et-societe.md).
- Mods : Create (liaison, manette) ; Redstone Link GUI et Tablet, Better Frequency, Strict Links, Unique Card, Radionautics, Link Relays, CC: Redstone
  Link Bridge.
- Le mod : la clé est une **paire d'objets** plus une couleur ; dans un rayon de 256 m, le récepteur prend le plus fort émetteur
  (`CR/content/redstone/link/RedstoneLinkNetworkHandler.java:30-139`, `CLogistics.java:12`). Pas d'énergie, pas de mur, pas de brouillage.
- Réalité : puissance reçue = puissance émise × (λ ÷ 4·π·d)² en plein ciel. À 433 MHz, 10 mW à 256 m arrivent à −63 dBm (calcul) : un petit récepteur
  l'entend. 10 mW est justement le plafond légal courant de cette bande, faite pour moins d'un kilomètre [LPD]. Mais un mur, une colline ou un autre
  émetteur sur la même fréquence changent tout.
- Écart : la portée est juste ; l'absence d'obstacle, de bruit et de pile est fausse.
- Verdict : **refaire selon la loi** : d'abord le **fil** et le relais, ensuite la radio avec un vrai accord de fréquence.
- Chez nous : existe déjà pour la voix : `server/src/radio.rs` porte les ondes d'une machine à l'autre à travers le relief. Pour commander : RN51,
  puis RC31 à RC38. Une clé à deux objets devient un **accord** : deux bobines et un condensateur réglables.
- À construire : poste à galène : bobine de 80 spires de cuivre de 0,5 mm sur carton Ø 7 cm (60 g), condensateur de tôles, galène, écouteur (200 g) ;
  émetteur à lampe plus tard.

<a id="c2"></a>

#### C2. Minuteries, impulsions et logique

- **Dans notre plan** : [MO25](03-deplacer-trier-commander.md#mo25), [RN51](../plan-realisme-astral/04-machines.md).
- Mods : Create (retardateurs) ; Extra Gauges, Connected (suite d'impulsions), Redstone Additions (portes logiques), Mired (signaux de 0 à 15),
  Create: Logic (langage) ; Schematic Compute, Redstone Computer (graphes de nœuds).
- Le mod : trois minuteries de 2 tics à 60 minutes : impulsion, impulsion retardée, signal tenu après la fin
  (`CR/content/redstone/diodes/BrassDiodeBlockEntity.java:36-37`). Extra Gauges ajoute OU, ET, NON, égal, plus, moins, compteur avec seuil et remise à
  zéro (`createextragauges/.../LogicalMode.java:11-18`, `CounterPanelBehaviour.java:128-155`). Schematic Compute fait un **graphe de nœuds** avec un
  budget de 3 ms par tic (`create-schematic-compute/.../Config.java:26-34`).
- Réalité : trois vraies minuteries : un **condensateur** qui se décharge (τ = R·C : 100 kΩ et 100 µF tiennent 10 s), un **pendule** (99,4 cm battent
  la seconde ; les premiers dérivaient de 15 s par jour) [PENDULE], une **came** qui tourne. Deux contacts en série font un ET ; en parallèle, un OU ;
  un contact qui s'ouvre, un NON.
- Écart : le mod compte à un tic près, sans dérive. Un condensateur dérive de quelques pour cent selon la température.
- Verdict : **refaire selon la loi** : la logique à relais est une pièce du monde, qui claque et qui s'use. Le graphe de nœuds est à **écarter** :
  c'est un ordinateur gratuit caché dans un bloc. Le vrai ordinateur viendra par RC38.
- Chez nous : en partie : courant, résistances, condensateurs et transistors au noyau (`science/`) ; il manque le relais et le contact (RN51).
- À construire : relais : bobine de 600 spires de cuivre, noyau de fer doux, palette, deux contacts d'argent (60 g) ; programmateur à cames de chêne Ø
  20 cm, huit cames, moteur lent, huit contacts (4 kg).

<a id="c3"></a>

#### C3. Seuils, flotteurs et observateurs

- **Dans notre plan** : [MO24](03-deplacer-trier-commander.md#mo24), [MO25](03-deplacer-trier-commander.md#mo25).
- Mods : Create (seuil, observateur) ; Enhanced Threshold Switch, IDLX, Create Sensors.
- Le mod : deux bornes : allume à 128, éteint à 64, relevé toutes les 10 tics
  (`CR/content/redstone/thresholdSwitch/ThresholdSwitchBlockEntity.java:70-76,222-227`). L'observateur voit passer un objet, un colis, un liquide, et
  donne une impulsion de 6 tics (`smartObserver/SmartObserverBlockEntity.java:65-163`).
- Réalité : sans écart entre les deux bornes, une pompe s'allume et s'éteint sans arrêt. Avec 10 cm d'écart dans une cuve de 1 m², elle démarre tous
  les 100 L : c'est l'**hystérésis**. Une station de pompage est prévue pour 10 démarrages par heure ; à 15 ou 20, la pompe chauffe [POMPE]. Le vrai
  capteur est un flotteur, une balance, une cellule ou une pédale.
- Écart : le mod voit à travers un coffre fermé. Un flotteur ne voit que son niveau.
- Verdict : **reprendre** la règle à deux bornes ; **refaire** le capteur.
- Chez nous : en partie : `shared/src/signal.rs` (`fullness`) lit un coffre comme un comparateur. Lots RN51 (contact), RN54 (cellule), RP44 (balance).
- À construire : flotteur de liège Ø 15 × 5 cm (200 g), tige de laiton avec deux butées réglables, contact à bascule ; pédale de voie en acier (5 kg).

<a id="c4"></a>

#### C4. Manettes, leviers et pupitres

- **Dans notre plan** : [MO25](03-deplacer-trier-commander.md#mo25).
- Mods : Create (manette à liaison, pupitre à manette) ; Tweaked Controllers, Create More: Linked Remote, Connected (leviers et manettes à liaison,
  tableau de bord).
- Le mod : une touche tenue vaut 15, et la commande s'efface 30 tics après (`redstone/link/controller/LinkedControllerServerHandler.java:28`). Posée
  sur un pupitre, elle ne sert qu'à **une personne à la fois**, et seulement si elle reste à portée (`LecternControllerBlockEntity.java:84-136`).
- Réalité : un poste de conduite : leviers à cran, robinets, manipulateurs, liés par tringles, câbles et fils. Une seule personne, et l'**homme
  mort** : si on lâche, ça s'arrête ; sur un train, une sonnerie demande aussi une réponse toutes les minutes environ [VEILLE].
- Écart : la règle « 30 tics puis plus rien » est un vrai homme mort, gratuit. Le reste est une télécommande de jouet.
- Verdict : **reprendre** « une seule personne » et « lâcher arrête » ; **refaire** le reste en leviers et en fils.
- Chez nous : en partie : les engins ont un levier et un bouton (`server/src/engins.rs`). Lots RN51, RN53, RN55.
- À construire : levier à cran en acier de 1 m, secteur à 12 crans de fonte (9 kg) ; manipulateur à contacts de cuivre (4 kg) ; pupitre de chêne (35
  kg).

<a id="c5"></a>

#### C5. Les tableaux d'affichage

- **Dans notre plan** : [MO81](10-savoir-et-metiers.md#mo81).
- Mods : Create (palettes, tube nixie, lien d'affichage) ; IDLX (textes libres, compte à rebours), Beamline (plusieurs sources et cibles), Satisfied
  (débit), Stats & Power (courbes) ; Railways Navigator, Tramways (D8, D10).
- Le mod : un lien lit une source (stock, chaudière, vitesse, heure, train, débit…) à 64 m au plus et écrit sur une cible, toutes les 100 tics
  (`CR/api/behaviour/display/DisplaySource.java:76-78`). Le tableau tourne comme un arbre, 32 × 32 blocs, deux lignes par bloc
  (`CR/content/trains/display/FlapDisplayBlockEntity.java:79-117`).
- Réalité : à palettes, un moteur par caractère et 48 à 52 volets dans les modèles d'amateur [VOLETS]. Hauteur des lettres : 25 mm pour 3 m de recul
  [LETTRE] : à 10 m, il faut 8 cm. Un tube nixie demande environ 170 V (valeur courante, non sourcée).
- Écart : le lien du mod lit tout sans fil ni écriture. Un vrai tableau ne montre que ce qu'on lui **envoie** par un fil.
- Verdict : **refaire selon la loi** : des volets commandés par un câble depuis un bureau. Garder le **format libre** d'IDLX (« dans 3 min », « quai
  2 »).
- Chez nous : en partie : un tableau des heures existe déjà (`server/src/correspondances.rs`, `lire_le_tableau`, `prochains_departs`). Lots RC31,
  RC38.
- À construire : module à volets : 40 volets de tôle de 0,3 mm, 5 × 8 cm (4 g pièce), moteur à cran de 2 W, axe d'acier (300 g) ; 60 modules dans un
  cadre de chêne (35 kg) ; en attendant, une **ardoise** et un préposé à la craie : gratuit et honnête.

### D. Le rail

On ne répète pas ici `transports-monde.md` (A1 à A13). Chaque entrée dit ce que Create et sa suite ajoutent.

<a id="d1"></a>

#### D1. Tracer la voie

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37).
- Mods : Create ; Create Realism (vrai rayon d'une courbe), Immersive Signals, Steam 'n' Rails (voie large, étroite, monorail), Movable Tracks (pont
  tournant et chariot transbordeur), Dual Gauge.
- Le mod : courbe de Bézier à 90° dès 7 m de rayon (`CR/content/trains/track/TrackPlacement.java:349-362`) ; pente d'un mètre tous les quatre, puis
  tous les trois (`:308-326`) ; rails à 1,93 m l'un de l'autre (`BezierConnection.java:537-538`).
- Réalité : rayon mini ≈ G·v² ÷ [g·(dévers + insuffisance)], tous deux en mm avec G = 1 500. Pour 120 km/h : 630 m ; pour 200 km/h, 1 800 m [COURBE].
  Pour 30 km/h, environ 40 m. La voie normale fait 1,435 m. Pente : moins de 15 ‰ pour le fret ; 47 ‰ sur la grande ligne la plus raide des
  États-Unis ; 116 ‰ au Pöstlingberg, en Autriche [PENTE].
- Écart : 7 m à 14 m/s, c'est 28 m/s², presque 3 g : le train se renverse. Une pente d'un tiers, 333 ‰, sept fois la plus raide des grandes lignes.
- Verdict : **refaire selon la loi** : la courbe s'affiche avec son rayon, son dévers et la vitesse permise, avant d'être posée.
- Chez nous : en partie : les vraies lignes ont leur tracé (`shared/src/planete/rails_pose.rs`) ; les rails du joueur ne courbent pas
  (`server/src/rails.rs`).
- À construire : gabarit de pose de chêne (règle de dévers, 4 kg), équerre de voie, tirefonneuse à main (6 kg) ; voir A7 pour rails, traverses et
  ballast.

<a id="d2"></a>

#### D2. Masse, effort et vitesse d'un train

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38), [RN55](../plan-realisme-astral/04-machines.md).
- Mods : Train Physics Reloaded, Loconautics, Create Realism, Train Parts ; Individual Speeds, VVVF (son d'un moteur triphasé).
- Le mod : Create : 28 m/s et 3 m/s² pour n'importe quel train, 40 m/s avec combustible (`CR/content/trains/entity/Train.java:1143-1156`). Train
  Physics : 500 kg par bloc, moteur de 200 kW, adhérence de 0,4 sur tout le train (`TPR/mixin/MixinTrain.java:109-110,416-420`). Loconautics : effort
  ∝ 1/√masse (`LOC/trainphysics/drive/TrainPropulsion.java:28-43`), ce qui n'est pas une loi.
- Réalité : effort = min(µ·M motrice·g ; P ÷ v) − poids·(roulement + pente) − air. Le fer sur le fer résiste de 1,0 à 2,4 ‰ du poids ; un pneu sur du
  béton, de 10 à 15 ‰ [ROULE]. Un train de 500 t tiré par une machine de 90 t : 265 kN au plus (µ 0,3), 7,4 kN de roulement, 49 kN dans 10 ‰. Il
  accélère alors de 0,42 m/s².
- Écart : 200 kW pour 500 t donnent 24 m/s au plus en palier ; Create en donne 40. Compter tout le train comme moteur multiplie l'effort par sept.
- Verdict : **refaire selon la loi**, avec nos forces déjà au noyau (A1 à A3).
- Chez nous : en partie : `science/src/engin/sol.rs` (`prise`). Rien pour les trains, qui suivent l'heure (`server/src/trains.rs`, `horaire_de`). Lot
  RN55.
- À construire : voir A8 (locomotive à vapeur de 5 t) ; ou une **draisine** à bras : 200 kg, quatre roues de fonte Ø 50 cm, balancier de frêne,
  pignons d'acier.

<a id="d3"></a>

#### D3. S'arrêter juste, en gare et avant le danger

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38), [MO39](05-rails-et-trains.md#mo39).
- Mods : Create Realism (trois zones), Railway Evolution (personne sur la voie), Tramways, Loconautics, Automated Logistics.
- Le mod : Create freine à 3 m/s² avec d = v² ÷ 2a (`CR/content/trains/entity/Navigation.java:101`) et finit en réduisant la vitesse en proportion de
  la distance restante (`:265-273`). Railway Evolution siffle 3 s, puis freine en urgence si quelqu'un est sur la voie
  (`EVO/config/RailwayConfig.java:119-140`).
- Réalité : aux essais de 1875, le premier frein à air arrêtait un train à 84 km/h en 278 m, soit 0,97 m/s² ; un vieux frein à vide, 0,5 à 0,6
  [FREIN]. À 40 m/s et 0,8 m/s², il faut 1 000 m ; Create s'arrête en 267 m.
- Écart : trois à quatre fois trop court : tout l'écart entre voir et pouvoir s'arrêter disparaît, et avec lui l'intérêt du signal avancé.
- Verdict : **refaire selon la loi** (frein à air, A4). Le freinage d'urgence pour une personne est à **reprendre** tel quel.
- Chez nous : manque ; l'arrêt est en position, pas en force (`trains.rs`, `avance`).
- À construire : sablière (A2), sabots de fonte (10 kg), sifflet de laiton à deux tons (1,2 kg).

<a id="d4"></a>

#### D4. Atteler et dételer

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38).
- Mods : Steam 'n' Rails (atteleur et dételeur), Loconautics (griffe, vis, câble), Create.
- Le mod : Steam 'n' Rails détache ou attache des voitures arrêtées, 3 à 15 m entre deux bogies
  (`SNR/content/coupling/coupler/TrackCouplerBlockEntity.java:144,386`), sur impulsion. Loconautics a une griffe à ressort : raideur 20 000, rompue à
  8 m (`LOC/content/knuckle/KnuckleTuning.java:19-29`).
- Réalité : un attelage européen casse à 850 kN et la SNCF compte 360 kN en service (A5 de la note sœur). Un homme passe entre les tampons pour
  accrocher : geste dangereux.
- Écart : chez Create, l'attelage est une règle graphique : ni force, ni jeu, ni rupture.
- Verdict : **refaire selon la loi** (A5). Garder le **dételage en roulant** par un levier de voie : c'est le triage à la gravité.
- Chez nous : en partie : huit wagonnets suivent à 1,5 m (`server/src/croisees.rs`, `tirer_les_wagons`). Lot RN55.
- À construire : voir A5 ; plus un levier de dételage de 1,5 m (5 kg) et deux sabots de calage de fonte (12 kg pièce).

<a id="d5"></a>

#### D5. L'aiguille et son enclenchement

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37), [MO39](05-rails-et-trains.md#mo39).
- Mods : Steam 'n' Rails (aiguille à main, à signal, depuis la cabine), Railway Evolution (priorité au carrefour), Tramways (feu qui suit l'aiguille).
- Le mod : deux ou trois branches, tournée par un signal, une flèche ou la cabine (`SNR/content/switches/TrackSwitch.java:128-133,269-303`), état relu
  toutes les 10 tics (`:406-417`). **Rien n'empêche de la tourner sous un train.**
- Réalité : un moteur d'aiguille (S 700 K) pousse avec 5,5 kN, course de 220 mm en 6 s ; son successeur ouvre la lame de 160 mm [AIGUILLE]. Un train
  de voyageurs ne prend une aiguille de face que si elle est **verrouillée** et prouvée bien posée [VERROU].
- Écart : c'est un trou de sécurité, et un beau sujet de jeu : tourner une aiguille sous un train fait dérailler.
- Verdict : **refaire selon la loi** : lame, tringle, verrou, contact de preuve ; tant que le verrou n'est pas fermé, le signal reste rouge.
- Chez nous : en partie : les rails tournent au courant (`server/src/rails.rs`, `fix_rail`). Lot RN55.
- À construire : deux lames de 5 m taillées dans un rail de 50 kg/m (250 kg pièce), tringle d'acier, levier à contrepoids de 1,2 m (40 kg), verrou, et
  plus tard un moteur de 400 W à vis.

<a id="d6"></a>

#### D6. Cantons, signaux, réservation

- **Dans notre plan** : [MO39](05-rails-et-trains.md#mo39).
- Mods : Create ; Steam 'n' Rails (sémaphore, avertisseur), Immersive Signals, Tramways, Railway Evolution (canton mobile), Dispatcher (conflits),
  Train Additions.
- Le mod : un seul train par canton (`CR/content/trains/signal/SignalEdgeGroup.java:49-73`) ; aux croisements, le signal regarde la suite : vert si
  tout est libre, jaune si une seule sortie (`SignalBoundary.java:224-260`). Un train réserve **toute la chaîne** avant d'entrer
  (`Navigation.java:159-204,292-300`). Un train conduit à la main passe au rouge (`:164-165`). Steam 'n' Rails ajoute l'**avertissement** en avant
  (`SNR/mixin/distant_signals/MixinSignalBoundary.java:142-171`). Dispatcher trouve les **blocages mutuels** : A attend B, qui attend A
  (`createdispatcher/.../web/monitor/DeadlockAnalyzer.java:26-31`).
- Réalité : en France, un canton fait environ 1 500 m, 2 800 au plus ; vert libre, jaune arrête-toi au prochain, rouge arrête-toi ; un carré ne se
  passe jamais [BLOC]. Le canton se surveille par un courant dans les rails (1,5 à 12 V), qu'un essieu court-circuite [CIRCUIT].
- Écart : le mod a la bonne règle. Mais il freine si vite qu'il n'a **pas besoin** de signal avancé : sans D3, l'avertissement est un décor.
- Verdict : **reprendre** la règle, l'avertissement et la réservation de chaîne ; **refaire** par circuit de voie et relais.
- Chez nous : manque. Lots RN55 et RC26 (signaux à bras).
- À construire : sémaphore : mât de pin Ø 20 cm × 7 m (115 kg), aile de tôle peinte de 1,2 m (4 kg), contrepoids, lanterne à deux verres (3 kg) ;
  circuit : deux joints de bois dur, pile, relais (RN51) ; avertisseur à la distance de freinage.

<a id="d7"></a>

#### D7. La vitesse surveillée : du panneau à l'ETCS

- **Dans notre plan** : [MO39](05-rails-et-trains.md#mo39).
- Mods : Create Realism (ETCS), Tramways (panneaux de vitesse et de sifflet), Loconautics, Railway Evolution (cantons virtuels), Individual Speeds.
- Le mod : Create Realism regarde 4 000 m devant et calcule la vitesse permise √(2·0,9·a·d) ÷ 1,2 (`REA/trains/etcs/ETCS.java:187-189,1464-1476`),
  avec trois seuils à 100, 90 et 50 % (`:1510-1516`), gris, jaune, rouge. Un panneau Tramways fait ralentir avant lui : d = (v² − u²) ÷ 2a
  (`TRAM/signs/demands/SpeedSignDemand.java:51-80`).
- Réalité : l'ETCS donne au train une **autorisation** jusqu'à un point, par balise au niveau 1, par radio au niveau 2 ; le train calcule lui-même son
  frein [ETCS]. En Suisse, entre Mattstetten et Rothrist, les trains se suivent ainsi à 2 min à 200 km/h, soit 6,7 km [INTERVALLE]. Le niveau 3 va
  vers le canton mobile.
- Écart : faible. C'est le mod le plus sérieux de la partie rail.
- Verdict : **reprendre** les panneaux de vitesse tout de suite ; l'ETCS seulement quand la radio commande (RC38). Le « canton virtuel » de Railway
  Evolution est la même idée : garder une autorisation jusqu'à un point.
- Chez nous : manque. Lots RN55, RC34.
- À construire : panneau de tôle émaillée Ø 60 cm sur poteau de pin (9 kg) ; tachymètre : petit générateur sur l'essieu et un voltmètre gradué en km/h
  (RN51).

<a id="d8"></a>

#### D8. L'horaire, le retard et la correspondance

- **Dans notre plan** : [MO40](05-rails-et-trains.md#mo40).
- Mods : Create ; Railways Navigator, Dispatcher, Tramways, Advanced Schedules, Routes, Managed Railways, Maintenance Control, Immediate Departure (à
  écarter).
- Le mod : Create : suite d'arrêts avec conditions, colonnes OU, lignes ET (`CR/content/trains/schedule/ScheduleRuntime.java:155-190`), heure prévue
  par moyenne des trajets (`:81-86,235-330`). Railways Navigator cherche un trajet comme RAPTOR, tour par tour
  (`CRN/core/navigator/search/RaptorSearch.java:48-132`) ; raccourcit l'arrêt pour rattraper
  (`CRN/data/schedule/condition/DynamicDelayCondition.java:65-88`) ; donne 15 **causes** de retard (`CRN/core/delay/causes/`). Dispatcher simule
  l'horaire d'avance et dit qui cause la file.
- Réalité : un vrai horaire compte le temps de parcours, l'arrêt, une marge, et l'écart entre deux trains qui se suivent : 2 min à 200 km/h sous ETCS
  [INTERVALLE]. Une correspondance n'existe que si le second attend le premier, ou si la marge suffit.
- Écart : faible. Le mod calcule une heure, sans dire de combien il se trompe ; Dispatcher, lui, affiche une bande d'incertitude.
- Verdict : **reprendre** tout, sauf le voyage instantané d'Immediate Departure. Surtout : les causes de retard, l'arrêt minimal, et le calcul
  d'avance.
- Chez nous : existe en partie, et mieux sur un point : de vrais trains et de vrais horaires (`server/src/trains.rs`, `horaire_de`), des
  correspondances (`server/src/correspondances.rs`). Il manque le retard et sa cause.
- À construire : rien ; un **graphique espace-temps** en papier au mur de la gare, et un registre des retards.

<a id="d9"></a>

#### D9. Courrier et marchandises en gare

- **Dans notre plan** : [MO40](05-rails-et-trains.md#mo40), [MO27](03-deplacer-trier-commander.md#mo27).
- Mods : Create (boîte postale) ; Automated Logistics (quai réservé), Meta Logistics (B6).
- Le mod : la boîte postale échange avec le train toutes les 21 tics, tout d'un coup, même si la gare n'est pas chargée
  (`CR/content/trains/entity/Train.java:298-305`, `station/GlobalStation.java:166-259`). Automated Logistics réserve un quai, met les engins en file à
  80 m, attend « plein » ou « vide », et nomme la panne (`create-aeronautics-automated-logistics/.../AutomatedLogisticsConfig.java:117-118`,
  `FailureReason.java`).
- Réalité : décharger prend du temps : une palette d'1,5 t par voyage de transpalette, ou un colis de 30 kg par personne. Le wagon postal trie pendant
  que le train roule : en Grande-Bretagne, de 1838 à 2004 ; dès 1866, un bras attrapait les sacs au bord de la voie sans arrêter le train [AMBULANT].
- Écart : total. Le mod téléporte tout le courrier d'un coup à un train arrêté.
- Verdict : **refaire selon la loi** : des bras, une grue (A5), une bande (A3), à quai, pendant l'arrêt. **Reprendre** le quai réservé, la file
  d'attente et la panne nommée.
- Chez nous : en partie : des malles fictives dans les diligences et les bateaux. Aucun fret sur les trains de la Terre. Lots RN40, RC27.
- À construire : fourgon postal de bois de 6 m (4 t) avec casier de tri (B2), rampe de quai de chêne (60 kg), diable (18 kg), transpalette d'acier (70
  kg).

<a id="d10"></a>

#### D10. Portes, annonces, billets et clés

- **Dans notre plan** : [MO40](05-rails-et-trains.md#mo40).
- Mods : Trainutilities, Tramways, Railway Operations, Create Security, Who Touched My Train, Tram Additions (arrêt suivant annoncé), Transit Tickets,
  Villager Tourism.
- Le mod : Trainutilities refuse le départ tant qu'une porte est ouverte ou se ferme, 260 tics au plus
  (`create-trainutilities/.../utils/TrainDoorHelper.java:29,49-96`), avec sonnerie. Tramways fait dire des annonces et s'arrête à la demande
  (`TRAM/requestStop/RequestStopServer.java:18-46`). Trois niveaux de clé : public, protégé, privé
  (`who-touched-my-train/.../TrainPermissionLevel.java:3-15`).
- Réalité : un train moderne ne tire pas tant qu'une porte est ouverte ; la règle européenne a un point entier pour ce verrou entre portes et traction
  [PORTES]. Un billet se poinçonne ; une porte de wagon ferme par sa serrure.
- Écart : faible. C'est la partie la plus polie de la suite.
- Verdict : **reprendre** : portes verrouillées, arrêt à la demande, clé et poinçon. Les annonces par une vraie voix (RC36), pas par synthèse en
  ligne.
- Chez nous : en partie : billets et tableau (`server/src/correspondances.rs`, `billet`). Lots RC27, RC29 (serrures), RC36.
- À construire : serrure à gorge de laiton (400 g), poinçon de contrôle (250 g), cloche de départ de bronze (3 kg), cordon de demande d'arrêt.

<a id="d11"></a>

#### D11. Le déraillement et l'accident

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38), [RN55](../plan-realisme-astral/04-machines.md).
- Mods : Create, Loconautics, Railway Evolution (zone d'accident).
- Le mod : Create déraille si les bogies s'écartent de plus de 4 m, et **explose** au-dessus de 4 m/s
  (`CR/content/trains/entity/Train.java:443-457,623-653`), puis repart à l'envers à 10 m/s (`:732-737`). Loconautics renverse en courbe v =
  √(g·(demi-voie − décalage) ÷ (courbure·hauteur)) (`LOC/trainphysics/glue/RollDynamics.java:181-183`), éteint par défaut ; il déraille au-dessus de 8
  m/s de choc.
- Réalité : 500 t à 20 m/s portent 100 MJ. Cette énergie ne s'envole pas en explosion : elle plie l'acier, laboure la voie et casse les attelages. Le
  boudin monte à L/V ≈ 1 (A6).
- Écart : Create donne une explosion de TNT à un choc de 4 m/s. Une voiture fait cela en ville tous les jours.
- Verdict : **refaire selon la loi** : énergie, pièces qui plient, train arrêté en travers. **Écarter** l'explosion, sauf celle de la chaudière (A8).
  **Reprendre** la zone d'accident : on ferme la voie, on siffle, on prévient (`EVO/ai/AccidentZoneMemory.java:31-41`).
- Chez nous : en partie : un engin lancé se brise avec son énergie (`docs/plan-science/07-vehicules.md`). Lot RN55.
- À construire : rien ; une **grue de relevage** est un vieux rêve : plus tard, avec RN44.

<a id="d12"></a>

#### D12. Le fil de contact et la batterie

- **Dans notre plan** : [MO41](05-rails-et-trains.md#mo41), [RN58](../plan-realisme-astral/04-machines.md).
- Mods : Pantographs & Wires, Train Parts (moteur électrique et batterie), Directional Pantographs, Trolleybus Parts, Accelerate (sustentation, à
  écarter).
- Le mod : poteaux à 50 m, porteur, pendules et fil de contact, flèche de 0,025 fois la portée
  (`create-pantographs-and-wires/.../config/ModServerConfig.java:28-35`). Toucher le fil blesse. Mais **aucun courant** n'arrive au train dans cette
  version. Train Parts : 50 m/s et 4 m/s² en électrique, 30 m/s sur batterie.
- Réalité : 15 kV 16,7 Hz ou 25 kV 50 Hz ; fil de 80 à 150 mm², tendu de 9 à 20 kN [CATENAIRE]. En France, 5,08 m de haut sur les lignes à grande
  vitesse et 5,50 m ailleurs, au droit des poteaux (forum de cheminots), poteaux à 63 m au plus [SUPPORT], zigzag de ±20 cm [ZIGZAG]. Une Re 460 de
  6,1 MW sous 15 kV prend environ 410 A.
- Écart : le mod a la géométrie, pas le courant. Le nôtre a le courant, pas la géométrie.
- Verdict : **refaire selon la loi** : ligne de RN58, frotteur de graphite, retour par les rails.
- Chez nous : manque. Lots RN58 (réseau), RN49 (danger du fil), RN52 (batterie), RN55.
- À construire : poteau de pin de 9 m (250 kg), console d'acier (18 kg), fil de cuivre de 107 mm² (0,96 kg/m), contrepoids de fonte de 1 t par
  ancrage, archet de graphite et d'acier (30 kg).

<a id="d13"></a>

#### D13. Voir le réseau : carte et poste de commande

- **Dans notre plan** : [MO39](05-rails-et-trains.md#mo39), [MO81](10-savoir-et-metiers.md#mo81).
- Mods : Track Map, Dispatcher, Railways Navigator, Create BlueMap, Xaero Train Map, Antique Trains.
- Le mod : une page web montre voies, cantons, signaux, gares et trains, toutes les 0,5 s (`create-track-map/src/main/kotlin/littlechasiu/ctm/`).
  Dispatcher y ajoute un graphique espace-temps et des alertes.
- Réalité : le poste d'aiguillage a un **tableau** de la voie avec une lampe par canton, allumée par les relais des circuits de voie, et ses boutons
  posés sur le dessin même de la voie [POSTE]. Il ne sait que ce que le rail lui dit.
- Écart : le mod voit tous les trains, à tout moment, depuis un navigateur.
- Verdict : **écarter** la carte magique, **refaire** le tableau à lampes. La carte du joueur montre les horaires publics, pas la position exacte.
- Chez nous : en partie : carte sur M et mini-carte native (`client/src/carte.rs`, `client/src/minimap.rs`). Lots RC31, RN51.
- À construire : tableau de 2 × 1 m en tôle peinte, 60 lampes de 2 W, deux fils par canton, table de relais (RN51) (25 kg).

<a id="d14"></a>

#### D14. Le passage à niveau

- **Dans notre plan** : [MO39](05-rails-et-trains.md#mo39), [RN51](../plan-realisme-astral/04-machines.md).
- Mods : Managed Railways (annoncé, sans code public) ; Mezzo's Railroad Blocks et English Crossing Decor n'en font que le décor. Create : observateur
  de voie.
- Le mod : l'observateur de Create donne un signal quand un train passe **dessus**, et le tient 8 tics après
  (`CR/content/trains/observer/TrackObserver.java:76-82`) ; il peut ne réagir qu'à une cargaison choisie
  (`CR/content/trains/entity/Train.java:216-276`).
- Réalité : la règle américaine veut au moins 20 s d'alerte avant le train [PASSAGE]. À 120 km/h, le contact est donc à 670 m ; à 200 km/h, à 1 110 m.
- Écart : total : le mod prévient quand le train est déjà là.
- Verdict : **refaire selon la loi** : un contact loin sur la voie, un relais, une cloche, puis la barrière. Un train lent fait attendre longtemps :
  c'est vrai aussi.
- Chez nous : manque partout, alors que la Terre a de vraies lignes qui croisent de vraies routes. Lots RN51, RC26, RN55.
- À construire : lisse de sapin de 6 m (25 kg), contrepoids de fonte (40 kg), poteau d'acier (30 kg), cloche de bronze (3 kg), deux feux rouges ; ou
  un garde-barrière et sa manivelle.

### E. Plans et leçons

<a id="e1"></a>

#### E1. Le plan en fantôme et sa liste de matériaux

- **Dans notre plan** : [MO01](01-mecanique.md#mo01), [MO28](03-deplacer-trier-commander.md#mo28).
- Mods : Create ; Pattern Schematics (répéter), SchematicChecker (interdire), Better Schematics, Instant Schematics (charger sans table), Blueprinted
  (image du plan), Schematic Preview, Schematicannon Substitutes.
- Le mod : on capture deux coins, jusqu'à 75 m, et l'on promène le fantôme avant de le poser
  (`CR/content/schematics/client/tools/ToolType.java:14-20`). La liste de matériaux montre d'abord ce qui **manque**, puis ce qui est fait
  (`cannon/MaterialChecklist.java:79-215`). Les blocs qui ont besoin d'un appui se posent en dernier (`SchematicPrinter.java:298-345`). Pattern
  Schematics répète un plan en n copies (`pattern-schematics-multiloader/.../CloneTool.java`).
- Réalité : un vrai plan porte un **métré** : la liste des quantités et des coupes, et l'ordre de montage. On compte les **chutes** en plus : 5 % pour
  la brique, 10 % pour le mortier, 7,5 à 10 % pour la charpente [CHUTES]. Le maçon pose d'abord ce qui porte.
- Écart : aucun sur la liste ; tout sur la pose, qui est gratuite et instantanée (E2).
- Verdict : **reprendre** trois choses : la liste « ce qui manque », l'ordre « ce qui porte d'abord », et la répétition d'un motif. SchematicChecker :
  reprendre l'idée d'un plan **refusé** s'il contient une matière interdite, avant de le publier.
- Chez nous : existe : fantôme suivi couche par couche, bibliothèque mondiale (`client/src/mondiale.rs`, `annuaire/src/schemas.rs`,
  `shared/src/departs.rs`). Manquent l'ordre « les appuis d'abord », la répétition et la liste de ce qu'il reste à aller chercher, et où.
- À construire : rien ; la liste peut se copier sur une planchette de papier (RC27), que l'on emporte au dépôt.

<a id="e2"></a>

#### E2. Ce qui pose le plan tout seul

- **Dans notre plan** : [MO36](04-lever-creuser-batir.md#mo36).
- Mods : Create (canon à plans), FastSchematicCannon, Buzzy Bees, Create Build Gun, Liquid Blueprints (liquides), Dismantle (démonter).
- Le mod : le canon tire un bloc toutes les 10 tics à 256 m, 400 coups pour une dose de poudre (`CR/infrastructure/config/CSchematics.java:15-16`).
  FastSchematicCannon en tire 20 par tic. Buzzy Bees lâche des robots qui posent (`create-construction-robots/.../CBBeesConfig.kt:100-217`).
- Réalité : lancer un bloc de 2,65 t à 50 m demande 650 kJ : la poudre ne suffit pas, et le bloc se briserait à l'arrivée.
- Écart : deux blocs de pierre par seconde font 5,3 t/s.
- Verdict : **écarter**, c'est la règle : chez nous, le joueur pose chaque cube. Garder seulement l'idée du canon qui **s'arrête** quand une matière
  manque et dit laquelle.
- Chez nous : sans objet.
- À construire : rien.

<a id="e3"></a>

#### E3. La leçon animée (Ponder)

- **Dans notre plan** : [MO01](01-mecanique.md#mo01).
- Mods : Create et sa bibliothèque Ponder, Ponder KubeJS, Tutorial Books. Create en enregistre 316.
- Le mod : la leçon est un petit **théâtre** : une maquette où l'on montre, cache, déplace, tourne, pointe et écrit, image par image
  (`ponder/.../PonderScene.java:299-352`). On l'ouvre en tenant une touche sur l'objet (11 tics, `PonderTooltipHandler.java:64-76`) ; on avance et on
  revient aux moments clés ; un texte ralentit la scène (`PonderUI.java:466-485`) ; on peut montrer un bloc et voir sa leçon.
- Réalité : une notice de montage fait pareil : une étape, une image, une flèche, une seule chose à la fois. Une leçon découpée, que l'élève avance
  lui-même, s'apprend mieux : trois essais sur trois, effet médian de 0,98 [LECON].
- Écart : aucun. C'est sans doute la meilleure idée de Create pour un joueur qui découvre.
- Verdict : **reprendre**, mais en mieux : chez nous la maquette peut être une **vraie** petite machine qui tourne avec nos lois. La leçon ne ment
  donc jamais : si la roue tourne mal, c'est qu'elle est mal construite.
- Chez nous : en partie : encyclopédie (`client/src/encyclopedie.rs`), schémas suivis pas à pas. Lots RP38 (encyclopédie du faire), RP42 (le compagnon
  explique).
- À construire : rien ; un plateau de bois où poser la maquette, pour que la leçon ait un lieu.

### F. L'usure

<a id="f1"></a>

#### F1. User, réparer, prévenir

- **Dans notre plan** : [MO10](01-mecanique.md#mo10).
- Mods : Wear & Tear. Create lui-même n'use rien.
- Le mod : usure selon la vitesse (référence 64 tr/min), la surcharge (×4 au-delà de 75 %), l'eau (×1,3) et les inversions ; une panne tous les 100 h
  en moyenne, annoncée 6 s avant, et qui se propage aux voisins (`create-wear-tear/.../WearConfig.java:50-118`).
- Réalité : un roulement a une durée en tours : L₁₀ = (C ÷ P)³ × un million de tours pour des billes ; neuf roulements sur dix y arrivent. Deux fois
  la charge, huit fois moins de vie ; dix fois moins avec des rouleaux [ROULEMENT].
- Écart : le mod a les bonnes causes, avec des nombres de jeu.
- Verdict : **refaire selon la loi** : par charge et par nombre de tours, avec un bruit avant la casse. L'annonce sonore est à reprendre.
- Chez nous : en partie : un disque trop rapide se déchire (`science/src/machine.rs`, `eclater`). Usure : manque, aucun lot.
- À construire : burette d'huile de fer-blanc (200 g), pot de graisse, bagues de bronze de rechange (150 g).

### Sources des vraies valeurs

- [TALUS] https://en.wikipedia.org/wiki/Angle_of_repose (sable) et https://www.engineeringtoolbox.com/dumping-angles-d_1531.html (sable, houille) ;
  https://cushman.host.dartmouth.edu/books/PracticalFM/Chap16.pdf (blé, houille, pierre ; lu dans un résumé de recherche)
- [BEV] https://ar5iv.labs.arxiv.org/html/0707.4550 (formule, C de 0,55 à 0,65, k de 1 à 2)
- [VOUTE] https://ar5iv.arxiv.org/html/cond-mat/0407761 (4,94 ± 0,03 diamètres, grains ronds)
- [MEKA] https://www.mekaglobal.com/en/blog/belt-conveyor-capacity-calculation (table du manuel, angle latéral 35°)
- [CDB] https://en.wikipedia.org/wiki/Conveyor_belt
- [KWS] https://www.kwsmfg.com/engineering-guides/screw-conveyor/screw-conveyor-capacity/
- [AIR] https://processingmagazine.com/material-handling-dry-wet/conveyors/pneumatic---vacuum/article/21258145/basic-concepts-in-pneumatic-conveying
- [TUBE] https://en.wikipedia.org/wiki/Pneumatic_tube
- [AERIEN] https://www.eisenmann.com/files/eisenmann/documents/white-paper/Whitepaper_Eisenmann_Power%26Free_en.pdf (fabricant) et
  https://directindustry.com/prod/pacline/product-92709-873587.html (0,3 m/s)
- [ESC] https://en.wikipedia.org/wiki/Escalator
- [ASC] https://en.wikipedia.org/wiki/Elevator
- [IRB] https://new.abb.com/products/robotics/industrial-robots/irb-660 (fabricant)
- [EUR] https://en.wikipedia.org/wiki/EUR-pallet
- [EJECTABLE] https://en.wikipedia.org/wiki/Ejection_seat
- [COLIS] https://aide.laposte.fr/professionnel/contenu/quel-est-le-poids-maximum-accepte-pour-un-colis ;
  https://www.post.ch/en/sending-parcels/international-consignments/postpac-international ;
  https://dhl.de/dam/jcr:9086a4c0-0db0-4a09-a759-bf6c5b2caa8e/dhl-europaket-factsheet-012025.pdf
- [CARTON] https://www.fefco.org/node/1588 et https://www.DHL.de/dam/jcr:14618b6c-a17f-44fc-8d46-c3a311c82bd9/fact-sheet-external-packaging.pdf
- [CODE] https://www.post.ch/en/about-us/profile/the-history-of-swiss-post/1964-introduction-of-postcodes et
  https://en.wikipedia.org/wiki/List_of_postal_codes
- [TRI] https://en.wikipedia.org/wiki/Delivery_Bar_Code_Sorter
- [BARRE] https://en.wikipedia.org/wiki/Barcode
- [RIP] https://www.rfc-editor.org/rfc/rfc2453
- [GROUPAGE] https://en.wikipedia.org/wiki/Less-than-truckload_shipping
- [INVENTAIRE] https://ideas.repec.org/a/inm/ormnsc/v54y2008i4p627-641.html (DeHoratius et Raman, 2008)
- [CMR] https://jus.uio.no/english/services/library/treaties/07/7-02/cmr-consolidated.html (articles 5 et 6)
- [COMMANDE] https://en.wikipedia.org/wiki/Reorder_point
- [KANBAN] https://dx.doi.org/10.1007/978-3-030-30000-5_2 et https://en.wikipedia.org/wiki/Kanban
- [MRP] https://mghnasiri.github.io/MathematicalModeling/applications/mrp.html
- [FUT] https://en.wikipedia.org/wiki/Drum_(container)
- [LAVERIE] https://en.wikipedia.org/wiki/Coal_preparation_plant
- [EURO] https://en.wikipedia.org/wiki/1_euro_coin
- [PIGEON] https://en.wikipedia.org/wiki/Homing_pigeon
- [DRONE] https://spectrum.ieee.org/zipline-drone-delivery et https://www.flyingmag.com/zipline-drone-delivery-just-got-a-massive-upgrade/
- [LPD] https://en.wikipedia.org/wiki/LPD433
- [PENDULE] https://en.wikipedia.org/wiki/Seconds_pendulum
- [POMPE] https://zoellerpumps.com/2024/10/01/optimum-sump-pump-run-time/ (fabricant)
- [VEILLE] https://en.wikipedia.org/wiki/Dead_man%27s_switch
- [VOLETS] https://cdn.jsdelivr.net/gh/scottbez1/splitflap@master/README.md et https://github.com/ToonVanEyck/OpenFlap (modèles d'amateurs)
- [LETTRE] https://www.signs.com/blog/?p=16381 (règle du métier, pas une norme)
- [COURBE] https://en.wikipedia.org/wiki/Minimum_railway_curve_radius
- [PENTE] https://en.wikipedia.org/wiki/List_of_steepest_gradients_on_adhesion_railways
- [ROULE] https://en.wikipedia.org/wiki/Rolling_resistance
- [FREIN] https://en.wikipedia.org/wiki/Railway_brake (essais de Newark, 1875)
- [AIGUILLE] https://www.railways.africa/wp-content/uploads/2020/06/SIEMENS-Switchguard_S700K.pdf et
  https://assets.new.siemens.com/siemens/assets/api/uuid:1e6e9276-dc87-40c4-a3ff-0c346aa57c9b/switchguard-els-710-en.pdf (fabricant)
- [VERROU] https://en.wikipedia.org/wiki/Railroad_switch
- [BLOC] https://fr.wikipedia.org/wiki/Block_automatique_lumineux
- [CIRCUIT] https://en.wikipedia.org/wiki/Track_circuit
- [ETCS] https://en.wikipedia.org/wiki/European_Train_Control_System
- [INTERVALLE] https://www.alstom.com/press-releases-news/2006/8/ALSTOM-equips-the-first-swiss-line-with-the-ERTMS-solution-20060802 (fabricant) et
  https://en.wikipedia.org/wiki/Mattstetten%E2%80%93Rothrist_new_line
- [AMBULANT] https://en.wikipedia.org/wiki/Travelling_post_office
- [PORTES] https://eur-lex.europa.eu/eli/reg/2014/1302/2025-04-27/eng/pdf (point 4.2.5.5.7 ; titre lu au sommaire, pas le texte)
- [POSTE] https://en.wikipedia.org/wiki/Signalling_control
- [PASSAGE] https://highways.dot.gov/safety/hsip/xings/highway-rail-crossing-handbook-third-edition/chapter-2-engineered-treatments-1 (49 CFR 234.225)
- [CATENAIRE] https://en.wikipedia.org/wiki/Overhead_line
- [SUPPORT] https://www.cheminots.net/topic/27455-questions-technique-concernant-l%C3%A9lectrification-des-voies (forum) et
  https://www.railwaygazette.com/infrastructure/2023/05/03/sncf-seeks-third-catenary-renewal-train/ (63 m au plus)
- [ZIGZAG] https://uic.org/events/IMG/pdf/panneaux_d_origine_expo_gv_rennes.pdf (panneaux d'exposition)
- [CHUTES] https://archdesk.com/glossary/wastage (glossaire de métier)
- [LECON]
  https://www.cambridge.org/core/books/cambridge-handbook-of-multimedia-learning/principles-for-managing-essential-processing-in-multimedia-learning-segmenting-pretraining-and-modality-principles/4110A2275F6DCD02DAB1F8B37BA7E5CE
- [ROULEMENT] https://www.nsk.com/tools-resources/abc-bearings/dynamic-load-ratings-and-fatigue-life/ (fabricant)

## 3. Mods écartés

Entre parenthèses : téléchargements. La plupart n'ont été lus que par leur page.

| mod (ou groupe de mods) | pourquoi |
|---|---|
| Ender Transmission (993 k), Create Teleporters (194 k), Ender Link, Ender Gateway, Mechanical Teleporter, Kinetic Waypoints, Warptech | objets, gens ou puissance téléportés |
| Immediate Departure, Trackbound, Beyond the Belt (son port entre dimensions) | voyage instantané entre gares, retour forcé au train, colis entre mondes |
| Ender Mail (38 k), Sculk Transporting (37 k), Wormhole (168 k) | même défaut, hors suite |
| Create Utilities (2,37 M), Stressbound, Wireless Stress | rotation, objets et liquides envoyés sans arbre ni tuyau |
| Power Loader (2,93 M) et autres chargeurs de zones | rouage du jeu, pas du monde |
| Applied Energistics (6,7 M), Refined Storage (3,4 M), Simple Storage Network (530 k), RFTools Storage (103 k) | objets changés en données, sortis d'un coup n'importe où |
| Modular Routers (322 k), XNet (343 k), Integrated Dynamics (141 k) | un câble ou un boîtier déplace les objets sans rien qui pousse |
| Pipez (656 k), Simple Copper Pipes (1,9 M), Thermal Dynamics (833 k), Classic Pipes (227 k), BuildCraft (196 k), Neatworks | objets solides dans des tuyaux, sans air ni pente (A1 et A9 les remplacent) |
| Super Factory Manager (409 k), Create: Logic | un programme déplace les objets à distance : y revenir après RC38, avec de vraies machines au bout |
| Create Stock Bridge (152 k) | pont vers Applied Energistics |
| Smart Crafter (74 k) | fabrique par recettes, sans gestes ni pièces |
| Audaki Cart Engine (340 k), FastSchematicCannon (839 k), Unlimited Logistics (31 k), Bigger Vaults | plus vite ou plus gros, sans loi |
| Threaded Trains (1,0 M), Optimized Trains, Advanced Optimization | vitesse de calcul du jeu, pas un mécanisme |
| Buzzy Bees, Create Build Gun, canon à plans | construisent à la place du joueur (E2) |
| Accelerate | sustentation annoncée sans aimants ni courant à construire |
| Hypertubes (1,4 M), Rail Grinding (128 k) | des gens dans un tube étroit ou debout sur un rail, sans risque |
| Coasters Simulated (590 k), Coasters, Coasters Engineered | manèges : à revoir si un parc se fait un jour |
| Station Decoration (766 k), Station Decor (64 k), Tradeworks (77 k), Smoke & Buffers, Modern Train Parts (148 k) | décors : bonnes formes pour la **bibliothèque de schémas** |
| Infinite Railways, Railways Untold (60 k) | voies semées par le générateur : la Terre a déjà les vraies |
| Numismatics Utils (159 k), Simple Coins, CoinCraft, Blockchain | compte lu à distance, ou monnaie frappée par tout le monde |
| Trading Floor (1,9 M) | un habitant traité comme une machine à échanger ; garder le métier, pas l'automate |
| Create Security (58 k) | portillon à carte : même chose qu'une serrure (RC29) |
| Train Announcer | un bloc pour rire, dit sa page |

## 4. Idées rares à ne pas perdre

Celles qui sont déjà au chapitre 2 ne sont pas redites ici.

**Programmer avec des objets**
- **Odds 'N Ends** : métier Jacquard et orgue de Barbarie : un programme **percé dans du carton**. Il remplace à lui seul la « boîte séquencée » de
  Create.
- **Odds 'N Ends** encore : le **tour à copier**, qui suit un gabarit. C'est exactement notre règle 2 : une première pièce à la main, puis la machine
  la copie.
- **Computer Ages** : l'histoire du calcul, des cartes perforées à l'ordinateur, comme suite de machines à construire.
- **Diagram** : un éditeur d'organigrammes dans le jeu, pour dessiner son usine avant de la bâtir.

**Tenir un magasin**
- **Numismatics** : la procuration : un sous-compte à plafond, avec sa liste de noms.
- **Commerce** : vente en gros aux villages ; chaque village n'achète que certaines choses, avec un plafond par jour ou par semaine.
- **Hammer & Bid** : la vente aux enchères, en direct.
- **Kontor** : une entreprise avec ses employés, ses prix et un marché qui monte et descend.
- **Item Sink** : vendre ses surplus au lieu de les jeter.
- **Vault Statistics** : une jauge de remplissage sur le coffre, du vert au rouge. Chez nous : un simple regard vitré sur le silo.

**Transporter**
- **Aeronautics Delivery Quests** : des contrats de transport de vraies caisses lourdes, d'un village à l'autre.
- **Delivery Required** : le même contrat, avec un **délai**, une zone de livraison et un prix.
- **Living Logistics** : des bêtes en cage de voyage ; chez nous, le **wagon à bestiaux**, avec eau et paille.
- **Automated Logistics** : apprendre un trajet à un engin en le conduisant une fois.
- **Repackaged** : un colis d'énergie mal ouvert blesse ; une vraie batterie en court-circuit brûle (RN49, RN52).

**Faire rouler**
- **Railways Navigator** : un quai de secours prévu d'avance, et un écart minimal entre deux trains d'une même ligne.
- **Maintenance Control** : une gare fermée pour travaux, et les trains qui la sautent.
- **Routes** : écrire un trajet une seule fois, et le donner à tous les horaires qui l'empruntent.
- **Managed Railways** (sans code public) : un horaire par ligne et non par train, un plan de secours, des rames que l'on coupe et que l'on joint en
  route.
- **Immersive Signals** : trois régimes : en ligne, en manœuvre, en attelage ; la manœuvre se fait à vue et lentement.
- **Loconautics** : le feu couvert, à 5 %, qui garde la pression la nuit ; la priorité à droite en manœuvre.
- **Blocks & Bogies** : les bielles d'une locomotive calculées par leur vraie géométrie, et non dessinées à la main.
- **Steam 'n' Rails** : la draisine à bras, qui donne faim ; un point de passage sans arrêt ; un nombre de trains limité par gare.
- **Train Lights** : feux blancs devant, rouges derrière, qui s'échangent quand le train repart dans l'autre sens.
- **Horns n' Whistles** : un avertisseur par engin, de la sonnette de vélo à la corne de brume.

**Prévenir**
- **Alerted** : trois sons d'alarme différents et un feu tournant ; une sonnerie au bout d'un fil fait pareil (RN51).
- **Dangerous Shafts** : un arbre nu qui tourne blesse, un **carter** protège. À reprendre : nos arbres tournent déjà pour de vrai.
- **Schematicannon Substitutes** : accepter une matière à la place d'une autre dans un plan ; chez nous, seulement si la masse et la résistance
  suivent.

## 5. Ce que je n'ai pas pu lire ou vérifier

- **Pas de code public** (seulement la page Modrinth) : Modern Train Parts, Create Logistics (Item Silo), Railways Untold, Train Additions, More
  Conveyor, Train Announcer, Air Ducts, Proximity, Infinite Railways, Frogport Reworked, Railways Additions, Trackbound, Networking, Weighted Items,
  Massbound, Dual Gauge, Managed Railways, Living Logistics, Dismantle, Realistic Railways, Delivery Quests, Delivery Required.
- **Lus en réglages seulement** : Factory Logistics, FluidLogistics, Repackaged, FastSchematicCannon, Ropeways, Hypertubes, Wear & Tear, Rail
  Grinding, Villager Labor, Buzzy Bees, Schematic Compute. Leurs nombres sont des réglages : je n'ai pas vérifié ce que la machine en fait.
- **Lus en structure seulement** : Tradeworks, Stock Bridge, Create Security, Trains on Trains, Escalated, Connected, IDLX, Beamline, Maintenance
  Control.
- **Lu en partie** : Dispatcher (son mode d'emploi et ses calculs de conflits) ; les leçons Ponder de Create, comptées mais pas lues une à une.
- **Non ouverts dans Create** : le détail des leviers analogiques, des contacts, des cloches et des rails de contrôle ; l'interface de stockage
  portable.
- **Mods nommés sans dépôt lu** : tous ceux qui sont cités hors du tableau du chapitre 1. Ce que j'en dis vient de leur page ou de leur ligne de
  recensement.
- **Valeurs non trouvées dans une bonne source** : accélération confortable d'un ascenseur, temps de bascule d'une palette d'affichage, portée
  officielle entre poteaux de caténaire, ouverture de la lame du moteur d'aiguille S 700 K, tension d'un tube nixie, marge d'un horaire en pour cent,
  durée pour vider un camion ou un wagon.
- **Valeurs tirées d'une source faible** : hauteur du fil de contact (forum de cheminots), hauteur des lettres (règle d'atelier), volets (modèles
  d'amateurs), chutes de chantier (glossaire d'un éditeur), frottement de 0,5 d'une glissière (choisi par moi).
- **Valeurs lues dans un résumé de recherche, pas dans la page** : drone de livraison, 65 % de stocks faux, 20 s du passage à niveau, 2 min entre deux
  trains, durée des roulements.
- **Calculs faits ici** (écarts, masses, puissances) : ce sont des ordres de grandeur, à refaire par le noyau.
- **Côté jeu** : je n'ai pas lu `docs/plan-realisme-astral/08-savoir-et-progression.md` en entier, et seulement les noms de fonctions dans le code.
  « Manque » veut dire : non trouvé par ces recherches.
- Rien n'a été compilé ni lancé. CurseForge n'a pas été utilisé. Je n'ai vu aucun texte étrange adressé à un agent dans les dépôts lus.

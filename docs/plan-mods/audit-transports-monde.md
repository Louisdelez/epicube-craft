# Audit des mods de transport et de monde physique, hors Create

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Étude du 1er janvier 2027. Mods lus dans leur code quand il est public ; les nombres portent leur fichier et leur ligne.
Chemins courts : `IR/` = `sources/immersiverailroading/src/main/java/cam72cam/immersiverailroading/` ;
`MTS/` = `sources/minecrafttransportsimulator/mccore/src/main/java/minecrafttransportsimulator/` ;
`TSC/` = `sources/transport-simulation-core/src/main/java/org/mtr/core/` (le moteur de MTR) ;
`RC/` = `sources/railcraft/src/main/java/mods/railcraft/`. Les autres chemins partent de `sources/`.
« Chez nous » renvoie au dépôt du jeu, lu sans rien toucher. Les masses et cotes des « À construire » sont mes calculs (chêne 750, sapin 450,
acier 7 850, fonte 7 200, brique 1 800 kg/m³) ou des ordres de grandeur : à revoir sur les plans. « Calcul » : fait par moi.

## 1. Mods lus

Téléchargements : Modrinth, puis CurseForge quand il y est (k = mille, M = million). « Réglages » : j'ai lu la configuration et les constantes,
pas tout le reste. « En partie » : quelques classes entières. « Survolé » : la liste des classes et quelques fichiers. Un tiret : absent de ce
site, ou non trouvé. 83 mods : 57 lus dans le code, 1 en partie, 17 par leurs réglages, 8 survolés.

| mod | dépôt, version | licence | téléchargements | ce qu'il apporte | code lu |
|---|---|---|---|---|---|
| Immersive Railroading | TeamOpenIndustry/ImmersiveRailroading 1.11.0 | LGPL-2.1 | 174 k ; 4,8 M | adhérence, freins, vapeur, voie | oui |
| Minecraft Transit Railway | jonafanho/Minecraft-Transit-Railway 4.0.5 | MIT | 2,3 M ; 2,3 M | lignes, câbles, ascenseurs | oui |
| Railcraft Reborn | railcraft-reborn/railcraft 1.4.16 | propre | 178 k ; 23 M | cantons, chaudière, voies | oui |
| Little Logistics | MuradAkh/LittleLogistics 1.21.1.0 | LGPL-3 | 42 k ; 19,7 M | barges, quais, aiguilles | oui |
| Traincraft | Traincraft-5-Contributions 1.7.10 | non vue | – ; 1,4 M | vieilles machines | survolé |
| Steve's Carts 2 | modmuss50/SC2 3.0.0 | MIT | – ; 7,3 M | wagonnet à outils | en partie |
| Immersive Vehicles (MTS) | DonBruce64/MinecraftTransportSimulator | réservée | 990 k | moteur, aile, hélice, pneu | oui |
| Kuruma | jdmmc/kuruma 2.4.1 | GPL-3 | 8 k ; 14 k | pneu, boîte, suspension | oui |
| Ultimate Car | henkelmax/ultimate-car-mod 1.0.52 | réservée | 476 k ; 18,8 M | départ à froid, gazole végétal | oui |
| MrCrayfish's Vehicle | version non officielle 0.45.3 | GPL-3 | 44 k ; 14,1 M | remorques, roues | oui |
| Automobility | FoundationGames/Automobility 0.5.0.h | MIT | 5,9 M ; 16,9 M | outils attelés, poseuse de route | oui |
| Bikes are Pain | kadmuffin/bikesarepain-mod 0.1.0 | MIT | 3 k ; 3 k | vélo, effort | oui |
| Nifty Carts | jmb05/nifty-carts 21.1.1 | MIT | 5,1 M | charrettes, charrue, semoir | oui |
| Astikor Carts Redux | jusipat/astikor-carts-redux 1.2.4 | MIT | 3,3 M ; 26,7 M | même famille | réglages |
| Carry On | Tschipp/CarryOn 2.13.1 | LGPL-3 | 29,9 M | porter à bras | oui |
| Wheelbarrow | asasinmode/wheelbarrow 1.0.2 | MIT | 34 k | brouette | oui |
| Horseman | mortuusars/Horseman 1.5.15 | MIT | 2,2 M | attache, cor | réglages |
| Horse Improvements | version 2.0.1 | non vue | – | élan, virage | réglages |
| The Roads More Travelled | milkucha/trmt 0.6 | CC-BY-NC | 287 k ; 905 k | sentiers usés | oui |
| Safepaths | ahm3tak1f616/Safepaths 3.0.0 | GPL-3 | 6 k | sentiers | oui |
| Realistic Terrain Movement | Chunchunmaru3D/realistic-terrain-movement 1.1.1 | MIT | 5 k ; 7 k | allure selon le sol | réglages |
| RoadWeaver | shiroha-233/RoadWeaver 2.3.4 | MIT | 752 k ; 985 k | tracé de routes, ponts | oui |
| Zipline | Tomate0613/zipline 1.2.1 | MIT | 798 k | tyrolienne | oui |
| ParCool | alRex-U/ParCool 4.0.2 | LGPL-3 | 3,6 M ; 3,6 M | grimper, gants sur câble | oui |
| GrappleMod Restitched | CloudG360/grapplemod-restitched | GPL-3 | 456 k | grappin, corde | oui |
| Better Climbing | artemisSystem/better-climbing | CC0 | 3,7 M | échelles | oui |
| Moving Elevators | SuperMartijn642/MovingElevators 1.4.14 | réservée | 2,3 M ; 14,2 M | cabine | oui |
| Ropeways | LIUKRAST/Ropeways 1.1.0 | MIT | 167 | télésiège, canon à neige | oui |
| Small Ships | version 2.0.0 alpha | réservée | 5,9 M ; 56,7 M | navires, roulis | oui |
| AlekiShips | gitlab alekiponi1/alekiships 1.0.13 | MIT | 792 k | écoute, bôme, chantier | oui |
| Valkyrien Sails | Verquinox/valkyrien-sails 0.3.2 | LGPL-3 | 263 k ; 800 k | voile, quille | oui |
| Eureka, Valkyrien Skies 2 | ValkyrienSkies/Eureka | Apache-2.0 | 3 M et 6,4 M | navires de blocs, masses | réglages |
| Davinci's Vessels | elytra/Davincis-Vessels | Apache-2.0 | – ; 8,1 M | densité par matière | réglages |
| Movecraft (serveur) | APDevTeam/Movecraft | GPL-3 | – | navires de blocs, coulée | réglages |
| Realistic Rowing | moehreag/realistic-rowing 1.2.2 | LGPL-3 | 52 k ; 57 k | une rame par côté | oui |
| Immersive Aircraft | Luke100000/ImmersiveAircraft | GPL-3 | 16,2 M ; 69 M | avions, dirigeables | oui |
| Man of Many Planes | Luke100000/Man-of-Many-Planes | CC-BY-NC-SA | 5 M ; 14 M | avions | oui |
| Simple Planes | przemykomo/simple-planes 5.3.9 | LGPL-3 | 293 k ; 15,4 M | portance plafonnée | réglages |
| Hang Glider | Fuzss/hangglider 21.1.0 | MIT | 1,4 M ; 10,8 M | planer, rafales | oui |
| MC-Gliders, Paraglider | VentureCraftMods/MC-Gliders ; Tictim/Paraglider | GPL-3 | 1,7 M et 3,1 M | planer | réglages |
| Skydiving | tgskiv/skydiving-mod-fabric | MIT | 856 | **vent de pente**, manche à air | oui |
| Breezy | Coda1552/Breezy 1.0.8 | LGPL-3 | 133 k ; 1,9 M | vent par couche, ballon | oui |
| Create: Parachute | version 1.1.5 | MIT | 33 k | parachute | oui |
| Aerodynamics4MC | MozillaFiredoge/Aerodynamics4MC-Core 1.1.0 | MIT | 9 k ; 11 k | **vent régional**, air des pièces | oui |
| Weather2 | Corosauce/weather2 2.8.3 | réservée | 2 M ; 18,7 M | orages, tornades | oui |
| Enhanced Weather, Homeostatic Seasons | TalonFloof/EnhancedWeather ; wendall911/HomeostaticSeasons | MIT | 60 k et 46 k | ciel | survolé |
| Project Atmosphere | xGabou/Project-Atmosphere 0.9.3.1 | réservée | 29 k | critères de tornade | réglages |
| Serene Seasons | Glitchfiend/SereneSeasons | réservée | 8,4 M ; 130 M | saisons | oui |
| Ecliptic Seasons | TeamTeaMC/Ecliptic-Seasons 0.15.6 | réservée | 442 k ; 2,2 M | 24 termes solaires | oui |
| TerraFirmaCraft | TerraFirmaCraft/TerraFirmaCraft | EUPL-1.2 | 791 k | éboulement, climat | oui |
| MineCollapse | gitlab zerodind/minecollapse 2.0.1 | EUPL-1.2 | 3 k ; 7 k | éboulement seul | oui |
| EnviroMine | Funwayguy/EnviroMine 1.7.10 | non vue | – ; 629 k | gaz, fissures, séisme | oui |
| Realistic Block Physics | xBigEllx/realistic-block-physics-mirror 1.0.0 | réservée | 97 k ; 542 k | charge par bloc | oui |
| Simple Block Physics | FerrinEmber/SimpleBlockPhysics-1.20.1 1.0 | MIT | 17 k ; 40 k | portée par bloc | oui |
| Dynamic Trees | DynamicTreesTeam/DynamicTrees 1.7.2 | MIT | 14,4 M | branches, sol épuisé | oui |
| TreeChop | hammertater/treechop 0.19.3a | MIT | 5,8 M | entaille visible | oui |
| Panda's Falling Trees | ThePandaOliver/Pandas-Falling-Trees 1.0 | GPL-3 | 4,1 M ; 21,9 M | chute en corps solide | oui |
| Enhanced Falling Trees | addavriance/EnhancedFallingTrees | MIT | 131 k ; 830 k | bascule | oui |
| FallingTree | RakambdaOrg/FallingTree | LGPL-3 | 13,9 M | coupe d'un coup | réglages |
| Realistic Fire Spread | MoriyaShiine/realistic-fire-spread 1.21.4-r1 | réservée | 215 k ; 988 k | corps qui allume | oui |
| Firestarter, Desolation | Kadulous0/firestarter ; raltsmc/desolation | CC0 ; MIT | 11 k et 724 k | feu, forêt brûlée | oui |
| Totally Lit | realguyman/totally_lit 1.2.2 | LGPL-3 | 599 k ; 611 k | torche qui s'use | réglages |
| Flowing Fluids | Traben-0/flowing_fluids 2.0.3 | LGPL-3 | 267 k ; 565 k | eau finie | oui |
| Water Physics Overhaul | version 0.1.1 | GPL-3 | 43 k ; 448 k | tuyaux sous pression | survolé |
| Dynamic Waters | AdamNewGames/dynamicwaters-public | MPL-2 | 64 k | courant, glaçons, débâcle | oui |
| Streams | delvr/Farseek-Mods 0.4.9 | MIT | 2 k ; 17,8 M | rivières en pente | survolé |
| Flash Flood | Bandit-bytes/flash_flood 3.0.0 | réservée | 42 k | crue | réglages |
| Puddles & Floods | PigCart/puddles-floods | MIT | 215 k ; 1 M | mares | réglages |
| Water Erosion | 13rac1/Minecraft-Water-Erosion 1.1.7 | GPL-3 | – ; 580 k | eau qui creuse | oui |
| Snow! Real Magic | Snownee/SnowRealMagic 26.1.7 | MIT | 8,7 M ; 93,6 M | neige qui couvre tout | réglages |
| Immersive Weathering | AstralOrdana/Immersive-Weathering-Fabric 2.0.5 | LGPL-3 | 3 M ; 37,6 M | rouille, mousse, glace | oui |
| Thin Air | Fuzss/thinair | MIT | 248 k ; 247 k | torche qui avertit | oui |
| Sound Physics Remastered | henkelmax/sound-physics-remastered 1.5.5 | GPL-3 | 60,5 M ; 224 M | écho, murs | oui |
| Resounding | thedocruby/resounding 1.0.0 | LGPL-3 | 14 k ; 14 k | écho fin | oui |
| AmbientSounds | CreativeMD/AmbientSounds 6.4.1 | LGPL-3 | 43,4 M | sons du lieu | survolé |
| Distant Thunders | kiber-pacan/distant-thunders 1.1.0 | MIT | 67 k ; 103 k | tonnerre en retard | oui |
| True Darkness | grondag/darkness | LGPL-3 | 866 k ; 11,9 M | nuit noire | oui |
| Caelum | Nuparu00/Caelum 2.0.0 | MIT | 321 k ; 3,1 M | astres, éclipses | survolé |
| Spyglass Astronomy | Nettakrim/Spyglass-Astronomy 1.1.0 | LGPL-3 | 2,8 M | constellations à soi | survolé |

## 2. Mécanismes

### A. Le rail

<a id="a1"></a>

#### A1. L'adhérence : tirer autant que le poids le permet

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38).
- Mods : Immersive Railroading (IR), Create Train Physics ; les autres n'en ont pas.
- Le mod : effort maximal = poids × 9,8 × 0,7 (acier sur acier) × 0,5 (« rail sale ») × 4 / facteur d'adhérence (`IR/entity/Locomotive.java:436-443`,
  `:650`, `IR/library/PhysicalMaterials.java:20`). Pluie × 0,6, neige × 0,4 (`:655-658`). Une machine à vapeur perd encore : × 300/(300 + vitesse en
  km/h), et un coup de bielle fait varier l'effort de 35 à 100 % à chaque tour (`IR/entity/LocomotiveSteam.java:136-153`).
- Réalité : effort ≤ µ × poids **sur les roues motrices**. µ de 0,35 à 0,5 d'ordinaire, 0,05 au pire
  ([Adhesion railway](https://en.wikipedia.org/wiki/Adhesion_railway)). Il baisse avec la vitesse ; un pneu sur la route fait 0,55 à 0,62
  ([EPFL, traction](https://documents.epfl.ch/groups/t/tr/traction/www/documents/ResuTE31e.pdf)). Big Boy : 245 t sur les roues motrices, 602 kN, soit
  0,25 ([Big Boy](https://en.wikipedia.org/wiki/Union_Pacific_Big_Boy)).
- Écart : IR prend tout le poids (345,6 t) : 345 600 × 9,8 × 0,35 = 1 185 kN, le double de la vraie machine.
- Verdict : **refaire selon la loi**, roue par roue : notre noyau a déjà le contact de Coulomb et la prise par matière.
- Chez nous : en partie. `science/src/engin/sol.rs` (`prise`) : métal sur métal 0,22 au sec, 0,13 mouillé ; c'est bas pour un rail propre (0,35).
  Aucun rail dans le noyau. Lot RN55.
- À construire : rien de plus que la locomotive ; il faut surtout que la machine soit **lourde** (un lest de fonte).

<a id="a2"></a>

#### A2. Le patinage

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38).
- Mods : IR ; Immersive Vehicles pour les pneus (voir B3).
- Le mod : si l'effort demandé dépasse la limite, l'effort tombe au frottement glissant (0,42 / 0,7 = 60 %) et la roue tourne plus vite que le train
  d'un cinquième de l'excès (`IR/entity/Locomotive.java:445-457`, `:459-490`). Un antipatinage réduit à 95 % de la limite
  (`IR/entity/LocomotiveDiesel.java`, `getAppliedTractiveEffort`).
- Réalité : le sable sec jeté devant la roue rend l'adhérence ; le mécanicien ferme le régulateur, puis reprend.
- Écart : petit ; le mod n'a ni sablière, ni feuilles mortes.
- Verdict : **reprendre** l'idée (deux prises : collée, glissée) ; l'étendre aux roues du noyau, dont le pneu n'a pas encore de glissement.
- Chez nous : manque (dit dans `docs/plan-science/07-vehicules.md`). Lot RN55.
- À construire : une **sablière** : boîte de tôle de 20 L (32 kg de sable sec), un clapet, un tube de cuivre de 20 mm devant la roue.

<a id="a3"></a>

#### A3. Rampe, roulement, démarrage, courbe

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37), [MO38](05-rails-et-trains.md#mo38).
- Mods : IR (tout sauf la courbe) ; Create Train Physics (masse et rampe).
- Le mod : rampe = masse × 9,8 × sin(pente) ; roulement = 0,002 × poids ; collé à l'arrêt = 0,001 × poids
  (`IR/entity/physics/SimulationState.java:441-472`, `rolling_stock/default/base.caml:61`). Pas de résistance de l'air ni de courbe.
- Réalité : roulement 0,0010 à 0,0024 ([Rolling resistance](https://en.wikipedia.org/wiki/Rolling_resistance)) : le mod est juste. Rampe : 10 N par
  tonne et par ‰. Courbe (Suisse, Allemagne) : 650/(R − 55) N par kN ([Curve resistance](https://en.wikipedia.org/wiki/Curve_resistance_(railroad))) :
  à R = 300 m, 2,7 ‰, plus que le roulement. Air : en C v², doublé en tunnel à deux voies, triplé en tunnel à une voie (EPFL). Masse tournante : + 2 à
  4 % pour un wagon, + 15 à 30 % pour une locomotive (EPFL).
- Écart : au démarrage, le mod prend 0,001 ; le commentaire de son propre code cite 15 livres par tonne courte, soit 0,0075 : 7,5 fois trop facile.
- Verdict : **refaire selon la loi** ; quatre petites formules, une par wagon et par pas.
- Chez nous : rien pour les trains (`server/src/trains.rs`, `avance` : vitesse fixée par l'horaire) ; `wagons.rs` (`roll_of`) : vitesse fixe.
- À construire : des rails laminés et des courbes larges. Une rampe de 25 ‰ demande déjà 245 N par tonne, soit douze fois le roulement.

<a id="a4"></a>

#### A4. Les freins à air et la conduite générale

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38).
- Mods : IR.
- Le mod : la pression de tous les wagons rejoint celle demandée, d'un pas de 0,1 / (nombre de wagons) par tic, partout à la fois
  (`IR/entity/physics/Consist.java`, `iterate`). Force = 0,25 (sabot de fonte) × poids chargé ; au-delà de l'adhérence, la roue se bloque
  (`SimulationState.java:444-466`). Frein direct à part pour la locomotive. Homme mort : sans mécanicien, freins serrés (`Locomotive.java:372-385`).
- Réalité : conduite à 5 bar ; on freine en **perdant** la pression, donc un attelage cassé arrête tout le train. L'onde file à 280-310 m/s. Cylindre
  plein en 3 à 5 s (voyageurs), 18 à 30 s (marchandises) ; desserrage 15 à 20 s et 45 à 60 s
  ([décision 2006/861/CE](https://legislation.gov.uk/eudn/2006/861/annex/annex/I/2006-07-28)).
- Écart : dix wagons serrent en 5 s dans le mod, comme un train de voyageurs ; mais tous ensemble, donc sans choc dans les attelages. Roue bloquée :
  il manque × 9,8 dans le code, et le train bloqué glisse dix fois trop loin.
- Verdict : **refaire selon la loi** : notre noyau sait déjà l'air comprimé, les clapets et les pistons ; le frein doit naître des pièces.
- Chez nous : manque. Lot RN55 (attelage entre engins) ; `science/src/fluides.rs` pour l'air.
- À construire : compresseur (piston de fonte 15 cm), réservoir de tôle de 150 L à 8 bar, robinet du mécanicien, tuyau de 25 mm, boyau de caoutchouc
  entre wagons ; par wagon un distributeur, un réservoir de 75 L, un cylindre de 30 cm et huit sabots de fonte de 10 kg.

<a id="a5"></a>

#### A5. Les attelages et leur jeu

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38).
- Mods : IR (jeu, poussée, traction, choc) ; Railcraft et More Minecarts (deux wagonnets liés par un ressort).
- Le mod : chaque wagon est un point qui avance sur la voie ; le lien pousse au jeu nul, tire au jeu ouvert ; 40 sous-pas par tic ; choc avec un
  rebond de 0,25 (`IR/entity/physics/Consist.java`, `processCollisions`, `Linkage`). Railcraft : ressort 0,7, amorti 0,4, rompu à 8 m
  (`RC/world/entity/vehicle/RollingStockImpl.java:38-44`).
- Réalité : un tendeur à vis européen casse à 850 kN au moins ; en service, la SNCF compte 360 kN, les CFF 650 kN ; renforcé 1 350 kN ; automatique
  1 500 kN (EPFL).
- Écart : aucun mod n'a de rupture. Une rame de 2 000 t sur 25 ‰ tire 490 kN : le crochet est bien la vraie limite d'un long train.
- Verdict : **refaire selon la loi** ; le calcul en ligne d'IR (1 D, 800 pas par seconde) est un bon modèle de coût pour les longues rames.
- Chez nous : manque entre engins ; `server/src/croisees.rs` (`tirer_les_wagons`) suit à distance fixe de 1,5 bloc. Lot RN55.
- À construire : crochet forgé (acier, 30 kg), tendeur à vis à deux mailles de 50 mm (25 kg), deux tampons à ressort de 105 kg par bout.

<a id="a6"></a>

#### A6. Le boudin, le déraillement

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37), [RN55](../plan-realisme-astral/04-machines.md).
- Mods : aucun ne le calcule. Railcraft : une voie « abandonnée » fait dérailler au hasard (1 chance sur 500 par tic au-dessus de 7 m/s) et une voie à
  grande vitesse fait **exploser** le wagonnet hors d'une ligne droite (`RC/.../SpeedController.java`, `HighSpeedTrackUtil.java`).
- Réalité : le boudin monte sur le rail si la force de côté L dépasse V × (tan δ − µ) / (1 + µ tan δ)
  ([Nadal](https://en.wikipedia.org/wiki/Nadal_formula)). Avec δ = 70° et µ = 0,5 : L/V = 0,95 ; la règle prudente est 0,5. Renversement : à 30 m/s
  sur voie de 1,5 m, rayon mini 360 m ([Adhesion railway](https://en.wikipedia.org/wiki/Adhesion_railway)).
- Verdict : **refaire selon la loi** ; c'est la valeur « source à trouver » du lot RN55.
- Chez nous : manque ; `server/src/rails.rs` (`off_rail`, `cart_step`) : le wagonnet ne quitte la voie qu'au bout.
- À construire : des roues à **boudin** de 28 mm, bandage conique au 1/20, calées sur un essieu d'acier de 16 cm (essieu monté : 1 000 à 1 300 kg).

<a id="a7"></a>

#### A7. La voie : écartement, traverses, ballast, raccordement, dévers

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37).
- Mods : IR (le plus complet), MTR, Create (autre note).
- Le mod : cinq écartements (2,14 ; 1,435 ; 0,914 ; 0,632 ; 0,2 m, `rolling_stock/gauges.json`) ; droites, courbes, pentes, aiguilles, croisements,
  plaques tournantes (0,4° par tic) et chariots ; raccordement en **parabole cubique** et dévers (`IR/track/BuilderCubicParabola.java`,
  `RollAndOffsetInfo.java`) ; cahots aux joints (`IR/model/part/SwaySimulator.java`) ; la neige couvre la voie et le chasse-neige la pousse
  (`IR/tile/TileRailBase.java:255`, `:416-447`).
- Réalité : 1 640 traverses de béton par km, tous les 61 cm ; 2 000 en bois, tous les 48-50 cm
  ([Railroad tie](https://en.wikipedia.org/wiki/Railroad_tie)) ; une traverse de bois ancienne : 2,59 × 0,25 × 0,13 m (84 L, environ 60 kg en chêne).
- Écart : IR paie deux rails par mètre et quatre fois moins de matière (`Config.java`, `RailCostMultiplier` 0,25).
- Verdict : **reprendre** la géométrie (droite, raccordement, courbe en dévers) ; **refaire** la matière, au kilo.
- Chez nous : la vraie voie existe déjà pour les lignes de la Terre (`shared/src/planete/rails_pose.rs`) ; les rails du joueur sont ceux de Minecraft
  (`server/src/rails.rs`, `fix_rail`). Lot RN55, et la fiche 10 de la Terre.
- À construire : rail de 50 kg/m en barres de 6 m (300 kg : quatre hommes ou un palan), éclisses, tirefonds, traverses de chêne, 30 cm de pierre
  cassée (environ 2 t par mètre) ; aiguille à deux lames de 5 m ; plaque tournante de 15 m poussée à bras.

<a id="a8"></a>

#### A8. La machine à vapeur sur roues

- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38), [RN47](../plan-realisme-astral/04-machines.md),
  [RN55](../plan-realisme-astral/04-machines.md).
- Mods : IR ; Railcraft (chaudière) ; Traincraft ; Little Logistics (four à charbon).
- Le mod : charbon à 30 000 kJ/kg ; l'eau chauffe, perd (T/10)²/50 kW par m² ; soupape à la pression du timbre ; explosion à 110 % du timbre, ou si
  l'eau manque et que l'on dépasse 150 °C (`IR/entity/LocomotiveSteam.java:255-420`). Tout va 72 fois trop vite (`locoHeatTimeScale`), l'eau part dix
  fois trop vite (`locoWaterUsage`). Effort = (régulateur × marche)³ × effort de démarrage. Railcraft : explose si l'on verse de l'eau dans une
  chaudière vide à plus de 300 °C ; 160 volumes de vapeur par volume d'eau (`RC/world/level/material/steam/SteamConstants.java`).
- Réalité : Big Boy brûle jusqu'à 10 t de charbon et boit 45 m³ d'eau par heure pour 4,7 à 5,2 MW au crochet, grille de 14 m², 21 bar. Soit environ
  6 % de rendement (calcul) ; on cite 7 à 8 % au mieux ([Engine efficiency](https://en.wikipedia.org/wiki/Engine_efficiency)).
- Écart : 1 L d'eau fait environ 1 700 L de vapeur ([Steam](https://en.wikipedia.org/wiki/Steam)), pas 160 ; la mise en pression du mod va 72 fois
  trop vite.
- Verdict : **refaire selon la loi** ; le ciel de foyer découvert (eau trop basse) est le vrai danger, à garder.
- Chez nous : en partie : la machine à vapeur fixe tourne (72 à 81 tr/min à 3 bar, `docs/plan-science/02-fluides.md`). Lots RN47 et RN55.
- À construire (petite machine d'usine, 5 t) : chaudière tubulaire de tôle de 10 mm (1,2 m × 2,5 m, 1,5 t vide), foyer de cuivre ou d'acier, 40 tubes
  de 45 mm, deux cylindres de fonte 20 × 30 cm, bielles d'acier, soute de 300 kg de charbon, caisse à eau de 800 L.

<a id="a9"></a>

#### A9. Diesel-électrique et unités multiples

- **Dans notre plan** : [MO45](06-grande-industrie.md#mo45), [MO38](05-rails-et-trains.md#mo38).
- Mods : IR.
- Le mod : puissance × 0,82 / vitesse ; huit crans ; le moteur ne tire qu'au-dessus de 75 °C, chauffe trop à 150 °C et s'arrête ; plusieurs machines
  obéissent à une seule cabine (`IR/entity/LocomotiveDiesel.java`, `getAppliedTractiveEffort`, `onTick` ; `Locomotive.java`, `copySettings`).
- Réalité : un bon diesel rend jusqu'à 45 % ([Engine efficiency](https://en.wikipedia.org/wiki/Engine_efficiency)) ; les 82 % que le mod laisse à la
  chaîne électrique sont plausibles (non sourcé). La Re 460 suisse fait 6 100 kW pour 84 t
  ([Re 460](https://en.wikipedia.org/wiki/SBB-CFF-FFS_Re_460)).
- Verdict : **refaire selon la loi** : effort × vitesse ≤ puissance sort tout seul du moteur et de la génératrice du noyau.
- Chez nous : génératrice et moteur électrique existent ; il manque le moteur à explosion (RN57) et la caténaire.
- À construire : d'abord un **tracteur électrique à batterie** pour mine ou usine (2 t, moteur de 5 kW, rail de 20 kg/m).

<a id="a10"></a>

#### A10. Crémaillère

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37), [MO03](01-mecanique.md#mo03).
- Mods : IR : voie à crémaillère, l'effort ne dépend plus du poids (`Locomotive.java:419-427`, freins × 10).
- Réalité : le Pilatus monte 48 % au plus, 35 % en moyenne, à 10 km/h ([Pilatus](https://en.wikipedia.org/wiki/Pilatus_Railway)) ; le pignon engrène,
  l'adhérence ne compte plus.
- Verdict : **reprendre** ; le noyau sait les engrenages, il lui faut le rail denté. Chez nous : manque ; la Suisse en a besoin.
- À construire : lame d'acier à dents (système Riggenbach : échelons soudés entre deux profils, 45 kg/m) et un pignon de 70 cm.

<a id="a11"></a>

#### A11. Signaux, cantons, circulation

- **Dans notre plan** : [MO39](05-rails-et-trains.md#mo39).
- Mods : Railcraft (signaux de canton, jetons, distants), MTR, Little Logistics (réservation d'aiguille), nombreux paquets de décors.
- Le mod : un canton est vert s'il est vide (`RC/world/signal/SimpleTokenRing.java`, `aspect`) ; MTR réserve la voie devant le train sur sa distance
  d'arrêt + 8 m (`TSC/data/Vehicle.java`, `simulateMoving` ; `TransportMode.java`) ; Little Logistics réserve l'aiguille du passage de la locomotive à
  celui du dernier wagon (`littlelogistics/.../navigation/AutomaticRailReservations.java`).
- Réalité : block : un seul train par canton ; enclenchement : l'aiguille ne bouge plus dès que le signal est ouvert.
- Verdict : **refaire avec de vraies pièces** : circuit de voie = courant dans les deux rails, que l'essieu court-circuite et qui fait tomber un
  relais.
- Chez nous : tout existe au noyau (courant, relais, lampes) ; il manque le rail conducteur et l'essieu qui ferme le circuit. Lot RN55, puis S5.
- À construire : deux éclisses isolées, une pile, un relais, un signal à palette (mât de bois de 6 m, aile de tôle, lanterne, contrepoids).

<a id="a12"></a>

#### A12. Ligne, horaires, voyageurs, portes

- **Dans notre plan** : [MO40](05-rails-et-trains.md#mo40).
- Mods : MTR.
- Le mod : accélération 4 m/s² par défaut, de 0,4 à 20 m/s² (`TSC/data/Siding.java:73-75`) ; arrêt calculé, portes 1 s puis 3,2 s
  (`Vehicle.java:59-60`) ; un train en retard raccourcit son arrêt et roule plus vite (`startUp`, `simulateStopped`) ; une ligne bloquée 5 min
  n'envoie plus de trains (`:64`) ; des voyageurs vont de chez eux à un lieu, calculent leur trajet, refont leur plan après 2 min de retard
  (`TSC/data/Passenger.java`). Portes palières : des blocs à deux états (`minecraft-transit-railway/.../BlockPSDDoor.java`).
- Réalité : une rame de Londres fait 1,3 m/s², freine à 1,14 m/s², 1,4 m/s² d'urgence
  ([2009 Stock](https://en.wikipedia.org/wiki/London_Underground_2009_Stock)) ; au-delà, un passager debout tombe.
- Écart : trois fois trop vif.
- Verdict : **reprendre** la tenue de l'horaire et les voyageurs ; **refaire** l'accélération.
- Chez nous : mieux sur un point : 72 900 km de vraies lignes, 11 510 gares (`server/src/trains.rs`, `horaire_de`, `prochains_trains`) ; mais la place
  du train vient de l'heure, sans traction ni frein. À faire : profil accélération 1 m/s², marche, freinage 0,9 m/s².
- À construire : rien ; c'est une règle de conduite, à écrire aussi pour le train du joueur (régulateur automatique).

<a id="a13"></a>

#### A13. Rails et wagonnets « plus rapides », voies qui lancent, qui chargent

- **Dans notre plan** : [MO37](05-rails-et-trains.md#mo37).
- Mods : Audaki Cart Engine, Useful Railroads, Thermal Locomotion, More Minecarts, Extra Rails, Railcraft (kits de voie), Splinecart.
- Le mod : un nombre change la vitesse : Railcraft 8 m/s (fer), 8,8 (renforcé), 2,4 (bois et feuillard), 20 (grande vitesse).
- Verdict : **écarter** les vitesses par type de rail. Le vrai frein d'un wagonnet est la pente, la masse, les coussinets et la voie.
- Chez nous : même défaut, une vitesse fixe (`server/src/wagons.rs`, `roll_of`). Lot RN55.
- À garder : la voie de bois et **feuillard de fer** (Railcraft) : c'est la vraie première voie des mines, peu de fer et peu de vitesse.
- À construire : longrines de chêne 10 × 12 cm, feuillard de 50 × 10 mm (4 kg/m), berline de bois de 500 L sur quatre roues de fonte de 30 cm.

<a id="a14"></a>

#### A14. Le train de chantier : creuser, ponter, poser la voie

- **Dans notre plan** : [MO35](04-lever-creuser-batir.md#mo35), [MO37](05-rails-et-trains.md#mo37), [RM41](../plan-realisme-astral/07-monde.md),
  [RM38](../plan-realisme-astral/07-monde.md).
- Mods : Railcraft (foreuse, wagons qui posent, remplacent, creusent sous la voie), Steve's Carts 2 (wagonnet à outils) ; Create (autre note).
- Le mod : la foreuse de Railcraft ouvre une galerie de 3 × 3 m, comble les trous et pose le rail : 148 tics par mètre de pierre, soit 7,4 s
  (`RC/world/entity/vehicle/TunnelBore.java:70-80`, `:768-788`). Steve's Carts : un rail en 12 tics, un bloc de pont en 22, une torche dès que la
  lumière tombe à 8 (`sc2/src_old/src/main/java/vswe/stevescarts/modules/workers/ModuleRailer.java`, `ModuleBridge.java`, `ModuleTorch.java:34`).
- Réalité : au Summit Tunnel, à la main et à la poudre noire, trois équipes par jour gagnaient 0,30 m par front, 0,46 m à la nitroglycérine ; record
  de pose de voie : 16,1 km en un jour, en 1869 ([transcontinental](https://en.wikipedia.org/wiki/First_transcontinental_railroad)). Un tunnelier
  d'aujourd'hui : 700 m par semaine au mieux dans la roche ([TBM](https://en.wikipedia.org/wiki/Tunnel_boring_machine)), soit 14 min par mètre.
- Écart : plus de cent fois trop vite ; et 24 t de roche par mètre disparaissent.
- Verdict : **reprendre** l'ordre des gestes (creuser, combler, poser, éclairer) ; **refaire** les durées ; les déblais repartent en berline.
- Chez nous : manque ; le percement à la main et les tas existent (`shared/src/portage.rs`). Lots RM41 (forer), RM38 (toit) et RN55.
- À construire : **fleuret** d'acier (1,2 m, 2 kg) et **masse** (4 kg), **wagonnet à rails** : plateau bas de chêne et potence à palan pour une barre
  de 300 kg, **gabarit d'écartement** (fer plat, 4 kg), **anspect** (levier de 1,5 m, 8 kg), **pelle à ballast**, puis **draisine à bras** à quatre
  hommes (250 kg, 4 m/s).

### B. Route et véhicules

Chemins courts : `KU/` = `sources/kuruma/core/src/main/java/com/jdmmc/kurumamod/` ;
`UC/` = `sources/ultimate-car-mod/src/main/java/de/maxhenkel/car/` ;
`MRC/` = `sources/mrcrayfish-vehicle-unofficial/src/main/java/com/mrcrayfish/vehicle/`.

<a id="b1"></a>

#### B1. Un moteur à explosion qui vit : démarrer, chauffer, s'user, caler

- **Dans notre plan** : [MO45](06-grande-industrie.md#mo45), [RN57](../plan-realisme-astral/04-machines.md).
- Mods : Immersive Vehicles (MTS), Ultimate Car, Kuruma.
- Le mod : MTS a un ralenti, un seuil de calage, un régime sûr et un régime maximal ; on lance à la manivelle, au démarreur, à la magnéto ou avec des
  câbles pris sur un autre véhicule. Il chauffe trop vers 116-121 °C et casse à 132 °C ; il se noie si la prise d'air est sous l'eau ; il s'use de
  0,001 h par tic et perd sa force : puissance / (1 + heures / 1 500) (`MTS/entities/instances/PartEngine.java`). Ultimate Car : 5 à 14 tics pour
  démarrer, 40 de plus sous 0 °C ; la batterie perd 2 par tic, 4 au froid (`UC/entity/car/base/EntityCarBatteryBase.java:153-191`). Kuruma cale sous
  60 % du ralenti (`KU/physics/CarSpec.java`).
- Réalité : une voiture à essence rend 20 à 40 % de l'énergie, un gros diesel 45 %
  ([Engine efficiency](https://en.wikipedia.org/wiki/Engine_efficiency)).
- Écart : 0,001 h par tic, c'est 72 fois le temps réel : un moteur est usé en 7 h de jeu. Ultimate Car accélère à 16 m/s² (0,04 bloc/tic²), cinq fois
  une vraie voiture.
- Verdict : **refaire selon la loi** : la chaleur, l'huile et l'usure doivent sortir des pièces. **Reprendre** la manivelle et le départ à froid.
- Chez nous : manque ; c'est le lot RN57. Le noyau a déjà le cylindre, le piston, la chaleur et le volant (machine à vapeur).
- À construire : d'abord un **moteur fixe à un cylindre**, 2 kW à 500 tr/min (calcul : alésage 10 cm, course 12 cm, 0,94 L, 5 bar moyens) : cylindre
  et culasse de fonte (35 kg), piston de fonte, bielle et vilebrequin d'acier (12 kg), deux volants de fonte de 60 cm (45 kg chacun), soupapes, came,
  carburateur de laiton, magnéto et bougie, caisse à eau de 40 L. Environ 200 kg ; il boit 0,8 kg d'essence par heure.

<a id="b2"></a>

#### B2. Embrayage, boîte, différentiel

- **Dans notre plan** : [MO05](01-mecanique.md#mo05), [MO06](01-mecanique.md#mo06).
- Mods : Kuruma (complet), MTS (rapports, passage automatique à 90 % du régime sûr), les autres n'en ont pas.
- Le mod : Kuruma : embrayage pris en 0,30 s, passage en 0,35 s, six rapports de 3,626 à 0,767, rendement 0,9, différentiel libre ou à glissement
  limité, moteur de 275 N·m à 4 800 tr/min, inertie 0,15 kg·m² (`KU/physics/CarSpec.java`, vers 1395-1500).
- Réalité : couple à la roue = couple × rapport × rendement ; l'effort ne sert que jusqu'à µ × poids (voir B3).
- Verdict : **reprendre** le découpage ; **refaire** avec de vraies dents et de vrais disques.
- Chez nous : engrenages, chaînes et courroies existent ; manquent l'embrayage, la boîte et le différentiel (dit dans
  `docs/plan-science/07-vehicules.md`). Lots RN41 et RN57.
- À construire : **embrayage à cône** (fonte garnie de cuir, 30 cm, ressort d'acier) ; **boîte à trois vitesses** à trains baladeurs : arbres d'acier
  de 30 mm, pignons au module 4, carter de fonte, huile (35 kg) ; **différentiel** à quatre satellites (20 kg).

<a id="b3"></a>

#### B3. Le pneu : il glisse un peu avant de lâcher

- **Dans notre plan** : [MO56](07-vehicules.md#mo56).
- Mods : Kuruma (le meilleur lu), MTS, MrCrayfish (trois sols), Automobility.
- Le mod : Kuruma : cercle de frottement (freiner et tourner partagent la même prise), raideur 12 par radian en travers et 18 en long, prise qui
  baisse quand la roue est trop chargée (0,15), − 10 % une fois en glissade. Sols : prise, roulement, effet du mouillé
  (`KU/surface/RoadSurface.java`) : route 1 / ×1 / 0,70 ; gravier 0,65 / ×3 / 0,85 ; terre 0,75 / ×4 / 0,55 ; sable 0,55 / ×10 / 1,10 ; neige
  0,45 / ×6 ; glace 0,15 / ×0,5. Route mouillée : 0,78 sous 30 km/h, 0,55 au-dessus de 175 km/h. MTS : un pneu crevé garde un dixième de sa prise ;
  une longue glissade peut le crever (`MTS/.../PartGroundDevice.java`).
- Réalité : roulement d'un pneu sur béton 0,010 à 0,015, sur sable 0,30 ([Rolling resistance](https://en.wikipedia.org/wiki/Rolling_resistance)).
  Aquaplanage vers 98 km/h à 2,4 bar : v (mph) = 10,35 √p (psi) ([Hydroplaning](https://en.wikipedia.org/wiki/Hydroplaning)).
- Écart : faible ; son auteur note lui-même qu'une roue bloquée garde 75 à 85 % de la prise, et non 90 %.
- Verdict : **refaire selon la loi**, avec sa courbe : la prise monte avec le glissement, passe un maximum, puis baisse.
- Chez nous : en partie : `science/src/engin/sol.rs` (`prise`) a huit sols et trois bandages (gomme, fer, bois), secs ou mouillés ; il manque la
  courbe de glissement, la charge et la vitesse sur l'eau.
- À construire : roue à rayons de bois cerclée de fer ; **bandage plein** de caoutchouc ; puis **pneu** : carcasse de toile, gomme au soufre (8 kg),
  chambre à air (1 kg), valve de laiton, jante de tôle (7 kg) ; **chaînes à neige** d'acier de 8 mm (4 kg la paire).

<a id="b4"></a>

#### B4. Suspension, direction, freins

- **Dans notre plan** : [MO56](07-vehicules.md#mo56).
- Mods : Kuruma (ressorts, amorti 0,45, barres antiroulis, essieu rigide, épure d'Ackermann, antiblocage), MTS, Trackwork (autre note).
- Réalité : arrêt en v² / (2 µ g) : à 50 km/h, 14 m sur route sèche (µ 0,7), 82 m sur la glace (µ 0,12).
- Verdict : **reprendre** les organes ; les forces viennent du noyau.
- Chez nous : l'arrêt est juste (5,6 m à 36 km/h sur gomme, `docs/plan-science/07-vehicules.md`) ; pas de suspension ; deux véhicules ne se heurtent
  pas encore.
- À construire : **ressort à lames** : cinq lames d'acier à ressort de 60 × 6 mm, 1 m au plus (11 kg) ; **essieu brisé** à pivots et barre ; **frein à
  tambour** de fonte de 25 cm (8 kg) à sabots garnis ; commande par câble, puis maître-cylindre et tube de cuivre de 5 mm.

<a id="b5"></a>

#### B5. Carburants et huile végétale

- **Dans notre plan** : [MO50](06-grande-industrie.md#mo50), [MO44](06-grande-industrie.md#mo44), [MO18](02-travailler-la-matiere.md#mo18).
- Mods : Ultimate Car ; MTS (table de carburants, la lave comprise).
- Le mod : huile de colza au moulin ; 50 de méthanol + 50 d'huile = 100 de mélange en 200 tics, puis 100 de gazole végétal **et** 10 de glycérine en
  800 tics ; pompe à 5 mB par tic (`UC/config/ServerConfig.java:161-192` et les machines).
- Réalité : 100 kg d'huile + 10 kg d'alcool donnent 100 kg de gazole végétal + 10 kg de glycérine
  ([AFDC](https://afdc.energy.gov/fuels/biodiesel-production)), avec un peu de soude.
- Écart : huit fois trop de méthanol, et 10 % de matière créée de rien.
- Verdict : **refaire selon la loi** (la masse se conserve) ; **écarter** la lave et les carburants sans chimie.
- Chez nous : manque ; l'huile n'est qu'un aliment (`science/src/matieres.rs`). Le carburant de RN57 attend le plan de la science.
- À construire : **presse à huile** à vis (bâti de chêne, vis de fer, panier percé, 90 kg) ; cuve de tôle de 100 L à agitateur et bain d'eau à 60 °C ;
  décanteur de verre ; bidon de tôle de 20 L (2,5 kg vide).

<a id="b6"></a>

#### B6. Remorques, outils attelés, engins de chantier

- **Dans notre plan** : [MO57](07-vehicules.md#mo57), [MO80](09-cuisine-et-vivant.md#mo80), [MO30](04-lever-creuser-batir.md#mo30).
- Mods : MrCrayfish (benne, citerne, semoir, épandeur, cric, flexible), Automobility (charrue, moissonneuse, faucheuse, pelle arrière, **poseuse de
  route**), MTS (attelages, grappins), Ultimate Car (enrobé en pente, traceur de lignes).
- Le mod : l'outil agit sur sa largeur pour le même effort : il ne freine rien.
- Réalité : un bœuf de 500 kg tire une charrue de 18 kg avec environ 540 N ([FAO](https://www.fao.org/4/w0613t/w0613T0g.htm)).
- Verdict : **reprendre** la liste d'outils ; **refaire** l'effort : la terre résiste, la machine doit peser et adhérer.
- Chez nous : manque. Lot RV45 (labour et charroi), RN44 (lever) ; la barre d'attelage vient avec le tendeur d'A5.
- À construire : crochet et anneau d'acier de 40 mm (6 kg), remorque à deux roues basculante (120 kg, 1 t de charge), **rouleau** de fonte de
  60 cm × 1 m pour tasser une route (390 kg vide, 620 kg plein d'eau), cric à vis (12 kg).

<a id="b7"></a>

#### B7. Le vélo

- **Dans notre plan** : [MO57](07-vehicules.md#mo57).
- Mods : Bikes are Pain (`sources/bikesarepain-mod/`) : un vélo à pédales, et un vrai vélo d'appartement branché par port série peut le mouvoir
  (`client/serial/SerialReader.java`) ; il compte l'effort dépensé selon la vitesse (`client/ClientConfig.java:121-126`).
- Réalité : puissance = (roulement × poids + ½ ρ S Cx v²) × v ; pour 90 kg : 93 W à 21 km/h, 300 W à 34 km/h (calcul, roulement 0,005).
- Verdict : **reprendre** : c'est le véhicule le plus léger et le plus efficace, et nos jambes de 300 W y suffisent.
- Chez nous : la voiture à pédales existe (791 kg, 2,4 m/s) ; un vélo de 15 kg irait quatre fois plus vite, mais il doit tenir debout.
- À construire : cadre de tube d'acier de 28 mm (6 kg), deux roues de 70 cm à rayons, pédalier et chaîne, selle de cuir, frein à patins ; plus simple
  et stable : le **tricycle** (25 kg) avec une caisse à l'avant.

<a id="b8"></a>

#### B8. Ce que les autres mods de voitures n'apportent pas

- **Dans notre plan** : [MO57](07-vehicules.md#mo57).
- MrCrayfish : moteurs en fer, or, diamant, netherite (× 1 à × 1,4, `MRC/entity/EngineTier.java`) ; Automobility : la dérive donne un coup
  d'accélérateur (0,23 à 0,38) : **écarter**. À garder : trois qualités de roue selon le sol (`MRC/entity/WheelType.java` : route 0,9 / terre
  0,8 / neige 0,5 ; roue de neige 0,75 / 0,85 / 0,95), vraies chez nous par la matière et les crampons ; le klaxon qui fait fuir les bêtes à 15 m.

### C. Câbles, cordes, ascenseurs

<a id="c1"></a>

#### C1. Le câble porteur et sa flèche

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [RN44](../plan-realisme-astral/04-machines.md).
- Mods : MTR, Ropeways (Create) ; Fairy Lights dessine la chaînette pour décorer.
- Le mod : MTR : flèche = L² / 4 / 1 000, 8 m au plus (`TSC/data/RailMath.java:64-65`, `:525-536`) : 2,5 m pour 100 m. Ropeways : câble droit, portée
  de 300 m, cabines qui se balancent jusqu'à 25°, galets, deux moteurs qui se bloquent s'ils diffèrent de plus de 1 %.
- Réalité : tension horizontale T = w L² / (8 f) ([Catenary](https://en.wikipedia.org/wiki/Catenary), forme aplatie). Câble d'acier de 30 mm et sièges
  chargés : 200 N/m ; portée 96 m, flèche 3 m : 77 kN. Moitié moins de flèche, deux fois plus de tension.
- Écart : la règle de MTR revient à tendre le câble au poids de 500 m de lui-même ; c'est raisonnable, mais la charge n'y change rien.
- Verdict : **refaire selon la loi** : la flèche suit la charge, et le câble casse au-delà de sa résistance.
- Chez nous : en partie : `shared/src/cables.rs` (`point`, `pendu`, `longueur`) et `server/src/telesieges.rs` (`tendre`, `verifier_les_cables`) :
  portée 96, 160 au plus ; un câble coupé descend. La tension n'y est pas calculée. Lot RN44.
- À construire : pylône de sapin ou d'acier (6 m, 400 kg), **poulie motrice** de fonte de 3 m (1,2 t), contrepoids de tension (bac de 2 t de pierre),
  galets de fonte de 30 cm garnis de caoutchouc (15 kg), câble d'acier de 30 mm (3,5 kg/m), pinces à ressort.

<a id="c2"></a>

#### C2. Vitesses et débit d'une remontée

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [RN44](../plan-realisme-astral/04-machines.md).
- Le mod : MTR : 30 km/h en ligne, 2 km/h en gare, une cabine toutes les 8 s (`minecraft-transit-railway/.../data/RailType.java`,
  `TSC/data/Depot.java:55`).
- Réalité : pince fixe 2,5 m/s au plus et 1 200 personnes/h ; débrayable environ 5 m/s et 2 400/h ; 5 s au moins entre deux sièges
  ([Chairlift](https://en.wikipedia.org/wiki/Chairlift)).
- Écart : 8,3 m/s est une vitesse de téléphérique, pas de télésiège. Chez nous, 2,6 et 3,2 m/s (`telesieges.rs`) : **juste**.
- Verdict : **reprendre** le ralenti en gare (débrayage) ; c'est la seule pièce qui nous manque.
- À construire : **pince débrayable** : mors et ressort d'acier (15 kg), levier qu'une rampe ouvre en gare, galets qui freinent puis relancent le
  siège.

<a id="c3"></a>

#### C3. La tyrolienne

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [RN44](../plan-realisme-astral/04-machines.md).
- Mods : Zipline, ParCool, GrappleMod, Create (chaînes, autre note).
- Le mod : Zipline tend vers 1,6 bloc/tic (32 m/s), même à plat ou en montée (`zipline/.../item/ZiplineItem.java:106-115`). ParCool descend vraiment :
  gravité × pente, et garde 98 % de sa vitesse par tic ; câble de 192 blocs au plus ; une corde qui tourne brûle les mains sans gants
  (`parcool/.../impl/RideZipline.java:180-200`, `common/zipline/Zipline.java:17`).
- Réalité : v ≤ √(2 g h) : pour 5 m de chute, 9,9 m/s au plus ; on s'arrête au point bas du câble et l'on revient en arrière.
- Écart : Zipline crée de l'énergie (32 m/s demandent 52 m de chute).
- Verdict : **écarter** la règle de Zipline, **refaire selon la loi** ; **reprendre** les gants de cuir de ParCool.
- Chez nous : manque (le câble existe). Lot RN44.
- À construire : câble d'acier de 12 mm (0,55 kg/m), **poulie ouverte** à deux réas de fonte de 6 cm (1,2 kg), sangle de cuir, butée de paille.

<a id="c4"></a>

#### C4. Grappin et corde

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31), [RN44](../plan-realisme-astral/04-machines.md).
- Mods : GrappleMod (Restitched), Create, mods de crochets.
- Le mod : corde de 30 blocs (60 au plus), treuil dans la main jusqu'à 4 blocs/tic, montée à la corde à 0,3 bloc/tic
  (`grapplemod-restitched/.../config/GrappleModCommonConfig.java:172`, `CustomizationProperties.java:45-84`) ; aussi champ de force, fusée, aimant.
- Réalité : monter coûte m g v : 80 kg à 0,3 bloc/tic (6 m/s), c'est 4,7 kW ; avec 300 W de jambes, 0,38 m/s.
- Écart : douze fois trop vite ; et la corde se rallonge toute seule.
- Verdict : **refaire selon la loi** ; **écarter** moteur de main, champ de force, fusée, aimant.
- Chez nous : la corde existe, droite (limite dite dans la fiche 07). Lot RN44 et la corde souple.
- À construire : grappin forgé à quatre pattes (1,8 kg), corde de chanvre de 12 mm (0,11 kg/m), nœuds tous les 40 cm ; **échelle de corde** : deux
  cordes de 16 mm et barreaux de frêne de 35 cm (0,9 kg/m) ; **poulie simple et palan** à quatre brins (effort divisé par 4, moins 20 %).

<a id="c5"></a>

#### C5. Grimper, se retenir, se recevoir

- **Dans notre plan** : [RP39](../plan-realisme-astral/08-savoir-et-progression.md).
- Mods : Better Climbing (montée × 1,25, descente jusqu'à × 1,5), ParCool (s'accrocher au bord, franchir, glisser sur un mât, roulade, fatigue).
- Réalité : 300 W pour 80 kg : 0,38 m/s à l'échelle. Celle de Minecraft, 2,35 m/s ([wiki](https://minecraft.wiki/w/Ladder)), demande 1,8 kW.
- Verdict : **reprendre** les gestes, dans la limite de la puissance du corps ; **écarter** les sauts et les courses au mur.
- Chez nous : règle `vrai_corps` ; il manque se hisser sur un rebord et descendre le long d'un **mât de pompier**. Lot RP39 (poids).
- À construire : **mât de pompier** : tube d'acier de 60 × 3 mm, 5 m (21 kg), ciré ; **échelons** de fer de 20 mm scellés dans un puits.

<a id="c6"></a>

#### C6. L'ascenseur

- **Dans notre plan** : [MO34](04-lever-creuser-batir.md#mo34).
- Mods : MTR, Moving Elevators ; OpenBlocks Elevator (185,9 millions sur CurseForge) et ses copies **téléportent**.
- Le mod : MTR : 10 m/s au plus, 4 m/s² ; portes 1,6 s, ouvertes 2 s ; les appels sont servis dans le sens de la marche (`TSC/data/Lift.java:28-32`,
  `pressButton`). Moving Elevators : 4 m/s, 20 m/s² au démarrage (`ElevatorGroup.java:43`, `:56`). Ni câble ni poids.
- Réalité : contrepoids = cabine + 40 à 50 % de la charge ; tambour : 0,25 m/s et 12 m ; hydraulique 1 m/s ; à réducteur 3 m/s ; sans réducteur
  20 m/s ; le parachute d'Otis date de 1852 ([Elevator](https://en.wikipedia.org/wiki/Elevator)).
- Écart : cabine de 600 kg, 400 kg de gens, 1 m/s : 9,8 kW sans contrepoids, 2,2 kW avec. Les mods n'en parlent pas.
- Verdict : **refaire selon la loi** ; **reprendre** la file d'appels de MTR ; **écarter** la téléportation.
- Chez nous : manque. Lot RN44 (plateforme, treuil).
- À construire : **monte-charge à bras** (tambour de chêne, corde, cliquet) ; puis cabine de chêne de 1,2 × 1,2 × 2,1 m (350 kg), guides en profilé
  d'acier, poulie à gorges de 50 cm (80 kg), quatre câbles de 10 mm, contrepoids en gueuses de fonte, **parachute** à cames tenu par la tension du
  câble, limiteur de vitesse, portes verrouillées, moteur de 3 kW à vis sans fin (elle ne redescend pas seule).

<a id="c7"></a>

#### C7. L'escalier mécanique

- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21).
- Mods : MTR (`BlockEscalatorStep.java` : + 0,1 bloc/tic, soit 2 m/s).
- Réalité : 0,3 à 0,9 m/s, 30° ou 35° ; 2 000 personnes/h à 0,5 m/s ([Escalator](https://en.wikipedia.org/wiki/Escalator)).
- Écart : quatre fois trop vite. Puissance utile pour 5 m de haut et 2 000 personnes/h : 1,9 kW (calcul).
- Verdict : **refaire selon la loi**, plus tard : une chaîne sans fin de marches. Chez nous : manque ; les chaînes existent (RN41).

<a id="c8"></a>

#### C8. Les ponts de corde

- **Dans notre plan** : [MO31](04-lever-creuser-batir.md#mo31).
- Mods : Rope Bridge (CurseForge ; code non trouvé, lu par sa fiche) : on tire une corde d'une rive à l'autre, le tablier se pose seul.
- Réalité : même loi que C1 : 20 m de portée, 1,5 m de flèche, tablier et gens 1 kN/m : 33 kN, répartis sur quatre cordes.
- Verdict : **refaire selon la loi** : c'est un beau chantier à la main. Chez nous : manque (la charge d'un tablier pendu). Lot RN44.
- À construire : quatre câbles de chanvre de 40 mm (1,1 kg/m), planches de chêne de 80 × 20 × 3 cm (3,5 kg), suspentes, ancrages enterrés (rondins de
  2 m sous 1,5 m de terre).

### D. Charroi, bêtes et portage

<a id="d1"></a>

#### D1. La charrette attelée

- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [RV45](../plan-realisme-astral/06-vivant.md).
- Mods : Nifty Carts et Astikor Carts (même famille), Trotting Wagons ; Grim's Transportables sur CurseForge.
- Le mod : la charrette suit la bête à distance fixe, avec 20 cm de jeu ; au-delà d'un mètre, elle se détache ; les roues tournent selon le chemin
  parcouru (`nifty-carts/.../entity/AbstractDrawnEntity.java:146-190`). Chargée ou vide, elle va aussi vite ; seul le chariot couvert ralentit la
  bête, de 20 % (`NiftyCartsConfig.java:72-90`).
- Réalité : effort = (roulement + pente) × poids. Roulement d'une diligence sur route de terre : 0,039 à 0,073
  ([Rolling resistance](https://en.wikipedia.org/wiki/Rolling_resistance)).
- Écart : total. Une tonne sur terre demande 380 à 720 N ; sur une côte de 5 %, 490 N de plus.
- Verdict : **refaire selon la loi** ; **reprendre** le jeu de l'attelage, la roue qui tourne au bon pas, les postillons.
- Chez nous : mieux : `server/src/attelage.rs` (`atteler`, `tick_attelages`, `place_attelages`) et `brancards.rs` ; mais la bête ne sent pas le poids
  (limite dite dans `docs/plan-portage.md`). Lots RN42 et RV45.
- À construire : **charrette à deux roues** : roues de 1,2 m (moyeu d'orme, rais de chêne, jante de frêne, cerclage de fer de 50 × 10 mm : 45 kg
  pièce), essieu d'acier de 40 mm graissé, plateau de chêne, brancards de frêne de 3 m ; 220 kg, 800 kg de charge ; **chariot à quatre roues** à
  avant-train tournant (600 kg, 2 t) ; **traîneau** à patins ferrés (60 kg, 500 kg) pour la neige.

<a id="d2"></a>

#### D2. Ce qu'une bête tire vraiment

- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [RV45](../plan-realisme-astral/06-vivant.md).
- Mods : aucun ne le dit ; chez MTS, un cheval pèse 500 kg, une vache 700 (`MTS/jsondefs/JSONConfigSettings.java:90`, `:110`).
- Réalité : effort tenu toute la journée : bœufs et buffles 10 à 12 % de leur poids ; chevaux, ânes, mulets et chameaux 12 à 14 %
  ([FAO](https://www.fao.org/4/w0613t/w0613T0g.htm)). Un cheval de trait pèse 640 à 910 kg et boit 95 L d'eau par jour
  ([Draft horse](https://en.wikipedia.org/wiki/Draft_horse)).
- Calcul : cheval de 700 kg : 820 à 960 N au pas (1 m/s), donc 0,9 kW. Il tire 1,7 t sur la terre à plat, 0,9 t sur une côte de 5 %, et **45 t sur des
  rails** : voilà pourquoi les premières mines avaient une voie et un cheval.
- Verdict : **refaire selon la loi** ; c'est la valeur « à trouver » du lot RN42.
- Chez nous : en partie : `attelage.rs` (`de_trait`) a une traction par paire, sans newtons ; `mobs/montures.rs` (`walk_speed`, `paniers`).
- À construire : **collier d'épaule** de cuir bourré de paille sur attelles de frêne (9 kg), **joug** de bœufs (hêtre, 1,5 m, 18 kg), traits de
  chanvre ou de chaîne, **palonnier** (frêne, 80 cm), **manège** : flèche de 4 m sur un arbre vertical, roue dentée de bois.

<a id="d3"></a>

#### D3. Labourer, semer, moissonner

- **Dans notre plan** : [RV45](../plan-realisme-astral/06-vivant.md), [MO80](09-cuisine-et-vivant.md#mo80).
- Mods : Nifty / Astikor : charrue à trois socs (± 38°, 1,7 m derrière), semoir à trois rangs, moissonneuse ; Automobility les monte sur une voiture.
- Verdict : **reprendre** la largeur de travail ; **refaire** l'effort (voir B6 : environ 540 N pour une petite charrue).
- Chez nous : manque l'outil attelé ; la vraie terre et les vraies cultures existent. Lot RV45.
- À construire : **araire** (chêne, soc forgé de 2 kg, 15 kg) ; **charrue à versoir** (âge du fer, soc et coutre d'acier, versoir de tôle, 45 kg) ;
  **herse** à dents (chêne et 24 dents de fer, 40 kg) ; **semoir** à trois tubes ; **rouleau** (B6).

<a id="d4"></a>

#### D4. Porter à bras, brouette

- **Dans notre plan** : [RN40](../plan-realisme-astral/04-machines.md).
- Mods : Carry On (29,9 millions), Wheelbarrow, et des dizaines de sacs à dos sans poids.
- Le mod : Carry On : le « poids » d'un coffre est la longueur de ses données / 500, qui donne une lenteur de 1 à 4
  (`carryon/Common/src/main/java/tschipp/carryon/CarryOnCommon.java:216-240`) ; on porte une bête entière.
- Réalité : voir `docs/plan-portage.md` ; coût de la marche chargée : loi de Pandolf (E2).
- Verdict : **écarter** le nombre, **garder** le geste : la chose portée se voit dans les mains.
- Chez nous : **fait** : `shared/src/portage.rs` (`port`, `lourd`, `divise`, `morceau`, `refus`), `server/src/brancards.rs` (`pelleter`).
- À construire : rien de neuf, sauf la **civière** à deux porteurs (deux perches de frêne de 2,2 m, toile) et la **hotte** d'osier (2,5 kg, 40 kg).

<a id="d5"></a>

#### D5. Monter, attacher, appeler un cheval

- **Dans notre plan** : [RV45](../plan-realisme-astral/06-vivant.md).
- Mods : Horseman, Horse Improvements, Horse Buff, Dual Riders.
- Le mod : Horseman : attacher à une clôture avec la longe, nager monté, un cheval dans une barque, un cheval sellé reste à moins de 16 m ; le cor
  l'appelle : il vient au pas à moins de 32 m, au-delà il **se téléporte** (`horseman/.../Config.java`). Horse Improvements : élan progressif (0,05
  par tic), freinage 0,08, il tourne de 5° par tic (`HorseImprovementsConfig.java:17-22`).
- Verdict : **reprendre** l'élan, le virage lent, l'attache ; **écarter** la téléportation : il doit entendre le cor et faire la route.
- Chez nous : `mobs/montures.rs` (`ridden_step`, `steed_step`, `ride_jump`). Manquent l'attache et l'appel. Lot RV45.
- À construire : **barre d'attache** (deux poteaux de chêne, une lisse de 2 m), **abreuvoir** de pierre ou de bois (200 L), **licol** de corde, fer à
  cheval forgé (0,4 kg) et ses huit clous.

### E. Sentiers et routes

<a id="e1"></a>

#### E1. L'herbe qui s'use sous les pas

- **Dans notre plan** : [RM31](../plan-realisme-astral/07-monde.md).
- Mods : The Roads More Travelled (TRMT), Safepaths.
- Le mod : TRMT : de l'herbe à la terre nue, six degrés de 2 à 4 points chacun ; un pas de marcheur vaut 0,5 point, un pas à cheval 1 : 24 à 48
  passages. Les deux cases de côté prennent la moitié : le sentier s'élargit
  (`trmt/src/main/java/milkucha/trmt/mixin/ServerPlayerEntityMixin.java:130-205`). Il se referme d'un degré en 5 jours
  (`trmt/src/main/java/milkucha/trmt/TRMTConfig.java:38-105`). Safepaths : 20 passages en un jour, oubli au bout de 3 jours, + 20 % de vitesse
  (`safepaths/.../config/PathConfig.java`).
- Réalité : 500 passages d'un marcheur ôtent 40 % du couvert d'un gazon alpin, 97 % sous une forêt à fougères
  ([institut Leopold](https://www.umt.edu/media/leopold/pubs/909.pdf)).
- Écart : dix à vingt fois trop vite. Au vrai rythme, 250 allers-retours ouvrent un chemin : quelques semaines de jeu, et l'accélérateur n'y fait
  rien.
- Verdict : **reprendre** le compteur par case et la repousse ; **refaire** les nombres ; le sol tassé doit aussi porter mieux.
- Chez nous : manque. `server/src/croissance.rs` pourrait porter la repousse ; `science/src/engin/sol.rs` a déjà terre et herbe. Aucun lot : **à
  ajouter à RM31**.
- À construire : rien pour le sentier ; une **bêche**, un **râteau** et le rouleau (B6) pour l'ouvrir exprès.

<a id="e2"></a>

#### E2. Marcher coûte selon le sol et la charge

- **Dans notre plan** : [RP39](../plan-realisme-astral/08-savoir-et-progression.md).
- Mods : Realistic Terrain Movement, TRMT, PathSpeed et d'autres « routes rapides ».
- Le mod : pavés et planches + 20 %, gravier − 10 %, sable − 20 %, neige et boue − 35 %, neige poudreuse − 60 % ; des bottes divisent la gêne par deux
  (`realistic-terrain-movement/.../config/RealisticTerrainMovementConfig.java:126-355`).
- Réalité : loi de Pandolf, en watts : 1,5 W + 2 (W + L)(L/W)² + η (W + L)(1,5 V² + 0,35 V G) ; η : route 1 ; chemin 1,1 ; broussailles 1,2 à 1,5 ;
  marais 1,8 ; sable meuble 2,1 ; neige molle 2,5 (15 cm), 3,3 (25 cm), 4,1 (35 cm) ([Pandolf](https://en.wikipedia.org/wiki/Pandolf_equation)).
- Écart : petit ! Homme de 80 kg, 20 kg de sac : 386 W à 1,3 m/s sur route ; pour le même effort, 0,90 m/s sur le sable (− 31 %), 0,82 dans 15 cm de
  neige (− 37 %), 0,64 dans 35 cm (− 51 %).
- Verdict : **refaire selon la loi** : une seule formule remplace toutes les tables, pente et charge comprises.
- Chez nous : en partie (règles `vrai_corps`, `vrai_sac` ; fiche `docs/plan-portage.md`). Lot RP39.
- À construire : **raquettes** (frêne cintré et lacis de cuir, 1,2 kg la paire) et **skis** (frêne de 1,8 m, 4 kg) : ils portent la charge sur plus de
  surface, donc on s'enfonce moins.

<a id="e3"></a>

#### E3. Tracer et bâtir une route

- **Dans notre plan** : [MO87](10-savoir-et-metiers.md#mo87), [MO35](04-lever-creuser-batir.md#mo35).
- Mods : RoadWeaver, RoadArchitect, Countered's Settlement Roads, Via Romana (voyage rapide : écarter), Road Stuff (blocs de route).
- Le mod : RoadWeaver cherche le chemin le moins coûteux (eau, pente, relief), pose des ponts de 100 blocs au plus, une pile tous les 6 blocs, tablier
  à 2 blocs de l'eau (`roadweaver/.../core/constants/RoadConstants.java:55-73`).
- Réalité : la pente commande tout : à 5 %, un cheval ne tire plus que la moitié (D2). Les routes de montagne serpentent pour cela.
- Verdict : **reprendre** la recherche de tracé comme **outil d'arpenteur** : le jeu propose un jalonnement, le joueur bâtit.
- Chez nous : les vraies routes de la Terre ne sont pas dans la liste lue ; outil manquant. Lot RM26 (relevé d'un lieu).
- À construire : **niveau à eau** ou à lunette sur trépied (bois et laiton, 5 kg), mire de 3 m, jalons ; puis fossé, hérisson de pierres, 20 cm de
  cassons, 5 cm de gravier tassé : environ 2,5 t de pierre par mètre sur 4 m de large ; **bac à câble** pour traverser sans pont.

### F. Bateaux

<a id="f1"></a>

#### F1. La voile et le vent

- **Dans notre plan** : [MO59](07-vehicules.md#mo59), [MO61](07-vehicules.md#mo61).
- Mods : Small Ships, AlekiShips (repris par FirmaCiv), Valkyrien Sails, Aerodynamics4MC (barque à voile), Archimedes et Davinci's Vessels.
- Le mod : Small Ships **ignore le vent** : voile au quart, à moitié… = 25 à 100 % de la vitesse (`smallships/.../AbstractSailShip.java:332-383`).
  AlekiShips : la bôme tourne avec le vent, tenue par l'écoute (45° au plus) ; la poussée est nulle à moins de 15°, puis monte par paliers (8, 15, 20,
  23… sur 35), pleine de 75 à 90° ; les trois quarts vont dans l'axe de la quille (`alekiships/.../SloopEntity.java:701-800`,
  `alekiships/.../util/CommonHelper.java:65-87`). Valkyrien Sails : 12 500 N par bloc de voile au vent le plus fort et au meilleur angle ; face au
  vent il en reste un dixième, toujours **vers l'avant** ; la quille retient quatre fois (`valkyrien-sails/.../ship/SailsShipControl.java:247-314`,
  `:393-398`, `valkyrien-sails/.../config/ConfigUtils.java:71-92`).
- Réalité : force = ½ ρ V² S C : 6 m² dans 7 m/s : environ 200 N ; dans 15 m/s, 140 Pa, soit 140 à 200 N par m².
- Écart : 12 500 N par m², c'est un vent de plus de 120 m/s ; et l'on y remonte droit dans le vent. Le vent d'AlekiShips vient de l'heure et de la
  latitude, pas d'une météo.
- Verdict : **refaire selon la loi** : notre noyau calcule déjà l'aile, la coque et la dérive.
- Chez nous : **mieux que tous** : voilier de 840 kg, 6 m², 1,5 m/s dans 7 m/s de vent, et 0,5 m/s en remontant à 50°
  (`docs/plan-science/07-vehicules.md` ; `engin/coque.rs`, `engin/flot.rs`). Manquent l'**écoute** qui se règle, l'**ancre** et l'**amarre**.
- À construire : mât d'épicéa de 7 m (45 kg), bôme, vergue, voile de lin cousue (0,4 kg/m²), écoute et palans, taquets de chêne, safran et barre
  franche, dérive de tôle ou de chêne lestée.

<a id="f2"></a>

#### F2. Un chantier naval par étapes

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Mods : AlekiShips : on pose la charpente bloc à bloc, puis quille (8), pont (20), beaupré (6), mât (12), bôme (8), grand-voile (16), foc (8),
  garde-corps (16), ancre (1), gréement (8) (`alekiships/.../SloopUnderConstructionEntity.java`).
- Verdict : **reprendre** l'idée d'un chantier où le bateau grandit sous les yeux ; c'est déjà notre atelier, mais à terre, sur **ber**.
- Chez nous : le schéma en fantôme existe ; manque le lancement à l'eau. Lot RN40 (radeau), puis RN55 (hélice).
- À construire : **ber** et rouleaux de chêne ; **barque de 4 m** : quille et membrures de chêne, bordé de pin de 2 cm, clous de cuivre, étoupe et
  brai (110 kg) ; **radeau** de dix troncs d'épicéa de 4 m (1,6 t, porte 800 kg).

<a id="f3"></a>

#### F3. La vitesse d'une coque

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Mods : Small Ships (× 1,0 à × 1,35 selon le navire), Eureka (12 m/s avec ses moteurs, `eureka/.../EurekaConfig.kt:85`).
- Réalité : v = 1,25 √L (m/s, L la longueur à la flottaison) : 4 m : 2,5 m/s ; 10 m : 4,0 ; 50 m : 8,8
  ([Hull speed](https://en.wikipedia.org/wiki/Hull_speed)). Au-delà, la vague mange l'effort.
- Verdict : **refaire selon la loi**. Chez nous : fait (`engin/coque.rs`, `michell`, `entraine`).
- À construire : des coques **longues et fines** plutôt que des moteurs plus forts ; une **hélice** de bronze de 40 cm (6 kg), son arbre et son
  presse-étoupe (RN55).

<a id="f4"></a>

#### F4. Flotter, chavirer, couler

- **Dans notre plan** : [MO59](07-vehicules.md#mo59), [MO61](07-vehicules.md#mo61).
- Mods : Eureka et Valkyrien (corps de blocs avec masse, poche d'air), Davinci's Vessels (densité par matière, 1,5 bloc/s), Unseaworthy et DeepSea
  (une barque ordinaire ne tient pas au large), Realistic Terrain Movement (la tempête brise les petits bateaux), Movecraft (serveurs).
- Le mod : Eureka redresse de force le navire (`stabilizationTorqueConstant` 15, `EurekaConfig.kt:151`), et un flotteur vaut 2 000 de poussée.
  Movecraft avance par sauts de 5 blocs ; un navire doit avoir 25 % de planches, un dirigeable 50 % de laine, et tous deux coulent quand il reste
  moins de 60 % de leurs blocs (`movecraft/Movecraft/src/main/resources/types/Ship.craft`, `Airship.craft`).
- Réalité : Archimède ; le navire se redresse tout seul si son métacentre est au-dessus de son centre de gravité : lest en bas, coque large.
- Verdict : **refaire selon la loi** ; **écarter** le redressement magique et le ballon de laine ; **reprendre** la mer trop forte pour une barque.
- Chez nous : flottaison et envahissement : fait (`science/src/engin/coque.rs` : `charges`, `porter` ; `nappe.rs` pour le caisson). Pas de houle en
  mer : **manque**.
- À construire : **lest** de pierres ou de fonte, **pompe de cale** à bras (corps de bois foré de 8 cm, clapets de cuir, 15 kg), **cloisons**.

<a id="f5"></a>

#### F5. Barges, remorqueurs, écluses

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Mods : Little Logistics : remorqueur à vapeur, barges (coffre, citerne, sièges, pêche), route par balises de 96 blocs au plus, quais qui chargent
  seuls.
- Réalité : l'eau porte sans frotter à petite vitesse : un cheval sur la berge tire une péniche ; la traînée croît en v².
- Verdict : **reprendre** les quais, les balises et la barge ; le remorqueur vient de RN55.
- Chez nous : rivières et lacs existent ; manquent canal, **écluse** (possible avec `nappe.rs` : déversoir, vanne) et bac. Lots RM33 et RN55.
- À construire : **porte d'écluse** busquée de chêne (2 vantaux de 2,2 × 3 m, 10 cm : 500 kg chacun), vannelles, **perche** ferrée de 5 m, **péniche**
  de chêne de 12 m (6 t, porte 20 t), **bouée** de tôle, corde de halage de 100 m.

<a id="f6"></a>

#### F6. Casser la glace

- **Dans notre plan** : [MO59](07-vehicules.md#mo59), [RM40](../plan-realisme-astral/07-monde.md).
- Mods : Small Ships (le drakkar la casse au-dessus d'une vitesse), ValkIB, AlekiShips (`IBreakIce`), Dynamic Waters (glaçons qui dérivent, M3).
- Réalité : une étrave inclinée monte sur la glace et la casse par son poids, en flexion (M2 : portance de la glace).
- Verdict : **refaire selon la loi** ; chez nous la glace sur l'eau existe (`air.rs`, `gele_dehors`), sa rupture manque. Lot RM40.
- À construire : étrave doublée de tôle de 6 mm inclinée à 30°, **gaffe** et **scie à glace** (1,5 m, 4 kg).

<a id="f7"></a>

#### F7. Sous l'eau

- **Dans notre plan** : [MO59](07-vehicules.md#mo59), [MO60](07-vehicules.md#mo60).
- Mods : Create: Deep Seas (bêta), Working Submarines : non lus ici ; cloches et casques de plongée : autres notes.
- Réalité : + 1 bar tous les 10 m ; à 30 m, 1 m² de tôle porte 300 kN : d'où les sphères et les cylindres.
- Verdict : **refaire selon la loi** : ballasts (eau qui entre, air qui la chasse), coque en cylindre.
- Chez nous : l'air comprimé et les pompes existent ; manque l'écrasement de la coque par la pression. Aucun lot : **proposer après RN46**.
- À construire : **cloche de plongée** de tôle de 8 mm lestée de fonte (1,2 m × 1,6 m, 1,9 t pour couler : elle déplace 1,8 m³), pompe à air à deux
  cylindres ; plus tard sous-marin à pédales : cylindre de tôle de 10 mm, 1 m × 4 m, ballasts de 300 L.

<a id="f8"></a>

#### F8. Ramer

- **Dans notre plan** : [MO59](07-vehicules.md#mo59).
- Mods : Realistic Rowing : une rame par côté ; Minecraft : même effort pour tous.
- Réalité : un homme tient 75 à 100 W ; une barque chargée (350 kg) avance alors à 1,2-1,5 m/s (ordre de grandeur, à vérifier au noyau).
- Verdict : **refaire selon la loi** : la pelle pousse l'eau en ½ ρ S v². Chez nous : `bateau.rs` est encore celui de Minecraft (`boat_step`).
- À construire : **avirons** de frêne de 2,6 m (3 kg), **dames de nage** de fer, **godille**, **pagaie**.

### G. L'air

<a id="g1"></a>

#### G1. L'aile, le décrochage, les volets

- **Dans notre plan** : [MO63](07-vehicules.md#mo63).
- Mods : Immersive Vehicles (le plus proche), Immersive Aircraft et Man of Many Planes, MrCrayfish, Simple Planes.
- Le mod : MTS : portance ½ ρ v² S Cz, Cz au plus 2 à 15°, décrochage après 18,75° ; traînée avec Cz² / (π × allongement) ; volets : surface + 15 % ;
  air : 1,225 × 2^(−h/500) (`MTS/entities/instances/EntityVehicleF_Physics.java:251`, `:347`, `:386-428`, `:786-800`). Immersive Aircraft : la vitesse
  se tourne vers le nez, la hauteur perdue rend de la vitesse ; masse, vent, poussée par réglages (`AircraftEntity.java`, `data/.../aircraft/*.json`).
  MrCrayfish : portance 0,051 contre pesanteur 0,05 (`PlaneEntity.java:65`, `:123`). Simple Planes : portance plafonnée à 2, décollage dès
  0,3 bloc/tic (6 m/s), 3 au plus (60 m/s), traînée en v et v² (`simple-planes/.../entities/PlaneEntity.java:1362-1371`).
- Réalité : l'air perd la moitié de sa densité vers 6 700 m (calcul, atmosphère standard), pas à 500 m. Finesse d'un petit avion : 10,9 ; planeur 30 à
  60 ([finesse](https://en.wikipedia.org/wiki/Lift-to-drag_ratio)).
- Écart : la densité tombe treize fois trop vite, choix fait pour un monde bas ; un Cz de 2 sans volets est généreux.
- Verdict : rien à prendre ; **notre noyau est devant** (`engin.rs`, `soufflerie` ; planeur de 151 kg, finesse 17).
- Chez nous : manquent les volets qui se lèvent en vol, le train amorti et le moteur léger (RN57).
- À construire : **planeur d'école** : longerons d'épicéa, nervures tous les 30 cm, toile de lin enduite (0,15 kg/m²), câbles d'acier de 3 mm, patin
  de frêne ; puis un treuil au sol (RN44) pour le lancer.

<a id="g2"></a>

#### G2. L'hélice

- **Dans notre plan** : [MO63](07-vehicules.md#mo63).
- Mods : MTS : diamètre et pas en pouces, poussée = (pas × tours − vitesse) × surface × ρ / 25 × 1,5, pas variable
  (`MTS/entities/instances/PartPropeller.java:109-173`, `:224-232`).
- Réalité : à l'arrêt, poussée = (2 ρ S P²)^(1/3) : pour 2,6 m et 3 kW, 490 N au mieux.
- Verdict : rien à prendre ; chez nous l'hélice sort de sa forme (219 N à l'arrêt, rendement 67 %). Lot RN55 (hélice marine).

<a id="g3"></a>

#### G3. Le vent de pente et la brise : monter sans moteur

- **Dans notre plan** : [MO61](07-vehicules.md#mo61).
- Mods : **Skydiving**, **Aerodynamics4MC**, Hang Glider, MC-Gliders (un feu donne + 0,5), Create Aeronautics (autre note).
- Le mod : Skydiving : montée = vent × pente × 0,03, pleine jusqu'à 10 m au-dessus de la crête, nulle à 20 m ; vent × 0,3 sous 5 m, × 0,6 sous 10 m ;
  manche à air et prévision (`skydiving-mod-fabric/src/client/java/com/tgskiv/skydiving/flight/FlightUtils.java:55-175`). Aerodynamics4MC : voir H2.
- Réalité : vitesse verticale = vent × sin(pente) près du sol : 8 m/s sur une pente de 30° : 4 m/s. Un parapente descend de 1 m/s environ : finesse
  9,3 à 11,3, 22 à 55 km/h ; delta 9,5 à 16,5 ([Paragliding](https://en.wikipedia.org/wiki/Paragliding)).
- Écart : dans le mod, 20 m au plus ; en vrai, l'air monte jusqu'à deux fois la hauteur de l'obstacle
  ([Lift](https://en.wikipedia.org/wiki/Lift_(soaring))), deux à trois fois selon un guide de la FAA
  ([guide](https://aviationweather.ws/098_Ridge_or_Hill_Soaring.php)).
- Verdict : **refaire selon la loi** ; c'est le plus beau cadeau à faire au planeur : il ne sait aujourd'hui que descendre.
- Chez nous : manque (`air.rs` donne un vent plat) ; dit dans la fiche 12 (« vents locaux absents »). Aucun lot : **à ajouter à RM33/RM40**.
- À construire : **parapente** : 26 m² de toile serrée (5 kg), 250 m de suspentes, sellette ; **delta** : tubes de bambou ou d'aluminium, 15 m² de
  toile (28 kg) ; **manche à air** de toile sur mât de 6 m.

<a id="g4"></a>

#### G4. Le ballon choisit son vent en changeant de hauteur

- **Dans notre plan** : [MO61](07-vehicules.md#mo61), [MO64](07-vehicules.md#mo64).
- Mods : **Breezy** ; Viescraft, Simple Hot Air Balloons (CurseForge), Create Aeronautics.
- Le mod : Breezy : chaque couche d'altitude a sa direction, qui change un peu chaque jour ; + 6,5 % de vent par couche ; le ballon a un feu et des
  sacs de sable (`breezy/.../BreezyConfig.java`, `HotAirBalloonEntity.java:282-325`).
- Réalité : c'est exactement ainsi qu'on pilote un ballon ; le vent tourne et forcit avec la hauteur (frottement du sol, force de Coriolis).
- Verdict : **refaire selon la loi** : il nous faut un vent qui dépend de la hauteur.
- Chez nous : ballon de 1 076 m³ qui vole (`croisees.rs`, `ballon` ; `engin`) ; vent par couche : manque. ERA5 a ces couches. Lot RM33/RM40.
- À construire : enveloppe de toile enduite (500 m² à 80 g/m² : 40 kg), nacelle d'osier (40 kg), brûleur, **lest** de sable, **guiderope** de 50 m.

<a id="g5"></a>

#### G5. Le parachute

- **Dans notre plan** : [MO67](08-espace.md#mo67).
- Mods : Create: Parachute (traînée en v, non en v²), Skydiving.
- Réalité : v = √(2 P / (Cx ρ S)), Cx ≈ 1,75 pour une coupole
  ([NASA](https://www.grc.nasa.gov/WWW/K-12/VirtualAero/BottleRocket/airplane/rktvrecv.html)) : 90 kg sous 90 m² : 3,0 m/s ; sous 40 m² : 4,5 m/s.
- Écart : une traînée en v ralentit trop peu au moment de l'ouverture : le choc manque.
- Verdict : **refaire selon la loi** : notre soufflerie le fera si la toile se déploie. Chez nous : manque (toile souple : existe).
- À construire : coupole de soie ou de lin serré de 7 m (28 suspentes de 4 mm, harnais de cuir, sac : 9 kg) ; **colis** de 200 kg sous 60 m².

### H. Le temps qu'il fait

<a id="h1"></a>

#### H1. Le vent du lieu : hauteur, pente, côte, abri

- **Dans notre plan** : [MO61](07-vehicules.md#mo61).
- Mods : **Aerodynamics4MC** (perle rare, MIT) ; TFC, Breezy (G4), Weather2 ont un seul vent par lieu.
- Le mod : trois grilles l'une dans l'autre (`A4/` = `aerodynamics4mc-core/src/main/java/com/aerodynamics4mc/runtime/`). Grande : cases de 256 blocs,
  dépressions, pression, soleil qui chauffe le sol de 18 K (`A4/BackgroundMetGrid.java:20-50`, `A4/WorldScaleDriver.java:16-67`). Moyenne : couche du
  sol de 120 m la nuit, 460 m au soleil ; le vent tourne de 30° en montant ; brise de mer 2,4 m/s le jour, 0,9 la nuit ; vent de pente 1,1 ;
  crête + 1,35, et 1,2 m/s vers le haut ; 55 % de moins derrière une butte (`A4/MesoscaleGrid.java:18-48`). Petite : l'air autour du joueur, par
  boîtes de 32 blocs, sur la carte graphique.
- Réalité : sur un sol dégagé, vent = vent à 10 m × (z / 10)^(1/7) ([loi](https://en.wikipedia.org/wiki/Wind_profile_power_law)) : × 0,79 à
  2 m, × 1,39 à 100 m. La brise de mer entre de 10 à 100 km, sur 1 à 2 km de haut ([Sea breeze](https://en.wikipedia.org/wiki/Sea_breeze)).
- Verdict : **refaire selon la loi**, en petite correction posée sur nos vrais vents : hauteur, pente, côte, heure, abri. Le calcul complet de l'air
  autour du joueur est **à écarter** (trop lourd), sauf dans une soufflerie d'atelier.
- Chez nous : vrai vent, mais plat : `shared/src/planete/air.rs` (`normales`), `server/src/tempete.rs` (`souffler`). Aucun lot : **à créer** près de
  RM33. Il servirait au moulin, au planeur (G3), au ballon (G4), au feu (K1), à la neige soufflée (M1).
- À construire : rien ; mais la place d'un moulin, d'un port ou d'une cheminée prendrait enfin un sens.

<a id="h2"></a>

#### H2. L'orage, la grêle, la tornade

- **Dans notre plan** : [RM40](../plan-realisme-astral/07-monde.md).
- Mods : Weather2 (18,7 millions), Enhanced Weather, **Project Atmosphere** ; ProtoManly's Weather (code fermé).
- Le mod : Weather2 : un nuage se charge d'eau sur la mer et les lieux humides, et pleut à 100 ; un nuage chaud contre un froid donne un orage qui
  monte de stade en stade : vent fort 90 %, grêle 80 %, F0 70 %, F1 50 %… F5 10 % (`weather2/.../config/ConfigStorm.java:35-47`) ; il vise le joueur.
  Project Atmosphere pose les **vrais critères** : 6 °C d'écart, 65 % d'humidité, un vent qui change de 5 m/s ou de 45° entre le sol et 1 500 m
  (`project-atmosphere/.../config/AtmoCommonConfig.java:352-397`).
- Réalité : EF0 105-137 km/h, 53 % des tornades ; EF1 33 % ; EF2 8 % ; EF3 2 % ; EF4 0,45 % ; EF5 plus de 322 km/h, 0,05 %
  ([échelle EF](https://en.wikipedia.org/wiki/Enhanced_Fujita_scale)).
- Écart : Weather2 donne 6 % de F3 et plus, contre 2,5 % : deux fois trop. Un deuxième défaut : la tornade cherche le joueur.
- Verdict : **reprendre** les critères de Project Atmosphere ; **écarter** la machine à météo, le déflecteur et la tornade qui vise.
- Chez nous : **fait** : `tempete.rs` (`vents_et_orages`, `grele`, `tornade`), `shared/src/ciel.rs` (`tornades_de_la_terre`), 4 103 vrais cyclones
  (`air.rs`, `cyclone`). Manque la spirale du cyclone. Lot RM40.
- À construire : **abri enterré** : béton armé de 20 cm, 2 × 2 × 2 m (14 t), porte de tôle de 6 mm ; **paratonnerre** : tige de cuivre de 2 m, câble
  de cuivre de 50 mm² (0,45 kg/m), piquet de terre de 2 m.

<a id="h3"></a>

#### H3. Les saisons

- **Dans notre plan** : [RV30](../plan-realisme-astral/06-vivant.md), [RM31](../plan-realisme-astral/07-monde.md).
- Mods : Serene Seasons, Ecliptic Seasons, Homeostatic Seasons, TFC.
- Le mod : Serene : 12 temps de 8 jours, hiver à − 0,8 de température de biome, pas d'orage l'hiver, fonte de 0 à 25 %
  (`sereneseasons/.../config/SeasonsConfig.java:40-129`). Ecliptic : 24 termes solaires, de − 0,45 à + 0,25, jours de 9 h à 15 h
  (`ecliptic-seasons/.../api/constant/solar/SolarTerm.java`).
- Réalité : 15 h de jour au solstice, c'est 41° de latitude (calcul) ; au pôle, 24 h ; à l'équateur, 12 h toute l'année.
- Verdict : rien à prendre ; chez nous, `climat.rs` (`temps_ici`) et `astres.rs` (`saison`) font mieux. Manquent la neige déjà là (RM28) et les
  saisons au loin (RM31).

<a id="h4"></a>

#### H4. Les instruments

- **Dans notre plan** : [MO84](10-savoir-et-metiers.md#mo84), [RP51](../plan-realisme-astral/08-savoir-et-progression.md).
- Mods : Weather2 (anémomètre, girouette, sirène), Project Atmosphere (baromètre, hygromètre), Elton's Wind Meter, Skydiving.
- Verdict : **refaire en vraies pièces**, que le noyau fait marcher : le mercure monte parce que l'air pousse.
- Chez nous : `air.rs` donne pression, humidité, vent ; RP51 prévoit thermomètre et baromètre. À ajouter : vent, humidité, pluie.
- À construire : **baromètre** : tube de verre de 85 cm et 6 mm, cuvette, 0,6 kg de mercure ; **girouette** : flèche de tôle de cuivre de 60 cm sur
  pivot ; **anémomètre** : trois coupelles de 7 cm sur des bras de 12 cm, et un compte-tours ; **pluviomètre** : entonnoir de 400 cm² (1 mm = 40 mL) ;
  **hygromètre** : un cheveu dégraissé de 20 cm, une aiguille ; **manche à air** (G3).

### I. Les arbres

<a id="i1"></a>

#### I1. Un arbre grossit par ses branches

- **Dans notre plan** : [MO89](11-monde-dehors.md#mo89).
- Mods : **Dynamic Trees** (14,4 millions).
- Le mod : rayon² d'une branche = somme des rayons² de ses filles, plus un peu (`dynamictrees/.../block/branch/BasicBranchBlock.java:320-348`) ; la
  dureté suit la section ; l'arbre épuise son sol (`dynamictrees/.../tree/species/Species.java:222-248`) ; une branche coupée pourrit.
- Réalité : règle de Léonard de Vinci : l'exposant mesuré va de 1,8 à 2,3 selon l'espèce ([Eloy](https://arxiv.org/pdf/1105.2591)).
- Écart : nul pour la forme ! Seule la vitesse est fausse : des jours au lieu de décennies.
- Verdict : **reprendre la loi** : elle donne la masse, la charge au vent et la prise au feu de chaque branche.
- Chez nous : l'arbre pousse d'un coup, au bon âge : `croissance.rs` (`pousse_d_arbre`, `advance_tree`, `grandir`). Aucun lot : **à proposer** au plan
  du vivant ; le maillage lisse par morceaux s'y prête.
- À construire : **serpe** (0,6 kg), **scie d'élagage**, **échelle** double de frêne de 4 m (14 kg), **perche à greffer**.

<a id="i2"></a>

#### I2. Abattre : entaille, charnière, chute

- **Dans notre plan** : [MO89](11-monde-dehors.md#mo89), [RP34](../plan-realisme-astral/08-savoir-et-progression.md).
- Mods : TreeChop, Panda's Falling Trees (21,9 millions), Enhanced Falling Trees, FallingTree (13,9 millions), cent coupeurs d'arbres.
- Le mod : TreeChop : chaque coup creuse **à vue** ; le nombre de coups suit le logarithme de la taille. FallingTree : tout part d'un coup, 100 bûches
  au plus (`fallingtree/.../config/real/TreeConfiguration.java:51-55`). Panda's : vrai corps solide, qui pivote sur sa charnière, 84° par seconde au
  plus, puis se libère à 75° (`pandas-falling-trees/common/src/main/kotlin/dev/pandasystems/fallingtrees/entity/TreePhysics.kt`).
- Réalité : entaille de 70° et du quart au tiers du diamètre ; charnière longue de 80 % et épaisse de 10 % du diamètre
  ([OSHA](https://www.osha.gov/etools/logging/manual-operations/felling/cuts/hinge)) : 32 × 4 cm pour un tronc de 40 cm. La cime arrive à √(3 g L) :
  24 m/s pour 20 m ([cours](https://www.boisestate.edu/wp-content/uploads/sites/422/2019/07/IntroPhysics.pdf)) ; chute de 3,4 à 5,3 s (calcul).
- Écart : petit : 84° par seconde, c'est la vraie vitesse finale d'un arbre de 14 m.
- Verdict : **refaire selon la loi** : l'entaille choisit le côté ; penché ou en plein vent, l'arbre se trompe. C'est le plus beau geste à faire.
- Chez nous : en cours : `mobs/gestes.rs` (`renverser`, `abattre`) couche l'arbre loin du bûcheron, sans entaille ni pivot.
- À construire : **passe-partout** à deux (lame de 1,5 m, 3 kg), **coins** de fer (1 kg), **tourne-bille** (frêne et crochet, 3 kg), chaîne de 8 mm
  (1,4 kg/m), **triqueballe** : deux roues de 1,8 m et un timon pour traîner une grume de 1 t (0,9 t pour 20 m × 40 cm, vert), **chevalet**.

### J. Le sol qui bouge

<a id="j1"></a>

#### J1. Le toit de la mine

- **Dans notre plan** : [RM38](../plan-realisme-astral/07-monde.md).
- Mods : **TerraFirmaCraft** (et MineCollapse, la même règle seule), **EnviroMine**.
- Le mod : TFC : 10 % d'éboulement par bloc miné ; 35 % de **fausse alerte**, le bruit seul ; rayon de 3 à 19 ; une poutre protège 4 blocs de chaque
  côté (`terrafirmacraft/src/main/java/net/dries007/tfc/config/ServerConfig.java:638-647`). EnviroMine : portée sans appui : sable 0, moyen 2, pierre
  3 ; la pierre **se fissure** avant de tomber (`enviromine-1.7/.../trackers/properties/StabilityType.java`).
- Réalité : la portée dépend du temps : très bonne roche 15 m pendant 10 ans ; bonne 8 m, 6 mois ; moyenne 5 m, une semaine ; mauvaise 2,5 m, dix
  heures ; très mauvaise 1 m, une demi-heure ([RMR](https://rockmass.net/files/short_on_RMR-system.pdf)). Un étai de chêne de 15 cm et 2 m porte
  environ 500 kN (calcul : flambement 610, écrasement 530), soit 20 m³ de roche.
- Écart : le mod tire au sort ; la roche, elle, compte les mètres et les jours.
- Verdict : **refaire selon la loi**, avec ce tableau : **c'est la source qui manque à RM38**. **Reprendre** le craquement, la fausse alerte, la
  fissure.
- Chez nous : `chute.rs` (`falls`, `start_fall`) : seuls sable et gravier tombent. Lot RM38.
- À construire : **cadre** : deux montants de chêne de 15 cm × 2 m (27 kg pièce), chapeau de 2,4 m, planches ; **étai à vis** d'acier (12 kg) ;
  **boulon** de 1,8 m × 20 mm (4,4 kg), plaque et mortier ; **barre à purger** de 2 m ; casque.

<a id="j2"></a>

#### J2. Le talus

- **Dans notre plan** : [MO92](11-monde-dehors.md#mo92), [RM38](../plan-realisme-astral/07-monde.md).
- Mods : TFC (`LandslideRecipe.java`), EnviroMine ; Minecraft fait tomber le sable tout droit.
- Réalité : angle de repos : sable sec 34°, humide 45°, noyé 15 à 30° ; gravier 25 à 30° ; terre 30 à 45° ; argile mouillée 15° ; pierres cassées
  45° ; neige 38° ([Angle of repose](https://en.wikipedia.org/wiki/Angle_of_repose)). Le sol noyé coule : c'est le glissement de terrain.
- Verdict : **refaire selon la loi** : pente + eau (L1). Chez nous : les **tas** ont déjà leur talus (`shared/src/portage.rs`, `talus`) ; les pentes
  du terrain, non. Lots RM38 et RM40.
- À construire : **mur de pierres sèches** (2 m de haut, 80 cm de base : 2,5 t par mètre), **gabion** de 1 m³ (grillage et cailloux, 1,6 t), **drain**
  de cailloux.

<a id="j3"></a>

#### J3. Chaque bloc pèse et porte

- **Dans notre plan** : [RP41](../plan-realisme-astral/08-savoir-et-progression.md), [RM38](../plan-realisme-astral/07-monde.md).
- Mods : **Realistic Block Physics**, Simple Block Physics, Structural OG, Edify.
- Le mod : pierre 1,6 t, porte 15 t, s'écrase à 115 t ; béton 1,8 / 20 / 180 ; terre 0,65 / 3,2 / 40 ; verre 0,45 / 1 / 6 ; la charge se compte de
  haut en bas ; entre 85 et 100 %, la casse se tire au sort (`realistic-block-physics-mirror/.../level/block/DefaultBlockDefinitions.java`).
- Réalité : un mètre cube de granite pèse 2,65 t ; 1 m² de béton à 30 MPa porte 3 000 t : l'écrasement ne décide presque jamais ; c'est la **portée**
  (flexion) et le flambement qui décident.
- Écart : béton seize fois trop faible, mais la faute est dans la loi : une colonne de pierre de 100 m tient très bien debout.
- Verdict : **écarter** pour les murs bâtis (décision prise : un mur ne tombe jamais) ; **garder la flexion** pour planchers, ponts et charpentes
  faits à l'atelier. Chez nous : le noyau sait le faire (`engin/casse.rs`, `ecrasement`).
- À construire : **linteau** de chêne de 15 × 15 cm : 3 t réparties sur 1,5 m (calcul à 10 MPa) ; **cintre** de planches pour monter un arc.

<a id="j4"></a>

#### J4. Le tremblement de terre

- **Dans notre plan** : [MO93](11-monde-dehors.md#mo93).
- Mods : EnviroMine (`enviromine-1.7/.../core/EM_Settings.java:162-164`), The Trembling Earth, Natural Cataclysm, Earthquake.
- Le mod : un tirage au sort ouvre des failles jusqu'à la lave.
- Réalité : dégâts légers dès 0,12 g, moyens dès 0,22 g, lourds dès 0,75 g ([PGA](https://en.wikipedia.org/wiki/Peak_ground_acceleration)) ; les vrais
  séismes sont dans des catalogues publics.
- Verdict : **refaire** comme nos cyclones : vrais lieux, vraies dates, vraie force ; secousse à l'écran, objets qui tombent, éboulis (J2).
- Chez nous : manque, sans lot ; **à proposer** ; rien ne casse par défaut. À construire : **sismographe** (masse de 10 kg, tambour à papier fumé).

### K. Le feu

<a id="k1"></a>

#### K1. L'incendie qui court

- **Dans notre plan** : [RM40](../plan-realisme-astral/07-monde.md), [RN50](../plan-realisme-astral/04-machines.md),
  [MO54](06-grande-industrie.md#mo54).
- Mods : Realistic Fire Spread (il ne fait qu'allumer le sol sous un corps en feu), Firestarter (règle des nombres), Burnt (code fermé), Desolation.
- **Aucun mod n'a la loi** : tous gardent le tirage au sort de Minecraft.
- Réalité : le front avance à 10 % du vent mesuré à 10 m : 30 km/h de vent, 3 km/h de feu
  ([Cruz et Alexander](https://doi.org/10.1007/s13595-019-0829-8)) ; au plus 10,8 km/h en forêt, 22 dans l'herbe ; brandons jusqu'à 20 km
  ([Wildfire](https://en.wikipedia.org/wiki/Wildfire)). Il double tous les 10° de montée et se divise par deux à la descente
  ([CSIRO](https://research.csiro.au/pyropage/wp-content/uploads/sites/17/2016/03/CSIRO-PyroPage-Issue-1r2-Kataburn.pdf)).
- Écart chez nous : `feu.rs` (`fire_tick`) ne connaît ni le vent, ni la pente, ni la sécheresse ; `humid` ne lit que des contrées du Japon.
- Verdict : **refaire selon la loi** : vitesse = 0,1 × vent × 2^(pente / 10°) × sécheresse, sens du vent compris : **la source qui manque à RM40**.
- Chez nous : lots RM40 et RN50.
- À construire : **batte à feu** (frêne de 2 m, lanières de cuir mouillé), **seau-pompe** dorsal de 15 L, **pompe à bras** sur charrette : deux
  cylindres de 10 cm, 120 L/min à 4 bar, donc 800 W : huit hommes ; **coupe-feu** raclé à la houe, guérite de guet.

<a id="k2"></a>

#### K2. La torche qui s'use

- **Dans notre plan** : [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md).
- Mods : Totally Lit : torche 10 min, lanterne 13 min ; la pluie les éteint ; les villageois les rallument
  (`totally_lit/.../TotallyLitConfigModel.java:16-84`) ; EnviroMine de même ; Hardcore Torches.
- Réalité : toute flamme mange sa masse : notre foyer brûle 1,5 kg de bois par heure (`docs/plan-realisme.md`).
- Verdict : **reprendre** : une torche tient le temps de son combustible, et s'éteint dans la pluie ou le mauvais air (N1).
- Chez nous : le foyer, oui ; la torche posée brûle sans fin (aucune fonction ne l'éteint). Lots RS24 et RS27.
- À construire : **lampe à huile** (laiton, mèche de coton, 0,2 L), **lanterne** à quatre vitres (1,1 kg), **torche** : pin gemmé de 50 cm et étoupe.

### L. L'eau

<a id="l1"></a>

#### L1. L'eau finie

- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md).
- Mods : Flowing Fluids, Water Physics Overhaul (tuyaux sous pression, pompes, vannes).
- Le mod : Flowing Fluids : 8 niveaux par bloc ; la pluie remplit, la flaque s'évapore, un bloc qui tombe chasse l'eau, un piston pompe, le champ
  boit, les bêtes aussi ; mer, rivière et marais restent sans fond (`flowing_fluids/.../config/FFConfig.java:35-112`).
- Réalité : par un trou à 1 m sous la surface, l'eau sort à √(2 g h) = 4,4 m/s.
- Verdict : rien à prendre : chez nous, `science/src/nappe.rs` et `server/src/eaux.rs` (en cours) comptent chaque litre par Saint-Venant.
- À construire : **vanne** : panneau de chêne de 60 × 60 × 4 cm dans deux rainures (11 kg), crémaillère de fer ; **conduite** : troncs forés de 10 cm
  sur 4 m, ou tuyaux de terre cuite emboîtés ; **batardeau** de planches.

<a id="l2"></a>

#### L2. La rivière qui coule

- **Dans notre plan** : [RM33](../plan-realisme-astral/07-monde.md), [RN42](../plan-realisme-astral/04-machines.md).
- Mods : **Dynamic Waters**, Streams, TFC (16 directions).
- Le mod : courant plus fort au milieu, à la surface et près des chutes ; + 25 % sous la pluie, + 50 % sous l'orage ; eau boueuse après la pluie
  (`dynamicwaters-public/.../dynamicwaters/Config.java:396-531`) ; il se recalcule quand on bâtit dans le lit (`LivingCurrent.java`).
- Réalité : Manning : V = R^(2/3) √S / n, avec n de 0,030 (sable) à 0,057 (gros blocs)
  ([USGS](https://wwwrcamnl.wr.usgs.gov/sws/fieldmethods/Indirects/nvalues/)) : 2 m d'eau à 1 ‰ : 1,4 m/s ; 1 m à 1 % : 2,2 m/s.
- Écart : ses vitesses sont des réglages ; sa forme est bonne.
- Verdict : **refaire selon la loi** : **la source qui manque à RM33** ; **reprendre** le courant qui change quand on bâtit.
- Chez nous : rivière immobile sur la Terre : `science.rs` (`courant_ici`) n'y trouve rien. Lots RM33 et RN42.
- À construire : **roue de moulin** (RN42), **gué** de pierres plates, **échelle de crue** graduée, **bac** sur câble (E3), filet à courant.

<a id="l3"></a>

#### L3. La crue et la mare

- **Dans notre plan** : [RM40](../plan-realisme-astral/07-monde.md).
- Mods : Flash Flood, Puddles & Floods.
- Le mod : une pluie sur quatre fait monter l'eau de 2 blocs au plus, un bloc toutes les 90 s, à moins de 48 blocs d'un joueur
  (`flash_flood/.../SimpleConfig.java`). Puddles : les mares suivent la pluie (`puddles-floods/.../config/ConfigData.java:27-34`).
- Réalité : la crue vient d'amont, des heures plus tard ; la hauteur suit le débit à la puissance 0,6 (Manning) : débit triplé, eau 1,9 fois plus
  haute.
- Verdict : **refaire selon la loi** : pluie du bassin, débit, hauteur. Chez nous : lot RM40 ; les flaques arrivent (`eaux.rs`, `pluie_ici`,
  `flaque_vit`).
- À construire : **digue** de terre de 2 m (20 t par mètre), **sacs de sable** de 25 kg, **fossé**, maison sur **pilotis**.

<a id="l4"></a>

#### L4. L'eau qui creuse

- **Dans notre plan** : [MO92](11-monde-dehors.md#mo92).
- Mods : Water Erosion ; Tectonic, ReTerraForged et Realistic Mountains ne creusent qu'à la naissance du monde.
- Le mod : l'eau qui coule use ce qu'elle touche, au sort : sable et laine 1, gravier 2, terre 4, argile 5, herbe 6, pavé 20, brique 25
  (`minecraft-water-erosion/erosion-common/ErodableBlocks.java:18-32`) ; elle laisse sable et gravier derrière elle.
- Réalité : elle emporte un grain quand ρ g h S dépasse un seuil proche de 0,047 × (ρs − ρ) g D
  ([Shields](https://en.wikipedia.org/wiki/Shields_parameter) ; 0,047 cité de mémoire) : 1 m d'eau à 1 % roule des pierres de 13 cm.
- Écart : le mod oublie la pente et la profondeur ; son ordre des matières est bon.
- Verdict : **refaire selon la loi**, seulement là où un joueur a creusé ou rompu une digue, jamais dans le vrai relief.
- Chez nous : manque, sans lot : **à proposer** après RM33.
- À construire : **enrochement** (blocs de 60 cm, 300 kg), **fascines** de saule, **seuil** de chêne en travers du lit.

<a id="l5"></a>

#### L5. Marées et vagues

- **Dans notre plan** : [MO94](11-monde-dehors.md#mo94), [MO61](07-vehicules.md#mo61).
- Mods : Real Ocean Tides (CurseForge, 564 téléchargements, code non trouvé) ; Physics Mod (vagues dessinées, code fermé).
- Réalité : une marée haute toutes les 12 h 25 ; 54 cm d'amplitude lunaire au large, 16 m en baie de Fundy ; grandes marées tous les 14 jours
  ([Tide](https://en.wikipedia.org/wiki/Tide)). Vagues : 2 m pour 10 m/s de vent, 4 m pour 15 m/s
  ([Met Office](https://weather.metoffice.gov.uk/guides/coast-and-sea/beaufort-scale)).
- Verdict : **refaire selon la loi** : la Lune et le Soleil sont déjà calculés (`astres.rs`) ; reste à trouver une carte libre des marées.
- Chez nous : ni l'une ni l'autre (dit dans la fiche 12 et `docs/plan-realisme.md`). Sans houle, une barque ne craint rien (F4). **À proposer.**
- À construire : **quai** sur pieux de chêne de 6 m × 30 cm (320 kg), **ponton flottant** sur tonneaux, **moulin à marée**, **brise-lames** de blocs.

### M. Neige et glace

<a id="m1"></a>

#### M1. La neige pèse, se tasse et glisse

- **Dans notre plan** : [RM28](../plan-realisme-astral/07-monde.md), [RM40](../plan-realisme-astral/07-monde.md).
- Mods : Snow! Real Magic (8,7 millions), Weather2 (neige soufflée contre les murs), « Avalanche » (datapack : neige sans appui).
- Le mod : elle couvre marches, dalles et clôtures, tombe si on ôte son appui, adoucit les chutes ; 6 couches au plus, et seulement en tempête
  (`snowrealmagic/src/main/java/snownee/snow/SnowCommonConfig.java:24-82`).
- Réalité : fraîche 100 kg/m³, tassée 300, de printemps 500 ([Snow](https://en.wikipedia.org/wiki/Snow)) : 50 cm de neige tassée pèsent 150 kg/m².
  Avalanche sur une pente de 30 à 45°, surtout 38° ; plaque jusqu'à 3 m ([Avalanche](https://en.wikipedia.org/wiki/Avalanche)).
- Écart : aucun mod ne la fait peser ni vieillir.
- Verdict : **refaire selon la loi** : épaisseur, âge, vent ; l'avalanche est un talus (J2) qui part d'un coup.
- Chez nous : elle tombe et fond au bon rythme (`meteo.rs`, `tick_sky`, `degeler`) ; ni poids ni avalanche. Lots RM28 et RM40.
- À construire : **pelle à neige** (1,5 kg), **râteau de toit**, **barrière à neige** (piquets et lattes), **paravalanche** de mélèze.

<a id="m2"></a>

#### M2. La glace qui porte ou casse

- **Dans notre plan** : [RM40](../plan-realisme-astral/07-monde.md).
- Mods : Immersive Weathering : une glace mince casse au hasard sous une grosse bête (`immersive-weathering-fabric/.../blocks/ThinIceBlock.java`).
- Réalité : P = A h², A de 3,5 à 10 kg/cm² : un marcheur, 5 cm ; un cavalier, 12 ; une voiture de 1,5 t, 21 ; un camion de 5 t, 38
  ([Ice road](https://en.wikipedia.org/wiki/Ice_road)) ; deux heures d'arrêt au plus ; une vitesse de 10 à 35 km/h lève sous la glace une vague qui la
  casse.
- Verdict : **refaire selon la loi** : **la source qui manque à RM40**, une ligne de calcul.
- Chez nous : la glace gagne 10 cm en 25 degrés-jours (`docs/plan-temps.md`) ; elle porte tout.
- À construire : **tarière** de 15 cm (4 kg) pour mesurer l'épaisseur, **pique**, **crampons** de fer (0,6 kg), **scie à glace** (F6), **glacière** :
  fosse de 2 × 2 × 2 m et sciure, 5 t de glace.

<a id="m3"></a>

#### M3. Glaçons, débâcle, stalactites

- **Dans notre plan** : [RM40](../plan-realisme-astral/07-monde.md), [RM33](../plan-realisme-astral/07-monde.md).
- Mods : Dynamic Waters : plaques de 0,35 à 1,1 m qui dérivent, débâcle au printemps (`dynamicwaters-public/.../entity/IceFloe.java:34-59`) ;
  Immersive Weathering : une stalactite de glace tombe au bruit (`.../configs/CommonConfigs.java:131-138`).
- Verdict : **reprendre** pour les rivières froides, après RM33. Chez nous : manque (RM40).
- À construire : **avant-bec** de pieux de chêne devant une pile de pont.

### N. L'air, les gaz, l'usure

<a id="n1"></a>

#### N1. Les gaz de la mine

- **Dans notre plan** : [RM39](../plan-realisme-astral/07-monde.md), [RN46](../plan-realisme-astral/04-machines.md),
  [RV51](../plan-realisme-astral/06-vivant.md).
- Mods : **EnviroMine**, Thin Air.
- Le mod : EnviroMine : méthane, monoxyde, gaz carbonique, hydrogène sulfuré, dioxydes de soufre et d'azote, qui se mêlent, montent ou descendent
  (`enviromine-1.7/src/main/java/enviromine/gases/types/`), masque et filtre. Thin Air : quatre qualités d'air, lues à la **couleur d'une torche**
  (`thinair/1.20.1/Common/src/main/java/fuzs/thinair/api/v1/AirQualityLevel.java:26-67`).
- Réalité : le méthane explose de 4 à 16 %, surtout à 10 % ([grisou](https://en.wikipedia.org/wiki/Firedamp)) ; CO : 400 ppm, mal de tête en une à
  deux heures ; 1 600, mort en moins de 2 h ; 12 800, en 3 min ([CO](https://en.wikipedia.org/wiki/Carbon_monoxide_poisoning)) ; H₂S : on ne le sent
  plus à 100 ppm, on tombe à 1 000 ([H₂S](https://en.wikipedia.org/wiki/Hydrogen_sulfide)). Poids face à l'air : méthane 0,55, CO 0,97, H₂S 1,17, CO₂
  1,52.
- Écart : chez EnviroMine, le méthane **descend** et brûle à toute teneur (`GasMethane.java:12-13`) ; le vrai monte au toit de la galerie.
- Verdict : **refaire selon la loi** ; **reprendre** la flamme qui avertit : **c'est la source qui manque à RM39**.
- Chez nous : les gaz vivent dans le four du noyau ; lieux clos : RS24 et RN46 ; mine : RM39 ; masque : RV51.
- À construire : **lampe de sûreté** : laiton, cheminée de toile de cuivre, 0,25 L d'huile (1,2 kg) ; **ventilateur** à bras : caisse de bois, quatre
  pales de 60 cm ; **gaine** de toile de 40 cm ; **porte d'aérage** ; **masque** à charbon.

<a id="n2"></a>

#### N2. L'air d'une pièce, la cheminée, la fenêtre

- **Dans notre plan** : [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md),
  [RN46](../plan-realisme-astral/04-machines.md).
- Mods : **Aerodynamics4MC**.
- Le mod : v = 0,65 √(2 Δp / ρ) à chaque trou ; feu de 24 kW, 850 W de soleil par vitre, murs à 8 W/K ; la lucarne d'une serre s'ouvre à 27 °C et se
  ferme à 20 (`aerodynamics4mc-core/src/content/java/com/aerodynamics4mc/block/RoomHeat.java:7-84`).
- Réalité : Q = 0,65 A √(2 g h ΔT / Ti) ([Stack effect](https://en.wikipedia.org/wiki/Stack_effect)) : conduit de 20 × 20 cm, 5 m, fumée à 200 °C :
  0,16 m³/s et 25 Pa de tirage.
- Écart : nul pour la loi ; mais la chaleur y va six fois plus vite que l'horloge (`:15`).
- Verdict : **reprendre la loi telle quelle** : elle donne le **tirage de cheminée** qui manque au noyau (`docs/plan-science/02-fluides.md`).
- Chez nous : lots RS24, RS25, RN46.
- À construire : **cheminée** de brique : conduit de 20 × 20 cm, 5 m (1,2 t), **registre** de tôle (1 kg), **chapeau** ; **louvre** de toit ;
  **lucarne** de serre poussée par un cylindre de cire.

<a id="n3"></a>

#### N3. La fumée et la pollution

- **Dans notre plan** : [MO91](11-monde-dehors.md#mo91).
- Mods : Pollution of the Realms (27,1 millions, code fermé), Create: Air Quality ; Pollutant Pump et filtres sans fin (à écarter).
- Réalité : seuils de l'OMS : particules fines 5 µg/m³ par an, 15 par jour ; CO 4 mg/m³ par jour
  ([table](https://en.wikipedia.org/wiki/Air_quality_guideline)). Un kilo de charbon à 1 % de soufre fait 20 g de SO₂ (chimie).
- Verdict : **refaire selon la loi** : la masse de fumée que compte déjà le noyau, portée par le vent (H1), déposée par la pluie.
- Chez nous : dehors, la fumée n'est qu'un dessin ; sans lot : **à proposer** après RN46.
- À construire : **haute cheminée** de 15 m, **cyclone** de tôle (40 cm × 1,6 m, 25 kg) qui jette la suie au fond, **manches** de feutre.

<a id="n4"></a>

#### N4. Rouille, mousse, fissures

- **Dans notre plan** : [RS26](../plan-realisme-astral/03-matieres-et-chaleur.md).
- Mods : **Immersive Weathering** (3 millions).
- Le mod : le fer rouille à côté de l'eau, sous la pluie, et coule en traînées ; la mousse et les fissures gagnent de proche en proche
  (`immersive-weathering-fabric/.../blocks/rusty/Rustable.java:118-181`) ; tremper, racler, peindre.
- Réalité : acier nu : 1,3 à 25 µm par an en campagne sèche, 25 à 50 en ville, 80 à 200 en bord de mer
  ([ISO 9223](https://pmc.ncbi.nlm.nih.gov/articles/PMC8467660/table/materials-14-05219-t001)) : une tôle de 1 mm tient 20 à 40 ans en ville.
- Verdict : **refaire selon la loi**, au calendrier : lot RS26. Chez nous : manque encore.
- À construire : **peinture** à l'huile de lin et à l'ocre, **bain de zinc**, **graisse**, **gouttière** de zinc (2 kg/m).

### O. Le son

<a id="o1"></a>

#### O1. L'écho et les murs

- **Dans notre plan** : [MO90](11-monde-dehors.md#mo90), [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md).
- Mods : **Sound Physics Remastered** (60,5 millions), Resounding ; AmbientSounds (sons d'ambiance selon le lieu, l'heure, la chaleur, le vent).
- Le mod (`sound-physics-remastered/common/src/main/java/com/sonicether/soundphysics/`) : 32 rayons et 4 rebonds ; renvoi : pierre 1,5, métal 1,25,
  bois 0,4, terre 0,3, neige 0,15, laine 0,1 (`config/ReflectivityConfig.java`) ; un mur affaiblit en exp(−3 × épaisseur)
  (`SoundPhysics.java:287-302`) ; quatre échos de 0,15 à 4,1 s ; un son derrière un mur semble venir de la porte.
- Réalité : Sabine : T = 0,161 V / (S a) ([Reverberation](https://en.wikipedia.org/wiki/Reverberation)) : salle de pierre de 10 × 10 × 5 m : 6,7 s ;
  la même en bois : 2 s. Part absorbée : brique 0,02 à 0,05, tapis 0,3 à 0,7, neige 0,75
  ([table](https://www.engineeringtoolbox.com/accoustic-sound-absorption-d_68.html)).
- Écart : un renvoi de 1,5 crée du son ; mais l'ordre des matières est le bon.
- Verdict : **refaire selon la loi** : le lieu clos (RS24) donne V, S et a, donc **un seul** temps d'écho ; les murs coupent selon leur masse.
- Chez nous : `client/src/audio.rs` (`spatial`) : distance et côté, rien d'autre : ni mur, ni écho. Sans lot (RS29 ne parle que des sons à faire) :
  **à créer**, petit travail, grand effet.
- À construire : **tentures** de laine, **porte** doublée de feutre, **cloche** de bronze (5 kg), **porte-voix** de tôle.

<a id="o2"></a>

#### O2. Le son met du temps

- **Dans notre plan** : [MO90](11-monde-dehors.md#mo90).
- Mods : ImmersiveThunder (4 millions), Distant Thunders, Delayed Thunder.
- Le mod : retard = distance / 128 tics (`distant-thunders/common/.../ThunderMixin.java:55-77`) : 0,4 s pour 1 km.
- Réalité : 343 m/s, 3 s par kilomètre ([Thunder](https://en.wikipedia.org/wiki/Thunder)) : sept fois plus.
- Verdict : **refaire selon la loi**, pour le tonnerre, la hache au loin, la cloche, l'explosion ; compter les secondes dit alors où est l'orage.
- Chez nous : le tonnerre part avec l'éclair (`client/src/lib.rs`). Sans lot : **à créer**, quelques lignes.

### P. La lumière et le ciel

<a id="p1"></a>

#### P1. La vraie nuit

- **Dans notre plan** : rien, voir le verdict.
- Mods : True Darkness, Hardcore Darkness ; Dynamic Lights, LambDynamicLights (torche en main).
- Le mod : la nuit suit le carré de la phase de la Lune, avec un fond de 0,05
  (`darkness/common/src/main/java/grondag/darkness/Darkness.java:160-290`).
- Réalité : 0,05 à 0,3 lux sous la pleine lune, 0,002 sous les étoiles, 0,0001 sous les nuages ; 1 000 par jour gris, 100 000 au soleil
  ([Lux](https://en.wikipedia.org/wiki/Lux)).
- Verdict : rien à prendre : chez nous, `atmosphere.rs` (`ciel`, `lune`, `oeil`) calcule la lumière et l'œil qui s'habitue (en cours).
- À construire : **lanterne sourde** à volet, **réflecteur** de cuivre étamé de 20 cm, **phare** de côte (lentille : RP52).

<a id="p2"></a>

#### P2. Les étoiles et les éclipses

- **Dans notre plan** : [MO87](10-savoir-et-metiers.md#mo87), [RP52](../plan-realisme-astral/08-savoir-et-progression.md).
- Mods : Caelum, Astrocraft, **Spyglass Astronomy**.
- Le mod : Caelum : orbites de Kepler, planètes, éclipses, ciel selon la latitude. Spyglass : on **trace et on nomme ses constellations** à la
  longue-vue (`spyglass-astronomy/.../Constellation.java`).
- Verdict : pour le ciel, rien : chez nous, `astres.rs` (`planetes`, `eclipse`, `lune_equatorial`) suit les vraies dates. **Reprendre** le dessin des
  constellations, et **s'en servir** : hauteur de l'étoile polaire = latitude.
- À construire : **quadrant** de bois et fil à plomb (0,5 kg), **astrolabe** de laiton de 15 cm (0,8 kg), **cadran solaire** de pierre à style de fer,
  incliné selon la latitude ; lunette : RP52.

### Bilan : avoir, manquer, construire

| domaine | nous avons | il manque | à construire d'abord |
|---|---|---|---|
| Rail (A) | vraies lignes, vrais horaires, wagonnet | adhérence, boudin, attelage, frein (RN55) | berline et voie de bois ; rail ; tracteur de mine |
| Route (B) | engins libres, trois bandages, arrêt juste | glissement, suspension, boîte, moteur (RN57) | moteur fixe de 2 kW ; essieu brisé ; vélo |
| Câble (C) | téléphérique, télésiège à la bonne vitesse | tension, débrayage, treuil (RN44) | monte-charge à bras ; cabine à contrepoids |
| Charroi (D) | attelage, brancards, portage | la force de la bête, en newtons (RN42, RV45) | charrette ; collier ; joug ; charrue |
| Chemins (E) | prise du sol, vrai corps | coût selon le sol, sentier, tracé (RP39, RM26, RM31) | raquettes ; niveau à eau ; rouleau |
| Bateau (F) | coque, voile, dérive, envahissement | écoute, ancre, houle, écluse, hélice (RN40, RN55) | barque de 4 m ; avirons ; lest ; écluse |
| Air (G) | aile, hélice, ballon, soufflerie | vent de pente et par couche, volets, parachute | planeur d'école ; delta ; manche à air |
| Ciel (H) | vrais vents, cyclones, saisons, astres | **vent du lieu** (sans lot), spirale du cyclone | baromètre ; girouette ; pluviomètre ; abri |
| Arbres (I) | arbre couché loin du bûcheron | entaille, charnière, branches (sans lot) | passe-partout ; coins ; triqueballe |
| Sol (J) | tas en talus, sable qui tombe | toit de mine, pentes, séismes (RM38, RM40) | cadre de mine ; étai ; mur de pierres |
| Feu (K) | foyer, feu qui prend | vent, pente, sécheresse ; torche qui finit (RM40, RS24) | batte ; pompe à bras ; lampe à huile |
| Eau (L) | litre par litre (en cours), rivières en place | courant, crue (RM33, RM40), marée et houle (sans lot) | vanne ; conduite ; digue ; gué |
| Neige, glace (M) | elles viennent et fondent à l'heure | poids, avalanche, portance (RM28, RM40) | pelle ; tarière ; crampons ; glacière |
| Gaz, air (N) | chimie du four | grisou, tirage, air des pièces (RM39, RS24, RN46) | lampe de sûreté ; ventilateur ; cheminée |
| Son (O) | distance et côté | **murs, écho, retard** (sans lot) | tentures ; porte feutrée ; cloche |

## 3. Mods écartés

| mod (ou groupe de mods) | pourquoi |
|---|---|
| Waystones (30,2 M), Wraith Waystones (5,7 M), Via Romana, portails, `/home`, `/tpa` | téléportation : un vrai trajet prend du temps et de la force |
| Grim's Transportables (1,4 M) | rails qui téléportent et qui lancent ; ses voitures à cheval sont dans D1 |
| OpenBlocks Elevator (185,9 M), Quartz Elevator (23 M), ElevatorMod (2,6 M) | sautent d'un étage à l'autre : la cabine est en C6 |
| Compact Machines (101,9 M) | une pièce entière rangée dans un bloc |
| Do a Barrel Roll (33,5 M), Elytra Slot (15,4 M), Icarus (5,3 M), sacs à réaction | ailes de dos : ni portance, ni poids, ni carburant |
| ViesCraft Machines (30,2 M) | dirigeables tout faits (code non lu) ; la vraie poussée de l'air est en G4 |
| Mythic Mounts (3,2 M), Animal Bikes (2,3 M), Dragon Mounts (1,9 M) | montures imaginaires |
| Superb Warfare (3,6 M), Flan's Mod (2,7 M), MCHeli (1,6 M) | véhicules de guerre ; rien de neuf sur l'aile ni sur le moteur |
| Thermal Locomotion (37,1 M), Useful Railroads (16,9 M), More Minecarts (10,3 M), Extra Rails (6,5 M) | une vitesse par type de rail : voir A13 |
| TheObsidianBoat (6,8 M), Lava Boats | une barque sur la lave : personne ne tient à côté d'une roche à 1 100 °C |
| Sacs à dos sans poids, coffres de l'Ender | portage sans poids ou à distance : voir `docs/plan-portage.md` |
| Simple Weather (19,4 M), Weather Glass (0,6 M), paquets de pluie et de brume | dessins et sons, sans loi du temps qu'il fait |
| WeatherGate (2,9 M), Rainmaker (1,4 M), machine à météo et déflecteur de Weather2 | commandent le ciel |
| Deadly Weather (2,7 M), Natural Cataclysm, The Trembling Earth | catastrophes tirées au sort ; les vraies dates existent (H2, J4) |
| VeinMiner (120,2 M), Vein Mining (66,6 M), coupeurs d'arbres d'un coup | un seul geste vide un filon ou un bois : voir I2 |
| Tectonic (56,6 M), Realistic Terrain Generation (13,1 M) | générateurs de relief : nous avons celui de la Terre |
| Paquets de contenu d'IR, de MTR et de MTS ; rails et trains de décor | des modèles, aucun mécanisme nouveau |
| Moteurs d'or et de diamant, dérive qui accélère, lave au réservoir | voir B1, B5 et B8 |
| Pollutant Pump (1,8 M), filtres sans fin | la saleté ne disparaît pas, elle se retrouve dans le filtre : voir N3 |
| Advanced Rocketry (22,9 M), Warp Drive | l'espace : autre note |

## 4. Idées rares à ne pas perdre

« Code » : vu dans le code ; les autres viennent de leur fiche.

- Une barque **écarte** les nénuphars au lieu de les casser : Through the Lily Pads, Gently.
- Les roues laissent leur trace et soulèvent la poussière : TireTrack ; le pneu crie en dérapant : Create: Rolling Tones.
- Un choc blesse selon la **décélération**, pas selon la hauteur : Collision Damage ; une barque qui tombe se brise : Boat Fall.
- Le sable mouillé porte mieux que le sable sec : Kuruma (code, B3).
- Câbles de démarrage d'un véhicule à l'autre, manivelle : Immersive Vehicles (code).
- Un wagon remplace les vieux rails en roulant dessus : Railcraft (code).
- Une longe qui plie et qui bute sur les angles : LeadPhysics ; une bête attachée à un engin par une vraie corde : Create: Towed.
- Ferrer un cheval : Horseshoes (sans ses enchantements) ; deux cavaliers sur une bête : Dual Riders.
- Radeau de troncs liés : Just A Raft Mod (9,6 millions) ; moteur que l'on accroche à l'arrière d'une barque : Boatism.
- Un engin qui flotte part avec le courant : TFC Sable Rivers.
- Chariot suspendu à un rail au plafond de l'atelier : FOUP.
- Canon à neige et dameuse sur la piste : Ropeways (code).
- La pente porte le planeur, la manche à air le dit : Skydiving (code, G3).
- Les pas marquent le sable, la neige et la boue, puis s'effacent : Footsteps Trail, Soft Imprints (1,7 million).
- Tas de feuilles mortes où l'on patauge et que l'on ratisse : Rustling Leaves.
- Boules d'herbe sèche que le vent roule dans les déserts : Tumbleweeds.
- Le souffle se voit quand il fait froid : Cold Breath ; poussière dans l'air des galeries : Cave Dust (18 millions).
- Un tuyau mène la fumée dehors : Advanced Chimneys (41,5 millions) ; elle penche avec le vent : Swirling Smoke.
- Une scie qui tourne, un feu de camp blessent celui qui marche dessus : Danger Close (4,7 millions).
- Un seau laissé sous la pluie se remplit : Rain Bucket.
- Un objet de pierre laissé dans le courant finit en argile et en sable : Eroding Stone Entities.
- La foudre vitrifie le sable (fulgurite) ; la suie noircit le mur au-dessus du feu : Immersive Weathering (code).
- Une sirène et une radio préviennent de l'orage : EAS Addon, Sirencraft.
- Un véhicule bas et ancré qui tient dans une tornade : Tornado Intercept.
- L'air siffle aux oreilles quand on tombe ou que l'on file : Hear the Wind.
- Lanternes, cloches et enseignes qui balancent au vent : Swinging Lanterns & More (1 million).
- Une lave qui cuit ce qu'elle touche : Lava Dynamics.
- Rattraper d'un coup le temps des lieux où personne n'était (pousse, fonte, séchage) : Unloaded Activity.
- Des glaçons qui s'entassent et bloquent le lit : Dynamic Waters (code, M3).
- Une soufflerie pour voir l'air autour de ce que l'on a bâti, et une carte du temps : Aerodynamics4MC (code).

## 5. Ce que je n'ai pas pu lire ou vérifier

- **Code fermé ou dépôt introuvable** : ProtoManly's Weather (1 million), Burnt et Burnt Basic, Astrocraft, Physics Mod (43,4 millions), Real Ocean
  Tides, Working Submarines, Structural OG, Tornado Intercept, Rope Bridge, Useful Railroads, Pollution of the Realms (27,1 millions). Ce que j'en dis
  vient de leur fiche. AdPother n'est pas dans le recensement.
- **Ouverts mais non lus** : Create: Deep Seas, Tectonic, Dynamic Lights et LambDynamicLights, FVTM. **Survolés** : voir le tableau 1 ; aussi
  RoadArchitect et Countered's Settlement Roads.
- **Réglages seuls** : là où le tableau dit « réglages », les nombres sont ceux de la configuration ; je n'ai pas suivi leur usage dans tout le code.
- **Étrange** : `project-atmosphere/docs/decompiled-mods/pm-weather/` contient du code décompilé d'un autre mod : je ne l'ai pas lu. Little Logistics
  a des fichiers `AGENTS.md` et `CLAUDE.md` : de simples notes de construction, sans effet ici.
- **Sites qui refusent la lecture** : Minnesota DNR (glace), Missouri Extension (abattage), stacks.cdc.gov (mines). Une table de vitesses permises en
  canal (Iowa SUDAS) n'a pas pu être extraite. Les seuils de l'OMS viennent de Wikipédia, non de l'OMS.
- **De mémoire ou estimé** : le seuil de Shields (0,047) ; la vitesse d'un rameur (F8) ; les 82 % d'une chaîne diesel-électrique (A9) ; la ligne
  « très mauvaise roche » du tableau de J1, vue dans un extrait de recherche.
- **Mes calculs** : toutes les masses et cotes des pièces à construire, la résistance de l'étai de chêne (30 MPa en compression, 10 GPa), les débits
  et forces marqués « calcul ». À refaire au noyau avant d'en faire des schémas.
- **Unité inconnue** : le vent de Valkyrien Sails va de 0 à 1, sans dire à combien de m/s correspond 1.
- **À trouver** : une carte libre des marées (L5), un catalogue de séismes à embarquer (J4), la résistance d'une coque à l'écrasement par l'eau (F7).

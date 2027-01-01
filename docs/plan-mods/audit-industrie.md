# Audit des mods d'industrie et d'énergie, hors Create

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Thème : les mods d'industrie, d'énergie, de mines et de matières, hors suite Create.
Lecture du vrai code dans `sources/` (branches par défaut au 01/01/2027).
Les chemins `mod/…:ligne` partent de ce dossier. Les nombres cités sont ceux du code, jamais de mémoire.
« chez nous » renvoie au jeu (ce dépôt) et aux lots prévus (RN, RS, RM, RD, RV, RP, RC).

L'idée de la note en une phrase : les mods donnent de bonnes FILIÈRES (de la roche à la pièce finie), de bons GESTES
(souffler, frapper, couler, prospecter) et de bonnes PANNES (surcharge, usure, gaz, eau) ; les nombres, eux, sont faux
presque partout. On garde les filières, les gestes et les pannes, et c'est notre noyau qui calcule les nombres.

## 1. Mods lus

Téléchargements : M = Modrinth, C = CurseForge (relevés le 01/01/2027). « oui » = le code a été lu ; « réglages » = seulement les
fichiers de réglages ; « survol » = liste des dossiers et du README.

| mod | dépôt et version lus | licence | téléchargements | ce qu'il apporte | lu ? |
|---|---|---|---|---|---|
| TerraFirmaCraft | TerraFirmaCraft (1.21.1) | EUPL-1.2 | C 5,9 M | la filière métal la plus vraie, effondrements, verre | oui |
| Immersive Engineering | BluSunrize (12.4.3) | propre | M 3,8 M, C 205 M | fils, four à coke, arc, roues, excavatrice | oui |
| Immersive Petroleum | TwistedGate (4.5.0-39) | tous droits | M 91 k, C 58 M | réservoir, derrick, distillation | oui |
| GregTech CEu Modern | GregTechCEu (8.0.0) | LGPL-3.0 | M 446 k, C 9,7 M | tensions, minerai en étapes, chimie, maladies | oui |
| GT New Horizons | GT5-Unofficial (1.7.10) | LGPL-3.0 | — | pannes, pollution, eau pure, flottation | oui |
| GregTech 6 | GregTech6 (1.7.10) | LGPL-3.0 | — | creuset pesé, moule creusé, tartre, contacts de couches | oui |
| Supersymmetry (Susy-Core) | SymmetricDevs (1.12.2) | GPL-3.0 | C 137 k | coulée continue, soleil à 1 000 W/m², solvants | oui |
| Electrical Age | age-series (1.7.10) | LGPL-3.0 | C 434 k | vrai calcul nodal, arbres, chaleur des pièces | oui |
| Electrical Age Re-Wired | brambora69123 (1.7.10) | LGPL-3.0 | M 1 k | même moteur, fusibles, batteries | oui |
| Electrodynamics | aurilisdev (1.1.1, 1.21.1) | propre | M 342 k, C 2,6 M | vraies résistivités, I²R, isolants, électrocution | oui |
| Industrial Wires | malte0811 (1.12.2) | GPL-3.0 | C 11,3 M | volants ½Jω², synchronisme, pupitres | oui |
| Magneticraft | cout970 (1.12.2) | GPL-2.0 | C 8,3 M | condensateurs, chaleur, pétrole en blocs, robot Forth | oui |
| RotaryCraft, ReactorCraft, ElectriCraft | Reika (1.7.10) | tous droits | C 892 k, 715 k, 485 k | couple et vitesse, produits de fission | oui |
| PneumaticCraft | TeamPneumatic (8.2.25) | GPL-3.0 | M 849 k, C 84 M | air comprimé, drones, circuits imprimés | oui |
| Hydraulicraft | (1.8) | MMPL | C 199 k | huile sous pression, éclatement | oui |
| Mekanism | mekanism (10.8.1) | MIT | M 4,2 M, C 187 M | évaporation, turbine, fission, chaleur | oui |
| HBM's Nuclear Tech | HbmMods (1.0.27, 1.7.10) | LGPL-3.0 | M 221 k, C 1,8 M | réacteurs, raffinerie, pollution, maladies | partie civile |
| Nuclear Science | aurilisdev (0.10.0) | propre | M 255 k, C 1,8 M | bouchon gelé, alarmes, sel fondu | oui |
| NuclearCraft Overhauled | tomdodd4598 (2o.9.7, 1.12.2) | MIT | M 48 k, C 1,3 M | xénon en option, échangeurs, blindage | oui |
| Extreme Reactors 2 | ZeroNoRyouki (1.16.5) | MIT | M 378 k, C 102 M | réacteur qui se calme en chauffant | oui |
| Bigger Reactors | BiggerSeries (1.20.4) | LGPL-2.1 | C 21 M | réacteur à rayons, turbine à débit idéal | réglages, turbine |
| Modern Industrialization | AztechMC (1.21.1) | MIT | M 2,2 M, C 34 M | neutrons sur grille, âge de la vapeur | oui |
| MCT Immersive Technology | (1.20.1) | GPL-3.0 | M 81 k, C 20 M | tour de refroidissement, tour solaire | réglages |
| Immersive Industry | TeamMoeg (0.2.4, 1.20.1) | GPL-3.0 | C 1,1 M | centrale à sel fondu, fours tournants | réglages |
| Industrial Renewal | Cassiobsk8 (1.20.1) | propre | C 2,3 M | chaudière et turbine, compteurs | oui |
| Railcraft Reborn | Sm0keySa1m0n (1.4.16) | propre | M 178 k, C 23 M | chaudière longue à chauffer, coke | oui |
| Better Boilers | B0undarybreaker (1.12) | MIT | C 465 k | chaudière à eau forcée | réglages |
| Advanced Generators | bdew (Scala) | MIT | M 52 k, C 47 M | gazogène, turbine à inertie | oui |
| BuildCraft 8 | BuildCraft (1.12.2) | MMPL | M 196 k, C 45 M | raffinage par étages, échangeur | oui |
| Tinkers' Construct 3 | SlimeKnights (3.12.1) | MIT | M 4,1 M, C 201 M | coulée, rigoles, moules | oui |
| Project Rankine | CannoliCatfish (1.19.4) | MIT | M 6 k, C 405 k | 49 alliages, sels par lieu, argile réfractaire | oui |
| Pyrotech | codetaylor (1.12.2) | Apache-2.0 | C 1,4 M | loupe martelée, goudron, feu | oui |
| Better With Time | RatherBeLunar (2.0.4) | CC-BY-4.0 | M 173 k | bois et cuir : arbres, meule, roue | oui |
| Geolosys | oitsjustjose (7.0.14) | GPL-3.0 | C 7,2 M | gisements écrits, échantillons | oui |
| EnviroMine | (1.7.10) | CC-BY-NC-SA | C 629 k | éboulement, air, gaz | oui |
| Oritech | Rearth (2.0.0-exp18) | CC0 | M 1,3 M, C 22 M | portiques, drones, poteaux | réglages |
| Tech Reborn | TechReborn (6.3.1) | MIT | M 173 k, C 40 M | paliers sans loi (écarté) | réglages |
| Horse Power | GoryMoon (1.12) | LGPL-3.0 | C 17 M | manège à bêtes | oui |
| Embers Rekindled | RCXcrafter (1.20) | MIT | M 213 k, C 17 M | petite chaudière, cadrans | réglages |
| Tinkers' Mechworks, Funky Locomotion | SlimeKnights, RWTema (1.12) | propres | C 19 M, 18 M | pont-levis, cadres qui glissent | oui |
| Practical Logistics 2 | SonarSonic (1.12) | MIT | C 17 M | capteurs câblés, grands écrans | survol |
| Alchemistry | SmashingMods | GPL-2.0 | C 24 M | analyse d'une pièce (le reste écarté) | réglages |
| Industrial Foregoing | Buuz135 | MIT | M 1,0 M, C 156 M | saignée du latex | réglages |
| Powah, Flux Networks | Technici4n, SonarSonic | LGPL-3.0, MIT | M 2,8 M / 22 k, C 20 M / 142 M | rien : sans fil | réglages |
| Cave Instability | gbpeet | sans licence vue | M 240, C 232 | éboulement d'une voûte, piliers | réglages |
| Rockhounding Chemistry, Primal Tech | GlobbyPotato, vadis365 | propres | C 3,4 M, 7,6 M | pétrographie, outils de pierre | survol |

## 2. Mécanismes

### A. Chercher et ouvrir la mine

<a id="a1"></a>

#### A1. Filons par roche, et indices en surface — TFC, GregTech CEu et 6, Geolosys, Rankine
- **Dans notre plan** : [RM36](../plan-realisme-astral/07-monde.md).
- **Le mod.** TFC range les minerais en amas, disques et cheminées : houille en disque r 50 ép. 3, kimberlite en cheminée
  r 5 h 60 (`terrafirmacraft/src/main/resources/data/tfc/worldgen/configured_feature/vein/`). Un filon peu profond
  (moins de 35 blocs) sème des cailloux de minerai au-dessus : on trouve le fer en regardant le sol.
- GregTech range 3 ou 4 minerais ensemble (magnétite, chromite et or) : `gregtech-modern/.../common/data/GTOres.java`.
  GregTech 6 met les minerais au contact de deux couches de roche, et annonce le gisement par des fleurs, une espèce par
  métal (`gregtech6/.../worldgen/WorldgenStoneLayers.java:64-112`, `gregapi/worldgen/WorldgenOresBedrock.java:147-170`).
  Rankine trouve l'argile réfractaire sous la houille (`project-rankine/.../init/Config.java:615-616`). Geolosys écrit chaque
  gisement dans un fichier : dyke d'hématite, cheminée de kimberlite (`geolosys/src/main/resources/data/geolosys/deposits/`).
- **Réalité.** Un gisement n'est jamais pur : il y a la gangue (stérile) et des minerais qui vont ensemble.
  En surface, les fragments de filon (« float ») et les sols rouillés guident le prospecteur depuis toujours.
- **Écart.** Les mods tirent les filons au hasard ; chez nous, ils sont vrais (149 419 gisements réels).
- **Verdict : reprendre l'idée des indices**, pas le tirage. Cailloux, sable noir, sols ocres et malachite verte au-dessus
  de nos vrais gisements peu profonds ; plus tard, les plantes qui aiment les sols à métaux.
- **Chez nous : en partie.** Les gisements existent (`shared/src/planete/gisements.rs`), avec filon, porphyre, couche,
  placer, nappe, cheminée… La profondeur est inventée « à portée ». Les indices manquent : lot RM36.

<a id="a2"></a>

#### A2. Un gisement qui s'épuise, et le stérile — Immersive Engineering, GregTech, IP
- **Dans notre plan** : [RM34](../plan-realisme-astral/07-monde.md), [MO35](04-lever-creuser-batir.md#mo35).
- **Le mod.** IE compte 38 400 unités par colonne, avec un mélange de minerai et de gravier ou pierre, et une chance
  d'échec qui monte vers le bord (1−(d/r)²) (`immersiveengineering/src/api/java/.../excavator/ExcavatorHandler.java`).
  GregTech baisse le débit du puits par tirage au sort, mais jamais sous un plancher : le gisement ne se vide pas
  (`gregtech-modern/.../common/machine/trait/FluidDrillLogic.java:97-101,139-145`).
- **Réalité.** La teneur baisse du centre vers le bord ; on arrête quand la teneur passe sous la « teneur de coupure »,
  celle où le minerai ne paie plus le broyage. Les porphyres à cuivre exploités en 2008 titraient
  0,44 % en moyenne ([USGS](https://pubs.usgs.gov/publication/sir20105070B)).
- **Verdict : refaire selon la loi.** Une teneur par case, pas un compteur. La pelle prend du minerai ET de la gangue,
  on pèse tout, et le trou reste un trou. Pas de plancher magique : un gisement vide est vide.
- **Chez nous : en partie.** Teneurs et stérile existent par bloc ; l'épuisement des réservoirs est prévu (RM34).
- **À construire.** Une pelle mécanique à corde ou à vapeur : godet d'acier de 0,5 m³ (≈ 0,9 t de roche cassée),
  flèche de bois et d'acier de 6 m, treuil, chaudière ; 15 à 20 t montée sur rails.

<a id="a3"></a>

#### A3. Prospecter : pioche, carotte, tir sismique — TFC, Geolosys, Immersive Petroleum, IE, GregTech
- **Dans notre plan** : [RM36](../plan-realisme-astral/07-monde.md), [RM41](../plan-realisme-astral/07-monde.md).
- **Le mod.** La pioche de prospecteur de TFC donne « traces », « petit », « moyen », « grand » dans 12 blocs, avec
  jusqu'à 30 % de faux « rien » selon le métal (`terrafirmacraft/src/main/java/net/dries007/tfc/common/items/PropickItem.java:45,101,150`).
  IP fait un tir sismique : une charge, et une carte de 32 blocs de rayon dont le bruit grandit avec la distance
  (`immersivepetroleum/src/main/java/flaxbeard/immersivepetroleum/common/util/survey/SurveyScan.java`). IE prend une
  carotte en 200 ticks à 40 FE/t.
- **Réalité.** Une carotte NQ fait 47,6 mm de roche dans un trou de 75,7 mm
  ([Wikipedia, d'après Boart Longyear](https://en.wikipedia.org/wiki/Exploration_diamond_drilling)) ; l'écho sismique
  voit les couches par différence de vitesse et de densité (coefficient (Z2−Z1)/(Z2+Z1)), pas le minerai lui-même.
- **Verdict : reprendre les trois gestes, refaire l'information.** Le faux « rien » est juste (on rate souvent) ;
  mais la réponse doit être une mesure : une coupe de carotte, une carte d'échos, une teneur pesée.
- **Chez nous : manque** (RM36 prospecter, RM41 forer). La batée existe (`shared/src/usa/mines.rs:138`).
- **À construire.** Une tarière à main (acier, 1,2 m, 4 à 6 kg) ; un marteau de géologue (0,7 kg) ; plus tard une foreuse
  à couronne diamantée sur trépied, tube de 3 m, moteur de quelques kW, pompe à eau de 20 L/min ; un géophone (bobine
  et aimant suspendus, notre noyau sait déjà le calculer) et une charge d'un kilo de poudre noire pour l'écho.

<a id="a4"></a>

#### A4. La mine tient ou s'effondre — TerraFirmaCraft, EnviroMine, Cave Instability
- **Dans notre plan** : [RM38](../plan-realisme-astral/07-monde.md).
- **Le mod.** TFC : creuser a 10 % de chance de faire tomber la voûte et 35 % de fausse alerte (bruit, poussière) ;
  l'effondrement part d'une zone non étayée, avec 55 % de chance de gagner la case suivante, rayon 3 à 19
  (`terrafirmacraft/src/main/java/net/dries007/tfc/config/ServerConfig.java:642-647`,
  `.../common/recipes/CollapseRecipe.java:93-98`). Un étai protège 4 blocs autour, 2 haut, 2 bas.
  EnviroMine classe les roches en sable, meuble, moyen, solide (portée 0 à 3, chute si 10 à 25 blocs manquent autour,
  `enviromine-1.7/.../trackers/properties/StabilityType.java`). Cave Instability : 15 % de chance de faire tomber la voûte
  quand on retire un appui, sauf si un pilier de bois se trouve à moins de 10 blocs (`cave-instability/.../config/CaveInstabilityConfig.java`).
- **Réalité.** La portée libre dépend de la roche et du temps : très bonne roche 20 ans pour 15 m, bonne 1 an pour 10 m,
  moyenne 1 semaine pour 5 m, mauvaise 10 h pour 2,5 m
  ([Bieniawski 1989](https://www.resolutionmineeis.us/sites/default/files/references/bieniawski-1989.pdf)).
  Les chutes de toit faisaient près de 40 % des morts au fond aux États-Unis en 1999-2008
  ([NIOSH](https://www.cdc.gov/niosh/mining/topics/GroundControlOverview.html)).
- **Écart.** Chez TFC, ni la portée ni la dureté ne comptent : 2 m dans le granite tombent aussi souvent que 15 m dans le schiste.
- **Verdict : refaire selon la loi.** Tenue = roche × portée × temps × eau. La fausse alerte est un trait vrai et précieux :
  la mine craque, la poussière tombe, et on a le temps de sortir. L'étai porte un poids, il ne « protège » pas une zone.
- **Chez nous : manque** (RM38). La résistance à la compression et le flambement existent (`science/src/engin/casse.rs`).
- **À construire.** Cadre de galerie : deux poteaux de chêne 20×20 cm sur 2 m (56 kg chacun) et un chapeau de 2,5 m
  (70 kg), plus des planches de garnissage. Pile de bois croisés (1 m de côté, ~350 kg) qui tient des dizaines de tonnes
  ([NIOSH](https://cdc.gov/NIOSH/Mining/UserFiles/works/pdfs/araol.pdf)). Plus tard boulons d'acier de 2 m (5 kg) scellés.

<a id="a5"></a>

#### A5. L'eau au fond et la pompe — Better With Time, PneumaticCraft, RotaryCraft, BuildCraft
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md), [RM34](../plan-realisme-astral/07-monde.md).
- **Le mod.** Better With Time a une vis d'Archimède et une grue à poulie (`betterwithtime/.../blocks/ScrewPumpBlock.java`).
  PneumaticCraft fait monter le pétrole par injection d'air (gas-lift), RotaryCraft a une pompe à 8 N·m et 1 kW
  (`rotarycraft/Registry/PowerReceivers.java`). BuildCraft descend un tube jusqu'à l'eau
  (`buildcraft/.../factory/tile/TilePump.java:109,148`).
- **Réalité.** On n'aspire que 9 m en pratique (10,3 m au mieux) ; les mines ont donc poussé l'eau par en bas, avec la
  machine de Newcomen, la première près de Dudley en 1712
  ([Wikipedia](https://en.wikipedia.org/wiki/Newcomen_atmospheric_engine)).
  Puissance = ρ g Q H : 1 L/s monté de 30 m = 294 W, sans compter les pertes.
- **Verdict : refaire selon la loi.** Exhaure au fond, réservoir au pied du puits, pompe refoulante à 1 piston.
- **Chez nous : en partie.** Pompes, clapets et aspiration existent (RN10 fait, RN48 essais) ; la pompe à bras est RN45,
  la nappe et la mine inondée sont RM34 et RM38.
- **À construire.** Pompe de mine en bois et fer : corps de chêne foré de 20 cm, 3 m (≈ 90 kg), piston de cuir, tringle
  de fer, balancier de 3 m ; ou la pompe à bras de RN45 pour commencer.

<a id="a6"></a>

#### A6. Le gaz de mine, l'air qui manque, la poussière — EnviroMine, HBM, GregTech
- **Dans notre plan** : [RM39](../plan-realisme-astral/07-monde.md), [RN46](../plan-realisme-astral/04-machines.md),
  [RV51](../plan-realisme-astral/06-vivant.md), [MO19](02-travailler-la-matiere.md#mo19).
- **Le mod.** EnviroMine a six gaz (CO2, CO, méthane, H2S, SO2, NO2) avec densité, limites d'inflammabilité et effet
  d'étouffement ; les torches les allument, un masque à cartouche les filtre (`enviromine-1.7/.../gases/types/`).
  HBM a la poussière de charbon et l'amiante qui tuent en 2 h et 1 h cumulées
  (`hbm-s-nuclear-tech-git/src/main/java/com/hbm/extprop/HbmLivingProps.java:44-46`).
- **Réalité.** Le méthane explose entre 5 et 15 % dans l'air ([NIOSH](https://stacks.cdc.gov/view/cdc/11497)) ; on coupe les
  machines à 1 % et on sort à 1,5 % ([30 CFR 75.323](https://www.law.cornell.edu/cfr/text/30/75.323)) ; chaque front reçoit au
  moins 85 m³ d'air par minute ([30 CFR 75.325](https://www.law.cornell.edu/cfr/text/30/75.325)).
  La poussière de charbon donne la pneumoconiose, sans guérison ([NIOSH](https://www.cdc.gov/niosh/mining/topics/respirabledust.html)).
- **Écart.** EnviroMine fait descendre le méthane (densité +1, `enviromine-1.7/.../types/GasMethane.java`), alors qu'il est deux
  fois plus léger que l'air et s'accumule au toit. HBM fait descendre le CO, presque neutre.
- **Verdict : refaire selon la loi.** Le méthane monte et se loge en haut ; la ventilation le chasse ; la lampe de sûreté
  à toile métallique le montre avant qu'il n'explose ; la poussière retombe si on mouille la roche.
- **Chez nous : manque au fond** (RM39, RN46, RV51). Les gaz existent dans le noyau (CH4, CO, CO2, `science/src/substances.rs`).
- **À construire.** Lampe de sûreté : verre, laiton et toile métallique à mailles fines (1 kg) ; ventilateur centrifuge de mine en bois et
  tôle, 2 m de diamètre, mû par roue à eau ou machine à vapeur, 5 à 10 m³/s pour 1 à 2 kW ; portes d'aérage.

<a id="a7"></a>

#### A7. Rouler au fond : wagonnets, tapis, monte-charge — Railcraft, IE, Better With Time, PneumaticCraft
- **Dans notre plan** : [RN44](../plan-realisme-astral/04-machines.md), [MO37](05-rails-et-trains.md#mo37),
  [MO21](03-deplacer-trier-commander.md#mo21).
- **Le mod.** Tapis roulants et trémies d'IE, monte-charge pneumatique (300 mL d'air par mètre, 3 bar,
  `pnc-repressurized/.../lib/PneumaticValues.java`), grue à poulie de Better With Time, wagonnets de Railcraft.
- **Réalité.** Une roue d'acier sur rail d'acier résiste à 0,1–0,2 % du poids : 10 à 20 N pour une tonne
  ([Engineering Toolbox](https://www.engineeringtoolbox.com/rolling-friction-resistance-d_1303.html)) ; sur du bois, bien plus.
- **Verdict : reprendre**, avec nos masses. C'est le lot RN44 (treuil, palan) et les vrais chemins de fer (fiche Terre 10).
- **À construire.** Wagonnet de bois et de fer (0,5 m³, 150 kg vide, 1,2 t plein), rails de fer de 8 kg/m, treuil à bras.

### B. Du minerai au métal pur

<a id="b1"></a>

#### B1. Concasser et broyer — GregTech, IE, Railcraft, RotaryCraft, Mekanism
- **Dans notre plan** : [MO12](02-travailler-la-matiere.md#mo12), [MO11](02-travailler-la-matiere.md#mo11).
- **Le mod.** GregTech sort deux poudres d'un minerai (×2) plus 14 % de sous-produit, à 2 EU/t pendant 400 ticks
  (`gregtech-modern/.../generated/OreRecipeHandler.java:127-133`). Rankine a 177 recettes qui sortent aussi la
  gangue. RotaryCraft exige 128 N·m et 4 kW pour broyer
  (`rotarycraft/Registry/PowerReceivers.java`) : c'est le seul à demander un couple.
- **Réalité.** Loi de Bond : énergie = 10 × indice × (1/√P − 1/√F), tailles en microns. L'indice vaut ~13 kWh/t
  pour le cuivre, l'hématite et le calcaire, ~9 pour la bauxite, et une usine entière demande ~20 kWh/t
  ([Thunder Said Energy](https://thundersaidenergy.com/downloads/mining-crushing-grinding-and-communition-costs/)) ;
  un minerai mesuré au Nigeria : 13,9 kWh/t
  ([étude](https://publisher.uthm.edu.my/ojs/index.php/jsmpm/article/download/25321/8169/123873)).
- **Écart.** Doubler le minerai crée de la matière. Broyer 100 kg d'hématite coûte ~1,3 kWh, soit 17 heures à la manivelle (75 W).
- **Verdict : refaire selon la loi.** Le broyage libère le minerai de la gangue, il n'en crée pas.
- **Chez nous : en partie.** On broie selon les lois à venir (RS27) et la meule sur arbre est dans RN43.
- **À construire.** Concasseur à mâchoires (acier moulé, 0,8 t, ouverture 15×25 cm, ~5 kW) ; broyeur à boulets de 1 m
  sur 1 m, tôle de 2 cm (740 kg), 1,3 t de boulets d'acier, à 32 tr/min (75 % de la vitesse critique 42,3/√D), 10 kW ;
  avant eux, le bocard à pilons (3 pilons de bois ferrés de 60 kg, came sur roue à eau).

<a id="b2"></a>

#### B2. Trier par l'eau et la densité : batée, rigole, table à secousses — TFC, GregTech, GregTech 6, Rankine
- **Dans notre plan** : [MO13](02-travailler-la-matiere.md#mo13).
- **Le mod.** La rigole de TFC lave un objet en 100 ticks (`terrafirmacraft/src/main/java/net/dries007/tfc/config/ServerConfig.java:443`) ;
  la batée marche à la main (`.../common/items/PanItem.java`). GregTech lave avec un seau d'eau et sort du stérile et un tiers
  de sous-produit (`gregtech-modern/.../data/recipe/generated/OreRecipeHandler.java:285`) ; Rankine a 64 recettes de lavage par sol.
- **Réalité.** L'eau trie par la densité : critère (Dlourd − Deau)/(Dléger − Deau). Au-dessus de 2,5 c'est facile, sous 1,25
  c'est impossible. L'or donne 10,3 et la cassitérite 3,5 ([université d'Alaska](https://millops.community.uaf.edu/?p=1355)).
- **Écart.** Les mods lavent tout pareil. En vrai l'hématite (2,5) se trie encore bien ; la chalcopyrite (1,9, mon calcul) bien moins.
- **Verdict : refaire selon la loi**, avec la densité et la taille des grains. Un grain trop fin part avec l'eau.
- **Chez nous : en partie.** La batée tire un résultat au hasard (`shared/src/usa/mines.rs:128`, `laver`) ; rien ne trie la masse
  selon la densité. À relier à RS27 (broyer, sécher) et RM35 (sable de fer).
- **À construire.** Rigole de planches de 3 m × 30 cm, des tasseaux tous les 10 cm, pente de 5 % (~40 kg) ; table à
  secousses de 1,5 × 4 m en bois rainuré sur bielle (~250 kg) ; caisse à grille (jig) de 0,5 m³, pilonnée au pied.

<a id="b3"></a>

#### B3. Faire flotter les sulfures (flottation) — GT New Horizons, Susy-Core
- **Dans notre plan** : [MO13](02-travailler-la-matiere.md#mo13).
- **Le mod.** GTNH mélange du minerai broyé fin, du xanthate et de l'huile de pin : mousse en 8 minutes
  (`gt5-unofficial/src/main/java/gtPlusPlus/core/item/chemistry/RecipeLoaderMilling.java:236-262`). Ce sont les vrais produits :
  le xanthate rend le grain collant à l'air, l'huile de pin fait la mousse. Susy exige l'air
  (`susy-core/src/main/java/supersymmetry/api/recipes/SuSyRecipeMaps.java:721`).
- **Réalité.** Essais sur minerai de cuivre : 78 à 86 % du cuivre récupéré, concentré à 11–14 % Cu en une seule étape
  ([Springer](https://link.springer.com/article/10.1007/s40090-014-0025-5)) ; d'où plusieurs cuves à la suite.
- **Écart.** GTNH tire ensuite le métal pur de la mousse sous vide. En vrai la mousse donne un concentré de sulfure, qu'il
  faut encore griller et fondre.
- **Verdict : reprendre les vrais produits**, refaire le résultat : un concentré pesé, avec sa teneur.
- **Chez nous : manque.** Il faut le xanthate (soude, sulfure de carbone, alcool) : substances à ajouter (RS21).
- **À construire.** Cuve d'acier de 1 m³, rotor de 15 cm à 300 tr/min, tuyau d'air sous le rotor, bord qui déborde vers une
  goulotte ; ~250 kg, 1 à 2 kW (mon estimation) ; trois cuves à la suite pour dégrossir, épuiser et laver.

<a id="b4"></a>

#### B4. Trier à l'aimant — GregTech, Rankine
- **Dans notre plan** : [MO13](02-travailler-la-matiere.md#mo13), [RN51](../plan-realisme-astral/04-machines.md).
- **Le mod.** Le séparateur de GregTech donne 10 % de chance d'un peu de fer en plus, en 200 ticks à 24 EU/t
  (`gregtech-modern/.../data/recipe/generated/OreRecipeHandler.java:498`). Rankine a un magnétomètre pour chercher.
- **Réalité.** La magnétite colle à un aimant faible ; l'hématite demande un champ fort de 0,7 à 2 T
  ([911 Metallurgist](https://www.911metallurgist.com/blog/wet-magnetic-separation/)).
- **Écart.** Une chance de 10 % n'est pas une loi : dans la réalité, presque toute la magnétite libre est prise.
- **Verdict : refaire selon la loi.** La force sur un grain suit sa susceptibilité et le gradient du champ.
- **Chez nous : en partie.** Aimants et bobines sont calculés (`science/src/machine.rs:2757`, `aimanter`) ; l'attraction du fer
  est RN51. Il manque la susceptibilité de chaque minéral.
- **À construire.** Tambour de laiton de 30 × 40 cm qui tourne autour de ferrites fixes, trémie, auge d'eau (~60 kg) ;
  l'hématite attendra un électroaimant de 1 T, 200 kg de fer et de cuivre.

<a id="b5"></a>

#### B5. Griller le minerai, et faire l'acide sulfurique — GregTech, Susy-Core, GTNH
- **Dans notre plan** : [MO49](06-grande-industrie.md#mo49).
- **Le mod.** GregTech fait SO2 + O2 → SO3 en 200 ticks, puis SO3 + eau → acide en 160 ticks, sans catalyseur ni chaleur
  (`gregtech-modern/.../data/recipe/serialized/chemistry/AcidRecipes.java:36-47`). Susy a un four de grillage et demande un
  catalyseur (`susy-core/.../api/recipes/SuSyRecipeMaps.java:56`).
- **Réalité.** Le grillage chasse le soufre : 2 ZnS + 3 O2 → 2 ZnO + 2 SO2. Le SO2 devient SO3 sur de l'oxyde de vanadium
  vers 450 °C, 1 à 2 bar ; 97–98 % en trois passages, 99,5–99,8 % si l'on absorbe entre les passages
  ([NPTEL](https://archive.nptel.ac.in/content/storage2/courses/103106108/Lecture%2018.pdf)).
- **Écart.** Chez GregTech, rien ne chauffe et rien ne se perd ; en vrai, la réaction s'arrête si le gaz refroidit ou surchauffe.
- **Verdict : refaire selon la loi.** Le SO2 du grillage ne part plus en fumée : on le capte, ou il fait pluie acide et asphyxie.
- **Chez nous : en partie.** Le grillage et l'acide existent comme matières (`science/src/chimie.rs`, réaction `Grille`, et
  `acide_sulfurique` dans `science/src/substances.rs`). Manquent le SO3, le V2O5 comme catalyseur, et l'absorption (RS21).
- **À construire.** Four à sole de brique, 2 × 1 m (~2 t) ; chambre de plomb de 2 × 2 × 3 m, plaques de 3 mm (~1,1 t)
  pour l'acide ancien ; plus tard un réacteur d'acier à lits de V2O5 avec échangeur, et une tour d'absorption de 3 m.

<a id="b6"></a>

#### B6. Dissoudre le minerai, et affiner au courant — Susy-Core, GregTech, HBM
- **Dans notre plan** : [MO49](06-grande-industrie.md#mo49), [MO13](02-travailler-la-matiere.md#mo13).
- **Le mod.** Susy a l'extraction par solvant à contre-courant, dont le rendement dépend du nombre de cellules
  (`susy-core/.../multi/electric/MetaTileEntityMixerSettler.java:376-393`). GregTech électrolyse la poudre de sphalérite d'un coup
  (`gregtech-modern/.../chemistry/SeparationRecipes.java:328`).
- **Réalité.** L'acide versé sur un tas de minerai de cuivre en rend 60 à 70 % ; un minerai oxydé demande un à deux mois
  ([Wikipedia](https://en.wikipedia.org/wiki/Heap_leaching)). Puis loi de Faraday : 1 kg de cuivre demande 844 A·h. Affiner
  sous 0,35 V coûte ~0,31 kWh/kg (mon calcul) ; extraire d'une solution ~2 kWh/kg
  ([Springer](https://link.springer.com/10.1007/s11837-024-06373-0)).
- **Écart.** Électrolyser une poudre sèche ne marche pas : il faut une solution et un courant compté en ampères-heures.
- **Verdict : reprendre le contre-courant et le tas, refaire l'électrolyse par Faraday** (on la sait déjà : aluminium 17 kWh/kg).
- **Chez nous : en partie.** Le bac d'affinage existe (`science/src/exemples/fours.rs:116`). Manquent le tas arrosé et le solvant.
- **À construire.** Tas de 20 t sur argile, pompe à goutte d'acide à 1 % ; cuve de bois doublée de plomb de 1 m³, 20 anodes de
  cuivre brut de 40 × 40 × 2 cm (28 kg chacune), 1 600 A sous 0,35 V : ~1,9 kg de cuivre pur à l'heure pour 560 W.

### C. Les feux : charbon, coke, fer, acier

<a id="c1"></a>

#### C1. Charbon de bois et goudron — TerraFirmaCraft, Pyrotech, Rankine, Immersive Engineering
- **Dans notre plan** : [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md), [RS28](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** TFC : 18 h de jeu (15 min réelles) sous terre (`terrafirmacraft/.../config/ServerConfig.java:402`), puis 25 à 50 % des bûches
  deviennent charbon (`.../blockentities/BurningLogPileBlockEntity.java`). Pyrotech cuit en fosse aux murs réfractaires : 1 à
  99 % de raté selon leur tenue, et un bac sous la fosse recueille le goudron de bois
  (`pyrotech-1.12/.../tech/refractory/ModuleTechRefractoryConfig.java:67-75,148`).
- **Réalité.** Une meule de terre donne 12 à 17 % de la masse du bois en charbon ; 25 % si elle est très bien conduite
  ([FAO](https://www.fao.org/4/X6796E/X6796E05.htm), [FAO](https://www.fao.org/4/x5328e/x5328e07.htm)).
- **Écart.** TFC compte en bûches, pas en kilos ; nous, 27 % en masse (essai du jeu), un peu haut pour une meule simple.
- **Verdict : reprendre**, et recueillir le goudron : il protège le bois (pieux, poteaux, bateaux) et fait de l'étanchéité.
- **Chez nous : existe pour le charbon** (`science/src/exemples/fours.rs:89`, `meule`). Manquent le goudron recueilli (RS21) et la
  meule ratée par la fuite d'air (RS28).
- **À construire.** Meule de 3 m de diamètre : 3 t de bois, 10 cm de terre, cheminée au centre, rigole vers un pot de goudron ;
  puis four en tôle de 3 mm à deux viroles, 2 m de diamètre, ~400 kg, que l'on déplace.

<a id="c2"></a>

#### C2. Coke : la houille cuite sans air — IE, Railcraft, Rankine, HBM, Susy-Core
- **Dans notre plan** : [MO42](06-grande-industrie.md#mo42).
- **Le mod.** IE : 16 charbons → 1 coke, ou 2 blocs de houille → 1 bloc de coke et 5 seaux de créosote, en 5 minutes
  (`immersiveengineering/src/datagen/java/.../data/recipes/MultiblockRecipes.java:718-729`). Rankine a le four en ruche
  (2 400 à 4 800 ticks). HBM cokéfie aussi les restes lourds du pétrole (`hbm-s-nuclear-tech-git/.../CokerRecipes.java:33-42`).
- **Réalité.** 900 à 1 100 °C pendant 15 à 18 h pour le haut fourneau, 25 à 30 h pour la fonderie
  ([EPA](https://www.epa.gov/sites/default/files/2020-11/documents/c12s02_may08.pdf)) ; un four en ruche, lit de 60 à 90 cm,
  demande 48 à 72 h ([Wikipedia](https://en.wikipedia.org/wiki/Beehive_oven)) et rend moins de 65 % (Bureau of Mines).
- **Écart.** Cinq minutes au lieu d'un jour : avec notre accélérateur, c'est la cuisson qu'on accélère, pas la loi qu'on change.
- **Verdict : reprendre les deux fours.** Le four en ruche brûle ses gaz ; le four à récupération garde gaz de ville,
  goudron, ammoniac et benzène (la première chimie, et l'engrais : voir E7).
- **Chez nous : manque.** Pas de coke ni de pyrolyse de la houille dans `science/src/chimie.rs` ; lots RS23, RS27, RS21.
- **À construire.** Four en ruche de 3,7 m, voûte de brique réfractaire de 30 cm (~14 t), charge de 5 t, tirage par un trou en
  haut ; puis batterie de 10 chambres de 40 cm × 3 m × 6 m en silice, avec un barillet de tôle pour les gaz.

<a id="c3"></a>

#### C3. Bas fourneau et loupe martelée — TerraFirmaCraft, Pyrotech
- **Dans notre plan** : [RP45](../plan-realisme-astral/08-savoir-et-progression.md), [MO15](02-travailler-la-matiere.md#mo15).
- **Le mod.** TFC : 16 objets par étage, 3 étages au plus, une loupe de fer en 14,4 h de jeu (12 min réelles)
  (`terrafirmacraft/.../config/ServerConfig.java:456-457`). Pyrotech va plus loin : il faut marteler la loupe 16 fois (8 sur
  enclume), les étincelles mettent le feu autour, les pinces s'usent, et les cendres bouchent la tuyère
  (`pyrotech-1.12/.../tech/bloomery/ModuleTechBloomeryConfig.java:127-135,421-482`).
- **Réalité.** Le fer ne fond pas (1 538 °C) : il se réduit en éponge pleine de laitier, que le marteau chasse à chaud.
- **Écart.** Chez TFC la loupe sort propre ; chez Pyrotech elle se travaille, comme en vrai.
- **Verdict : reprendre le martelage de la loupe**, les étincelles, les pinces et les cendres, sur notre forge.
- **Chez nous : existe en partie.** Le bas fourneau marche : 80 kg d'hématite donnent 37 kg de fer en 3 h à 1 180 °C (essai du
  jeu). Mais le fer sort propre : il manque la loupe et son laitier (RP45, du minerai à la lame).
- **À construire.** Rien de neuf : la loupe est une matière « fer et laitier » que notre enclume travaille ; pinces de 60 cm
  (1,2 kg), tablier de cuir, seau d'eau.

<a id="c4"></a>

#### C4. Haut fourneau, fonte et laitier — TFC, IE, Railcraft
- **Dans notre plan** : [MO42](06-grande-industrie.md#mo42).
- **Le mod.** TFC : 5 étages, du calcaire comme fondant, tuyère qui s'use au-dessus de 400 °C
  (`terrafirmacraft/.../blockentities/BlastFurnaceBlockEntity.java:117-128`). IE et Railcraft : le fer devient acier directement,
  en 60 s chez IE, avec du laitier (`immersiveengineering/.../data/recipes/MultiblockRecipes.java`).
- **Réalité.** Le haut fourneau fait de la fonte, pas de l'acier : 4 à 5 % de carbone, coulée vers 1 500 °C, soufflée
  d'air à ~1 200 °C ([TU Delft](https://repository.tudelft.nl/file/File_4cb0be79-338c-4713-8069-afe4b0b28695)). La fonte fond
  déjà à 1 147 °C au mélange eutectique ([Total Materia](https://www.totalmateria.com/articles/the-iron-carbon-equilibrium-diagram/)).
- **Écart.** TFC fait fondre la fonte à 1 535 °C comme le fer (`terrafirmacraft/src/data/.../BuiltinItemHeat.java:255`) : 400 °C de trop.
- **Verdict : refaire selon la loi.** Fonte d'abord, acier ensuite (C5). Le laitier est un produit : granulé, il fait du ciment.
- **Chez nous : existe en partie.** La fonte à 3,6 % C à 1 570 °C est obtenue (`four_souffle`, `science/src/exemples/fours.rs:151`).
  Manquent le calcaire comme fondant, l'air chauffé par les fumées, et le laitier utile.
- **À construire.** Haut fourneau de 5 m : cuve de brique de 60 cm d'épaisseur et 1,1 m de creuset (~30 t), deux tuyères
  de cuivre à eau, trémie, trou de coulée ; deux tours à briques qui se chauffent à tour de rôle pour l'air chaud.

<a id="c5"></a>

#### C5. De la fonte à l'acier : convertisseur, arc, creuset — GregTech 6, Susy-Core, IE
- **Dans notre plan** : [MO42](06-grande-industrie.md#mo42).
- **Le mod.** GregTech 6 souffle de l'air dans le creuset pour faire l'acier
  (`gregtech6/.../tileentity/tools/MultiTileEntitySmeltery.java:107`). Susy a le cubilot, le convertisseur et le four à arc
  (`susy-core/.../api/recipes/SuSyRecipeMaps.java:292,433,488`). IE fait l'arc à 51 200 FE par lingot en 5 s, électrodes de
  graphite qui s'usent en 96 000 ticks (`immersiveengineering/.../config/IEServerConfig.java`).
- **Réalité.** Le Bessemer souffle 10 à 20 minutes ([Wikipedia](https://en.wikipedia.org/wiki/Bessemer_process)) ; l'oxygène fait
  jusqu'à 400 t en moins de 40 min à ~1 700 °C ([Wikipedia](https://en.wikipedia.org/wiki/Basic_oxygen_steelmaking)) ; l'arc demande
  ~440 kWh/t ([Wikipedia](https://en.wikipedia.org/wiki/Electric_arc_furnace)) et 1 à 3 kg d'électrode par tonne (enquête CTC-N).
- **Écart.** Dans ces mods, personne ne compte le carbone : l'acier est une recette. En vrai, on le brûle et on s'arrête à temps.
- **Verdict : reprendre le soufflage, refaire le bilan de carbone** (notre noyau sait déjà oxyder : réactions `Flamme` et `Braise`).
- **Chez nous : en partie.** Le four à réverbère affine la fonte (`science/src/exemples/fours.rs:161`). Manquent le convertisseur,
  le four à arc (électrodes : `science/src/machine.rs:1568`) et l'acier fondu dans un creuset fermé.
- **À construire.** Convertisseur à bascule de 500 kg : tôle de 20 mm doublée de brique (~1,2 t), fond à tuyères, sur tourillons,
  soufflé à 1,5 bar par une machine à vapeur de 15 kW ; four à arc de 50 kg, 3 électrodes de 5 cm, 100 kW.

### D. Travailler le métal chaud

<a id="d1"></a>

#### D1. Chauffer, et lire la température à la couleur — TerraFirmaCraft, Pyrotech
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15).
- **Le mod.** TFC : le soufflet fait monter le feu de 4 °C par tick, +600 °C au plus ; la pluie le baisse de 300 °C
  (`terrafirmacraft/.../component/heat/HeatCapability.java:161,175-190`). La couleur du métal dit sa température (rouge vif
  730–930 °C, jaune 1 100–1 300, blanc au-delà de 1 400). Une pièce qui a plus de métal change plus lentement de température.
- **Réalité.** La pièce refroidit surtout par rayonnement (∝ T⁴) à haute température, puis par l'air ; une tige fine refroidit bien
  plus vite qu'un bloc. Le forgeron lit la couleur depuis toujours.
- **Écart.** Chez TFC, une pièce perd autant de degrés par seconde à 1 400 °C qu'à 100 °C, et sa forme ne compte pas.
- **Verdict : reprendre les couleurs, garder notre loi.**
- **Chez nous : existe**, mieux que le mod : inertie par la masse, air, couleurs, brûlure du métal trop chaud
  (`shared/src/forge.rs`, `chauffer` 68, `inertie` 64, `couleur` 121, `brule` 60).
- **À construire.** Rien. À ajouter : la pluie sur une pièce chaude, et l'étincelle blanche du fer qui brûle (signal à l'œil).

<a id="d2"></a>

#### D2. L'enclume à coups : étirer, refouler, plier, percer — TerraFirmaCraft, GregTech 6, Pyrotech
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15), [RP45](../plan-realisme-astral/08-savoir-et-progression.md).
- **Le mod.** TFC demande d'atteindre une valeur de 0 à 150 par des coups : −3, −6, −9, −15 (étirer), +2 (percer), +7
  (plier), +13 (refouler), +16 (rétrécir) ; si l'on dépasse, la pièce est perdue
  (`terrafirmacraft/.../component/forge/ForgeStep.java:24-35`). GregTech 6 ajoute la fatigue du forgeron et l'enclume qui s'use
  (`gregtech6/.../tileentity/tools/MultiTileEntityAnvil.java:65,122`).
- **Réalité.** On forge l'acier au carbone vers 1 230 °C ([Wikipedia](https://en.wikipedia.org/wiki/Forging_temperature)) ; le coup
  déplace la matière sans en créer. Étirer allonge, refouler épaissit.
- **Écart.** Le nombre à atteindre ne ressemble à rien ; la pièce ne change jamais de forme à l'écran.
- **Verdict : refaire selon la loi.** Chaque coup déplace des cases de matière chaude : étirer pousse vers les bouts,
  refouler vers le bas, plier tourne autour de l'arête de l'enclume, percer enlève. Le volume est gardé, la pièce trop froide
  fend. On suit le fantôme du schéma, et c'est une vraie « première pièce faite main ».
- **Chez nous : en partie.** La force du coup et l'affûtage existent (`shared/src/forge.rs:55`, `coup`), mais on répare seulement :
  on ne forge pas une forme (RP45, du minerai à la lame ; RD14, état d'un métal).
- **À construire.** Enclume d'acier de 60 kg à bigorne et trou carré, billot de chêne, marteaux de 1 et 4 kg, pinces, étau à pied.

<a id="d3"></a>

#### D3. Souder à la forge, tremper, revenir, recuire — TerraFirmaCraft, GregTech
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15), [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** TFC soude deux pièces si elles sont à 0,8 fois la fusion, avec un fondant
  (`terrafirmacraft/src/data/.../BuiltinItemHeat.java:256`). Il n'a pas de trempe ; GregTech refroidit seulement les lingots
  sortis du four électrique dans un « congélateur » (`gregtech-modern/.../generated/MaterialRecipeHandler.java:238`).
- **Réalité.** La soudure à la forge se fait entre 50 et 90 % de la température de fusion
  ([TWI](https://www.twi-global.com/technical-knowledge/faqs/what-is-forge-welding)).
  La trempe durcit l'acier au-dessus de 727 °C, le revenu le rend tenace : paille à 230 °C, bleu à 288–297 °C
  ([manuel Navy](https://navyaviation.tpub.com/14315/Table-6-2-Color-Chart-For-Various-Tempering-Temperatures-Of-Carbon-Steel-251.html)).
- **Écart.** Un seul seuil pour souder, et rien ne change dans le métal quand il refroidit vite ou lentement.
- **Verdict : reprendre la soudure**, notre trempe est meilleure.
- **Chez nous : existe pour la trempe et le revenu** : quatre bains, dureté de 18 à 65 HRC (`shared/src/forge.rs:83,98,106`).
  Manquent la soudure de deux pièces (fondant, propreté, coup) et le recuit qui ramène la ductilité après l'étirage.
- **À construire.** Un bac à huile de 30 L, un bac à eau, du borax ou du sable fin en fondant.

<a id="d4"></a>

#### D4. Creuset et alliages pesés — GregTech 6, TFC, Project Rankine, Tinkers' Construct
- **Dans notre plan** : [MO14](02-travailler-la-matiere.md#mo14), [RD14](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** GregTech 6 est le plus juste vu : il pèse la paroi et le contenu, mélange les températures au prorata des
  masses, laisse fondre un seul métal solide dans le liquide, et perce le creuset au-dessus de 1,25 fois la fusion de sa
  propre matière (`gregtech6/.../tileentity/tools/MultiTileEntitySmeltery.java:194-246,286-333`). Rankine définit 49 alliages
  par fourchettes de pourcentages, et leurs propriétés viennent de chaque élément
  (`project-rankine/.../recipe/AbstractAlloyingRecipe.java:118-136`). TFC : bronze 88–92 % Cu et 8–12 % Sn. Tinkers' invente ses fusions
  (fer 1 100, tungstène 1 250 °C, `tinkersconstruct/.../fluids/TinkerFluids.java`) ; le vrai fer fond à 1 538 °C.
- **Réalité.** Le creuset se refroidit quand on y verse du froid : Σ m·c·T se conserve, plus la chaleur de fusion.
- **Verdict : reprendre GregTech 6 et Rankine**, avec nos masses, nos kelvins et notre diagramme de phases.
- **Chez nous : existe en grande partie** : alliages par composition (`shared/src/science.rs:316`, `alliage`), fusion des mélanges
  (`science/src/chimie.rs:582`, `diagramme` 313), creuset (`science/src/exemples/fours.rs:50`). Il manque l'usure et la casse du
  creuset, et l'écume qu'on ôte (laitier, oxydes) — RD14.
- **À construire.** Creuset de graphite et d'argile de 5 L (~6 kg), pinces à creuset, louche à écumer.

<a id="d5"></a>

#### D5. Couler dans un moule — Tinkers' Construct, GregTech 6, TFC, HBM
- **Dans notre plan** : [MO14](02-travailler-la-matiere.md#mo14).
- **Le mod.** Tinkers' : robinet, rigole, table et bassin, moules en sable (un coup) ou en métal ; temps ∝ (T+300)^0,585 × √volume
  (`tinkersconstruct/.../recipe/melting/IMeltingRecipe.java:78-106`). GregTech 6 : un moule de 5 × 5 cases creusé soi-même au
  ciseau, et la forme creusée dit la pièce (`gregtech6/.../tools/MultiTileEntityMold.java:75,160`).
- **Réalité.** Loi de Chvorinov : le temps de prise suit (volume/surface)², donc un bloc massif prend bien plus longtemps
  qu'une plaque ([Wikipedia](https://en.wikipedia.org/wiki/Chvorinov%27s_rule)).
- **Écart.** Chez Tinkers', épaisseur et moule ne comptent pas ; chez GregTech 6, la forme compte, comme chez nous.
- **Verdict : reprendre le moule creusé** de GregTech 6, et la loi de Chvorinov ; coulée trop froide = pièce incomplète.
- **Chez nous : en partie.** Le moule et la coulée existent (`science/src/exemples/fours.rs:57,166`), mais le métal coulé ne prend
  pas encore la forme du moule (c'est dans notre liste « manque encore »).
- **À construire.** Châssis de bois en deux moitiés, sable humide à l'argile, modèle en bois, évents ; moule d'acier pour la série.

<a id="d6"></a>

#### D6. Coulée continue et laminage — Susy-Core, HBM
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15), [MO42](06-grande-industrie.md#mo42).
- **Le mod.** Susy fait avancer un « brin » avec épaisseur, largeur, matière et température, puis une cage divise l'épaisseur
  et élargit d'autant (`susy-core/.../strand/MetaTileEntityRollingMill.java:41-53`), puis une cisaille volante coupe. HBM coule
  par 9 moules, avec de l'eau qui devient vapeur (`hbm-s-nuclear-tech-git/.../machine/TileEntityMachineStrandCaster.java:82,139`).
- **Réalité.** On réchauffe la brame vers 1 200–1 280 °C et on finit le laminage vers 900 °C
  ([brevet](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/11326237)).
- **Écart.** En vrai, le volume gardé va surtout dans la longueur : la barre s'allonge, elle ne s'élargit presque pas.
- **Verdict : refaire selon la loi** : épaisseur ÷ 1,3, longueur × 1,3, largeur presque constante ; l'effort suit la largeur et la
  résistance à chaud, et la barre se refroidit entre les cages.
- **Chez nous : manque** (RN43 : laminoir, presse, tréfilage). Le rouleau existe comme pièce tournante.
- **À construire.** Laminoir à deux cylindres de fonte Ø 30 × 60 cm (330 kg chacun), bâti de fonte à vis de serrage (~3 t), roue à
  eau ou machine à vapeur de 10 kW ; il fait le fer plat, la tôle, le rail de 8 kg/m.

### E. Les matières qu'on fabrique

<a id="e1"></a>

#### E1. Verre : souffler, rouler, couler, recuire — TerraFirmaCraft, HBM
- **Dans notre plan** : [MO43](06-grande-industrie.md#mo43).
- **Le mod.** TFC souffle à la canne avec six gestes (souffler, rouler, étirer, pincer, aplatir, scier), colore avec des
  poudres de minerai, et coule dans une table ou un bassin (`terrafirmacraft/.../common/items/GlassBlowpipeItem.java`).
- **Réalité.** Le verre sodocalcique fond vers 1 500 °C et se recuit vers 550 °C, puis descend lentement,
  sinon il se fend tout seul ([Wikipedia](https://en.wikipedia.org/wiki/Soda%E2%80%93lime_glass),
  [IEEE](https://technav.ieee.org/topic/glass-manufacturing/)).
- **Écart.** TFC ne recuit pas : sa bouteille sort de la canne et sert aussitôt.
- **Verdict : reprendre les gestes de TFC**, et ajouter le recuit.
- **Chez nous : existe pour le four** (verre obtenu à 1 270 °C avec soude et chaux, essai du jeu). Manquent la canne, les gestes et
  l'arche à recuire.
- **À construire.** Canne d'acier creuse de 1,4 m (1,2 kg), marbre de fer, pinces, ciseaux ; arche de brique de 1 m à feu réglable.

<a id="e2"></a>

#### E2. Chaux, ciment, béton — Immersive Industry, Susy-Core, IE, GregTech
- **Dans notre plan** : [MO43](06-grande-industrie.md#mo43), [RS26](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** Immersive Industry a un four tournant et un four à sole mobile (`immersiveindustry/.../content/rotarykiln/`,
  `.../content/carkiln/`) ; Susy a le four tournant et l'agglomération. IE : béton = 2 sable, 1 gravier, 1 argile et un demi-seau
  d'eau, qui prend tout de suite.
- **Réalité.** Le clinker se cuit à 1 400–1 450 °C, pour 3,6 GJ par tonne et ~0,6 t de CO2 par tonne de ciment
  ([AIE](https://www.iea.org/energy-system/industry/cement)). Le béton a 60 à 75 % de sa force en 7 jours et le reste à 28
  ([brevet](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/9783457)).
- **Écart.** Un béton sans ciment (IE) ne tient rien ; un béton qui prend en un tic n'existe pas.
- **Verdict : refaire selon la loi** : ciment au calcaire et à l'argile, trop d'eau = béton faible, prise dans le temps réel.
- **Chez nous : en partie.** Le four à chaux marche (¾ de la chaux en 5 h, `science/src/exemples/fours.rs:158`) ; la « prise de la
  chaux » est dans notre liste « manque encore » (RS26, mortier). Le clinker manque (RS21).
- **À construire.** Four tournant de tôle Ø 1,2 × 12 m, doublé de brique, pente de 3 %, 2 tours par minute (~25 t, moteur de 7 kW),
  bruleur au bout bas ; broyeur à boulets (B1) pour le clinker et 5 % de gypse ; bétonnière de 200 L.

<a id="e3"></a>

#### E3. Briques et réfractaires — TerraFirmaCraft, Immersive Industry, Pyrotech, Project Rankine
- **Dans notre plan** : [MO43](06-grande-industrie.md#mo43), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** TFC cuit la poterie en fosse, 7 200 ticks à 1 400 °C (`terrafirmacraft/.../config/ServerConfig.java:406-407`).
  Immersive Industry cuit les briques en four à sole mobile (`immersiveindustry/.../recipes/kiln/brick.json`). Rankine trouve
  l'argile réfractaire sous la houille (`project-rankine/.../init/Config.java:615-616`), ce qui est vrai.
- **Réalité.** La brique se cuit à 875–900 °C tenus ~6 h, après quatre à cinq jours de feu de bois
  ([FAO](https://www.fao.org/4/S1250E/S1250E07.htm)).
- **Écart.** TFC chauffe une fosse à 1 400 °C : trop pour de la terre cuite ordinaire, qui coulerait.
- **Verdict : reprendre** l'argile réfractaire sous la houille, et le réfractaire qui lâche s'il est dépassé (Pyrotech).
- **Chez nous : en partie.** Briques et cuisson existent (RS27 pour cuire les terres). Manquent alumine et magnésie (RS21), et le
  réfractaire qui s'use sous la chaleur.
- **À construire.** Four à sole mobile : chariot de brique de 1,5 × 3 m sur rails, voûte de 2 m, feux sur les côtés (~20 t) ;
  moule à brique de bois à 4 cases, 2 kg d'argile par brique.

<a id="e4"></a>

#### E4. Papier — TerraFirmaCraft, Project Rankine
- **Dans notre plan** : [MO83](10-savoir-et-metiers.md#mo83).
- **Le mod.** TFC trempe des bandes de papyrus (`terrafirmacraft/.../recipe/barrel/soaked_papyrus_strip.json`), les tisse, les gratte.
  Rankine mêle sciure, eau et argile (`project-rankine/.../recipes/pulp.json`), et cuit une vraie pâte kraft (`.../pulp_kraft.json`).
- **Réalité.** La pâte kraft cuit les copeaux 2 h à 170–176 °C dans la soude et le sulfure, et garde ~50 % du bois
  ([Wikipedia](https://en.wikipedia.org/wiki/Kraft_process)). Avant elle, les chiffons pilonnés dans l'eau.
- **Écart.** Les mods sautent la cuve d'eau et la toile, où la feuille se forme.
- **Verdict : reprendre** : chiffons d'abord, bois ensuite.
- **Chez nous : en partie.** La matière papier existe ; le procédé manque (RS27, sécher et presser).
- **À construire.** Pilon à eau à 4 marteaux de bois, cuve de 200 L, forme de bois et laiton (50 × 65 cm), presse à vis,
  feutres ; plus tard un autoclave d'acier de 2 m³ à 8 bar.

<a id="e5"></a>

#### E5. Caoutchouc et vulcanisation — Industrial Foregoing, GregTech, Susy-Core
- **Dans notre plan** : [MO48](06-grande-industrie.md#mo48).
- **Le mod.** Industrial Foregoing saigne les arbres, sèche le latex et en fait du caoutchouc
  (`industrial-foregoing/.../config/machine/core/LatexProcessingUnitConfig.java`). GregTech mélange 9 de caoutchouc brut
  avec 1 de soufre (`gregtech-modern/.../chemistry/PolymerRecipes.java:358-361`). Susy presse et cuit avec un catalyseur, c'est-à-
  dire un accélérateur (`susy-core/.../api/recipes/SuSyRecipeMaps.java:52`).
- **Réalité.** On vulcanise à 140–150 °C, en 10 à 30 min avec un accélérateur ([étude](https://www.mdpi.com/2073-4360/16/7/876)),
  en heures avec le soufre seul. L'ébonite contient 25 % de soufre ou plus ([Wikipedia](https://en.wikipedia.org/wiki/Ebonite)).
- **Écart.** 1 pour 9, soit 10 % : trop de soufre pour un joint souple, trop peu pour l'ébonite.
- **Verdict : refaire selon la loi** : la dose de soufre règle la dureté, du joint souple à l'ébonite (isolant de prises).
- **Chez nous : en partie.** Le caoutchouc est une matière, mais sans saignée, ni séchage, ni soufre (RS21) ; une presse à pneus existe.
- **À construire.** Godet de saignée et couteau, cuves de bois, laminoir à crêpe (2 cylindres Ø 15 cm), presse chauffante de 1 t.

<a id="e6"></a>

#### E6. Plastiques — Immersive Engineering, GregTech, PneumaticCraft, Immersive Petroleum
- **Dans notre plan** : [MO48](06-grande-industrie.md#mo48).
- **Le mod.** IE fait une vraie bakélite : éthanol → acétaldéhyde, puis créosote → résine phénolique
  (`immersiveengineering/.../data/recipes/MultiblockRecipes.java:649`). GregTech a polyéthylène, styrène et butadiène. Immersive
  Petroleum transforme 100 de gaz en 2 000 de plastique (`immersivepetroleum/.../recipes/hydrotreater/pneumaticcraft_plastic.json`).
- **Réalité.** Polyéthylène basse densité : 100 à 400 MPa et 150 à 350 °C ; haute densité : 5 à 80 bar seulement
  ([brevet](https://image-ppubs.uspto.gov/dirsearch-public/print/downloadPdf/12157781)).
- **Écart.** Chez IP, 100 mB de gaz donnent 2 000 mB de plastique, vingt fois le volume : la matière est créée.
- **Verdict : bakélite d'abord** (phénol du goudron de C2, formol, presse chaude), polyéthylène ensuite ; conserver la masse.
- **Chez nous : manque** (« plastiques » dans notre liste ; RS21). Sans eux, pas de bonnes isolations ni de tuyaux légers.
- **À construire.** Presse à bakélite de 5 t, moules d'acier chauffés à 170 °C ; puis réacteur d'acier à 80 bar de 50 L.

<a id="e7"></a>

#### E7. Engrais et ammoniac — GregTech, Immersive Engineering
- **Dans notre plan** : [MO49](06-grande-industrie.md#mo49), [RV40](../plan-realisme-astral/06-vivant.md).
- **Le mod.** GregTech fait N + 3 H → NH3 sans catalyseur ni pression, en 320 ticks
  (`gregtech-modern/.../chemistry/AcidRecipes.java:67-72`). IE dose ses engrais : salpêtre ×1,2, laitier ×1,3, soufre ×1,1.
- **Réalité.** Haber-Bosch : 150 à 300 bar, 400 à 500 °C, catalyseur de fer
  ([CCNUCC](https://unfccc.int/sites/default/files/resource/A6.4._PMM006_Supplementary_Information.pdf)) ; 41 GJ par tonne en
  moyenne, 28 au mieux ([AIE](https://www.iea.org/reports/ammonia-technology-roadmap/executive-summary)).
- **Écart.** GregTech respecte les atomes mais pas la pression ni la chaleur ; le laitier de phosphore (IE) est un vrai engrais.
- **Verdict : refaire selon la loi**, en commençant par l'ammoniac du four à coke (C2), le fumier et le salpêtre des caves.
- **Chez nous : manque** (ni NH3 ni nitrates, RS21) ; nos champs ont de vraies terres, donc l'engrais servira tout de suite.
- **À construire.** Plus tard : tube de synthèse d'acier épais Ø 20 cm × 3 m (~600 kg), compresseur à étages de 30 kW.

<a id="e8"></a>

#### E8. Sel : évaporer la mer et le désert — Susy-Core, Mekanism, Project Rankine
- **Dans notre plan** : [RM34](../plan-realisme-astral/07-monde.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** Susy chauffe un bassin avec 50 J par tic et par case, soit 1 000 W/m², la vraie valeur de midi
  (`susy-core/.../multi/electric/MetaTileEntityEvaporationPool.java:67-68`). Mekanism fait une tour chauffée dont la perte suit
  la racine de l'écart de température (`mekanism/.../content/evaporation/EvaporationMultiblockData.java:262`). Rankine donne des
  sels différents selon le lieu : mer, rivière, désert, grotte.
- **Réalité.** Évaporer l'eau demande ~2,45 MJ/kg ; à 1 000 W/m² de soleil, 1 m² sort au mieux ~1,5 kg par heure
  (mon calcul). Une mer à 35 g/L laisse 35 g de sel par litre, et pas que du sel de table.
- **Verdict : reprendre Susy et Rankine**, avec le vrai soleil du lieu et les sels dans leur ordre de dépôt (gypse, sel, puis
  magnésium).
- **Chez nous : en partie.** Une flaque s'évapore déjà (`server/src/eaux.rs`, en cours dans une autre session) et le vrai soleil
  existe (`server/src/science.rs:1009`). Manquent le marais salant et les différents sels laissés au fond.
- **À construire.** Bassins d'argile de 10 × 10 m et 15 cm de profondeur, écluses de bois, râteau ; ou chaudron de tôle au feu.

### F. Le pétrole

<a id="f1"></a>

#### F1. Un réservoir sous pression qui baisse — Immersive Petroleum, BuildCraft, Magneticraft, HBM
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44), [RM34](../plan-realisme-astral/07-monde.md).
- **Le mod.** IP : tant que le gisement est plus d'à moitié plein, le pétrole jaillit seul, 15 à 2 500 mB par tick selon la
  pression ; ensuite il faut pomper, et il reste un filet de 6 mB (`immersivepetroleum/.../api/reservoir/Reservoir.java:20-23,238`).
  Un puits ouvert sous pression éclabousse tout (`.../WellTileEntity.java`). BuildCraft fait une poche ronde de 4 à 16 blocs et
  un jet de 6 à 20 blocs (`buildcraft/.../generation/OilGenerator.java:151-240`). Magneticraft met de vrais blocs de pétrole.
- **Réalité.** Environ 10 % du gisement sort tout seul, 20 à 40 % avec de l'eau injectée, 30 à 60 % avec les méthodes avancées
  ([DOE](https://www.energy.gov/fecm/enhanced-oil-recovery)). Le pétrole est dans les pores de la roche, pas dans une grotte.
- **Écart.** Chez IP, la pression tombe à zéro quand la moitié est sortie ; en vrai ~10 % sort seul, et elle baisse d'abord près du puits.
- **Verdict : refaire selon la loi** : roche poreuse, perméabilité, pression ; eau injectée pour repousser le reste.
- **Chez nous : en partie.** Les lois du pétrole sont prêtes dans `science/src/nappe.rs` et les vrais champs existent
  (`shared/src/planete/gisements.rs`) ; l'épuisement est RM34. Le derrick d'aujourd'hui sort 10 L toutes les 36 minutes, réglées
  d'avance (`shared/src/usa/machines.rs:194`) : à relier à un vrai réservoir.
- **À construire.** Rien de neuf : le puits de F2.

<a id="f2"></a>

#### F2. Forer, tuber, pomper : derrick et chevalet — Immersive Petroleum, PneumaticCraft, HBM
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44), [RM41](../plan-realisme-astral/07-monde.md).
- **Le mod.** IP fore avec un derrick qui coûte 125 mB de béton et 125 mB d'eau par longueur de tube, à 512 FE/t
  (`immersivepetroleum/.../multiblocks/logic/DerrickLogic.java`, `.../common/cfg/IPServerConfig.java`) ; le tube est donc
  cimenté, comme en vrai. Le chevalet pompe 15 mB par tick. PneumaticCraft fait monter le pétrole à l'air comprimé. HBM
  injecte de l'eau sous pression et abîme le terrain à 75 blocs alentour.
- **Réalité.** Sans boue lourde dans le trou, la pression du gisement fait sauter le forage : la boue pèse plus que le
  pétrole et garde le trou ouvert. Le chevalet tire une tige qui fait monter un piston au fond, course par course.
- **Écart.** Dans IP, le tube descend tout seul ; en vrai, il faut ajouter chaque tige de 9 m à la main, au treuil.
- **Verdict : reprendre le ciment et la boue**, refaire le chevalet avec notre pompe à tige (RN10 fait).
- **Chez nous : en partie.** Pompes et clapets existent, la foreuse est RM41.
- **À construire.** Derrick de bois de 20 m (3 t), table de rotation, trépan à molettes de 20 cm (30 kg), tiges d'acier de 9 m
  (150 kg), pompe à boue de 10 kW, sac de bentonite ; chevalet d'acier de 3 t, balancier de 6 m, moteur de 7 kW.

<a id="f3"></a>

#### F3. Distiller le brut : la tour à plateaux — Immersive Petroleum, GregTech, PneumaticCraft, HBM, BuildCraft
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44), [RD16](../plan-realisme-astral/03-matieres-et-chaleur.md).
- **Le mod.** IP sort de 60 mB de brut 15 de naphta, 20 de kérosène, 30 de gazole soufré et 10 de lubrifiant, soit 75 pour 60,
  plus 7 % de chance d'un bitume (`immersivepetroleum/.../recipe/distillationtower/oil.json`). PneumaticCraft tire 4 produits
  si la base dépasse 100 °C. HBM : 50 lourd, 25 naphta, 15 léger, 10 gaz
  (`hbm-s-nuclear-tech-git/.../recipes/RefineryRecipes.java:26-42`), masse gardée. BuildCraft chauffe le brut avec le produit
  sortant (échangeur à contre-courant, `buildcraft/.../BCEnergyRecipes.java`).
- **Réalité.** Chaque produit sort à sa hauteur, à sa température : naphta 30–200 °C, kérosène 150–275 °C ; jamais plus de
  370–380 °C en bas, sinon le brut se brise ([ABB](https://new.abb.com/oil-and-gas/production-book/refining)). Une raffinerie
  américaine tire ~45 gallons de produits de 42 gallons de brut, car ils sont moins denses
  ([EIA](https://www.eia.gov/energyexplained/oil-and-petroleum-products/refining-crude-oil-inputs-and-outputs.php)).
- **Écart.** IP crée un quart de volume en plus (en vrai ~6 %) ; PneumaticCraft ne chauffe qu'à 100 °C (le naphta, pas le gazole).
- **Verdict : refaire selon la loi** : plateaux, température par étage, masse gardée ; l'échangeur de BuildCraft est la bonne idée.
- **Chez nous : manque** (« pétrole distillé » ; RS21). Le condenseur et l'ébullition existent pour l'eau seulement.
- **À construire.** Alambic de cuivre de 50 L d'abord (kérosène pour les lampes) ; puis colonne d'acier Ø 30 cm × 4 m, 10
  plateaux à clapets (~135 kg), four à brut à tubes, échangeur, condenseur à eau, bacs à côté.

<a id="f4"></a>

#### F4. Briser les grosses molécules, ôter le soufre, brûler le gaz — IP, GregTech, HBM, PneumaticCraft
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44), [MO48](06-grande-industrie.md#mo48).
- **Le mod.** IP craque 1 500 de naphta et 500 d'eau en 2 000 de gaz, ôte le soufre avec de l'eau (en vrai, de
  l'hydrogène), et a une torchère pour brûler ce qui reste. GregTech ajoute H2S et vapocraquage
  (`gregtech-modern/.../chemistry/PetrochemRecipes.java:35-212`).
  PneumaticCraft craque à 300 °C.
- **Réalité.** Le vapocraquage se fait vers 850 °C ([Wikipedia](https://en.wikipedia.org/wiki/Steam_cracking)) ; il donne
  l'éthylène (plastiques). Le soufre du gazole sort en H2S, puis en soufre solide, et fait de l'acide (B5).
- **Écart.** 300 °C ne brise rien : à cette chaleur on sépare seulement.
- **Verdict : refaire selon la loi.** Le gaz qui dépasse, on le brûle en haut d'une torche ou on le garde en cloche (RN37).
- **Chez nous : manque** (RS21). Le ballon de gaz existe (RN39 fait) ; la torche est un simple brûleur.
- **À construire.** Four à tubes de 2 m (acier inox, à ajouter aux matières), trempe à eau ; torche de 12 m, tuyau de 10 cm ;
  cloche à gaz de 50 m³ dans une cuve d'eau.

### G. La vapeur

<a id="g1"></a>

#### G1. La chaudière : chauffer longtemps, garder l'eau, ôter le tartre — Railcraft, GregTech 6, Industrial Renewal
- **Dans notre plan** : [RN47](../plan-realisme-astral/04-machines.md), [MO10](01-mecanique.md#mo10).
- **Le mod.** Railcraft monte lentement, 0,05 °C par pas, jusqu'à 500 °C en basse pression et 1 000 en haute ; un seau d'eau donne
  160 seaux de vapeur ; verser de l'eau dans une chaudière vide et brûlante la fait sauter
  (`railcraft/.../material/steam/SteamConstants.java`, `SteamBoiler.java:58-61`). GregTech 6 : avec de l'eau non distillée le
  tartre mange jusqu'à la moitié du rendement ; on le gratte au ciseau, et la chaudière saute si le manomètre est haut
  (`gregtech6/.../converters/MultiTileEntityBoilerTank.java:106,119-121`).
- **Réalité.** 0,8 mm de tartre ordinaire coûte 2 % de combustible, 7 % s'il contient fer et silice
  ([DOE](https://www.energy.gov/sites/prod/files/2014/05/f16/steam7_surfaces.pdf)). Une chaudière au gaz bien réglée rend 76 à
  85 % selon la chaleur des fumées ([DOE](https://www.energy.gov/sites/prod/files/2014/05/f16/steam4_boiler_efficiency.pdf)).
  À 1 bar, 1 kg d'eau fait ~1 700 L de vapeur : dix fois plus que dans Railcraft.
- **Écart.** Le tartre pèse trop dans le rendement, mais pas assez dans le danger : en vrai, il fait surchauffer puis percer le tube.
- **Verdict : reprendre la mise en chauffe, le tartre et l'eau froide qui fait tout sauter.**
- **Chez nous : en partie.** Chaudière et vapeur vraies (`science/src/exemples.rs:268`, `science/src/eau.rs`), et un ballon éclate
  quand la pression dépasse sa tenue. Manquent le tartre (eau de rivière calcaire), la soupape réglée et le verre de niveau
  (RN47, RN53).
- **À construire.** Chaudière à tubes de fumée Ø 1,5 × 5 m, tôle de 12 mm (2,5 t) et 60 tubes (1,1 t), 6 à 7 t d'eau ; foyer
  de brique, soupape à levier et poids, manomètre à tube courbe, verre de niveau, deux pompes d'eau.

<a id="g2"></a>

#### G2. Détendre la vapeur : piston, turbine, surchauffe — GregTech 6, Electrical Age, GTNH, NuclearCraft
- **Dans notre plan** : [RN47](../plan-realisme-astral/04-machines.md), [MO46](06-grande-industrie.md#mo46).
- **Le mod.** La machine à piston de GregTech 6 rend 80 % de la vapeur en vapeur usée
  (`gregtech6/.../converters/MultiTileEntityEngineSteam.java:58,104`). Electrical Age : rendement en cos³ autour de 80 % de la vitesse
  maximale, et une turbine à gaz qu'il faut lancer avec un moteur
  (`electricalage/src/main/kotlin/mods/eln/mechanical/Turbines.kt`). GTNH : rendement plein au débit optimal, qui tombe
  quand le débit s'en écarte (`gt5-unofficial/.../turbines/MTELargeTurbineSteam.java:172-180`).
- **Réalité.** Rendement au plus 1 − Tfroid/Tchaud : 450 °C vers 30 °C, 58 %. Une centrale au charbon rend 33 % en moyenne
  mondiale, 47,5 % au mieux (GE, « Supercritical thinking », ge.com/news/reports). Newcomen faisait 0,5 %, Watt 3,7 %
  ([université de Southampton](https://eprints.soton.ac.uk/499736/1/JPE_23_0043.R2_Proof_hi.pdf)).
- **Écart.** Aucun de ces mods ne part des températures : le rendement est un réglage.
- **Verdict : refaire selon la loi**, et garder la forme de GTNH (un seul débit idéal) comme résultat, pas comme règle.
- **Chez nous : en partie.** La machine à vapeur tourne à 72–81 tr/min sous 3 bar (`science/src/exemples.rs:377`) ; RN47 apporte la
  surchauffe et le condenseur. Une turbine à vapeur rapide manque.
- **À construire.** Surchauffeur : serpentin d'acier de 20 m dans le foyer ; turbine à action : roue d'acier Ø 30 cm à godets,
  4 tuyères, 10 000 tr/min, réducteur 10:1 ; machine à piston à double effet, cylindre Ø 20 cm × 40 cm.

<a id="g3"></a>

#### G3. Rendre l'eau froide : condenseur, tour, sel fondu — MCT, Immersive Industry, Industrial Renewal
- **Dans notre plan** : [MO46](06-grande-industrie.md#mo46), [MO47](06-grande-industrie.md#mo47), [RN47](../plan-realisme-astral/04-machines.md).
- **Le mod.** La tour d'Immersive Technology refroidit mieux en pays froid, moins bien en pays humide
  (`mct-immersive-technology/.../core/config/ServerConfig.java:121-122`). Immersive Industry chauffe un sel fondu qui porte la
  chaleur aux chaudières, et qui se fige après 2 minutes d'arrêt (`immersiveindustry/.../IIConfig.java:135-141`). Industrial
  Renewal rend 98 % de l'eau d'un cinquième de la vapeur.
- **Réalité.** Le condenseur fait le vide et rend l'eau, mais il faut évacuer ~2 kWh de chaleur par kWh produit (à 33 %) ;
  par évaporation seule, ~3 L d'eau par kWh (mon calcul). Une tour à miroirs atteint 565 °C avec du sel
  ([Wikipedia](https://en.wikipedia.org/wiki/Concentrated_solar_power)).
- **Écart.** Dans les mods, l'eau revient, mais le froid est gratuit.
- **Verdict : reprendre la tour qui dépend du climat** (nos températures et humidités réelles existent).
- **Chez nous : manque** (RN47). La rivière comme source froide est notre meilleure carte.
- **À construire.** Condenseur à surface : 60 tubes de laiton de 2 cm × 1 m dans une caisse de fonte (~200 kg), pompe à air ;
  tour de bois de 3 × 3 × 6 m, lattes, bac ; ou un tuyau dans la rivière.

### H. L'électricité

<a id="h1"></a>

#### H1. Le calcul du réseau : tension, courant, perte — Electrical Age, Electrodynamics, IE, GregTech, ElectriCraft
- **Dans notre plan** : rien, voir le verdict.
- **Le mod.** Trois familles :
  - Le vrai calcul nodal : Electrical Age résout des matrices (100 nœuds au plus par morceau, 50 pas par tic,
    `electrical-age-rewired/src/main/java/mods/eln/sim/mna/RootSystem.java:26`).
  - La résistance vraie : Electrodynamics prend les résistivités du cuivre, de l'argent, de l'or, du fer et de l'étain, 2,75 m de
    fil par bloc, et perd I²R (`electrodynamics/.../subtype/SubtypeWire.java:1107-1118`, `.../network/type/ElectricNetwork.java:278-289`).
  - Les faux modèles : IE perd 1,25 % par 16 blocs de cuivre, quelle que soit la charge (`immersiveengineering/.../IEServerConfig.java:54-64`) ;
    GregTech enlève des volts par bloc sans regarder le courant (`gregtech-modern/.../cable/EnergyNetHandler.java:60-110`) ; ElectriCraft
    de même (`electricraft/Network/WirePath.java`).
- **Réalité.** Perte = R·I² et R = ρL/S. Un fil de cuivre de 16 mm² fait 1,05 Ω/km : porter 1 kW sous 230 V sur un kilomètre
  aller et retour perd ~40 W (4 %) ; sous 20 kV, presque rien (mes calculs). Le réseau américain perd ~5 %
  ([EIA](https://www.eia.gov/tools/faqs/faq.php?id=105&t=3)).
- **Écart.** IE fait payer autant une lampe et une fonderie ; GregTech punit la distance, jamais le courant.
- **Verdict : garder le nôtre.** Notre circuit nodal est du niveau d'Electrical Age, et nos câbles ont une vraie section.
- **Chez nous : existe**, le meilleur vu dans ce thème : calcul nodal (`server/src/science.rs:634`, `science/src/machine.rs:2310`),
  chaleur des fils, diodes, transistors, transformateurs (RN14, RN23, RN24 faits). Le réseau loin des joueurs est RT33.
- **À construire.** Rien. Reprendre d'Electrical Age l'idée d'importer un montage dessiné ailleurs
  (`electricalage/.../eln/falstad/FalstadImporter.kt`).

<a id="h2"></a>

#### H2. Le fil trop chargé, le fusible, le disjoncteur, la terre — Electrical Age, GregTech, Electrodynamics, IE
- **Dans notre plan** : [RN49](../plan-realisme-astral/04-machines.md), [RN50](../plan-realisme-astral/04-machines.md),
  [RN51](../plan-realisme-astral/04-machines.md).
- **Le mod.** Electrical Age : le disjoncteur suit l'échauffement du câble et coupe à 80 % de sa limite, et un fusible fond
  (`electrical-age-rewired/.../electricalbreaker/ElectricalBreakerCutProcess.java`). GregTech : le fil fond à 3 000 K, son
  isolant à 1 500 K (`gregtech-modern/.../CableBlockEntity.java:63`). Electrodynamics : une seconde de surcharge et le fil
  disparaît ; un fil nu électrocute et met le feu (`electrodynamics/.../connect/BlockWire.java:91-92,324-380`).
- **Réalité.** Un fil de cuivre de 1,5 mm² enterré porte 22 A, pas plus
  ([guide Schneider](https://www.electrical-installation.org/enwiki/Recommended_simplified_approach_for_cable_sizing)). Un
  disjoncteur B coupe d'un coup entre 3 et 5 fois son courant, le C entre 5 et 10 (guide ABB des courbes de déclenchement,
  library.e.abb.com). Au-dessus de 20 à 30 mA à travers le corps, le cœur peut s'arrêter ; un différentiel coupe en 25 à
  40 ms ([Wikipedia](https://en.wikipedia.org/wiki/Residual-current_device)).
- **Écart.** Electrodynamics laisse 360 A dans un fil qui n'en supporterait que 60 à 85 (mon calcul, ~15 mm²).
- **Verdict : reprendre l'image thermique d'Electrical Age**, et l'incendie, mais avec nos vraies températures.
- **Chez nous : en partie.** Les fils chauffent et l'électrocution existe (`server/src/science.rs:328`) ; le fusible et l'incendie
  sont RN50, la terre et le corps RN49, le relais (donc le disjoncteur magnétique) RN51. Manquent le bilame, le différentiel et
  le paratonnerre.
- **À construire.** Porte-fusible de porcelaine avec fil d'étain ; disjoncteur : bobine, bilame laiton-acier, ressort, contacts
  d'argent (300 g) ; différentiel : tore de ferrite et trois bobines ; piquet de terre de cuivre de 1,5 m ; paratonnerre : pointe,
  câble de cuivre de 50 mm² et terre sous 10 Ω.

<a id="h3"></a>

#### H3. Porter loin : transformateurs, poteaux, haute tension — IE, Electrical Age, Oritech, Electrodynamics
- **Dans notre plan** : [RN58](../plan-realisme-astral/04-machines.md), [MO53](06-grande-industrie.md#mo53).
- **Le mod.** IE tend des fils de 16 à 32 blocs entre des connecteurs, avec des transformateurs qui limitent le débit. Oritech
  plante des poteaux de 50 à 1 000 blocs (`oritech/.../config/OritechConfig.java`). Electrodynamics : transformateurs à 99,25 %, de
  ×2 à ×256, qui ronflent (`electrodynamics/.../ElectrodynamicsConfig.java:114-118`).
- **Réalité.** Un transformateur de 50 kVA rend au moins 99,11 % à demi-charge
  ([règle fédérale américaine](https://www.law.cornell.edu/cfr/text/10/431.196)) : Electrodynamics est juste.
- **Écart.** Sous 0 A, un vrai transformateur consomme encore (pertes du fer) : je ne l'ai vu dans aucun mod lu.
- **Verdict : reprendre**, avec isolateurs qui tiennent une tension, flèche du câble et portée selon sa tenue.
- **Chez nous : en partie.** Le transformateur marche (`science/src/exemples/electronique.rs:220`) ; la ligne est RN58 et RC31. Les
  pertes du fer manquent (pas d'hystérésis ni de courants de Foucault dans le noyau).
- **À construire.** Poteau de pin de 10 m Ø 25 cm (245 kg) goudronné (C1), traverses, isolateurs de porcelaine, ligne de
  cuivre de 16 mm² (142 kg/km) ; transformateur de 10 kVA à huile, noyau de tôles et bobines de cuivre (~100 kg, estimé).

<a id="h4"></a>

#### H4. Garder l'énergie : batteries, volant, eau, air — Electrical Age, Industrial Wires, RotaryCraft, PneumaticCraft
- **Dans notre plan** : [RN52](../plan-realisme-astral/04-machines.md), [MO46](06-grande-industrie.md#mo46), [MO53](06-grande-industrie.md#mo53).
- **Le mod.** Electrical Age a six batteries avec tension qui baisse, résistance interne et usure
  (`electrical-age-rewired/.../sim/BatteryProcess.java`). Industrial Wires : volant d'acier de 1,25 m de rayon, énergie ½Jω², qui
  éclate et projette ses morceaux au-delà de √(tension/densité)/rayon (`industrialwires/.../mech_mb/MechEnergy.java`,
  `TileEntityMechMB.java:469-500`) : il stocke ~426 kWh (mon calcul).
- **Réalité.** Aller et retour : batteries 82 %, pompage-turbinage 79 %
  ([EIA](https://www.eia.gov/todayinenergy/detail.php?id=46756)) ; volants de Stephentown ~85 %
  (DOE, revue 2012 du stockage). Le plomb tient ~30 Wh/kg, le lithium 120 à 180
  ([Académies américaines](https://www.nap.edu/read/25542/chapter/10)). L'air comprimé ne rend que 10 à 15 % au bout.
- **Écart.** Les condensateurs d'IE (100 000 à 4 millions d'unités) remplacent tout sans poids ni perte.
- **Verdict : refaire selon la loi.** Le pompage-turbinage est le roi de notre monde : deux bassins et une dénivelée suffisent.
- **Chez nous : en partie.** Volant et éclatement existent (`science/src/machine.rs:2820`, `science/src/exemples.rs:324`) ; piles et
  batteries sont RN52. Pompe et turbine existent : le pompage-turbinage est possible dès qu'un niveau d'eau est suivi.
- **À construire.** Deux bassins de 100 m³ à 20 m de dénivelée : 5,4 kWh (calcul) ; batterie au plomb de 12 V, 50 A·h (~20 kg) :
  plaques de plomb, acide (B5), bac de caoutchouc durci (E5) ; volant d'acier de 1 t, 1 m de diamètre.

<a id="h5"></a>

#### H5. Alternatif : synchronisme, redressement, remise en route — Industrial Wires, Electrical Age, Block 7 Power Grid
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53), [RN58](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08).
- **Le mod.** Industrial Wires : un alternateur ne sert que tourné à 20 tours par seconde, à 10 % près ; sinon l'onde est
  brouillée (`industrialwires/.../mech_mb/Waveform.java`). Un collecteur tournant redresse. « Block 7 Power Grid » (CurseForge) fait
  redémarrer le courant d'une ville après une panne (décrit, code non lu).
- **Réalité.** Deux alternateurs en parallèle doivent avoir même fréquence, même phase et même tension ; on attend que trois
  lampes entre eux s'éteignent ensemble, puis on ferme l'interrupteur.
- **Verdict : reprendre**, le geste des lampes surtout : c'est un beau moment de jeu, vrai et visible.
- **Chez nous : en partie.** Alternatif, redresseurs et oscillateurs existent (RN23, RN24, RN26). Manquent le régulateur de
  vitesse (boules de Watt, RN53) et la mise en parallèle (RN58).
- **À construire.** Régulateur à boules : deux boules de fonte de 2 kg, tige et papillon de vapeur ; tableau à trois lampes de
  synchronisation et interrupteur à couteaux de cuivre sur ardoise.

### I. Les forces gratuites

<a id="i1"></a>

#### I1. Le soleil et le vent — Electrical Age, IE, Electrodynamics, Mekanism, MCT, Susy-Core
- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [RN54](../plan-realisme-astral/04-machines.md).
- **Le mod.** Electrical Age : puissance du panneau selon l'angle du soleil, traqueur, ombres, pluie ×0,5
  (`electrical-age-rewired/.../solarpanel/SolarPanelSlowProcess.java:56-68`) ; éolienne par courbe du vent. IE mesure l'espace
  libre devant les pales (`immersiveengineering/.../wooden/WindmillBlockEntity.java:95-107`). Mekanism et Electrodynamics ne regardent que l'altitude
  (`electrodynamics/.../generators/TileWindmill.java:79`). Le panneau d'Electrodynamics marche mieux chaud : c'est faux.
- **Réalité.** À midi, 1 000 W/m² ; une cellule perd ~0,3 à 0,5 % par degré. Le vent vaut au cube de sa vitesse, et une éolienne
  n'en prend que 59,3 % au plus, de 3–4 à 25 m/s ([Wikipedia](https://en.wikipedia.org/wiki/Wind_turbine_design)).
- **Verdict : reprendre l'angle, l'ombre et l'espace libre**, avec notre vrai soleil et nos vents.
- **Chez nous : en partie.** Soleil et batteries (`server/src/science.rs:1009,1021`), moulin qui prend 11 % (limite de Betz respectée).
  Le vent comme moteur est RN42, la cellule au silicium RN54.
- **À construire.** Moulin à quatre ailes de toile de 6 m (arbre de chêne Ø 40 cm, ~4 t) ; éolienne de pompage à 18 pales de
  tôle de 2,5 m ; four solaire à miroirs (tour MCT) : 50 miroirs de verre argenté de 1 m².

<a id="i2"></a>

#### I2. L'eau, les bêtes et la chaleur de la terre — IE, TerraFirmaCraft, Better With Time, Horse Power
- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [RV45](../plan-realisme-astral/06-vivant.md),
  [MO47](06-grande-industrie.md#mo47).
- **Le mod.** La roue d'IE additionne le moment de chaque point (position × courant) : la bonne idée
  (`immersiveengineering/.../WatermillBlockEntity.java`). TFC borne la roue à un tour en 4 s, le moulin à un tour en 8 s. Horse
  Power : une bête passe par huit points d'un carré d'environ 6 blocs, pour une meule ou un billot
  (`horsepower/.../tileentity/TileEntityHPHorseBase.java:23,109`).
- **Réalité.** Une turbine prend 90 à 95 % de l'énergie de la chute
  ([Bureau of Reclamation](https://luk.staff.ugm.ac.id/USBR/EM20-ReactionTurbines.pdf)).
  Un cheval donne ~746 W pendant dix heures ([musée Henry Ford](https://www.thehenryford.org/collections/explore/articles/horse-power)).
  Le sol chauffe de 15 à 35 °C par kilomètre ([USGS](https://pubs.usgs.gov/publication/70014113)).
- **Verdict : reprendre le manège**, la plus vieille machine, et le calcul de roue d'IE.
- **Chez nous : en partie.** Turbine à 11,7 kW sous 5 m (essai du jeu) ; rivière et bêtes sont RN42, RV45.
- **À construire.** Manège : bras de chêne de 3,7 m, deux chevaux, pivot de fer, roue dentée de bois Ø 2 m, 2,4 tr/min, ~1,5 kW ;
  roue par-dessus de 3 m, 24 augets ; puits géothermique de 2 km plus tard (RM41).

### J. L'air et l'huile sous pression

<a id="j1"></a>

#### J1. Air comprimé, marteau-piqueur, vérins — PneumaticCraft, Hydraulicraft
- **Dans notre plan** : [MO32](04-lever-creuser-batir.md#mo32), [MO19](02-travailler-la-matiere.md#mo19).
- **Le mod.** PneumaticCraft : pression = air / volume, fuite quand un tuyau est ouvert, danger à 5 bar et éclatement à 7
  (`pnc-repressurized/.../MachineAirHandler.java:180-196`), compresseur moins bon quand il chauffe, marteau-piqueur à 50 mL par
  bloc. Hydraulicraft : huile à 1 000–10 000 bar (`hydraulicraft/.../lib/config/Constants.java:12-18`).
- **Réalité.** 100 à 250 bar en usine ([IEEE](https://technav.ieee.org/topic/hydraulic-systems/)), ~350 dans un engin mobile
  ([Machinery Lubrication](https://www.machinerylubrication.com/Articles/Print/1287)).
  L'air comprimé rend 10 à 15 % de l'électricité, mais ne fait pas d'étincelle : parfait au fond d'une mine.
- **Écart.** L'huile d'Hydraulicraft est 3 à 30 fois trop comprimée ; chez PneumaticCraft le compresseur chauffe, pas l'air stocké.
- **Verdict : reprendre PneumaticCraft**, avec l'échauffement, et l'hydraulique à sa vraie pression.
- **Chez nous : en partie.** Pistons, volumes de gaz et clapets existent (RN10, RN11 faits) ; les vérins manquent (RN44).
- **À construire.** Réservoir de tôle de 5 mm, 500 L, 10 bar (155 kg, 0,19 kWh) ; compresseur à deux cylindres de 2 kW ;
  marteau-piqueur de 10 kg ; vérin d'acier Ø 80 mm à 200 bar : 100 kN, soit dix tonnes, pour une presse ou une cisaille.

### K. Tourner, couper, étirer

<a id="k1"></a>

#### K1. Arbres, engrenages, embrayages — RotaryCraft, GregTech 6, Electrical Age, Better With Time
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO04](01-mecanique.md#mo04), [MO05](01-mecanique.md#mo05).
- **Le mod.** RotaryCraft : chaque machine demande un couple et une vitesse ; la boîte divise l'un et multiplie l'autre, et s'use
  sans huile (`rotarycraft/TileEntities/Transmission/TileEntityGearbox.java:58-400`). GregTech 6 : chaque arbre a une vitesse
  et une puissance maximales selon sa matière (`gregtech6/.../connectors/MultiTileEntityAxle.java:119-128`). Electrical Age : un
  embrayage glisse, chauffe et s'use, et l'énergie perdue en accouplant suit la différence des vitesses au carré
  (`electricalage/.../mechanical/ShaftNetwork.kt:177`, `Clutch.kt`). Better With Time : la force s'épuise en trois blocs d'arbre.
- **Réalité.** P = couple × vitesse ; un arbre casse par torsion, selon son diamètre au cube.
- **Verdict : reprendre RotaryCraft et l'embrayage**, la casse par torsion venant de notre calcul de matière.
- **Chez nous : en partie.** Dents et frottements existent (`science/src/machine.rs:1783,1796`) ; les transmissions sont RN41, les
  machines sur un arbre RN43.
- **À construire.** Arbre d'acier Ø 5 cm, paliers de bronze à graisseur, poulies de bois et courroie de cuir de 10 cm, roue dentée
  de fonte Ø 60 cm à 60 dents, embrayage à cône garni de cuir.

<a id="k2"></a>

#### K2. Usiner et tréfiler — Electrodynamics, IE, RotaryCraft, GregTech
- **Dans notre plan** : [MO16](02-travailler-la-matiere.md#mo16), [MO15](02-travailler-la-matiere.md#mo15),
  [RN43](../plan-realisme-astral/04-machines.md).
- **Le mod.** Electrodynamics a un tour et une tréfileuse ; GregTech fait les pièces une par une avec des machines dédiées ;
  RotaryCraft coupe les arbres à 64 N·m et 16 kW (`rotarycraft/Registry/PowerReceivers.java`).
- **Réalité.** L'acier doux se coupe à 25–35 m/min avec un outil d'acier rapide, 100–200 au carbure. Un fil se tire de 15 à 45 %
  de section par filière, et se recuit après ~50 % ([Wikipedia](https://en.wikipedia.org/wiki/Wire_drawing)).
- **Écart.** GregTech rend un peu de poudre au tour ; aucun ne montre la chaleur de coupe ni l'outil qui s'émousse.
- **Verdict : refaire selon la loi.** Copeaux pesés et récupérés, arête qui s'émousse, pièce qui chauffe.
- **Chez nous : en partie.** Centre d'usinage (1 mm à 2 m) et tour d'horloger existent ; le tour mû par un arbre, la presse et le
  tréfilage sont RN43.
- **À construire.** Tour à pédale et à perche en bois ; tour à métal de 500 kg, mandrin à trois mors, entraîné par courroie ; filière
  d'acier à dix trous, banc à étirer à treuil, four à recuire.

### L. Puces et circuits

<a id="l1"></a>

#### L1. Eau ultra-pure, silicium, gravure, circuits imprimés — GT New Horizons, PneumaticCraft, Susy-Core
- **Dans notre plan** : [MO51](06-grande-industrie.md#mo51), [MO49](06-grande-industrie.md#mo49).
- **Le mod.** GTNH purifie l'eau en huit étapes (filtre, floculation, pH réglé à 7,0 ± 0,05, ozone, UV, dégazage…)
  (`gt5-unofficial/.../multi/purification/`). PneumaticCraft expose une plaque aux UV puis la trempe dans l'acide ; trop peu
  d'UV et elle rate. Susy grave au plasma (`susy-core/.../api/recipes/SuSyRecipeMaps.java:497`).
- **Réalité.** Eau à 18,2 MΩ·cm, 4,5 à 7 L par cm² de tranche ([MKS](https://www.mks.com/n/semiconductor-ultrapure-water)) ; silicium
  pur à neuf 9, 45 à 120 kWh par kilo (Fraunhofer ISE, rapport sur le polysilicium).
- **Verdict : reprendre la chaîne d'eau de GTNH**, la seule pièce que nous n'avons pas.
- **Chez nous : existe presque en entier** : graveuse de cartes, aligneur, scanners, silicium dopé. Manquent l'eau ultra-pure, la fusion
  de zone et la gravure sèche.
- **À construire.** Skid d'eau d'un mètre cube par heure : filtre à sable, charbon, résines échangeuses, lampe UV, dégazeur sous
  vide, ampoule de mesure de résistivité.

### M. Le nucléaire civil

<a id="m1"></a>

#### M1. Faire une réaction stable : flux, modérateur, barres, xénon — HBM, Extreme Reactors, MI, NuclearCraft
- **Dans notre plan** : [MO55](06-grande-industrie.md#mo55).
- **Le mod.** HBM : colonnes dont le flux, le xénon et la chaleur se freinent ou s'emballent
  (`hbm-s-nuclear-tech-git/.../items/machine/ItemRBMKRod.java:31,156`). Extreme Reactors : la chaleur baisse le flux, le
  réacteur se calme tout seul (`extremereactors2/.../reactor/ReactorLogic.java:338-443`). Modern Industrialization : neutrons
  rapides et lents sur une grille (`modern-industrialization/.../nuclear/NuclearConstant.java`). NuclearCraft a l'iode et le xénon,
  mais éteints par défaut (`nuclearcraft/.../config/NCConfig.java:158-161`).
- **Réalité.** Les 0,65 % de neutrons différés rendent le pilotage possible : une petite hausse de réactivité double la
  puissance en ~10 s au lieu d'un tiers de seconde
  ([AIEA](https://ansn.iaea.org/Common/documents/Training/TRIGA%20Reactors%20(Safety%20and%20Technology)/chapter2/physics213.htm)).
  Le xénon monte à son pic 10–11 h après l'arrêt et empêche de repartir.
- **Écart.** Aucun de ces quatre codes ne parle des neutrons différés : on ne comprend donc pas pourquoi les barres suffisent.
- **Verdict : refaire selon la loi**, pour un petit réacteur d'école. La fabrication du combustible n'est pas traitée.
- **Chez nous : manque**, et aucun lot ne le prévoit. L'uranium existe comme matière ; graphite nucléaire, zircaloy et eau
  lourde manquent (RS21).
- **À construire.** Réacteur de type TRIGA (un vrai modèle d'université, 250 kW à Vienne) : cuve d'aluminium de 2 m sur 6,4 m
  d'eau, des éléments de 3,75 × 72 cm, trois barres de contrôle, un compteur ; il se calme tout seul en chauffant
  ([TU Wien](https://www.tuwien.at/en/research/facilities/trigacenter/triga-reactor/technical-data)).

<a id="m2"></a>

#### M2. Refroidir après l'arrêt, contenir, ranger les déchets — HBM, Nuclear Science, ReactorCraft, Mekanism
- **Dans notre plan** : [MO55](06-grande-industrie.md#mo55).
- **Le mod.** HBM : la gaine puis le cœur fondent. Nuclear Science : un bouchon de sel gelé fond si le courant manque et vide
  le réacteur tout seul (`nuclear-science/.../moltensalt/TileFreezePlug.java`). ReactorCraft a l'hydrogène qui explose,
  les vrais produits de fission et un château de stockage refroidi (`reactorcraft/Auxiliary/WasteManager.java`).
- **Réalité.** À l'arrêt, le cœur chauffe encore à 6,5 % de sa puissance, 1,5 % une heure plus tard
  ([Wikipedia](https://en.wikipedia.org/wiki/Decay_heat)) : il faut refroidir, même sans courant.
- **Verdict : reprendre le bouchon gelé et la chaleur résiduelle** : la sûreté qui marche toute seule est la bonne leçon.
- **Chez nous : manque.** Mesures possibles : la dose par distance au carré, l'écran de plomb ou d'eau (RN46 pour l'air).
- **À construire.** Pompe de secours sur batterie, échangeur, piscine avec 6 m d'eau au-dessus du combustible, château de plomb et
  d'acier (plusieurs tonnes), dosimètre à film.

### N. Ranger, transporter, commander

<a id="n1"></a>

#### N1. L'entrepôt automatisé, à la place d'AE2 et de Refined Storage — AE2, Refined Storage, IE, BuildCraft
- **Dans notre plan** : [MO28](03-deplacer-trier-commander.md#mo28), [MO21](03-deplacer-trier-commander.md#mo21),
  [MO24](03-deplacer-trier-commander.md#mo24).
- **Le mod.** AE2 et Refined Storage mettent des millions d'objets dans un disque et les font apparaître partout : rien de
  tout cela n'a de volume ni de poids. IE et BuildCraft transportent l'objet par tapis ou tuyau.
- **Réalité.** Le vrai « système de stockage » est un transstockeur : une grue sur rail entre deux étagères, 2,7 m/s à
  l'horizontale, 0,9 à 1,1 m/s en montée, jusqu'à 45 m de haut, 1 à 1,5 t par palette
  ([Mecalux](https://www.mecalux.com/warehouse-automation/stacker-crane)).
- **Écart.** Chercher un objet coûte le trajet : au moins 22 s pour une palette à 30 m et 10 m de haut, aller et retour (mon calcul).
- **Verdict : écarter la magie, construire l'entrepôt.** Tapis, aiguillages, trieur par poids, palettes, lecteur d'étiquettes,
  et un écran qui dit où est chaque chose.
- **Chez nous : en partie.** Les coffres pèsent et ont un vrai volume ; lever est RN44. Manquent le tapis, la grue sur rail, et
  l'écran d'inventaire relié au réseau.
- **À construire.** Tapis : deux rouleaux Ø 20 cm, bande de toile caoutchoutée de 40 cm, 1 m/s, moteur de 1 kW ; transstockeur :
  mât d'acier de 8 m, chariot à fourches, câble et moteur de 5 kW, rayonnages de 20 m à 200 palettes.

<a id="n2"></a>

#### N2. Bras, portiques, drones et pupitres — Oritech, Magneticraft, PneumaticCraft, Industrial Wires, Practical Logistics 2
- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26), [MO25](03-deplacer-trier-commander.md#mo25),
  [MO36](04-lever-creuser-batir.md#mo36).
- **Le mod.** Oritech : un chariot parcourt un cadre et pose ou prend case par case. Magneticraft : un robot mineur programmé en
  Forth. PneumaticCraft : une soixantaine de blocs de programme pour un drone qui se recharge seul
  (`pnc-repressurized/.../drone/progwidgets/`). Industrial Wires : un pupitre à composer avec boutons, interrupteur à
  capot, serrure, cadrans et afficheurs (`industrialwires/.../controlpanel/`). Practical Logistics 2 : des capteurs câblés vers
  de grands écrans. Nuclear Science : thermomètre, alarme et moniteur de réacteur reliés par câble.
- **Réalité.** Un robot bouge par des moteurs, des codeurs et une boucle de commande : il rate si la charge est trop lourde.
- **Verdict : reprendre le pupitre et les capteurs câblés d'abord**, le portique ensuite ; le drone plus tard.
- **Chez nous : en partie.** Puces et langage existent (`science/src/informatique.rs`), moteurs et codeurs aussi ; il manque le
  bras et le réseau de capteurs (RN53 pour régler, RC31 pour parler au loin).
- **À construire.** Pupitre de tôle de 60 × 40 cm : boutons, voyants, cadrans à aiguille, serrure ; portique à trois axes sur
  rails d'acier, 2 × 2 × 1,5 m, trois moteurs de 200 W, pince : la machine qui suit le fantôme après la première pièce.

### O. La santé, la fumée et les pannes

<a id="o1"></a>

#### O1. Maladies du travail, fumées, pluie acide — GregTech, HBM, EnviroMine, GTNH
- **Dans notre plan** : [MO91](11-monde-dehors.md#mo91), [RV51](../plan-realisme-astral/06-vivant.md), [RV49](../plan-realisme-astral/06-vivant.md).
- **Le mod.** GregTech : amiantose, arsenic, oxyde de carbone, brûlure chimique, avec gants, masque et combinaison
  (`gregtech-modern/.../common/data/GTMedicalConditions.java`). HBM : poussière de charbon et amiante mortelles, suie, plomb et
  poison par carré de 64 m (`hbm-s-nuclear-tech-git/.../handler/pollution/PollutionHandler.java`). GTNH : brouillard, plantes
  mortes et pluie acide (`gt5-unofficial/.../common/pollution/PollutionConfig.java:19-33`).
- **Réalité.** Le poumon noir ne se soigne pas ([NIOSH](https://www.cdc.gov/niosh/mining/topics/respirabledust.html)). Le SO2
  des sulfures (B5) et du charbon fait la pluie acide.
- **Écart.** GTNH compte toute la pollution en un seul nombre ; en vrai, cela dépend du soufre brûlé, de la cheminée et du vent.
- **Verdict : reprendre les maladies et la pluie acide**, selon les gaz réellement émis par nos réactions.
- **Chez nous : en partie.** Air des lieux clos RN46, gaz de mine RM39, protection RV51 ; la pollution de l'air libre manque.
- **À construire.** Cheminée de brique de 15 m (~20 t), hotte de tôle, masque à poussière, gants et lunettes, laveur de fumée à
  eau et chaux.

<a id="o2"></a>

#### O2. L'entretien et les pannes — GT New Horizons, Railcraft, Electrical Age
- **Dans notre plan** : [MO10](01-mecanique.md#mo10).
- **Le mod.** GTNH : une chance de panne sur 6 000 toutes les 50 s, chacune −10 %, et elle demande l'outil juste
  (`gt5-unofficial/.../MTEMultiBlockBase.java:870-875`). Railcraft use le rotor de turbine au hasard ; Electrical Age l'use plus vite si la
  vapeur est trop chaude ou sale (`electricalage/.../mechanical/BladeWearCalculator.kt`).
- **Écart.** Une panne tirée au sort est injuste ; une pièce qui casse parce que l'huile manque est juste.
- **Verdict : refaire selon la loi.** Pas de dé : graissage, serrage, jeu, usure par frottement, cassure par fatigue, tartre.
- **Chez nous : en partie.** L'usure des outils existe ; le graissage et le jeu des paliers manquent (RN41, RN53).
- **À construire.** Burette, pot de graisse, clé, jeu de joints de cuir, règle et pied à coulisse pour mesurer l'usure.

## 3. Mods écartés

| mod (ou groupe) | pourquoi |
|---|---|
| Applied Energistics 2, Refined Storage et leurs ajouts | tout le stock dans un disque, objets qui apparaissent partout ; remplacé par N1 |
| Flux Networks, Powah (ender), tesseracts, chargeurs sans fil, EnderIO (conduits ender) | énergie sans câble ; remplacé par H3 |
| Alchemistry (recombiner), ProjectE, Mystical Agriculture, Productive Bees, Croparia | matière faite de rien |
| Foreuses laser d'Industrial Foregoing, Environmental Tech, mineurs « du vide » | minerai sans mine ; remplacé par A2 et F2 |
| Embers (braise), Botania, mods à « mana » | magie ; on garde la petite chaudière qui éclate |
| Champs de force, trous noirs, accélérateurs de tics, machines compactes | hors de la physique |
| Tech Reborn, Advanced Solar Panels, paliers de Powah et de Mekanism Extra | nombres par palier, sans loi : rien à apprendre |
| IndustrialCraft 2 | code fermé ; ses idées (câble qui fond, broyeur) sont dans GregTech |
| Mods d'armes, bombes et missiles (dont les parties d'HBM et de NuclearCraft) | hors sujet ; non lus, sauf la partie civile |
| Ballistix | mod d'armes, pris par erreur : supprimé sans être lu |

## 4. Idées rares à ne pas perdre

- Chaleur d'une pièce fermée : 1 200 J par m³ et par degré, porte ouverte 30 W par degré (Electrical Age) → RS25.
- Coller un montage dessiné dans un simulateur de circuits et le voir posé au sol (Electrical Age).
- L'orage qui casse la boîte d'engrenages du moulin en planches et en sciure (Better With Time).
- Caisson à air comprimé pour travailler à sec sous l'eau (Magneticraft) : piles de pont, puits noyé.
- Tube vortex : de l'air comprimé qui sort froid d'un bout et chaud de l'autre, sans pièce mobile (PneumaticCraft).
- Remblayer une galerie vide au béton pour tenir la montagne (GT New Horizons).
- Magnétomètre de prospection, et sels différents selon le lieu d'évaporation (Project Rankine).
- Lame mince au microscope pour lire une roche, et centrale à houle (Rockhounding Chemistry).
- Minerai d'uranium et déchets qui lâchent du radon (HBM) → RN46.
- Bouteille de verre qui casse plus ou moins selon sa qualité (TerraFirmaCraft).
- Étincelles de forge qui mettent le feu à la paille (Pyrotech) → RM40.
- Alarme de réacteur reliée par câble au thermomètre (Nuclear Science), valable pour une chaudière.
- Trois lampes de synchronisation avant de fermer l'interrupteur (geste réel, idée tirée du synchronisme d'Industrial Wires).
- Redémarrer le courant d'une ville après une grande panne (Block 7 Power Grid, décrit seulement).
- Portée des poutres selon leur section (Structural OG, décrit seulement) → RM38.
- Cheminée qui évacue vraiment la fumée de la pièce (Advanced Chimneys, Pollution of the Realms, décrits).
- Électro-érosion et presse isostatique à chaud pour l'usine moderne (Susy-Core).

## 5. Ce que je n'ai pas pu lire ou vérifier

- Code fermé ou absent : IndustrialCraft 2, Better Than Wolves d'origine (dépôt vide : lu à travers Better With Time).
  Non lus : Immersive Geology, Advanced Chimneys, Pollution of the Realms, Realistic Ore Veins, TFC Ore Washing.
- Lus seulement dans leurs réglages ou leurs dossiers : voir la colonne « lu ? » du tableau. Thermal, AE2, Refined Storage : réglages.
- Une cinquantaine de sources ont été ouvertes et contrôlées ; les autres valeurs viennent de résumés de recherche : à vérifier
  avant de les graver dans le jeu. Quelques-unes sont des vendeurs ou des blogs (vitesse de coupe, broyeur, terre de paratonnerre).
- Estimations à moi, sans source : masses des fours, moteurs, colonnes et transformateurs, portées de poteaux, puissances
  de flottation. Les calculs sont signalés « mon calcul ».
- FE, EU et RF ne se convertissent pas en joules : les comparaisons portent sur les rapports, jamais sur ces unités.
- Rien compilé, rien lancé. Plusieurs dépôts ont des fichiers adressés aux IA (AGENTS.md, CLAUDE.md, GEMINI.md, AI_POLICY.md
  dans TerraFirmaCraft, GregTech, Mekanism, Electrical Age Re-Wired, AE2, Refined Storage) : non suivis.

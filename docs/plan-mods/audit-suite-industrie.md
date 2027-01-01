# Audit de la suite Create : énergie et industrie

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Étude du code réel des mods, faite le 1er janvier 2027. Nombres lus dans le code : `dépôt/fichier:ligne`.
Chemins de code mods : sous `sources/`. Chez nous : ``.
« Noyau » = la crate `science/`. « Lot » = numéro du plan de réalisme (RN, RM, RS, RD, RV, RT, RP, RK).
« À vérifier » = ordre de grandeur de tête, sans source trouvée. Ne pas le coder tel quel.

## L'essentiel en dix lignes

1. Presque tous ces mods inventent une unité (le « stress ») et des rendements de 100 %. Notre noyau fait mieux.
2. Notre noyau sait déjà : dynamo, moteur, pompe, machine à vapeur, turbine à eau, bas fourneau, électrolyse, tuyaux.
3. Il lui manque surtout six choses : d'autres liquides que l'eau, la pièce coulée à la forme de son moule,
   l'état du métal (trempé, écroui, recuit), le ressort, le frottement par matière, la molécule organique.
4. Avec ces six-là, on débloque : essence, diesel, raffinage, fonderie, laminage, ressort, frein, embrayage.
5. Le nucléaire est un monde à part : deux mods le calculent vraiment (Isotope, Split the Atom). Dernier âge.
6. Trois pièges fréquents : énergie sans perte, matière créée de rien, gisement infini. À refuser.
7. Les meilleurs codes à relire : Power Grid (électricité), Pipes'n Physics (tuyaux), Isotope (réacteur), Destroy (chimie).
8. Beaucoup de mécanismes ne demandent aucun code : des pièces et un essai. Ils sont marqués « à essayer ».

## 1. Mods lus

Téléchargements Modrinth du 1er janvier 2027, sauf mention CF (CurseForge).

| mod | dépôt, version | licence | téléch. | apport | lu ? |
|---|---|---|---|---|---|
| Crafts & Additions | mrh0/createaddition 1.7.3 | MIT | 12 106 731 | alternateur, moteur, câbles, accu, laminoir | oui |
| New Age | gitlab antarcticgardens 1.2.1 | BSD-3 | 6 095 210 | bobines et aimants, Stirling, réacteur simple | oui |
| The Factory Must Grow | DrMango14/…Grow 1.4.0 | MIT « NON-AI » | 2 050 913 (CF 10,1 M) | pétrole, acier, moteurs, triphasé | électricité |
| TFMG Community Edition | The-Metallurgists/Create-TFMG-CE 1.3.4 | MIT « NON-AI » | 130 510 | haut fourneau, raffinage, moteurs, arc | oui |
| Diesel Generators | create-diesel-generators | MIT | 6 834 717 | moteurs, distillation, pompe à balancier | oui |
| Power Grid | patryk3211/PowerGrid 0.6.2 | Apache-2.0 | 1 447 753 | vrai circuit, génératrice, transfo, terre | oui |
| Electro Energetics | create-electro-energetics 1.2.0 | MIT | 226 101 | triphasé, synchroscope, lignes, caténaire | oui |
| Create Nuclear | Create-Nuclear-Team/…NeoForge | LGPL-3 | 1 301 752 | réacteur à motif de barres | oui |
| CROWNS | RealAntEngineer/CROWNS 2.2.5 | MIT | 86 669 | rayons de neutrons, turbine à tables | oui |
| Destroy | petrolpark/Destroy 0.1.3 | tous droits | 250 144 | chimie moléculaire, cuves, pollution | oui |
| Create Metallurgy | Lucreeper74/Create-Metallurgy 1.0.4 | MIT | 353 714 | creuset, poche, coulée, meuleuse | oui |
| Molten Metals | AstralOrdana/molten-metals 0.1.4 | LGPL-3 | 658 890 | métaux fondus à verser | oui |
| Metalwork | AverageAnime/… 3.2.0 | GPL-3 | 259 437 | milliers de recettes de fonte | oui (réglages) |
| Alloyed | cassiancc/Alloyed | MIT | 1 428 557 | acier et bronze, forge à recettes | survol |
| Vintage Improvements | Negodya1/… 0.2.0.0 | MIT | 623 291 | centrifugeuse, tour, cintreuse, martinet | oui |
| Connected | hlysine/create_connected 1.3.4 | AGPL-3 | 8 068 324 | embrayages, goupille, frein, roue libre | oui |
| Extended Cogwheels | Rabbitminers/Extended-Cogs 2.1.1 | MIT | 1 687 518 | roues dentées, aspect seul | oui |
| Transmission | SerpensSolida/CreateTransmission 1.2.2 | MIT | 229 635 | chaîne et courroie courtes | oui |
| Springs | Urtalita/CreateSprings 1.1.2 | MIT | 72 049 | ressort, soudage par friction | oui |
| Horse Power | SteamPunkNation/CreateHorsePower 1.1.0 | MIT | 368 997 | manège à bêtes | oui |
| Optical | luccaPossamai/optical 0.3.0 | MIT | 370 854 | énergie portée par un rayon | oui |
| Pipes'n Physics | StaticFX/… 3.4.0 | MIT | 105 570 | tuyaux à charge réelle, siphon | oui |
| Ore Excavation | tom5454/create-ore-excavation | MIT | 3 847 261 | foreuse et gisement | réglages |
| Sifting | oierbravo/createsifter 2.3.0 | LGPL-3 | 1 065 523 | tamis à mailles | réglages |
| Picky Wheels | createpickywheels 7 | MIT | 79 395 | roue et moulin exigeants | oui |
| Low-Heated | createlowheated 4 | MIT | 83 258 | brûleur à vrai charbon | oui |
| Petrol's Parts | petrolpark/Petrols-Parts 1.3.8 | tous droits | 561 751 | différentiel, planétaire, frein-réchaud | oui |
| Mechanical Extruder | oierbravo 2.2.2 | LGPL-3 | 991 860 | machine à pierre infinie | réglages |
| Crystallized | ReMelon/… 1.1 | CC-BY-SA-4 | 144 171 | cristaux qui repoussent | recettes |
| Liquid Fuel | Forsteri123/CreateLiquidFuel 2.1.1 | tous droits | 1 913 907 | brûleur à liquide | données |
| Compressed Creativity | Lgmrszd/… (1.20.1) | MIT | 110 028 | air comprimé | réglages |
| Encased | iglee42/CreateCasing 1.10.1 | MIT | 2 766 557 | arbre en bois limité, embrayage auto | oui |
| Dreams & Desires | LopyLuna/Create-Flavored 2.3a | MIT (code) | 3 907 705 | presse hydraulique, Stirling | survol |
| Stuff 'N Additions | furti-two/… | tous droits | 2 988 377 | exosquelettes, réacteurs dorsaux | survol |
| Bits 'n' Bobs | Industrialists-Of-Create 2.3.5 | MIT | 2 488 208 | chaîne sur pignons, volant d'inertie | oui |
| Precise Manufacturing | CTRL-Neo-Studios 0.4.4 | CC-BY-NC-SA-4 | 500 991 | usinage de précision | recettes |
| Treadmill | gly091020/createtreadmill 1.16 | MIT | 108 536 | tapis de marche moteur | oui |
| Molten Vents | Apothicon02 2.1.1 | MIT | 874 458 | cheminées de minerai sans fin | oui |
| Isotope | appleiguess/isotope 0.1.1 | LGPL-3 | (bibliothèque) | vrai moteur de réacteur | oui |
| Split the Atom | multyfora/Split-the-Atom 0.8.0 | licence propre | 584 | réacteur, turbine, condenseur, tour | oui |
| Frostworks | Stalosir/create-frostworks 1.1.0 | tous droits | CF 156 220 | froid industriel, air distillé | réglages |
| Petrochem | hadron13/petrochem 1.3.5 | MIT | dépôt seul | distillation à trois étages | recettes |
| Steam Turbines | nololler/steamturbines 1.3.0 | MIT | 6 686 (CF 10 156) | vapeur à pression, éjecteur | constantes |
| Wear & Tear | RBXLU/Create-Wear-Tear 1.0.1 | MIT | 40 | usure des roues | oui |
| Compact Transmission | Chelovechic/… 1.0.2 | MIT | 62 408 | boîte à quatre rapports | oui |
| Create RNS, Deep Drilling | BMasta ; NotSoEpic | LGPL-3 ; MIT | 58 405 ; 30 842 | têtes de mine, mèches usées | réglages |
| Geo Resonance | Goldsk1n/CreateGeoResonance | MIT | 1 895 | sismique par camion vibreur | réglages |
| Create Heat, Heat Pipe | ffSupver ; youyiMC | GPL-3 | 2 674 ; 483 | réseau de chaleur | survol |
| Hydraulics Source | create-hydraulics-source 1.0.0 | tous droits | dépôt seul | huile sous pression, presse, poing | constantes |

Lus par leur fiche seulement (code fermé ou introuvable) : voir la section 5.

## 2. Mécanismes

Format : **mods** · **mod** (ce qu'il fait) · **réel** · **écart** · **verdict** · **chez nous** · **atelier**.
Chemins de mods raccourcis : le premier dossier est celui de `sources/`.

### A. Électricité

<a id="1"></a>

#### 1. Alternateur et dynamo (tourner pour faire du courant)
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53), [RN48](../plan-realisme-astral/04-machines.md),
  [RN51](../plan-realisme-astral/04-machines.md).
- **Mods** : Crafts & Additions, New Age, TFMG, Power Grid, Electro Energetics, Split the Atom.
- **Mod** : Crafts & Additions donne 480 FE/tic à 256 tr/min avec un rendement de 0,75 fixe
  (`createaddition/.../config/CommonConfig.java:120-193`). Chaque stator ajoute 1/8 de la force d'un rotor
  (`createaddition/.../blocks/rotor/RotorAssembly.java:51-60`).
- New Age additionne des aimants de force 1 à 24, puis énergie = charge × tr/min × 0,0293
  (`create-new-age/.../config/ServerConfig.java:50`).
- Power Grid calcule vraiment : f.é.m. = champ × ω, couple résistant = champ × I
  (`powergrid/.../electricity/sim/special/GeneratorCoupling.java`). Champ saturé en tanh à 2 A. Rotor détruit à 272 tr/min.
- **Réel** : E = N·B·A·ω et C = P/ω. Rendement : voiture 70–80 %, vélo ~60 %, centrale ~98 %.
  Source : en.wikipedia.org/wiki/Alternator_(automotive). Pertes : cuivre, fer, paliers, ventilateur, diodes.
- **Écart** : 50 tours, 0,3 T, 100 cm², 1 000 tr/min → 50 × 0,3 × 0,01 × 105 = 16 V de crête. Aucun « FE ».
- **Verdict** : refaire selon la loi. Le calcul de Power Grid est le bon modèle.
- **Chez nous** : existe. `machine.rs` `aimanter` (aimant, bobines, saturation du fer). Dynamo vérifiée à 82 V.
  Manque : pertes du fer (hystérésis, courants de Foucault), attraction du fer doux. Lots RN48 et RN51.
- **Atelier** : disque de fer Ø 40 cm × 2 cm (20 kg) avec 8 aimants ferrite 10 × 5 × 3 cm (0,7 kg l'un).
  Six bobines de 100 tours de fil de cuivre Ø 1,5 mm (0,6 kg l'une). À 500 tr/min : ~20 V par bobine.

<a id="2"></a>

#### 2. Moteur électrique (courant vers rotation)
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53).
- **Mods** : Crafts & Additions, New Age, TFMG, Power Grid.
- **Mod** : TFMG CE : résistance 30 Ω, vitesse = min(255, 0,8 × volts)
  (`create-tfmg-ce/.../electric_motor/ElectricMotorBlockEntity.java:113`). La charge ne change pas la vitesse.
- New Age : puissance fixe 512, 2 048 ou 8 192 su selon le modèle (`create-new-age/.../config/ServerConfig.java:120-140`).
- **Réel** : U = E + R·I et C = k·I. À vide le moteur va vite. Chargé, il ralentit et tire plus de courant.
- **Écart** : 30 Ω sous 230 V limite à 1,8 kW, même bloqué. Un vrai moteur bloqué tire 5 à 8 fois son courant (à vérifier).
- **Verdict** : écarter la formule. Notre noyau fait déjà mieux.
- **Chez nous** : existe. Courant continu, balais et collecteur dans `exemples.rs` (induit, collecteur, balai).
  Moteur asynchrone (sans balais) : je n'en ai trouvé aucun essai. Le noyau a les mutuelles ; à essayer avec RN48.
- **Atelier** : plans `induit`, `collecteur`, `balai`, `bloc_aimant` tout faits. Carcasse de fer 30 cm, 25 kg.

<a id="3"></a>

#### 3. Câbles, lignes et pertes
- **Dans notre plan** : [RN58](../plan-realisme-astral/04-machines.md).
- **Mods** : tous. Lignes suspendues : Power Grid, Electro Energetics. Caténaire : Electro Energetics, Electric Trains (CF).
- **Mod** : Crafts & Additions, New Age : un simple plafond de débit, sans perte
  (`createaddition/.../energy/WireType.java:9-12` ; câble de cuivre 256 FE/tic).
- TFMG CE déclare des résistances mais ne s'en sert jamais (`create-tfmg-ce/.../registry/TFMGCableTypes.java:21-31`).
- Electro Energetics : cuivre 0,005 Ω/m, fer 0,01 (`config/CResistances.java`). Le fil chauffe, puis fond vers 200 A.
  Il pend en chaînette. Isolé simple 1 500 V, très isolé 20 000 V (`config/CVoltages.java:10-11`).
- **Réel** : perte = R·I², R = ρ·L/S. Monter la tension ×10 divise la perte par 100.
  Réseau des États-Unis : ~5 % de pertes. 1 000 MW sur 160 km : 4,2 % à 345 kV, 0,5–1,1 % à 765 kV.
  Source : en.wikipedia.org/wiki/Electric_power_transmission.
- **Écart** : fil de cuivre 10 mm², 100 m aller et retour : 0,34 Ω. Pour 1 kW en 24 V (42 A) : 590 W perdus.
  En 1 000 V (1 A) : 0,34 W perdus. C'est la raison d'être du transformateur.
- **Verdict** : refaire selon la loi. Le fil qui pend et qui chauffe est à reprendre.
- **Chez nous** : en partie. Résistance, chauffe et fonte au bloc (`machine.rs`, Role::Fil 10 mm²).
  Claquage de l'isolant déjà là (`claquage` dans `matieres.rs`). Ligne suspendue, poteaux : RN58.
- **Atelier** : poteau de pin 7 m × Ø 20 cm (110 kg : à deux, ou à la charrette). Isolateur de porcelaine 0,5 kg.
  Bobine de 100 m de fil de cuivre 10 mm² : 9 kg.

<a id="4"></a>

#### 4. Transformateur
- **Dans notre plan** : [RN58](../plan-realisme-astral/04-machines.md), [RN48](../plan-realisme-astral/04-machines.md).
- **Mods** : TFMG, Power Grid, Electro Energetics.
- **Mod** : TFMG CE : U2 = U1 × tours2/tours1, sans perte, et il marche même en courant continu
  (`create-tfmg-ce/.../transformer/small/TransformerBlockEntity.java:59,97`). C'est faux.
- Power Grid : inductances L = N²·Al, couplage 0,9999, fuites (`powergrid/.../transformer/TransformerBlockEntity.java:306-364`).
- **Réel** : il faut un courant alternatif. Tension = 4,44·f·N·B·S. Rendement 98–99 % en distribution.
  Source : en.wikipedia.org/wiki/Transformer. À vide, le noyau chauffe quand même.
- **Écart** : sous 50 Hz, 200 tours, 25 cm², 1,2 T → 133 V. En continu : 0 V au secondaire, et le fil chauffe.
- **Verdict** : refaire selon la loi.
- **Chez nous** : existe (`exemples/electronique.rs`, transformateur ; mutuelles dans `machine.rs`).
  Manque : pertes du fer, et pourquoi il faut des tôles minces isolées. Essai complet : RN48. Réseau : RN58.
- **Atelier** : noyau en tôles de fer doux 0,5 mm vernies, 15 × 15 cm, section 25 cm² : 8 kg.
  Primaire 200 tours, secondaire 20 tours de cuivre. Tension de sortie : 13 V. Bac à huile pour les gros.

<a id="5"></a>

#### 5. Triphasé et synchronisation
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53).
- **Mods** : TFMG 1.4.0, Electro Energetics, VVVF Simulator (bruit d'onduleur seulement).
- **Mod** : Electro Energetics : trois bobines à 0/120/240°. Inverser le sens échange deux phases.
  Le rotor avance ou recule selon la charge, avec inertie et amortissement
  (`create-electro-energetics/.../VirtualRotor.java`). Fréquence = tr/min ÷ 6,4 (`config/CRotor.java:7-10`).
- Le synchroscope compare phase et ordre avant de coupler (`content/synchroscope/SynchroscopeDevice.java`).
- TFMG 1.4.0 : nombres complexes à 50 Hz (`create-the_factory_must_grow/.../ElectricalNetwork.java`).
- **Réel** : P = √3·U·I·cos φ, puissance constante et moteur qui démarre seul. f = paires × tr/min ÷ 60.
  Un rotor à deux pôles tourne à 3 000 tr/min pour 50 Hz (en.wikipedia.org/wiki/Steam_turbine).
- **Écart** : 256 tr/min donne 40 Hz dans le mod, soit environ 9 paires de pôles. Plausible.
- **Verdict** : reprendre l'idée du synchroscope et du couplage ; refaire la machine selon la loi.
- **Chez nous** : manque un plan et un essai, pas la loi. Trois bobines décalées tournent déjà dans le noyau.
  À essayer avec RN48. Le couplage de deux machines (RN58) reste à prouver.
- **Atelier** : même rotor qu'au 1, neuf bobines en trois groupes. Synchroscope : trois lampes entre les deux machines.
  Elles s'éteignent quand les phases sont égales. C'est l'ancienne méthode, et elle marche.

<a id="6"></a>

#### 6. Batteries et stockage électrique
- **Dans notre plan** : [RN52](../plan-realisme-astral/04-machines.md), [MO53](06-grande-industrie.md#mo53).
- **Mods** : Crafts & Additions (2 000 000 FE), Power Grid, Split the Atom, powergrid-batteries (CF).
- **Mod** : Power Grid : plomb 120 Ah, 0,1 Ω (`powergrid/.../config/CElectricity.java:75-80`). Les autres : une réserve.
- **Réel** : plomb 0,17 MJ/kg, lithium-ion 0,36–0,875 MJ/kg (en.wikipedia.org/wiki/Energy_density).
- **Écart** : notre batterie 12 V 60 Ah = 2,6 MJ, donc ~15 kg de plomb et d'acide. Juste.
- **Verdict** : refaire selon la loi.
- **Chez nous** : en partie. BATTERIE dans `shared/src/science.rs`, pile de Volta et cuves (`fluides/cuves.rs`).
  Pile rechargeable en pièces : RN52. Elle se dépose au plomb dans l'acide sulfurique, qui existe.
- **Atelier** : bac de verre ou de bois goudronné, 6 cases, plaques de plomb 15 × 15 × 0,3 cm (0,8 kg l'une).

<a id="7"></a>

#### 7. Panneau solaire
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53), [RN54](../plan-realisme-astral/04-machines.md).
- **Mods** : Power Grid, Solar Powered, Photomovement, New Age (chauffant).
- **Mod** : Power Grid : 26,4 V × 3,3 A = 87 W par panneau, plus faible au chaud (NOCT 45 °C). Crédible.
- Photomovement : le soleil fait tourner un axe à 16 tr/min sans cellule ni chaleur. Faux.
- **Réel** : ~1 000 W/m² de soleil au mieux, 15–22 % en électricité (à vérifier). Donc ~150–220 W/m².
- **Verdict** : reprendre le modèle de Power Grid (tension qui baisse au chaud).
- **Chez nous** : existe (20 V, 150 W, `shared/src/science.rs`, `soleil_sur` dans `server/src/science.rs`).
  Manque : la cellule à fabriquer. Cristal de silicium pur : voir le mécanisme 34.
- **Atelier** : aujourd'hui, pièce achetée à la série seulement. Plus tard : plaquettes de silicium de 0,2 mm.

### B. Moteurs, pétrole et chaleur

<a id="8"></a>

#### 8. Moteur à essence et moteur diesel
- **Dans notre plan** : [MO45](06-grande-industrie.md#mo45).
- **Mods** : TFMG, Diesel Generators, The Differential ; Engine Engineer et Petropower (CF, fermés).
- **Mod** : TFMG CE : tr/min = 256 × mod × manette, couple = 15 × mod × manette
  (`create-tfmg-ce/.../engines/types/AbstractSmallEngineBlockEntity.java:387-388`). Huile ou eau manquante : −30 %.
  Sept architectures : en ligne, V, W, U, à plat, étoile, turbine (`registry/TFMGEngineTypes.java:20-70`).
  Le gros moteur cale si l'échappement est plein ou l'air absent (`large_engine/LargeEngineBlockEntity.java`).
- Diesel Generators : gazole 96 tr/min, 6 144 su. Turbo : vitesse ×2 (`create-diesel-generators/.../CDGConfig.java:40`).
- Engine Engineer (fiche seule) : V8 monté pièce par pièce, ordre d'allumage, turbo. À imiter.
- **Réel** : essence ~35 % (41 % au mieux). Gros diesel marin > 50 %, 163 g/kWh.
  Sources : en.wikipedia.org/wiki/Thermal_efficiency ; research.chalmers.se/en/publication/554800.
  Essence : mélange allumé par une étincelle, compression ~10. Diesel : air comprimé ~16 à 20 fois, qui
  s'échauffe assez pour allumer le gazole injecté (rapports à vérifier). Rendement idéal = 1 − 1/r^(γ−1).
- **Écart** : 1 L de gazole (0,85 kg, ~36 MJ) à 40 % = 4 kWh utiles. Les mods ne relient pas litres et joules.
- **Verdict** : refaire selon la loi. Garder le montage en pièces et les pannes (huile, eau, air, échappement).
- **Chez nous** : en partie. Piston (`Coulisseau`), clapet, came, volant, foyer, gaz chauds : tout est dans
  `fluides.rs` et `exemples.rs`. Manquent : carburant liquide, étincelle commandée, injection. RN57 et RD16.
  Aller au plus simple d'abord : moteur à gaz (gaz de bois ou méthane) avec étincelle. Aucun nouveau liquide.
- **Atelier** : cylindre de fonte alésé Ø 8 cm, course 8 cm (0,4 L), parois 1 cm : 6 kg. Piston aluminium 0,4 kg.
  Bielle et vilebrequin acier 5 kg. Volant de fonte Ø 40 cm : 30 kg. Bougie : porcelaine et fil de nickel.

<a id="9"></a>

#### 9. Raffinage du pétrole
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44).
- **Mods** : TFMG, Diesel Generators, Petrochem, Petropower (CF), Destroy, Compact Transmission (pompe à carburant).
- **Mod** : TFMG CE : 340 de brut → 120 fioul, 60 gazole, 30 kérosène, 10 naphta, 60 essence, 60 GPL en 1 200 tics.
  Total 340 : la matière est conservée. La colonne doit être deux fois plus haute que le nombre de sorties.
- Petrochem : trois étages réels (flash, atmosphérique, sous vide) et un dessalage par électricité.
- Diesel Generators surchauffé : 100 de brut donnent 75 + 75. Matière créée de rien. Faux.
- **Réel** : chaque coupe bout dans sa plage. Naphta 32–193 °C, kérosène 193–271 °C, gazole ~200–350 °C.
  Un brut léger donne ~37 % de naphta, 17 % de kérosène, 16 % de gazole, 18 % de gazole lourd, 21 % de résidu.
  Sources : courses.ems.psu.edu/fsc432/content/cut-points ; engineeringtoolbox.com/…-d_1970.html.
- **Écart** : chauffer et vaporiser coûte ~1 MJ/kg, soit ~2 % de l'énergie du brut (43 MJ/kg, `matieres.rs`).
- **Verdict** : refaire selon la loi : chaque coupe est une substance avec son point d'ébullition.
- **Chez nous** : manque. `petrole` et `bitume` existent comme matières, mais un seul liquide circule.
  Lots RD16 (coupes), RK36 (raffinage, ancien), RM34 (gisement fini).
  Étape 1 : un alambic à pétrole de cuve et de serpentin (réel vers 1850), deux coupes : lampant et résidu.
- **Atelier** : chaudière de cuivre 60 L (20 kg de tôle 3 mm), chapeau, serpentin de cuivre Ø 2 cm × 6 m (4 kg)
  dans un tonneau d'eau. Plus tard : colonne d'acier Ø 60 cm × 8 m, plateaux percés, ~900 kg.

<a id="10"></a>

#### 10. Haut fourneau, cowper, coke
- **Dans notre plan** : [MO42](06-grande-industrie.md#mo42).
- **Mods** : TFMG CE, Petropower et Excavate (CF, fermés), Foundry.
- **Mod** : TFMG CE : 3 à 10 blocs de haut, 1 coke toutes les 30 s, puis 90 d'acier + 80 de laitier + 20 de gaz
  en 400 tics avec air chaud (`recipe/industrial_blasting/steel.json`). Il fait directement de l'acier : faux.
  Four à coke : houille → coke + goudron + gaz. Cowper : air chaud par le gaz du haut fourneau. Bonne boucle.
- **Réel** : vent soufflé à 900–1 300 °C. Fonte à 4–5 % de carbone. Source : en.wikipedia.org/wiki/Blast_furnace.
  Chimie : Fe2O3 + 3 CO → 2 Fe + 3 CO2. Il faut au moins 0,32 kg de carbone par kg de fer, plus la chaleur.
- **Écart** : la fonte doit sortir à ~4 % de carbone, pas de l'acier. Le laitier, oui, sort à part.
- **Verdict** : reprendre le four à coke et le cowper ; refaire le reste selon la loi.
- **Chez nous** : existe pour la fonte (`fluides/fourneau.rs` `foyer_ouvert`, `cuire`, `descendre` ; 3,6 % C à 1 570 °C).
  Manque : coke (le charbon n'est pas distillé), phosphore et soufre, air chaud en grand. RK37, RT27.
  Le cowper est gratuit chez nous : deux tours de brique chauffées par les fumées, air soufflé dedans. À essayer.
- **Atelier** : haut fourneau de brique réfractaire 8 m, creuset Ø 1 m, tuyères de cuivre : ~50 t de brique.
  Soufflerie à eau : roue + deux soufflets ou cylindres de bois. Tour de cowper Ø 1,5 × 4 m, briques en quinconce.

<a id="11"></a>

#### 11. Aciérie : convertisseur et four à arc
- **Dans notre plan** : [MO42](06-grande-industrie.md#mo42).
- **Mods** : TFMG (arc), Alloyed (recette), Excavate (CF).
- **Mod** : TFMG CE : trois électrodes de graphite, minerai + fondant + coke → 90 acier + 160 laitier.
- **Réel** : convertisseur à oxygène : lance à 7–10 bars, 20 minutes, carbone de 4 % à 0,3–0,9 %, bain à 1 700 °C.
  Source : en.wikipedia.org/wiki/Basic_oxygen_steelmaking. Four à arc : ~440 kWh/t, arc à 3 000 °C.
  Source : en.wikipedia.org/wiki/Electric_arc_furnace.
- **Écart** : ôter 37 kg de carbone par tonne demande ~49 kg d'oxygène et libère ~340 MJ. Cela suffit à chauffer
  l'acier de ~480 °C : voilà pourquoi le convertisseur ne brûle aucun combustible.
- **Verdict** : refaire selon la loi, avec le convertisseur à air de Bessemer avant l'oxygène.
- **Chez nous** : en partie. `chimie.rs` `reagir` brûle déjà le carbone dissous (famille Carbure).
  Manque : souffler un gaz dans un bain, silicium, manganèse, phosphore. RK13, RK37. Arc : RN48 et RD14.
- **Atelier** : poire en tôle d'acier Ø 60 cm × 1 m, doublée de 10 cm de briques réfractaires (~400 kg en tout),
  six trous de 6 mm au fond, tourillons, boîte à vent. Vent de la turbine ou d'un ventilateur.

<a id="12"></a>

#### 12. Coulée : poche, répartiteur, moule
- **Dans notre plan** : [MO14](02-travailler-la-matiere.md#mo14), [MO42](06-grande-industrie.md#mo42).
- **Mods** : Create Metallurgy, Molten Metals, TFMG, Foundry, Precise Manufacturing, Vintage Improvements.
- **Mod** : Create Metallurgy : robinet 50 mB/tic, poche, répartiteur, table 90 mB → lingot en 60 tics
  (`create-metallurgy/.../casting/CastingBlockEntity.java:121-141`). Moules usables ou perdus. Stalactites de métal.
- **Réel** : Chvorinov : temps = B × (volume ÷ surface)². Retrait : acier 1,6–2,1 %, fonte 0,8–1,3 %, aluminium 1,3 %.
  Coulée : acier ~1 650 °C, fonte grise ~1 400 °C. Sources : web.mit.edu/2.008/www/lectures (Casting 05S).
  Coulée continue : 1,4 m/min pour une brame (en.wikipedia.org/wiki/Continuous_casting).
- **Écart** : 3 s pour un lingot, c'est bien trop court. Un pavé de 10 kg met des minutes dans le sable.
- **Verdict** : refaire selon la loi. Garder : poche, répartiteur, moule perdu ou permanent, bavure, retassure.
- **Chez nous** : en partie. Fusion et alliages (`fusion_alliage`, 11 diagrammes). Creuset et moule dans
  `exemples/fours.rs`. **La coulée donne un tas, pas une pièce à la forme du moule.** C'est le trou n° 1.
  Atelier de fonderie : 1 cm à 8 m (`docs/plan-ateliers.md`). Lot à créer ou à joindre à RN43.
- **Atelier** : châssis de bois 40 × 40 × 30 cm rempli de sable (70 kg), modèle de bois 2 % plus grand.
  Poche d'acier doublée de terre : 20 kg de fonte par deux personnes.

<a id="13"></a>

#### 13. Laminage et tréfilage
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15).
- **Mods** : Crafts & Additions, Vintage Improvements, TFMG, Excavate (CF).
- **Mod** : Crafts & Additions : lingot → 2 tiges, plaque → 2 fils, en 120 tics (`config/CommonConfig.java:205`).
  Ni température, ni effort, ni écrouissage.
- **Réel** : laminage : effort F = σ·l·√(R·Δh). Prise max Δh = f²·R (en.wikipedia.org/wiki/Rolling_(metalworking)).
  Tréfilage : −15 à −45 % de section par passe, filière à 6–15°, recuit au-delà de −50 %
  (en.wikipedia.org/wiki/Wire_drawing).
- **Écart** : barre de 10 cm de large, 20 → 15 mm, rouleaux Ø 30 cm, acier à 1 100 °C (σ ~120 MPa, à vérifier) :
  ~33 tonnes de poussée et ~28 kW à 30 tr/min. Notre turbine de 5 m donne 11,7 kW : tourner à 12 tr/min.
  Fil de cuivre 3 → 2,6 mm (~300 MPa, à vérifier) : ~65 kg de traction. Un homme au treuil suffit.
- **Verdict** : refaire selon la loi. Très bonne machine pour la roue à eau.
- **Chez nous** : RN43 donne l'effort. Manquent : changer la forme d'une pièce et écrouir (RD14).
  Plus de module d'Young, ni de limite élastique, ni de dureté dans `matieres.rs` : champs à ajouter.
- **Atelier** : laminoir : deux cylindres de fonte Ø 30 × 40 cm (200 kg l'un), cage de fonte 300 kg, vis de serrage.
  Banc à tirer : filière d'acier trempé à dix trous, pince, treuil de bois. Tenir à la forge.

<a id="14"></a>

#### 14. Tour, cintreuse, martinet, meule
- **Dans notre plan** : [MO16](02-travailler-la-matiere.md#mo16), [MO15](02-travailler-la-matiere.md#mo15).
- **Mods** : Vintage Improvements, Create Metallurgy (meuleuse), Mechanical Extruder, Odds 'n' Ends (tour à copier).
- **Mod** : Vintage : tour à deux vitesses (broche rapide, chariot moyen), 200 tics
  (`create-vintage-improvements/.../lathe/LatheRotatingBlockEntity.java:258-270`). Cintreuse à têtes usées.
  Martinet à came : trois coups.
- **Réel** : coup de martinet E = m·g·h. 200 kg tombant de 50 cm : 981 J. À un coup par seconde : 1 kW.
  Cintrage : on dépasse la limite élastique à la surface ; la pièce revient un peu.
- **Verdict** : reprendre le tour et le martinet ; refaire l'effort selon la loi.
- **Chez nous** : RN43 les nomme déjà (martinet, tour, scie). Came et arbre dans `exemples.rs` (`came`, `arbre`).
  Manque : usure et dureté de l'outil. L'atelier a déjà un centre d'usinage et un tour d'horloger.
- **Atelier** : martinet : tête d'acier 200 kg, manche de chêne 2 m, arbre à trois cames Ø 20 cm, enclume de fonte 400 kg.

<a id="15"></a>

#### 15. Centrifugation, tamis, vibration
- **Dans notre plan** : [MO18](02-travailler-la-matiere.md#mo18), [MO12](02-travailler-la-matiere.md#mo12).
- **Mods** : Vintage Improvements, Destroy, Pipes'n Physics (en véhicule), Sifting, Split the Atom.
- **Mod** : Vintage : quatre bassins équilibrés obligatoires, vitesse mini
  (`centrifuge/CentrifugeBlockEntity.java:254-265`). Tamis : mailles qui s'usent, huit objets par tour.
- **Réel** : accélération = ω²·r. 3 000 tr/min à 10 cm : ~1 000 fois la pesanteur.
  Sédimentation de Stokes : v = 2·Δρ·a·r² ÷ 9µ. Tamis : on trie par taille de maille.
- **Verdict** : reprendre l'équilibre des bassins (un rotor déséquilibré casse) et le tri par maille.
- **Chez nous** : en partie. `machine.rs` `eclater` fait déjà éclater un disque trop rapide.
  Manque : balourd, séparation de deux liquides, grosseur des grains après broyage. RS27, RT27.
- **Atelier** : bol d'acier Ø 30 cm, paroi 1 cm (8 kg), axe sur deux paliers, courroie ×10 depuis la roue.
  Tamis : cadre de bois, toile de cuivre ou de laiton à mailles de 1, 2, 5 mm.

<a id="16"></a>

#### 16. Soudage par friction, découpe au laser
- **Dans notre plan** : [MO05](01-mecanique.md#mo05), [MO15](02-travailler-la-matiere.md#mo15).
- **Mods** : Springs (friction), Vintage (laser), Mining Laser (CF, à écarter).
- **Mod** : deux arbres qui tournent en sens inverse se soudent (`createsprings/.../friction_welder/WelderBlockEntity.java:207`).
- **Réel** : chaleur = couple de frottement × écart de vitesse. L'acier se soude pâteux, sous forte pression.
- **Verdict** : friction : reprendre, tard. Laser : écarter tant que l'optique de puissance n'existe pas (RN54).
- **Chez nous** : manque. Frottement de deux disques possible, mais pas l'assemblage de deux pièces chaudes.
  La forge sait déjà souder à chaud au marteau : vérifier qu'elle suffit.
- **Atelier** : tour lourd de fonte, 1 500 kg, deux mandrins, vis de poussée, volant de 200 kg.

### C. Transmettre la force

<a id="17"></a>

#### 17. Ressort, volant d'inertie, batterie cinétique
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08).
- **Mods** : Springs, Bits 'n' Bobs, Connected, Vintage (enrouleuse), Spring Loaded (CF : moteur à ressort de torsion).
- **Mod** : Springs : réserve de 160 000 su·s, couple constant (`createsprings/.../CreateSprings.java:84`). Pas de masse.
- Bits 'n' Bobs : I = Σ m·r² des blocs, E = ½·I·ω² : juste (`create-bits-n-bobs/.../FlywheelMovement…:98-164`).
  Plafond 64 tr/min (`foundation/config/BnbServerConfig.java:26-30`). Désactivé par défaut.
- Connected : 512 su·h rendus à 64 tr/min (`create_connected/.../config/CServer.java:24-27`).
- **Réel** : ressort d'acier : E/m = τ²÷(2·G·ρ). Fil à musique 2 450 MPa, G 72 GPa (makeitfrom.com, ASTM A228)
  → ~800 J/kg au mieux. Volant : E = ½·I·ω², limité par l'éclatement.
- **Écart** : 10 kg de ressort = 8 kJ = monter une personne de 60 kg de 14 m. C'est peu : un ressort ne nourrit pas une usine.
  Volant de fonte 500 kg, rayon 50 cm, 300 tr/min : 31 kJ, soit 1 kW pendant 31 s.
- **Verdict** : reprendre le volant ; refaire le ressort selon la loi.
- **Chez nous** : volant : existe (`exemples.rs` `volant`, `eclater`). Ressort : manque.
  Il faut E et la limite élastique par matière. RN41.
- **Atelier** : ressort spirale d'horloge : ruban d'acier 2 cm × 0,3 mm × 3 m (0,14 kg), trempé à la forge.
  Volant : jante de fonte Ø 1 m, 500 kg, coulée en deux moitiés boulonnées.

<a id="18"></a>

#### 18. Manège à bêtes et tapis de marche
- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md).
- **Mods** : Horse Power, Horse Power Together Strong (CF), Treadmill, Hamster Wheel (non lu).
- **Mod** : cheval 512 su, vache 256, loup 128, 4 tr/min, piste de 7 × 7. La glace double la force : faux
  (`createhorsepower/.../config/Config.java:16-70`). Pas de fatigue. Treadmill : la faim monte avec la vitesse.
- **Réel** : un cheval de 540 kg tire ~46 kg toute la journée à 4 km/h : ~510 W. Pointes de plus de 10 chevaux, courtes.
  Sources : newspapers.lib.utah.edu (fiche 5186723) ; Nature 364, 195 (1993, Stevenson et Wassersug).
- **Écart** : bras de 5 m : 2,1 tr/min et ~2 300 N·m. La meule veut ~60 tr/min : engrenage × 30.
- **Verdict** : reprendre, avec couple qui baisse quand la vitesse monte, fatigue, eau et foin.
- **Chez nous** : manque. RN42 (manège) et RV45 (bêtes attelées). Bon premier moteur, avant la roue à eau.
- **Atelier** : mât de chêne Ø 25 cm × 3 m (100 kg), bras de 5 m, roue dentée de bois Ø 2 m, piste de terre Ø 11 m.

<a id="19"></a>

#### 19. Chaînes, courroies, engrenages
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO03](01-mecanique.md#mo03).
- **Mods** : Transmission, Bits 'n' Bobs, Extended Cogwheels, Connected, Compact Gearbox, Torque Link (CF).
- **Mod** : même vitesse partout, aucune force limite. Bits 'n' Bobs trace la chaîne autour de plusieurs pignons
  (`.../cogwheel_chain/graph/CogwheelChainPathfinder.java`), 64 roues et 64 blocs au plus. On s'y accroche.
- **Réel** : chaîne à rouleaux : ~98 %. Pas 12,7 mm : casse à 1 417 kg. Usée à 3 % d'allongement.
  Source : en.wikipedia.org/wiki/Roller_chain. Courroie : 90–98 %, glissement 0,5–1 %
  (en.wikipedia.org/wiki/Belt_(mechanical)). Rapport = dents menées ÷ dents menantes.
- **Écart** : nos limites sont justes : courroie de cuir 1 500 N, roues lisses 300 N, roues dentées 20 000 N.
- **Verdict** : reprendre le tracé de chaîne libre ; garder nos limites.
- **Chez nous** : courroies et dents : existe (`machine.rs:1261-1276`, `dents`). Chaîne, vraie dent : RN41.
  Courroie sur un véhicule : `server/src/engins.rs` `courroie_use`.
- **Atelier** : pignons d'acier Ø 10 et 30 cm, dents taillées au centre d'usinage. Chaîne : plaques 2 mm et axes 4 mm.
  Un mètre de chaîne au pas de 12,7 mm : ~0,7 kg.

<a id="20"></a>

#### 20. Cardan et renvoi d'angle
- **Dans notre plan** : [MO04](01-mecanique.md#mo04), [MO03](01-mecanique.md#mo03).
- **Mods** : Cardan Shafts (fermé : relie deux engins qui bougent), Petrol's Parts, Neatworks (joint souple, fermé).
- **Mod** : Petrol's Parts : l'arbre coudé garde la vitesse exacte (`petrols-parts/.../cornerShaft/CornerShaftBlockEntity.java`).
- **Réel** : un cardan seul fait battre la sortie entre cos β et 1/cos β : ±24 % à 36°. Limite ~45°.
  Deux cardans en phase, à angles égaux, s'annulent. Source : uomustansiriyah.edu.iq (cours « joint universel »).
  Renvoi à 90° : deux pignons coniques.
- **Verdict** : reprendre ; le battement réel est un beau phénomène à montrer.
- **Chez nous** : manque. Nos arbres ne tournent que selon x, y, z ; les axes obliques sont impossibles.
  Solution : un joint avec une vitesse de sortie variable, entre deux morceaux. À joindre à RN41.
  Le renvoi d'angle est faisable dès qu'existe la roue conique.
- **Atelier** : deux fourches d'acier forgé, croisillon de 4 tourillons Ø 2 cm, bagues de bronze : 4 kg.

<a id="21"></a>

#### 21. Boîte de vitesses, différentiel, train planétaire
- **Dans notre plan** : [MO06](01-mecanique.md#mo06).
- **Mods** : Petrol's Parts, Compact Transmission, Versatile Gearbox, Connected, Create Mechanical Drive.
- **Mod** : Petrol's Parts : couronne = moyenne des deux sorties, et il casse si trois vitesses se contredisent
  (`petrols-parts/.../differential/DifferentialBlockEntity.java`, méthode tick). Juste.
  Compact : quatre rapports réglables de −4 à +4 (`.../fourspeedtransmission/FourSpeedTransmissionBlockEntity.java`).
- **Réel** : formule de Willis : (ω_soleil − ω_bras) ÷ (ω_couronne − ω_bras) = −dents_couronne ÷ dents_soleil.
  Chaque engrènement perd ~1–2 % (à vérifier).
- **Verdict** : reprendre la boîte à pignons baladeurs, puis le différentiel.
- **Chez nous** : en partie. Rapports par rayons, oui. Roue portée par une roue : seulement dans un engin.
  Boîte à baladeur (on glisse une roue) : possible avec `Coulisseau`. À essayer. Différentiel, planétaire : RN41.
- **Atelier** : boîte de fonte 40 × 30 × 25 cm, deux arbres d'acier Ø 3 cm, six roues, fourche, huile : 45 kg.

<a id="22"></a>

#### 22. Embrayages, frein, goupille, roue libre
- **Dans notre plan** : [MO05](01-mecanique.md#mo05).
- **Mods** : Connected, Encased, Petrol's Parts, Mechanical Drive.
- **Mod** : embrayage centrifuge réglé sur une vitesse (`create_connected/.../CentrifugalClutchBlockEntity.java`).
  Goupille qui casse en surcharge. Roue libre. Frein 16 384 su. Embrayage auto sur charge ou vitesse
  (`createcasing/.../AutoClutchBlockEntity.java:62-65`). Arbre en bois limité à 32 tr/min (`config/CCKinetics.java:18`).
- Petrol's Parts : deux plateaux qui glissent chauffent une casserole (`frictionHeater`). Joli.
- **Réel** : couple = µ·F·R·nombre de faces. µ 0,3–0,6 (métal fritté), baisse au chaud et en glissant.
  Sources : brevet US 6316086 ; clok.uclan.ac.uk/32146. Frein : chaleur = ½·m·v².
- **Écart** : 5 000 N sur un rayon de 15 cm, deux faces, µ 0,35 : 525 N·m.
  Arrêter une charrette de 500 kg à 18 km/h : 6,3 kJ dans le disque.
- **Verdict** : reprendre tous. Ce sont des pièces simples et utiles.
- **Chez nous** : manque un µ par paire de matières ; il n'y a que des prises fixes (300 N en roue lisse).
  Goupille : la casse en torsion existe pour un engin (`engin/casse.rs:177`) ; l'étendre aux arbres (RN43).
  Chaleur de frottement : oui. Aucun lot ne nomme le frein : à joindre à RN41.
- **Atelier** : deux disques d'acier Ø 30 cm × 1 cm (5,5 kg l'un), garniture de bois dur ou de cuir clouée, levier.
  Goupille : clou de laiton Ø 4 mm en travers de l'arbre.

<a id="23"></a>

#### 23. Roulement linéaire, glissière
- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26).
- **Mods** : Linear Bearing (fermé), Create Mechanical Drive (vérin mécanique).
- **Mod** : l'assemblage coulisse au lieu de tourner.
- **Réel** : glissière graissée µ ~0,1 ; rail à billes ~0,002 à 0,005 (à vérifier).
- **Verdict** : reprendre la glissière à queue d'aronde et le vérin à vis.
- **Chez nous** : existe pour un piston (`Coulisseau` dans `fluides.rs`, course 48 cases). Charge sur glissière : à essayer.
- **Atelier** : deux rails d'acier 3 × 3 × 100 cm (7 kg l'un), chariot à quatre patins de bronze, graisse.

### D. Fluides, chaleur et froid

<a id="24"></a>

#### 24. Turbines : vapeur, eau, vent
- **Dans notre plan** : [MO46](06-grande-industrie.md#mo46).
- **Mods** : CROWNS, Split the Atom, Steam Turbines, Picky Wheels, Twister Mill ; Real Water Wheel, Massive Turbines (CF).
- **Mod** : Split the Atom : entrée 70 bars, sortie 0,1 bar, rendement d'étage 0,65, mécanique 0,97
  (`split-the-atom/.../turbine/TurbineTuning.java:5-20`). Condenseur à 15 °C d'écart. Tour de refroidissement à tirage.
- CROWNS : détente isentropique par étage avec tables de vapeur (`crowns/.../turbine/SteamCurrent.java:296-343`).
- Picky Wheels : il faut de la place : 512 blocs d'eau près de la roue, 804 m² libres autour du moulin
  (`createpickywheels/.../common/Configuration.java`). Une bonne intuition, notre noyau fait mieux.
- **Réel** : vapeur : rendement isentropique 20–90 % (en.wikipedia.org/wiki/Steam_turbine). Vent : Betz 16/27.
- **Verdict** : reprendre le condenseur, la tour et l'idée de la place libre.
- **Chez nous** : existe pour eau et vent (`machine.rs` `souffle`) : 11,7 kW sous 5 m de chute, moulin à 11 %.
  Turbine à vapeur, condenseur, Carnot : RN47. Les tables de vapeur sont prêtes (`eau.rs`, IAPWS).
- **Atelier** : roue de turbine à vapeur : disque d'acier Ø 40 cm, 60 ailettes, 20 kg, dans une caisse de fonte.
  Condenseur : 40 tubes de cuivre Ø 2 cm × 1,5 m dans un bac d'eau (30 kg).

<a id="25"></a>

#### 25. Moteur Stirling et réseaux de chaleur
- **Dans notre plan** : [MO47](06-grande-industrie.md#mo47), [RN47](../plan-realisme-astral/04-machines.md).
- **Mods** : New Age, Dreams & Desires, Create Heat, Heat Pipe, Petrol's Parts.
- **Mod** : New Age : 50 de chaleur par seconde → 16 tr/min (`create-new-age/.../StirlingEngineBlockEntity.java`).
  Sa pompe à chaleur ne demande aucun travail : faux. Heat Pipe : somme des sources sans distance : faux.
- **Réel** : rendement ≤ 1 − T_froid/T_chaud. Record soleil vers réseau : 31,25 % (newsreleases.sandia.gov, 2008).
- **Écart** : entre 500 °C et 30 °C : au plus 61 %. Un petit moteur fait ~5–15 % (à vérifier).
- **Verdict** : refaire selon la loi.
- **Chez nous** : sans doute déjà faisable : deux cylindres, deux pistons décalés de 90°, un feu et de l'eau.
  Le noyau chauffe et refroidit les gaz des cavités (`fluides.rs`, `chauffer`). **À essayer sans code.** RN47.
- **Atelier** : cylindre chaud de cuivre Ø 10 cm, déplaceur de tôle, cylindre froid Ø 6 cm, volant 15 kg : 35 kg en tout.

<a id="26"></a>

#### 26. Soleil chauffant, lumière qui porte l'énergie
- **Dans notre plan** : [MO47](06-grande-industrie.md#mo47), [MO72](08-espace.md#mo72), [RN47](../plan-realisme-astral/04-machines.md).
- **Mods** : New Age (miroir et ciel), Solar Powered, Optical.
- **Mod** : Optical : la vitesse de l'arbre choisit la lumière : radio, micro-onde, visible, gamma. Le récepteur
  rend tout, sans perte, jusqu'à 128 blocs (`optical/.../BeamHelper.java:329-345`). Faux sur tous les points.
- **Réel** : soleil ~1 kW/m². Miroir parabolique de 10 m² : ~10 kW au foyer.
- **Verdict** : écarter le rayon magique. Vrai remplaçant : miroir concentrateur sur une chaudière.
- **Chez nous** : soleil déjà calculé (`soleil_sur`). Manque : reflet, absorption (RN54).
- **Atelier** : 20 miroirs de verre argenté 70 × 70 cm (8 kg l'un) sur un cadre, visée à la main vers une cuve noire.

<a id="27"></a>

#### 27. Tuyaux, siphon, coup de pompe
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md).
- **Mods** : Pipes'n Physics, Hydraulics Source, Steam Turbines, High/Synthetic Pressure (sources non trouvées).
- **Mod** : Pipes'n Physics résout le réseau comme un circuit : hauteur d'eau = tension, tuyau = conductance
  (`create-pipes-n-physics/.../NetworkSolver.java`). Coude = 5 blocs de tuyau. Le siphon désamorce au-delà de 8 m
  (`PipesNPhysicsConfig.java:180-240`). Calcul implicite : jamais d'oscillation.
- **Réel** : Darcy : ΔP = f·(L/D)·½ρv². L'eau ne monte pas par aspiration au-delà de ~10 m.
- **Écart** : tuyau Ø 5 cm, 50 m, 2 L/s : ~1,2 m de hauteur perdue.
- **Verdict** : reprendre le siphon qui casse et la hauteur affichée en mètres.
- **Chez nous** : existe et c'est mieux (`darcy`, `idelchik`, `sonique`, `glouglou`). Cavitation : à vérifier.
- **Atelier** : tuyaux de cuivre, plomb interdit pour l'eau à boire, coudes à grand rayon, robinet de laiton.

<a id="28"></a>

#### 28. Air comprimé et hydraulique
- **Dans notre plan** : [MO32](04-lever-creuser-batir.md#mo32), [MO19](02-travailler-la-matiere.md#mo19).
- **Mods** : Compressed Creativity, Hydraulics Source, Dreams & Desires (presse), Stuff 'N Additions.
- **Mod** : compresseur 2 048 su → 10 mL/tic à 128 tr/min ; moteur à air 1 024 su à 3 bars
  (`compressedcreativity/.../CommonConfig.java:132-188`).
- **Réel** : sur 100 de travail, ~9 arrivent à l'outil (natural-resources.canada.ca, guide air comprimé).
  Presse de Pascal : force × (grand piston ÷ petit piston).
- **Écart** : petit piston Ø 2 cm, grand Ø 20 cm : force × 100. Avec 30 kg au levier (bras ×10) : 30 t.
- **Verdict** : reprendre la presse hydraulique. Elle remplace vingt machines de mods.
- **Chez nous** : presque prêt : pompe (`exemples.rs:387`), cuve, piston. Liquide : l'eau suffit (presse de Bramah).
  Compresseur d'air : piston et clapets, à essayer. RN43 et RN47.
- **Atelier** : presse : bâti de fonte 400 kg, grand cylindre Ø 20 cm paroi 3 cm, joint de cuir gras, pompe à levier.

<a id="29"></a>

#### 29. Froid industriel et air liquide
- **Dans notre plan** : [MO52](06-grande-industrie.md#mo52).
- **Mods** : Frostworks (CF 156 220), New Age (pompe à chaleur fausse).
- **Mod** : Frostworks : compresseur, détendeur qui rend du travail, colonne d'air à 8 étages, liquide froid stocké
  (`create-frostworks/.../FwConfig.java:153-255`). Chambre froide isolée jusqu'à 20 000 cases. Joli ensemble.
- **Réel** : azote 77,4 K, oxygène 90,2 K, argon 87,3 K (en.wikipedia.org/wiki/Air_separation).
  Oxygène gazeux ~200 kWh/t ; azote liquide ~430 kWh/t calculé (PMC7597247). Froid : COP ≤ T_f ÷ (T_c − T_f).
- **Écart** : une chambre à −20 °C par 30 °C : au mieux 5 kWh de froid pour 1 kWh.
- **Verdict** : refaire selon la loi. L'oxygène liquide ouvre l'aciérie (mécanisme 11).
- **Chez nous** : manque. Le gaz se réchauffe et se refroidit à la détente, mais rien ne se liquéfie que l'eau.
  RN56 (froid), RD15 (isolants), RD16 (fluides du froid). L'eau ne gèle pas encore.
- **Atelier** : compresseur à piston, serpentin de cuivre de 30 m, détendeur, caisse de bois bourrée de sciure 20 cm.

### E. Sous la terre

<a id="30"></a>

#### 30. Forer, pomper, miner un gisement
- **Dans notre plan** : [MO44](06-grande-industrie.md#mo44), [MO35](04-lever-creuser-batir.md#mo35), [RM41](../plan-realisme-astral/07-monde.md).
- **Mods** : Ore Excavation, TFMG, Diesel Generators, Create RNS, Deep Drilling, Molten Vents, Excavate (CF).
- **Mod** : Ore Excavation : 1 000 unités × 15 à 40 par gisement, mais **infini par défaut**
  (`create-ore-excavation/.../Config.java:23-38`). Mèches par dureté, boue de forage, carotteuse.
- TFMG CE : gisement presque sans fin : une chance sur 900 000 ÷ débit de perdre une unité
  (`create-tfmg-ce/.../PumpjackBaseBlockEntity.java:109,167`). Pompe à balancier, vraie tige.
- **Réel** : énergie mini pour casser ≈ résistance à la compression (Teale 1965 ;
  link.springer.com/article/10.1007/s10706-020-01577-y). Granite ~250 MPa = 250 MJ/m³.
- **Écart** : trou Ø 10 cm × 10 m dans le granite : 20 MJ au mieux, dix fois plus en vrai. Notre turbine : ~5 h.
  Pomper 1 m³ de pétrole par jour de 500 m : ~48 W. Un petit balancier suffit.
- **Verdict** : reprendre carotteuse, boue, balancier ; écarter tout gisement infini.
- **Chez nous** : 149 419 vrais gisements (`shared/src/planete/gisements.rs`). Forer : RM41. Pétrole : RM34.
  Le derrick actuel (`server/src/gens.rs:21`) est un jouet à remplacer.
- **Atelier** : trépan de fer forgé 60 kg, câble de chanvre, tréteau de bois 6 m, balancier (forage au câble, chinois).
  Balancier à pétrole : poutre de chêne 5 m, contrepoids 300 kg, tige d'acier Ø 1,5 cm.

<a id="31"></a>

#### 31. Chercher par le son
- **Dans notre plan** : [RM36](../plan-realisme-astral/07-monde.md), [RP54](../plan-realisme-astral/08-savoir-et-progression.md).
- **Mods** : Geo Resonance, Destroy (sismographe-énigme), Ore Excavation (détecteur magique).
- **Mod** : Geo Resonance : camion vibreur, jusqu'à huit échos, bruit 0,08 à 0,1, réponses de plus ou moins de confiance.
- **Réel** : rebond R = (ρ2·V2 − ρ1·V1) ÷ (ρ2·V2 + ρ1·V1). Une couche plus fine que la demi-longueur d'onde est invisible
  (epa.gov/environmental-geophysics/seismic-reflectivity).
- **Verdict** : refaire selon la loi, avec l'incertitude. Très bon jeu, sans magie.
- **Chez nous** : manque. RM36 (prospecter). Il faut une vitesse du son par roche : densité connue, module à ajouter.
- **Atelier** : masse de fonte 50 kg qui tombe d'un trépied, six tiges à aimant et bobine (géophones), cylindre noirci.

### F. Chimie et matières nouvelles

<a id="32"></a>

#### 32. Chimie moléculaire, acides, titrage
- **Dans notre plan** : [MO49](06-grande-industrie.md#mo49), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md),
  [RP49](../plan-realisme-astral/08-savoir-et-progression.md).
- **Mods** : Destroy, Create Chemistry, Petrochem.
- **Mod** : Destroy décrit une molécule comme un graphe d'atomes et de liaisons. Il reconnaît les groupes et applique
  ~40 réactions générales à ~170 molécules (`destroy/.../chemistry/legacy/`).
  Vitesse k = A·exp(−Ea ÷ RT)·concentrations (`LegacyReaction.java:210`). Par défaut A = 10 000, Ea = 25 kJ/mol.
  L'énergie suit la loi de Hess. Acides par pKa. Cuves à pression max : verre 1 bar, inox 10 bars ; au-delà, explosion.
  Colorimètre à travers le verre, mais pas de burette ni de pH affiché.
- **Réel** : équilibre K = exp(−ΔG ÷ RT). Titrage : on ajoute une base connue jusqu'au virage ; C1·V1 = C2·V2.
- **Écart** : notre noyau fait déjà Gibbs et Arrhenius, mais pour des substances, pas des molécules.
- **Verdict** : reprendre : groupes et réactions générales, cuves qui cèdent, colorimètre. Ajouter la burette, absente ici.
- **Chez nous** : en partie (`chimie.rs` : `reactions`, `equilibrer`, `reagir` ; 106 substances, 35 éléments).
  Manquent : hydrocarbures, ammoniac, oxydes d'azote, HCl, HNO3, phosphore, ions dissous, pH.
  RP49 (laboratoire), RK25 (engrais), RD16.
- **Atelier** : ballon de verre, burette graduée 50 mL (tube Ø 1 cm × 60 cm), alambic de cuivre, balance à 0,1 g,
  brûleur à gaz de laiton, serre-tube. Masse : ~5 kg.

<a id="33"></a>

#### 33. Électrolyse
- **Dans notre plan** : [MO49](06-grande-industrie.md#mo49), [MO13](02-travailler-la-matiere.md#mo13).
- **Mods** : TFMG, Petrochem, Destroy, Create Nuclear Tech (fermé).
- **Mod** : Petrochem : eau 300 → hydrogène 200 + oxygène 100 : le bon rapport deux pour un.
  Sel et eau → soude + chlore + hydrogène. TFMG exige au moins 5 A.
- **Réel** : m = M·I·t ÷ (n·F). Notre noyau : hydrogène 53 kWh/kg à 2 V, aluminium 17 kWh/kg, vérifié.
- **Verdict** : rien à prendre, nous faisons mieux.
- **Chez nous** : existe (`fluides/cuves.rs` `surtension`, `deposer`). Gaz dangereux : RN46. Oxygène en bouteille : RN56.
- **Atelier** : bac de verre ou de ciment, électrodes de graphite et de fer, cloche de verre pour les gaz.

<a id="34"></a>

#### 34. Cristaux et silicium pur
- **Dans notre plan** : [MO51](06-grande-industrie.md#mo51).
- **Mods** : Crystallized, Photomovement (cristal taillé par recette).
- **Mod** : des cristaux qui repoussent tout seuls. Recette et infini.
- **Réel** : sel : on évapore, on refroidit. Silicium : bain à 1 425 °C, germe tiré en tournant (Czochralski), jusqu'à 2 m.
  Fusion de zone : l'impureté suit le liquide ; germanium pur à un pour dix milliards.
  Sources : en.wikipedia.org/wiki/Czochralski_method ; en.wikipedia.org/wiki/Zone_melting.
- **Verdict** : écarter la repousse ; refaire la cristallisation et la fusion de zone.
- **Chez nous** : en partie. `soluble` et `lessiver` font dissoudre. Manquent : recristalliser, ségrégation dans le solide.
  Fiche 05 (silicium pur manquant). Aucun lot ne le nomme : à créer.
- **Atelier** : creuset de quartz Ø 10 cm, four à résistance de graphite, tige d'acier, moteur lent, cloche d'argon.

<a id="35"></a>

#### 35. Caoutchouc, plastique, alcool
- **Dans notre plan** : [MO48](06-grande-industrie.md#mo48).
- **Mods** : TFMG, Rubberworks, Polymer, Destroy ; The Kitchen Must Grow, Brewing (CF) ; Diesel Generators (fermenteur).
- **Mod** : Rubberworks : saignée d'un arbre, débit qui chute avec la vitesse. TFMG : naphta → éthylène → plastique.
  Diesel Generators : plantes + poudre d'os → éthanol en 400 tics.
- **Réel** : latex qui coagule, puis soufre à chaud (vulcanisation). Éthylène en chaîne : polyéthylène.
  Sucre → 0,51 kg d'alcool par kg au plus (PMC5433082). L'alcool bout à ~78 °C (à vérifier).
- **Verdict** : refaire : fermenter, distiller, vulcaniser. Plastique : au dernier âge.
- **Chez nous** : caoutchouc en matière, latex à venir (RT27, RD16). Aucune molécule organique dans `substances.rs`.
  Alcools et cuisine en machine (Kitchen Must Grow, Brewing) : le détail va au thème cuisine.
- **Atelier** : tonneau de chêne 200 L, alambic de cuivre 50 L, serpentin de 5 m. Presse à vulcaniser à vapeur.

### G. Noyau de l'atome

<a id="36"></a>

#### 36. Réacteur nucléaire
- **Dans notre plan** : [MO55](06-grande-industrie.md#mo55).
- **Mods** : Isotope (Going Nuclear), Split the Atom, CROWNS, Create Nuclear, New Age, Nuclear Industry,
  Create Atomic ; Petropower, Mixed Nuclear, NTM Decentralized (CF).
- **Mod** : Isotope : 200 MeV par fission, six groupes de neutrons retardés, effet Doppler, bore, xénon, pompes, arrêt
  (`isotope/.../ReactorPhysics.java:4-9`, `PlantConfig.java:10-16`). Gaine rompue à 1 100 K, UO2 fondu à 3 120 K.
  Split the Atom fait pareil et va jusqu'au corium et à l'hydrogène (`split-the-atom/.../MeltdownTuning.java:5-105`).
  CROWNS suit des rayons de neutrons dans un champ de température. New Age et Create Nuclear : des points de chaleur.
- **Réel** : U-235 : 584 barns aux neutrons lents, 2,43 neutrons, 202 MeV, 83 TJ/kg (en.wikipedia.org/wiki/Uranium-235).
  Puissance après arrêt : 6,5 % tout de suite, 1,5 % à 1 h, 0,4 % à un jour (en.wikipedia.org/wiki/Decay_heat).
  Première pile (1942) : 330 t de graphite, 5 t d'uranium, 41 t d'oxyde, 0,5 W puis 200 W
  (en.wikipedia.org/wiki/Chicago_Pile-1).
- **Écart** : un REP de 1 000 MW électriques laisse encore ~45 MW à une heure. Sans pompe, il fond.
- **Verdict** : refaire selon la loi, bien plus tard. Écarter New Age et Create Nuclear.
- **Chez nous** : manque entièrement. Uranium et UO2 sont des substances sans radioactivité.
  Il faudrait : noyaux, isotopes, diffusion de neutrons, chaleur résiduelle, doses. RP51 ne couvre que la mesure.
  Premier pas réaliste : la pile au graphite, à uranium naturel, sans enrichir. Un monument, pas une machine.
- **Atelier** : pile : 330 t de graphite pur en briques 10 × 10 × 40 cm (~7 kg l'une), barres de cadmium ou de bore.
  Il faut une ville, pas un joueur. Série après la première brique.

<a id="37"></a>

#### 37. Radioactivité et dose
- **Dans notre plan** : [MO55](06-grande-industrie.md#mo55), [RV51](../plan-realisme-astral/06-vivant.md).
- **Mods** : Isotope, Split the Atom, New Age, Create Nuclear, Destroy (combinaison).
- **Mod** : Isotope : dose en 1/r² : 5,5·10⁻⁸ par MBq à 1 m (`RadiationMath.java:5,33`). Syndrome dès 1 000 mSv.
  Split the Atom : murs qui arrêtent, nuage qui retombe selon le vent, iode, cancers réglables.
- **Réel** : 20 mSv par an au travail, 1 mSv pour le public (CIPR 103, env.go.jp).
  Maladie dès 0,7 Gy, signes dès 0,35 Gy (en.wikipedia.org/wiki/Acute_radiation_syndrome).
- **Verdict** : reprendre la loi en 1/r² et les écrans. Refuser les zones maudites à bord net.
- **Chez nous** : manque. RP51 (compteur). L'uranium brut et son lingot existent déjà, sans rayonnement. Radon des mines : RM39.
- **Atelier** : compteur : tube de verre et de cuivre Ø 2 × 10 cm, fil de tungstène, gaz, 400 V. À essayer avec le noyau.

### H. Ce qui s'use et ce qui salit

<a id="38"></a>

#### 38. Fumées et pollution
- **Dans notre plan** : [RN46](../plan-realisme-astral/04-machines.md).
- **Mods** : Destroy, TFMG, Smog, Air Quality, Pollution of Create (CF), Slag 'n Embers.
- **Mod** : Destroy : fumée, effet de serre, ozone, pluie acide. TFMG : dioxyde de carbone des moteurs.
- **Réel** : CO + sang : mort dans un garage fermé. SO2 + eau : acide.
- **Verdict** : reprendre, sans barre de pollution magique : des gaz réels qui bougent.
- **Chez nous** : gaz calculés, lieux clos RN46, feu RN50. Le SO2 existe déjà.
- **Atelier** : rien. Une cheminée de brique haute de 6 m tire mieux et éloigne la fumée.

<a id="39"></a>

#### 39. Usure
- **Dans notre plan** : [MO10](01-mecanique.md#mo10).
- **Mods** : Wear & Tear, Deep Drilling, Vintage, Steam Powered (illisible).
- **Mod** : usure selon vitesse^0,75, surcharge > 75 %, survitesse, inversion brutale, grincement six secondes avant
  (`create-wear-tear/.../WearConfig.java:51-102`). Pièces de qualité inégale de ±25 %.
- **Réel** : Archard : volume usé = K·F·L ÷ dureté. L'huile divise K par 100 et plus (à vérifier).
- **Verdict** : refaire selon la loi, garder l'avertissement sonore.
- **Chez nous** : événement `Use` présent, sans dureté ni huile. Aucun lot : à joindre à RN41.
- **Atelier** : burette d'huile de cuivre, coussinet de bronze remplaçable, graisse de suif.

<a id="40"></a>

#### 40. Mécanismes vus seulement sur CurseForge (fiches, sans code)
- **Dans notre plan** : [MO45](06-grande-industrie.md#mo45), [MO42](06-grande-industrie.md#mo42), [MO44](06-grande-industrie.md#mo44),
  [MO47](06-grande-industrie.md#mo47).
Code fermé ou introuvable : ce sont des descriptions, pas des lectures. Téléchargements CurseForge entre parenthèses.
- **Engine Engineer** (15 873) : V8 monté pièce par pièce, allumage dans le vrai ordre ; en ligne, V, à plat, Wankel ;
  turbo et compresseur ; bruit d'échappement calculé depuis l'ordre d'allumage. Idée à reprendre (mécanisme 8).
- **Petropower** (18 899) : raffinage, V6 par modules, réacteur d'avion, plein par tuyau, réacteur nucléaire à eau.
- **Excavate** (10 570) : godets à dents, tête de tunnelier, tuyaux d'aspiration, trommel, haut fourneau riveté, poche,
  laminoir, martinet. Vrais tas de déblais. Le trommel (tambour troué qui tourne) est à joindre au mécanisme 15.
- **Kitchen Must Grow** (860 292) et **Brewing** (21 163) : alcools et aliments en machine ; voir le mécanisme 35.
- **Electric Trains** (116 756) : fils de contact pour trains ; voir le mécanisme 3.
- **Real Water Wheel** (10 848) : roue qui compte la hauteur de chute. Notre noyau le fait déjà.
- **Massive Turbines** (12 250) : grosses turbines à vapeur vers courant ; voir les mécanismes 1 et 24.
- **Horse Power Together Strong** (35 354) : plusieurs bêtes sur un même manège ; à prévoir dans RN42.
- **Rickety Water Wheel** (132 680) : roue à eau qui s'use ; voir le mécanisme 39.
- **Going Nuclear** (20 918), **Mixed Nuclear** (23 096), **NTM Decentralized** (19 293), **Atomicreate** (25 830) : atome.
- **Asbestos and More** (15 990) : l'amiante. Idée utile : une poussière qui rend malade bien des années après.
- **Ages** (135 436) : ordre des époques techniques, sans mécanisme décrit.
- **Broken Bad** (2 629 700 au total) : suite chimique fictive. Notre règle : principe général seulement, rien à reprendre.

## 3. Mods écartés

| mod ou groupe | pourquoi |
|---|---|
| Câbles de Crafts & Additions, New Age, TFMG CE | transport sans perte ; remplacer par la vraie résistance |
| Optical | un rayon qui porte un arbre sans perte ; remplacer par un miroir concentrateur |
| Mechanical Extruder, Molten Vents, Create Cobblestone | pierre ou minerai sans fin : matière créée de rien |
| Crystallized, gisements infinis par défaut (Ore Excavation, RNS) | repousse et gisement sans fond |
| Horse Power (glace ×2, sans fatigue) | la règle n'a pas de loi ; garder le manège seul |
| Create Nuclear, New Age (réacteurs) | tableau de points de chaleur, sans réaction en chaîne |
| Create Nuclear Furnace (CF), Oritech Compat (CF) | passerelles vers un autre mod, aucun mécanisme neuf |
| Diesel Generators (distillation surchauffée) | 100 de brut donnent 150 de produits |
| Photomovement, pompe à chaleur de New Age | énergie gratuite |
| Stressbound, Wireless Stress, Ender Transmission | force sans arbre ni câble |
| Mechanical Teleporter, Time Manipulator, Mechanical Spawner | magie |
| Create Utilities, Whimsy Wheels, Butter Cat | blagues et objets magiques |
| Stuff 'N Additions | réacteurs dorsaux, exosquelettes : hors de notre échelle |
| Paquets « diamant / néthérite renouvelable » | matière créée de rien |
| Extended Cogwheels, packs d'habillage | aspect seulement (Encased : garder l'embrayage auto) |
| Armory, Gunsmithing | armes à feu ; Precise Manufacturing en fait les pièces. Hors de ce thème |
| Broken Bad | chimie de fiction ; principe général seulement |
| VVVF Simulator | bruit d'onduleur de train ; utile plus tard au son, pas à la physique |
| Create Limited | générateurs qui s'affaiblissent avec le temps : règle de jeu, pas une loi |

## 4. Idées rares à ne pas perdre

- **Synchroscope à trois lampes** avant de coupler deux alternateurs (Electro Energetics).
- **Prise de terre** dont la résistance dépend de la profondeur : 1 à 5 000 Ω pour 10 à 64 m de sol (Power Grid).
- **Choc électrique** selon la distance d'amorçage : plus la tension est haute, plus l'arc saute loin (Electro Energetics).
- **Pile de charbon** qui règle un courant par la pression (Power Grid). Nous avons déjà le charbon en grains ; à essayer.
- **Éclateur** et disjoncteur à arc (Power Grid) : premier interrupteur de haute tension.
- **Différentiel qui casse** si trois arbres exigent trois vitesses contraires (Petrol's Parts).
- **Casserole chauffée par frottement** de deux plateaux (Petrol's Parts). À essayer avec deux plateaux de fonte.
- **Goupille à changer**, moins chère que l'arbre (Connected).
- **Grincement de six secondes** avant la casse : on a le temps d'arrêter la machine (Wear & Tear).
- **Deux bêtes et plus** sur un même manège (Horse Power Together Strong).
- **Chaîne où l'on s'accroche** pour se déplacer (Bits 'n' Bobs). Vrai : un téléski.
- **Cowper** : l'air chaud fait par les fumées du haut fourneau (TFMG). Aucun code neuf à prévoir.
- **Poche, robinet et répartiteur** : trois postes où l'on voit couler le métal (Create Metallurgy).
- **Stalactites de métal** sous un robinet qui goutte (Create Metallurgy).
- **Colorimètre** : lire une concentration par la couleur à travers le verre (Destroy).
- **Hauteur affichée en mètres d'eau** à chaque nœud d'un tuyau (Pipes'n Physics).
- **Débit d'eau qui pousse le navire** : l'eau dans les tuyaux a une inertie (Pipes'n Physics).
- **Carottage puis sismique** : deux mesures qui se complètent, avec leurs erreurs (Ore Excavation, Geo Resonance).
- **Chaleur après l'arrêt** d'un réacteur : il faut encore pomper des jours (Isotope, Split the Atom).
- **Nuage radioactif porté par le vent** (Split the Atom) : notre vent existe déjà.
- **Boîte de contrôle moteur** : si l'huile, l'eau ou l'échappement manquent, le moteur faiblit, puis cale (TFMG).
- **Carte perforée** qui commande une machine (Springs) : vrai métier Jacquard, avant l'électronique.
- **Tour à copier** : un palpeur suit un modèle, l'outil taille la même forme (Odds 'n' Ends).
- **Bruit du moteur calculé** depuis l'ordre d'allumage (Engine Engineer).

### Ordre conseillé (ce qui débloque le plus)

1. **Pièce coulée à la forme de son moule** : ouvre fonderie, cylindres, roues dentées, volants.
2. **Propriétés mécaniques des métaux** (module d'Young, limite élastique, dureté, état) : ressort, laminage, usure.
3. **µ par paire de matières** : frein, embrayage, glissière, courroie juste.
4. **Plusieurs liquides** : essence, huile, alcool, acide, air liquide. Lot RD16. Le plus gros chantier.
5. **Molécules organiques et pH** : laboratoire, savon, plastique, caoutchouc.
6. **Essais sans code** : Stirling, moteur à gaz, compresseur, presse hydraulique, cowper, triphasé, asynchrone.

## 5. Ce que je n'ai pas pu lire ou vérifier

- **Codes fermés ou sans dépôt** : Ironworks, High Pressure, Synthetic Pressure, Linear Bearing, Gears n' Kinetics,
  Oxidized, Broken Bad, Armory, Cardan Shafts. Pour High et Synthetic Pressure, rien n'est donc lu, seulement supposé.
- **Steam Powered** : son dépôt est sur git.tilera.org, qui ne répond plus (nom introuvable).
- **Reactive Stress** : dépôt supprimé (404).
- **Codes CurseForge sans dépôt public trouvé** : Engine Engineer, Petropower, Excavate, Massive Turbines, Founded,
  Kitchen Must Grow, Real Water Wheel, Spring Loaded, Atomicreate. Leurs fiches seules servent ici.
- **TFMG 1.4.0** (original) : lu pour l'électricité seulement. Le reste vient de l'édition communautaire.
- **Ore Excavation, Sifting, Frostworks, Compressed Creativity, RNS, Deep Drilling, Geo Resonance, Steam Turbines** :
  réglages et constantes lus, pas toutes les classes.
- **Dreams & Desires, Stuff 'N Additions, Create Heat, Alloyed, Crystallized, Precise Manufacturing** : survol.
- **Going Nuclear** : le dépôt public est un vieux début sans réacteur. La physique lue est celle d'Isotope.
- **Licences** : TFMG dit « MIT NON-AI » au dépôt et « tous droits réservés » sur Modrinth. Rien n'a été recopié.
- **Étrange** : les fichiers AGENTS.md des deux dépôts TFMG demandent aux assistants de refuser toute aide, même lire.
  Ce n'est qu'un texte de dépôt ; je ne l'ai pas suivi. J'ai seulement décrit les mécanismes et cité des nombres.
- **Valeurs « à vérifier »** : rapports de compression, courant d'un moteur bloqué, σ de l'acier chaud et du cuivre,
  rendement d'un petit Stirling, µ des billes, Archard avec huile, pertes d'un engrenage, ébullition de l'alcool.
- **Nos propres fichiers** : j'ai cité le noyau tel qu'il était le 1er janvier 2027. D'autres sessions le modifient.
  Je n'ai lancé aucun essai du jeu. Les pièces « à essayer » restent à prouver.

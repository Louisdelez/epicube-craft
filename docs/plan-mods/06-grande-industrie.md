# Étape 6. Grande industrie et énergie

> **But.** Produire l'acier, le ciment, le carburant, le courant et l'eau d'une ville. **Fini quand** une ville de cent habitants vit sur sa
> centrale, son eau, son acier et son ciment, et l'on peut suivre chaque kilo.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO42](#mo42) Coke, fonte et acier | gros | Faire de l'acier par tonnes, et non plus lingot par lingot. | [MO14](02-travailler-la-matiere.md#mo14), [MO19](02-travailler-la-matiere.md#mo19), [MO12](02-travailler-la-matiere.md#mo12) |
| [MO43](#mo43) Chaux, ciment, béton et verre | moyen | Couler un mur, une dalle ou une vitre. | [MO17](02-travailler-la-matiere.md#mo17), [MO14](02-travailler-la-matiere.md#mo14), [RS26](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO44](#mo44) Pétrole et gaz | gros | Du puits à l'essence, sans tuyau magique. | [MO07](01-mecanique.md#mo07), [RM41](../plan-realisme-astral/07-monde.md), [RM34](../plan-realisme-astral/07-monde.md) |
| [MO45](#mo45) Moteurs à essence, diesel et gaz | gros | Mettre cent chevaux dans une voiture, un bateau ou un groupe électrogène. | [RN57](../plan-realisme-astral/04-machines.md), [MO07](01-mecanique.md#mo07), [MO44](06-grande-industrie.md#mo44) |
| [MO46](#mo46) Turbines | gros | Changer une chute, une vapeur ou une flamme en rotation rapide. | [RN47](../plan-realisme-astral/04-machines.md), [MO19](02-travailler-la-matiere.md#mo19), [MO08](01-mecanique.md#mo08) |
| [MO47](#mo47) Porter et garder la chaleur | moyen | Chauffer trois maisons avec un feu, et se servir la nuit du soleil du jour. | [RN47](../plan-realisme-astral/04-machines.md), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md), [MO07](01-mecanique.md#mo07) |
| [MO48](#mo48) Caoutchouc, plastiques et fibres | gros | Avoir des joints, des pneus, des tuyaux souples et des gaines. | [RV41](../plan-realisme-astral/06-vivant.md), [MO44](06-grande-industrie.md#mo44), [MO32](04-lever-creuser-batir.md#mo32) |
| [MO49](#mo49) Acides, soude et engrais | gros | Attaquer un minerai, blanchir un papier, nourrir un champ. | [MO32](04-lever-creuser-batir.md#mo32), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md), [RV40](../plan-realisme-astral/06-vivant.md) |
| [MO50](#mo50) Carburants du bois, du champ et du fumier | moyen | Faire tourner un moteur là où il n'y a pas de pétrole. | [MO45](06-grande-industrie.md#mo45), [MO18](02-travailler-la-matiere.md#mo18), [MO49](06-grande-industrie.md#mo49), [RN46](../plan-realisme-astral/04-machines.md) |
| [MO51](#mo51) Cristaux et silicium pur | moyen | Faire soi-même le verre d'optique, le quartz de la radio et la plaque du circuit. | [MO42](06-grande-industrie.md#mo42), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md) |
| [MO52](#mo52) Le grand froid et l'air liquide | moyen | Séparer l'air, garder le poisson, remplir une fusée. | [RN56](../plan-realisme-astral/04-machines.md), [MO32](04-lever-creuser-batir.md#mo32) |
| [MO53](#mo53) Le courant à trois fils et les moteurs sans balais | gros | Des moteurs légers, sobres et précis, et un réseau qui les nourrit. | [RN58](../plan-realisme-astral/04-machines.md), [RN52](../plan-realisme-astral/04-machines.md), [MO02](01-mecanique.md#mo02) |
| [MO54](#mo54) L'eau de la ville | gros | Ouvrir un robinet, éteindre un feu, et ne plus tomber malade. | [RV31](../plan-realisme-astral/06-vivant.md), [RN45](../plan-realisme-astral/04-machines.md), [MO43](06-grande-industrie.md#mo43) |
| [MO55](#mo55) La pile atomique | gros | Comprendre et conduire un réacteur, sans le rendre facile. | [MO46](06-grande-industrie.md#mo46), [MO43](06-grande-industrie.md#mo43), [RV51](../plan-realisme-astral/06-vivant.md) |

<a id="mo42"></a>

### MO42. Coke, fonte et acier

*Gros.* Dépend de : [MO14](02-travailler-la-matiere.md#mo14), [MO19](02-travailler-la-matiere.md#mo19),
[MO12](02-travailler-la-matiere.md#mo12).

**But.** Faire de l'acier par tonnes, et non plus lingot par lingot.

**La loi.** Une tonne de fonte prend environ 1,6 t de minerai et 450 kg de coke ([worldsteel](https://worldsteel.org/?p=1295)). Le coke cuit
sans air, 15 à 18 heures entre 900 et 1 100 °C ([EPA](https://www.epa.gov/sites/default/files/2020-11/documents/c12s02_may08.pdf)). L'acier
naît en brûlant le carbone de la fonte, de 4 % à moins de 1 % ; cette flamme suffit à garder le bain liquide, sans combustible. Le souffle
dure 10 à 20 minutes ([Bessemer](https://en.wikipedia.org/wiki/Bessemer_process)) ; le four à arc prend 440 kWh par tonne
([four à arc](https://en.wikipedia.org/wiki/Electric_arc_furnace)).

**Ce qu'on fait.** Le four à coke chasse le gaz et le goudron du charbon, et l'on garde les deux. Le haut fourneau marche jour et nuit,
soufflé à l'air chaud ; on le charge par le haut, il coule par le bas. Le convertisseur et le four à arc finissent l'acier. Le laitier sert
au ciment. Chaque coulée garde sa composition, et un acier trop phosphoreux casse au froid.

**D'où vient l'idée.** Create: Metallurgy, The Factory Must Grow, Immersive Engineering, Railcraft (coke), TerraFirmaCraft, GregTech. Étudié
dans : l'industrie de la suite Create ([10](audit-suite-industrie.md#10), [11](audit-suite-industrie.md#11),
[12](audit-suite-industrie.md#12), [40](audit-suite-industrie.md#40)) ; les mods d'industrie ([C2](audit-industrie.md#c2),
[C4](audit-industrie.md#c4), [C5](audit-industrie.md#c5), [D6](audit-industrie.md#d6)).

**Fichiers.** `science/src/chimie.rs`, `science/src/fluides/fourneau.rs`, `science/src/exemples/fours.rs`, `server/src/science.rs`,
`science/tests/chimie.rs`.

**Fini quand** ces essais passent :

- `une_tonne_de_fonte_mange_son_coke` : à 15 % près des chiffres de l'industrie, et le bilan de fer tombe juste.
- `souffler_l_air_change_la_fonte_en_acier` : le carbone baisse, la chaleur monte sans combustible.
- `un_haut_fourneau_arrete_se_bouche` : refroidi plein, il faut le casser.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Four à coke en ruche | Sur le terrain | 3 600 × 3 600 × 3 200 | brique 12,0 m³ | 23 t |
| Haut fourneau de douze mètres | Sur le terrain | 4 000 × 4 000 × 12 000 | brique 45,0 m³, acier 900 L | 93 t |
| Réchauffeur d'air à empilage | Sur le terrain | 2 500 × 2 500 × 9 000 | brique 18,0 m³, acier 500 L | 38 t |
| Convertisseur d'une tonne | Atelier de montage | 1 800 × 1 600 × 2 600 | acier 140 L, brique 800 L | 2,6 t |
| Four à arc de cinq cents kilos | Atelier de montage | 1 800 × 1 800 × 2 600 | acier 120 L, brique 600 L, graphite 20 L, cuivre 10 L | 2,2 t |
| Lingotière de cinq cents kilos | Fonderie | 450 × 450 × 1 000 | fonte 70 L | 505 kg |

<a id="mo43"></a>

### MO43. Chaux, ciment, béton et verre

*Moyen.* Dépend de : [MO17](02-travailler-la-matiere.md#mo17), [MO14](02-travailler-la-matiere.md#mo14),
[RS26](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Couler un mur, une dalle ou une vitre.

**La loi.** Le clinker se forme vers 1 450 °C et prend 3,3 à 3,7 GJ par tonne
([cimentiers européens](https://lowcarboneconomy.cembureau.eu/?p=805)). Le béton tire sa force de ses 28 premiers jours.

**Ce qu'on fait.** Four à chaux, four rotatif, broyeur, gypse. Le béton se gâche, se verse dans un coffrage, prend, et se fend si on le
charge trop tôt ou s'il gèle. Le fer qu'on y noie tient la traction. Le verre plat se coule ou se flotte sur l'étain ; feuilleté ou trempé,
il résiste. L'enrobé des routes est du gravier et du bitume. Le verre se souffle aussi à la canne, s'étire en fil pour isoler ou pour armer
une résine, et se recuit au four : refroidi trop vite, il éclate tout seul, parfois des heures après.

**D'où vient l'idée.** The Factory Must Grow (béton), Immersive Engineering, Create: Simply Concrete, Chisel mods. Étudié dans : les mods
d'industrie ([E1](audit-industrie.md#e1), [E2](audit-industrie.md#e2), [E3](audit-industrie.md#e3)).

**Fichiers.** `science/src/chimie.rs`, `science/src/melange.rs` (neuf, avec [MO17](02-travailler-la-matiere.md#mo17)),
`science/src/fonderie.rs` (neuf, avec [MO14](02-travailler-la-matiere.md#mo14)), `server/src/maconnerie.rs`, `shared/src/ateliers.rs`.

**Fini quand** ces essais passent :

- `le_beton_durcit_en_un_mois` : moitié de sa force en une semaine, pleine force en quatre, au temps du jeu.
- `trop_d_eau_fait_un_mauvais_beton` : l'éprouvette casse plus tôt.
- `une_dalle_armee_porte_sa_charge` : sans fer, elle se fend dessous.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Four rotatif de huit mètres | Atelier de montage | 8 000 × 1 400 × 1 600 | acier 348 L, brique 2,2 m³ | 6,9 t |
| Coffrage de mur de deux mètres | Établi | 2 000 × 2 000 × 400 | pin 120 L, acier 4,0 L | 91 kg |
| Ferraillage de dalle | Forge | 4 000 × 4 000 × 120 | acier 12 L | 94 kg |
| Moule à parpaings | Fonderie | 500 × 250 × 250 | acier 6,0 L | 47 kg |
| Bain d'étain pour le verre plat | Sur le terrain | 8 000 × 3 000 × 1 500 | brique 9,0 m³, acier 500 L, étain 1,2 m³ | 30 t |

<a id="mo44"></a>

### MO44. Pétrole et gaz

*Gros.* Dépend de : [MO07](01-mecanique.md#mo07), [RM41](../plan-realisme-astral/07-monde.md), [RM34](../plan-realisme-astral/07-monde.md).

**But.** Du puits à l'essence, sans tuyau magique.

**La loi.** Chaque coupe sort à sa température : naphta de 30 à 200 °C, gazole de 200 à 350 °C ; au-delà de 370 °C, le brut se gâte
([raffinage](https://new.abb.com/oil-and-gas/production-book/refining)).

**Ce qu'on fait.** On commence comme vers 1850 : un alambic de cuivre et deux coupes, l'huile à lampe et le reste. Puis derrick
([RM41](../plan-realisme-astral/07-monde.md)), pompe à balancier, bassin, pipeline. Une colonne de distillation est une tour de plateaux où
la vapeur monte et se refroidit : chaque liquide se tire à sa hauteur. Le noyau ne sait faire bouillir que l'eau ; on lui apprend les
mélanges. Torchère, fuite, nappe et incendie font partie du métier. Le gisement baisse et finit.

**D'où vient l'idée.** Create: Diesel Generators, The Factory Must Grow, Immersive Petroleum, PneumaticCraft, Petrochem, GregTech. Étudié
dans : la mécanique de Create ([M20](audit-create-mecanique.md#m20)) ; la logistique et les trains de Create
([B10](audit-create-logistique-trains.md#b10)) ; l'industrie de la suite Create ([9](audit-suite-industrie.md#9),
[30](audit-suite-industrie.md#30), [40](audit-suite-industrie.md#40)) ; les transports et le monde ([B5](audit-transports-monde.md#b5)) ;
les mods d'industrie ([F1](audit-industrie.md#f1), [F2](audit-industrie.md#f2), [F3](audit-industrie.md#f3), [F4](audit-industrie.md#f4)).

**Fichiers.** `science/src/fluides.rs`, `science/src/substances.rs`, `science/src/exemples/petrole.rs` (neuf), `server/src/science.rs`,
`shared/src/planete/gisements.rs`, `science/tests/fluides.rs`.

**Fini quand** ces essais passent :

- `la_colonne_separe_les_coupes` : le haut est plus léger que le bas, et la somme pèse le brut entré.
- `le_balancier_remonte_son_brut` : la puissance est celle du liquide levé, plus les frottements.
- `un_puits_s_epuise` : son débit baisse avec ce qu'on a pris.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pompe à balancier | Atelier de montage | 4 500 × 1 500 × 4 000 | acier 250 L, fonte 80 L | 2,5 t |
| Tête de puits à trois vannes | Centre d'usinage | 800 × 600 × 1 600 | acier 30 L, bronze 2,0 L | 255 kg |
| Four à serpentin | Sur le terrain | 2 500 × 2 000 × 2 500 | brique 2,0 m³, acier 50 L | 4,2 t |
| Colonne à six plateaux | Atelier de montage | 900 × 900 × 7 000 | acier 124 L, laine 300 L | 1,0 t |
| Torchère de douze mètres | Sur le terrain | 1 000 × 1 000 × 12 000 | acier 30 L | 235 kg |
| Réservoir de cinquante mètres cubes | Sur le terrain | 4 000 × 4 000 × 4 250 | acier 377 L | 3,0 t |
| Bidon de vingt litres | Établi | 350 × 170 × 470 | acier 0,5 L | 3,5 kg |

<a id="mo45"></a>

### MO45. Moteurs à essence, diesel et gaz

*Gros.* Dépend de : [RN57](../plan-realisme-astral/04-machines.md), [MO07](01-mecanique.md#mo07), [MO44](06-grande-industrie.md#mo44).

**But.** Mettre cent chevaux dans une voiture, un bateau ou un groupe électrogène.

**La loi.** Le rendement reste sous 1 − r^(1−γ). Un bon diesel rend jusqu'à 45 %, un moteur à essence 25 à 35 %
([rendements](https://en.wikipedia.org/wiki/Engine_efficiency)).

**Ce qu'on fait.** [RN57](../plan-realisme-astral/04-machines.md) fait tourner un cylindre au gaz. Ici viennent le carburant liquide, le
carburateur, l'injection, l'allumage réglé, les quatre temps, la compression qui enflamme seule, le refroidissement à l'eau, la pompe à
huile, le démarreur, le turbo. Alcool, huile végétale, biogaz et hydrogène y passent aussi, chacun avec son pouvoir. Mal réglé, il cogne ;
sans huile, il serre. Un gros moteur se monte pièce par pièce, et son ordre d'allumage s'entend.

**D'où vient l'idée.** Create: Diesel Generators, The Factory Must Grow, Create: Liquid Fuel, Immersive Vehicles, Motorsport, SpaceCraft
(moteur à hydrogène). Étudié dans : l'industrie de la suite Create ([8](audit-suite-industrie.md#8), [40](audit-suite-industrie.md#40)) ;
les transports et le monde ([A9](audit-transports-monde.md#a9), [B1](audit-transports-monde.md#b1)).

**Fichiers.** `science/src/machine.rs`, `science/src/fluides.rs`, `science/src/substances.rs`, `science/src/exemples/moteurs.rs` (neuf, avec
[RN57](../plan-realisme-astral/04-machines.md)), `server/src/science.rs`.

**Fini quand** ces essais passent :

- `un_quatre_cylindres_donne_sa_puissance` : un litre et demi donne 50 kW à 5 000 tours, à 20 % près.
- `sans_huile_il_serre` : en quelques minutes, et la bielle coule.
- `l_essence_cogne_le_gazole_s_allume` : la même compression fait l'un ou l'autre.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Moteur à un cylindre, 200 cm³ | Centre d'usinage | 400 × 350 × 450 | aluminium 3,0 L, acier 1,2 L, fonte 0,8 L | 23 kg |
| Diesel lent d'un cylindre, 10 kW | Fonderie | 1 300 × 800 × 1 100 | fonte 60 L, acier 15 L | 550 kg |
| Quatre cylindres de 1,5 litre, 50 kW | Centre d'usinage | 600 × 550 × 650 | fonte 9,5 L, acier 4,5 L, aluminium 4,0 L | 115 kg |
| Carburateur | Tour d'horloger | 100 × 80 × 90 | laiton 80 mL, aluminium 0,1 L | 950 g |
| Magnéto et bougie | Tour d'horloger | 100 × 90 × 90 | acier 0,1 L, alnico 50 mL, cuivre 60 mL, porcelaine 6 mL | 1,7 kg |
| Radiateur à tubes | Établi | 600 × 90 × 450 | cuivre 0,9 L, laiton 0,3 L | 11 kg |
| Turbo | Centre d'usinage | 250 × 220 × 220 | fonte 0,8 L, acier 0,2 L, aluminium 0,4 L | 8,4 kg |
| Groupe électrogène de 5 kW | Atelier de montage | 800 × 550 × 600 | acier 6,0 L, cuivre 1,2 L, aluminium 5,0 L | 71 kg |

<a id="mo46"></a>

### MO46. Turbines

*Gros.* Dépend de : [RN47](../plan-realisme-astral/04-machines.md), [MO19](02-travailler-la-matiere.md#mo19), [MO08](01-mecanique.md#mo08).

**But.** Changer une chute, une vapeur ou une flamme en rotation rapide.

**La loi.** P = ρ·g·Q·H·η pour l'eau : un mètre cube par seconde sur cent mètres, 850 kW à 87 %. Une roue à augets va le mieux à la moitié
de la vitesse du jet, et rend alors 85 à 90 % ([roue Pelton](https://en.wikipedia.org/wiki/Pelton_wheel)).

**Ce qu'on fait.** Trois turbines à eau selon la chute (à augets, à pales fixes, à hélice), la turbine à vapeur à étages, la turbine à gaz
avec son compresseur. Le turboréacteur n'est qu'une turbine à gaz qui garde son jet. Les pales viennent de l'atelier ; leur vitesse est
bornée par ce que tient leur métal, et `eclater` le dit déjà. Réducteur, régulateur, condenseur et tour de refroidissement complètent la
centrale. Le moteur à air chaud est en [MO47](06-grande-industrie.md#mo47).

**D'où vient l'idée.** Mekanism, Immersive Engineering, RotaryCraft, Create: Simulated Jet Engines, Create: Propulsion, Create: New Age,
GregTech. Étudié dans : la mécanique de Create ([M17](audit-create-mecanique.md#m17)) ; l'industrie de la suite Create
([24](audit-suite-industrie.md#24)) ; les mods d'industrie ([G2](audit-industrie.md#g2), [G3](audit-industrie.md#g3),
[H4](audit-industrie.md#h4)).

**Fichiers.** `science/src/machine.rs`, `science/src/fluides.rs`, `science/src/engin/flot.rs`, `science/src/exemples/turbines.rs` (neuf),
`science/tests/fluides.rs`.

**Fini quand** ces essais passent :

- `une_pelton_prend_la_moitie_du_jet` : le meilleur rendement tombe à la moitié de la vitesse du jet, à 10 % près.
- `la_vapeur_a_deux_etages_rend_plus` : à feu égal, deux étages battent un seul.
- `un_turboreacteur_pousse_son_debit` : poussée = débit × gain de vitesse, à 10 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Moteur à air chaud à deux pistons | Moule de sable | 700 × 450 × 600 | fonte 2,2 L, cuivre 0,8 L, acier 0,9 L | 30 kg |
| Roue à augets de soixante centimètres | Fonderie | 600 × 600 × 180 | bronze 12 L | 105 kg |
| Turbine à pales fixes | Fonderie | 1 300 × 1 200 × 900 | fonte 80 L, acier 30 L | 810 kg |
| Hélice de basse chute | Fonderie | 1 200 × 1 200 × 700 | bronze 60 L, acier 10 L | 605 kg |
| Conduite forcée, quatre mètres | Atelier de montage | 4 000 × 500 × 500 | acier 37 L | 290 kg |
| Turbine à vapeur à deux étages, 100 kW | Atelier de montage | 1 400 × 800 × 900 | acier 40 L, fonte 60 L | 745 kg |
| Turboréacteur de cinq kilonewtons | Atelier de montage | 1 600 × 600 × 650 | acier 12 L, nickel 4,0 L, titane 3,0 L | 145 kg |

<a id="mo47"></a>

### MO47. Porter et garder la chaleur

*Moyen.* Dépend de : [RN47](../plan-realisme-astral/04-machines.md), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md),
[MO07](01-mecanique.md#mo07).

**But.** Chauffer trois maisons avec un feu, et se servir la nuit du soleil du jour.

**La loi.** Un moteur entre 500 °C et 30 °C ne rend jamais plus de 61 % de la chaleur (1 − T froid ÷ T chaud). Un échangeur passe Q =
U·A·ΔT. Une tonne de granite qui perd 400 °C rend 88 kWh. Un caloduc conduit jusqu'à 250 fois mieux que le cuivre
([caloduc](https://en.wikipedia.org/wiki/Heat_pipe)). Le sel fondu garde le soleil entre 288 et 566 °C
([stockage](https://en.wikipedia.org/wiki/Thermal_energy_storage)). Le sol gagne 25 à 30 °C par kilomètre
([gradient](https://en.wikipedia.org/wiki/Geothermal_gradient)).

**Ce qu'on fait.** La chaleur devient une chose que l'on transporte, avec ses pertes. Chaudière, pompe ou simple montée de l'eau chaude,
tuyau garni de laine, radiateur, échangeur à plaques, vase qui laisse l'eau se dilater : c'est le chauffage central, et
[RS25](../plan-realisme-astral/03-matieres-et-chaleur.md) dit ce que la pièce en garde. Un gros réservoir, un tas de pierres ou une cuve de
sel la tiennent jusqu'au matin. Le moteur à air chaud (deux pistons décalés d'un quart de tour) sort sans doute des lois déjà là : on
l'essaie d'abord sans rien programmer. Des miroirs que l'on tourne avec le soleil chauffent un même point ; à Odeillo, soixante-trois
d'entre eux donnent un mégawatt et 3 500 °C ([four solaire](https://en.wikipedia.org/wiki/Odeillo_solar_furnace)). Là où la Terre est
chaude, un puits suffit.

**D'où vient l'idée.** Create: New Age, Create: Dreams & Desires, Create: Solarpunk, Create: Geothermal, Create:Heat, Create: boiler room,
Create: Solarworks. Étudié dans : l'industrie de la suite Create ([25](audit-suite-industrie.md#25), [26](audit-suite-industrie.md#26),
[40](audit-suite-industrie.md#40)) ; les mods d'industrie ([G3](audit-industrie.md#g3), [I2](audit-industrie.md#i2)).

**Fichiers.** `science/src/fluides.rs`, `science/src/fluides/cuves.rs`, `science/src/chaleur.rs` (neuf), `server/src/science.rs`,
`shared/src/planete/profondeur.rs`.

**Fini quand** ces essais passent :

- `le_moteur_a_air_chaud_tourne` : entre un feu et de l'eau froide, et s'arrête quand les deux bouts sont pareils.
- `la_pierre_rend_la_nuit` : une tonne portée 400 °C plus haut rend 88 kWh, à 10 % près.
- `le_tuyau_nu_perd_sa_chaleur` : l'eau arrive plus froide au bout de cent mètres nus que sous dix centimètres de laine.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Moteur à air chaud d'atelier | Atelier de montage | 900 × 450 × 700 | fonte 2,9 L, acier 1,6 L, cuivre 1,2 L | 44 kg |
| Caloduc de cuivre d'un mètre | Forge | 1 000 × 22 × 22 | cuivre 66 mL | 591 g |
| Échangeur à dix plaques | Centre d'usinage | 400 × 200 × 120 | cuivre 0,5 L, acier 1,6 L | 17 kg |
| Radiateur de fonte à dix éléments | Moule de sable | 600 × 150 × 600 | fonte 5,5 L | 40 kg |
| Réservoir de mille litres garni de laine | Atelier de montage | 1 100 × 1 100 × 1 800 | acier 20 L, laine 840 L | 270 kg |
| Vase qui laisse l'eau se dilater | Forge | 350 × 350 × 500 | acier 1,7 L, caoutchouc 0,4 L | 14 kg |
| Miroir de deux mètres carrés qui suit le soleil | Atelier de montage | 1 500 × 1 500 × 1 800 | verre 8,1 L, acier 6,0 L | 67 kg |
| Cuve à pierres chaudes de quatre tonnes | Sur le terrain | 2 000 × 2 000 × 2 000 | granite 1,5 m³, brique 1,3 m³, laine 600 L | 6,5 t |
| Tube de puits chaud, cinq mètres | Atelier de montage | 5 000 × 140 × 140 | acier 11 L | 83 kg |

<a id="mo48"></a>

### MO48. Caoutchouc, plastiques et fibres

*Gros.* Dépend de : [RV41](../plan-realisme-astral/06-vivant.md), [MO44](06-grande-industrie.md#mo44),
[MO32](04-lever-creuser-batir.md#mo32).

**But.** Avoir des joints, des pneus, des tuyaux souples et des gaines.

**La loi.** Le latex devient élastique avec 2 à 3,5 % de soufre, vers 130 à 150 °C ; trop cuit, il se ramollit
([étude](https://link.springer.com/article/10.1007/s00289-024-05292-z)). Le polyéthylène fond entre 105 et 135 °C et flotte sur l'eau.

**Ce qu'on fait.** L'hévéa se saigne ([RV41](../plan-realisme-astral/06-vivant.md)) et son latex se coagule ; la gomme se mélange, se moule
et se cuit au soufre. Le naphta donne éthylène, puis plastiques. On les pousse dans une filière, on les souffle, on les injecte ou on les
aspire sur un moule. Le nylon se file. Un plastique brûle, fume et ne pourrit pas : la décharge en témoigne. La viscose se file de la pâte
de bois.

**D'où vient l'idée.** Create: Rubberworks, The Factory Must Grow, Create: Crafts & Additions, PneumaticCraft, GregTech, Petrochem. Étudié
dans : la mécanique de Create ([M39](audit-create-mecanique.md#m39)) ; l'industrie de la suite Create ([35](audit-suite-industrie.md#35)) ;
les mods d'industrie ([E5](audit-industrie.md#e5), [E6](audit-industrie.md#e6), [F4](audit-industrie.md#f4)).

**Fichiers.** `science/src/substances.rs`, `science/src/matieres.rs`, `science/src/chimie.rs`, `science/src/fonderie.rs` (neuf, avec
[MO14](02-travailler-la-matiere.md#mo14)), `shared/src/ateliers.rs`.

**Fini quand** ces essais passent :

- `la_gomme_cuite_revient_a_sa_forme` : crue, elle coule ; cuite, elle rebondit ; trop cuite, elle casse.
- `un_tuyau_souple_tient_sa_pression` : selon son épaisseur et sa toile.
- `l_ethylene_devient_solide` : sous pression et chaleur, à masse égale.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Couteau et godet de saignée | Mains nues | 250 × 120 × 90 | acier 30 mL, argile 0,3 L | 776 g |
| Mélangeur à deux cylindres | Fonderie | 1 500 × 900 × 1 300 | fonte 120 L, acier 30 L | 1,1 t |
| Presse à cuire la gomme | Atelier de montage | 1 000 × 800 × 1 900 | acier 120 L | 940 kg |
| Extrudeuse à vis de 60 mm | Atelier de montage | 2 200 × 600 × 1 300 | acier 30 L, fonte 30 L, cuivre 3,0 L | 480 kg |
| Presse à injecter de cinquante tonnes | Atelier de montage | 3 800 × 1 100 × 1 700 | acier 350 L, cuivre 5,0 L, huile 150 L | 2,9 t |
| Tuyau d'arrosage de vingt mètres | Presse à pneus | 600 × 600 × 150 | caoutchouc 5,8 L, coton 0,5 L | 5,6 kg |

<a id="mo49"></a>

### MO49. Acides, soude et engrais

*Gros.* Dépend de : [MO32](04-lever-creuser-batir.md#mo32), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md),
[RV40](../plan-realisme-astral/06-vivant.md).

**But.** Attaquer un minerai, blanchir un papier, nourrir un champ.

**La loi.** L'ammoniac se fait entre 150 et 250 bars et 400 à 500 °C ; 15 % seulement réagit à chaque passage, et le reste repart
([procédé Haber](https://chemguide.co.uk/physical/equilibria/haber.html)). Les usines modernes prennent 28 GJ par tonne. L'acide sulfurique
naît sur de l'oxyde de vanadium vers 450 °C : 97 à 98 % en trois passages
([cours](https://archive.nptel.ac.in/content/storage2/courses/103106108/Lecture%2018.pdf)).

**Ce qu'on fait.** Acide sulfurique par contact, acide chlorhydrique, soude par électrolyse du sel, ammoniac, engrais azotés et phosphatés,
savon en grand. Chaque atelier a ses cuves, sa chaleur, son catalyseur, ses fuites. Les acides attaquent le minerai : c'est la voie du
cuivre, de l'aluminium et des terres rares. On reste à l'échelle de l'école et de l'usine ; rien ici ne parle d'explosifs ni de poisons.
L'alumine se tire de la bauxite à la soude, puis l'aluminium s'en tire par le courant : 6,2 kWh par kilo au moins, 15 en usine, vers 960 °C
([Hall-Héroult](https://en.wikipedia.org/wiki/Hall%E2%80%93H%C3%A9roult_process)).

**D'où vient l'idée.** Create: Chemistry, Destroy, The Factory Must Grow, Mekanism, GregTech, Petrochem, Rockhounding Chemistry. Étudié
dans : l'industrie de la suite Create ([32](audit-suite-industrie.md#32), [33](audit-suite-industrie.md#33)) ; les mods d'industrie
([B5](audit-industrie.md#b5), [B6](audit-industrie.md#b6), [E7](audit-industrie.md#e7), [L1](audit-industrie.md#l1)).

**Fichiers.** `science/src/chimie.rs`, `science/src/substances.rs`, `science/src/fluides/cuves.rs`, `science/src/exemples/chimie.rs` (neuf),
`science/tests/chimie.rs`.

**Fini quand** ces essais passent :

- `l_ammoniac_repasse_jusqu_au_bout` : 15 % par passage, et 98 % après vingt-quatre passages.
- `la_soude_et_le_chlore_sortent_ensemble` : selon la loi de Faraday, au gramme près.
- `un_champ_nourri_rend_plus` : et trop nourri, il brûle et salit la rivière.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Tour d'absorption en grès | Taille de pierre | 600 × 600 × 3 000 | grès 120 L | 275 kg |
| Chambre à catalyseur | Atelier de montage | 900 × 900 × 1 600 | acier 20 L, silice fondue 50 L, vanadium 0,5 L | 270 kg |
| Réacteur à ammoniac de vingt litres, 200 bars | Centre d'usinage | 1 600 × 320 × 320 | acier 72 L, fer 6,0 L | 610 kg |
| Cellule à soude | Atelier de montage | 1 200 × 800 × 900 | acier 10 L, graphite 20 L, béton 120 L | 400 kg |
| Tourie de cinquante litres | Taille de pierre | 450 × 450 × 650 | verre 3,0 L, paille 20 L | 9,9 kg |

<a id="mo50"></a>

### MO50. Carburants du bois, du champ et du fumier

*Moyen.* Dépend de : [MO45](06-grande-industrie.md#mo45), [MO18](02-travailler-la-matiere.md#mo18), [MO49](06-grande-industrie.md#mo49),
[RN46](../plan-realisme-astral/04-machines.md).

**But.** Faire tourner un moteur là où il n'y a pas de pétrole.

**La loi.** Cent kilos d'huile et dix d'alcool donnent cent kilos de gazole végétal et dix de glycérine
([AFDC](https://afdc.energy.gov/fuels/biodiesel-production)). Un gazogène met dans son gaz 60 à 75 % de l'énergie du bois
([FAO](https://www.fao.org/4/t0512e/T0512e09.htm)), et le moteur y perd 35 % de sa force ([FAO](https://www.fao.org/4/t0512e/T0512e08.htm)).
À notre calcul, trois à quatre kilos de bois valent un litre d'essence. Un hectare de colza donne 1 190 litres d'huile par an, de tournesol
952 ([rendements](https://en.wikipedia.org/wiki/Table_of_biofuel_crop_yields)). Une pile à hydrogène rend 40 à 60 %
([pile](https://en.wikipedia.org/wiki/Fuel_cell)).

**Ce qu'on fait.** Quatre voies, et toutes gardent leur masse. Le **gaz de bois** : un foyer étouffé, un filtre, un moteur ; camions et
tracteurs ont roulé ainsi pendant la guerre. L'**huile** pressée, puis changée en gazole par un peu d'alcool et de soude. L'**alcool**
distillé, qui demande un moteur réglé pour lui. Le **biogaz** : fumier et restes dans une cuve close tenue vers 38 °C, deux à trente jours
([biogaz](https://en.wikipedia.org/wiki/Biogas)), et ce qui reste va au champ. L'hydrogène vient de l'eau et du courant, et la pile le rend
en courant, en chaleur et en eau. Aucun n'est gratuit : le champ qui nourrit un camion ne nourrit personne. Le monoxyde du gazogène tue sans
odeur ([RN46](../plan-realisme-astral/04-machines.md)).

**D'où vient l'idée.** Create: Diesel Generators, Create Ratatouille (biogaz), Create: Solarpunk (pile), Sawit Indonesia Maju Sejahtera,
Ultimate Car, Immersive Engineering. Étudié dans : les transports et le monde ([B5](audit-transports-monde.md#b5)).

**Fichiers.** `science/src/chimie.rs`, `science/src/substances.rs`, `science/src/fluides.rs`, `science/src/machine.rs`,
`server/src/engins.rs`.

**Fini quand** ces essais passent :

- `le_gazole_vegetal_garde_sa_masse` : 110 kg entrent, 110 kg sortent, à 1 % près, dont dix de glycérine.
- `le_camion_roule_au_bois` : avec un tiers de force en moins, et trois à quatre kilos de bois par litre d'essence épargné.
- `le_digesteur_veut_du_chaud` : à 38 °C il donne son gaz ; à 10 °C, presque rien.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Gazogène à bois de camion | Atelier de montage | 700 × 700 × 1 900 | acier 18 L, fonte 4,0 L | 170 kg |
| Filtre de gaz à manches de laine | Atelier de montage | 500 × 500 × 1 100 | acier 5,0 L, laine 80 L | 50 kg |
| Cuve à gazole végétal de cent litres | Atelier de montage | 600 × 600 × 1 100 | acier 6,0 L, cuivre 0,8 L | 54 kg |
| Décanteur de verre à robinet | Centre d'usinage | 300 × 300 × 600 | verre 1,6 L, laiton 0,1 L | 4,8 kg |
| Alambic à colonne de cinquante litres | Forge | 600 × 600 × 1 900 | cuivre 2,4 L | 22 kg |
| Digesteur maçonné de deux mètres cubes | Sur le terrain | 1 900 × 1 900 × 2 200 | brique 1,5 m³, acier 6,0 L | 2,9 t |
| Cloche à gaz d'un mètre cube | Atelier de montage | 1 200 × 1 200 × 1 400 | acier 12 L | 94 kg |
| Pile à hydrogène de vingt plaques | Centre d'usinage | 200 × 200 × 180 | graphite 4,0 L, acier 1,0 L, platine 0,2 mL | 16 kg |
| Jerrican de vingt litres à bec | Forge | 350 × 170 × 480 | acier 0,5 L | 3,5 kg |

<a id="mo51"></a>

### MO51. Cristaux et silicium pur

*Moyen.* Dépend de : [MO42](06-grande-industrie.md#mo42), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md).

**But.** Faire soi-même le verre d'optique, le quartz de la radio et la plaque du circuit.

**La loi.** Quand un bain fige, le solide refuse une part des impuretés : on promène une zone fondue, elles la suivent jusqu'au bout, et
l'on coupe le bout ([fusion de zone](https://en.wikipedia.org/wiki/Zone_melting)). Un germe tiré en tournant d'un bain à 1 425 °C donne un
seul cristal ([Czochralski](https://en.wikipedia.org/wiki/Czochralski_method)). Le fer part sans peine ; le bore et le phosphore restent.

**Ce qu'on fait.** Le silicium du jeu est pur à 98,5 % ; un vrai transistor demande neuf neuf après la virgule, et
`docs/plan-science/05-electronique.md` dit déjà que la fusion de zone manque. On part du quartz et du charbon au four à arc, on purifie, on
tire le lingot, on le scie en plaques de 0,2 à 0,7 mm, on les polit. Le même lot fait grandir un sel, un quartz ou un grenat dans une
solution qui refroidit lentement. La pureté se mesure, et un circuit gravé sur une mauvaise plaque fuit. Aucun cristal ne repousse tout
seul.

**D'où vient l'idée.** Crystallized, Photomovement, GregTech, Applied Energistics (circuits). Étudié dans : l'industrie de la suite Create
([34](audit-suite-industrie.md#34)) ; les mods d'industrie ([L1](audit-industrie.md#l1)).

**Fichiers.** `science/src/cristal.rs` (neuf), `science/src/matieres.rs`, `science/src/substances.rs`, `science/src/electronique.rs`,
`science/src/exemples/fours.rs`, `shared/src/ateliers.rs`.

**Fini quand** ces essais passent :

- `la_zone_fondue_pousse_le_fer` : dix passages : mille fois moins de fer au début du barreau, et presque autant de bore.
- `refroidir_vite_fait_de_petits_cristaux` : lentement, un seul grand ; vite, une poudre.
- `une_plaque_sale_fuit` : le même circuit, gravé sur du silicium mal purifié, laisse passer le courant.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Four à tirer les cristaux | Atelier de montage | 900 × 900 × 2 200 | acier 22 L, graphite 6,0 L, quartz 1,2 L, cuivre 1,5 L | 205 kg |
| Banc à zone fondue | Atelier de montage | 1 600 × 500 × 700 | acier 9,0 L, cuivre 0,9 L, quartz 0,6 L | 80 kg |
| Scie à fil pour plaques | Centre d'usinage | 700 × 450 × 600 | fonte 5,0 L, acier 2,0 L | 52 kg |
| Cristallisoir à refroidissement lent | Établi | 600 × 600 × 500 | verre 4,0 L, pin 8,0 L, paille 30 L | 18 kg |

<a id="mo52"></a>

### MO52. Le grand froid et l'air liquide

*Moyen.* Dépend de : [RN56](../plan-realisme-astral/04-machines.md), [MO32](04-lever-creuser-batir.md#mo32).

**But.** Séparer l'air, garder le poisson, remplir une fusée.

**La loi.** L'azote bout à −196 °C et l'oxygène à −183 °C : c'est cet écart qui les sépare. Liquéfier un litre d'air demande une détente
refroidie par elle-même, en boucle.

**Ce qu'on fait.** [RN56](../plan-realisme-astral/04-machines.md) fait le froid d'un frigo. Ici, l'air comprimé se refroidit en se détendant
et finit liquide ; une colonne sépare azote, oxygène et argon. Une bouteille à double paroi vide le garde quelques jours. Carboglace,
chambre froide, patinoire, trempe au froid. Un métal très froid casse, et un supraconducteur ne perd plus rien. Un canon à neige souffle de
l'eau en brume dans l'air froid et sec, et la dameuse la tasse.

**D'où vient l'idée.** Create: Frostworks, Create: Cryogenics, Mekanism, GregTech, SpaceCraft (réservoirs), Cold Sweat. Étudié dans :
l'industrie de la suite Create ([29](audit-suite-industrie.md#29)) ; la cuisine et le vivant ([A12](audit-vivant.md#a12)).

**Fichiers.** `science/src/fluides.rs`, `science/src/substances.rs`, `science/src/exemples/froid.rs` (neuf, avec
[RN56](../plan-realisme-astral/04-machines.md)), `science/tests/fluides.rs`, `server/src/vivres.rs`.

**Fini quand** ces essais passent :

- `l_air_finit_liquide` : après assez de tours, des gouttes tombent, et le travail dépensé reste au-dessus du minimum de Carnot.
- `l_azote_part_avant_l_oxygene` : la colonne rend deux gaz presque purs.
- `une_bouteille_mal_videe_fume` : elle se vide en une heure au lieu d'une semaine.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Machine à air liquide | Atelier de montage | 1 000 × 1 000 × 2 200 | cuivre 20 L, acier 30 L, laine 300 L | 455 kg |
| Colonne à deux étages | Atelier de montage | 900 × 900 × 5 000 | cuivre 50 L, acier 40 L, laine 500 L | 825 kg |
| Bouteille isolée de dix litres | Centre d'usinage | 300 × 300 × 600 | acier 1,2 L | 9,4 kg |
| Chambre froide de trois mètres | Atelier de montage | 3 000 × 3 000 × 2 400 | laine 3,1 m³, acier 50 L, cuivre 6,0 L | 850 kg |

<a id="mo53"></a>

### MO53. Le courant à trois fils et les moteurs sans balais

*Gros.* Dépend de : [RN58](../plan-realisme-astral/04-machines.md), [RN52](../plan-realisme-astral/04-machines.md),
[MO02](01-mecanique.md#mo02).

**But.** Des moteurs légers, sobres et précis, et un réseau qui les nourrit.

**La loi.** Trois bobines décalées d'un tiers de tour font un champ qui tourne : 3 000 tours par minute à 50 hertz pour une paire de pôles.

**Ce qu'on fait.** Alternateur et moteur à trois phases, cage d'écureuil qui glisse un peu, aimants menés par des transistors. C'est le
moteur du bras, du drone, du train et de l'outil. Le noyau calcule déjà bobines et aimants ; il faut des essais, un pas de calcul tenable et
la fiche de [MO02](01-mecanique.md#mo02). Batterie au lithium, chargeur, onduleur et panneau solaire complètent l'ensemble. Dans une maison,
un tableau partage le courant : fusible ou disjoncteur par ligne, prise de terre, différentiel qui coupe dès qu'un courant fuit. Dans le
réseau, quand la fréquence baisse, on coupe d'abord ce qui compte le moins. Le surplus se garde dans un volant, une batterie, ou un lac que
l'on remplit la nuit. Le paratonnerre protège la ligne.

**D'où vient l'idée.** Create: New Age, Crafts & Additions, Create: Power Grid, TFMG, Immersive Engineering, Electrical Age, SpaceCraft
(moteurs, batteries). Étudié dans : la mécanique de Create ([M12](audit-create-mecanique.md#m12), [M22](audit-create-mecanique.md#m22)) ;
l'industrie de la suite Create ([1](audit-suite-industrie.md#1), [2](audit-suite-industrie.md#2), [5](audit-suite-industrie.md#5),
[6](audit-suite-industrie.md#6), [7](audit-suite-industrie.md#7)) ; les mods d'industrie ([H3](audit-industrie.md#h3),
[H4](audit-industrie.md#h4), [H5](audit-industrie.md#h5)).

**Fichiers.** `science/src/machine.rs`, `science/src/electronique/circuit.rs`, `science/src/exemples/moteurs_electriques.rs` (neuf),
`science/tests/vrai.rs`, `server/src/science.rs`.

**Fini quand** ces essais passent :

- `trois_bobines_font_tourner_une_cage` : elle démarre seule et tourne un peu moins vite que le champ.
- `un_moteur_sans_balais_rend_85_pour_cent` : mesuré au frein de Prony, à 5 points près.
- `deux_phases_inversees_changent_le_sens` : comme dans un vrai atelier.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Moteur à cage, 3 kW | Centre d'usinage | 400 × 250 × 260 | acier 2,6 L, cuivre 0,5 L, aluminium 1,5 L | 29 kg |
| Alternateur à trois phases, 10 kW | Atelier de montage | 600 × 400 × 420 | acier 8,0 L, cuivre 2,5 L, fonte 5,0 L | 120 kg |
| Moteur sans balais de cinq centimètres | Tour d'horloger | 50 × 50 × 40 | acier 13 mL, cuivre 5 mL, néodyme 2 mL, aluminium 8 mL | 183 g |
| Onduleur de 3 kW | Graveuse de cartes | 400 × 180 × 350 | aluminium 3,0 L, cuivre 0,4 L, verre 0,2 L | 12 kg |
| Batterie au lithium d'un kilowattheure | Atelier de montage | 300 × 200 × 180 | lithium 0,3 L, cobalt 0,2 L, graphite 0,6 L, cuivre 0,1 L, aluminium 0,4 L | 5,4 kg |
| Panneau solaire de trois cents watts | Atelier de montage | 1 700 × 1 000 × 40 | verre 5,4 L, aluminium 1,6 L, quartz 0,3 L | 19 kg |

<a id="mo54"></a>

### MO54. L'eau de la ville

*Gros.* Dépend de : [RV31](../plan-realisme-astral/06-vivant.md), [RN45](../plan-realisme-astral/04-machines.md),
[MO43](06-grande-industrie.md#mo43).

**But.** Ouvrir un robinet, éteindre un feu, et ne plus tomber malade.

**La loi.** Trente mètres de haut donnent trois bars au robinet ([château d'eau](https://en.wikipedia.org/wiki/Water_tower)). Un filtre à
sable lent passe 200 à 400 litres par mètre carré et par heure ([filtre](https://en.wikipedia.org/wiki/Slow_sand_filter)). Un égout de 20 cm
veut 0,4 % de pente ([règle de Virginie](https://law.lis.virginia.gov/admincode/title9/agency25/chapter790/section320/)) : l'eau y court
alors à 0,66 m/s et emporte ce qui traîne. Un robinet fermé d'un coup frappe ρ·a·Δv
([coup de bélier](https://en.wikipedia.org/wiki/Water_hammer)).

**Ce qu'on fait.** Puits, pompe, réservoir en haut, tuyaux enterrés sous le gel, compteur, robinet. L'eau passe par le sable, puis le
chlore ; sale, elle rend malade ([RV31](../plan-realisme-astral/06-vivant.md), [RV49](../plan-realisme-astral/06-vivant.md)). Ce qui sort
repart par un égout à regards, décante, respire dans un bassin, et sa boue va au champ. Une bouche et un tuyau de toile éteignent un
incendie ([RM40](../plan-realisme-astral/07-monde.md)) : la lance repousse celui qui la tient. Plus loin, l'aqueduc, la noria et le canal
arrosent ([RN45](../plan-realisme-astral/04-machines.md)). Le réseau se calcule aux carrefours, pression et débit, sans suivre chaque
goutte. Une fuite se voit au compteur.

**D'où vient l'idée.** Create: FireFighting Additions, Sand Filter, Create Wells, Create: Sewers N' Systems, CisternWorks, Create:
Aquaeductus, Create Irrigation. Étudié dans : la mécanique de Create ([M39](audit-create-mecanique.md#m39)) ; les transports et le monde
([K1](audit-transports-monde.md#k1)) ; la cuisine et le vivant ([E2](audit-vivant.md#e2)).

**Fichiers.** `shared/src/liquide.rs`, `science/src/reseau_eau.rs` (neuf), `server/src/eaux.rs`, `server/src/organisme.rs`,
`server/src/feu.rs`.

**Fini quand** ces essais passent :

- `l_eau_coule_sans_courant` : pompe arrêtée, le réservoir à trente mètres donne encore trois bars, à 5 % près.
- `l_egout_se_cure_seul` : à 0,4 % de pente rien ne se dépose ; à 0,1 %, il se bouche.
- `le_filtre_s_encrasse` : un mètre carré passe 200 à 400 litres par heure, puis de moins en moins, jusqu'à ce qu'on le racle.
- `mille_robinets_dans_le_budget` : mille maisons se calculent en moins de deux millisecondes par pas du serveur.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pompe à bras de puits | Moule de sable | 300 × 300 × 1 200 | fonte 4,0 L, acier 0,6 L, cuir 50 mL | 34 kg |
| Château d'eau de vingt mètres cubes | Sur le terrain | 4 200 × 4 200 × 16 000 | brique 42,9 m³, acier 280 L, chêne 800 L | 84 t |
| Filtre à sable de deux mètres carrés | Sur le terrain | 2 200 × 1 400 × 1 800 | brique 1,4 m³, sable 1,2 m³, grès 400 L | 5,6 t |
| Tuyau de terre cuite d'un mètre | Taille de pierre | 1 000 × 280 × 280 | brique 18 L | 34 kg |
| Robinet de laiton à clapet | Centre d'usinage | 120 × 40 × 90 | laiton 70 mL | 595 g |
| Vanne à volant de cent millimètres | Moule de sable | 300 × 230 × 420 | fonte 3,5 L, bronze 0,3 L | 28 kg |
| Regard et tampon de fonte | Moule de sable | 620 × 620 × 60 | fonte 6,2 L | 45 kg |
| Bouche d'incendie | Moule de sable | 350 × 350 × 900 | fonte 9,0 L, bronze 0,5 L | 69 kg |
| Tuyau de toile de vingt mètres et sa lance | Métier à tisser | 700 × 700 × 120 | coton 8,8 L, caoutchouc 2,0 L, laiton 0,3 L | 8,8 kg |
| Pompe à incendie à huit bras | Atelier de montage | 2 600 × 1 500 × 1 400 | chêne 120 L, acier 15 L, fonte 12 L, cuivre 10 L | 380 kg |
| Noria de six mètres à vingt-quatre pots | Atelier de montage | 6 000 × 900 × 6 000 | chêne 550 L, brique 29 L, acier 3,0 L | 465 kg |
| Bassin où l'égout décante | Sur le terrain | 6 000 × 2 500 × 2 000 | béton 7,2 m³ | 17 t |

<a id="mo55"></a>

### MO55. La pile atomique

*Gros.* Dépend de : [MO46](06-grande-industrie.md#mo46), [MO43](06-grande-industrie.md#mo43), [RV51](../plan-realisme-astral/06-vivant.md).

**But.** Comprendre et conduire un réacteur, sans le rendre facile.

**La loi.** Après l'arrêt, le cœur chauffe encore : 6,5 % de sa puissance à l'instant même, 1,5 % après une heure, 0,4 % après un jour
([chaleur résiduelle](https://en.wikipedia.org/wiki/Decay_heat)).

**Ce qu'on fait.** Une pile à uranium naturel et graphite, comme les premières : des dizaines de tonnes de graphite, des barres qui avalent
les neutrons, un gaz ou de l'eau qui emporte la chaleur, du béton épais autour. Le noyau tient le bilan de neutrons, la chaleur et le
rayonnement. Une panne de pompe suffit à fondre le cœur. Principe d'école seulement : rien sur l'enrichissement, ni sur les armes. À décider
par Louis (décision 4).

**D'où vient l'idée.** Create: Nuclear, Going Nuclear, Split the Atom, ReactorCraft, HBM's NTM, Mekanism, SpaceCraft (réacteurs). Étudié
dans : l'industrie de la suite Create ([36](audit-suite-industrie.md#36), [37](audit-suite-industrie.md#37)) ; les mods d'industrie
([M1](audit-industrie.md#m1), [M2](audit-industrie.md#m2)) ; SpaceCraft et l'espace ([M29](audit-spacecraft-et-espace.md#m29)).

**Fichiers.** `science/src/atome.rs` (neuf), `science/src/matieres.rs`, `science/src/exemples/atome.rs` (neuf), `server/src/science.rs`,
`server/src/organisme.rs`, `science/tests/atome.rs` (neuf).

**Fini quand** ces essais passent :

- `les_barres_tiennent_la_puissance` : levées elle monte, baissées elle tombe, sans saut.
- `le_coeur_chauffe_apres_l_arret` : la chaleur restante suit la courbe connue à 20 % près.
- `le_beton_arrete_le_rayonnement` : la dose derrière le mur baisse de moitié tous les quelques centimètres.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Bloc de graphite percé | Centre d'usinage | 200 × 200 × 800 | graphite 30 L | 67 kg |
| Barre d'uranium naturel sous gaine | Centre d'usinage | 1 000 × 40 × 40 | uranium 0,6 L, magnesium 0,2 L | 12 kg |
| Barre de contrôle et son treuil | Atelier de montage | 300 × 300 × 4 000 | acier 9,0 L | 71 kg |
| Soufflante de gaz | Fonderie | 1 800 × 1 200 × 1 600 | fonte 200 L, acier 100 L, cuivre 20 L | 2,4 t |
| Mur de protection, un mètre de large | Sur le terrain | 1 000 × 2 000 × 2 000 | béton 4,0 m³ | 9,2 t |
| Dosimètre à fibre | Tour d'horloger | 100 × 14 × 14 | laiton 2 mL, quartz 0,5 mL | 18 g |

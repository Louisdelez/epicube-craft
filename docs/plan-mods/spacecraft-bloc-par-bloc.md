# SpaceCraft, bloc par bloc

> Chaque bloc et chaque objet de SpaceCraft 0.4.0, d'après son registre, et ce qu'il devient chez nous. Le mod est à tous droits réservés :
> nous reprenons des idées, jamais son code ni ses images. Les mécanismes sont expliqués dans [l'audit](audit-spacecraft-et-espace.md).
> Retour au [plan](../plan-mods.md).

| Ce qu'il devient | Lignes | Identifiants du mod |
|---|---:|---:|
| déjà dans le jeu | 2 | 3 |
| un schéma suffit | 10 | 28 |
| loi neuve | 25 | 66 |
| refusé, remplacé | 8 | 27 |
| **Total** | 45 | 124 |

*Déjà dans le jeu* : rien à faire. *Un schéma suffit* : la loi existe, ou un lot déjà prévu l'apporte. *Loi neuve* : le noyau doit apprendre
quelque chose. *Refusé* : cela n'existe pas dans la réalité, et l'on donne son vrai remplaçant.

## Structure

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Armure légère et ses formes | 1 m³ à 500 kg, en plaques soudées | tôle sur membrures : 6 mm d'acier pèsent 47 kg par mètre carré. Un cube creux d'un mètre : 280 kg | — | un schéma suffit | `light_armor_block` `light_armor_slope` |
| Armure lourde | 1 m³ à 3,3 t | blindage épais : 7,85 t le mètre cube plein ; on choisit l'épaisseur, le noyau dit ce qu'elle arrête | — | un schéma suffit | `heavy_armor_block` |
| Fenêtre blindée | verre pare-balles, 400 kg | verre feuilleté de 60 mm : 150 kg par mètre carré ; il tient la pression s'il est bien bordé | [MO43](06-grande-industrie.md#mo43), [MO68](08-espace.md#mo68) | loi neuve | `window_block` |
| Portes et rideaux de hangar | s'ouvrent seules, retiennent l'air | porte à joint : sous un bar, deux mètres carrés poussent vingt tonnes ; elle s'ouvre vers le côté plein | [MO68](08-espace.md#mo68) | loi neuve | `sliding_door` `hangar_door` `hangar_shutter` `hangar_shutter_curtain` |
| Lampe | éclaire au maximum | l'ampoule ou la diode du noyau | — | déjà dans le jeu | `interior_light` |
| Pistolet à peinture | recolore l'armure | pistolet à air et vraie peinture, au litre | [MO19](02-travailler-la-matiere.md#mo19) | un schéma suffit | `paint_gun` |
| Plaques, grilles, poutrelles, tubes, graviers | composants sortis d'un assembleur | tôle laminée, profilés, tubes soudés, verre feuilleté, gravier criblé : chacun a son schéma | [MO12](02-travailler-la-matiere.md#mo12), [MO15](02-travailler-la-matiere.md#mo15), [MO43](06-grande-industrie.md#mo43) | un schéma suffit | `steel_plate` `interior_plate` `construction_component` `metal_grid` `girder` `small_steel_tube` `large_steel_tube` `bulletproof_glass` `refined_gravel` |
| Outil de pose, soudeuse, meuleuse | posent un squelette puis soudent composant par composant | c'est déjà notre façon : on monte chaque pièce soi-même. La soudure à l'arc prend 20 V et 150 A, la meule use son disque | [MO15](02-travailler-la-matiere.md#mo15) | un schéma suffit | `construction_tool` `construction_shortcut` `welder` `grinder` |
| Plan et projecteur | hologramme que l'on soude par-dessus | l'ombre du schéma : elle existe à l'atelier ; le robot bâtisseur la suit dans le monde | [MO36](04-lever-creuser-batir.md#mo36) | loi neuve | `blueprint` `projector` |

## Fabriquer

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Kit de survie | tire tout de la pierre, 50 kW | rien ne se tire de la pierre ordinaire : établi, petite forge, trousse de soins | — | refusé, remplacé | `survival_kit` |
| Raffinerie | minerai en lingot, 120 kW | concasseur, cuve d'attaque, four, électrolyse : une usine, pas un bloc | [MO13](02-travailler-la-matiere.md#mo13), [MO42](06-grande-industrie.md#mo42), [MO49](06-grande-industrie.md#mo49) | loi neuve | `refinery` |
| Assembleur | composants en file, 80 kW | les machines de l'atelier et la chaîne de montage | [MO29](03-deplacer-trier-commander.md#mo29) | loi neuve | `assembler` |
| Conteneurs | volumes en litres | conteneur de 20 pieds : 6,06 × 2,44 × 2,59 m, 2,2 t vide, 28 t de charge | [MO27](03-deplacer-trier-commander.md#mo27), [MO57](07-vehicules.md#mo57) | un schéma suffit | `small_cargo_container` `large_cargo_container` |
| Convoyeurs, trieur | tout va partout, à l'instant | bandes, vis, tubes à air : chaque objet met son temps et tient dans sa section | [MO21](03-deplacer-trier-commander.md#mo21), [MO22](03-deplacer-trier-commander.md#mo22), [MO23](03-deplacer-trier-commander.md#mo23), [MO24](03-deplacer-trier-commander.md#mo24) | refusé, remplacé | `conveyor_tube` `conveyor_junction` `conveyor_sorter` |
| Foreuse, soudeuse, meuleuse de vaisseau | creusent 3 × 3 × 3, soudent, démontent | tête de forage poussée par un engin ; bras soudeur | [MO26](03-deplacer-trier-commander.md#mo26), [MO35](04-lever-creuser-batir.md#mo35) | loi neuve | `ship_drill` `ship_welder` `ship_grinder` `hand_drill` |
| Moteur (composant) | ingrédient | un vrai moteur, avec son cuivre et ses aimants | [MO53](06-grande-industrie.md#mo53) | un schéma suffit | `motor` |

## Énergie

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Batteries | 40 kWh pour 1 MW ; 960 kWh pour 16 MW | 40 kWh au lithium pèsent 250 à 300 kg ; le courant suit un câble et l'échauffe | [RN52](../plan-realisme-astral/04-machines.md), [MO53](06-grande-industrie.md#mo53) | loi neuve | `battery` `advanced_battery` `power_cell` |
| Panneaux solaires | 20 et 40 kW | 200 W par mètre carré au mieux : 20 kW font 100 m² au soleil de midi | [RN54](../plan-realisme-astral/04-machines.md), [MO70](08-espace.md#mo70) | loi neuve | `solar_panel` `advanced_solar_panel` `solar_cell` |
| Moteur à hydrogène | 500 kW | moteur à gaz : il rend le tiers de la chaleur, le reste chauffe l'eau | [MO45](06-grande-industrie.md#mo45) | loi neuve | `hydrogen_engine` |
| Réacteurs | 1 et 8 MW, uranium en lingot | pile à uranium naturel et graphite : des dizaines de tonnes, du béton, et une chaleur qui reste après l'arrêt | [MO55](06-grande-industrie.md#mo55) | loi neuve | `small_reactor` `large_reactor` `reactor_component` |
| Émetteur et antenne | 2 km, sans obstacle | l'émetteur du noyau ; la portée suit la puissance, l'antenne et le relief | [RC34](../plan-realisme-astral/05-parole-et-societe.md) | déjà dans le jeu | `antenna` `radio_component` |
| Supraconducteur, convertisseur | ingrédients | à 77 K, dans l'azote liquide, et jamais ailleurs | [MO52](06-grande-industrie.md#mo52) | loi neuve | `superconductor` `grid_converter` |

## Voler

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Propulseurs atmosphériques | 94 et 660 t de poussée pour 280 et 1 960 kW | hélice ou turboréacteur : tenir 94 t en l'air à travers 7 m² demande 216 MW | [MO46](06-grande-industrie.md#mo46), [MO63](07-vehicules.md#mo63) | refusé, remplacé | `atmospheric_thruster` `large_atmospheric_thruster` |
| Propulseurs ioniques | 600 et 6 000 kN pour 450 kW et 4,5 MW | un vrai moteur ionique de 450 kW pousse 18 N : lent, sobre, pour l'espace seulement | [MO66](08-espace.md#mo66), [MO70](08-espace.md#mo70) | loi neuve | `ion_thruster` `large_ion_thruster` `thruster_component` |
| Propulseurs à hydrogène | 1 104 et 7 360 kN | moteur-fusée hydrogène-oxygène : jet à 4 400 m/s, 250 kg/s pour 1 104 kN | [MO65](08-espace.md#mo65) | loi neuve | `hydrogen_thruster` `large_hydrogen_thruster` |
| Gyroscope | tourne le vaisseau sans rien rejeter | roue à réaction : elle se sature, et de petits jets la déchargent | [MO66](08-espace.md#mo66) | loi neuve | `gyroscope` |
| Générateur de gravité | 1 g à bord | rien ne fait cela. Une station qui tourne : 2 tours par minute et 224 m de rayon donnent 1 g | [MO69](08-espace.md#mo69) | refusé, remplacé | `gravity_generator` `gravity_component` |
| Train et plaque magnétique | se collent à tout | pieds à amortisseur ; l'électroaimant tient sur le fer, pas sur la roche | [RN51](../plan-realisme-astral/04-machines.md), [MO67](08-espace.md#mo67) | un schéma suffit | `landing_gear` `magnetic_plate` |
| Cockpit, sièges, télécommande | pilotent la grille | siège, manche, palonnier, cadrans ; à distance, la radio et l'automate | [MO25](03-deplacer-trier-commander.md#mo25), [MO62](07-vehicules.md#mo62) | loi neuve | `cockpit` `pilot_seat` `passenger_cabin` `passenger_seat` `remote_control` |
| Connecteur, bloc de fusion | joignent deux vaisseaux, échangent tout | amarre à crochets et joints : on y passe de l'air, de l'eau, du courant, par de vrais raccords | [MO69](08-espace.md#mo69) | loi neuve | `connector` `merge_block` |
| Bouclier, champ de force | arrêtent les tirs, l'air, les gens | rien ne fait cela. Blindage, pare-éclats à tôles espacées, et un sas pour l'air | [MO68](08-espace.md#mo68) | refusé, remplacé | `shield_generator` `force_field_frame` `force_field` |

## Machines mobiles

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Rotor | tourne une sous-grille | pivot à moteur entre deux engins liés | [MO09](01-mecanique.md#mo09) | loi neuve | `rotor` `rotor_head` |
| Charnière | ±90° | pivot à butées | [MO09](01-mecanique.md#mo09) | loi neuve | `hinge` `hinge_head` |
| Piston | 10 blocs | vérin à huile télescopique | [MO32](04-lever-creuser-batir.md#mo32) | loi neuve | `piston` `piston_head` `piston_tube_part` |
| Roues à suspension | trois tailles | pneu, ressort, amortisseur, moyeu | [MO56](07-vehicules.md#mo56) | loi neuve | `wheel_suspension_1x1` `wheel_suspension_2x2` `wheel_suspension_3x3` `wheel_part_1x1` `wheel_part_2x2` `wheel_part_3x3` `wheel_strut_part` `wheel_rod_part` |
| Bloc d'essai | sert aux auteurs | rien | — | refusé, remplacé | `test_footprint` |

## Vivre

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Bouche d'air | remplit une pièce de 4 096 m³ | détendeur et bouteilles : un mètre cube d'air pèse 1,2 kg, et s'en va par la moindre fente | [MO68](08-espace.md#mo68) | loi neuve | `air_vent` |
| Générateur d'oxygène et réservoirs | glace en gaz | l'électrolyse du noyau : 0,94 kg d'eau et 4,2 kWh par personne et par jour. L'hydrogène se garde mal | [MO52](06-grande-industrie.md#mo52), [MO68](08-espace.md#mo68) | loi neuve | `oxygen_hydrogen_generator` `oxygen_tank` `hydrogen_tank` `oxygen_bottle` `hydrogen_bottle` |
| Infirmerie | soigne et fait renaître | pansements, repos, soins du plan vivant ; personne ne renaît d'une machine | [RV34](../plan-realisme-astral/06-vivant.md), [RV50](../plan-realisme-astral/06-vivant.md) | refusé, remplacé | `medical_room` `medical_component` |

## Commander

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Minuterie, capteur, contrôleur, boutons | des menus tout faits | relais, cellules, flotteurs, boutons : le noyau les fait marcher | [MO24](03-deplacer-trier-commander.md#mo24), [MO25](03-deplacer-trier-commander.md#mo25) | un schéma suffit | `timer_block` `sensor` `event_controller` `button_panel` `detector_component` |
| Bloc programmable | un langage propre au mod | l'ordinateur du noyau, avec ses entrées et ses sorties | [MO25](03-deplacer-trier-commander.md#mo25) | loi neuve | `programmable_block` `computer` |
| Écrans | affichent l'état de la grille | matrice de lampes, tube cathodique, palettes | [MO81](10-savoir-et-metiers.md#mo81) | loi neuve | `screen_1x1` `screen_2x1` `screen_3x2` `display` |
| Caméra | voit à distance | l'appareil photo existe ; l'image mobile demande un tube ou une puce, et un fil | [MO82](10-savoir-et-metiers.md#mo82) | loi neuve | `camera` |
| Balise | point sur la carte | radiobalise : on la trouve au gonio | [RC39](../plan-realisme-astral/05-parole-et-societe.md) | un schéma suffit | `beacon` |

## Se battre

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Mitrailleuses, missiles, tourelles | tirent, cherchent une cible | rien tant que Louis n'a pas tranché les armes à poudre (décision 08.9) | [RP50](../plan-realisme-astral/08-savoir-et-progression.md) | refusé, remplacé | `gatling_gun` `missile_launcher` `gatling_turret` `gatling_turret_yaw_part` `gatling_turret_pitch_part` `missile_turret` `missile_turret_yaw_part` `missile_turret_pitch_part` `turret_head_part` `missile_turret_head_part` `missile_part` `missile` `gatling_ammo` |

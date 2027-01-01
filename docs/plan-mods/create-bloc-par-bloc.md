# Create, bloc par bloc

> Chaque bloc et chaque objet de Create 6.0.11, et ce qu'il devient chez nous. Les mécanismes sont expliqués dans
> [l'audit de la mécanique](audit-create-mecanique.md) et [celui de la logistique](audit-create-logistique-trains.md). Retour au
> [plan](../plan-mods.md).

| Ce qu'il devient | Lignes | Identifiants du mod |
|---|---:|---:|
| déjà dans le jeu | 13 | 33 |
| un schéma suffit | 27 | 61 |
| loi neuve | 48 | 123 |
| refusé, remplacé | 15 | 42 |
| **Total** | 103 | 259 |

*Déjà dans le jeu* : rien à faire. *Un schéma suffit* : la loi existe, ou un lot déjà prévu l'apporte. *Loi neuve* : le noyau doit apprendre
quelque chose. *Refusé* : cela n'existe pas dans la réalité, et l'on donne son vrai remplaçant.

## Transmettre

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Arbre | porte la rotation, sans poids ni torsion | arbre d'acier ou de chêne taillé à l'atelier ; trop mince, il se tord et casse | [RN43](../plan-realisme-astral/04-machines.md), [MO04](01-mecanique.md#mo04) | un schéma suffit | `shaft` `powered_shaft` |
| Arbre sous carter, arbre dans une poutre | arbre qui traverse un mur | arbre qui passe dans un palier scellé au mur ; le carter est une boîte de tôle | [MO04](01-mecanique.md#mo04) | loi neuve | `andesite_encased_shaft` `brass_encased_shaft` `metal_girder_encased_shaft` |
| Petite et grande roues dentées | rapport 1:2, force sans limite | roue à dents taillées : le rapport est celui des dents, et une dent trop chargée casse | [RN41](../plan-realisme-astral/04-machines.md), [MO03](01-mecanique.md#mo03) | loi neuve | `cogwheel` `large_cogwheel` |
| Roue sous carter | la même, cachée | carter de tôle à bain d'huile : il graisse, donc il use moins | [RN41](../plan-realisme-astral/04-machines.md), [MO03](01-mecanique.md#mo03) | un schéma suffit | `brass_encased_cogwheel` |
| Renvoi d'angle | tourne l'effort dans quatre directions | quatre roues coniques dans une boîte de fonte | [MO03](01-mecanique.md#mo03) | loi neuve | `gearbox` `vertical_gearbox` |
| Embrayage | coupe l'arbre sur un signal | disques pressés par un ressort, écartés par un électroaimant ou une fourchette | [MO05](01-mecanique.md#mo05) | loi neuve | `clutch` |
| Inverseur | change le sens sur un signal | baladeur entre deux roues coniques | [MO03](01-mecanique.md#mo03), [MO05](01-mecanique.md#mo05) | loi neuve | `gearshift` |
| Inverseur à programme | tourne d'un angle donné, avance d'une longueur | moteur pas à pas ou croix de Malte, mené par une came ou par l'automate | [MO07](01-mecanique.md#mo07), [MO25](03-deplacer-trier-commander.md#mo25) | loi neuve | `sequenced_gearshift` |
| Entraînement à chaîne | porte la rotation de bloc en bloc | chaîne à rouleaux sur deux pignons | [RN41](../plan-realisme-astral/04-machines.md) | un schéma suffit | `encased_chain_drive` |
| Entraînement réglable | double la vitesse selon un signal | variateur à courroie et poulies coniques | [MO06](01-mecanique.md#mo06) | loi neuve | `adjustable_chain_gearshift` |
| Régleur de vitesse | impose n'importe quelle vitesse, gratis | boîte de vitesses, variateur, ou moteur électrique à commande réglée | [MO06](01-mecanique.md#mo06), [MO53](06-grande-industrie.md#mo53) | loi neuve | `rotation_speed_controller` |
| Courroie et bande | lie deux arbres et porte les objets | deux choses : la courroie (elle existe) et la bande transporteuse | [RN41](../plan-realisme-astral/04-machines.md), [MO21](03-deplacer-trier-commander.md#mo21) | loi neuve | `belt_connector` `belt` |
| Plateau tournant | fait tourner ce qui est dessus | plateau sur pivot ; la prise et la force centrifuge décident de qui glisse | [RN43](../plan-realisme-astral/04-machines.md) | un schéma suffit | `turntable` |
| Manivelle, poignée de vanne | couple donné en tournant | manivelle dessinée : la main pousse 200 N au plus, et l'on se fatigue | [RN43](../plan-realisme-astral/04-machines.md) | déjà dans le jeu | `hand_crank` `copper_valve_handle` |
| Volant | décor et réserve fictive | vrai volant : un disque de fonte de 500 kg et 1,4 m garde 27 kJ à 200 tours par minute | [RN41](../plan-realisme-astral/04-machines.md) | déjà dans le jeu | `flywheel` |
| Compte-tours, jauge d'effort | lisent vitesse et « effort » | tachymètre à boules ; frein de Prony ou dynamomètre à ressort | [MO08](01-mecanique.md#mo08) | loi neuve | `speedometer` `stressometer` |
| Étriers | décor | paliers : sans eux, l'arbre fléchit et chauffe | [RN41](../plan-realisme-astral/04-machines.md) | un schéma suffit | `wooden_bracket` `metal_bracket` |
| Clé, lunettes d'ingénieur | tourne, lit les valeurs | la clé de mécanicien et le multimètre existent ; le thermomètre, le manomètre et le tachymètre s'ajoutent | [RP44](../plan-realisme-astral/08-savoir-et-progression.md), [RP51](../plan-realisme-astral/08-savoir-et-progression.md) | déjà dans le jeu | `wrench` `goggles` |

## Faire tourner

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Roues à eau | force fixe selon le sens de l'eau | roue à augets ou à palettes : puissance = débit × hauteur × 70 %. Trois mètres et 200 L/s : 4 kW | [RN42](../plan-realisme-astral/04-machines.md) | un schéma suffit | `water_wheel` `large_water_wheel` `water_wheel_structure` |
| Moulin à vent | 8 toiles au moins, force selon leur nombre, sans vent | vraies ailes de toile et vrai vent : 20 m de diamètre, 10 kW à 6 m/s, 47 kW à 10 m/s | [RN42](../plan-realisme-astral/04-machines.md), [MO09](01-mecanique.md#mo09) | loi neuve | `windmill_bearing` `sail_frame` `white_sail` |
| Machine à vapeur, réservoir-chaudière | 18 niveaux selon taille, eau et feu ; n'éclate jamais | la chaudière et la machine du noyau ; il reste le condenseur, la soupape et la bielle | [RN47](../plan-realisme-astral/04-machines.md), [MO07](01-mecanique.md#mo07) | loi neuve | `steam_engine` `fluid_tank` `creative_fluid_tank` |
| Sifflet à vapeur | note selon la longueur | tuyau sonore : la note suit la longueur et la température de la vapeur | [MO86](10-savoir-et-metiers.md#mo86) | loi neuve | `steam_whistle` `steam_whistle_extension` |
| Moteur de créatif | tourne sans rien prendre | rien en survie ; en créatif, une prise de 240 V suffit | — | refusé, remplacé | `creative_motor` |
| Brûleur à blaze et ses gâteaux | chaleur d'un monstre en cage | foyer à charbon soufflé, brûleur à gaz ou à fioul, résistance électrique | [MO19](02-travailler-la-matiere.md#mo19), [MO44](06-grande-industrie.md#mo44) | refusé, remplacé | `blaze_burner` `lit_blaze_burner` `empty_blaze_burner` `blaze_cake_base` `blaze_cake` `creative_blaze_cake` |

## Travailler la matière

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Meule et farine | une poignée de blé toutes les quelques secondes | meules de pierre : 20 kWh par tonne de farine, mouture et tamis | [RN43](../plan-realisme-astral/04-machines.md), [RS27](../plan-realisme-astral/03-matieres-et-chaleur.md), [MO12](02-travailler-la-matiere.md#mo12) | un schéma suffit | `millstone` `wheat_flour` |
| Roues de broyage, minerais concassés | un minerai en donne presque deux | broyeur à mâchoires puis à boulets : 13 kWh par tonne jusqu'au dixième de millimètre. Rien ne double : on perd moins | [MO12](02-travailler-la-matiere.md#mo12), [MO13](02-travailler-la-matiere.md#mo13) | loi neuve | `crushing_wheel` `crushing_wheel_controller` `crushed_raw_iron` `crushed_raw_gold` `crushed_raw_copper` `crushed_raw_zinc` |
| Presse et tôles | un coup, une tôle | presse à vis, à excentrique ou à huile ; la tôle vient plutôt du laminoir | [RN43](../plan-realisme-astral/04-machines.md), [MO15](02-travailler-la-matiere.md#mo15), [MO32](04-lever-creuser-batir.md#mo32) | loi neuve | `mechanical_press` `sturdy_sheet` `copper_sheet` `brass_sheet` `iron_sheet` `golden_sheet` |
| Mélangeur et bassine | mélange selon une recette | cuve et pales : la puissance suit la vitesse au cube, le mélange garde ses masses | [MO17](02-travailler-la-matiere.md#mo17) | loi neuve | `mechanical_mixer` `basin` `whisk` |
| Ventilateur et buse | lave, fume, cuit ou « hante » ce qui passe dans l'air | vraie hélice dans une gaine : elle sèche, refroidit, souffle un feu. Laver demande de l'eau, cuire un four | [MO19](02-travailler-la-matiere.md#mo19) | loi neuve | `encased_fan` `nozzle` |
| Scie mécanique | coupe, abat un arbre entier | scie circulaire ou à cadre ; l'énergie suit la surface coupée | [RN43](../plan-realisme-astral/04-machines.md), [MO35](04-lever-creuser-batir.md#mo35) | loi neuve | `mechanical_saw` |
| Foreuse mécanique | casse le bloc devant elle | tête à molettes ou marteau : 130 à 400 MJ par mètre cube de roche dure, selon l'outil | [MO35](04-lever-creuser-batir.md#mo35) | loi neuve | `mechanical_drill` |
| Main mécanique | pose, frappe, clique comme un joueur | le bras, avec une pince ou un outil au bout | [MO26](03-deplacer-trier-commander.md#mo26) | loi neuve | `deployer` `brass_hand` |
| Fabrique à cases | grille de recettes mécanique | plus de recettes : la machine de l'atelier fait en série ce que l'on a monté une fois | [MO29](03-deplacer-trier-commander.md#mo29) | refusé, remplacé | `mechanical_crafter` `crafter_slot_cover` |
| Socle | reçoit un objet | une table ou un berceau : tout objet posé reste un corps | [MO21](03-deplacer-trier-commander.md#mo21) | un schéma suffit | `depot` |
| Bec verseur, égouttoir | remplit ou vide un récipient | robinet au-dessus d'un seau ; le poids dit quand c'est plein | [RN45](../plan-realisme-astral/04-machines.md), [MO24](03-deplacer-trier-commander.md#mo24) | un schéma suffit | `spout` `item_drain` |
| Papier de verre, quartz rose | polit un cristal | papier au grès ou au silex collé ; le quartz se polit vraiment, sans pouvoir | [MO18](02-travailler-la-matiere.md#mo18) | un schéma suffit | `sand_paper` `red_sand_paper` `polished_rose_quartz` `rose_quartz` |
| Mécanisme de précision, pièces en cours | assemblage par étapes, avec une part de ratés au hasard | mouvement d'horlogerie monté au tour d'horloger ; un raté vient d'une cote, pas d'un dé | [MO08](01-mecanique.md#mo08), [MO29](03-deplacer-trier-commander.md#mo29) | refusé, remplacé | `incomplete_precision_mechanism` `precision_mechanism` `unprocessed_obsidian_sheet` `incomplete_track` `powdered_obsidian` |
| Tube électronique, émetteur | ingrédients | la triode et l'émetteur marchent pour de bon dans le noyau | — | déjà dans le jeu | `electron_tube` `transmitter` |
| Hélice | ingrédient | hélice dessinée : sa poussée vient de ses pales | [RN55](../plan-realisme-astral/04-machines.md), [MO63](07-vehicules.md#mo63) | déjà dans le jeu | `propeller` |

## Porter et ranger

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Goulotte | 4 m/s vers le bas, ou remonte avec un ventilateur | goulotte de tôle : on tombe à 9,81 m/s², on glisse au-delà de l'angle de talus | [MO22](03-deplacer-trier-commander.md#mo22), [MO23](03-deplacer-trier-commander.md#mo23) | loi neuve | `chute` `smart_chute` |
| Entonnoirs | sort ou rentre un objet toutes les 8 tics | trappe, pelle ou extracteur à vis sous le coffre ou la trémie | [MO22](03-deplacer-trier-commander.md#mo22), [MO24](03-deplacer-trier-commander.md#mo24) | loi neuve | `andesite_funnel` `andesite_belt_funnel` `brass_funnel` `brass_belt_funnel` |
| Tunnels | partage une bande de sept façons | aiguillage de bande, bras diviseur, table à rouleaux | [MO24](03-deplacer-trier-commander.md#mo24) | loi neuve | `andesite_tunnel` `brass_tunnel` |
| Catapulte | lance un tas à 32 m | catapulte à ressort : elle lance ce que son ressort peut lancer, et l'objet retombe où la balistique le dit | [RN41](../plan-realisme-astral/04-machines.md), [MO21](03-deplacer-trier-commander.md#mo21) | un schéma suffit | `weighted_ejector` |
| Bras mécanique | prend et pose à 5 m, sans poids | bras articulé à moteurs ; sa charge baisse quand il se tend | [MO26](03-deplacer-trier-commander.md#mo26) | loi neuve | `mechanical_arm` |
| Convoyeur à chaîne, grenouille | chaîne aérienne, colis avalés d'un coup de langue | convoyeur aérien à crochets ; un poussoir ou un bras décroche le colis | [MO21](03-deplacer-trier-commander.md#mo21), [MO27](03-deplacer-trier-commander.md#mo27) | loi neuve | `chain_conveyor` `package_frogport` |
| Coffre géant, trappe, interface mobile | 20 piles par bloc | silo, rayonnage, soute : chaque chose y prend sa place et son poids | [MO22](03-deplacer-trier-commander.md#mo22), [MO28](03-deplacer-trier-commander.md#mo28) | loi neuve | `item_vault` `item_hatch` `portable_storage_interface` |
| Caisse sans fond | donne sans fin | rien en survie | — | refusé, remplacé | `creative_crate` |
| Emballeuse, colis de carton | neuf cases par colis, 20 tics | vraie caisse de carton : 60 × 40 × 40 cm, 30 kg au plus, adresse écrite dessus | [MO27](03-deplacer-trier-commander.md#mo27), [MO83](10-savoir-et-metiers.md#mo83) | loi neuve | `packager` `repackager` `cardboard_block` `bound_cardboard_block` `cardboard` `pulp` |
| Réseau de stock, guichet, jauge d'usine | compte tout à distance, commande par signal | registre tenu par les balances et les étiquettes, relié par de vrais fils | [MO28](03-deplacer-trier-commander.md#mo28) | loi neuve | `stock_link` `stock_ticker` `redstone_requester` `factory_gauge` |
| Nappe-boutique, liste, sonnette | vend en libre service | étal, prix affiché, caisse et livre de comptes | [RC40](../plan-realisme-astral/05-parole-et-societe.md), [MO88](10-savoir-et-metiers.md#mo88) | un schéma suffit | `andesite_table_cloth` `brass_table_cloth` `copper_table_cloth` `shopping_list` `desk_bell` |
| Filtres | reconnaissent un objet par son nom | un capteur ne voit que ce qu'il mesure : poids, taille, couleur, aimantation, étiquette | [MO24](03-deplacer-trier-commander.md#mo24) | refusé, remplacé | `filter` `attribute_filter` `package_filter` |
| Présentoir | montre un objet, sert de serrure | vitrine ; la serrure est à part (RC29) | [RC29](../plan-realisme-astral/05-parole-et-societe.md) | un schéma suffit | `placard` |

## L'eau et les liquides

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Tuyaux | débit fixe, sans pente ni perte | les tuyaux du noyau : pertes, hauteur, eau qui gèle | — | déjà dans le jeu | `fluid_pipe` `encased_fluid_pipe` `glass_fluid_pipe` |
| Pompe | pousse à 16 m, aspire de même | pompe à piston (elle existe), centrifuge ou à engrenages ; on n'aspire pas au-delà de dix mètres | [RN45](../plan-realisme-astral/04-machines.md), [RN48](../plan-realisme-astral/04-machines.md), [MO03](01-mecanique.md#mo03) | un schéma suffit | `mechanical_pump` |
| Vanne, tuyau sélectif | ferme, ou ne laisse passer qu'un liquide | robinet, papillon, clapet ; rien ne devine un liquide, sauf sa densité | [RN45](../plan-realisme-astral/04-machines.md), [MO18](02-travailler-la-matiere.md#mo18) | un schéma suffit | `fluid_valve` `smart_fluid_pipe` |
| Poulie à tuyau | vide ou remplit un lac, sans fin au-delà de 10 000 blocs | tuyau souple sur un tambour ; chaque litre pris manque au lac | [RN44](../plan-realisme-astral/04-machines.md), [RN45](../plan-realisme-astral/04-machines.md) | un schéma suffit | `hose_pulley` |
| Raccord mobile | relie un train à une cuve | raccord rapide à joint : il fuit si l'on part sans l'ôter | [MO38](05-rails-et-trains.md#mo38) | un schéma suffit | `portable_fluid_interface` |

## Ce qui bouge

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Piston mécanique | pousse 64 m de machine | crémaillère, vis ou vérin : la poussée vient d'un couple ou d'une pression | [MO03](01-mecanique.md#mo03), [MO32](04-lever-creuser-batir.md#mo32) | loi neuve | `mechanical_piston` `sticky_mechanical_piston` `piston_extension_pole` `mechanical_piston_head` |
| Portique | chariot qui glisse le long d'un arbre | pont roulant : rail, pignon et crémaillère, tenu au sol | [MO03](01-mecanique.md#mo03), [MO09](01-mecanique.md#mo09) | loi neuve | `gantry_carriage` `gantry_shaft` |
| Palier de machine | fait tourner une construction entière | un engin tenu au monde par un pivot : sa réaction passe dans le sol | [MO09](01-mecanique.md#mo09) | loi neuve | `mechanical_bearing` |
| Palier d'horloge, coucou | aiguilles à l'heure du monde | vraie horloge à poids, pendule et échappement ; elle dérive, et se remet à l'heure | [MO08](01-mecanique.md#mo08), [MO84](10-savoir-et-metiers.md#mo84) | loi neuve | `clockwork_bearing` `cuckoo_clock` `mysterious_cuckoo_clock` |
| Poulie à corde | descend une charge, sans poids de corde | treuil et palan : la corde pèse, s'use et casse | [RN44](../plan-realisme-astral/04-machines.md) | loi neuve | `rope_pulley` `rope` `pulley_magnet` |
| Ascenseur | 20 m/s, étages nommés | cabine, contrepoids, parachute à mâchoires, boutons à relais | [MO34](04-lever-creuser-batir.md#mo34) | loi neuve | `elevator_pulley` `elevator_contact` `contraption_controls` |
| Châssis, ventouse, colle | tiennent les blocs ensemble | chevilles, rivets, boulons, soudure : ce qui tient a une résistance. L'aimant de levage remplace la ventouse | [RN51](../plan-realisme-astral/04-machines.md), [MO09](01-mecanique.md#mo09) | refusé, remplacé | `linear_chassis` `secondary_linear_chassis` `radial_chassis` `sticker` `super_glue` |
| Engins sur wagonnet | une construction roule sur des rails | un engin sur roues à boudin | [RN55](../plan-realisme-astral/04-machines.md), [MO37](05-rails-et-trains.md#mo37) | loi neuve | `cart_assembler` `controller_rail` `minecart_anchor` `minecart_coupling` `minecart_contraption` `furnace_minecart_contraption` `chest_minecart_contraption` |
| Contact mobile | signal quand deux contacts se croisent | frotteur de laiton : il conduit vraiment | [RN51](../plan-realisme-astral/04-machines.md) | déjà dans le jeu | `redstone_contact` |
| Moissonneuse, charrue, rouleau | récoltent, labourent, nivellent sur leur passage | barre de coupe, soc, cylindre de dix tonnes : chacun demande son effort de traction | [MO35](04-lever-creuser-batir.md#mo35), [MO80](09-cuisine-et-vivant.md#mo80) | loi neuve | `mechanical_harvester` `mechanical_plough` `mechanical_roller` |
| Commandes de bord, manette | pilotent un engin à distance | leviers et pédales ; à distance, un émetteur, un récepteur et leurs piles | [RC34](../plan-realisme-astral/05-parole-et-societe.md), [MO25](03-deplacer-trier-commander.md#mo25), [MO62](07-vehicules.md#mo62) | loi neuve | `controls` `linked_controller` `lectern_controller` |

## Les trains

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Voie et poutres | courbe de 7 m, pente d'un quart | vraie voie : rails de 50 kg/m, traverses, ballast, courbes larges, dévers | [RN55](../plan-realisme-astral/04-machines.md), [MO37](05-rails-et-trains.md#mo37) | loi neuve | `track` `fake_track` `metal_girder` `railway_casing` |
| Bogies | portent le wagon | essieux montés, ressorts, pivot | [RN55](../plan-realisme-astral/04-machines.md), [MO38](05-rails-et-trains.md#mo38) | loi neuve | `small_bogey` `large_bogey` |
| Gare | assemble et dissout un train | un atelier de montage au bord de la voie ; un quai, c'est du béton | [MO40](05-rails-et-trains.md#mo40) | loi neuve | `track_station` |
| Signal, détecteur | un train par canton | circuit de voie : l'essieu met les deux rails en court-circuit et un relais tombe | [MO39](05-rails-et-trains.md#mo39) | loi neuve | `track_signal` `track_observer` |
| Horaire | ordres donnés au conducteur | feuille de marche pour un mécanicien, un habitant ou un automate | [MO40](05-rails-et-trains.md#mo40) | loi neuve | `schedule` |
| Portes de train | s'ouvrent en gare | portes à vérin d'air, tenues fermées en marche | [MO38](05-rails-et-trains.md#mo38) | un schéma suffit | `train_door` `train_trapdoor` |

## Commander et afficher

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Liaison sans fil | signal à 256 m par deux objets accordés | émetteur et récepteur accordés ; la portée suit la puissance et le relief | [RC34](../plan-realisme-astral/05-parole-et-societe.md) | déjà dans le jeu | `redstone_link` |
| Levier gradué, lampe | un signal de 0 à 15 | rhéostat et ampoule | [RN53](../plan-realisme-astral/04-machines.md) | déjà dans le jeu | `analog_lever` `rose_quartz_lamp` |
| Temporisations et bascules | retards de 2 tics à une heure, mémoires d'un bit | relais, condensateur, multivibrateur, bascule : le noyau les calcule | — | déjà dans le jeu | `pulse_repeater` `pulse_extender` `pulse_timer` `powered_latch` `powered_toggle_latch` |
| Observateur, seuil de stock | voient un objet, un niveau | cellule, flotteur, balance à contact | [RN51](../plan-realisme-astral/04-machines.md), [RN54](../plan-realisme-astral/04-machines.md), [MO24](03-deplacer-trier-commander.md#mo24) | loi neuve | `content_observer` `stockpile_switch` |
| Lien d'affichage, panneau à palettes, tubes | écrivent 23 sortes de mesures | palettes mues par un moteur pas à pas, tubes au néon, matrice de lampes ; la mesure arrive par un fil | [MO81](10-savoir-et-metiers.md#mo81) | loi neuve | `display_link` `display_board` `nixie_tube` |
| Écritoire, plan mural | liste de choses à faire, recette | le carnet et le schéma de l'atelier | — | déjà dans le jeu | `clipboard` `crafting_blueprint` |
| Cloches étranges | montrent les lieux sans lumière, les âmes | la cloche de bronze sonne, rien d'autre | [RC30](../plan-realisme-astral/05-parole-et-societe.md) | refusé, remplacé | `peculiar_bell` `haunted_bell` |

## Plans et outils

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Canon à plans et plans | tire les blocs à leur place à 256 m | le plan existe (bibliothèque) ; un robot pose bloc par bloc ce que l'on a déjà monté une fois | [MO36](04-lever-creuser-batir.md#mo36) | loi neuve | `schematicannon` `schematic_table` `empty_schematic` `schematic_and_quill` `schematic` |
| Main à rallonge | atteint 3 m plus loin | pince à ciseaux, ou perche : ce qu'on tient au bout pèse plus | [MO07](01-mecanique.md#mo07) | un schéma suffit | `extendo_grip` |
| Canon à patates | air comprimé | réservoir d'air et tube : un vrai lance-balles, à voir avec les armes | [RP50](../plan-realisme-astral/08-savoir-et-progression.md) | un schéma suffit | `potato_cannon` |
| Réservoir dorsal | air pour plonger et pour les outils | bouteille d'acier à 200 bars et détendeur ; outils à air | [MO32](04-lever-creuser-batir.md#mo32), [MO68](08-espace.md#mo68) | loi neuve | `copper_backtank` `netherite_backtank` |
| Baguette de symétrie, façonneur | posent ou creusent par magie | le miroir de l'atelier, et les engins de chantier | [MO35](04-lever-creuser-batir.md#mo35) | refusé, remplacé | `wand_of_symmetry` `handheld_worldshaper` |
| Engrais d'arbre | pousse aussitôt | de vrais engrais, et des années | [RV40](../plan-realisme-astral/06-vivant.md), [MO49](06-grande-industrie.md#mo49) | refusé, remplacé | `tree_fertilizer` |
| Panoplie de carton | déguisement | panoplie de carton, à découper à l'établi | [MO83](10-savoir-et-metiers.md#mo83) | un schéma suffit | `cardboard_sword` `cardboard_helmet` `cardboard_chestplate` `cardboard_leggings` `cardboard_boots` |

## Matières et bâti

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Zinc | minerai et lingots | le zinc existe, et la sphalérite dans ses vrais gisements | — | déjà dans le jeu | `zinc_ore` `deepslate_zinc_ore` `raw_zinc` `raw_zinc_block` `zinc_block` `zinc_ingot` `zinc_nugget` |
| Laiton, pépites | alliage de cuivre et de zinc | l'alliage se fait au four, selon ses masses | — | déjà dans le jeu | `brass_block` `brass_ingot` `brass_nugget` `copper_nugget` |
| Alliage d'andésite | pierre et fer fondus : impossible | fonte ou acier, selon l'effort | — | refusé, remplacé | `andesite_alloy` `andesite_alloy_block` |
| Fer industriel | décor | tôle rivetée, et la rouille de RS26 | [RS26](../plan-realisme-astral/03-matieres-et-chaleur.md) | un schéma suffit | `industrial_iron_block` `weathered_iron_block` |
| Carters | habillent les machines | bâtis de fonte ou de tôle, dessinés à l'atelier | — | un schéma suffit | `andesite_casing` `brass_casing` `copper_casing` |
| Matières de légende | jetées au vide ou à la lumière | rien | — | refusé, remplacé | `shadow_steel_casing` `refined_radiance_casing` `chromatic_compound` `shadow_steel` `refined_radiance` |
| Farine de braise | poudre de netherrack | rien : elle vient d'un monde que le jeu n'a pas | — | refusé, remplacé | `cinder_flour` |
| Expérience solide | monnaie magique | rien : l'expérience ne s'achète ni ne se transporte | — | refusé, remplacé | `experience_block` `experience_nugget` |
| Décors de quartz rose | décor | carreaux taillés dans la vraie pierre | — | un schéma suffit | `rose_quartz_block` `rose_quartz_tiles` `small_rose_quartz_tiles` |
| Échelles, échafaudages, grilles | s'y accrocher | échelle et échafaudage tubulaire de schéma : ils portent une charge donnée | — | un schéma suffit | `andesite_ladder` `brass_ladder` `copper_ladder` `brass_scaffolding` `copper_scaffolding` |
| Blocs caméléons | prennent l'aspect d'un autre | toute forme se taille dans la vraie matière à l'atelier | — | refusé, remplacé | `copycat_base` `copycat_step` `copycat_panel` `copycat_bars` |
| Portes | s'ouvrent à distance | porte à vérin ou à moteur | [MO32](04-lever-creuser-batir.md#mo32) | un schéma suffit | `andesite_door` `brass_door` `copper_door` `framed_glass_door` `framed_glass_trapdoor` |

## À manger

| Dans le mod | Ce qu'il y fait | Chez nous | Lots | Verdict | Identifiants |
|---|---|---|---|---|---|
| Pâte | farine et eau | pâte pétrie : elle lève avec un levain vivant | [MO74](09-cuisine-et-vivant.md#mo74) | loi neuve | `dough` |
| Chocolat, baies glacées | fondu et moulé | fèves fermentées, torréfiées, broyées, tempérées à 32 °C | [MO76](09-cuisine-et-vivant.md#mo76) | loi neuve | `bar_of_chocolate` `chocolate_glazed_berries` |
| Brioche, pomme au miel, thé | donnent des effets | des plats de RV38 : ils nourrissent et réchauffent, sans pouvoir | [RV38](../plan-realisme-astral/06-vivant.md), [MO74](09-cuisine-et-vivant.md#mo74), [MO76](09-cuisine-et-vivant.md#mo76) | un schéma suffit | `sweet_roll` `honeyed_apple` `builders_tea` |

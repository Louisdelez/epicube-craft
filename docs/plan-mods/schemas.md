# Les schémas du plan des mods

> 560 schémas à écrire, à ajouter aux 2 492 du jeu. Ici se trouvent les règles et la liste par atelier ; les cotes, les matières et les
> poids sont dans la page de chaque lot. Retour au [plan](../plan-mods.md).

## D'une machine de mod à un schéma du jeu

1. **On mesure la vraie machine.** Sa taille, ses matières, l'épaisseur de ses parois. Rien ne vient de la recette du mod : quatre planches
   et un lingot ne disent rien d'un treuil.
2. **On choisit l'échelle du cube.** Une montre se bâtit à 0,1 mm, un moteur au millimètre ou au centimètre, une grue à 10 cm, un navire à
   25 cm. L'ouvrage tient dans 128 cubes de côté ; plus grand, on l'assemble à partir de plusieurs schémas.
3. **On le découpe en étapes.** Soixante au plus, trois cents lettres par note. Chaque étape dit quoi prendre, où le poser et pourquoi. Ce
   qui porte vient d'abord.
4. **On le monte soi-même, cube par cube.** Le schéma ne montre qu'une ombre. La matière se paie au kilo, et vient du sac ou d'un tas à
   moins de cinq mètres.
5. **Le noyau le juge.** Poids, résistance, rotation, chaleur et courant sortent de la forme et de la matière. Le schéma ne donne aucune
   fonction : mal montée, la machine marche mal.
6. **On l'essaie au banc.** Le lot [MO01](01-mecanique.md#mo01) branche une manivelle, de l'eau ou une tension sur l'ouvrage, et lit ce
   qu'il donne, avant de le poser.
7. **Une machine le refait en série.** Seulement après un premier montage à la main. Elle prend la même matière, à sa vraie vitesse.
8. **On le partage.** Le schéma va dans la bibliothèque mondiale avec sa notice. Un autre joueur le montera à son tour, cube par cube.

## Où on les monte

| Atelier | Schémas |
|---|---:|
| Atelier de montage | 187 |
| Centre d'usinage | 95 |
| Établi | 82 |
| Forge | 56 |
| Sur le terrain | 37 |
| Moule de sable | 21 |
| Fonderie | 20 |
| Tour d'horloger | 18 |
| Taille de pierre | 12 |
| Graveuse de cartes | 9 |
| Métier à tisser | 8 |
| Mains nues | 6 |
| Presse à pneus | 5 |
| Chantier naval | 4 |

Un seul lieu est neuf, le **moule de sable** ([MO14](02-travailler-la-matiere.md#mo14)) : on y bâtit un creux, puis on y verse le métal.
« Sur le terrain » veut dire que les cubes font plus de six centimètres : l'ouvrage se monte dans le monde, avec l'ombre du schéma.

## Combien cela pèse dans le jeu

Les 2 492 schémas d'aujourd'hui tiennent dans 645 Ko. Ceux-ci en ajouteront donc environ 120. Ils s'écrivent comme les autres, avec
`shared/examples/fabrique`, et un essai refuse celui qui ne se monte pas, pèse zéro, demande une matière sans source ou dépasse soixante
étapes.

## La liste, atelier par atelier

### Atelier de montage

| Lot | Schémas et poids |
|---|---|
| [MO01](01-mecanique.md#mo01) Le banc d'essai et la notice animée | Table d'essai à rainures (385 kg) |
| [MO04](01-mecanique.md#mo04) Arbres longs, paliers et cardans | Ligne d'arbre d'atelier à quatre poulies (115 kg) |
| [MO06](01-mecanique.md#mo06) Différentiel, planétaire et boîte de vitesses | Variateur à deux cônes et courroie (60 kg) |
| [MO11](02-travailler-la-matiere.md#mo11) Le prix du travail | Scie à cadre menée par l'eau (93 kg) |
| [MO12](02-travailler-la-matiere.md#mo12) Broyer et cribler | Bocard à trois pilons (505 kg) ; Broyeur à boulets d'un mètre (2,0 t) ; Crible tournant (305 kg) |
| [MO13](02-travailler-la-matiere.md#mo13) Laver et enrichir le minerai | Table à secousses (185 kg) ; Tambour à aimants (125 kg) ; Cellule à bulles de cinq cents litres (240 kg) |
| [MO14](02-travailler-la-matiere.md#mo14) Couler au moule | Poche à bascule, deux cents kilos (130 kg) ; Cubilot de soixante centimètres (1,1 t) |
| [MO15](02-travailler-la-matiere.md#mo15) Forger, laminer, étirer, emboutir | Poste à souder à l'arc (51 kg) ; Chalumeau et ses deux bouteilles (90 kg) |
| [MO16](02-travailler-la-matiere.md#mo16) Tourner, percer, fraiser | Tour à métaux, un mètre entre pointes (640 kg) ; Perceuse à colonne (205 kg) ; Étau-limeur à bielle (805 kg) ; Fraiseuse à genouillère (960 kg) ; Meule à affûter et son auge (93 kg) ; Gabarit et palpeur de tour à copier (52 kg) |
| [MO17](02-travailler-la-matiere.md#mo17) Mélanger et pétrir | Cuve à pales de deux cents litres (38 kg) ; Bétonnière de cent vingt litres (77 kg) ; Malaxeur à argile (190 kg) ; Pétrin à spirale (175 kg) |
| [MO18](02-travailler-la-matiere.md#mo18) Presser, filtrer, essorer, polir | Essoreuse à panier (180 kg) |
| [MO19](02-travailler-la-matiere.md#mo19) Souffler et aspirer | Ventilateur de forge à manivelle (69 kg) ; Ventilateur de mine en bois, deux mètres (290 kg) ; Compresseur à piston et sa cuve (130 kg) |
| [MO20](02-travailler-la-matiere.md#mo20) Filer, tisser et coudre à la machine | Carde à rouleau (250 kg) ; Banc à filer de cinquante broches (605 kg) ; Métier mécanique d'un mètre de large (655 kg) ; Mécanique Jacquard de cent crochets (57 kg) |
| [MO21](03-deplacer-trier-commander.md#mo21) La bande transporteuse | Tapis de mine en toile et bois (57 kg) ; Travée de bande de gomme, quatre mètres (175 kg) ; Tambour moteur (100 kg) ; Chemin à rouleaux de trois mètres (73 kg) ; Travée de chaîne aérienne à crochets (94 kg) |
| [MO22](03-deplacer-trier-commander.md#mo22) Le vrac qui coule | Trémie à trappe de cinq cents litres (71 kg) ; Vis à grain de trois mètres (67 kg) ; Élévateur à godets de six mètres (415 kg) ; Silo de dix mètres cubes (430 kg) |
| [MO23](03-deplacer-trier-commander.md#mo23) Les tubes à air | Tronçon de tube de quatre mètres (17 kg) ; Poste d'envoi à sas (36 kg) ; Aiguillage à trois voies (41 kg) |
| [MO24](03-deplacer-trier-commander.md#mo24) Peser, reconnaître et trier | Volet de tri à électro-aimant (18 kg) ; Bascule de bande (48 kg) |
| [MO25](03-deplacer-trier-commander.md#mo25) L'automate | Armoire de relais (44 kg) ; Feux de carrefour (51 kg) |
| [MO26](03-deplacer-trier-commander.md#mo26) Le bras | Bras à quatre axes, portée 1,5 m (370 kg) ; Portique à trois axes (355 kg) |
| [MO27](03-deplacer-trier-commander.md#mo27) Caisses, palettes et adresses | Transpalette (67 kg) ; Conteneur de dix pieds (1,2 t) |
| [MO28](03-deplacer-trier-commander.md#mo28) Le stock et la commande | Comptoir de réception à bascule (95 kg) ; Rayonnage à palettes (315 kg) ; Chariot à mât (2,2 t) |
| [MO29](03-deplacer-trier-commander.md#mo29) La chaîne de montage | Poste de montage à gabarit (190 kg) |
| [MO30](04-lever-creuser-batir.md#mo30) Deux engins se touchent | Quai à trémie et raccord à verrou (405 kg) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Cabine à quatre places (180 kg) |
| [MO32](04-lever-creuser-batir.md#mo32) Vérins : huile, air et vis | Groupe de pression de vingt litres (96 kg) |
| [MO33](04-lever-creuser-batir.md#mo33) Ressorts et lanceurs | Bascule à contrepoids (695 kg) ; Lanceur à deux rouleaux (62 kg) |
| [MO34](04-lever-creuser-batir.md#mo34) Ascenseurs et monte-charges | Cabine pour huit personnes (355 kg) ; Contrepoids à gueuses (785 kg) ; Treuil à poulie de traction (570 kg) ; Porte palière à verrou (39 kg) ; Guide de quatre mètres (32 kg) |
| [MO35](04-lever-creuser-batir.md#mo35) Creuser, faucher, abattre à la machine | Godet de cinq cents litres (175 kg) ; Roue-pelle à huit godets (630 kg) ; Rouleau compacteur (1,1 t) ; Griffe à grumes (155 kg) |
| [MO36](04-lever-creuser-batir.md#mo36) Le robot bâtisseur | Portique bâtisseur de huit mètres (4,9 t) ; Pince à blocs, trois tonnes (160 kg) ; Magasin à blocs roulant (530 kg) ; Tête à mortier (33 kg) |
| [MO37](05-rails-et-trains.md#mo37) Poser la voie | Barre de crémaillère de trois mètres (140 kg) |
| [MO38](05-rails-et-trains.md#mo38) Freins, attelages et rames | Wagonnet de bois et de fer, cinq cents litres (150 kg) ; Draisine à bras (205 kg) ; Sablière (110 kg) ; Bogie à deux essieux (5,7 t) ; Locotracteur de mine (3,3 t) |
| [MO39](05-rails-et-trains.md#mo39) Signaux et cantons | Signal à palette (280 kg) ; Table d'enclenchement à cinq leviers (175 kg) ; Tableau du réseau à soixante lampes (23 kg) ; Barrière de passage à niveau (225 kg) |
| [MO40](05-rails-et-trains.md#mo40) Gares, lignes et horaires | Tableau des départs à palettes (94 kg) ; Horloge de quai à deux faces (28 kg) ; Fourgon postal de six mètres (3,9 t) ; Grue à colis sur colonne (390 kg) |
| [MO41](05-rails-et-trains.md#mo41) Caténaire, tram et métro | Pantographe (51 kg) ; Sous-station de 750 volts (1,2 t) ; Tram à deux essieux (7,2 t) |
| [MO42](06-grande-industrie.md#mo42) Coke, fonte et acier | Convertisseur d'une tonne (2,6 t) ; Four à arc de cinq cents kilos (2,2 t) |
| [MO43](06-grande-industrie.md#mo43) Chaux, ciment, béton et verre | Four rotatif de huit mètres (6,9 t) |
| [MO44](06-grande-industrie.md#mo44) Pétrole et gaz | Pompe à balancier (2,5 t) ; Colonne à six plateaux (1,0 t) |
| [MO45](06-grande-industrie.md#mo45) Moteurs à essence, diesel et gaz | Groupe électrogène de 5 kW (71 kg) |
| [MO46](06-grande-industrie.md#mo46) Turbines | Conduite forcée, quatre mètres (290 kg) ; Turbine à vapeur à deux étages, 100 kW (745 kg) ; Turboréacteur de cinq kilonewtons (145 kg) |
| [MO47](06-grande-industrie.md#mo47) Porter et garder la chaleur | Moteur à air chaud d'atelier (44 kg) ; Réservoir de mille litres garni de laine (270 kg) ; Miroir de deux mètres carrés qui suit le soleil (67 kg) ; Tube de puits chaud, cinq mètres (83 kg) |
| [MO48](06-grande-industrie.md#mo48) Caoutchouc, plastiques et fibres | Presse à cuire la gomme (940 kg) ; Extrudeuse à vis de 60 mm (480 kg) ; Presse à injecter de cinquante tonnes (2,9 t) |
| [MO49](06-grande-industrie.md#mo49) Acides, soude et engrais | Chambre à catalyseur (270 kg) ; Cellule à soude (400 kg) |
| [MO50](06-grande-industrie.md#mo50) Carburants du bois, du champ et du fumier | Gazogène à bois de camion (170 kg) ; Filtre de gaz à manches de laine (50 kg) ; Cuve à gazole végétal de cent litres (54 kg) ; Cloche à gaz d'un mètre cube (94 kg) |
| [MO51](06-grande-industrie.md#mo51) Cristaux et silicium pur | Four à tirer les cristaux (205 kg) ; Banc à zone fondue (80 kg) |
| [MO52](06-grande-industrie.md#mo52) Le grand froid et l'air liquide | Machine à air liquide (455 kg) ; Colonne à deux étages (825 kg) ; Chambre froide de trois mètres (850 kg) |
| [MO53](06-grande-industrie.md#mo53) Le courant à trois fils et les moteurs sans balais | Alternateur à trois phases, 10 kW (120 kg) ; Batterie au lithium d'un kilowattheure (5,4 kg) ; Panneau solaire de trois cents watts (19 kg) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Pompe à incendie à huit bras (380 kg) ; Noria de six mètres à vingt-quatre pots (465 kg) |
| [MO55](06-grande-industrie.md#mo55) La pile atomique | Barre de contrôle et son treuil (71 kg) |
| [MO57](07-vehicules.md#mo57) Voitures, camions et engins de chantier | Moto de 250 cm³ (135 kg) ; Voiture légère à quatre places (865 kg) ; Camion benne de cinq tonnes (4,0 t) ; Tracteur de soixante chevaux (2,2 t) ; Chariot élévateur d'une tonne et demie (2,5 t) ; Pelle de six tonnes (5,6 t) |
| [MO58](07-vehicules.md#mo58) Chenilles et pattes | Chenille de pelle, un côté (590 kg) ; Motoneige (170 kg) ; Marcheur à six pattes (1,1 t) |
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Safran et barre à roue (68 kg) ; Porte étanche de cloison (160 kg) ; Sous-marin de poche à deux places (8,2 t) |
| [MO60](07-vehicules.md#mo60) Plonger | Cloche de plongée et son lest (1,4 t) ; Pompe à air à deux pistons (67 kg) |
| [MO61](07-vehicules.md#mo61) Le vent des pentes, le vent d'altitude et la houle | Manche à air et son mât (27 kg) ; Delta replié (23 kg) |
| [MO62](07-vehicules.md#mo62) Pilote automatique et radar | Antenne de radar tournante (55 kg) |
| [MO63](07-vehicules.md#mo63) Avions à moteur, hélicoptères et drones | Hélicoptère à deux places (375 kg) ; Parapente à moteur (23 kg) |
| [MO64](07-vehicules.md#mo64) Ballons et dirigeables | Brûleur double à gaz (21 kg) |
| [MO65](08-espace.md#mo65) Le moteur-fusée à liquides | Réservoir de trois mètres cubes (97 kg) ; Jupe d'étage à boulons fragiles (31 kg) |
| [MO67](08-espace.md#mo67) Rentrer et se poser | Bouclier de deux mètres vingt (220 kg) ; Capsule à trois places (605 kg) |
| [MO68](08-espace.md#mo68) Vivre dans le vide | Sas à deux portes (405 kg) ; Épurateur d'air à cartouches de chaux (44 kg) ; Radiateur de huit mètres carrés (49 kg) |
| [MO69](08-espace.md#mo69) S'amarrer et bâtir en orbite | Module habitable de six mètres (1,3 t) ; Bras de station de huit mètres (135 kg) |
| [MO70](08-espace.md#mo70) Satellites | Station au sol de trois mètres (510 kg) |
| [MO71](08-espace.md#mo71) La Lune | Atterrisseur à deux étages (2,5 t) ; Voiture lunaire pliante (205 kg) |
| [MO72](08-espace.md#mo72) Produire hors de la Terre | Four solaire à miroir de trois mètres (290 kg) ; Cellule à roche fondue (690 kg) ; Presse à briques de poussière (390 kg) ; Pelle à remblayer la base (770 kg) |
| [MO73](08-espace.md#mo73) Mars et les astéroïdes | Serre pressurisée de quatre mètres (595 kg) |
| [MO76](09-cuisine-et-vivant.md#mo76) Lait, huile, sucre, cacao, café et thé | Torréfacteur de cinq kilos (92 kg) |
| [MO77](09-cuisine-et-vivant.md#mo77) La cuisine équipée et l'auberge | Monte-plat à contrepoids (78 kg) |
| [MO79](09-cuisine-et-vivant.md#mo79) Abeilles, champignons et poissons | Aérateur à palettes (49 kg) |
| [MO80](09-cuisine-et-vivant.md#mo80) La ferme à la machine | Semoir à dix rangs (315 kg) ; Épandeur à deux disques (155 kg) ; Presse à balles (1,6 t) ; Moissonneuse-batteuse de trois mètres (5,2 t) |
| [MO82](10-savoir-et-metiers.md#mo82) Photo, cinéma et disques | Projecteur de cinéma (98 kg) |
| [MO83](10-savoir-et-metiers.md#mo83) Papier et imprimerie | Pile à broyer la pâte (535 kg) ; Presse à vis d'imprimeur (475 kg) ; Machine à papier continue (5,2 t) |
| [MO85](10-savoir-et-metiers.md#mo85) Machines à calculer et à cartes | Trieuse de cartes à douze cases (240 kg) ; Table traçante de soixante centimètres (23 kg) |
| [MO86](10-savoir-et-metiers.md#mo86) Instruments de musique | Piano droit (190 kg) |
| [MO88](10-savoir-et-metiers.md#mo88) Marché, monnaie et entreprises | Coffre-fort de cent litres (575 kg) ; Distributeur à pièces (77 kg) |
| [MO89](11-monde-dehors.md#mo89) Abattre un arbre, et le voir grandir | Triqueballe à deux roues (245 kg) |
| [MO90](11-monde-dehors.md#mo90) Le son du lieu | Porte double garnie de feutre (110 kg) |
| [MO91](11-monde-dehors.md#mo91) Fumées, suie et pluie acide | Filtre à manches de feutre (335 kg) ; Tour de lavage à la chaux (500 kg) |
| [MO92](11-monde-dehors.md#mo92) La terre qui glisse, l'eau qui creuse | Seuil de chêne en travers du lit (365 kg) ; Pieu de chêne ferré de trois mètres (68 kg) |
| [MO93](11-monde-dehors.md#mo93) La terre tremble | Sismographe à papier fumé (38 kg) |
| [MO94](11-monde-dehors.md#mo94) Les marées | Marégraphe à flotteur (31 kg) ; Porte à clapet de moulin à marée (325 kg) ; Roue de moulin à marée de cinq mètres (1,8 t) |

### Centre d'usinage

| Lot | Schémas et poids |
|---|---|
| [MO03](01-mecanique.md#mo03) Des dents sous tous les angles | Réducteur à vis sans fin, quarante pour un (35 kg) |
| [MO04](01-mecanique.md#mo04) Arbres longs, paliers et cardans | Joint de cardan (9,4 kg) ; Manchon à étoile de gomme (7,6 kg) ; Arbre télescopique à cannelures (7,7 kg) |
| [MO05](01-mecanique.md#mo05) Embrayages, freins et cliquets | Embrayage à disque (28 kg) ; Embrayage centrifuge (9,5 kg) ; Accouplement à goupille fragile (7,1 kg) ; Frein qui se ferme sans courant (28 kg) |
| [MO06](01-mecanique.md#mo06) Différentiel, planétaire et boîte de vitesses | Différentiel à quatre pignons (14 kg) ; Réducteur planétaire, quatre pour un (15 kg) ; Boîte à trois vitesses et marche arrière (78 kg) ; Renversement de marche à trois pignons (35 kg) |
| [MO07](01-mecanique.md#mo07) Bielle, manivelle et came | Vilebrequin à deux manetons (49 kg) ; Croix de Malte à six arrêts (9,6 kg) ; Arbre à cames à quatre voies (15 kg) |
| [MO08](01-mecanique.md#mo08) Ce qui se règle tout seul | Amortisseur à huile (4,1 kg) |
| [MO10](01-mecanique.md#mo10) Graisser, user, réparer | Graisseur à vis (340 g) ; Bague de bronze de rechange (1,3 kg) |
| [MO15](02-travailler-la-matiere.md#mo15) Forger, laminer, étirer, emboutir | Paire de cylindres de laminoir (105 kg) |
| [MO16](02-travailler-la-matiere.md#mo16) Tourner, percer, fraiser | Mandrin à trois mors de vingt centimètres (14 kg) ; Plateau diviseur à trois rangs de trous (23 kg) ; Jeu de dix filières à étirer (3,2 kg) |
| [MO17](02-travailler-la-matiere.md#mo17) Mélanger et pétrir | Agitateur magnétique (4,0 kg) |
| [MO18](02-travailler-la-matiere.md#mo18) Presser, filtrer, essorer, polir | Écrémeuse à manivelle (45 kg) ; Touret à polir (25 kg) |
| [MO20](02-travailler-la-matiere.md#mo20) Filer, tisser et coudre à la machine | Tricoteuse à cent vingt aiguilles (14 kg) ; Machine à coudre à manivelle (11 kg) |
| [MO23](03-deplacer-trier-commander.md#mo23) Les tubes à air | Capsule de 110 mm (840 g) |
| [MO24](03-deplacer-trier-commander.md#mo24) Peser, reconnaître et trier | Peson à lame (1,4 kg) |
| [MO25](03-deplacer-trier-commander.md#mo25) L'automate | Programmateur à tambour de cames (7,1 kg) |
| [MO26](03-deplacer-trier-commander.md#mo26) Le bras | Pince à deux doigts (4,0 kg) ; Ventouse à air (586 g) |
| [MO29](03-deplacer-trier-commander.md#mo29) La chaîne de montage | Gabarit de perçage (24 kg) ; Calibre entre, n'entre pas (706 g) ; Visseuse à air (3,7 kg) |
| [MO30](04-lever-creuser-batir.md#mo30) Deux engins se touchent | Verrou tournant de conteneur (3,9 kg) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Chariot de tyrolienne (3,2 kg) ; Pince de câble débrayable (20 kg) |
| [MO32](04-lever-creuser-batir.md#mo32) Vérins : huile, air et vis | Vérin à huile, 100 mm sur 50 cm de course (39 kg) ; Vérin à air, 50 mm sur 20 cm de course (2,7 kg) ; Pompe à engrenages (15 kg) ; Distributeur à tiroir (12 kg) |
| [MO33](04-lever-creuser-batir.md#mo33) Ressorts et lanceurs | Lance-amarre à air (9,5 kg) |
| [MO34](04-lever-creuser-batir.md#mo34) Ascenseurs et monte-charges | Parachute à coins (24 kg) |
| [MO35](04-lever-creuser-batir.md#mo35) Creuser, faucher, abattre à la machine | Marteau-piqueur à air (25 kg) |
| [MO38](05-rails-et-trains.md#mo38) Freins, attelages et rames | Robinet du mécanicien (12 kg) |
| [MO44](06-grande-industrie.md#mo44) Pétrole et gaz | Tête de puits à trois vannes (255 kg) |
| [MO45](06-grande-industrie.md#mo45) Moteurs à essence, diesel et gaz | Moteur à un cylindre, 200 cm³ (23 kg) ; Quatre cylindres de 1,5 litre, 50 kW (115 kg) ; Turbo (8,4 kg) |
| [MO47](06-grande-industrie.md#mo47) Porter et garder la chaleur | Échangeur à dix plaques (17 kg) |
| [MO49](06-grande-industrie.md#mo49) Acides, soude et engrais | Réacteur à ammoniac de vingt litres, 200 bars (610 kg) |
| [MO50](06-grande-industrie.md#mo50) Carburants du bois, du champ et du fumier | Décanteur de verre à robinet (4,8 kg) ; Pile à hydrogène de vingt plaques (16 kg) |
| [MO51](06-grande-industrie.md#mo51) Cristaux et silicium pur | Scie à fil pour plaques (52 kg) |
| [MO52](06-grande-industrie.md#mo52) Le grand froid et l'air liquide | Bouteille isolée de dix litres (9,4 kg) |
| [MO53](06-grande-industrie.md#mo53) Le courant à trois fils et les moteurs sans balais | Moteur à cage, 3 kW (29 kg) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Robinet de laiton à clapet (595 g) |
| [MO55](06-grande-industrie.md#mo55) La pile atomique | Bloc de graphite percé (67 kg) ; Barre d'uranium naturel sous gaine (12 kg) |
| [MO56](07-vehicules.md#mo56) Pneu, suspension et direction | Amortisseur télescopique (2,6 kg) ; Direction à crémaillère (8,4 kg) |
| [MO60](07-vehicules.md#mo60) Plonger | Bouteille de douze litres et son détendeur (17 kg) |
| [MO62](07-vehicules.md#mo62) Pilote automatique et radar | Sonde de vitesse à deux prises (392 g) |
| [MO63](07-vehicules.md#mo63) Avions à moteur, hélicoptères et drones | Drone à quatre moteurs (1,5 kg) |
| [MO65](08-espace.md#mo65) Le moteur-fusée à liquides | Moteur à kérosène de vingt kilonewtons (50 kg) ; Pompe à turbine (16 kg) ; Sphère de gaz à deux cents bars (24 kg) |
| [MO66](08-espace.md#mo66) Guider une fusée | Cardan de tuyère et ses deux vérins (16 kg) ; Roue à réaction (19 kg) ; Grappe de quatre petits jets (4,1 kg) ; Moteur ionique de trente centimètres (11 kg) |
| [MO67](08-espace.md#mo67) Rentrer et se poser | Jambe à amortisseur (24 kg) |
| [MO68](08-espace.md#mo68) Vivre dans le vide | Hublot rond de trente centimètres (16 kg) |
| [MO69](08-espace.md#mo69) S'amarrer et bâtir en orbite | Port à sonde et cône (145 kg) |
| [MO73](08-espace.md#mo73) Mars et les astéroïdes | Réacteur à méthane (87 kg) ; Grappin d'astéroïde (43 kg) |
| [MO74](09-cuisine-et-vivant.md#mo74) Pain, pâtes et four | Laminoir à pâtes (4,7 kg) |
| [MO78](09-cuisine-et-vivant.md#mo78) Vergers, greffe, serres et arrosage | Arroseur tournant (1,3 kg) |
| [MO80](09-cuisine-et-vivant.md#mo80) La ferme à la machine | Trayeuse à pot (15 kg) |
| [MO81](10-savoir-et-metiers.md#mo81) Écrans, tableaux et enseignes | Module à palettes (1,0 kg) |
| [MO82](10-savoir-et-metiers.md#mo82) Photo, cinéma et disques | Caméra à griffe, 35 mm (6,9 kg) ; Agrandisseur (12 kg) |
| [MO84](10-savoir-et-metiers.md#mo84) Horloges et instruments de mesure | Compteur d'eau (1,6 kg) ; Compteur de courant à disque (3,0 kg) |
| [MO85](10-savoir-et-metiers.md#mo85) Machines à calculer et à cartes | Machine à calculer à huit roues (9,2 kg) ; Perforatrice de cartes à clavier (30 kg) ; Lecteur à quatre-vingts balais (43 kg) ; Minuterie à six cames (6,5 kg) |
| [MO86](10-savoir-et-metiers.md#mo86) Instruments de musique | Sifflet à vapeur (1,7 kg) |
| [MO87](10-savoir-et-metiers.md#mo87) Cartes et arpentage | Niveau à lunette et trépied (6,3 kg) ; Théodolite et trépied (8,0 kg) |
| [MO88](10-savoir-et-metiers.md#mo88) Marché, monnaie et entreprises | Caisse enregistreuse (27 kg) |
| [MO90](11-monde-dehors.md#mo90) Le son du lieu | Silencieux d'échappement (5,0 kg) |
| [MO91](11-monde-dehors.md#mo91) Fumées, suie et pluie acide | Préleveur d'air à filtre (5,7 kg) |

### Établi

| Lot | Schémas et poids |
|---|---|
| [MO01](01-mecanique.md#mo01) Le banc d'essai et la notice animée | Cuve jaugée de cent litres (16 kg) |
| [MO03](01-mecanique.md#mo03) Des dents sous tous les angles | Rouet et lanterne de moulin (175 kg) |
| [MO05](01-mecanique.md#mo05) Embrayages, freins et cliquets | Tendeur de courroie à galet (4,8 kg) |
| [MO06](01-mecanique.md#mo06) Différentiel, planétaire et boîte de vitesses | Paire de cônes à gradins (52 kg) |
| [MO08](01-mecanique.md#mo08) Ce qui se règle tout seul | Pendule à poids, battement d'une seconde (40 kg) ; Frein de Prony et sa balance (20 kg) |
| [MO10](01-mecanique.md#mo10) Graisser, user, réparer | Burette d'huile (196 g) |
| [MO12](02-travailler-la-matiere.md#mo12) Broyer et cribler | Tamis à secousses (58 kg) |
| [MO13](02-travailler-la-matiere.md#mo13) Laver et enrichir le minerai | Batée (1,4 kg) ; Rampe de lavage à tasseaux (25 kg) |
| [MO14](02-travailler-la-matiere.md#mo14) Couler au moule | Châssis de moulage et son sable (120 kg) ; Modèle en bois et sa masselotte (1,0 kg) |
| [MO16](02-travailler-la-matiere.md#mo16) Tourner, percer, fraiser | Tour à perche (51 kg) |
| [MO17](02-travailler-la-matiere.md#mo17) Mélanger et pétrir | Fouet à manivelle (1,2 kg) |
| [MO18](02-travailler-la-matiere.md#mo18) Presser, filtrer, essorer, polir | Pressoir à vis de cent litres (320 kg) ; Presse à coins pour l'huile (630 kg) |
| [MO19](02-travailler-la-matiere.md#mo19) Souffler et aspirer | Cyclone à poussière (35 kg) ; Tarare à grain (81 kg) ; Gaine de tôle de trente centimètres (12 kg) |
| [MO20](02-travailler-la-matiere.md#mo20) Filer, tisser et coudre à la machine | Rouet à pédale (9,2 kg) ; Chaîne de deux cents cartes percées (3,7 kg) |
| [MO22](03-deplacer-trier-commander.md#mo22) Le vrac qui coule | Pelle à grain (2,2 kg) ; Glissière de planches doublée de tôle (32 kg) ; Goulotte à volet, deux sorties (17 kg) |
| [MO24](03-deplacer-trier-commander.md#mo24) Peser, reconnaître et trier | Partageur à étoile (15 kg) ; Trieuse de pièces à rampe (6,0 kg) ; Flotteur de niveau à contact (1,8 kg) |
| [MO25](03-deplacer-trier-commander.md#mo25) L'automate | Pupitre à boutons et arrêt d'urgence (8,4 kg) |
| [MO27](03-deplacer-trier-commander.md#mo27) Caisses, palettes et adresses | Caisse clouée (16 kg) ; Palette de 1 200 × 800 (23 kg) ; Fût de deux cents litres (20 kg) |
| [MO28](03-deplacer-trier-commander.md#mo28) Le stock et la commande | Fichier à tiroirs (37 kg) ; Trois bacs et leurs cartes (8,0 kg) |
| [MO39](05-rails-et-trains.md#mo39) Signaux et cantons | Panneau de vitesse émaillé (8,9 kg) |
| [MO40](05-rails-et-trains.md#mo40) Gares, lignes et horaires | Casier de tri à vingt-quatre cases (38 kg) ; Banc de quai (78 kg) |
| [MO43](06-grande-industrie.md#mo43) Chaux, ciment, béton et verre | Coffrage de mur de deux mètres (91 kg) |
| [MO44](06-grande-industrie.md#mo44) Pétrole et gaz | Bidon de vingt litres (3,5 kg) |
| [MO45](06-grande-industrie.md#mo45) Moteurs à essence, diesel et gaz | Radiateur à tubes (11 kg) |
| [MO51](06-grande-industrie.md#mo51) Cristaux et silicium pur | Cristallisoir à refroidissement lent (18 kg) |
| [MO56](07-vehicules.md#mo56) Pneu, suspension et direction | Jante de tôle (8,6 kg) |
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Paire d'avirons de 2,6 mètres (6,8 kg) |
| [MO60](07-vehicules.md#mo60) Plonger | Casque et semelles de plomb (27 kg) |
| [MO63](07-vehicules.md#mo63) Avions à moteur, hélicoptères et drones | Hélice de bois d'un mètre soixante-dix (4,2 kg) |
| [MO70](08-espace.md#mo70) Satellites | Antenne creuse d'un mètre vingt (9,5 kg) |
| [MO71](08-espace.md#mo71) La Lune | Pince, pelle et sacs à roches (1,9 kg) |
| [MO74](09-cuisine-et-vivant.md#mo74) Pain, pâtes et four | Maie à pétrir (42 kg) ; Pelle à enfourner (1,1 kg) |
| [MO75](09-cuisine-et-vivant.md#mo75) Bière, vin, vinaigre et alambic | Cuve de brassage de cent litres (31 kg) ; Alambic de cinquante litres (18 kg) ; Barrique de 225 litres (50 kg) |
| [MO76](09-cuisine-et-vivant.md#mo76) Lait, huile, sucre, cacao, café et thé | Baratte à manivelle (16 kg) ; Presse à fromage à levier (67 kg) ; Moule à tablettes (1,5 kg) ; Moulin à café (2,3 kg) |
| [MO77](09-cuisine-et-vivant.md#mo77) La cuisine équipée et l'auberge | Friteuse de dix litres (10 kg) ; Hotte et son conduit (19 kg) |
| [MO78](09-cuisine-et-vivant.md#mo78) Vergers, greffe, serres et arrosage | Échelle de cueillette (6,0 kg) ; Bac de culture sur eau (18 kg) |
| [MO79](09-cuisine-et-vivant.md#mo79) Abeilles, champignons et poissons | Ruche à dix cadres (15 kg) ; Enfumoir (1,3 kg) ; Extracteur à miel (22 kg) |
| [MO80](09-cuisine-et-vivant.md#mo80) La ferme à la machine | Couveuse de cent œufs (13 kg) |
| [MO83](10-savoir-et-metiers.md#mo83) Papier et imprimerie | Forme à papier (1,3 kg) ; Casse de caractères (16 kg) |
| [MO84](10-savoir-et-metiers.md#mo84) Horloges et instruments de mesure | Coucou (3,7 kg) ; Balance de précision sous verre (12 kg) |
| [MO85](10-savoir-et-metiers.md#mo85) Machines à calculer et à cartes | Règle à calcul de trente centimètres (84 g) ; Bac de deux mille cartes (5,5 kg) ; Tambour à picots de douze pistes (14 kg) ; Harmonographe à deux pendules (37 kg) |
| [MO86](10-savoir-et-metiers.md#mo86) Instruments de musique | Flûte en roseau et en bois (70 g) ; Tuyau d'orgue de trente-neuf centimètres (437 g) ; Guitare (1,7 kg) |
| [MO87](10-savoir-et-metiers.md#mo87) Cartes et arpentage | Équerre et jalons (2,8 kg) |
| [MO88](10-savoir-et-metiers.md#mo88) Marché, monnaie et entreprises | Étal couvert (32 kg) |
| [MO89](11-monde-dehors.md#mo89) Abattre un arbre, et le voir grandir | Chevalet de sciage (8,4 kg) ; Échelle double de quatre mètres (13 kg) |
| [MO90](11-monde-dehors.md#mo90) Le son du lieu | Panneau de laine et de lattes (9,2 kg) |
| [MO92](11-monde-dehors.md#mo92) La terre qui glisse, l'eau qui creuse | Drain de dix tuyaux de terre cuite (26 kg) |
| [MO94](11-monde-dehors.md#mo94) Les marées | Échelle de marée de quatre mètres (23 kg) ; Paire de béquilles d'échouage (40 kg) |

### Forge

| Lot | Schémas et poids |
|---|---|
| [MO01](01-mecanique.md#mo01) Le banc d'essai et la notice animée | Manivelle de banc (3,3 kg) |
| [MO03](01-mecanique.md#mo03) Des dents sous tous les angles | Pignon droit de douze dents, pas de 16 mm (789 g) ; Crémaillère d'un mètre et son pignon (9,0 kg) |
| [MO04](01-mecanique.md#mo04) Arbres longs, paliers et cardans | Arbre mince de 50 mm, deux mètres (31 kg) |
| [MO05](01-mecanique.md#mo05) Embrayages, freins et cliquets | Frein à bande et son levier (27 kg) ; Frein à deux sabots (21 kg) ; Roue à rochet et cliquet (7,0 kg) |
| [MO07](01-mecanique.md#mo07) Bielle, manivelle et came | Manivelle et bielle, course de 30 cm (34 kg) ; Losange de Watt (14 kg) |
| [MO08](01-mecanique.md#mo08) Ce qui se règle tout seul | Régulateur à boules (14 kg) |
| [MO09](01-mecanique.md#mo09) Un engin tenu au monde | Boulon de 20 mm et son écrou (314 g) ; Paumelle lourde à trois lames (8,6 kg) |
| [MO10](01-mecanique.md#mo10) Graisser, user, réparer | Arrache-roue à trois griffes (3,9 kg) |
| [MO11](02-travailler-la-matiere.md#mo11) Le prix du travail | Fleuret d'un mètre et masse de trois kilos (9,6 kg) ; Dix coins et leurs vingt aiguilles (6,4 kg) |
| [MO14](02-travailler-la-matiere.md#mo14) Couler au moule | Poche de coulée à main, dix kilos (8,1 kg) |
| [MO15](02-travailler-la-matiere.md#mo15) Forger, laminer, étirer, emboutir | Étampe et contre-étampe (31 kg) ; Filière à dix trous (8,6 kg) ; Cintreuse à trois rouleaux (100 kg) |
| [MO20](02-travailler-la-matiere.md#mo20) Filer, tisser et coudre à la machine | Cuve à teindre de deux cents litres (44 kg) |
| [MO27](03-deplacer-trier-commander.md#mo27) Caisses, palettes et adresses | Diable (15 kg) |
| [MO30](04-lever-creuser-batir.md#mo30) Deux engins se touchent | Crochet de remorque et son anneau (4,7 kg) ; Barre d'attelage à ressort (25 kg) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Grappin et vingt mètres de corde (4,4 kg) |
| [MO32](04-lever-creuser-batir.md#mo32) Vérins : huile, air et vis | Cric à vis de cinq tonnes (12 kg) ; Pompe à main à deux vitesses (14 kg) |
| [MO35](04-lever-creuser-batir.md#mo35) Creuser, faucher, abattre à la machine | Tarière de trente centimètres (39 kg) ; Barre de coupe de deux mètres (47 kg) |
| [MO37](05-rails-et-trains.md#mo37) Poser la voie | Levier d'aiguille à contrepoids (53 kg) ; Gabarit d'écartement (7,1 kg) |
| [MO38](05-rails-et-trains.md#mo38) Freins, attelages et rames | Attelage à vis (36 kg) ; Tampon à ressort (75 kg) |
| [MO39](05-rails-et-trains.md#mo39) Signaux et cantons | Joint isolant de rail (18 kg) |
| [MO40](05-rails-et-trains.md#mo40) Gares, lignes et horaires | Attrape-sac postal (35 kg) |
| [MO43](06-grande-industrie.md#mo43) Chaux, ciment, béton et verre | Ferraillage de dalle (94 kg) |
| [MO47](06-grande-industrie.md#mo47) Porter et garder la chaleur | Caloduc de cuivre d'un mètre (591 g) ; Vase qui laisse l'eau se dilater (14 kg) |
| [MO50](06-grande-industrie.md#mo50) Carburants du bois, du champ et du fumier | Alambic à colonne de cinquante litres (22 kg) ; Jerrican de vingt litres à bec (3,5 kg) |
| [MO56](07-vehicules.md#mo56) Pneu, suspension et direction | Ressort à boudin (2,7 kg) ; Ressort à cinq lames (27 kg) |
| [MO57](07-vehicules.md#mo57) Voitures, camions et engins de chantier | Bicyclette (14 kg) |
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Ancre de cinquante kilos (50 kg) |
| [MO77](09-cuisine-et-vivant.md#mo77) La cuisine équipée et l'auberge | Tournebroche à poids (20 kg) |
| [MO78](09-cuisine-et-vivant.md#mo78) Vergers, greffe, serres et arrosage | Greffoir et ses liens (92 g) |
| [MO80](09-cuisine-et-vivant.md#mo80) La ferme à la machine | Charrue à deux socs (155 kg) |
| [MO87](10-savoir-et-metiers.md#mo87) Cartes et arpentage | Chaîne d'arpenteur de dix mètres (1,1 kg) |
| [MO88](10-savoir-et-metiers.md#mo88) Marché, monnaie et entreprises | Balance romaine (4,7 kg) |
| [MO89](11-monde-dehors.md#mo89) Abattre un arbre, et le voir grandir | Passe-partout à deux (3,1 kg) ; Coin d'abattage en fer (1,1 kg) ; Tourne-bille (2,2 kg) ; Serpe d'élagage (576 g) ; Chaîne à grumes de cinq mètres (6,9 kg) |
| [MO90](11-monde-dehors.md#mo90) Le son du lieu | Porte-voix de tôle (1,5 kg) |
| [MO93](11-monde-dehors.md#mo93) La terre tremble | Tirant de mur et ses deux ancres (24 kg) |
| [MO94](11-monde-dehors.md#mo94) Les marées | Râteau à coquillages (2,1 kg) |

### Sur le terrain

| Lot | Schémas et poids |
|---|---|
| [MO09](01-mecanique.md#mo09) Un engin tenu au monde | Socle de grue à sceller (1,6 t) ; Couronne tournante de moulin sur galets (470 kg) ; Pont-levis à contrepoids (910 kg) ; Porte de hangar sur galets (375 kg) |
| [MO13](02-travailler-la-matiere.md#mo13) Laver et enrichir le minerai | Bassin de décantation (8,1 t) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Pylône de dix mètres (1,1 t) ; Passerelle suspendue de vingt mètres (420 kg) |
| [MO35](04-lever-creuser-batir.md#mo35) Creuser, faucher, abattre à la machine | Tête de tunnelier de trois mètres (7,1 t) |
| [MO37](05-rails-et-trains.md#mo37) Poser la voie | Voie de mine, trois mètres à 600 mm (100 kg) ; Travée de voie normale, six mètres (1,3 t) ; Aiguille à deux lames (3,8 t) ; Plaque tournante de quatre mètres (3,5 t) |
| [MO40](05-rails-et-trains.md#mo40) Gares, lignes et horaires | Élément de quai (4,6 t) |
| [MO41](05-rails-et-trains.md#mo41) Caténaire, tram et métro | Poteau et console de ligne (320 kg) |
| [MO42](06-grande-industrie.md#mo42) Coke, fonte et acier | Four à coke en ruche (23 t) ; Haut fourneau de douze mètres (93 t) ; Réchauffeur d'air à empilage (38 t) |
| [MO43](06-grande-industrie.md#mo43) Chaux, ciment, béton et verre | Bain d'étain pour le verre plat (30 t) |
| [MO44](06-grande-industrie.md#mo44) Pétrole et gaz | Four à serpentin (4,2 t) ; Torchère de douze mètres (235 kg) ; Réservoir de cinquante mètres cubes (3,0 t) |
| [MO47](06-grande-industrie.md#mo47) Porter et garder la chaleur | Cuve à pierres chaudes de quatre tonnes (6,5 t) |
| [MO50](06-grande-industrie.md#mo50) Carburants du bois, du champ et du fumier | Digesteur maçonné de deux mètres cubes (2,9 t) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Château d'eau de vingt mètres cubes (84 t) ; Filtre à sable de deux mètres carrés (5,6 t) ; Bassin où l'égout décante (17 t) |
| [MO55](06-grande-industrie.md#mo55) La pile atomique | Mur de protection, un mètre de large (9,2 t) |
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Vantail d'écluse (1,4 t) |
| [MO64](07-vehicules.md#mo64) Ballons et dirigeables | Mât d'amarrage de douze mètres (550 kg) |
| [MO65](08-espace.md#mo65) Le moteur-fusée à liquides | Pas de tir à bras (55 t) |
| [MO69](08-espace.md#mo69) S'amarrer et bâtir en orbite | Câble de deux cents mètres entre deux modules (575 kg) |
| [MO74](09-cuisine-et-vivant.md#mo74) Pain, pâtes et four | Four à pain de briques (7,2 t) |
| [MO78](09-cuisine-et-vivant.md#mo78) Vergers, greffe, serres et arrosage | Serre de douze mètres carrés (625 kg) |
| [MO79](09-cuisine-et-vivant.md#mo79) Abeilles, champignons et poissons | Bassin à truites de dix mètres cubes (6,0 t) |
| [MO91](11-monde-dehors.md#mo91) Fumées, suie et pluie acide | Cheminée d'usine de quinze mètres (28 t) |
| [MO92](11-monde-dehors.md#mo92) La terre qui glisse, l'eau qui creuse | Gabion d'un mètre cube (1,7 t) ; Mur de pierres sèches, un mètre de long (2,5 t) |

### Moule de sable

| Lot | Schémas et poids |
|---|---|
| [MO01](01-mecanique.md#mo01) Le banc d'essai et la notice animée | Poids étalon de vingt kilos (20 kg) |
| [MO03](01-mecanique.md#mo03) Des dents sous tous les angles | Roue droite de quarante-huit dents (7,6 kg) ; Renvoi d'angle de 16 et 32 dents (30 kg) |
| [MO04](01-mecanique.md#mo04) Arbres longs, paliers et cardans | Palier à chapeau (9,5 kg) ; Traversée de mur à deux paliers (25 kg) |
| [MO07](01-mecanique.md#mo07) Bielle, manivelle et came | Excentrique et sa tige (15 kg) |
| [MO11](02-travailler-la-matiere.md#mo11) Le prix du travail | Perceuse à colonne à manivelle (67 kg) |
| [MO14](02-travailler-la-matiere.md#mo14) Couler au moule | Lingotière à cinq empreintes (43 kg) |
| [MO38](05-rails-et-trains.md#mo38) Freins, attelages et rames | Distributeur et réservoir de frein (52 kg) |
| [MO41](05-rails-et-trains.md#mo41) Caténaire, tram et métro | Patin de troisième rail (10 kg) |
| [MO46](06-grande-industrie.md#mo46) Turbines | Moteur à air chaud à deux pistons (30 kg) |
| [MO47](06-grande-industrie.md#mo47) Porter et garder la chaleur | Radiateur de fonte à dix éléments (40 kg) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Pompe à bras de puits (34 kg) ; Vanne à volant de cent millimètres (28 kg) ; Regard et tampon de fonte (45 kg) ; Bouche d'incendie (69 kg) |
| [MO75](09-cuisine-et-vivant.md#mo75) Bière, vin, vinaigre et alambic | Bouchonneuse à levier (18 kg) |
| [MO77](09-cuisine-et-vivant.md#mo77) La cuisine équipée et l'auberge | Hachoir à manivelle (6,5 kg) ; Plaque de cuisson en fonte (43 kg) |
| [MO80](09-cuisine-et-vivant.md#mo80) La ferme à la machine | Abreuvoir à niveau constant (8,6 kg) |
| [MO82](10-savoir-et-metiers.md#mo82) Photo, cinéma et disques | Cuve et bacs de tirage (9,6 kg) |

### Fonderie

| Lot | Schémas et poids |
|---|---|
| [MO03](01-mecanique.md#mo03) Des dents sous tous les angles | Roue à chevrons de soixante centimètres (145 kg) |
| [MO08](01-mecanique.md#mo08) Ce qui se règle tout seul | Volant de fonte d'un mètre (300 kg) |
| [MO12](02-travailler-la-matiere.md#mo12) Broyer et cribler | Concasseur à mâchoires (785 kg) |
| [MO15](02-travailler-la-matiere.md#mo15) Forger, laminer, étirer, emboutir | Presse à friction (825 kg) |
| [MO18](02-travailler-la-matiere.md#mo18) Presser, filtrer, essorer, polir | Filtre-presse à dix plateaux (440 kg) |
| [MO21](03-deplacer-trier-commander.md#mo21) La bande transporteuse | Marche d'escalier mécanique (26 kg) |
| [MO29](03-deplacer-trier-commander.md#mo29) La chaîne de montage | Plateau tournant à six postes (550 kg) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Poulie de renvoi de soixante centimètres (80 kg) |
| [MO42](06-grande-industrie.md#mo42) Coke, fonte et acier | Lingotière de cinq cents kilos (505 kg) |
| [MO43](06-grande-industrie.md#mo43) Chaux, ciment, béton et verre | Moule à parpaings (47 kg) |
| [MO45](06-grande-industrie.md#mo45) Moteurs à essence, diesel et gaz | Diesel lent d'un cylindre, 10 kW (550 kg) |
| [MO46](06-grande-industrie.md#mo46) Turbines | Roue à augets de soixante centimètres (105 kg) ; Turbine à pales fixes (810 kg) ; Hélice de basse chute (605 kg) |
| [MO48](06-grande-industrie.md#mo48) Caoutchouc, plastiques et fibres | Mélangeur à deux cylindres (1,1 t) |
| [MO55](06-grande-industrie.md#mo55) La pile atomique | Soufflante de gaz (2,4 t) |
| [MO76](09-cuisine-et-vivant.md#mo76) Lait, huile, sucre, cacao, café et thé | Moulin à canne à trois rouleaux (695 kg) |
| [MO83](10-savoir-et-metiers.md#mo83) Papier et imprimerie | Presse à cylindre (1,3 t) ; Onduleuse à carton (955 kg) |
| [MO88](10-savoir-et-metiers.md#mo88) Marché, monnaie et entreprises | Balancier à frapper monnaie (735 kg) |

### Tour d'horloger

| Lot | Schémas et poids |
|---|---|
| [MO08](01-mecanique.md#mo08) Ce qui se règle tout seul | Compte-tours à boules et cadran (1,3 kg) |
| [MO24](03-deplacer-trier-commander.md#mo24) Peser, reconnaître et trier | Cellule et sa lampe (435 g) |
| [MO39](05-rails-et-trains.md#mo39) Signaux et cantons | Relais de voie (2,9 kg) |
| [MO45](06-grande-industrie.md#mo45) Moteurs à essence, diesel et gaz | Carburateur (950 g) ; Magnéto et bougie (1,7 kg) |
| [MO53](06-grande-industrie.md#mo53) Le courant à trois fils et les moteurs sans balais | Moteur sans balais de cinq centimètres (183 g) |
| [MO55](06-grande-industrie.md#mo55) La pile atomique | Dosimètre à fibre (18 g) |
| [MO62](07-vehicules.md#mo62) Pilote automatique et radar | Toupie gyroscopique à cardans (1,7 kg) ; Baromètre à capsule (365 g) |
| [MO66](08-espace.md#mo66) Guider une fusée | Viseur d'étoiles (790 g) |
| [MO68](08-espace.md#mo68) Vivre dans le vide | Alarme de pression (515 g) |
| [MO81](10-savoir-et-metiers.md#mo81) Écrans, tableaux et enseignes | Tube à chiffres (19 g) ; Cadran à aiguille (370 g) |
| [MO84](10-savoir-et-metiers.md#mo84) Horloges et instruments de mesure | Montre de gousset (89 g) ; Réveil à ressort (607 g) ; Pied à coulisse (71 g) |
| [MO86](10-savoir-et-metiers.md#mo86) Instruments de musique | Boîte à musique à cylindre (368 g) |
| [MO87](10-savoir-et-metiers.md#mo87) Cartes et arpentage | Sextant (705 g) |

### Taille de pierre

| Lot | Schémas et poids |
|---|---|
| [MO12](02-travailler-la-matiere.md#mo12) Broyer et cribler | Meule à bras (140 kg) ; Paire de meules de moulin (2,0 t) |
| [MO49](06-grande-industrie.md#mo49) Acides, soude et engrais | Tour d'absorption en grès (275 kg) ; Tourie de cinquante litres (9,9 kg) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Tuyau de terre cuite d'un mètre (34 kg) |
| [MO74](09-cuisine-et-vivant.md#mo74) Pain, pâtes et four | Pierre à cuire (9,2 kg) |
| [MO75](09-cuisine-et-vivant.md#mo75) Bière, vin, vinaigre et alambic | Densimètre (41 g) |
| [MO76](09-cuisine-et-vivant.md#mo76) Lait, huile, sucre, cacao, café et thé | Meule à cacao (160 kg) |
| [MO81](10-savoir-et-metiers.md#mo81) Écrans, tableaux et enseignes | Enseigne au néon d'un mètre (6,1 kg) ; Tube à image de trente centimètres (8,8 kg) |
| [MO87](10-savoir-et-metiers.md#mo87) Cartes et arpentage | Borne gravée (67 kg) |
| [MO92](11-monde-dehors.md#mo92) La terre qui glisse, l'eau qui creuse | Bloc d'enrochement de trois cents kilos (300 kg) |

### Graveuse de cartes

| Lot | Schémas et poids |
|---|---|
| [MO24](03-deplacer-trier-commander.md#mo24) Peser, reconnaître et trier | Lecteur de barres à miroir tournant (3,1 kg) |
| [MO25](03-deplacer-trier-commander.md#mo25) L'automate | Boîtier d'automate, seize entrées et huit sorties (6,6 kg) |
| [MO26](03-deplacer-trier-commander.md#mo26) Le bras | Poignée d'apprentissage (812 g) |
| [MO53](06-grande-industrie.md#mo53) Le courant à trois fils et les moteurs sans balais | Onduleur de 3 kW (12 kg) |
| [MO62](07-vehicules.md#mo62) Pilote automatique et radar | Écran rond (16 kg) |
| [MO70](08-espace.md#mo70) Satellites | Petit satellite relais (29 kg) |
| [MO81](10-savoir-et-metiers.md#mo81) Écrans, tableaux et enseignes | Panneau de soixante-quatre diodes (77 g) |
| [MO82](10-savoir-et-metiers.md#mo82) Photo, cinéma et disques | Magnétophone à bande (13 kg) |
| [MO84](10-savoir-et-metiers.md#mo84) Horloges et instruments de mesure | Compteur de radiations (1,1 kg) |

### Métier à tisser

| Lot | Schémas et poids |
|---|---|
| [MO27](03-deplacer-trier-commander.md#mo27) Caisses, palettes et adresses | Sangle à cliquet de six mètres, roulée (1,1 kg) |
| [MO54](06-grande-industrie.md#mo54) L'eau de la ville | Tuyau de toile de vingt mètres et sa lance (8,8 kg) |
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Grand-voile et ses écoutes (6,7 kg) |
| [MO61](07-vehicules.md#mo61) Le vent des pentes, le vent d'altitude et la houle | Parapente et sa sellette, pliés (7,8 kg) |
| [MO64](07-vehicules.md#mo64) Ballons et dirigeables | Enveloppe de deux mille mètres cubes, pliée (52 kg) |
| [MO67](08-espace.md#mo67) Rentrer et se poser | Parachute de vingt-cinq mètres (40 kg) |
| [MO68](08-espace.md#mo68) Vivre dans le vide | Scaphandre (47 kg) |
| [MO90](11-monde-dehors.md#mo90) Le son du lieu | Tenture de laine de trois mètres (9,0 kg) |

### Mains nues

| Lot | Schémas et poids |
|---|---|
| [MO18](02-travailler-la-matiere.md#mo18) Presser, filtrer, essorer, polir | Feuille de papier de verre (50 g) |
| [MO27](03-deplacer-trier-commander.md#mo27) Caisses, palettes et adresses | Carton ondulé de quarante centimètres (528 g) |
| [MO31](04-lever-creuser-batir.md#mo31) Câbles porteurs et remorques | Échelle de corde de six mètres, roulée (5,3 kg) |
| [MO48](06-grande-industrie.md#mo48) Caoutchouc, plastiques et fibres | Couteau et godet de saignée (776 g) |
| [MO64](07-vehicules.md#mo64) Ballons et dirigeables | Ballon-sonde (279 g) |
| [MO92](11-monde-dehors.md#mo92) La terre qui glisse, l'eau qui creuse | Fascine de saule de deux mètres (5,6 kg) |

### Presse à pneus

| Lot | Schémas et poids |
|---|---|
| [MO32](04-lever-creuser-batir.md#mo32) Vérins : huile, air et vis | Flexible tressé de deux mètres (2,1 kg) |
| [MO48](06-grande-industrie.md#mo48) Caoutchouc, plastiques et fibres | Tuyau d'arrosage de vingt mètres (5,6 kg) |
| [MO56](07-vehicules.md#mo56) Pneu, suspension et direction | Pneu de tourisme de seize pouces (8,8 kg) |
| [MO78](09-cuisine-et-vivant.md#mo78) Vergers, greffe, serres et arrosage | Ligne de goutteurs de vingt mètres (1,5 kg) |
| [MO93](11-monde-dehors.md#mo93) La terre tremble | Appui glissant de gomme et d'acier (115 kg) |

### Chantier naval

| Lot | Schémas et poids |
|---|---|
| [MO59](07-vehicules.md#mo59) Bateaux, ports et sous-marins | Bac à câble de six mètres (1,1 t) ; Péniche de vingt mètres (13 t) |
| [MO63](07-vehicules.md#mo63) Avions à moteur, hélicoptères et drones | Avion léger à deux places (280 kg) |
| [MO64](07-vehicules.md#mo64) Ballons et dirigeables | Dirigeable de trente mètres (400 kg) |

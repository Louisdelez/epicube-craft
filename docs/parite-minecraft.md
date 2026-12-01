# Parité avec Minecraft

**Objectif :** Epicube Craft fonctionne exactement comme Minecraft Java 26.3, règle par règle et chiffre par chiffre, mais dans son propre univers : japonais, cartoon, manga, anime.

On reprend les **règles et les chiffres** (vitesses, dégâts, durées, probabilités, recettes, comportements). On ne reprend jamais le code, les textures, les sons, les structures ni les noms propres de Minecraft. Chaque élément a son équivalent japonais, comme l'Abîme (Yomi), le Zénith (Takamagahara), les lanternes hitodama ou les daruma guetteurs.

La référence est le code de Minecraft Java 26.3 (sorti le 15 septembre 2026), décompilé et étudié le 1er décembre 2026.

## Où on en est

Inventaire du 1er décembre 2026 : chaque élément de Minecraft, comparé à ce qu'Epicube fait aujourd'hui.

| Domaine | Éléments | Identiques | Différents | Absents | Détail |
|---|---:|---:|---:|---:|---|
| Blocs et objets | 1 815 | 88 | 156 | 1 571 | [01-blocs-objets](parite/01-blocs-objets.md) |
| Créatures et entités | 160 | 0 | 23 | 137 | [02-creatures](parite/02-creatures.md) |
| Survie et mécaniques | 501 | 111 | 111 | 279 | [03-survie-mecaniques](parite/03-survie-mecaniques.md) |
| Monde et génération | 231 | 26 | 86 | 119 | [04-monde-generation](parite/04-monde-generation.md) |
| Logique des blocs et interface | 445 | 136 | 101 | 208 | [05-logique-interface](parite/05-logique-interface.md) |
| **Total** | **3 152** | **361 (11 %)** | **477 (15 %)** | **2 314 (73 %)** | |

« Identique » veut dire même rôle et mêmes chiffres, au thème près. « Différent » : l'élément existe mais au moins une règle ou un chiffre s'écarte (l'écart est donné dans le détail). « Absent » : rien ne joue ce rôle ; le détail propose un équivalent japonais.

Ce qui est déjà fidèle : vitesses et frottements du joueur, armes et armures, minage et Fortune, faim et saturation, courbe d'expérience, table d'enchantement, combustibles, circuits (au tick près), hauteur du monde, portails, jour de 20 minutes.

## L'ordre des chantiers

Chaque phase s'appuie sur les précédentes. Les tableaux de détail donnent, domaine par domaine, l'ordre fin des lots.

### Phase A : les fondations

Sans elles, chaque ajout coûterait trois fois plus cher ou devrait être refait.

| Lot | Contenu | État |
|---|---|---|
| A1a | Numéros de blocs sur 16 bits : 14 000 places pour de nouveaux blocs (2048 à 16383), sans renuméroter les anciens | fait (2026-12-01) |
| A1b | Une fiche de propriétés par bloc (dureté, résistance aux explosions, lumière, outil requis, inflammabilité, poussoirs) ; noms stables | fait (2026-12-01) : `shared/src/props.rs` |
| A2 | Une file unique de ticks planifiés, des mises à jour de voisins dans un ordre fixe, des ticks aléatoires par section | fait (2026-12-01) |
| A3 | Effets de statut (genre, niveau, durée) ; un seul chemin pour toutes les blessures, avec un genre de dégât ; l'état « en feu » | fait (2026-12-01) |
| A4a | Recherche de chemin (A* borné), vue, mémoire de la cible, portée de suivi, accroupi | fait (2026-12-01) : `shared/src/path.rs` |
| A4b | Une fiche par espèce de créature (en données) ; comportements par priorité, à verrous | à faire |
| A5 | Une version de génération dans chaque monde (les anciens mondes gardent leur terrain), niveau de la mer de Minecraft, graine 64 bits | repris dans E1 : ces trois choses touchent au générateur, refait en 3D en phase E ; règle posée dès maintenant : un monde sans numéro de génération est de génération 1 et garde son terrain |

### Phase B : recaler les chiffres

| Lot | Contenu | État |
|---|---|---|
| B1 | Faim, soin, Paisible, souffle, bouclier, four, outils, piles, difficulté hors JcJ | fait |
| B2 | Butins des blocs, repas en 1,6 s, expérience, flèches, lance, massue, épines, créatif, touches | fait |
| B3 | Le reste des écarts chiffrés : 8 stades de pousse, sable des âmes (déjà exact : 58 %), vitesses des créatures (reprises en D1) | fait |

### Phase C : les systèmes

| Lot | Contenu | État |
|---|---|---|
| C1 | Eau et lave fidèles : recherche de la pente (4 blocs, 2 pour la lave), sources, lave qui fige en pierre lisse ou basalte, eau qui casse torches et cultures, courant qui pousse | fait (sans le basalte, qui attend la glace bleue, ni l'eau dans les demi-blocs) |
| C2 | Blocs qui tombent en entités (sable, gravier, concrétions, enclume qui blesse), qui se cassent sur une torche | fait (sans les concrétions, ni l'enclume qui s'abîme) |
| C3 | Feu : bloc de feu, âge, propagation selon l'inflammabilité, briquet, lave qui allume, onibi (feu des âmes), corps en feu visible | fait (le corps en feu vu par les autres viendra avec les particules, F4) |
| C4 | Explosions par rayons avec la résistance de chaque bloc, exposition, dégâts et recul exacts, explosif en entité, réactions en chaîne, rien sous l'eau | fait (l'explosif amorcé reste un bloc qui luit, pas une entité qui tombe) |
| C5 | Météo et lune : pluie, orage, foudre (Raijin), neige, gel des lacs, 8 phases de lune | fait (la neige en couches et le chaudron qui se remplit sont venus en C13b) |
| C6 | Main secondaire (touche `F`) et inventaire complet (double-clic, molette, touches 1 à 9 dans les fenêtres) | fait |
| C7 | Expérience en orbes (hitodama vertes) : attirées, fusion, 7 × niveau à la mort, expérience de cuisson, d'élevage, de pêche, de commerce | fait |
| C8 | Enchantements complets : livres (makimono), les 28 enchantements manquants, enchantabilité des matières, enclume complète, meule (toishi) | fait (sans le renommage à l'enclume ; l'arbalète et ses trois enchantements attendent l'arbalète ; Élan et Rafale ont des chiffres approchés) |
| C9 | Alambic (yakuen) et potions : fioles, 20 familles, prolonger, renforcer, inverser, potions jetables et persistantes, flèches à effet | fait (les créatures n'ont pas encore d'effets durables : D1) |
| C10 | Sommeil, mort et réapparition : 5 s couché, pourcentage de dormeurs, futon cassé, rayon de réapparition, messages de mort | fait (les règles se changeront avec `/regle` en C11) |
| C11 | Règles de jeu (`/regle`, les 59 règles) et commandes complètes (sélecteurs `@`, `/heure`, `/xp`, `/titre`, `/remplir`, `/poser`, `/tableau`…) | fait (les sélecteurs sans arguments entre crochets ; les règles des systèmes absents se gardent en attendant) |
| C12 | Circuits fidèles (quasi-connectivité, poussoirs en 2 ticks, blocs collants, entrées latérales de la balance…) et nouveaux composants simples | fait (C12a, C12b) |
| C13 | Agriculture complète (lumière, humidité, canne, cactus qui pousse et pique, champignons, varech…), glace et neige qui fondent et se forment | fait (C13a lumière et cultures, C13b neige, glace et kama, C13c kombu ; la soupe et les grands champignons attendent l'agrandissement de l'atlas, en C14) |
| C14 | Élevage aux chiffres de Minecraft, abeilles (mitsubachi), ruches, miel | fait (C14a atlas, C14b élevage, C14c abeilles ; la ruche cassée ne garde pas ses abeilles dans l'objet, les bougies attendent la phase D) |
| C15 | Automatisation : lanceur karakuri (distributeur), trémie à 5 cases, artisan karakuri, rails en pente, chariots dérivés | fait (C15a lanceur, distributeur, trémie ; C15b artisan ; C15c rails en pente et rail d'éveil ; les chariots dérivés, qui portent un inventaire, viennent avec les véhicules en D3) |
| C16 | Effets restants : vie renforcée, invisibilité et lueur vues par les autres, nausée à l'écran | fait |

### Phase D : le contenu

| Lot | Contenu | État |
|---|---|---|
| D1 | Créatures : une fiche par espèce (en données), comportements par priorité (A4b), remise à niveau des 13 espèces, apparition et disparition de Minecraft (catégories, plafonds, lumière, 128/32 blocs) | en cours : apparition et disparition faites (D1a) ; fiches et comportements (D1b) |
| D2 | Entités-objets et projectiles : boules de neige, œufs, perle qui se lance, fiole d'expérience, flotteur de pêche | à faire |
| D3 | Véhicules et montures : bateaux, selle, wagonnets dérivés ; apprivoisement (chien-loup, neko, uma…) | à faire |
| D4 | Minerais et métaux : cuivre (akagane) et ses blocs qui verdissent, or, minerais bruts, blocs de stockage | à faire |
| D5 | Couleurs : 16 teintures, puis laine, tapis, verre, béton, terre cuite, lits, bougies, bannières | à faire |
| D6 | Bois et végétation : 9 essences et leurs déclinaisons, écorçage, fleurs, canne, lianes, champignons | à faire |
| D7 | Maçonnerie et roches : granite, diorite, andésite, tuf, grès, briques, murets | à faire |
| D8 | Rangement et postes de métier : coffre double, tonneau, établis spécialisés, pupitre, livres | à faire |
| D9 | Faune passive et aquatique | à faire |
| D10 | Monstres de surface et leurs variantes | à faire |
| D11 | Villages vivants (métiers par poste, niveaux, réassort, emploi du temps) et raids | à faire |
| D12 | Abîme (Yomi) complet : ses créatures, forteresse et bastion | à faire |
| D13 | Zénith et boss : Orochi, Kuraoni, cristaux, coquillages | à faire |
| D14 | Orientation : cartes (ezu), boussoles, horloge (wadokei), longue-vue | à faire |
| D15 | Océan et grottes : varech, coraux, prismarine, éponge, conduit, concrétions, géodes, sculk | à faire |
| D16 | Décoration et collection : pots, tableaux, cadres, têtes, cloche, échafaudage, disques, archéologie | à faire |
| D17 | Technique et créatif : barrière, lumière invisible, blocs de structure, œufs d'apparition | à faire |

### Phase E : le monde

| Lot | Contenu | État |
|---|---|---|
| E1 | Générateur 3D : version de génération, niveau de la mer de Minecraft, roche-mère en dégradé, graine 64 bits, bruits climatiques, courbes de relief, densité 3D interpolée, nappes locales | à faire |
| E2 | Biomes au plus proche climat, en 3D, et les familles manquantes (océans, montagnes, forêts, savane, jungle, badlands…) | à faire |
| E3 | Grottes : piliers, nouilles, ravins, biomes souterrains | à faire |
| E4 | Minerais et décoration aux distributions de Minecraft | à faire |
| E5 | Placement des structures (espacement, assemblage par pièces, terrain qui épouse) | à faire |
| E6 | Structures de surface | à faire |
| E7 | Structures souterraines et marines (sanctuaire-fort vers le Zénith, dōjō des épreuves, cité de Kurayami, palais de Ryūgū…) | à faire |
| E8 | Yomi complet (génération) | à faire |
| E9 | Zénith complet (génération, îles extérieures) | à faire |
| E10 | Types de monde (plat, grand archipel, amplifié) et bordure réglable | à faire |

### Phase F : l'interface

| Lot | Contenu | État |
|---|---|---|
| F1 | Écran de jeu : icônes d'effets dessinées, titres, liste des joueurs (`Tab`), écran de mort à boutons, voiles | à faire |
| F2 | Options et accessibilité | à faire |
| F3 | Son : catégories, atténuation, sons des grottes, musiques par contrée | à faire |
| F4 | Particules | à faire |
| F5 | Progrès (emaki des exploits) et statistiques (carnet du pèlerin) | à faire |
| F6 | Touches restantes : clic molette (pipette), `F1`, `F2`, `F11` | à faire |

Les lots s'enchaînent dans cet ordre, sans pause : chacun est codé, testé, essayé en jeu quand c'est utile, puis enregistré et envoyé.

## Suivi

Chaque lot terminé est noté ici, avec la date, et les tableaux de détail sont mis à jour.

| Date | Lot | Ce qui a changé |
|---|---|---|
| 2026-12-01 | (avant l'inventaire) | sauvegardes sûres, lave épaisse, chutes à la Minecraft, contrôle des déplacements par le serveur |
| 2026-12-01 | A1a | blocs sur 16 bits ; anciens chunks relus tels quels ; les mondes d'avant la 0.14 (en-tête VX64) se relisent de nouveau |
| 2026-12-01 | B (1) | fatigue (marcher 0, courir 0,1/bloc, saut 0,05 et 0,2, nage), soin rapide fractionnaire, Paisible, souffle de 15 s, pas de course à 6 de faim ; bouclier à 90° et usure 1 + dégâts dès 3 ; four en 10 s ; outils 59/131/250/1561/2031 ; piles de 16 (œuf, perle, seau) ; la difficulté ne règle plus les coups entre joueurs |
| 2026-12-01 | A1b | fiche de chaque bloc aux valeurs de Minecraft (110 blocs) : dureté, outil et niveau exigés (la pierre veut une pioche, la toile un sabre ou une cisaille…), lumière, résistance aux explosions, inflammabilité, réaction aux poussoirs, nom stable ; durées de minage de Minecraft, y compris sans le bon outil ; cisaille ×15 sur les feuillages et ×5 sur la fourrure, sabre ×1,5 sur les feuillages et qui fend le bambou d'un coup |
| 2026-12-01 | A2 | les voisins d'un bloc changé réagissent dans le même tick, toujours dans l'ordre ouest, est, bas, haut, nord, sud (avant : jusqu'à 5 ticks plus tard, dans un ordre au hasard) ; file de ticks planifiés (échéance, priorité, arrivée, sans doublon) : l'eau avance toutes les 5 ticks, la lave toutes les 30 (10 dans l'Abîme, où elle va à 7 blocs), le sable tombe d'un bloc toutes les 2 ticks ; 3 ticks au hasard par cube de 16 blocs et par tick (avant 2 : les plantes poussaient 1,5 fois trop lentement) |
| 2026-12-01 | A3 | les 40 effets de Minecraft (niveaux, durées, règle de cumul avec l'effet caché dessous, rythmes du poison, de la régénération, de la malédiction, faim, satiété, soin et dégâts instantanés, absorption, résistance, résistance au feu, souffle, force et faiblesse, vitesse, lenteur, hâte, fatigue, saut, chute de plume, lévitation, vision nocturne, cécité, ténèbres) ; un seul chemin pour toutes les blessures avec leur genre (armure, résistance, Protection, invulnérabilité, bouclier, recul selon les règles de Minecraft) ; la lave met le feu 15 s, le feu brûle 1 point par seconde et l'eau l'éteint ; le vide tue même en créatif ; minage 5 fois plus lent en l'air et sous l'eau ; l'enchantement de l'arme suit la charge ; les effets, la satiété, la fatigue et le souffle sont sauvegardés ; commande /effet |
| 2026-12-01 | A4a | recherche de chemin des monstres comme Minecraft (A* sur la forme réelle des blocs, estimation ×1,5, 16 cases par bloc de portée, 8 directions sans couper les coins, saut d'un bloc, chute acceptée selon la vie et la difficulté, eau et abords de la lave ×8, lave interdite, chemin vers le plus près si la cible est hors d'atteinte, refait tous les 4 à 10 ticks, 8 calculs par tick au plus) ; vue (un bloc qui arrête le corps arrête le regard) ; portée de suivi (oni 35, autres 16, ×0,8 accroupi) ; mémoire de 3 s ; la tsuchigumo ne chasse pas au soleil ; le samouraï ne tire que s'il voit |
| 2026-12-01 | B (2) | butins des blocs (feuilles : pousse 5 %, bâtons 2 %, pomme 0,5 % ; herbes : riz 12,5 % ; récoltes 1 + 3 essais à 4/7 ; braise 2 à 4 ; reiseki 4 à 5 ; tige 0 à 3 graines) ; repas en 1,6 s de clic droit tenu, à 20 % de vitesse ; expérience (cristal 2 à 5, wanyūdō 10, petit 0, Ryūjin 12 000 puis 500) ; flèches (60 blocs/s, frein de l'air, dégâts = vitesse × 2 arrondi au-dessus, critique à pleine tension, Puissance +0,5/niveau + 0,5 ; samouraï à 32 blocs/s) ; boule de feu qui met le feu 5 s ; yari 9 ; tetsubō 6 et coup plongeant 4/2/1 par bloc ; épines par pièce (1 à 5, usure 2, aussi contre les créatures) ; créatif qui ne consomme rien ; Ctrl pour courir, Maj pour s'accroupir |
| 2026-12-01 | B3 | cultures à 8 stades (riz, daikon, soja, tige de kabocha) ; les champs existants gardent leur avancée ; engrais : 2 à 5 stades, comme la poudre d'os ; tables Roblox régénérées |
| 2026-12-01 | C1 | fluides comme FlowingFluid : vers le bas d'abord (et sur les côtés si 3 sources entourent), sinon vers le trou le plus proche (4 blocs, 2 pour la lave hors de Yomi) ou partout sur sol plat ; la lave qui monte attend 4 fois plus 3 fois sur 4 ; l'eau emporte la liste `washed_away_by_fluids` en laissant les objets, la lave la brûle ; lave figée dès que l'eau la touche (obsidienne, pierre taillée), lave tombant dans l'eau → pierre lisse ; courant qui pousse joueurs et objets |
| 2026-12-01 | C2 | blocs qui tombent comme FallingBlockEntity : 2 ticks d'attente, chute libre (0,04 par tick², frein 0,98), pose ou objet à l'atterrissage, enclume qui écrase (2 par bloc au-delà du premier, 40 au plus) ; dessinés par le client |
| 2026-12-01 | C3 | feu comme FireBlock : bloc 111, âge 0 à 15, passage toutes les 30 à 39 ticks, consomption (250/300) et embrasement (jusqu'à 4 blocs au-dessus) selon les chances de la fiche et la difficulté, extinction faute de combustible, feu éternel sur la roche de Yomi, 128 blocs autour d'un joueur ; briquet, lave et boule de feu allument ; 1 point dans le feu (2 dans l'onibi) et 8 s en feu ; démo EPICUBE_DEMO=feu |
| 2026-12-01 | D1a | naissances comme NaturalSpawner : chunks à portée (17 × 17 par joueur), plafonds 70 monstres et 10 animaux pour 289 chunks, monstres à chaque tick et animaux tous les 400 ticks, trois groupes par chunk en marche aléatoire (0 à 5 blocs), genres tirés selon leur poids (100, yūrei 10 ; animaux 12, 10, 10, 8) et groupes de 4, jamais à moins de 24 blocs d'un joueur, quatre par chunk ; noir exact de Monster.isDarkEnoughToSpawn (ciel sous un tirage de 32, aucune lumière de bloc, lumière de l'instant sous un tirage de 8, 10 crans d'assombrissement sous l'orage) sur un bloc plein ; animaux sur l'herbe à plus de 8 de lumière ; troupeau à la naissance d'un chunk une fois sur dix ; disparition comme Mob.checkDespawn (128 blocs aussitôt, au-delà de 32 après 600 ticks une chance sur 800 par tick, paisible) ; calcul de lumière dix fois plus rapide (grille locale) |
| 2026-12-01 | C16 | vie renforcée (+4 points par niveau, soins jusqu'au nouveau plafond, retour à 20 quand elle finit, rangées de cœurs empilées comme Minecraft) ; invisibilité et lueur annoncées aux autres joueurs (et aux nouveaux venus) : l'invisible ne montre que son armure et ce qu'il tient, les monstres ne le repèrent qu'à 0,7 × la part d'armure portée (0,1 au moins) de leur portée ; la lueur dessine sa silhouette par-dessus tout, à travers les murs ; nausée comme GameRenderer (intensité qui monte en 7,5 s et retombe en 1 s, image tordue et tournante à 7° par tick) |
| 2026-12-01 | C15c | rails en pente comme RailState (un rail droit monte vers un rail plus haut d'un cran) ; chariot qui suit la hauteur de la pente, gravité de 0,0078125 bloc par tick² (freine qui monte, lance qui descend, fait rouler un chariot arrêté, le fait redescendre s'il manque d'élan), passage aux rails du dessus et du dessous ; ki des rails de reiseki et d'éveil qui passe les pentes, chaque genre séparément ; rail d'éveil (six lingots, deux bâtons, une lanterne hitodama) qui fait descendre le passager quand il est alimenté ; rendu incliné ; tables Roblox régénérées |
| 2026-12-01 | C15b | artisan karakuri (le crafter) : grille de 3 × 3, fabrication au front montant (4 ticks), un de chaque ingrédient, résultat éjecté par l'avant (dans un conteneur ou au sol), rien sans recette ; cases condamnées d'un clic main vide (rouvertes de même), jamais remplies ; insertion par trémie ou distributeur comme CrafterBlockEntity.canPlaceItem (case libre, ou la moins remplie du même objet) ; balance qui compte les cases pleines ou condamnées ; fenêtre avec l'aperçu du résultat |
| 2026-12-01 | C15a | lanceur karakuri (le distributeur de Minecraft, nouveau bloc) et ses usages : flèches et kunai tirés (1,1 bloc par tick, 6° de jeu), fioles lancées, seaux versés et remplis, engrais (rien de perdu si rien ne pousse), cisailles (tanuki, ruche pleine), tokkuri (eau, miel), briquet, explosif amorcé, armure enfilée par le joueur devant, chariot posé, œufs ; le distributeur karakuri ne fait plus que lâcher ou ranger ; neuf cases pour les deux, case tirée au hasard équitablement ; trémie à cinq cases qui avale une pile entière, remplit composteur et alambic et tire l'engrais d'un composteur mûr ; anciens conteneurs ramenés à leur taille ; fenêtres de neuf et de cinq cases (protocole 31) ; pièges des temples en lanceurs ; tables Roblox régénérées |
| 2026-12-01 | C14c | mitsubachi (abeille, 10 PV) : nids dans un cerisier sur vingt (forêt, plaine) avec deux ou trois abeilles, su-bako (planches et mitsuro) ; trois abeilles par ruche, 600 ticks dedans (2400 avec du nectar), sortie le jour sans pluie, miel déposé en sortant (deux une fois sur cent, cinq au plus), 400 ticks dehors avant de rentrer ; butinage d'une fleur à 5 blocs pendant 400 ticks, retour la nuit, sous la pluie ou avec le nectar, ruche cherchée à 20 blocs, 22 blocs de la ruche au plus ; cultures survolées qui poussent (1 chance sur 30 par tick, dix au plus) ; récolte d'une ruche pleine aux cisailles (trois mitsuro) ou au tokkuri (hachimitsu), abeilles furieuses sans irori à 5 blocs dessous, comme à la casse ; colère de 20 à 39 s, piqûre de 2 points et poison (10 s normal, 18 s difficile), mort dans la minute ; hachimitsu (6 points, 1,2 de satiété, 40 ticks, guérit le poison, rend le tokkuri, par 16) ; bloc de mizuame fait de quatre hachimitsu, hachimitsu en trois kuromitsu, bloc de cire ; balance qui lit le miel ; reproduction aux fleurs ; sauvegarde du monde en VX69 (les abeilles des ruches) ; modèle, bourdonnement, dessins ; tables Roblox régénérées |
| 2026-12-01 | C14b | élevage comme Animal de Minecraft : 30 s d'envie, partenaire prêt cherché à 8 blocs puis 3 s à moins de 3 blocs, 5 min de repos pour les parents, petits de 20 min (un dixième de moins par repas), petits qui suivent un parent (boîte de 8 × 4, entre 3 et 16 blocs) ; nourriture vue à 10 blocs dans l'une ou l'autre main, arrêt à 2,5 blocs, vitesses de Minecraft (1,25 cerf, 1,2 sanglier, 1,1 tanuki) ; la grue mange toutes les graines et pond toutes les 6000 à 12 000 ticks ; œuf : un petit sur 8, quatre une fois sur 32 ; le tanuki broute (1/1000 par tick, 1/50 petit) : herbe haute ou herbe du sol (selon la règle des dégâts des créatures), fourrure qui repousse, petit qui gagne une minute |
| 2026-12-01 | C14a | troisième page de l'atlas (texture de 4096 × 4096 : le jeu, les mods dessous, la suite du jeu à droite) : tuiles 2048 à 2175 pour les nouveaux blocs, icônes des nouveaux objets, 336 cases de modèles de plus |
| 2026-12-01 | C13c | kombu (varech) : il vit dans une source d'eau (l'eau reste une source pleine, ne gèle pas, ne se ramasse pas au seau), pousse par le sommet 14 % des ticks jusqu'à l'âge 25 dans une source au-dessus, tient sur un bloc plein ou un kombu, se coupe (les tiges du dessus tombent, l'eau reste), se pose dans une source avec un âge de 0 à 24 ; au fond des mers à la génération (1 à 10 tiges, sommet de 20 à 23) ; cuit, il donne le nori (1 point, 0,6 de satiété, mangé en 0,8 s) ; bloc de nori (9 nori, combustible de 4001 ticks, houe) ; tables Roblox régénérées |
| 2026-12-01 | C13b | neige en couches (1 à 8, la règle hauteur_max_neige, posée pendant les averses de neige à moins de 10 de lumière des blocs, sur le dessus des blocs pleins, pas sur la glace ; collision d'un huitième de moins ; pelle : une neige par couche ; neige sur neige) ; fonte au-dessus de 11 (neige) et 10 (glace) de lumière des blocs, eau ou rien à Yomi ; glace cassée qui laisse de l'eau ; gel des lacs loin des lanternes ; kama (chaudron) : eau 3 niveaux, lave, neige poudreuse, seaux, tokkuri et fiole d'eau, pluie 1/20 et neige 1/10, gouttes des stalactites (17,6 % eau, 5,9 % lave, 50 ticks + la hauteur), eau qui éteint (un niveau), lave qui brûle, lecture par la balance ; son d'eau versée ; tables Roblox régénérées |
| 2026-12-01 | C13a | lumière du serveur comme le moteur de Minecraft (ciel et blocs de 0 à 15, atténuation de l'eau, de la glace et des feuillages, assombrissement du ciel selon l'heure et la pluie) ; cultures, tiges, théier et bambou à 9 de lumière brute, cultures qui tombent sous 8 ; terre labourée humide de 0 à 7 (eau à 4 blocs, pluie), qui sèche puis redevient terre, croissance selon l'humidité ; pousses en deux étapes (1 sur 7, engrais 45 %) ; herbe qui meurt à l'ombre totale et s'étend à 9 de lumière (4 essais) ; engrais sur l'herbe en 128 marches au hasard ; bambou à 16 au plus, qui s'arrête dès 11 ; cactus (âge 0 à 15, trois de haut, fleur de saboten, tombe contre un bloc ou la lave, pique 1 point, détruit les objets, rentré d'un seizième) ; satokibi (canne à sucre au bord de l'eau, trois de haut, kuromitsu et washi) ; shiitake et beni-tengu-take (à l'ombre, 1 sur 25, cinq par voisinage, dans les grottes) ; tables Roblox régénérées |
| 2026-12-01 | C12b | sceau de kiri (bouton de bois, 30 ticks, une flèche l'enfonce) ; dalle de sanctuaire (plaque de pierre, êtres vivants seulement) ; plateaux de balance léger et lourd (min(n, 15), ⌈n / 10⌉) ; tansu à clochette (un cran par joueur, signal fort vers le bas) ; porte de kura qui ne s'ouvre qu'au signal ; minerai de reiseki qui s'allume au toucher et aux pas (lumière 9) et s'éteint au tick aléatoire ; les 16 instruments du bloc musical selon le bloc qui porte le tambour, tambour étouffé par un bloc posé dessus ; crochets qui sonnent quand on coupe la corde sans cisailles ; tables Roblox régénérées |
| 2026-12-01 | C12a | fils mis à jour dans le tick même (plus d'attente du battement) ; fil isolé en point ou en croix d'un clic ; priorités de Minecraft entre changements simultanés (relais vers diode −3, relais qui s'éteint −2, relais −1, balance vers diode −1) ; quasi-connexion des pistons et distributeurs ; résolution des pistons de Minecraft (douze blocs, blocs collants qui entraînent leurs voisins, mochi et mizuame qui ne collent pas ensemble, piston collant qui ramène toute la structure) ; balance : entrées de côté par toute source, lecture d'un conteneur à travers un bloc plein, lecture de l'alambic ; cible ⌈15 × (0,5 − e) / 0,5⌉ ; blocs de mochi (rebond, chute amortie, glisse) et de mizuame (colle, saut ÷ 2, chute × 0,2, glissade le long des murs) |
| 2026-12-01 | C11 | les 59 règles de jeu de Minecraft 26.3 (noms français et anglais, valeurs d'origine, gardées avec le monde) et leur effet sur ce qui existe : temps, météo, butins des blocs, créatures et entités, dégâts de noyade, chute et feu, garder l'inventaire, messages de mort, réapparition immédiate, régénération, combat entre joueurs, contrôle des déplacements, apparitions (créatures, monstres, stèles), explosifs, dégâts des créatures, perte à l'explosion selon son genre (l'explosif rend tout), ticks au hasard, rayon du feu, sources d'eau et de lave, délais des torii, entrée dans Yomi, rayon d'apparition, pourcentage de dormeurs, retour des commandes ; sélecteurs `@p @a @r @s @e` ; `/regle`, `/titre`, `/poser`, `/remplir` (creux, contour, garder, détruire), `/cloner` (masque), `/pointmonde`, `/tableau` (objectifs, scores, affichage sur le côté), `/xp` complet, `/tp` avec cibles |
| 2026-12-01 | C10 | futon comme dans Minecraft : point de réapparition dès qu'on s'y couche, sommeil la nuit (12 542 à 23 459 ticks) ou pendant l'orage, refusé avec un monstre à 8 blocs (5 en hauteur), 5 s couché, pourcentage de dormeurs (100 %), aube du lendemain et averse chassée, réveil par un coup ou `Maj`/`Échap`, pose couchée vue des autres, fondu au noir ; messages de mort selon le genre et l'auteur du dernier coup ; réapparition au futon s'il existe encore, sinon à 10 blocs du point d'apparition sur un sol sûr |
| 2026-12-01 | C9 | alambic yakuen (3 fioles, 20 s, cristal de braise = 20 infusions, infusion qui ne part que si elle change une fiole, sauvegardé avec le monde) ; tokkuri rempli à l'eau ; les 46 remèdes de Minecraft (durées 3/8 min, 1 min 30 renforcés, etc.) et leurs 20 familles, recettes de PotionBrewing (base, prolonger, renforcer, inverser) ; boire en 1,6 s ; fioles éclatantes (0,5 bloc par tick, 4 blocs, intensité 1 − d/4, eau qui éteint) et de brume (rayon 3, 30 s, ¼ de la durée, −0,5 bloc par usage) ; ya enduites (⅛) ; ingrédients japonais (reishi sur le sable des âmes, daikon doré, kabocha dorée, kuromitsu, mochi, crème de braise, œil de tsuchigumo et fermenté, larme et voile de yūrei, patte de tanuki, carapace de kappa, souffle de Ryūjin) ; l'expérience des fours se garde désormais avec le monde |
| 2026-12-01 | C8b | effets des nouveaux enchantements : protections par genre (2 par niveau contre le feu, les explosions, les projectiles), brûlure (-15 %) et recul d'explosion (-15 %) par niveau ; Affinité aquatique, Agilité aquatique (frottement et poussée vers ceux du sol), Agilité des âmes (+40,5 % et +10,5 % par niveau, usure 4 % par tick), Furtivité (+15 % par niveau), Semelle givrante (rayon 2 + niveau, glace givrée qui fond en 4 âges) ; Châtiment et Fléau (2,5 par niveau, lenteur IV), Aura de feu (4 s par niveau, aussi pour les créatures, qui brûlent désormais), Densité, Brèche, Rafale, Élan ; Frappe, Flamme, Loyauté (la lance revient), Impulsion (3 × (1 + niveau) / 4 blocs par tick, dans l'eau ou sous la pluie), Canalisation (foudre pendant l'orage) ; Chance de la mer (poissons 85 − n, objets 10 − 2n, trésors 5 + 2n), Appât (−5 s par niveau) ; malédictions du lien et de disparition |
| 2026-12-01 | C8a | les 43 enchantements de Minecraft (poids, niveaux, prix minimal et maximal, prix d'enclume, trésors, malédictions, ensembles exclusifs), rangés sur 16 bits par objet sans changer les anciennes sauvegardes ; enchantabilité des matières ; tirage de l'autel exact (prix des trois offres, niveau modifié de ±15 %, enchantements possibles par fourchette, suivants tant que 50 tire sous le niveau) ; livre (washi de bambou + cuir), makimono, bibliothèque de Minecraft (trois livres) ; enclume de Minecraft (réparation par la matière, fusion, makimono à moitié prix, passages qui renchérissent, « trop cher » à 40, usure de l'enclume à l'usage et en tombant) ; meule toishi (ôte tout sauf les malédictions, rend l'expérience, réunit deux objets) ; makimono dans les coffres, à la pêche (5 % de trésors : arc et canne enchantés au niveau 30, makimono) et chez le prêtre (Raccommodage) |
| 2026-12-01 | C7 | expérience en orbes comme ExperienceOrb : tailles 2477 à 1, chute (0,03), frein (0,98, 0,588 au sol), attraction vers le joueur le plus proche à 8 blocs (1 − d/8)² × 0,1, vie de 6 000 ticks, fusion à l'apparition et chaque seconde (une paire sur 40), une orbe prise tous les 2 ticks, Raccommodage au hasard parmi les objets abîmés (2 par point, main gauche comprise) ; mort : 7 par niveau, 100 au plus ; orbes des créatures, minerais, naissances (1 à 7), pêche (1 à 6), échanges (3 à 6), fours (valeurs des recettes, rendues quand on retire la sortie ou qu'on casse le four) ; hitodama vertes dessinées et animées par le client |
| 2026-12-01 | C6 | main gauche (case de l'inventaire, sauvegardée, perdue à la mort, vue des autres et dans sa main) ; `F` échange les mains ; clic droit de la main droite puis de la gauche (pose, repas, bouclier, arc, armure) ; flèches de la main gauche d'abord ; ramassage dans la pile tenue puis la main gauche ; dans les fenêtres : touches 1 à 9 et `F` sur une case, `Q`/`Ctrl+Q` pour jeter, double-clic qui rassemble (piles entamées d'abord), pile glissée partagée (égal, un par case, pile pleine en créatif), clic molette en créatif ; bouclier en `Maj`+clic vers la main gauche ; croix vers le bas à la manette |
| 2026-12-01 | C5 | météo comme ServerLevel : pluie 12 000 à 24 000 ticks puis 12 000 à 180 000 de répit, orage 3 600 à 15 600 puis 12 000 à 180 000, fondu de 5 s, sauvegardée avec le monde ; pluie à ciel ouvert seulement, neige au froid, rien au désert ; ciel terni (jour × (1 − 5/16) par la pluie et l'orage), astres voilés ; foudre 1/100 000 par chunk (5 points, 8 s de feu, feux au sol) ; gel de l'eau par les bords dans le froid ; la pluie éteint feux et créatures en feu ; le sommeil compte un jour et chasse l'averse ; 8 phases de lune ; commande /meteo ; son de pluie et de tonnerre fabriqués par le programme |
| 2026-12-01 | C4 | explosions comme ServerExplosion : 1 352 rayons, force r × (0,7 à 1,3), perte (résistance + 0,3) × 0,3 + 0,225 par pas de 0,3 ; dégâts ((i² + i) / 2) × 7 × 2r + 1 et recul selon la part à découvert ; butin 1 fois sur r ; explosif touché amorcé (0,5 à 1,5 s) ; rien sous l'eau ; futon hors de la surface avec le feu |

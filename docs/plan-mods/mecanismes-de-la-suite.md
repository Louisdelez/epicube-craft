# Ce que font vraiment les extensions de Create

> Chaque famille de vrais mécanismes trouvée dans la suite, et le lot qui la prend. ★ marque une idée rare. Retour au
> [plan](../plan-mods.md) ; la liste mod par mod est dans [la suite Create](suite-create.md).

**Comment on les a lues.** Sur Modrinth : le titre, le résumé, et la page quand le résumé ne suffisait pas. Sur CurseForge : le titre et le
résumé, et vingt-six projets sur GitHub. Une première règle de mots clés se trompait de classe 26 fois sur 100 et de verdict 12 fois ; tout
ce qu'elle avait classé a donc été relu à la main. Ce qui reste d'erreurs n'a pas été mesuré.

## Les mécanismes lus sur Modrinth

### Rotation

- **Sécurités d'arbre** → [MO05](01-mecanique.md#mo05) : goupille qui casse, embrayages de surcharge et centrifuge, roue libre, frein
  (create-connected) ; ★ cliquet, variateur continu (create-aeronautics-gadgets-and-gizmos).
- **Garder l'élan** → [RN41](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05), [MO08](01-mecanique.md#mo08) : volant,
  palier à inertie (create-connected, create-bits-n-bobs, create-dreams-and-desires) ; ★ ressort que l'on remonte, catapulte
  (create-springs) ; ★ moteur remonté à la clé (get-creative) ; ★ poids levé puis redescendu, avec jauges (create-physical-batteries).
- **Changer de vitesse ou de sens** → [MO03](01-mecanique.md#mo03), [MO06](01-mecanique.md#mo06) : couronne intérieure, vis sans fin
  (gears-n-kinetics) ; ★ différentiel, train planétaire, pignons coniques, arbres coaxiaux, frein qui chauffe (petrols-parts) ; ★ boîte R,
  N, 1 à 4 (create-compact_transmission) ; dix rapports réglables (create-aeronautics-compact-gearshift).
- **Porter le mouvement loin** → [MO04](01-mecanique.md#mo04), [RN41](../plan-realisme-astral/04-machines.md) : chaîne entre pignons
  éloignés (create-bits-n-bobs) ; boîte à faces fermées (create-connected, create-ca) ; ★ arbre flexible, pignon fou
  (create-additional-logistics) ; ★ joint homocinétique (clockwork-additions) ; ★ renvoi et chaîne dans un seul bloc (create-neatworks) ; ★
  câble entre deux points (wirelessstress).
- **Force des bêtes et des gens** → [RN42](../plan-realisme-astral/04-machines.md), [MO11](02-travailler-la-matiere.md#mo11),
  [RV45](../plan-realisme-astral/06-vivant.md) : ★ manège à cheval (create-horse-power) ; ★ tapis de course (create-biotech,
  createtreadmill) ; ★ pédales et guidon (clockwork-additions) ; manivelle électrique (mi-hand-crank-power) ; voile de moulin en planches
  (create-wooden-sails).
- **Limites vraies** → [MO04](01-mecanique.md#mo04), [MO10](01-mecanique.md#mo10), [RN42](../plan-realisme-astral/04-machines.md) : ★ couple
  maximal selon la matière (greate, create-more-cogwheels) ; ★ couple plus fort en charge qu'à vide (create-reactive-stress-crs) ; ★ usure,
  dents cassées, rouille (create-wear-tear) ; ★ moulins et roues à réparer (create-limited) ; ★ arbre nu qui blesse, carter qui protège
  (create-dangerous-shafts).

### Énergie

- **Produire et porter le courant** → [MO53](06-grande-industrie.md#mo53), [RN51](../plan-realisme-astral/04-machines.md),
  [RN58](../plan-realisme-astral/04-machines.md), [RN52](../plan-realisme-astral/04-machines.md) : moteur, alternateur, laminoir à fil,
  câbles, batterie (createaddition, create-new-age, power-grid) ; ★ câble enroulé sur une corde entre deux engins (create-aero-cables).
- **Vrai réseau** → [RN58](../plan-realisme-astral/04-machines.md), [MO53](06-grande-industrie.md#mo53) : ★ loi d'Ohm, chute de tension,
  surcharge, transformateur, rhéostat, disjoncteur, fusible, terre (power-grid) ; ★ délestage par priorité, goulottes
  (create-graphs-power) ; ★ limite par client (create-networking) ; lampes à diodes (create-power-grid-leds).
- **Haute tension** → [MO53](06-grande-industrie.md#mo53), [RN58](../plan-realisme-astral/04-machines.md),
  [RN49](../plan-realisme-astral/04-machines.md) : ★ triphasé, synchroscope, disjoncteur à gaz, huile de transformateur, noyau feuilleté,
  perche de monteur, pince ampèremétrique (create-electro-energetics) ; ★ fils par section normalisée, cuivre ou aluminium
  (gauged-a-wire-addon).
- **Machines électriques en pièces** → [MO53](06-grande-industrie.md#mo53), [RN51](../plan-realisme-astral/04-machines.md) : ★ collecteur,
  bobinages, inducteur (power-grid, createaddition) ; ★ régulateur à pile de carbone, pile à la pomme de terre (power-grid) ; ★ moteurs qui
  se partagent la charge (create-smart-electric-motor).
- **Moteurs à combustion** → [MO45](06-grande-industrie.md#mo45), [RN57](../plan-realisme-astral/04-machines.md) : diesel petit à géant,
  turbo, silencieux (create-diesel-generators) ; V4, bicylindre, point mort (create-simulated-additions) ; moteur poussé
  (portable-engine-overdrive) ; ★ essence : plus de tours, moins de couple (create-diesel-generators-gasoline) ; ★ groupe auxiliaire de
  démarrage (create-apu).
- **Vapeur** → [RN47](../plan-realisme-astral/04-machines.md), [MO46](06-grande-industrie.md#mo46) : tuyaux, machine à volant en bronze,
  fonte ou acier (create-steam-powered) ; ★ turbine à étages (create-crowns) ; ★ turbine hydraulique, compresseur et éjecteur à vapeur
  (create-turbines) ; ★ vapeur calculée par tables (formicapi) ; foyer maçonné (create-furnaces).
- **Chaleur** → [MO47](06-grande-industrie.md#mo47), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md) : tuyaux de chaleur, panneaux
  thermiques (create-new-age) ; ★ moteur Stirling (create-dreams-and-desires, create-clockwork, create-propulsion-simulated,
  create-mechanical-drive) ; ★ masse chaude qui stocke (create-heat) ; ★ chaleur menée par conduits, avec jauges
  (create-sulfuric-resonance) ; ★ échangeur à lave (create-lava-superheating) ; ★ machines qui réchauffent le corps (create-cold-sweat).
- **Carburants** → [MO44](06-grande-industrie.md#mo44), [MO50](06-grande-industrie.md#mo50) : pompe à balancier, colonne à distiller,
  éthanol, biodiesel (create-diesel-generators) ; brûleur à liquide (createaddition, create-liquid-fuel, liquid-burner) ; ★ cuve qui explose
  selon le volume et le liquide (create-exploded).
- **Soleil, vent, eau** → [MO47](06-grande-industrie.md#mo47), [RN42](../plan-realisme-astral/04-machines.md),
  [RN54](../plan-realisme-astral/04-machines.md), [MO61](07-vehicules.md#mo61) : ★ tour solaire à miroirs, sel fondu, geyser à turbine,
  panneaux au-dessus des cultures (create-solar-punk) ; ★ éolienne qui s'oriente, pales réglables (create-twistermill) ; ★ rendement selon
  le lieu (create-picky-wheels) ; ★ roue à eau de toute forme (create-water-wheel-bearing) ; ★ roue à aubes montée sur un bateau
  (create-crossflow).
- **Gaz et biomasse** → [MO50](06-grande-industrie.md#mo50), [MO32](04-lever-creuser-batir.md#mo32) : air comprimé comme force
  (compressedcreativity, create-clockwork) ; ★ électrolyse, pile à combustible, gazéifieur, biocharbon, bassin d'algues (create-solar-punk).
- **Nucléaire civil** → [MO55](06-grande-industrie.md#mo55) : réacteur, caloporteur, radioactivité (createnuclear, create-new-age) ; ★ cœur
  barre par barre, bore, caloduc (create-nuclear-industry) ; ★ enrichissement, cœur fondu (create-crowns) ; ★ filière entière à eau
  pressurisée (create-split-the-atom).
- **Fumées et pollution** → [MO91](11-monde-dehors.md#mo91), [RN46](../plan-realisme-astral/04-machines.md) : ★ air mesuré, pot catalytique,
  plomb et chlore (destroy) ; ★ cheminée haute, dépoussiéreur électrostatique, laveur, boues (create-smog) ; ★ pollution par zone, cultures
  touchées (create-air-quality) ; ★ filtre à particules (create-solar-punk).

### Commande

- **Électronique à construire** → [MO51](06-grande-industrie.md#mo51), [MO53](06-grande-industrie.md#mo53) : ★ triodes, thyratrons,
  transistors, circuit gravé à l'acide (power-grid) ; ★ trente composants qui chauffent (cee-voltworks) ; ★ circuit entier réduit en puce
  (create-power-chip) ; cartes à portes logiques (create-circuit-board, mired).
- **Histoire du calcul** → [MO85](10-savoir-et-metiers.md#mo85) : ★ machine de Pascal, relais, mémoire à tores, silicium
  (create-computer-ages) ; ★ cartes perforées, table traçante, tube cathodique (power-grid) ; ★ centre de données et chaleur des serveurs
  (create-dataforge).
- **Capter** → [MO25](03-deplacer-trier-commander.md#mo25), [RP51](../plan-realisme-astral/08-savoir-et-progression.md),
  [RP52](../plan-realisme-astral/08-savoir-et-progression.md) : présence (create-proximity) ; seuil d'angle (enhanced-threshold-switch) ; ★
  lidar (create-propulsion-simulated) ; ★ lumière : miroir, lentille, polariseur (create-optical) ; ★ choc à seuil (create-sensors) ; ★
  fumée, alarme à feu tournant (create-alerted) ; ★ baromètre, hygromètre, pluviomètre (create-avionics) ; anémomètre, prévision
  (aeronautics-winds-and-weather).
- **Asservir** → [MO25](03-deplacer-trier-commander.md#mo25), [MO62](07-vehicules.md#mo62) : servomoteur (power-grid, createaddition) ;
  cadrans logiques, compteur (extra-gauges) ; ★ centrale inertielle, boucle d'asservissement (control-craft) ; ★ zéro et butées réglables
  (create-vs-engineering) ; oscillateur, impulsions (create-signalworks).
- **Piloter** → [MO62](07-vehicules.md#mo62) : manette (create-tweaked-controllers, create-aeroworks) ; câbles de commande
  (drive-by-wire-sable) ; manche, gaz (create-aeronautics-compact-controls, create-tilting-controls) ; ★ siège ou casque qui suit le regard
  (aero-reformation, get-creative) ; ★ poussée répartie entre moteurs (create-flight-control) ; ★ tube de Pitot, calculateur
  (cc-my-peripheral-extender) ; ★ volants que la main tourne (createimmersivity).
- **Pilote automatique** → [MO62](07-vehicules.md#mo62) : réseau de nœuds (create-aeronautics-gadgets-and-gizmos) ; vers un point ou une
  cible radar (create-autonavigation, coordboard) ; ★ poursuite de cible, siège stabilisé (aeronautics-joy-of-creation) ; ★ programme de vol
  par blocs (create-aeronet).
- **Programmer** → [MO25](03-deplacer-trier-commander.md#mo25) : nœuds visuels, bus, commande numérique (create-schematic-compute) ; pupitre
  à ordinateur (cc-aeroworks) ; ascenseur suivi par ordinateur (ccliftlink) ; ★ fonctions appelées par radio (create-restone-funktions) ; ★
  pantin animé (cccbridge) ; automates de spectacle (cc-showtime).
- **Surveiller** → [MO81](10-savoir-et-metiers.md#mo81), [MO02](01-mecanique.md#mo02),
  [RC34](../plan-realisme-astral/05-parole-et-societe.md) : salle de commande (create-factory-controller) ; courbes et alarmes
  (create-graphs-power) ; ★ bilan d'effort d'un réseau d'arbres (kinetic-lens) ; ★ débit réel par machine (create-satisfied) ; ★ tablette
  domotique (redstone-link-tablet) ; ★ antennes à portée et fréquence (create-radionautics) ; ★ sirène câblée fil par fil (create-alarm).
- **Accès et rue** → [MO40](05-rails-et-trains.md#mo40), [RC29](../plan-realisme-astral/05-parole-et-societe.md) : carte signée
  (create-misc-and-things, numismatics) ; ★ billet à usage unique, portillon (create-security-program) ; ★ barrage laser, badge
  (create-security) ; ★ feux de circulation, panneau à diodes (moretraffic).
- **Se repérer** → [MO87](10-savoir-et-metiers.md#mo87) : ★ sextant, chronomètre, cadran solaire, carte à la main
  (starnavcelestial-navigation) ; ★ planche qui note la route (aeronautics-calibrated) ; engin suivi sur la carte (find-my-blimp).

### Trains

- **Voies** → [MO37](05-rails-et-trains.md#mo37), [MO41](05-rails-et-trains.md#mo41) : écartements, monorail (create-steam-n-rails) ; pont
  tournant (create-train-parts) ; ★ deux écartements, caténaire à contrepoids (neokuayue) ; ★ voie à trois rails (create-dual-gauge-track) ;
  ★ voie posée sur un mécanisme (movable-tracks, contraptionrails) ; ★ dérailleur de sécurité (moretraffic) ; ★ grande vitesse, sustentation
  magnétique (create-accelerate).
- **Vapeur sur rail** → [MO38](05-rails-et-trains.md#mo38), [RN55](../plan-realisme-astral/04-machines.md),
  [RN47](../plan-realisme-astral/04-machines.md) : ★ embiellage, bogies de un à six essieux (blocks-bogies) ; ★ foyer, soupape, chargeur de
  charbon, attelage à vis (loconautics).
- **Traction électrique** → [MO41](05-rails-et-trains.md#mo41) : ★ caténaire, pantographe, soufflet, bogie articulé (create-train-parts) ;
  consoles, isolateurs (create-pantographs-and-wires, create-electro-energetics) ; ★ pantographe qui se lève selon la ligne
  (create-directional-pantographs) ; ★ trolleybus à crans et rhéostat (create-trolleybus-parts).
- **Physique du train** → [MO38](05-rails-et-trains.md#mo38) : ★ déraillement, butoir, élan (interactive) ; ★ charge par essieu, choc
  (neokuayue) ; ★ accélération selon wagons et pente (create-realism) ; ★ roulement, effort de traction, vitesse en courbe, frein à main
  (create-train-physics-reloaded).
- **Signaux** → [MO39](05-rails-et-trains.md#mo39) : sémaphore, attelage commandé (create-steam-n-rails) ; passage à niveau
  (expandingtechnologies) ; signal avancé (create-immersive-signals) ; ★ trois aspects, enclenchement, demi-barrière
  (create-realistic-railway) ; ★ cantons mobiles (railway-evolution) ; ★ limites de vitesse (create-railway-additions, tramways,
  create-coasters) ; ★ poste d'aiguillage, arrêt automatique à l'allemande et européen (create-managed-railways).
- **Exploiter la ligne** → [MO40](05-rails-et-trains.md#mo40) : itinéraires, afficheurs (create-railways-navigator) ; carte vivante
  (create-track-map) ; ★ graphique espace-temps, conflits prévus (create-dispatcher) ; ★ horaires à conditions (create-advanced-schedules) ;
  ★ ligne nommée (create-routes) ; ★ gare fermée pour travaux (create-maintenance-control) ; ★ clé de train (create-who-touched-my-train) ;
  ★ train porté par un train (create-trains-on-trains) ; compte à rebours (create-departure-timer).
- **Voyageurs** → [MO40](05-rails-et-trains.md#mo40) : portes sûres (create-trainutilities) ; arrêt annoncé (create-tram-additions,
  tramways) ; régulateur, caisse à tickets (railways-additions) ; ★ portes du bon côté (create-railway-operations) ; ★ portes palières
  (create-metrosubway-lines, create-platform-details) ; ★ annonces parlées (create-train-announcements) ; ★ pluie tenue dehors
  (create-rain-fix).
- **Feux, bruit, vue** → [MO38](05-rails-et-trains.md#mo38), [MO90](11-monde-dehors.md#mo90) : ★ feux selon le sens (create-train-lights) ;
  ★ chant de l'onduleur (createtraincontrol, create-vvvf-simulator) ; ★ vue qui penche en courbe (create-train-perspective).

### Machines

- **Atelier** → [MO16](02-travailler-la-matiere.md#mo16), [MO15](02-travailler-la-matiere.md#mo15),
  [MO18](02-travailler-la-matiere.md#mo18) : presse hydraulique, multimètre (create-dreams-and-desires) ; sablage, teinture, gel
  (create-dragons-plus) ; ★ ponceuse, tour, cintreuse, marteau-pilon, vide (create-vintage-improvements) ; abrasifs
  (create-sandpaper-overhaul) ; ★ soudage par friction (create-springs) ; ★ tour à copier, fraiseuse numérique (create-odds-n-ends) ; ★
  portique en tronçons (create-extended-gantries).
- **Forer** → [RM41](../plan-realisme-astral/07-monde.md), [MO35](04-lever-creuser-batir.md#mo35) : têtes de dureté
  (create-more-drill-heads) ; têtes assemblées, gisement qui s'épuise (create-rns) ; ★ excavatrice à godets, injection en puits
  (resourceful-refinement) ; ★ fouille asséchée (create-drill-drain) ; ★ foreuse à modules (create-adsdrills-ore-nodes) ; ★ trépan qui
  chauffe, lubrifiants (create-ore-deposits).
- **Trouver le minerai** → [RM36](../plan-realisme-astral/07-monde.md), [MO93](11-monde-dehors.md#mo93) : ★ marteau, échos, sismogramme
  (create-geo-resonance) ; ★ affleurement qui trahit le gisement (deepdrilling, create-reautomated-traces).
- **Trier** → [MO13](02-travailler-la-matiere.md#mo13), [MO12](02-travailler-la-matiere.md#mo12), [MO91](11-monde-dehors.md#mo91) : tamis à
  mailles (create-sifting) ; batée, pilon, scie à main (create-handcrafted) ; ★ fer tiré du déblai par aimant (magnetization) ; ★
  incinérateur, torchage, crépine (create-delete-and-repeat) ; ramasseur rotatif (protons-additions).
- **Verre, fil, papier** → [MO43](06-grande-industrie.md#mo43), [MO20](02-travailler-la-matiere.md#mo20),
  [MO83](10-savoir-et-metiers.md#mo83) : ★ filière, verre soufflé, fibres de verre et de carbone (destroy) ; ★ papeterie
  (create-paper-line) ; ★ coton filé, tricoté, teint (create-cotton) ; ★ métier à cartes perforées (create-odds-n-ends) ; ★ machine à
  coudre, patrons (cfcm).
- **Caoutchouc, plastique, silicium** → [MO48](06-grande-industrie.md#mo48), [MO51](06-grande-industrie.md#mo51) : ★ saignée des arbres,
  presse (create-rubberworks) ; ★ schiste, granulés, imprimante en volume (create_plastics) ; ★ cristal tiré, scié, gravé
  (create-computer-ages) ; filière du silicium (sillyworks).
- **À la main** → [MO11](02-travailler-la-matiere.md#mo11), [RV45](../plan-realisme-astral/06-vivant.md),
  [RP47](../plan-realisme-astral/08-savoir-et-progression.md) : ★ marteau et pierre de forge, mortier, meule attelée (manual-labour) ; ★
  postes tenus par un ouvrier (create-villager-labor) ; ★ outils usés refondus (create-salvage).

### Chimie et métaux

- **Fonderie** → [MO14](02-travailler-la-matiere.md#mo14), [MO42](06-grande-industrie.md#mo42) : alliages (create-alloyed) ; métaux fondus,
  moules, laitier (create-molten-metals) ; haut-fourneau, récupérateur de chaleur, cokerie (tfmg-community-edition) ; creuset, table de
  coulée, mortier réfractaire (create-metallurgy) ; or et argent alliés (create-more-additions).
- **Aluminium et titane** → [MO49](06-grande-industrie.md#mo49) : ★ bauxite, soude, électrolyse, bain recyclé à 90 % (create-geology,
  create-tfmg-industry) ; ★ titane, acides, dosage en moles (create-geology).
- **Chimie calculée** → [MO49](06-grande-industrie.md#mo49), [RS22](../plan-realisme-astral/03-matieres-et-chaleur.md) : ★ réactions par
  molécules, cuve, distillation, colorimètre (destroy) ; centrifugeuse (create-estrogen) ; ★ flaque toxique à ramasser (chemistry-plus) ;
  sodium qui réagit à l'eau (na-sodium).
- **Raffinage et acides** → [MO44](06-grande-industrie.md#mo44), [MO49](06-grande-industrie.md#mo49), [MO48](06-grande-industrie.md#mo48),
  [MO43](06-grande-industrie.md#mo43) : ★ torchère, asphalte, béton armé, lithium (tfmg-community-edition) ; ★ dessalage, vide,
  désulfuration (create-petrochem) ; ★ soufre, acide sulfurique, décapage (create-sulfuric-resonance) ; ★ viscose, éponge
  (clean-n-cleanse) ; ★ colle de sabots (create-horse-glue).
- **Pharmacie** → [RV50](../plan-realisme-astral/06-vivant.md), [RV52](../plan-realisme-astral/06-vivant.md) : ★ extraction, cristallisoir,
  presse à comprimés, enrobage, perfusion (create-big-pharma).
- **Roches et terres** → [RM32](../plan-realisme-astral/07-monde.md), [MO43](06-grande-industrie.md#mo43) : ★ minéraux vrais, chaux vive et
  éteinte (create-geography) ; ★ strates, gisements géants (create-geology) ; ★ faïence, grès, porcelaine, kaolin (on-ancient-ground-core) ;
  ★ briques broyées dans l'argile réfractaire (tfc-kaolinite-killer).
- **Cristaux, aimants, surfaces** → [MO51](06-grande-industrie.md#mo51), [MO10](01-mecanique.md#mo10),
  [RN51](../plan-realisme-astral/04-machines.md) : ★ presse à diamant (create-high-pressure) ; ★ patine du cuivre (create_oxidized,
  create-oxidation) ; ★ cristaux qui poussent (create-crystallized) ; ★ aimants samarium et néodyme, gaz nobles (magnetization) ; ★ zinc
  contre la rouille (create-galvanized).

### Fluides

- **Écoulement vrai** → [RN45](../plan-realisme-astral/04-machines.md), [RN46](../plan-realisme-astral/04-machines.md),
  [MO32](04-lever-creuser-batir.md#mo32) : ★ gaz chauds, buse, échangeur (create-clockwork) ; débitmètre, robinet (createfluidlogistic) ; ★
  pression et hauteur (create-pipes-n-physics) ; ★ épurateur de CO2 (create-compact_transmission) ; ★ gaines d'air (create-air-ducts) ; ★
  presse, moteur et foreuse hydrauliques (createhydraulics).
- **Tuyaux souples** → [MO32](04-lever-creuser-batir.md#mo32), [MO44](06-grande-industrie.md#mo44), [MO54](06-grande-industrie.md#mo54) : ★
  ravitaillement entre deux bateaux (vs-logistics) ; ★ pompe de station-service (create-western-pump) ; ★ enrouleur, raccord rapide, lance
  (simulated-hoses, create-powertrain).
- **Eau de ville** → [MO54](06-grande-industrie.md#mo54) : puits (create-wells) ; ★ filtre à sable (sandfilter) ; ★ égouts, regards,
  phosphate (create-sewers-n-systems) ; ★ pompe, dévidoir et lance à incendie (create-firefighting-additions).

### Logistique

- **Colis** → [MO27](03-deplacer-trier-commander.md#mo27), [MO28](03-deplacer-trier-commander.md#mo28) : liquides en bocaux
  (create_factory_logistics) ; tri selon le contenu (createadvlogistics) ; ★ bouteilles et batteries en colis (repackaged) ; ★ manifeste,
  bon de commande (create-meta-logistics) ; ★ droits par personne (create-access-denied, create-shared-access) ; ★ stock demandé à un autre
  réseau (create-transit).
- **Convoyeurs** → [MO21](03-deplacer-trier-commander.md#mo21) : escalier mécanique, trottoir roulant (escalated) ; ★ virage à rouleaux
  coniques (create-more-conveyor, create-toolworks) ; vertical, au mur, au plafond (create-more-vertical-additions,
  create-vertical-chain-conveyors) ; casiers (create-item-drawers) ; ★ palette qui porte un bloc entier (create-sulfuric-resonance) ; ★
  coffres suspendus (create-chain-chests).
- **Tubes et vis** → [MO23](03-deplacer-trier-commander.md#mo23), [MO22](03-deplacer-trier-commander.md#mo22) : ★ tube pneumatique,
  aiguillage, vanne, capteur de bouchon (petrols-parts, createoverpressure, create-neatworks, create-pipes) ; ★ vis souple à grain
  (simulated-hoses).
- **Livrer par l'air et l'eau** → [MO27](03-deplacer-trier-commander.md#mo27), [MO63](07-vehicules.md#mo63), [MO59](07-vehicules.md#mo59) :
  drone (create-mobile-packages) ; ★ ligne de dirigeables, file d'attente, transpondeur (create-aeronautics-automated-logistics) ; ★ colis
  de bouée en bouée (create-beyond-the-belt) ; ★ drone à horaire et points de passage (create-bumblebot).

### Véhicules

- **Voler** → [MO63](07-vehicules.md#mo63), [MO64](07-vehicules.md#mo64), [MO61](07-vehicules.md#mo61) : ballon, hélices, treuil
  (create-aeronautics, create-clockwork) ; gouvernes, gyroscope, roue à réaction (create-clockwork, create-aeroworks) ; ★ portance au carré
  de la vitesse (create-aeronautics-lift-patch) ; ★ soufflerie d'essai (aeronauticswind-tunnel) ; ★ arbre et renvoi dans l'aile
  (create-wings-plus) ; ★ ballon gonflé à la main (aeronautics-joy-of-creation).
- **Pousser** → [MO63](07-vehicules.md#mo63), [MO46](06-grande-industrie.md#mo46) : propulseurs, petits jets (create-propulsion-simulated) ;
  ★ turboréacteur en pièces, postcombustion, inverseur (aeroengine) ; ★ carburéacteurs (create-aero-stuff).
- **Équilibre** → [MO01](01-mecanique.md#mo01), [MO62](07-vehicules.md#mo62) : ★ centre de masse, forces, tension des cordes
  (better_contraption_diagram) ; ★ contrôle avant vol (aeronautics-preflight-checklist) ; lest (create-weighted-copycats) ; ★ cardan
  stabilisé (create-stabilized, create-tilting-controls) ; ★ poids du chargement (create-weighted-items).
- **Sur et sous l'eau** → [MO59](07-vehicules.md#mo59), [MO60](07-vehicules.md#mo60), [MO94](11-monde-dehors.md#mo94) : voiles, gouvernail,
  ancre, ★ ballasts, sas, sonar (create-deep-seas) ; ★ vent réel, houle, marée, ris, quille (aeronautics-winds-and-weather) ; roue à aubes,
  pont élévateur (create-lift-n-load) ; ★ pression par paliers (sable-water-pressure) ; ★ flottaison par la coque (aero-ship-buoyancy).
- **S'amarrer** → [MO31](04-lever-creuser-batir.md#mo31), [MO69](08-espace.md#mo69) : ★ amarre lancée
  (create-aeronautics-throwable-rope-connector, throwrope) ; ★ raccord qui passe rotation et liquides (create-docking-connectors-plus,
  createsableoptimization, pushed-docking) ; ★ quai magnétique, électroaimant (magnetization).
- **Rouler, marcher** → [MO56](07-vehicules.md#mo56), [MO58](07-vehicules.md#mo58), [MO57](07-vehicules.md#mo57) : ★ chenilles, suspension,
  jambe oléopneumatique (trackwork) ; voiture : boîte, direction (create-aeronautics-carworks) ; jerrycan, jauge (junkyard-utils) ; ★
  crabots, barres de torsion (create-mechanical-drive) ; ★ pneus géants (big-tires) ; ★ rotule, vérin, démarreur (create-powertrain) ; ★
  portière, capot (cars-deco) ; ★ jambes : hanche, pied, ressort (create-walking-steel).
- **Cordes et câbles** → [MO31](04-lever-creuser-batir.md#mo31) : corde à grimper (create-aeronautics-climbable-rope) ; grappin
  (create-grappling-hooks) ; ★ treuil qui freine, remorque (create-tow-haul) ; ★ tyrolienne (create-aeronautics-gadgets-and-gizmos,
  create-plunger) ; ★ télésiège, télécabine (create-lift-lines, ropeways, create-cablecars) ; ★ canon à neige, dameuse (ropeways).
- **Manèges** → [MO38](05-rails-et-trains.md#mo38) : ★ chaîne de montée, boucles, sauts (create-coasters-simulated) ; ★ moteur linéaire,
  freins de voie (coasters-engineered) ; ★ luge sur rail (create-cablecars) ; capsule dans un tube à air (hypertube).
- **Chantier et choc** → [MO30](04-lever-creuser-batir.md#mo30), [MO35](04-lever-creuser-batir.md#mo35), [MO09](01-mecanique.md#mo09) :
  glissière de grue (linear-bearing) ; souffle qui pousse (sable_beyond) ; ★ vérin à ciseaux, pince
  (create-aeronautics-gadgets-and-gizmos) ; ★ casse selon vitesse, masse et matière (sable-destructive) ; ★ charrue, rouleau compresseur
  (createaeroploughroll) ; ★ rivet posé de biais (the-rivets).

### Espace

- **Fusée** → [MO65](08-espace.md#mo65), [MO66](08-espace.md#mo66), [MO52](06-grande-industrie.md#mo52) : construite et collée
  (northstar-redux) ; étage largable, bras de flexible, sonde (create-cosmonautics) ; ★ air liquide, injecteur, tuyère, turbopompe,
  enregistreur (creating-space) ; moteurs connus (create-rockets) ; astres lointains (create-orrery).
- **Vivre sans air** → [MO68](08-espace.md#mo68), [MO72](08-espace.md#mo72) : ★ sas, joint d'oxygène, télescope, glacière
  (create-northstar) ; ★ pression selon l'altitude, sons étouffés (endless-gravity) ; ★ sonde d'expérience (aero-science-program) ; ★ air de
  cabine, fuite, satellites (orbital-mechanics).

### Cuisine et ferme

- **Lait et soja** → [MO76](09-cuisine-et-vivant.md#mo76) : fromage affiné (create-bitterballen, create-cheese) ; ★ petit-lait, ricotta,
  suif, viande séchée (create-food) ; ★ tofu (tofu-create) ; ★ lait concentré (create-condensed-milk).
- **Boissons** → [MO75](09-cuisine-et-vivant.md#mo75), [MO76](09-cuisine-et-vivant.md#mo76) : vin en cave (create-winery) ; café
  (create-cafe) ; jus (create-drinks-vidtdm, create-vinery) ; soda au gaz (create-isaacs-creative-additions, create-soda-pop,
  create-cola-factory) ; ★ alambic réglé (create-alcohol-industry) ; embouteillage (create-lemonmates).
- **Sucre, sel, chocolat** → [MO76](09-cuisine-et-vivant.md#mo76), [RM34](../plan-realisme-astral/07-monde.md) : fève, beurre, poudre
  (create-confectionery) ; noix (create-garnished) ; fontaine (create-chocolate-fountain) ; ★ sel, salaison (create-the-salt) ; ★ sucrerie
  de betterave (create-gravlax).
- **Cuire et garder** → [MO77](09-cuisine-et-vivant.md#mo77), [MO74](09-cuisine-et-vivant.md#mo74), [MO52](06-grande-industrie.md#mo52),
  [RV39](../plan-realisme-astral/06-vivant.md) : trancheuse (slice-and-dice) ; sandwich par couches (some-assembly-required) ; friteuse,
  panure (create-bitterballen, create-ratatouille-fried-delights) ; ★ broche verticale (createdoener) ; viande hachée
  (create-chicken-nuggets) ; four tandoor (arproddelight) ; soupe au robinet (create-all-the-soup-as-you-go) ; vieillissement, pourriture
  (petrolpark) ; ★ chambre froide (freeze-create) ; ★ recettes à découvrir, carnet (create-pop).
- **Champs et bêtes** → [MO80](09-cuisine-et-vivant.md#mo80), [MO78](09-cuisine-et-vivant.md#mo78) : moissonneuse, filet traîné
  (create-integrated-farming) ; batteuse, irrigation, compost, biogaz (create-ratatouille) ; couveuse (createegg-production) ; serre réglée
  (create-garden, create-cultivation-craft-community-edition) ; ★ tabac (create-tobacconery) ; ★ touche du poisson captée
  (create-fishing-bobber-detector).

### Plans et commerce

- **Bâtir d'après un plan** → [MO36](04-lever-creuser-batir.md#mo36) : plan répété en avançant (create-pattern-schematics) ; image du plan
  (create-blueprinted) ; ★ matières mêlées par proportions (create-shuffle-filter, create-randomize-filters) ; ★ pose tous les N mètres
  (create-interval-filter) ; ballast en couches (create-copycats-roller) ; ★ réglages et câbles gardés (create-better-schematics).
- **Construire, démonter, prévoir** → [MO36](04-lever-creuser-batir.md#mo36), [MO29](03-deplacer-trier-commander.md#mo29),
  [MO28](03-deplacer-trier-commander.md#mo28) : ★ cale sèche qui bâtit un engin (valkyrien-warpeace) ; ★ tuyau tracé seul
  (create-pipe-connector) ; ★ schéma de production (create-diagram) ; ★ démontage, matières rendues (create-dismantle).
- **Monnaie et banque** → [MO88](10-savoir-et-metiers.md#mo88), [RC40](../plan-realisme-astral/05-parole-et-societe.md) : compte, terminal,
  distributeur (numismatics) ; chèques (create-currency-shops) ; caisse, livre des ventes (create-additional-logistics) ; ★ frappe, billets
  (create-numismatics-crafting, create-mintage) ; ★ banque à réserve réelle (create-networking, create-cannon-2).
- **Marché** → [MO88](10-savoir-et-metiers.md#mo88) : ★ relevé des prix (create-stock-market) ; ★ contrats de transport
  (aeronautics-delivery-quests) ; ★ villages acheteurs (create-commerce) ; ★ salle des ventes (create-hammer-bid) ; ★ permis de vendre
  (permitted) ; ★ prêts, récession (create-kontor) ; ★ ouvriers trop poussés (create-labor-rush).

### Sons, corps, bâtiment

- **Sons** → [MO86](10-savoir-et-metiers.md#mo86), [MO90](11-monde-dehors.md#mo90) : ★ orgue à tuyaux, accord (create-sound-of-steam,
  create-sound-of-steam-tuning-wrench) ; ★ étouffement, réverbération (create-harmonics) ; disque gravé (create-custom-discs) ; ★ klaxons à
  effet Doppler (create-horns-n-whistles) ; ★ instruments joués par machine (createpolyphony) ; ★ gramophone à arbre (get-creative) ; ★
  orgue de Barbarie (create-odds-n-ends) ; paroles affichées (netmusic-display).
- **Corps et habits** → [MO60](07-vehicules.md#mo60), [RV47](../plan-realisme-astral/06-vivant.md),
  [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md) : ★ air pauvre, bouteille, lampe témoin (thick-air, create-air-forge,
  air-adcreate, copper-lungs, createbacktank-expansion) ; ★ température du corps (create-thermantics, legendary-survival-addon) ; bracelet
  d'état (create-pipboy) ; ★ parapluie, crème solaire (origins-accessibilities) ; ★ habits en petits blocs (suit-yourself) ; outils à air
  comprimé (create-pneumatic-equipment).
- **Bâtiment et jeu** → [MO01](01-mecanique.md#mo01), [RP41](../plan-realisme-astral/08-savoir-et-progression.md) : pistolet à peinture
  (resourceful-refinement, create_cc) ; ★ planches clouées, truelle (create-carpentry) ; lampe réglable (create-ddcl) ; lumière portée
  (create-dynamic-lights) ; ★ terrain d'essai (create-building-dimension) ; ★ rotations ralenties à l'écran (createsoftmotion) ; ★ lentilles
  sales, graissage (create-danger-close) ; nombres au clavier (create-no-scroll).

## Ce que CurseForge ajoute

Ni Create ni les extensions de Modrinth n'ont ces mécanismes.

- **Une industrie entière** → [MO42](06-grande-industrie.md#mo42), [MO44](06-grande-industrie.md#mo44), [MO53](06-grande-industrie.md#mo53),
  [RM39](../plan-realisme-astral/07-monde.md) (prompt-critical), d'après sa page GitHub : mine de charbon à grisou, ventilée, qui peut
  exploser ou se noyer, monte-charge ; air chaud, convertisseur, four à arc ; relais de protection, courbe de charge du jour, groupe de
  secours ; forage avec venue de gaz et tête de puits ; conduites raclées et protégées de la rouille ; chlore, méthanol ; consignation des
  machines, permis de travail. Chaque grosse machine est à sa taille réelle, montée étape par étape d'après son plan, avec la matière que le
  joueur apporte.
- **Arbres** → [MO04](01-mecanique.md#mo04), [MO05](01-mecanique.md#mo05), [MO03](01-mecanique.md#mo03),
  [RN42](../plan-realisme-astral/04-machines.md) : cardans entre deux engins mobiles (create-cardan-shafts) ; entraînement par aimants à
  travers une paroi (create-magnetic-shafts) ; réseau surchargé qui ralentit au lieu de s'arrêter (create-dynamic-stress) ; plusieurs bêtes
  au même manège (create-horse-power-together-strong) ; engrenages géants (giant-cogwheels-huge-gears-for-create).
- **Moteurs** → [MO45](06-grande-industrie.md#mo45), [MO47](06-grande-industrie.md#mo47), [MO50](06-grande-industrie.md#mo50) : moteur monté
  pièce à pièce, allumage, Wankel (create-engine-engineer) ; démarreur à air comprimé (create-tfmg-air-starter-addon) ; Stirling solaire
  (create-solarworks) ; moteur à pétrole brut, panneaux suiveurs (create-crude-power) ; essence de bois (create-glass-gasoline).
- **Froid et chaud** → [MO52](06-grande-industrie.md#mo52), [RN56](../plan-realisme-astral/04-machines.md),
  [MO47](06-grande-industrie.md#mo47), [RS25](../plan-realisme-astral/03-matieres-et-chaleur.md) : chambre froide, compresseur, détendeur
  (create-frostworks) ; chaufferie, pression, radiateurs (create-boiler-room) ; pièce fermée à thermostat (electric-climate-control) ; ville
  au grand froid (the-winter-rescue-frosted-heart) ; petites chaleurs additionnées (boiler-heat).
- **Eau, vent, sous-sol** → [RN42](../plan-realisme-astral/04-machines.md), [MO61](07-vehicules.md#mo61),
  [MO47](06-grande-industrie.md#mo47), [MO46](06-grande-industrie.md#mo46) : roue selon la hauteur de chute (create-real-water-wheel) ;
  moulins trop serrés qui se gênent (create-kinetic-interference) ; géothermie (create-geothermal) ; air comprimé en réserve (create-caes) ;
  gaz naturel foré (create-big-dig) ; panneau solaire qui se replie (aeronautics-blocks).
- **Courant** → [MO53](06-grande-industrie.md#mo53), [RN58](../plan-realisme-astral/04-machines.md),
  [RN52](../plan-realisme-astral/04-machines.md), [RN49](../plan-realisme-astral/04-machines.md) : tableau, disjoncteurs et prises d'un
  logement (cee-home-power) ; armoire électrique câblée à la main (create-electriccraft) ; haute tension, four à arc
  (create-high-voltage-electrification) ; chemins de câbles (create-power-grid-utilities) ; câble sous-marin, boîte à fusibles
  (create-advanced-electricity-technology-addon) ; pile à radio-isotope (create-electrical-bits-n-extras) ; accumulateur portatif
  (create-portable-addition) ; courant dans l'eau (create-water-on-electrical).
- **Atome** → [MO55](06-grande-industrie.md#mo55) : combustible complet, fumées filtrées (realistic-create) ; fusion magnétique
  (create-power-grid-magnetic-reactors) ; accélérateur de particules (create-particle-worcks).
- **Terrassement** → [MO35](04-lever-creuser-batir.md#mo35), [MO22](03-deplacer-trier-commander.md#mo22),
  [MO43](06-grande-industrie.md#mo43) : godets, tunnelier, vrais tas, crible (create-excavate) ; godet, lame, benne
  (create-construction-site) ; tunnelier conduit qui revêt et pose la voie (create-tunnel-boring-machine) ; béton armé coulé en coffrage
  (create-masonry-hydraulic-cement) ; pieux battus (create-tremorworks) ; foreuse géante bâtie (create-colossal-structure) ; sonde sismique,
  méthane (create-subterranean-geodes) ; forage profond (create-deepcore).
- **Bois et pierre** → [MO89](11-monde-dehors.md#mo89), [MO11](02-travailler-la-matiere.md#mo11) : arbre entaillé, scié, qui tombe
  (sable-trees-physics-tree-felling) ; scie à grumes, écorceuse (create-mechanical-forestry) ; outils primitifs (primitive-forestry) ; bloc
  creusé petit bout par petit bout (immersive-blocks) ; bloc débité en petits cubes (chiseledblocks-create).
- **Chaînes de montage** → [MO29](03-deplacer-trier-commander.md#mo29), [MO26](03-deplacer-trier-commander.md#mo26) : voiture montée pièce
  par pièce (create-vehicle-factory-immersive-vehicles-addon) ; branches, boucles, réunions (graph-assembly) ; chaque pièce envoyée au bon
  poste (create-modular-assembly) ; rails linéaires à vis (create-linear-engineering) ; résultat selon la vitesse (create-recipe-need-rpm) ;
  scie à plusieurs formes (create-extended) ; presses réunies en une géante (create-massive-machines).
- **Procédés rares** → [MO13](02-travailler-la-matiere.md#mo13), [MO83](10-savoir-et-metiers.md#mo83),
  [MO20](02-travailler-la-matiere.md#mo20), [MO84](10-savoir-et-metiers.md#mo84), [MO34](04-lever-creuser-batir.md#mo34),
  [MO40](05-rails-et-trains.md#mo40) : ultrasons, cavitation, brouillard fin (create-oscillation) ; presse à journaux au plomb
  (dokidoki-times) ; tissage, rideaux, auvents (create-textile-works) ; horloge de clocher (create-tower-clock) ; ascenseur en boucle
  continue (create-paternoster) ; pince de grue (create-universal-grabber) ; porte tambour (create-revolving-doors) ; porte monumentale
  (create-souls-mechanisms).
- **Matières** → [MO43](06-grande-industrie.md#mo43), [MO14](02-travailler-la-matiere.md#mo14), [MO51](06-grande-industrie.md#mo51),
  [MO49](06-grande-industrie.md#mo49) : verre qui refroidit sur le tapis, tension cachée, recuit (create-annealed) ; creuset à induction,
  coulée centrifuge (create-kinetic-metallurgy-alloy-casting) ; acier de cémentation (kragnoths-creative-engineering) ; four à soufflet à la
  main (create-primitive) ; moules refroidis (create-cooling-fan) ; air séparé, 118 éléments (create-atomworks) ; catalyseurs, polymères
  (tfmg-process-industries) ; vrais gisements (fundamentals) ; minéraux de zinc (create-zinc-minerals) ; gallium (gallium-engineering).
- **Eau** → [MO59](07-vehicules.md#mo59), [MO54](06-grande-industrie.md#mo54), [RN45](../plan-realisme-astral/04-machines.md) : écluses
  (locks-and-dams) ; vis, chapelet, noria, aqueduc (create-aquaeductus) ; égouts et station d'épuration (cisternworks) ; plan d'eau fini que
  l'on pompe (create-flood-pulley) ; eau et lave en volume (create-gpufluid).
- **Gaz et cuves** → [RN46](../plan-realisme-astral/04-machines.md), [RS24](../plan-realisme-astral/03-matieres-et-chaleur.md),
  [MO23](03-deplacer-trier-commander.md#mo23) : pièce close, oxygène, étouffement (potatobuildworldatmospheric) ; clapet, détendeur,
  manomètre (create-crafted-beginning) ; bras pipetteur, vanne à trois voies (create-copper-dynamics) ; fûts normalisés
  (universal-fuel-fluid-barrels) ; cuve de forme libre (create-irregular-tanks) ; repères sur les tuyaux (create-pipe-signs).
- **Entrepôt** → [MO28](03-deplacer-trier-commander.md#mo28), [MO22](03-deplacer-trier-commander.md#mo22) : grue de rayonnage sur rail,
  palettes (create-wareworks) ; robots à palettes, filmeuse (create-pallet-bots) ; chariots sans rail (creatfactoryfloor) ; vrac : vis,
  silo, doseur (create-bulk-logistics) ; élévateur à godets (create-buckets) ; descente par gravité (create-downhill).
- **Flux** → [MO21](03-deplacer-trier-commander.md#mo21), [MO24](03-deplacer-trier-commander.md#mo24),
  [MO26](03-deplacer-trier-commander.md#mo26) : chaîne entre navire et quai (create-sable-chain-conveyors) ; bras programmé
  (create-sequenced-mechanical-arm) ; tri selon la température (create-terrafirmacraft-thermal-filter) ; colis bloqués rattrapés
  (create-rescue-frogport) ; banc d'essai des filtres (create-filter-inspector).
- **Voies ferrées** → [MO37](05-rails-et-trains.md#mo37), [MO41](05-rails-et-trains.md#mo41) : tunnels, ponts et viaducs entre deux points
  (create-surveyor) ; voie à tout angle (create-optimized-rails) ; voies parallèles d'un geste (create-parallel-tracks) ; voie noyée dans la
  rue (create-track-covers) ; remblai sous les rampes (create-copycat-slopes) ; troisième rail (create-third-rail-systems) ; fil rigide de
  tunnel (create-spanish-cantilever-for-pantographs-wires) ; chaîne de montée, culbuteur (create-chain-rail).
- **Trains** → [MO38](05-rails-et-trains.md#mo38), [MO41](05-rails-et-trains.md#mo41) : sections neutres, sous-stations
  (electric-train-create-addon) ; traction selon la tension (create-power-grid-x-loconautics) ; onduleur à fréquence variable
  (power-grid-railway-experiments) ; caisse qui penche en courbe (create-neigezug) ; navette sans conducteur
  (createautomated-people-mover-systems) ; wagon à vrac (create-dynamic-trains) ; roues menées par un arbre (create-train-transmission-vs) ;
  train blindé (create-armored-rails) ; sifflets à cordon (create-train-whistles).
- **Service des trains** → [MO40](05-rails-et-trains.md#mo40) : habitants qui prennent le train (minecolonies-transit-networks) ; train qui
  va se ravitailler (create-fluid-freight) ; train appelé pour un colis (create-mail-rail) ; train dessiné puis monté
  (create-train-workshop).
- **Mer** → [MO59](07-vehicules.md#mo59), [MO94](11-monde-dehors.md#mo94) : compartiments étanches, voie d'eau, gîte, pompage
  (create-high-seas) ; houle, déferlantes (sablewaves) ; hélice à pas variable (create-propeller) ; épaves relevées
  (create-brass-submarines-deep-sea-salvage).
- **Air** → [MO63](07-vehicules.md#mo63), [MO64](07-vehicules.md#mo64), [MO61](07-vehicules.md#mo61) : dirigeable à hydrogène
  (create-high-skies) ; portance selon la forme (real-areodynamic) ; pales montées une à une (create-modular-propellers) ; balisage, manche
  à air (create-airspace) ; hangar, guidage (create-garage-hangars-spaceports-for-aeronautics) ; verrière (kanopy) ; béquilles
  (create-aeronautics-landing-legs) ; horaires de vol (create-airship-timetable) ; fumigènes
  (smoke-trails-for-create-aeronautics-sable-colored-exhaust-airshow-smoke) ; cerf-volant (create-kites).
- **Accident et secours** → [MO63](07-vehicules.md#mo63), [MO30](04-lever-creuser-batir.md#mo30) : siège éjectable, catapulte à vapeur
  (skydeck) ; largage sous parachute (create-airdrop) ; morceau arraché qui tombe vraiment (world-splitter-for-sable) ; épave, feu
  (aeronautics-better-crash) ; ancrage contre la tornade (create-intercept) ; réparation (create-repairer) ; équipage engagé
  (create-aeronautic-crew).
- **Route** → [MO56](07-vehicules.md#mo56), [MO57](07-vehicules.md#mo57) : boue, pneus à pression réglable (create-aeronauticsthrough-mud) ;
  vélo et moto électriques, borne (create-e-bikes-and-more) ; contact, jauges, plaque, amendes (aguy1gs-cars-stuffs) ; suspension à air
  (create-pneumatic-suspension) ; tracteur, remorques (create-vanilla-integration) ; roues qui vont de côté (aeronautics-mecanumwheels) ;
  cyclomoteur (mopeds) ; planche à roulettes (skatee) ; produit antidérapant (unslipium).
- **Charge réelle** → [MO09](01-mecanique.md#mo09), [MO56](07-vehicules.md#mo56) : couple selon la masse (dynamic-wheel-load) ; pivot qui
  peine (create-aeronautics-bearing-load) ; poids des passagers (create-mob-gravity).
- **Bêtes, jambes, câbles** → [RV45](../plan-realisme-astral/06-vivant.md), [MO58](07-vehicules.md#mo58),
  [MO31](04-lever-creuser-batir.md#mo31) : charrette attelée (create-animal-harness) ; jambe à piston (let-it-walk-walker-pistons) ;
  passerelle entre engins (create-let-it-walk-trailers) ; ascenseur en tous sens (create-turbolifts) ; échelle de corde
  (create-aeronautic-rope-ladder) ; toile tendue (cover-up) ; péniche remorquée (little-contraptions) ; manège à sièges tournants
  (coasters-fourth-dimension) ; accélération ressentie (coasters-immersion).
- **Commander** → [MO85](10-savoir-et-metiers.md#mo85), [MO25](03-deplacer-trier-commander.md#mo25),
  [RC26](../plan-realisme-astral/05-parole-et-societe.md) : tambour à ergots, minuterie à cames (create-cams-drums) ; miroirs, prismes, four
  solaire (create-refraction-optics) ; télégraphe à bras (create-optical-telegraph) ; diodes en matrice, sept segments (more-diodes) ;
  barrière levante (barrier-gates) ; pupitre de manège (create-simulated-coaster-kart-controller).
- **Ordinateur, radio, robots** → [MO25](03-deplacer-trier-commander.md#mo25), [MO36](04-lever-creuser-batir.md#mo36),
  [RC34](../plan-realisme-astral/05-parole-et-societe.md) : ordinateur monté pièce par pièce (dreamcraft-networks-computers) ; serveurs,
  télévision (create-advanced-computer-technic) ; téléphone (create-connection, create-pocket-link-phone-tablet) ; appareil conçu soi-même
  (create-power-extras) ; broches programmables (cpg-pinout) ; image par câble (vista-aero) ; robot à bande perforée
  (create-programmable-pals) ; robot à modules (create-neobots) ; radio propre à chaque engin (create-fieldwork).
- **Instruments** → [MO62](07-vehicules.md#mo62), [MO81](10-savoir-et-metiers.md#mo81),
  [RP54](../plan-realisme-astral/08-savoir-et-progression.md) : radioaltimètre, horizon artificiel (aeronautics-fly-by-instruments) ; sonar
  qui dessine le fond (create-echo-radars) ; affichage tête haute (omni-display) ; compteur kilométrique (create-aeronautics-odometer).
- **Dessiner et mesurer** → [MO01](01-mecanique.md#mo01), [MO36](04-lever-creuser-batir.md#mo36), [MO87](10-savoir-et-metiers.md#mo87) :
  réseau calculé et essayé avant de bâtir (engineers-logbook) ; dessin assisté (mcad) ; coque d'après quelques mesures
  (shipwrightcogworks) ; tracé de route (create-roadworks) ; mètre ruban (buildtape) ; plan projeté à l'échelle (blueprint-overlay) ; plan
  guidé, pièce vérifiée (create-easy-builds) ; bâti couche par couche (mc3dprint) ; pierre taillée sur place
  (create-schematicannon-auto-cutting) ; usine planifiée (next-planer) ; tâches au mur (create-visible-clipboard).
- **Cultures** → [MO78](09-cuisine-et-vivant.md#mo78), [RV40](../plan-realisme-astral/06-vivant.md) : sol qui se fatigue, fumier
  (createcozyfarm) ; croisements, hérédité (cog-cultivar) ; hors sol (create-hydroponics) ; tuyaux percés (create-irrigation) ; eau qui
  n'arrose que la terre voisine (adjacent-hydration) ; chariot semeur (modular-carts) ; huile de palme (sawit-indonesia-maju-sejahtera).
- **Bêtes et pêche** → [MO79](09-cuisine-et-vivant.md#mo79), [MO80](09-cuisine-et-vivant.md#mo80),
  [RV44](../plan-realisme-astral/06-vivant.md) : ruches et colonies suivies (create-beekeeping) ; bétail transporté (create-rancher) ;
  caravane de bêtes (knot-your-average-lasso-better-leads) ; lasso (create-hogtied) ; casier, nasse, harpon (create-fishery-industry).
- **Cuisine et commerce** → [MO77](09-cuisine-et-vivant.md#mo77), [MO88](10-savoir-et-metiers.md#mo88),
  [RV48](../plan-realisme-astral/06-vivant.md) : cuisine geste par geste (kaleidoscope-interactive-kitchen) ; levure, étiquettes
  (create-holiday) ; conserves (create-let-them-eat-goo) ; bras à la poêle (create-arm-made-cuisine) ; consigne des bouteilles
  (kaucja-deposit) ; clients à l'étal (create-villager-commerce) ; médailles frappées (create-minted) ; moteur à pièces
  (slot-motor-for-create).
- **Corps** → [MO60](07-vehicules.md#mo60), [RV47](../plan-realisme-astral/06-vivant.md), [RV52](../plan-realisme-astral/06-vivant.md) :
  mélanges de gaz, paliers de décompression (create-deep-diving) ; prothèses (create-kinetic-cybernetics-and-prosthetics) ; exosquelette en
  pièces (create-sophisticated-exoskeleton-by-antoinerutil) ; fatigue (torpor) ; lampe frontale à carburant (better-cave-miner) ; caméra
  thermique (thermal) ; gilet à plaques (modern-warfare-cubed-equipment) ; harnais d'engin (create-aeronautics-harness) ; palmes
  (create-copper-flippers-addon) ; habits en série (create-apparel).
- **Gestes** → [MO11](02-travailler-la-matiere.md#mo11), [MO15](02-travailler-la-matiere.md#mo15), [MO10](01-mecanique.md#mo10) : objet
  saisi et tourné à deux mains (sablehold-an-aim-formerly-contraption-combat) ; lame forgée au marteau (dreamcraft-networks-bladesmithing) ;
  perceuse à manivelle (create-handheld) ; escalade, endurance (knuckle-grip) ; glace pilée (isepick) ; outil qui se patine
  (aged-copper-gear).
- **Ville et secours** → [MO54](06-grande-industrie.md#mo54), [MO88](10-savoir-et-metiers.md#mo88) : exercice d'évacuation (minefire) ;
  signes vitaux suivis au mur (create-lifeline) ; tribunal (create-law-and-order) ; contrôle des papiers (bureu) ; employés
  (create-employees) ; parc d'attractions (create-theme-park-additions).
- **Images et sons** → [MO82](10-savoir-et-metiers.md#mo82), [MO86](10-savoir-et-metiers.md#mo86), [MO85](10-savoir-et-metiers.md#mo85) :
  harmonographe (create-harmonograph) ; zootrope (create-zoetrope) ; postes à lampes qui grillent (create-raido) ; studio d'enregistrement
  (wapiticraft-toolkit) ; scène, projecteurs, régie (create-shining-stage) ; feux d'artifice réglés par arbre (create-dust-powder) ; mur du
  son (aeronautics-sound-barrier) ; appareil photo (exposure-create-recipes) ; texte lu à voix haute (speaker-api) ; tableau peint
  (artistimo) ; sonnette (quantums-doorbell).
- **Monde, ciel, jeux** → [RM31](../plan-realisme-astral/07-monde.md), [MO67](08-espace.md#mo67), [MO70](08-espace.md#mo70) : saisons, neige
  qui fond (living-would) ; feux qui s'éteignent (daddys-finite-flames) ; nature qui regagne les ruines (mossbound-moss) ; drapeaux au vent
  (flagworks) ; guirlandes (fairy-lights-reborn) ; vraies orbites (create-universal) ; monde rond (round-earth) ; ciel photographié
  (create-astrophotography) ; ailettes de retour (create-grid-fins) ; âges techniques (create-ages) ; billard (pool-table-create-compat) ;
  fléchettes (darts) ; échecs (table-top-craft-neoforge-port-unofficial) ; hockey (blocky-juniors-hockey-league-bjhl).

## Les armes

Canons, missiles, blindages et munitions sont hors du plan, sauf avis contraire à la [décision 8](decisions.md#d8). Leurs noms restent dans
la liste complète.

## De bonnes idées, irréelles telles quelles

- Réacteur dorsal → paramoteur, planeur, parachute. Bras dorsaux, implants → exosquelette, prothèses. Ouvriers et animaux mécaniques →
  robots à batterie et pince.
- Filon sans fin, laser qui crée du minerai → forage carotté, gisement fini. Œufs, cuir ou viande sans bête → poulailler, toile enduite,
  viande cultivée.
- Véhicules tout faits → véhicule construit pièce par pièce. Voies générées entre villages → vraies lignes tirées des cartes. Images
  flottantes → écran ou maquette.

## Ce qui reste douteux

- Aucun verdict ne vient du code. Pour CurseForge, 26 projets seulement ont été lus sur GitHub ; les autres, sur titre et résumé.
- Promesses à vérifier avant de s'en servir : create-excavate, create-deep-diving, create-construction-site, create-roadworks,
  create-rancher, create-downhill, create-ages, create-cardan-shafts, create-base-defense-addon, create-power-grid-magnetic-reactors,
  create-water-on-electrical, realistic-create.
- Résumés trop vagues, classés « deja » faute de détail ; un mécanisme peut s'y cacher : create-fluid (1,1 million de téléchargements),
  create-the-kitchen-must-grow, create-buffers-and-beams-overhauled, create-more-machines, create-overdrive-addon,
  create-reacting-reactions, create-kinetic, create-expanded-logistics, create-belts-n-pieces.
- Même doute côté Modrinth : create-gearbound, create-biomass, create-fanta, material-ascension, experium-mod.
- create-broken-bad (2,6 millions) est un laboratoire de drogue : écarté. Ses gestes de chimie serviraient à une pharmacie. Les bombes
  nucléaires et les obus à gaz toxique sont écartés aussi.
- absolute-kinematics n'apporte que rotule et charnière, let-it-walk que des jambes déjà vues (create-walking-steel) : « deja ».

# Ce que sont devenus les 260 lots du premier plan

> Le premier plan a été écrit à la mi-décembre, avant que le jeu ne reçoive la Terre habitée, l'Astral et le vrai système scientifique. Cette table dit où en est chacun de ses lots au commit `811a6e69` et quel lot du [plan d'aujourd'hui](../plan-realisme-astral.md) le reprend. Les numéros de cette page ne valent que pour elle : le plan d'aujourd'hui a ses propres numéros, qui commencent après ceux-ci.

| État | Lots | Ce que cela veut dire |
|---|---|---|
| fait | 14 | le jeu fait ce que le lot demandait |
| fait autrement | 28 | le jeu sert le même but par un autre moyen que celui du lot |
| en partie | 119 | une part existe ; le reste est repris par le lot indiqué |
| reste à faire | 52 | rien n'existe encore ; repris par le lot indiqué |
| sans objet | 7 | une décision prise depuis l'a rendu inutile |
| non relu | 40 | chimie et métallurgie : voir le plan de la science |
| **total** | **260** | |

« Où le voir dans le jeu » donne un seul endroit du code, le premier relevé ; ce n'est pas toute la preuve. L'état de chaque lot a été relevé par lecture du code, sans lancer le jeu.

## Le monde Astral (A1 à A30)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| A1 | Un côté astral par monde de surface | fait autrement | `shared/src/terre.rs:19` | — |
| A2 | Orbes et brumes | en partie | `server/src/astral.rs:109` | A37 |
| A3 | Terrain partagé | fait autrement | `server/src/lib.rs:8046` | A35 |
| A4 | Questions sur le monde | en partie | `shared/src/terre.rs:436` | A36 |
| A5 | Le sceau | en partie | `server/src/world.rs:1377` | A31 |
| A6 | Porte des gestes | en partie | `server/src/astral.rs:167` | A33 |
| A7 | Passage sur place | en partie | `server/src/astral.rs:143` | A34 |
| A8 | Décor des deux côtés | reste à faire | — | A35 |
| A9 | Réalité et filtre | en partie | `shared/src/fictif.rs:11` | A32 |
| A10 | Naissances par côté | en partie | `server/src/naissance_terre.rs:4` | A38 |
| A11 | Colonisation | fait autrement | `server/src/bourgs.rs:291` | — |
| A12 | Conversions et invocations | en partie | `server/src/meteo.rs:348` | A32 |
| A13 | Vie astrale | fait autrement | `server/src/astral.rs:206` | — |
| A14 | La vasque | reste à faire | — | A39 |
| A15 | Entrée et retour | reste à faire | — | A40 |
| A16 | Mort astrale | reste à faire | — | A41 |
| A17 | Portes | reste à faire | — | A42 |
| A18 | Dérive | reste à faire | — | A43 |
| A19 | Portails | sans objet | — | A48, A47 |
| A20 | Combat et compagnie | en partie | `server/src/lib.rs:2847` | A37 |
| A21 | Raids réels | sans objet | — | — |
| A22 | Dangers réels | en partie | `shared/src/planete/faune.rs:182` | RM37 |
| A23 | Parties existantes | sans objet | — | — |
| A24 | Aspect, sons, guide | en partie | `client/src/lib.rs:5717` | A44 |
| A25 | Mods, extensions et modes | en partie | `server/src/mods.rs:797` | A45 |
| A26 | Règles et case de création | fait autrement | `shared/src/commands.rs:55` | — |
| A27 | Légendes de la Terre | fait | `server/src/astral.rs:52` | — |
| A28 | Vitrine | reste à faire | — | A46 |
| A29 | Omamori renouvelable | fait autrement | `server/src/astral.rs:58` | — |
| A30 | Textes et documentation | en partie | `shared/src/terre.rs:500` | A46 |

## Le socle technique (RT1 à RT20)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RT1 | Publication | reste à faire | — | RT28 |
| RT2 | Chronomètre | en partie | `server/src/chrono.rs:39` | RT30 |
| RT4 | Zones d'atlas | reste à faire | — | RT26 |
| RT5 | Garde du protocole | reste à faire | — | RT25 |
| RT6 | Versions et documents justes | reste à faire | — | RT27 |
| RT7 | Sauvegardes extensibles | en partie | `server/src/lib.rs:525` | RT32 |
| RT8 | Étapes du tick | reste à faire | — | RT31 |
| RT10 | Parité figée | reste à faire | — | RT27 |
| RT11 | Profil de partie | sans objet | — | RT29 |
| RT12 | Entrée Réaliste | fait autrement | `client/src/modes.rs:57` | — |
| RT13 | Enveloppe réaliste | sans objet | — | — |
| RT14 | Budget d'atlas | reste à faire | — | RT36 |
| RT15 | Banc réaliste | reste à faire | — | RT34 |
| RT16 | Suivi | reste à faire | — | RP38 |
| RT18 | Réaliste en tête | fait autrement | `client/src/modes.rs:57` | RT37 |
| RT19 | Horloge des procédés | en partie | `server/src/terroir.rs:133` | RT33 |
| RT20 | Étanchéité du profil réaliste | en partie | `shared/src/fictif.rs:32` | A32 |
| RT21 | Tableau des budgets | reste à faire | — | RT35 |
| RT22 | Prédictions et changement de monde | reste à faire | — | RT24 |
| RT23 | Troc des voyageurs | fait autrement | `server/src/planete_bourgs.rs:45` | — |

## Les matières (RS1 à RS18)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RS3 | Registre des matières | en partie | `shared/src/planete/elements.rs:212` | RS21 |
| RS4 | Contrat de pile et numéros | en partie | `shared/src/lots.rs:47` | RS22 |
| RS5 | Blocs de matière | en partie | `shared/src/pesee.rs:333` | RT24, RS26 |
| RS6 | Images de matière | en partie | `client/src/pixel_science.rs:48` | RT36 |
| RS7 | Noms en trois langues | fait autrement | `shared/src/lots.rs:170` | — |
| RS8 | Procédés | en partie | `science/src/chimie.rs:84` | RS27, RS28 |
| RS9 | Appareil et magasin d'états | en partie | `server/src/science.rs:45` | RT33 |
| RS10 | Four bâti | fait autrement | `science/src/exemples/fours.rs:138` | — |
| RS11 | Chaleur : le foyer ouvert | en partie | `server/src/science.rs:423` | RS23 |
| RS12 | Fenêtre d'appareil | fait autrement | `server/src/science.rs:1426` | — |
| RS13 | Établi réaliste | en partie | `shared/src/craft.rs:32` | RS30 |
| RS14 | Jalon cuivre | fait autrement | `server/src/science.rs:2113` | — |
| RS15 | Mods de matières | reste à faire | — | RS31 |
| RS16 | Enceintes I : le lieu clos | en partie | `server/src/air.rs:155` | RS24 |
| RS17 | Enceintes II : la température d'une pièce | reste à faire | — | RS25 |
| RS18 | Appareils et Astral | en partie | `server/src/astral.rs:167` | A35 |
| RS19 | Table d'assemblage réaliste | sans objet | — | — |
| RS20 | Sons de matière et d'appareil | en partie | `client/src/sounds.rs:239` | RS29 |

## La chimie et la métallurgie (RK1 à RK40)

Ces quarante lots n'ont pas été relus. La chimie et la métallurgie ont été bâties depuis par le plan de la science ([fiche 03](../plan-science/03-chimie.md) et [audit](../plan-science/04-audit.md)), qui tient sa propre liste « Ce qui manque encore ». Le plan d'aujourd'hui ne les reprend pas.

| Lot | Nom | État |
|---|---|---|
| RK1 | Modèle de la matière | non relu |
| RK2 | Terre cuite et céramique | non relu |
| RK3 | Charbon de bois et cendres | non relu |
| RK4 | Chaux, mortier, enduit | non relu |
| RK5 | Sel, lessive et savon mou | non relu |
| RK6 | Papier washi et encre sumi | non relu |
| RK7 | Soufflet et bas fourneau | non relu |
| RK8 | Minéralurgie I | non relu |
| RK9 | Bain et alliages | non relu |
| RK10 | Coulée et moules | non relu |
| RK11 | Forge | non relu |
| RK12 | Traitements thermiques | non relu |
| RK13 | Acier et tatara | non relu |
| RK14 | Affinage et coupellation | non relu |
| RK15 | Verre | non relu |
| RK16 | Laminage et tréfilage | non relu |
| RK17 | Coke, haut fourneau et fonte | non relu |
| RK18 | Minéralurgie II | non relu |
| RK19 | Gaz, pression et ports | non relu |
| RK20 | Rejets et atelier sain | non relu |
| RK21 | Séparations | non relu |
| RK22 | Distillation | non relu |
| RK23 | Acides et bases | non relu |
| RK24 | Ciment et béton | non relu |
| RK25 | Engrais minéraux | non relu |
| RK26 | Poudre noire | non relu |
| RK27 | Caoutchouc, bakélite, isolants | non relu |
| RK28 | Électrolyse et placage | non relu |
| RK29 | Fil isolé, bobines et aimants | non relu |
| RK30 | Vide et ampoule | non relu |
| RK31 | Four électrique et aluminium | non relu |
| RK32 | Matériaux des télécommunications | non relu |
| RK33 | Tungstène et tubes | non relu |
| RK34 | Silicium et dopage | non relu |
| RK35 | Plaques et gravure | non relu |
| RK36 | Raffinage du pétrole | non relu |
| RK37 | Acier en masse et alliages spéciaux | non relu |
| RK38 | Polymères et fibres de synthèse | non relu |
| RK39 | Ammoniac et fluides frigorigènes | non relu |
| RK40 | Médicaments de synthèse | non relu |

## Les réseaux et les machines (RN1 à RN39)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RN1 | Recensement et graphe | fait autrement | `server/src/science.rs:143` | — |
| RN2 | Agenda, date, sauvegarde | en partie | `server/src/science.rs:1492` | RT33 |
| RN3 | Solveur et budget | fait autrement | `science/src/systeme.rs:82` | — |
| RN4 | Sans reiseki | fait autrement | `shared/src/science.rs:1` | — |
| RN5 | Arbres et transmissions | en partie | `science/src/machine.rs:1734` | RN41 |
| RN6 | Eau, vent, bêtes | en partie | `science/src/machine.rs:1802` | RN42 |
| RN7 | Machines de travail | en partie | `science/src/exemples.rs:314` | RN43 |
| RN8 | Mouvements par pas | en partie | `server/src/signal.rs:980` | RN44 |
| RN9 | Tuyaux et réservoirs | en partie | `science/src/exemples.rs:234` | RN45 |
| RN10 | Pompes, vannes, pression | fait | `science/tests/fluides.rs:384` | RN48 |
| RN11 | Gaz en réseau | fait | `science/src/exemples/fours.rs:31` | RN48 |
| RN12 | Zones de gaz et fuites | reste à faire | — | RN46 |
| RN13 | Machine à vapeur | en partie | `science/src/exemples.rs:377` | RN47 |
| RN14 | Circuit continu | fait | `science/tests/vrai.rs:38` | RN48 |
| RN15 | Piles et accumulateurs | en partie | `science/tests/vrai.rs:66` | RN52 |
| RN16 | Lampe, fusible, échauffement | en partie | `science/tests/vrai.rs:114` | RN50 |
| RN17 | Instruments électriques | fait | `server/src/science.rs:1286` | — |
| RN18 | Danger, terre, portées | en partie | `science/src/machine.rs:1089` | RN49, RN58 |
| RN19 | Électroaimant, relais, capteurs | en partie | `science/src/machine.rs:158` | RN51 |
| RN20 | Génératrice | fait | `science/tests/vrai.rs:234` | RN48 |
| RN21 | Moteur électrique | fait | `science/tests/vrai.rs:257` | RN48 |
| RN22 | Condensateurs et bobines | en partie | `science/tests/electronique.rs:75` | RN53 |
| RN23 | Alternatif et transformateurs | fait | `science/tests/electronique.rs:90` | RN48, RN58 |
| RN24 | Diodes et redressement | fait | `science/src/exemples.rs:213` | RN48 |
| RN25 | Tubes, transistors, lumière | en partie | `science/src/exemples/electronique.rs:139` | RN54 |
| RN26 | Oscillateurs, filtres, oscilloscope | fait | `science/tests/electronique.rs:152` | RN48 |
| RN27 | Établi et modules | fait autrement | `science/src/exemples/electronique.rs:116` | — |
| RN28 | Régions logiques | fait autrement | `science/src/informatique/portes.rs:1` | — |
| RN29 | Niveaux et horloge | fait autrement | `science/src/informatique/moteur/vite.rs:1` | — |
| RN30 | Mémoire et port d'octets | fait autrement | `science/src/exemples/informatique.rs:83` | — |
| RN31 | Ordinateur de démonstration | fait autrement | `science/src/exemples/informatique.rs:94` | — |
| RN32 | Écran à points, architecture émulée | fait | `science/src/exemples/informatique.rs:67` | — |
| RN33 | Véhicule assemblé | fait | `science/src/engin.rs:1` | RN40 |
| RN34 | Locomotive et hélice | en partie | `science/src/engin/flot.rs:7` | RN55 |
| RN35 | Froid par cycle | reste à faire | — | RN56 |
| RN36 | Moteur à explosion | en partie | `science/src/exemples.rs:279` | RN57 |
| RN37 | Pièces de la voix et de l'onde | fait | `science/src/exemples/electronique.rs:179` | — |
| RN38 | Premiers transports | en partie | `science/src/exemples/vehicules.rs:343` | RN40 |
| RN39 | Ballon à air chaud | fait | `science/src/exemples/vehicules.rs:457` | — |

## Les communications (RC1 à RC21)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RC1 | Parole locale | reste à faire | — | RC22 |
| RC2 | Annonces et repérage | reste à faire | — | RC23 |
| RC3 | Présence discrète | reste à faire | — | RC24 |
| RC4 | Signaux | en partie | `server/src/cordee.rs:146` | RC26 |
| RC5 | Écrits | en partie | `server/src/suisse_objets.rs:433` | RC27 |
| RC6 | La ligne et la réponse | en partie | `docs/plan-science/01-noyau.md` | RN58, RC31 |
| RC7 | Télégraphe | en partie | `shared/src/science.rs:95` | RC32 |
| RC8 | Téléphone | en partie | `server/src/radio.rs:172` | RC33 |
| RC9 | Central | reste à faire | — | RC33 |
| RC10 | Bilan radio | en partie | `science/src/electronique/ondes.rs:75` | RC34 |
| RC11 | Télégraphie sans fil | en partie | `server/src/science.rs:1630` | RC34 |
| RC12 | Radiotéléphonie et boîtier | en partie | `server/src/radio.rs:210` | RC36 |
| RC13 | Goniométrie et postes portés | en partie | `science/src/machine/radio.rs:173` | RC39 |
| RC14 | Fax | reste à faire | — | RC37 |
| RC15 | Liaison de données | en partie | `science/tests/informatique.rs:731` | RC38 |
| RC16 | Colonies | reste à faire | — | RC28 |
| RC17 | Propriété | en partie | `server/src/suisse_objets.rs:391` | RC29 |
| RC18 | Commerce et monnaie | reste à faire | — | RC40 |
| RC19 | Hub et parties en ligne | reste à faire | — | RC25 |
| RC20 | Cloche et miroir | reste à faire | — | RC30 |
| RC21 | Un voyageur au bout du fil | reste à faire | — | RC35 |

## Le vivant (RV1 à RV29)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RV1 | Calendrier | en partie | `shared/src/planete/astres.rs:23` | RV30 |
| RV2 | Structure du corps | en partie | `server/src/organisme.rs` | RV34, RV51 |
| RV3 | Eau | en partie | `client/src/hud.rs:2469` | RV31 |
| RV4 | Nutrition et premiers aliments | fait autrement | `shared/src/aliments.rs:185` | — |
| RV5 | Température du corps | en partie | `server/src/organisme.rs:169` | RV32 |
| RV6 | Fatigue et sommeil | en partie | `science/src/vivant/corps.rs:52` | RV33 |
| RV7 | Blessures et gestes de survie | en partie | `server/src/sommeil.rs:205` | RV34 |
| RV8 | Santé à l'écran | en partie | `client/src/hud.rs:2469` | RV34 |
| RV9 | Corps, Astral et mort | en partie | `server/src/organisme.rs:220` | RV36 |
| RV10 | Péremption | fait autrement | `server/src/vivres.rs:27` | RV37 |
| RV11 | Garde-manger | en partie | `server/src/vivres.rs:62` | RV37 |
| RV12 | Cuisine I | en partie | `shared/src/craft.rs:403` | RV38 |
| RV13 | Conservation | en partie | `shared/src/usa/machines.rs:34` | RV39 |
| RV14 | Sol | en partie | `server/src/terroir.rs` | RV40 |
| RV15 | Cultures datées | en partie | `shared/src/vivant_jeu.rs:12` | RV41 |
| RV16 | Eau du sol | en partie | `server/src/terroir.rs:641` | RN45 |
| RV17 | Rotation et maladies | en partie | `science/tests/vivant.rs:222` | RV42 |
| RV18 | Élevage | en partie | `server/src/etable.rs:240` | RV43 |
| RV19 | Chasse et boucherie | en partie | `server/src/mobs/amerique.rs:516` | RV35 |
| RV20 | Pêche selon le milieu | en partie | `server/src/peche.rs:68` | RV44 |
| RV21 | Labour et charroi | reste à faire | — | RV45 |
| RV22 | Fibres, étoffes, cuir | en partie | `shared/src/suisse/cultures.rs:67` | RV46 |
| RV23 | Vêtements portés | en partie | `server/src/organisme.rs:188` | RV47 |
| RV24 | Affections | en partie | `science/src/vivant/aliment.rs:31` | RV49 |
| RV25 | Médecine I | reste à faire | — | RV50 |
| RV26 | Médecine II | reste à faire | — | RV50 |
| RV27 | Médecine III et froid | reste à faire | — | RN56, RV52 |
| RV28 | Cuisine II | en partie | `shared/src/usa/machines.rs:44` | RV48 |
| RV29 | Protections de travail | reste à faire | — | RV51 |

## Le monde et la géologie (RM1 à RM22)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RM1 | Une partie réaliste naît sur la Terre | en partie | `client/src/reglages.rs:226` | RT29, RM25 |
| RM2 | Ce que la Terre dit au jeu | en partie | `shared/src/planete/source.rs:10` | RM26 |
| RM3 | Climat physique | en partie | `shared/src/planete/climat.rs:98` | RM27 |
| RM4 | Saisons au sol | en partie | `server/src/meteo.rs:257` | RM28 |
| RM5 | Le vent | en partie | `shared/src/planete/climat.rs:173` | RT24 |
| RM6 | Provinces | en partie | `client/src/hud.rs:1669` | RM29 |
| RM7 | Strates, roches existantes | en partie | `shared/src/planete/mineraux.rs:242` | RM29 |
| RM8 | Roches nouvelles | reste à faire | — | RM32 |
| RM9 | Gisements, le moteur et le cuivre | fait autrement | `shared/src/planete/gisements.rs:15` | — |
| RM10 | Eaux, sel, soufre, pétrole, gaz | en partie | `shared/src/planete/gisements.rs:46` | RM34 |
| RM11 | Prospection | en partie | `client/src/hud.rs:1677` | RM36 |
| RM12 | Voyageurs | reste à faire | — | RM42 |
| RM13 | Faune selon la saison | reste à faire | — | RM37 |
| RM14 | Tenue du terrain, venues d'eau, chaleur du fond | reste à faire | — | RM38 |
| RM15 | Gaz des mines | reste à faire | — | RM39 |
| RM16 | Intempéries et incendies | en partie | `server/src/tempete.rs:18` | RM40 |
| RM19 | Ressources de surface et point de départ | en partie | `server/src/planete.rs:367` | RM30 |
| RM20 | Le lointain suit les saisons | reste à faire | — | RM31 |
| RM21 | Gisements II et foreuse | en partie | `shared/src/planete/gisements.rs:46` | RM41 |
| RM22 | Couleurs de saison | reste à faire | — | RM31 |
| RM23 | Cours des rivières | en partie | `outils/planete-recette/src/cours.rs:15` | RM33 |
| RM24 | Gisements I, les autres minerais | en partie | `shared/src/planete/gisements.rs:46` | RM35 |

## La progression et le savoir (RP1 à RP30)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RP1 | Graphe des dépendances | en partie | `server/src/equilibre.rs:14` | RP32 |
| RP2 | Inventions et âges | reste à faire | — | RP33 |
| RP3 | Mains nues | reste à faire | — | RP34 |
| RP4 | Scénario de l'âge 1 | reste à faire | — | RP35 |
| RP5 | Compagnon I | en partie | `client/src/hud.rs:2208` | RP36 |
| RP6 | Rouleau réaliste et quêtes | en partie | `server/src/contes.rs:54` | RP37 |
| RP7 | Encyclopédie | en partie | `client/src/encyclopedie.rs:1` | RP38 |
| RP8 | Poids | en partie | `shared/src/pesee.rs:526` | RP39 |
| RP9 | Scénario de l'âge 2 | reste à faire | — | RP40 |
| RP10 | Instruments I | en partie | `server/src/science.rs:1287` | RP44 |
| RP11 | Scénario de l'âge 3 | en partie | `server/src/science.rs:2476` | RP45 |
| RP12 | Construire | en partie | `science/src/engin/sol.rs:37` | RP41 |
| RP13 | Armement I | en partie | `shared/src/items.rs:958` | RP46 |
| RP14 | Compagnon II | en partie | `server/src/terroir.rs:831` | RP42 |
| RP15 | Scénario de l'âge 4 | en partie | `server/src/science.rs:2041` | RP48 |
| RP17 | Scénario de l'âge 5 | reste à faire | — | RP49 |
| RP18 | Armement II | en partie | `shared/src/planete/richesses.rs:100` | RP50 |
| RP19 | Acoustique et sonar | reste à faire | — | RP54 |
| RP20 | Scénario de l'âge 6 | en partie | `server/src/science.rs:2385` | RP53 |
| RP21 | Instruments II | en partie | `server/src/science.rs:1286` | RP51 |
| RP22 | Scénario de l'âge 7 | en partie | `server/src/radio.rs:332` | RP55 |
| RP23 | Scénario de l'âge 8 | en partie | `science/tests/electronique.rs:301` | RP56 |
| RP24 | Scénario de l'âge 9 | en partie | `science/tests/informatique.rs:371` | RP57 |
| RP25 | Scénario de l'âge 10 | en partie | `server/src/engins_essais.rs:98` | RP58 |
| RP26 | Vasque réaliste | sans objet | — | — |
| RP27 | Armes et pièges primitifs | en partie | `shared/src/craft.rs:376` | RV35 |
| RP28 | Optique | en partie | `shared/src/items.rs:513` | RP52 |
| RP29 | Second œuvre et mobilier | fait autrement | `shared/src/craft.rs:741` | — |
| RP30 | Des voyageurs restent et apprennent | reste à faire | — | RP47 |
| RP31 | Traités | en partie | `server/src/soshi.rs:102` | RP43 |

## Les données ouvertes (RD1 à RD11)

| Lot | Nom | État | Où le voir dans le jeu | Repris par |
|---|---|---|---|---|
| RD1 | Import, SOURCES, crédits | en partie | `client/src/carte.rs:554` | RD12 |
| RD2 | Éléments et matières de l'âge 1 | en partie | `shared/src/planete/elements.rs:213` | RD13 |
| RD3 | Aliments | en partie | `science/src/vivant/aliment.rs:44` | RD17 |
| RD4 | Matériaux du bâti et fibres | en partie | `science/src/matieres.rs:193` | RD13 |
| RD5 | Minéraux et règles de gisement | fait autrement | `shared/src/planete/mineraux.rs:335` | — |
| RD6 | Thermochimie I | fait autrement | `science/src/substances.rs:97` | — |
| RD7 | Métaux, alliages, verres | en partie | `science/src/chimie.rs:299` | RD14 |
| RD8 | Thermochimie II | en partie | `science/src/fluides/cuves.rs:66` | le plan de la science |
| RD9 | Matières techniques | en partie | `science/src/matieres.rs:57` | RD15, RP51 |
| RD10 | Gisements connus | fait autrement | `shared/src/planete/gisements.rs:4` | — |
| RD11 | Matières de l'âge 10 | reste à faire | — | RD16 |

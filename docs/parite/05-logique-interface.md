# 05 — Parité : logique des blocs (A) et interface (B)

Comparaison règle par règle entre Minecraft Java 26.3 (code décompilé, `sources/client-26.3/`) et Epicube
Craft (ce dépôt). On compare des **mécaniques et des chiffres**, jamais du code,
des textures ou des noms. Les équivalents japonais déjà présents dans Epicube (lanterne hitodama, daruma
guetteur, relais ofuda, balance onmyo, poussoir karakuri, plancher rossignol…) comptent comme « présents »
quand leur rôle de jeu est le même.

Conventions :
- Epicube tourne à 20 ticks/s (`shared/src/lib.rs:31`). Ses circuits avancent par **battements** de 2 ticks
  (`server/src/signal.rs:3`), soit exactement un « tick de redstone » : « 1 bat. » = 2 ticks = 0,1 s.
- Chemins Minecraft relatifs à `sources/client-26.3/net/minecraft/` ; chemins Epicube relatifs au dépôt.
- `identique` = même rôle et mêmes chiffres ; `différent` = présent mais règle ou chiffre autre (écart
  donné) ; `absent` = rien qui joue ce rôle. « (à vérifier) » signale un point que je n'ai pas pu confirmer
  dans le code.

---

## Résumé chiffré

**Recompté le 5 décembre 2026**, ligne par ligne, sur le code d'aujourd'hui (après les phases A à F de
[parite-minecraft.md](../parite-minecraft.md)). Le repère entre parenthèses dans la colonne Epicube (C3, D16g,
F6…) renvoie au lot du Suivi qui a fait la chose.

| Domaine | Éléments | `identique` | `différent` | `absent` |
|---|---:|---:|---:|---:|
| A — Logique des blocs | 216 | 216 (100 %) | 0 (0 %) | 0 (0 %) |
| B — Interface et contrôle | 234 | 233 (99,6 %) | 1 (0,4 %) | 0 (0 %) |
| **Total** | **450** | **449 (99,8 %)** | **1 (0,2 %)** | **0 (0 %)** |

(Inventaire du 1er décembre : 141 identiques, 101 différents, 203 absents sur 445. Après G16, le 6 décembre : 386
identiques, 35 différents, 31 absents ; après G20 : 387, 35 et 30 ; après G21 : 408, 44 et 0 ; après G25 : 409, 43 et 0 ; après G26 : 413, 39 et 0 ; après G30 : 426, 26 et 0 ; après G31 : 430, 22 et 0 ; après G32 : 431, 21 et 0 ; après G33 : 432, 20 et 0 ; après G34 : 435, 17 et 0 ; après G37 : 436, 16 et 0 ; après G75 : 437, 15 et 0 ; après G97 : 439, 13 et 0 ; après G104 : 440, 12 et 0 ; après G106 : 441, 11 et 0 ; après G107 : 442, 10 et 0 ; après G108 : 443, 9 et 0 ; après G109 : 444, 8 et 0 ; après G110 : 446, 6 et 0 ; après G111 : 447, 5 et 0 ; après G112 : 449, 3 et 0 ; après G113 : 450, 2 et 0 ; la résolution de rendu et le chat vocal, qui ne sont pas des éléments de Minecraft,
sortent du décompte : 450 éléments, 450, 0 et 0. Le 11 décembre, l'écran titre passe à un seul bouton « Jouer »,
écart voulu : 449, 1 et 0.)

Lecture rapide : la **logique des blocs** est presque entièrement calquée sur Minecraft. Circuits au tick près
(fils dans le tick même, priorités, quasi-connexion, blocs collants), fluides de FlowingFluid, blocs qui tombent
en entités, feu de FireBlock, explosions par rayons, glace et neige, agriculture à 8 stades et à la lumière,
élevage, abeilles, rails en pente et chariots dérivés : tout y est. Les poussoirs en mouvement, les rails alimentés, le courant et le basalte sont venus avec G6
(l'explosif amorcé est une entité depuis G3, les blocs gorgés d'eau sont venus avec G5). Côté **interface**,
les lots F1 à F6 ont apporté les icônes d'effets, les titres, la liste des joueurs, l'écran de mort, les
options et l'accessibilité de base, les sous-titres, les sons par catégorie, les particules, les exploits, la
pipette, F1, F2 et F11. Ce qui manque est plus éparpillé : les **combinaisons de F3**, le **narrateur**, le
**contraste élevé** et les **langues**, les **options du chat**, une partie des **options vidéo**, le **livre de
recettes** et les **onglets du créatif**, et quelques touches de l'écran de jeu.

## Les 12 manques les plus importants (classés)

1. ~~**Blocs gorgés d'eau**~~ : faits (G5, `shared/src/mizu.rs`) : sources cachées et décor sous l'eau.
2. ~~**Poussoirs en mouvement**~~ : faits en G6 (blocs qui glissent deux ticks, corps poussés en deux moitiés,
   karakuri gluant qui crache son bloc).
3. ~~**Explosif amorcé en entité**~~ : fait en G3 (chute, poussée par l'eau et les explosions, mèche de 80 ticks
   partout, objets au sol détruits par l'explosion).
4. ~~**Rails alimentés**~~ : faits en G6 (+0,06 bloc par tick, frein ×0,5, départ dos au mur).
5. ~~**Courant qui emporte les créatures** et **générateur de basalte**~~ : faits en G6.
6. **Combinaisons de F3** (B, G, H, D, A, N, C, I, P, L, Q, F6, F4 sélecteur de mode), graphiques F3 + 1/2/3,
   règle et option des infos réduites.
7. **Accessibilité restante** : narrateur, contraste élevé, flou des menus, lueur d'enchantement, durée des
   notifications, tourner avec le wagonnet, **langues** (français seulement).
8. **Établi et inventaires** : ~~livre de recettes qui remplit la grille, créatif à onglets et recherche~~ (G13),
   renommage à l'enclume, clic hors de la fenêtre pour jeter.
9. **Chat** : options (visibilité, couleurs, échelle, largeur, hauteur, délai), liens cliquables, brouillon
   gardé, masquage des noms.
10. **Options vidéo** : distance de simulation, distance des entités, ombres, mipmaps et filtrage, nuages à
    trois crans, limite à l'inactivité ; défauts à recaler (12 chunks, musique et ambiance à 100 %, annonce
    du morceau « jamais »).
11. **Écran de jeu** : vague et clignotement des cœurs, faim qui tremble sans satiété, voile de portail,
    indicateur de sauvegarde, barre de localisation, nom de l'objet 2 s, notifications des recettes.
12. **Touches restantes** : interactions sociales (P), actions rapides (G), caméra cinématique, barres de
    créatif (C / X), spectateur (contours, barre, F4), bascules attaquer/utiliser, fenêtre du double appui
    réglable, inversion X, molette.

---

# DOMAINE A — Logique des blocs

## A1. Moteur des circuits

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Signal 0 à 15 | force transportée par les circuits | ki du reiseki, `shared/src/signal.rs:4` | `identique` | — |
| Perte de 1 par bloc de fil | portée de 15 blocs | parcours en largeur `server/src/signal.rs:307-347` | `identique` | — |
| Charge forte / faible des blocs pleins | un bloc chargé fortement alimente les fils voisins | `level`, `strong_to` `shared/src/signal.rs:155-195` | `identique` | — |
| Blocs conducteurs | bloc opaque plein conduit, sauf exceptions | `conductor` `shared/src/signal.rs:73` | `identique` | — |
| Fil qui monte/descend une marche, coupé par un bloc au-dessus | relier des étages | `links`, `wire_neighbors` `shared/src/signal.rs:78-135` | `identique` | — |
| Fil seul en croix, en ligne avec un voisin | n'alimente que ce vers quoi il pointe | `pointed` `shared/src/signal.rs:102` | `identique` | — |
| Clic sur un fil isolé : point ↔ croix | fil qui n'alimente pas ses côtés | clic sur la poudre seule : point ↔ croix, `WIRE_DOT` (`server/src/lib.rs`, C12a) | `identique` | — |
| Fil instantané (même tick) | les fils ne retardent rien | ce qui change entre deux battements est propagé dans les fils au tick même (`tick_realm`, C12a) | `identique` | — |
| Évaluation globale du réseau (évaluateur expérimental) | ordre indépendant des coordonnées | G34 : seul le réseau connexe qui touche les cases changées est recalculé (`signal_pass`, `network` : les blocs de circuit à trois cases au plus, de proche en proche) ; tout le circuit chargé seulement quand un chunk arrive ou qu'un rangement change (`server/src/signal.rs`) | `identique` | — |
| Ticks planifiés avec priorités (−3 à +3) | ordre exact des chaînes de répéteurs | priorités de TickPriority : relais vers diode −3, relais qui s'éteint −2, relais −1, balance vers diode −1 (`Server::priority`, `server/src/signal.rs`, C12a) | `identique` | — |
| Un seul changement en attente par composant | allonge les impulsions trop courtes | `busy` `signal.rs:350` | `identique` | — |
| Ordre fixe des voisins (O, E, B, H, N, S) + pile anti-récursion | réactions de voisins dans le même tick | ordre ouest, est, bas, haut, nord, sud, en cascade dans le même tick (`drain_updates`, `ORDER`, `server/src/sim.rs`, A2) | `identique` | — |

## A2. Sources de signal

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Levier | source 15 permanente, charge forte le support | levier de bambou `shared/src/signal.rs:140,157` ; bascule `server/src/lib.rs:2131` | `identique` | — |
| Bouton de pierre (20 ticks) | impulsion | sceau hanko, 10 bat. = 20 ticks `server/src/signal.rs:29` | `identique` | — |
| Bouton de bois (30 ticks, activé par flèches) | impulsion longue, déclenchable à distance | sceau de bois de chaque essence : 15 bat. = 30 ticks, enfoncé par une flèche (`button_beats`, `hit_target`, C12b, D6d) | `identique` | — |
| Plaque de bois (toutes entités, objets compris) | détecteur de passage | plancher rossignol (joueurs, créatures, objets) `signal.rs:213` | `identique` | — |
| Relâchement 20 ticks après le départ | durée d'appui | `PLATE_BEATS` = 10 bat. `signal.rs:31` | `identique` | — |
| Plaque de pierre (joueurs et créatures seulement) | ignore les objets jetés | dalle de sanctuaire : êtres vivants seulement (`press_plates`, C12b) | `identique` | — |
| Plaque lestée légère (1 à 15 selon le nombre d'entités, max 15) | signal analogique par comptage | plateau léger : min(n, 15), objets et orbes compris, relâché 10 ticks après le dernier passage (`press_plates`, C12b, G6) | `identique` | « Plateau de balance à riz léger » : ⌈n/15 × 15⌉ |
| Plaque lestée lourde (max 150 entités) | idem, pente douce | plateau lourd : ⌈n/10⌉, 15 au plus, relâché après 10 ticks (`press_plates`, C12b, G6) | `identique` | « Plateau de balance à riz lourd » : ⌈n/150 × 15⌉ |
| Crochet + fil-piège (portée 40, re-test 10 ticks) | barrière invisible | piquet + corde shimenawa, 40 cases `signal.rs:450-469` | `identique` | — |
| Cisailles qui désarment le fil | couper sans déclencher | corde coupée aux ciseaux sans bruit ; sans ciseaux, les piquets sonnent un instant (C12b) | `identique` | — |
| Capteur de lumière du jour (toutes les 20 ticks, mode inversé) | horloge jour/nuit | cadran solaire, chaque seconde : lumière du ciel au cadran moins l'assombrissement, × cos de l'angle du soleil ramené d'un cinquième vers midi, arrondi ; mode nuit : 15 moins la lumière (`tick_sundials`, G6) | `identique` | — |
| Cible (flèche : ⌈15 × (0,5 − d)/0,5⌉, 20 ticks ; autre projectile 8 ticks) | tir de précision | cible de kyudo : ⌈15 × (0,5 − e)/0,5⌉ ; 20 ticks pour la flèche et la lance, 8 pour la boule de neige, l'œuf, la fiole, la boule de feu… (`hit_target_by`, C12a, G6) | `identique` | — |
| Bloc de redstone | source 15 non conductrice | bloc de reiseki `signal.rs:144` | `identique` | — |
| Rail détecteur (15, charge le dessous) | détecter un wagonnet | rail guetteur `signal.rs:141,159,232` | `identique` | — |
| Rail détecteur lu par le comparateur (contenu du wagonnet) | tri de wagonnets | remplissage du chariot à coffre ou à entonnoir sur le rail guetteur enfoncé (`comparator_inputs`, D3b) | `identique` | — |
| Coffre piégé (signal = nombre d'ouvreurs) | piège, détection d'ouverture | tansu à clochette : un cran par joueur qui l'ouvre, fort vers le bas (C12b), aussi en double (D8a) | `identique` | — |
| Minerai de redstone qui luit au toucher | indice, décor | minerai de reiseki allumé au toucher et aux pas (lumière 9), éteint au tick aléatoire (`light_ore`, C12b) | `identique` | — |
| Lutrin (impulsion 2 ticks au changement de page, comparateur = page) | sélection par livre | kendai : impulsion de 2 ticks à chaque page, fort vers le bas, balance = page (`kendai_signal`, D8g) | `identique` | — |
| Capteur sculk (vibrations, 15 fréquences, 8 blocs, actif 30 ticks, repos 10) | détecter les bruits | mimi-goke : fréquences 1–15, 8 blocs, 30 ticks éveillé, 10 de repos (`server/src/sasayaki.rs`, D13i) | `identique` | — |
| Capteur sculk calibré | filtrer une fréquence | mimi-goke accordé : 16 blocs, filtre par le ki de derrière ; recette suishō + mimi-goke (`shared/src/craft.rs`, D13i) | `identique` | — |
| Paratonnerre (8 ticks à l'impact de foudre) | détecter la foudre | hiraishin : 15 pendant 8 ticks (`ROD_BEATS`), fort vers son support (D4d) — voir A4 | `identique` | — |
| Juke-box lu par comparateur | signal = disque | chikuonki : la balance lit la force de la rekōdo ; 15 tout autour pendant le morceau (D16g) | `identique` | — |

## A3. Composants de transmission

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Torche de redstone : inversion, 2 ticks | porte NON, horloges | lanterne hitodama, 1 bat. `signal.rs:363-369` | `identique` | — |
| Torche : charge forte vers le haut, jamais son support | tours de torches | `strong_to`, `emit_to` `shared/src/signal.rs:146,160` | `identique` | — |
| Torche grillée : 8 bascules en 60 ticks, repos 160 | protège des horloges trop rapides | `BURN_*` `signal.rs:35-37` | `identique` | — |
| Torche au plafond interdite | règle de pose | `server/src/lib.rs:2382` | `identique` | — |
| Répéteur : délai 1–4 crans × 2 ticks, clic pour changer | retarder, régénérer à 15 | relais ofuda `signal.rs:370-386`, `lib.rs:2089` | `identique` | — |
| Répéteur : impulsion trop courte allongée | mise en forme d'impulsion | un changement en attente `signal.rs:8-9` | `identique` | — |
| Répéteur verrouillé par un répéteur/comparateur de côté | mémoire | `signal.rs:373-378` | `identique` | — |
| Comparateur : 2 ticks, comparer / soustraire | logique analogique | balance onmyo `signal.rs:387-398` | `identique` | — |
| Comparateur : lecture d'un conteneur ⌊1 + moyenne × 14⌋ | mesurer un stock | `fullness` `shared/src/signal.rs:260` | `identique` | — |
| Comparateur : entrées latérales = toute source forte (levier, torche…) | comparer à n'importe quoi | de côté, tout ce qui émet : fil, relais, balance, levier, lanterne, sceau… (`comparator_inputs`, C12a) | `identique` | — |
| Comparateur : lecture à travers un bloc plein | lire un coffre derrière un mur | conteneur ou tokonoma lus derrière un bloc plein (`comparator_inputs`, C12a) | `identique` | — |
| Comparateur : blocs lus (gâteau, chaudron, cadre, ruche, lutrin, bibliothèque sculptée…) | nombreuses horloges et serrures | coffres, distributeurs, trémie, alambic, shodana, kendai, chikuonki, haniwa, kagami-mochi, artisan, tana, fours, compost, ampoule, karakuri, mimi-goke, kama, ruches, rail guetteur, tokonoma (`comparator_inputs`) | `identique` : aussi le daiza (15 avec son œil, G6), le cœur de kodama (15 moins sa distance à son kodama sur 32 blocs, G6) et le tōrō de rappel (0 à 15 selon sa charge, G4) | Ajouter cadre kakejiku, ruche, pupitre… |
| Observateur : 2 ticks puis impulsion 2 ticks | détecter un changement de bloc | daruma guetteur `signal.rs:250-265,545-551` | `identique` | — |
| Observateur déplacé par un piston : impulsion | machines volantes | `signal.rs:627-632` | `identique` | — |

## A4. Mécanismes alimentés

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Lampe : allumée tout de suite, éteinte 4 ticks après | affichage | lanterne andon, 2 bat. `signal.rs:400-406` | `identique` | — |
| Porte et trappe de bois (main + signal) | passage commandé | fusuma et age-buta, et celles d'akagane (D4e, `server/src/portes.rs`) : les deux moitiés d'une porte au ki de l'une ou l'autre | `identique` | — |
| Porte et trappe en fer (signal seulement) | porte sécurisée | porte et trappe de kura (D4e) | `identique` | — |
| Trappe | passage au sol, piège | age-buta de bois, d'akagane et de kura (D4e, `server/src/portes.rs`) | `identique` | — |
| Portillon | clôture commandée | kido de chaque essence (D6c, `Server::toggle_gate`) : main et ki, ouvert à la pose s'il est alimenté | `identique` | — |
| TNT allumée par signal (80 ticks) | explosif commandé | feux d'artifice, 4 s `signal.rs:415,521` | `identique` | — |
| Bloc musical : 25 notes, front montant | musique | tambour taiko, 25 notes `signal.rs:434-442`, `lib.rs:2105` | `identique` | — |
| Bloc musical : 16 timbres selon le bloc dessous (+ têtes) | orchestre | 20 timbres selon le bloc qui porte le tambour, dont les 4 rappa de l'akagane (`instrument`, C12b, D4c) ; une tête posée dessus lui prête la voix de sa créature (`dokuro::voice`, D16c) | `identique` | Shamisen (bois), koto (laine), shakuhachi (sable), kane (fer), suzu (verre)… |
| Bloc musical muet si un bloc est au-dessus | règle de pose | muet si un bloc le couvre (`Server::drum`, C12b) | `identique` | — |
| Piston : 5 faces sauf l'avant | pousser | poussoir karakuri `signal.rs:297-301` | `identique` | — |
| Piston : quasi-connectivité (alimenté via la case au-dessus) | machines compactes copiées de Minecraft | le ki de la case du dessus compte aussi, pour les poussoirs et les distributeurs (`piston_powered`, `powered_above`, C12a) | `identique` | — |
| Piston : 12 blocs au plus | limite de poussée | `PUSH_LIMIT` `signal.rs:33` | `identique` | — |
| Piston : blocs immobiles (obsidienne, roche-mère, blocs à inventaire) | protection | `push_kind` `shared/src/signal.rs:246` | `identique` | — |
| Piston : blocs cassés (plantes, torches…) | nettoyage | `Push::Break` `shared/src/signal.rs:252-253` | `identique` | — |
| Piston : blocs poussés mais jamais tirés (réaction `PUSH` : terre cuite émaillée) | portes et sols à motifs | `push_only` `shared/src/signal.rs` (D5f) : le carreau d'Arita | `identique` (poussé devant une file ; ni ramené par un poussoir collant, ni entraîné par le mochi ou le mizuame) | — |
| Piston : départ immédiat, mouvement de 2 ticks (bloc en mouvement) | rythme et animation | sortie décidée sans relire le courant, un battement (2 ticks) puis le bloc à sa place ; le client le voit glisser deux ticks d'une case à l'autre (`move_piston`, `ServerMsg::Slide`, G6) | `identique` | Bloc en glissement côté client sur 2 ticks |
| Piston : pousse les entités en douceur | ascenseurs, lanceurs | un demi-bloc tout de suite, l'autre au tick suivant (`shove`, `tick_shoves`, G6) | `identique` | Poussée progressive sur 2 ticks |
| Piston collant : tire le bloc | portes cachées | glu de riz `signal.rs:586-596` | `identique` | — |
| Piston collant : « crache » le bloc sur impulsion d'1 tick | portes rapides, machines | rentré un battement à peine après être sorti, le karakuri gluant laisse son bloc poussé (`piston_out`, G6) | `identique` | Le karakuri gluant lâche son bloc sur une impulsion trop courte |
| Bloc de slime / de miel (entraînent les voisins, ne collent pas entre eux) | machines volantes, lanceurs | blocs de mochi (rebond, chute amortie) et de mizuame (colle, saut ÷ 2) : entraînent leurs voisins, ne collent pas entre eux (`sg::resolve`, C12a) | `identique` | — |
| Distributeur (dispenser) : actions selon l'objet | automatisation (seaux, poudre d'os, armure, explosif…) | lanceur karakuri : flèches, fioles, seaux, engrais, cisailles, briquet, explosif, armure, chariot, œufs… (`server/src/lanceur.rs`, C15a) | `identique` | — |
| Dropper : lâche 1 objet, insère dans un conteneur | convoyage | distributeur karakuri `signal.rs:672-706` | `identique` | — |
| Dropper/distributeur : délai 4 ticks au front montant | cadence | 2 bat. `signal.rs:422-433` | `identique` | — |
| Dropper/distributeur : 9 cases | capacité | 9 cases, case tirée au hasard équitablement (C15a) | `identique` | — |
| Trémie : 1 objet / 8 ticks | convoyage | tremie masu, 4 bat. `signal.rs:26` | `identique` | — |
| Trémie : 5 cases | capacité, horloges à trémies | 5 cases (C15a) | `identique` | — |
| Trémie bloquée par un signal | interrupteur de convoyeur | `signal.rs:444-449` | `identique` | — |
| Trémie : aspire les objets au sol, tire du conteneur du dessus, jamais vers le haut | ramassage | `signal.rs:136-166`, `lib.rs:2396` | `identique` | — |
| Trémie ↔ four (dessus = cuisson, côté = combustible, tire la sortie) | four automatique | `signal.rs:171-195,139-141` | `identique` | — |
| Trémie ↔ composteur, wagonnets | ferme automatique | remplit le composteur et l'alambic, tire l'engrais d'un composteur mûr (C15a) ; daihachi-entonnoir et chariots vidés/remplis (D3b) | `identique` | — |
| Cloche (signal la fait sonner, révèle les raiders) | alarme | bonshō : quatre accroches, sonne au clic, à la flèche et au signal, réveille les villageois ; résonne et fait luire les assaillants à 48 blocs (`server/src/village.rs`, D11c, D11k, D16f) | `identique` | — |
| Ampoule de cuivre (bascule au front montant, lumière 15/12/8/4) | mémoire T, éclairage | Ampoule d'akagane (D4c) : `server/src/signal.rs` (`evaluate`), balance 15, ne conduit pas | `identique` | — |
| Paratonnerre : 15 pendant 8 ticks quand la foudre le frappe, fort vers son support | détecteur d'orage | Hiraishin (D4d) : `shared/src/signal.rs` (`emit_to`, `strong_to`), `server/src/akagane.rs` (`strike_rod`) ; le fil s'y relie | `identique` | — |
| Crafter (fabrique au signal, 4 ticks) | artisanat automatique | artisan karakuri : grille 3 × 3, front montant, 4 ticks, cases condamnées (`server/src/lanceur.rs`, C15b) | `identique` | — |

## A5. Rails et wagonnets

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Rail : raccord automatique, virages | voies | `rail_shape` `shared/src/signal.rs:290` | `identique` | — |
| Rails alimentés/détecteurs ne tournent pas | règle de pose | `shared/src/signal.rs:289` | `identique` | — |
| Rail en pente (montée d'un bloc) | relief | rails en pente, gravité 0,0078125 b/tick² (`rail_rise`, `server/src/rails.rs`, C15c) | `identique` | — |
| Rail alimenté : portée 8 depuis la source | lignes longues | rail de reiseki `signal.rs:486-516` | `identique` | — |
| Rail alimenté : +0,06 bloc/tick à chaque tick (≈ 24 b/s²) | accélération | +0,06 bloc par tick à chaque tick au-delà de 0,01 bloc par tick (`cart_step`, G6) | `identique` | 24 b/s² |
| Rail alimenté éteint : vitesse × 0,5 par tick, arrêt sous 0,03 | frein | × 0,5 par tick, arrêt sous 0,03 bloc par tick (`cart_step`, G6) | `identique` | Frein multiplicatif |
| Démarrage : poussé à l'opposé d'un bloc plein | gare de départ | 0,02 bloc par tick dos au bloc conducteur qui borne la voie (ouest puis est, nord puis sud) ; sans lui, rien (`cart_step`, G6) | `identique` | Départ dos au mur |
| Wagonnet : vitesse max 0,4 b/tick (8 b/s) | plafond | `TOP_SPEED` `rails.rs:11` | `identique` | — |
| Wagonnet : frottement 0,997 avec passager, 0,96 vide | roue libre | ×0,997 monté, ×0,96 vide, ×0,98 + (15 − remplissage) × 0,001 pour les conteneurs (`Roll`, `server/src/wagons.rs`, D3b) | `identique` | — |
| Wagonnet : se pose, se monte, se casse en objet | transport | chariot daihachi `rails.rs:124`, `mobs.rs:791-800` | `identique` | — |
| Rail activateur (éjecte, amorce l'explosif, active la trémie) | fin de ligne | rail d'éveil : fait descendre le passager, amorce le daihachi à poudre, bloque le daihachi-entonnoir (C15c, D3b) | `identique` | — |
| Wagonnet à coffre | transport de marchandises | daihachi à malle, 27 cases (D3b) | `identique` | — |
| Wagonnet à entonnoir | ramassage mobile | daihachi-entonnoir, 5 cases (D3b) | `identique` | — |
| Wagonnet explosif | minage, piège | daihachi à poudre : mèche 80 ticks, puissance 4 + hasard × 1,5 × min(vitesse, 5) (D3b) | `identique` | — |
| Wagonnet à fourneau | locomotive | kikansha : 3 600 ticks par charbon, 32 000 au plus (D3b) | `identique` | — |

## A6. Fluides

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Eau : un pas toutes les 5 ticks | vitesse d'écoulement | `tick_updates` tous les 5 ticks `server/src/lib.rs:2903-2905` | `identique` | — |
| Eau : portée 7 | taille des nappes | `sim.rs:116` | `identique` | — |
| Lave : un pas toutes les 30 ticks (10 à la dimension « lave rapide ») | lenteur de la lave | 30 ticks, 10 à Yomi (`react`, `fluid`, `server/src/sim.rs`, A2) | `identique` | — |
| Lave : portée 3 (7 à la dimension rapide) | danger | 3, et 7 à Yomi (`fluid`, A2) | `identique` | — |
| Lave qui monte de niveau : délai × 4 trois fois sur quatre | lave hésitante | trois fois sur quatre, quatre fois plus longtemps (`fluid`, C1) | `identique` | — |
| Source infinie d'eau (≥ 2 sources, sol solide ou source dessous) | puits | `sim.rs:146-149` | `identique` | — |
| Pas de source infinie de lave | rareté | `sim.rs:147` | `identique` | — |
| Recherche du trou le plus proche (4 blocs eau, 2 lave) | cascades naturelles, canaux | 4 blocs pour l'eau, 2 pour la lave hors de Yomi (`slope`, `spread_sides`, C1) | `identique` | — |
| Sur fluide : coule sur les côtés seulement avec ≥ 3 sources voisines | chutes d'eau | ≥ 3 sources voisines (`fluid`, C1) | `identique` | — |
| Chute verticale d'abord | cascades | `sim.rs:166-170` | `identique` | — |
| L'eau casse torches, fils, rails, cultures, leviers… | pièges, récolte à l'eau | liste `washed_away` : l'eau casse en laissant les objets, la lave brûle (`flow_into`, C1) | `identique` | Récolte de rizière à l'eau (lâcher l'eau d'un barrage) |
| Lave + eau : obsidienne (source) / pierre taillée (coulante) | générateurs de pierre | `sim.rs:119-133` | `identique` | — |
| Contact vérifié par la lave seulement (haut et côtés, pas dessous) | forme des générateurs | la lave fige dès que l'eau la touche dessus ou sur un côté (`react`, `fluid`, C1) | `identique` | — |
| Lave qui tombe dans l'eau → pierre lisse | générateur de pierre | pierre lisse (`fluid`, C1) | `identique` | — |
| Lave sur sable des âmes + glace bleue → basalte | générateur de basalte | lave posée sur la terre des âmes qui touche l'aogori (dessus ou côté, dans l'ordre de Minecraft) : basalte (`lava_sets`, G6) | `identique` | Aogori + sable des âmes → basalte |
| Lave qui allume des feux (tick aléatoire) | danger | `lava_ignites` (`server/src/feu.rs`, C3) | `identique` | — |
| Blocs « gorgés d'eau » (escaliers, dalles, lanternes dans l'eau) | décor, sources cachées | posés dans une source, au seau ; source qui coule sauf par les faces fermées, nage, lave qui fige, casse qui laisse la source, piston qui la perd (`shared/src/mizu.rs`, `server/src/mizu.rs`, G5) | `identique` | Engawa et marches gorgées d'eau |
| Courant qui pousse joueurs, créatures, objets | ascenseurs, canaux de tri | joueurs, créatures (0,014 bloc par tick sous le frein de l'eau, G6), objets au sol et barques (`fluid_flow`, C1) | `identique` | Canaux d'irrigation qui charrient |
| Colonnes de bulles (sable des âmes monte, magma descend) | ascenseurs d'eau | colonnes de bulles : sable des âmes monte, roche ardente descend (`server/src/awa.rs`, D15e) | `identique` | Sable des âmes → bulles montantes ; bloc de braise → tourbillon |
| Seau : prendre / poser une source | transport | `server/src/lib.rs:2298-2330` | `identique` | — |

## A7. Physique des blocs

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sable et gravier tombent | pièges, nivellement | entité de chute : 2 ticks d'attente, 0,04/tick², frein 0,98 (`server/src/chute.rs`, C2) | `identique` | — |
| Bloc tombant sur une torche/plante → objet | récolte de sable | objet à l'atterrissage sur une torche, une plante… (C2) | `identique` | — |
| Bloc tombant écrase/blesse (enclume) | piège | enclume : 2 par bloc au-delà du premier, 40 au plus ; pointe de shōnyū qui blesse (`server/src/chute.rs`, C2, D15f) | `identique` | — |
| Poudre de béton → béton au contact de l'eau | construction colorée | Poudre de shikkui (D5f) : `react` de `server/src/sim.rs`, `tick_falling` de `server/src/chute.rs` | `identique` (dessus et côtés, jamais dessous ; à la pose dans l'eau ; dans la première eau rencontrée en tombant) | — |
| Enclume qui tombe et s'abîme | piège, usure | 5 % + 5 % par bloc de chute au-delà du premier (`server/src/chute.rs`) | `identique` | — |
| Stalactite pointue qui tombe | piège de grotte | shōnyū qui pend : tombe tout entière, la pointe blesse (`server/src/shonyu.rs`, D15f) | `identique` | — |
| Échafaudage (portée 6, tombe sans appui) | construction en hauteur | ashiba : portée 6, tombe sans appui, grimpable (`server/src/ashiba.rs`, D16b) | `identique` | — |
| Bloc sans support (torche, levier, fil…) cassé au même tick | réactions | cassé dans le même tick (`react`, A2) | `identique` | — |
| Tête/corps de piston orphelins nettoyés | cohérence | `sim.rs:90-102` | `identique` | — |

## A8. Feu

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Bloc de feu (âge 0–15, tick toutes les 30–39) | danger, lumière | bloc 111, âge 0–15, passage toutes les 30–39 ticks (`fire_tick`, `server/src/feu.rs`, C3) | `identique` | Hi : flammes orangées stylisées manga |
| Propagation (3×3, de −1 à +4 en hauteur, selon difficulté et âge) | incendies | 3 × 3 de −1 à +4, chances de la fiche selon difficulté et âge, 128 blocs autour d'un joueur (`fire_tick`, C3) | `identique` : contrées humides (jungles, marais, île des shiitake, pentes et pics enneigés) à −50 et chances ÷ 2, pas d'embrasement là où il pleut (G6) | « Kaji » : incendie de quartier, garde-fou à 128 blocs d'un joueur |
| Table d'inflammabilité (planches 5/20, feuilles 30/60, laine 30/60…) | ce qui brûle | colonne `flame` de la fiche des blocs (`shared/src/props.rs`, A1b) : planches 5/20… | `identique` | Shoji et tatami très inflammables, kawara ininflammable |
| Pluie qui éteint (0,2 + âge × 0,03) | météo | 0,2 + âge × 0,03 (`fire_tick`, C3, C5) | `identique` | — |
| Briquet / silex qui allume | outil | le briquet et le hidama posent du feu, allument bougies et torii (`server/src/lib.rs`, C3) | `identique` | — |
| Feu éternel (netherrack) | décor, cheminées | sur la roche de Yomi (`fire_tick`, C3) | `identique` | Roche de Yomi qui brûle sans fin |
| Feu des âmes (bleu, plus de dégâts) | variante | onibi : 2 points au lieu de 1 (C3) | `identique` | L'onibi brûle comme le feu des âmes |
| Entité en feu (dégâts, eau qui éteint) | combat | état « en feu » : 1 point par seconde, l'eau et la pluie éteignent, 8 s dans le feu, 15 s dans la lave (A3, C3, C5) | `identique` | — |

## A9. Glace et neige

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Glace qui fond (lumière de bloc > 11) | ferme de glace, piège | au-dessus de 10 de lumière des blocs, eau ou rien à Yomi (C13b) | `identique` | — |
| Glace cassée au-dessus d'un bloc → eau | source d'eau | laisse de l'eau (C13b) | `identique` | — |
| Eau qui gèle (biome froid, lumière < 10) | lacs gelés | gel par les bords dans le froid, loin des lanternes (C5, C13b) | `identique` | Lacs gelés du Pays de neige |
| Neige qui s'accumule (pluie, biome froid, 1 couche par défaut) | paysage | couches posées pendant les averses de neige, règle `hauteur_max_neige` (C13b) | `identique` | — |
| Couches de neige 1–8 qui fondent (lumière > 11) | décor | couches 1 à 8, fonte au-dessus de 11, pelle (C13b) | `identique` | — |
| Glace glissante | déplacement | 0,98 (`shared/src/blocks.rs`) | `identique` | — |
| Glace compactée / bleue (ne fond pas, plus glissante) | routes de glace | glace tassée et aogori (0,989), qui ne fondent pas (`shared/src/kori.rs`, E2d) | `identique` | « Glace de Yuki-onna » |

## A10. Agriculture et pousse

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Ticks aléatoires : 3 par section 16³ (≈ 1/1 365 par bloc et par tick) | rythme de pousse | 3 par section et par tick, règle `vitesse_des_ticks_au_hasard` (`random_ticks`, A2) | `identique` | — |
| Formule de pousse (1 + terre, rangs alternés, 1/(⌊25/p⌋+1)) | rendement | `growth_chance` `sim.rs:226-249` | `identique` | — |
| Cultures à 8 stades | temps de pousse | 8 stades (riz, daikon, soja, tige de kabocha) (B3) | `identique` | — |
| Lumière ≥ 9 pour pousser | fermes souterraines | 9 de lumière brute ; les cultures tombent sous 8 (C13a) | `identique` | — |
| Terre labourée : humidité 0–7, eau à 4 blocs sur y et y+1 | irrigation | humidité 0–7, eau à 4 blocs, pluie (C13a) | `identique` | — |
| Terre sèche : humidité −1 par tick, puis terre | entretien | sèche peu à peu puis redevient terre (C13a) | `identique` | — |
| Piétinement (chance = chute − 0,5) | entretien | `server/src/lib.rs:1555` | `identique` | — |
| Blé | culture de base | riz `sim.rs` | `identique` (8 stades) | — |
| Carotte | culture | daikon | `identique` (8 stades) | — |
| Pomme de terre | culture | soja (D6g : 2–5, 2 % de soja noirci) | `identique` | — |
| Betterave (4 stades) | culture | kabu `KABU` (D6g : pousse 2 fois sur 3, engrais +1 trois fois sur quatre) | `identique` | — |
| Citrouille sur tige (case voisine sur terre, une à la fois) | culture | tige de kabocha (D6g : accrochée à son fruit, redressée quand on le cueille) | `identique` | — |
| Pastèque sur tige | culture | tige de suika (D6g) | `identique` | — |
| Poudre d'os sur culture (+2 à 5 stades sur 7) | accélérer | engrais : 2 à 5 stades (B3) | `identique` | — |
| Pousse d'arbre : 2 étapes à 1/7, lumière ≥ 9 | reboisement | deux étapes à 1/7, lumière ≥ 9 au-dessus de la pousse, une pousse par essence ; l'arbre vient de `shared/src/trees.rs`, le même que celui du monde, et la pousse attend s'il n'a pas la place (`grow_tree` de `server/src/arbres.rs`, D6a) | `identique` | — |
| Poudre d'os sur pousse : 45 % par étape | accélérer | 45 % par dose, une étape à la fois (`server/src/farm.rs`, `advance_tree`) | `identique` | — |
| Chêne : tronc 4–6 | forme | hinoki : 4 + 0..2, et le grand hinoki une fois sur dix (`heights` et `grown` de `shared/src/trees.rs`, D6a) | `identique` | — |
| Arbres 2×2 (épicéa géant, chêne noir…) | gros arbres | quatre pousses pareilles en carré : sugi géant (élancé une fois sur deux), kusu géant, keyaki et yanagi (qui ne poussent qu'ainsi) ; le carré se cherche dans l'ordre de `TreeGrower` (D6a) | `identique` | — |
| Herbe qui s'étend (lumière ≥ 9, cible lumière ≥ 4, y −3..+1, 4 essais) | verdir | à 9 de lumière, 4 essais (C13a) | `identique` | — |
| Herbe qui meurt sous un bloc opaque | entretien | `sim.rs:305-306` | `identique` | — |
| Poudre d'os sur herbe (jusqu'à 128 essais en marche aléatoire) | fleurs | 128 marches au hasard (C13a) | `identique` | — |
| Bambou : 1/3, hauteur max 16, lumière ≥ 9, pose sur sable | ferme de bambou | 16 au plus, arrêt dès 11, lumière ≥ 9, étiquette `bamboo_plantable_on` (sable compris) (C13a, D6e) | `identique` | — |
| Bambou + poudre d'os : +1 à 2 | accélérer | `farm.rs:153-165` | `identique` | — |
| Canne à sucre (âge 0–15, hauteur 3, eau voisine) | sucre, papier | satokibi : au bord de l'eau, trois de haut (C13a) | `identique` | Satōkibi au bord des rizières |
| Cactus qui pousse (âge 0–15, hauteur 3) et blesse | ferme, défense | âge 0–15, trois de haut, pique 1 point, détruit les objets (C13a) | `identique` | Faire pousser et piquer |
| Champignons (étalement 1/25, max 5 en 9×3×9, géants à la poudre d'os) | nourriture, sombre | shiitake et beni-tengu-take (1/25, cinq par voisinage), géants à l'engrais (C13a, D6) | `identique` | Shiitake et matsutake |
| Baies sucrées (âge 0–3, 1/5, 2–3 baies, retour à 1) | cueillette | buisson de kokemomo (D6g : cueilli à 2 ou 3, épines) ; le théier en plus | `identique` | — |
| Varech (âge 0–25, 14 % par tick) | ferme sous-marine | kombu (âge 0–25, pousse dans sa source d'eau) | `identique` | — |
| Cornichon de mer / herbes marines | décor, lumière | umi-hotaru (D15e) | `identique` | Umibotaru (lucioles de mer) |
| Fèves de cacao | culture sur tronc | cabosse de kakao sur le tronc (D6) | `identique` | Kaki séchés sur le tronc (hoshigaki) |
| Verrues du Nether | culture de l'autre monde | reishi de Yomi : pousse une fois sur dix sur le sable des âmes (`server/src/sim.rs`) | `identique` | Bulbes de higanbana de Yomi |
| Lianes / baies lumineuses | escalade, lumière | tsuta (propagation, escalade, ciseaux) et hozuki des grottes (D6) | `identique` | Tsuta (lierre), hōzuki lumineux |
| Composteur : 7 crans, le premier objet réussit toujours, 8 = poudre d'os | recyclage | bac à compost `farm.rs:79-96` | `identique` | — |
| Composteur : 7 → 8 après 20 ticks | rythme | plein au septième cran, il ne prend plus rien et mûrit 20 ticks plus tard (`compost_to`, G6) | `identique` | — |

## A11. Animaux de ferme et élevage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Animaux tentés par la nourriture tenue (10 blocs) | rassembler | 10 blocs, l'une ou l'autre main (C14b) | `identique` | — |
| Aliments : blé (vache, mouton), carotte/patate/betterave (cochon), graines (poule) | élevage | riz, daikon/soja/kabu (sanglier), graines dont celles du kabu (grue) `shared/src/mobs.rs` | `identique` | — |
| Mode amour 30 s | accoupler | `mobs.rs:916` | `identique` | — |
| Recherche du partenaire à 8 blocs, accouplement à < 3 blocs après 3 s | élevage pratique | 8 blocs, puis 3 s à moins de 3 blocs (C14b) | `identique` | — |
| Recharge des parents : 6 000 ticks (300 s) | rythme | 5 min (C14b) | `identique` | — |
| Petit : −24 000 ticks (1 200 s) avant l'âge adulte | croissance | 20 min (C14b) | `identique` | — |
| Nourrir un petit : −10 % du temps restant | accélérer | `mobs.rs:908` | `identique` | — |
| Expérience à la naissance (1–7) | récompense | 1 à 7 en orbes (C7) | `identique` | — |
| Œuf pondu toutes les 6 000–12 000 ticks | ressource | 6 000 à 12 000 ticks (C14b) | `identique` | — |
| Œuf lancé : 1/8 poussin | élevage | `farm.rs:125-131` | `identique` | — |
| … et 1/32 de ces fois, 4 poussins | rareté | quatre petits une fois sur 32 (C14b, D2) | `identique` | — |
| Tonte : 1–3 laines | ressource | `mobs.rs:893-899` | `identique` | — |
| Repousse de la laine en broutant (1/1 000 par tick, 1/50 petit) | entretien | le tanuki broute : 1/1 000 par tick, 1/50 petit (C14b) | `identique` | — |
| Teinture des moutons, laine colorée | décor | tanuki coloré, fourrure en seize couleurs (D5a) | `identique` | Teintures aizome (indigo), beni (rouge) |
| Seau sur vache → lait | soin des effets | cerf et yagi : seau de lait qui chasse les effets (`milk_interact`) | `identique` | Lait de vache, qui chasse les maux |
| Selle sur cochon + carotte au bâton | monture | sanglier sellé, daikon au bout d'un bâton (D3d) | `identique` | — |
| Laisse | déplacer les animaux | tsuna (D3h) | `identique` | Corde de chanvre |

## A12. Abeilles et ruches

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Abeille (vol, retour au nid la nuit et sous la pluie) | faune utile | mitsubachi : 10 PV, sortie le jour sans pluie, retour la nuit et sous la pluie (C14c) | `identique` | Mitsubachi (abeille japonaise) |
| Nid / ruche (3 abeilles) | habitat | nid de cerisier, su-bako : trois abeilles (C14c) | `identique` | « Subako » : ruche en boîte de cèdre |
| Miel 0 à 5 | production | miel déposé en sortant, 5 au plus (C14c) | `identique` | Mitsu |
| Récolte : flacon (miel) ou cisailles (rayons) | ressources | cisailles (trois mitsuro) ou tokkuri (hachimitsu) (C14c) | `identique` | Pot de miel, cire mitsurō |
| Fumée de feu de camp sous la ruche | récolte sans piqûre | irori à 5 blocs dessous (C14c) | `identique` | Fumée de l'irori sous la subako |
| Pollinisation : fait pousser les cultures | bonus de ferme | 1 chance sur 30 par tick, dix cultures au plus (C14c) | `identique` | — |
| Piqûre (poison), abeille qui meurt | danger | 2 points, poison 10 s (18 s en difficile), mort dans la minute (C14c) | `identique` | — |
| Comparateur lit le miel | automatisation | 0 à 5 (`comparator_inputs`, C14c) | `identique` | — |

## A13. Explosions

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Puissance TNT 4 | minage, piège | feux d'artifice 4 `sim.rs:47` | `identique` | — |
| Puissance creeper 3, mèche 1,5 s | danger | bombyx 3, 1,5 s `mobs.rs:376-381,550` | `identique` | — |
| Lit hors de l'Overworld : puissance 5 | piège de dimension | futon hors de la surface : 5, avec le feu (`server/src/lib.rs`, C4) | `identique` | — |
| Autres puissances (cristal 6, wither 7, ancre 5, boule de feu 1 avec feu) | contenus | cristal du Ryūjin 6, Orochi 7, boule de l'ōkubi 1 avec feu (`explode_with`) ; tōrō de rappel 5 avec feu, sans dégâts aux blocs si de l'eau le touche (`anchor_blow`, `server/src/tamashii.rs`, G4) | `identique` | — |
| Rayons 16×16×16, puissance × (0,7–1,3), pas de 0,3, perte (résistance + 0,3) × 0,3 | forme du cratère | 1 352 rayons, force r × (0,7–1,3), perte (résistance + 0,3) × 0,3 + 0,225 par pas de 0,3 (`explode_with`, `server/src/mobs.rs`, C4) | `identique` | — |
| Résistance aux explosions par bloc (pierre 6, obsidienne 1 200, eau 100) | abris, murs | résistance de la fiche de chaque bloc (`shared/src/props.rs`, C4) | `identique` | — |
| Pas de dégâts aux blocs dans l'eau | canons, minage sous l'eau | rien sous l'eau (C4) | `identique` | — |
| Blocs récupérés : 100 % (TNT), 1/puissance (créatures) | butin | 1 fois sur r ; l'explosif rend tout, selon les règles de perte (C4, C11) | `identique` | — |
| Dégâts : ((p² + p)/2) × 7 × 2r + 1, p = (1 − d/2r) × exposition | danger | ((i² + i)/2) × 7 × 2r + 1 avec la part à découvert (`explode_with`, C4) | `identique` | — |
| Exposition (les murs protègent) | se cacher | part à découvert (`exposure`, C4) | `identique` | — |
| Recul proportionnel (1 − d) × exposition | canons à TNT | (1 − d) × exposition, −15 % par niveau de Protection contre les explosions (C4) | `identique` | — |
| Mèche 80 ticks (redstone ou briquet) | délai | 4 s au signal, au lanceur, au briquet, au hidama et au feu (`prime`, G3) | `identique` | — |
| Réaction en chaîne : mèche 10–29 ticks | chaînes de TNT | 10 à 29 ticks (`explode_with`, C4, G3) | `identique` | — |
| TNT amorcée = entité (tombe, poussée par l'eau et les explosions) | canons | charge amorcée `start_primed` (`server/src/chute.rs`) : petit bond, pesanteur 0,04, frein 0,98, rebond amorti au sol, poussée par le courant et soufflée par les explosions depuis sa base, éclat à 0,06 au-dessus (G3) | `identique` | — |
| Explosion qui détruit les objets au sol | nettoyage | `explode_with` : les objets à portée et à découvert sautent, sauf l'étoile d'Orochi (G3) | `identique` | — |
| Feu allumé par certaines explosions | danger | futon hors de la surface, boule de l'ōkubi (`explode_with(.., true)`, C4) | `identique` | — |

---

# DOMAINE B — Interface et contrôle

## B1. Touches par défaut

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Avancer / reculer / gauche / droite (W S A D, par position) | déplacement | `client/src/controls.rs:35-38` | `identique` | — |
| Sauter (Espace) | saut, nage | `controls.rs:39` | `identique` | — |
| S'accroupir (Maj gauche) | bords, discrétion | Maj gauche (`client/src/controls.rs`, B2) | `identique` | — |
| Courir (Ctrl gauche) | sprint | Ctrl gauche (`client/src/controls.rs`, B2) | `identique` | — |
| Double appui sur avancer pour courir (fenêtre 7 ticks, réglable 0–10) | sprint | fenêtre réglable de 0 à 10 ticks, 7 par défaut, page Accessibilité (`sprint_window`, G16) | `identique` | 7 ticks, réglable |
| Inventaire (E) | ouvrir le sac | `controls.rs:42` | `identique` | — |
| Échanger main / main secondaire (F) | double maniement | touche F, main gauche complète (C6) | `identique` | « Main gauche » (bouclier, lanterne, kunai) |
| Jeter (Q), toute la pile (Ctrl + Q) | lâcher | `lib.rs:1712` | `identique` | — |
| Attaquer / casser (clic gauche) | action | `lib.rs:4040` | `identique` | — |
| Utiliser / poser (clic droit) | action | `lib.rs:4044` | `identique` | — |
| Choisir le bloc (clic molette) | copier un bloc visé | l'objet qui pose le bloc ; sa case s'il est dans la barre, sinon il vient du sac dans la première case vide (puis sans enchantement) ; pièce neuve en créatif — `items::pick`, `pick_slot`, `ClientMsg::PickItem` (F6) | `identique` | « Pipette » : clic molette |
| Chat (T) | discuter | `controls.rs:44` | `identique` | — |
| Commande (/) | chat sur commande | `lib.rs:1675` | `identique` | — |
| Liste des joueurs (Tab, maintenue) | qui est là | « Registre des présences » tant qu'on tient Tab : vingt noms par colonne, logo de plateforme, latence en cinq barres (pouls toutes les 5 s, lissée 3/4–1/4), spectateurs en gris à la fin — `ServerMsg::Tab`, `tab_tick`, `draw_tab` (F1) | `identique` | « Registre des présences » |
| Amis (O) — nouveauté 26.x | liste d'amis | barre des amis `controls.rs:49` | `identique` | — |
| Interactions sociales (P) | masquer, signaler | touche P : un bouton par joueur présent, puis « Masquer » (son chat et sa voix) ou « Signaler » : dix motifs de Minecraft, et le signalement part aux gardiens du serveur (journal, `signalements.txt`, opérateurs présents) avec ses dix derniers messages, un par minute (`shared::signalement`, `Server::report`, G21 et G107) | `identique` | Les gardiens du serveur au lieu de Mojang |
| Capture d'écran (F2) | photo | PNG dans `captures/` nommé par la date et l'heure, numéroté s'il existe déjà, annoncé dans le chat — `capture_path`, `Gfx::capture` (F6) | `identique` | — |
| Changer de vue (F5, 3 vues) | 1re / 3e personne | `controls.rs:50`, `lib.rs:1691` | `identique` | — |
| Caméra cinématique (sans touche par défaut) | vidéos | le regard rattrape la souris en douceur, bascule par une touche à choisir, aucune par défaut depuis G30 (`cinematic`, G16) | `identique` | — |
| Plein écran (F11) | fenêtre | touche F11 (réglable), même réglage que l'option « Plein écran » (F6) | `identique` | — |
| Progrès (L) | objectifs | touche L (réglable) : l'emaki des exploits, onglets, arbre qu'on fait glisser, bulle de l'exploit survolé et son avancement (F5b) | `identique` | Emaki des exploits |
| Actions rapides (G) — nouveauté 26.x | raccourcis de serveur | touche G : la boîte que le serveur a choisie par `/dialogue actions_rapides {…}` ; ses boutons lancent leurs commandes (G21) | `identique` | — |
| Masquer l'interface (F1) | captures propres | plus de barre, viseur, pseudos, chat, main, contour du bloc ni bouton des amis ; les fenêtres restent (F6) | `identique` | « Mode estampe » (F1) |
| Effets de spectateur (F4) | vue des créatures | G30 : touche = (`Act::SpectatorFx`, réglable) : par les yeux d'un bombyx tout est vert, d'une araignée ou d'une jorōgumo l'image se démultiplie, d'une ombre les couleurs s'inversent (`screen_filter`) ; F4 ne change plus le mode | `identique` | Effets de spectateur sur =, comme Minecraft 26.3 |
| Barre rapide 1 à 9 | choisir une case | `controls.rs:51-59` | `identique` | — |
| Molette sur la barre rapide | choisir une case | `lib.rs:1732` | `identique` | — |
| Sauver / charger une barre (C / X, créatif) | boîtes à outils | C + chiffre garde la barre rapide, X + chiffre la recharge, neuf barres dans `barres.json` (`save_bar`, `load_bar`, `CreativeSlot`, G16) | `identique` | « Boîtes bentō » de barres |
| Contours des joueurs (spectateur) | repérer | touche « Contours des joueurs » (sans touche par défaut) : tenue en spectateur, tous les joueurs luisent à travers les murs (G21) | `identique` | — |
| Barre du spectateur (clic molette) | se téléporter | clic molette ou chiffre : neuf cases à la place de la barre rapide ; 1 « se téléporter à un joueur », 2 « à un membre d'une équipe » (les équipes en ligne, puis leurs membres, `ServerMsg::Teams`), 9 ferme ; la molette choisit la case et le clic la prend ; sans barre, la molette règle la vitesse de vol (0,005 par cran, de 0 à 0,2) (G21, G34) | `identique` | initiales au lieu des têtes |
| Réaffectation des touches, conflits signalés, réinitialiser | confort | `controls.rs:165-190`, `client/src/menu.rs:731-734` | `identique` | — |
| Bascule ou maintien (accroupi, course, attaque, utiliser) | confort, accessibilité | bascules pour accroupi, course, attaque et utiliser, page Accessibilité (G16) | `identique` | — |

## B2. F3 et outils de débogage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Écran F3 (images/s, XYZ, bloc, chunk, regard, biome, lumière, cible) | informations | `client/src/hud.rs:474-597` | `identique` (contenu proche, mise en page propre) | — |
| Graphiques F3 + 1/2/3 (profil, images, réseau) | performance | G31 : cachés par défaut ; F3 + 1 le profil (part de chaque étape de l'image, relevée chaque seconde), F3 + 2 les images et les ticks du serveur, F3 + 3 le ping (`hud.rs`, `prof::live`) | `identique` | — |
| Options F3 + F6 (choisir les lignes affichées) | personnaliser | F3 + F6 : chaque ligne de F3 « avec F3 », « toujours » (même sans F3) ou « jamais », gardé dans `debug.cfg` (G21) | `identique` | — |
| F3 + B : boîtes de collision | débogage | boîte blanche, hauteur des yeux en rouge, regard en bleu ; coupé par les infos réduites (`hitboxes`, G16) | `identique` | — |
| F3 + G : bordures de chunks | repérage | F3 + G (et F6 en plus) ; coupé par les infos réduites (`f3_combo`, G16) | `identique` | F3 + G (garder F6 en plus) |
| F3 + H : infobulles avancées | identifiants | durabilité et identifiant `epicube:…` dans l'infobulle, gardé dans les réglages (`adv_tips`, G16) | `identique` | — |
| F3 + D : effacer le chat | ménage | vide l'historique du chat (G16) | `identique` | — |
| F3 + A : recharger les chunks | rendu | remaille tous les chunks chargés (G16) | `identique` | — |
| F3 + T : recharger les ressources | packs | F3 + T, et le bouton des paramètres (`reload_asked`, G16) | `identique` | F3 + T aussi |
| F3 + F4 : sélecteur de mode de jeu | changer de mode | G30 : F3 + F4 ouvre le sélecteur (`mode_pick`) : quatre cases (créatif : herbe, survie : sabre de fer, aventure : ezu, spectateur : œil du Ryūjin), d'abord le mode d'avant, F4 passe au suivant, F3 lâchée le prend (`draw_mode_pick`) | `identique` | Sélecteur aux icônes d'Epicube |
| F3 + N : spectateur ↔ créatif | débogage | spectateur, puis retour au mode d'avant ; refusé sans triche (`prev_mode`, G16) | `identique` | — |
| F3 + C / I : copier position / données | partage | commande `/tp` de la position et du regard, ou `/poser` du bloc visé, dans le presse-papiers du système ; écrites dans le chat quand il n'y en a pas (navigateur) (`plat::copy`, G16) | `identique` | — |
| F3 + P : pause à la perte de focus | confort | bascule gardée dans les réglages (`pause_focus`, G16) | `identique` | — |
| F3 + L : profilage 10 s | performance | F3 + L : dix secondes mesurées, puis « profilage arrêté après X s et Y ticks (Z ticks par seconde) » et l'archive `debug/profilage/<date>-<partie>-<version>.zip` comme celle de Minecraft : rapport du système, fichier d'options, mesures du client (compte rendu, chaque image, chaque étape) et du serveur (ticks par seconde, ms par tick) ; le chemin se clique pour ouvrir le dossier (`prof::files`, `prof::archive`, `EV_FILE`, G21 et G108) | `identique` | Des CSV au lieu de l'enregistrement JFR de Java |
| F3 + Q : aide des raccourcis | aide | la liste des combinaisons dans le chat (G16) | `identique` | — |
| Infos de débogage réduites (règle/option) | anti-triche | règle `informations_reduites` et option « Infos de débogage réduites » : ni lieu, ni contrée, ni graine, ni F3 + B / G / C / I (G16) | `identique` | — |

## B3. HUD (en jeu)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Réticule | viser | croix cernée `hud.rs:634-639` | `identique` | — |
| Indicateur d'attaque sous le réticule | timing des coups | jauge (arme, arc, bouclier) `hud.rs:640-657` | `identique` | — |
| Barre rapide (9 cases) | objets en main | `hud.rs:665-705` | `identique` | — |
| Case de main secondaire | double maniement | case à gauche de la barre quand elle tient quelque chose (`draw_ui`, C6) | `identique` | — |
| Barre d'usure des objets | entretien | `client/src/ui.rs:184-192` | `identique` | — |
| Cœurs (10 × 2 PV) | vie | `hud.rs:706-737` | `identique` | — |
| Cœurs qui tremblent à ≤ 4 PV | alerte | ≤ 4 PV — `hud.rs` (F1) | `identique` | — |
| Vague des cœurs à la régénération, clignotement aux dégâts | lisibilité | vague sous régénération (tick modulo vie max + 5), clignotement tous les 3 ticks pendant 20 ticks (blessure) ou 10 (soin), vie perdue en pâle (G16) | `identique` | — |
| Cœurs d'absorption (dorés) | bonus | cœurs dorés au-dessus de la vie (`draw_ui`) | `identique` | — |
| Cœurs empoisonnés / extrêmes | état | `hud.rs:728-736` | `identique` | — |
| Cœurs flétris / gelés | état | cœurs noirs du tatari, cœurs de givre quand on est gelé (`draw_ui`) | `identique` | — |
| Faim (10 icônes) | nourriture | onigiris `hud.rs:738-750` | `identique` | — |
| Faim qui tremble sans saturation | alerte | le serveur dit quand la saturation est vide (`Starving`), les onigiris tremblent d'un point au tick modulo faim × 3 + 1 (G16) | `identique` | Onigiris qui tremblent |
| Armure (10 icônes au-dessus des cœurs) | défense | `hud.rs:709-719` | `identique` | — |
| Bulles d'air (10) | apnée | `hud.rs:752-757` | `identique` | — |
| Barre et niveau d'expérience | progression | `hud.rs:683-693` | `identique` | — |
| Nom de l'objet choisi (≈ 2 s puis fondu) | savoir ce qu'on tient | 40 ticks (fois la durée des notifications), fondu sur les 10 derniers (`name_t`, G16) | `identique` | — |
| Barre de boss | combat | `hud.rs:767-774` | `identique` | — |
| Icônes d'effets (haut droite) | durée des effets | un ofuda par effet en haut à droite, bienfaits sur une rangée, maux sur l'autre, mon de la couleur de l'effet, niveau, qui palit les dix dernières secondes ; la liste écrite (nom, niveau, temps) avec l'inventaire ouvert — `draw_effects` (F1) | `identique` | ofuda |
| Titre / sous-titre au centre | annonces | `/titre <joueurs> titre|soustitre|barre <texte>`, `effacer`, `reinitialiser`, `delais <apparition> <maintien> <depart>` ; titre ×4, sous-titre ×2, durées 10/70/20 ticks par défaut — `ServerMsg::Titles` (F1) | `identique` | — |
| Message au-dessus de la barre rapide (action bar) | infos brèves | `/titre … barre` : au-dessus de la barre rapide, trois secondes, la dernière en s'effaçant (F1) | `identique` | — |
| Sous-titres des sons | accessibilité | « Sous-titres » : en bas à droite, flèche du côté du son, trois secondes (F3) | `identique` | Onomatopées manga (« goro goro », « shaa ») |
| Chat (10 s affiché, 100 lignes) | discussion | `client/src/chatbox.rs:13-15` | `identique` | — |
| Liste des joueurs (Tab) | qui est là | voir plus haut (F1) | `identique` | — |
| Tableau des scores latéral | mini-jeux | `/tableau` : objectifs, scores, affichage sur le côté (C11, `draw_end`) | `identique` | Bannière nobori |
| Notifications (toasts) | progrès, recettes | rouleau qui glisse en haut à droite, 5 s chacun, l'un après l'autre, son de koto (rin pour une épreuve) (F5b) ; bannière « Nouvelles recettes » sous celle des exploits, qui montre tour à tour les objets appris et s'allonge des suivants (G13) ; G32 : les conseils du tutoriel en survie (se déplacer et regarder, trouver un arbre, l'abattre, ouvrir l'inventaire, fabriquer des planches), gardés dans les réglages | `identique` | — |
| Voile du sommeil | dormir | fondu au noir couché dans le futon (C10) | `identique` | — |
| Voile de portail | téléportation | dans le voile d'un torii : +0,0125 par tick, −0,05 dehors ; l'étoffe du torii sur tout l'écran, opacité a⁴ × 0,8 + 0,2 (G21), qui tournoie (deux voiles en sens contraires, G31) | `identique` | Voile de torii |
| Nausée (distorsion) | effet | image tordue et tournante à 7° par tick, montée en 7,5 s (C16) | `identique` | — |
| Longue-vue | zoom | tōmegane : zoom ×10, cercle noir (D14a) | `identique` | Lunette de bambou |
| Citrouille portée | masque | kabocha sculptée sur la tête (`draw_overlays`, D4f) | `identique` | Masque de kitsune |
| Givre (neige poudreuse) | froid | givre aux bords à mesure qu'on gèle dans la konayuki (`draw_overlays`, E2e) | `identique` | — |
| Vignette (selon la lumière) | ambiance | d'autant plus sombre que la lumière du ciel (selon l'heure) ou des blocs est faible — `draw_overlays` (F1) | `identique` | — |
| Voile sous l'eau / dans la lave | immersion | `hud.rs:601-606` | `identique` | — |
| Inclinaison à la blessure (sans voile rouge) | retour de coup | la tête penche, sans voile (F1) | `identique` | — |
| Indicateur de sauvegarde | confiance | petit éventail qui tourne en bas à droite, « Sauvegarde », à chaque enregistrement du monde (`Saving`, G16) | `identique` | Petit éventail qui tourne |
| Barre de localisation (26.x) | repérer les joueurs | la barre de repérage à la place de l'expérience, points de couleur à l'angle de leur direction (voir la fiche 03, G20) | `identique` | points ronds ou en ruban de fête |
| Vie de la monture / barre de saut | équitation | cœurs de la monture à la place de la faim, barre de saut à la place de l'expérience (D3d) | `identique` | — |
| Écran de mort (Réapparaître, Écran titre, score) | mort | « Vous êtes mort ! » (« Partie terminée ! » en extrême) sur un voile rouge qui monte, la cause, le score (l'expérience ramassée depuis l'apparition), « Réapparaître » (« Mode spectateur » en extrême) et « Écran titre » (à confirmer, sauf en extrême), actifs au bout d'une seconde ; Entrée réapparaît toujours — `ServerMsg::Died`, `draw_death` (F1) | `identique` | — |
| Contour du bloc visé | viser | `client/src/lib.rs:680-687` | `identique` | — |
| Fissures du minage | progression | `lib.rs:2689-2692` | `identique` | — |
| Barre de minage sous le réticule | progression | G31 : retirée ; l'avancement ne se voit qu'aux fissures du bloc, comme dans Minecraft | `identique` | — |

## B4. Écrans de conteneurs et d'inventaire

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Inventaire (sac 27 + barre 9 + armure + personnage) | gérer | `hud.rs:220-269` (poupée), `shared/src/proto.rs:118` | `identique` | — |
| Grille d'artisanat 2×2 de l'inventaire | fabriquer vite | grille 2 × 2 à côté de la poupée, et la liste des recettes 2 × 2 (`hud.rs`, `layout`) | `identique` | — |
| Établi 3×3 + livre de recettes | fabriquer | grille 3 × 3 et recueil de recettes (G13) : recettes apprises seulement, cinq onglets, filtre « fabricables », molette ; un clic remplit la grille (Maj : autant que possible), recette fantôme en filigrane s'il manque de quoi | `identique` | Recueil de recettes |
| Inventaire créatif (onglets, recherche) | créatif | dix onglets à icône au-dessus de la palette, dont la recherche (le clavier y écrit, sans accents, par mots) (G13, `shared/src/creatif.rs`) | `identique` | — |
| Four | cuire | fourneau kamado `proto.rs:120` | `identique` | — |
| Fumoir (2 × plus rapide) | cuire les aliments | gril shichirin `shared/src/blocks.rs:101` | `identique` | — |
| Haut fourneau | fondre les minerais | tatara (D8b) | `identique` | « Tatara » (four à tamahagane) |
| Coffre (27) | stocker | coffre tansu `lib.rs:2123` | `identique` | — |
| Grand coffre (54) | stocker | tansu double, 54 cases (D8a) | `identique` | Tansu double |
| Distributeur / dropper (écran 3×3) | régler | fenêtre de 3 × 3 (`WindowKind::Dispenser`, C15a) | `identique` | — |
| Trémie (écran 5 cases) | régler | fenêtre de 5 cases (`WindowKind::Hopper`, C15a) | `identique` | — |
| Enclume (réparer, combiner, renommer) | entretien | réparer, combiner (`hud.rs`, C8), renommer dans le champ du nom (G7, `nafuda::rename`, `ench::anvil_named`) | `identique` | — |
| Table d'enchantement (3 offres) | enchanter | autel `hud.rs:157-178` | `identique` | — |
| Marchand | commerce | `proto.rs:123` | `identique` | — |
| Alambic | potions | yakuen (`WindowKind::Brewing`, C9) | `identique` | — |
| Meule, métier à tisser, tailleur de pierre, cartographie, table de forgeron | ateliers | fenêtres de la meule toishi (C8) et du métier hataori (D5h : trois cases, les motifs proposés, l'aperçu de la bannière, `client/src/hud.rs`) ; ishikiri-dai (D8c : la pierre, ses coupes sur six colonnes avec leur nombre, la recette dorée, Maj-clic qui taille tout) ; kajiba (D8d : gabarit, pièce, métal, silhouettes des cases vides, flèche barrée sans recette) ; ezu-dai (D14c : l'ezu, le washi, l'ezu vierge ou la cloison shoji, ce qu'il fera écrit au-dessus de la flèche) | `identique` : l'ezu-dai dessine l'ezu qu'il donnera : agrandi dans un cadre plus petit, copié en deux feuilles, figé sous un cadenas (G37) | tailleur de pierre, table de cartographe |
| Balise | effets de zone | phare tōrō et sa fenêtre de pouvoirs (`WindowKind::Beacon`, D13h) | `identique` | — |
| Lutrin, livre et plume, panneau | écrire, lire | panneau sur ses deux faces (D6e), cahier et fude, soshi (D8f), kendai (D8g) | `identique` | — |
| Crafter (écran 3×3 + cases bloquées) | automatisation | fenêtre de l'artisan karakuri, cases condamnées, aperçu (C15b) | `identique` | — |
| Monture (selle, armure) | équitation | fenêtres des montures, du lama et du rakuda (D3d, D3e) | `identique` | — |
| Clic gauche / droit / Maj + clic | déplacer des piles | `hud.rs:186-190`, `docs/jouer.md:135-136` | `identique` | — |
| Glisser pour répartir (gauche : parts égales, droit : 1 par case) | répartir | égal, un par case, pile pleine en créatif (C6) | `identique` | — |
| Double clic : rassembler une pile | ranger | rassemble, piles entamées d'abord (C6) | `identique` | — |
| Touches 1–9 sur une case survolée : échange avec la barre | ranger vite | 1 à 9 et F sur une case (C6) | `identique` | — |
| Q / Ctrl + Q sur une case survolée | jeter | `ThrowSlot` (C6) | `identique` | — |
| Clic hors de la fenêtre : jeter le curseur | jeter | clic gauche : toute la pile, clic droit : une (`ThrowCursor`, G16) ; les fenêtres à boutons hors des cases (phare, métier, tailleuse, autel, enclume, marchand) ne jettent rien | `identique` | — |
| Infobulles (nom, enchantements) | information | `hud.rs:300-301`, `docs/jouer.md:131` | `identique` | — |

## B5. Menus

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Écran titre (Solo, Multijoueur, Realms, Options, Quitter) | entrée | un seul bouton « Jouer » qui ouvre l'écran Jouer entier : les modes qu'on héberge et les parties en ligne de l'annuaire d'Epicube Craft (nos Realms), le premier mode à monde gardé choisi ; puis Paramètres et Quitter côte à côte, Langue et Accessibilité (`menu.rs`, `Shell::open_play`) | `différent` | écart voulu (11 décembre) : Minecraft sépare Solo, Multijoueur et Realms en trois boutons |
| Panorama animé + texte jaune aléatoire | ambiance | le panorama de Minecraft (Panorama, CubeMap) : six vues d'un monde d'Epicube (un sanctuaire et son torii dans la savane, au bord de la mer) sur un cube autour de la caméra, 85° de champ, 10° vers le bas, 0,1° par tick ; derrière tous les menus hors partie, flou hors de l'écran titre ; la phrase jaune penchée qui bat (`panorama.rs`, G21 et G110) | `identique` | Le sanctuaire de la graine 7 |
| Boutons Langue et Accessibilité | réglages | G31 : sur l'écran titre, « Langue » (français, anglais, japonais) et « Accessibilité » ; aussi dans les paramètres | `identique` | — |
| Liste des mondes (créer, supprimer, reprendre) | solo | `menu.rs:201-219` | `identique` | — |
| Liste de serveurs, connexion directe | multijoueur | les parties en ligne de l'annuaire d'Epicube Craft (`annuaire/`, `browser.rs`), avec leur ping ; une partie privée ne se montre qu'aux amis de l'hôte (les amis du compte Epicube Hub) : « Demander », l'hôte accepte ou refuse dans la barre des amis, ou il invite un ami (« Inviter ») qui entre d'un clic (`invitations.rs`) ; pas de réseau local, de serveurs gardés ni d'adresse à taper | `différent` | écart voulu (11 décembre) : rejoindre ses amis comme sur Fortnite ou Steam, sans port ni adresse |
| Menu pause : Reprendre | reprendre | `menu.rs:855` | `identique` | — |
| Menu pause : Progrès, Statistiques | suivi | boutons Exploits et Statistiques (F5) | `identique` | Emaki des exploits et carnet du pèlerin |
| Menu pause : Ouvrir en LAN | réseau local | rien à ouvrir : la partie est en ligne dès sa création ; l'hôte invite ses amis depuis la barre des amis | `différent` | écart voulu (11 décembre) : pas de réseau local |
| Menu pause : Options | réglages | `menu.rs:849-860` | `identique` | — |
| Menu pause : Sauvegarder et quitter | sortir | `menu.rs:878` | `identique` | — |
| Difficulté (dans Options) | réglage | dans le menu pause et, en jeu, sur la page des paramètres (G29) | `identique` | — |
| Crédits / fin | récompense | la première sortie de Takamagahara par son torii : un poème du voyage puis le générique, qui défilent ; Échap les passe ; « déjà vu » gardé dans la sauvegarde du joueur (VX73, G21) | `identique` | Poème du voyage, à nous |

## B6. Options vidéo

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Distance d'affichage 2–32 (12 par défaut) | portée | 2–32, 12 par défaut (`settings.rs`, G16) | `identique` | — |
| Distance de simulation 5–32 (12) | portée de la logique | page Performances, 5–32 (12), envoyée au serveur : les ticks aléatoires (cultures, feuilles, neige) vivent dans ce rayon, sans dépasser la vue (G21) ; G29 : les créatures aussi, hors de ce rayon (et des chunks gardés) elles sont figées | `identique` | — |
| Champ de vision 30–110 (70) | confort | 30–110 (70) `settings.rs` | `identique` | — |
| Échelle de l'interface (auto, 1–n) | lisibilité | `settings.rs:95,169-180` | `identique` | — |
| Synchro verticale | fluidité | `menu.rs:810` | `identique` | — |
| Images par seconde max (10–260, illimité) | performance | `menu.rs:760` | `identique` | — |
| Plein écran / résolution plein écran | fenêtre | G34 : « Plein écran » et « Définition » : l'actuelle (sans changer de mode) ou l'une des définitions de l'écran, en plein écran exclusif (`fullscreen_for`, `video_modes`, `menu.rs`) | `identique` | — |
| Luminosité (gamma) | voir la nuit | curseur « Luminosité » 0–100 % (50 %), courbe claire de Minecraft au-dessus de 50 % `shader.wgsl` `gamma` | `identique` | — |
| Nuages (rapides / détaillés / non) + distance | décor | détaillés (boules face à la caméra), rapides (galettes à plat) ou non, distance de 2 à 128 chunks, arrêtée au brouillard (G29, `menu.rs`, `push_clouds`) | `identique` | nuages d'anime |
| Particules (toutes / réduites / minimales) | performance | page Performances, trois crans `settings.rs` `particles` | `identique` | — |
| Lissage de la lumière (AO) | rendu | lumière lissée aux coins des faces (`client/src/mesh.rs`) ; G29 : se coupe dans les performances, chaque face prend alors la lumière de la case devant elle (`mesh::SMOOTH`) | `identique` | — |
| Mélange des biomes | rendu | teintes adoucies (`client/src/mesh.rs`) ; G29 : rayon de 0 (aucun) à 7, 2 par défaut comme Minecraft (`mesh::BLEND`) | `identique` | — |
| Ombres des entités | rendu | rond sombre sous chaque créature et joueur, rayon selon sa taille (moitié pour un petit), à 16 blocs au plus, qui pâlit avec la hauteur ; option « Ombres des créatures » (G21) | `identique` | — |
| Distance des entités | performance | curseur 50–500 % : 64 blocs × la taille moyenne de la créature × le facteur (G21) | `identique` | — |
| Niveaux de mipmap, filtrage, anisotropie | rendu | mipmaps 0–4, filtrage aucun / RGSS / anisotrope (2×, 4×, 8×), dans le shader des blocs (G21) | `identique` | — |
| Balancement de la vue | confort | `menu.rs:813` | `identique` | — |
| Effets de distorsion, effets de champ de vision | accessibilité | page Accessibilité, curseurs 0–100 % (nausée, vitesse, sprint) | `identique` | — |
| Indicateur d'attaque (réticule / barre / non) | réglage | sous le viseur / dans la barre / non, page Accessibilité | `identique` | — |
| Fondu des chunks, transparence améliorée, feuilles découpées | rendu | fondu de 0 à 1,5 s (0,75) depuis la couleur du brouillard, transparence triée avant l'eau, feuilles pleines quand l'option est coupée (G21) | `identique` | — |
| Préréglages graphiques | simplicité | G33 : page Performances, « Préréglage graphique » rapide / détaillé / fabuleux (les valeurs de GraphicsPreset : mélange des biomes, vue, simulation, lissage, nuages et leur distance, particules, mipmaps, ombres, distance des entités, flou des menus, feuilles, transparence, filtrage), « personnalisé » dès qu'un réglage s'en écarte (`Settings::apply_preset`) | `identique` | sans priorité des mises à jour de chunks ni rayon de la météo, qu'Epicube ne règle pas |
| Limite d'images à l'inactivité | économie | fenêtre cachée : 10 images ; sans rien toucher : 30 après une minute, 10 après dix (option « absent » / « réduite »), page Performances (G16) | `identique` | — |

## B7. Options de son

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Volume général | réglage | `menu.rs:637` | `identique` | — |
| Musique | réglage | `menu.rs:638` | `identique` : 100 % par défaut (G16) | — |
| Disques (juke-box) | réglage | « Rekōdo et taiko » : chikuonki, taiko et blocs à notes `audio.rs` `Cat::Records` | `identique` | — |
| Météo | réglage | pluie et tonnerre `Cat::Weather` | `identique` | — |
| Blocs | réglage | casse, pose, coups, mécanismes `Cat::Blocks` | `identique` | — |
| Créatures hostiles | réglage | cris des créatures hostiles (`mobs::hostile`) | `identique` | — |
| Créatures amicales | réglage | cris des autres créatures | `identique` | — |
| Joueurs | réglage | pas, coups, blessures, repas, ramassage `Cat::Players` | `identique` | — |
| Ambiance | réglage | `menu.rs:640` | `identique` : 100 % par défaut (G16) | — |
| Voix | réglage | voix des joueurs `menu.rs:649` | `identique` | — |
| Interface (UI) — 26.x | réglage | clics des boutons et des cases `Cat::Ui` | `identique` | — |
| Périphérique de sortie | réglage | « Sortie du son » : celle du système ou l'une des sorties de la machine, page Son (G21) | `identique` | — |
| Afficher les sous-titres | accessibilité | « Sous-titres » : en bas à droite, flèche du côté du son, trois secondes ; chaque bruitage et chaque cri a le sien | `identique` | — |
| Audio directionnel (HRTF) | immersion | « Audio directionnel » sur la page Son (G104, `audio::binaural`) : chaque bruitage placé se rend pour deux oreilles — l'oreille lointaine l'entend plus tard (écart interaural de Woodworth, au plus 0,66 ms), plus bas et plus sourd (ombre de la tête jusqu'à 1,2 kHz), et ce qui vient de derrière s'assourdit (pavillon, jusqu'à 5 kHz) ; sans l'option, la stéréo gauche/droite ; un modèle de tête plutôt que les réponses mesurées d'OpenAL | `identique` | — |
| Fréquence de la musique, annonce du morceau | confort | ordinaire / fréquente / continue ; « ♪ titre — auteur » jamais (par défaut depuis G29), au menu de pause, ou aussi en jeu (cartouche en haut à gauche) | `identique` | — |
| Atténuation des sons (en ligne droite sur 16 blocs) | où est le bruit | `audio::spatial`, portée 16 par défaut, plus pour les sons forts | `identique` | — |
| Humeur des grottes (`ambient.cave`) | inquiétude dans le noir | 20 fois par seconde un bloc d'air à 8 blocs ; monte de (1 − lumière)/6000 dans le noir, baisse au ciel ; pleine : « Bruits inquiétants » au-delà du bloc — `lib.rs` `cave_sounds` | `identique` (règles) ; sons fabriqués par le programme | — |
| Musiques par biome, sous l'eau, en créatif | ambiance des lieux | `musique/<contrée>_<n>` d'abord, sinon deux fois sur trois un des trois morceaux que le jeu compose pour la contrée (`kyoku.rs` : seize styles sur les gammes japonaises, un par famille de contrées de la surface et de Yomi), sous l'eau dans une mer ou une rivière Minasoko (étouffée), en créatif Tsukuru ; le niveau de chaque morceau est ramené à celui des autres | `identique` | Morceaux composés par le jeu (G112) |

## B8. Contrôles et souris

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sensibilité 0–200 % | visée | 0–200 % `settings.rs` | `identique` | — |
| Inverser la souris (X / Y) | confort | haut-bas et gauche-droite, page Accessibilité (`invert_x`, G16) | `identique` | — |
| Sensibilité et défilement discret de la molette | confort | 0,01 à 10 sur une échelle logarithmique, « Défilement par crans » (G21) | `identique` | — |
| Saut automatique | confort | page Accessibilité, monte une marche d'un bloc en marchant | `identique` | — |
| Bascule accroupi / course | accessibilité | deux bascules, page Accessibilité | `identique` | — |
| Fenêtre du double appui (0–10 ticks) | confort | 0 à 10 ticks, 7 par défaut (`sprint_window`, G16) | `identique` | — |
| Ctrl + clic = clic droit (Mac) | portables | option, active par défaut sur Mac (G21) | `identique` | — |
| Onglet « objets d'opérateur » | créatif | « Objets d'opérateur » : blocs de commande, gabarits, assembleurs, tests, barrière, lumière, bâton de débogage, wagonnet de commande ; visible avec l'option et le droit aux commandes, sinon caché aussi de la recherche (G21) | `identique` | — |

## B9. Accessibilité

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Narrateur (et raccourci Ctrl + B) | lecture d'écran | désactivé / tout / chat / système, Ctrl + B (option) ; la voix de la machine lit le chat, le titre des écrans et ce que la souris survole (`narrateur.rs`, G21) | `identique` | — |
| Contraste élevé (menus) | lisibilité | boutons noirs bordés de blanc, jaunes au survol (G21) | `identique` | — |
| Contour de bloc à fort contraste | lisibilité | « Contour du bloc contrasté » : contour d'encre épais et clair | `identique` | — |
| Opacité du fond de texte (chat / partout) | lisibilité | curseur « Fond des textes » 0–100 % `chatbox.rs` | `identique` | — |
| Flou du fond des menus | confort | 0–10 (5) : la pause et les paramètres floutent la scène, les inventaires non (G21) | `identique` | — |
| Pulsation de l'obscurité, inclinaison aux dégâts (échelles) | confort | deux curseurs 0–100 %, page Accessibilité | `identique` | — |
| Masquer les éclairs | photosensibilité | « Masquer l'éclat des éclairs » : plus de flash du ciel | `identique` | — |
| Vitesse et force de la lueur d'enchantement | confort | deux curseurs (50 % et 75 %) sur la lueur des objets enchantés (G21) | `identique` | — |
| Durée des notifications | lisibilité | facteur de 0,5 à 10 sur les rouleaux d'exploits, la bannière des recettes et le nom de l'objet (`toast_time`, G16) | `identique` | — |
| Vitesse du panorama, logo monochrome, textes aléatoires masqués | confort | vitesse du panorama (0 à 1, fois 0,1° par tick), titre en blanc, phrases jaunes penchées qui battent (les nôtres, et celles de certains jours) que l'on peut masquer (G21 et G110) | `identique` | Phrases à nous (« Itadakimasu ! ») |
| Tourner avec le wagonnet | confort | option : le regard suit les virages du wagonnet (G21) | `identique` | — |
| Police Unicode forcée, variantes de glyphes japonais | lisibilité | G75 : police japonaise à points Misaki Gothic (美咲ゴシック, police libre ; 7 171 caractères : kana, kanji des niveaux 1 et 2 de JIS, ponctuation et formes pleine chasse), sur la grille de huit rangées de la police du jeu, `client/src/font.rs` et `client/src/police/` ; tout caractère qu'elle connaît s'écrit dans le chat, les panneaux, les livres et l'interface ; option « Police Unicode forcée » (Accessibilité, 2e page) : l'ASCII passe lui aussi à cette police ; les glyphes sont toujours les variantes japonaises (la police est japonaise) ; saisie par méthode d'entrée (kana, kanji) dès que le clavier sert à écrire | `identique` | — |
| Langue | traduction | français, anglais ou japonais (menus, boutons, réglages : `langue.rs`, G21 et G75) ; les noms des objets, des blocs et des créatures, lus comme des phrases françaises et récrits dans l'ordre de l'anglais (« Lime Shikkui Stairs ») ou du japonais (« 黄緑色の漆喰の階段 », les mots japonais en kanji, sinon en katakana), et les attributs de l'info-bulle (« When in Main Hand: », « Attack Damage ») (`namae.rs`, G113) | `identique` | Les noms japonais du jeu gardent leur rōmaji en anglais |

## B10. Chat et commandes côté client

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Suggestions de commandes et d'arguments | aide | `docs/jouer.md:166-171` | `identique` | — |
| Tab pour compléter | saisie | `docs/jouer.md:169` | `identique` | — |
| Flèches : historique des messages envoyés | saisie | `chatbox.rs:23` | `identique` | — |
| Erreur de commande en rouge | aide | `docs/jouer.md:171` | `identique` | — |
| Liens cliquables (avec confirmation) | partage | liens http(s) soulignés ; un clic demande « Ouvrir ce lien ? » (ouvrir, copier, annuler), selon les options (G21) | `identique` | — |
| Options du chat (visibilité, couleurs, opacité, échelle, largeur, hauteur, interligne, délai) | confort | page « Options du chat », mêmes bornes et mêmes formules que ChatComponent (G21) | `identique` | — |
| Brouillon conservé à la fermeture (26.x) | confort | option « Brouillon du chat » : Échap garde le texte, Entrée l'envoie et l'efface (G21) | `identique` | — |
| Masquer les messages correspondants, chat sécurisé | modération | les joueurs masqués ne s'entendent plus (chat et voix) (G21) ; le chat signé : chaque message d'un joueur à compte porte la signature de sa clé de session (celle que le jeton du service de comptes certifie, comme la clé de profil de Mojang), que le serveur vérifie (signature fausse ou rang qui recule : renvoyé) et relaie, et que chaque client vérifie avec le jeton de l'auteur ; non sûr (barre grise), modifié, erreur ; « Seulement le chat signé » cache les messages non sûrs ; cinq et sept minutes d'expiration (`shared::shuin`, G111) | `identique` | Le jeton d'Epicube Hub au lieu du certificat de Mojang |
| Chuchotement | privé | type WHISPER `shared/src/proto.rs:49` | `identique` | — |

## B11. Caméra et vue

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| 1re personne, 3e de dos, 3e de face | cadrage | `lib.rs:2455-2464` | `identique` | — |
| Champ de vision élargi en courant (≈ +15 %) et en vol (+10 %) | sensation de vitesse | `lib.rs:2448` | `identique` | — |
| Balancement en marchant | immersion | `lib.rs:2441` | `identique` | — |
| Bras en 1re personne | immersion | `docs/jouer.md:39` | `identique` | — |
| Caméra cinématique lissée | vidéos | le regard rattrape la souris en douceur (`cinematic`, G16) | `identique` | — |
| Capture d'écran (dossier screenshots) | souvenirs | PNG dans `captures/`, date et heure, jamais écrasée (`capture_path`, F6) | `identique` | — |
| Capture panoramique (commande de débogage) | fonds d'écran | F3 + F2 : six vues à 90° (quatre de côté, le ciel, le sol), sans interface, sans main ni contour, chacune dessinée hors écran en 4096 sur 4096 puis réduite quatre fois par moyenne (1024 sur 1024), `panorama_0.png` à `panorama_5.png` ; « Capture d'écran enregistrée » et le dossier, qui se clique (`Gfx::begin_pano`, `gfx::downscale`, G21 et G109) | `identique` | Un dossier daté par panorama dans `captures/` au lieu d'écraser le précédent |

## B12. Son

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sons de blocs par matériau (poser, casser, frapper, pas, chute) | retour sonore | casse_*, coup_*, pas_* (`audio/sfx`) | `identique` | — |
| Sons positionnés dans l'espace (atténuation linéaire, 16 blocs) | repérage | en ligne droite sur 16 blocs, plus pour les sons forts (`audio::spatial`, F3) | `identique` | — |
| Sons d'ambiance des grottes (au hasard, selon l'obscurité) | tension | humeur des grottes et bruits inquiétants (`cave_sounds`, F3) | `identique` | — |
| Boucles d'ambiance de biome (nouveautés 26.x : oiseaux, insectes…) | décor | jour, nuit, vent, sous l'eau, Yomi, feu, eau, lave `lib.rs:1602-1610` | `identique` | — |
| Musique selon la situation (menu, jeu, créatif, sous l'eau, Nether par biome, End, boss, crédits) | ambiance | menu, jour, ciel, Yomi par contrée, boss, mort, sous l'eau, créatif, par contrée, et le générique de fin qui joue en boucle tant que défilent les crédits (`audio.rs`, `kyoku.rs`, F3) | `identique` | Morceaux par contrée (bambouseraie, montagne…) composés par le jeu |
| Silence aléatoire entre les morceaux | respiration | `audio.rs:55-58` | `identique` | — |
| Disques de musique et juke-box | collection | chikuonki et 22 rekōdo (D16g) | `identique` | Disques de shellac et gramophone chikuonki |
| Sons de pluie et de tonnerre | météo | fabriqués par le programme (C5) | `identique` | — |
| Timbres du bloc musical | musique | 20 timbres selon le bloc dessous (`server/src/signal.rs`, `instrument`), dont les 4 rappa de l'akagane (D4c) ; les têtes de créatures sur le tambour prêtent leur voix (D16c) | `identique` | — |
| Sous-titres des sons | accessibilité | voir B7 (F3) | `identique` | Onomatopées en katakana stylisé |

## B13. Particules principales

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Éclats de bloc cassé | retour visuel | `lib.rs:289-295,1509-1520` | `identique` | — |
| Éclats pendant le minage (frapper un bloc) | retour visuel | un éclat de la face frappée par tick `tsubu::crack` | `identique` | — |
| Coup critique | combat | étincelles `lib.rs:1350-1357` | `identique` | — |
| Coup enchanté, balayage, indicateur de dégâts | combat | croissant du balayage, cœurs sombres sur la créature frappée `tsubu::sweep`, `tsubu::damage` ; G26 : le coup critique fait jaillir ses étincelles autour de la cible, le coup enchanté (Tranchant, Châtiment, Fléau) les siennes, bleues, vues de tous à 32 blocs (`Server::puffs`) | `identique` | Trait de sabre (zan) en croissant |
| Fumée et flamme des torches | lumière vivante | torches, bonbori (flamme verte), bougies, fourneaux allumés, stèle maudite `tsubu::animate` | `identique` | — |
| Poussière de redstone (fil alimenté) | lire un circuit | points de ki selon la force, sur le fil et les torches de ki | `identique` | — |
| Éclaboussures, bulles, gouttes de pluie | eau | bulles (colonnes, plongée), gouttelettes de pluie au sol autour de soi (10 × pluie² par tick à 10 blocs) | `identique` | — |
| Gouttes (eau, lave) sous les plafonds | indices de grotte | une fois sur dix sous un bloc plein portant de l'eau ou de la lave, et des feuillages sous la pluie | `identique` | — |
| Bulles de lave | danger | une fois sur cent à la surface, retombe | `identique` | — |
| Explosion (nuage et éclair) | spectacle | nuage blanc et fumée `tsubu::explosion` | `identique` | Hanabi qui s'épanouit |
| Cœurs (élevage, apprivoisement) | retour d'action | cœurs des naissances et des kesaran | `identique` | Petits cœurs manga |
| Villageois content / fâché, poudre d'os (étoiles vertes) | retour d'action | éclats verts et nuages rouges des villageois ; G26 : l'engrais qui prend (à la main ou par le lanceur) fait naître quinze étoiles vertes dans la case (`fertilizer_puffs`) | `identique` | Étoiles kira-kira |
| Notes du bloc musical | musique | notes onpu des chikuonki | `identique` | Notes de taiko |
| Portail | magie | points violets du voile du torii, fumée du portail céleste | `identique` | Pétales qui tourbillonnent dans le voile de torii |
| Enchantement (glyphes vers la table) | magie | glyphes des bibliothèques à deux pas vers l'autel (1/16) | `identique` | Kanji flottants vers l'autel |
| Manger (morceaux d'objet) | retour d'action | G26 : des éclats de l'aliment lui-même devant la bouche, toutes les 4 ticks passé le début, les nôtres et ceux des autres qui mangent (`ClientMsg::Eating`, `act::EAT`), avec le bruit | `identique` | Grains de riz |
| Fumée de feu de camp, cendres et âmes (Nether) | ambiance | colonne de fumée de l'irori allumé et ses braises ; flammes bleues des onibi ; G29 : l'air de chaque contrée de Yomi aux chances de Minecraft : spores rouges chez les higanbana, cendres dans la vallée des âmes, cendres blanches sur les coulées de basalte, spores bleues chez les asagi, rien dans les landes de braise (`tsubu::animate`) | `identique` | Cendres et feux follets à Yomi |
| Effets de potion (tourbillons colorés) | état | tourbillons autour de soi (1/15 par tick) ; G26 : chacun de la couleur d'un de ses effets tiré au hasard, et autour des autres joueurs et des créatures (une chance sur 4 par tick, 15 s'ils sont invisibles ; `ServerMsg::Swirls`) | `identique` | — |
| Feuilles qui tombent (26.x), pétales de sakura | saisons | une feuille sur cent tirages sous un feuillage, un pétale sur dix sous les sakura, rouge sous les érables | `identique` | — |
| Commande `/particle` | cartes, spectacles | `/particule <nom>[{options}] [x y z] [dx dy dz] [vitesse] [nombre] [force|normal] [joueurs]` : les 128 genres de 26.3, par notre nom ou le sien, avec leurs options en SNBT (couleur, taille, bloc, objet, but, attente) (G25, `tsubu::MORE`) | `identique` | — |

---

## Ajouts d'Epicube, hors décompte

Ces réglages n'ont pas d'équivalent dans Minecraft Java 26.3 (qui n'a que la définition du plein écran, notée en
B6) : ils ne comptent ni comme `identique` ni comme écart.

| Ajout | Rôle | Epicube |
|---|---|---|
| Résolution de rendu (50/75/100 %) | performance | le monde se dessine à une fraction de la définition de l'écran, l'interface reste nette (`settings.rs`) |
| Chat vocal | parler aux joueurs proches | V pour parler ; les joueurs masqués ne s'entendent plus |

---

## Phase G proposée (lots, après le recomptage du 5 décembre 2026)

Les lots de l'ancien ordre de travail sont faits (phases A à F). Au recomptage du 5 décembre restaient 63 lignes
`différent` et 51 `absent` ; après G113, toutes les lignes sont `identique` (le 11 décembre, l'écran titre repasse
à un seul bouton « Jouer », et la liste de serveurs et l'ouverture en LAN cèdent la place aux parties en ligne et aux invitations, écarts voulus, `différent`) ; la résolution de rendu et le chat
vocal, ajouts d'Epicube sans équivalent dans Minecraft, sont décrits à part (« Ajouts d'Epicube, hors décompte »).
Quelques écarts sont voulus et ne demandent rien : écran titre « Jouer », annuaire des parties et invitations (pas de réseau local),
résolution de rendu, barre de minage, chat vocal, police pixel.

| # | Lot | Lignes | Ampleur |
|---|---|---|---|
| G1 | **Poussoirs et circuits, la fin** | fait (lot G6 du plan) sauf les têtes sur le tambour et le recalcul du seul réseau touché : bloc en mouvement 2 ticks et entités poussées en douceur, crachat du collant ; cadran solaire à la lumière du ciel ; cible des autres projectiles (8 ticks) ; plateaux lestés à 10 ticks ; balance sur le daiza et le cœur de kodama ; têtes sur le tambour ; recalcul du seul réseau touché ; compost mûr après 20 ticks | moyenne |
| G2 | **Rails alimentés** | fait (lot G6 du plan) : +0,06 bloc/tick à chaque tick, frein ×0,5 et arrêt sous 0,03, départ dos au mur | petite |
| G3 | **Blocs gorgés d'eau** | fait (lot G5 du plan) : escaliers, demi-blocs, lanternes, barrières… tenant une source, l'eau qui en coule | grosse |
| G4 | **Fluides, feu, explosions : les restes** | fait (lots G3, G4 et G6 du plan) : courant qui emporte les créatures ; basalte ; brûlage accru des contrées humides et pluie qui bloque l'embrasement ; explosif amorcé en entité ; mèche de 80 ticks partout ; objets au sol détruits ; ancre de réapparition (puissance 5) | moyenne |
| G5 | **Touches et F3** | P, G, C / X, caméra cinématique, spectateur (contours, barre, F4 aux effets), bascules attaquer/utiliser, double appui réglable, inversion X, molette, Ctrl + clic, onglet d'opérateur ; F3 + B, G, H, D, A, T, N, C, I, P, L, Q, F4, F6, graphiques, infos réduites ; capture panoramique | moyenne |
| G6 | **Écran de jeu et inventaires** | vague/clignotement des cœurs, faim qui tremble, nom de l'objet 2 s, notifications des recettes, voile de portail, indicateur de sauvegarde, barre de localisation ; livre de recettes, créatif à onglets et recherche, renommage, clic hors de la fenêtre, aperçu de la carte à l'ezu-dai | moyenne |
| G7 | **Menus et options vidéo/son** | panorama, langue et accessibilité sur l'écran titre, difficulté dans les options, crédits ; défauts (12 chunks, volumes 100 %, annonce « jamais ») ; distance de simulation, entités, ombres, mipmaps, nuages, AO et mélange réglables, fondu des chunks, inactivité, résolution plein écran ; périphérique de sortie, HRTF | moyenne |
| G8 | **Accessibilité, langues et chat** | narrateur, contraste élevé, flou des menus, lueur d'enchantement, durée des notifications, panorama/logo, tourner avec le wagonnet, police et glyphes ; langues (japonais, anglais) ; options du chat, liens, brouillon, masquage | grosse |
| G9 | **Musiques et particules** | morceaux par contrée et crédits ; étincelles du coup enchanté, étoiles de l'engrais, miettes à la couleur de l'aliment, cendres propres à chaque contrée de Yomi, tourbillons colorés et vus des autres, genres de `/particule` | petite à moyenne |

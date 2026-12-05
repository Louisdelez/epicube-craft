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

| Domaine | Éléments | `identique` | `différent` | `absent` |
|---|---:|---:|---:|---:|
| A — Logique des blocs | 214 | 77 (36 %) | 52 (24 %) | 85 (40 %) |
| B — Interface et contrôle | 231 | 64 (28 %) | 49 (21 %) | 118 (51 %) |
| **Total** | **445** | **141 (32 %)** | **101 (23 %)** | **203 (46 %)** |

Lecture rapide : le **cœur des circuits** (force 0–15, charges fortes/faibles, délais de lanterne, relais,
balance, daruma, lampe, grillage, sceau, limite de 12 blocs) est déjà calqué sur Minecraft au tick près.
Les gros trous sont ailleurs : **pas de feu du tout**, des **fluides simplifiés**, des **explosions** sans
résistance des blocs, une **agriculture** à 4 stades sans plantes « verticales » (canne, cactus qui pousse),
pas d'**abeilles**, et côté interface pas de **sous-titres**, d'**accessibilité**, de **particules** courantes
ni de plusieurs touches de base (main secondaire, choisir le bloc, liste des joueurs, capture d'écran).

## Les 15 manques les plus importants (classés)

1. **Le feu** (bloc de feu, âge 0–15, tick toutes les 30–39, table d'inflammabilité, lave et briquet qui
   allument, pluie qui éteint) — totalement absent ; il manque aussi pour les explosions, la lave, les flèches.
2. **Écoulement fidèle des fluides** : recherche du trou le plus proche (4 blocs eau, 2 lave), règle des
   3 sources, eau qui **casse** torches/fils/cultures, lave à 30 ticks (10 et portée 7 à Yomi), pierre et
   basalte.
3. **Explosions par rayons** avec **résistance aux explosions** par bloc, dégâts quadratiques avec exposition,
   explosif devenu entité (qui tombe, est poussé), mèche courte 10–29 ticks en chaîne, rien sous l'eau.
4. **Fidélité des poussoirs** : quasi-connectivité, blocs collants (slime/miel), poussoir collant qui
   « crache » sur impulsion courte, mouvement en 2 ticks avec entités poussées progressivement.
5. **Distributeur (dispenser) distinct du lâcheur (dropper)** avec ses actions (seaux, poudre d'os, explosif,
   armure…), et tailles d'inventaire 9 / 5 au lieu de 27 pour distributeur et trémie.
6. **Plantes qui manquent ou ne poussent pas** : canne à sucre, cactus (présent mais inerte), champignons,
   varech, pastèque, pomme de terre/betterave, lianes, cacao, verrues — la base des fermes automatiques.
7. **Cultures fidèles** : 8 stades (Epicube 4), seuil de lumière ≥ 9, humidité 0–7 de la terre labourée,
   pousse d'arbre en 2 étapes de 1/7, herbe qui s'étend sous conditions de lumière.
8. **Rails en pente, rail activateur et wagonnets spéciaux** (coffre, trémie, explosif, fourneau) ;
   accélération et freinage des rails alimentés aux bons chiffres.
9. **Glace, neige et blocs qui tombent** : fonte à lumière > 11, glace cassée → eau, gel des biomes froids,
   chute en entité (délai 2 ticks, gravité 0,04), poudre de béton, enclume et concrétion qui tombent.
10. **Élevage aux bons chiffres** : recharge 300 s (Epicube 120), croissance 1 200 s (Epicube 180), recherche
    du partenaire à 8 blocs, ponte 300–600 s, lait, selle, teintures, repousse de la laine en broutant.
11. **Abeilles et ruches** (miel 0–5, pollinisation, fumée, lecture au comparateur) — absent.
12. **Composants modernes** : capteur de vibrations (sculk), cuivre et ampoules, crafter, cloche, lutrin,
    coffre piégé, plaques lestées, bouton en bois (30 ticks, flèches), minerai qui luit.
13. **Touches de base** : accroupi/courir **inversés** (Epicube Maj = courir, Ctrl = accroupi), main
    secondaire (`F`), choisir le bloc (clic molette), liste des joueurs (`Tab`), masquer l'interface (`F1`),
    capture (`F2`), plein écran (`F11`), modes « basculer » pour accroupi/courir.
14. **Sous-titres, accessibilité et sons par catégorie** : 11 catégories de volume dans Minecraft contre 5,
    pas de sous-titres, pas de narrateur, pas de contraste élevé, pas de luminosité (gamma).
15. **Particules courantes** : fumée et flamme des lanternes, éclaboussures et bulles, poussière de
    redstone, cœurs d'élevage, poudre d'os, explosion, notes, gouttes — seuls les éclats de bloc et les
    étincelles de coup critique existent.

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
| Clic sur un fil isolé : point ↔ croix | fil qui n'alimente pas ses côtés | — | `absent` | Clic sur la poudre : « tache de ki » (point) ou « croix de ki » |
| Fil instantané (même tick) | les fils ne retardent rien | fils recalculés au battement suivant l'action d'un joueur (jusqu'à 2 ticks) `signal.rs:72-75` | `différent` | Recalculer dès la pose/le levier, sans attendre le battement |
| Évaluation globale du réseau (évaluateur expérimental) | ordre indépendant des coordonnées | tout le réseau de la dimension recalculé `signal.rs:304` | `différent` (même esprit, mais tout le monde, à chaque changement) | Ne recalculer que le réseau connexe touché |
| Ticks planifiés avec priorités (−3 à +3) | ordre exact des chaînes de répéteurs | file `pending` sans priorité `signal.rs:197` | `différent` | Ajouter la priorité (relais vers relais d'abord, extinction ensuite) |
| Un seul changement en attente par composant | allonge les impulsions trop courtes | `busy` `signal.rs:350` | `identique` | — |
| Ordre fixe des voisins (O, E, B, H, N, S) + pile anti-récursion | réactions de voisins dans le même tick | `world.updates` traité toutes les 5 ticks `server/src/sim.rs:53` | `différent` (jusqu'à 250 ms de retard, ordre de hachage) | File de voisins immédiate, ordre fixe |

## A2. Sources de signal

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Levier | source 15 permanente, charge forte le support | levier de bambou `shared/src/signal.rs:140,157` ; bascule `server/src/lib.rs:2131` | `identique` | — |
| Bouton de pierre (20 ticks) | impulsion | sceau hanko, 10 bat. = 20 ticks `server/src/signal.rs:29` | `identique` | — |
| Bouton de bois (30 ticks, activé par flèches) | impulsion longue, déclenchable à distance | — | `absent` | « Sceau de bois de kiri » : 30 ticks, une flèche le presse |
| Plaque de bois (toutes entités, objets compris) | détecteur de passage | plancher rossignol (joueurs, créatures, objets) `signal.rs:213` | `identique` | — |
| Relâchement 20 ticks après le départ | durée d'appui | `PLATE_BEATS` = 10 bat. `signal.rs:31` | `identique` | — |
| Plaque de pierre (joueurs et créatures seulement) | ignore les objets jetés | — | `absent` | « Dalle de sanctuaire » : ne sent que les êtres vivants |
| Plaque lestée légère (1 à 15 selon le nombre d'entités, max 15) | signal analogique par comptage | — | `absent` | « Plateau de balance à riz léger » : ⌈n/15 × 15⌉ |
| Plaque lestée lourde (max 150 entités) | idem, pente douce | — | `absent` | « Plateau de balance à riz lourd » : ⌈n/150 × 15⌉ |
| Crochet + fil-piège (portée 40, re-test 10 ticks) | barrière invisible | piquet + corde shimenawa, 40 cases `signal.rs:450-469` | `identique` | — |
| Cisailles qui désarment le fil | couper sans déclencher | — | `absent` | Couper la shimenawa aux ciseaux sans la faire sonner |
| Capteur de lumière du jour (toutes les 20 ticks, mode inversé) | horloge jour/nuit | cadran solaire, chaque seconde, mode nuit `signal.rs:709-728` | `différent` : sinus de l'heure × 15, sans la lumière du ciel au bloc ni l'arrondi `round(ciel × cos(angle))` | Lire la lumière du ciel au bloc comme Minecraft |
| Cible (flèche : ⌈15 × (0,5 − d)/0,5⌉, 20 ticks ; autre projectile 8 ticks) | tir de précision | cible de kyudo `signal.rs:84-106` : `round(15 − 28·d)`, 20 ticks pour tout | `différent` (coefficient 28 au lieu de 30, arrondi, pas de 8 ticks) | Reprendre le calcul exact |
| Bloc de redstone | source 15 non conductrice | bloc de reiseki `signal.rs:144` | `identique` | — |
| Rail détecteur (15, charge le dessous) | détecter un wagonnet | rail guetteur `signal.rs:141,159,232` | `identique` | — |
| Rail détecteur lu par le comparateur (contenu du wagonnet) | tri de wagonnets | — | `absent` | Balance onmyo derrière un rail guetteur : remplissage du chariot |
| Coffre piégé (signal = nombre d'ouvreurs) | piège, détection d'ouverture | — | `absent` | « Tansu à clochette » : signal quand on l'ouvre |
| Minerai de redstone qui luit au toucher | indice, décor | minerai de reiseki inerte | `absent` | Le minerai de reiseki s'illumine quand on le frappe ou marche dessus |
| Lutrin (impulsion 2 ticks au changement de page, comparateur = page) | sélection par livre | — | `absent` | « Kendai » (pupitre) : impulsion à chaque page tournée |
| Capteur sculk (vibrations, 15 fréquences, 8 blocs, actif 30 ticks, repos 10) | détecter les bruits | Mimi-goke (D13i) | `fait` | « Oreille de kodama » : bloc de mousse vivante qui entend les pas |
| Capteur sculk calibré | filtrer une fréquence | Mimi-goke accordé (D13i) | `différent` (pas de recette avant D15) | Kodama accordé par une balance onmyo |
| Paratonnerre (8 ticks à l'impact de foudre) | détecter la foudre | — (pas de météo) | `absent` | « Pointe de Raijin » sur les toits de pagode |
| Juke-box lu par comparateur | signal = disque | — | `absent` | Gramophone « chikuonki » : force selon le disque |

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
| Comparateur : entrées latérales = toute source forte (levier, torche…) | comparer à n'importe quoi | seulement fil, relais, balance, bloc de reiseki `signal.rs:283-292` | `différent` | Accepter levier, lanterne, daruma sur les côtés |
| Comparateur : lecture à travers un bloc plein | lire un coffre derrière un mur | — | `absent` | Lire le conteneur situé derrière le bloc plein |
| Comparateur : blocs lus (gâteau, chaudron, cadre, ruche, lutrin, bibliothèque sculptée…) | nombreuses horloges et serrures | coffre, distributeur, trémie, fourneau, gril, compost `signal.rs:272-279` | `différent` (6 blocs lus sur ~20) | Ajouter cadre kakejiku, ruche, pupitre… |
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
| Bloc musical : 16 timbres selon le bloc dessous (+ têtes) | orchestre | un seul timbre (taiko) | `différent` | Shamisen (bois), koto (laine), shakuhachi (sable), kane (fer), suzu (verre)… |
| Bloc musical muet si un bloc est au-dessus | règle de pose | (à vérifier : non trouvé) | `absent` | — |
| Piston : 5 faces sauf l'avant | pousser | poussoir karakuri `signal.rs:297-301` | `identique` | — |
| Piston : quasi-connectivité (alimenté via la case au-dessus) | machines compactes copiées de Minecraft | — | `absent` | Le karakuri sent aussi le ki autour de la case du dessus |
| Piston : 12 blocs au plus | limite de poussée | `PUSH_LIMIT` `signal.rs:33` | `identique` | — |
| Piston : blocs immobiles (obsidienne, roche-mère, blocs à inventaire) | protection | `push_kind` `shared/src/signal.rs:246` | `identique` | — |
| Piston : blocs cassés (plantes, torches…) | nettoyage | `Push::Break` `shared/src/signal.rs:252-253` | `identique` | — |
| Piston : blocs poussés mais jamais tirés (réaction `PUSH` : terre cuite émaillée) | portes et sols à motifs | `push_only` `shared/src/signal.rs` (D5f) : le carreau d'Arita | `identique` (poussé devant une file ; ni ramené par un poussoir collant, ni entraîné par le mochi ou le mizuame) | — |
| Piston : départ immédiat, mouvement de 2 ticks (bloc en mouvement) | rythme et animation | attente 1 bat. puis saut instantané `signal.rs:416-421,575` | `différent` (même durée totale, pas d'état intermédiaire ni d'animation) | Bloc en glissement côté client sur 2 ticks |
| Piston : pousse les entités en douceur | ascenseurs, lanceurs | téléportation d'un bloc `signal.rs:641-669` | `différent` | Poussée progressive sur 2 ticks |
| Piston collant : tire le bloc | portes cachées | glu de riz `signal.rs:586-596` | `identique` | — |
| Piston collant : « crache » le bloc sur impulsion d'1 tick | portes rapides, machines | — | `absent` | Le karakuri gluant lâche son bloc sur une impulsion trop courte |
| Bloc de slime / de miel (entraînent les voisins, ne collent pas entre eux) | machines volantes, lanceurs | — | `absent` | « Bloc de mochi » (rebondit, entraîne) et « bloc de mizuame » (colle, ralentit) |
| Distributeur (dispenser) : actions selon l'objet | automatisation (seaux, poudre d'os, armure, explosif…) | seule la flèche est tirée `signal.rs:700` | `absent` | « Lanceur karakuri » distinct, avec ses actions |
| Dropper : lâche 1 objet, insère dans un conteneur | convoyage | distributeur karakuri `signal.rs:672-706` | `identique` | — |
| Dropper/distributeur : délai 4 ticks au front montant | cadence | 2 bat. `signal.rs:422-433` | `identique` | — |
| Dropper/distributeur : 9 cases | capacité | 27 cases `lib.rs:2113` | `différent` | 9 cases |
| Trémie : 1 objet / 8 ticks | convoyage | tremie masu, 4 bat. `signal.rs:26` | `identique` | — |
| Trémie : 5 cases | capacité, horloges à trémies | 27 cases `signal.rs:121` | `différent` | 5 cases |
| Trémie bloquée par un signal | interrupteur de convoyeur | `signal.rs:444-449` | `identique` | — |
| Trémie : aspire les objets au sol, tire du conteneur du dessus, jamais vers le haut | ramassage | `signal.rs:136-166`, `lib.rs:2396` | `identique` | — |
| Trémie ↔ four (dessus = cuisson, côté = combustible, tire la sortie) | four automatique | `signal.rs:171-195,139-141` | `identique` | — |
| Trémie ↔ composteur, wagonnets | ferme automatique | — | `absent` | Tremie masu qui nourrit et vide le bac à compost |
| Cloche (signal la fait sonner, révèle les raiders) | alarme | bonshō (D11c) ; il résonne et fait luire les assaillants à 48 blocs (D11k) | `différent` | « Bonshō » de temple |
| Ampoule de cuivre (bascule au front montant, lumière 15/12/8/4) | mémoire T, éclairage | Ampoule d'akagane (D4c) : `server/src/signal.rs` (`evaluate`), balance 15, ne conduit pas | `identique` | — |
| Paratonnerre : 15 pendant 8 ticks quand la foudre le frappe, fort vers son support | détecteur d'orage | Hiraishin (D4d) : `shared/src/signal.rs` (`emit_to`, `strong_to`), `server/src/akagane.rs` (`strike_rod`) ; le fil s'y relie | `identique` | — |
| Crafter (fabrique au signal, 4 ticks) | artisanat automatique | — | `absent` | « Artisan karakuri » : établi automatique |

## A5. Rails et wagonnets

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Rail : raccord automatique, virages | voies | `rail_shape` `shared/src/signal.rs:290` | `identique` | — |
| Rails alimentés/détecteurs ne tournent pas | règle de pose | `shared/src/signal.rs:289` | `identique` | — |
| Rail en pente (montée d'un bloc) | relief | — (rails à plat seulement `server/src/rails.rs:88-97`) | `absent` | Rampes de bois façon funiculaire |
| Rail alimenté : portée 8 depuis la source | lignes longues | rail de reiseki `signal.rs:486-516` | `identique` | — |
| Rail alimenté : +0,06 bloc/tick à chaque tick (≈ 24 b/s²) | accélération | +8 b/s² `rails.rs:47` | `différent` | 24 b/s² |
| Rail alimenté éteint : vitesse × 0,5 par tick, arrêt sous 0,03 | frein | −12 b/s² `rails.rs:49` | `différent` | Frein multiplicatif |
| Démarrage : poussé à l'opposé d'un bloc plein | gare de départ | part vers le regard ou le premier bras `rails.rs:43-46` | `différent` | Départ dos au mur |
| Wagonnet : vitesse max 0,4 b/tick (8 b/s) | plafond | `TOP_SPEED` `rails.rs:11` | `identique` | — |
| Wagonnet : frottement 0,997 avec passager, 0,96 vide | roue libre | 0,997 toujours `rails.rs:57` | `différent` (à vérifier pour 26.3) | Distinguer chariot vide |
| Wagonnet : se pose, se monte, se casse en objet | transport | chariot daihachi `rails.rs:124`, `mobs.rs:791-800` | `identique` | — |
| Rail activateur (éjecte, amorce l'explosif, active la trémie) | fin de ligne | — | `absent` | « Rail d'exorcisme » à ofuda |
| Wagonnet à coffre | transport de marchandises | — | `absent` | « Daihachi à tansu » |
| Wagonnet à entonnoir | ramassage mobile | — | `absent` | « Daihachi à masu » |
| Wagonnet explosif | minage, piège | — | `absent` | « Daihachi à hanabi » |
| Wagonnet à fourneau | locomotive | — | `absent` | « Kikansha » : chariot à vapeur nourri au charbon |

## A6. Fluides

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Eau : un pas toutes les 5 ticks | vitesse d'écoulement | `tick_updates` tous les 5 ticks `server/src/lib.rs:2903-2905` | `identique` | — |
| Eau : portée 7 | taille des nappes | `sim.rs:116` | `identique` | — |
| Lave : un pas toutes les 30 ticks (10 à la dimension « lave rapide ») | lenteur de la lave | 20 ticks partout `sim.rs:77` | `différent` | 30, et 10 à Yomi |
| Lave : portée 3 (7 à la dimension rapide) | danger | 3 partout `sim.rs:116` | `différent` (Yomi devrait couler sur 7) | Portée 7 à Yomi |
| Lave qui monte de niveau : délai × 4 trois fois sur quatre | lave hésitante | — | `absent` | — |
| Source infinie d'eau (≥ 2 sources, sol solide ou source dessous) | puits | `sim.rs:146-149` | `identique` | — |
| Pas de source infinie de lave | rareté | `sim.rs:147` | `identique` | — |
| Recherche du trou le plus proche (4 blocs eau, 2 lave) | cascades naturelles, canaux | — : s'étale dans les 4 sens `sim.rs:178-184` | `absent` | — (mécanique) |
| Sur fluide : coule sur les côtés seulement avec ≥ 3 sources voisines | chutes d'eau | ne s'étale jamais sur du fluide `sim.rs:171-173` | `différent` | — |
| Chute verticale d'abord | cascades | `sim.rs:166-170` | `identique` | — |
| L'eau casse torches, fils, rails, cultures, leviers… | pièges, récolte à l'eau | seuls air, herbes et fleurs sont remplacés `sim.rs:15-17` | `différent` | Récolte de rizière à l'eau (lâcher l'eau d'un barrage) |
| Lave + eau : obsidienne (source) / pierre taillée (coulante) | générateurs de pierre | `sim.rs:119-133` | `identique` | — |
| Contact vérifié par la lave seulement (haut et côtés, pas dessous) | forme des générateurs | 6 faces, des deux fluides | `différent` | — |
| Lave qui tombe dans l'eau → pierre lisse | générateur de pierre | — | `absent` | — |
| Lave sur sable des âmes + glace bleue → basalte | générateur de basalte | — (basalte et sable des âmes existent, pas de glace bleue) | `absent` | « Glace de Yuki-onna » + sable des âmes → basalte |
| Lave qui allume des feux (tick aléatoire) | danger | — | `absent` | — (dépend du feu) |
| Blocs « gorgés d'eau » (escaliers, dalles, lanternes dans l'eau) | décor, sources cachées | — | `absent` | Engawa et marches gorgées d'eau |
| Courant qui pousse joueurs, créatures, objets | ascenseurs, canaux de tri | — | `absent` | Canaux d'irrigation qui charrient |
| Colonnes de bulles (sable des âmes monte, magma descend) | ascenseurs d'eau | — | `absent` | Sable des âmes → bulles montantes ; bloc de braise → tourbillon |
| Seau : prendre / poser une source | transport | `server/src/lib.rs:2298-2330` | `identique` | — |

## A7. Physique des blocs

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sable et gravier tombent | pièges, nivellement | `sim.rs:69-74` | `différent` : un bloc par cycle de 5 ticks (4 b/s constant) au lieu d'une entité (délai 2 ticks, gravité 0,04, frein 0,98) | Entité qui tombe |
| Bloc tombant sur une torche/plante → objet | récolte de sable | ne traverse que air, herbes, fleurs, fluides `sim.rs:70` | `différent` | — |
| Bloc tombant écrase/blesse (enclume) | piège | — | `absent` | — |
| Poudre de béton → béton au contact de l'eau | construction colorée | Poudre de shikkui (D5f) : `react` de `server/src/sim.rs`, `tick_falling` de `server/src/chute.rs` | `identique` (dessus et côtés, jamais dessous ; à la pose dans l'eau ; dans la première eau rencontrée en tombant) | — |
| Enclume qui tombe et s'abîme | piège, usure | enclume immobile | `absent` | — |
| Stalactite pointue qui tombe | piège de grotte | concrétion cassée si elle perd son support `sim.rs:103-109` | `différent` | Elle tombe et blesse |
| Échafaudage (portée 6, tombe sans appui) | construction en hauteur | — | `absent` | « Ashiba » : échafaudage de bambou |
| Bloc sans support (torche, levier, fil…) cassé au même tick | réactions | jusqu'à 250 ms de retard `sim.rs:103-109` | `différent` | — |
| Tête/corps de piston orphelins nettoyés | cohérence | `sim.rs:90-102` | `identique` | — |

## A8. Feu

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Bloc de feu (âge 0–15, tick toutes les 30–39) | danger, lumière | — | `absent` | « Hi » : flammes orangées stylisées manga |
| Propagation (3×3, de −1 à +4 en hauteur, selon difficulté et âge) | incendies | — | `absent` | « Kaji » : incendie de quartier, garde-fou à 128 blocs d'un joueur |
| Table d'inflammabilité (planches 5/20, feuilles 30/60, laine 30/60…) | ce qui brûle | — | `absent` | Shoji et tatami très inflammables, kawara ininflammable |
| Pluie qui éteint (0,2 + âge × 0,03) | météo | — | `absent` | — |
| Briquet / silex qui allume | outil | briquet : seulement explosif et torii `server/src/lib.rs:2309-2315` | `différent` | Le briquet pose du feu |
| Feu éternel (netherrack) | décor, cheminées | — | `absent` | Roche de Yomi qui brûle sans fin |
| Feu des âmes (bleu, plus de dégâts) | variante | onibi décoratif `shared/src/blocks.rs:127` | `différent` (ne brûle pas, ne se propage pas) | L'onibi brûle comme le feu des âmes |
| Entité en feu (dégâts, eau qui éteint) | combat | (à vérifier côté créatures, hors domaine) | `absent` | — |

## A9. Glace et neige

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Glace qui fond (lumière de bloc > 11) | ferme de glace, piège | — | `absent` | — |
| Glace cassée au-dessus d'un bloc → eau | source d'eau | — | `absent` | — |
| Eau qui gèle (biome froid, lumière < 10) | lacs gelés | — | `absent` | Lacs gelés du Pays de neige |
| Neige qui s'accumule (pluie, biome froid, 1 couche par défaut) | paysage | — | `absent` | — (dépend de la météo) |
| Couches de neige 1–8 qui fondent (lumière > 11) | décor | bloc de neige plein seulement | `absent` | — |
| Glace glissante | déplacement | `docs/jouer.md:37` | `identique` (à vérifier : coefficient 0,98) | — |
| Glace compactée / bleue (ne fond pas, plus glissante) | routes de glace | — | `absent` | « Glace de Yuki-onna » |

## A10. Agriculture et pousse

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Ticks aléatoires : 3 par section 16³ (≈ 1/1 365 par bloc et par tick) | rythme de pousse | 48 tirages par colonne (≈ 1/2 040) `sim.rs:188-212` | `différent` | Tirer par section non vide |
| Formule de pousse (1 + terre, rangs alternés, 1/(⌊25/p⌋+1)) | rendement | `growth_chance` `sim.rs:226-249` | `identique` | — |
| Cultures à 8 stades | temps de pousse | 4 stades `sim.rs:258` | `différent` (récolte ≈ 1,6 × plus rapide) | 8 stades |
| Lumière ≥ 9 pour pousser | fermes souterraines | ciel ouvert ou lampe proche `sim.rs:219` | `différent` | Seuil 9 |
| Terre labourée : humidité 0–7, eau à 4 blocs sur y et y+1 | irrigation | eau à 4 blocs au même niveau, sans humidité `sim.rs:214` | `différent` | — |
| Terre sèche : humidité −1 par tick, puis terre | entretien | 30 % de chance de redevenir terre `sim.rs:316-320` | `différent` | — |
| Piétinement (chance = chute − 0,5) | entretien | `server/src/lib.rs:1555` | `identique` | — |
| Blé | culture de base | riz `sim.rs` | `identique` (8 stades) | — |
| Carotte | culture | daikon | `identique` (8 stades) | — |
| Pomme de terre | culture | soja (D6g : 2–5, 2 % de soja noirci) | `identique` | — |
| Betterave (4 stades) | culture | kabu `KABU` (D6g : pousse 2 fois sur 3, engrais +1 trois fois sur quatre) | `identique` | — |
| Citrouille sur tige (case voisine sur terre, une à la fois) | culture | tige de kabocha (D6g : accrochée à son fruit, redressée quand on le cueille) | `identique` | — |
| Pastèque sur tige | culture | tige de suika (D6g) | `identique` | — |
| Poudre d'os sur culture (+2 à 5 stades sur 7) | accélérer | engrais +1 à 2 sur 3 `server/src/farm.rs:139-143` | `identique` (même proportion) | — |
| Pousse d'arbre : 2 étapes à 1/7, lumière ≥ 9 | reboisement | deux étapes à 1/7, lumière ≥ 9 au-dessus de la pousse, une pousse par essence ; l'arbre vient de `shared/src/trees.rs`, le même que celui du monde, et la pousse attend s'il n'a pas la place (`grow_tree` de `server/src/arbres.rs`, D6a) | `identique` | — |
| Poudre d'os sur pousse : 45 % par étape | accélérer | 45 % par dose, une étape à la fois (`server/src/farm.rs`, `advance_tree`) | `identique` | — |
| Chêne : tronc 4–6 | forme | hinoki : 4 + 0..2, et le grand hinoki une fois sur dix (`heights` et `grown` de `shared/src/trees.rs`, D6a) | `identique` | — |
| Arbres 2×2 (épicéa géant, chêne noir…) | gros arbres | quatre pousses pareilles en carré : sugi géant (élancé une fois sur deux), kusu géant, keyaki et yanagi (qui ne poussent qu'ainsi) ; le carré se cherche dans l'ordre de `TreeGrower` (D6a) | `identique` | — |
| Herbe qui s'étend (lumière ≥ 9, cible lumière ≥ 4, y −3..+1, 4 essais) | verdir | 1 essai, ±1 partout, sans lumière `sim.rs:304-315` | `différent` | — |
| Herbe qui meurt sous un bloc opaque | entretien | `sim.rs:305-306` | `identique` | — |
| Poudre d'os sur herbe (jusqu'à 128 essais en marche aléatoire) | fleurs | 10 essais dans ±3 `farm.rs:167` | `différent` | — |
| Bambou : 1/3, hauteur max 16, lumière ≥ 9, pose sur sable | ferme de bambou | 1/3, max 12, sans lumière, pas sur sable `sim.rs:288-298` | `différent` | — |
| Bambou + poudre d'os : +1 à 2 | accélérer | `farm.rs:153-165` | `identique` | — |
| Canne à sucre (âge 0–15, hauteur 3, eau voisine) | sucre, papier | — | `absent` | Satōkibi au bord des rizières |
| Cactus qui pousse (âge 0–15, hauteur 3) et blesse | ferme, défense | cactus inerte, inoffensif | `différent` | Faire pousser et piquer |
| Champignons (étalement 1/25, max 5 en 9×3×9, géants à la poudre d'os) | nourriture, sombre | — | `absent` | Shiitake et matsutake |
| Baies sucrées (âge 0–3, 1/5, 2–3 baies, retour à 1) | cueillette | buisson de kokemomo (D6g : cueilli à 2 ou 3, épines) ; le théier en plus | `identique` | — |
| Varech (âge 0–25, 14 % par tick) | ferme sous-marine | kombu (âge 0–25, pousse dans sa source d'eau) | `identique` | — |
| Cornichon de mer / herbes marines | décor, lumière | lotus (décor) | `absent` | Umibotaru (lucioles de mer) |
| Fèves de cacao | culture sur tronc | — | `absent` | Kaki séchés sur le tronc (hoshigaki) |
| Verrues du Nether | culture de l'autre monde | — | `absent` | Bulbes de higanbana de Yomi |
| Lianes / baies lumineuses | escalade, lumière | — | `absent` | Tsuta (lierre), hōzuki lumineux |
| Composteur : 7 crans, le premier objet réussit toujours, 8 = poudre d'os | recyclage | bac à compost `farm.rs:79-96` | `identique` | — |
| Composteur : 7 → 8 après 20 ticks | rythme | immédiat `farm.rs:93` | `différent` | — |

## A11. Animaux de ferme et élevage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Animaux tentés par la nourriture tenue (10 blocs) | rassembler | 8 blocs `server/src/mobs.rs:416` | `différent` | 10 blocs |
| Aliments : blé (vache, mouton), carotte/patate/betterave (cochon), graines (poule) | élevage | riz, daikon/soja/kabu (sanglier), graines dont celles du kabu (grue) `shared/src/mobs.rs` | `identique` | — |
| Mode amour 30 s | accoupler | `mobs.rs:916` | `identique` | — |
| Recherche du partenaire à 8 blocs, accouplement à < 3 blocs après 3 s | élevage pratique | doivent déjà être à < 3,5 blocs `mobs.rs:931` | `différent` | Faire marcher l'un vers l'autre |
| Recharge des parents : 6 000 ticks (300 s) | rythme | 120 s `mobs.rs:935` | `différent` | 300 s |
| Petit : −24 000 ticks (1 200 s) avant l'âge adulte | croissance | −180 s `mobs.rs:942` | `différent` | 1 200 s |
| Nourrir un petit : −10 % du temps restant | accélérer | `mobs.rs:908` | `identique` | — |
| Expérience à la naissance (1–7) | récompense | (à vérifier : non trouvée) | `absent` | — |
| Œuf pondu toutes les 6 000–12 000 ticks | ressource | 120–300 s puis 180–360 s `mobs.rs:154,495` | `différent` | 300–600 s |
| Œuf lancé : 1/8 poussin | élevage | `farm.rs:125-131` | `identique` | — |
| … et 1/32 de ces fois, 4 poussins | rareté | — | `absent` | — |
| Tonte : 1–3 laines | ressource | `mobs.rs:893-899` | `identique` | — |
| Repousse de la laine en broutant (1/1 000 par tick, 1/50 petit) | entretien | minuterie 60–120 s `mobs.rs:897` | `différent` | Le mouton broute l'herbe |
| Teinture des moutons, laine colorée | décor | — | `absent` | Teintures aizome (indigo), beni (rouge) |
| Seau sur vache → lait | soin des effets | — | `absent` | Lait de vache, qui chasse les maux |
| Selle sur cochon + carotte au bâton | monture | — | `absent` | — (ou sanglier monté) |
| Laisse | déplacer les animaux | — | `absent` | Corde de chanvre |

## A12. Abeilles et ruches

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Abeille (vol, retour au nid la nuit et sous la pluie) | faune utile | — | `absent` | Mitsubachi (abeille japonaise) |
| Nid / ruche (3 abeilles) | habitat | — | `absent` | « Subako » : ruche en boîte de cèdre |
| Miel 0 à 5 | production | — | `absent` | Mitsu |
| Récolte : flacon (miel) ou cisailles (rayons) | ressources | — | `absent` | Pot de miel, cire mitsurō |
| Fumée de feu de camp sous la ruche | récolte sans piqûre | — | `absent` | Fumée de l'irori sous la subako |
| Pollinisation : fait pousser les cultures | bonus de ferme | — | `absent` | — |
| Piqûre (poison), abeille qui meurt | danger | — | `absent` | — |
| Comparateur lit le miel | automatisation | — | `absent` | — |

## A13. Explosions

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Puissance TNT 4 | minage, piège | feux d'artifice 4 `sim.rs:47` | `identique` | — |
| Puissance creeper 3, mèche 1,5 s | danger | bombyx 3, 1,5 s `mobs.rs:376-381,550` | `identique` | — |
| Lit hors de l'Overworld : puissance 5 | piège de dimension | futon `server/src/lib.rs:2264-2268` | `identique` (sans le feu) | — |
| Autres puissances (cristal 6, wither 7, ancre 5, boule de feu 1 avec feu) | contenus | (hors de ce domaine pour la plupart) | `absent` | — |
| Rayons 16×16×16, puissance × (0,7–1,3), pas de 0,3, perte (résistance + 0,3) × 0,3 | forme du cratère | sphère de rayon r − 0..0,8 `mobs.rs:736-757` | `différent` | — |
| Résistance aux explosions par bloc (pierre 6, obsidienne 1 200, eau 100) | abris, murs | seuil : dureté < 20 cassée `mobs.rs:750` | `différent` (la pierre résiste beaucoup moins) | — |
| Pas de dégâts aux blocs dans l'eau | canons, minage sous l'eau | — | `absent` | — |
| Blocs récupérés : 100 % (TNT), 1/puissance (créatures) | butin | 30 % `mobs.rs:751` | `différent` | — |
| Dégâts : ((p² + p)/2) × 7 × 2r + 1, p = (1 − d/2r) × exposition | danger | (1 − d/2r) × 5r, sans exposition `mobs.rs:758` | `différent` (57 au centre d'une TNT contre 20) | — |
| Exposition (les murs protègent) | se cacher | — | `absent` | — |
| Recul proportionnel (1 − d) × exposition | canons à TNT | 9 + 4 fixes `mobs.rs:764` | `différent` | — |
| Mèche 80 ticks (redstone ou briquet) | délai | 4 s au signal, 2,5 s au briquet `lib.rs:2311` | `différent` (briquet) | 4 s partout |
| Réaction en chaîne : mèche 10–29 ticks | chaînes de TNT | 0,2–0,7 s (4–14 ticks) `mobs.rs:748` | `différent` | 10–29 ticks |
| TNT amorcée = entité (tombe, poussée par l'eau et les explosions) | canons | reste un bloc `sim.rs:25-30` | `absent` | Hanabi amorcé qui roule et tombe |
| Explosion qui détruit les objets au sol | nettoyage | — | `absent` | — |
| Feu allumé par certaines explosions | danger | — | `absent` | — (dépend du feu) |

---

# DOMAINE B — Interface et contrôle

## B1. Touches par défaut

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Avancer / reculer / gauche / droite (W S A D, par position) | déplacement | `client/src/controls.rs:35-38` | `identique` | — |
| Sauter (Espace) | saut, nage | `controls.rs:39` | `identique` | — |
| S'accroupir (Maj gauche) | bords, discrétion | Ctrl gauche `controls.rs:41` | `différent` (inversé) | Maj gauche |
| Courir (Ctrl gauche) | sprint | Maj gauche `controls.rs:40` | `différent` (inversé) | Ctrl gauche |
| Double appui sur avancer pour courir (fenêtre 7 ticks, réglable 0–10) | sprint | 0,3 s fixes `client/src/lib.rs:1957-1965` | `différent` (6 ticks, non réglable) | 7 ticks, réglable |
| Inventaire (E) | ouvrir le sac | `controls.rs:42` | `identique` | — |
| Échanger main / main secondaire (F) | double maniement | — | `absent` | « Main gauche » (bouclier, lanterne, kunai) |
| Jeter (Q), toute la pile (Ctrl + Q) | lâcher | `lib.rs:1712` | `identique` | — |
| Attaquer / casser (clic gauche) | action | `lib.rs:4040` | `identique` | — |
| Utiliser / poser (clic droit) | action | `lib.rs:4044` | `identique` | — |
| Choisir le bloc (clic molette) | copier un bloc visé | l'objet qui pose le bloc ; sa case s'il est dans la barre, sinon il vient du sac dans la première case vide (puis sans enchantement) ; pièce neuve en créatif — `items::pick`, `pick_slot`, `ClientMsg::PickItem` (F6) | `identique` | « Pipette » : clic molette |
| Chat (T) | discuter | `controls.rs:44` | `identique` | — |
| Commande (/) | chat sur commande | `lib.rs:1675` | `identique` | — |
| Liste des joueurs (Tab, maintenue) | qui est là | « Registre des présences » tant qu'on tient Tab : vingt noms par colonne, logo de plateforme, latence en cinq barres (pouls toutes les 5 s, lissée 3/4–1/4), spectateurs en gris à la fin — `ServerMsg::Tab`, `tab_tick`, `draw_tab` (F1) | `identique` | « Registre des présences » |
| Amis (O) — nouveauté 26.x | liste d'amis | barre des amis `controls.rs:49` | `identique` | — |
| Interactions sociales (P) | masquer, signaler | — | `absent` | — |
| Capture d'écran (F2) | photo | PNG dans `captures/` nommé par la date et l'heure, numéroté s'il existe déjà, annoncé dans le chat — `capture_path`, `Gfx::capture` (F6) | `identique` | — |
| Changer de vue (F5, 3 vues) | 1re / 3e personne | `controls.rs:50`, `lib.rs:1691` | `identique` | — |
| Caméra cinématique (sans touche par défaut) | vidéos | — | `absent` | — |
| Plein écran (F11) | fenêtre | touche F11 (réglable), même réglage que l'option « Plein écran » (F6) | `identique` | — |
| Progrès (L) | objectifs | touche L (réglable) : l'emaki des exploits, onglets, arbre qu'on fait glisser, bulle de l'exploit survolé et son avancement (F5b) | `identique` | Emaki des exploits |
| Actions rapides (G) — nouveauté 26.x | raccourcis de serveur | — | `absent` | — |
| Masquer l'interface (F1) | captures propres | plus de barre, viseur, pseudos, chat, main, contour du bloc ni bouton des amis ; les fenêtres restent (F6) | `identique` | « Mode estampe » (F1) |
| Effets de spectateur (F4) | vue des créatures | F4 = changer de mode de jeu `lib.rs:1692` | `différent` | Laisser F4 au spectateur, mode via F3 + F4 |
| Barre rapide 1 à 9 | choisir une case | `controls.rs:51-59` | `identique` | — |
| Molette sur la barre rapide | choisir une case | `lib.rs:1732` | `identique` | — |
| Sauver / charger une barre (C / X, créatif) | boîtes à outils | — | `absent` | « Boîtes bentō » de barres |
| Contours des joueurs (spectateur) | repérer | — | `absent` | — |
| Barre du spectateur (clic molette) | se téléporter | — | `absent` | — |
| Réaffectation des touches, conflits signalés, réinitialiser | confort | `controls.rs:165-190`, `client/src/menu.rs:731-734` | `identique` | — |
| Bascule ou maintien (accroupi, course, attaque, utiliser) | confort, accessibilité | — | `absent` | — |

## B2. F3 et outils de débogage

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Écran F3 (images/s, XYZ, bloc, chunk, regard, biome, lumière, cible) | informations | `client/src/hud.rs:474-597` | `identique` (contenu proche, mise en page propre) | — |
| Graphiques F3 + 1/2/3 (profil, images, réseau) | performance | durée des dernières images en bas `hud.rs:472-473` | `différent` (un seul graphique, permanent) | — |
| Options F3 + F6 (choisir les lignes affichées) | personnaliser | — | `absent` | — |
| F3 + B : boîtes de collision | débogage | — | `absent` | — |
| F3 + G : bordures de chunks | repérage | F6 `controls.rs:48` | `différent` (touche) | F3 + G (garder F6 en plus) |
| F3 + H : infobulles avancées | identifiants | — | `absent` | — |
| F3 + D : effacer le chat | ménage | — | `absent` | — |
| F3 + A : recharger les chunks | rendu | — | `absent` | — |
| F3 + T : recharger les ressources | packs | bouton dans les paramètres (`menu.rs`, « Recharger les ressources ») | `différent` | F3 + T aussi |
| F3 + F4 : sélecteur de mode de jeu | changer de mode | F4 cycle direct `lib.rs:1692` | `différent` | Roue des modes |
| F3 + N : spectateur ↔ créatif | débogage | — | `absent` | — |
| F3 + C / I : copier position / données | partage | — | `absent` | — |
| F3 + P : pause à la perte de focus | confort | — | `absent` | — |
| F3 + L : profilage 10 s | performance | — | `absent` | — |
| F3 + Q : aide des raccourcis | aide | — | `absent` | — |
| Infos de débogage réduites (règle/option) | anti-triche | — | `absent` | — |

## B3. HUD (en jeu)

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Réticule | viser | croix cernée `hud.rs:634-639` | `identique` | — |
| Indicateur d'attaque sous le réticule | timing des coups | jauge (arme, arc, bouclier) `hud.rs:640-657` | `identique` | — |
| Barre rapide (9 cases) | objets en main | `hud.rs:665-705` | `identique` | — |
| Case de main secondaire | double maniement | — | `absent` | — |
| Barre d'usure des objets | entretien | `client/src/ui.rs:184-192` | `identique` | — |
| Cœurs (10 × 2 PV) | vie | `hud.rs:706-737` | `identique` | — |
| Cœurs qui tremblent à ≤ 4 PV | alerte | ≤ 4 PV — `hud.rs` (F1) | `identique` | — |
| Vague des cœurs à la régénération, clignotement aux dégâts | lisibilité | — | `absent` | — |
| Cœurs d'absorption (dorés) | bonus | — | `absent` | — |
| Cœurs empoisonnés / extrêmes | état | `hud.rs:728-736` | `identique` | — |
| Cœurs flétris / gelés | état | — | `absent` | — |
| Faim (10 icônes) | nourriture | onigiris `hud.rs:738-750` | `identique` | — |
| Faim qui tremble sans saturation | alerte | — | `absent` | Onigiris qui tremblent |
| Armure (10 icônes au-dessus des cœurs) | défense | `hud.rs:709-719` | `identique` | — |
| Bulles d'air (10) | apnée | `hud.rs:752-757` | `identique` | — |
| Barre et niveau d'expérience | progression | `hud.rs:683-693` | `identique` | — |
| Nom de l'objet choisi (≈ 2 s puis fondu) | savoir ce qu'on tient | `hud.rs:759-765` | `identique` (à vérifier : durée de `name_t`) | — |
| Barre de boss | combat | `hud.rs:767-774` | `identique` | — |
| Icônes d'effets (haut droite) | durée des effets | un ofuda par effet en haut à droite, bienfaits sur une rangée, maux sur l'autre, mon de la couleur de l'effet, niveau, qui palit les dix dernières secondes ; la liste écrite (nom, niveau, temps) avec l'inventaire ouvert — `draw_effects` (F1) | `identique` | ofuda |
| Titre / sous-titre au centre | annonces | `/titre <joueurs> titre|soustitre|barre <texte>`, `effacer`, `reinitialiser`, `delais <apparition> <maintien> <depart>` ; titre ×4, sous-titre ×2, durées 10/70/20 ticks par défaut — `ServerMsg::Titles` (F1) | `identique` | — |
| Message au-dessus de la barre rapide (action bar) | infos brèves | `/titre … barre` : au-dessus de la barre rapide, trois secondes, la dernière en s'effaçant (F1) | `identique` | — |
| Sous-titres des sons | accessibilité | — | `absent` | Onomatopées manga (« goro goro », « shaa ») |
| Chat (10 s affiché, 100 lignes) | discussion | `client/src/chatbox.rs:13-15` | `identique` | — |
| Liste des joueurs (Tab) | qui est là | voir plus haut (F1) | `identique` | — |
| Tableau des scores latéral | mini-jeux | — | `absent` | Bannière nobori |
| Notifications (toasts) | progrès, recettes | rouleau qui glisse en haut à droite, 5 s chacun, l'un après l'autre, son de koto (rin pour une épreuve) (F5b) | `différent` | les recettes débloquées n'en ont pas encore |
| Voile du sommeil | dormir | — | `absent` | — |
| Voile de portail | téléportation | — | `absent` | Voile de torii qui ondule |
| Nausée (distorsion) | effet | — | `absent` | — |
| Longue-vue | zoom | — | `absent` | Lunette de bambou |
| Citrouille portée | masque | — | `absent` | Masque de kitsune |
| Givre (neige poudreuse) | froid | — | `absent` | — |
| Vignette (selon la lumière) | ambiance | d'autant plus sombre que la lumière du ciel (selon l'heure) ou des blocs est faible — `draw_overlays` (F1) | `identique` | — |
| Voile sous l'eau / dans la lave | immersion | `hud.rs:601-606` | `identique` | — |
| Inclinaison à la blessure (sans voile rouge) | retour de coup | la tête penche, sans voile (F1) | `identique` | — |
| Indicateur de sauvegarde | confiance | — | `absent` | Petit éventail qui tourne |
| Barre de localisation (26.x) | repérer les joueurs | — | `absent` | — |
| Vie de la monture / barre de saut | équitation | — | `absent` | — |
| Écran de mort (Réapparaître, Écran titre, score) | mort | « Vous êtes mort ! » (« Partie terminée ! » en extrême) sur un voile rouge qui monte, la cause, le score (l'expérience ramassée depuis l'apparition), « Réapparaître » (« Mode spectateur » en extrême) et « Écran titre » (à confirmer, sauf en extrême), actifs au bout d'une seconde ; Entrée réapparaît toujours — `ServerMsg::Died`, `draw_death` (F1) | `identique` | — |
| Contour du bloc visé | viser | `client/src/lib.rs:680-687` | `identique` | — |
| Fissures du minage | progression | `lib.rs:2689-2692` | `identique` | — |
| Barre de minage sous le réticule | progression | `hud.rs:776-780` | `différent` (ajout propre à Epicube) | — |

## B4. Écrans de conteneurs et d'inventaire

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Inventaire (sac 27 + barre 9 + armure + personnage) | gérer | `hud.rs:220-269` (poupée), `shared/src/proto.rs:118` | `identique` | — |
| Grille d'artisanat 2×2 de l'inventaire | fabriquer vite | (à vérifier : recettes en liste) | `différent` | — |
| Établi 3×3 + livre de recettes | fabriquer | liste de recettes cliquables `hud.rs:17-27,194-196` | `différent` | — |
| Inventaire créatif (onglets, recherche) | créatif | palette défilante `lib.rs:2329-2331` | `différent` (pas d'onglets ni de recherche, à vérifier) | — |
| Four | cuire | fourneau kamado `proto.rs:120` | `identique` | — |
| Fumoir (2 × plus rapide) | cuire les aliments | gril shichirin `shared/src/blocks.rs:101` | `identique` | — |
| Haut fourneau | fondre les minerais | — | `absent` | « Tatara » (four à tamahagane) |
| Coffre (27) | stocker | coffre tansu `lib.rs:2123` | `identique` | — |
| Grand coffre (54) | stocker | — (à vérifier) | `absent` | Tansu double |
| Distributeur / dropper (écran 3×3) | régler | écran de coffre 27 `lib.rs:2112-2114` | `différent` | — |
| Trémie (écran 5 cases) | régler | écran de coffre 27 | `différent` | — |
| Enclume (réparer, combiner, renommer) | entretien | `hud.rs:163-183` | `différent` (pas de renommage) | — |
| Table d'enchantement (3 offres) | enchanter | autel `hud.rs:157-178` | `identique` | — |
| Marchand | commerce | `proto.rs:123` | `identique` | — |
| Alambic | potions | — | `absent` | (hors domaine) |
| Meule, métier à tisser, tailleur de pierre, cartographie, table de forgeron | ateliers | fenêtres de la meule toishi (C8) et du métier hataori (D5h : trois cases, les motifs proposés, l'aperçu de la bannière, `client/src/hud.rs`) ; ishikiri-dai (D8c : la pierre, ses coupes sur six colonnes avec leur nombre, la recette dorée, Maj-clic qui taille tout) ; kajiba (D8d : gabarit, pièce, métal, silhouettes des cases vides, flèche barrée sans recette) ; ezu-dai (D14c : l'ezu, le washi, l'ezu vierge ou la cloison shoji, ce qu'il fera écrit au-dessus de la flèche) | `différent` : pas d'aperçu dessiné de la carte obtenue | tailleur de pierre, table de cartographe |
| Balise | effets de zone | — | `absent` | — |
| Lutrin, livre et plume, panneau | écrire, lire | le panneau s'écrit sur ses deux faces, quatre lignes chacune (`client/src/kanban.rs`, `Editor` ; D6e) ; ni lutrin ni livre et plume | `différent` | Makimono (rouleau) à écrire et son lutrin |
| Crafter (écran 3×3 + cases bloquées) | automatisation | — | `absent` | — |
| Monture (selle, armure) | équitation | — | `absent` | — |
| Clic gauche / droit / Maj + clic | déplacer des piles | `hud.rs:186-190`, `docs/jouer.md:135-136` | `identique` | — |
| Glisser pour répartir (gauche : parts égales, droit : 1 par case) | répartir | — | `absent` | — |
| Double clic : rassembler une pile | ranger | — | `absent` | — |
| Touches 1–9 sur une case survolée : échange avec la barre | ranger vite | — | `absent` | — |
| Q / Ctrl + Q sur une case survolée | jeter | — | `absent` | — |
| Clic hors de la fenêtre : jeter le curseur | jeter | (à vérifier) | `absent` | — |
| Infobulles (nom, enchantements) | information | `hud.rs:300-301`, `docs/jouer.md:131` | `identique` | — |

## B5. Menus

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Écran titre (Solo, Multijoueur, Realms, Options, Quitter) | entrée | Jouer, Paramètres, Quitter `menu.rs:178-189` | `différent` (Solo et en ligne réunis dans « Jouer ») | — |
| Panorama animé + texte jaune aléatoire | ambiance | motif seigaiha `blocks.rs:245` | `différent` | Panorama de pagode au coucher de soleil |
| Boutons Langue et Accessibilité | réglages | — | `absent` | — |
| Liste des mondes (créer, supprimer, reprendre) | solo | `menu.rs:201-219` | `identique` | — |
| Liste de serveurs, connexion directe | multijoueur | parties en ligne `menu.rs:238-299` | `différent` (annuaire Epicube, pas de liste locale) | — |
| Menu pause : Reprendre | reprendre | `menu.rs:855` | `identique` | — |
| Menu pause : Progrès, Statistiques | suivi | boutons Exploits et Statistiques (F5) | `identique` | Emaki des exploits et carnet du pèlerin |
| Menu pause : Ouvrir en LAN | réseau local | option « Réseau local » `settings.rs:24-25` | `différent` | — |
| Menu pause : Options | réglages | `menu.rs:849-860` | `identique` | — |
| Menu pause : Sauvegarder et quitter | sortir | `menu.rs:878` | `identique` | — |
| Difficulté (dans Options) | réglage | dans le menu pause `menu.rs:870` | `différent` (emplacement) | — |
| Crédits / fin | récompense | — | `absent` | — |

## B6. Options vidéo

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Distance d'affichage 2–32 (12 par défaut) | portée | 2–32 (8) `settings.rs`, menu et page Performances | `identique` (8 par défaut) | — |
| Distance de simulation 5–32 (12) | portée de la logique | — | `absent` | — |
| Champ de vision 30–110 (70) | confort | 30–110 (70) `settings.rs` | `identique` | — |
| Échelle de l'interface (auto, 1–n) | lisibilité | `settings.rs:95,169-180` | `identique` | — |
| Synchro verticale | fluidité | `menu.rs:810` | `identique` | — |
| Images par seconde max (10–260, illimité) | performance | `menu.rs:760` | `identique` | — |
| Plein écran / résolution plein écran | fenêtre | plein écran `menu.rs:811` | `différent` (pas de choix de résolution) | — |
| Luminosité (gamma) | voir la nuit | curseur « Luminosité » 0–100 % (50 %), courbe claire de Minecraft au-dessus de 50 % `shader.wgsl` `gamma` | `identique` | — |
| Nuages (rapides / détaillés / non) + distance | décor | oui / non `menu.rs:812` | `différent` | — |
| Particules (toutes / réduites / minimales) | performance | page Performances, trois crans `settings.rs` `particles` | `identique` | — |
| Lissage de la lumière (AO) | rendu | (à vérifier : toujours actif) | `absent` | — |
| Mélange des biomes | rendu | — | `absent` | — |
| Ombres des entités | rendu | — | `absent` | — |
| Distance des entités | performance | — | `absent` | — |
| Niveaux de mipmap, filtrage, anisotropie | rendu | — | `absent` | — |
| Balancement de la vue | confort | `menu.rs:813` | `identique` | — |
| Effets de distorsion, effets de champ de vision | accessibilité | page Accessibilité, curseurs 0–100 % (nausée, vitesse, sprint) | `identique` | — |
| Indicateur d'attaque (réticule / barre / non) | réglage | sous le viseur / dans la barre / non, page Accessibilité | `identique` | — |
| Fondu des chunks, transparence améliorée, feuilles découpées | rendu | — | `absent` | — |
| Préréglages graphiques | simplicité | page Performances `menu.rs:789` | `différent` | — |
| Limite d'images à l'inactivité | économie | — | `absent` | — |
| Résolution de rendu (50/75/100 %) | performance | `settings.rs:26-27` | `différent` (propre à Epicube) | — |

## B7. Options de son

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Volume général | réglage | `menu.rs:637` | `identique` | — |
| Musique | réglage | `menu.rs:638` | `identique` | — |
| Disques (juke-box) | réglage | « Rekōdo et taiko » : chikuonki, taiko et blocs à notes `audio.rs` `Cat::Records` | `identique` | — |
| Météo | réglage | pluie et tonnerre `Cat::Weather` | `identique` | — |
| Blocs | réglage | casse, pose, coups, mécanismes `Cat::Blocks` | `identique` | — |
| Créatures hostiles | réglage | cris des créatures hostiles (`mobs::hostile`) | `identique` | — |
| Créatures amicales | réglage | cris des autres créatures | `identique` | — |
| Joueurs | réglage | pas, coups, blessures, repas, ramassage `Cat::Players` | `identique` | — |
| Ambiance | réglage | `menu.rs:640` | `identique` | — |
| Voix | réglage | voix des joueurs `menu.rs:649` | `identique` | — |
| Interface (UI) — 26.x | réglage | clics des boutons et des cases `Cat::Ui` | `identique` | — |
| Périphérique de sortie | réglage | — | `absent` | — |
| Afficher les sous-titres | accessibilité | « Sous-titres » : en bas à droite, flèche du côté du son, trois secondes ; chaque bruitage et chaque cri a le sien | `identique` | — |
| Audio directionnel (HRTF) | immersion | stéréo gauche/droite `client/src/audio.rs:289` | `différent` | — |
| Fréquence de la musique, annonce du morceau | confort | ordinaire / fréquente / continue ; « ♪ titre — auteur » jamais, au menu de pause, ou aussi en jeu (cartouche en haut à gauche) | `identique` | — |
| Atténuation des sons (en ligne droite sur 16 blocs) | où est le bruit | `audio::spatial`, portée 16 par défaut, plus pour les sons forts | `identique` | — |
| Humeur des grottes (`ambient.cave`) | inquiétude dans le noir | 20 fois par seconde un bloc d'air à 8 blocs ; monte de (1 − lumière)/6000 dans le noir, baisse au ciel ; pleine : « Bruits inquiétants » au-delà du bloc — `lib.rs` `cave_sounds` | `identique` (règles) ; sons fabriqués par le programme | — |
| Musiques par biome, sous l'eau, en créatif | ambiance des lieux | `musique/<contrée>_<n>` d'abord, `sous_eau` dans une mer ou une rivière, `creatif` ; à défaut la musique de la surface | `différent` : le mécanisme y est, les morceaux propres aux contrées restent à composer | — |

## B8. Contrôles et souris

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sensibilité 0–200 % | visée | 0–200 % `settings.rs` | `identique` | — |
| Inverser la souris (X / Y) | confort | souris inversée (Y), page Accessibilité | `différent` (pas d'inversion X, comme Minecraft Java) | — |
| Sensibilité et défilement discret de la molette | confort | — | `absent` | — |
| Saut automatique | confort | page Accessibilité, monte une marche d'un bloc en marchant | `identique` | — |
| Bascule accroupi / course | accessibilité | deux bascules, page Accessibilité | `identique` | — |
| Fenêtre du double appui (0–10 ticks) | confort | fixe `lib.rs:1961` | `différent` | — |
| Ctrl + clic = clic droit (Mac) | portables | — | `absent` | — |
| Onglet « objets d'opérateur » | créatif | — | `absent` | — |

## B9. Accessibilité

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Narrateur (et raccourci Ctrl + B) | lecture d'écran | — | `absent` | — |
| Contraste élevé (menus) | lisibilité | — | `absent` | — |
| Contour de bloc à fort contraste | lisibilité | « Contour du bloc contrasté » : contour d'encre épais et clair | `identique` | — |
| Opacité du fond de texte (chat / partout) | lisibilité | curseur « Fond des textes » 0–100 % `chatbox.rs` | `identique` | — |
| Flou du fond des menus | confort | — | `absent` | — |
| Pulsation de l'obscurité, inclinaison aux dégâts (échelles) | confort | deux curseurs 0–100 %, page Accessibilité | `identique` | — |
| Masquer les éclairs | photosensibilité | « Masquer l'éclat des éclairs » : plus de flash du ciel | `identique` | — |
| Vitesse et force de la lueur d'enchantement | confort | — | `absent` | — |
| Durée des notifications | lisibilité | — | `absent` | — |
| Vitesse du panorama, logo monochrome, textes aléatoires masqués | confort | — | `absent` | — |
| Tourner avec le wagonnet | confort | — | `absent` | — |
| Police Unicode forcée, variantes de glyphes japonais | lisibilité | police pixel propre `client/src/font.rs` | `différent` | — |
| Langue | traduction | français seulement | `absent` | Ajouter japonais et anglais |

## B10. Chat et commandes côté client

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Suggestions de commandes et d'arguments | aide | `docs/jouer.md:166-171` | `identique` | — |
| Tab pour compléter | saisie | `docs/jouer.md:169` | `identique` | — |
| Flèches : historique des messages envoyés | saisie | `chatbox.rs:23` | `identique` | — |
| Erreur de commande en rouge | aide | `docs/jouer.md:171` | `identique` | — |
| Liens cliquables (avec confirmation) | partage | — | `absent` | — |
| Options du chat (visibilité, couleurs, opacité, échelle, largeur, hauteur, interligne, délai) | confort | — | `absent` | — |
| Brouillon conservé à la fermeture (26.x) | confort | (à vérifier) | `absent` | — |
| Masquer les messages correspondants, chat sécurisé | modération | — | `absent` | — |
| Chuchotement | privé | type WHISPER `shared/src/proto.rs:49` | `identique` | — |
| Chat vocal (non présent dans Minecraft) | — | V pour parler | `différent` (ajout Epicube, gardé) | — |

## B11. Caméra et vue

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| 1re personne, 3e de dos, 3e de face | cadrage | `lib.rs:2455-2464` | `identique` | — |
| Champ de vision élargi en courant (≈ +15 %) et en vol (+10 %) | sensation de vitesse | `lib.rs:2448` | `identique` | — |
| Balancement en marchant | immersion | `lib.rs:2441` | `identique` | — |
| Bras en 1re personne | immersion | `docs/jouer.md:39` | `identique` | — |
| Caméra cinématique lissée | vidéos | — | `absent` | — |
| Capture d'écran (dossier screenshots) | souvenirs | — | `absent` | — |
| Capture panoramique (commande de débogage) | fonds d'écran | — | `absent` | — |

## B12. Son

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Sons de blocs par matériau (poser, casser, frapper, pas, chute) | retour sonore | casse_*, coup_*, pas_* (`audio/sfx`) | `identique` | — |
| Sons positionnés dans l'espace (atténuation linéaire, 16 blocs) | repérage | portée 24, stéréo `audio.rs:27,289` | `différent` | 16 blocs |
| Sons d'ambiance des grottes (au hasard, selon l'obscurité) | tension | boucle « grotte » continue `lib.rs:1604` | `différent` | — |
| Boucles d'ambiance de biome (nouveautés 26.x : oiseaux, insectes…) | décor | jour, nuit, vent, sous l'eau, Yomi, feu, eau, lave `lib.rs:1602-1610` | `identique` | — |
| Musique selon la situation (menu, jeu, créatif, sous l'eau, Nether par biome, End, boss, crédits) | ambiance | menu, jour, ciel, Yomi, boss, mort `audio.rs:31-53` | `différent` (pas de créatif, sous l'eau, par biome) | Morceaux par contrée (bambouseraie, montagne…) |
| Silence aléatoire entre les morceaux | respiration | `audio.rs:55-58` | `identique` | — |
| Disques de musique et juke-box | collection | — | `absent` | Disques de shellac et gramophone chikuonki |
| Sons de pluie et de tonnerre | météo | — | `absent` | — |
| Timbres du bloc musical | musique | 20 timbres selon le bloc dessous (`server/src/signal.rs`, `instrument`), dont les 4 rappa de l'akagane (D4c) | `différent` : pas de têtes de créatures sur le tambour | — |
| Sous-titres des sons | accessibilité | — | `absent` | Onomatopées en katakana stylisé |

## B13. Particules principales

| Élément Minecraft | Rôle de jeu | Équivalent Epicube | État | Proposition japonaise |
|---|---|---|---|---|
| Éclats de bloc cassé | retour visuel | `lib.rs:289-295,1509-1520` | `identique` | — |
| Éclats pendant le minage (frapper un bloc) | retour visuel | un éclat de la face frappée par tick `tsubu::crack` | `identique` | — |
| Coup critique | combat | étincelles `lib.rs:1350-1357` | `identique` | — |
| Coup enchanté, balayage, indicateur de dégâts | combat | croissant du balayage, cœurs sombres sur la créature frappée `tsubu::sweep`, `tsubu::damage` | `différent` : pas d'étincelles bleues du coup enchanté | Trait de sabre (zan) en croissant |
| Fumée et flamme des torches | lumière vivante | torches, bonbori (flamme verte), bougies, fourneaux allumés, stèle maudite `tsubu::animate` | `identique` | — |
| Poussière de redstone (fil alimenté) | lire un circuit | points de ki selon la force, sur le fil et les torches de ki | `identique` | — |
| Éclaboussures, bulles, gouttes de pluie | eau | bulles (colonnes, plongée), gouttelettes de pluie au sol autour de soi (10 × pluie² par tick à 10 blocs) | `identique` | — |
| Gouttes (eau, lave) sous les plafonds | indices de grotte | une fois sur dix sous un bloc plein portant de l'eau ou de la lave, et des feuillages sous la pluie | `identique` | — |
| Bulles de lave | danger | une fois sur cent à la surface, retombe | `identique` | — |
| Explosion (nuage et éclair) | spectacle | nuage blanc et fumée `tsubu::explosion` | `identique` | Hanabi qui s'épanouit |
| Cœurs (élevage, apprivoisement) | retour d'action | cœurs des naissances et des kesaran | `identique` | Petits cœurs manga |
| Villageois content / fâché, poudre d'os (étoiles vertes) | retour d'action | éclats verts et nuages rouges des villageois ; tsubu « content » (/particule) | `différent` : pas d'étoiles à la poudre d'os | Étoiles kira-kira |
| Notes du bloc musical | musique | notes onpu des chikuonki | `identique` | Notes de taiko |
| Portail | magie | points violets du voile du torii, fumée du portail céleste | `identique` | Pétales qui tourbillonnent dans le voile de torii |
| Enchantement (glyphes vers la table) | magie | glyphes des bibliothèques à deux pas vers l'autel (1/16) | `identique` | Kanji flottants vers l'autel |
| Manger (morceaux d'objet) | retour d'action | miettes devant la bouche | `différent` : couleur unique, pas la texture de l'aliment | Grains de riz |
| Fumée de feu de camp, cendres et âmes (Nether) | ambiance | colonne de fumée de l'irori allumé et ses braises ; cendres grises et blanches dans l'air de Yomi ; flammes bleues des onibi | `différent` : mêmes cendres dans toutes les contrées de Yomi | Cendres et feux follets à Yomi |
| Effets de potion (tourbillons colorés) | état | tourbillons autour de soi (1/15 par tick) | `différent` : une seule couleur, pas autour des autres | — |
| Feuilles qui tombent (26.x), pétales de sakura | saisons | une feuille sur cent tirages sous un feuillage, un pétale sur dix sous les sakura, rouge sous les érables | `identique` | — |
| Commande `/particle` | cartes, spectacles | `/particule <nom> [x y z] [dx dy dz] [vitesse] [nombre] [force]`, 23 tsubu | `différent` : nos 23 genres, pas les ~110 de Minecraft | — |

---

## Ordre de travail proposé (lots, dépendances d'abord)

| # | Lot | Contenu | Dépend de | Effort |
|---|---|---|---|---|
| 1 | **Fondation des ticks** | File unique de ticks planifiés (échéance, priorité, ordre d'arrivée, anti-doublon) ; mises à jour de voisins immédiates dans un ordre fixe ; ticks aléatoires par section (3 par section). Remplace le cycle de 5 ticks et la file `pending`. | — | moyen |
| 2 | **Fluides fidèles** | Recherche de pente (4/2), règle des 3 sources, lave 30/10 ticks et portée 7 à Yomi, délai ×4, contact vérifié par la lave, pierre lisse, eau qui casse les petits blocs, courant qui pousse. | 1 | moyen |
| 3 | **Blocs qui tombent** | Entité de chute (délai 2, gravité 0,04, frein 0,98), casse en objet sur torche, enclume et concrétion qui tombent et blessent, poudre de shikkui → enduit, échafaudage ashiba. | 1 | moyen |
| 4 | **Feu** | Bloc de feu (âge, tick 30–39), table d'inflammabilité, propagation bornée près des joueurs, briquet, lave qui allume, roche de Yomi éternelle, onibi = feu des âmes, entité en feu. | 1, 2 | gros |
| 5 | **Explosions** | Rayons 16³ et résistance par bloc, exposition, dégâts et recul exacts, explosif-entité, mèche courte en chaîne, rien sous l'eau, butin 100 %/1/p, feu d'explosion. | 3, 4 | moyen |
| 6 | **Circuits : fidélité** | Fil recalculé tout de suite, priorités des diodes, quasi-connectivité, mouvement de poussoir en 2 ticks avec entités, « crachat », entrées latérales de la balance, lecture à travers un bloc, cadran et cible aux formules exactes, timbres du taiko. | 1 | moyen |
| 7 | **Circuits : nouveaux blocs simples** | Sceau de bois (30 ticks, flèches), dalle de sanctuaire, plateaux lestés, porte de kura, trappe, kido, tansu à clochette, minerai de reiseki qui luit, mochi/mizuame (blocs collants). | 6 | moyen |
| 8 | **Automatisation** | Lanceur karakuri (actions du dispenser) séparé du distributeur, inventaires 9 / 5, trémie ↔ compost, artisan karakuri (crafter), rails en pente, rail d'exorcisme, chariots à tansu / masu / hanabi / vapeur, frottements et accélérations exacts. | 6, 7 | gros |
| 9 | **Agriculture** | 8 stades, lumière ≥ 9, humidité 0–7, herbe et arbres fidèles, bambou 16, canne satōkibi, cactus qui pousse et pique, shiitake, kombu, suika, satsumaimo, daikon, tsuta. | 1 | moyen |
| 10 | **Glace et neige** | Fonte (> 11), glace → eau, gel des lacs du Pays de neige, couches de neige ; accumulation quand la météo existera. | 1 (+ météo pour la neige) | petit |
| 11 | **Élevage et abeilles** | Chiffres d'élevage (300 s, 1 200 s, 8 blocs, ponte 300–600 s, 1/32), lait, broutage, teintures ; puis mitsubachi, subako, miel 0–5, pollinisation, fumée. | 9 (pollinisation) | moyen (élevage) + gros (abeilles) |
| 12 | **Composants modernes** | Oreille de kodama (vibrations), lanterne d'akagane (cuivre, oxydation rokushō), bonshō, kendai, gramophone + disques, pointe de Raijin (si météo). | 6, 8 | gros |
| 13 | **Touches et contrôles** | Inverser accroupi/courir, main gauche (F), pipette (molette), Tab présences, F1, F2, F11, F3 + combinaisons, bascules, fenêtre du double appui, inversion de la souris, molette. | — | petit |
| 14 | **HUD** | Icônes d'effets, titre/sous-titre et action bar distincts, absorption, vague de régénération, tremblement ≤ 4 PV et faim sans saturation, toasts emaki, liste des joueurs, indicateur de sauvegarde, écran de mort à boutons, voiles (portail, nausée, sommeil). | 13 (main gauche) | moyen |
| 15 | **Options et accessibilité** | Luminosité, particules, distances (2–32, simulation), champ 30–110, catégories de son (11), périphérique, sous-titres en onomatopées, narrateur, contrastes, options du chat, langues. | 16 (catégories de son) | moyen |
| 16 | **Son** | Catégories par source, atténuation 16 blocs, sons de grotte aléatoires, musiques par contrée/sous l'eau/créatif, disques, timbres du taiko. | — | petit à moyen |
| 17 | **Particules** | Système générique (vitesse, gravité, durée, texture), puis fumée/flamme, lucioles de ki, eau, explosion hanabi, cœurs, kira-kira, notes, portail, kanji d'enchantement. | 4, 5 (feu, explosions) pour certaines | moyen |

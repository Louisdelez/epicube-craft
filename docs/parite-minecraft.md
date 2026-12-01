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

Tout ce qui existe mais s'écarte d'un chiffre : durée des outils, cuisson de 10 s, duretés, lumières, butins, 8 stades de pousse, touches (accroupi et courir), etc. Petit à faire, et une centaine d'éléments passent à « identique ».

### Phase C : les systèmes

Feu ; eau et lave fidèles ; blocs qui tombent ; explosions par rayons ; météo et lune ; main secondaire ; orbes d'expérience ; enchantements complets, livres, enclume et meule ; alambic et potions ; sommeil, mort et réapparition ; règles de jeu et commandes.

### Phase D : le contenu

Minerais et métaux (cuivre…) ; couleurs ; essences de bois ; roches et maçonnerie ; rangements et postes de métier ; bateaux et montures ; créatures (faune, monstres, compagnons) ; villages vivants et raids.

### Phase E : le monde

Générateur en 3D (falaises, surplombs) ; biomes au climat ; océans ; grottes ; structures ; Abîme et Zénith complets ; types de monde.

### Phase F : l'interface

Écran de jeu (effets, titres), options et accessibilité, son, particules, progrès et statistiques.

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

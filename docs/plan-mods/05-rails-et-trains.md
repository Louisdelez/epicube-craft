# Étape 5. Rails et trains

> **But.** Relier deux lieux par une vraie ligne. **Fini quand** un train de dix wagons va de la mine au port à l'heure, conduit par un
> habitant, et freine en entier si un attelage casse.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO37](#mo37) Poser la voie | gros | Tracer et bâtir une vraie ligne, de la mine à la ville. | [RN55](../plan-realisme-astral/04-machines.md) |
| [MO38](#mo38) Freins, attelages et rames | gros | Tirer vingt wagons, et pouvoir s'arrêter. | [MO30](04-lever-creuser-batir.md#mo30), [MO37](05-rails-et-trains.md#mo37), [MO32](04-lever-creuser-batir.md#mo32) |
| [MO39](#mo39) Signaux et cantons | moyen | Deux trains sur la même ligne, et jamais l'un dans l'autre. | [MO37](05-rails-et-trains.md#mo37), [RN51](../plan-realisme-astral/04-machines.md) |
| [MO40](#mo40) Gares, lignes et horaires | gros | Une ligne tourne sans vous, prend des gens et des colis, et rattrape son retard. | [MO39](05-rails-et-trains.md#mo39), [MO27](03-deplacer-trier-commander.md#mo27), [MO25](03-deplacer-trier-commander.md#mo25) |
| [MO41](#mo41) Caténaire, tram et métro | moyen | Rouler sans charbon ni essence. | [MO37](05-rails-et-trains.md#mo37), [RN58](../plan-realisme-astral/04-machines.md), [RN49](../plan-realisme-astral/04-machines.md) |

<a id="mo37"></a>

### MO37. Poser la voie

*Gros.* Dépend de : [RN55](../plan-realisme-astral/04-machines.md).

**But.** Tracer et bâtir une vraie ligne, de la mine à la ville.

**La loi.** Sans dévers, il faut 430 m de rayon pour rouler à 60 km/h, et 1 190 m à 100. Une rampe de 25 ‰ retient 245 N par tonne, dix fois
le roulement. Rail courant : 50 kg par mètre ; une traverse de bois tous les 50 cm
([traverses](https://en.wikipedia.org/wiki/Railroad_tie)).

**Ce qu'on fait.** On pose la voie par travées : rails, traverses, attaches, ballast, à l'écartement voulu (1 435 mm, 1 000 mm, 600 mm).
L'outil de tracé propose la courbe, son raccordement et son dévers, et dit la vitesse permise. Aiguille à deux lames, avec son verrou et le
contact qui prouve qu'elle est bien posée, croisement, plaque tournante, crémaillère pour les fortes pentes. On commence par la voie de bois
ferrée des mines, qui prend peu de fer. Trois rails servent deux écartements ; un seul, une poutre, porte le monorail et le train suspendu.

**D'où vient l'idée.** Create (voies), Steam 'n' Rails, Immersive Railroading, Railcraft, Bits 'n' Tracks, Traincraft. Étudié dans : la
logistique et les trains de Create ([D1](audit-create-logistique-trains.md#d1), [D5](audit-create-logistique-trains.md#d5)) ; les transports
et le monde ([A3](audit-transports-monde.md#a3), [A6](audit-transports-monde.md#a6), [A7](audit-transports-monde.md#a7),
[A10](audit-transports-monde.md#a10), [A13](audit-transports-monde.md#a13), [A14](audit-transports-monde.md#a14)) ; les mods d'industrie
([A7](audit-industrie.md#a7)) ; les véhicules de la suite Create ([D8](audit-suite-vehicules.md#d8)).

**Fichiers.** `server/src/voies.rs` (neuf), `shared/src/planete/rails_pose.rs`, `server/src/rails.rs`, `science/src/engin/sol.rs`,
`science/src/exemples/rails.rs` (neuf), `client/src/batir.rs`.

**Fini quand** ces essais passent :

- `la_voie_tient_son_ecartement` : une traverse sur deux manque : la voie s'ouvre sous la charge, et l'engin déraille.
- `une_aiguille_ne_bouge_pas_sous_un_train` : les boudins la tiennent, et le levier refuse.
- `le_devers_compense_la_courbe` : à la vitesse prévue, l'effort de côté est nul à 5 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Voie de mine, trois mètres à 600 mm | Sur le terrain | 3 000 × 1 000 × 170 | acier 6,1 L, chêne 75 L | 100 kg |
| Travée de voie normale, six mètres | Sur le terrain | 6 000 × 2 600 × 320 | acier 82 L, chêne 975 L | 1,3 t |
| Aiguille à deux lames | Sur le terrain | 10 000 × 3 000 × 320 | acier 250 L, chêne 2,6 m³ | 3,8 t |
| Levier d'aiguille à contrepoids | Forge | 900 × 500 × 1 100 | acier 4,0 L, fonte 3,0 L | 53 kg |
| Plaque tournante de quatre mètres | Sur le terrain | 4 000 × 4 000 × 500 | acier 350 L, fonte 100 L | 3,5 t |
| Barre de crémaillère de trois mètres | Atelier de montage | 3 000 × 160 × 160 | acier 18 L | 140 kg |
| Gabarit d'écartement | Forge | 1 700 × 120 × 40 | acier 0,9 L | 7,1 kg |

<a id="mo38"></a>

### MO38. Freins, attelages et rames

*Gros.* Dépend de : [MO30](04-lever-creuser-batir.md#mo30), [MO37](05-rails-et-trains.md#mo37), [MO32](04-lever-creuser-batir.md#mo32).

**But.** Tirer vingt wagons, et pouvoir s'arrêter.

**La loi.** La conduite d'air est à 5 bars, et l'on freine en la vidant : un attelage cassé arrête donc tout le train. L'onde court à 280
m/s ; un cylindre de train de marchandises met 18 à 30 s à se remplir
([règlement européen](https://legislation.gov.uk/eudn/2006/861/annex/annex/I/2006-07-28)). Un attelage à vis casse vers 850 kN.

**Ce qu'on fait.** Compresseur, réservoirs, robinet du mécanicien, distributeur et sabots sont des pièces de l'atelier. L'attelage a du jeu,
tire, pousse et casse. Le patinage baisse l'effort : on sable le rail ou l'on ferme le régulateur. Chaque wagon pèse ce qu'il porte. Create
donne le même freinage à un wagon vide et à un train de mille tonnes. La roue grimpe sur le rail et le train déraille quand la poussée de
côté dépasse 0,95 fois la charge de la roue sur rail sec, ou 1,3 fois sur rail gras, pour un boudin à 70°
([Nadal](https://en.wikipedia.org/wiki/Nadal_formula)). Une caisse qui penche passe la courbe plus vite sans bousculer personne. Les
montagnes russes suivent les mêmes lois : une chaîne monte le wagonnet, son poids fait le reste.

**D'où vient l'idée.** Immersive Railroading, Create: Train Physics, Loconautics, Create: Train Parts, Trainutilities. Étudié dans : la
mécanique de Create ([M48](audit-create-mecanique.md#m48)) ; la logistique et les trains de Create
([D2](audit-create-logistique-trains.md#d2), [D3](audit-create-logistique-trains.md#d3), [D4](audit-create-logistique-trains.md#d4),
[D11](audit-create-logistique-trains.md#d11)) ; les transports et le monde ([A1](audit-transports-monde.md#a1),
[A2](audit-transports-monde.md#a2), [A3](audit-transports-monde.md#a3), [A4](audit-transports-monde.md#a4),
[A5](audit-transports-monde.md#a5), [A8](audit-transports-monde.md#a8), [A9](audit-transports-monde.md#a9)) ; les véhicules de la suite
Create ([C5](audit-suite-vehicules.md#c5)).

**Fichiers.** `science/src/engin.rs`, `science/src/engin/sol.rs`, `science/src/exemples/rails.rs` (neuf, avec
[MO37](05-rails-et-trains.md#mo37)), `server/src/engins.rs`, `server/src/wagons.rs`, `science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `attelage_rompu_tout_s_arrete` : les deux moitiés du train freinent seules.
- `une_longue_rame_freine_plus_tard` : les derniers wagons serrent après les premiers, au temps de l'onde.
- `le_sable_rend_l_adherence` : sous la pluie, la locomotive repart une fois le rail sablé.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Wagonnet de bois et de fer, cinq cents litres | Atelier de montage | 1 300 × 700 × 1 000 | chêne 100 L, acier 10 L | 150 kg |
| Attelage à vis | Forge | 900 × 250 × 250 | acier 4,6 L | 36 kg |
| Tampon à ressort | Forge | 650 × 450 × 450 | acier 9,5 L | 75 kg |
| Robinet du mécanicien | Centre d'usinage | 250 × 200 × 250 | bronze 1,4 L | 12 kg |
| Distributeur et réservoir de frein | Moule de sable | 700 × 350 × 350 | fonte 3,0 L, acier 3,5 L, laiton 0,3 L | 52 kg |
| Draisine à bras | Atelier de montage | 1 800 × 1 650 × 1 300 | chêne 110 L, fonte 12 L, acier 5,0 L | 205 kg |
| Sablière | Atelier de montage | 500 × 500 × 600 | acier 4,0 L, sable 50 L | 110 kg |
| Bogie à deux essieux | Atelier de montage | 3 200 × 2 500 × 1 000 | acier 720 L | 5,7 t |
| Locotracteur de mine | Atelier de montage | 3 200 × 1 300 × 1 800 | acier 300 L, plomb 70 L, cuivre 20 L | 3,3 t |

<a id="mo39"></a>

### MO39. Signaux et cantons

*Moyen.* Dépend de : [MO37](05-rails-et-trains.md#mo37), [RN51](../plan-realisme-astral/04-machines.md).

**But.** Deux trains sur la même ligne, et jamais l'un dans l'autre.

**La loi.** Un courant passe dans les deux rails ; un essieu les relie, le relais tombe, le signal se ferme. Si un rail casse, le relais
tombe aussi.

**Ce qu'on fait.** Circuit de voie, relais, signal à palette ou à feux, enclenchement qui interdit deux itinéraires contraires, avertisseur
posé à la distance de freinage, chaîne de cantons réservée avant d'entrer, tableau à une lampe par canton. Au passage à niveau, la cloche
sonne au moins vingt secondes avant le train
([règle américaine](https://highways.dot.gov/safety/hsip/xings/highway-rail-crossing-handbook-third-edition/chapter-2-engineered-treatments-1)) :
à 120 km/h, le contact est donc à 670 m. Rien n'est deviné par le jeu : ce sont des fils, des piles et des contrepoids. L'automate vient
ensuite, pour surveiller la vitesse.

**D'où vient l'idée.** Create (signaux), Steam 'n' Rails (sémaphores), Railcraft, Create: Realism (ETCS), Signals, SWE Signal. Étudié dans :
la logistique et les trains de Create ([D3](audit-create-logistique-trains.md#d3), [D5](audit-create-logistique-trains.md#d5),
[D6](audit-create-logistique-trains.md#d6), [D7](audit-create-logistique-trains.md#d7), [D13](audit-create-logistique-trains.md#d13),
[D14](audit-create-logistique-trains.md#d14)) ; les transports et le monde ([A11](audit-transports-monde.md#a11)).

**Fichiers.** `science/src/exemples/rails.rs` (neuf, avec [MO37](05-rails-et-trains.md#mo37)), `science/src/machine.rs`,
`server/src/science.rs`, `server/src/voies.rs` (neuf, avec [MO37](05-rails-et-trains.md#mo37)).

**Fini quand** ces essais passent :

- `l_essieu_ferme_le_canton` : le signal passe au rouge quand le premier essieu entre, au vert quand le dernier sort.
- `un_rail_casse_ferme_le_signal` : et un fil coupé aussi.
- `deux_itineraires_contraires_sont_refuses` : l'aiguille reste verrouillée tant que le signal est ouvert.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Relais de voie | Tour d'horloger | 100 × 80 × 100 | cuivre 0,1 L, acier 0,2 L, verre 0,1 L | 2,9 kg |
| Joint isolant de rail | Forge | 600 × 80 × 160 | acier 2,2 L, papier 0,3 L | 18 kg |
| Signal à palette | Atelier de montage | 1 500 × 400 × 6 000 | acier 30 L, fonte 6,0 L, verre 0,3 L | 280 kg |
| Table d'enclenchement à cinq leviers | Atelier de montage | 900 × 700 × 1 300 | acier 20 L, laiton 2,0 L | 175 kg |
| Tableau du réseau à soixante lampes | Atelier de montage | 2 000 × 60 × 1 000 | acier 2,5 L, cuivre 0,3 L, verre 0,3 L | 23 kg |
| Panneau de vitesse émaillé | Établi | 600 × 60 × 2 500 | acier 0,3 L, pin 13 L | 8,9 kg |
| Barrière de passage à niveau | Atelier de montage | 5 000 × 500 × 1 300 | pin 40 L, fonte 20 L, acier 8,0 L | 225 kg |

<a id="mo40"></a>

### MO40. Gares, lignes et horaires

*Gros.* Dépend de : [MO39](05-rails-et-trains.md#mo39), [MO27](03-deplacer-trier-commander.md#mo27),
[MO25](03-deplacer-trier-commander.md#mo25).

**But.** Une ligne tourne sans vous, prend des gens et des colis, et rattrape son retard.

**La loi.** Un voyageur debout tient 1 m/s² : le métro de Londres part à 1,3 et freine à 1,14
([rames 2009](https://en.wikipedia.org/wiki/London_Underground_2009_Stock)). Depuis 100 km/h, il faut alors 340 à 390 m pour s'arrêter.

**Ce qu'on fait.** Une feuille de marche donne les arrêts, les attentes et les raccordements ; un mécanicien, un habitant ou un automate la
suit. Le temps de trajet vient de la traction et des freins, pas d'une vitesse fixe. Aucun départ porte ouverte. Quais, affichage, annonces,
correspondances, causes de retard. Les colis descendent à la gare écrite sur leur étiquette. La ligne du joueur peut rejoindre une vraie
ligne de la Terre, au même écartement. Le portillon lit un billet ou un badge ; les portes du quai ne s'ouvrent que devant la rame.

**D'où vient l'idée.** Create (gare, horaire), Railways Navigator, Minecraft Transit Railway, Track Map, Little Logistics. Étudié dans : la
logistique et les trains de Create ([D8](audit-create-logistique-trains.md#d8), [D9](audit-create-logistique-trains.md#d9),
[D10](audit-create-logistique-trains.md#d10)) ; les transports et le monde ([A12](audit-transports-monde.md#a12)).

**Fichiers.** `server/src/horaires.rs`, `server/src/trains.rs`, `server/src/voies.rs` (neuf, avec [MO37](05-rails-et-trains.md#mo37)),
`server/src/colis.rs` (neuf, avec [MO27](03-deplacer-trier-commander.md#mo27)), `client/src/carte.rs`, `server/src/gens.rs`.

**Fini quand** ces essais passent :

- `le_train_s_arrete_au_quai` : à cinquante centimètres près, vide comme plein.
- `un_retard_se_rattrape` : l'arrêt raccourcit et l'allure monte, sans passer la vitesse permise.
- `un_colis_descend_a_sa_gare` : et reste au quai si personne ne vient.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Élément de quai | Sur le terrain | 4 000 × 2 000 × 1 000 | béton 1,9 m³, acier 30 L | 4,6 t |
| Tableau des départs à palettes | Atelier de montage | 2 000 × 200 × 900 | acier 10 L, aluminium 4,0 L, cuivre 0,5 L | 94 kg |
| Horloge de quai à deux faces | Atelier de montage | 700 × 150 × 900 | acier 3,0 L, verre 1,7 L | 28 kg |
| Casier de tri à vingt-quatre cases | Établi | 2 000 × 300 × 1 500 | pin 76 L | 38 kg |
| Fourgon postal de six mètres | Atelier de montage | 6 000 × 2 600 × 3 200 | acier 280 L, chêne 2,4 m³ | 3,9 t |
| Grue à colis sur colonne | Atelier de montage | 3 500 × 500 × 3 500 | acier 50 L | 390 kg |
| Attrape-sac postal | Forge | 1 200 × 500 × 2 500 | acier 4,5 L | 35 kg |
| Banc de quai | Établi | 2 000 × 600 × 850 | chêne 50 L, fonte 6,0 L | 78 kg |

<a id="mo41"></a>

### MO41. Caténaire, tram et métro

*Moyen.* Dépend de : [MO37](05-rails-et-trains.md#mo37), [RN58](../plan-realisme-astral/04-machines.md),
[RN49](../plan-realisme-astral/04-machines.md).

**But.** Rouler sans charbon ni essence.

**La loi.** Tension vraie : 600 à 750 V pour un tram, 15 000 V en Suisse, 25 000 V ailleurs. À puissance égale, une tension dix fois plus
haute perd cent fois moins.

**Ce qu'on fait.** Un pantographe frotte sous le fil : le contact glisse, saute, étincelle et s'use. Le courant revient par le rail. La
tension baisse loin de la sous-station. Le troisième rail, le trolleybus et l'auto-tamponneuse sont la même chose. Toucher le fil blesse
([RN49](../plan-realisme-astral/04-machines.md)). Entre deux sous-stations, une section sans courant se passe sur l'élan. Le train porté par
des aimants vient en dernier : il faut régler leur courant sans arrêt, ou il colle à son rail.

**D'où vient l'idée.** Pantographs & Wires, Create: Electric Trains, Immersive Railroading, Tramways, Loconautics. Étudié dans : la
logistique et les trains de Create ([D12](audit-create-logistique-trains.md#d12)).

**Fichiers.** `science/src/machine.rs`, `science/src/engin.rs`, `server/src/lignes.rs` (neuf, avec
[RN58](../plan-realisme-astral/04-machines.md)), `science/src/exemples/rails.rs` (neuf, avec [MO37](05-rails-et-trains.md#mo37)).

**Fini quand** ces essais passent :

- `la_tension_baisse_au_loin` : mesurée au bout de la ligne, elle suit la résistance du fil et le courant.
- `le_pantographe_garde_le_contact` : jusqu'à une vitesse, puis il décolle et l'arc apparaît.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Poteau et console de ligne | Sur le terrain | 3 000 × 500 × 8 000 | acier 40 L, porcelaine 2,0 L | 320 kg |
| Pantographe | Atelier de montage | 1 600 × 1 200 × 500 | acier 5,0 L, aluminium 4,0 L, graphite 0,6 L | 51 kg |
| Patin de troisième rail | Moule de sable | 300 × 200 × 120 | fonte 1,2 L, cuivre 0,2 L | 10 kg |
| Sous-station de 750 volts | Atelier de montage | 2 500 × 1 200 × 2 200 | acier 120 L, cuivre 30 L | 1,2 t |
| Tram à deux essieux | Atelier de montage | 8 000 × 2 200 × 3 200 | acier 750 L, chêne 900 L, cuivre 60 L, verre 60 L | 7,2 t |

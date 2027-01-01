# Étape 3. Déplacer, trier, commander

> **But.** Faire travailler une usine sans la porter sur son dos. **Fini quand** une chaîne monte des lanternes toute seule, avec des pièces
> triées, comptées et apportées par bande.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO21](#mo21) La bande transporteuse | gros | Poser une caisse à un bout et la retrouver à l'autre, à son vrai poids. | [RN43](../plan-realisme-astral/04-machines.md), [MO02](01-mecanique.md#mo02) |
| [MO22](#mo22) Le vrac qui coule | gros | Remplir un silo, vider une trémie, remonter du grain. | [MO21](03-deplacer-trier-commander.md#mo21), [MO12](02-travailler-la-matiere.md#mo12) |
| [MO23](#mo23) Les tubes à air | petit | Envoyer un pli ou une fiole à l'autre bout du bâtiment. | [MO19](02-travailler-la-matiere.md#mo19) |
| [MO24](#mo24) Peser, reconnaître et trier | moyen | Une machine sépare ce qu'elle sait mesurer, et rien d'autre. | [MO21](03-deplacer-trier-commander.md#mo21), [RN51](../plan-realisme-astral/04-machines.md), [RN54](../plan-realisme-astral/04-machines.md) |
| [MO25](#mo25) L'automate | gros | Faire obéir une machine à un programme que l'on a écrit. | [RN51](../plan-realisme-astral/04-machines.md) |
| [MO26](#mo26) Le bras | gros | Une machine prend, pose, visse, soude ou peint à la place d'une main. | [MO09](01-mecanique.md#mo09), [MO06](01-mecanique.md#mo06), [MO25](03-deplacer-trier-commander.md#mo25) |
| [MO27](#mo27) Caisses, palettes et adresses | moyen | Grouper, étiqueter et confier un envoi, qui arrive au bon endroit. | [MO21](03-deplacer-trier-commander.md#mo21), [MO24](03-deplacer-trier-commander.md#mo24) |
| [MO28](#mo28) Le stock et la commande | moyen | Savoir ce qu'il reste, et lancer une fabrication avant de manquer. | [MO27](03-deplacer-trier-commander.md#mo27), [MO25](03-deplacer-trier-commander.md#mo25), [RC38](../plan-realisme-astral/05-parole-et-societe.md) |
| [MO29](#mo29) La chaîne de montage | gros | Partager un schéma entre plusieurs postes, et sortir cent pièces au lieu d'une. | [MO21](03-deplacer-trier-commander.md#mo21), [MO26](03-deplacer-trier-commander.md#mo26), [MO24](03-deplacer-trier-commander.md#mo24) |

<a id="mo21"></a>

### MO21. La bande transporteuse

*Gros.* Dépend de : [RN43](../plan-realisme-astral/04-machines.md), [MO02](01-mecanique.md#mo02).

**But.** Poser une caisse à un bout et la retrouver à l'autre, à son vrai poids.

**La loi.** L'arbre paie le poids levé et le frottement des rouleaux : 50 tonnes par heure montées de 5 m demandent 0,68 kW de plus qu'à
plat. Trop raide, tout glisse : 15° pour du grain, 18° pour du charbon
([pentes](https://www.engineeringtoolbox.com/conveyor-slopes-d_1559.html)).

**Ce qu'on fait.** Une bande est une large courroie sur deux tambours. Chaque objet y a sa place, sa longueur et son poids : il avance avec
elle, bute, s'accumule, tombe au bout. Le vrac y fait un tas continu. Le serveur la calcule comme une file à une seule dimension, et
n'envoie que les entrées et les sorties ; le client dessine le reste. Jamais de pile : un objet par place. La même file sert aux rouleaux, à
la chaîne aérienne à crochets, au tapis roulant et à l'escalier mécanique.

**D'où vient l'idée.** Create (bande, chaîne aérienne, socle), Create: Escalated, Immersive Engineering, Little Logistics. Étudié dans : la
mécanique de Create ([M10](audit-create-mecanique.md#m10), [M11](audit-create-mecanique.md#m11)) ; la logistique et les trains de Create
([A3](audit-create-logistique-trains.md#a3), [A10](audit-create-logistique-trains.md#a10), [A11](audit-create-logistique-trains.md#a11)) ;
les transports et le monde ([C7](audit-transports-monde.md#c7)) ; les mods d'industrie ([A7](audit-industrie.md#a7),
[N1](audit-industrie.md#n1)) ; les véhicules de la suite Create ([I2](audit-suite-vehicules.md#i2)).

**Fichiers.** `server/src/bandes.rs` (neuf), `shared/src/bandes.rs` (neuf), `shared/src/proto.rs`, `science/src/machine.rs`,
`client/src/scene.rs`, `server/src/tas.rs`.

**Fini quand** ces essais passent :

- `une_bande_paie_ce_qu_elle_leve` : la puissance prise à l'arbre est celle du poids levé plus le frottement, à 10 % près.
- `trop_raide_ca_glisse` : au-delà de l'angle de sa matière, la charge reste en bas.
- `rien_ne_se_chevauche` : une bande arrêtée au bout s'emplit puis bloque, sans rien perdre.
- `mille_charges_tiennent_le_budget` : mille objets sur cent bandes prennent moins de deux millisecondes par pas.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Tapis de mine en toile et bois | Atelier de montage | 4 000 × 600 × 800 | pin 60 L, coton 6,0 L, acier 3,0 L | 57 kg |
| Travée de bande de gomme, quatre mètres | Atelier de montage | 4 000 × 700 × 900 | acier 18 L, caoutchouc 34 L | 175 kg |
| Tambour moteur | Atelier de montage | 900 × 400 × 400 | acier 11 L, cuivre 1,5 L, caoutchouc 2,0 L | 100 kg |
| Chemin à rouleaux de trois mètres | Atelier de montage | 3 000 × 700 × 800 | acier 9,3 L | 73 kg |
| Travée de chaîne aérienne à crochets | Atelier de montage | 4 000 × 400 × 700 | acier 12 L | 94 kg |
| Marche d'escalier mécanique | Fonderie | 1 000 × 420 × 400 | aluminium 5,0 L, acier 1,5 L, caoutchouc 0,3 L | 26 kg |

<a id="mo22"></a>

### MO22. Le vrac qui coule

*Gros.* Dépend de : [MO21](03-deplacer-trier-commander.md#mo21), [MO12](02-travailler-la-matiere.md#mo12).

**But.** Remplir un silo, vider une trémie, remonter du grain.

**La loi.** Un trou laisse passer C·ρ·√g·(D − k·d)^2,5, avec C entre 0,55 et 0,65 : du blé par un trou de 10 cm, 3,9 kg par seconde, que le
silo soit plein ou presque vide ([loi de Beverloo](https://arxiv.org/pdf/0707.4550)). Trop étroit, il se forme une voûte.

**Ce qu'on fait.** Grain, sable, charbon, minerai et farine coulent selon la taille de leurs grains et leur angle de talus. Trémie, silo,
goulotte, trappe, vis d'Archimède, élévateur à godets, pelle. Une voûte se casse à la barre. Ce lot retire la dernière trémie de l'ancien
jeu (`tick_hoppers`) : elle passe encore un objet toutes les 0,4 s sans rien dépenser.

**D'où vient l'idée.** Create (goulotte, entonnoir, coffre géant), Create: Silos, Immersive Engineering, Farming mods. Étudié dans : la
mécanique de Create ([M50](audit-create-mecanique.md#m50)) ; la logistique et les trains de Create
([A1](audit-create-logistique-trains.md#a1), [A2](audit-create-logistique-trains.md#a2), [A4](audit-create-logistique-trains.md#a4),
[A7](audit-create-logistique-trains.md#a7), [A8](audit-create-logistique-trains.md#a8)).

**Fichiers.** `science/src/vrac.rs` (neuf), `server/src/signal.rs`, `server/src/tas.rs`, `shared/src/rangement.rs`, `shared/src/bandes.rs`
(neuf, avec [MO21](03-deplacer-trier-commander.md#mo21)).

**Fini quand** ces essais passent :

- `un_silo_coule_regulier` : le débit reste le même à 5 % près pendant que le niveau baisse.
- `un_trou_trop_petit_se_bouche` : sous cinq grains de large, une voûte se forme.
- `une_vis_remonte_le_grain` : et l'arbre paie le poids monté, plus un large frottement.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pelle à grain | Établi | 1 300 × 350 × 100 | chêne 1,6 L, aluminium 0,4 L | 2,2 kg |
| Glissière de planches doublée de tôle | Établi | 3 000 × 320 × 270 | pin 30 L, acier 2,2 L | 32 kg |
| Trémie à trappe de cinq cents litres | Atelier de montage | 1 000 × 1 000 × 1 000 | acier 9,0 L | 71 kg |
| Goulotte à volet, deux sorties | Établi | 900 × 700 × 900 | acier 2,2 L | 17 kg |
| Vis à grain de trois mètres | Atelier de montage | 3 000 × 250 × 250 | acier 8,5 L | 67 kg |
| Élévateur à godets de six mètres | Atelier de montage | 900 × 600 × 6 000 | acier 50 L, caoutchouc 25 L | 415 kg |
| Silo de dix mètres cubes | Atelier de montage | 2 200 × 2 200 × 4 500 | acier 55 L | 430 kg |

<a id="mo23"></a>

### MO23. Les tubes à air

*Petit.* Dépend de : [MO19](02-travailler-la-matiere.md#mo19).

**But.** Envoyer un pli ou une fiole à l'autre bout du bâtiment.

**La loi.** Une différence de pression de quelques kilopascals pousse une capsule de 110 mm à 6 ou 8 m/s
([hôpitaux](https://med.stanford.edu/news/all-news/2010/01/gone-with-the-wind-tubes-are-whisking-samples-across-hospital.html)).

**Ce qu'on fait.** Une pression plus forte derrière que devant pousse la capsule ; l'air qui fuit autour la freine. Un aiguillage choisit le
poste d'arrivée. Le même courant d'air emporte la sciure et le grain. On ne voyage pas dans un tube : pour les gens, il y a le toboggan,
l'ascenseur et le tapis.

**D'où vient l'idée.** Create: Hypertubes, PneumaticCraft, Mail mods. Étudié dans : la logistique et les trains de Create
([A9](audit-create-logistique-trains.md#a9)).

**Fichiers.** `science/src/fluides.rs`, `science/src/machine.rs`, `science/src/exemples/air.rs` (neuf, avec
[MO19](02-travailler-la-matiere.md#mo19)), `server/src/bandes.rs` (neuf, avec [MO21](03-deplacer-trier-commander.md#mo21)).

**Fini quand** ces essais passent :

- `une_capsule_arrive_a_son_poste` : deux kilos sur cent mètres, en douze à vingt secondes ; trop lourde, elle s'arrête au pied de la
  montée.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Capsule de 110 mm | Centre d'usinage | 250 × 110 × 110 | aluminium 0,3 L, laine 0,1 L, cuir 20 mL | 840 g |
| Tronçon de tube de quatre mètres | Atelier de montage | 4 000 × 120 × 120 | acier 2,1 L | 17 kg |
| Poste d'envoi à sas | Atelier de montage | 400 × 300 × 900 | acier 4,0 L, laiton 0,5 L | 36 kg |
| Aiguillage à trois voies | Atelier de montage | 700 × 400 × 500 | acier 5,0 L, cuivre 0,2 L | 41 kg |

<a id="mo24"></a>

### MO24. Peser, reconnaître et trier

*Moyen.* Dépend de : [MO21](03-deplacer-trier-commander.md#mo21), [RN51](../plan-realisme-astral/04-machines.md),
[RN54](../plan-realisme-astral/04-machines.md).

**But.** Une machine sépare ce qu'elle sait mesurer, et rien d'autre.

**La loi.** Chaque capteur a son vrai pouvoir : la balance pèse, la cellule voit une ombre ou une couleur, l'aimant sent le fer, la fente
mesure une taille, le lecteur lit une étiquette.

**Ce qu'on fait.** Dans les mods, un filtre connaît l'objet par son nom. Ici, il faut une différence que l'on puisse mesurer. Un volet, un
poussoir ou un jet d'air agit ensuite. Les façons de partager une bande (tour à tour, à parts égales, au premier libre) deviennent des
réglages. On en tire la trieuse de pièces, d'œufs, de pommes, de minerai et de déchets, le compteur, le seuil de niveau, le partage d'une
bande en deux ou trois.

**D'où vient l'idée.** Create (filtres, tunnels, observateur, seuil), Create: Sensors, Super Factory Manager, Integrated Dynamics. Étudié
dans : la mécanique de Create ([M37](audit-create-mecanique.md#m37)) ; la logistique et les trains de Create
([A4](audit-create-logistique-trains.md#a4), [B2](audit-create-logistique-trains.md#b2), [B11](audit-create-logistique-trains.md#b11),
[C3](audit-create-logistique-trains.md#c3)) ; les mods d'industrie ([N1](audit-industrie.md#n1)).

**Fichiers.** `science/src/exemples/capteurs.rs` (neuf), `science/src/machine.rs`, `server/src/bandes.rs` (neuf, avec
[MO21](03-deplacer-trier-commander.md#mo21)), `shared/src/pesee.rs`.

**Fini quand** ces essais passent :

- `la_trieuse_separe_les_pieces` : cent pièces de trois diamètres finissent dans trois bacs, sans une erreur.
- `le_fer_suit_l_aimant` : sur un mélange, l'aimant retire le fer et laisse le cuivre.
- `une_etiquette_se_lit_au_passage` : douze chiffres en barres lus à 0,5 m/s ; sale, l'étiquette est refusée.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Peson à lame | Centre d'usinage | 150 × 40 × 40 | acier 0,2 L | 1,4 kg |
| Cellule et sa lampe | Tour d'horloger | 80 × 50 × 50 | laiton 40 mL, verre 20 mL, cuivre 5 mL | 435 g |
| Volet de tri à électro-aimant | Atelier de montage | 500 × 250 × 300 | acier 2,0 L, cuivre 0,3 L | 18 kg |
| Partageur à étoile | Établi | 450 × 450 × 400 | chêne 21 L | 15 kg |
| Bascule de bande | Atelier de montage | 1 000 × 700 × 300 | acier 6,0 L, cuivre 0,1 L | 48 kg |
| Trieuse de pièces à rampe | Établi | 500 × 200 × 350 | chêne 5,0 L, laiton 0,3 L | 6,0 kg |
| Flotteur de niveau à contact | Établi | 300 × 100 × 100 | laiton 0,2 L, cuivre 10 mL | 1,8 kg |
| Lecteur de barres à miroir tournant | Graveuse de cartes | 150 × 120 × 100 | acier 0,3 L, verre 0,1 L, cuivre 50 mL | 3,1 kg |

<a id="mo25"></a>

### MO25. L'automate

*Gros.* Dépend de : [RN51](../plan-realisme-astral/04-machines.md).

**But.** Faire obéir une machine à un programme que l'on a écrit.

**La loi.** Aucune : le processeur du noyau exécute, et ses broches portent de vraies tensions.

**Ce qu'on fait.** Le noyau a déjà l'ordinateur, l'assembleur et le langage Plume. Il manque le lien avec le monde : des sorties qui
commandent relais et transistors, des entrées qui lisent contacts, tensions et tours d'arbre. On ajoute un boîtier robuste et une façon plus
simple d'écrire : des étapes, « quand ceci, fais cela, puis attends ». Un programme faux peut casser une machine : butées et arrêt d'urgence
sont en vrais fils. Câblage et réglages se rangent avec le schéma ; aujourd'hui, qui rebâtit un engin refait tous ses réglages. Le même
boîtier mène un carrefour, une serre, un bras ou un drone. Avant l'électricité, un tambour à picots fait le même travail
([MO85](10-savoir-et-metiers.md#mo85)).

**D'où vient l'idée.** ComputerCraft, OpenComputers, Create (inverseur à programme), SpaceCraft (bloc programmable, minuterie), RFTools
Control, TIS-3D. Étudié dans : la mécanique de Create ([M13](audit-create-mecanique.md#m13), [M56](audit-create-mecanique.md#m56)) ; la
logistique et les trains de Create ([C1](audit-create-logistique-trains.md#c1), [C2](audit-create-logistique-trains.md#c2),
[C3](audit-create-logistique-trains.md#c3), [C4](audit-create-logistique-trains.md#c4)) ; les mods d'industrie
([N2](audit-industrie.md#n2)) ; SpaceCraft et l'espace ([M30](audit-spacecraft-et-espace.md#m30)) ; les véhicules de la suite Create
([G7](audit-suite-vehicules.md#g7)).

**Fichiers.** `science/src/informatique.rs`, `science/src/informatique/plume.rs`, `science/src/machine.rs`, `server/src/science.rs`,
`client/src/code.rs`, `science/src/exemples/informatique.rs`.

**Fini quand** ces essais passent :

- `un_automate_remplit_une_cuve` : il ouvre, attend le flotteur, ferme, et recommence sans déborder.
- `l_arret_d_urgence_coupe_tout` : même programme planté, le bouton coupe la puissance.
- `un_programme_par_etapes_se_lit` : le même travail écrit en étapes et en Plume donne le même résultat.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Programmateur à tambour de cames | Centre d'usinage | 250 × 150 × 150 | laiton 0,5 L, acier 0,3 L, cuivre 50 mL | 7,1 kg |
| Boîtier d'automate, seize entrées et huit sorties | Graveuse de cartes | 250 × 120 × 150 | acier 0,6 L, verre 0,2 L, cuivre 0,1 L | 6,6 kg |
| Pupitre à boutons et arrêt d'urgence | Établi | 300 × 200 × 250 | acier 0,9 L, laiton 0,1 L, cuivre 50 mL | 8,4 kg |
| Armoire de relais | Atelier de montage | 800 × 300 × 1 200 | acier 4,5 L, cuivre 1,0 L | 44 kg |
| Feux de carrefour | Atelier de montage | 300 × 300 × 3 500 | acier 6,0 L, verre 0,6 L, aluminium 1,0 L | 51 kg |

<a id="mo26"></a>

### MO26. Le bras

*Gros.* Dépend de : [MO09](01-mecanique.md#mo09), [MO06](01-mecanique.md#mo06), [MO25](03-deplacer-trier-commander.md#mo25).

**But.** Une machine prend, pose, visse, soude ou peint à la place d'une main.

**La loi.** Dix kilos tenus à 1,5 m demandent 147 N·m à l'épaule, sans compter le bras. La charge permise baisse quand il se tend.

**Ce qu'on fait.** Un bras est un engin tenu au sol : des articulations, un moteur et un réducteur à chacune, une pince, une ventouse ou un
outil au bout. L'automate calcule les angles qui mènent à un point. On peut aussi lui montrer le geste à la main, et il le refait. Il
n'attrape que ce qu'il touche. Trop chargé, il cale ; lâché, il tombe si son frein manque.

**D'où vient l'idée.** Create (bras, main mécanique), Create: Construction Robots, Control Craft, Absolute Kinematics. Étudié dans : la
mécanique de Create ([M30](audit-create-mecanique.md#m30), [M31](audit-create-mecanique.md#m31), [M47](audit-create-mecanique.md#m47)) ; la
logistique et les trains de Create ([A5](audit-create-logistique-trains.md#a5)) ; l'industrie de la suite Create
([23](audit-suite-industrie.md#23)) ; les mods d'industrie ([N2](audit-industrie.md#n2)) ; SpaceCraft et l'espace
([M3](audit-spacecraft-et-espace.md#m3)) ; les véhicules de la suite Create ([C8](audit-suite-vehicules.md#c8)).

**Fichiers.** `science/src/exemples/bras.rs` (neuf), `science/src/engin.rs`, `science/src/informatique/plume.rs`, `server/src/engins.rs`,
`client/src/code.rs`.

**Fini quand** ces essais passent :

- `un_bras_va_ou_on_lui_montre` : il revient au même point à un centimètre près, cent fois de suite.
- `trop_lourd_il_cale` : au-delà du couple de son moteur, il s'arrête sans rien casser.
- `il_ne_prend_que_ce_qu_il_touche` : l'objet hors de portée reste où il est.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Bras à quatre axes, portée 1,5 m | Atelier de montage | 1 700 × 500 × 1 800 | fonte 20 L, acier 20 L, aluminium 15 L, cuivre 3,0 L | 370 kg |
| Pince à deux doigts | Centre d'usinage | 200 × 150 × 100 | aluminium 0,6 L, acier 0,3 L | 4,0 kg |
| Ventouse à air | Centre d'usinage | 120 × 80 × 80 | aluminium 0,2 L, caoutchouc 50 mL | 586 g |
| Portique à trois axes | Atelier de montage | 3 000 × 2 000 × 1 800 | acier 35 L, aluminium 20 L, cuivre 3,0 L | 355 kg |
| Poignée d'apprentissage | Graveuse de cartes | 220 × 120 × 60 | aluminium 0,2 L, caoutchouc 0,1 L, cuivre 20 mL | 812 g |

<a id="mo27"></a>

### MO27. Caisses, palettes et adresses

*Moyen.* Dépend de : [MO21](03-deplacer-trier-commander.md#mo21), [MO24](03-deplacer-trier-commander.md#mo24).

**But.** Grouper, étiqueter et confier un envoi, qui arrive au bon endroit.

**La loi.** Une palette de 800 × 1 200 mm pèse 25 kg et porte 1 500 kg ([palette Europe](https://en.wikipedia.org/wiki/EUR-pallet)). Un
carton courant ne dépasse pas 30 kg.

**Ce qu'on fait.** Une caisse est un vrai contenant, avec sa liste et son étiquette : carton, bois, fût, sac, palette, conteneur. Rien n'y
entre qui n'y tienne. L'adresse se lit à l'œil ou au lecteur : un lieu, un poste, un habitant. Transpalette, chariot élévateur, crochet,
sangles. Le facteur, le train, le camion et le drone suivent la même adresse. Chaque relais ne sait qu'une chose : à quel voisin passer le
colis. Une commande éclatée arrive en parts numérotées, « 2 sur 5 ». Aucun colis ne saute d'un lieu à l'autre.

**D'où vient l'idée.** Create (colis, grenouille), Create: Mobile Packages, Mighty Mail, Packing Tape, SpaceCraft (conteneurs). Étudié
dans : la mécanique de Create ([M58](audit-create-mecanique.md#m58)) ; la logistique et les trains de Create
([A10](audit-create-logistique-trains.md#a10), [B1](audit-create-logistique-trains.md#b1), [B2](audit-create-logistique-trains.md#b2),
[B3](audit-create-logistique-trains.md#b3), [B9](audit-create-logistique-trains.md#b9), [B10](audit-create-logistique-trains.md#b10),
[D9](audit-create-logistique-trains.md#d9)).

**Fichiers.** `shared/src/rangement.rs`, `server/src/rangement.rs`, `server/src/colis.rs` (neuf), `shared/src/colis.rs` (neuf),
`client/src/postes/coffre.rs`, `shared/src/portage.rs`.

**Fini quand** ces essais passent :

- `une_palette_porte_son_poids` : 1 500 kg passent, deux tonnes la cassent.
- `un_colis_suit_son_adresse` : de l'atelier à la gare par deux bandes et un aiguillage, sans erreur sur cent envois.
- `un_colis_mal_ferme_perd_son_contenu` : au choc, le carton trop chargé s'ouvre.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Carton ondulé de quarante centimètres | Mains nues | 400 × 300 × 300 | papier 0,7 L | 528 g |
| Caisse clouée | Établi | 800 × 600 × 600 | pin 30 L, acier 0,1 L | 16 kg |
| Palette de 1 200 × 800 | Établi | 1 200 × 800 × 144 | pin 46 L, acier 50 mL | 23 kg |
| Fût de deux cents litres | Établi | 600 × 600 × 900 | acier 2,6 L | 20 kg |
| Diable | Forge | 500 × 500 × 1 200 | acier 1,8 L, caoutchouc 1,0 L | 15 kg |
| Transpalette | Atelier de montage | 1 600 × 540 × 1 200 | acier 8,5 L, huile 0,3 L | 67 kg |
| Conteneur de dix pieds | Atelier de montage | 2 991 × 2 438 × 2 591 | acier 140 L, chêne 190 L | 1,2 t |
| Sangle à cliquet de six mètres, roulée | Métier à tisser | 250 × 250 × 60 | coton 0,6 L, acier 0,1 L | 1,1 kg |

<a id="mo28"></a>

### MO28. Le stock et la commande

*Moyen.* Dépend de : [MO27](03-deplacer-trier-commander.md#mo27), [MO25](03-deplacer-trier-commander.md#mo25),
[RC38](../plan-realisme-astral/05-parole-et-societe.md).

**But.** Savoir ce qu'il reste, et lancer une fabrication avant de manquer.

**La loi.** On commande quand il reste l'usage du délai plus la réserve : cinquante pièces par jour et sept jours de route font 350, et la
réserve en plus. Seule l'information voyage par les fils ; la matière voyage en camion, en train ou sur une bande.

**Ce qu'on fait.** Un registre dit ce qui entre et sort, parce qu'une balance, un lecteur ou un employé l'a noté. Il peut se tromper :
l'inventaire le corrige. C'est d'abord un cahier et une carte de bois par bac, comme le kanban de Toyota, puis un ordinateur relié. Le
manifeste est une feuille : il part avec le train et dit ce qu'il porte. Un seuil lance un bon de commande vers l'atelier, l'entrepôt ou la
gare. Rayonnages, allées, chariot à mât. Les armoires qui changent mille objets en données n'existent pas. Dans un grand entrepôt, un mât
qui roule entre deux rayonnages, puis un chariot qui suit une ligne au sol, rangent les palettes.

**D'où vient l'idée.** Create (stock, guichet, jauge d'usine), Create: Factory Logistics, Refined Storage, Applied Energistics. Étudié
dans : la logistique et les trains de Create ([A7](audit-create-logistique-trains.md#a7), [B4](audit-create-logistique-trains.md#b4),
[B5](audit-create-logistique-trains.md#b5), [B6](audit-create-logistique-trains.md#b6), [B7](audit-create-logistique-trains.md#b7),
[E1](audit-create-logistique-trains.md#e1)) ; les mods d'industrie ([N1](audit-industrie.md#n1)).

**Fichiers.** `server/src/stocks.rs` (neuf), `shared/src/rangement.rs`, `server/src/rangement.rs`, `client/src/postes/coffre.rs`,
`science/src/exemples/informatique.rs`.

**Fini quand** ces essais passent :

- `le_registre_se_trompe_si_l_on_vole` : un objet pris sans passer la balance manque à l'inventaire, pas au registre.
- `sous_le_seuil_on_commande` : un seul bon part, et le suivant attend que le premier soit servi.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Fichier à tiroirs | Établi | 500 × 600 × 1 300 | chêne 50 L, laiton 0,2 L | 37 kg |
| Trois bacs et leurs cartes | Établi | 1 200 × 400 × 300 | pin 16 L | 8,0 kg |
| Comptoir de réception à bascule | Atelier de montage | 1 500 × 700 × 1 000 | chêne 70 L, fonte 6,0 L, laiton 0,3 L | 95 kg |
| Rayonnage à palettes | Atelier de montage | 2 800 × 1 100 × 4 000 | acier 40 L | 315 kg |
| Chariot à mât | Atelier de montage | 2 000 × 1 200 × 2 500 | acier 200 L, plomb 50 L, cuivre 10 L | 2,2 t |

<a id="mo29"></a>

### MO29. La chaîne de montage

*Gros.* Dépend de : [MO21](03-deplacer-trier-commander.md#mo21), [MO26](03-deplacer-trier-commander.md#mo26),
[MO24](03-deplacer-trier-commander.md#mo24).

**But.** Partager un schéma entre plusieurs postes, et sortir cent pièces au lieu d'une.

**La loi.** La cadence est celle du poste le plus lent.

**Ce qu'on fait.** Une machine de l'atelier refait déjà en série ce que l'on a monté une fois de ses mains. Ici, on répartit les étapes d'un
schéma entre des postes. Chacun a ses outils, ses pièces en caisses, son bras ou son ouvrier, et passe l'ouvrage au suivant sur la bande. Un
poste sans pièces arrête la chaîne. Le contrôle pèse et mesure, et sort les ratés. Ce lot remplace toutes les « fabriques automatiques » à
grille de recettes.

**D'où vient l'idée.** Create (fabrique à cases, assemblage en séquence), Precise Manufacturing, Compact Machines, tous les
« auto-crafters ». Étudié dans : la mécanique de Create ([M32](audit-create-mecanique.md#m32), [M33](audit-create-mecanique.md#m33),
[M34](audit-create-mecanique.md#m34)) ; la cuisine et le vivant ([L](audit-vivant.md#l)).

**Fichiers.** `server/src/chaines.rs` (neuf), `server/src/ateliers.rs`, `shared/src/ateliers.rs`, `server/src/bandes.rs` (neuf, avec
[MO21](03-deplacer-trier-commander.md#mo21)), `client/src/atelier.rs`.

**Fini quand** ces essais passent :

- `la_chaine_va_au_pas_du_plus_lent` : trois postes de 20, 30 et 60 secondes sortent une pièce par minute.
- `sans_vis_la_chaine_s_arrete` : et elle repart quand la caisse est pleine, sans rien avoir perdu.
- `jamais_sans_premiere_main` : un schéma que personne n'a monté à la main est refusé.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Gabarit de perçage | Centre d'usinage | 300 × 200 × 80 | acier 3,0 L | 24 kg |
| Calibre entre, n'entre pas | Centre d'usinage | 150 × 60 × 15 | acier 90 mL | 706 g |
| Poste de montage à gabarit | Atelier de montage | 1 500 × 800 × 1 800 | acier 20 L, chêne 50 L | 190 kg |
| Plateau tournant à six postes | Fonderie | 1 200 × 1 200 × 900 | fonte 60 L, acier 15 L | 550 kg |
| Visseuse à air | Centre d'usinage | 220 × 70 × 180 | aluminium 0,5 L, acier 0,3 L | 3,7 kg |

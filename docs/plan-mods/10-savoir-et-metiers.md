# Étape 10. Savoir et métiers

> **But.** Mesurer, écrire, montrer, jouer et vendre. **Fini quand** un journal s'imprime, un film se projette, et un commerce tient ses
> comptes.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO81](#mo81) Écrans, tableaux et enseignes | moyen | Afficher un horaire, un niveau ou un menu, de loin. | [MO25](03-deplacer-trier-commander.md#mo25), [MO07](01-mecanique.md#mo07) |
| [MO82](#mo82) Photo, cinéma et disques | moyen | Garder une image et un son, et les montrer à d'autres. | [RP52](../plan-realisme-astral/08-savoir-et-progression.md), [MO07](01-mecanique.md#mo07) |
| [MO83](#mo83) Papier et imprimerie | moyen | Cent affiches au lieu d'une, et des cartons pour expédier. | [MO18](02-travailler-la-matiere.md#mo18), [MO14](02-travailler-la-matiere.md#mo14), [RC27](../plan-realisme-astral/05-parole-et-societe.md) |
| [MO84](#mo84) Horloges et instruments de mesure | moyen | Savoir l'heure, le poids, la hauteur et la dose. | [MO08](01-mecanique.md#mo08), [RP44](../plan-realisme-astral/08-savoir-et-progression.md), [RP51](../plan-realisme-astral/08-savoir-et-progression.md) |
| [MO85](#mo85) Machines à calculer et à cartes | moyen | Compter, trier et commander sans une puce. | [MO03](01-mecanique.md#mo03), [MO08](01-mecanique.md#mo08), [MO25](03-deplacer-trier-commander.md#mo25) |
| [MO86](#mo86) Instruments de musique | moyen | Construire son instrument, et jouer juste. | [RN41](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08) |
| [MO87](#mo87) Cartes et arpentage | moyen | Dessiner son pays, et retrouver un lieu sans magie. | [RP44](../plan-realisme-astral/08-savoir-et-progression.md), [RP52](../plan-realisme-astral/08-savoir-et-progression.md) |
| [MO88](#mo88) Marché, monnaie et entreprises | moyen | Vivre de ce qu'on fait, et employer des gens. | [RC40](../plan-realisme-astral/05-parole-et-societe.md), [MO27](03-deplacer-trier-commander.md#mo27), [MO28](03-deplacer-trier-commander.md#mo28) |

<a id="mo81"></a>

### MO81. Écrans, tableaux et enseignes

*Moyen.* Dépend de : [MO25](03-deplacer-trier-commander.md#mo25), [MO07](01-mecanique.md#mo07).

**But.** Afficher un horaire, un niveau ou un menu, de loin.

**La loi.** Un tube au néon s'allume vers 170 V. Une palette met un dixième de seconde à tourner. Vingt-quatre images par seconde semblent
continues.

**Ce qu'on fait.** Panneau à palettes mû par un moteur pas à pas, tubes à chiffres, matrice de lampes ou de diodes, tube cathodique,
enseigne au néon, cadran à aiguille. La donnée arrive par un fil, depuis un capteur ou un automate : pas de « lien » qui lit à travers les
murs. L'écran du joueur devient celui de l'ordinateur du noyau.

**D'où vient l'idée.** Create (afficheurs, tubes), Create: Extra Gauges, Railways Navigator, CC: Tweaked (écrans), SpaceCraft (écrans), RS
Gauges. Étudié dans : la logistique et les trains de Create ([C5](audit-create-logistique-trains.md#c5),
[D13](audit-create-logistique-trains.md#d13)).

**Fichiers.** `science/src/machine.rs`, `science/src/informatique.rs`, `client/src/ecrans.rs`, `shared/src/kanban.rs`,
`science/src/exemples/electronique.rs`.

**Fini quand** ces essais passent :

- `le_tableau_affiche_l_horaire` : lettre après lettre, avec son bruit.
- `un_neon_s_allume_a_sa_tension` : et pas en dessous.
- `une_matrice_montre_une_image` : ligne par ligne, assez vite pour l'œil.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Module à palettes | Centre d'usinage | 120 × 80 × 140 | aluminium 80 mL, acier 80 mL, cuivre 20 mL | 1,0 kg |
| Tube à chiffres | Tour d'horloger | 50 × 22 × 22 | verre 6 mL, nickel 0,4 mL | 19 g |
| Enseigne au néon d'un mètre | Taille de pierre | 1 000 × 100 × 300 | verre 0,2 L, acier 0,6 L, cuivre 0,1 L | 6,1 kg |
| Panneau de soixante-quatre diodes | Graveuse de cartes | 80 × 80 × 12 | verre 20 mL, cuivre 3 mL | 77 g |
| Tube à image de trente centimètres | Taille de pierre | 350 × 310 × 260 | verre 2,8 L, cuivre 0,2 L | 8,8 kg |
| Cadran à aiguille | Tour d'horloger | 80 × 80 × 40 | laiton 30 mL, cuivre 8 mL, alnico 6 mL | 370 g |

<a id="mo82"></a>

### MO82. Photo, cinéma et disques

*Moyen.* Dépend de : [RP52](../plan-realisme-astral/08-savoir-et-progression.md), [MO07](01-mecanique.md#mo07).

**But.** Garder une image et un son, et les montrer à d'autres.

**La loi.** Un film de 35 mm avance de 24 images par seconde : 27 m par minute. Un sillon de disque tourne à 78, 45 ou 33 tours.

**Ce qu'on fait.** L'appareil (`shashin`) et le phonographe (`chikuonki`) existent. On ajoute le verre taillé
([RP52](../plan-realisme-astral/08-savoir-et-progression.md)), la pellicule au sel d'argent, le révélateur, le tirage, la couleur, puis la
caméra à griffe, le projecteur, la bande magnétique, la caméra de surveillance reliée par câble. Une photo ratée est floue, sombre ou
voilée, pour une vraie raison. Avant le film vient le zootrope : douze dessins dans un tambour à fentes.

**D'où vient l'idée.** Exposure, Camera Mod, Camerapture, Etched, Audio Player, Net Music, Joy of Painting.

**Fichiers.** `client/src/shashin.rs`, `server/src/chikuonki.rs`, `shared/src/chikuonki.rs`, `science/src/substances.rs`,
`client/src/scene.rs`.

**Fini quand** ces essais passent :

- `une_photo_mal_exposee_est_sombre` : selon l'ouverture, le temps et la lumière.
- `la_griffe_arrete_chaque_image` : sinon le film file et l'écran est flou.
- `la_bande_garde_la_voix` : et s'efface près d'un aimant.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Caméra à griffe, 35 mm | Centre d'usinage | 300 × 160 × 260 | aluminium 1,2 L, laiton 0,4 L, verre 0,1 L | 6,9 kg |
| Projecteur de cinéma | Atelier de montage | 900 × 500 × 1 600 | acier 8,0 L, fonte 4,0 L, verre 0,3 L, cuivre 0,6 L | 98 kg |
| Agrandisseur | Centre d'usinage | 500 × 450 × 900 | acier 1,2 L, aluminium 0,8 L, verre 60 mL | 12 kg |
| Cuve et bacs de tirage | Moule de sable | 600 × 450 × 150 | porcelaine 4,0 L | 9,6 kg |
| Magnétophone à bande | Graveuse de cartes | 400 × 350 × 160 | aluminium 2,0 L, acier 0,6 L, cuivre 0,3 L | 13 kg |

<a id="mo83"></a>

### MO83. Papier et imprimerie

*Moyen.* Dépend de : [MO18](02-travailler-la-matiere.md#mo18), [MO14](02-travailler-la-matiere.md#mo14),
[RC27](../plan-realisme-astral/05-parole-et-societe.md).

**But.** Cent affiches au lieu d'une, et des cartons pour expédier.

**La loi.** Il faut 2 à 2,5 tonnes de bois sec pour une tonne de pâte chimique
([procédé kraft](https://en.wikipedia.org/wiki/Kraft_process)), et le plomb d'imprimerie fond vers 250 °C.

**Ce qu'on fait.** Chiffon, bois, paille deviennent pâte, puis feuille, à la cuve ou à la machine continue. Le carton est du papier ondulé
collé. Caractères fondus, composition, encre, presse à vis, cylindre, offset. L'imprimeur compose la page lettre à lettre ou par l'automate.
Livres, journaux, billets, étiquettes de [MO27](03-deplacer-trier-commander.md#mo27). La machine à écrire précède l'imprimante.

**D'où vient l'idée.** Create (carton), Create: Enchantment Industry (imprimante), BiblioCraft, Scholar, Immersive Paintings. Étudié dans :
les mods d'industrie ([E4](audit-industrie.md#e4)).

**Fichiers.** `science/src/separation.rs` (neuf, avec [MO13](02-travailler-la-matiere.md#mo13)), `server/src/kiroku.rs`,
`shared/src/kiroku.rs`, `client/src/livre.rs`, `shared/examples/fabrique/auteurs.rs`.

**Fini quand** ces essais passent :

- `la_pate_rend_sa_feuille` : au gramme de fibre près, et l'eau repart.
- `la_presse_repete_la_page` : cent exemplaires, et l'encre baisse.
- `le_carton_ondule_porte` : dix fois plus qu'à plat, à masse égale.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Forme à papier | Établi | 500 × 400 × 40 | chêne 1,2 L, laiton 50 mL | 1,3 kg |
| Pile à broyer la pâte | Atelier de montage | 2 500 × 1 200 × 1 000 | chêne 250 L, fonte 50 L | 535 kg |
| Casse de caractères | Établi | 800 × 400 × 60 | pin 4,0 L, plomb 1,1 L, antimoine 0,2 L | 16 kg |
| Presse à vis d'imprimeur | Atelier de montage | 1 300 × 900 × 2 000 | chêne 300 L, fonte 30 L, acier 6,0 L | 475 kg |
| Presse à cylindre | Fonderie | 2 000 × 1 200 × 1 400 | fonte 150 L, acier 30 L | 1,3 t |
| Machine à papier continue | Atelier de montage | 8 000 × 1 800 × 2 200 | fonte 500 L, acier 200 L, laine 50 L | 5,2 t |
| Onduleuse à carton | Fonderie | 1 800 × 1 400 × 1 300 | fonte 100 L, acier 30 L | 955 kg |

<a id="mo84"></a>

### MO84. Horloges et instruments de mesure

*Moyen.* Dépend de : [MO08](01-mecanique.md#mo08), [RP44](../plan-realisme-astral/08-savoir-et-progression.md),
[RP51](../plan-realisme-astral/08-savoir-et-progression.md).

**But.** Savoir l'heure, le poids, la hauteur et la dose.

**La loi.** Un quartz de montre bat 32 768 fois par seconde et dérive d'une demi-seconde par jour. Une horloge à balancier en perd dix.

**Ce qu'on fait.** Horloge à poids, coucou, montre (les montres suisses marchent enfin), réveil, horloge de gare réglée par fil, quartz.
Balance de précision, pied à coulisse, manomètre, pyromètre, compteur d'eau, de gaz et de courant, compteur de radiations. Chacun a sa
précision, se dérègle et s'étalonne. Le joueur ne lit plus de nombre que rien ne mesure.

**D'où vient l'idée.** Create (horloge, coucou), Measurements, CalcMod, Create: Extra Gauges, RS Gauges, Supplementaries. Étudié dans : la
mécanique de Create ([M43](audit-create-mecanique.md#m43)) ; les transports et le monde ([H4](audit-transports-monde.md#h4)).

**Fichiers.** `science/src/exemples/horlogerie.rs` (neuf, avec [MO08](01-mecanique.md#mo08)), `server/src/horlogerie.rs`,
`science/src/electronique/circuit.rs`, `server/src/science.rs`, `client/src/postes/dire.rs`.

**Fini quand** ces essais passent :

- `un_quartz_tient_la_seconde` : mieux qu'un balancier, et dérive avec la chaleur.
- `un_compteur_compte_ce_qui_passe` : à 2 % près, et rien quand rien ne passe.
- `un_instrument_se_deregle` : après un choc, et l'étalon le montre.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Montre de gousset | Tour d'horloger | 50 × 50 × 14 | laiton 8 mL, acier 2 mL, verre 2 mL | 89 g |
| Coucou | Établi | 350 × 220 × 450 | pin 2,6 L, laiton 0,2 L, plomb 60 mL | 3,7 kg |
| Réveil à ressort | Tour d'horloger | 95 × 95 × 60 | laiton 50 mL, acier 20 mL, verre 10 mL | 607 g |
| Balance de précision sous verre | Établi | 450 × 250 × 450 | laiton 0,6 L, verre 2,4 L, chêne 2,0 L | 12 kg |
| Pied à coulisse | Tour d'horloger | 100 × 40 × 5 | acier 9 mL | 71 g |
| Compteur d'eau | Centre d'usinage | 190 × 100 × 110 | bronze 0,2 L, verre 10 mL | 1,6 kg |
| Compteur de courant à disque | Centre d'usinage | 180 × 130 × 220 | acier 0,3 L, aluminium 50 mL, cuivre 60 mL | 3,0 kg |
| Compteur de radiations | Graveuse de cartes | 220 × 110 × 120 | aluminium 0,2 L, cuivre 50 mL, verre 30 mL | 1,1 kg |

<a id="mo85"></a>

### MO85. Machines à calculer et à cartes

*Moyen.* Dépend de : [MO03](01-mecanique.md#mo03), [MO08](01-mecanique.md#mo08), [MO25](03-deplacer-trier-commander.md#mo25).

**But.** Compter, trier et commander sans une puce.

**La loi.** La machine de Pascal, en 1642, passe seule la retenue d'une roue à la suivante
([Pascaline](https://en.wikipedia.org/wiki/Pascaline)). Une carte porte quatre-vingts colonnes de douze trous
([carte perforée](https://en.wikipedia.org/wiki/Punched_card)), et servit au recensement américain de 1890. Un tambour à picots ou un arbre
à cames commande une suite d'actions ([minuterie à cames](https://en.wikipedia.org/wiki/Cam_timer)).

**Ce qu'on fait.** Le noyau fait déjà tourner des roues dentées et des relais : ce lot en fait des machines qui comptent. Règle à calcul,
machine à huit roues, caisse à touches. La perforatrice, la trieuse et la tabulatrice lisent des cartes par des balais qui touchent à
travers le trou : on recense un village, on tient un stock ([MO28](03-deplacer-trier-commander.md#mo28)), sans ordinateur. Le tambour à
picots mène une machine entière sans courant. Deux moteurs et un crayon font une table traçante qui dessine un plan à l'échelle ; la même,
avec une buse chaude ([MO48](06-grande-industrie.md#mo48)), dépose un fil de plastique couche par couche. L'harmonographe, deux pendules et
une plume, dessine pour rien, et c'est beau.

**D'où vient l'idée.** Create: Computer Ages, Create: Cams & Drums, Create: Harmonograph, Create: Programmable Pals, create_plastics, Create
Danger Close.

**Fichiers.** `science/src/machine.rs`, `science/src/electronique/circuit.rs`, `shared/src/ateliers.rs`, `server/src/ateliers.rs`,
`client/src/postes.rs`.

**Fini quand** ces essais passent :

- `la_retenue_passe_partout` : 99 999 999 plus un fait tourner les huit roues, sans demander plus de vingt newtons au doigt.
- `mille_cartes_deux_fois` : donnent deux fois le même compte ; une carte pliée arrête la machine.
- `le_tambour_rejoue_sa_suite` : douze pistes, cent tours, et pas un geste de travers.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Règle à calcul de trente centimètres | Établi | 300 × 40 × 12 | bambou 0,1 L | 84 g |
| Machine à calculer à huit roues | Centre d'usinage | 360 × 130 × 90 | laiton 0,9 L, acier 0,2 L | 9,2 kg |
| Trieuse de cartes à douze cases | Atelier de montage | 1 600 × 500 × 1 200 | fonte 10 L, acier 20 L, laiton 1,0 L | 240 kg |
| Perforatrice de cartes à clavier | Centre d'usinage | 450 × 400 × 250 | fonte 2,0 L, acier 2,0 L | 30 kg |
| Lecteur à quatre-vingts balais | Centre d'usinage | 400 × 350 × 200 | acier 4,0 L, laiton 1,0 L, cuivre 0,3 L | 43 kg |
| Bac de deux mille cartes | Établi | 420 × 210 × 110 | chêne 1,4 L, papier 5,6 L | 5,5 kg |
| Tambour à picots de douze pistes | Établi | 500 × 300 × 300 | chêne 16 L, laiton 0,1 L, acier 0,2 L | 14 kg |
| Minuterie à six cames | Centre d'usinage | 250 × 120 × 120 | acier 0,5 L, laiton 0,3 L | 6,5 kg |
| Table traçante de soixante centimètres | Atelier de montage | 900 × 700 × 200 | pin 12 L, acier 2,0 L, cuivre 0,2 L | 23 kg |
| Harmonographe à deux pendules | Établi | 1 000 × 700 × 1 500 | pin 30 L, plomb 1,6 L, acier 0,5 L | 37 kg |

<a id="mo86"></a>

### MO86. Instruments de musique

*Moyen.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08).

**But.** Construire son instrument, et jouer juste.

**La loi.** Une corde sonne à √(T/μ) ÷ 2L ; un tuyau ouvert de 39 cm donne le la à 440 Hz, un tuyau fermé de 19,5 cm aussi.

**Ce qu'on fait.** La note vient de la forme : corde tendue, tuyau, lame, peau, cloche. Le bois et le métal changent le timbre. On accorde,
on désaccorde, il fait froid et tout baisse. Orgue et sifflet à vapeur, piano, guitare, boîte à musique à cylindre piqué, synthétiseur du
noyau. On joue à la main, à plusieurs, ou l'automate joue. Une bande de carton percée mène l'orgue de foire.

**D'où vient l'idée.** Immersive Melodies, Genshin Instruments, Create: Sound of Steam, Create: Harmonics, XercaMusic. Étudié dans : la
mécanique de Create ([M21](audit-create-mecanique.md#m21)).

**Fichiers.** `science/src/acoustique.rs` (neuf), `client/src/audio.rs`, `server/src/bonsho.rs`, `shared/src/bruit.rs`,
`client/src/kyoku.rs`.

**Fini quand** ces essais passent :

- `un_tuyau_donne_sa_note` : 39 cm : 440 Hz à 2 % près, et plus haut s'il fait chaud.
- `une_corde_monte_d_une_octave` : quatre fois plus tendue, ou deux fois plus courte.
- `une_boite_a_musique_joue_son_cylindre` : à la vitesse de son ressort.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Flûte en roseau et en bois | Établi | 450 × 30 × 30 | bambou 0,1 L | 70 g |
| Tuyau d'orgue de trente-neuf centimètres | Établi | 480 × 45 × 45 | étain 60 mL | 437 g |
| Guitare | Établi | 1 000 × 370 × 110 | pin 1,4 L, chêne 1,3 L, acier 10 mL | 1,7 kg |
| Boîte à musique à cylindre | Tour d'horloger | 100 × 70 × 50 | laiton 30 mL, acier 10 mL, chêne 50 mL | 368 g |
| Piano droit | Atelier de montage | 1 500 × 620 × 1 250 | chêne 120 L, fonte 13 L, acier 1,5 L, laine 6,0 L | 190 kg |
| Sifflet à vapeur | Centre d'usinage | 300 × 80 × 80 | laiton 0,2 L | 1,7 kg |

<a id="mo87"></a>

### MO87. Cartes et arpentage

*Moyen.* Dépend de : [RP44](../plan-realisme-astral/08-savoir-et-progression.md),
[RP52](../plan-realisme-astral/08-savoir-et-progression.md).

**But.** Dessiner son pays, et retrouver un lieu sans magie.

**La loi.** Deux angles et une longueur donnent le troisième point. Une erreur d'une minute d'angle fait 29 cm à un kilomètre.

**Ce qu'on fait.** Chaîne d'arpenteur, niveau, équerre, théodolite, boussole qui dévie, sextant et chronomètre pour la longitude. La carte
se remplit de ce qu'on a vu et mesuré ; on la copie, on la vend, elle vieillit. Jalons, bornes, cadastre. La mini-carte automatique reste un
réglage. Le repérage par satellite attend [MO70](08-espace.md#mo70). Le ciel du jeu a déjà ses vraies étoiles ; les pluies d'étoiles
filantes y reviennent à leurs vraies dates, comme les Perséides vers le 13 août ([Perséides](https://en.wikipedia.org/wiki/Perseids)). Un
éclair de lumière dont on chronomètre le retour mesure une falaise sans y monter : 6,7 milliardièmes de seconde par mètre.

**D'où vient l'idée.** Map Atlases, Antique Atlas, Spyglass Astronomy, Surveyor, Create: Track Map, Measurements. Étudié dans : les
transports et le monde ([E3](audit-transports-monde.md#e3), [P2](audit-transports-monde.md#p2)).

**Fichiers.** `client/src/carte.rs`, `client/src/minimap.rs`, `server/src/repere.rs`, `shared/src/planete/globe.rs`, `shared/src/repere.rs`.

**Fini quand** ces essais passent :

- `un_triangle_ferme_a_180_degres` : l'écart dit la qualité de la mesure.
- `le_sextant_donne_la_latitude` : à un quart de degré près, par ciel clair.
- `la_carte_ne_montre_que_le_vu` : et l'on peut y écrire.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Chaîne d'arpenteur de dix mètres | Forge | 300 × 200 × 80 | acier 0,1 L | 1,1 kg |
| Équerre et jalons | Établi | 2 000 × 60 × 60 | pin 4,0 L, acier 0,1 L | 2,8 kg |
| Niveau à lunette et trépied | Centre d'usinage | 900 × 900 × 1 600 | laiton 0,4 L, verre 30 mL, chêne 4,0 L | 6,3 kg |
| Théodolite et trépied | Centre d'usinage | 900 × 900 × 1 600 | laiton 0,6 L, verre 40 mL, chêne 4,0 L | 8,0 kg |
| Sextant | Tour d'horloger | 100 × 95 × 90 | laiton 80 mL, verre 10 mL | 705 g |
| Borne gravée | Taille de pierre | 200 × 200 × 700 | granite 25 L | 67 kg |

<a id="mo88"></a>

### MO88. Marché, monnaie et entreprises

*Moyen.* Dépend de : [RC40](../plan-realisme-astral/05-parole-et-societe.md), [MO27](03-deplacer-trier-commander.md#mo27),
[MO28](03-deplacer-trier-commander.md#mo28).

**But.** Vivre de ce qu'on fait, et employer des gens.

**La loi.** Aucune : des écritures qui s'équilibrent. Ce que l'un paie, l'autre le reçoit.

**Ce qu'on fait.** Étal, prix, caisse, facture, livre de comptes, contrat, salaire, commande passée à une usine et livrée par le train. La
monnaie se frappe ou s'imprime, et se contrefait mal. Banque, prêt, société à plusieurs joueurs. Les prix des habitants suivent la récolte
et le stock (`societe`). Aucune boutique ne crée un objet, aucun argent réel n'entre en jeu. Une bouteille se rend contre sa consigne.

**D'où vient l'idée.** Create: Numismatics, Create (boutique), Lightman's Currency, Create: Trading Floor, Stock Market, Numismatic
Overhaul. Étudié dans : la logistique et les trains de Create ([B8](audit-create-logistique-trains.md#b8)).

**Fichiers.** `server/src/gens.rs`, `shared/src/trade.rs`, `server/src/jeton.rs`, `science/src/vivant/societe.rs`,
`client/src/postes/comptoir.rs`, `server/src/commune.rs`.

**Fini quand** ces essais passent :

- `les_comptes_tombent_juste` : après mille échanges, la somme des monnaies n'a pas bougé.
- `le_prix_suit_la_recolte` : une mauvaise année fait monter le pain.
- `une_commande_livree_est_payee` : et une commande perdue ne l'est pas.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Étal couvert | Établi | 2 500 × 1 500 × 2 400 | pin 60 L, coton 3,0 L | 32 kg |
| Balance romaine | Forge | 700 × 150 × 400 | acier 0,6 L | 4,7 kg |
| Caisse enregistreuse | Centre d'usinage | 450 × 400 × 450 | acier 2,5 L, laiton 0,5 L, chêne 4,0 L | 27 kg |
| Balancier à frapper monnaie | Fonderie | 1 600 × 800 × 1 900 | fonte 80 L, acier 20 L | 735 kg |
| Coffre-fort de cent litres | Atelier de montage | 700 × 650 × 900 | acier 50 L, béton 80 L | 575 kg |
| Distributeur à pièces | Atelier de montage | 800 × 600 × 1 700 | acier 8,0 L, verre 4,0 L, cuivre 0,5 L | 77 kg |

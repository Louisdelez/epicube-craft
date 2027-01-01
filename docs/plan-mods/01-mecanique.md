# Étape 1. La mécanique

> **But.** Transmettre un effort, le régler, l'arrêter, et voir marcher ce qu'on bâtit. **Fini quand** une manivelle lève une tonne à
> travers une vis sans fin, un embrayage et un différentiel que le joueur a taillés.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO01](#mo01) Le banc d'essai et la notice animée | moyen | Voir marcher ce qu'on bâtit avant de le poser, et comprendre un schéma en le regardant tourner. | — |
| [MO02](#mo02) La fiche mesurée | gros | Une usine de cent machines tient dans le calcul de dix, et produit encore quand on s'éloigne. | [RT33](../plan-realisme-astral/02-socle.md), [RT35](../plan-realisme-astral/02-socle.md) |
| [MO03](#mo03) Des dents sous tous les angles | gros | Un seul calcul pour toutes les roues : droites, en biais, coniques, vis sans fin, crémaillère. | [RN41](../plan-realisme-astral/04-machines.md) |
| [MO04](#mo04) Arbres longs, paliers et cardans | moyen | Mener l'effort loin, à travers un mur ou dans un coude. | [RN41](../plan-realisme-astral/04-machines.md), [RN43](../plan-realisme-astral/04-machines.md) |
| [MO05](#mo05) Embrayages, freins et cliquets | moyen | Démarrer en douceur, s'arrêter, tenir une charge, et casser la pièce la moins chère. | [RN41](../plan-realisme-astral/04-machines.md) |
| [MO06](#mo06) Différentiel, planétaire et boîte de vitesses | gros | Partager un effort entre deux roues, réduire beaucoup dans peu de place, changer de rapport. | [MO03](01-mecanique.md#mo03), [MO05](01-mecanique.md#mo05) |
| [MO07](#mo07) Bielle, manivelle et came | gros | Changer un tour en aller-retour, et un aller-retour en tour. | [RN43](../plan-realisme-astral/04-machines.md) |
| [MO08](#mo08) Ce qui se règle tout seul | moyen | Une machine garde sa vitesse, et une horloge garde l'heure, sans personne. | [MO07](01-mecanique.md#mo07), [MO05](01-mecanique.md#mo05) |
| [MO09](#mo09) Un engin tenu au monde | gros | Une grue, un moulin qui cherche le vent, un pont-levis : une construction entière tourne sans quitter le sol. | [RN44](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05) |
| [MO10](#mo10) Graisser, user, réparer | moyen | Une machine bien tenue dure. Une machine oubliée prévient, puis casse. | [RN41](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05) |

<a id="mo01"></a>

### MO01. Le banc d'essai et la notice animée

*Moyen.* Dépend de : rien.

**But.** Voir marcher ce qu'on bâtit avant de le poser, et comprendre un schéma en le regardant tourner.

**La loi.** Aucune : le banc est le noyau lui-même, sans le monde autour.

**Ce qu'on fait.** Un bouton « Essayer » dans l'atelier. On branche sur l'ouvrage une manivelle, un moteur, de l'eau, une tension ou un
poids, et on lit tours, couple, débit, courant et chaleur. La notice d'un schéma est un enregistrement de ce banc : quelques gestes, un
texte court qui montre une pièce, une coupe qui laisse voir dedans, des flèches pour les forces, le centre du poids et celui de la poussée.
L'auteur la fait en jouant, sans programmer, et elle ne peut pas mentir : si la roue tourne mal, c'est qu'elle est mal faite. Le schéma dit
aussi ce qu'il reste à aller chercher, montre d'abord ce qui porte, et répète un motif autant de fois qu'on veut. La notice s'ouvre en
gardant une touche appuyée sur l'objet.

**D'où vient l'idée.** Create (Ponder), guides animés de sa suite, spaceguide (SpaceCraft). Étudié dans : la mécanique de Create
([M1](audit-create-mecanique.md#m1)) ; la logistique et les trains de Create ([E1](audit-create-logistique-trains.md#e1),
[E3](audit-create-logistique-trains.md#e3)) ; les véhicules de la suite Create ([C13](audit-suite-vehicules.md#c13),
[G6](audit-suite-vehicules.md#g6), [I4](audit-suite-vehicules.md#i4)).

**Fichiers.** `client/src/atelier.rs`, `client/src/bureau.rs`, `client/src/banc.rs` (neuf), `science/src/ouvrage.rs`,
`science/src/machine.rs`, `annuaire/src/schemas.rs`.

**Fini quand** ces essais passent :

- `le_banc_dit_vrai` : la même machine, sur le banc puis dans le monde, donne la même vitesse et le même courant à 1 % près.
- `la_notice_se_rejoue` : une notice écrite, publiée puis relue montre les mêmes gestes dans le même ordre.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Table d'essai à rainures | Atelier de montage | 2 000 × 800 × 900 | fonte 48 L, acier 5,3 L | 385 kg |
| Manivelle de banc | Forge | 350 × 150 × 120 | acier 0,4 L, chêne 0,2 L | 3,3 kg |
| Poids étalon de vingt kilos | Moule de sable | 240 × 240 × 62 | fonte 2,8 L | 20 kg |
| Cuve jaugée de cent litres | Établi | 500 × 500 × 420 | acier 2,0 L | 16 kg |

<a id="mo02"></a>

### MO02. La fiche mesurée

*Gros.* Dépend de : [RT33](../plan-realisme-astral/02-socle.md), [RT35](../plan-realisme-astral/02-socle.md).

**But.** Une usine de cent machines tient dans le calcul de dix, et produit encore quand on s'éloigne.

**La loi.** Aucune loi neuve : une mesure du noyau, gardée puis relue.

**Ce qu'on fait.** Le noyau mesure une fois chaque ouvrage : couple selon la vitesse, courant, débit, chaleur. Il range cette fiche sous la
clé du dessin. Une machine bien établie, dont rien ne change, suit sa fiche au lieu d'être recalculée pièce par pièce. Dès qu'une charge,
une tension ou une pièce change, le vrai calcul reprend. Loin des joueurs, la fiche dit ce qui a été consommé et produit, et tout s'arrête
quand la matière, l'eau ou le combustible manque.

**D'où vient l'idée.** Create (chargement de zones), Create: Power Loader, toutes les usines. Étudié dans : la mécanique de Create
([M1](audit-create-mecanique.md#m1)) ; les véhicules de la suite Create ([A1](audit-suite-vehicules.md#a1),
[H1](audit-suite-vehicules.md#h1)).

**Fichiers.** `science/src/fiche.rs` (neuf), `science/src/machine.rs`, `science/src/ouvrage.rs`, `server/src/science.rs`,
`server/src/engins.rs`.

**Fini quand** ces essais passent :

- `la_fiche_suit_le_noyau` : sur dix machines d'exemple, moins de 2 % d'écart avec le calcul complet pendant dix minutes.
- `cent_moulins_dans_le_budget` : cent moulins identiques tiennent dans les vingt millisecondes d'un pas du serveur.
- `loin_rien_ne_se_cree` : après une heure sans joueur, la matière et l'énergie se retrouvent au millième près.

<a id="mo03"></a>

### MO03. Des dents sous tous les angles

*Gros.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md).

**But.** Un seul calcul pour toutes les roues : droites, en biais, coniques, vis sans fin, crémaillère.

**La loi.** Les deux dents vont à la même vitesse dans le sens où elles se poussent : (v₁ − v₂)·n = 0. Le rapport est celui des nombres de
dents, et un étage graissé perd 1 à 2 %. La dent casse quand F ÷ (largeur × module × Y) dépasse ce que tient sa matière, avec Y ≈ 0,32 pour
20 dents ([formule de Lewis](https://gearpy.readthedocs.io/en/latest/mechanical_objects/SpurGear/lewis_factor.html)). Une vis rend tan λ ÷
tan(λ + φ) : 42 % à 5° et μ = 0,12, et alors elle ne redescend pas seule
([calcul](https://www.firgelliauto.com/blogs/engineering-calculators/worm-gear-reduction-self-locking-calculator)).

**Ce qu'on fait.** Le noyau lit sur un bord le pas et l'inclinaison des dents, sur un cylindre, un cône, un filet ou une barre. Deux
dentures de même pas, à 15 % près, s'engrènent quel que soit l'angle de leurs axes ; deux pas différents se rongent, et l'atelier prévient.
Aujourd'hui, `dents` ne compte que six creux et n'accepte que des axes parallèles.

**D'où vient l'idée.** Create (roues, renvoi d'angle, portique), Create: Connected, Extended Cogwheels, Gears and Tavern, Transmission.
Étudié dans : la mécanique de Create ([M2](audit-create-mecanique.md#m2), [M4](audit-create-mecanique.md#m4),
[M5](audit-create-mecanique.md#m5), [M44](audit-create-mecanique.md#m44), [M47](audit-create-mecanique.md#m47)) ; l'industrie de la suite
Create ([19](audit-suite-industrie.md#19), [20](audit-suite-industrie.md#20)) ; les transports et le monde
([A10](audit-transports-monde.md#a10)).

**Fichiers.** `science/src/engrenages.rs` (neuf), `science/src/machine.rs`, `science/src/engin.rs`, `science/src/exemples/engrenages.rs`
(neuf, avec [RN41](../plan-realisme-astral/04-machines.md)), `science/tests/transmissions.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)), `client/src/atelier.rs`.

**Fini quand** ces essais passent :

- `une_vis_sans_fin_retient_sa_charge` : vis à un filet et roue de 40 dents : 40 tours pour un, rendement de 35 à 45 % à sec ; manivelle
  lâchée, la charge ne redescend pas.
- `un_renvoi_d_angle_rend_son_couple` : deux roues coniques de 16 et 32 dents : moitié moins vite, deux fois plus fort, moins le frottement.
- `une_dent_trop_chargee_casse` : une dent de fonte et une d'acier sous la même charge : chacune casse à la force que donne Lewis, à 20 %
  près.
- `une_cremaillere_avance_de_son_pas` : un tour d'un pignon de 12 dents avance la barre de douze pas, sans glisser.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pignon droit de douze dents, pas de 16 mm | Forge | 70 × 70 × 40 | acier 0,1 L | 789 g |
| Roue droite de quarante-huit dents | Moule de sable | 250 × 250 × 50 | fonte 1,1 L | 7,6 kg |
| Renvoi d'angle de 16 et 32 dents | Moule de sable | 340 × 340 × 220 | fonte 4,2 L | 30 kg |
| Réducteur à vis sans fin, quarante pour un | Centre d'usinage | 320 × 220 × 260 | acier 0,6 L, bronze 0,8 L, fonte 3,3 L | 35 kg |
| Crémaillère d'un mètre et son pignon | Forge | 1 000 × 90 × 80 | acier 1,2 L | 9,0 kg |
| Rouet et lanterne de moulin | Établi | 2 000 × 2 000 × 700 | chêne 239 L, acier 1,0 L | 175 kg |
| Roue à chevrons de soixante centimètres | Fonderie | 620 × 620 × 160 | fonte 20 L | 145 kg |

<a id="mo04"></a>

### MO04. Arbres longs, paliers et cardans

*Moyen.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md), [RN43](../plan-realisme-astral/04-machines.md).

**But.** Mener l'effort loin, à travers un mur ou dans un coude.

**La loi.** Un arbre rond se tord jusqu'à rompre quand 16·T ÷ (π·d³) dépasse ce que tient sa matière. Un cardan plié d'un angle β bat deux
fois par tour : à 30°, la sortie va de 0,87 à 1,15 fois l'entrée ([joint de cardan](https://en.wikipedia.org/wiki/Universal_joint)).

**Ce qu'on fait.** Dans une même pièce, un corps rond entouré d'un autre sans le toucher devient un arbre dans son palier. Il traverse alors
un mur, un carter ou un autre arbre creux, ce que le noyau ne sait pas faire aujourd'hui. Deux arbres qui ne sont pas en ligne se lient par
un croisillon ou par un manchon de gomme. Un arbre télescopique à deux cardans relie aussi deux engins qui bougent, comme un tracteur et sa
presse ; deux disques d'aimants le font à travers une paroi étanche.

**D'où vient l'idée.** Create (arbre sous carter), Create: Cardan Shafts, Clockwork, Drive By Wire. Étudié dans : la mécanique de Create
([M2](audit-create-mecanique.md#m2), [M3](audit-create-mecanique.md#m3)) ; l'industrie de la suite Create
([20](audit-suite-industrie.md#20)) ; les mods d'industrie ([K1](audit-industrie.md#k1)) ; les véhicules de la suite Create
([C7](audit-suite-vehicules.md#c7)).

**Fichiers.** `science/src/analyse.rs`, `science/src/machine.rs`, `science/src/ouvrage.rs`, `science/src/exemples/engrenages.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)), `client/src/atelier.rs`.

**Fini quand** ces essais passent :

- `un_arbre_traverse_son_palier` : il tourne, n'est freiné que par le frottement du palier, et le mur porte son poids.
- `un_cardan_bat_deux_fois_par_tour` : à 30°, l'écart mesuré est celui de la formule à 1 % près ; deux cardans bien calés rendent une
  vitesse régulière.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Arbre mince de 50 mm, deux mètres | Forge | 2 000 × 50 × 50 | acier 3,9 L | 31 kg |
| Palier à chapeau | Moule de sable | 220 × 80 × 140 | fonte 1,2 L, bronze 95 mL | 9,5 kg |
| Joint de cardan | Centre d'usinage | 250 × 110 × 110 | acier 1,2 L | 9,4 kg |
| Manchon à étoile de gomme | Centre d'usinage | 130 × 110 × 110 | acier 1,0 L, caoutchouc 0,1 L | 7,6 kg |
| Arbre télescopique à cannelures | Centre d'usinage | 900 × 50 × 50 | acier 1,0 L | 7,7 kg |
| Traversée de mur à deux paliers | Moule de sable | 250 × 250 × 500 | fonte 3,4 L, bronze 0,1 L | 25 kg |
| Ligne d'arbre d'atelier à quatre poulies | Atelier de montage | 4 000 × 500 × 500 | acier 7,9 L, pin 57 L, fonte 3,6 L | 115 kg |

<a id="mo05"></a>

### MO05. Embrayages, freins et cliquets

*Moyen.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md).

**But.** Démarrer en douceur, s'arrêter, tenir une charge, et casser la pièce la moins chère.

**La loi.** Un disque pressé transmet T = n·μ·F·r, pour n faces. Une bande ou une corde enroulée retient e^(μθ) fois l'effort : trois tours
à μ = 0,3 valent 285 ([cabestan](https://mathworld.wolfram.com/CapstanEquation.html)). Tout ce qui glisse devient chaleur.

**Ce qu'on fait.** Deux faces se pressent, et la force vient d'un ressort, d'un levier, d'un électroaimant ou de l'huile. On en tire
l'embrayage à disques, le centrifuge, le frein à sabots ou à bande, le limiteur qui patine, la goupille qui cède avant l'arbre. La plus
simple est une courroie lâche, qu'un galet tend au bout d'un levier. Le cliquet a des dents penchées : elles portent d'un côté et glissent
de l'autre. Chaque joule perdu chauffe les faces, qui perdent leur prise quand elles brûlent.

**D'où vient l'idée.** Create (embrayage, inverseur), Create: Connected (centrifuge, roue libre, frein, goupille), Petrol's Parts. Étudié
dans : la mécanique de Create ([M2](audit-create-mecanique.md#m2), [M6](audit-create-mecanique.md#m6), [M7](audit-create-mecanique.md#m7)) ;
l'industrie de la suite Create ([16](audit-suite-industrie.md#16), [22](audit-suite-industrie.md#22)) ; les transports et le monde
([B2](audit-transports-monde.md#b2)) ; les mods d'industrie ([K1](audit-industrie.md#k1)) ; les véhicules de la suite Create
([D7](audit-suite-vehicules.md#d7)).

**Fichiers.** `science/src/machine.rs`, `science/src/engin.rs`, `science/src/matieres.rs`, `science/src/exemples/engrenages.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)), `science/tests/transmissions.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `un_embrayage_patine_puis_prend` : le couple transmis est celui de la formule à 3 % près ; la chaleur des disques est l'énergie perdue.
- `un_cliquet_ne_passe_que_dans_un_sens` : la roue avance d'un cran, et la charge ne la ramène pas.
- `la_goupille_casse_avant_l_arbre` : sous un blocage, seule la goupille cède.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Embrayage à disque | Centre d'usinage | 250 × 250 × 180 | acier 3,5 L, cuir 0,2 L | 28 kg |
| Embrayage centrifuge | Centre d'usinage | 160 × 160 × 120 | acier 1,2 L, cuir 0,1 L | 9,5 kg |
| Frein à bande et son levier | Forge | 700 × 420 × 420 | fonte 2,7 L, acier 1,0 L, cuir 0,5 L | 27 kg |
| Frein à deux sabots | Forge | 450 × 320 × 320 | fonte 1,8 L, acier 0,9 L, chêne 1,2 L | 21 kg |
| Tendeur de courroie à galet | Établi | 1 000 × 200 × 200 | chêne 3,5 L, acier 0,3 L | 4,8 kg |
| Roue à rochet et cliquet | Forge | 260 × 220 × 60 | acier 0,9 L | 7,0 kg |
| Accouplement à goupille fragile | Centre d'usinage | 160 × 120 × 120 | acier 0,9 L | 7,1 kg |
| Frein qui se ferme sans courant | Centre d'usinage | 250 × 250 × 160 | acier 3,0 L, cuivre 0,5 L | 28 kg |

<a id="mo06"></a>

### MO06. Différentiel, planétaire et boîte de vitesses

*Gros.* Dépend de : [MO03](01-mecanique.md#mo03), [MO05](01-mecanique.md#mo05).

**But.** Partager un effort entre deux roues, réduire beaucoup dans peu de place, changer de rapport.

**La loi.** Dans la cage qui tourne, les roues gardent leur rapport de dents : (ω soleil − ω cage) ÷ (ω couronne − ω cage) = − dents
couronne ÷ dents soleil. Un différentiel laisse ω gauche + ω droite = 2·ω cage.

**Ce qu'on fait.** Il faut un palier porté par une roue qui tourne déjà : le champ `porteur` le fait pour un engin, pas pour une machine
fixe. On l'étend. Le réducteur, le différentiel, la boîte à baladeur et le variateur à courroie en découlent, sans loi de plus.

**D'où vient l'idée.** Create (régleur de vitesse, chaîne réglable), Create: Compact Gearbox, Powertrain, Motorsport. Étudié dans : la
mécanique de Create ([M7](audit-create-mecanique.md#m7), [M8](audit-create-mecanique.md#m8), [M12](audit-create-mecanique.md#m12)) ;
l'industrie de la suite Create ([21](audit-suite-industrie.md#21)) ; les transports et le monde ([B2](audit-transports-monde.md#b2)).

**Fichiers.** `science/src/machine.rs`, `science/src/engin.rs`, `science/src/exemples/engrenages.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)), `science/tests/transmissions.rs` (neuf, avec
[RN41](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `le_differentiel_partage_les_tours` : une roue bloquée, l'autre tourne deux fois plus vite ; les deux libres, elles se partagent le
  couple.
- `un_planetaire_reduit_dans_un_seau` : soleil de 16 dents, couronne de 48 : quatre tours pour un, dans 30 cm.
- `trois_rapports_dans_une_boite` : la même boîte donne trois vitesses, et craque si l'on change sans débrayer.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Différentiel à quatre pignons | Centre d'usinage | 300 × 260 × 260 | acier 1,8 L | 14 kg |
| Réducteur planétaire, quatre pour un | Centre d'usinage | 200 × 200 × 120 | acier 1,8 L, bronze 0,1 L | 15 kg |
| Boîte à trois vitesses et marche arrière | Centre d'usinage | 600 × 320 × 340 | fonte 6,2 L, acier 4,2 L | 78 kg |
| Variateur à deux cônes et courroie | Atelier de montage | 900 × 400 × 450 | fonte 6,0 L, acier 2,0 L, cuir 0,8 L | 60 kg |
| Paire de cônes à gradins | Établi | 600 × 450 × 500 | chêne 74 L | 52 kg |
| Renversement de marche à trois pignons | Centre d'usinage | 350 × 250 × 250 | fonte 3,2 L, acier 1,5 L | 35 kg |

<a id="mo07"></a>

### MO07. Bielle, manivelle et came

*Gros.* Dépend de : [RN43](../plan-realisme-astral/04-machines.md).

**But.** Changer un tour en aller-retour, et un aller-retour en tour.

**La loi.** La barre garde sa longueur : x = r·cos θ + √(L² − r²·sin² θ). La course vaut deux fois la manivelle. Une croix de Malte à quatre
fentes avance un quart de tour et se repose les trois quarts du temps.

**Ce qu'on fait.** Une barre relie deux pivots : une seule égalité de distance, résolue avec les autres liens. Aujourd'hui, le noyau saute
sans rien dire le pivot qui refermerait une boucle (`relier`) : ni parallélogramme, ni suspension, ni patte ne tiennent. C'est le même
travail que la rotule de [MO09](01-mecanique.md#mo09). La machine à vapeur du noyau tourne aujourd'hui par une came ; elle reçoit une vraie
bielle. La came et la croix de Malte passent par le contact d'un doigt sur un profil dessiné. De là viennent presse, scie à cadre, pompe à
balancier, pince à ciseaux et essuie-glace.

**D'où vient l'idée.** Create (presse, inverseur à programme), Diesel Generators (pompe à balancier), Blocks & Bogies (embiellage),
RotaryCraft. Étudié dans : la mécanique de Create ([M13](audit-create-mecanique.md#m13), [M19](audit-create-mecanique.md#m19)) ; les
véhicules de la suite Create ([D5](audit-suite-vehicules.md#d5)).

**Fichiers.** `science/src/machine.rs`, `science/src/engin.rs`, `science/src/exemples/bielles.rs` (neuf), `science/tests/transmissions.rs`
(neuf, avec [RN41](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `une_manivelle_fait_sa_course` : sur un tour, la position suit la formule à 0,5 % près.
- `deux_cylindres_partent_de_partout` : calés à 90°, ils démarrent de toute position ; un cylindre seul reste au point mort.
- `une_croix_de_malte_avance_d_un_quart` : un quart de tour par tour de doigt, et rien entre deux.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Manivelle et bielle, course de 30 cm | Forge | 700 × 350 × 350 | acier 4,2 L, bronze 0,1 L | 34 kg |
| Vilebrequin à deux manetons | Centre d'usinage | 800 × 350 × 350 | acier 6,2 L | 49 kg |
| Excentrique et sa tige | Moule de sable | 900 × 220 × 80 | fonte 1,1 L, acier 0,8 L, bronze 0,1 L | 15 kg |
| Croix de Malte à six arrêts | Centre d'usinage | 320 × 200 × 60 | acier 0,9 L, laiton 0,3 L | 9,6 kg |
| Losange de Watt | Forge | 1 200 × 600 × 80 | acier 1,8 L | 14 kg |
| Arbre à cames à quatre voies | Centre d'usinage | 600 × 90 × 90 | acier 1,9 L | 15 kg |

<a id="mo08"></a>

### MO08. Ce qui se règle tout seul

*Moyen.* Dépend de : [MO07](01-mecanique.md#mo07), [MO05](01-mecanique.md#mo05).

**But.** Une machine garde sa vitesse, et une horloge garde l'heure, sans personne.

**La loi.** Un pendule de 99,4 cm bat deux secondes par aller-retour (T = 2π√(L/g)). Les boules d'un régulateur montent à h = g ÷ ω² : 25 cm
sous l'attache à 60 tours par minute ([régulateur à boules](https://en.wikipedia.org/wiki/Centrifugal_governor)).

**Ce qu'on fait.** Deux masses sur des bras que la rotation écarte ferment la vapeur ou l'eau. Une ancre laisse passer une dent à chaque
battement et rend un peu d'élan au balancier. Le même lot donne le compte-tours, le frein de Prony et le dynamomètre à ressort, qui mesurent
un couple pour de bon.

**D'où vient l'idée.** Create (compte-tours, jauge d'effort, coucou), RotaryCraft, Create: Connected. Étudié dans : la mécanique de Create
([M12](audit-create-mecanique.md#m12), [M14](audit-create-mecanique.md#m14), [M15](audit-create-mecanique.md#m15),
[M19](audit-create-mecanique.md#m19)) ; l'industrie de la suite Create ([17](audit-suite-industrie.md#17)) ; les mods d'industrie
([H5](audit-industrie.md#h5)).

**Fichiers.** `science/src/machine.rs`, `science/src/engin.rs`, `science/src/exemples/horlogerie.rs` (neuf),
`science/tests/transmissions.rs` (neuf, avec [RN41](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `un_regulateur_tient_la_vitesse` : quand la charge double, la vitesse reste à moins de 10 % de sa consigne.
- `une_pendule_bat_la_seconde` : un balancier de 99,4 cm met 2,000 s à un millième près, et son poids descend régulièrement.
- `le_frein_de_prony_mesure_le_moteur` : le couple lu sur la balance est celui du noyau à 2 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Régulateur à boules | Forge | 400 × 400 × 600 | fonte 1,0 L, acier 0,7 L, bronze 0,1 L | 14 kg |
| Pendule à poids, battement d'une seconde | Établi | 400 × 250 × 2 000 | chêne 35 L, laiton 1,2 L, plomb 0,4 L, acier 0,1 L | 40 kg |
| Volant de fonte d'un mètre | Fonderie | 1 000 × 1 000 × 160 | fonte 42 L | 300 kg |
| Amortisseur à huile | Centre d'usinage | 350 × 60 × 60 | acier 0,5 L, huile 0,2 L | 4,1 kg |
| Compte-tours à boules et cadran | Tour d'horloger | 95 × 80 × 80 | laiton 0,1 L, acier 30 mL | 1,3 kg |
| Frein de Prony et sa balance | Établi | 1 500 × 400 × 500 | chêne 12 L, acier 1,5 L | 20 kg |

<a id="mo09"></a>

### MO09. Un engin tenu au monde

*Gros.* Dépend de : [RN44](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05).

**But.** Une grue, un moulin qui cherche le vent, un pont-levis : une construction entière tourne sans quitter le sol.

**La loi.** Ce que l'engin subit, le sol le reçoit : mêmes forces, sens contraire. Le bloc qui porte le pivot casse s'il ne les tient pas.

**Ce qu'on fait.** Un engin est aujourd'hui libre de tout. On le lie au monde par un pivot ou une glissière scellés dans un bloc. La même
écriture donne, à l'intérieur d'un engin, la charnière qui bute, la rotule et la glissière. La colle et le châssis de Create n'existent
pas : ce qui tient, ce sont des boulons, des rivets ou un cordon de soudure, chacun avec sa résistance. Viennent alors la grue à tour, le
portique, le pont-levis, le pont tournant, la tête orientable du moulin, la porte de hangar.

**D'où vient l'idée.** Create (paliers, châssis, colle), SpaceCraft (rotor, charnière), Clockwork, Valkyrien Skies, Interactive. Étudié
dans : la mécanique de Create ([M18](audit-create-mecanique.md#m18), [M42](audit-create-mecanique.md#m42),
[M43](audit-create-mecanique.md#m43), [M59](audit-create-mecanique.md#m59)) ; les véhicules de la suite Create
([A4](audit-suite-vehicules.md#a4), [C1](audit-suite-vehicules.md#c1), [C2](audit-suite-vehicules.md#c2),
[C3](audit-suite-vehicules.md#c3)).

**Fichiers.** `science/src/engin.rs`, `science/src/engin/corps.rs`, `science/src/engin/casse.rs`, `server/src/engins.rs`,
`server/src/engins_essais.rs`, `science/src/exemples/levage.rs` (neuf, avec [RN44](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `une_grue_ne_tombe_pas_de_son_socle` : elle tourne avec deux tonnes au bout ; à six tonnes, le scellement casse à la force calculée.
- `le_moulin_cherche_le_vent` : la tête tourne jusqu'à faire face au vent, et l'effort passe dans la tour.
- `le_pont_levis_se_referme` : levé par son treuil, il tient sur son cliquet et redescend sans heurt.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Boulon de 20 mm et son écrou | Forge | 100 × 32 × 32 | acier 40 mL | 314 g |
| Socle de grue à sceller | Sur le terrain | 1 250 × 1 250 × 500 | béton 600 L, acier 30 L | 1,6 t |
| Couronne tournante de moulin sur galets | Sur le terrain | 4 000 × 4 000 × 300 | chêne 450 L, acier 20 L | 470 kg |
| Pont-levis à contrepoids | Sur le terrain | 4 000 × 3 000 × 300 | chêne 960 L, acier 30 L | 910 kg |
| Porte de hangar sur galets | Sur le terrain | 4 000 × 3 500 × 125 | pin 280 L, acier 30 L | 375 kg |
| Paumelle lourde à trois lames | Forge | 300 × 200 × 40 | acier 1,1 L | 8,6 kg |

<a id="mo10"></a>

### MO10. Graisser, user, réparer

*Moyen.* Dépend de : [RN41](../plan-realisme-astral/04-machines.md), [MO05](01-mecanique.md#mo05).

**But.** Une machine bien tenue dure. Une machine oubliée prévient, puis casse.

**La loi.** Deux surfaces qui frottent perdent V = K·F·s ÷ H (loi d'Archard). À sec, l'acier doux sur lui-même s'use cinquante fois plus
vite que l'acier à outil ([coefficients](https://en.wikipedia.org/wiki/Wear_coefficient)). Un roulement deux fois plus chargé vit huit fois
moins longtemps.

**Ce qu'on fait.** Palier, dent, courroie, balai, soc, meule et frein perdent de la matière selon l'effort et le chemin parcouru. L'huile et
la graisse les sauvent, l'eau et la poussière les abîment. Le jeu grandit, la pièce chauffe et fait du bruit avant de lâcher : on l'entend,
on graisse, on change la bague. Rien ne casse au hasard. La fiche ([MO02](01-mecanique.md#mo02)) compte aussi l'usure. Contre la rouille, on
graisse, on peint, ou l'on trempe l'acier dans le zinc fondu, vers 450 °C
([galvanisation](https://en.wikipedia.org/wiki/Hot-dip_galvanization)) : le zinc s'use à sa place.

**D'où vient l'idée.** Create: Wear & Tear, Dangerous Shafts. Étudié dans : la logistique et les trains de Create
([F1](audit-create-logistique-trains.md#f1)) ; l'industrie de la suite Create ([39](audit-suite-industrie.md#39)) ; les mods d'industrie
([G1](audit-industrie.md#g1), [O2](audit-industrie.md#o2)) ; les véhicules de la suite Create ([I5](audit-suite-vehicules.md#i5)).

**Fichiers.** `science/src/usure.rs` (neuf), `science/src/machine.rs`, `science/src/matieres.rs`, `server/src/science.rs`,
`client/src/audio.rs`.

**Fini quand** ces essais passent :

- `un_palier_sec_s_use_plus_vite` : à charge égale, au moins dix fois plus qu'un palier graissé.
- `la_machine_previent_avant_de_casser` : le bruit et la chaleur montent pendant le dernier dixième de sa vie.
- `une_bague_neuve_rend_sa_vitesse` : et la matière usée manque bien au poids de l'ancienne.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Burette d'huile | Établi | 200 × 110 × 160 | acier 25 mL | 196 g |
| Graisseur à vis | Centre d'usinage | 60 × 60 × 80 | laiton 40 mL | 340 g |
| Bague de bronze de rechange | Centre d'usinage | 70 × 70 × 80 | bronze 0,2 L | 1,3 kg |
| Arrache-roue à trois griffes | Forge | 300 × 250 × 250 | acier 0,5 L | 3,9 kg |

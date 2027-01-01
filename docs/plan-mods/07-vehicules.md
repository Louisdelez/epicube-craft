# Étape 7. Véhicules

> **But.** Conduire, voler et naviguer avec ce qu'on a bâti. **Fini quand** une voiture, une péniche, un avion léger et un dirigeable, tous
> montés par le joueur, font chacun cent kilomètres.

[Le plan des mods](../plan-mods.md) · [tous les lots](lots.md) · [les schémas](schemas.md). Les poids et les volumes des schémas sont des
ordres de grandeur : le noyau les recalcule sur l'ouvrage monté.

| Lot | Taille | But | Dépend de |
|---|---|---|---|
| [MO56](#mo56) Pneu, suspension et direction | gros | Une voiture tient la route, se cabre, dérape et s'embourbe pour de bon. | [MO03](01-mecanique.md#mo03), [MO06](01-mecanique.md#mo06), [RN41](../plan-realisme-astral/04-machines.md) |
| [MO57](#mo57) Voitures, camions et engins de chantier | moyen | Bâtir sa voiture, son tracteur, sa pelle et son chariot élévateur. | [MO45](06-grande-industrie.md#mo45), [MO56](07-vehicules.md#mo56), [MO32](04-lever-creuser-batir.md#mo32), [MO30](04-lever-creuser-batir.md#mo30) |
| [MO58](#mo58) Chenilles et pattes | moyen | Passer où la roue s'enterre. | [MO56](07-vehicules.md#mo56), [MO07](01-mecanique.md#mo07) |
| [MO59](#mo59) Bateaux, ports et sous-marins | gros | Traverser, s'amarrer, plonger, et remonter. | [RN55](../plan-realisme-astral/04-machines.md), [MO31](04-lever-creuser-batir.md#mo31), [MO45](06-grande-industrie.md#mo45) |
| [MO60](#mo60) Plonger | moyen | Descendre voir, réparer une coque, ramener une épave. | [RN46](../plan-realisme-astral/04-machines.md), [RN44](../plan-realisme-astral/04-machines.md), [MO19](02-travailler-la-matiere.md#mo19) |
| [MO61](#mo61) Le vent des pentes, le vent d'altitude et la houle | moyen | Un planeur monte, un ballon choisit sa route, une barque craint la mer. | [RM33](../plan-realisme-astral/07-monde.md), [RM40](../plan-realisme-astral/07-monde.md) |
| [MO62](#mo62) Pilote automatique et radar | moyen | Tenir un cap la nuit, et voir venir. | [MO25](03-deplacer-trier-commander.md#mo25), [RC34](../plan-realisme-astral/05-parole-et-societe.md), [RP51](../plan-realisme-astral/08-savoir-et-progression.md) |
| [MO63](#mo63) Avions à moteur, hélicoptères et drones | gros | Décoller avec son moteur, et se poser. | [MO45](06-grande-industrie.md#mo45), [MO53](06-grande-industrie.md#mo53), [MO62](07-vehicules.md#mo62), [MO61](07-vehicules.md#mo61) |
| [MO64](#mo64) Ballons et dirigeables | moyen | Flotter dans l'air, lentement et loin. | [RV46](../plan-realisme-astral/06-vivant.md), [MO31](04-lever-creuser-batir.md#mo31), [MO61](07-vehicules.md#mo61) |

<a id="mo56"></a>

### MO56. Pneu, suspension et direction

*Gros.* Dépend de : [MO03](01-mecanique.md#mo03), [MO06](01-mecanique.md#mo06), [RN41](../plan-realisme-astral/04-machines.md).

**But.** Une voiture tient la route, se cabre, dérape et s'embourbe pour de bon.

**La loi.** Un pneu dérive un peu avant de glisser : son effort monte avec l'angle, culmine vers 6 à 10°
([charge d'un pneu](https://en.wikipedia.org/wiki/Tire_load_sensitivity)), puis baisse. Sur la route sèche, il tient 0,7 à 0,9 fois le
poids.

**Ce qu'on fait.** Le noyau a des roues et leur prise, mais pas la dérive, ni le ressort entre roue et châssis. On ajoute les deux, avec
l'amortisseur. Une voiture oscille à 1 ou 1,5 coup par seconde : 300 kg par roue demandent un ressort de 18,5 kN/m. Trois leçons des mods :
toutes les roues partent du même état, l'amortisseur lit la vitesse par rapport au sol, et un ressort pousse sans jamais tirer. Le meilleur
modèle lu est celui de Kuruma : il suit l'angle de dérive roue par roue. Le sol mou s'enfonce selon la pression du pneu : on dégonfle dans
le sable. La direction passe par une crémaillère. Barre antiroulis, roues jumelées, chaînes à neige et roue de bois cerclée en découlent.

**D'où vient l'idée.** Immersive Vehicles, Automobility, Create: Motorsport, Trackwork, SpaceCraft (roues), MrCrayfish's Vehicle Mod. Étudié
dans : les transports et le monde ([B3](audit-transports-monde.md#b3), [B4](audit-transports-monde.md#b4)) ; les véhicules de la suite
Create ([C4](audit-suite-vehicules.md#c4), [D1](audit-suite-vehicules.md#d1), [D2](audit-suite-vehicules.md#d2),
[E7](audit-suite-vehicules.md#e7)).

**Fichiers.** `science/src/engin/sol.rs`, `science/src/engin.rs`, `science/src/engin/corps.rs`, `science/src/exemples/vehicules.rs`,
`science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `un_pneu_derive_puis_glisse` : la courbe d'effort suit celle des manuels, et le freinage de 50 km/h prend 12 à 15 m.
- `la_suspension_avale_la_bosse` : la caisse bouge trois fois moins que la roue.
- `trop_gonfle_on_s_enfonce` : dans le sable, le pneu mou passe et le dur s'enterre.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Pneu de tourisme de seize pouces | Presse à pneus | 632 × 632 × 205 | caoutchouc 7,5 L, acier 0,2 L, coton 0,5 L | 8,8 kg |
| Jante de tôle | Établi | 410 × 410 × 170 | acier 1,1 L | 8,6 kg |
| Ressort à boudin | Forge | 350 × 120 × 120 | acier 0,3 L | 2,7 kg |
| Amortisseur télescopique | Centre d'usinage | 500 × 60 × 60 | acier 0,3 L, huile 0,3 L | 2,6 kg |
| Ressort à cinq lames | Forge | 1 200 × 60 × 150 | acier 3,5 L | 27 kg |
| Direction à crémaillère | Centre d'usinage | 1 200 × 100 × 120 | acier 0,8 L, aluminium 0,8 L | 8,4 kg |

<a id="mo57"></a>

### MO57. Voitures, camions et engins de chantier

*Moyen.* Dépend de : [MO45](06-grande-industrie.md#mo45), [MO56](07-vehicules.md#mo56), [MO32](04-lever-creuser-batir.md#mo32),
[MO30](04-lever-creuser-batir.md#mo30).

**But.** Bâtir sa voiture, son tracteur, sa pelle et son chariot élévateur.

**La loi.** Traîner une tonne sur la route demande environ 150 N, en montée de 10 % mille de plus ; l'air compte au carré de la vitesse.

**Ce qu'on fait.** Aucune loi neuve : des schémas qui réunissent moteur, embrayage, boîte, pont, freins, suspension et cabine. Un modèle de
chaque : voiture, camion benne, tracteur, pelle, chargeuse, chariot élévateur, grue mobile, moto, vélo. Remorque et semi. Le poste de
conduite a ses pédales, son levier et ses cadrans. Les véhicules déjà prêts du jeu deviennent des exemples à démonter (décision 04.7).

**D'où vient l'idée.** Immersive Vehicles, Ultimate Car, Create: Motorsport, Big Tires, MrCrayfish, Automobility, Create: Towed. Étudié
dans : les transports et le monde ([B6](audit-transports-monde.md#b6), [B7](audit-transports-monde.md#b7),
[B8](audit-transports-monde.md#b8)) ; les véhicules de la suite Create ([C13](audit-suite-vehicules.md#c13),
[D6](audit-suite-vehicules.md#d6)).

**Fichiers.** `science/src/exemples/vehicules.rs`, `shared/examples/fabrique/auteurs.rs`, `server/src/engins.rs`,
`client/src/vehicules_bras.rs`, `client/src/engins.rs`.

**Fini quand** ces essais passent :

- `une_voiture_d_une_tonne_fait_son_plein` : cinq à huit litres aux cent à 90 km/h, sans que personne ne l'ait réglé.
- `une_pelle_leve_sa_benne` : et bascule si la charge est trop loin.
- `un_chariot_leve_une_palette` : 1 500 kg à trois mètres, et le contrepoids le tient.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Bicyclette | Forge | 1 700 × 600 × 1 000 | acier 1,4 L, caoutchouc 1,8 L, aluminium 0,5 L | 14 kg |
| Moto de 250 cm³ | Atelier de montage | 2 100 × 800 × 1 100 | acier 11 L, aluminium 15 L, caoutchouc 10 L | 135 kg |
| Voiture légère à quatre places | Atelier de montage | 3 900 × 1 600 × 1 450 | acier 85 L, fonte 10 L, aluminium 20 L, verre 12 L, caoutchouc 35 L, cuivre 1,0 L | 865 kg |
| Camion benne de cinq tonnes | Atelier de montage | 6 000 × 2 300 × 2 600 | acier 420 L, fonte 60 L, caoutchouc 250 L, verre 15 L | 4,0 t |
| Tracteur de soixante chevaux | Atelier de montage | 3 400 × 1 800 × 2 400 | fonte 110 L, acier 150 L, caoutchouc 200 L | 2,2 t |
| Chariot élévateur d'une tonne et demie | Atelier de montage | 2 400 × 1 100 × 2 100 | acier 180 L, fonte 150 L, caoutchouc 50 L | 2,5 t |
| Pelle de six tonnes | Atelier de montage | 6 000 × 2 000 × 2 600 | acier 620 L, fonte 80 L, huile 120 L, verre 15 L | 5,6 t |

<a id="mo58"></a>

### MO58. Chenilles et pattes

*Moyen.* Dépend de : [MO56](07-vehicules.md#mo56), [MO07](01-mecanique.md#mo07).

**But.** Passer où la roue s'enterre.

**La loi.** Une chenille étale le poids : 50 kPa au sol pour un engin de vingt tonnes, quatre fois moins qu'une voiture.

**Ce qu'on fait.** Lier trente-cinq patins un par un coûterait trop au serveur. Chaque galet porte donc sa part du poids, et la bande suit
(Bits 'n' Tracks en est le meilleur exemple) : elle pèse son vrai poids, passe par la ligne des courroies de
[RN41](../plan-realisme-astral/04-machines.md) et se dessine sur le sol qu'elle couvre. On tourne en freinant un côté, et la bande ripe de
travers. La patte est un jeu de bielles qui lève et avance : trois pieds au sol à tout instant, ou l'engin tombe. La motoneige, le char à
foin et la foreuse de tunnel en profitent.

**D'où vient l'idée.** Trackwork, Create: Let it Walk!, Valkyrien Skies, Immersive Vehicles, Create: Aeronautics. Étudié dans : les
véhicules de la suite Create ([D3](audit-suite-vehicules.md#d3), [D4](audit-suite-vehicules.md#d4), [D5](audit-suite-vehicules.md#d5)).

**Fichiers.** `science/src/engin/sol.rs`, `science/src/engin.rs`, `science/src/exemples/vehicules.rs`, `science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `la_chenille_passe_la_boue` : là où quatre roues de même poids s'arrêtent.
- `tourner_coute_son_ripage` : trois tonnes sur 1,5 m de bande demandent 6,6 kN·m pour pivoter sur place, à 15 % près.
- `six_pattes_ne_tombent_pas` : sur un sol en pente de 15°, l'engin avance sans basculer.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Chenille de pelle, un côté | Atelier de montage | 2 600 × 450 × 650 | acier 75 L | 590 kg |
| Motoneige | Atelier de montage | 2 900 × 1 100 × 1 200 | acier 12 L, aluminium 20 L, caoutchouc 25 L | 170 kg |
| Marcheur à six pattes | Atelier de montage | 3 500 × 2 500 × 2 200 | acier 120 L, aluminium 30 L, cuivre 10 L | 1,1 t |

<a id="mo59"></a>

### MO59. Bateaux, ports et sous-marins

*Gros.* Dépend de : [RN55](../plan-realisme-astral/04-machines.md), [MO31](04-lever-creuser-batir.md#mo31),
[MO45](06-grande-industrie.md#mo45).

**But.** Traverser, s'amarrer, plonger, et remonter.

**La loi.** L'eau pèse 1 bar tous les dix mètres. Une coque longue de L va au mieux à 2,4·√L nœuds avant de grimper sur sa vague : 7,6 nœuds
pour dix mètres.

**Ce qu'on fait.** [RN55](../plan-realisme-astral/04-machines.md) donne l'hélice. Ici : gouvernail, ballast, quille, cloisons étanches,
pompe de cale, voile réglée par les écoutes, avirons et godille à la force des bras, ancre et amarres, écluse, bac à câble, cale sèche. La
barque du jeu suit encore la règle de Minecraft (`boat_step`) : elle reçoit la vraie. Le sous-marin pèse son eau au litre près, tient la
pression par son épaisseur, et s'écrase plus bas que prévu. Aujourd'hui, un trou sous l'eau fait couler le navire d'un coup. Il laissera
entrer 0,6·S·√(2·g·h) : 0,6 m³ par seconde pour un trou de 0,1 m² à cinq mètres. L'air pris au piège se comprime jusqu'à l'équilibre : la
cloche à plongeur vient avec. Le chantier naval reçoit ses premiers schémas. On commence par un radeau : un mètre cube de pin porte une
demi-tonne.

**D'où vient l'idée.** Create: Deep Seas, Eureka, Small Ships, Valkyrien Sails, Immersive Vehicles, Little Logistics. Étudié dans : les
transports et le monde ([F1](audit-transports-monde.md#f1), [F2](audit-transports-monde.md#f2), [F3](audit-transports-monde.md#f3),
[F4](audit-transports-monde.md#f4), [F5](audit-transports-monde.md#f5), [F6](audit-transports-monde.md#f6),
[F7](audit-transports-monde.md#f7), [F8](audit-transports-monde.md#f8)) ; les véhicules de la suite Create
([C9](audit-suite-vehicules.md#c9), [C11](audit-suite-vehicules.md#c11), [F2](audit-suite-vehicules.md#f2),
[F3](audit-suite-vehicules.md#f3), [F4](audit-suite-vehicules.md#f4)).

**Fichiers.** `science/src/engin/flot.rs`, `science/src/engin/coque.rs`, `science/src/exemples/vehicules.rs`, `server/src/engins.rs`,
`server/src/bateau.rs`, `science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `la_coque_plafonne_a_sa_vitesse` : doubler la puissance n'ajoute qu'un ou deux nœuds.
- `le_sous_marin_se_pese` : un mètre cube d'eau en plus le fait descendre, l'air le ramène.
- `une_breche_laisse_le_temps` : le navire coule au rythme du trou, et la pompe de cale le sauve si elle va plus vite.
- `trop_profond_la_coque_cede` : à la profondeur que donne son épaisseur, à 20 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Paire d'avirons de 2,6 mètres | Établi | 2 650 × 320 × 120 | chêne 8,4 L, acier 0,1 L | 6,8 kg |
| Bac à câble de six mètres | Chantier naval | 6 000 × 3 000 × 900 | chêne 1,4 m³, acier 22 L | 1,1 t |
| Ancre de cinquante kilos | Forge | 900 × 600 × 200 | acier 6,4 L | 50 kg |
| Safran et barre à roue | Atelier de montage | 1 200 × 900 × 1 500 | chêne 30 L, acier 6,0 L | 68 kg |
| Porte étanche de cloison | Atelier de montage | 900 × 150 × 1 900 | acier 20 L, caoutchouc 1,0 L | 160 kg |
| Grand-voile et ses écoutes | Métier à tisser | 4 000 × 20 × 4 000 | coton 8,0 L, chanvre 3,0 L | 6,7 kg |
| Vantail d'écluse | Sur le terrain | 4 000 × 3 000 × 300 | chêne 1,4 m³, acier 50 L | 1,4 t |
| Péniche de vingt mètres | Chantier naval | 20 000 × 5 000 × 2 000 | acier 1,6 m³ | 13 t |
| Sous-marin de poche à deux places | Atelier de montage | 5 500 × 1 500 × 2 000 | acier 484 L, plomb 350 L, cuivre 50 L | 8,2 t |

<a id="mo60"></a>

### MO60. Plonger

*Moyen.* Dépend de : [RN46](../plan-realisme-astral/04-machines.md), [RN44](../plan-realisme-astral/04-machines.md),
[MO19](02-travailler-la-matiere.md#mo19).

**But.** Descendre voir, réparer une coque, ramener une épave.

**La loi.** L'eau ajoute un bar tous les dix mètres, et l'air dure d'autant moins : douze litres à 200 bars tiennent deux heures en surface,
quarante minutes à vingt mètres. À trente mètres, on remonte sans palier après 25 minutes au plus
([tables de la marine américaine](https://umaine.edu/scientificdiving/wp-content/uploads/sites/335/2014/10/Navy_air_tables.pdf)).

**Ce qu'on fait.** Un caisson ouvert dessous garde déjà son air sous la mer. On ajoute la respiration dans cet air, la cloche descendue par
un treuil, l'air envoyé par une pompe et un tuyau, le casque et les semelles de plomb, puis la bouteille et son détendeur. Le corps reçoit
la pression : oreilles, azote, remontée lente. Le froid, le noir et le courant comptent. On ne plonge pas dans la lave. On remonte par
paliers, selon la profondeur et le temps passé au fond.

**D'où vient l'idée.** Create (réservoir dorsal, casque de plongée), Create: Deep Seas. Étudié dans : la mécanique de Create
([M57](audit-create-mecanique.md#m57)) ; les transports et le monde ([F7](audit-transports-monde.md#f7)) ; les véhicules de la suite Create
([F2](audit-suite-vehicules.md#f2)).

**Fichiers.** `science/src/vivant/corps.rs`, `science/src/fluides.rs`, `science/src/exemples/plongee.rs` (neuf), `server/src/organisme.rs`,
`server/src/gaz.rs` (neuf, avec [RN46](../plan-realisme-astral/04-machines.md)).

**Fini quand** ces essais passent :

- `la_cloche_garde_son_air` : à dix mètres, l'eau y monte à mi-hauteur si l'on n'envoie pas d'air.
- `la_bouteille_dure_selon_le_fond` : trois fois moins à vingt mètres qu'en surface.
- `remonter_trop_vite_blesse` : après une longue plongée, et le palier l'évite.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Cloche de plongée et son lest | Atelier de montage | 1 300 × 1 300 × 1 500 | acier 34 L, plomb 100 L | 1,4 t |
| Pompe à air à deux pistons | Atelier de montage | 900 × 500 × 1 100 | fonte 6,0 L, acier 3,0 L, cuir 0,3 L | 67 kg |
| Casque et semelles de plomb | Établi | 500 × 450 × 500 | cuivre 1,2 L, plomb 1,4 L, verre 0,3 L | 27 kg |
| Bouteille de douze litres et son détendeur | Centre d'usinage | 700 × 180 × 180 | acier 1,9 L, laiton 0,2 L | 17 kg |

<a id="mo61"></a>

### MO61. Le vent des pentes, le vent d'altitude et la houle

*Moyen.* Dépend de : [RM33](../plan-realisme-astral/07-monde.md), [RM40](../plan-realisme-astral/07-monde.md).

**But.** Un planeur monte, un ballon choisit sa route, une barque craint la mer.

**La loi.** Contre une pente, l'air monte à la vitesse du vent fois le sinus de la pente : 8 m/s sur 30° donnent 4 m/s. Un parapente ne
descend que d'un mètre par seconde ([parapente](https://en.wikipedia.org/wiki/Paragliding)) : il monte donc. L'effet se sent jusqu'à deux
fois la hauteur de l'obstacle ([vol de pente](https://en.wikipedia.org/wiki/Lift_%28soaring%29)).

**Ce qu'on fait.** Sur la Terre, le vent du jeu suit déjà le lieu, l'heure et l'altitude. Mais il va toujours à plat, et la rafale n'est
qu'écrite à l'écran : aucun engin ne la sent. Ailleurs, il vaut 5 m/s, toujours du même côté. On ajoute l'air qui monte devant une crête et
descend derrière, l'abri d'un relief, la rafale, les bulles d'air chaud au-dessus d'un sol chauffé, la brise de mer et de vallée. On le lit
à la manche à air, aux nuages et aux oiseaux. En mer, la houle naît du vent, du temps qu'il souffle et de la distance libre : elle secoue la
coque et peut la retourner. Parapente et delta en découlent. Ce lot attend la fin du chantier en cours sur l'eau et le ciel
(`docs/plan-realisme.md`). Deux moulins trop proches se gênent : le second reçoit l'air ralenti du premier
([parcs éoliens](https://en.wikipedia.org/wiki/Wind_farm)).

**D'où vient l'idée.** Skydiving, Aerodynamics4MC, Breezy, Hang Glider, Unseaworthy. Étudié dans : les transports et le monde
([F1](audit-transports-monde.md#f1), [F4](audit-transports-monde.md#f4), [G3](audit-transports-monde.md#g3),
[G4](audit-transports-monde.md#g4), [H1](audit-transports-monde.md#h1), [L5](audit-transports-monde.md#l5)) ; les véhicules de la suite
Create ([E9](audit-suite-vehicules.md#e9), [F6](audit-suite-vehicules.md#f6)).

**Fichiers.** `shared/src/planete/climat.rs`, `shared/src/planete/air.rs`, `shared/src/planete/courants.rs`, `science/src/engin/flot.rs`,
`science/src/exemples/vehicules.rs`, `server/src/engins.rs`.

**Fini quand** ces essais passent :

- `un_planeur_tient_devant_la_crete` : huit mètres par seconde de vent sur une pente de 30° : il gagne de la hauteur devant, il en perd
  derrière.
- `le_ballon_trouve_son_vent` : à trois hauteurs, trois directions : il revient près de son départ sans moteur.
- `la_houle_suit_le_vent` : sa hauteur est celle des tables de mer, à 30 % près.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Manche à air et son mât | Atelier de montage | 6 000 × 600 × 600 | pin 47 L, coton 2,0 L, acier 0,3 L | 27 kg |
| Parapente et sa sellette, pliés | Métier à tisser | 900 × 600 × 450 | coton 10 L, chanvre 0,8 L, cuir 2,2 L | 7,8 kg |
| Delta replié | Atelier de montage | 6 000 × 500 × 350 | aluminium 5,5 L, coton 12 L, acier 0,3 L | 23 kg |

<a id="mo62"></a>

### MO62. Pilote automatique et radar

*Moyen.* Dépend de : [MO25](03-deplacer-trier-commander.md#mo25), [RC34](../plan-realisme-astral/05-parole-et-societe.md),
[RP51](../plan-realisme-astral/08-savoir-et-progression.md).

**But.** Tenir un cap la nuit, et voir venir.

**La loi.** Un radar reçoit un écho qui baisse comme la puissance quatrième de la distance : pour voir deux fois plus loin, il faut seize
fois plus de puissance.

**Ce qu'on fait.** Gyroscope à toupie, boussole, baromètre, tube de Pitot, compte-tours donnent leurs mesures à l'automate, qui tient le
cap, l'altitude et la vitesse, et partage l'effort entre les moteurs. Il se règle, et mal réglé il oscille. Ces pièces remplacent le
compteur qui s'affiche tout seul devant qui s'assied. Une route enregistrée se rejoue, mais l'automate ne sait où il est que par son compas,
son loch et ses balises. Un second poste de conduite et une manette à course continue s'ajoutent. Le radar est une antenne dirigée qui
tourne, un émetteur à impulsions et un écran rond : la science le dit encore à faire. Le sonar suit
[RP54](../plan-realisme-astral/08-savoir-et-progression.md).

**D'où vient l'idée.** Create: Radars, Create: Avionics, Control Craft, Simple Radio, SpaceCraft (pilote automatique, sc-radar). Étudié
dans : SpaceCraft et l'espace ([M9](audit-spacecraft-et-espace.md#m9)) ; les véhicules de la suite Create
([D6](audit-suite-vehicules.md#d6), [G1](audit-suite-vehicules.md#g1), [G2](audit-suite-vehicules.md#g2), [G3](audit-suite-vehicules.md#g3),
[G4](audit-suite-vehicules.md#g4), [G5](audit-suite-vehicules.md#g5)).

**Fichiers.** `science/src/electronique/ondes.rs`, `science/src/machine/radio.rs`, `science/src/exemples/capteurs.rs` (neuf, avec
[MO24](03-deplacer-trier-commander.md#mo24)), `science/src/informatique/plume.rs`, `server/src/radio.rs`.

**Fini quand** ces essais passent :

- `il_tient_son_cap` : à deux degrés près par vent de travers.
- `mal_regle_il_oscille` : un gain trop fort fait zigzaguer, et la notice l'explique.
- `le_radar_voit_la_tole_pas_le_bois` : à la même distance, l'écho suit la taille et la matière.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Toupie gyroscopique à cardans | Tour d'horloger | 95 × 95 × 95 | laiton 0,2 L, aluminium 60 mL | 1,7 kg |
| Baromètre à capsule | Tour d'horloger | 90 × 90 × 40 | laiton 40 mL, verre 10 mL | 365 g |
| Sonde de vitesse à deux prises | Centre d'usinage | 300 × 30 × 120 | acier 50 mL | 392 g |
| Antenne de radar tournante | Atelier de montage | 1 500 × 500 × 900 | aluminium 6,0 L, acier 4,0 L, cuivre 0,8 L | 55 kg |
| Écran rond | Graveuse de cartes | 350 × 300 × 300 | verre 2,6 L, cuivre 0,3 L, acier 0,9 L | 16 kg |

<a id="mo63"></a>

### MO63. Avions à moteur, hélicoptères et drones

*Gros.* Dépend de : [MO45](06-grande-industrie.md#mo45), [MO53](06-grande-industrie.md#mo53), [MO62](07-vehicules.md#mo62),
[MO61](07-vehicules.md#mo61).

**But.** Décoller avec son moteur, et se poser.

**La loi.** Tenir en l'air coûte d'autant moins que l'hélice est grande : 94 tonnes à travers 7 m² demandent 216 MW, à travers 100 m² 57 MW.
SpaceCraft le fait pour 280 kW.

**Ce qu'on fait.** Le planeur du noyau vole déjà. On ajoute l'hélice à pas réglable, le fuselage motorisé, les volets, le train, le rotor
d'hélicoptère avec ses deux commandes de pas, le rotor de queue, le drone à quatre moteurs que l'automate tient droit. Le corps compte
aussi : au-delà de 5 g, on s'évanouit. Près de la vitesse du son, l'air se comprime et freine bien plus ; le noyau ne le sait pas, et il le
faut avant tout réacteur. L'ornithoptère marche mal, et c'est vrai. Le sac à dos volant devient un parapente à moteur. Le cerf-volant essaie
une aile sans risquer personne.

**D'où vient l'idée.** Create: Aeronautics, Immersive Aircraft, Ornithopter Glider, Create: Jetpack, SpaceCraft (propulseurs
atmosphériques). Étudié dans : les transports et le monde ([G1](audit-transports-monde.md#g1), [G2](audit-transports-monde.md#g2)) ;
SpaceCraft et l'espace ([M6](audit-spacecraft-et-espace.md#m6)) ; les véhicules de la suite Create ([C12](audit-suite-vehicules.md#c12),
[E2](audit-suite-vehicules.md#e2), [E10](audit-suite-vehicules.md#e10)).

**Fichiers.** `science/src/engin/flot.rs`, `science/src/engin.rs`, `science/src/exemples/vehicules.rs`, `server/src/engins.rs`,
`science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `un_avion_leger_decolle` : 600 kg et 60 kW : 200 à 400 m de piste.
- `un_helicoptere_paie_son_vol` : la puissance en vol immobile suit la masse et le diamètre, à 15 % près.
- `un_drone_se_tient_droit` : l'automate le garde à un degré, et sans lui il se retourne.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Hélice de bois d'un mètre soixante-dix | Établi | 1 700 × 200 × 120 | chêne 6,0 L | 4,2 kg |
| Avion léger à deux places | Chantier naval | 6 500 × 9 000 × 2 250 | aluminium 55 L, acier 12 L, coton 20 L, fonte 4,0 L | 280 kg |
| Hélicoptère à deux places | Atelier de montage | 6 500 × 1 900 × 2 700 | acier 20 L, aluminium 60 L, fonte 4,0 L, verre 10 L | 375 kg |
| Drone à quatre moteurs | Centre d'usinage | 500 × 500 × 180 | aluminium 0,2 L, acier 50 mL, cuivre 30 mL, lithium 30 mL, graphite 60 mL | 1,5 kg |
| Parapente à moteur | Atelier de montage | 1 400 × 800 × 1 400 | aluminium 4,0 L, coton 14 L, acier 0,6 L | 23 kg |

<a id="mo64"></a>

### MO64. Ballons et dirigeables

*Moyen.* Dépend de : [RV46](../plan-realisme-astral/06-vivant.md), [MO31](04-lever-creuser-batir.md#mo31), [MO61](07-vehicules.md#mo61).

**But.** Flotter dans l'air, lentement et loin.

**La loi.** Un mètre cube d'hélium porte 1,05 kg, d'hydrogène 1,1 kg, d'air chauffé à 100 °C environ 0,26 kg. Il faut donc 2 000 m³ d'air
chaud pour quatre personnes.

**Ce qu'on fait.** Le noyau sait Archimède dans l'eau et la montgolfière dans l'air. Mais pour lui, un vide fermé est plein d'air, et
l'hélium manque à ses substances : chaque poche retiendra son gaz et sa masse. On ajoute l'enveloppe souple cousue à l'atelier, le brûleur à
gaz, le gaz qui fuit peu à peu, le lest, la corde d'amarrage et le mât, l'hélice et le gouvernail. Le vent commande : on monte ou l'on
descend pour trouver le bon. L'hydrogène brûle.

**D'où vient l'idée.** Create: Aeronautics, Clockwork, Eureka, Immersive Aircraft, Envelope. Étudié dans : les transports et le monde
([G4](audit-transports-monde.md#g4)) ; les véhicules de la suite Create ([E4](audit-suite-vehicules.md#e4),
[E5](audit-suite-vehicules.md#e5)).

**Fichiers.** `science/src/engin/flot.rs`, `science/src/engin/coque.rs`, `science/src/exemples/vehicules.rs`, `server/src/engins.rs`,
`science/tests/vehicules.rs`.

**Fini quand** ces essais passent :

- `mille_metres_cubes_portent_leur_poids` : en hélium, une tonne tout compris s'élève, et onze cents kilos restent au sol.
- `le_ballon_suit_le_vent` : sans moteur, il va à la vitesse de l'air autour de lui.
- `amarre_il_reste_au_mat` : par dix mètres de vent, le mât tient.

**Les schémas à écrire.**

| Schéma | Où on le monte | Taille, en mm | Matières | Poids |
|---|---|---|---|---:|
| Enveloppe de deux mille mètres cubes, pliée | Métier à tisser | 1 500 × 1 000 × 900 | coton 105 L | 52 kg |
| Brûleur double à gaz | Atelier de montage | 700 × 500 × 600 | acier 2,0 L, cuivre 0,6 L | 21 kg |
| Mât d'amarrage de douze mètres | Sur le terrain | 2 000 × 2 000 × 12 000 | acier 70 L | 550 kg |
| Dirigeable de trente mètres | Chantier naval | 30 000 × 8 000 × 10 000 | coton 160 L, aluminium 60 L, acier 20 L | 400 kg |
| Ballon-sonde | Mains nues | 1 500 × 1 500 × 1 800 | caoutchouc 0,3 L | 279 g |

# Audit de Create : la mécanique

> Note de lecture du 1er janvier 2027, écrite en lisant le code des mods. Retour au [plan des mods](../plan-mods.md). Les chemins de mods
> partent du dépôt de chaque mod, dans la version lue ; les chemins `science/`, `shared/`, `server/` et `client/` sont les nôtres. Les
> mécanismes sont décrits avec nos mots : aucun code, aucun texte et aucune image n'ont été recopiés.

Lu le 01/01/2027. Un seul mod est étudié ici : Create lui-même. Ses trains et sa logistique ont leur propre note.

**En trois phrases.** Create compte des efforts et des vitesses, mais **aucune masse** : deux mille blocs de pierre se lèvent comme une plume. Notre
noyau fait déjà mieux que lui pour tourner, chauffer, pomper et rouler, parce qu'il compte en watts, en kilos et en newtons. Il nous manque trois
choses : **le travail sur la matière** (percer, scier, moudre), **la corde qui lève**, et **les renvois d'angle, chaînes et embrayages**.

### Ce que notre noyau sait, ce qui lui manque (le résultat de cette note)

**Il sait déjà**, mieux que Create : arbres, roues dentées parallèles, courroies, volant, surcharge qui ralentit (M1, M2, M4, M9, M14) ; manivelle,
roue au fil de l'eau, turbine, moulin à vent, machine à vapeur, feu, moteur (M16 à M20, M22) ; tuyaux, pompes, vannes, clapets, cuves, jets (M36 à
M38, M40) ; presse hydraulique ; engins pesés qui cassent (M42, M49) ; instruments de mesure (M15).

**Il lui manque**, à mon avis du plus utile au moins utile :

| Ce qui manque | Mécanismes | Lot déjà prévu |
|---|---|---|
| Une **loi de travail** sur la matière, pour la main comme pour la machine | M24 à M29, M51 à M53 | RN43, RS27, RM41, RV45 ; **la main : aucun** |
| La **corde** sur un tambour, le palan, le cliquet ; une cabine qui porte | M45, M46, M11 | RN44 |
| Le **renvoi d'angle** (deux axes à angle droit) | M5, puis M18, M27, M28 | **aucun** : RN41 n'en parle pas |
| La **vis** et son écrou, la **crémaillère** | M26, M44, M47, M55 | RN43 cite une presse à vis, sans la loi de la vis |
| La chaîne, le frottement lu dans les matières, les dents qui perdent et qui cassent, le ressort | M2, M4, M8, M12, M35 | RN41 |
| L'arbre qui casse en torsion ; les machines et bâtiments posés qui plient | M3, M59 | RN43 (machines) ; maisons : décision 7 de la fiche 08 |
| Un **contact qui retient puis lâche** (cliquet, échappement, croix de Malte) | M13, M43, M45 | **aucun** |
| Prendre ou lâcher un effort : galet tendeur, crabot | M6, M7, M56 | **aucun** |
| Le **tapis** qui porte et qui pèse ce qu'il porte | M10, M33 | **aucun** |
| Des **charnières** entre pièces d'un engin ; un engin qui pivote sur un socle | M31, M43, M45 | **aucun** |
| L'eau **portée** par une roue (augets) | M17 | à ajouter à RN42 |
| L'air soufflé hors d'un conduit, senti par ce qui est devant | M23 | **aucun** |
| Le tuyau souple, les raccords entre un engin et le sol | M39, M50, M57 | RN55 pour l'attelage seul |
| Deux engins qui se heurtent ; une charge qui écrase | M46, M49 | **aucun** |
| Brasser un mélange, la pâte qui résiste | M27 | **aucun** |
| Un jet qui fait chanter un creux (sifflet, flûte, orgue) | M21 | **aucun** (RS29 ne fait que jouer des sons) |
| Respirer l'air d'une cloche ou d'un tuyau ; la pression sur le corps | M57 | **aucun** |
| Couper des tiges ; tasser un sol | M52, M54 | **aucun** |

### Comment lire cette note

Comment lire les renvois : `K/` = `create/src/main/java/com/simibubi/create/content/kinetics/`, et de même `F/` = `content/fluids/`, `C/` =
`content/contraptions/`, `P/` = `content/processing/`, `E/` = `content/equipment/`, `D/` = `content/decoration/`, `G/` = `infrastructure/config/`,
`AB` = `AllBlocks.java`. Le nombre après les deux points est la ligne. Un tic dure 0,05 s. Un « seau » de Create fait 1 000 mB, et un bloc du monde
fait 1 m³. Les sources du réel sont marquées `[S1]`… et listées à la fin.

## 1. Mods lus

Téléchargements : Modrinth, le 01/01/2027.

| Mod | Dépôt, version | Licence | Téléchargements | Ce qu'il apporte | Lu ? |
|---|---|---|---|---|---|
| Create | `Creators-of-Create/Create`, 6.0.11 (Minecraft 1.21.1) | code MIT, images et sons réservés | 29 616 834 | tout ce qui suit | oui |
| Create Fabric | `Fabricators-of-Create/Create` | MIT | 11 209 560 | le même mod pour Fabric | **non** |

## 2. Les mécanismes

### 2.0 Les tableaux de base

**Limites** (valeurs de départ, toutes réglables).

| Quoi | Valeur | Où |
|---|---|---|
| Vitesse la plus haute d'un arbre | 256 tr/min ; au-delà, la pièce casse | `G/CKinetics.java:14`, `K/RotationPropagator.java:235` |
| Seuils « moyen », « rapide » | 30 et 100 tr/min ; mélangeur et afficheur à volets exigent 30 | `G/CKinetics.java:58`, `K/base/IRotate.java:47` |
| Courroie | 20 blocs ; à plat, à 45° ou debout | `G/CKinetics.java:10`, `K/belt/item/BeltConnectorItem.java:204` |
| Chaîne porteuse | 32 blocs, 4 liaisons par poteau, pente de 45° au plus | `G/CKinetics.java:11` |
| Engin assemblé | 2 048 blocs | `G/CKinetics.java:33` |
| Piston, châssis, corde | 64 perches, 16 blocs, 384 blocs | `G/CKinetics.java:34-36` |
| Ventilateur | 20 blocs, en soufflant ou en aspirant | `G/CKinetics.java:26` |
| Pompe | 16 tuyaux de chaque côté | `G/CFluids.java:11` |
| Réservoir | 3 × 3 × 32 blocs, 8 seaux par bloc | `G/CFluids.java:9` |
| Tuyau déroulant | 128 blocs ; 10 000 blocs d'eau comptent comme une source sans fin | `G/CFluids.java:14` |
| Bras mécanique, interface portable, boîte à outils | 5, 2 et 10 blocs | `G/CLogistics.java:10`, `G/CEquipment.java:10` |
| Voiles d'un moulin | 8 au moins, 1 tr/min par 8 voiles, 16 tr/min au plus | `G/CKinetics.java:20` |

**Producteurs.** La capacité se donne « par tr/min » ; on la multiplie par la vitesse pour avoir des unités d'effort (SU). La dernière colonne vaut
avec 1 SU = 0,3 W (voir 2.1).

| Producteur | Capacité par tr/min | Vitesse | Total (SU) | Soit | Où |
|---|---|---|---|---|---|
| Manivelle, volant de robinet | 8 | 32 | 256 | 75 W | `AB:649`, `AB:967` |
| Roue à eau | 32 | 8 | 256 | 75 W | `AB:580` |
| Grande roue à eau | 128 | 4 | 512 | 150 W | `AB:595` |
| Moulin à vent | 512 | 1 à 16 | 8 192 | 2,4 kW | `AB:1184` |
| Machine à vapeur | 1 024 | 16 à 64 | 16 384 × rendement | 4,8 kW | `AB:1067` |
| Moteur créatif | 16 384 | 1 à 256 | 4 194 304 | 1,2 MW, de rien | `AB:565` |

**Consommateurs.** L'effort est « par tr/min » : une presse à 256 tr/min prend 8 × 256 = 2 048 SU, soit 600 W.

| Effort | Machines (ligne dans `AB`) | À 256 tr/min |
|---|---|---|
| 0 | arbres, engrenages, boîte, embrayage, inverseur, chaînes, courroie, jauges, volant, régulateur, boîte séquencée, portique | 0 W |
| 1 | chaîne porteuse (550), pendule à coucou | 75 W |
| 2 | ventilateur (619), éjecteur (804), assembleur (1551), bras (1605) | 150 W |
| 4 | plateau tournant (640), meule (680), mélangeur (730), pompe (935), tuyau déroulant (1028), roulements (1194, 1204) | 300 W |
| 4 | poulie à corde (1216), ascenseur (1245), foreuse (1350), scie (1363), déployeur (1376), pistons, réservoir dorsal | 300 W |
| 8 | presse (717), chaque roue de broyage (693) : 16 la paire | 600 W ; 1,2 kW la paire |

**Durées des machines, à la même échelle** (calculées sur les formules du code, détaillées plus bas).

| Machine | 16 tr/min | 64 tr/min | 256 tr/min | Ce qui passe d'un coup |
|---|---|---|---|---|
| Foreuse, 1 m³ de pierre | 4,6 s | 1,4 s | 0,5 s | un bloc, 2,65 t |
| Scie, une bille | 3,3 s | 1,3 s | 0,35 s | 1 à 9 billes |
| Presse | 6 s | 1,5 s | 0,4 s | 1 objet |
| Mélangeur | refuse | 4,3 s | 2,8 s | un bassin |
| Meule, blé | 7,5 s | 1,9 s | 0,5 s | 1 objet |
| Broyeur, 64 blocs de minerai | 47 s | 14 s | 3,4 s | la pile entière |
| Déployeur | 3,9 s | 1 s | 0,25 s | un geste |
| Bras | 3,2 s | 0,8 s | 0,2 s | une pile entière |
| Lavage, fusion au ventilateur | 7,5 s | 7,5 s | 7,5 s | 16 objets ; la vitesse n'y change rien |

### 2.1 Tourner : le réseau de rotation

<a id="m1"></a>

#### M1. L'unité d'effort, et ce qu'elle vaut en watts
- **Dans notre plan** : [MO01](01-mecanique.md#mo01), [MO02](01-mecanique.md#mo02).
- **Le mod** : effort total = effort par tr/min × vitesse (`K/KineticNetwork.java:133-163`). C'est une puissance ; « SU par tr/min » est un couple.
- **Le vrai** : P = C × ω (watts = newtons-mètres × radians par seconde). Un tr/min vaut 0,1047 rad/s.
- **Combien vaut 1 SU ?** Trois calculs tombent au même endroit :
  - la manivelle fait 256 SU ; un ouvrier tient 75 W huit heures `[S2]` : **0,29 W par SU** ;
  - la petite roue fait 256 SU ; une roue de 1 m au fil d'une eau à 1,39 m/s `[S8]`, aube de 0,3 m², donne 100·A·v³ = 81 W `[S7]` : **0,31 W** ;
  - la grande roue fait 512 SU ; aube de 0,5 m² : 134 W, soit **0,26 W**.
- On retient **1 SU ≈ 0,3 W**, et 1 SU par tr/min ≈ 2,8 N·m. Une foreuse de Create n'a donc que 300 W : une perceuse de bricolage.
- **Écart** : l'échelle craque ailleurs. Sous 3 m de chute et 0,7 m³/s, la grande roue donnerait 13 kW (26 W par SU). Avec l'eau que boit sa
  chaudière, la machine à vapeur vaudrait 10 000 fois plus (M19). Et rien de ce que font les machines n'est payé (2.3). **Verdict** : `refaire selon
  la loi` : chez nous, pas d'« unité d'effort », mais des N·m, des tr/min et des W.
- **Chez nous** : existe. `Rotor` et `elan` (`science/src/machine.rs`) comptent couple et inertie ; `mesurer` (`server/src/science.rs`) les dit.

<a id="m2"></a>

#### M2. La surcharge et la casse
- **Dans notre plan** : [MO03](01-mecanique.md#mo03), [MO04](01-mecanique.md#mo04), [MO05](01-mecanique.md#mo05).
- **Le mod** : si la demande dépasse la capacité, **tout le réseau s'arrête net** (`K/base/KineticBlockEntity.java:155-169`). La rotation se transmet
  à l'instant, sans inertie. Deux sources en sens contraires, ou plus de 256 tr/min : la pièce casse (`K/RotationPropagator.java:235-248`). Si deux
  sources vont dans le même sens, la plus rapide impose sa vitesse et les capacités s'ajoutent (`:254-286`).
- **Le vrai** : I·dω/dt = C moteur − C résistant. Une machine trop chargée ralentit, cale, ou casse son point le plus faible.
- **Écart** : total : ni démarrage, ni élan, ni ralentissement. **Verdict** : `écarter` la règle, garder l'idée que la surcharge **se voit** (l'arbre
  rougit) : chez nous, une courroie qui siffle, des dents qui craquent.
- **Chez nous** : existe. `elan` ralentit, la courroie et les roues lisses patinent, `eclater` déchire un disque trop rapide. Manque : des dents et un
  arbre qui cassent (RN43), et la chaleur d'une courroie qui patine.

<a id="m3"></a>

#### M3. Les arbres
- **Dans notre plan** : [MO04](01-mecanique.md#mo04), [RN43](../plan-realisme-astral/04-machines.md).
- **Le mod** : un arbre passe n'importe quelle puissance, sans perte, à toute longueur. Effort 0 (`AB:373`).
- **Le vrai** : torsion τ = 16·C / (π·d³). On dimensionne l'acier à 27,6 MPa (4 000 psi) `[S10]` ; le chêne casse à 12,5 MPa de cisaillement `[S11]`,
  donc on le charge dix fois moins (1,25 MPa, notre choix).
- **Calcul** : la machine à vapeur de Create (4,8 kW à 64 tr/min, 716 N·m) demande un arbre d'acier de **51 mm**, ou de chêne de 14 cm. Sa plus grosse
  chaudière (86 kW) demande 13 cm d'acier. Un vrai moulin de 30 kW à 20 tr/min : 14 cm d'acier ou 39 cm de chêne.
- **Écart** : Create ne perd rien ; nos paliers freinent : couple = 0,02 × poids × 3 cm (`PALIER`, `TOURILLON`). **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. L'arbre tourne et pèse, mais il ne casse pas en torsion (RN43) et le frottement ne dépend pas des matières (RN41).
  **Piège trouvé** : l'arbre tout fait `arbre` (`science/src/exemples.rs`) mesure 25 × 25 cm d'acier plein, **490 kg par mètre**. Dix mètres mangent
  180 W à 60 tr/min, plus que deux hommes. Il faut un plan d'arbre fin : 50 mm, 15 kg par mètre, 6 W pour dix mètres.
- **À construire** : arbre d'acier Ø 50 mm × 1 m (15 kg), cubes de 12,5 mm ; ou arbre de chêne Ø 30 cm × 1 m (50 kg) cerclé de fer. Palier : corps de
  fonte 15 × 10 × 8 cm (5 kg), coussinet de bronze Ø 50/70 × 80 mm (1,3 kg), suif. Un palier tous les 2 m.

<a id="m4"></a>

#### M4. Engrenages droits, petits et grands
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO03](01-mecanique.md#mo03).
- **Le mod** : deux petites roues côte à côte : −1. Une grande et une petite en diagonale : ×2 ou ×0,5, sens inversé
  (`K/RotationPropagator.java:100-116`). Sans perte : en enchaînant, on passe de 4 à 256 tr/min, et le couple se divise d'autant. C'est juste.
- **Le vrai** : ω₁·Z₁ = ω₂·Z₂, C₂ = C₁·(Z₂/Z₁)·η. Engrenage droit taillé et graissé : η = 98 à 99 % par étage `[S9]`, rapport de 1 à 6 par étage.
- **Écart** : faible sur un étage, 18 % de perte sur dix ; l'effort sur la dent (F = C / r) manque. **Verdict** : `reprendre`, avec pertes et casse.
- **Chez nous** : existe pour la loi, manque pour les plans. Deux rotors **parallèles et dans le même plan**, bord à bord, se mènent dans le rapport
  de leurs rayons ; `dents` reconnaît six creux au moins. La prise tient 20 000 N avec des dents, 300 N sans. Pas de perte, pas de casse : RN41.
- **À construire** : pignon de chêne Ø 40 × 10 cm, 8 dents (9 kg) ; roue de chêne Ø 80 × 10 cm, 16 dents (35 kg pleine, 20 kg évidée). Plus tard en
  fonte : pignon Ø 20 × 6 cm (14 kg), roue Ø 40 × 6 cm à bras (33 kg).

<a id="m5"></a>

#### M5. Le renvoi d'angle (grandes roues à angle droit, boîte d'engrenages)
- **Dans notre plan** : [MO03](01-mecanique.md#mo03).
- **Le mod** : deux grandes roues à angle droit : ±1 (`K/RotationPropagator.java:90-97`). La boîte donne quatre sorties, rapport 1, sens inversé d'un
  côté à l'autre (`:157-170`). Une version debout existe.
- **Le vrai** : engrenage conique, η 98 à 99 %, rapport de 1 à 4 ; vis sans fin : rapport de 5 à 75, η de 20 à 98 % `[S9]`, et elle peut bloquer le
  retour. Avant la fonte : un **rouet** de bois à chevilles et une **lanterne** à fuseaux.
- **Écart** : le rapport est juste ; la perte et l'usure manquent. **Verdict** : `reprendre`. Sans lui, ni moulin à vent ni roue debout ne mène une
  meule couchée ; seule une roue **couchée**, à axe debout, le peut.
- **Chez nous** : **manque**. `relier` (`science/src/machine.rs`) ne joint que des axes parallèles, selon X, Y ou Z. RN41 ne le dit pas : à ajouter.
  Loi à écrire : deux rotors d'axes à angle droit, dont les dents se croisent au même point, échangent une force au bord.
- **À construire** : rouet de chêne Ø 1,5 m × 12 cm (82 kg) et 48 chevilles de charme ou de chêne de 3 × 5 × 18 cm (9 kg) ; lanterne de deux plateaux
  Ø 40 cm et 8 fuseaux Ø 4 × 25 cm (11 kg). Rapport 6. Plus tard : paire conique de fonte dans un carter à huile.

<a id="m6"></a>

#### M6. L'embrayage
- **Dans notre plan** : [MO05](01-mecanique.md#mo05).
- **Le mod** : un signal de redstone coupe la transmission (`K/transmission/ClutchBlockEntity.java:16-22`). Instantané, sans usure.
- **Le vrai** : deux plateaux serrés passent C = µ·F·r·(2 faces). Garniture sur fonte : µ = 0,4 `[S12]`. Ou des crabots qui s'emboîtent à l'arrêt. Le
  plus ancien : la **courroie lâche**, que tend un rouleau au bout d'un levier.
- **Calcul** : passer 100 N·m avec µ 0,4, r 10 cm et deux faces demande 1 250 N de serrage : un levier de 1 pour 7 et une main de 200 N (`MAIN`).
- **Écart** : lancer un volant de 12 kJ en un tic prendrait 240 kW. **Verdict** : `reprendre`, avec la main ou un électroaimant au lieu du signal.
- **Chez nous** : **manque**. Aucun rotor ne glisse le long de son arbre. La solution la plus proche : un galet sur un levier qui tend la courroie,
  donc une prise de courroie qui dépend de sa tension (RN41 doit le prévoir).
- **À construire** : levier de frêne de 1 m (1,5 kg), galet de chêne Ø 15 × 12 cm (1,5 kg). Ou deux crabots d'acier Ø 16 × 4 cm (6 kg pièce).

<a id="m7"></a>

#### M7. L'inverseur
- **Dans notre plan** : [MO05](01-mecanique.md#mo05), [MO06](01-mecanique.md#mo06).
- **Le mod** : sous signal, le sens s'inverse (`K/transmission/GearshiftBlockEntity.java:16-22`), d'un coup, à pleine vitesse.
- **Le vrai** : une courroie croisée, ou une roue intercalée. On change de sens à l'arrêt : inverser un volant de 300 kg en 0,05 s casserait tout.
- **Écart** : retourner ce volant en un tic : 490 kW. **Verdict** : `refaire selon la loi`.
- **Chez nous** : existe : courroie croisée (`courroie_use`, accroupi) ou roue de plus entre deux. Manque : passer de l'une à l'autre sans démonter.
- **À construire** : deux courroies, une droite et une croisée, sur trois poulies, celle du milieu calée sur l'arbre et les deux autres folles.

<a id="m8"></a>

#### M8. La chaîne fermée, et la chaîne réglable
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO06](01-mecanique.md#mo06).
- **Le mod** : un boîtier mène le suivant par une chaîne, rapport 1. Le modèle réglable lit un signal de 0 à 15 et donne un rapport de 1,125 à 2
  (`K/chainDrive/ChainGearshiftBlockEntity.java:70-74`).
- **Le vrai** : chaîne à rouleaux, η 96 à 98 % `[S9b]` ; elle ne patine pas, elle casse. Pour changer de rapport : deux **cônes à gradins**.
- **Écart** : 2 à 4 % de perte oubliés, et la casse. **Verdict** : `reprendre` la chaîne, `écarter` le rapport commandé par un signal.
- **Chez nous** : **manque** ; prévu par RN41 (« une sœur de la courroie »).
- **À construire** : deux pignons d'acier Ø 15 × 1,5 cm, chaîne de maillons d'acier de 25 mm de pas. Deux cônes de chêne à cinq gradins, de Ø 20 à
  40 cm et 50 cm de long (26 kg pièce) : on déplace la courroie d'un gradin à l'autre pour changer de vitesse.

<a id="m9"></a>

#### M9. La courroie qui transmet
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md).
- **Le mod** : la courroie sert d'abord de tapis (M10) ; elle transmet aussi la rotation entre ses deux bouts, rapport 1, sans glisser.
- **Le vrai** : loi d'Euler-Eytelwein, T₁/T₂ = e^(µθ) `[S13]`. Cuir sur fonte : µ de 0,25 à 0,6 selon les tables `[S12]` `[S13b]`. Sur un demi-tour,
  le brin tendu tire 2,2 fois plus que le mou (µ 0,25). η : 96 à 98 % à plat, 90 % croisée `[S9b]`.
- **Calcul** : cuir de 10 cm × 5 mm, tendu à 1 000 N : il passe 540 N, soit 5,4 kW à 10 m/s.
- **Chez nous** : existe. `courroies` : deux poulies face à face, 8 m au plus, 1 500 N avant de patiner, droite ou croisée. La prise est une
  constante : la relier à la largeur, à la tension et à l'angle d'enroulement (RN41).
- **Écart** : Create passerait les 1,2 MW du moteur créatif par une courroie, 230 fois ce que tient la nôtre. **Verdict** : `reprendre` (fait).
- **À construire** : courroie de cuir 10 cm × 5 mm × 10 m (4,3 kg), poulies de chêne Ø 60 × 12 cm (12 kg pièce).

<a id="m10"></a>

#### M10. Le tapis roulant
- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21).
- **Le mod** : vitesse = tr/min ÷ 24 en m/s (`K/belt/BeltBlockEntity.java:314`), donc 10,7 m/s à 256 tr/min. Une pile par bloc
  (`BeltInventory.java:95`) : 683 objets par seconde. Il porte bêtes et joueurs. Debout ou couché sur le flanc, il ne porte rien
  (`BeltBlock.java:238-243`). Effort : 0, chargé ou non.
- **Le vrai** : débit Q = ρ·A·v `[S14]`. Vitesse courante 2,5 à 3,5 m/s `[S14b]`. Une bande de 1 m avec 0,1 m² de charge à 3 m/s porte 1 700 t/h.
  Effort = f·m·g sur les rouleaux (f ≈ 0,02, valeur courante non vérifiée) + le poids qui monte.
- **Écart** : 64 blocs de pierre par mètre pèsent 170 t. À 256 tr/min il en passe **1 800 t par seconde**, 3 800 fois la vraie bande d'un mètre. Le
  seul frottement des rouleaux coûterait 350 kW par mètre ; Create demande 0.
- **Verdict** : `refaire selon la loi`.
- **Chez nous** : **manque** ; aucun lot ne le prévoit. Il faut une courroie large qui porte, entraîne par frottement et pèse ce qu'elle porte. Un tas
  de morceaux (`server/src/tas.rs`) et un joueur doivent pouvoir y monter.
- **À construire** : bande de toile caoutchoutée 60 cm × 5 mm × 21 m (57 kg) pour 10 m de long ; un rouleau de pin Ø 10 × 70 cm tous les mètres
  (2,7 kg) ; deux tambours de chêne Ø 40 cm ; bâti de pin. Chargée de 25 kg/m à 1 m/s : 85 W à plat, 820 W si elle monte de 3 m.

<a id="m11"></a>

#### M11. La chaîne porteuse
- **Dans notre plan** : [MO21](03-deplacer-trier-commander.md#mo21), [MO31](04-lever-creuser-batir.md#mo31).
- **Le mod** : une chaîne fait le tour de poteaux jusqu'à 32 blocs ; vitesse = tr/min ÷ 18 en m/s (14 m/s à 256), 20 colis, tri par adresse, et le
  joueur s'y pend avec une clé (`K/chainConveyor/ChainConveyorBlockEntity.java:143-146`, `:101-118`).
- **Le vrai** : le télésiège et le convoyeur aérien ; la flèche du câble dit sa tension : T = p·L² / (8·f).
- **Écart** : à 14 m/s autour d'une poulie de 1,5 m de rayon, la charge subit 14 g. **Verdict** : `refaire selon la loi` : un câble sur pylônes, mû
  par une poulie ; l'adresse se lit, on décroche à la main.
- **Chez nous** : en partie : `shared/src/cables.rs` et `server/src/telesieges.rs` tendent des câbles de 96 m à sièges et cabines. Mais ils **tournent
  tout seuls** : il leur faut un moteur et un câble qui a une tension.
- **À construire** : poulie motrice de fonte Ø 2 m (430 kg), câble d'acier Ø 12 mm (0,55 kg/m), pinces d'acier, contrepoids qui tend le câble.

<a id="m12"></a>

#### M12. Le régulateur de vitesse
- **Dans notre plan** : [MO08](01-mecanique.md#mo08), [MO06](01-mecanique.md#mo06), [MO53](06-grande-industrie.md#mo53).
- **Le mod** : on règle la sortie de −256 à 256 tr/min, sans perte, quelle que soit l'entrée (`K/speedController/SpeedControllerBlockEntity.java:32`).
- **Le vrai** : les **cônes** (M8) pour changer le rapport. Le **régulateur à boules** de Watt pour tenir une vitesse : deux boules s'écartent et
  ferment la vapeur, g/h = ω² (h = 25 cm à 60 tr/min). La **génératrice + moteur**, réglés par le courant (55 à 70 % en tout `[S5]`).
- **Écart** : 100 % de rendement au lieu de 55 à 70. **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. Moteur et génératrice existent et se règlent par l'électronique. Le régulateur à boules **manque** : il faut des pièces
  qui s'écartent par la force centrifuge et tirent un levier (ressort de RN41 et coulisse « Glisse »).
- **À construire** : deux boules de fonte Ø 12 cm (6,5 kg pièce), bras de fer de 35 cm, bague de bronze qui coulisse, tringle vers le robinet.

<a id="m13"></a>

#### M13. La boîte séquencée
- **Dans notre plan** : [MO07](01-mecanique.md#mo07), [MO25](03-deplacer-trier-commander.md#mo25).
- **Le mod** : une liste d'ordres : tourner d'un angle, avancer de tant de mètres, attendre, vitesse ×2, ×1, −1, −2 (`K/transmission/sequencer/`).
- **Le vrai** : la **came** (un tour = un geste), la **croix de Malte** (un quart de tour, puis un arrêt), le moteur à programme.
- **Écart** : arrêt exact en un tic, sans élan. **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. `came` existe (`science/src/exemples.rs`) ; un ordinateur de pièces peut commander un moteur
  (`docs/plan-science/06-informatique.md`). La croix de Malte demande un contact qui pousse puis lâche : **manque**.
- **À construire** : tambour de chêne Ø 40 × 30 cm à chevilles (boîte à musique), une cheville par geste, et des leviers qui lèvent les robinets.

<a id="m14"></a>

#### M14. Le volant
- **Dans notre plan** : [RN41](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08).
- **Le mod** : **décoratif** ; il ne garde aucune énergie.
- **Le vrai** : E = ½·I·ω². Une jante de fonte Ø 1,5 m, section 10 × 10 cm (317 kg), garde **12 kJ** à 120 tr/min : 2 min 40 du travail d'un homme.
- **Écart** : 0 J au lieu de 12 000. **Verdict** : `refaire selon la loi` (fait).
- **Chez nous** : existe : `volant` et l'inertie de chaque `Rotor`. Trop vite, il éclate (`eclater`).
- **À construire** : jante de fonte coulée en deux moitiés (160 kg pièce), six bras, clavettes d'acier. Il passe le point mort d'une machine à vapeur.

<a id="m15"></a>

#### M15. Les jauges et les lunettes
- **Dans notre plan** : [MO08](01-mecanique.md#mo08), [RP51](../plan-realisme-astral/08-savoir-et-progression.md).
- **Le mod** : une jauge de vitesse, une jauge d'effort ; des lunettes montrent vitesse, effort, chaudière, bassin et réservoirs à distance. Seuils
  d'effort à 50, 75 et 100 % (`K/base/IRotate.java:121-129`).
- **Le vrai** : compte-tours à boules ou magnétique ; frein de Prony pour la puissance (un frein serré sur la poulie, et pesé) ; manomètre.
- **Écart** : les nombres sont vus à distance, sans rien mesurer. **Verdict** : `reprendre`, mais **à l'instrument** (décision 8 de la fiche 08).
- **Chez nous** : existe : le multimètre lit tr/min, couples, bars, litres, débit, course (`mesurer`). Manque : la puissance prise à l'arbre.
- **À construire** : frein de Prony : deux mâchoires de chêne, un levier de 1 m, une balance. C'est la leçon de physique la plus claire du jeu.

### 2.2 Les sources de mouvement

<a id="m16"></a>

#### M16. La manivelle et le volant de robinet
- **Dans notre plan** : [RN43](../plan-realisme-astral/04-machines.md).
- **Le mod** : 32 tr/min, 256 SU ; un clic tourne 10 tics et coûte de la faim (`K/crank/HandCrankBlock.java:54-70`). Le volant tourne d'un angle
  choisi, de 1 à 180°.
- **Le vrai** : 75 W sur une journée `[S2]` ; à une main, 54 ± 14 W mesurés `[S2b]` ; à 20 ans, 220 W cinq minutes, 90 W trois heures `[S1]`.
- **Écart** : nul si 1 SU = 0,3 W : c'est l'étalon de la note. **Verdict** : `reprendre` (fait).
- **Chez nous** : existe : `BRAS` = 75 W (`shared/src/usa/machines.rs`), `lancer` et `tourner` (`machine.rs`), `MAIN` = 200 N et `JAMBES` = 60 N·m
  (`engin.rs`). À faire : la fatigue selon la durée (table `[S1]`), au lieu d'une puissance fixe.
- **À construire** : manivelle d'acier, bras de 35 cm, poignée de chêne (2,8 kg). Roue d'écureuil : Ø 4 m × 1 m en chêne (540 kg), où l'on marche : un
  homme de 75 kg y donne 740 à 1 280 N·m.

<a id="m17"></a>

#### M17. La roue à eau
- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [MO46](06-grande-industrie.md#mo46).
- **Le mod** : il compte les cases autour de la roue où l'eau coule dans le bon sens. **Une seule suffit** pour le plein effort : 8 tr/min (petite) ou
  4 (grande) (`K/waterwheel/WaterWheelBlockEntity.java:122-152`, `:223-226`). Ni débit, ni chute, ni profondeur. La lave marche aussi.
- **Le vrai** : avec une chute, P = ρ·g·Q·h·η. Au fil de l'eau, P ≈ 100·A·v³ `[S7]`. Rendements : en dessous 30 à 40 %, de côté 50 à 65 %, en dessus
  50 à 70 % `[S4]`, 85 % pour les meilleures en dessus `[S4b]`. Vitesse : 21/√D tr/min en dessus, 9·v/D au fil de l'eau `[S7]`.
- **Trois valeurs** : 1 m³/s qui tombe d'un mètre porte 9,8 kW ; un courant de 1 m/s porte 0,5 kW/m², de 2 m/s 4 kW/m² `[S4]`.
- **Écart** : juste au fil de l'eau (M1) ; 50 à 90 fois trop faible avec une chute ; et l'eau vient d'un seau sans fin. **Verdict** : `refaire selon
  la loi` : c'est la plus belle machine d'un début de partie.
- **Chez nous** : en partie. Une roue à aubes prend la vitesse de l'eau (`souffle`, `courant_ici`), bornée à 16/27 ; une turbine en conduit rend
  11,7 kW sous 5 m. **Manque la roue à augets** : « rien ne reste dans ce qui tourne » (`science/src/fluides.rs`), donc le poids de l'eau portée, qui
  fait toute la roue en dessus, n'est pas compté. Loi à ajouter à RN42 : couple = Σ m·g·bras. Le débit des rivières vient de RM33.
- **À construire** : roue en dessus Ø 3 m × 1 m, 24 augets, chêne, arbre Ø 40 cm : **800 kg**. Sous 100 L/s et 3 m : 1,8 kW à 12 tr/min. Roue au fil
  de l'eau Ø 2 m × 1 m, 16 aubes de planche : 300 kg, 80 W à 1,39 m/s, 240 W à 2 m/s. Coursier de planches, vanne de garde.

<a id="m18"></a>

#### M18. Le moulin à vent
- **Dans notre plan** : [RN42](../plan-realisme-astral/04-machines.md), [MO09](01-mecanique.md#mo09).
- **Le mod** : on colle au moins 8 voiles ; vitesse = voiles ÷ 8, de 1 à 16 tr/min (`C/bearing/WindmillBearingBlockEntity.java:66-74`). Ni vent, ni
  altitude, ni orientation. Un cadre vide ou un bloc de laine compte autant qu'une toile (`AB:1467-1499`). Sens choisi au clic.
- **Le vrai** : P = ½·ρ·A·v³·Cp, Cp ≤ 16/27 (Betz). Cp : voile crétoise 0,05 à 0,15 ; éolienne de ferme à pales de tôle 0,15 à 0,30 ; éolienne moderne
  0,30 à 0,45 `[S3]`. Un vent de 5 m/s porte 75 W/m² `[S3]`.
- **Calcul** : un moulin de 25 m à Cp 0,15 donne 5,6 kW à 5 m/s et 23 kW à 8 m/s. Une revue prête 18 kW à un moulin de 20 m, sans mesure `[S3b]`.
- **Écart** : 2,4 kW au plus, 2 à 10 fois trop peu, mais **tout le temps**, même dans une cave. **Verdict** : `refaire selon la loi` (fait).
- **Chez nous** : existe : plans `voile` et `moyeu`, `souffle`, `air_ici` donne le vrai vent ; essai à 11 % de rendement. Manque : orienter le moulin,
  l'arrêter (frein), prendre des ris. Une voile reste une planche.
- **À construire** : Ø 12 m, quatre vergues de pin de 6 m (270 kg), 30 m² de toile (15 kg), arbre de chêne Ø 40 cm × 3 m (264 kg), moyeu de fonte.
  1,3 kW à 5 m/s, 5,3 kW à 8 m/s, vers 30 tr/min. Frein : sangle de bois sur le rouet. Cabine sur un pivot de chêne, queue pour l'orienter.

<a id="m19"></a>

#### M19. La chaudière et la machine à vapeur
- **Dans notre plan** : [RN47](../plan-realisme-astral/04-machines.md), [MO08](01-mecanique.md#mo08), [MO07](01-mecanique.md#mo07).
- **Le mod** : le réservoir devient chaudière si une machine s'y colle. Niveau = le plus petit de trois nombres : taille (1 par 4 blocs), eau (10 mB
  par tic et par niveau), chaleur (brûleurs dessous) ; 18 au plus (`F/tank/BoilerData.java:48`, `:161-192`). Le feu vaut 1, le feu « surchauffé » 2
  (`F/tank/BoilerHeaters.java:21-37`). Chaque machine : 1 024 SU par tr/min, 16 à 64 tr/min (`K/steamEngine/PoweredShaftBlockEntity.java:109-126`).
  Sans brûleur, un feu de camp ou de la lave donne 1/8. **Ni pression, ni chauffe, ni explosion.**
- **Le vrai** : évaporer demande 2 258 kJ/kg à 1 bar, 2 014 à 10 bar `[S15]`. Machine simple : 5 % de rendement, 10 % pour une bonne, 15 % au mieux ;
  chaudière et foyer 30 à 60 % ; en tout 1,5 à 3 % `[S5]`. Pression courante : 5 à 10 bar `[S5]`.
- **Écart** : un niveau boit 10 mB par tic, donc **200 kg d'eau par seconde** : 10 000 fois ce que boit une vraie machine de 4,8 kW (72 kg à l'heure,
  à 15 kg de vapeur par kWh, chiffre de mémoire). La bouillir demande 450 MW ; une chaudière pleine, 8 GW. Et Create brûle un charbon en 80 s pour
  cela. Une vraie machine de 4,8 kW brûle 10 à 35 kg de houille par heure, selon sa qualité.
- **Verdict** : `refaire selon la loi` (fait pour l'essentiel).
- **Chez nous** : existe : plans `foyer`, `chaudiere`, `tiroir`, `cylindre`, `came`, `machine_a_vapeur` ; 72 à 81 tr/min à 3 bar ; éclatement ; vrai
  charbon. Manque : le condenseur et la limite de Carnot (RN47), un plan de soupape, la pompe d'alimentation, le régulateur (M12).
- **À construire** : chaudière de tôle d'acier de 6 mm, Ø 60 cm × 1,2 m (133 kg), 200 L d'eau ; cylindre de fonte Ø 15 × 30 cm (36 kg) ; volant
  (M14) ; soupape : bille de bronze et levier lesté ; manomètre à tube de laiton courbé ; verre de niveau ; cheminée de briques de 4 m.

<a id="m20"></a>

#### M20. Le brûleur et ses niveaux de chaleur
- **Dans notre plan** : [MO19](02-travailler-la-matiere.md#mo19), [MO44](06-grande-industrie.md#mo44).
- **Le mod** : un esprit du feu enfermé. Cinq niveaux : éteint, couvant, mourant, vif, surchauffé. Un charbon tient 1 600 tics (80 s), un gâteau
  spécial 3 200 tics en « surchauffe », 10 000 tics au plus (`P/burner/BlazeBurnerBlockEntity.java:50`, `:236-290`).
- **Le vrai** : une combustion. Un kilo de carbone prend 2,7 kg d'oxygène, soit 9,6 m³ d'air (calcul) : sans tirage ni soufflet, pas de grande
  chaleur. La houille vaut 33 MJ/kg dans `docs/plan-science/04-audit.md` et 27 dans `matieres.rs` (`charbon`) : **à accorder**.
- **Écart** : brûler 1 kg de houille en 80 s donnerait 410 kW, sans un souffle d'air. **Verdict** : `écarter` l'esprit, pour le **foyer à soufflet**.
- **Chez nous** : existe : `fluides/fourneau.rs` (feu, air, combustion), plans `reverbere`, `four_souffle`, `soufflerie` (`exemples/fours.rs`). Idée à
  garder : **un seul foyer pour plusieurs usages**, et sa chaleur visible d'un coup d'œil à sa couleur (`rougeoiement`, `matieres.rs`).
- **À construire** : foyer de briques 60 × 60 × 60 cm, murs de 11 cm (275 kg), grille de fonte (15 kg), soufflet de cuir et de pin (8 kg).

<a id="m21"></a>

#### M21. Le sifflet à vapeur
- **Dans notre plan** : [MO86](10-savoir-et-metiers.md#mo86).
- **Le mod** : collé à une chaudière, trois tailles, 0 à 24 demi-tons selon la hauteur empilée, 64 blocs de portée
  (`D/steamWhistle/WhistleBlockEntity.java:56-68`, `:142-145`). Il ne consomme pas de vapeur.
- **Le vrai** : un tuyau d'orgue bouché : f = c / (4·L) `[S16]`. Dans la vapeur c ≈ 480 m/s (ordre de grandeur, non vérifié) : un timbre de 10 cm
  donne 1 200 Hz, de 30 cm 400 Hz. Un jet passe par une fente étroite et perd de la vapeur tant qu'il siffle.
- **Écart** : la note suit bien la longueur, mais la vapeur ne coûte rien. **Verdict** : `reprendre` : un vrai son, tiré d'une vraie forme.
- **Chez nous** : **manque**. Le jet de vapeur existe (`jaillir`, `debit`) et le son suit déjà les membranes ; il manque « un jet sur le bord d'un
  creux fait siffler ce creux ». La même loi fait **la flûte, l'orgue et la sirène d'usine**.
- **À construire** : timbre de laiton Ø 6 × 15 cm, paroi 2 mm (0,6 kg), coupelle et fente de 0,5 mm, robinet à levier, tuyau de 15 mm.

<a id="m22"></a>

#### M22. Le moteur créatif
- **Dans notre plan** : [MO53](06-grande-industrie.md#mo53).
- **Le mod** : 16 384 SU par tr/min, de 1 à 256, de rien (`K/motor/CreativeMotorBlockEntity.java:33`).
- **Verdict** : `écarter`. Remplaçant : notre moteur électrique de pièces (`moteur_leger`, `induit`, `collecteur`), sur pile, dynamo ou ligne. Petits
  moteurs : 75 à 85 % de rendement `[S5]`. **Chez nous** : existe.

### 2.3 Travailler la matière : là où Create triche le plus, et nous aussi

**La même faille partout.** Dans Create, la vitesse de l'arbre fixe la durée ; l'énergie n'est jamais comptée. **Et notre main fait pareil** :
`break_time_attr` (`shared/src/items.rs`) garde la formule de Minecraft (1,5 × dureté ÷ vitesse de l'outil). Une pioche de fer ôte un mètre cube de
pierre en **0,4 s**. C'est 2,65 t de roche, et 350 MW au moins. La foreuse de Create à 256 tr/min n'est pas plus forte. RP34 refuse le poing, mais ne
change pas ces durées. **Conséquence pour le plan** : tant que la main creuse ainsi, aucune foreuse, scie ou meule honnête n'aura d'intérêt. La loi de
travail (RN43, RS27, RM41) doit valoir **pour la main et pour la machine le même jour**.

**Ce que coûte vraiment le travail.** Trois lots disent « source à trouver » (RS27, RM41, RV45). La voici.

| Travail | Énergie | Source | Un bras, 75 W | Une roue, 2,2 kW |
|---|---|---|---|---|
| Forer la roche en frappant | 399 MJ/m³ | `[S18]` | 0,7 L/h | 20 L/h |
| Forer la roche en tournant | 157 MJ/m³ | `[S18]` | 1,7 L/h | 50 L/h |
| Creuser un tunnel aux molettes | 131 MJ/m³ | `[S18]` | 2,1 L/h | 60 L/h |
| Concasser de 1 m à 10 cm | 0,32 kWh/t (1,2 kJ/kg) | Bond, calcul `[S17]` | 230 kg/h | 6,9 t/h |
| Concasser de 1 m à 1 cm | 1,1 kWh/t (4 kJ/kg) | Bond, calcul `[S17]` | 67 kg/h | 2 t/h |
| Pulvériser de 1 cm à 0,1 mm | 13,5 kWh/t (49 kJ/kg) | Bond, calcul `[S17]` | 5,6 kg/h | 160 kg/h |
| Moudre du blé | 74 kJ/kg (20,6 kWh/t) | calcul sur `[S21]` | 3,6 kg/h | 107 kg/h |
| Scier du bois | 0,9 MJ par m² de trait | calcul sur `[S20b]` | 0,3 m²/h | 9 m²/h |
| Laminer du cuivre en feuille de 1 mm | 51 kJ/kg | calcul, 200 MPa de mémoire | 5,3 kg/h | 155 kg/h |
| Labourer | 52 à 142 kJ par m³ de terre | `[S26]` (52 à 142 kPa) | 2 à 5 m³/h | 56 à 150 m³/h |

Loi de Bond : W = 10·Wi·(1/√P − 1/√F), en kWh par tonne, P et F en micromètres. Wi : granite et calcaire 9,9 ; quartz 14,4 ; fer 12,4 ; gravier 18
`[S17]`. **Ce qui manque à la table des matières** (`Matiere`, `science/src/matieres.rs`) pour écrire ces lois : la dureté, le module d'élasticité, la
résistance à la compression et au cisaillement, le frottement, l'indice de Bond, l'énergie de coupe, la viscosité d'une pâte. RD14 apportera la dureté
et la limite d'élasticité **des métaux** ; rien n'est prévu pour la pierre, le bois et la terre. Une dureté de Vickers existe déjà, mais seulement
pour juger un outil (`mord`, `shared/src/outils.rs`).

<a id="m23"></a>

#### M23. Le ventilateur : pousser, aspirer, laver, fumer, fondre
- **Dans notre plan** : [MO19](02-travailler-la-matiere.md#mo19).
- **Le mod** : une colonne d'air d'un bloc de côté, longue de 3 à 20 blocs selon la vitesse (`K/fan/IAirCurrentSource.java:31-38`). Il pousse ou
  aspire objets et êtres, et un mur l'arrête. Placé derrière de l'eau, un feu, de la lave ou un feu des âmes, il lave, fume, fond ou « hante » 16
  objets en 7,5 s, sans que la vitesse y change rien (`K/fan/processing/FanProcessing.java:60-62`). La lave et le feu brûlent qui s'y tient.
- **Le vrai** : P = ½·ρ·A·v³ ÷ η. Un jet faiblit : v ≈ 7·v₀·√A / x `[S22b]`. Ventilateur de 63 cm : 2,5 m³/s, 150 Pa, 0,65 kW `[S22]`.
- **Écart** : souffler, non : Ø 1 m à 5 m/s prend 100 W, et il reste 1,5 m/s à 20 m. Fondre, oui : chauffer ainsi 16 blocs de minerai prend 4,5 GW.
- **Verdict** : `refaire selon la loi`. « Hanter » : `écarter`. Le vrai ventilateur sert à **vanner** (le grain tombe à 7,8 m/s, la paille à moins de
  4,9 `[S22c]`), **sécher**, **aérer une galerie** (RN46) et **attiser un feu**. Laver un minerai se fait à la rampe d'eau, pas au vent.
- **Chez nous** : en partie. Une roue à pales menée dans un conduit pousse l'air (`pale`, `science/src/fluides.rs`) et la soufflerie attise le four.
  Manque : l'air soufflé hors d'un conduit. `air_ici` (`server/src/science.rs`) ne rend que le vent du monde.
- **À construire** : hélice de tôle Ø 1 m, 4 pales de 2 mm (10 kg), gaine de tôle Ø 1 m × 1 m (37 kg), manivelle ou moteur de 150 W. Tarare à vanner :
  caisse de pin 1,5 × 0,6 × 1,2 m (40 kg), 4 palettes de bois Ø 80 cm, deux tamis.

<a id="m24"></a>

#### M24. La foreuse
- **Dans notre plan** : [MO11](02-travailler-la-matiere.md#mo11), [MO35](04-lever-creuser-batir.md#mo35).
- **Le mod** : elle casse le bloc devant elle : 10 pas, de durée dureté ÷ (tr/min ÷ 100) (`K/base/BlockBreakingKineticBlockEntity.java:96-128`,
  `:157`). Pierre : 0,5 s à 256 tr/min, 4,6 s à 16. Obsidienne : 10 s. Ni usure, ni éclats, ni couple. Elle blesse de 1 à 10 selon la vitesse. Un
  générateur de pierre sans fin (eau + lave) est même calculé d'avance (`K/drill/CobbleGenOptimisation.java`) : de la matière créée de rien.
- **Le vrai** : 131 à 399 MJ par m³ (tableau). Un marteau-perforateur (28,5 kg, 69 L/s d'air à 6 bar, 13 kW) fait des trous de 27 à 41 mm `[S19]`.
- **Écart** : 1 m³ en 0,5 s avec 300 W : **un à trois millions de fois** trop fort. À 300 W, il faut 120 à 370 h.
- **Verdict** : `refaire selon la loi`. On ne réduit pas un bloc en poudre : on perce une ligne de trous et on le fend. Dix trous de Ø 20 mm × 20 cm
  coûtent 250 kJ, soit une heure d'un bras, et des coins font sauter **le bloc entier**. La foreuse à câble sert aux puits et aux carottes.
- **Chez nous** : **manque** : RM41 (le trépan, la carotte, l'usure) et RN43 (le couple). Le tas de morceaux existe (`server/src/tas.rs`).
- **À construire** : fleuret d'acier Ø 32 mm × 1 m (6,3 kg), masse de 3 kg, dix coins et vingt aiguilles d'acier (6,4 kg). Foreuse à câble : trépan
  d'acier Ø 8 cm × 2 m (79 kg) pendu à un balancier de chêne de 4 m ; 40 coups par minute de 50 cm : 260 W, **46 cm de granite par heure**.

<a id="m25"></a>

#### M25. La scie, et l'arbre qu'on abat
- **Dans notre plan** : [MO11](02-travailler-la-matiere.md#mo11), [MO35](04-lever-creuser-batir.md#mo35).
- **Le mod** : couchée, elle débite une bille en 6 planches en 0,35 s (256 tr/min) ou 3,3 s (16 tr/min) (`K/saw/SawBlockEntity.java:185-198`). Debout,
  elle abat l'arbre entier, qui tombe en objets (`K/saw/TreeCutter.java:242-278`). Elle coupe aussi la pierre, avec les recettes du tailleur.
- **Le vrai** : 0,9 MJ par m² de trait. Scierie à eau : 3 ch, 36 coups par minute, 2,4 m³ par jour `[S20b]`. Scierie moderne : 44 kWh/m³ `[S20]`.
- **Écart** : 1 m³ de bois (13 kWh à la lame) en 0,35 s : 136 MW, **450 000 fois** trop.
- **Verdict** : `refaire selon la loi`.
- **Chez nous** : la chute de l'arbre existe (`docs/plan-realisme.md`), pas son coût : un tronc de 40 cm demande 110 kJ, soit 25 min à 75 W à la scie.
  La scie mécanique **manque** : RN43 (« travail de sciage : source à trouver » : la voilà).
- **À construire** : lame d'acier 1,8 m × 15 cm × 3 mm (6,4 kg), cadre de chêne de 2 × 1,2 m (65 kg), vilebrequin au bout de l'arbre de la roue à eau,
  chariot de pin sur rails de bois, poussé d'un cran à chaque coup par un cliquet. Plus tard : disque d'acier Ø 60 cm × 4 mm (9 kg).

<a id="m26"></a>

#### M26. La presse
- **Dans notre plan** : [MO15](02-travailler-la-matiere.md#mo15), [MO32](04-lever-creuser-batir.md#mo32).
- **Le mod** : un coup par objet, de 6 s à 0,4 s (`K/press/PressingBehaviour.java:241-246`) : lingot → tôle. Elle tasse aussi 4 ou 9 objets en un
  bloc.
- **Le vrai** : F = σ·A. Écraser d'un coup 1 kg de cuivre en feuille de 1 mm demande 22 MN (2 270 t). On ne le fait donc jamais d'un coup : on
  **lamine**, on **forge** ou on presse à chaud. L'acier très chaud résiste trois fois moins qu'à 788 °C (138 MPa contre 393) `[S31]`. Presse
  hydraulique : F₂ = F₁·(d₂/d₁)².
- **Écart** : 600 W au mieux, 270 J par coup de 0,45 s. Le même kilo demande 51 kJ au laminoir : 190 fois plus.
- **Verdict** : `refaire selon la loi`, en trois machines : laminoir, martinet, presse hydraulique.
- **Chez nous** : en partie. La loi de Pascal marche dans le noyau ; l'enclume frappe et la pièce prend les coups (`server/src/forge.rs`) ; la presse
  à manivelle compte ses watts (`a_la_main`). **Manque** : le métal qui s'étale sous l'effort dans le noyau (RN43 le renvoie au plan de la science).
- **À construire** : laminoir : deux rouleaux d'acier Ø 10 × 30 cm (18,5 kg pièce), bâti de fonte (60 kg), deux vis de serrage, manivelle de 50 cm ;
  1 kg de cuivre en 11 min. Martinet : tête de fonte 20 × 20 × 35 cm (100 kg), manche de chêne de 2,5 m, came à 4 dents, enclume de 300 kg : 290 W à
  un coup par seconde. Cric : pistons d'acier Ø 2 et 20 cm, huile, levier de 1 m : 100 kN pour une main de 200 N.

<a id="m27"></a>

#### M27. Le mélangeur et le bassin
- **Dans notre plan** : [MO17](02-travailler-la-matiere.md#mo17).
- **Le mod** : un fouet descend, tourne et remonte : 2,8 s à 256 tr/min, 4,3 s à 64 ; il exige 30 tr/min
  (`K/mixer/MechanicalMixerBlockEntity.java:126-184`). Le bassin tient 9 sortes d'objets et 2 liquides de 1 000 mB ; une recette dit « chauffé » ou
  « surchauffé ». Cuivre + zinc chauffés = 2 laitons. Du moellon surchauffé donne de la lave.
- **Le vrai** : un alliage se fait **fondu** (cuivre 1 085 °C), avec ses kilos et sa chaleur, et le zinc part en fumée si l'on tarde. Brasser coûte
  peu : P = Np·ρ·N³·D⁵ ; une palette de 30 cm à 60 tr/min dans l'eau prend 2 à 3 W. Une pâte ou un mortier en prend bien plus : sa viscosité décide.
- **Écart** : un lingot de laiton fondu en 3 s ; il y faut 0,5 MJ par kilo (de mémoire), soit 180 kW. **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. Le bain de métaux, la dissolution et les alliages sont calculés (`science/src/chimie.rs`), et le creuset existe
  (`creuset`, `exemples/fours.rs`). **Manque** : brasser. Remuer n'accélère rien, et une pâte ne résiste pas. Aucun lot.
- **À construire** : creuset de graphite Ø 20 × 25 cm (7 kg) ; ringard de fer de 1,5 m. Malaxeur à mortier : cuve d'acier Ø 60 × 60 cm de 2 mm
  (22 kg), arbre Ø 30 mm, 4 palettes, pignon d'angle (M5), manivelle.

<a id="m28"></a>

#### M28. La meule
- **Dans notre plan** : [MO12](02-travailler-la-matiere.md#mo12), [RN43](../plan-realisme-astral/04-machines.md).
- **Le mod** : un objet à la fois, durée ÷ (tr/min ÷ 16) (`K/millstone/MillstoneBlockEntity.java:207-209`). Blé : 7,5 s à 16 tr/min, 0,5 s à 256. Elle
  rend la farine, un peu plus au hasard, et une graine. 246 recettes : fleurs en teinture, os en poudre, gravier en silex.
- **Le vrai** : meules de 1,37 m à 160 tr/min : 10 à 12 boisseaux de blé à l'heure (270 à 330 kg) `[S21]` pour 7,5 ch `[S21b]`, soit **74 kJ/kg**.
  Petit moulin moderne à pierres de 30 cm : 20 kg/h pour 1,1 kW (200 kJ/kg) `[S21c]`.
- **Écart** : 0,5 s à 300 W = 150 J, de quoi moudre **2 g** de blé.
- **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. Le moulin à manivelle compte ses watts (`shared/src/usa/machines.rs`). L'essai `la_meule_compte_ses_joules` (RS27)
  attendait ce 74 kJ/kg. L'arbre qui la mène : RN43. En attendant M5 : une roue à eau couchée sous la meule, sur le même axe, sans engrenage.
- **À construire** : deux meules de granite Ø 1,2 m × 25 cm (750 kg pièce), fer de meule Ø 50 mm, anille de fer, trémie et auget de pin, archure de
  bois. 270 kg/h demandent 5,6 kW : le moulin de M18 par vent de 8 m/s. À bras : deux pierres Ø 45 × 8 cm (34 kg pièce), 3,6 kg/h.

<a id="m29"></a>

#### M29. Les roues de broyage
- **Dans notre plan** : [MO12](02-travailler-la-matiere.md#mo12).
- **Le mod** : deux roues à deux blocs l'une de l'autre, en sens contraires. Elles prennent **toute la pile** : 64 minerais en 3,4 s à 256 tr/min, en
  47 s à 16 (`K/crusher/CrushingWheelControllerBlockEntity.java:118-138`). Un minerai rend 1 minerai broyé, 75 % de chances d'un second : **de la
  matière de rien**. Un objet sans recette est détruit.
- **Le vrai** : loi de Bond (tableau). Broyer ne crée pas de métal ; cela **libère** les grains, et le tri perd moins.
- **Écart** : 170 t de minerai de 1 m à 1 cm = 190 kWh, en 3,4 s : 200 MW pour 1,2 kW, soit **165 000 fois** trop.
- **Verdict** : `refaire selon la loi`, sans minerai doublé : ce que l'on gagne est du rendement au lavage, puis au four.
- **Chez nous** : **manque** dans le noyau (RN43, avec la loi de RS27). Un broyeur à manivelle existe en machine toute faite.
- **À construire** : deux cylindres de fonte Ø 40 × 40 cm (360 kg pièce) menés par deux roues dentées égales, ressorts ou vis de réglage, trémie de
  tôle. Ou le **bocard**, plus ancien : 4 pilons de chêne à sabot de fonte (120 kg pièce), soulevés de 20 cm par un arbre à cames : 235 W et 210 kg/h
  par pilon.

<a id="m30"></a>

#### M30. Le déployeur : une main sans corps
- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26).
- **Le mod** : il fait le geste d'un joueur, clic gauche ou droit, deux blocs devant lui, avec l'objet qu'il tient : 2 500 ÷ (2 × tr/min) tics
  (`K/deployer/DeployerBlockEntity.java:168-170`), soit 0,25 s à 256 tr/min. Il pose, frappe, visse, ponce, trait, nourrit.
- **Le vrai** : aucune machine ne fait tout. On bâtit un geste : came + coulisse + outil.
- **Écart** : sans équivalent réel. **Verdict** : `écarter` la main universelle (règle 1), garder la came.
- **Chez nous** : en partie : `came`, poussoirs (`server/src/signal.rs`). **À surveiller** : notre `lanceur.rs` a le même défaut : il se sert seul de
  l'objet qu'on lui met, sans ressort ni énergie.
- **À construire** : came de chêne Ø 30 cm, glissière de bronze, ressort de rappel (RN41), outil au bout : poinçon, burin, pince.

<a id="m31"></a>

#### M31. Le bras mécanique
- **Dans notre plan** : [MO26](03-deplacer-trier-commander.md#mo26).
- **Le mod** : il porte une pile entière d'un poste à un autre, à 5 blocs au plus ; un trajet dure 1 024 ÷ tr/min tics, 0,2 s à 256
  (`K/mechanicalArm/ArmBlockEntity.java:199`). Trois façons de choisir : chacun son tour, chacun son tour strict, le premier d'abord. Il ignore masse
  et murs.
- **Le vrai** : un petit robot d'usine : 55 kg, il porte 11 kg à 90 cm et prend 1,3 kVA `[S28]`. À l'épaule : 98 N·m.
- **Écart** : 64 pierres font 170 t.
- **Verdict** : `refaire selon la loi` : ce sera l'aboutissement de l'âge électrique, et un très bel objet.
- **Chez nous** : **manque**. Les moteurs, l'électronique et l'ordinateur existent ; il faut des **charnières** entre pièces d'un même engin (un bras
  articulé), des réducteurs (RN41), un capteur d'angle et une pince. Aucun lot.
- **À construire** : six moteurs à réducteur (3 kg pièce), tubes d'acier, pince à vis ; 55 kg en tout. Avant lui : la grue (M45), la trémie.

<a id="m32"></a>

#### M32. L'assembleur mécanique (la table de fabrication automatique)
- **Dans notre plan** : [MO29](03-deplacer-trier-commander.md#mo29).
- **Le mod** : une grille de boîtiers, un par case de la recette ; les objets sautent de boîtier en boîtier : 1 000 ÷ tr/min tics par saut, 2 000 ÷
  tr/min pour finir (`K/crafter/MechanicalCrafterBlockEntity.java:248-252`).
- **Verdict** : `écarter` : c'est une grille de recettes (règles 2 et 4). Remplaçant : notre **atelier automatique** (`docs/plan-postes.md`), qui
  refait en série ce que l'on a monté une fois de ses mains. Manque : qu'il prenne son effort à un arbre ou à un moteur (RN43).

<a id="m33"></a>

#### M33. L'assemblage séquencé
- **Dans notre plan** : [MO29](03-deplacer-trier-commander.md#mo29).
- **Le mod** : un objet passe une ou plusieurs fois devant trois postes (poser, remplir, presser). Le mécanisme de précision : trois pièces posées,
  cinq tours, puis **un tirage au sort** : 80 % de bonnes pièces, sinon un rebut (`P/sequenced/SequencedAssemblyRecipe.java:54`, `:132-144`).
- **Le vrai** : la chaîne d'assemblage, et le rebut qui vient des **cotes** : une pièce hors tolérance ne s'emboîte pas.
- **Écart** : 20 % de rebut sans cause. **Verdict** : `refaire selon la loi` : garder les postes le long d'un tapis, mesurer au lieu de tirer au sort.
- **Chez nous** : en partie : un schéma se monte pièce par pièce. Manque : des postes qui se partagent un schéma sur un tapis (M10).
- **À construire** : établi de chêne à gabarits, calibre « entre / n'entre pas » d'acier pour trier les pièces.

<a id="m34"></a>

#### M34. Le plateau tournant
- **Dans notre plan** : [RN43](../plan-realisme-astral/04-machines.md), [MO29](03-deplacer-trier-commander.md#mo29).
- **Le mod** : il fait tourner ce qui s'y tient, à la vitesse de l'arbre, sans jamais l'éjecter.
- **Le vrai** : on glisse quand ω²·r > µ·g. À 1 m du centre et µ 0,5 : au-delà de 21 tr/min. À 256 tr/min, on subirait 73 g.
- **Écart** : 73 g ignorés. **Verdict** : `refaire selon la loi`. Ses vrais usages : **tour de potier**, plaque tournante de chemin de fer, manège.
- **Chez nous** : en partie. La pièce tourne, mais ce qui repose dessus ne la suit pas (RN44, `la_plateforme_porte_un_joueur`). Tourner le bois :
  RN43.
- **À construire** : volant de pierre Ø 80 × 8 cm (107 kg) lancé du pied, arbre de chêne, girelle Ø 35 cm.

<a id="m35"></a>

#### M35. L'éjecteur à poids
- **Dans notre plan** : [MO33](04-lever-creuser-batir.md#mo33).
- **Le mod** : il lance une pile, une bête ou un joueur à 32 blocs au plus. Il s'arme en distance × 256 ÷ tr/min tics : 1,6 s pour 32 blocs à
  256 tr/min, 26 s à 16 (`content/logistics/depot/EjectorBlockEntity.java:509-520`). Il ouvre les ailes de qui en porte.
- **Le vrai** : E = m·g·R/2 à 45°. Pour 32 m : 17,7 m/s, 157 J par kilo. Un joueur : 12 kJ, et **16 g** si la poussée dure un mètre.
- **Écart** : un joueur lancé en 1,6 s : 7,4 kW pour 150 W, 50 fois trop. **Verdict** : `refaire selon la loi` : ressort ou trébuchet.
- **Chez nous** : **manque** : ressort (RN41), bras qui lâche sa charge. Le vol libre d'un corps existe (`engin.rs`).
- **À construire** : trébuchet : verge de chêne de 4 m (100 kg), contrepoids de pierre de 500 kg, fronde : 20 kg lancés à 50 m.

### 2.4 Les fluides

<a id="m36"></a>

#### M36. Les tuyaux et la pompe
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md).
- **Le mod** : la pompe donne une « pression » égale à sa vitesse, partagée entre les branches, sur 16 tuyaux de chaque côté
  (`F/pump/PumpBlockEntity.java:207-224`). Le débit vaut pression ÷ 2 en mB par tic (`F/FluidNetwork.java:80`) : 0,16 m³/s à 16 tr/min, **2,56 m³/s**
  à 256. Ni hauteur, ni frottement, ni longueur. Deux liquides qui se rencontrent cassent le tuyau ou font de la pierre.
- **Le vrai** : ΔP = f·(L/D)·½·ρ·v² (Darcy-Weisbach) + ρ·g·h. Aspirer : 10,4 m au plus, 6,5 m en pratique `[S6]`. 6 L/s dans un tuyau de 80 mm perdent
  2 m par 100 m `[S6]`. Une bonne pompe centrifuge : 70 % `[S6]`.
- **Écart** : monter 2,56 m³/s de 10 m prend 251 kW ; Create en prend 0,3 : **840 fois** trop peu.
- **Verdict** : `refaire selon la loi` (fait).
- **Chez nous** : existe : `darcy`, `idelchik`, `debit` (`science/src/fluides.rs`) ; 541 kg/s trouvés pour 536 calculés ; pompe à piston (`pompe`), à
  pales (`pale`) ; clapet. Manque : l'essai des 10 m d'aspiration (RN48), la pompe à bras (RN45), des coudes et des tés fins.
- **À construire** : tuyau d'acier Ø 60/50 mm (6,8 kg/m) ; pompe : corps de fonte Ø 10 × 30 cm, piston de bronze, deux clapets. 2 L/s à 10 m : 330 W.

<a id="m37"></a>

#### M37. La vanne, le clapet et le tuyau à filtre
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md), [MO24](03-deplacer-trier-commander.md#mo24).
- **Le mod** : la vanne s'ouvre quand son arbre tourne (20 tics à 16 tr/min), et reste toute ouverte ou toute fermée
  (`F/pipes/valve/FluidValveBlockEntity.java:36-66`). Le tuyau « intelligent » ne laisse passer qu'un liquide choisi.
- **Le vrai** : une vanne à moitié ouverte fait perdre de la pression : ΔP = K·½ρv². Aucun tuyau ne trie deux liquides : on décante ou on distille.
- **Écart** : tout ou rien. **Verdict** : la vanne : `reprendre`, avec ses positions du milieu ; le filtre : `écarter`, pour un décanteur.
- **Chez nous** : existe : `robinet` (58 kg/s), `clapet` (479 kg/s dans un sens, 0,03 dans l'autre). La vanne à volet : RN45.
- **À construire** : corps de bronze Ø 50 mm (4 kg), boisseau percé, volant de fonte Ø 20 cm. Un arbre peut le tourner : pignon et roue (M4).

<a id="m38"></a>

#### M38. Le réservoir
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md).
- **Le mod** : jusqu'à 3 × 3 × 32 blocs, 8 seaux par bloc : **2 304 m³ d'eau dans 288 m³** (`G/CFluids.java:9-10`). Ni poids, ni pression.
- **Le vrai** : p = ρ·g·h : 32 m d'eau pressent à 3,1 bar. Tôle : e = p·D / (2σ), soit 4 mm d'acier pour Ø 3 m (120 MPa, notre choix).
- **Écart** : 8 fois trop d'eau. **Verdict** : `refaire selon la loi` (fait).
- **Chez nous** : existe : `cuve`, la pression (97 843 Pa sous 10 m d'eau), la cuve qui crève (`crever`). Manque : le sol qui porte la charge.
- **À construire** : cuve d'acier de 1 m³ en tôle de 3 mm (141 kg, et 1 t d'eau), sur quatre poteaux de chêne de 15 × 15 cm ; niveau à tube de verre.

<a id="m39"></a>

#### M39. Le tuyau déroulant
- **Dans notre plan** : [MO48](06-grande-industrie.md#mo48), [MO54](06-grande-industrie.md#mo54), [RN45](../plan-realisme-astral/04-machines.md).
- **Le mod** : un tuyau descend de tr/min ÷ 512 m par tic, jusqu'à 128 m, et vide ou remplit un lac. Au-delà de 10 000 blocs, la source est sans fin
  (`F/transfer/FluidManipulationBehaviour.java:54`, `G/CFluids.java:14-15`).
- **Le vrai** : on n'aspire pas à plus de 10 m : la pompe se met **au fond**. À 2 L/s, 10 000 m³ prennent 58 jours.
- **Écart** : un lac de 10 000 m³ devient sans fond. **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie : l'eau du monde se compte au litre (`science/src/nappe.rs`, `server/src/eaux.rs`). **Manque** : un tuyau souple, qui
  pend, s'enroule et se branche. Aucun lot.
- **À construire** : tuyau de caoutchouc Ø 60/50 mm × 10 m (8 kg, et 20 kg d'eau), crépine de cuivre percé, touret de chêne Ø 40 cm, raccords.

<a id="m40"></a>

#### M40. Le bec et l'égouttoir
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md), [MO14](02-travailler-la-matiere.md#mo14).
- **Le mod** : le bec remplit un objet en 1 s (`F/spout/SpoutBlockEntity.java:47`), l'égouttoir le vide en 1 s. Sans effort. Avec un autre mod, il
  coule aussi le métal dans un moule (`G/CRecipes.java`).
- **Le vrai** : Torricelli : v = √(2gh). Sous 1 m d'eau, un trou de 5 cm donne 5 L/s : 2 s pour un seau de 10 L, 3 min pour 1 m³.
- **Écart** : 1 m³ en 1 s, 200 fois ce trou. **Verdict** : `refaire selon la loi` (fait). **Chez nous** : existe : `jaillir`, `verser`, la coulée en
  moule (`coulee`, `exemples/fours.rs`).
- **À construire** : robinet de bronze sous une cuve, entonnoir de tôle ; pour le métal, une poche de fer garnie d'argile et une rigole de sable.

<a id="m41"></a>

#### M41. Le tuyau ouvert
- **Dans notre plan** : [RN45](../plan-realisme-astral/04-machines.md).
- **Le mod** : il pose un bloc de liquide devant lui ; l'eau éteint ce qui brûle, la lave enflamme, le lait guérit, le thé et les potions agissent
  (`F/OpenEndedPipe.java:111-166`).
- **Le vrai** : un jet monte à h = v²/2g et porte à v²/g au plus. Il refroidit ce qu'il touche : 2,6 MJ par kilo d'eau vaporisée.
- **Écart** : une tonne d'eau posée d'un coup. **Verdict** : l'eau : `reprendre` ; les potions dans les tuyaux : `écarter`.
- **Chez nous** : en partie : l'eau sort en jet et mouille pour de bon (`deverser`, `server/src/science.rs`). À vérifier : éteint-il un feu ?
- **À construire** : lance de cuivre (buse de 12 mm), tuyau souple (M39), pompe à bras à deux pistons : la **pompe à incendie** du XVIIIᵉ siècle.

### 2.5 Les engins assemblés

<a id="m42"></a>

#### M42. Assembler : colle, châssis, limites, et la masse absente
- **Dans notre plan** : [MO09](01-mecanique.md#mo09).
- **Le mod** : d'un point, on prend de proche en proche les blocs collés, jusqu'à 2 048 (`C/Contraption.java:236-257`, `:438-441`). Ils deviennent
  **un seul objet**, puis retournent dans la grille à l'arrêt. La colle tient tout, à l'infini. Le châssis attrape 1 à 16 blocs. Certains blocs
  refusent de bouger. **La masse n'existe nulle part.**
- **Le vrai** : F = m·a. Une bonne colle à bois tient 17 à 28 MPa `[S25]` : 1 m² bien collé porterait 1 700 t, mais le bois casse avant. Un boulon M12
  tient 54 kN (acier de classe 8.8, de mémoire).
- **Écart** : 2 048 pierres (5 400 t) levées à 9,8 m/s prennent 520 MW, et 0,3 kW chez Create : **1,7 million de fois** moins. **Verdict** : `refaire
  selon la loi` (fait).
- **Chez nous** : existe : la clé détache ce qui se tient, 1 200 pièces au plus (`GRAND`, `detacher`, `server/src/engins.rs`), avec masse, centre et
  inertie (`science/src/analyse.rs`). Un effort trop fort ouvre le châssis au plus faible (`plus_charge`, `trier`, `engin/casse.rs`). Seuls quelques
  blocs du monde embarquent (`embarque`). Manque : des **liaisons** qui se choisissent (corde, clou, boulon, rivet, soudure), chacune avec sa force.
- **À construire** : châssis de chêne de 15 × 15 cm (16 kg/m), boulons d'acier M12 × 30 cm (0,3 kg), cornières de fer.

<a id="m43"></a>

#### M43. Le roulement et le roulement d'horloge
- **Dans notre plan** : [MO09](01-mecanique.md#mo09), [MO84](10-savoir-et-metiers.md#mo84).
- **Le mod** : il fait tourner n'importe quel assemblage à la vitesse de l'arbre, quelle que soit sa charge
  (`C/bearing/MechanicalBearingBlockEntity.java:142-151`), puis le remet droit. La version horloge suit l'heure du monde avec deux aiguilles
  (`C/bearing/ClockworkBearingBlockEntity.java:147-204`).
- **Le vrai** : C = I·α. 1 000 t longues de 10 m à 256 tr/min portent 3 GJ. Horloge : poids, échappement, balancier (T = 2π·√(L/g), 2 s pour 1 m).
- **Écart** : à 300 W, lancer cette masse prendrait 115 jours. **Verdict** : `refaire selon la loi` (fait pour tourner).
- **Chez nous** : en partie. Tout ce qui est fixé à un arbre tourne avec son inertie (`Rotor`). Manque : un engin qui **pivote sur un socle** (grue,
  pont tournant, aiguille de gare) et l'**échappement** : un contact qui retient puis lâche une dent (comme la croix de Malte, M13).
- **À construire** : pivot d'acier Ø 10 cm sur crapaudine de bronze, couronne de galets de fonte. Horloge : poids de 10 kg, tambour, roues de laiton,
  ancre d'acier, balancier de 1 m.

<a id="m44"></a>

#### M44. Le piston
- **Dans notre plan** : [MO32](04-lever-creuser-batir.md#mo32), [MO03](01-mecanique.md#mo03).
- **Le mod** : 64 perches au plus, 16 blocs poussés, 9,8 m/s au plus (`C/piston/LinearActuatorBlockEntity.java:339-346`). La gluante tire aussi.
- **Le vrai** : vérin : F = p·A ; Ø 20 cm sous 20 bar pousse 63 kN et boit 31 L par mètre. Vis de 8 cm au pas de 1 cm : une main de 200 N à 50 cm
  pousse 19 kN (η 0,3). Flambage d'Euler : F = π²·E·I / L², E = 200 GPa pour l'acier `[S12b]`. Une tige d'acier Ø 8 cm porte 40 kN sur 10 m, mais
  **1 kN** sur 64 m.
- **Écart** : pousser 16 pierres à 9,8 m/s (frottement 0,6) : 2,4 MW pour 300 W, 8 000 fois trop. **Verdict** : `refaire selon la loi`.
- **Chez nous** : en partie. Pistons et cylindres (`Forme::Coulisse`, `course`) et la presse hydraulique marchent. Le poussoir paie poids × hauteur
  (`effort_du_poussoir`), mais une tringle lui donne encore 1 kW gratuit (RN44, décision 3). **Manque** : la **vis et son écrou**, la **crémaillère**
  (RN41 n'en parle pas) et le flambage.
- **À construire** : vérin : cylindre d'acier Ø 22/20 cm × 2 m (104 kg), tige Ø 8 cm (79 kg), 63 L d'huile, pompe à main. Cric à vis : vis d'acier Ø 5
  × 50 cm (7,7 kg), écrou de bronze.

<a id="m45"></a>

#### M45. La poulie à corde : treuil, palan, grue
- **Dans notre plan** : [RN44](../plan-realisme-astral/04-machines.md).
- **Le mod** : une corde de 384 blocs, sortie de rien, descend et remonte un assemblage à tr/min ÷ 512 m par tic (`C/pulley/PulleyBlockEntity.java`).
  Effort : 4, qu'on lève un bloc ou deux mille. Plusieurs poulies peuvent tenir le même assemblage.
- **Le vrai** : palan à n brins : F = m·g / (n·ηⁿ), η ≈ 0,95 par poulie `[S24c]`. Chanvre de Manille de 24 mm : rompt à 4,6 t, on y pend 380 kg
  `[S24]`. Câble d'acier de 12 mm : 91 kN, on y pend 1,85 t `[S24b]`.
- **Écart** : 10 t levées de 10 m à 300 W prennent 55 min, pas 1 s.
- **Verdict** : `refaire selon la loi`. C'est **le manque le plus gênant** : un bloc de pierre pèse 2,65 t et un corps en porte 60 kg.
- **Chez nous** : **manque** : RN44, qui attend RN41. La corde existe entre deux grimpeurs (`server/src/cordee.rs`) et les câbles se dessinent
  (`shared/src/cables.rs`). Loi à écrire : une corde tendue qui s'enroule sur un tambour, glisse sur une poulie (Euler, M9), casse à sa vraie force.
  Ne pas oublier le **cliquet** : sans lui, tout retombe.
- **À construire** : mât de chêne 25 × 25 cm × 4 m (175 kg), flèche 20 × 20 cm × 5 m (140 kg), tambour Ø 30 × 60 cm (30 kg), manivelle de 35 cm, roues
  1:5, palan à 4 brins, 30 m de corde de 24 mm (12 kg), crochet, cliquet de fer : **660 kg avec une seule main**. Roue d'écureuil de 4 m sur le même
  tambour : 500 à 870 kg sans palan.

<a id="m46"></a>

#### M46. L'ascenseur
- **Dans notre plan** : [MO34](04-lever-creuser-batir.md#mo34).
- **Le mod** : une cabine pendue à une poulie, 20 m/s à 256 tr/min, accélération de 3 à 7 m/s², freinage calculé pour tomber juste
  (`C/elevator/ElevatorPulleyBlockEntity.java:164-189`). Un contact par étage porte un nom court et un nom long ; on appelle la cabine de chaque
  palier ; les portes du palier s'ouvrent. Elle traverse les murs et ne pèse rien.
- **Le vrai** : P = (m cabine + charge − contrepoids)·g·v / η. Cabine de 1 t, 630 kg de gens, contrepoids de 1 315 kg (cabine + la moitié de la charge
  `[S23]`), 1 m/s : 3,9 kW.
- **Écart** : à 20 m/s, 77 kW pour 300 W : 260 fois trop. **Verdict** : `refaire selon la loi`, avec ses noms d'étages.
- **Chez nous** : **à corriger**. Notre ascenseur **téléporte** le joueur d'une cabine à l'autre, 48 blocs plus haut, sans énergie
  (`prendre_l_ascenseur`, `server/src/gens.rs`) : contraire à la règle 3. Un pont qui avance porte déjà ceux qui s'y tiennent ; il manque le câble,
  les guides et le frein : RN44.
- **À construire** : cabine de pin à cadre de fer (360 kg), deux guides de chêne, câble d'acier de 12 mm × 30 m (17 kg), contrepoids de fonte (430 kg
  par gueuse), moteur de 4 kW ou treuil, **parachute** : deux mâchoires d'acier qu'un ressort serre sur les guides si le câble casse.

<a id="m47"></a>

#### M47. Le portique
- **Dans notre plan** : [MO03](01-mecanique.md#mo03), [MO26](03-deplacer-trier-commander.md#mo26), [MO36](04-lever-creuser-batir.md#mo36).
- **Le mod** : un arbre cranté porte un chariot qui avance à tr/min ÷ 512 m par tic (`K/gantry/GantryShaftBlockEntity.java:103-108`). Sous signal,
  l'arbre transmet sa rotation au chariot au lieu de le pousser : on empile ainsi deux axes. Il se défait s'il heurte quelque chose.
- **Le vrai** : pignon et crémaillère, v = ω·r ; ou vis et écrou, v = pas × tours. C'est le **pont roulant**, le tour, l'imprimante 3D.
- **Écart** : la charge ne compte pas. **Verdict** : `reprendre`, avec elle.
- **Chez nous** : **manque** : ni crémaillère ni vis (voir M44).
- **À construire** : crémaillère de fonte par tronçons de 50 cm (4 kg), pignon Ø 10 cm, chariot à quatre galets de fonte, deux rails d'acier.

<a id="m48"></a>

#### M48. Les chariots assemblés et l'attelage
- **Dans notre plan** : [MO38](05-rails-et-trains.md#mo38), [MO30](04-lever-creuser-batir.md#mo30).
- **Le mod** : un wagonnet porte un assemblage de 2 048 blocs, avec trois façons de tourner. Deux wagonnets s'attellent jusqu'à 32 blocs par une barre
  qui corrige leur place d'au plus 1,75 bloc par tic (`C/minecart/CouplingPhysics.java:43-97`).
- **Le vrai** : le poids écrase l'essieu et le rail ; l'attelage travaille en traction, et un effort trop fort l'arrache.
- **Chez nous** : en partie. Rails qui prennent de vrais watts (`server/src/rails.rs`), wagons (`wagons.rs`), engins à roues dessinées. Manque :
  l'engin dessiné guidé par le rail, et l'attelage : RN55.
- **Écart** : 2 700 t par essieu ; un vrai rail en porte une vingtaine (de mémoire). **Verdict** : `refaire selon la loi`.
- **À construire** : deux essieux d'acier Ø 60 mm, quatre roues de fonte Ø 40 cm à boudin (27 kg), châssis de chêne, crochet et maillon d'acier.

<a id="m49"></a>

#### M49. Les collisions
- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30).
- **Le mod** : seul un assemblage qui **avance** sent le terrain, et il s'arrête net ; ceux qui tournent et les ascenseurs passent à travers
  (`C/AbstractContraptionEntity.java:128-130`). Les êtres sont portés ou poussés, **jamais écrasés**. Seuls les trains blessent
  (`C/ContraptionCollider.java:428-484`).
- **Le vrai** : E = ½·m·v². 10 t à 10 m/s : 500 kJ. S'arrêter de 20 m/s en un mètre : 20 g.
- **Chez nous** : existe contre le sol et les murs : `Choc` et `engin/casse.rs` : une charrette se brise à 30 m/s. **Manque** : deux engins qui se
  heurtent, et le danger d'une charge qui descend sur quelqu'un. À faire avec RN44.
- **Écart** : aucun dégât, sauf par un train. **Verdict** : `refaire selon la loi` (à moitié fait).

<a id="m50"></a>

#### M50. L'interface portable : le quai de chargement
- **Dans notre plan** : [MO30](04-lever-creuser-batir.md#mo30), [MO22](03-deplacer-trier-commander.md#mo22).
- **Le mod** : deux blocs se font face à moins de 2 blocs ; l'engin s'arrête, échange objets et liquides, et repart 60 tics après
  (`G/CLogistics.java:9`).
- **Le vrai** : une trémie qui s'ouvre sur un wagon, un quai à la bonne hauteur, un raccord de tuyau à verrou.
- **Écart** : le transfert ne coûte ni temps ni effort. **Verdict** : `refaire selon la loi`, avec son arrêt et son départ automatiques.
- **Chez nous** : en partie : trémie de 200 kg, tas, brouette. Manque : verser d'une trémie dans un engin, et brancher un tuyau sur un engin.
- **À construire** : trémie de tôle de 2 mm, 1 m³ (75 kg), trappe à levier ; raccord de bronze à deux crochets et joint de cuir.

<a id="m51"></a>

#### M51. La foreuse et la scie mobiles
- **Dans notre plan** : [MO35](04-lever-creuser-batir.md#mo35).
- **Le mod** : fixées à un engin, elles creusent ou abattent en avançant ; l'engin attend que le bloc cède
  (`K/base/BlockBreakingMovementBehaviour.java:50`).
- **Le vrai** : le tunnelier. Ø 3 m dans une roche dure (131 MJ/m³) : 926 MJ par mètre, soit **50 min par mètre** avec 300 kW.
- **Écart** : neuf foreuses percent 3 × 3 m à 2 m/s : 2,4 GW pour 2,7 kW. **Verdict** : `refaire selon la loi`, en fin d'âge industriel. **Chez
  nous** : **manque** (RM41, RN43, puis un engin qui porte l'outil).
- **À construire** : tête d'acier Ø 3 m à 20 molettes de Ø 30 cm, vérins qui poussent sur les parois, vis à déblais, moteur de 300 kW.

<a id="m52"></a>

#### M52. La moissonneuse
- **Dans notre plan** : [MO35](04-lever-creuser-batir.md#mo35), [MO80](09-cuisine-et-vivant.md#mo80).
- **Le mod** : elle récolte ce qui est mûr et replante (une graine de moins), coupe aussi cannes et feuillages, sans effort
  (`C/actors/harvester/HarvesterMovementBehaviour.java:65-104`).
- **Le vrai** : la barre de coupe : des dents mues par les roues de l'engin. Je n'ai pas trouvé de bonne valeur de l'effort de coupe.
- **Écart** : aucun effort. **Verdict** : `refaire selon la loi`.
- **Chez nous** : **manque**, et aucun lot ne la prévoit. Les champs sont vrais (`recolter_champ`, `server/src/terroir.rs`), mais seule la main
  récolte. Il faut « couper des tiges » dans la loi de travail. Les roues, la bielle et l'engin existent.
- **À construire** : deux roues de fer Ø 90 cm, barre de coupe de 1,5 m à 20 lames d'acier, bielle, rabatteur de quatre lattes ; 250 kg, un cheval.

<a id="m53"></a>

#### M53. La charrue
- **Dans notre plan** : [MO80](09-cuisine-et-vivant.md#mo80), [RV45](../plan-realisme-astral/06-vivant.md).
- **Le mod** : elle laboure comme une houe, arrache herbes, rails et neige, et jette les êtres de côté
  (`C/actors/plough/PloughMovementBehaviour.java:50-71`).
- **Le vrai** : effort = résistance × section : 52 à 142 kPa `[S26]`. Un soc de 30 × 20 cm : 3,1 à 8,5 kN ; de 15 × 10 cm : 0,8 à 2,1 kN. Un cheval
  lourd tire 0,5 à 1 kN à 1 m/s, un bœuf 0,6 à 0,8 kN `[S1]` : un petit soc pour deux bêtes, un grand pour six.
- **Écart** : aucun effort. **Verdict** : `refaire selon la loi`.
- **Chez nous** : prévu : RV45, qui attendait « la force de trait d'un cheval et d'un bœuf » : la voilà.
- **À construire** : soc d'acier 30 × 15 × 0,8 cm (2,8 kg), coutre, versoir de chêne garni de fer, âge de chêne de 2,5 m (18 kg), mancherons (45 kg).

<a id="m54"></a>

#### M54. Le rouleau
- **Dans notre plan** : [MO35](04-lever-creuser-batir.md#mo35).
- **Le mod** : il ôte le sol et le remplace par un autre en roulant ; trois façons (niveler, combler droit, combler large), 12 blocs de remblai au
  plus, des demi-dalles dans les pentes (`C/actors/roller/RollerMovementBehaviour.java:101-182`). La moitié de ce qu'il ôte est perdue.
- **Le vrai** : un rouleau **tasse** : compte le poids par largeur. Rouleau moderne : 9,5 t, 97 kW, 28 kg par cm `[S27]` ; de pierre, Ø 60 cm : 7,5 kg
  par cm.
- **Écart** : aucun poids. **Verdict** : `refaire selon la loi` : niveler, apporter, tasser sont trois travaux.
- **Chez nous** : **manque** : le sol n'a pas de tassement. Aucun lot. Ce serait utile : une route roule mieux, une terre tassée boit moins.
- **À construire** : rouleau de granite Ø 60 cm × 1 m (750 kg), axe d'acier, cadre de chêne, deux bœufs.

<a id="m55"></a>

#### M55. La machine qui bâtit d'après un schéma
- **Dans notre plan** : [MO36](04-lever-creuser-batir.md#mo36).
- **Le mod** : un déployeur monté sur un engin pose un schéma bloc par bloc en puisant dans les coffres de l'engin
  (`K/deployer/DeployerMovementBehaviour.java:124-172`). Le canon à schéma tire un bloc toutes les 10 tics (`G/CSchematics.java`).
- **Le vrai** : un maçon pose 250 à 600 briques par jour ; un robot maçon, 200 à 250 par heure `[S30]`. L'imprimante à béton avance sur un portique.
- **Écart** : le canon pose 5 t par seconde. **Verdict** : le canon : `écarter` ; le robot : `refaire selon la loi` : portique (M47), bras (M31).
- **Chez nous** : en partie : schémas et fantômes existent, et l'atelier automatique refait un modèle. Poser dehors, en grand : aucun lot.
- **À construire** : portique de 6 × 4 m sur rails, trémie de mortier de 200 kg, vis de dosage, trois moteurs de 500 W, un ordinateur de pièces.

<a id="m56"></a>

#### M56. Le siège, et les commandes de l'engin
- **Dans notre plan** : [MO25](03-deplacer-trier-commander.md#mo25).
- **Le mod** : un siège porte un joueur ou une bête, amortit une chute de moitié. Un tableau de bord allume ou coupe une famille d'outils (toutes les
  foreuses, toutes les scies) ou choisit l'étage.
- **Le vrai** : un crabot par outil (M6), un interrupteur par moteur.
- **Verdict** : `reprendre` l'idée : **un tableau de bord qui nomme ses leviers**.
- **Chez nous** : en partie : on s'assied sur un engin et l'on tient ses commandes (`server/src/engins.rs`). Manque : la bête, et le nom des leviers.
- **À construire** : siège de chêne (8 kg) à ressorts ou à coussin de crin ; planche de pin à étiquettes, leviers de fer, interrupteurs de laiton.

### 2.6 L'équipement

<a id="m57"></a>

#### M57. Le réservoir dorsal et la plongée
- **Dans notre plan** : [MO60](07-vehicules.md#mo60).
- **Le mod** : 900 s d'air, **quelle que soit la profondeur**. Un arbre le remplit : 13 min à 16 tr/min, 9 s à 256
  (`E/armor/BacktankBlockEntity.java`, `G/CEquipment.java:11`). Le casque donne l'air, les bottes font couler et marcher au fond. La version noire
  plonge dans la lave. L'air remplace aussi l'usure des outils.
- **Le vrai** : 12 L à 200 bar = 2 400 L. On respire 20 L/min en surface, le double à 10 m `[S29]` : 120, 60, 40 et 30 min à 0, 10, 20 et 30 m.
  Comprimer cet air demande 1,3 MJ au moins : 72 min à 300 W, 7 h d'un bras.
- **Écart** : rempli 500 fois trop vite (9 s), et la profondeur ne compte pas. **Verdict** : `refaire selon la loi` ; la lave : `écarter`.
- **Chez nous** : **manque**, aucun lot. Mais un caisson ouvert dessous garde déjà son air sous la mer (`docs/plan-realisme.md`) : **la cloche de
  plongée est presque faite**. Il faut qu'un corps y respire l'air du caisson, et qu'on lui en envoie par un tuyau. Puis : la pression sur le corps.
- **À construire** : cloche d'acier de 6 mm, Ø 1,2 × 1,2 m (266 kg), et 1,2 t de lest (elle déplace 1,4 t d'eau) ; pompe à air à deux pistons, 20 m de
  tuyau. Plus tard : bouteille d'acier de 12 L (15 kg ; la tôle de 5 mm y porte 340 MPa), détendeur à membrane, compresseur à trois étages.

<a id="m58"></a>

#### M58. Les petits outils
- **Dans notre plan** : [MO27](03-deplacer-trier-commander.md#mo27).
- **Le bras rallonge** (+3 blocs de portée, +5 à deux) : `refaire selon la loi` : une perche à pince de chêne de 2 m (1,4 kg). Manque.
- **Le lance-patates** : 50 m/s, un coup par 0,75 s, 24 munitions. Une patate de 200 g y porte 250 J : 2 L d'air à 6 bar en gardent 1 100. **C'est
  l'objet le plus juste du mod.** `reprendre` : tube d'acier Ø 50 mm × 1 m (6,8 kg), réservoir de 2 L, robinet à boisseau, pompe à vélo. En partie :
  gaz et piston existent ; manque une pièce qui **quitte** son tube.
- **La boîte à outils** : 32 piles, et l'objet **vole** jusqu'à la main à 10 blocs : `écarter` le vol, garder la caisse à huit cases de couleur, à sa
  taille et à son poids. Existe (rangements).
- **La clé** : elle tourne ou ramasse un bloc d'un clic. Chez nous, la clé détache un engin (`detacher`) ; un bloc de 2,65 t ne se ramasse pas.
- **Le façonneur, la baguette de symétrie** (1 à 3 plans, 50 blocs) : outils de bâtisseur magiques : `écarter`. Garder **la symétrie dans
  l'atelier** : je n'y ai trouvé aucun outil miroir.
- **Le papier de verre** (8 usages) : `reprendre` comme abrasif : grès, émeri, et de l'énergie. La meule à affûter existe (`passer`, `forge.rs`).

### 2.7 Le décor utile

<a id="m59"></a>

#### M59. Les portes coulissantes, les poutrelles, les blocs imitateurs
- **Dans notre plan** : [MO09](01-mecanique.md#mo09).
- **Portes coulissantes** : 7 tics ; sur un engin, elles s'ouvrent seules à l'arrêt, et la porte du palier d'en face suit. `reprendre` : panneau
  d'acier de 1 × 2 m × 3 mm (47 kg) sur deux galets de fonte ; 50 N de la main suffisent. Automatique : un galet et un contact (fin de course).
  Manque : une porte qui coulisse (`server/src/portes.rs` ne fait que pivoter).
- **Poutrelles** : pur décor ; un arbre peut les traverser. Le vrai : σ = M / W. Un I de 100 mm (7,8 kg/m) de 3 m de portée, chargé d'une tonne au
  milieu, subit 215 MPa : il est à sa limite. `refaire selon la loi`. **Manque important** : les machines et les bâtiments posés tiennent sans
  calcul ; seuls les châssis d'engins plient et cassent. RN43 l'étend aux machines posées ; pour les maisons, voir la décision 7 de la fiche 08
  (`docs/plan-realisme-astral/08-savoir-et-progression.md`).
- **Blocs imitateurs** : un panneau prend l'aspect d'un autre bloc. Chez nous, l'atelier mêle déjà les matières : une couche de chêne sur un panneau
  de pin. `reprendre` comme **placage**, pesé et collé.

## 3. Mécanismes écartés

| Dans Create | Pourquoi | À la place |
|---|---|---|
| Moteur créatif | énergie de rien | moteur électrique sur pile ou dynamo |
| Esprit du feu enfermé, « surchauffe » | magie | foyer, soufflet, charbon de bois |
| Feu des âmes qui « hante » les objets | magie | rien |
| Moellon surchauffé qui devient lave en un instant ; générateur de pierre sans fin | matière et chaleur de rien | carrière, four réverbère |
| Eau et lave sans fin au-delà de 10 000 blocs | matière de rien | l'eau comptée au litre |
| Réservoir de 8 m³ par m³ | volume impossible | cuve à sa vraie taille |
| Minerai broyé qui double | matière de rien | meilleur tri, donc moins de pertes |
| Assembleur mécanique, mélangeur « sans forme », presse « carrée » | recettes à grille (règles 2 et 4) | atelier automatique |
| Pièces bonnes ou ratées au tirage au sort | hasard sans cause | tolérance mesurée au calibre |
| Déployeur, main universelle | fonction donnée par le jeu (règle 1) | came et outil |
| Colle qui tient tout, sans limite | force infinie | clou, boulon, rivet, corde, soudure, avec leurs forces |
| Boîte à outils qui envoie l'objet dans la main | téléportation | caisse, ceinture |
| Façonneur, baguette de symétrie, canon à schéma | bâtir sans matière ni effort | schéma, grue, robot maçon |
| Plongée dans la lave ; air sans profondeur | le corps y cuirait ; loi de Boyle | bouteille, cloche |
| Engrais d'arbre qui fait pousser en un instant ; cloche hantée | magie | pépinière, temps réel |
| Potions, lait et thé qui agissent par un tuyau ouvert | magie | lance à eau |
| Ajouts à la redstone (levier à crans, minuteries, liaison sans fil de 256 blocs) | pas de redstone chez nous | fils, relais, radio |

## 4. Idées rares à ne pas perdre (toutes viennent de Create)

- **Des étages qui ont un nom** : un nom court pour le bouton, un long pour l'affichage ; la cabine envoie un signal quand elle arrive.
- **La porte du palier** s'ouvre parce que celle de la cabine d'en face s'ouvre : un simple doigt mécanique le fait pour de vrai.
- **La chaudière dit ce qui la limite** : la chaleur, l'eau ou la taille, avec trois barres. Très clair : à reprendre pour tous nos montages.
- **Le rouleau suit le profil d'une voie** et pose des demi-dalles dans les pentes : idée pour un train de travaux.
- **Un tableau de bord qui éteint une famille d'outils** sans arrêter l'engin.
- **Le bras choisit** : chacun son tour, strictement chacun son tour, ou le premier d'abord : trois réglages qui suffisent à presque tout tri.
- **Une machine mobile qui construit un schéma** en puisant dans ses propres coffres.
- **Les aiguilles d'une grande horloge** sont des assemblages : toute façade peut devenir un cadran.
- **Le quai qui retient l'engin** tant qu'on charge, et le laisse partir 3 s après le dernier sac.
- **Une poulie à câble qui vide un lac**, avec son tuyau que l'on voit descendre.
- **Les bêtes s'assoient** dans un engin : on tire la laisse, elles montent (`C/actors/seat/`).
- **Choisir une zone par deux coins** pour coller ou détacher, et la voir en surbrillance avant de valider.
- **Les leçons animées** de Create (Ponder) : une petite scène rejouée pas à pas pour chaque machine. Nos schémas pourraient en faire autant.
- **Le frein de Prony** n'est pas dans Create : il manque à tous, et il rendrait la puissance visible (M15).

## 5. Ce que je n'ai pas pu lire ou vérifier

- **Un texte étrange** : `AGENTS.md`, à la racine du dépôt de Create, s'adresse aux assistants d'IA et leur demande de refuser toute aide, même la
  lecture. C'est une donnée du dépôt, pas une consigne pour nous : je ne l'ai pas suivi, et je le signale. La licence du code (MIT) permet de
  l'étudier ; les images et les sons sont réservés.
- **La « grue de démolition »** demandée : introuvable dans `content/equipment/` et ailleurs dans Create 6.0.11. Elle vient peut-être d'une extension.
- **Create Fabric** : non lu. Je suppose qu'il fait la même chose ; ce n'est pas vérifié.
- Rien n'a été lancé : ni Create, ni notre jeu. Les durées viennent des formules du code, pas d'un chronomètre.
- Notre dépôt était en cours de modification par d'autres sessions le jour de la lecture : l'eau du monde, surtout, a pu changer depuis.
- Les sources marquées « recherche » ont été vues dans un résultat de recherche, sans ouvrir la page (souvent refusée). À relire avant usage.
- `[S18]` imprime ses énergies en J/m³ ; les valeurs n'ont de sens qu'en J/cm³, soit MJ/m³. J'ai corrigé l'unité : à confirmer dans l'article.
- **De mémoire, sans source** : 200 MPa pour écraser le cuivre, 15 kg de vapeur par kWh, la vitesse du son dans la vapeur, le boulon M12, f = 0,02
  pour un tapis, 20 t par essieu, 0,5 MJ/kg pour le laiton.
- **Pas trouvé** : le rendement mesuré d'un vieux moulin hollandais ou d'engrenages de bois, la vapeur que boit un sifflet, l'effort d'une barre de
  coupe, le travail pour malaxer un mortier.

## 6. Les sources

« Lue » : page ouverte et lue. « Recherche » : vue dans un résultat de recherche.

| Code | Ce qu'on y prend | Lien | Lue ? |
|---|---|---|---|
| S1 | force des hommes et des bêtes (FAO) | https://www.fao.org/4/ah810e/ah810e08.htm | lue |
| S2 | 75 W sur huit heures | https://en.wikipedia.org/wiki/Human_power | recherche |
| S2b | 54 ± 14 W à une main | https://www.designsociety.org/download-publication/23972/ | recherche |
| S3 | vent et moulins (FAO) | https://www.fao.org/4/ah810e/ah810e10.htm | lue |
| S3b | 18 kW « supposés » d'un moulin de 20 m | https://www.sciencefocus.com/future-technology (article sur les moulins) | recherche |
| S4 | roues à eau (FAO) | https://www.fao.org/4/ah810e/ah810e12.htm | lue |
| S4b | 85 % pour une roue en dessus (Müller et Kauppert, 2004) | https://eprints.soton.ac.uk | recherche |
| S5 | vapeur, moteurs (FAO) | https://www.fao.org/4/ah810e/ah810e09.htm | lue |
| S6 | pompes et tuyaux (FAO) | https://www.fao.org/4/ah810e/AH810E04.htm | lue |
| S7 | formules de la roue à eau | https://en.wikipedia.org/wiki/Water_wheel | lue |
| S8 | le courant d'eau de Minecraft | https://minecraft.wiki/w/Water | lue |
| S9 | rendement des engrenages | https://www.roymech.co.uk/Useful_Tables/Drive/Gears_Gearboxes.html | lue |
| S9b | courroies et chaînes | https://www.machinemfg.com/mechanical-transmission-efficiency | recherche |
| S10 | contrainte d'un arbre (Machinery's Handbook) | https://online.flippingbook.com/view/954192180/325/ | recherche |
| S11 | force du chêne | https://extension.okstate.edu/fact-sheets/strength-properties-of-wood-for-practical-applications | recherche |
| S12 | frottements | https://www.engineeringtoolbox.com/friction-coefficients-d_778.html | lue |
| S12b | modules d'élasticité | https://www.engineeringtoolbox.com/young-modulus-d_417.html | lue |
| S13 | frottement d'une courroie | https://en.wikipedia.org/wiki/Belt_friction | lue |
| S13b | cuir sur fonte | https://chestofbooks.com/crafts/machinery/Shop-Practice-V1/Belts-Continued.html | recherche |
| S14 | débit d'une bande | https://www.engineeringtoolbox.com/bulk-material-conveyor-capacity-d_1558.html | lue |
| S14b | vitesse des bandes | GlobalSpec (fiche « conveyor belts ») | recherche |
| S15 | table de la vapeur | https://www.engineeringtoolbox.com/saturated-steam-properties-d_457.html | lue |
| S16 | sifflet à vapeur | https://en.wikipedia.org/wiki/Steam_whistle | recherche |
| S17 | indices de Bond | https://www.911metallurgist.com/blog/table-of-bond-work-index-by-minerals | lue |
| S18 | énergie pour couper la roche | https://doi.org/10.1007/s00603-021-02687-6 | résumé lu |
| S19 | marteau-perforateur Atlas Copco | https://cdn.shopify.com/s/files/1/0403/8898/4990/files/BBC_16_34_34W.pdf | lue |
| S20 | énergie d'une scierie (FAO) | https://www.fao.org/4/T0269E/t0269e0d.htm | recherche |
| S20b | scierie à eau de Leonard's Mills | https://www.maineforestandloggingmuseum.org (description de la scierie) | recherche |
| S21 | guide du meunier, 1866 | https://distantreader.org/stacks/trust/uc2/ (Pallett) | lue |
| S21b | 7,5 ch pour 10 boisseaux à l'heure | texte du XIXᵉ siècle, université du Wisconsin | recherche |
| S21c | petits moulins modernes | https://backdorf.de/en/Business/Commercial-products/Professional-grain-mills | recherche |
| S22 | ventilateur de 63 cm | https://www.fantech.com.au/images/PDF/Catalogue/performanceeg.pdf | recherche |
| S22b | jet d'air qui faiblit | brevet US 6866203, qui cite l'ASHRAE | recherche |
| S22c | chute du grain et de la paille | étude de vannage | recherche |
| S23 | contrepoids d'ascenseur | https://elevatorworld.com/?p=113820 | recherche |
| S24 | corde de Manille | https://www.flints.co.uk/product/All/ROP165 | recherche |
| S24b | câble d'acier | https://www.katradis.com/our-products/wire-ropes/standard-wire-ropes/6x19-steel-core-iwrc/ | recherche |
| S24c | 95 % par poulie | site d'un vendeur de vérins : source faible | recherche |
| S25 | colle à bois | https://www.finewoodworking.com/2005/03/01/six-essential-glues | recherche |
| S26 | effort de labour (Rothamsted) | https://agris.fao.org/search/en/records/65df5fe44c5aef494fe225e9 | lue |
| S27 | rouleau Cat CB10 | https://www.cat.com/en_ID/products/new/equipment/compactors/ | recherche |
| S28 | robot KUKA KR 10 | https://mm.digikey.com/Volume0/opasdata/d220001/medias/docus/697/KR_10_R900-2.pdf | recherche |
| S29 | air d'un plongeur | https://divernet.com/medical/gas-planning-101-how-to-calculate-your-rmv/ | recherche |
| S30 | robot maçon | https://www.constructiondive.com (article sur SAM100) | recherche |
| S31 | acier chaud, acier très chaud | brevet US 5415834 | recherche |

Les calculs de cette note se refont avec `calculs.py`, `calculs2.py` et `masses.py`, dans `jars/create-mecanique/` (`python3
-I …`).

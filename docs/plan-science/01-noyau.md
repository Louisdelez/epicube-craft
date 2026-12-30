# 01 — Le noyau, les pièces libres et le vrai courant (étapes S1 et S2)

## Où c'est

| Quoi | Fichier |
|---|---|
| Les vraies matières (55 environ : métaux, aimants, bois, verres, isolants, bains de pile, semi-conducteurs) | `science/src/matieres.rs` |
| Le plan d'une pièce, son écriture en octets, sa clé | `science/src/plan.rs` |
| Ce que la forme donne : masse, inertie, morceaux, résistances, bobinages, aimants, prise au vent | `science/src/analyse.rs` |
| Les pièces posées côte à côte : courants, chaleur, usure des piles, rotation | `science/src/machine.rs` |
| Des plans tout faits | `science/src/exemples.rs` |
| Ce que chaque bloc du jeu est pour le noyau, le prix d'une pièce | `shared/src/science.rs` |
| Les circuits du monde, leur sauvegarde, l'atelier, le multimètre | `server/src/science.rs` |
| Le bureau de l'atelier : ses fenêtres, la 3D et son banc d'essai, le code, la bibliothèque ([plan](../plan-ateliers.md)) | `client/src/{bureau,fenetres,batir,code,bibli}.rs` |
| Le multimètre et l'oscilloscope | `client/src/atelier.rs` |
| Le dessin des pièces, leurs icônes | `client/src/pieces.rs`, `client/src/pixel_science.rs` |

## Les lois

- **Courant.** Chaque morceau de métal a sa vraie résistance entre ses prises (équation de Laplace résolue case par case dans la
  forme dessinée) ; les pièces et les blocs qui se touchent forment un réseau, résolu par la méthode des nœuds, avec les
  inductances. La résistance monte avec la température.
- **Chaleur.** Effet Joule, conduction d'un morceau à l'autre, convection, rayonnement. Un morceau fond à sa température de
  fusion ; ce qui brûle brûle s'il y a de l'air ; un filament dans le vide éclaire selon sa température.
- **Piles.** La tension est la différence des potentiels standard ; la pile s'use de la matière qu'elle dissout (loi de Faraday).
- **Aimants et bobines.** Des dipôles et des spires ; l'inductance vient de la formule de Neumann, un noyau de fer l'augmente.
  La force sur un rotor et la tension qu'il fait naître viennent du même flux : ce que l'un gagne, l'autre le perd.
- **Rotation.** Ce qui tient par un pivot tourne : inertie vraie, frottement des paliers, murs qui l'arrêtent.
- **Vent et courant d'eau.** Chaque bout de surface reçoit la poussée de l'air ou de l'eau du lieu (les vrais vents et courants de
  la Terre).

Aucun nom n'intervient : le noyau ne sait pas ce qu'est un moteur, une ampoule ou une hélice.

## Comparé à la réalité (`science/tests/vrai.rs`)

| Essai | Le noyau | La réalité |
|---|---|---|
| Une barre de fer | R = ρL/S, à un millionième près | la formule |
| Un disque d'acier qui tourne | à 1 % près | I = ½ m r² |
| Zinc et cuivre dans l'acide ; pile Daniell ; fer et cuivre dans l'eau salée ; magnésium et graphite | 0,762 V ; 1,104 V ; 0,447 V ; 2,372 V | les potentiels standard ; une vraie pile donne un peu moins |
| Une bobine à air de 20 885 tours | 171,0 H | 170,4 H (formule de Wheeler) |
| Une ampoule de 60 W sous 120 V | 60,1 W, 2 597 K, 597 lumens | 60 W, vers 2 800 K, environ 800 lumens |
| La même, ouverte à l'air | le filament brûle | pareil |
| Une hélice d'un mètre dans un vent de 10 m/s | 18 W au plus | moins de 280 W, la limite de Betz |
| Un moteur à courant continu sur seize piles | il part seul ; ce que donnent les piles se retrouve en chaleur, en élan et en frottement, à 5 % près | l'énergie se conserve |
| Le même, entraîné sans pile | 82 V au plus, redressés par le collecteur | une dynamo |
| Un court-circuit | le fusible d'étain fond, le gros câble tient | pareil |

## En jeu

1. **Atelier de montage** : deux lingots de fer, un de cuivre, un établi. Clic droit : un bureau de trois applications, dans des fenêtres que l'on
   déplace et que l'on met en plein écran ([plan des ateliers](../plan-ateliers.md)).
   - **Atelier** : on bâtit en cubes sur un sol quadrillé, en volant comme dans le monde ou à la souris ; un cube vaut de treize
     nanomètres à un mètre. Le banc y fait passer du courant, tourner les axes et chauffer, et dit ce qui cède ;
   - **Code** : les circuits des puces et leurs programmes ;
   - **Bibliothèque** : les schémas de chacun, à monter cube par cube, étape par étape. Un ouvrage est aussi un petit fichier du dossier
     `ouvrages/` ; les anciens plans du dossier `plans/` s'ouvrent encore.
2. **Fabriquer** coûte la matière exacte : il se paie au kilo, en lots ou en lingots d'un kilo ([la pesée](04-audit.md)).
3. **Multimètre** (deux fils, un verre, trois lingots de fer) : tenu en main, il lit le bloc visé.

## Remplacer la redstone

| Avant | Maintenant |
|---|---|
| Fil de reiseki | Fil de cuivre : il faut un aller **et** un retour |
| Bloc de reiseki | Batterie au plomb, 12 V, 60 Ah, le plus en rouge |
| Lanterne hitodama | Voyant : ne luit que sous tension |
| Relais ofuda | Relais : commandé par ses côtés, il ferme un autre circuit |
| Balance onmyō | Relais à contact de repos |
| Cadran solaire | Panneau solaire, 20 V, 150 W |
| Daruma guetteur | un décor |
| Minerai et poudre de reiseki | blende (vrai minerai de zinc) et poudre de zinc |

Les numéros des blocs n'ont pas changé : un vieux monde s'ouvre tel quel. Ses anciens montages deviennent du cuivre sans courant ;
ce qu'un levier, un bouton ou une dalle **touche** marche encore, parce qu'il le pousse. Les temples neufs ont une vieille
tringlerie de fer.

## Approximations, dites franchement

- Un bloc fait un mètre et une case 6,25 cm : pas de pièce plus fine, sauf les fils, tôles et bobinages, comptés au micromètre.
- Un morceau a une seule température, d'un bout à l'autre.
- Le fer sature, mais n'a pas d'hystérésis ni de pertes par courants de Foucault.
- Un rotor est rigide et ne casse pas en tournant trop vite ; les pièces tiennent toutes seules, sans calcul de charge.
- Le vent agit sur des facettes : ni portance fine, ni sillage. Une hélice reste sous la limite de Betz.
- Un fil nu posé au sol n'a pas de danger pour les joueurs.
- Un circuit s'arrête à 6 000 blocs ; un circuit au repos ne se recalcule qu'une fois par seconde.
- Sur la couture entre deux faces de la planète, une machine à cheval se montre mal.

## Ce qui manque encore

Les étapes S7 et S8 de [`../plan-science.md`](../plan-science.md) : véhicules libres, vivant et société. L'alambic, les bateaux et les trains suivent encore les règles
du jeu, pas ce noyau.

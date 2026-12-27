# 09. Les pays sur la Terre, et le monde Astral

> Demandé par Louis le 27 décembre 2026 : poser sur la planète, à leur vraie place, tout ce qui a été fait pour le Japon, les États-Unis et la Suisse ; rien d'inventé sur la Terre, ni Yomi, ni Takamagahara, ni portail ; et tout ce qui n'existe pas en vrai va dans un monde Astral, le même monde vu d'un autre côté, où l'on ne construit pas.

Cette fiche remplace les décisions 4, 5 et 10 du plan : la Terre n'est plus nue, et les portails n'y mènent plus.

## 1. Les règles

| Sur la Terre | Dans l'Astral |
|---|---|
| villages, villes, petits lieux, gens, métiers, fêtes, trains, bêtes réelles | créatures, esprits, contes, légendes, et leurs lieux |
| on construit, on casse | on ne construit pas, on ne casse pas |
| aucun être inventé, aucun portail | le même terrain et les mêmes constructions, celles des joueurs aussi |
| les habitants | d'autres êtres : aucun habitant de la Terre ; combats entre joueurs et contre les créatures |

Les anciens mondes (Japon, États-Unis, Suisse, Yomi, Takamagahara) restent pour les parties qui les ont déjà : rien n'est effacé.

## 2. Les lieux (lots N)

- **N1. Les vrais lieux.** `planete-prep lieux` lit GeoNames (CC BY 4.0) et écrit `shared/src/planete/lieux.bin` : position, nom, canton ou État, population, sorte. Les lotissements, les doublons et les noms de lieux disparus n'y sont pas.
- **N2. La sorte.** Pays, canton ou État, altitude, rivage et population choisissent parmi les villages déjà faits. Un petit lieu (phare, château, col, moulin, sanctuaire…) va là où il y en a un en vrai.
- **N3. La pose.** Une place sèche et assez plate à moins de 300 m du point, sinon rien. Le village se bâtit dans un repère de pays, haut de 384, puis se transporte à sa hauteur vraie.
- **N4. La peinture.** Le service Terre pose le village par-dessus son terrain : ni arbre ni grotte dedans. C'est l'édition 3 des règles : ce qui est déjà construit garde son ancien terrain.
- **N5. Les textes.** Vrais noms sur les pancartes ; langue du vrai canton en Suisse.

## 3. La vie (lots G)

- **G1.** Le pays d'un lieu vient des vraies frontières (`Nations`), partagées entre le jeu et le serveur.
- **G2.** Gens, bêtes et coffres naissent au premier passage, une seule fois : la partie retient les lieux déjà peuplés.
- **G3.** Les gens vivent à l'heure solaire du lieu ; les fêtes et les horaires suivent une seule heure par pays.
- **G4.** Votes, fêtes, conteurs, carnet, pêche, `/sagasu` et trains demandent le pays du lieu et non celui du monde.

## 4. Rien d'inventé sur la Terre (lots R)

- **R1.** Sceaux, torii d'obsidienne, blocs de passage et œil de Ryūjin n'y font rien.
- **R2.** Aucune créature inventée n'y naît, par aucun chemin.
- **R3.** Les nouvelles parties commencent sur la Terre quand elle est là.

## 5. L'Astral (lots A)

- **A1.** Le monde 3, déjà réservé : la géométrie de la Terre, et pour blocs l'état présent de la Terre. Un bloc posé sur la Terre s'y voit aussitôt.
- **A2.** Rien ne s'y change : le verrou est dans l'écriture des blocs, dans les gestes, dans les commandes, et l'eau, le feu et les plantes y sont arrêtés. Rien ne s'enregistre de ses blocs.
- **A3.** On y passe et on en revient au même endroit, sans portail, par `/astral`.
- **A4.** Un ciel et une brume à lui.
- **A5.** Les créatures de chaque pays dans leur pays ; ailleurs, celles des mers et des nuits.
- **A6.** Les lieux inventés, en plus, dans l'Astral seul.

## 6. L'ordre

N1 à N5, puis G, R, A. Chaque lot a ses essais ; photos en jeu à la fin de N, de G et de A.

## 7. Où c'est dans le code, et ce qui reste

- Les lieux : `shared/src/planete/lieux.rs` (la table), `bourgs.rs` (ce qui se bâtit et où), `server/src/planete_bourgs.rs` (la pose). Les vrais lieux du Japon, des USA et de la Suisse portent leur vrai nom, mais leurs maisons sont celles du jeu : les villes sont plus petites qu'en vrai.
- La vie : `server/src/bourgs.rs` (le pays et l'heure « d'ici »), `server/src/reel.rs` (la besace : ce qui est inventé quitte les poches sur la Terre et revient ailleurs), `shared/src/fictif.rs` (la liste de ce qui est inventé).
- L'Astral : `server/src/astral.rs` (le monde et ses êtres), `shared/src/planete/astral.rs` (la cité céleste au-dessus du Japon, Onigashima en mer du Japon et du Pacifique près des côtes, et en Suisse l'antre du dragon sur les hauteurs, le château du reître, la manufacture arrêtée et le Grand Hôtel fermé plus bas). `/astral` y mène et en ramène ; `/sagasu structure cite_celeste`, `onigashima` ou `antre_du_dragon` y trouve les lieux inventés.
- Sans les monstres ni la pierre de reiseki, la Terre donne autrement ce qu'il faut : la laine se file, la poudre noire se fait de soufre, de charbon et de potasse, la poudre des signaux de cuivre et de charbon (`shared/src/planete/richesses.rs`).

Pas encore faits :

- les trains et leurs lignes : les gares sont posées, aucun train n'y roule ;
- faute de bâtiment dans le jeu : les gares et les moulins du Japon, les monastères de Suisse, les geysers et les arches des USA ;
- dans l'Astral : le palais du Ryūgū-jō, la cité de Kurayami, le dōjō des épreuves, le galion des noyés et le cœur du glacier ; les coffres ne s'y ouvrent pas.

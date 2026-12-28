# 10. Les vrais chemins de fer

> Demandé par Louis le 28 décembre 2026 (« Oui, les trains ») : faire rouler les trains sur la Terre, entre les gares du Japon, des États-Unis et de la Suisse.

Les lignes inventées entre deux villages voisins restent aux anciens mondes. Sur la Terre, ce sont les vraies : même tracé, vraies gares, à leur vraie place.

## 1. Les données

| Pays | Source | Licence |
|---|---|---|
| États-Unis | NTAD : lignes où passent des voyageurs, gares Amtrak, IPCD | domaine public |
| Japon | N02 (National Land Numerical Information), noms latins de GeoNames | CC BY 4.0 |
| Suisse | Office fédéral des transports : réseau ferré et arrêts | usage commercial permis, source à citer |

Les crédits sont dans la page « Données de la Terre » (`client/carte/sources-rails.json`). Le brut est sur Dev, dans `PlaneteArchive/brut/rails/`.

## 2. La préparation (`planete-prep rails`)

1. `outils/planete-prep/rails.py` trie les trois sources et nettoie les noms des gares.
2. `planete-prep rails sortie.bin` retire les doublons, met les tronçons bout à bout, arrondit les angles et pose les gares sur leur voie.
3. Le profil suit le relief sans passer la pente permise : ce qui est trop bas est un tunnel, ce qui est trop haut un pont. Là où une gare tomberait trop loin du sol, la pente permise augmente (crémaillères).
4. Le résultat est `shared/donnees/rails.bin` (3,3 Mo), copié à la main depuis la sortie.

| Mesure | Résultat |
|---|---|
| voies | 72 900 km |
| gares | 11 510 |
| lignes que suivent les trains | 1 253 |
| en tunnel, sur un pont | 3 400 km, 1 330 km |
| temps de calcul, sur huit fils | 1 min 45 |

## 3. Ce qui se bâtit (`shared::planete::rails_pose`)

- Deux voies partout, une par sens, sur leur ballast et ses talus ; tunnels voûtés et éclairés ; ponts à arches en Suisse, à poutres au Japon et aux États-Unis.
- À chaque gare : deux quais, un abri, des bancs, une horloge, le tableau des départs, le nom ; un escalier quand elle est en l'air ou sous terre ; un bâtiment là où il y a la place.
- Les villages s'écartent des voies, les arbres et les grottes aussi.
- C'est l'édition 4 des règles : un endroit déjà construit garde son ancien terrain.

## 4. Les trains (`server::trains`)

- Un train passe dans chaque sens toutes les quatre minutes environ et s'arrête 20 s à chaque gare.
- Où il est se calcule d'après l'heure ; il n'existe que si quelqu'un est à moins de 300 m. Rien n'est sauvegardé.
- On monte et on descend sans billet, par un clic droit. À l'arrêt, on descend sur le quai.
- Il attend si la voie est coupée ou bouchée, puis rattrape son retard en gare.
- Si des trains s'attendent en rond, l'un d'eux passe à travers les autres : aucun ne reste bloqué.
- Le passager suit toujours son train, même quand le terrain n'est pas encore arrivé chez lui.
- Quatre sortes de rames : Japon, États-Unis, Suisse, et le Shinkansen sur les lignes à grande vitesse.
- Il roule à gauche au Japon et en Suisse, à droite aux États-Unis. Aucun train dans l'Astral.
- La carte et le globe montrent les voies, en rouge, dès qu'on s'approche assez.

## 5. Ce qui est simplifié

- Les horaires et les trajets sont inventés : chaque train va d'un bout à l'autre de sa ligne, sans horaire réel.
- Onze gares n'ont pas de train : leur bout de voie ne touche aucune autre ligne.
- Les voies sont toujours doubles, même là où la vraie est unique.
- Ni métro américain, ni tramway suisse, ni lignes de marchandises.
- Les tunnels et les ponts viennent du relief, pas d'un relevé : leurs bouts peuvent être décalés.
- Aux grandes gares (Tokyo, Shinjuku), des lignes de compagnies voisines se croisent et se coupent parfois les quais.
- Les trains vont à 12, 24 ou 40 m/s selon la ligne, pas à leur vraie vitesse.

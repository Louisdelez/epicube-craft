# 06. L'intérieur et le ciel (lots I et K)

> Sous les pieds : la croûte, le manteau et le noyau, jusqu'au centre, à 6 371 km. Au-dessus de la tête : le vrai soleil, la vraie lune, les vraies étoiles et l'atmosphère vue de l'espace.
>
> **État : les lots I1 à I4 et K1 à K6 sont faits (décembre 2026) ; il reste à Louis à juger en jeu.** Ce qui a été fait, et ce qui s’écarte de cette fiche, est à la section 6. Personne n'est jamais descendu à plus de 12 km : sous la croûte, on suit les modèles scientifiques, pas des mesures au mètre.

## 1. L'intérieur, couche par couche

| Profondeur | Couche | Dans le jeu |
|---|---|---|
| 0 à 7 km (océans), 30 à 70 km (continents) | **croûte** : sédiments, croûte supérieure, moyenne et inférieure | les roches de [la fiche 05](05-surface.md), puis granite et gneiss, puis roches plus denses ; épaisseur selon CRUST1.0 ou une règle |
| jusqu'à 410 km | **manteau supérieur** (péridotite, verte d'olivine) | roche du manteau, très dure |
| 410 à 660 km | **zone de transition** | roche du manteau profond |
| 660 à 2 891 km | **manteau inférieur** | roche du manteau inférieur |
| 2 891 à 5 150 km | **noyau externe**, fer **liquide** | fer en fusion, un fluide |
| 5 150 à 6 371 km | **graine**, fer **solide** | fer massif |
| 6 371 km | **le centre** | un bloc unique, à marquer |

**Le manteau n'est pas de la lave.** Il est solide : il ne coule que sur des millions d'années. Le magma ne se trouve qu'en poches, sous les volcans. Le seul vrai liquide en profondeur est le fer du noyau externe. Le jeu suit cette réalité.

**La chaleur** monte d'environ 25 à 30 °C par km dans la croûte. Elle atteint environ 4 000 °C au bord du noyau et 5 400 °C au centre. La décision 13 dit ce qu'elle fait au joueur.

## 2. Les couches de colonnes

Les colonnes convergent vers le centre, donc leurs blocs rétrécissent. Chaque fois que le rayon est divisé par deux, quatre colonnes deviennent une. Le premier regroupement est à **3 185 km** de profondeur, dans le noyau liquide, et il en faut 22 environ jusqu'au centre. Ainsi, les blocs gardent entre 0,5 et 1 m de large à toute profondeur.

- L'adresse d'un cube gagne un numéro de **couche** : `(monde, face, couche, cx, cy, cz)`.
- À la jonction, quatre petits blocs reposent sur un grand. Les voisins, la lumière, l'eau et les collisions passent par la même fonction de couture que les arêtes ([fiche 01](01-mini-planete.md)).
- Au centre, il reste un dernier petit cube, qui est le centre de la Terre.

## 3. La gravité

- **Sa direction** : vers le bas de la colonne, toujours.
- **Sa force réelle** varie :
  - environ 9,78 m/s² à l'équateur et 9,83 aux pôles ;
  - plus faible en altitude ;
  - un peu **plus forte** en descendant dans le manteau, jusqu'à environ 10,7 m/s² au bord du noyau ;
  - puis elle tombe à **zéro au centre**, où l'on flotte.
- Une table tirée de PREM donne la force à chaque profondeur. La décision 6 dit comment elle se combine avec la sensation de saut d'aujourd'hui.

## 4. Le ciel

- **Le soleil** est à sa vraie place selon la latitude, la longitude, la date et l'heure. Il donne les saisons, le soleil de minuit, la nuit polaire, les longues soirées d'été au nord et les nuits qui tombent d'un coup sous les tropiques.
- **La lune** est à sa vraie place, avec ses vraies phases. Les éclipses arrivent quand elles doivent.
- **Les étoiles** viennent d'un catalogue public des étoiles visibles à l'œil nu, environ 9 000. Le ciel du sud n'est pas celui du nord. La licence du catalogue se vérifie au lot K3.
- **L'atmosphère** : bleue le jour, rouge au coucher, de plus en plus sombre en montant. Au-dessus de 100 km, le ciel est noir, et la Terre a son liseré bleu vue d'orbite. On ne fait pas de blocs d'air : c'est un calcul de lumière.
- **L'heure locale** dépend de la longitude, comme en vrai : l'aube parcourt la planète d'est en ouest. Sur la Terre, `Nation::decalage` ne sert plus.
- **Nuages et météo** : on réutilise la météo par monde du jeu (`terre::Fiche`), avec le climat du lieu. Plus de pluie sous les tropiques, de la neige en Sibérie l'hiver.

## 5. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **I1** | La croûte : couches et épaisseurs (CRUST1.0 si sa licence le permet, sinon une règle selon terre, mer et relief) | S5, D9 | une coupe sous les Alpes montre une croûte plus épaisse que sous l'océan |
| **I2** | Manteau et noyau : les couches de PREM, le fer liquide, la graine, le centre ; la chaleur selon la décision 13 | C7, I1 | on peut descendre, en mode créatif, jusqu'au centre, et chaque couche est à sa profondeur |
| **I3** | Les couches de colonnes : regroupement par quatre, couture entre couches, adresse avec couche | I2, P2 | un essai creuse un puits droit jusqu'au centre sans trou ni bloc en double |
| **I4** | La gravité réelle : direction de la colonne, force selon la latitude, l'altitude et la profondeur | I2 | un objet lâché au centre flotte ; au bord du noyau, on retombe plus vite qu'en surface |
| **K1** | Le vrai soleil : position, saisons, jour et nuit polaires | S3 | le soleil se couche à Genève à la bonne heure, à quelques minutes près, quatre jours de l'année |
| **K2** | La lune : position, phases, éclipses | K1 | la pleine lune tombe aux bonnes dates d'une année connue |
| **K3** | Les étoiles : catalogue, licence vérifiée, ciels du nord et du sud | K1 | la Croix du Sud ne se voit pas depuis la Suisse ; l'étoile Polaire reste fixe |
| **K4** | L'atmosphère : couleur du ciel, couchers de soleil, brume, noir de l'espace, liseré vu d'orbite | S6 | photos au sol, à 10 km, et à 400 km d'altitude |
| **K5** | Le temps du monde : rythme selon la décision 8, heure locale selon la longitude, date et saisons | K1 | le même instant donne le jour à Tokyo et la nuit à Genève |
| **K6** | Nuages et météo selon le climat du lieu, avec le système de météo existant | K5, V1 | pluie tropicale, neige sibérienne en hiver, désert sans pluie |

## 6. Ce qui est fait (23 décembre 2026)

Les lots I1 à I4 et K1 à K6 sont faits. Il reste à Louis à juger en jeu.

| Fichier | Ce qu'il fait |
|---|---|
| `shared/src/planete/profondeur.rs` | la roche de chaque profondeur, la température, les brûlures, la gravité |
| `shared/src/planete/globe.rs` | les couches de colonnes, le cœur, et la couture entre deux couches |
| `shared/src/planete/astres.rs` | le soleil, la lune, la date, les éclipses, le lever du jour |
| `shared/src/planete/climat.rs` | le temps qu'il fait en chaque lieu, à chaque instant |
| `shared/src/planete/etoiles.rs` | les étoiles |
| `client/src/horizon.wgsl` | la couleur de l'air, les couchers de soleil, les nuages, le liseré bleu vu d'orbite |

### Pour s'y promener

- `/tp 46.2 6.1 -2900000m` : une latitude, une longitude et une altitude en mètres, du centre (`-6371007m`) à l'espace. Le `m` final distingue l'altitude d'un simple `x y z`.
- `/heure date 2026-12-21` : change la date, donc les saisons, la lune et les étoiles. Le premier jour d'une partie est le 20 mars 2026.
- La règle `echelle_du_temps` donne l'allure : 1 par défaut, le temps réel ; 144 pour un jour en dix minutes (voir `../plan-temps.md`).
- F3 montre la date, la température, la couverture du ciel et, sous terre, le nom de la couche, sa chaleur et la gravité.

### Les profondeurs

- **La croûte** suit CRUST1.0, une valeur par degré, adoucie entre deux. Le manteau commence à 38 km sous les Alpes et à 11 km sous le Pacifique.
- **Six roches nouvelles** : gabbro, péridotite, ringwoodite, bridgmanite, fer du noyau, et le bloc du centre de la Terre, seul de son espèce.
- **Le fer liquide** est la lave du jeu, teinte en blanc-jaune dans le noyau. Il brûle, éclaire et se traverse comme elle, mais un seau ne le prend pas.
- **La chaleur** brûle à partir de 5 km sous le sol, sans que l'armure y fasse rien. La résistance au feu en protège.

### Les couches de colonnes : dix, pas vingt-deux

Chaque couche est rangée plus loin en `z` dans le monde plat, et `y` reste l'altitude. Passer d'une couche à l'autre suit le même chemin que passer une arête : on voit de l'autre côté sur 2 048 blocs, on y creuse, et l'on y est posé sans le sentir.

La fiche prévoyait vingt-deux regroupements. Il y en a **neuf** : à une douzaine de kilomètres du centre, les faces deviennent trop petites, et une grille droite de cubes d'un mètre prend la suite jusqu'au bloc du centre. La gravité n'y vaut plus que 0,5 % de celle de la surface, donc le sens du bas n'y compte presque plus.

### La gravité

Elle multiplie la chute d'aujourd'hui : 1 à la surface, 1,08 au bord du noyau, 0,45 au bord de la graine, 0 au centre, 0,89 à 400 km d'altitude. Elle vaut pour les joueurs, les objets, les projectiles et les bêtes. Les dégâts de chute suivent.

### Les étoiles

Un peu plus de 200 vraies étoiles, les plus brillantes, écrites à la main dans le jeu avec leur place, leur éclat et leur couleur. Autour, 2 600 étoiles faibles tirées au sort, plus serrées le long de la Voie lactée. Le **catalogue complet** (Yale Bright Star Catalogue 5, 590 Ko, 9 000 étoiles) attend l'accord de Louis pour être téléchargé, et la vérification de sa licence.

### Les écarts avec la fiche

- **CRUST1.0** sert comme Köppen-Geiger, en attendant la réponse de ses auteurs. Si elle est négative, l'épaisseur suivra une règle selon la terre et la mer.
- **Les bêtes et les cerisiers** suivent encore l'heure de Greenwich : leur tour vient à l'étape 7.
- **Les poches de magma** sous les volcans n'existent pas encore.

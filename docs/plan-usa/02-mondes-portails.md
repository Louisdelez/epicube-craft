# 02. Les pays et leurs portails (lots P)

> Un monde par pays, dans la même partie. On passe de l'un à l'autre par un portail, avec tout son sac, et on revient par le même.
>
> Un mot sur les noms : dans le code, `pays` désigne déjà les biomes. Ici, « pays » veut dire Japon ou USA. Le code dira `terre`, et les biomes s'appellent « contrées ».
>
> **Les lots P1 à P11 sont programmés.** Le joueur lit l'essentiel dans [Le monde](../monde.md#les-pays-et-leurs-portails). Les lignes de code citées plus bas sont celles d'avant les travaux.

## 1. Ce que le joueur vit

**Au Japon.** Vous dressez un cadre de pierre de passage, comme un torii de Yomi. Vous le touchez avec un sceau américain. Un voile aux couleurs du pays se lève.

**Le passage.** Vous restez quatre secondes dans le voile. Vous voilà aux USA, au même endroit de la carte, devant le même portail : même taille, même sens. Vous avez tout gardé : sac, armure, expérience, effets. Votre cheval est là, et la vache que vous teniez en laisse aussi.

**Le retour.** Vous reprenez le portail. Vous ressortez par celui d'où vous étiez parti, pas par un autre.

**Plus tard.** Depuis les USA, vous posez un second portail avec le sceau d'un autre pays. Chaque portail mène à un pays, et tout pays mène à tous les autres.

## 2. Les règles

### Le portail

| Règle | Valeur |
|---|---|
| Cadre | celui du torii : 2 × 3 cases à l'intérieur au moins, 21 × 21 au plus, les coins sont libres (`server/src/realms.rs:104`) |
| Matière | la **pierre de passage**, un bloc neuf. Quatre pierres lisses, quatre lingots d'akagane et une poudre de reiseki en donnent quatre. Dix suffisent pour le plus petit portail |
| Destination | le **sceau** du pays, un objet qui ne s'use pas. Il se fabrique uniquement avec des matières présentes dans tous les pays : sinon on ne pourrait jamais y aller la première fois |
| Sceau américain | un hōi-ban (la boussole), quatre lingots d'akagane, quatre plumes |
| Allumage | un clic du sceau sur le cadre. Un autre sceau change la destination |
| Attente | quatre secondes, aucune en créatif : les règles `delai_torii` actuelles |
| Échelle | un pas au Japon vaut un pas aux USA. Deux portails éloignés au Japon mènent donc à deux régions différentes |

Le cadre n'est pas en obsidienne : il se confondrait avec le torii de Yomi.

### La paire

Yomi cherche le portail le plus proche, et peut ramener au mauvais. Ici, chaque portail connaît son jumeau. Un registre enregistré avec la partie garde les deux places.

| Cas | Ce qui se passe |
|---|---|
| Premier passage | le jumeau se bâtit là-bas : même taille, même sens, mêmes blocs de cadre |
| L'arrivée tombe dans la roche | une petite salle est creusée |
| Dans la mer | un ponton de bois est posé à la surface |
| Au bord d'un vide ou sur la lave | une dalle est posée, comme pour Yomi |
| Sur une construction d'un joueur | le portail se décale jusqu'à une place libre, à 32 blocs au plus. **Il n'écrase jamais rien** |
| Un jumeau est cassé | l'autre reste allumé et le rebâtit au passage suivant |
| Les deux sont cassés | la paire s'oublie |
| Le sceau est changé | une nouvelle paire ; l'ancien jumeau s'éteint |

### Ce qui traverse

| Traverse | Ne traverse pas |
|---|---|
| le joueur, son sac, son armure, son coffre des kami (`shinbitsu`), son expérience, ses effets | les projectiles |
| sa monture, ses passagers, ses bêtes en laisse, ses compagnons debout à moins de 8 blocs | les monstres, sauf s'ils sont tenus en laisse |
| un chariot ou une barque, avec sa charge | l'eau, la lave, le feu |
| un objet jeté dans le voile | un bloc poussé par un poussoir |

Aujourd'hui **seuls les joueurs passent un portail** (`server/src/realms.rs:177`). Faire passer les bêtes est indispensable : sans elles, on ne peut pas emmener un élevage d'un pays à l'autre.

### La vie d'un monde à l'autre

| Sujet | Règle |
|---|---|
| Lit | il marche dans chaque pays. On réapparaît à son dernier lit, dans le pays où il est. Aujourd'hui, un lit hors de la surface explose (`server/src/lib.rs`, `sleep`) |
| Mort | le butin reste dans le pays où l'on est mort |
| Heure | ★ une demi-journée d'écart : quand il fait nuit au Japon, il fait jour aux USA |
| Dormir | la nuit passe quand tous les joueurs du **même pays** dorment. L'horloge commune avance, donc l'autre pays change d'heure aussi |
| Météo | chaque pays a la sienne |
| Cartes, boussoles | une carte montre le pays où elle a été dressée ; la boussole aimantée s'affole ailleurs |
| Chat et amis | communs à tous les pays ; la liste des joueurs dit où est chacun |
| Bordure | la même dans tous les pays |
| Yomi, Takamagahara | ★ ils restent au Japon. Un torii d'obsidienne ne s'allume pas aux USA |
| Mini-jeux | rien ne change : pas de portail |
| Mondes existants | les portails y marchent sans rien refaire. Le monde des USA naît à la première visite |

★ : choix proposé, voir [les décisions](../plan-usa.md#les-décisions-à-prendre).

### Où l'on naît

**Par défaut, c'est le hasard.** Quand on crée un monde, le jeu tire au sort le pays où l'aventure commence : aujourd'hui le Japon ou les USA, plus tard n'importe lequel des pays disponibles, tous à chances égales.

**Un réglage permet de choisir.** Dans les paramètres du monde, avant de créer la partie, la ligne « Pays de départ » propose : *Aléatoire* (déjà choisi), *Japon*, *USA*, puis chaque pays qui s'ajoutera. Elle se remplit toute seule depuis la liste des pays.

| Cas | Règle |
|---|---|
| Plusieurs joueurs | un seul tirage par monde : tous naissent dans le même pays, donc ensemble |
| Même graine | même pays tiré : partager une graine partage aussi le départ |
| Après la création | le pays est écrit dans la sauvegarde et ne change plus, même quand de nouveaux pays sortent |
| Mort sans lit | on réapparaît dans son pays de naissance |
| Monde déjà existant | il reste né au Japon |
| Pays encore en chantier | il n'entre pas dans le tirage. Les USA y entrent à la fin de l'étape 3, quand on peut vraiment y vivre |
| Yomi, Takamagahara | jamais dans la liste : ce ne sont pas des pays |
| Serveur dédié | la même option, au lancement et dans le fichier de règles |
| Mini-jeux | rien ne change |

À l'arrivée, le nom du pays s'affiche en grand. On rejoint les autres pays par un portail, quel que soit celui du départ : chaque sceau se fabrique avec des matières communes.

**Un mot à changer dans les réglages.** Le type de monde « Un seul pays » désigne aujourd'hui un seul **biome**. À côté de « Pays de départ », il tromperait tout le monde : il devient « Un seul biome ».

## 3. Dans le code

**Une fiche par pays.** `shared/src/terre.rs` porte la liste des mondes. Chaque ligne dit : son nom, son sceau, ses couleurs, son décalage d'heure, s'il a un ciel, une nuit, une météo et des lits, puis son générateur, ses naissances, ses villages, ses butins et ses musiques. **Ajouter un pays, c'est ajouter une ligne et son contenu**, sans toucher au reste.

**Les numéros.** 0 le Japon, 1 Yomi, 2 Takamagahara, 3 réservé au [monde Astral](#4-avec-le-plan-astral), 4 les USA, puis les suivants.

**La graine porte le pays.** Presque toutes les fonctions du générateur ne reçoivent qu'une graine : `pays_at(seed, x, z)`, `column(seed, x, z)`. On ajoute le pays dans `Seed` (`shared/src/gen.rs:25`), à côté du type de monde qui s'y trouve déjà. Le générateur, le serveur et le client savent alors où ils sont sans un paramètre de plus. Le nombre de la graine est aussi brassé avec le pays : plusieurs mémoires du générateur sont rangées par ce seul nombre (`shared/src/shukuba.rs:76`, `shared/src/jingu.rs:203`), et le Japon et les USA s'y mélangeraient.

**Les fichiers.** La règle actuelle suffit : `monde_d4.bin` et `d4_c_X_Z.bin`. Rien ne bouge pour le Japon.

## 4. Avec le plan Astral

Le plan Astral du 17 décembre n'est pas commencé, et il touche les mêmes endroits : la liste des mondes et le passage. Deux points à retenir.

- L4 et L5 lui servent aussi. Les faire d'abord évite de les faire deux fois.
- L'Astral est « l'autre face » d'un pays. Chaque pays pourra avoir la sienne, avec ses propres légendes. Le numéro 3 est gardé pour celle du Japon.

## 5. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **P1** | La fiche de pays, et le pays dans la graine | L5 | le Japon passe par elle ; mille chunks tirés au hasard sont identiques à avant |
| **P2** | Un monde USA provisoire : un relief, de l'herbe, rien d'autre | P1 | on s'y rend par une commande d'opérateur |
| **P3** | La pierre de passage, le sceau, le cadre, le voile et leurs recettes | L2, P2 | un portail s'allume et s'éteint comme un torii |
| **P4** | La paire : registre, jumeau à l'identique, terrain difficile | P3 | chaque cas du tableau « La paire » a son essai |
| **P5** | Le voyage du joueur, avec tout ce qu'il porte | P4 | cent allers-retours : même sac, même place, aucun objet perdu ni doublé |
| **P6** | Le voyage des bêtes, des montures, des chariots, des barques et des objets jetés | P5 | une vache en laisse passe ; rien n'est doublé si le jeu se coupe au milieu |
| **P7** | Lit, mort et réapparition par pays | P5 | on dort aux USA, on y réapparaît |
| **P8** | Heure décalée et météo par pays | P5 | nuit d'un côté, jour de l'autre ; il pleut d'un seul côté |
| **P9** | Cartes, boussoles, liste des joueurs, F3, extensions, relectures | P5 | aucune ne dit « Surface » aux USA |
| **P10** | L'écran de voyage : fondu, nom du pays, musique d'arrivée | P5, L7 | pas d'image figée pendant le chargement |
| **P11** | Le pays de naissance : tirage au hasard par défaut, réglage « Pays de départ » à la création, option du serveur, « Un seul pays » renommé « Un seul biome » (`client/src/reglages.rs`, `shared/src/rules.rs`, `find_spawn` et `spawn_spot` du serveur) | P7 | sur mille graines, chaque pays disponible sort à parts égales ; un pays choisi sort toujours ; un vieux monde reste au Japon ; on meurt sans lit et on renaît dans le bon pays |

**Les choix faits en programmant :**

- Le sceau japonais se fait d'un hōi-ban, de quatre lingots d'akagane et de quatre poudres de reiseki : rien que des matières communes à tous les pays.
- Les USA n'entrent pas encore dans le tirage du pays de départ : ils y viendront à la fin de l'étape 3, quand on pourra y vivre. On peut déjà les choisir ; la liste les dit « en chantier ».
- Aucune créature ne naît aux USA tant que l'étape 3 n'a pas apporté les siennes.
- Si tout est bâti à 32 blocs à la ronde, le jumeau se pose au-dessus, sur sa dalle.
- À l'arrivée, l'écran reste fermé, dans la couleur du pays, jusqu'à ce que les abords soient là (8 secondes au plus). Les USA jouent pour l'instant la musique du jour.

**À la fin de P6, l'idée se juge en jeu**, avant de créer le moindre contenu américain.

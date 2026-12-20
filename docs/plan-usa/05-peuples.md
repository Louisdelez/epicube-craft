# 05. Les gens : peuples, histoire, croyances, fêtes (lots H)

> C'est la fiche qui fait qu'on est aux USA, et pas dans un autre monde de blocs. C'est aussi la plus facile à rater.

## 1. Quelle Amérique ?

Le Japon du jeu est un Japon de légende : il mélange les époques. L'Amérique fait pareil. **Chaque région vit à l'époque qui l'a rendue célèbre**, et rien ne dépasse 1930 environ ★.

| Région | Époque | L'image |
|---|---|---|
| Côte atlantique nord | 1700 à 1850 | ports baleiniers, églises blanches, phares |
| Appalaches | 1850 à 1920 | cabanes en rondins, mines, violons |
| Delta et bayou | vers 1900 | balcons de fer, bateaux à aubes, jazz |
| Grandes Plaines | vers 1870 | chariots, maisons de terre, moulins à vent |
| Far West | vers 1880 | saloons, mines d'or, trains |
| Sud-Ouest | de toujours à aujourd'hui | pueblos de terre, ranchos |
| Grandes villes de l'est et des lacs | vers 1930 | gratte-ciel art déco, métro aérien |
| Côte pacifique | vers 1900 | collines, tramways, Japantown |

**L'esprit du pays**, ce qu'on doit ressentir sans qu'un texte le dise : l'espace et la route, se débrouiller seul, aider le voisin, recommencer ailleurs, les histoires exagérées autour du feu, les cent origines dans une même rue.

## 2. Les premières nations

Elles sont là avant tout le monde, et **elles sont là aujourd'hui**. Le jeu les montre au présent.

| Région | Nations | Habitat réel |
|---|---|---|
| Nord-Est | Haudenosaunee | maison longue |
| Côte atlantique, Grands Lacs | Wampanoag, Ojibwés | wigwam |
| Sud-Est | Cherokees, Séminoles | maison de bois et torchis, chickee sur pilotis |
| Plaines | Lakotas, Cheyennes | tipi |
| Haut Missouri | Mandans, Hidatsas | hutte de terre |
| Sud-Ouest | Pueblos | villages de terre à étages |
| Sud-Ouest | Diné (Navajos) | hogan |
| Côte nord-ouest | Makahs, Chinooks | grande maison de planches |

Sources : [types d'habitat](https://www.history.com/articles/traditional-native-american-homes), [guide du musée national des Indiens d'Amérique](https://americanindian.si.edu/nk360).

**Les règles, sans exception.**

1. On dit le nom de la nation, jamais « Indien » tout court.
2. Ils ne sont **jamais des ennemis**, ni du butin. Leurs villages ne se pillent pas : leurs coffres sont à eux.
3. Pas de masque sacré, pas de coiffe de plumes à ramasser, pas de cérémonie à « jouer ». *Assassin's Creed III* a retiré des masques à la demande de ses conseillers ([ICT](https://ictnews.org/lifestyle/oregon-trail-to-assassins-creed-right-and-wrong-native-american-portrayals-in-video-games/)).
4. Ils enseignent ce qu'ils savent mieux que personne : le canoë, le manoomin, les Trois Sœurs, le travail de la turquoise, le tissage, le bison.
5. ★ **Des lecteurs de ces nations relisent cette partie avant qu'elle soit publiée.** Tant que ce n'est pas fait, les lots H3 et H4 restent hors de toute version.

## 3. Ceux qui ont fait le reste

| Apport | À montrer |
|---|---|
| **Afro-Américains** | banjo (né chez les Africains réduits en esclavage et leurs descendants, [Smithsonian](https://music.si.edu/spotlight/banjos-smithsonian)), blues, jazz né à La Nouvelle-Orléans ([NPS](https://www.nps.gov/jazz/learn/historyculture/history_early.htm)), gombo, barbecue, riz de Caroline, cow-boys noirs, courtepointes |
| **Chinois** | des milliers d'ouvriers du premier chemin de fer transcontinental, fini le 10 mai 1869 ([NPS](https://www.nps.gov/gosp/learn/historyculture/chinese-labor-and-the-iron-road.htm)) ; quartiers de Californie |
| **Mexicains** | le lasso, le rancho, le rodéo, le maïs en galettes |
| **Japonais** | Japantown de San Francisco, bâtie après le séisme de 1906 ([source](https://en.wikipedia.org/wiki/Japantown,_San_Francisco)) |
| **Irlandais, Allemands, Italiens, Juifs, Scandinaves…** | violon, saucisses, pizzas, bagels, granges rouges |

**Les pages noires.** L'esclavage, les terres prises, les camps de 1942 pour les Américains d'origine japonaise ont existé. Le jeu n'en fait ni décor ni mécanique : pas de plantation « jolie ». Le carnet de route les dit, simplement, là où le joueur passe.

## 4. Le pont entre les deux pays

Le Japon et les USA ont une vraie histoire commune. Elle sert de fil au joueur qui passe le portail.

| Histoire vraie | En jeu |
|---|---|
| **Nakahama Manjirō**, naufragé recueilli en 1841 par un baleinier américain, élève à Fairhaven, rentré au Japon ([Smithsonian](https://www.smithsonianmag.com/history/the-shipwrecked-teenager-who-helped-end-japans-isolationist-era-180982199/)) | un personnage du port baleinier, inspiré de lui, parle les deux langues et lance le voyageur |
| **Perry, 1854** : une petite locomotive et un télégraphe offerts ([MIT](https://visualizingcultures.mit.edu/black_ships_and_samurai/bss_essay07.html)) | la quête « Le cadeau » : rapporter au Japon le plan du télégraphe |
| **Les cerisiers de 1912, les cornouillers de 1915** | la quête « Deux arbres » : planter dans chaque pays l'arbre de l'autre |
| **Le baseball**, enseigné à Tokyo vers 1872 par Horace Wilson ([source](https://en.wikipedia.org/wiki/Horace_Wilson_(professor))) | un terrain se trace dans les deux pays, le même jeu |

## 5. Villages et métiers

Douze styles de lieux habités : port baleinier, village de Nouvelle-Angleterre, hameau des Appalaches, quartier créole, ville de la prairie, ville du Far West, camp de mineurs, rancho, village de la vallée centrale, Japantown, quartier chinois, quartier art déco. Les villages des nations s'y ajoutent (§ 2).

Ils utilisent le système de commerce actuel (`shared/src/trade.rs`, `server/src/village.rs`) : un métier par poste de travail, cinq niveaux, une demande qui change les prix.

| Métier neuf | Poste | Vend surtout |
|---|---|---|
| Fermier | silo à maïs | farine, graines |
| Rancher | poteau d'attache | selles, lasso, cuir de bison |
| Forgeron | enclume de chariot | outils, rails |
| Charpentier | scie à ruban | bardeaux, bois du pays |
| Prospecteur | batée | or de rivière, turquoise |
| Télégraphiste | table à télégraphe | cartes, nouvelles des structures proches |
| Cuisinier | fumoir à barbecue | plats |
| Musicien | piano droit | instruments, rouleaux |
| Couturière ou couturier | machine à coudre | toile, courtepointes |
| Pêcheur | casier à homards | poissons, homards |
| Libraire | presse | livres, enchantements |
| Médecin | vitrine d'apothicaire | remèdes |
| Cheminot | signal | pièces de train |

**La monnaie** ★ : le dollar d'argent. Un comptoir de change, dans chaque port, échange un koban contre un dollar.

**Ce que font les gens, et pas les Japonais du jeu** : s'asseoir sous le porche le soir, saluer de la main, **élever une grange ensemble** (un chantier de village où chacun pose des blocs, joueurs compris), tenir une réunion où l'on vote le prochain bâtiment.

## 6. Les lieux

Le Japon a ses sanctuaires, ses kofun et ses yagura. Voici leurs équivalents.

| Lieu | Où | Intérêt |
|---|---|---|
| Phare | côtes | gardien, lampe, escalier ; guide les barques |
| Baleinier échoué | côte atlantique | coffres, harpon |
| Pont couvert | Nouvelle-Angleterre | arrête le Cavalier sans tête |
| Cabane de trappeur | montagnes | premier abri, carte au trésor |
| Village en ruine des falaises | plateau rouge | on regarde, on ne pille pas : rien à prendre |
| Ville fantôme | déserts | hors-la-loi, banque, mine |
| Mine d'or | Sierra | rails, filons, mineur fantôme |
| Tunnel de John Henry | Appalaches | le boss du Marteau à vapeur |
| Fort abandonné | plaines | donjon moyen |
| Ranch | plaines et Texas | chevaux, rodéo |
| Gare et pont à chevalets | plaines, Rocheuses | morceaux de voie à réparer |
| Train fantôme | voies, pleine lune | passe à toute vitesse ; on peut y monter |
| Bateau à aubes | fleuve | il navigue vraiment ; salle de jeux, coffres |
| Épave du Golfe | Golfe | pirates, trésor |
| Cirque itinérant | partout | s'installe trois jours puis repart |
| Drive-in, station-service | vers 1930, bord de route | nourriture, pétrole |
| Gratte-ciel | villes | donjon vertical : étages, ascenseur, coffre au sommet |
| Métro abandonné | sous les villes | donjon souterrain |
| Observatoire | montagnes | montre la lune, vend des longues-vues |
| Champ de maïs labyrinthe | plaines, automne | épouvantails, coffre au centre |
| Chariots en cercle | plaines | halte : feu, soupe, histoires |
| Tour à eau, moulin à vent, grange rouge, silo | plaines | le paysage |

**La voie ferrée relie les villes.** Le jeu a déjà des rails et une locomotive à charbon (le kikansha). Le plan ajoute de vraies lignes à réparer de village en village.

## 7. Croyances, fêtes, jeux

**Huit fêtes**, une par pleine lune, à tour de rôle : le cycle complet fait soixante-quatre jours de jeu.

| Fête | Ce qui se passe |
|---|---|
| Mardi gras | défilé, masques, colliers lancés des balcons |
| Foire du comté | concours : la plus grosse courge, la plus belle vache, la meilleure tarte |
| Juneteenth | repas commun, musique ; célébrée depuis 1866 au Texas ([source](https://en.wikipedia.org/wiki/Juneteenth)) |
| 4 Juillet | feux d'artifice, fanfare, barbecue |
| Fête des moissons | les Trois Sœurs, danse de grange |
| Halloween | lanternes de courge, bonbons, monstres plus nombreux et costumés |
| Thanksgiving | grand repas ; un personnage wampanoag dit aussi ce que ce jour a de triste pour les siens ([source](https://www.pilgrimhall.org/thanksgiving-national-day-of-mourning/national-day-of-mourning/)) |
| Noël | neige, sapin, chants |

**Les lieux de prière** sont divers, sans culte à jouer : église blanche, église noire et son gospel, synagogue, temple bouddhiste de Japantown.

**Les jeux.** Baseball (neuf joueurs ou habitants pour compléter), rodéo, course de chevaux, concours de pêche, fer à cheval, banjo.

**Les récits autour du feu.** Assis la nuit près d'un conteur, on entend une histoire exagérée : Paul Bunyan, John Henry, Johnny Appleseed, Pecos Bill. Chacune lance une quête, et sa récompense est un objet de légende ([fiche 06](06-objets.md)).

**Le carnet de route** remplace un manuel. Il se remplit seul : lieux vus, bêtes, plats, mots, histoire vraie de chaque chose. C'est là que vont les sources et les pages noires.

**La langue.** Les noms des choses restent américains quand le mot dit le pays (bayou, rancho, hogan), comme le Japon garde kamado ou tansu. Le jeu les traduit et les explique en français, anglais et japonais.

## 8. Les lots

| Lot | Ce qu'on fait | Dépend de | C'est fini quand |
|---|---|---|---|
| **H1** | Le générateur de villages par pays, sur la base de `shared/src/haichi.rs` | P1, T4 | un village vide américain se pose sur chaque terrain |
| **H2** | Le premier village complet : la ville de la prairie | H1, O2 | on y dort, on y commerce |
| **H3** | Les nations : villages, savoirs, échanges | H1 | **relu par des lecteurs de ces nations** |
| **H4** | Les textes du carnet sur les nations et les pages noires | H3 | idem |
| **H5** | Les treize métiers, leurs postes, leurs offres, le dollar | H2, L2 | chaque métier a cinq niveaux ; aucun échange en boucle ne rapporte |
| **H6** | Villages de l'est : port, Nouvelle-Angleterre, Appalaches, quartier créole | H2 | chacun se reconnaît au premier regard |
| **H7** | Villages de l'ouest : Far West, mineurs, rancho, vallée centrale, Japantown, quartier chinois | H2 | idem |
| **H8** | La ville art déco : rues, gratte-ciel, métro | H2 | se génère sans ralentir le jeu |
| **H9** | Les petits lieux : phare, cabane, ponts, fort, moulins, chariots, bord de route | T4 | chacun se trouve en moins de vingt minutes |
| **H10** | Les donjons : ville fantôme, mine d'or, métro, gratte-ciel, épave | H9, V15 | butins équilibrés contre ceux du Japon |
| **H11** | Les voies ferrées à réparer, les gares, le train fantôme | H7 | on relie deux villages par le rail |
| **H12** | Le bateau à aubes et le cirque qui bougent | H9 | ils ne perdent ni passager ni coffre |
| **H13** | La vie des gens : porche, grange commune, réunion de village | H5 | une grange se bâtit à plusieurs |
| **H14** | Les huit fêtes | H5, P8 | un cycle entier passé en accéléré |
| **H15** | Les jeux : baseball, rodéo, concours | H14 | une partie de baseball se finit à deux joueurs |
| **H16** | Les conteurs et leurs quêtes ; le pont Japon et USA | H5, P5 | « Deux arbres » se joue du début à la fin |
| **H17** | Le carnet de route, les sources, les trois langues | H16 | chaque objet américain a sa ligne |

**Les choix faits en programmant (H1, H2 et H5) :**

- Un village d'un pays se tire dans une grille de 34 chunks, comme ceux du Japon. La ville de la prairie se bâtit sur un plan (une grand-rue, ses boutiques, les maisons, les fermes derrière) et non pièce à pièce : elle a toujours ses treize postes, son école, sa grange et sa place. Elle se pose dans les hautes herbes, les herbes courtes, les dunes herbeuses, le Texas et la savane.
- Le sol monte ou descend jusqu'à la ville : pas de falaise au bout de la rue, pas de maison en l'air.
- Les métiers de cette étape sont ceux de la prairie : fermier, forgeron, marchand, menuisier, éleveur, meunier, tisserand, trappeur, orpailleur, docteur, instituteur, télégraphiste, cuisinier. Le pêcheur, le cheminot et le musicien sont venus avec les ports, les gares et le quartier créole (H6, H11).
- Les cinq niveaux s'appellent novice, apprenti, compagnon, expert et maître. Tout se paie en dollars d'argent.
- Le comptoir de change est chez le **marchand**, dès son premier niveau, un pour un dans les deux sens, au même prix pour tous. Un essai cherche, parmi toutes les offres des deux pays, une boucle qui rapporterait : il n'y en a pas.
- Sous la ville, le sol reste plein : ni grotte, ni ravin, ni suintement de pétrole à moins de dix blocs. Au pied des maisons, l'herbe haute est fauchée. Une planche adoucit chaque ressaut de la rue.
- Aucun Nio ne garde une ville américaine. Un tonneau y est un tonneau : il ne fait pas un pêcheur.

**Les choix faits en programmant (H3, H4, H6 à H9, H11 à H17) :**

- **Les nations sont éteintes.** Leurs douze villages (H3) et leurs textes (H4) sont programmés, mais aucun monde n'en montre un tant que `OUVERTES` vaut `false` dans `shared/src/usa/nations.rs`. Pour les faire relire, on lance le jeu avec `EPICUBE_NATIONS=1`. Les pages noires du carnet (l'esclavage, la piste des Larmes, les camps de 1942, la loi de 1882) et la voix wampanoag de Thanksgiving suivent la même règle. Les villages des nations n'ont ni vote, ni cirque, ni fête : ce n'est pas au jeu d'en inventer pour elles.
- Chaque sorte de ville a ses contrées ; les petits lieux se tirent dans leur propre grille, entre les villes.
- **Le rail.** Une voie relie deux villes voisines, avec quelques trous. Le dernier trou comblé ouvre la ligne : le train de passagers s'arrête alors à chaque gare. Le train fantôme passe les nuits de pleine lune.
- **Le cirque** vient trois jours sur vingt-quatre, dans chaque ville à son tour. Il ne se pose que sur un terrain libre et ne reprend que ses propres blocs. Un cavalier est déposé avant le départ ; un tonneau où l'on a rangé quelque chose reste.
- **La réunion** se tient à mi-chemin de deux fêtes. Un joueur a une voix, chaque habitant présent aussi. Le bâtiment voté monte sous les yeux des joueurs, bloc par bloc ; chaque bloc apporté en vaut quatre. On abat les arbres du terrain d'abord, mais jamais on ne bâtit sur ce qu'un joueur a posé.
- **Les fêtes** tombent à la pleine lune, tous les huit jours. Le décor n'occupe que des cases vides, et s'en va le lendemain.
- **Le baseball** se joue partout, au Japon aussi : quatre bases en losange suffisent. Trois manches, cinq frappeurs par équipe, des habitants complètent.
- **Les conteurs** lancent chacun un défi. Les objets de légende (O9) viendront à l'étape 6 ; le jeu retient qui a déjà gagné, et les leur donnera.
- **Manzō**, au port baleinier, est inspiré de Nakahama Manjirō sans porter son nom. Il donne « Deux arbres » puis « Le cadeau ».
- **Le carnet** tient environ trois cents lignes en trois langues. Un essai refuse tout objet, bloc, bête ou lieu d'Amérique qui n'aurait pas la sienne.

**Les choix faits en programmant (H10) :**

- Six donjons. La ville fantôme et sa banque, la mine d'or, le galion des noyés dans le Golfe et le tunnel de John Henry se tirent dans la grille des petits lieux, plus au large. Le métro abandonné est sous la grande ville ; la tour vide en est le plus haut immeuble.
- On monte dans la tour par l'ascenseur : debout sur la plaque, un clic monte, un clic accroupi descend. Le coffre est au sommet.
- Le tunnel ne se creuse que sous une vraie colline : sa grande salle reste couverte de terre.
- Les gardiens tiennent dans des stèles maudites, comme celles du Japon.
- Les coffres ont été réglés sur ceux du kofun, de la cité de Kurayami et de la mine du Japon.

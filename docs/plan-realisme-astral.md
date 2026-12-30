# Monde Astral et réalisme : le plan

> Ce plan répond à la demande du 10 décembre : un jeu réaliste, où l'on rebâtit une civilisation de A à Z, et un monde Astral. Il dit où en est le jeu au 30 décembre (commit `811a6e69`) et tout ce qui reste à faire pour que les deux demandes soient entièrement servies. C'est un plan : il ne programme rien, et rien de ce qu'il décrit n'a été lancé.

## 1. En bref

Depuis la demande, le jeu a beaucoup reçu, par d'autres chantiers que celui-ci :

- **la Terre à 1:1** ([plan de la Terre](plan-terre.md)) : le Japon, les USA et la Suisse y sont posés à leur vraie place, avec les vrais gisements, les vraies plantes, les vraies bêtes et le vrai climat ;
- **l'Astral** ([fiche 09 du plan de la Terre](plan-terre/09-pays-et-astral.md)) : le double de la Terre, où vivent les êtres inventés et où rien ne se bâtit ni ne se casse ;
- **le vrai système scientifique** ([plan de la science](plan-science.md)) : la redstone a laissé la place au vrai courant, les machines sont des pièces qu'on dessine, les fours chauffent à de vraies températures, et l'on va jusqu'à l'ordinateur.

Un premier plan de 260 lots avait été écrit avant tout cela. Celui-ci le remplace et ne garde que **ce qui reste** : **155 lots**, rangés en huit fiches et treize étapes. La page [Ce que sont devenus les 260 lots](plan-realisme-astral/etat-des-lots.md) dit où en est chacun des anciens.

Ce qui reste, en quelques mots :

- **Astral.** On y passe encore par une commande. La vasque, le retour par l'eau et la mort qui mène dans l'Astral ne sont pas faits ; ce qui n'est pas fait de blocs (cadres, barques, trains, engins) ne s'y voit pas.
- **Réalisme.** Le jeu a les lois, pas encore le chemin. On y coupe toujours un arbre au poing. Il manque le début (mains nues, un feu qu'il faut gagner, un vrai abri, une eau qu'il faut choisir), le corps blessé et vêtu selon la matière, la température d'un lieu, les machines mues par un arbre, le réseau qui porte le courant au loin, la cuisine libre et les réserves pour l'hiver, des murs qui isolent selon leur matière, la parole à portée de voix et les lignes, les saisons qu'on voit, et tout ce qui guide : les âges, le compagnon, les buts.
- **Preuve.** Aucun essai ne joue encore un âge du début à la fin, et les essais de la Terre et de l'Astral ne tournent que là où se trouvent les 175 Go de données.
- **Ordre.** D'abord les prérequis, qui rendent le reste prouvable ; puis l'Astral, votre demande la plus précise ; puis les dix âges, dans l'ordre du rapport. Chaque étape se livre seule.

78 décisions vous reviennent ([§ 6](#6-les-décisions-qui-vous-reviennent)). Les plus pressantes : garder la vasque alors que vous avez dit « je ne veux pas de portail », ce que deviennent les portails de l'au-delà, et la parole à portée de voix.

## 2. Ce que le jeu a déjà

| Ce que vous avez demandé | Ce que le jeu a aujourd'hui | D'où cela vient |
|---|---|---|
| Un monde Astral, double du monde normal | Le monde 3 (`shared/src/terre.rs:19`), double de la Terre : il emprunte ses cubes et recopie ce qui y change au tick suivant (le pas de calcul suivant du serveur, donc presque aussitôt) ; rien ne s'y écrit ; on y passe et on en revient au même endroit par `/astral` ; seuls les êtres inventés y naissent | plan de la Terre, [fiche 09](plan-terre/09-pays-et-astral.md) |
| Rien d'inventé dans le monde normal | Sur la Terre, aucun être inventé et aucun portail ; ce qui est inventé dans les poches reste dans une besace quand on y revient | plan de la Terre, [fiche 09](plan-terre/09-pays-et-astral.md) |
| Un monde réel | La Terre entière à 1:1 : relief, roches, 149 419 gisements, 847 écorégions (828 avec leurs plantes observées), 219 espèces de bêtes tenues une à une et, en plus, celles que l'atlas des espèces fait naître là où on les a vues, climat, vents, courants, cyclones, fuseaux horaires, et les chemins de fer du Japon, des États-Unis et de la Suisse | plan de la Terre, fiches [08](plan-terre/08-richesses-et-vie.md), [10](plan-terre/10-trains.md), [11](plan-terre/11-tout-sur-terre.md), [12](plan-terre/12-air-mer-et-heure.md) |
| La matière d'abord (rapport, § 2 à 6) | 118 éléments et 6 196 minéraux ; tout objet se pèse et les recettes conservent la matière ; fours à vraie température, réduction des minerais, alliages ; le kamado ne donne plus de métal | éléments et minéraux : plan de la Terre, [fiche 11](plan-terre/11-tout-sur-terre.md) ; le reste : plan de la science, étape S4 et [audit](plan-science/04-audit.md) |
| L'énergie et les machines (§ 7, 11, 12) | Des pièces libres qu'on dessine à l'atelier, le vrai courant, l'eau sous pression, la vapeur, des véhicules assemblés | plan de la science, étapes S1, S2, S3, S7 |
| L'électronique, la radio, l'informatique (§ 8 à 10) | Transistors, logique, radio et ses interférences ; circuits écrits et gravés, processeur, mémoires, langage, écran et clavier | plan de la science, étapes S5, S6 |
| Le vivant (§ 13 à 15) | La vraie terre, 34 cultures, les bêtes, le corps (faim, soif, vitamines, chaud, froid), les vivres qui se gâtent, le gibier | plan de la science, étape S8 |

Deux choses ont changé le fond du premier plan :

- **Il n'y a pas de « profil réaliste ».** Le vrai système est le jeu lui-même. Ce qui peut gêner une partie se règle par des règles du jeu (`shared/src/gamerules.rs:171` à `174`) : `vrai_vivant`, `vrai_corps` et `vivres_perissables`, vraies par défaut, et `rythme_du_vivant`, à 1 (la réalité) par défaut. Le plan fait de même pour ce qu'il ajoute.
- **L'Astral est l'autre côté de la Terre, et d'elle seule.** Les anciens mondes par pays n'en ont pas. Une partie ouverte sans les données de la Terre n'a aujourd'hui ni Terre ni Astral : elle commence, sans rien dire, dans l'ancien Japon (`server/src/lib.rs:1375`).

## 3. Le monde Astral, point par point

| | Ce que vous avez demandé | Aujourd'hui | Ce qui reste | Lots |
|---|---|---|---|---|
| 1 | Une autre dimension, « le monde Astral » | Fait : le monde 3, que le jeu appelle « l'Astral, le monde des légendes » | rien | — |
| 2 | La réplique exacte et vivante du monde normal : même terrain, et tout ce qu'on y bâtit ou y casse | En partie. Les blocs suivent, au tick suivant (`server/src/astral.rs:126`). Ce qui n'est pas un bloc ne s'y voit pas : cadres, présentoirs, barques, chariots, trains, engins, état des machines | Montrer ce décor sans qu'on y touche | A35 |
| 3 | On n'y casse ni n'y bâtit ; on s'y déplace et on s'y bat | Fait pour les gestes connus (`server/src/astral.rs:167`). Les gestes venus avec la science n'ont pas tous été tranchés, et l'on y pêche encore | Trancher chaque geste, dont celui d'enchanter, impossible aujourd'hui dans une partie sur la Terre ; prouver que ni créature, ni projectile, ni mort n'y écrit ; faire que ce qu'un joueur fait dans l'Astral ne dérange plus ceux de la Terre (vibrations, barre de vie d'un grand être, cordée) | A31, A33, A37 |
| 4 | Les êtres qui n'existent pas ne vivent que là, et il n'y a qu'eux | Fait pour les êtres des trois pays (`shared/src/fictif.rs:11`). Restes : un être nouveau non classé passe pour réel ; des orbes d'expérience naissent encore sur la Terre ; la pêche y rend encore de l'enchanté ; le Ryūjin, ses cristaux et les lieux du Yomi n'ont pas encore leur place dans l'Astral | Un essai qui échoue quand un être ou un objet n'est pas classé ; fermer ces restes ; reloger l'au-delà | A32, A48 |
| 5 | Les portails du Nether et de l'End se bâtissent dans le monde normal, mais ne s'allument et ne s'empruntent que depuis l'Astral | Non servi. Le 27 décembre vous avez dit : « je ne veux pas non plus de Nether ou de l'End, je ne veux pas de portail ». La cité céleste et Onigashima sont déjà des lieux de l'Astral ; le Yomi (le Nether d'Epicube) et Takamagahara (son End), comme mondes, ne se rejoignent pas depuis une partie sur la Terre | **Décision.** Le plan suit vos mots les plus récents et reloge l'au-delà dans l'Astral (A48) ; si vous gardez les portails, le lot A47 les fait à sa place | A48 ou A47 |
| 6 | On arrive exactement à la même position | Fait (`server/src/astral.rs:143`) | Passer sans tout recharger | A34 |
| 7 | On y entre par une grande vasque d'eau posée sur le sol, où l'on saute ; seulement depuis le monde normal | Reste à faire : on passe par `/astral`, ouverte à tous | La vasque, de vraie pierre et d'eau ; le saut | A39, A40 |
| 8 | On en revient en restant entièrement sous une eau profonde cinq secondes ; même position | Reste à faire | Le retour par l'eau ; `/astral` réservée aux opérateurs | A40 |
| 9 | À sa mort on renaît dans l'Astral, et il faut trouver de l'eau pour revenir | Reste à faire : on renaît sur la Terre (`server/src/lib.rs:7937`) | La mort mène dans l'Astral ; une sortie de secours, « la dérive », qui porte jusqu'à la berge la plus proche quand aucune eau n'est à portée, car la Terre est à 1:1 ; passer sans l'ouvrir une porte qu'une main ouvrirait, pour ne pas rester enfermé chez soi | A41, A42, A43, RV36 |

**Ce que le joueur vivra quand l'étape sera faite.** Sur la Terre, il bâtit une vasque de pierre et la remplit. Il y saute : il se retrouve au même endroit, dans le même paysage et les mêmes maisons, mais ses voisins n'y sont plus, les machines ne s'y manient pas, et les êtres des légendes rôdent. Il ne peut rien y poser ni rien y casser ; il peut s'y battre. Pour rentrer, il lui faut une eau assez profonde pour s'y tenir tout entier, cinq secondes. S'il meurt, sur la Terre comme dans l'Astral, c'est dans l'Astral qu'il se relève, et c'est encore l'eau qui le ramène.

Les autres lots de la fiche ([01](plan-realisme-astral/01-astral.md)) règlent le reste (boussoles et cartes, lieux d'épreuve ; les montures sont aux lots RT24 et RT31 de la fiche 02), ouvrent le passage aux mods et donnent à l'Astral sa musique et ses signes.

## 4. La feuille de route

Chaque étape se livre seule. Un lot ne dépend jamais d'une étape plus tardive. Les dix âges sont ceux du rapport (§ 25) ; ils servent de grille, pas d'arbre obligé. **Un âge est fini quand un essai le joue en partant du précédent, sans objet donné** : c'est son épreuve, dernière ligne de chaque étape. Les épreuves s'enchaînent, sauf celle de l'âge 5, qui attend le plan de la science : elle forme une branche à part, que seule la dernière épreuve exige.

Chaque lot porte une taille (petit, moyen, gros) dans sa fiche et dans [la liste des lots](plan-realisme-astral/lots.md) : elle compare les lots entre eux, ce n'est pas une durée.

### Prérequis

Ce qui rend tout le reste prouvable. Aujourd'hui, un essai qui ouvre la Terre ou l'Astral se tait dès que les données manquent (`server/src/astral.rs:393`) : seuls des essais de tables tournent ailleurs que chez vous. Le lot RT29 fabrique une petite Terre d'essai ; les autres tiennent le protocole, l'atlas, les numéros de version, la publication et la mesure du temps de calcul, corrigent quelques défauts lus dans le code, et disent au joueur quand la Terre manque, au lieu de le faire naître au Japon sans un mot (RM25).

| Fiche | Lots (8) |
|---|---|
| [02 Le socle](plan-realisme-astral/02-socle.md) | RT24 Défauts lus dans le code · RT25 Garde du protocole · RT26 Zones d'atlas · RT27 Versions et documents justes · RT28 Publication · RT29 La petite Terre d'essai · RT30 Chronomètre complet |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM25 Quand la Terre manque |

**Finie quand** les essais de la Terre et de l'Astral tournent sur une machine qui n'a pas les données.

### Astral

Voir le § 3. Tout ce qui manque aux neuf points de la demande ; l'au-delà y est relogé (A48) si vous renoncez aux portails.

| Fiche | Lots (18) |
|---|---|
| [01 Le monde Astral](plan-realisme-astral/01-astral.md) | A31 Rien ne s'écrit dans l'Astral, et on le prouve · A32 Rien d'inventé sur la Terre, et on le prouve · A33 Tous les gestes tranchés · A34 Passer sans tout recharger · A35 Le décor qui n'est pas fait de blocs · A36 Un même lieu pour les boussoles et les cartes · A37 Chaque lien reste de son côté · A38 Les lieux d'épreuve et leur butin · A39 La vasque · A40 Sauter pour partir, plonger pour revenir · A41 Mourir mène dans l'Astral · A42 Les portes · A43 La dérive · A44 Reconnaître l'Astral · A45 Les mods et le passage · A46 Textes, guide et vitrine · A48 L'au-delà dans l'Astral |
| [02 Le socle](plan-realisme-astral/02-socle.md) | RT31 Chaque chose dans son monde |

**Finie quand** un joueur passe par la vasque, se bat dans l'Astral, revient par l'eau au même endroit, meurt et se relève dans l'Astral, et qu'aucun essai ne trouve un bloc écrit dans l'Astral ni un être inventé sur la Terre.

### Âge 1 — Survie primitive : feu, eau, nourriture, outils, abris

**Le jeu a** le corps (faim, soif, vitamines, chaud, froid), le climat réel du lieu, les plantes et le gibier réels. **Il manque le début** : les troncs et la roche cèdent encore au poing ; le feu ne se gagne pas (la torche sort allumée de la grille, le foyer se pose allumé) ; un simple bloc au-dessus de la tête vaut une maison, sans murs ni porte ; toute eau douce est saine, même celle d'une mare ; on ne saigne pas ; rien ne dit la saison, sinon la date de l'écran F3. Il manque aussi de quoi commencer sans outil (galets, branches mortes, fibres et herbe sèche ramassés à la main), la bête qu'on dépèce, la nuit blanche qui se paie, et la neige déjà là quand on naît en hiver. C'est aussi l'âge où la parole cesse de porter au monde entier, et où le joueur reçoit de quoi s'orienter : le compagnon, les buts, les pages du faire. Enfin le socle de la suite : sauvegardes, horloge, banc des parcours, une seule table des matières, l'origine de chaque nombre.

| Fiche | Lots (34) |
|---|---|
| [02 Le socle](plan-realisme-astral/02-socle.md) | RT32 Sauvegardes qui tiennent · RT33 L'heure qu'on change et le serveur vide · RT34 Le banc des parcours · RT35 Budgets · RT36 Atlas : budget et packs · RD12 D'où viennent les nombres |
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | RS21 Une seule table des matières · RS22 La composition ne se perd pas · RS23 Allumer sans métal · RS24 Le lieu clos · RD13 La chaleur des matières courantes |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC22 La parole porte à portée de voix · RC23 Annonces et repérage · RC24 Présence discrète · RC25 Hub et parties en ligne |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | RV30 Dire la saison · RV31 L'eau qu'on boit · RV32 Mouillé, abrité, premiers habits · RV33 Fatigue et sommeil · RV34 Plaies et premiers gestes · RV35 Chasser et dépecer · RV36 Le retour à la vie |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM26 Le relevé d'un lieu · RM27 La chaleur du sol · RM28 La neige déjà là · RM29 Nommer la roche · RM30 Ramasser à la main |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP32 Tout s'obtient depuis la nature · RP33 Inventions et âges · RP34 Mains nues · RP35 La première heure · RP36 Le compagnon · RP37 Les buts · RP38 L'encyclopédie du faire |

**Épreuve (RP35)** : de la naissance, mains nues, à l'abri fermé, à l'eau bouillie et au repas cuit, en une heure ; et qui passe la première nuit dehors en sort affaibli, mais vivant.

### Âge 2 — Agriculture et artisanat : cultures, élevage, poterie, textiles, conservation

**Le jeu a** la vraie terre, les cultures, les bêtes, les vivres qui se gâtent, un séchoir, un fumoir, le froid de la glace, un chariot attelé et quelques habits chauds. **Il manque** de quoi tenir une année : conserver selon les lois (sel, séchage, fermentation, glace taillée), la cuisine libre, les fibres filées et tissées, la soie, le cuir, des vêtements jugés sur leur matière, la charrue et la bête qui tire un engin dessiné, les maladies des cultures, une pêche qui suive partout l'eau où l'on est (aujourd'hui, la ligne ne rapporte des poissons du lieu que dans les lacs et rivières des États-Unis) ; l'élevage où que l'on soit né (en liberté, les bêtes de ferme qui suivent les lois de l'élevage ne naissent aujourd'hui que dans les Alpes) ; le chanvre, le mûrier, le latex et la résine pris où ils poussent ; la brouette, le traîneau et le radeau ; les saisons qu'on voit sur les arbres et au loin. Avec eux la température d'un lieu, qui sert le corps, les vivres et les fours ; le séchage, la cuisson et le broyage selon les lois plutôt qu'à la minuterie ; les signaux, les lettres cachetées et les colonies ; bâtir pour de vrai.

| Fiche | Lots (27) |
|---|---|
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | RS25 La température d'un lieu · RS26 Ce qui change tout seul · RS27 Sécher, cuire, broyer selon les lois · RS28 Pourquoi ça rate · RS29 Les sons de la matière |
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN40 Premiers transports |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC26 Signaux de feu et de son · RC27 Écrits · RC28 Colonies |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | RV37 Garde-manger · RV38 Cuisine libre · RV39 Conserver · RV40 Amender la terre · RV41 Plantes utiles et formes sauvages · RV42 Maladies et ravageurs des cultures · RV43 Élevage partout · RV44 Pêche selon l'eau · RV45 Labour et charroi · RV46 Fibres, étoffes, cuir · RV47 Vêtements portés · RD17 Ce que valent les aliments |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM31 Les saisons qu'on voit |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP39 Le poids compte · RP40 Passer l'hiver · RP41 Bâtir en vrai · RP42 Le compagnon explique · RP43 Traités |

**Épreuve (RP40)** : semer, récolter, conserver, se vêtir, et passer l'hiver.

### Âge 3 — Métallurgie : extraction, fours, métaux, alliages, outillage

**Le jeu a** les vrais gisements, les fours à vraie température, la réduction des minerais et les alliages. **Il manque** de quoi les trouver (prospecter, quatre roches nouvelles, les eaux et le sel), l'état d'un métal (durci au marteau ; la trempe et le recuit attendent le plan de la science) et des outils, des armes et des armures qui en dépendent, la balance et les premières mesures, la serrure, un habitant qui apprend le métier du joueur. Aujourd'hui, du minerai est aussi semé partout sous la Terre, loin de tout gisement : le plan le retire, sauf si vous préférez le garder (RM35, sur décision). Et les rivières reçoivent leur sens et leur débit (RM33), dont l'âge 4 a besoin.

| Fiche | Lots (14) |
|---|---|
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | RD14 L'état d'un métal · RS30 Outils de vraie matière |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC29 Propriété · RC30 Cloche et miroir |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | RV48 Cuisine fine et conserves |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM32 Roches nouvelles · RM33 Le cours des rivières · RM34 Eaux, sel et suintements · RM35 Sable de fer et minerais semés · RM36 Prospecter |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP44 Mesurer I · RP45 Du minerai à la lame · RP46 Armes et armures de vraie matière · RP47 Un habitant apprend |

**Épreuve (RP45)** : prospecter, fondre, allier un bronze, forger une lame et la durcir au marteau, poser une vitre.

### Âge 4 — Mécanisation : engrenages, transmissions, pompes, machines

**Le jeu a** les pièces libres, la rotation, l'eau sous pression, la vapeur. **Il manque** les engrenages éprouvés, les ressorts et les roulements, la rivière réelle qui pousse une roue, les machines de travail mues par un arbre (meule, martinet, scie, tour, presse, broyeur, laminoir), le levage, l'eau qui arrose un champ, les gaz des lieux clos, la mine qui tient ou s'effondre, la crue, la glace qui cède et l'incendie que nourrit la sécheresse (les tempêtes sont déjà là).

| Fiche | Lots (12) |
|---|---|
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN41 Engrenages et transmissions · RN42 La rivière, le vent, les bêtes · RN43 Les machines prennent l'effort d'un arbre · RN44 Lever et déplacer · RN45 L'eau qu'on déverse et qu'on reprend · RN46 Les gaz des lieux clos · RN47 La vapeur complète |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM37 La faune selon la saison · RM38 La mine tient ou s'effondre · RM39 Gaz des mines · RM40 Intempéries et incendies |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP48 La rivière travaille |

**Épreuve (RP48)** : une roue sur une vraie rivière moud, scie et pompe.

### Âge 5 — Chimie avancée : purification, synthèse, matériaux, médecine

**Le jeu a** la chimie calculée de l'étape S4. Ce qui lui manque en chimie est tenu par le plan de la science (sa fiche [03](plan-science/03-chimie.md), « Ce qui manque encore ») et n'est pas replanifié ici. **Ce plan ajoute** ce qui l'entoure : les maladies du corps et les soins, les protections au travail, les instruments, l'optique (loupe, lunette, microscope, prisme), le forage, les matières qu'un mod déclare.

| Fiche | Lots (10) |
|---|---|
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | RS31 Les matières d'un mod · RD15 Isolants et matières techniques |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | RV49 Maladies du corps · RV50 Soigner · RV51 Se protéger au travail |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM41 Forer |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP49 Le laboratoire · RP50 Armes à poudre · RP51 Mesurer II · RP52 Optique |

**Épreuve (RP49)** : le laboratoire ; elle attend le plan de la science.

### Âge 6 — Électrification : piles, générateurs, moteurs, réseaux

**Le jeu a** le vrai courant, les piles, les génératrices, les moteurs, les transformateurs et les instruments. **Il manque** ce qui relie le courant au reste du monde : le réseau qui porte le courant d'une génératrice à plusieurs maisons, le danger pour le corps, le feu qui gagne les blocs, l'aimant qui attire le fer (sonnerie, relais), la pile fabriquée qui se recharge, et quelques essais que les lois n'ont pas encore.

| Fiche | Lots (7) |
|---|---|
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN48 Les essais qui manquent aux lois · RN49 Le courant et le corps · RN50 Le feu passe au monde · RN51 L'aimant attire le fer · RN52 Piles et batteries · RN58 Le réseau : porter le courant au loin |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP53 La première ampoule |

**Épreuve (RP53)** : une roue, une génératrice, une ligne, et plusieurs maisons éclairées derrière leurs fusibles.

### Âge 7 — Télécommunications : télégraphe, téléphone, radio, relais

**Le jeu a** la radio, les ondes et la voix par les postes. **Il manque** la ligne de parole au long cours, sur les poteaux de l'âge 6, le télégraphe, le téléphone et son central, le relief entre deux antennes, le bouton qu'on tourne pour chercher une station, quelqu'un au bout du fil, et le sonar, qui lit le fond par l'écho.

| Fiche | Lots (8) |
|---|---|
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN53 Les pièces qui se règlent |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC31 La ligne · RC32 Télégraphe · RC33 Téléphone et central · RC34 Les ondes et le relief · RC35 Quelqu'un au bout du fil |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP54 Sonar · RP55 La réponse au bout du fil |

**Épreuve (RP55)** : hors de portée de voix, un mot passe par le télégraphe et une voix par le téléphone, dans les deux sens ; la ligne coupée, plus rien.

### Âge 8 — Électronique : semi-conducteurs, signaux, circuits complexes

**Le jeu a** les transistors, la logique, les lampes et l'oscilloscope. **Il manque** la lumière qui agit sur une pièce, le radiotéléphone complet (la voix passe déjà d'un micro à un poste, dans un seul sens ; restent le dialogue, le boîtier et le répéteur) et le fax ; le reste (silicium pur, radar, télévision) est à la liste du plan de la science ([fiche 05](plan-science/05-electronique.md)).

| Fiche | Lots (4) |
|---|---|
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN54 La lumière agit sur la matière |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC36 Radiotéléphonie · RC37 Fax |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP56 La voix sans fil |

**Épreuve (RP56)** : la voix sans fil, et une page envoyée au loin.

### Âge 9 — Informatique : logique, mémoire, calcul, réseaux

**Le jeu a** l'ordinateur : circuits écrits et gravés, processeur, mémoires, langage, écran, clavier ; deux ordinateurs s'écrivent déjà par un fil, dans un essai du noyau. **Il manque** la même liaison montrée dans le monde, puis la liaison au loin, par une vraie ligne ou par l'onde, et le partage d'un même fil à trois. Le vrai réseau et ses protocoles restent à la liste du plan de la science ([fiche 06](plan-science/06-informatique.md)).

| Fiche | Lots (2) |
|---|---|
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC38 Liaison de données |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP57 L'ordinateur du joueur |

**Épreuve (RP57)** : l'ordinateur du joueur, bâti de ses mains, parle au loin à un autre.

### Âge 10 — Civilisation avancée : infrastructures et technologies

**Le jeu a** les chemins de fer du Japon, des États-Unis et de la Suisse, une locomotive toute faite, et des véhicules libres jusqu'aux fusées. **Il manque** la locomotive que le joueur dessine pièce par pièce, le bateau à hélice, le froid par machine, le moteur à explosion, la médecine moderne ; plusieurs attendent le plan de la science.

| Fiche | Lots (7) |
|---|---|
| [02 Le socle](plan-realisme-astral/02-socle.md) | RT37 Ce qu'on promet aux parties et aux mods |
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | RD16 Matières de l'âge 10 |
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | RN55 La locomotive et l'hélice · RN56 Le froid par machine · RN57 Le moteur à explosion |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | RV52 Médecine moderne |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | RP58 Une région équipée |

**Épreuve (RP58)** : une région équipée, et tout le catalogue qui s'obtient depuis la nature.

### Après

Ce qui n'est pas demandé pour finir, ou qui attend une décision. A47 ne se fait que si vous gardez les portails, et A48 disparaît alors : les deux sont comptés dans les lots, un seul se fera.

| Fiche | Lots (4) |
|---|---|
| [01 Le monde Astral](plan-realisme-astral/01-astral.md) | A47 Les portails de l'au-delà |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | RC39 Goniométrie et postes portés · RC40 Comptoir et monnaie |
| [07 Le monde](plan-realisme-astral/07-monde.md) | RM42 Voyageurs |

## 5. Le rapport, section par section

| § | Sujet | Ce que le jeu a | Ce qui reste |
|---|---|---|---|
| 1 | Vision : survie, découverte | la Terre et le vrai système | tout ce plan ; les buts proposés au joueur : RP37 |
| 2 | Partir des ressources, laisser émerger | pièces libres et lois (S1) | RS27 ; les épreuves d'âge |
| 3 | Minerais, répartition, traitement | 149 419 vrais gisements, 6 196 minéraux, réduction des minerais ; le minerai sort déjà trié | RM26, RM29, RM32 à RM36, RM38, RM41 ; le traitement entre la mine et le four : demandé au plan de la science, ses machines au lot RN43 |
| 4 | Les 118 éléments et leurs propriétés | fait ; la radioactivité n'est qu'un mot dans l'encyclopédie, et la toxicité n'y est pas dite | une seule table : RS21 ; l'origine des nombres : RD12 ; l'effet sur le corps et sa mesure : RV51, RP51 |
| 5 | Chimie | étape S4 | la liste du plan de la science ; RD15, RD16 |
| 6 | Métallurgie, fours, fonderies | étape S4 et audit | RD14, RS30, RS28 |
| 7 | Énergie, électricité | étapes S1, S2 | RN41, RN42, RN47 à RN52 ; le réseau : RN58 |
| 8 | Électronique | étape S5 | RN53, RN54 ; la liste du plan de la science |
| 9 | Informatique | étape S6 | RC38 ; la liste du plan de la science |
| 10 | Télécommunications, échanges entre joueurs | la radio (S5) | toute la [fiche 05](plan-realisme-astral/05-parole-et-societe.md) |
| 11 | Mécanique, machines, véhicules | étape S7 | RN40 à RN44 (dont ressorts et roulements), RN55, RN57, RV45 |
| 12 | Chaleur, pression, fluides | étape S3 | RS24, RS25, RN45 à RN47, RN56, RM27 ; la mine profonde : RM38, RM39, RM41 |
| 13 | Agriculture, élevage | étape S8 | RV40 à RV45 ; latex et résines : RV41 ; l'irrigation : RN45 |
| 14 | Cuisine, nutrition, conservation | étape S8 | RV31, RV37 à RV39, RV48, RD17 ; le froid par machine : RN56 |
| 15 | Corps, santé, médecine | le corps (S8) | RV33, RV34, RV36, RV49 à RV52 ; le lieu de soin : RV50 |
| 16 | Textile, vêtements, confort | une dizaine d'habits utiles (froid, pluie, travail), que le corps compte par un forfait ; filer et tisser ne sont qu'un clic dans la grille | RV32, RV46, RV47 ; la soie : RV43, RV46 |
| 17 | Armes, chasse, protections | armes et armures à dégâts fixes, le gibier (S8) | RV35, RP46 (armes, armures, arcs), RV51 ; la poudre : RP50, sur décision |
| 18 | Construction, infrastructures | les blocs, les trains réels | RP41, RS24, RN44, RM38 ; le réseau de courant : RN58 ; l'eau : RN45 ; le lieu de soin : RV50 |
| 19 | Optique, acoustique, instruments | multimètre, analyseur, oscilloscope, boussole ; longue-vue et télescope sans vraie focale | RP44, RP51, RP52 (dont microscope et prisme), RP54, RS29 ; le miroir qui fait signe : RC30 |
| 20 | Branches de compétences | pas d'arbre de compétences : on sait ce qu'on a fait | RP33, RP38, RP43, RP47 |
| 21 | Disciplines reliées | un seul noyau de lois | les épreuves d'âge, qui les traversent |
| 22 | Inventaire chiffré | aucun plafond ; tout se pèse | la clôture depuis la nature : RP32 |
| 23 | Des mécaniques plutôt que des recettes | pièces libres, lois | RS27, RV38 |
| 24 | Inventions de Dr. Stone | beaucoup se construisent déjà, jusqu'à la radio, l'ordinateur et la fusée ; aucun essai ne prouve encore qu'un joueur y arrive seul | l'inventaire, invention par invention : RP33 ; télégraphe RC32 ; téléphone RC33 ; fax RC37 ; sonar RP54 ; optique RP52 ; médecine RV50, RV52 ; réseau RC38 ; radar et télévision : liste du plan de la science |
| 25 | Les dix étapes | — | les étapes du § 4 et leurs épreuves |
| 26 | Compagnon, documentation | l'encyclopédie (touche J), cinq bandeaux de premiers pas | le compagnon, un vrai oiseau plutôt que la fée du rapport, sur décision : RP36 ; RP42, RP37, RP38 |
| 27 | Les vingt principes | voir ci-dessous | |
| 28 | Manifeste | « les mécanismes permettant de les inventer » : c'est le vrai système | |

Des vingt principes du § 27, sept ne sont pas encore entièrement servis par le jeu : les véritables transformations des minerais (6 : le minerai sort déjà trié ; demandé au plan de la science), l'électricité transportée (8 : une ligne s'arrête là où le terrain n'est plus chargé, RN58), les communications qui dépendent des techniques bâties (11 : le chat va encore à tous, RC22), la santé dans la survie (12 : RV34, RV49), les vêtements fonctionnels (13 : quelques habits utiles, pas encore jugés sur leur matière, RV47), l'accompagnement (17 : RP36), la coopération et la spécialisation (19 : RC28, RC29). Le réalisme sans corvée (18) se règle lot par lot : les nouveautés qui pèsent le plus sur le joueur viennent avec une règle du jeu qui permet de les éteindre, et les décisions du § 6 en posent le dosage.

Sont laissés hors du plan, comme dans le rapport : la monétisation et les fournisseurs d'intelligence artificielle. Sont laissés au plan de la science : la chimie, la métallurgie, et les listes « Ce qui manque encore » de ses fiches.

## 6. Les décisions qui vous reviennent

Les fiches posent 78 décisions. Les 38 qui pèsent le plus sont ici, avec leur question et la recommandation ; la page [Les décisions](plan-realisme-astral/decisions.md) les réunit toutes, avec ce que le jeu fait aujourd'hui et les choix possibles, pour y répondre d'un trait. Le plan est écrit selon les recommandations ; une autre réponse change les lots cités.


**Pour l'Astral, avant d'ouvrir l'étape**

| Question | Recommandation | Lots | Où |
|---|---|---|---|
| **La vasque est-elle un portail ?** Garde-t-on la grande vasque d'eau demandée le 10 décembre, alors que le 27 dit « je ne veux pas de portail », ou passe-t-on en plongeant dans n'importe quelle eau, ou par la seule commande ? | Garder la vasque de pierre et d'eau : c'est un bassin que l'on bâtit, sans objet inventé, et les mots du 27 parlaient du Nether et de l'End. Plonger partout ferait passer tout baigneur attardé sans qu'il le veuille. | A39, A40 | [fiche 01](plan-realisme-astral/01-astral.md), n° 1 |
| **Les portails de l'au-delà** Fait-on le point 5 de la demande, les portails bâtis en bas et utilisés depuis l'Astral ? | Pas de portail, avec le lot A48, qui donne au Ryūjin et au Yomi leur place dans l'Astral : ce sont les mots les plus récents et les plus nets. Sans A48, le Ryūjin n'existerait plus nulle part pour qui joue sur la Terre. Ce que l'on perd : les grandes cavernes du Yomi et les îles de Takamagahara ne se visiteront que dans les parties des anciens mondes ; A48 en loge les figures et un lieu, pas l'étendue. | A48, A47 | [fiche 01](plan-realisme-astral/01-astral.md), n° 3 |
| **Qui garde /astral ?** Une fois la vasque et la plongée en place, la commande reste-t-elle à tous ? | Réserver les deux commandes aux opérateurs pour ce passage, afin que la vasque et la recherche de l'eau gardent leur utilité. /terre reste à tous depuis un ancien monde. | A40 | [fiche 01](plan-realisme-astral/01-astral.md), n° 2 |
| **La mort, le sac et la dérive** Où renaît-on dans l'Astral, que devient ce qu'on portait, combien de temps, et que coûte la dérive ? | Renaître au-dessus du lit ou, à défaut, du berceau (le lieu où l'on est né) ; le sac attend vingt minutes au lieu de la mort, enregistré, et le temps ne court que si quelqu'un est de ce côté. La dérive, qui porte jusqu'à la berge la plus proche un joueur sans eau à portée, fait perdre le sac : un secours, pas un raccourci. | A41, A43 | [fiche 01](plan-realisme-astral/01-astral.md), n° 5 |
| **Qu'est-ce qu'une eau profonde ?** Quelle eau ramène, et qu'est-ce qui remet les cinq secondes à zéro ? | Deux cases d'eau l'une sur l'autre, le corps entier dessous : c'est la plus petite hauteur qui couvre un corps debout. Sortir la tête, donner un coup ou monter un véhicule remet à zéro ; recevoir un coup, non. | A39, A40, A44 | [fiche 01](plan-realisme-astral/01-astral.md), n° 6 |
| **Le combat entre joueurs dans l'Astral** Dans l'Astral, les joueurs se battent-ils toujours, ou selon la règle de la partie ? | Suivre la règle de la partie des deux côtés : le combat est déjà ouvert par défaut, ce qui sert la demande. L'ouvrir toujours ferait se blesser, dès leur première mort, des amis qui ont fermé le combat. | A33, A40 | [fiche 01](plan-realisme-astral/01-astral.md), n° 9 |
| **Où enchante-t-on ?** L'enchantement n'existe pas en vrai : dans une partie sur la Terre, où enchante-t-on ce qu'on emporte dans l'Astral ? | Aux autels des lieux inventés de l'Astral, par un geste qui ne change que l'objet tenu : tout l'inventé reste dans l'Astral, et rien ne s'y pose ni ne s'y casse. | A33, A38 | [fiche 01](plan-realisme-astral/01-astral.md), n° 11 |
| **Les anciens mondes par pays** L'ancien Japon, les anciens États-Unis et l'ancienne Suisse reçoivent-ils un Astral ? | Rien n'y change, légendes et mort comprises : leurs légendes y vivent déjà, et un double viderait des mondes que des joueurs connaissent. | A39, A41 | [fiche 01](plan-realisme-astral/01-astral.md), n° 4 |
| **Jouer sans les données de la Terre** Que voit celui qui n'a pas les données de la planète ? | Ni Terre ni Astral, et le jeu le dit clairement (lot RM25 de la fiche 07). La petite Terre d'essai est trop pauvre pour qu'on y joue. | A40, A41 | [fiche 01](plan-realisme-astral/01-astral.md), n° 7 |

**Ce qui change le jeu de tous les jours**

| Question | Recommandation | Lots | Où |
|---|---|---|---|
| **Peut-on abattre un arbre au poing ?** Le poing doit-il encore abattre un arbre ? | Non, par une règle vraie par défaut que chaque monde peut couper. C'est le premier geste du jeu : il dit que tout est vrai. | RP34 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 2 |
| **La parole écrite s'arrête-t-elle à portée de voix, par défaut ?** Le texte écrit doit-il ne porter qu'à portée de voix, par défaut, sur demande ou jamais ? | Locale par défaut, par une règle de partie qui donne la portée en blocs. La valeur −1 rend la parole à tous : les petits jeux livrés avec Epicube la prennent. | RC22, RC25 | [fiche 05](plan-realisme-astral/05-parole-et-societe.md), n° 1 |
| **Peut-on encore obtenir une flamme sans en allumer une ?** Faut-il que toute flamme naisse d'une autre flamme, d'un archet ou d'un briquet ? | Faire naître toute flamme d'une autre flamme, d'un archet ou d'un briquet, sous une règle du jeu vraie par défaut. La torche se fabrique éteinte et prend en une touche à un feu voisin, l'irori se pose éteint et le kamado attend sa flamme. | RS23 | [fiche 03](plan-realisme-astral/03-matieres-et-chaleur.md), n° 1 |
| **Portée des blessures** Jusqu'où une blessure va-t-elle ? | Saignement et fracture pour les coups forts seulement, soignables avec ce qu'on ramasse, avec une règle du jeu pour l'éteindre. | RV34, RV49 | [fiche 06](plan-realisme-astral/06-vivant.md), n° 5 |
| **Maladies et contagion** Les maladies existent-elles, et passent-elles d'un joueur à l'autre ? | Des maladies qu'on attrape de l'eau, d'une plaie, de la chair crue ou d'une bête, jamais d'un joueur, avec une règle du jeu. La contagion est derrière une seconde règle, éteinte. | RV31, RV49, RV50, RV52 | [fiche 06](plan-realisme-astral/06-vivant.md), n° 8 |
| **Ce que coûte la mort au corps** Que coûte la mort au corps ? | Un corps viable mais affaibli, puis une courte convalescence. | RV36 | [fiche 06](plan-realisme-astral/06-vivant.md), n° 2 |
| **L'expérience sur la Terre** Les orbes disparaissent de la Terre, puisque rien de tel n'existe : que deviennent les niveaux ? | Sur la Terre, on n'en gagne plus et mourir n'efface pas ceux qu'on a ; on en gagne dans l'Astral, là où vivent les légendes. L'enclume de la Terre garde son prix, payé avec ce qu'on rapporte de l'Astral. | A32, A41 | [fiche 01](plan-realisme-astral/01-astral.md), n° 10 |
| **Que coûte le poids ?** Porter lourd ne coûte-t-il rien, de la fatigue et un peu de lenteur, ou y a-t-il une charge maximale ? | Fatigue et lenteur bornées, pour le sac et l'armure, sans jamais bloquer. On garde l'envie d'une brouette (RN40). | RP39 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 6 |
| **La première nuit peut-elle tuer ?** La première nuit dehors tue-t-elle, affaiblit-elle, ou est-elle sans risque ? | Elle affaiblit sans tuer, et tue ensuite celui qui ne s'est pas préparé. Pour cela, la tenue supposée devient légère, la même par tous les temps, dès les premiers habits (RV32 ; décision 3 de la fiche 06). | RP35 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 3 |
| **Le courant peut-il blesser et tuer ?** Un joueur qui touche un fil sous tension peut-il en être blessé, ou en mourir ? | De vrais effets, mort comprise, sous une règle vraie par défaut, comme `vrai_corps`. La batterie du jeu reste sans effet à mains sèches. | RN49 | [fiche 04](plan-realisme-astral/04-machines.md), n° 1 |
| **L'air d'un lieu clos peut-il étouffer et exploser ?** Un feu ou un gaz dans un lieu fermé peut-il étouffer le joueur ou exploser ? | Étouffer et exploser, sous une règle à elle, vraie par défaut, avec des signes avant chaque blessure. L'étouffement n'attend rien ; l'explosion attend la flamme d'un gaz dans l'air d'un lieu, à demander au plan de la science (dans un four, les gaz brûlent déjà). | RN46, RN57 | [fiche 04](plan-realisme-astral/04-machines.md), n° 2 |
| **Le serveur vide** Le monde continue-t-il quand le dernier joueur part ? | La pause, avec un réglage pour l'hôte qui veut un monde qui tourne sans cesse ; un serveur qui a des chunks gardés par /garder_charge ne se met pas en pause. | RT33 | [fiche 02](plan-realisme-astral/02-socle.md), n° 1 |
| **Les machines loin de tout joueur** Un four, un circuit ou un réservoir quitté doit-il continuer ? | Le gel pour toute machine, kamado et alambic compris, qui reprend où elle en était, et le dire à l'écran ; ce qui change lentement et tout seul (rouille, séchage, mortier, champs) rattrape à la date. Une exception : un réseau de courant ou de parole reste éveillé en entier tant qu'un joueur est près d'un de ses bouts, et gèle sinon, sans plafond de nombre. | RT33, RS26, RN58, RC31 | [fiche 02](plan-realisme-astral/02-socle.md), n° 2 |

**Ce que le monde donne au joueur**

| Question | Recommandation | Lots | Où |
|---|---|---|---|
| **Que garantit le lieu où l'on naît ?** Faut-il écarter les lieux de naissance où l'eau douce, le bois, la pierre ou une plante à fibres manque à portée de marche ? | Écarter ces lieux : on choisit l'endroit, on n'arrange jamais le terrain. Qui choisit son lieu sur la carte garde sa liberté, désert compris. | RM30 | [fiche 07](plan-realisme-astral/07-monde.md), n° 1 |
| **Les joueurs d'une même partie naissent-ils ensemble ?** Chacun son berceau, un berceau commun, ou au choix de qui crée la partie ? | Un berceau commun par défaut, et la carte pour qui veut partir seul. | RM30 | [fiche 07](plan-realisme-astral/07-monde.md), n° 2 |
| **Saison d'ouverture et hémisphère de naissance** À quelle saison une partie s'ouvre-t-elle, et de quel côté de la Terre naît-on ? | Ouvrir plus tard au printemps du nord et tirer au hasard dans l'hémisphère nord seulement, le sud restant au choix sur la carte. Les mondes déjà ouverts gardent leur date. | RV30, RV32 | [fiche 06](plan-realisme-astral/06-vivant.md), n° 1 |
| **Bêtes de ferme sur la Terre** Où trouve-t-on des bêtes de ferme sur la Terre ? | Placer chaque espèce, ver à soie compris, là où un relevé public la dit élevée, si le jeu a le droit de le vendre. Sans relevé utilisable, ne rien changer pour l'espèce concernée. | RV43, RV45, RV46 | [fiche 06](plan-realisme-astral/06-vivant.md), n° 7 |
| **Garde-t-on du minerai semé partout ?** Garde-t-on les minerais semés sous toute la Terre, une partie seulement, ou les seuls vrais gisements et la roche enrichie autour d'eux ? | Ne laisser que le vrai : les gisements et la roche enrichie sur 60 km. Il faudra marcher longtemps dans une région pauvre ; les parties d'avant gardent leurs veines autour de leurs chantiers. | RM35 | [fiche 07](plan-realisme-astral/07-monde.md), n° 3 |
| **L'écran F3 donne-t-il le gisement le plus proche ?** Faut-il laisser F3, la carte et l'encyclopédie montrer les gisements, ou les cacher en survie tant que le joueur ne les a pas trouvés ? | Une règle qui cache par défaut en survie, dans F3, sur la carte et dans l'encyclopédie, les gisements que le joueur n'a pas trouvés, distance comprise. Elle laisse tout en créatif. | RM36 | [fiche 07](plan-realisme-astral/07-monde.md), n° 4 |
| **Veut-on des voyageurs ?** Le reste du monde reste-t-il vide, ou y passe-t-il parfois des gens ? | Oui, mais en dernier, et sous la règle `apparition_des_marchands`, qui existe et les coupe. Ils n'apportent rien d'inventé et ne bâtissent rien. | RM42 | [fiche 07](plan-realisme-astral/07-monde.md), n° 7 |

**Ce que le jeu garde ou retire**

| Question | Recommandation | Lots | Où |
|---|---|---|---|
| **Que deviennent les machines toutes faites ?** Garde-t-on les machines toutes faites telles quelles, leur donne-t-on une prise d'arbre, ou les remplace-t-on par des pièces ? | Les garder et leur donner une prise d'arbre, sans en ajouter d'autres ; le kilowatt que reçoit gratuitement un poussoir mû par une tringle disparaît. Le derrick reçoit la prise d'arbre en attendant son remplacement par des pièces, demandé au plan de la science (RM34). | RN43, RN44 | [fiche 04](plan-realisme-astral/04-machines.md), n° 3 |
| **Les véhicules, le relais et la cabine d'ascenseur tout faits restent-ils à côté de ceux qu'on dessine ?** Garde-t-on ces objets tout faits quand on peut les dessiner soi-même ? | Les garder sans rien ajouter à la famille : ils rendent service tôt, et l'engin dessiné gagne par sa taille, sa charge et sa puissance. | RN44, RN51, RN55 | [fiche 04](plan-realisme-astral/04-machines.md), n° 7 |
| **L'eau d'un seau fait-elle encore tourner une roue ?** Une source versée en hauteur peut-elle encore pousser une roue sans fin ? | Non : elle coule et décore, mais ne pousse plus. Il faut l'annoncer ; en échange, la rivière plate de la Terre fera tourner une roue. | RN42 | [fiche 04](plan-realisme-astral/04-machines.md), n° 5 |
| **La pompe toute faite donne-t-elle encore de l'eau sans puits ?** La pompe des villages remplit-elle encore un seau sans eau sous elle ? | Il lui faut de l'eau sous elle, à une profondeur qu'une pompe peut aspirer. L'objet et les villages restent, et il faut l'annoncer. | RN45 | [fiche 04](plan-realisme-astral/04-machines.md), n° 8 |
| **Veut-on des armes à poudre ?** Le jeu doit-il avoir des armes à poudre : non, oui mais tard et coûteuses, ou plus tard ? | Non. Rien dans les dix âges n'en a besoin ; l'arc, la lance et l'arbalète suffisent. | RP50 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 9 |
| **Qui guide le joueur ?** Qui dit les premiers gestes et les raisons d'un échec : le mejiro (le petit oiseau qu'on apprivoise déjà et qui se pose sur l'épaule), une voix écrite sans personnage, ou personne ? | Le mejiro, visible du joueur seul, qu'on peut faire taire. Votre rapport parlait d'une fée ou d'un « helper » : une fée serait un être inventé sur la Terre, ce que vos mots du 27 décembre écartent. Le mejiro est un vrai oiseau, déjà là, qui ne parlerait qu'en texte. | RP36, RP42 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 1 |
| **Une colonie protège-t-elle ses constructions ?** Le terrain d'une colonie est-il protégé par les seules serrures (0), quand aucun membre n'est là (1), ou toujours (2) ? | 0 par défaut, 1 et 2 offerts par la règle `protection_des_colonies`. | RC29 | [fiche 05](plan-realisme-astral/05-parole-et-societe.md), n° 8 |
| **Les pages de l'encyclopédie se gagnent-elles ?** Tout est-il ouvert, tout se gagne-t-il par joueur, ou partage-t-on ? | Un partage : les trois onglets d'aujourd'hui (éléments, minéraux, vivant) restent ouverts, sauf la place des gisements que le joueur n'a pas trouvés (décision 4 de la fiche 07) ; les autres montrent leur nom d'emblée, l'explication à la rencontre, le chiffre à la mesure. Une page fermée n'interdit aucune fabrication. | RP38, RP43 | [fiche 08](plan-realisme-astral/08-savoir-et-progression.md), n° 5 |

**Ce qu'il vous revient de faire**

| Question | Recommandation | Lots | Où |
|---|---|---|---|
| **Deux courriers à envoyer** Envoyez-vous les deux demandes de licence déjà écrites, pour la carte des climats et pour celle de la croûte terrestre ? | Écrire avant toute vente, et préparer un remplacement pour la croûte si la réponse tarde. | RD12 | [fiche 02](plan-realisme-astral/02-socle.md), n° 9 |

S'y ajoute une décision qui relève du plan de la Terre (sa décision 15) : quand et où ouvrir aux autres joueurs [le service de la Terre](plan-terre/service.md). Tant qu'il n'est pas en ligne, la vasque, l'Astral et les âges ne se jouent que sur votre machine, ou en rejoignant votre partie. Rien ne se met en ligne sans votre demande.

## 7. Ce que sont devenus les 260 lots du premier plan

| État au commit `811a6e69` | Lots |
|---|---|
| fait | 14 |
| fait autrement (même but, autre moyen) | 28 |
| en partie | 119 |
| reste à faire | 52 |
| sans objet (une décision l'a rendu inutile) | 7 |
| non relus (chimie et métallurgie, passées au plan de la science) | 40 |

Sur les 171 lots « en partie » et « reste à faire », tous sauf un sont repris dans les 155 lots d'aujourd'hui, souvent regroupés ; le dernier, la seconde part de la thermochimie, est renvoyé au plan de la science. La [table](plan-realisme-astral/etat-des-lots.md) donne le détail. Quelques restes de détail du premier plan ne sont repris nulle part : le salpêtre comme gisement, l'opération chirurgicale, et trois instruments (aréomètre, magnétomètre, spectroscope ; l'analyseur du jeu donne déjà la composition d'un tas, d'un gaz ou d'une roche). Ils s'ajoutent si vous les voulez.

## 8. Ce qui n'est pas vérifié

- **Rien n'a été compilé, lancé ni joué** pour écrire ce plan. L'état du jeu vient de la lecture du code au commit `811a6e69` et des documents des deux autres plans. Un `chemin:ligne` vieillit dès que le code bouge.
- **La petite Terre d'essai (RT29) n'a pas été essayée.** Sa faisabilité est déduite du code ; la grille du climat, la taille et le temps de fabrication restent à étudier. Tous les essais de la Terre et de l'Astral, et les dix épreuves d'âge, en dépendent : c'est le premier lot à faire.
- **Aucune valeur de physique ou de chimie n'a été contrôlée**, ni dans le jeu, ni ici. Le plan n'en fixe aucune : un lot qui pose une loi nouvelle nomme la grandeur réelle à laquelle son essai se compare, ou écrit « source à trouver ».
- **La chimie et la métallurgie ne sont pas replanifiées**, et les quarante lots que le premier plan leur consacrait n'ont pas été relus.
- **Les coûts** (temps de tick, mémoire, réseau) ne sont pas mesurés ; les lots RT30 et RT35 donnent de quoi le faire.
- **La Terre demande ses données** (175 Go) ou un service qui n'est pas en ligne. Tant que c'est ainsi, seule votre machine peut ouvrir la Terre, donc l'Astral : on n'y joue que chez vous ou en rejoignant votre partie.
- **Les licences** des données ne sont pas toutes confirmées ; le lot RD12 en tient le compte.
- **Les défauts du lot RT24** ont été lus dans le code, pas observés en jeu.

**Ce que ce plan demande au plan de la science.** Des lots attendent une matière ou un procédé que ce plan ne décrit pas. **Déjà à ses listes « Ce qui manque encore »** : la trempe et le recuit (RD14, RP46), la pièce coulée à sa forme (RC30), le pétrole distillé et le moteur à essence (RN57, RD16), les plastiques (RD15, RD16), les acides (RP49), le vrai réseau entre ordinateurs (RC38). **À y faire inscrire** (lot RT27) : la flamme d'un gaz dans l'air d'un lieu (RM39, RN46 ; les gaz brûlent déjà dans un four), le tannage (RV46), le fluide du froid (RN56), la prise de la chaux (RS26, RP41), le derrick tout fait et son pétrole sans fin (RM34), les remèdes modernes (RV52), les aciers alliés (RD16), la transformation du latex (RV41), le traitement du minerai entre la mine et le four, la forge à l'enclume, le laminage et le tirage du fil (RN43). Les épreuves des âges 5 et 10 (RP49, RP58) en dépendent.

## 9. Les fiches

| Fiche | Ce qu'elle porte | Lots |
|---|---|---|
| [01 Le monde Astral](plan-realisme-astral/01-astral.md) | ce qui manque aux neuf points de la demande : la vasque, l'eau, la mort, le décor, l'au-delà, les preuves | 18 |
| [02 Le socle](plan-realisme-astral/02-socle.md) | la petite Terre d'essai, le protocole, les sauvegardes, l'horloge, les budgets, l'origine des nombres | 15 |
| [03 Matières et chaleur](plan-realisme-astral/03-matieres-et-chaleur.md) | une seule table des matières, le feu sans métal, le lieu clos et sa température, les outils de vraie matière | 15 |
| [04 Machines, énergie et transports](plan-realisme-astral/04-machines.md) | engrenages, rivière, machines sur arbre, levage, gaz, courant et corps, le réseau, locomotive, froid, moteur | 19 |
| [05 Parole, écrits, lignes et société](plan-realisme-astral/05-parole-et-societe.md) | la parole à portée de voix, les signaux, les colonies, le télégraphe, le téléphone, la liaison de données | 19 |
| [06 Le vivant](plan-realisme-astral/06-vivant.md) | l'eau, le mouillé, les plaies, la chasse, la conservation, les fibres et la soie, les vêtements, les maladies et les soins | 24 |
| [07 Le monde](plan-realisme-astral/07-monde.md) | lire le lieu, la roche et l'eau ; ramasser à la main ; saisons, prospection, mine, intempéries | 18 |
| [08 Savoir et progression](plan-realisme-astral/08-savoir-et-progression.md) | mains nues, compagnon, buts, pages du faire, mesures et optique, et les dix épreuves d'âge | 27 |

- [Les décisions](plan-realisme-astral/decisions.md)
- [Les lots, étape par étape](plan-realisme-astral/lots.md)
- [Ce que sont devenus les 260 lots du premier plan](plan-realisme-astral/etat-des-lots.md)

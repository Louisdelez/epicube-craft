# 05 — L'électronique et la radio (étape S5)

## Où c'est

| Quoi | Fichier |
|---|---|
| Les lois : jonction, transistor, grille, lampe à vide, étincelle | `science/src/electronique.rs` |
| Ce qu'une pièce a d'électronique, lu dans sa forme et ses matières | `science/src/electronique/composants.rs` |
| Le circuit dans le temps, de la nanoseconde à la seconde | `science/src/electronique/circuit.rs` |
| Les ondes : antenne, propagation, bruit | `science/src/electronique/ondes.rs` |
| Sons, écoute, modulation d'une machine entière | `science/src/machine/radio.rs` |
| Les mises en route trop longues, calculées sur un autre fil | `science/src/machine/ailleurs.rs` |
| Les plans et les montages tout faits | `science/src/exemples/electronique.rs` |
| Les ondes et les voix d'une machine à l'autre, d'un joueur à l'autre | `server/src/radio.rs` |
| L'oscilloscope | `client/src/hud.rs`, `server/src/science.rs` |

## Les lois

- **Aucun composant n'est déclaré.** Une couche P mince entre deux zones N fait un transistor parce que les porteurs la traversent
  avant de disparaître. Une grille de cuivre sur 50 nm de silice en fait un autre. Un filament chaud dans une ampoule vide, avec
  d'autres conducteurs, fait une lampe de radio. Deux conducteurs de part et d'autre d'un isolant gardent des charges.
- **Le gain, le seuil, la tension de claquage** sortent du dopage, des épaisseurs et des aires (Shockley, Ebers et Moll, Gummel ;
  Enz et Krummenacher pour les grilles ; Child et Langmuir, Richardson pour les lampes).
- **Le circuit vit.** Ses équations avancent à pas variables. Quand il se répète, on garde un tour, et il ne coûte plus rien.
- **Tout conducteur assez grand est une antenne.** Sa hauteur donne sa capacité, son inductance et ce qui s'en va en ondes.
- **L'onde** suit le sol (Sommerfeld et Norton), rebondit la nuit sur l'ionosphère (UIT-R P.533), se perd dans la terre, et se
  mêle au bruit naturel (UIT-R P.372).
- **Les interférences.** Un poste reçoit tout ce qui l'atteint. Deux stations voisines sifflent à la différence de leurs fréquences ;
  la plus forte fait taire l'autre ; une étincelle crache sur toute la bande.
- **Le son.** Un ruban dans le champ d'un aimant tremble avec son courant, et donne un courant quand on lui parle.

## Comparé à la réalité (`science/tests/electronique.rs` et les essais de `ondes.rs`)

| Essai | Le noyau | La réalité ou la formule |
|---|---|---|
| Une jonction sous 10 mA | silicium 0,64 V, germanium 0,24 V | 0,6 à 0,7 V ; 0,2 à 0,3 V |
| Un transistor dessiné, base de 4 µm | gain 80 | 50 à 300 pour les petits transistors |
| Une triode, plaque de 100 puis 200 V | 2,83 fois plus de courant | 2^1,5 = 2,83 (Child et Langmuir) |
| Un multivibrateur | 673 µs | 1,386 RC = 651 µs |
| Un oscillateur | 1,694 MHz | 1,753 MHz sans les pertes ni le transistor |
| Un inverseur à deux grilles | rien au repos | pareil |
| Un mât de 20 m | 124 pF, résonne à 3,75 MHz, 1,76 Ω à 1 MHz | quart d'onde ; 40 π² (h/λ)² = 1,76 Ω |
| 1 kW à 1 MHz, à 1 km | 289 mV/m | 300 mV/m |
| Le même à 100 km | 0,35 mV/m | 0,3 à 0,7 mV/m (UIT-R P.368) |
| Le même à 500 km | 0,0004 mV/m le jour, 0,10 la nuit | les petites ondes portent la nuit |
| Un micro à charbon dans le fil du mât | l'onde varie de 1 % à 80 dB, 12 % à 100 dB | le principe des premières émissions de voix |
| Un poste à galène, sans pile, sous 20 mV/m | 9 dB sur sa station, rien à 1 MHz | un murmure, à l'écouteur |
| Le même champ, deux transistors de plus | 57 dB | un petit haut-parleur |
| Deux stations à un kilohertz l'une de l'autre | un sifflement à 1 000 Hz | pareil |

## En jeu

1. **Treize matières de plus à l'atelier** : silicium léger ou moyen, germanium, galène, silice, mica, titanate de baryum, lame d'air,
   ferrite douce, charbon en grains. Le silicium se paie en silicium raffiné, la galène en minerai de plomb.
2. **La forme « Film »** : une couche de quelques nanomètres, pour les grilles.
3. **L'atelier dit ce qu'il voit** : « Transistor NPN : gain 81 », « Condensateur : 598 nF, tient 5,9 kV ». Il le mesure sur le
   dessin ; changer une épaisseur change le chiffre.
4. **Trente plans de plus** : résistances, condensateurs, transistors, porte NON-OU, triode, éclateur, bobines, micro, haut-parleur,
   transformateur, détecteur à galène, câbles en té et en coin.
5. **L'oscilloscope** (fil, verre, cuivre, fer) dessine la tension entre deux prises : crête, fréquence, moyenne, efficace. Sur une
   machine à antenne, il donne les ondes qu'elle lance et celles qui l'atteignent. Sur un simple câble, il compte les volts
   depuis le moins de la pile.
6. **La voix.** Un joueur qui parle devant un micro sort, dans le chat vocal, de tous les postes où le calcul la porte, avec son
   vrai niveau.
7. **Sous terre, plus de radio** : l'onde perd les deux tiers à chaque épaisseur de peau du sol.

`EPICUBE_VITRINE=16 EPICUBE_VITRINE_ELEC=1` bâtit devant le joueur un clignotant (une lampe toutes les trois secondes), une bascule à
deux boutons qui se souvient d'un bit, une sirène à levier (434 Hz), une sono, un émetteur de 1,74 MHz sous un mât de vingt mètres,
un poste à galène et un poste à deux transistors.

## Le coût

Un circuit qui bat 1,7 million de fois par seconde demande des centaines de milliers de pas avant de se répéter. Le serveur lui
laisse trois battements ; s'il ne suit pas, il finit sa mise en route sur un autre fil (trois au plus à la fois) et rend compte deux
fois par seconde. La sirène chante une seconde après son levier, et se pose sur sa note en quelques secondes. La vitrine entière, en
régime, coûte une dizaine de millisecondes par battement de cent.

## Approximations, dites franchement

- Le silicium du jeu passe à 98,5 % de pureté. Un vrai transistor en demande neuf neuf après la virgule : la fusion de zone manque.
- Le titanate se paie en barytine, sans demander le titane.
- Un bloc fait un mètre et une case six centimètres : ces composants sont géants. Seule l'épaisseur des couches est la vraie.
- Les noyaux sont supposés feuilletés, sans pertes dans le calcul au fil du temps ; elles comptent dans celui des petites ondes.
- La mise en route d'un circuit lent à se charger saute droit à son équilibre. Au bout de soixante bonds, on prend son tour tel quel.
- Un récepteur détecte autour de l'onde la plus forte ; les autres s'y ajoutent, sans recalculer tout le circuit.
- On accorde un poste en changeant ses pièces : pas encore de condensateur qui tourne.
- La voix ne perd pas ses aigus dans la bande étroite d'un poste. L'effet Larsen n'est pas joué. Un poste ne relaie pas la note
  qu'un autre poste entend.
- Le ruban sans cornet ni baffle rend moins de graves en vrai. Le niveau est resserré de moitié sur les enceintes de l'ordinateur.
- Les grains de charbon varient d'un cinquième par pascal, une valeur moyenne des vieux micros.
- L'émetteur à étincelles marche dans le noyau (3,4 MHz, 150 mW), mais il lui faut des kilovolts : il n'est pas dans la vitrine.

## Ce qui manque encore

Le silicium de vraie pureté et les circuits intégrés ; la modulation de fréquence ; les antennes dirigées, le radar ; la
télévision ; l'accord par un condensateur variable. Le processeur est à l'étape S6 ([fiche 06](06-informatique.md)).

# 07 — Les véhicules libres (étape S7)

Aucun objet « voiture », « bateau » ou « avion ». On assemble des pièces, on les détache du monde avec une clé, et ce qui en sort
est un corps qui bouge. Une roue est ce qui est rond et tourne ; une aile, ce qui est mince et que le vent longe ; une coque, ce que
l'eau ne remplit pas. Si le dessin est mauvais, l'engin verse, coule ou reste au sol.

## Où c'est

| Quoi | Fichier |
|---|---|
| Un engin : ses pièces, son mouvement, ce qui s'en détache | `science/src/engin.rs` |
| La mécanique d'un châssis et de tout ce qui tourne dessus | `science/src/engin/corps.rs` |
| Roues, adhérence, roulement, contacts | `science/src/engin/sol.rs` |
| L'air et l'eau en mouvement : ailes, voiles, hélices, traînée | `science/src/engin/flot.rs` |
| Ce qui flotte, l'air chaud, les vagues | `science/src/engin/coque.rs` |
| Ce qui casse | `science/src/engin/casse.rs` |
| Le propergol solide et sa tuyère | `science/src/machine/propergol.rs` |
| Les pièces et les véhicules tout faits | `science/src/exemples/vehicules.rs` |
| Les engins dans le monde : détacher, conduire, reposer, garder | `server/src/engins.rs` |
| Les dessiner, y marcher, s'y asseoir | `client/src/engins.rs` |
| Le tissu qui se plie : voiles et enveloppes | `client/src/toile.rs` |

## Les lois

- **Newton, pour un corps articulé.** Un châssis, et des groupes qui tournent sur des paliers : roue, direction, mât, hélice. Le pas
  est de quatre millisecondes. L'élan d'une hélice qui vire et le poids d'une roue au bout de sa fourche en découlent.
- **Le sol.** Coulomb pour l'adhérence, une résistance au roulement pour les roues ; chaque couple de matières a la sienne, et la
  pluie change tout. Une roue qui patine ou se bloque glisse vraiment.
- **Les ailes.** Un filet de tourbillons (Prandtl, Weissinger) sur tout ce qui est mince : portance, traînée induite, souffle
  d'une aile sur la suivante. Trop penchée, elle décroche. Un gouvernail suit la même loi.
- **Les voiles.** De la toile tenue par ses bords se creuse d'un dixième du côté où le vent la pousse, et se retourne quand il change
  de bord. Droit dans le vent, elle faseye et ne porte rien.
- **Les hélices.** Chaque anneau pousse le fluide qui le traverse (Froude, Glauert). La même pièce est un moulin si le vent la pousse.
- **L'eau.** Archimède sur la place que l'engin prend ; l'eau entre par-dessus un bord noyé et alourdit la coque ; les vagues levées
  coûtent ce que dit Michell.
- **L'air chaud.** Une enveloppe ouverte en bas retient l'air chauffé. Il porte ce que l'air du dehors pèse de plus que lui.
- **Une enveloppe de toile se gonfle.** Froide, elle retombe sur sa nacelle. Le panache du feu entraîne l'air qu'il traverse
  (Zukoski, Heskestad) et le pousse par la bouche ; la toile garde ce qui entre. Trop peu ou trop froid, son poids le chasse. Elle
  s'arrondit parce que l'air pousse partout, et s'en va dès qu'il porte assez, même à demi pleine.
- **La fusée.** Le propergol brûle par sa surface libre ; la pression est celle où le col laisse passer tout ce qui brûle. Un col
  trop étroit fait éclater le moteur. L'eau sous pression pousse pareil.
- **La pesanteur vient du centre de la Terre** et baisse avec l'altitude ; la Terre tourne sous l'engin. Assez vite et assez haut,
  il ne retombe plus : l'orbite n'est pas un mode, c'est une chute qui manque le sol.
- **La casse.** Un choc écrase les pièces touchées, chacune mange son énergie. Un effort trop fort ouvre le châssis là où sa
  section est la plus faible, et les morceaux partent avec leur élan.

## Comparé à la réalité (`science/tests/vehicules.rs`, vingt-deux essais)

| Essai | Le noyau | Le calcul ou la mesure |
|---|---|---|
| Glisser sur une pente de 30° puis 40° | 0,66 et 2,55 m/s² | 0,66 et 2,55 |
| S'arrêter de 36 km/h, gomme sur sol dur | 5,6 m | 5,7 m |
| Le même, sur la glace | 42,5 m | 42,5 m |
| Virer, roues à 15° | 11,30 m de rayon | 11,30 m |
| Une charrette lancée, qui s'arrête seule | 109,1 m | 110,6 m |
| Portance d'une aile, allongement 4, 6, 10 (par radian) | 3,59, 4,20, 4,83 | 3,88, 4,53, 5,15 (Helmbold) |
| Sa traînée induite | 1,01 à 1,05 fois | Prandtl |
| Une plaque face au vent | 1,18 | 1,17 |
| Une barge posée sur l'eau | 21,5 cm de tirant, roulis 0,88 s | 21,3 cm, 0,89 s |
| Une fusée à eau | 21,7 m/s | 21,4 m/s |
| Un étage à propergol, dans le vide | 2 866 m/s | 2 867 m/s (Tsiolkovski) |
| Un tour de Terre à 400 km | 92,42 min | 92,4 min |
| Une poutre de chêne qui rompt | 0,95 à 1,05 fois | la formule |
| Une montgolfière au charbon de bois | s'envole à 385 K, gonflée à 70 %, après 8 min 30 | l'air chaud porte alors son poids, à 6 % près |
| Portance d'une voile à 7, 9, 12, 28° | 0,82, 0,89, 1,02, 1,10 | 0,86, 1,05, 1,16, 1,35 ([ORC, tableau 5.1](https://orc2.orc.org/rules/ORC%20VPP%20Documentation%202023.pdf)) |

Les véhicules d'exemple :

- **Charrette** de 424 kg : intacte contre un mur à 1,4 et 3 m/s, brisée à 30 m/s, où 188 kJ sur 191 se retrouvent dans la casse.
- **Voiture électrique** sur une pile de 12 V : 1,9 m/s après vingt secondes. Un moteur de deux bobines n'est pas une Tesla.
- **Voiture à pédales** de 791 kg : 2,4 m/s, 289 W demandés pour 291 W donnés.
- **Planeur** de 151 kg et son pilote : 23,8 m/s, 17 mètres parcourus pour un mètre perdu ; son balancement dure 14,4 s, comme prévu.
- **Hélice** de 2,6 m : 219 N à l'arrêt, 67 % de rendement au mieux.
- **Voilier** de 840 kg, une voile triangulaire de six mètres carrés sur mât et bôme, dans 7 m/s de vent : 1,5 m/s vent de côté ;
  à 50° du vent, il le remonte de 0,5 m par seconde. Sans quille, il dérive.
- **Montgolfière** de treize mètres et 1 076 m³, 103 kg à vide, cousue de huit lais différents.

Repères réels lus pour les valeurs et les ordres de grandeur : le Flyer de 1903
([NPS](https://www.nps.gov/articles/wrightflyer.htm), [wright-brothers.org](https://wright-brothers.org/Information_Desk/Just_the_Facts/Airplanes/Flyer_I.htm)) ;
la plus petite fusée à avoir mis un satellite en orbite ([JAXA](https://global.jaxa.jp/press/2017/11/20171113_ss-520-5.html)) ; les panaches de feu
([comparaison des formules](https://www.scribd.com/document/394938175/7)) ; le
roulement et le frottement ([Wikipédia](https://en.wikipedia.org/wiki/Rolling_resistance),
[Engineering Toolbox](https://engineeringtoolbox.com/friction-coefficients-d_778.html),
[STET](https://www.stet-review.org/articles/stet/full_html/2025/01/stet20240436/T1.html)) ; les ballons
([Wikipédia](https://en.wikipedia.org/wiki/Solar_balloon), [UC](https://escholarship.org/uc/item/68j7s6j5)) ; les ailes courtes
([arXiv](https://arxiv.org/pdf/2610.20629)).

## En jeu

1. **La clé de mécanicien** (fer) détache : clic droit sur une pièce, et tout ce qui s'y tient devient un engin. Les blocs qui
   comptent partent avec : batterie, panneau solaire, levier, bouton. Le reste du monde ne suit pas.
2. **Le reposer** : clic droit avec la clé, à l'arrêt et bien à plat. Il redevient des blocs. Clic gauche avec la clé : une seule
   pièce s'enlève.
3. **S'asseoir** : clic droit, main vide. Accroupi, on pousse l'engin.
4. **Conduire** : assis, clic droit sur ce qui tourne lui donne un rôle. Pédales ou levier : avancer et reculer. Barre : gauche et
   droite. Manette : sauter et courir, et elle reste où on la laisse. Un clic de plus change de rôle, puis de sens. Rien n'est
   attribué d'office.
5. **La courroie** (cuir) relie deux poulies face à face, à huit mètres au plus. Croisée, elle inverse le sens.
6. **Tout vit pendant le trajet** : circuits, feux, chaudières, tuyaux. Le multimètre et le briquet marchent sur un engin.
7. **On se tient debout sur un pont** qui avance, et l'on est au sec dans une coque.
8. **Un compteur** donne la vitesse et l'altitude à qui est assis.
9. **Tout se garde** avec le monde, en marche compris.

`EPICUBE_VITRINE=16 EPICUBE_VITRINE_ENGINS=40` bâtit devant le joueur une charrette, une voiture électrique, une voiture à pédales, un
voilier dans son bassin, un planeur sur ses tréteaux, une fusée et une montgolfière dont le feu est pris. Le nombre est ce qu'elle a
déjà de gonflé, en pour cent.

## Le coût

Par battement de cinquante millisecondes : 0,1 ms pour une voiture qui roule, 4 ms pour un voilier sous voile, 6 ms pour une
montgolfière de 639 pièces que le vent roule au sol entre des arbres. Un engin immobile s'endort et ne coûte plus rien, une voiture
garée sur sa pile non plus. À l'écran, le tissu d'un ballon qui se gonfle prend 1,3 ms par soixantième de seconde, trois fois moins au
loin ; tendu et calme, il ne se calcule plus.

## Corrigé en passant

- Une roue enfoncée de plus que son diamètre, après une chute violente, arrêtait le serveur.
- Un engin plus haut que cinq mètres ne sentait pas toujours le sol sous lui : il s'y enfonçait, ou en était chassé. Il le cherche
  désormais sous son point le plus bas, et le sol des essais ne répond plus que de près, comme celui du jeu.
- Une corde ou une toile cassait en se détendant. Seul ce qui la tire la rompt désormais.
- Une batterie ou un levier emportés par un engin ne se voyaient pas.
- Tous les coins d'une grande enveloppe se comparaient à tous les blocs voisins : 70 ms par battement près des arbres, 6 désormais.
- Le noyau est compilé à pleine vitesse dans le jeu : il tournait au ralenti.

## Approximations, dites franchement

- Le sol naturel est lissé entre les blocs pour qu'une roue y roule ; une marche de deux mètres reste une marche.
- Un pneu n'a pas de courbe de glissement : il adhère, puis il glisse. Une roue dans un rail n'est pas guidée par son boudin.
- Le tissu se plie à l'écran : ses plis, sa vrille et son drapé sont calculés chez chaque joueur. Le serveur, lui, n'en connaît que
  le creux, le volume d'air chaud et la prise au vent. Une corde reste droite.
- Une toile qui retombe s'arrête au sol et sur la nacelle, mais traverse les arbres et ses propres plis.
- Une toile posée dans le monde, sans être détachée, garde la forme de son dessin.
- La portance d'une voile reste jusqu'à 20 % sous les mesures.
- L'eau d'un réservoir ne penche pas avec lui ; celle qui est entrée dans une coque, si, mais elle ne se voit pas.
- Les contacts se prennent aux coins des pièces ; deux engins ne se heurtent pas entre eux.
- Une hélice dessinée en cases de six centimètres vaut moins qu'une vraie. Aucun avion à moteur n'a été comparé : seulement un
  planeur et une hélice, chacun de son côté.
- Le propergol suit une loi générale de manuel. Il se tire de la poudre des fusées de fête ; le jeu ne dit pas de quoi elle est faite.
- L'aplatissement de la Terre ne dévie pas les orbites. La Lune et Mars ne sont pas là.
- Une main donne 200 N, deux jambes 300 W, sans fatigue. Les commandes sont reliées par des câbles sans poids.
- Un écran et un clavier ne s'utilisent pas encore sur un engin.

## Ce qui manque encore

De quoi amarrer un engin : un ballon se gonfle par temps calme ou à l'abri, sinon le vent le traîne. Le moteur à essence en pièces,
la boîte de vitesses, les suspensions, les moteurs à liquides, le guidage, la rentrée dans l'atmosphère et ses mille degrés, la vie
à bord. Le moteur à essence, la boîte et les moteurs à liquides peuvent déjà s'essayer avec les pistons, les engrenages et les puces
des étapes d'avant.

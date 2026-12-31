# 03 — La chimie, les fours et les bacs (étape S4)

## Où c'est

| Quoi | Fichier |
|---|---|
| Les 106 substances : formule, masse, densité, chaleurs, enthalpie, entropie, fusion, couleur | `science/src/substances.rs` |
| Les réactions, leur sens, leur vitesse ; ce qui fond ensemble ; les alliages | `science/src/chimie.rs` |
| Les tas dans les creux : le feu, le tirage, la fusion, la coulée, la main | `science/src/fluides/fourneau.rs` |
| L'électrolyse et les piles | `science/src/fluides/cuves.rs` |
| Les plans tout faits : fours, soufflets, creusets, bacs | `science/src/exemples/fours.rs` |
| Les lots de matière au kilo, les minerais du jeu et leur vraie composition | `shared/src/lots.rs` |
| Charger, ramasser, analyser, l'horloge des fours, la sauvegarde (`creux.bin`, `lots.bin`), la vitrine | `server/src/science.rs` |
| Les tas, les braises et le métal fondu à l'écran | `client/src/pieces.rs` |

## Les lois

- **Aucune recette.** Une réaction est une liste de substances que leurs atomes suffisent à équilibrer. Son sens et son équilibre
  viennent de l'enthalpie libre, sa chaleur des enthalpies de formation, sa vitesse de la température (Arrhenius), de la surface des
  morceaux et des gaz qui y arrivent.
- **Rien ne se perd.** Les atomes entrés sont ceux qui restent ou qui sortent en fumée, au millionième près ; les essais le vérifient.
- **Le tirage.** Un gaz chaud est plus léger : une cheminée aspire son air toute seule, d'autant plus qu'elle est haute.
- **La fusion** dépend de ce qui est mêlé : le carbone abaisse celle du fer (fonte), l'étain celle du cuivre (bronze), la chaux et la
  soude celle du sable (laitier, verre). Ce qui est fondu coule par un trou, et se fige là où il fait froid.
- **L'électrolyse.** À chaque électrode, le courant choisit la réaction qui demande le moins de volts. La loi de Faraday compte les
  atomes ; la résistance du bain et les surtensions font le reste. Sans source, deux métaux dans l'acide font une pile.

Rien dans le code ne sait ce qu'est un haut fourneau, une cimenterie ou une usine d'aluminium.

## Comparé à la réalité (`science/tests/chimie.rs`, `electrolyse.rs`, `plans.rs`)

| Essai | Le noyau | La réalité |
|---|---|---|
| Un bas fourneau soufflé, 80 kg d'hématite en trois heures | 37 kg de fer solide, à 1 180 °C, sous sa scorie | loupe de fer non fondue, 1 100 à 1 300 °C |
| Le même sans soufflet, sous cinq mètres de cheminée | 21 kg de fer de 36 kg de minerai, 94 kg de charbon | le tirage seul a suffi à de vrais bas fourneaux |
| Le même, plus chaud et plus soufflé | 1 570 °C : le fer a pris 3,6 % de carbone et coule | la fonte, 2 à 4,5 % |
| Trop de charbon dans le fût | l'air ne passe plus, le four s'étouffe sous 930 °C | pareil |
| La malachite et le charbon | 11,2 kg de cuivre de 20 kg | 57,5 % de cuivre dans la malachite |
| Cuivre et cassitérite | bronze à 10 % d'étain, fondu dès 1 000 °C | pareil |
| La galène grillée | du plomb, de la litharge, et du soufre en fumée | pareil |
| La coupellation | le plomb brûle, l'argent reste ; la litharge en garde un peu | pareil |
| Sable, natron et chaux | du verre fondu à 1 270 °C ; le sable seul, au-delà de 1 700 °C | pareil |
| Un four à chaux qui tire seul | les trois quarts du calcaire cuits en cinq heures | de l'ordre des petits fours |
| Une meule de 150 kg de bois | 27 % de charbon | 20 à 30 % |
| Une coulée de bronze | 2,5 % de l'étain brûle au passage | jamais sans perte |
| Séparer l'eau | rien sous 1,23 V ; 53 kWh par kilo d'hydrogène à 2 V, 66 à 2,5 V | 50 à 55 kWh dans une usine |
| Affiner le cuivre | ce que dit Faraday, à 3 % près ; l'or et l'argent tombent en boue | pareil |
| Une pile zinc-cuivre dans l'acide | 0,87 V en débitant 0,9 A | 0,76 à 1,1 V |
| La saumure | 1,13 kg de soude par kilo de chlore | 1,13 |
| L'aluminium | Faraday à 5 % près ; 17 kWh par kilo | 13 à 15 dans une usine, plus de 20 dans les premières cuves |

## En jeu

1. **Tout se compte au kilo.** Un lingot est un cube de cinq centimètres : 984 g de fer ; un fer brut, 493 kg de minerai trié
   ([la pesée](04-audit.md)). Un four n'en prend pas tant : la main y jette **cinq kilos** par clic, ou, accroupi, tout ce qui entre. Le reste devient un **lot de matière**, qui dit sa composition.
2. **Les minerais du jeu ont leur vraie formule.** Le fer brut est de l'hématite et sa gangue ; chacun des minéraux rend ce que ses
   atomes contiennent.
3. **Allumer** avec un briquet ou une torche. **Reprendre** à main nue : d'abord les métaux, puis le reste. On ne prend pas ce qui
   est fondu ou qui brûle.
4. **L'analyseur** (fils, verre, cuivre, fer) dit les gaz, la température, ce que contient le tas, ce qui est fondu, les réactions en
   cours et leur vitesse, les volts et les ampères de chaque électrode. Sur un bloc ou un minerai, il donne sa composition.
5. **L'horloge des fours.** Un vrai bas fourneau prend trois heures. Ici aussi, au temps réel (×1, le réglage de départ, voir
   `../plan-temps.md`). Quand l'hôte accélère le temps, un four, une meule ou un bac suivent : le même calcul est fait, plus
   souvent ; l'analyseur dit le facteur. Si le calcul est trop lourd, il ralentit, sans rien sauter.
6. **L'atelier se paie au kilo** : il prend les lots de la bonne matière d'abord, puis des lingots, et rend les chutes.
7. **Le marteau.** Un lot de métal posé seul dans la grille d'artisanat donne ses lingots ; la scorie part sous les coups, la chute reste.
8. **Dix-sept plans de plus** : fûts et bas de four, soufflet et clapet, creuset et moule, réverbère, four à chaux, meule, bacs.
9. Un four fume, flambe et éclaire. Ce qui déborde ou coule dehors tombe en lot, comme ce que tenait un four cassé.

**Un premier fer** : un « Bas de four à évents », cinq fûts dessus (quatre suffisent au cuivre) ; dix kilos de charbon, une torche ; puis, par le haut, chaque
fois que le lit a baissé, deux poignées de charbon et une de fer brut. Le lit doit rester mince : trop plein, il s'étouffe. Onze blocs de
briques suffisent à le payer ; vingt-cinq kilos de minerai donnent quinze lingots en une minute et quart. Un essai du serveur suit ce
chemin de bout en bout, sans un gramme de métal au départ (`du_minerai_a_la_premiere_pioche`).

`EPICUBE_VITRINE=16 EPICUBE_VITRINE_CHIMIE=1` bâtit devant le joueur un four à cuivre, un réverbère, un four à chaux, une meule, un bac
d'électrolyse, un bac d'affinage et un creuset de bronze au-dessus de son moule.

## Approximations, dites franchement

- Un creux a un seul tas, à une seule température. Un haut fourneau de cinq blocs a donc cinq étages, pas un dégradé continu.
- Une réaction ne connaît que les 106 substances de la table. Pas de phosphore, ni de soufre dissous dans le fer ; pas d'hypochlorite
  dans une saumure sans cloison.
- La scorie est un mélange idéal ; sa fluidité n'est qu'un seuil. La litharge ne s'écoule pas toute seule d'une coupelle.
- Dans un bac, l'eau a partout la même composition. Le courant ne chauffe pas assez un petit bac d'aluminium : il lui faut un feu
  dessous. Tout le courant y fait de l'aluminium (une usine en perd 5 %).
- Le métal qui se dépose ne change pas la forme de l'électrode.
- Une coulée donne un lot, pas encore une pièce à la forme du moule.
- L'air du dehors a la même pression tout autour d'un four : le vent ne souffle pas dans les évents.
- Un four qui a un soufflet, des clapets ou un volant ne va pas 144 fois plus vite, mais une dizaine de fois : ils battent trop vite.
  Un soufflet mû à la main n'y sert donc pas ; il faut un moteur, un moulin ou une roue.
- Ce qu'on prend chaud à la main refroidit aussitôt, et se compte aux dix grammes.
- Un four loin de tout joueur s'arrête, et reprend où il en était. Les trémies ne le chargent pas.
- Le kamado ne fond plus rien, le tatara d'avant n'est plus qu'une base de vrai four (l'[audit](04-audit.md)).

## Ce qui manque encore

Une pièce coulée à la forme de son moule ; la trempe et le recuit de l'acier ; les acides et les engrais en grand ; le pétrole
distillé ; les plastiques ; la fusion de zone, qui purifie le silicium des [transistors](05-electronique.md).

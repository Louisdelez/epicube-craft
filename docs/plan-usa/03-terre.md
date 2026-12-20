# 03. La terre des USA (lots T)

> Le relief, les contrées, les arbres, le sous-sol et le ciel. Les nombres de blocs sont **proposés** et se règlent en jeu au lot T2.

## 1. Un pays infini, pas une carte

Le monde des USA est infini, comme le Japon du jeu. Ce n'est donc pas la carte des cinquante États, mais on doit sentir qu'on traverse l'Amérique. Deux règles suffisent.

- **D'est en ouest, la traversée.** Les grandes régions se suivent toujours dans l'ordre réel, de l'Atlantique au Pacifique. Un cycle fait 12 288 blocs, puis l'océan ramène à une nouvelle côte Est. Les bords sont tordus par du bruit : aucune ligne droite.
- **Du nord au sud, la chaleur.** On passe des neiges aux marais tropicaux, puis on remonte vers le froid. Un aller du nord au sud fait 4 096 blocs.

| Région, d'est en ouest | Largeur proposée |
|---|---|
| Côte atlantique | 1 024 |
| Appalaches | 1 024 |
| Grands Lacs au nord, forêts au milieu, bayous au sud | 2 048 |
| Grandes Plaines | 2 048 |
| Montagnes Rocheuses | 1 280 |
| Grand Bassin, plateaux rouges et déserts | 1 536 |
| Sierra Nevada et Cascades | 640 |
| Côte pacifique | 640 |
| Océan | 2 048 |

À pied, la traversée d'une côte à l'autre prend environ quarante minutes (10 240 blocs à 4,3 blocs par seconde). Le cheval, puis le train, prennent alors tout leur sens.

**Conséquence du portail à l'échelle 1 pour 1 :** la place du portail au Japon décide de la région où l'on arrive. Le point de départ du monde, près de 0, donne sur la côte atlantique.

Le découpage suit les grandes régions écologiques de l'agence américaine de l'environnement ([EPA](https://www.epa.gov/eco-research/ecoregions)).

## 2. Les contrées

48 contrées, et 4 terres lointaines qui viennent après.

| Région | Contrées | Ce qu'on y voit |
|---|---|---|
| **Côte atlantique** (5) | côte rocheuse du Maine, forêt d'automne de Nouvelle-Angleterre, cap de sable et tourbières, marais salés, pinède à longues aiguilles | phares, rochers gris, forêts rouges et or, canneberges, herbes inondées |
| **Appalaches** (3) | montagnes Blanches, montagnes Fumantes, vallée aux cornouillers | vieilles montagnes rondes, brume bleue au matin, sous-bois de rhododendrons |
| **Intérieur est** (9) | bois du Nord, lacs à manoomin, Grand Lac, forêt de chênes et de hickorys, savane à chênes, bayou, Everglades, mangrove de Floride, côte du Golfe | une mer d'eau douce, cyprès chauves les pieds dans l'eau, mousse espagnole |
| **Grandes Plaines** (6) | prairie à herbes hautes, prairie à herbes courtes, dunes herbeuses, badlands, collines aux sapins noirs, plateau texan | l'horizon, des herbes plus hautes que le joueur, des troupeaux |
| **Rocheuses** (5) | forêt de trembles, forêt de pins tordus, prairie alpine, sommets, bassin des geysers | or des trembles en automne, sources chaudes aux couleurs vives |
| **Déserts** (8) | Grand Bassin d'armoise, désert de sel, plateau rouge et ses arches, grand canyon, désert de Sonora, dunes de gypse, vallée brûlante, mesa de pins | saguaros, sable blanc, murs rouges en strates |
| **Sierra et Cascades** (3) | bois de séquoias géants, vallée de granite, volcans des Cascades | les plus gros arbres du jeu, falaises lisses, neige au-dessus des forêts |
| **Côte pacifique** (5) | forêt pluviale tempérée, côte des séquoias, collines dorées, chaparral, vallée centrale | mousses, brouillard de mer, herbe sèche et chênes isolés |
| **Mers** (4) | Atlantique, Golfe et son récif, Pacifique, forêt de varech géant | homards au nord, coraux au sud, loutres à l'ouest |
| **Après** (4) | toundra et fjords d'Alaska, île volcanique et forêt d'Hawaï | des îles dans l'océan, au nord et au sud |

Le Japon en a 54 (`shared/src/pays.rs`). Comme là-bas, chaque contrée a ses couleurs d'herbe, de ciel et d'eau, sa température, son humidité, ses arbres, ses fleurs, ses bêtes et sa musique.

**Des merveilles rares.** Cinq lieux naturels, inspirés de vrais sites sans les copier : une arche de pierre, un grand geyser qui jaillit à heures fixes, une immense grotte de calcaire, une tour de basalte en colonnes, une chute d'eau en fer à cheval.

## 3. Les arbres

14 essences neuves, chacune avec sa menuiserie complète, comme les dix du Japon (`shared/src/woods.rs`).

| Essence | Où | Particularité |
|---|---|---|
| Chêne blanc | forêts de l'est | le bois courant |
| Érable à sucre | Nouvelle-Angleterre, Grands Lacs | donne la sève, à la fin de l'hiver ou par nuit froide |
| Hickory | forêts du milieu | bois le plus dur : manches, battes |
| Pacanier | vallée du Mississippi, Texas ([Forest Service](https://research.fs.usda.gov/silvics/pecan)) | noix de pécan |
| Bouleau à papier | bois du Nord | son écorce fait les canoës |
| Pin à longues aiguilles | Caroline et Golfe | résine et goudron |
| Cyprès chauve | bayou | pousse dans l'eau, genoux de racines |
| Cornouiller | Appalaches | fleurs blanches ou roses |
| Peuplier tremble | Rocheuses | feuilles d'or qui frémissent |
| Pin ponderosa | mesas et Rocheuses | écorce qui sent la vanille |
| Sapin de Douglas | Nord-Ouest | très haut, tronc droit |
| Séquoia géant | versant ouest de la Sierra seulement ([NPS](https://www.nps.gov/seki/learn/nature/sequoiasandredwoods.htm)) | tronc de 5 × 5, résiste au feu |
| Séquoia côtier | côte de Californie | 60 blocs et plus |
| Mesquite | déserts du Sud-Ouest | gousses sucrées, bon charbon |

Et quatre plantes de désert qui se bâtissent : saguaro, arbre de Josué, agave, figuier de Barbarie.

## 4. Le sous-sol

**La base reste la même dans tous les pays** : pierre, charbon, fer, or, akagane, diamant, reiseki, gunjō, silex, argile. On peut donc survivre, s'équiper et enchanter dans n'importe quel pays. Seul ce qui est propre au pays s'ajoute.

| Matière neuve | Où la trouver | À quoi elle sert |
|---|---|---|
| Turquoise | déserts ; elle se mine depuis plus de mille ans ([Cerrillos](https://en.wikipedia.org/wiki/Cerrillos_Turquoise_Mines)) | bijoux, portails, recettes croisées |
| Borax | fonds de lacs salés ; la Californie est le seul État qui en produit ([USGS](https://www.usgs.gov/centers/national-minerals-information-center/state-minerals-statistics-and-information)) | verre solide, émaux, soudure, flamme verte |
| Gypse | dunes blanches | plâtre, engrais des champs |
| Sel | désert de sel | conserver, cuisiner |
| Pétrole brut | suintements noirs, gisements profonds | lampes, goudron, toile cirée |
| Cuivre natif | bord du Grand Lac, en pépites à même la roche ; exploité il y a environ 7 000 ans ([NPS](https://www.nps.gov/kewe/learn/historyculture/copper-mining-timeline.htm)) | de l'akagane sans four |
| Or de rivière | graviers des torrents de la Sierra | se lave à la batée, un geste neuf |
| Granite gris, grès rouge, calcaire, ardoise | selon la région | la pierre à bâtir du pays |

**L'argent n'est pas une exclusivité américaine** : le Japon en a produit beaucoup. Si on l'ajoute, il arrive dans les deux pays à la fois.

**Ce que les USA n'ont pas.** Yomi et Takamagahara ne s'ouvrent que du Japon. Le tamahagane, le sekiei, les fioles et le hagoromo viennent donc tous de là : un joueur installé en Amérique aura toujours une raison de repasser le portail.

## 5. Le ciel

| Temps | Où, quand | Ce qui se passe |
|---|---|---|
| Orage géant | plaines, l'après-midi | nuage en enclume, grêle, éclairs en nappe |
| Tornade | plaines, par orage ; environ 1 250 par an en vrai, surtout en mai ([NCEI](https://www.ncei.noaa.gov/access/monitoring/monthly-report/tornadoes/201513)) | une sirène au village, un entonnoir qui avance. Il soulève les bêtes, les joueurs et les objets. ★ Il ne casse que feuilles, herbes et cultures |
| Blizzard | nord, montagnes | on ne voit plus à dix blocs ; s'abriter ou geler |
| Ouragan | Golfe et Floride | pluie couchée, vagues, une accalmie au milieu |
| Tempête de poussière | plaines du sud et déserts | mur brun, lumière orange |
| Brouillard de mer | côte pacifique | le matin |
| Aurore | Alaska et bois du Nord | la nuit, sans danger |

Une règle de partie, `tempetes_destructrices`, permet à un serveur de laisser les tornades abîmer les constructions. Elle est éteinte par défaut.

## 6. Les lots

| Lot | Ce qu'on fait | Fichiers surtout touchés | Dépend de | C'est fini quand |
|---|---|---|---|---|
| **T1** | Les contrées cessent d'être une liste fermée : chaque pays apporte les siennes | `shared/src/pays.rs`, `shared/src/gen.rs` | L1, P1 | le Japon est identique chunk par chunk |
| **T2** | La grande traversée : régions, chaleur, bords tordus, océan | `shared/src/usa/regions.rs` (neuf) | T1 | une carte de 24 576 blocs montre l'ordre attendu, pour cent graines |
| **T3** | Le relief : vieilles et jeunes montagnes, plaines, mesas, canyons, côtes | `shared/src/usa/relief.rs` (neuf) | T2 | chaque région se reconnaît sans ses arbres |
| **T4** | Les 48 contrées : couleurs, sols, herbes, fleurs | `shared/src/usa/contrees.rs` (neuf), client | T3, L6 | chacune a sa capture d'écran, jugée par Louis |
| **T5** | Les 14 essences et leur menuiserie | `shared/src/woods.rs`, `shared/src/trees.rs` | L2, T4 | chaque arbre pousse, se coupe, se replante |
| **T6** | Les arbres géants : séquoias, Douglas | `shared/src/trees.rs` | T5 | pas d'arbre coupé au bord d'un chunk |
| **T7** | Les plantes de désert et de marais | `shared/src/usa/plantes.rs` (neuf) | T4 | elles piquent, poussent et se récoltent |
| **T8** | Pierres et minerais neufs, la batée | `shared/src/gen.rs`, `shared/src/usa/mines.rs` (neuf) | T3 | la fréquence de chaque minerai est mesurée sur mille chunks |
| **T9** | Les grottes : calcaire géant, tubes de lave, mines d'or | `shared/src/usa/grottes.rs` (neuf) | T3 | on y entre depuis la surface |
| **T10** | Rivières, Grand Lac, bayous, récif, varech | `shared/src/usa/eaux.rs` (neuf) | T3 | on descend un fleuve en barque jusqu'à la mer |
| **T11** | Les cinq merveilles | `shared/src/usa/merveilles.rs` (neuf) | T4 | chacune se trouve en moins d'une traversée |
| **T12** | Le temps : orage géant, grêle, blizzard, poussière, brouillard | `server/src/meteo.rs`, client | P8, T4 | chaque temps a sa région et son ambiance |
| **T13** | Tornades et ouragans | `server/src/meteo.rs` | T12 | une maison de joueur est intacte après leur passage |
| **T14** | Le paysage lointain, la carte et les musiques par région | `client/src/lib.rs`, `client/src/audio.rs`, `shared/src/ezu.rs` | T4, L7 | l'horizon ne montre plus le relief du Japon |

**Les choix faits en programmant (T1 à T5 et T8) :**

- Une contrée d'un autre pays a son propre numéro, et sa fiche dans `shared/src/usa/contrees.rs` : couleurs, sol, herbes, arbres, climat. Le Japon reste identique : un essai compare mille chunks à leur empreinte d'avant.
- La hauteur du terrain se calcule au même endroit que la contrée : deux régions voisines se fondent l'une dans l'autre, sans marche.
- Les quatre mers et le Grand Lac sont des contrées sous l'eau ; aucun village ne s'y pose.
- Les minerais communs (fer, charbon, cuivre, or, diamant) se trouvent aux deux pays, aussi souvent. Par chunk, en moyenne sur mille : 17 turquoises, 52 borax, 15 cuivres natifs, 33 suintements de pétrole, 2 536 gypses. Un à deux blocs de gravier aurifère, au bord des rivières.

**Les choix faits en programmant (T6, T7 et T9 à T14) :**

- Les séquoias et les Douglas géants ne naissent qu'avec le pays. Une pousse de séquoia donne un arbre modeste ; quatre pousses en carré, un grand, au tronc de deux blocs.
- Le saguaro, l'agave et le figuier de Barbarie piquent qui les touche. L'agave et le figuier se cueillent à la main.
- Une grotte au plus par carré de 224 blocs, et l'on y entre toujours à pied. Un essai descend de la surface jusqu'au fond de six grottes de chaque sorte.
- Le grand fleuve est creusé jusqu'à la mer : un essai le suit d'un bout à l'autre du climat.
- Il y a une merveille de chaque sorte par traversée et par climat : la Grande Arche, le Grand Geyser, la Caverne sans fin, la Tour de basalte et la Chute du Fer à cheval. Le geyser jaillit quatre fois par jour, toujours aux mêmes heures. Sous une merveille, aucune grotte ordinaire ne passe : l'eau de la chute fuyait.
- Les tempêtes se calculent de la graine, du jour et de l'heure. Le serveur et les joueurs voient donc la même tornade au même endroit sans se parler. Un toit protège du blizzard, de l'ouragan et de la tornade ; un feu, du blizzard.
- `tempetes_destructrices` est la règle de partie qui laisse les tornades casser ce que les joueurs ont bâti. Éteinte par défaut.
- Les terres américaines déjà visitées avant cette étape gardent leur ancien relief : une marche peut se voir au bord.
